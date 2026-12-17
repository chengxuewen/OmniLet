"""linux-host provider: launches the real container binary and drives it over direct CDP."""
import base64
import hashlib
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import cdp  # noqa: E402
import pngdiff  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
SCENARIO_DIR = os.path.join(ROOT, "scripts", "testlab", "scenarios")
SCHEMA_VERSION = 1

# Declared provider capability matrix (Task 1.2 Step 1).
CAPABILITIES = {
    "platform": "linux",
    "modes": ["windowed", "headless-fallback"],
    "actions": ["readiness", "evaluate-state", "click", "screenshot", "expected-error", "teardown"],
    "full_release_chain": True,
    "cdp": "direct-websocket",
    "debug_port_loopback": True,
    "headless_fallback": True,
    "screenshot_baseline": True,
    "permission_contract": True,
    "update_contract": True,
    "sandbox_contract": True,
    "failure_injection": [
        "tampered",
        "missing-manifest",
        "missing-signature",
        "bad-signature",
        "engine-boot-failure",
        "headless-fallback",
    ],
}


def capabilities():
    return json.loads(json.dumps(CAPABILITIES))


def _sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def _free_port():
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def _http_json(url, timeout=2.0):
    with urllib.request.urlopen(url, timeout=timeout) as response:
        return json.loads(response.read().decode("utf-8"))


def _child_env(env, display=None, ld_dir=None):
    out = dict(env)
    if display is not None:
        out["DISPLAY"] = display
        out.pop("WAYLAND_DISPLAY", None)
    if ld_dir:
        out["LD_LIBRARY_PATH"] = ld_dir + ":" + out.get("LD_LIBRARY_PATH", "")
    return out


