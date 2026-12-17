#!/usr/bin/env python3
"""Task 3.3 full release chain: console -> object store/CDN -> container update -> probe -> rollback."""
import base64
import json
import os
import shutil
import subprocess
import urllib.error
import urllib.request


_OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def http_json(url, method="GET", body=None, headers=None, timeout=15):
    data = None if body is None else json.dumps(body).encode("utf-8")
    req_headers = dict(headers or {})
    if data is not None:
        req_headers.setdefault("content-type", "application/json")
    request = urllib.request.Request(url, data=data, headers=req_headers, method=method)
    try:
        with _OPENER.open(request, timeout=timeout) as response:
            raw = response.read().decode("utf-8")
            return response.status, json.loads(raw) if raw else None, response.headers
    except urllib.error.HTTPError as exc:
        raw = exc.read().decode("utf-8")
        try:
            parsed = json.loads(raw) if raw else None
        except json.JSONDecodeError:
            parsed = raw
        return exc.code, parsed, exc.headers


def _login(base, username, password):
    status, body, headers = http_json(
        f"{base}/api/auth/login", method="POST", body={"username": username, "password": password}
    )
    if status != 200:
        raise RuntimeError(f"login {username} failed: {status} {body}")
    set_cookie = headers.get("Set-Cookie") or (headers.get_all("Set-Cookie") or [""])[0]
    cookie = set_cookie.split(";", 1)[0]
    return {"cookie": cookie, "csrf": body["csrfToken"]}


def _api(base, actor, method, path, body=None):
    headers = {"cookie": actor["cookie"]}
    if method not in ("GET", "HEAD"):
        headers["x-csrf-token"] = actor["csrf"]
    return http_json(base + path, method=method, body=body, headers=headers)


def _package_files(pkg_dir):
    files = []
    for root, _dirs, names in os.walk(pkg_dir):
        for name in sorted(names):
            if name in ("manifest.json", "manifest.sig"):
                continue
            abs_path = os.path.join(root, name)
            rel = os.path.relpath(abs_path, pkg_dir).replace(os.sep, "/")
            with open(abs_path, "rb") as handle:
                files.append({"path": rel, "contentBase64": base64.b64encode(handle.read()).decode("ascii")})
    return sorted(files, key=lambda item: item["path"])


def _compile(root, source, out_dir, app_id, version):
    proc = subprocess.run(
        [
            "pnpm", "--dir", "compiler", "exec", "tsx", "src/cli.ts",
            "--dir", source, "--out", out_dir, "--target", "web", "--mode", "dev",
            "--app-id", app_id, "--package-version", version,
        ],
        cwd=root, capture_output=True, text=True, timeout=180,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"compile {version} failed: {proc.stderr or proc.stdout}")


