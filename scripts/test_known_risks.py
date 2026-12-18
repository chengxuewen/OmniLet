"""Phase 5 Task 5.4: known-risk register, manual acceptance, closeout, secret scan tests."""
import os
import re
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(SCRIPTS)
sys.path.insert(0, SCRIPTS)
import accept_mvp  # noqa: E402

REGISTER = os.path.join(ROOT, "docs", "governance", "known-risk-register.md")
MANUAL = os.path.join(ROOT, "docs", "contracts", "manual-acceptance.md")
SECURITY_EVIDENCE = os.path.join(
    ROOT, "docs", "plans", "mvp-roadmap", "evidence", "phase5", "security",
    "security-review.md")
FIELD_RE = re.compile(r"^- [*`]*([a-z_]+)[*`]*\s*:\s*(.+)$")
GATE_RE = re.compile(r"^## Gate ([A-Z0-9]+)\b")
PLAIN_FIELD_RE = re.compile(r"^- [*`]*([A-Za-z ]+)[*`]*\s*:\s*(.+)$")
YANK_FIELDS = [
    "crate", "version", "warning_source", "dependency_chain",
    "reason_retained", "impact_mitigation", "upgrade_trigger", "recheck_command",
]
SECRET_PATTERNS = {
    "openai-like": re.compile(r"sk-[A-Za-z0-9_-]{16,}"),
    "aws-access": re.compile(r"AKIA[0-9A-Z]{16}"),
    "github-token": re.compile(r"ghp_[A-Za-z0-9]{30,}"),
    "private-key": re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----"),
    "google-api": re.compile(r"AIza[0-9A-Za-z_-]{35}"),
}


def parse_sections(text):
    sections = {}
    current = None
    for line in text.splitlines():
        if line.startswith("## "):
            current = line[3:].strip()
            sections[current] = []
        elif current is not None:
            sections[current].append(line)
    return sections


def find_section(sections, needle):
    for heading, lines in sections.items():
        if needle.lower() in heading.lower():
            return lines
    return None


def parse_yanked_entries(lines):
    entries = []
    current = None
    for line in lines:
        if line.startswith("### "):
            current = {}
            entries.append(current)
        elif current is not None:
            match = FIELD_RE.match(line)
            if match:
                current[match.group(1)] = match.group(2).strip()
    return entries


def validate_known_risk_register(text):
    errors = []
    sections = parse_sections(text)
    required_sections = [
        ("release blockers", "release blockers"),
        ("accepted risks", "accepted risks"),
        ("yanked transitive lock entries", "yanked transitive lock entries"),
        ("deferred", "deferred D38/D39/D41 items"),
        ("unverified platform/device", "unverified platform/device rows"),
    ]
    for needle, label in required_sections:
        if find_section(sections, needle) is None:
            errors.append("MISSING_SECTION: " + label)
    yanked_lines = find_section(sections, "yanked transitive lock entries") or []
    yanked_entries = parse_yanked_entries(yanked_lines)
    if not yanked_entries:
        errors.append("MISSING_YANKED_ENTRY")
    for index, entry in enumerate(yanked_entries):
        for field in YANK_FIELDS:
            if not entry.get(field):
                errors.append("YANKED_ENTRY_%d_MISSING_%s" % (index, field))
    return errors


def parse_manual_gates(text):
    gates = {}
    current = None
    for line in text.splitlines():
        if line.startswith("## "):
            match = GATE_RE.match(line)
            current = match.group(1) if match else None
            if current:
                gates[current] = {}
        elif current is not None:
            match = PLAIN_FIELD_RE.match(line)
            if match:
                key = match.group(1).strip().lower().replace(" ", "_")
                gates[current][key] = match.group(2).strip()
    return gates


def validate_manual_acceptance(text):
    errors = []
    gates = parse_manual_gates(text)
    for gate in ("A1", "A2", "T4"):
        if gate not in gates:
            errors.append("MISSING_GATE: " + gate)
            continue
        fields = gates[gate]
        for required in ("status", "execute", "evidence", "record_format"):
            if not fields.get(required):
                errors.append("%s_MISSING_%s" % (gate, required.upper()))
        status = fields.get("status", "").lower()
        if status not in ("unverified", "blocked"):
            errors.append("%s_BAD_STATUS: %s" % (gate, status))
    return errors


