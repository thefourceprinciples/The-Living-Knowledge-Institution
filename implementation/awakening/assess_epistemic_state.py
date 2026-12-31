"""Evidence-bounded assessment; does not infer truth or subjective experience."""
import json
from pathlib import Path

from resolve_evidence import ROOT, report as evidence_report
from validate_self_model import read_json, validate


def assess_item(item, receipts):
    """Classify evidence-location coverage without promoting unknown items."""
    category = item.get("kind", item.get("status", "unknown"))
    references = item.get("evidence", [])

    if category == "unknown" or not references:
        return "unknown"

    # A receipt must exist for every supplied reference. Missing receipts are
    # incomplete, not implicit evidence of successful resolution.
    if len(receipts) != len(references):
        return "evidence_incomplete"

    if any(receipt.get("status") != "resolved" for receipt in receipts):
        return "evidence_incomplete"

    return "evidence_located"


def assess(model, root=ROOT):
    """Validate and assess one model using only its pinned local references."""
    root = Path(root)
    schema = read_json(root / "schemas/lumen-self-model.v1.schema.json")
    validate(model, schema)

    evidence = evidence_report(model, root)
    by_item = {}
    for record in evidence["records"]:
        key = (record["group"], record["id"])
        by_item.setdefault(key, []).append(record["receipt"])

    items = []
    for group in ("capabilities", "claims"):
        for item in model[group]:
            receipts = by_item.get((group, item["id"]), [])
            items.append({
                "group": group,
                "id": item["id"],
                "source_category": item.get(
                    "kind", item.get("status", "unknown")
                ),
                "evidence_reference_count": len(item["evidence"]),
                "receipt_count": len(receipts),
                "evidence_location": assess_item(item, receipts),
                "receipts": receipts,
            })

    return {
        "assessment_version": "awakening-003.v2",
        "scope": "validated_model_and_local_pinned_evidence_location",
        "structural_validation": "passed",
        "items": items,
        "limitations_present": bool(model.get("limitations")),
        "open_questions_present": bool(model.get("open_questions")),
        "semantic_truth_verified": False,
        "source_support_verified": False,
        "source_independence_verified": False,
        "deployment_verified": False,
        "consciousness_assessed": False,
        "subjective_experience_assessed": False,
        "authority_granted": False,
        "external_repositories_accessed": False,
    }


def main():
    model = read_json(ROOT / "registry/lumen-self-model.seed.v1.json")
    result = assess(model)
    print(json.dumps(result, indent=2, sort_keys=True))
    if any(item["evidence_location"] == "evidence_incomplete"
           for item in result["items"]):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
