"""Validate a local self-model; structural validation is not evidence verification."""
import argparse
import json
import math
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key: " + key)
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError("non-finite JSON number: " + value)


def read_json(path):
    return json.loads(Path(path).read_text(encoding="utf-8"),
                      object_pairs_hook=unique_object, parse_constant=reject_constant)


def finite(value):
    if isinstance(value, float) and not math.isfinite(value):
        raise ValueError("non-finite number")
    if isinstance(value, dict):
        for item in value.values():
            finite(item)
    if isinstance(value, list):
        for item in value:
            finite(item)


def validate(model, schema):
    finite(model)
    Draft202012Validator.check_schema(schema)
    Draft202012Validator(schema, format_checker=FormatChecker()).validate(model)
    for group in ("capabilities", "claims"):
        ids = [item["id"] for item in model[group]]
        if len(ids) != len(set(ids)):
            raise ValueError("duplicate IDs in " + group)
    for item in model["capabilities"]:
        if item["status"] not in ("unknown", "proposed") and not item["evidence"]:
            raise ValueError("capability requires evidence: " + item["id"])
    for item in model["claims"]:
        if item["kind"] == "observed_fact" and not item["evidence"]:
            raise ValueError("observed fact requires evidence: " + item["id"])
    return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", nargs="?", default=str(ROOT / "registry/lumen-self-model.seed.v1.json"))
    args = parser.parse_args()
    schema = read_json(ROOT / "schemas/lumen-self-model.v1.schema.json")
    validate(read_json(args.model), schema)
    print("Self-model structure valid; source truth and deployment not verified.")


if __name__ == "__main__":
    main()
