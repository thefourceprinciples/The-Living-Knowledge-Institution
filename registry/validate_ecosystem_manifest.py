"""Validate the proposed ecosystem inventory; never execute dispositions."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parent


def load(path):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError(f"Duplicate JSON key: {key}")
            result[key] = value
        return result

    def invalid(value):
        raise ValueError(f"Invalid JSON constant: {value}")

    return json.loads(path.read_text(encoding="utf-8"),
                      object_pairs_hook=unique, parse_constant=invalid)


def validate(manifest, schema):
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    errors = [f"{list(e.absolute_path)}: {e.message}"
              for e in validator.iter_errors(manifest)]
    if errors:
        return errors
    records = manifest["repositories"]
    names = [r["name"].casefold() for r in records]
    if len(names) != len(set(names)):
        errors.append("Duplicate repository names")
    inventory = manifest["inventory"]
    if len(records) != inventory["expected_repository_count"]:
        errors.append("Repository count mismatch")
    archived = sum(r.get("currently_archived", False) for r in records)
    if archived != inventory["archived_repository_count"]:
        errors.append("Archived repository count mismatch")
    known = set(names)
    for record in records:
        name = record["name"].casefold()
        if record["disposition"] == "MERGE_INTO":
            target = record["merge_target"].casefold()
            if target not in known or target == name:
                errors.append(f"Invalid merge target: {record['name']}")
        if record.get("currently_archived") and record["disposition"] != "ARCHIVE":
            errors.append(f"Archived record requires review: {record['name']}")
    return errors


def main():
    try:
        errors = validate(load(ROOT / "ecosystem_manifest.v1.json"),
                          load(ROOT / "ecosystem_manifest.schema.v1.json"))
    except (OSError, ValueError, KeyError, TypeError) as exc:
        print(f"Validation failed: {exc}", file=sys.stderr)
        return 1
    except Exception as exc:
        print(f"Validation failed: {exc}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("Manifest validation passed (inventory only).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
