#!/usr/bin/env python3
"""R1 engine-consistency runner (Phase 4 Task 4.7).

Runs the shared fixtures through rquickjs, V8, and JSC via
`omnilet-engine-runner` and compares canonical JSON outputs. On Linux, JSC
runs through the host JavaScriptCore C API (D49, engine semantics only); a
missing engine records blocked exit 3 and keeps R1 open.
"""
import argparse
import json
import os
import subprocess
import sys

SCHEMA_VERSION = 1
ENGINES = ["rquickjs", "v8", "jsc"]
FIXTURES = [
    ("business_api.js", "expected.json"),
    ("worker_l1.js", "expected_worker.json"),
]
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_FIXTURES_DIR = os.path.join(ROOT, "scripts", "testlab", "fixtures", "engine_matrix")


def canonical_json(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def resolve_runner(explicit):
    if explicit:
        return explicit if os.access(explicit, os.X_OK) else None
    env_runner = os.environ.get("OMNILET_ENGINE_RUNNER")
    if env_runner:
        return env_runner if os.access(env_runner, os.X_OK) else None
    binary = os.path.join(ROOT, "target", "debug", "omnilet-engine-runner")
    if os.access(binary, os.X_OK):
        return binary
    build = subprocess.run(
        ["cargo", "build", "-p", "omnilet-engine-runner"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if build.returncode == 0 and os.access(binary, os.X_OK):
        return binary
    return None


def run_engine(runner, engine, script_path):
    try:
        proc = subprocess.run(
            [runner, "--engine", engine, "--script", script_path],
            cwd=ROOT, capture_output=True, text=True, timeout=60,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return {"status": "error", "reason": "ENGINE_RUN_FAILED", "detail": str(exc)}
    stdout = (proc.stdout or "").strip()
    if proc.returncode == 0:
        try:
            value = json.loads(stdout)
        except (ValueError, TypeError) as exc:
            return {
                "status": "error",
                "reason": "ENGINE_OUTPUT_INVALID",
                "detail": f"{exc}: {stdout[:200]}",
            }
        return {"status": "ok", "output": canonical_json(value)}
    try:
        payload = json.loads(stdout)
    except (ValueError, TypeError):
        payload = {}
    if proc.returncode == 3:
        reason = payload.get("reason") if isinstance(payload, dict) else None
        return {"status": "blocked", "reason": reason or "ENGINE_UNAVAILABLE"}
    reason = payload.get("reason") if isinstance(payload, dict) else None
    detail = (proc.stderr or stdout or "").strip()[:300]
    return {
        "status": "error",
        "reason": reason or "ENGINE_EVAL_FAILED",
        "returncode": proc.returncode,
        "detail": detail,
    }


def inject_planted_bad(engine_results, planted_bad):
    if not planted_bad or planted_bad.get("fixture"):
        return planted_bad
    for fixture_name, results in engine_results.items():
        for engine in ENGINES:
            result = results.get(engine)
            if result and result.get("status") == "ok":
                value = json.loads(result["output"])
                if isinstance(value, dict):
                    value["planted_bad"] = True
                else:
                    value = {"planted_bad": value}
                result["output"] = canonical_json(value)
                result["planted_bad"] = True
                return {"engine": engine, "fixture": fixture_name}
    return planted_bad


def evaluate(runner, fixtures_dir, planted_bad=False):
    if runner is None:
        return {
            "schema_version": SCHEMA_VERSION,
            "status": "blocked",
            "r1": "open",
            "engines": ENGINES,
            "planted_bad": None,
            "fixtures": {},
            "reasons": ["ENGINE_RUNNER_UNAVAILABLE"],
        }
    raw_results = {}
    expected_by_fixture = {}
    for script_name, expected_name in FIXTURES:
        script_path = os.path.join(fixtures_dir, script_name)
        expected_path = os.path.join(fixtures_dir, expected_name)
        with open(expected_path, encoding="utf-8") as handle:
            expected_by_fixture[script_name] = canonical_json(json.load(handle))
        raw_results[script_name] = {
            engine: run_engine(runner, engine, script_path) for engine in ENGINES
        }
    planted = {"fixture": None} if planted_bad else None
    if planted_bad:
        planted = inject_planted_bad(raw_results, planted)
    fixtures = {}
    any_error = False
    any_mismatch = False
    reasons = []
    for script_name, _expected_name in FIXTURES:
        expected = expected_by_fixture[script_name]
        results = raw_results[script_name]
        diff = []
        outputs = []
        for engine in ENGINES:
            result = results[engine]
            status = result["status"]
            if status == "ok":
                result["matches_expected"] = result["output"] == expected
                outputs.append(result["output"])
                if not result["matches_expected"]:
                    diff.append({
                        "engine": engine,
                        "output": result["output"],
                        "expected": expected,
                    })
                    any_mismatch = True
            elif status == "blocked":
                reasons.append(result.get("reason", "ENGINE_UNAVAILABLE"))
            else:
                reasons.append(result.get("reason", "ENGINE_EVAL_FAILED"))
                any_error = True
        if len(set(outputs)) > 1:
            any_mismatch = True
            if not diff:
                diff = [{"engine": e, "output": results[e]["output"], "expected": expected}
                        for e in ENGINES if results[e]["status"] == "ok"]
        equal = bool(outputs) and not diff and len(set(outputs)) == 1
        fixtures[script_name] = {
            "expected": expected,
            "results": results,
            "diff": diff,
            "equal": equal,
        }
    if any_error or any_mismatch:
        status, r1, code = "fail", "open", 1
    elif any(results["status"] == "blocked"
             for fixture in fixtures.values()
             for results in fixture["results"].values()):
        status, r1, code = "blocked", "open", 3
    else:
        status, r1, code = "pass", "pass", 0
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": status,
        "r1": r1,
        "engines": ENGINES,
        "planted_bad": planted if planted and planted.get("fixture") else None,
        "fixtures": fixtures,
        "reasons": sorted(set(reasons)),
    }
    return payload, code


def main(argv=None):
    parser = argparse.ArgumentParser(description="R1 engine consistency check")
    parser.add_argument("--runner", help="path to omnilet-engine-runner")
    parser.add_argument("--fixtures-dir", default=DEFAULT_FIXTURES_DIR)
    parser.add_argument("--planted-bad", action="store_true",
                        help="inject a divergent output; must make the check fail")
    parser.add_argument("--out", help="write the JSON report to this path")
    args = parser.parse_args(argv)
    runner = resolve_runner(args.runner)
    outcome = evaluate(runner, args.fixtures_dir, planted_bad=args.planted_bad)
    if isinstance(outcome, dict):
        payload, code = outcome, 3
    else:
        payload, code = outcome
    text = json.dumps(payload, indent=2, sort_keys=True)
    print(text)
    if args.out:
        parent = os.path.dirname(os.path.abspath(args.out))
        os.makedirs(parent, exist_ok=True)
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
    return code


if __name__ == "__main__":
    sys.exit(main())
