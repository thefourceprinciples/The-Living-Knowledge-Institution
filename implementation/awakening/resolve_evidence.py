"""Resolve pinned local evidence references without asserting semantic truth."""
import hashlib
import json
import re
import subprocess
from pathlib import Path, PurePosixPath
from validate_self_model import ROOT, read_json, validate

REPOSITORY = "thefourceprinciples/The-Living-Knowledge-Institution"


def resolve(ref, root=ROOT):
    """Return a receipt for a pinned blob; never fetch remote repositories."""
    receipt = {"reference": ref, "status": "unresolved"}
    if ref["repository"] != REPOSITORY:
        return dict(receipt, reason="external_repository")
    commit, path = ref["commit"], ref["path"]
    parts = PurePosixPath(path).parts
    if (not re.fullmatch(r"[0-9a-f]{40}|[0-9a-f]{64}", commit)
            or not parts or path.startswith("/") or "\\" in path
            or any(p in (".", "..") for p in path.split("/"))
            or any(not p for p in path.split("/"))):
        return dict(receipt, reason="invalid_reference")
    try:
        def git(*args):
            return subprocess.run(["git", "-C", str(root), *args],
                                  capture_output=True, check=True).stdout
        if git("cat-file", "-t", commit).strip() != b"commit":
            return dict(receipt, reason="not_commit")
        spec = commit + ":" + path
        if git("cat-file", "-t", spec).strip() != b"blob":
            return dict(receipt, reason="not_blob")
        data = git("cat-file", "blob", spec)
    except subprocess.CalledProcessError:
        return dict(receipt, reason="missing_git_object")
    return dict(receipt, status="resolved", sha256=hashlib.sha256(data).hexdigest(),
                bytes=len(data))


def report(model, root=ROOT):
    records = []
    for group in ("capabilities", "claims"):
        for item in model[group]:
            for ref in item["evidence"]:
                records.append({"group": group, "id": item["id"],
                                "receipt": resolve(ref, root)})
    return {"scope": "local_pinned_blob_existence_only",
            "semantic_truth_verified": False, "records": records}


def main():
    model = read_json(ROOT / "registry/lumen-self-model.seed.v1.json")
    validate(model, read_json(ROOT / "schemas/lumen-self-model.v1.schema.json"))
    result = report(model)
    print(json.dumps(result, indent=2, sort_keys=True))
    if any(r["receipt"]["status"] != "resolved" for r in result["records"]):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
