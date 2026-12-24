#!/usr/bin/env python3
"""Mobile E2E driver CLI and shared helpers (Phase 4 Task 4.5).

Usage: python3 scripts/testlab/mobile_e2e.py --platform android
Android delegates to `testlab run --provider android-emulator --scenario mobile-android`.
ios/unknown/missing platforms return a blocked JSON report with exit code 3.
"""
import hashlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SCENARIO_DIR = os.path.join(HERE, "scenarios")
sys.path.insert(0, HERE)

import cdp  # noqa: E402

SCHEMA_VERSION = 1

PAGE_STATE_JS = (
    "JSON.stringify({"
    "url: location.href,"
    "ready: document.readyState,"
    "texts: Array.from(document.querySelectorAll('#app span')).map(function(e){return e.textContent}),"
    "hasButton: !!document.querySelector('#app button'),"
    "state: window.__omniletState || null,"
    "bridge: !!(window.OmniLetBridge && window.OmniLetBridge.storageGet && window.OmniLetBridge.storageSet),"
    "unifiedRuntime: !!(window.OmniletRuntime && typeof window.OmniletRuntime.applyFrame === 'function')"
    "})"
)


class E2EAssertionError(RuntimeError):
    pass


def _blocked(platform, reason, detail=None):
    report = {
        "schema_version": SCHEMA_VERSION,
        "status": "blocked",
        "platform": platform,
        "reason": reason,
    }
    if detail:
        report["detail"] = detail
    return report


def parse_args(argv):
    platform = None
    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg == "--platform":
            if i + 1 >= len(argv):
                return None, "missing value for --platform"
            platform = argv[i + 1]
            i += 2
            continue
        if arg in ("-h", "--help"):
            return "help", None
        return None, "unknown argument: " + arg
    if platform is None:
        return None, "missing --platform"
    return platform, None


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    platform, err = parse_args(argv)
    if platform == "help":
        print("Usage: mobile_e2e.py --platform android|ios")
        return 0
    if err:
        print(json.dumps(_blocked(None, "MOBILE_PLATFORM_MISSING" if platform is None else "MOBILE_PLATFORM_UNSUPPORTED",
                                  err), indent=2, sort_keys=True))
        return 3
    if platform == "ios":
        from providers import apple_local
        state = apple_local.provider_state(root=ROOT, env=os.environ)
        if state.get("status") != "available":
            print(json.dumps(_blocked("ios", state.get("reason") or "APPLE_PROVIDER_UNAVAILABLE",
                                      state.get("detail")),
                             indent=2, sort_keys=True))
            return 3
        cmd = [
            sys.executable,
            os.path.join(HERE, "testlab.py"),
            "run",
            "--provider",
            "apple-local",
            "--scenario",
            "mobile-ios",
        ]
        proc = subprocess.run(cmd, cwd=ROOT, env=dict(os.environ))
        return proc.returncode
    if platform != "android":
        print(json.dumps(_blocked(platform, "MOBILE_PLATFORM_UNSUPPORTED",
                                  "unknown mobile platform: " + str(platform)),
                         indent=2, sort_keys=True))
        return 3
    cmd = [
        sys.executable,
        os.path.join(HERE, "testlab.py"),
        "run",
        "--provider",
        "android-emulator",
        "--scenario",
        "mobile-android",
    ]
    proc = subprocess.run(cmd, cwd=ROOT, env=dict(os.environ))
    return proc.returncode


def _sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def _find_tool(name, root, env):
    path = env.get("PATH", os.environ.get("PATH", ""))
    found = shutil.which(name, path=path)
    if found:
        return found
    candidate = os.path.join(root, ".pixi", "envs", "default", "bin", name)
    return candidate if os.path.isfile(candidate) else None


