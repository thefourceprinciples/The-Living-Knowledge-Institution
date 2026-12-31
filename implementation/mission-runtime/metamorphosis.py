"""Project Metamorphosis: local rewrite proposals, never live code mutation."""
import hashlib
import json
from pathlib import Path

TARGETS = frozenset({"mission_runtime.py", "orchestrator.py", "steward_console.py"})


def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"),
                      ensure_ascii=False, allow_nan=False)


def propose(source_root, target, replacement, rationale):
    """Build an inert proposal against an exact local baseline."""
    if target not in TARGETS:
        raise ValueError("target outside experimental scope")
    if not isinstance(replacement, str) or not replacement.strip():
        raise ValueError("empty replacement")
    if not isinstance(rationale, str) or not rationale.strip():
        raise ValueError("missing rationale")
    baseline = (Path(source_root) / target).read_text(encoding="utf-8")
    if replacement == baseline:
        raise ValueError("unchanged source")
    body = {"version": 1, "target": target, "baseline_sha256": sha(baseline),
            "replacement": replacement, "rationale": rationale,
            "status": "proposed", "authority": "none"}
    return {"proposal": body, "sha256": sha(encode(body))}


def verify(source_root, artifact):
    """Check integrity and baseline freshness; does not authorize execution."""
    if not isinstance(artifact, dict) or set(artifact) != {"proposal", "sha256"}:
        raise ValueError("invalid artifact")
    body = artifact["proposal"]
    if not isinstance(body, dict) or set(body) != {
        "version", "target", "baseline_sha256", "replacement", "rationale",
        "status", "authority"
    }:
        raise ValueError("invalid proposal")
    if type(body["version"]) is not int or body["version"] != 1:
        raise ValueError("unsupported version")
    if body["status"] != "proposed" or body["authority"] != "none":
        raise ValueError("invalid authority")
    if not isinstance(body["target"], str) or body["target"] not in TARGETS:
        raise ValueError("target outside experimental scope")
    if artifact["sha256"] != sha(encode(body)):
        raise ValueError("proposal digest mismatch")
    expected = propose(source_root, body["target"], body["replacement"], body["rationale"])
    if artifact != expected:
        raise ValueError("baseline changed")
    return True


def write_proposal(path, source_root, artifact):
    """Create a new JSON artifact only; never overwrite source or existing files."""
    verify(source_root, artifact)
    path = Path(path)
    if path.suffix != ".json":
        raise ValueError("proposal must be a JSON artifact")
    with path.open("x", encoding="utf-8") as f:
        f.write(encode(artifact) + "\n")
