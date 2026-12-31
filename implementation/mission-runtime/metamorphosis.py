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


def materialize(source_root, artifact, workspace):
    """Create a new candidate directory; never modify the live baseline."""
    verify(source_root, artifact)
    body = artifact["proposal"]
    root = Path(workspace)
    root.mkdir(exist_ok=False)
    target = root / body["target"]
    target.write_text(body["replacement"], encoding="utf-8")
    (root / "proposal.json").write_text(encode(artifact) + "\n", encoding="utf-8")
    return target


def main():
    import argparse
    parser = argparse.ArgumentParser(description="Metamorphosis candidate workspace")
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("propose")
    p.add_argument("target", choices=sorted(TARGETS))
    p.add_argument("replacement_file")
    p.add_argument("rationale")
    p.add_argument("output")
    p = sub.add_parser("stage")
    p.add_argument("proposal")
    p.add_argument("workspace")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent
    if args.command == "propose":
        replacement = Path(args.replacement_file).read_text(encoding="utf-8")
        artifact = propose(root, args.target, replacement, args.rationale)
        write_proposal(args.output, root, artifact)
    else:
        artifact = json.loads(Path(args.proposal).read_text(encoding="utf-8"))
        print(materialize(root, artifact, args.workspace))


if __name__ == "__main__":
    main()