def build_signed_package(root, env, fixture, work_dir):
    """Compile the counter fixture, add the Worker L1 app.js hooks, re-sign with dev-1."""
    source = fixture.get("source", "compiler/tests/fixtures/counter")
    source_abs = source if os.path.isabs(source) else os.path.join(root, source)
    if not os.path.isdir(source_abs):
        raise E2EAssertionError("fixture source missing: " + source_abs)
    os.makedirs(work_dir, exist_ok=True)
    pkg = os.path.join(work_dir, "package")
    if os.path.isdir(pkg):
        shutil.rmtree(pkg)
    pnpm = _find_tool("pnpm", root, env)
    if not pnpm:
        raise E2EAssertionError("pnpm missing from PATH")
    cmd = [
        pnpm, "--dir", "compiler", "exec", "tsx", "src/cli.ts",
        "--dir", source_abs, "--out", pkg,
        "--target", fixture.get("target", "web"),
        "--mode", fixture.get("mode", "dev"),
        "--app-id", fixture.get("appId", "dev.omnilet.counter"),
        "--package-version", fixture.get("packageVersion", "0.1.0"),
    ]
    proc = subprocess.run(cmd, cwd=root, env=env, capture_output=True, text=True, timeout=180)
    if proc.returncode != 0:
        raise E2EAssertionError("compiler fixture failed: " + (proc.stderr or proc.stdout)[-1200:])
    manifest_path = os.path.join(pkg, "manifest.json")
    sig_path = os.path.join(pkg, "manifest.sig")
    if not (os.path.isfile(manifest_path) and os.path.isfile(sig_path)):
        raise E2EAssertionError("compiled fixture missing manifest.json/manifest.sig")
    worker_rel = fixture.get("workerFixture", "scripts/testlab/fixtures/engine_matrix/worker_l1.js")
    worker_path = worker_rel if os.path.isabs(worker_rel) else os.path.join(root, worker_rel)
    if not os.path.isfile(worker_path):
        raise E2EAssertionError("worker fixture missing: " + worker_path)
    worker_code = open(worker_path, encoding="utf-8").read()
    mobile_marker = str(fixture.get("mobile", "android"))
    app_js = (
        "(function () {\n"
        "  storageSet('engine_probe', 'bridge-ok');\n"
        "  var engineStorage = { before: null, after: storageGet('engine_probe') };\n"
        "  omnilet.setData('/engineStorage', engineStorage);\n"
        "  omnilet.onWorkerMessage = function (id, message) { omnilet.setData('/worker', message); };\n"
        "  omnilet.createWorker(" + json.dumps(worker_code) + ", 'L1');\n"
        "  return JSON.stringify({ mobile: " + json.dumps(mobile_marker) + ", worker: 'L1', engineStorage: engineStorage.after });\n"
        "})();\n"
    )
    with open(os.path.join(pkg, "app.js"), "w", encoding="utf-8") as handle:
        handle.write(app_js)
    node = _find_tool("node", root, env)
    if not node:
        raise E2EAssertionError("node missing from PATH")
    sign_env = dict(env)
    sign_env.setdefault("OMNILET_SIGNING_KEY", os.path.join(root, "packages", "keys", "dev-1.private.pem"))
    sign_env.setdefault("OMNILET_SIGNING_KEY_ID", "dev-1")
    signed = subprocess.run(
        [node, os.path.join(root, "scripts", "sign-package.mjs"), pkg],
        cwd=root, env=sign_env, capture_output=True, text=True, timeout=60)
    if signed.returncode != 0:
        raise E2EAssertionError("sign-package failed: " + (signed.stderr or signed.stdout)[-1200:])
    manifest = json.loads(open(manifest_path, encoding="utf-8").read())
    paths = [entry.get("path") for entry in manifest.get("files", [])]
    if "app.js" not in paths:
        raise E2EAssertionError("signed manifest does not list app.js")
    return {
        "package_dir": pkg,
        "manifest_sha256": _sha256_file(manifest_path),
        "sig_sha256": _sha256_file(sig_path),
        "app_id": manifest.get("appId"),
        "package_version": manifest.get("packageVersion"),
        "manifest_files": paths,
    }


def parse_page_state(raw):
    if raw is None:
        return None
    if isinstance(raw, dict):
        return raw
    if isinstance(raw, str):
        try:
            parsed = json.loads(raw)
        except ValueError as err:
            raise E2EAssertionError("invalid page state JSON: " + str(err))
        if isinstance(parsed, dict):
            return parsed
    raise E2EAssertionError("page state is not an object")


