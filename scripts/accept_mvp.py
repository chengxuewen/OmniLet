#!/usr/bin/env python3
"""MVP acceptance evidence manifest checker (Phase 5 Task 5.3).

Validates exactly the 21 stable checklist ids against the evidence manifest,
requires existing evidence paths inside the root for pass entries, requires a
non-empty note for unverified/blocked entries, and syncs ids only from leading
checkbox id tokens in the checklist (never prose). Exits 0 printing `pass` only
when all 21 entries are pass.
"""
import argparse
import json
import os
import re
import sys

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MANIFEST_REL = "docs/acceptance/mvp-evidence.json"
CHECKLIST_REL = "docs/acceptance/mvp-checklist.md"
EXPECTED_IDS = [
    "A1", "A2", "A3", "A4",
    "B0", "B1", "B2", "B3", "B4",
    "C1", "C2", "C3",
    "D1", "D2",
    "E1", "E2",
    "F1", "F2", "F3",
    "G1", "G2",
]
STATUSES = ("pass", "unverified", "blocked")
CHECKLIST_RE = re.compile(r"^- \[[ x]\] ([A-Z][0-9]+) ")


class DuplicateKeyError(ValueError):
    pass


def _reject_duplicate_keys(pairs):
    out = {}
    for key, value in pairs:
        if key in out:
            raise DuplicateKeyError("duplicate JSON key: %s" % key)
        out[key] = value
    return out


def load_manifest(path):
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    return json.loads(text, object_pairs_hook=_reject_duplicate_keys)


def extract_checklist_ids(path):
    ids = []
    errors = []
    if not os.path.isfile(path):
        return ids, ["MISSING_CHECKLIST: %s" % path]
    with open(path, encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    for lineno, line in enumerate(lines, 1):
        if line.startswith("- [ ]") or line.startswith("- [x]"):
            match = CHECKLIST_RE.match(line)
            if not match:
                errors.append("MALFORMED_CHECKLIST_TOKEN: line %d" % lineno)
                continue
            ids.append(match.group(1))
    if len(ids) != len(EXPECTED_IDS):
        errors.append("CHECKLIST_ID_COUNT: expected %d, got %d"
                      % (len(EXPECTED_IDS), len(ids)))
    duplicates = sorted({item for item in ids if ids.count(item) > 1})
    if duplicates:
        errors.append("DUPLICATE_CHECKLIST_ID: " + ",".join(duplicates))
    return ids, errors


def _validate_evidence_path(rel, root_real):
    if not isinstance(rel, str) or not rel:
        return "EVIDENCE_PATH_EMPTY"
    if rel.startswith("/") or "\\" in rel or "\x00" in rel:
        return "EVIDENCE_PATH_ABSOLUTE_OR_INVALID: %s" % rel
    parts = rel.split("/")
    if any(part in ("", ".", "..") for part in parts):
        return "EVIDENCE_PATH_TRAVERSAL: %s" % rel
    target = os.path.realpath(os.path.join(root_real, rel))
    try:
        inside = os.path.commonpath([root_real, target]) == root_real
    except ValueError:
        inside = False
    if not inside:
        return "EVIDENCE_PATH_OUTSIDE_ROOT: %s" % rel
    if not os.path.exists(target):
        return "EVIDENCE_PATH_MISSING: %s" % rel
    return None


def validate_manifest(path, root_real):
    entries = {}
    errors = []
    if not os.path.isfile(path):
        return entries, ["MISSING_MANIFEST: %s" % path]
    try:
        data = load_manifest(path)
    except (OSError, ValueError) as exc:
        return entries, ["MALFORMED_MANIFEST: %s" % exc]
    if not isinstance(data, dict):
        return entries, ["MALFORMED_MANIFEST: root must be an object"]
    if data.get("schemaVersion") != SCHEMA_VERSION:
        errors.append("MALFORMED_MANIFEST: schemaVersion must be 1")
    raw_entries = data.get("entries")
    if not isinstance(raw_entries, dict):
        return entries, errors + ["MALFORMED_MANIFEST: entries must be an object"]
    for item in EXPECTED_IDS:
        if item not in raw_entries:
            errors.append("MISSING_MANIFEST_ID: %s" % item)
    for key in sorted(raw_entries):
        if key not in EXPECTED_IDS:
            errors.append("UNKNOWN_MANIFEST_ID: %s" % key)
    for item in EXPECTED_IDS:
        if item not in raw_entries:
            continue
        raw = raw_entries[item]
        if not isinstance(raw, dict):
            errors.append("MALFORMED_ENTRY: %s must be an object" % item)
            continue
        status = raw.get("status")
        if status not in STATUSES:
            errors.append("INVALID_STATUS: %s %r" % (item, status))
        evidence = raw.get("evidence")
        if not isinstance(evidence, list):
            errors.append("INVALID_EVIDENCE: %s evidence must be an array" % item)
            evidence = []
        else:
            for index, rel in enumerate(evidence):
                err = _validate_evidence_path(rel, root_real)
                if err:
                    errors.append("%s: %s[%d]" % (err, item, index))
        note = raw.get("note")
        if note is not None and not isinstance(note, str):
            errors.append("INVALID_NOTE: %s note must be a string" % item)
        if status == "pass":
            if not evidence:
                errors.append("PASS_REQUIRES_EVIDENCE: %s" % item)
        elif status in ("unverified", "blocked"):
            if not isinstance(note, str) or not note.strip():
                errors.append("STATUS_REQUIRES_NOTE: %s" % item)
        entries[item] = raw
    return entries, errors


def evaluate(root, manifest_path=None, checklist_path=None):
    root = os.path.abspath(root)
    if manifest_path is None:
        manifest_path = os.path.join(root, MANIFEST_REL)
    if checklist_path is None:
        checklist_path = os.path.join(root, CHECKLIST_REL)
    root_real = os.path.realpath(root)
    entries, errors = validate_manifest(manifest_path, root_real)
    checklist_ids, checklist_errors = extract_checklist_ids(checklist_path)
    errors.extend(checklist_errors)
    manifest_ids = set(entries)
    checklist_set = set(checklist_ids)
    if checklist_set != manifest_ids:
        missing = sorted(manifest_ids - checklist_set)
        extra = sorted(checklist_set - manifest_ids)
        errors.append("CHECKLIST_MANIFEST_MISMATCH: missing=%s extra=%s"
                      % (",".join(missing) or "-", ",".join(extra) or "-"))
    open_entries = []
    if not errors:
        for item in EXPECTED_IDS:
            entry = entries[item]
            if entry.get("status") != "pass":
                open_entries.append({
                    "id": item,
                    "status": entry.get("status"),
                    "note": entry.get("note", ""),
                })
    if errors:
        overall, exit_code = "fail", 1
    elif open_entries:
        overall = ("blocked" if any(item["status"] == "blocked"
                                    for item in open_entries) else "unverified")
        exit_code = 3 if overall == "blocked" else 1
    else:
        overall, exit_code = "pass", 0
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": overall,
        "exit_code": exit_code,
        "entries": entries,
        "checklist_ids": checklist_ids,
        "open_entries": open_entries,
        "errors": errors,
    }
    return payload, exit_code


