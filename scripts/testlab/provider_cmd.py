"""`testlab provider` commands: list, status, up, down."""
import os

import env_cmd
import registry as registry_mod

SCHEMA_VERSION = 1
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def _env_dict(env):
    return dict(os.environ if env is None else env)


def _error(reason):
    return {"schema_version": SCHEMA_VERSION, "status": "error", "reason": reason}


def _list(root):
    reg = registry_mod.load_registry(root=root)
    by_name = {}
    for entry in reg.get("environments", []):
        name = entry.get("provider")
        if not name:
            continue
        item = by_name.setdefault(name, {"name": name, "environments": [], "actions": []})
        item["environments"].append(entry["id"])
        for action in entry.get("actions", []):
            if action not in item["actions"]:
                item["actions"].append(action)
        if entry.get("image_policy"):
            item["image_policy"] = entry["image_policy"]
    return 0, {
        "schema_version": SCHEMA_VERSION,
        "providers": [by_name[name] for name in sorted(by_name)],
    }


def _one_id(args, usage):
    if len(args) != 1:
        return None, _error(usage)
    return args[0], None


def _status(args, root, env):
    env_id, err = _one_id(args, "USAGE: testlab provider status <id>")
    if err:
        return 2, err
    reg = registry_mod.load_registry(root=root)
    entry = registry_mod.get_environment(reg, env_id)
    state = env_cmd.env_status(entry, root=root, env=env)
    return 0, {
        "schema_version": SCHEMA_VERSION,
        "environment": env_id,
        "status": state["status"],
        "reason": state.get("reason"),
        "blockers": state["blockers"],
    }


def _lifecycle(verb, args, root, env):
    env_id, err = _one_id(args, f"USAGE: testlab provider {verb} <id>")
    if err:
        return 2, err
    reg = registry_mod.load_registry(root=root)
    entry = registry_mod.get_environment(reg, env_id)
    kind = entry.get("kind")
    if kind in ("vm", "appliance-import"):
        if entry.get("provider") == "qemu-kvm":
            var, missing_reason = "OMNILET_VM_IMAGE", "QEMU_IMAGE_NOT_PROVIDED"
        else:
            var, missing_reason = "OMNILET_OVA_PATH", "OVA_IMAGE_NOT_PROVIDED"
        image = env.get(var)
        reason = (missing_reason if not image or not os.path.isfile(image)
                  else "PROVIDER_NOT_IMPLEMENTED")
        return 3, {
            "schema_version": SCHEMA_VERSION,
            "status": "blocked",
            "environment": env_id,
            "reason": reason,
        }
    return 3, {
        "schema_version": SCHEMA_VERSION,
        "status": "blocked",
        "environment": env_id,
        "reason": "LIFECYCLE_NOT_APPLICABLE",
    }


def run(leaf, args, root=ROOT, env=None):
    env = _env_dict(env)
    try:
        if leaf == "list":
            if args:
                return 2, _error("USAGE: testlab provider list")
            return _list(root)
        if leaf == "status":
            return _status(args, root, env)
        if leaf in ("up", "down"):
            return _lifecycle(leaf, args, root, env)
    except registry_mod.RegistryError as exc:
        return 2, _error(str(exc))
    return 2, _error(f"USAGE: unknown provider command: {leaf}")