def assert_initial_state(state, expect):
    state = parse_page_state(state)
    if not state:
        raise E2EAssertionError("page state missing")
    origin = expect.get("origin", "https://appassets.androidplatform.net")
    if origin not in str(state.get("url", "")):
        raise E2EAssertionError("wrong page origin: " + str(state.get("url")))
    if state.get("ready") != "complete":
        raise E2EAssertionError("page not complete: " + str(state.get("ready")))
    if not state.get("hasButton"):
        raise E2EAssertionError("missing #app button")
    if state.get("texts") != expect["initial_texts"]:
        raise E2EAssertionError(
            "initial state mismatch: expected %r got %r" % (expect["initial_texts"], state.get("texts")))
    if not state.get("bridge"):
        raise E2EAssertionError("OmniLetBridge storage methods missing")
    if not state.get("unifiedRuntime"):
        raise E2EAssertionError("OmniletRuntime view helper missing")
    return True


def assert_tapped_state(state, expect):
    state = parse_page_state(state)
    if not state:
        raise E2EAssertionError("page state missing after tap")
    if state.get("texts") != expect["tapped_texts"]:
        raise E2EAssertionError(
            "tapped state mismatch: expected %r got %r" % (expect["tapped_texts"], state.get("texts")))
    return True


def assert_storage_value(actual, expected):
    if actual != expected:
        raise E2EAssertionError("storage value mismatch: expected %r got %r" % (expected, actual))
    return True


def lifecycle_markers(logcat):
    text = logcat or ""
    return {
        "ready": "event kind=1" in text,
        "foreground": "event kind=2 msg=foreground" in text,
        "background": "event kind=3 msg=background" in text,
        "destroyed": "event kind=4 msg=destroyed" in text,
    }


def assert_lifecycle(logcat, required=("foreground", "background", "destroyed")):
    markers = lifecycle_markers(logcat)
    missing = [name for name in required if not markers.get(name)]
    if missing:
        raise E2EAssertionError("missing lifecycle markers: " + ", ".join(missing))
    return True


def worker_state_ok(state, expected_sum=3):
    state = parse_page_state(state) or {}
    inner = state.get("state") or {}
    if not isinstance(inner, dict):
        return False
    worker = inner.get("worker")
    return isinstance(worker, dict) and worker.get("sum") == expected_sum


def assert_worker_marker(state, logcat, expected_sum=3):
    if not worker_state_ok(state, expected_sum):
        raise E2EAssertionError("worker L1 state missing or wrong sum")
    text = logcat or ""
    if "event kind=6" not in text or "/worker" not in text:
        raise E2EAssertionError("worker L1 frame marker missing from logcat")
    if not re.search(r'"sum"\s*:\s*%d' % expected_sum, text):
        raise E2EAssertionError("worker L1 sum marker missing from logcat")
    return True


def assert_engine_storage_marker(state, expected="bridge-ok"):
    state = parse_page_state(state) or {}
    inner = state.get("state") or {}
    marker = inner.get("engineStorage") if isinstance(inner, dict) else None
    if not isinstance(marker, dict) or marker.get("after") != expected:
        raise E2EAssertionError("engine storage bridge marker mismatch")
    return True


def _free_port():
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.bind(("127.0.0.1", 0))
    port = sock.getsockname()[1]
    sock.close()
    return port


def _http_json(url, timeout=2.0):
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    with opener.open(url, timeout=timeout) as response:
        return json.loads(response.read().decode("utf-8"))


def _webview_pid(adb, env, package="dev.omnilet.demo", timeout=20):
    deadline = time.time() + timeout
    while time.time() < deadline:
        proc = subprocess.run(
            [adb, "shell", "pidof", package], env=env, capture_output=True, text=True, timeout=10)
        tokens = [token for token in (proc.stdout or "").split() if token.isdigit()]
        if proc.returncode == 0 and tokens:
            return tokens[0]
        time.sleep(0.3)
    return None


def _socket_names(adb, env):
    proc = subprocess.run(
        [adb, "shell", "cat", "/proc/net/unix"], env=env, capture_output=True, text=True, timeout=10)
    return re.findall(r"webview_devtools_remote_\d+", proc.stdout or "")


