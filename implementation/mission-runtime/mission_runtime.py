"""Bounded mission state machine; no external actions or authority grants."""
import json
import os
import tempfile
from pathlib import Path


def _validate(m):
    if not isinstance(m, dict) or set(m) != {
        "version", "id", "mandate", "tasks", "cursor", "state"
    }:
        raise ValueError("invalid mission fields")
    if type(m["version"]) is not int or m["version"] != 1:
        raise ValueError("unsupported version")
    if not all(isinstance(m[k], str) and m[k].strip()
               for k in ("id", "mandate")):
        raise ValueError("missing identity or mandate")
    tasks = m["tasks"]
    if not isinstance(tasks, list) or not tasks or not all(
        isinstance(t, str) and t.strip() for t in tasks
    ) or len(set(tasks)) != len(tasks):
        raise ValueError("invalid tasks")
    n = m["cursor"]
    if type(n) is not int or not 0 <= n <= len(tasks):
        raise ValueError("invalid cursor")
    if m["state"] not in ("ready", "held", "completed"):
        raise ValueError("invalid state")
    if (m["state"] == "completed") != (n == len(tasks)):
        raise ValueError("inconsistent completion")


def create(mission_id, mandate, tasks):
    m = dict(version=1, id=mission_id, mandate=mandate,
             tasks=tasks, cursor=0, state="ready")
    _validate(m)
    return m


def transition(m, action):
    """Return a new state; advance acknowledges one externally completed task."""
    _validate(m)
    state = m["state"]
    if action == "hold" and state == "ready":
        return {**m, "state": "held"}
    if action == "resume" and state == "held":
        return {**m, "state": "ready"}
    if action == "advance" and state == "ready":
        n = m["cursor"] + 1
        return {**m, "cursor": n,
                "state": "completed" if n == len(m["tasks"]) else "ready"}
    raise ValueError("invalid transition")


def save(path, mission):
    """Atomic local checkpoint; caller must serialize writers."""
    _validate(mission)
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    name = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8",
                                         dir=path.parent, delete=False) as f:
            name = f.name
            json.dump(mission, f, sort_keys=True, allow_nan=False)
            f.flush()
            os.fsync(f.fileno())
        os.replace(name, path)
    finally:
        if name and os.path.exists(name):
            os.unlink(name)


def load(path):
    with Path(path).open(encoding="utf-8") as f:
        mission = json.load(f)
    _validate(mission)
    return mission
