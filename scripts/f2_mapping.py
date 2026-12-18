#!/usr/bin/env python3
"""F2 evidence mapping check (Phase 4 Task 4.7).

F2 means the T2 integration tier is running: permission three-tier matrix +
Worker contract tests + R1 engine consistency. F2 becomes pass only when all
three evidence sets are present and green; a blocked R1 keeps F2 open.
"""
import json
import os
import sys

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EVIDENCE = {
    "permissions_unit": "docs/plans/mvp-roadmap/evidence/phase4/f2/permissions-unit.log",
    "permissions_scenario": "docs/plans/mvp-roadmap/evidence/phase4/f2/permissions/report.json",
    "worker": "docs/plans/mvp-roadmap/evidence/phase4/f2/worker.log",
    "r1": "docs/plans/mvp-roadmap/evidence/phase5/redlines/r1.json",
}


def _check_log(path):
    if not os.path.isfile(path):
        return {"status": "missing", "ok": False}
    with open(path, encoding="utf-8", errors="ignore") as handle:
        text = handle.read()
    if "test result: ok" not in text or "FAILED" in text:
        return {"status": "fail", "ok": False}
    return {"status": "pass", "ok": True}


def _check_permissions_scenario(path):
    if not os.path.isfile(path):
        return {"status": "missing", "ok": False}
    try:
        with open(path, encoding="utf-8") as handle:
            report = json.load(handle)
    except (OSError, ValueError):
        return {"status": "fail", "ok": False, "reason": "INVALID_REPORT"}
    cases = report.get("permission_cases") or []
    ok = (
        report.get("status") == "passed"
        and not report.get("failed_cases")
        and bool(cases)
        and all(case.get("ok") for case in cases)
    )
    return {"status": "pass" if ok else "fail", "ok": ok}


def _check_r1(path):
    if not os.path.isfile(path):
        return {"status": "missing", "ok": False}
    try:
        with open(path, encoding="utf-8") as handle:
            report = json.load(handle)
    except (OSError, ValueError):
        return {"status": "fail", "ok": False, "reason": "INVALID_REPORT"}
    status = report.get("status", "fail")
    if status == "pass" and report.get("r1") == "pass":
        return {"status": "pass", "ok": True, "r1": "pass"}
    reason = None
    reasons = report.get("reasons") or []
    if reasons:
        reason = reasons[0]
    if reason is None:
        for fixture in (report.get("fixtures") or {}).values():
            for result in (fixture.get("results") or {}).values():
                if result.get("status") == "blocked" and result.get("reason"):
                    reason = result["reason"]
                    break
            if reason:
                break
    out = {"status": status, "ok": False, "r1": report.get("r1", "open")}
    if reason:
        out["reason"] = reason
    return out


def evaluate(root=ROOT):
    checks = {
        "permissions_unit": _check_log(os.path.join(root, EVIDENCE["permissions_unit"])),
        "permissions_scenario": _check_permissions_scenario(
            os.path.join(root, EVIDENCE["permissions_scenario"])),
        "worker": _check_log(os.path.join(root, EVIDENCE["worker"])),
        "r1": _check_r1(os.path.join(root, EVIDENCE["r1"])),
    }
    f2 = "pass" if all(check["ok"] for check in checks.values()) else "open"
    return {"schema_version": SCHEMA_VERSION, "f2": f2, "checks": checks}


def main():
    result = evaluate(ROOT)
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result["f2"] == "pass" else 3


if __name__ == "__main__":
    sys.exit(main())