def connect_webview(adb, env, package="dev.omnilet.demo", timeout=30):
    pid = _webview_pid(adb, env, package, timeout)
    if not pid:
        raise E2EAssertionError("webview process not found for " + package)
    port = _free_port()
    candidates = ["webview_devtools_remote_" + pid]
    forwarded = False
    for name in candidates:
        proc = subprocess.run(
            [adb, "forward", "tcp:%d" % port, "localabstract:" + name],
            env=env, capture_output=True, text=True, timeout=10)
        if proc.returncode == 0:
            forwarded = True
            break
    if not forwarded:
        for name in _socket_names(adb, env):
            proc = subprocess.run(
                [adb, "forward", "tcp:%d" % port, "localabstract:" + name],
                env=env, capture_output=True, text=True, timeout=10)
            if proc.returncode == 0:
                forwarded = True
                break
    if not forwarded:
        raise E2EAssertionError("adb forward to webview devtools failed")
    deadline = time.time() + timeout
    last_error = None
    while time.time() < deadline:
        for endpoint in ("/json", "/json/list"):
            try:
                targets = _http_json("http://127.0.0.1:%d%s" % (port, endpoint))
            except Exception as err:  # noqa: BLE001 - polling transient errors
                last_error = str(err)
                continue
            if not isinstance(targets, list):
                continue
            for target in targets:
                if isinstance(target, dict) and target.get("type") == "page":
                    ws_url = target.get("webSocketDebuggerUrl")
                    if ws_url:
                        ws_url = ws_url.replace("://localhost", "://127.0.0.1")
                        return cdp.CdpClient(ws_url, timeout=15)
        time.sleep(0.3)
    raise E2EAssertionError("CDP page not ready: " + str(last_error))


def read_page_state(client):
    return parse_page_state(client.evaluate(PAGE_STATE_JS))


def button_center(client, selector="#app button"):
    expr = (
        "(()=>{var b=document.querySelector(%s);if(!b)return 'null';"
        "var r=b.getBoundingClientRect();"
        "return JSON.stringify({x:r.left+r.width/2,y:r.top+r.height/2,width:r.width,height:r.height});})()"
        % json.dumps(selector)
    )
    raw = client.evaluate(expr)
    if not raw or raw == "null":
        raise E2EAssertionError("tap target missing: " + selector)
    return json.loads(raw)


def tap_button(client, selector="#app button"):
    rect = button_center(client, selector)
    for event_type in ("mousePressed", "mouseReleased"):
        client.call(
            "Input.dispatchMouseEvent",
            {"type": event_type, "x": rect["x"], "y": rect["y"], "button": "left", "clickCount": 1},
        )
    return rect


def _storage_result(raw):
    if isinstance(raw, dict):
        return raw
    if isinstance(raw, str):
        try:
            return json.loads(raw)
        except ValueError as err:
            raise E2EAssertionError("invalid storage result: " + str(err))
    raise E2EAssertionError("storage result missing")


def storage_write_read(client, key, value):
    script = (
        "(async function(){try{"
        "if(!window.omnilet||!window.omnilet.storage) return JSON.stringify({ok:false,error:'no bridge storage'});"
        "await window.omnilet.storage.set(%s,%s);"
        "var v=await new Promise(function(resolve){window.omnilet.storage.get(%s,function(x){resolve(x);});});"
        "return JSON.stringify({ok:true,value:v});"
        "}catch(e){return JSON.stringify({ok:false,error:String(e)});}})()"
        % (json.dumps(key), json.dumps(value), json.dumps(key))
    )
    result = _storage_result(client.evaluate(script))
    if not result.get("ok"):
        raise E2EAssertionError("storage write/read failed: " + str(result.get("error")))
    return result.get("value")


def storage_read(client, key):
    script = (
        "(async function(){try{"
        "if(!window.omnilet||!window.omnilet.storage) return JSON.stringify({ok:false,error:'no bridge storage'});"
        "var v=await new Promise(function(resolve){window.omnilet.storage.get(%s,function(x){resolve(x);});});"
        "return JSON.stringify({ok:true,value:v});"
        "}catch(e){return JSON.stringify({ok:false,error:String(e)});}})()"
        % json.dumps(key)
    )
    result = _storage_result(client.evaluate(script))
    if not result.get("ok"):
        raise E2EAssertionError("storage read failed: " + str(result.get("error")))
    return result.get("value")


def take_screenshot(adb, env, path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    proc = subprocess.run(
        [adb, "exec-out", "screencap", "-p"], env=env, capture_output=True, timeout=30)
    if proc.returncode != 0 or not proc.stdout:
        raise E2EAssertionError("screenshot failed")
    with open(path, "wb") as handle:
        handle.write(proc.stdout)
    return path


if __name__ == "__main__":
    sys.exit(main())