def main(argv=None):
    parser = argparse.ArgumentParser(description="MVP acceptance manifest check")
    parser.add_argument("--root", default=ROOT)
    parser.add_argument("--manifest", help="manifest JSON path")
    parser.add_argument("--checklist", help="checklist markdown path")
    parser.add_argument("--out", help="write the JSON report to this path")
    args = parser.parse_args(argv)
    payload, code = evaluate(args.root, args.manifest, args.checklist)
    if args.out:
        parent = os.path.dirname(os.path.abspath(args.out))
        os.makedirs(parent, exist_ok=True)
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
    entries = payload["entries"]
    for item in EXPECTED_IDS:
        entry = entries.get(item)
        if not isinstance(entry, dict):
            print("%s\t%s\tevidence=-" % (item, "INVALID"))
            continue
        status = str(entry.get("status", "invalid")).upper()
        evidence = entry.get("evidence")
        ev_text = ",".join(str(value) for value in evidence) if (
            isinstance(evidence, list) and evidence) else "-"
        line = "%s\t%s\tevidence=%s" % (item, status, ev_text)
        note = entry.get("note")
        if isinstance(note, str) and note.strip():
            line += "\tnote=%s" % note.strip()
        print(line)
    if payload["errors"]:
        print("manifest/checklist validation failed:")
        for error in payload["errors"]:
            print("- " + error)
        return code
    if payload["open_entries"]:
        print("open entries:")
        for entry in payload["open_entries"]:
            print("%s\t%s\t%s" % (
                entry["id"], str(entry["status"]).upper(),
                entry.get("note") or "(no note)"))
        print("accept-mvp: %s (%d open)"
              % (payload["status"], len(payload["open_entries"])))
        return code
    print("pass")
    return code


if __name__ == "__main__":
    sys.exit(main())
