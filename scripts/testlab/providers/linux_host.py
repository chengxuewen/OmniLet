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
    "cdp": "direct-websocket",
    "debug_port_loopback": True,
    "headless_fallback": True,
    "screenshot_baseline": True,
    "permission_contract": True,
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


def _write_report(out_dir, report):
    path = os.path.join(out_dir, "report.json")
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")
