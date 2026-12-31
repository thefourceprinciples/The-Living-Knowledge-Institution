"""Bounded local orchestration prototype. No network or authority escalation."""
import hashlib
import json
import math
from pathlib import Path
from mission_runtime import create, transition, save, load

CAPABILITY = "hoshi.import_synthesis"


def digest(value):
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"),
                     ensure_ascii=False, allow_nan=False).encode("utf-8")
    return hashlib.sha256(raw).hexdigest()


def mandate(identifier, topic, budget):
    """Construct a proposal; authorization must occur outside this module."""
    if not isinstance(identifier, str) or not identifier.strip():
        raise ValueError("missing identifier")
    if not isinstance(topic, str) or not topic.strip():
        raise ValueError("missing topic")
    if type(budget) is not int or not 1 <= budget <= 100:
        raise ValueError("invalid task budget")
    return {"version": 1, "id": identifier, "topic": topic,
            "capability": CAPABILITY, "budget": budget}


def validate_mandate(m):
    if not isinstance(m, dict) or set(m) != {
        "version", "id", "topic", "capability", "budget"
    } or type(m["version"]) is not int or m["version"] != 1:
        raise ValueError("invalid mandate")
    if m != mandate(m["id"], m["topic"], m["budget"]):
        raise ValueError("unsupported capability")


def import_hoshi(entry):
    """Import a supplied Hoshi Almanac entry as unreviewed derived material."""
    if not isinstance(entry, dict):
        raise ValueError("invalid entry")
    for key in ("id", "topic", "synthesis"):
        if not isinstance(entry.get(key), str) or not entry[key].strip():
            raise ValueError("missing " + key)
    result = {"source": "hoshi.almanac", "source_id": entry["id"],
              "topic": entry["topic"], "synthesis": entry["synthesis"],
              "source_digest": digest(entry), "status": "provisional",
              "review": "pending"}
    return result


def start(path, m):
    """Caller must obtain steward authorization before invoking start."""
    validate_mandate(m)
    path = Path(path)
    if path.exists():
        raise ValueError("mission already exists")
    state = create(m["id"], m["topic"], ["import"] * 1)
    state["mandate"] = json.dumps(m, sort_keys=True, allow_nan=False)
    save(path, state)


def step(path, entry):
    """One bounded local import; no execution of source instructions."""
    state = load(path)
    m = json.loads(state["mandate"])
    validate_mandate(m)
    if state["id"] != m["id"] or state["state"] != "ready":
        raise ValueError("mission not ready")
    result = import_hoshi(entry)
    if result["topic"] != m["topic"]:
        raise ValueError("topic outside mandate")
    receipt = {"mission_id": m["id"], "mandate_digest": digest(m),
               "result": result, "result_digest": digest(result)}
    # Store receipt in a separate immutable-by-convention artifact.
    receipt_path = Path(str(path) + ".receipt.json")
    if receipt_path.exists():
        raise ValueError("receipt already exists; reconcile before retry")
    with receipt_path.open("x", encoding="utf-8") as f:
        json.dump(receipt, f, sort_keys=True, allow_nan=False)
    state = transition(state, "advance")
    save(path, state)
    return receipt


def control(path, action):
    if action not in ("hold", "resume"):
        raise ValueError("invalid control")
    state = transition(load(path), action)
    save(path, state)
    return state


def inspect(path):
    state = load(path)
    m = json.loads(state["mandate"])
    validate_mandate(m)
    if state["id"] != m["id"]:
        raise ValueError("mission identity mismatch")
    result = {"mission": state, "review": "pending"}
    receipt_path = Path(str(path) + ".receipt.json")
    if receipt_path.exists():
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        if (receipt["mission_id"] != m["id"] or
            receipt["mandate_digest"] != digest(m) or
            receipt["result_digest"] != digest(receipt["result"])):
            raise ValueError("receipt integrity mismatch")
        result["receipt"] = receipt
    elif state["state"] == "completed":
        raise ValueError("missing receipt")
    return result