def _container_env(root, state_dir):
    env = dict(os.environ)
    lib = os.path.join(root, "target", "debug")
    env["LD_LIBRARY_PATH"] = lib + (":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else "")
    env["OMNILET_STATE_DIR"] = state_dir
    env.pop("DISPLAY", None)
    env.pop("WAYLAND_DISPLAY", None)
    return env


def _run_container(root, binary, args, env, timeout=90):
    return subprocess.run([binary, *args], cwd=root, env=env, capture_output=True, text=True, timeout=timeout)


def run_chain(stack, out_dir):
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    base = stack.urls["console"]
    cases = []
    report = {"status": "failed", "chain_cases": cases}

    def record(name, ok, detail=None):
        entry = {"case": name, "ok": bool(ok)}
        if detail is not None:
            entry["detail"] = detail
        cases.append(entry)
        if not ok:
            raise RuntimeError(f"{name}: {detail}")

    try:
        binary = os.environ.get("OMNILET_CONTAINER_BIN") or os.path.join(
            root, "target", "debug", "omnilet-container"
        )
        build = subprocess.run(
            ["cargo", "build", "-p", "omnilet-container"], cwd=root, capture_output=True, text=True, timeout=600
        )
        record("container-build", build.returncode == 0, (build.stderr or build.stdout)[-500:])

        app_id = "dev.omnilet.fullchain"
        work = stack.work
        pkg_v1 = os.path.join(work, "pkg-v1")
        pkg_v2 = os.path.join(work, "pkg-v2")
        src_v2 = os.path.join(work, "counter-v2-src")
        shutil.copytree(os.path.join(root, "compiler", "tests", "fixtures", "counter"), src_v2)
        with open(os.path.join(src_v2, "app.ts"), "a", encoding="utf-8") as handle:
            handle.write("\n// v2 update content change\n")
        _compile(root, os.path.join(root, "compiler", "tests", "fixtures", "counter"), pkg_v1, app_id, "0.1.0")
        record("compile-v1", os.path.isfile(os.path.join(pkg_v1, "index.html")))
        _compile(root, src_v2, pkg_v2, app_id, "0.1.1")
        record("compile-v2", os.path.isfile(os.path.join(pkg_v2, "index.html")))

        operator = _login(base, stack.accounts["operator"]["username"], stack.accounts["operator"]["password"])
        reviewer = _login(base, stack.accounts["reviewer"]["username"], stack.accounts["reviewer"]["password"])

        def create_release(version, pkg_dir):
            if version == "0.1.0":
                status, body, _ = _api(base, operator, "POST", "/api/apps", {"appId": app_id, "name": "Full Chain App"})
                record("console-app-create", status == 201, body if status != 201 else None)
            files = _package_files(pkg_dir)
            status, body, _ = _api(
                base, operator, "POST", f"/api/apps/{app_id}/versions",
                {"packageVersion": version, "files": files},
            )
            record(f"console-upload-{version}", status == 201, body if status != 201 else None)
            status, body, _ = _api(base, operator, "POST", f"/api/apps/{app_id}/versions/{version}/submit")
            record(f"console-submit-{version}", status == 200, body if status != 200 else None)
            review_id = body["reviewId"]
            status, body, _ = _api(base, reviewer, "POST", f"/api/reviews/{review_id}/approve")
            record(f"console-approve-{version}", status == 200, body if status != 200 else None)
            status, body, _ = _api(
                base, operator, "POST", f"/api/apps/{app_id}/versions/{version}/publish", {"channel": "stable"}
            )
            record(f"console-publish-{version}", status == 200, body if status != 200 else None)

        create_release("0.1.0", pkg_v1)
        status, body, _ = _api(base, operator, "GET", f"/api/apps/{app_id}/release?deviceId=chain-device")
        record("release-select-0.1.0", status == 200 and body.get("version") == "0.1.0", body)
        url_v1 = body["packageBaseUrl"]

        state_dir = os.path.join(work, "chain-state")
        slot = os.path.join(work, "chain-slot")
        env = _container_env(root, state_dir)

        def update(version, url, label):
            proc = _run_container(root, binary, ["--dir", slot, "--update-url", url], env)
            combined = (proc.stdout or "") + (proc.stderr or "")
            record(label, proc.returncode == 0 and f'"to": "{version}"' in proc.stdout, combined[-400:])

        def status_current(expected):
            proc = _run_container(root, binary, ["--dir", slot, "--status"], env)
            parsed = {}
            try:
                parsed = json.loads(proc.stdout)
            except Exception:  # noqa: BLE001
                parsed = {"raw": proc.stdout}
            return proc.returncode == 0 and parsed.get("current") == expected, parsed

        def launch_probe(label):
            proc = _run_container(root, binary, ["--dir", slot], env)
            combined = (proc.stdout or "") + (proc.stderr or "")
            record(label, proc.returncode == 0 and "probe=OK" in combined, combined[-400:])

        update("0.1.0", url_v1, "container-update-v1")
        ok, st = status_current("0.1.0")
        record("container-state-v1", ok, st)
        launch_probe("container-launch-probe-v1")

        create_release("0.1.1", pkg_v2)
        status, body, _ = _api(base, operator, "GET", f"/api/apps/{app_id}/release?deviceId=chain-device")
        record("release-select-0.1.1", status == 200 and body.get("version") == "0.1.1", body)
        url_v2 = body["packageBaseUrl"]
        update("0.1.1", url_v2, "container-update-v2")
        ok, st = status_current("0.1.1")
        record("container-state-v2", ok, st)
        launch_probe("container-launch-probe-v2")

        status, body, _ = _api(base, operator, "POST", f"/api/apps/{app_id}/rollback")
        record("console-rollback", status == 200 and body.get("version") == "0.1.0", body if status != 200 else None)
        status, body, _ = _api(base, operator, "GET", f"/api/apps/{app_id}/release?deviceId=chain-device")
        record("release-select-after-rollback", status == 200 and body.get("version") == "0.1.0", body)
        update("0.1.0", body["packageBaseUrl"], "container-update-after-rollback")
        ok, st = status_current("0.1.0")
        record("container-state-after-rollback", ok, st)
        launch_probe("container-launch-probe-after-rollback")
        report["status"] = "passed"
    except Exception as exc:  # noqa: BLE001 - report failed chain with cases
        report["error"] = str(exc)
        report["failed_cases"] = [c["case"] for c in cases if not c["ok"]]
    try:
        with open(os.path.join(out_dir, "full_chain.json"), "w", encoding="utf-8") as handle:
            json.dump(report, handle, indent=2)
    except OSError:
        pass
    return report