def tracked_files(root):
    proc = subprocess.run(["git", "-C", root, "ls-files"], capture_output=True,
                          text=True)
    if proc.returncode == 0:
        return [line for line in proc.stdout.splitlines() if line]
    return []


def scan_secret_patterns(root, rel_paths):
    findings = []
    for rel in rel_paths:
        if rel.endswith((".png", ".jpg", ".jpeg", ".gif", ".ico", ".zip", ".apk")):
            continue
        path = os.path.join(root, rel)
        if not os.path.isfile(path):
            continue
        with open(path, encoding="utf-8", errors="ignore") as handle:
            text = handle.read()
        for name, pattern in SECRET_PATTERNS.items():
            for match in pattern.finditer(text):
                findings.append((rel, name, match.group(0)))
    return findings


class KnownRiskRegisterTest(unittest.TestCase):
    def test_repo_register_has_required_sections_and_concrete_yanked_entry(self):
        with open(REGISTER, encoding="utf-8") as handle:
            text = handle.read()
        self.assertEqual(validate_known_risk_register(text), [])
        sections = parse_sections(text)
        entries = parse_yanked_entries(
            find_section(sections, "yanked transitive lock entries") or [])
        owned = [entry for entry in entries
                 if entry.get("crate") == "`owned_ttf_parser`"
                 or entry.get("crate") == "owned_ttf_parser"]
        self.assertEqual(len(owned), 1)
        entry = owned[0]
        self.assertIn("0.25.1", entry["version"])
        self.assertIn("pixi run gate-cargo-deny", entry["warning_source"])
        self.assertIn("ab_glyph 0.2.32", entry["dependency_chain"])
        self.assertIn("PIT-23", entry["reason_retained"])
        self.assertIn("0.25.3", entry["reason_retained"])
        self.assertIn("Cargo.lock:1790-1793", entry["reason_retained"])
        self.assertIn("ab_glyph", entry["upgrade_trigger"])
        self.assertIn("cargo test --workspace", entry["recheck_command"])
        self.assertIn("gate-cargo-deny", entry["recheck_command"])

    def test_missing_yanked_field_or_section_fails_validation(self):
        with open(REGISTER, encoding="utf-8") as handle:
            text = handle.read()
        broken = re.sub(r"(?m)^- [*`]*recheck_command[*`]*:.*\n?", "", text)
        self.assertTrue(any("recheck_command" in err
                            for err in validate_known_risk_register(broken)))
        broken = text.replace("## Yanked transitive lock entries",
                              "## Other lock notes")
        self.assertTrue(any("yanked" in err.lower()
                            for err in validate_known_risk_register(broken)))


class ManualAcceptanceTest(unittest.TestCase):
    def test_repo_runbook_has_a1_a2_t4_with_execute_evidence(self):
        with open(MANUAL, encoding="utf-8") as handle:
            text = handle.read()
        self.assertEqual(validate_manual_acceptance(text), [])
        gates = parse_manual_gates(text)
        self.assertEqual(set(gates), {"A1", "A2", "T4"})

    def test_missing_execute_or_evidence_field_fails(self):
        with open(MANUAL, encoding="utf-8") as handle:
            text = handle.read()
        broken = re.sub(r"(?m)^- [*`]*Execute[*`]*:.*\n?", "", text, count=1)
        self.assertTrue(any("EXECUTE" in err
                            for err in validate_manual_acceptance(broken)))
        broken = re.sub(r"(?m)^- [*`]*Evidence[*`]*:.*\n?", "", text, count=1)
        self.assertTrue(any("EVIDENCE" in err
                            for err in validate_manual_acceptance(broken)))
        broken = text.replace("## Gate T4", "## Gate T9")
        self.assertTrue(any("MISSING_GATE" in err
                            for err in validate_manual_acceptance(broken)))


