"""Environment registry loader for the unified testlab CLI."""
import json
import os

from providers import IMPLEMENTED_PROVIDERS

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SCHEMA_VERSION = 1
DECLARED_ONLY_PROVIDERS = ("qemu-kvm", "ova")
KNOWN_PROVIDERS = IMPLEMENTED_PROVIDERS + DECLARED_ONLY_PROVIDERS


class RegistryError(ValueError):
    """Raised when environments.json is missing, malformed, or references an unknown provider."""


def load_registry(root=ROOT):
    path = os.path.join(root, "scripts", "testlab", "environments.json")
    try:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
    except OSError as exc:
        raise RegistryError(f"registry missing: {path}: {exc}") from exc
    except json.JSONDecodeError as exc:
        raise RegistryError(f"registry invalid json: {exc}") from exc
    if not isinstance(data, dict) or data.get("schema_version") != SCHEMA_VERSION:
        raise RegistryError("registry schema_version must be 1")
    entries = data.get("environments")
    if not isinstance(entries, list):
        raise RegistryError("registry environments must be a list")
    seen = set()
    for entry in entries:
        if not isinstance(entry, dict):
            raise RegistryError("registry entry must be an object")
        env_id = entry.get("id")
        if not isinstance(env_id, str) or not env_id:
            raise RegistryError("registry entry missing id")
        if env_id in seen:
            raise RegistryError(f"duplicate environment id: {env_id}")
        seen.add(env_id)
        provider = entry.get("provider")
        if provider not in KNOWN_PROVIDERS:
            raise RegistryError(f"unknown provider: {provider}")
    return data


def get_environment(registry, env_id):
    for entry in registry.get("environments", []):
        if entry.get("id") == env_id:
            return entry
    raise RegistryError(f"UNKNOWN_ENVIRONMENT: {env_id}")


def list_environment_ids(registry):
    return [entry["id"] for entry in registry.get("environments", [])]
