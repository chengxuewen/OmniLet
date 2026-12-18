"""`testlab cache` commands: list, verify, gc."""
import hashlib
import json
import os
import re
import shutil

import registry as registry_mod

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HEX64 = re.compile(r"^[0-9a-f]{64}$")


class ManifestError(ValueError):
    """Raised when cache_manifest.json is missing, malformed, or has unsafe paths."""


def _safe_rel(value):
    if not isinstance(value, str) or not value or os.path.isabs(value):
        return False
    parts = value.replace("\\", "/").split("/")
    return all(part and part not in (".", "..") for part in parts)


def load_manifest(root=ROOT):
    path = os.path.join(root, "scripts", "testlab", "cache_manifest.json")
    try:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
    except OSError as exc:
        raise ManifestError(f"cache manifest missing: {exc}") from exc
    except json.JSONDecodeError as exc:
        raise ManifestError(f"cache manifest invalid json: {exc}") from exc
    if not isinstance(data, dict) or data.get("schema_version") != SCHEMA_VERSION:
        raise ManifestError("cache manifest schema_version must be 1")
    entries = data.get("entries")
    if not isinstance(entries, list):
        raise ManifestError("cache manifest entries must be a list")
    seen = set()
    for entry in entries:
        if not isinstance(entry, dict):
            raise ManifestError("cache entry must be an object")
        entry_id = entry.get("id")
        if not isinstance(entry_id, str) or not entry_id:
            raise ManifestError("cache entry missing id")
        if entry_id in seen:
            raise ManifestError(f"duplicate cache entry id: {entry_id}")
        seen.add(entry_id)
        if not _safe_rel(entry.get("path")):
            raise ManifestError(f"unsafe cache entry path: {entry.get('path')!r}")
        markers = entry.get("markers")
        if not isinstance(markers, list):
            raise ManifestError(f"cache entry markers missing: {entry_id}")
        for marker in markers:
            if not isinstance(marker, dict) or not _safe_rel(marker.get("path")):
                raise ManifestError(f"unsafe cache marker path in {entry_id}")
            digest = marker.get("sha256")
            if not isinstance(digest, str) or not HEX64.match(digest):
                raise ManifestError(f"invalid marker sha256 in {entry_id}")
    return data


def _referenced_map(root):
    reg = registry_mod.load_registry(root=root)
    refs = {}
    for env in reg.get("environments", []):
        for ref in env.get("cache_refs", []) or []:
            refs.setdefault(ref, []).append(env["id"])
    return refs


def manifest_entries(root=ROOT):
    manifest = load_manifest(root=root)
    refs = _referenced_map(root)
    entries = []
    for entry in manifest.get("entries", []):
        item = dict(entry)
        item["referenced_by"] = sorted(refs.get(entry["id"], []))
        entries.append(item)
    return entries


def _sha256_file(path):
    try:
        digest = hashlib.sha256()
        with open(path, "rb") as handle:
            for chunk in iter(lambda: handle.read(65536), b""):
                digest.update(chunk)
        return digest.hexdigest()
    except OSError:
        return None


def _entry_size(path):
    try:
        if os.path.isfile(path):
            return os.path.getsize(path)
    except OSError:
        return 0
    if not os.path.isdir(path):
        return 0
    total = 0
    for base, dirs, files in os.walk(path):
        dirs[:] = [d for d in dirs if not os.path.islink(os.path.join(base, d))]
        for name in files:
            full = os.path.join(base, name)
            if os.path.islink(full):
                continue
            try:
                total += os.path.getsize(full)
            except OSError:
                pass
    return total


def _error(reason):
    return {"schema_version": SCHEMA_VERSION, "status": "error", "reason": reason}


def _parse_id(args):
    entry_id = None
    i = 0
    while i < len(args):
        if args[i] == "--id" and i + 1 < len(args):
            entry_id = args[i + 1]
            i += 2
        else:
            return None, f"USAGE: invalid cache argument: {args[i]}"
    return entry_id, None


def _select(entries, entry_id):
    if entry_id is None:
        return entries, None
    for entry in entries:
        if entry.get("id") == entry_id:
            return [entry], None
    return None, f"UNKNOWN_CACHE_ENTRY:{entry_id}"


def _list(args, root):
    entry_id, err = _parse_id(args)
    if err:
        return 2, _error(err)
    entries = manifest_entries(root)
    selected, err = _select(entries, entry_id)
    if err:
        return 2, _error(err)
    rows = []
    for entry in selected:
        full = os.path.join(root, entry["path"])
        rows.append({
            "id": entry["id"],
            "path": entry["path"],
            "exists": os.path.exists(full),
            "size_bytes": _entry_size(full),
            "disposable": bool(entry.get("disposable", False)),
            "referenced_by": entry["referenced_by"],
        })
    return 0, {"schema_version": SCHEMA_VERSION, "entries": rows}