class CloseoutTest(unittest.TestCase):
    def test_blocked_and_unverified_entries_never_count_as_pass(self):
        payload, code = accept_mvp.evaluate(ROOT)
        self.assertNotEqual(code, 0)
        self.assertNotEqual(payload["status"], "pass")
        open_ids = {entry["id"] for entry in payload["open_entries"]}
        for item in ("A1", "A2", "B1", "B2", "B4", "F2", "F3"):
            self.assertIn(item, open_ids)
            self.assertNotEqual(payload["entries"][item]["status"], "pass")
        for item in ("B1", "B2", "B4", "F2", "F3"):
            self.assertEqual(payload["entries"][item]["status"], "blocked")
        self.assertEqual(payload["entries"]["F1"]["status"], "pass")
        self.assertEqual(payload["entries"]["G1"]["status"], "pass")
        self.assertEqual(payload["entries"]["G2"]["status"], "pass")
        self.assertEqual(payload["entries"]["B0"]["status"], "pass")
        self.assertIn("blocked", payload["status"])

    def test_synthetic_blocked_entry_is_not_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, "docs", "acceptance"))
            os.makedirs(os.path.join(tmp, "ev"))
            with open(os.path.join(tmp, "ev", "ok.txt"), "w",
                      encoding="utf-8") as handle:
                handle.write("ok\n")
            entries = {}
            for item in accept_mvp.EXPECTED_IDS:
                entries[item] = {"status": "pass", "evidence": ["ev/ok.txt"]}
            entries["B1"] = {"status": "blocked", "evidence": [],
                             "note": "iOS provider unavailable"}
            with open(os.path.join(tmp, "docs", "acceptance", "mvp-evidence.json"),
                      "w", encoding="utf-8") as handle:
                import json
                json.dump({"schemaVersion": 1, "entries": entries}, handle)
            with open(os.path.join(tmp, "docs", "acceptance", "mvp-checklist.md"),
                      "w", encoding="utf-8") as handle:
                handle.write("".join("- [x] %s item\n" % item
                                     for item in accept_mvp.EXPECTED_IDS))
            payload, code = accept_mvp.evaluate(tmp)
            self.assertNotEqual(code, 0)
            self.assertEqual(payload["status"], "blocked")
            self.assertIn("B1", {e["id"] for e in payload["open_entries"]})


class SecretScanTest(unittest.TestCase):
    def test_secret_scan_bites_planted_token(self):
        with tempfile.TemporaryDirectory() as tmp:
            planted = os.path.join(tmp, "planted.log")
            fake = "sk" + "-" + "PlantedFakeToken" + "0123456789"
            with open(planted, "w", encoding="utf-8") as handle:
                handle.write("token=" + fake + "\n")
            findings = scan_secret_patterns(tmp, ["planted.log"])
            self.assertTrue(findings)

    def test_repo_evidence_and_source_have_no_secret_patterns(self):
        files = tracked_files(ROOT)
        evidence = [path for path in files if "/evidence/" in path]
        source = [
            path for path in files
            if path.startswith(("crates/", "scripts/", "compiler/", "console/",
                                "runtime/", "packages/"))
            and path != "packages/keys/dev-1.private.pem"
        ]
        self.assertTrue(evidence)
        self.assertTrue(source)
        self.assertEqual(scan_secret_patterns(ROOT, evidence), [])
        self.assertEqual(scan_secret_patterns(ROOT, source), [])

    def test_dev_key_is_marked_test_only_and_security_evidence_exists(self):
        with open(os.path.join(ROOT, "packages", "keys", "README.md"),
                  encoding="utf-8") as handle:
            keys_readme = handle.read()
        self.assertIn("TEST-ONLY", keys_readme)
        self.assertIn("dev-1.private.pem", keys_readme)
        with open(os.path.join(ROOT, "crates", "omnilet-container", "src",
                               "verify.rs"), encoding="utf-8") as handle:
            verify = handle.read()
        self.assertIn("TEST-ONLY", verify)
        self.assertIn("OMNILET_RELEASE_KEY_ID", verify)
        self.assertTrue(os.path.isfile(SECURITY_EVIDENCE))
        with open(SECURITY_EVIDENCE, encoding="utf-8") as handle:
            review = handle.read()
        self.assertIn("no release-profile claim", review.lower())


if __name__ == "__main__":
    unittest.main()
