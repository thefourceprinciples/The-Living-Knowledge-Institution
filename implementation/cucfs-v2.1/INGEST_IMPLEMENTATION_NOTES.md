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

1. **Not yet an integrated buildable crate.** A clean policy implementation now exists at `implementation/cucfs-v2.1/src/policy.rs`; it preserves the ingest-facing `DomainPolicy` and `evaluate_with_policy` interface without changing the recovered historical candidate. It uses `serde_json` for actual JSON parsing, checks required JSON keys as top-level object members, performs quoted-field/column-count checks for CSV, checks common container signatures, and performs only delimiter/string/comment balance checks for source code. It does not claim JSON Schema validation or language compilation.
2. A focused harness at `implementation/cucfs-v2.1/policy-check/` runs policy-module unit tests with `serde_json` and `blake3`. These dependencies are not yet pinned in a canonical CUCFS crate manifest.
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

1. Review and pass the isolated policy-module parser and unit-test workflow.
2. Reconcile the B+ tree candidate and fix bounds/cycle/page-count validation before ingestion calls it on an image.
3. Establish a canonical, dependency-pinned Cargo manifest and compile the complete module set on the declared target.
4. Add isolated-image tests for file and directory ingestion, quarantine, locked records, duplicate URIs, full-volume exhaustion, invalid superblocks, corrupt records, symlink rejection, and atomic-commit failure.
5. Add fault-injection tests around temporary-file write, sync, rename, and parent-directory sync.
6. Only promote this source into the executable crate after CI passes; retain this provenance note.