def resolve_display(env=None):
    """Return (display_name, source, started_process); starts Xvfb if available."""
    env = os.environ if env is None else env
    if env.get("DISPLAY"):
        return env["DISPLAY"], "env", None
    xvfb = env.get("OMNILET_XVFB_BIN") or shutil.which("Xvfb", path=env.get("PATH"))
    if xvfb:
        for n in range(90, 100):
            socket_path = f"/tmp/.X11-unix/X{n}"
            if os.path.exists(socket_path):
                continue
            proc = subprocess.Popen(
                [xvfb, f":{n}", "-screen", "0", "1024x768x24", "-nolisten", "tcp"],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            deadline = time.time() + 5
            while time.time() < deadline:
                if os.path.exists(socket_path):
                    return f":{n}", "xvfb", proc
                if proc.poll() is not None:
                    break
                time.sleep(0.05)
            if proc.poll() is None:
                proc.kill()
    if os.path.exists("/tmp/.X11-unix/X0") and shutil.which("xdpyinfo"):
        probe = subprocess.run(
            ["xdpyinfo", "-display", ":0"], capture_output=True, timeout=5
        )
        if probe.returncode == 0:
            return ":0", "existing", None
    return None, None, None


def _display_env(env, display, source, proc):
    return {"display": display, "source": source, "proc": proc}


def _stop_xvfb(display_info):
    proc = (display_info or {}).get("proc")
    if proc and proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            proc.kill()


def _compile_fixture(root, fixture, env):
    source = fixture.get("source", "compiler/tests/fixtures/counter")
    target = fixture.get("target", "web")
    mode = fixture.get("mode", "dev")
    pnpm = shutil.which("pnpm", path=env.get("PATH"))
    if not pnpm:
        return None, None, {"error": "pnpm missing from PATH"}
    tmp = tempfile.mkdtemp(prefix="omnilet-testlab-")
    pkg = os.path.join(tmp, "pkg")
    source_abs = source if os.path.isabs(source) else os.path.join(root, source)
    cmd = [
        pnpm, "--dir", "compiler", "exec", "tsx", "src/cli.ts",
        "--dir", source_abs, "--out", pkg, "--target", target, "--mode", mode,
        "--app-id", fixture.get("appId", "dev.omnilet.counter"),
        "--package-version", fixture.get("packageVersion", "0.1.0"),
    ]
    proc = subprocess.run(cmd, cwd=root, env=env, capture_output=True, text=True, timeout=90)
    log = {"cmd": cmd, "rc": proc.returncode, "stdout": proc.stdout[-2000:], "stderr": proc.stderr[-2000:]}
    if proc.returncode != 0:
        return None, tmp, log
    manifest = os.path.join(pkg, "manifest.json")
    sig = os.path.join(pkg, "manifest.sig")
    if not (os.path.isfile(manifest) and os.path.isfile(sig)):
        log["error"] = "compiled fixture missing manifest.json/manifest.sig"
        return None, tmp, log
    log["manifest_sha256"] = _sha256_file(manifest)
    log["sig_sha256"] = _sha256_file(sig)
    return pkg, tmp, log


def _log_tail(path, limit=4000):
    try:
        with open(path, "r", encoding="utf-8", errors="replace") as handle:
            return handle.read()[-limit:]
    except OSError:
        return ""


def _named_error_line(text):
    for line in text.splitlines():
        if "error:" in line.lower():
            return line.strip()
    lines = [line for line in text.splitlines() if line.strip()]
    return lines[-1].strip() if lines else ""


def _wait_for_page(port, timeout, proc, stderr_path):
    url = f"http://127.0.0.1:{port}/json/list"
    deadline = time.time() + timeout
    last_error = None
    while time.time() < deadline:
        if proc.poll() is not None:
            raise RuntimeError(
                f"process exited before readiness rc={proc.returncode}: {_named_error_line(_log_tail(stderr_path, 2000))}"
            )
        try:
            targets = _http_json(url)
            for target in targets:
                if target.get("type") == "page":
                    return target
        except Exception as exc:
            last_error = str(exc)
        time.sleep(0.15)
    raise RuntimeError(f"CDP page not ready in {timeout}s (last={last_error})")


STATE_JSON_JS = (
    "JSON.stringify({"
    "texts:[...document.querySelectorAll('#app span')].map(e=>e.textContent),"
    "inner:[innerWidth,innerHeight],url:location.href,ready:document.readyState,"
    "dpr:window.devicePixelRatio})"
)


def _read_state(client):
    raw = client.evaluate(STATE_JSON_JS)
    return json.loads(raw) if raw else None


def _wait_state(client, scenario, expect_texts, timeout):
    expected_url_prefix = scenario.get("initial", {}).get("url_prefix", "omnilet://app/")
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        try:
            state = _read_state(client)
            last = state or last
            if (
                state
                and state.get("ready") == "complete"
                and state.get("url", "").startswith(expected_url_prefix)
                and state.get("texts") == expect_texts
            ):
                return state
        except Exception:
            pass
        time.sleep(0.1)
    raise RuntimeError(f"state did not reach {expect_texts}: last={last}")


def _click_and_wait(client, scenario):
    selector = scenario["click"]["selector"]
    rect_expr = (
        "(()=>{const b=document.querySelector(%s);if(!b)return 'null';"
        "const r=b.getBoundingClientRect();"
        "return JSON.stringify({x:r.x+r.width/2,y:r.y+r.height/2,w:r.width,h:r.height})})()"
        % json.dumps(selector)
    )
    rect = json.loads(client.evaluate(rect_expr))
    if not rect:
        raise RuntimeError(f"click target missing: {selector}")
    for event_type in ("mousePressed", "mouseReleased"):
        client.call(
            "Input.dispatchMouseEvent",
            {"type": event_type, "x": rect["x"], "y": rect["y"], "button": "left", "clickCount": 1},
        )
    return rect


def _capture_screenshot(client, path):
    result = client.call("Page.captureScreenshot", {"format": "png"})
    data = base64.b64decode(result["data"])
    with open(path, "wb") as handle:
        handle.write(data)
    return data


def _resolve_path(root, path):
    return path if os.path.isabs(path) else os.path.join(root, path)


def _compare_baseline(root, actual_path, baseline_path, threshold, update):
    baseline_abs = _resolve_path(root, baseline_path)
    if update:
        os.makedirs(os.path.dirname(baseline_abs), exist_ok=True)
        shutil.copyfile(actual_path, baseline_abs)
    if not os.path.isfile(baseline_abs):
        return {"ok": False, "reason": f"missing baseline: {baseline_path}"}
    diff = pngdiff.diff_png(baseline_abs, actual_path)
    ok = diff["changed_pixels"] <= threshold
    return {
        "ok": ok,
        "baseline": baseline_path,
        "baseline_sha256": _sha256_file(baseline_abs),
        "actual_sha256": _sha256_file(actual_path),
        "threshold_changed_pixels": threshold,
        **diff,
    }


def _run_failure_case(kind, binary, pkg_dir, tmp_root, env, display_info, root):
    work = os.path.join(tmp_root, f"fail-{kind}")
    env_case = dict(env)
    args = []
    if kind == "headless-fallback":
        shutil.copytree(pkg_dir, work)
        env_case.pop("DISPLAY", None)
        env_case.pop("WAYLAND_DISPLAY", None)
        env_case = _child_env(env_case, None, os.path.join(root, "target", "debug"))
        args = [binary, "--dir", work]
        expect = "LOADED"
        expect_ok = True
    elif kind == "engine-boot-failure":
        shutil.copytree(pkg_dir, work)
        env_case = _child_env(env, (display_info or {}).get("display"), os.path.join(root, "target", "debug"))
        env_case["OMNILET_TEST_ENGINE_BOOT_FAIL"] = "1"
        args = [binary, "--window", "--dir", work, "--debug-port", "0"]
        expect = "ENGINE_BOOT_FAILED"
        expect_ok = False
    else:
        shutil.copytree(pkg_dir, work)
        env_case = _child_env(env, (display_info or {}).get("display"), os.path.join(root, "target", "debug"))
        env_case["OMNILET_STATE_DIR"] = os.path.join(tmp_root, "state")
        if kind == "tampered":
            with open(os.path.join(work, "index.html"), "ab") as handle:
                handle.write(b"\n<!-- tampered -->\n")
            expect = "PACKAGE_TAMPERED"
        elif kind == "missing-manifest":
            os.remove(os.path.join(work, "manifest.json"))
            expect = "PACKAGE_MISSING_MANIFEST"
        elif kind == "missing-signature":
            os.remove(os.path.join(work, "manifest.sig"))
            expect = "PACKAGE_MISSING_SIGNATURE"
        elif kind == "bad-signature":
            sig_path = os.path.join(work, "manifest.sig")
            with open(sig_path, "r", encoding="utf-8") as handle:
                sig = json.load(handle)
            sig["value"] = "A" * 86 + "=="
            with open(sig_path, "w", encoding="utf-8") as handle:
                json.dump(sig, handle)
            expect = "PACKAGE_BAD_SIGNATURE"
        else:
            raise RuntimeError(f"unknown failure injection: {kind}")
        expect_ok = False
        if (display_info or {}).get("display"):
            args = [binary, "--window", "--dir", work, "--debug-port", "0"]
        else:
            args = [binary, "--dir", work]
    proc = subprocess.run(args, cwd=root, env=env_case, capture_output=True, text=True, timeout=30)
    combined = (proc.stdout or "") + (proc.stderr or "")
    matched = expect in combined
    ok = (proc.returncode == 0 and matched) if expect_ok else (proc.returncode != 0 and matched)
    return {
        "kind": kind,
        "ok": ok,
        "rc": proc.returncode,
        "expected": expect,
        "matched": matched,
        "line": _named_error_line(combined),
    }


def run_scenario(scenario, root=ROOT, out_dir=None, env=None, update_baselines=False):
    """Run one scenario; returns (report dict, exit_code)."""
    env = dict(os.environ if env is None else env)
    scenario_path = scenario if os.path.isfile(scenario) else os.path.join(
        SCENARIO_DIR, scenario.replace("-", "_") + ".json"
    )
    with open(scenario_path, encoding="utf-8") as handle:
        cfg = json.load(handle)
    scenario_name = cfg.get("name", os.path.basename(scenario_path))
    if out_dir is None:
        out_dir = _resolve_path(root, cfg.get("evidence_dir", "docs/plans/mvp-roadmap/evidence/phase1/e2e"))
    out_dir = _resolve_path(root, out_dir)
    os.makedirs(out_dir, exist_ok=True)
    report = {
        "schema_version": SCHEMA_VERSION,
        "provider": "linux-host",
        "scenario": scenario_name,
        "capabilities": capabilities(),
        "viewport": cfg.get("viewport"),
        "started_at_unix": round(time.time(), 3),
    }

    binary = env.get("OMNILET_CONTAINER_BIN") or os.path.join(root, "target", "debug", "omnilet-container")
    report["binary"] = binary
    if not (os.path.isfile(binary) and os.access(binary, os.X_OK)):
        report.update(
            status="blocked",
            reason=f"binary missing or not executable: {binary} (run `pixi run cargo build -p omnilet-container`)",
        )
        return report, 3

    pkg_dir = None
    tmp_root = None
    display_info = {}
    started = time.time()
    if cfg.get("kind") == "full-release-chain":
        report.update(_run_full_release_chain(cfg, root, out_dir, env))
        report["duration_seconds"] = round(time.time() - started, 3)
        _write_report(out_dir, report)
        return report, 0 if report["status"] == "passed" else 1
    try:
        pkg_dir, tmp_root, fixture_log = _compile_fixture(root, cfg.get("fixture", {}), env)
        report["fixture"] = {
            "source": cfg.get("fixture", {}).get("source", "compiler/tests/fixtures/counter"),
            **fixture_log,
        }
        if pkg_dir is None:
            report.update(status="failed", error="fixture-compile-failed")
            _write_report(out_dir, report)
            return report, 1
        if cfg.get("kind") == "permissions":
            report.update(_run_permissions_scenario(cfg, binary, pkg_dir, tmp_root, env, root))
            report["duration_seconds"] = round(time.time() - started, 3)
            _write_report(out_dir, report)
            return report, 0 if report["status"] == "passed" else 1
        if cfg.get("kind") == "update":
            report.update(_run_update_scenario(cfg, binary, tmp_root, env, root))
            report["duration_seconds"] = round(time.time() - started, 3)
            _write_report(out_dir, report)
            return report, 0 if report["status"] == "passed" else 1
        if cfg.get("kind") == "sandbox":
            report.update(_run_sandbox_scenario(cfg, binary, tmp_root, env, root))
            report["duration_seconds"] = round(time.time() - started, 3)
            _write_report(out_dir, report)
            return report, 0 if report["status"] == "passed" else 1

        display, source, xvfb_proc = resolve_display(env)
        display_info = _display_env(env, display, source, xvfb_proc)
        report["display"] = {"name": display, "source": source}
        if not display:
            # Headless fallback without DISPLAY (Task 1.2 failure-injection contract).
            env_hl = dict(env)
            env_hl.pop("DISPLAY", None)
            env_hl.pop("WAYLAND_DISPLAY", None)
            env_hl["OMNILET_STATE_DIR"] = os.path.join(tmp_root, "state")
            env_hl = _child_env(env_hl, None, os.path.join(root, "target", "debug"))
            proc = subprocess.run([binary, "--dir", pkg_dir], cwd=root, env=env_hl, capture_output=True, text=True, timeout=30)
            combined = (proc.stdout or "") + (proc.stderr or "")
            ok = proc.returncode == 0 and "LOADED" in combined and "probe=OK" in combined
            report.update(
                status="passed" if ok else "failed",
                mode="headless-fallback",
                headless={"rc": proc.returncode, "loaded": "LOADED" in combined, "probe_ok": "probe=OK" in combined},
                duration_seconds=round(time.time() - started, 3),
            )
            _write_report(out_dir, report)
            return report, 0 if ok else 1

        timeout_cfg = cfg.get("timeouts", {})
        ready_timeout = float(timeout_cfg.get("ready_seconds", 20))
        close_timeout = float(timeout_cfg.get("process_close_seconds", 10))
        port = _free_port() if cfg.get("debug_port", "auto") == "auto" else int(cfg["debug_port"])
        report["debug_port"] = port
        env_run = _child_env(env, display, os.path.join(root, "target", "debug"))
        env_run["OMNILET_STATE_DIR"] = os.path.join(tmp_root, "state")
        stdout_path = os.path.join(out_dir, "container.stdout.log")
        stderr_path = os.path.join(out_dir, "container.stderr.log")
        stdout_f = open(stdout_path, "w", encoding="utf-8")
        stderr_f = open(stderr_path, "w", encoding="utf-8")
        proc = subprocess.Popen(
            [binary, "--window", "--dir", pkg_dir, "--debug-port", str(port)],
            cwd=root, env=env_run, stdout=stdout_f, stderr=stderr_f, text=True,
        )
        client = None
        main_error = None
        try:
            _wait_for_page(port, ready_timeout, proc, stderr_path)
            report["readiness_seconds"] = round(time.time() - started, 3)
            expected_url = cfg.get("initial", {}).get("url_prefix", "omnilet://app/")
            deadline = time.time() + ready_timeout
            ws_url = None
            while time.time() < deadline:
                try:
                    targets = _http_json(f"http://127.0.0.1:{port}/json/list")
                    for target in targets:
                        if target.get("type") == "page" and target.get("url", "").startswith(expected_url):
                            ws_url = target.get("webSocketDebuggerUrl")
                            break
                except Exception:
                    pass
                if ws_url:
                    break
                time.sleep(0.1)
            if not ws_url:
                raise RuntimeError("CDP page did not navigate to expected URL")
            client = cdp.CdpClient(ws_url)
            initial_expected = cfg.get("initial", {}).get("texts", ["0", "a", "b"])
            initial_state = _wait_state(client, cfg, initial_expected, ready_timeout)
            report["before"] = initial_state
            viewport = cfg.get("viewport", {})
            expected_inner = [int(viewport.get("width", 800)), int(viewport.get("height", 600))]
            expected_dpr = float(viewport.get("device_scale_factor", 1))
            if initial_state.get("inner") != expected_inner:
                raise RuntimeError(f"viewport mismatch: {initial_state.get('inner')} != {expected_inner}")
            if float(initial_state.get("dpr", 0)) != expected_dpr:
                raise RuntimeError(f"device scale mismatch: {initial_state.get('dpr')} != {expected_dpr}")

            screenshots = {}
            for shot in cfg.get("screenshots", []):
                if shot.get("when") != "initial":
                    continue
                actual = os.path.join(out_dir, f"{shot['name']}.png")
                _capture_screenshot(client, actual)
                cmp_result = _compare_baseline(
                    root, actual, shot["baseline"], int(shot.get("max_changed_pixels", 0)), update_baselines
                )
                if not cmp_result["ok"]:
                    raise RuntimeError(f"screenshot baseline mismatch {shot['name']}: {cmp_result}")
                screenshots[shot["name"]] = {"path": os.path.relpath(actual, root), "compare": cmp_result}
            report["screenshots"] = screenshots

            click_rect = _click_and_wait(client, cfg)
            click_expected = cfg.get("click", {}).get("expect_texts", ["1", "a", "b"])
            after_state = _wait_state(client, cfg, click_expected, ready_timeout)
            report["after_click"] = {"rect": click_rect, **after_state}
            for shot in cfg.get("screenshots", []):
                if shot.get("when") != "after-click":
                    continue
                actual = os.path.join(out_dir, f"{shot['name']}.png")
                _capture_screenshot(client, actual)
                cmp_result = _compare_baseline(
                    root, actual, shot["baseline"], int(shot.get("max_changed_pixels", 0)), update_baselines
                )
                if not cmp_result["ok"]:
                    raise RuntimeError(f"screenshot baseline mismatch {shot['name']}: {cmp_result}")
                screenshots[shot["name"]] = {"path": os.path.relpath(actual, root), "compare": cmp_result}
        except Exception as exc:
            main_error = str(exc)
        finally:
            if client is not None:
                try:
                    client.call("Page.close", {})
                except Exception:
                    pass
                client.close()
            try:
                rc = proc.wait(timeout=close_timeout)
            except subprocess.TimeoutExpired:
                proc.terminate()
                try:
                    rc = proc.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    rc = proc.wait()
                if main_error is None:
                    main_error = "teardown-timeout"
            stdout_f.close()
            stderr_f.close()

        stdout_text = _log_tail(stdout_path)
        stderr_text = _log_tail(stderr_path)
        report["teardown"] = {
            "page_close_sent": True,
            "exit_code": rc,
            "closed_marker": "WINDOW-CLOSED" in stdout_text,
        }
        report["logs"] = {
            "stdout": os.path.relpath(stdout_path, root),
            "stderr": os.path.relpath(stderr_path, root),
            "stderr_tail": stderr_text[-1200:],
        }
        if rc != 0 or "WINDOW-CLOSED" not in stdout_text:
            main_error = main_error or f"teardown exit={rc} closed_marker={('WINDOW-CLOSED' in stdout_text)}"

        failures = []
        for kind in cfg.get("failure_injections", []):
            case = _run_failure_case(kind, binary, pkg_dir, tmp_root, env, display_info, root)
            failures.append(case)
        report["failure_injections"] = failures
        bad_cases = [case["kind"] for case in failures if not case["ok"]]
        if main_error:
            report["error"] = main_error
        if main_error or bad_cases:
            report["status"] = "failed"
            if bad_cases:
                report["failed_injections"] = bad_cases
        else:
            report["status"] = "passed"
        report["duration_seconds"] = round(time.time() - started, 3)
        _write_report(out_dir, report)
        return report, 0 if report["status"] == "passed" else 1
    finally:
        _stop_xvfb(display_info)
        if tmp_root:
            shutil.rmtree(tmp_root, ignore_errors=True)


def _run_permissions_scenario(cfg, binary, pkg_dir, tmp_root, env, root):
    """D37 cards 2-3: storage low-sensitivity silent grant, sticky deny, JSONL audit."""
    state_base = os.path.join(tmp_root, "perm-state")
    env_case = _child_env(env, None, os.path.join(root, "target", "debug"))
    env_case.pop("DISPLAY", None)
    env_case.pop("WAYLAND_DISPLAY", None)
    env_case["OMNILET_STATE_DIR"] = state_base
    app_id = cfg.get("fixture", {}).get("appId", "dev.omnilet.counter")
    app_dir = os.path.join(state_base, "apps", app_id)
    cases = []

    def read_audit(target_app_id=None):
        audit_app_dir = os.path.join(state_base, "apps", target_app_id or app_id)
        path = os.path.join(audit_app_dir, "audit.jsonl")
        if not os.path.isfile(path):
            return []
        with open(path, encoding="utf-8") as handle:
            return [json.loads(line) for line in handle if line.strip()]

    # 1. declared low-sensitivity word: silent grant + audit + proof store written
    proc = subprocess.run([binary, "--dir", pkg_dir], cwd=root, env=env_case,
                          capture_output=True, text=True, timeout=60)
    store_path = os.path.join(app_dir, "storage", "store.json")
    grants_path = os.path.join(app_dir, "grants.json")
    grants = json.load(open(grants_path, encoding="utf-8")) if os.path.isfile(grants_path) else {}
    audit = read_audit()
    store_ok = os.path.isfile(store_path) and '"probe"' in open(store_path, encoding="utf-8").read()
    allow_ok = (
        proc.returncode == 0
        and "probe=OK" in proc.stdout
        and grants.get("storage") == "allow"
        and store_ok
        and any(a.get("capability") == "storage" and a.get("decision") == "allow"
                and a.get("layer") == "silent-low" and a.get("app") == app_id for a in audit)
    )
    cases.append({
        "case": "low-sensitivity-silent-grant",
        "ok": allow_ok,
        "rc": proc.returncode,
        "grants": grants,
        "store_ok": store_ok,
        "audit_lines": len(audit),
    })

    # 2. sticky deny: pre-seeded deny keeps the call refused and does not write storage
    shutil.rmtree(state_base, ignore_errors=True)
    os.makedirs(app_dir, exist_ok=True)
    with open(grants_path, "w", encoding="utf-8") as handle:
        json.dump({"storage": "deny"}, handle)
    proc2 = subprocess.run([binary, "--dir", pkg_dir], cwd=root, env=env_case,
                           capture_output=True, text=True, timeout=60)
    audit2 = read_audit()
    store2 = os.path.isfile(store_path) and '"probe"' in open(store_path, encoding="utf-8").read()
    deny_ok = (
        proc2.returncode != 0
        and not store2
        and any(a.get("capability") == "storage" and a.get("decision") == "deny"
                and a.get("layer") == "grant" for a in audit2)
    )
    cases.append({
        "case": "sticky-deny-fails-closed",
        "ok": deny_ok,
        "rc": proc2.returncode,
        "store_written": store2,
        "audit_lines": len(audit2),
    })

    # 3/4. high-sensitivity declared word: host callback default deny, debug callback allow
    high_pkg = os.path.join(tmp_root, "high-pkg")
    os.makedirs(high_pkg, exist_ok=True)
    with open(os.path.join(high_pkg, "omnilet.manifest.json"), "w", encoding="utf-8") as handle:
        json.dump({"omniletManifestVersion": 1, "capabilities": ["storage", "camera"], "builtBy": "testlab"}, handle)
    with open(os.path.join(high_pkg, "index.html"), "w", encoding="utf-8") as handle:
        handle.write(
            "<!doctype html><html><head><style>html,body{margin:0;height:100%;background:#0a0;}"
            "#app{color:#fff;height:100%}#app span{display:block;padding:8px}</style></head>"
            "<body><div id=\"app\"><span>0</span></div><script>"
            "if(window.cefQuery){window.cefQuery({request:JSON.stringify({m:'omnilet.camera.open',a:'{}'}),"
            "onSuccess:function(){},onFailure:function(){}});}"
            "</script></body></html>\n"
        )
    with open(os.path.join(high_pkg, "manifest.json"), "w", encoding="utf-8") as handle:
        json.dump({"schemaVersion": 1, "appId": "dev.omnilet.camera-test",
                   "minEngineVersion": "0.1.0", "packageVersion": "0.1.0", "files": []}, handle)
    node = shutil.which("node", path=env.get("PATH"))
    if not node:
        raise RuntimeError("node missing from PATH (needed to sign high-sensitivity test package)")
    signed = subprocess.run([node, os.path.join(root, "scripts", "sign-package.mjs"), high_pkg],
                            cwd=root, env=env, capture_output=True, text=True, timeout=30)
    if signed.returncode != 0:
        raise RuntimeError(f"high-sensitivity fixture signing failed: {signed.stderr}")

    def run_high(forced):
        shutil.rmtree(state_base, ignore_errors=True)
        env_high = dict(env_case)
        if forced:
            env_high["OMNILET_TEST_PERMISSION_DECISION"] = forced
        else:
            env_high.pop("OMNILET_TEST_PERMISSION_DECISION", None)
        proc3 = subprocess.run([binary, "--dir", high_pkg], cwd=root, env=env_high,
                               capture_output=True, text=True, timeout=60)
        lines = read_audit("dev.omnilet.camera-test")
        cam = [a for a in lines if a.get("app") == "dev.omnilet.camera-test" and a.get("capability") == "camera"]
        return proc3, cam

    proc_deny, cam_deny = run_high(None)
    deny_default_ok = (
        proc_deny.returncode == 0
        and "probe=OK" in proc_deny.stdout
        and any(a.get("decision") == "deny" and a.get("layer") == "host-callback" for a in cam_deny)
    )
    cases.append({
        "case": "high-sensitivity-default-deny",
        "ok": deny_default_ok,
        "rc": proc_deny.returncode,
        "camera_audit": len(cam_deny),
    })
    proc_allow, cam_allow = run_high("allow")
    allow_callback_ok = (
        proc_allow.returncode == 0
        and "probe=OK" in proc_allow.stdout
        and any(a.get("decision") == "allow" and a.get("layer") == "host-callback" for a in cam_allow)
    )
    cases.append({
        "case": "host-callback-allow",
        "ok": allow_callback_ok,
        "rc": proc_allow.returncode,
        "camera_audit": len(cam_allow),
    })

    bad = [c["case"] for c in cases if not c["ok"]]
    return {
        "status": "failed" if bad else "passed",
        "permission_cases": cases,
        "failed_cases": bad,
    }


def _run_update_scenario(cfg, binary, tmp_root, env, root):
    """D37 cards 4-5: update apply/switch, dry-run, fault injection, 3-strike rollback."""
    state_dir = os.path.join(tmp_root, "update-state")
    slot = os.path.join(tmp_root, "slot")
    env_case = _child_env(env, None, os.path.join(root, "target", "debug"))
    env_case.pop("DISPLAY", None)
    env_case.pop("WAYLAND_DISPLAY", None)
    env_case["OMNILET_STATE_DIR"] = state_dir
    app_id = cfg.get("fixture", {}).get("appId", "dev.omnilet.update")
    source = cfg.get("fixture", {}).get("source", "compiler/tests/fixtures/counter")
    source_abs = source if os.path.isabs(source) else os.path.join(root, source)
    cleanup = []

    def compile_pkg(version, src):
        fixture = {"source": src, "target": "web", "mode": "dev", "appId": app_id, "packageVersion": version}
        pkg, tmp, log = _compile_fixture(root, fixture, env)
        if tmp:
            cleanup.append(tmp)
        if pkg is None:
            raise RuntimeError(f"compile {version} failed: {log}")
        return pkg

    v1_src = source_abs
    v2_src = os.path.join(tmp_root, "counter-v2-src")
    shutil.copytree(source_abs, v2_src)
    app_ts = os.path.join(v2_src, "app.ts")
    with open(app_ts, "a", encoding="utf-8") as handle:
        handle.write("\n// v2 update content change\n")
    v2 = compile_pkg("0.1.1", v2_src)
    v1 = compile_pkg("0.1.0", v1_src)

    cases = []

    def add(case, ok, **extra):
        cases.append({"case": case, "ok": bool(ok), **extra})

    def run_bin(args, extra_env=None, timeout=90):
        e = dict(env_case)
        if extra_env:
            e.update(extra_env)
        return subprocess.run([binary, *args], cwd=root, env=e, capture_output=True, text=True, timeout=timeout)

    def status():
        proc = run_bin(["--dir", slot, "--status"])
        try:
            return proc.returncode, json.loads(proc.stdout)
        except Exception:
            return proc.returncode, {"raw": proc.stdout, "stderr": proc.stderr}

    def launch_ok():
        proc = run_bin(["--dir", slot], timeout=90)
        return proc.returncode == 0 and "probe=OK" in proc.stdout, proc.returncode

    # 0. initial install
    p0 = run_bin(["--dir", slot, "--update", v1])
    rc, st = status()
    ok0 = p0.returncode == 0 and rc == 0 and st.get("current") == "0.1.0"
    add("initial-install", ok0, rc=p0.returncode, state=st)

    # 1. dry-run v2: plans change, mutates nothing
    dry = run_bin(["--dir", slot, "--update", v2, "--dry-run"])
    rc, st = status()
    try:
        dry_json = json.loads(dry.stdout)
    except Exception:
        dry_json = {}
    ok_dry = (
        dry.returncode == 0
        and dry_json.get("code") == "DRY_RUN_PLANNED"
        and dry_json.get("from") == "0.1.0"
        and dry_json.get("to") == "0.1.1"
        and "main.js" in dry_json.get("changed", [])
        and st.get("current") == "0.1.0"
    )
    add("dry-run-no-mutation", ok_dry, code=dry_json.get("code"), state=st)

    # 2. fault injections: all fail with named errors, current untouched and launchable
    def fault_copy(tag):
        dst = os.path.join(tmp_root, f"cand-{tag}")
        shutil.copytree(v2, dst)
        return dst

    faults = []
    bad_hash = fault_copy("wronghash")
    with open(os.path.join(bad_hash, "index.html"), "ab") as handle:
        handle.write(b"<!-- corrupt -->")
    faults.append(("wrong-hash", ["--dir", slot, "--update", bad_hash], None, "UPDATE_BAD_HASH"))

    truncated = fault_copy("truncated")
    os.remove(os.path.join(truncated, "pages/index/index.js"))
    faults.append(("truncated-package", ["--dir", slot, "--update", truncated], None, "UPDATE_TRUNCATED"))

    bad_sig = fault_copy("badsig")
    sig_path = os.path.join(bad_sig, "manifest.sig")
    with open(sig_path, encoding="utf-8") as handle:
        sig = json.load(handle)
    sig["value"] = "A" * 86 + "=="
    with open(sig_path, "w", encoding="utf-8") as handle:
        json.dump(sig, handle)
    faults.append(("bad-signature", ["--dir", slot, "--update", bad_sig], None, "UPDATE_BAD_SIGNATURE"))

    faults.append(("storage-full", ["--dir", slot, "--update", v2], {"OMNILET_TEST_UPDATE_FAIL": "storage-full"}, "UPDATE_STORAGE_FULL"))
    faults.append(("switch-interruption", ["--dir", slot, "--update", v2], {"OMNILET_TEST_UPDATE_FAIL": "switch"}, "UPDATE_SWITCH_FAILED"))

    disable_path = os.path.join(tmp_root, "disable-list.json")
    disable_body = json.dumps({"schemaVersion": 1, "disabled": [{"appId": app_id, "version": "0.1.1"}]})
    with open(disable_path, "w", encoding="utf-8") as handle:
        handle.write(disable_body)
    node = shutil.which("node", path=env.get("PATH"))
    if not node:
        raise RuntimeError("node missing from PATH (needed to sign disable list)")
    sign_script = (
        "const c=require('crypto'),f=require('fs');"
        "const b=f.readFileSync(process.env.DL_PATH);"
        "const k=c.createPrivateKey(f.readFileSync(process.env.DL_KEY));"
        "const v=c.sign(null,b,k).toString('base64');"
        "f.writeFileSync(process.env.DL_PATH+'.sig',JSON.stringify({algorithm:'ed25519',keyId:'dev-1',value:v})+'\\n');"
    )
    sign_env = dict(env)
    sign_env["DL_PATH"] = disable_path
    sign_env["DL_KEY"] = os.path.join(root, "packages", "keys", "dev-1.private.pem")
    signed = subprocess.run([node, "-e", sign_script], cwd=root, env=sign_env, capture_output=True, text=True, timeout=30)
    if signed.returncode != 0:
        raise RuntimeError(f"disable-list signing failed: {signed.stderr}")
    faults.append(("disabled-version", ["--dir", slot, "--update", v2, "--disable-list", disable_path], None, "VERSION_DISABLED"))

    for name, args, extra_env, code in faults:
        proc = run_bin(args, extra_env=extra_env)
        combined = (proc.stdout or "") + (proc.stderr or "")
        rc, st = status()
        live_ok, _ = launch_ok()
        add(name, proc.returncode != 0 and code in combined and st.get("current") == "0.1.0" and live_ok,
            rc=proc.returncode, expected=code, matched=code in combined, state=st, live_ok=live_ok)

    # 3. successful update v1 -> v2, atomic switch + previous retained
    up = run_bin(["--dir", slot, "--update", v2])
    rc, st = status()
    live_ok, _ = launch_ok()
    events_path = os.path.join(state_dir, "apps", app_id, "events.jsonl")
    events = open(events_path, encoding="utf-8").read() if os.path.isfile(events_path) else ""
    add("apply-switch", up.returncode == 0 and st.get("current") == "0.1.1" and st.get("previous") == "0.1.0"
        and live_ok and '"event":"applied"' in events,
        rc=up.returncode, state=st, live_ok=live_ok)

    # 4. supervisor 3-strike rollback on pre-ready crash, then a healthy launch resets attempts
    for i in range(3):
        crash = run_bin(["--supervise", "--dir", slot], {"OMNILET_TEST_CRASH_BEFORE_READY": "1"})
        add(f"crash-loop-attempt-{i + 1}", crash.returncode != 0, rc=crash.returncode)
    rc, st = status()
    events = open(events_path, encoding="utf-8").read() if os.path.isfile(events_path) else ""
    add("rollback-after-3", rc == 0 and st.get("current") == "0.1.0" and '"event":"rolled-back"' in events, state=st)
    healthy = run_bin(["--supervise", "--dir", slot], timeout=90)
    rc, st = status()
    add("healthy-launch-resets-attempts", healthy.returncode == 0 and st.get("current") == "0.1.0"
        and st.get("attempts") == 0 and "probe=OK" in healthy.stdout, rc=healthy.returncode, state=st)

    for path in cleanup:
        shutil.rmtree(path, ignore_errors=True)
    bad = [c["case"] for c in cases if not c["ok"]]
    return {
        "status": "failed" if bad else "passed",
        "update_cases": cases,
        "failed_cases": bad,
    }


def _run_sandbox_scenario(cfg, binary, tmp_root, env, root):
    """D2 sandbox: fail-closed network filter + path denial audit + per-appId storage."""
    state_dir = os.path.join(tmp_root, "sandbox-state")
    env_case = _child_env(env, None, os.path.join(root, "target", "debug"))
    env_case.pop("DISPLAY", None)
    env_case.pop("WAYLAND_DISPLAY", None)
    env_case["OMNILET_STATE_DIR"] = state_dir
    node = shutil.which("node", path=env.get("PATH"))
    if not node:
        raise RuntimeError("node missing from PATH (needed to sign sandbox fixture)")
    cases = []

    def make_pkg(name, app_id, secret):
        pkg = os.path.join(tmp_root, name)
        os.makedirs(pkg, exist_ok=True)
        with open(os.path.join(pkg, "omnilet.manifest.json"), "w", encoding="utf-8") as handle:
            json.dump({"omniletManifestVersion": 1, "capabilities": ["storage"], "builtBy": "testlab-sandbox"}, handle)
        html = (
            "<!doctype html><html><head><style>html,body{margin:0;height:100%;background:#0a0;}"
            "#app{color:#fff;height:100%}#app span{display:block;padding:8px}</style></head>"
            "<body><div id=\"app\"><span>0</span></div><script>"
            f"if(window.omnilet&&window.omnilet.storage){{window.omnilet.storage.set('secret',{json.dumps(secret)});}}"
            "fetch('https://evil.test/blocked').catch(function(){});"
            "var im=new Image();im.src='omnilet://app/..%2f..%2fetc/passwd';document.body.appendChild(im);"
            "</script></body></html>\n"
        )
        with open(os.path.join(pkg, "index.html"), "w", encoding="utf-8") as handle:
            handle.write(html)
        with open(os.path.join(pkg, "manifest.json"), "w", encoding="utf-8") as handle:
            json.dump({"schemaVersion": 1, "appId": app_id, "minEngineVersion": "0.1.0",
                       "packageVersion": "0.1.0", "files": []}, handle)
        signed = subprocess.run([node, os.path.join(root, "scripts", "sign-package.mjs"), pkg],
                                cwd=root, env=env, capture_output=True, text=True, timeout=30)
        if signed.returncode != 0:
            raise RuntimeError(f"sandbox fixture signing failed: {signed.stderr}")
        return pkg

    app_a, app_b = "dev.omnilet.sandbox.a", "dev.omnilet.sandbox.b"
    pkg_a = make_pkg("sandbox-a", app_a, "from-a")
    pkg_b = make_pkg("sandbox-b", app_b, "from-b")

    proc_a = subprocess.run([binary, "--dir", pkg_a], cwd=root, env=env_case,
                            capture_output=True, text=True, timeout=90)
    combined = (proc_a.stdout or "") + (proc_a.stderr or "")
    store_a = os.path.join(state_dir, "apps", app_a, "storage", "store.json")
    store_b = os.path.join(state_dir, "apps", app_b, "storage", "store.json")
    cases.append(("network-blocked-audit", proc_a.returncode == 0 and "probe=OK" in proc_a.stdout
                  and "kind=resource" in combined and f"app={app_a}" in combined
                  and "evil.test" in combined and "rule=request-filter" in combined))
    cases.append(("host-sensitive-path-audit", "kind=path" in combined
                  and "rule=host-sensitive-path" in combined and "..%2f" in combined))
    cases.append(("storage-root-a", os.path.isfile(store_a) and "from-a" in open(store_a, encoding="utf-8").read()
                  and not os.path.exists(store_b)))
    proc_b = subprocess.run([binary, "--dir", pkg_b], cwd=root, env=env_case,
                            capture_output=True, text=True, timeout=90)
    store_a_text = open(store_a, encoding="utf-8").read() if os.path.isfile(store_a) else ""
    store_b_text = open(store_b, encoding="utf-8").read() if os.path.isfile(store_b) else ""
    cases.append(("storage-isolation-a-b", proc_b.returncode == 0 and "from-b" in store_b_text
                  and "from-b" not in store_a_text and "from-a" in store_a_text))
    cases.append(("no-cross-app-storage-leak", os.path.dirname(store_a) != os.path.dirname(store_b)
                  and "secret" in store_a_text and "secret" in store_b_text))
    case_dicts = [{"case": name, "ok": bool(ok)} for name, ok in cases]
    bad = [c["case"] for c in case_dicts if not c["ok"]]
    return {
        "status": "failed" if bad else "passed",
        "sandbox_cases": case_dicts,
        "failed_cases": bad,
    }


def _run_full_release_chain(cfg, root, out_dir, env):
    """Phase 3 Task 3.3: delegate to the console full-chain orchestrator subprocess."""
    chain_out = os.path.join(out_dir, "full-chain")
    os.makedirs(chain_out, exist_ok=True)
    proc = subprocess.run(
        [sys.executable, os.path.join(root, "scripts", "console_e2e.py"), "--chain-only", "--out-dir", chain_out],
        cwd=root, env=dict(env), capture_output=True, text=True, timeout=600,
    )
    report_path = os.path.join(chain_out, "report.json")
    chain_report = {}
    if os.path.isfile(report_path):
        with open(report_path, encoding="utf-8") as handle:
            chain_report = json.load(handle)
    steps = chain_report.get("steps", {}).get("full_chain", {})
    cases = steps.get("chain_cases", [])
    ok = proc.returncode == 0 and chain_report.get("status") == "passed" and steps.get("status") == "passed"
    return {
        "status": "passed" if ok else "failed",
        "fixture": dict(cfg.get("fixture", {})),
        "chain_cases": cases,
        "full_chain": steps,
        "full_chain_report": os.path.join(chain_out, "report.json"),
        "error": None if ok else (chain_report.get("error") or proc.stderr[-1000:] or proc.stdout[-1000:]),
    }


def _write_report(out_dir, report):
    path = os.path.join(out_dir, "report.json")
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")