def _verify(args, root):
    entry_id, err = _parse_id(args)
    if err:
        return 2, _error(err)
    entries = manifest_entries(root)
    selected, err = _select(entries, entry_id)
    if err:
        return 2, _error(err)
    results = []
    any_missing = False
    any_mismatch = False
    for entry in selected:
        markers = []
        entry_missing = False
        entry_mismatch = False
        for marker in entry.get("markers", []):
            full = os.path.join(root, entry["path"], marker["path"])
            actual = _sha256_file(full)
            if actual is None:
                status = "missing"
                entry_missing = True
            elif actual != marker["sha256"]:
                status = "mismatch"
                entry_mismatch = True
            else:
                status = "ok"
            markers.append({
                "path": marker["path"],
                "expected": marker["sha256"],
                "actual": actual,
                "status": status,
            })
        if entry_missing:
            entry_status = "missing"
        elif entry_mismatch:
            entry_status = "mismatch"
        else:
            entry_status = "ok"
        any_missing = any_missing or entry_missing
        any_mismatch = any_mismatch or entry_mismatch
        results.append({"id": entry["id"], "status": entry_status, "markers": markers})
    payload = {
        "schema_version": SCHEMA_VERSION,
        "status": "ok",
        "scope": "markers",
        "entries": results,
    }
    if any_missing:
        payload["status"] = "failed"
        payload["reason"] = "CACHE_ENTRY_MISSING"
        return 1, payload
    if any_mismatch:
        payload["status"] = "failed"
        payload["reason"] = "CACHE_CHECKSUM_MISMATCH"
        return 1, payload
    return 0, payload


def _gc(args, root):
    dry_run = False
    apply = False
    for arg in args:
        if arg == "--dry-run":
            dry_run = True
        elif arg == "--yes":
            apply = True
        else:
            return 2, _error(f"USAGE: invalid cache gc argument: {arg}")
    if dry_run == apply:
        return 2, _error("USAGE: testlab cache gc [--dry-run] [--yes]")
    entries = manifest_entries(root)
    cache_dir = os.path.join(root, ".tools", "cache")
    if os.path.islink(cache_dir):
        return 1, {"schema_version": SCHEMA_VERSION,
                   "status": "failed", "reason": "CACHE_GC_PATH_REJECTED"}
    cache_root = os.path.realpath(cache_dir)
    candidates = []
    for entry in entries:
        norm = os.path.normpath(entry["path"]).replace(os.sep, "/")
        if not norm.startswith(".tools/cache/") or entry["referenced_by"]:
            continue
        candidates.append(entry)
    would_remove = [entry["id"] for entry in candidates]
    if dry_run:
        return 0, {
            "schema_version": SCHEMA_VERSION,
            "status": "ok",
            "mode": "dry-run",
            "would_remove": would_remove,
            "removed": [],
            "reclaimed_bytes": 0,
        }
    for entry in candidates:
        full = os.path.join(root, entry["path"])
        if os.path.islink(full):
            return 1, {"schema_version": SCHEMA_VERSION,
                       "status": "failed", "reason": "CACHE_GC_PATH_REJECTED"}
        real = os.path.realpath(full)
        try:
            inside = os.path.commonpath([real, cache_root]) == cache_root and real != cache_root
        except ValueError:
            inside = False
        if not inside:
            return 1, {"schema_version": SCHEMA_VERSION,
                       "status": "failed", "reason": "CACHE_GC_PATH_REJECTED"}
    removed = []
    reclaimed = 0
    for entry in candidates:
        full = os.path.join(root, entry["path"])
        if not os.path.exists(full):
            continue
        size = _entry_size(full)
        try:
            if os.path.isdir(full):
                shutil.rmtree(full)
            else:
                os.remove(full)
        except OSError:
            return 1, {"schema_version": SCHEMA_VERSION,
                       "status": "failed", "reason": "CACHE_GC_FAILED"}
        removed.append(entry["id"])
        reclaimed += size
    return 0, {
        "schema_version": SCHEMA_VERSION,
        "status": "ok",
        "mode": "apply",
        "would_remove": would_remove,
        "removed": removed,
        "reclaimed_bytes": reclaimed,
    }


def run(leaf, args, root=ROOT, env=None):
    try:
        if leaf == "list":
            return _list(args, root)
        if leaf == "verify":
            return _verify(args, root)
        if leaf == "gc":
            return _gc(args, root)
    except ManifestError:
        return 1, {"schema_version": SCHEMA_VERSION,
                   "status": "failed", "reason": "CACHE_MANIFEST_INVALID"}
    except registry_mod.RegistryError as exc:
        return 2, _error(str(exc))
    return 2, _error(f"USAGE: unknown cache command: {leaf}")
