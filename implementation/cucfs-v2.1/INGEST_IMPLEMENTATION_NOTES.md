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


## Policy, layout, and B+ tree integration progress

New integration files now accompany the ingest implementation:

- `src/layout.rs`: integration copy of the recovered layout candidate, with one documented correction to `RagEdgeV2` field order. The historical candidate places a 4-byte reserved field after an 8-byte timestamp; under `repr(C)` this introduces alignment padding and makes the record 72 bytes, contradicting the 64-byte size assertion and 64-byte B+ tree slots. The integration copy places the explicit four reserved bytes before the timestamp, yielding a 64-byte record and placing the 16-byte digest at byte offset 48, consistent with the existing digest calculation over bytes 0..48. The historical candidate remains unchanged.
- `src/btree.rs`: newly authored B+ tree implementation with exact image geometry checks, checked block offsets, unaligned-safe reads, page MAC and header validation, strict item-count and padding checks, generation consistency, ordered keys, child digest verification, cycle/duplicate-page detection, bounded traversal depth, leaf-chain validation, and record/edge validation.
- `src/policy.rs`: newly authored policy/evaluator implementation described above.

The isolated harness now compiles the integration layout, B+ tree, and policy modules together and runs their unit tests. The latest observed CI run passed Rust parsing for the source files and **16 unit tests (0 failures)**. This does not compile `ingest.rs` against the full module set; it only parses ingest syntax. It is not a full filesystem build or runtime safety test.

Remaining integration gaps: compression and ingest modules are not yet compiled together; the recovered mkfs/fsck/extract modules remain unintegrated; no canonical full-crate manifest or pinned dependency lockfile exists; no image-level or crash-injection tests have run.

## Genesis formatter and fixed-root compatibility

A new formatter now exists at `src/mkfs.rs`. It validates size alignment, volume label and policy parameters; rejects symlink/non-regular targets; requires explicit `overwrite_existing` for existing images; writes a complete genesis image to a same-directory temporary file; syncs it; and publishes it by rename.

The formatter establishes the on-disk genesis layout:
- block 0: zero page;
- block 1: primary superblock;
- blocks 2, 3, 4: active, quarantine, and RAG root pages;
- block 5: genesis payload;
- block 6 onward: fresh allocation region;
- final block: backup superblock.

The B+ tree integration was updated accordingly. Tree pages may occupy blocks 2-4 as genesis roots and may reclaim those pages after copy-on-write root replacement. Block 5 remains reserved for genesis payload. Fresh allocation still begins at block 6.

The isolated harness now includes mkfs and tests the actual genesis image: primary superblock digest, all three fixed roots, genesis record, root digest, overwrite refusal, and size-alignment rejection. Latest observed CI on the pre-cleanup formatter commit passed source parsing and **25 tests (0 failures)**. A follow-up commit only removes unused local return values and must receive its own CI confirmation.

This still does not compile or exercise fsck/extract/CLI/FUSE, and it is not a full filesystem safety validation.

## Fsck, extraction, and end-to-end volume lifecycle

New operational modules now complete the current volume lifecycle integration:

- `src/fsck.rs`: read-only verification uses a read-only `Mmap`; repair mode uses a writable mapping only when explicitly requested. It validates both superblock copies and their generation chain, can mirror a valid superblock to a damaged/stale copy, verifies active/quarantine/RAG trees, audits records and payload extents, and checks RAG endpoints/resonance. Repair is limited to superblock replica reconciliation; it does not repair damaged data, B+ tree pages, or payload extents.
- `src/extract.rs`: validates superblocks and all three trees, checks active/quarantine state and payload digests, rejects traversal and symlinked output components, preserves quarantine-relative paths, and refuses to overwrite existing files. It stages each extracted file and publishes it using a same-directory hard link, so an existing destination is not replaced.
- `src/compression.rs`: compressed extents now carry an explicit frame containing original length and compressed length. Decoders verify exact payload size and require all remaining block padding to be zero. This resolves the fact that extent metadata stores allocated block count and original payload length but not compressed byte length.

The isolated harness now compiles layout, B+ tree, policy, compression, ingest, mkfs, fsck, and extraction together. The latest successful CI run passed Rust parsing and **36 unit tests plus 1 end-to-end integration test**. The integration test performs format → ingest → fsck → extract and verifies the restored JSON payload.

This is still not a full production filesystem crate. CLI/FUSE wiring, dependency pinning/lockfile, platform-specific crash semantics, concurrent-writer coordination, fuzzing, power-loss testing, and broad corruption-recovery testing remain outstanding. Fsck repair is intentionally limited to superblock copies.

## Complete crate and CLI milestone

A complete crate root now exists at `implementation/cucfs-v2.1/Cargo.toml`, with `src/lib.rs` exposing the eight integration modules and `src/main.rs` providing the CLI. The former `policy-check/` harness has been removed because it is superseded by the actual crate build.

The CLI supports `mkfs`, `ingest`, `fsck`, and `extract` with checked argument parsing and nonzero error exits. The recovered `mount` command is deliberately disabled: the historical FUSE code only lists the root and quarantine directory and has no functional file lookup/read/write implementation. It also contains malformed Rust types and a leaked file descriptor pattern. We will not expose that skeleton as a working mount.

The complete crate CI run passed: 36 library unit tests, 3 CLI parser/guard tests, and 1 end-to-end format → ingest → fsck → extract test. This is a full compile/test of the current operational modules, but not a FUSE implementation or production safety certification. A generated Cargo.lock is now committed. CI tests with `--locked`; dependency refresh is an explicit workflow-dispatch option (`refresh_lockfile=true`) that regenerates and commits the lock on the selected branch.
