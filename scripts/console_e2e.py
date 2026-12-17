#!/usr/bin/env python3
"""Phase 3 console E2E orchestrator: isolated PostgreSQL + signer + CDN + console.

Modes:
  default            run Playwright UI/API suite and full release chain
  --playwright-only  run only the Playwright console suite
  --chain-only       run only the console -> CDN -> container full chain
"""
import argparse
import json
import os
import secrets
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CONSOLE = os.path.join(ROOT, "console")
KEYS = os.path.join(ROOT, "packages", "keys")
OPEN_TIMEOUT = 60


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def wait_port(port, timeout=20):
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.5):
                return
        except OSError:
            time.sleep(0.1)
    raise RuntimeError(f"port {port} did not open within {timeout}s")


_OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def http_json(url, method="GET", body=None, headers=None, timeout=10):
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


def wait_health(url, timeout=OPEN_TIMEOUT):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        try:
            status, body, _ = http_json(url, timeout=2)
            if status == 200:
                return
            last = (status, body)
        except Exception as exc:  # noqa: BLE001 - poll loop
            last = str(exc)
        time.sleep(0.2)
    raise RuntimeError(f"{url} did not become healthy: {last}")


class Stack:
    def __init__(self, work_dir, build_ui):
        self.work = work_dir
        self.build_ui = build_ui
        self.procs = []
        self.pg_dir = None
        self.pg_data = None
        self.urls = {}
        self.accounts = {}
        self.signer_token = secrets.token_urlsafe(24)
        self.object_dir = os.path.join(work_dir, "objects")
        os.makedirs(self.object_dir, exist_ok=True)

    def log(self, name):
        return os.path.join(self.work, f"{name}.log")

    def spawn(self, name, cmd, env=None, cwd=ROOT):
        log_path = self.log(name)
        handle = open(log_path, "w", encoding="utf-8")
        proc = subprocess.Popen(cmd, cwd=cwd, env=env, stdout=handle, stderr=subprocess.STDOUT)
        self.procs.append((name, proc, handle, log_path))
        return proc

    def start_postgres(self):
        self.pg_dir = os.path.join(self.work, "pg")
        os.makedirs(self.pg_dir, exist_ok=True)
        self.pg_data = os.path.join(self.pg_dir, "data")
        sock = os.path.join(self.pg_dir, "sock")
        os.makedirs(sock)
        port = free_port()
        env = dict(os.environ, LC_ALL="C", LANG="C")
        subprocess.run(
            ["initdb", "-D", self.pg_data, "-A", "trust", "-U", "postgres", "--no-locale", "--encoding=UTF8"],
            check=True, capture_output=True, text=True, env=env,
        )
        subprocess.run(
            ["pg_ctl", "-D", self.pg_data, "-l", os.path.join(self.pg_dir, "pg.log"),
             "-o", f"-p {port} -h 127.0.0.1 -k {sock}", "-w", "start"],
            check=True, capture_output=True, text=True, env=env,
        )
        subprocess.run(
            ["createdb", "-h", "127.0.0.1", "-p", str(port), "-U", "postgres", "console_test"],
            check=True, capture_output=True, text=True, env=env,
        )
        self.urls["postgres"] = f"postgres://postgres@127.0.0.1:{port}/console_test"

    def create_users(self):
        for username, role in [("admin", "admin"), ("operator", "operator"), ("reviewer", "reviewer")]:
            password = secrets.token_urlsafe(18)
            env = dict(
                os.environ,
                DATABASE_URL=self.urls["postgres"],
                OMNILET_USER_PASSWORD=password,
            )
            proc = subprocess.run(
                ["pnpm", "--dir", "console", "exec", "tsx", "src/backend/cli.ts", "create-user", username, role],
                cwd=ROOT, env=env, capture_output=True, text=True, timeout=60,
            )
            if proc.returncode != 0:
                raise RuntimeError(f"create-user {username} failed: {proc.stderr or proc.stdout}")
            self.accounts[username] = {"username": username, "password": password, "role": role}

    def start_services(self):
        signer_port = free_port()
        signer_env = dict(
            os.environ,
            OMNILET_SIGNER_KEY_PATH=os.path.join(KEYS, "dev-1.private.pem"),
            OMNILET_SIGNER_KEY_ID="dev-1",
            OMNILET_SIGNER_TOKEN=self.signer_token,
            OMNILET_SIGNER_PORT=str(signer_port),
        )
        self.spawn("signer", ["pnpm", "--dir", "console", "exec", "tsx", "src/backend/signer-service.ts"], signer_env)
        self.urls["signer"] = f"http://127.0.0.1:{signer_port}"
        wait_health(f"{self.urls['signer']}/healthz")

        cdn_port = free_port()
        self.spawn(
            "cdn",
            ["node", os.path.join(ROOT, "scripts", "cdn-server.mjs"), "--root", self.object_dir, "--port", str(cdn_port)],
        )
        self.urls["cdn"] = f"http://127.0.0.1:{cdn_port}"
        wait_port(cdn_port)

        if self.build_ui:
            build = subprocess.run(
                ["pnpm", "--dir", "console", "build"], cwd=ROOT, capture_output=True, text=True, timeout=180
            )
            if build.returncode != 0:
                raise RuntimeError(f"console UI build failed: {build.stderr or build.stdout}")
        console_port = free_port()
        public_b64 = open(os.path.join(KEYS, "dev-1.public.b64"), encoding="utf-8").read().strip()
        console_env = dict(
            os.environ,
            DATABASE_URL=self.urls["postgres"],
            CONSOLE_PORT=str(console_port),
            OMNILET_STATIC_DIR=os.path.join(CONSOLE, "dist"),
            OMNILET_SIGNER_URL=self.urls["signer"],
            OMNILET_SIGNER_TOKEN=self.signer_token,
            OMNILET_SIGNER_KEY_ID="dev-1",
            OMNILET_SIGNER_PUBLIC_KEY_B64=public_b64,
            OMNILET_OBJECT_STORE_DIR=self.object_dir,
            OMNILET_CDN_BASE_URL=self.urls["cdn"],
        )
        self.spawn("console", ["pnpm", "--dir", "console", "exec", "tsx", "src/backend/server.ts"], console_env)
        self.urls["console"] = f"http://127.0.0.1:{console_port}"
        wait_health(f"{self.urls['console']}/healthz")

    def run_playwright(self, out_dir, update_snapshots=False):
        env = dict(
            os.environ,
            CONSOLE_BASE_URL=self.urls["console"],
            CONSOLE_OPERATOR_USERNAME=self.accounts["operator"]["username"],
            CONSOLE_OPERATOR_PASSWORD=self.accounts["operator"]["password"],
            CONSOLE_REVIEWER_USERNAME=self.accounts["reviewer"]["username"],
            CONSOLE_REVIEWER_PASSWORD=self.accounts["reviewer"]["password"],
            CONSOLE_ADMIN_USERNAME=self.accounts["admin"]["username"],
            CONSOLE_ADMIN_PASSWORD=self.accounts["admin"]["password"],
        )
        cmd = ["pnpm", "--dir", "console", "exec", "playwright", "test", "--config", "playwright.config.cts"]
        if update_snapshots:
            cmd.append("--update-snapshots")
        proc = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=300)
        log_path = os.path.join(out_dir, "playwright.log")
        with open(log_path, "w", encoding="utf-8") as handle:
            handle.write(proc.stdout)
            handle.write(proc.stderr)
        if proc.returncode != 0:
            print(proc.stdout[-4000:])
            print(proc.stderr[-2000:], file=sys.stderr)
            raise RuntimeError(f"playwright failed rc={proc.returncode}; log={log_path}")
        return {"status": "passed", "log": log_path}

    def dump_logs(self):
        for name, _proc, handle, path in self.procs:
            try:
                handle.flush()
            except Exception:  # noqa: BLE001
                pass
            if os.path.exists(path):
                print(f"--- {name}.log ---", file=sys.stderr)
                with open(path, encoding="utf-8", errors="ignore") as f:
                    print(f.read()[-2000:], file=sys.stderr)

    def stop(self):
        for _name, proc, handle, _path in reversed(self.procs):
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
            handle.close()
        if self.pg_data:
            subprocess.run(
                ["pg_ctl", "-D", self.pg_data, "stop", "-m", "immediate", "-w"],
                capture_output=True, text=True, env=dict(os.environ, LC_ALL="C", LANG="C"),
            )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-dir")
    parser.add_argument("--playwright-only", action="store_true")
    parser.add_argument("--chain-only", action="store_true")
    parser.add_argument("--update-snapshots", action="store_true")
    args = parser.parse_args()
    if args.playwright_only and args.chain_only:
        parser.error("choose one mode")
    out_dir = args.out_dir or tempfile.mkdtemp(prefix="omnilet-console-e2e-out-")
    os.makedirs(out_dir, exist_ok=True)
    work_parent = "/tmp/opencode" if os.path.isdir("/tmp/opencode") else None
    work_dir = tempfile.mkdtemp(prefix="omnilet-console-e2e-", dir=work_parent)
    report = {"status": "failed", "steps": {}}
    stack = Stack(work_dir, build_ui=not args.chain_only)
    try:
        stack.start_postgres()
        stack.create_users()
        stack.start_services()
        if not args.chain_only:
            report["steps"]["playwright"] = stack.run_playwright(out_dir, update_snapshots=args.update_snapshots)
        if not args.playwright_only:
            import console_chain
            chain_result = console_chain.run_chain(stack, out_dir)
            report["steps"]["full_chain"] = chain_result
            if chain_result.get("status") != "passed":
                raise RuntimeError(f"full release chain failed: {chain_result.get('error')}")
        report["status"] = "passed"
        return_code = 0
    except Exception as exc:  # noqa: BLE001
        report["error"] = str(exc)
        stack.dump_logs()
        return_code = 1
    finally:
        stack.stop()
        shutil.rmtree(work_dir, ignore_errors=True)
        with open(os.path.join(out_dir, "report.json"), "w", encoding="utf-8") as handle:
            json.dump(report, handle, indent=2)
        print(json.dumps(report))
    return return_code


if __name__ == "__main__":
    sys.exit(main())
