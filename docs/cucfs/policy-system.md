# CUCFS Domain Policy and Validation

**Status:** working requirements document. The v2.1 excerpts demonstrate a direction, not complete standards-compliant validation.

## Purpose

Domain policies select structural validators and domain-specific constraints for records. They must not weaken physical storage checks or silently convert missing validation into success.

## Policy resolution

A policy lookup must establish that the target path is within the configured policy root before walking ancestors. Required safeguards:

- Canonicalize the root and target using a defined symlink policy.
- Reject targets outside the root.
- Define behavior for nonexistent paths without relying on unsafe string-prefix comparisons.
- Stop traversal at the canonical root.
- Treat malformed, unreadable, or unauthenticated policy files as explicit errors when policy is required.
- Do not silently fall back to permissive defaults when a required policy cannot be loaded.
- Record the selected policy identifier, version, and source.

The historical `resolve_policy_for_path` excerpt walks ancestors and stops when it encounters `root_bound`, but does not first prove the target is beneath that root. This is a boundary condition that must be corrected and tested.

## Validator requirements

### JSON

Use a real JSON parser and JSON Schema Draft 2020-12 validator. Validate required properties, types, nested structures, numeric limits, formats, and additional-property rules as specified. Searching raw text for a quoted key is not schema validation.

### CSV

Use a standards-aware CSV parser supporting quoted delimiters, escaped quotes, and embedded newlines. Define encoding, delimiter, quote, header, null, and row-width policies.

### Source code

Use the parser/compiler/linter appropriate to the declared language and version. Delimiter balancing can be a preliminary diagnostic but cannot certify syntax.

### Media

Use format-aware parsers or trusted signature/container checks. Magic bytes alone are only an initial classification and do not establish full decodability or safety.

### Research records

Validate against a versioned schema and explicit domain rules. Keep provenance requirements and claim-evidence evaluation separate from syntactic validation.

## External tools

Do not execute arbitrary shell command strings from record content or untrusted policy files.

- Configure executable and arguments as separate fields.
- Resolve executables through an administrator-controlled allowlist.
- Avoid shell invocation where possible.
- Apply time, memory, and output limits.
- Capture exit code, stdout/stderr references, tool version, and invocation metadata.
- Failure to launch, timeout, crash, or unavailable dependency must fail a required validation.
- Never treat “could not run” as “passed.”

The v2.1 excerpt uses `sh -c` for a configured linter and only changes the result when a process starts and returns an unsuccessful status. A launch error is not converted into a failed validation. Both behaviors require correction.

## Result model

Each validator result should include:

- validator name and version;
- policy identifier and version;
- subject digest;
- status: `PASS`, `FAIL`, `ERROR`, or `NOT_RUN`;
- machine-readable diagnostics;
- timestamp and execution environment;
- whether the validator was required.

Overall policy evaluation passes only when every required validator returns `PASS`. `ERROR` and `NOT_RUN` are not passes.

## Separation from epistemic review

A schema-valid research record may still contain unsupported or false claims. Domain validation establishes structural and declared rule compliance only. Evidence quality, claim confidence, and authorization remain separate LKI processes.
