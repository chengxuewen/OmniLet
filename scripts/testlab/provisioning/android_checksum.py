#!/usr/bin/env python3
"""Verify a downloaded Android SDK artifact against Google's repository manifest.

The repository XML carries checksums with a `type` attribute (SHA-1 for the
command-line tools zip); use the declared algorithm instead of assuming SHA-256.
"""
import hashlib
import sys
import xml.etree.ElementTree as ET

ALGORITHMS = {"sha1": hashlib.sha1, "sha256": hashlib.sha256}


def expected_checksum(xml_path, url_suffix):
    root = ET.parse(xml_path).getroot()
    for archive in root.iter("archive"):
        url = archive.findtext(".//url") or ""
        if url_suffix not in url:
            continue
        node = archive.find(".//checksum")
        if node is None or node.text is None:
            continue
        algorithm = (node.attrib.get("type") or "sha1").lower()
        if algorithm not in ALGORITHMS:
            raise ValueError(f"unsupported checksum algorithm: {algorithm}")
        value = node.text.strip().split()[0].lower()
        if len(value) != ALGORITHMS[algorithm]().digest_size * 2:
            raise ValueError(f"malformed {algorithm} checksum for {url}")
        return algorithm, value
    raise ValueError(f"checksum not found for {url_suffix}")


def file_digest(path, algorithm):
    digest = ALGORITHMS[algorithm]()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def verify(xml_path, url_suffix, file_path):
    algorithm, expected = expected_checksum(xml_path, url_suffix)
    actual = file_digest(file_path, algorithm)
    if actual != expected:
        raise ValueError(
            f"checksum mismatch for {url_suffix}: expected {algorithm}:{expected}, got {actual}")
    return algorithm, actual


def main(argv):
    if len(argv) != 5 or argv[1] != "verify":
        print("usage: android_checksum.py verify <repository.xml> <url-suffix> <file>", file=sys.stderr)
        return 2
    try:
        algorithm, _actual = verify(argv[2], argv[3], argv[4])
    except Exception as exc:  # noqa: BLE001 - fail-closed CLI boundary
        print(f"checksum verification failed: {exc}", file=sys.stderr)
        return 1
    print(algorithm)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
