# CUCFS v2.1 ingestion implementation — provenance and integration notes

**Classification:** newly authored implementation candidate  
**Historical status:** not recovered source; does not replace or alter any archived transcript fragment  
**Location:** `implementation/cucfs-v2.1/src/ingest.rs`

## Scope

This implementation follows the recovered v2.1 ingestion interface (`IngestOptions`, `ingest_into_volume`) and the candidate layout/B+ tree/compression/policy APIs. It is deliberately kept outside `recovery/`.

The implementation:
- rejects symbolic links and non-regular source/target files;
- canonicalizes source and policy paths and enforces root containment;
- validates destination URI components and rejects collisions rather than silently skipping them;
- parses policy files as JSON with a strict allowlist, finite numeric bounds, and no shell-linter field;
- checks evaluator scores for finite values and valid ranges;
- validates superblock geometry, record MACs, extent ranges, tree roots, and allocation boundaries;
- stages the full modified volume in an aligned in-memory buffer;
- writes a same-directory temporary image, syncs it, and atomically renames it over the target only after all processing succeeds.

## Important limitations

1. **Not yet a buildable crate.** The recovered candidate policy module contains malformed/incomplete Rust syntax and underspecified generic types. The implementation expects its intended public API: `DomainPolicy`, `DomainPolicy::with_default_drift`, fields `policy_name`, `evaluator`, `drift_gate_max`, `required_keys`, `min_bytes`, `auto_lock_on_pass`, `linter_cmd`, and `evaluate_with_policy`. The integration policy module must be separately repaired and tested before this file can compile.
2. Requires `serde_json` for strict policy parsing. Add a pinned version to the eventual crate manifest.
3. Uses the existing B+ tree and compression candidate APIs. Those modules are not yet compiler-verified; the B+ tree reader must be hardened against malformed page counts, cycles, duplicate page references, and unaligned/invalid records before untrusted images are accepted.
4. Whole-image staging requires available memory approximately equal to the volume image size, plus working buffers. Allocation failure returns an error before the original image is changed.
5. Atomic replacement depends on same-filesystem rename semantics. The target must be a regular file, not a symlink. On platforms where rename cannot replace an existing file atomically, the operation fails closed. Parent-directory sync is used to improve rename durability.
6. The historical policy evaluator is heuristic, not a JSON Schema Draft 2020-12 validator. Passing its checks is not proof of semantic validity or truth.
7. No compiler, Cargo, runtime, corruption, crash-injection, or round-trip tests have been run. Do not use this implementation on irreplaceable data.

## Deliberately not claimed

- No crash-consistency certification.
- No proof of power-loss durability on every filesystem.
- No claim that the current candidate crate compiles.
- No claim that the evaluator establishes truth, provenance, or semantic correctness.

## Next integration gates

1. Create a clean integration copy of the policy module with explicit types and no shell execution; add tests for malformed JSON, unsupported keys, path escape, and evaluator failure.
2. Reconcile the B+ tree candidate and fix bounds/cycle/page-count validation before ingestion calls it on an image.
3. Establish a pinned Cargo manifest and compile the module set on the declared target.
4. Add isolated-image tests for file and directory ingestion, quarantine, locked records, duplicate URIs, full-volume exhaustion, invalid superblocks, corrupt records, symlink rejection, and atomic-commit failure.
5. Add fault-injection tests around temporary-file write, sync, rename, and parent-directory sync.
6. Only promote this source into the executable crate after CI passes; retain this provenance note.

