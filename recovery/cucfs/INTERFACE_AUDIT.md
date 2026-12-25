# CUCFS v2.1 Candidate Interface Audit

**Status:** static source inspection only  
**Scope:** recovered v2.1 candidate modules on this branch  
**Not performed:** Rust compilation, Cargo tests, runtime tests, filesystem image validation, or security certification.

## 1. Candidate inventory

| Module | Candidate file | Interface role | Current disposition |
|---|---|---|---|
| layout | `layout-v2.1.rs.candidate` | On-disk structs, flags, codecs, MAC/signature helpers | Candidate |
| btree | `btree-v2.1.rs.candidate` | Page packing, allocator, tree write/read traversal | Candidate |
| compression | `compression-v2.1.rs.candidate` | Codec selection and slab compression/decompression | Candidate |
| policy | `policy-v2.1.rs.candidate` | Path policy resolution and domain evaluators | Candidate; unsafe/inadequate policy implementation |
| mkfs | `mkfs-v2.1.rs.candidate` | Volume initialization | Candidate |
| fsck | `fsck-v2.1.rs.candidate` | Volume verification/audit | Candidate; requires safety review |
| extract | `extract-v2.1.rs.candidate` | Volume extraction | Candidate; requires path/bounds review |
| main | `main-v2.1.rs.candidate` | CLI and FUSE daemon wiring | Candidate; depends on missing ingest module |
| ingest | two `*.fragment.txt` files | Ingestion | **Incomplete; no complete source module recovered** |

## 2. Cross-module dependency map

- `btree` depends on `layout`.
- `compression` depends on `layout`.
- `policy` depends on `compression`.
- `mkfs` depends on `btree` and `layout`.
- `fsck` depends on `btree`, `compression`, and `layout`.
- `extract` depends on `btree`, `compression`, and `layout`.
- `main` declares `btree`, `compression`, `extract`, `fsck`, `ingest`, `layout`, `mkfs`, and `policy`; it imports ingestion functions/types from `crate::ingest`.

The missing complete `ingest` module is a hard compile blocker for the recovered `main.rs`. This is not a minor optional feature: the CLI imports `ingest_into_volume` and `IngestOptions`.

## 3. Public API surface observed

### layout
Defines `SuperblockV2`, `ExtentRun`, `StalkRecordV2`, and `RagEdgeV2`; associated MAC verification methods; and `compute_lsh_sig`.

### btree
Exports:
- `DynamicBlockAllocator::{new, alloc_block, alloc_contiguous, free_block, free_count}`
- `pack_stalk_leaf_page`, `pack_rag_leaf_page`, `pack_internal_node_page`
- `verify_btree_page`
- `write_stalk_btree`, `write_rag_btree`
- `read_all_stalks_from_btree`, `read_all_rag_edges_from_btree`

### compression
Exports:
- `is_precompressed_magic`
- `select_profile_for_uri`
- `compress_slab`, `decompress_slab`
- `blocks_for_slab`

### policy
Exports:
- `DomainPolicy::{with_default_drift, from_json_str}`
- `resolve_policy_for_path`
- `evaluate_with_policy`

### mkfs / fsck / extract
Expose `format_volume`, `verify_volume`, and `extract_from_volume`, respectively, with option structs.

## 4. Mechanical normalization correction

The first extraction pass left some transcript-escaped underscores in identifiers such as `BLOCK\_SIZE`. The candidate Rust files in this branch have since been normalized by removing a backslash before punctuation, including underscores. Remaining backslashes found in the source are legitimate Rust string/byte escapes (for example, hexadecimal byte escapes, newline escapes, and NUL escapes).

A static scan found no Markdown code fences, transcript phrases, escaped identifiers, TODO/FIXME markers, or `unimplemented!` markers in the eight candidate Rust files. The only ellipsis token found in `main` is the conventional CLI usage placeholder (`...`), not an apparent source omission. This scan is not a parser and cannot establish Rust syntax correctness.

## 5. Compatibility and build blockers

1. **Missing ingest module:** `main.rs` imports `crate::ingest::{ingest_into_volume, IngestOptions}`; neither recovered ingest fragment is complete.
2. **No canonical crate manifest:** the recovery set does not yet establish a single authoritative `Cargo.toml`, dependency versions, feature flags, or supported target matrix.
3. **No compile evidence:** signatures and imports have only been inspected textually. Type-level incompatibilities may remain.
4. **B+ tree and disk layout coupling:** page sizes, record sizes, offsets, allocator assumptions, root pointers, and superblock fields must be cross-checked together before any crate is assembled.
5. **Platform coupling:** the daemon imports FUSE interfaces and Unix file-permission APIs. Supported operating systems and FUSE version must be explicit.
6. **Policy safety:** the historical policy implementation does not provide real JSON Schema Draft 2020-12 validation; its CSV parsing is simplistic; path containment must be enforced after canonicalization; and external linter execution must not trust arbitrary shell command strings or treat launch failure as success.
7. **Filesystem safety:** verification and extraction must be reviewed for untrusted on-disk lengths, integer overflow, checked block-to-byte arithmetic, read-only mapping behavior, symlink/path traversal, and crash-consistency guarantees.

## 6. Required next sequence

1. Keep recovered candidates immutable as historical evidence.
2. Recover or explicitly authorize a newly authored ingest implementation with separate provenance; do not splice guessed code into the historical fragment.
3. Establish a manifest from imports actually used, pin dependency versions, and document supported targets.
4. Perform a field/offset/API compatibility review across layout, B+ tree, mkfs, fsck, extract, and main.
5. Build a separate integration branch using copies of candidate files; never rename historical candidates into production source until reviewed.
6. Add tests for format/round-trip, malformed and truncated volumes, corrupted pages, allocator boundaries, interrupted writes, symlink/path traversal, and policy evaluator failure modes.
7. Run CI through GitHub Actions and record exact results. Until then, do not claim the source compiles or use it for irreplaceable data.

## 7. Conclusion

The recovered v2.1 record now provides a substantial historical source set, but not a complete, verified filesystem implementation. The immediate blocker is ingestion; the larger blocker is the absence of an integrated, tested crate and validated disk-format/recovery behavior.

## 8. Historical ingest recovery pass — v2.0

A focused search of the preserved v2.0 transcript found a complete, separately fenced `src/ingest.rs` submission. It is now preserved as:

- `recovery/cucfs/candidates/ingest-v2.rs.candidate`

The recovered block is 859 source lines and includes `IngestOptions`, directory collection, and `ingest_into_volume`. It was extracted from the v2.0 archive without authoring missing code. The extraction removed the language label and mechanically reversed escaped Markdown punctuation. Provenance and extraction boundaries are recorded in the candidate file.

This resolves the historical-source gap for **v2.0 only**. It does **not** resolve the v2.1 build blocker: the v2.0 module imports the v2.0 compression/layout API and contains no v2.1 policy integration. It must not be silently wired into the v2.1 `main.rs`.

A coarse delimiter check found balanced braces, but static inspection also exposed at least one suspicious expression in the recovered text: `sum::()`. This is a source defect or transcript corruption requiring review; it has not been repaired. No Rust parser, compiler, Cargo build, or tests were run.

The v2.1 ingest submissions remain incomplete:
- the bootstrap-script ingest block is contaminated by transcript/continuation text;
- the separate policy-aware submission ends mid-function;
- neither is a complete v2.1 module.

**Updated conclusion:** a complete v2.0 ingest candidate has been recovered, but v2.1 still lacks a complete policy-aware ingest module. Keep both versions distinct. Next, compare the v2.0 ingest API against the v2.0 layout/B+ tree/compression candidates, then continue searching for a complete v2.1 source block. If none exists, obtain explicit authorization before creating a new v2.1 implementation.

## 9. Final targeted v2.1 ingest search

A second targeted pass over the complete preserved v2.1 transcript found two additional source submissions, but neither can be promoted as a complete, coherent module:

1. **Policy-aware drop-in replacement:** the block beginning after “Replace `cucfs-v2/src/ingest.rs` with this complete file” contains 271 lines and ends inside `ingest_into_volume`, immediately before the per-file policy evaluation. It has no closing function/module structure.
2. **Bootstrap-script continuation:** a later setup-script transcript starts an ingest here-document with imports, `IngestOptions`, and the beginning of `compute_rune_resonance`. The response is interrupted inside that function. A later response labeled as the remainder starts with `fn sign_rag_edge` and `collect_items`, then provides a further continuation through the ingest body. However, that continuation does not close the interrupted `compute_rune_resonance` at the interruption point; it starts a new function instead. The subsequent raw transcript text contains escaped shell/source lines and transcript formatting, and cannot be unambiguously joined into one exact source file without editorial reconstruction.

The two submissions therefore corroborate much of the intended v2.1 ingest design (multi-page B+ tree integration, directory traversal, policy resolution/evaluation, quarantine, and RAG edge rebuilding), but they do not provide an unambiguous, complete source file with verifiable boundaries. We must not stitch them together by guessing where omitted or duplicated sections belong.

**Final recovery finding:** no complete, internally consistent v2.1 policy-aware `ingest.rs` was recovered from the preserved v2.1 transcript. The existing fragments remain preserved unchanged. The complete v2.0 ingest candidate remains a separate version and is not a substitute.

**Next decision:** either (a) authorize a new v2.1 ingest implementation, explicitly marked as newly authored and based on documented v2.1 interfaces/requirements, or (b) keep v2.1 historical recovery incomplete and defer implementation. No new v2.1 source has been authored in this recovery pass.

## 10. Newly authored v2.1 ingest implementation

After explicit steward authorization, a new implementation was created at:

- `implementation/cucfs-v2.1/src/ingest.rs`
- `implementation/cucfs-v2.1/INGEST_IMPLEMENTATION_NOTES.md`

This is newly authored code, not reconstructed history. It is deliberately outside `recovery/`; the historical v2.1 fragments and v2.0 candidate remain unchanged.

The implementation follows the recovered ingest call shape and intended candidate APIs. It adds strict allowlisted JSON policy parsing (with no shell-linter support), source/target symlink rejection, canonical source/policy containment, URI validation, evaluator numeric/digest checks, record/extent checks, and full-image staging followed by same-directory temporary-file replacement.

### Current integration blockers

- The recovered `policy-v2.1.rs.candidate` is not valid Rust as currently preserved: it contains malformed function signatures/expressions and incomplete generic type annotations. The new implementation expects the intended API and a repaired integration policy module.
- The existing B+ tree reader still needs cycle detection, duplicate-page detection, page-count/offset hardening, and safer handling of malformed images before it can be trusted on untrusted volumes.
- No canonical `Cargo.toml` or pinned dependency set exists yet. The new source additionally requires `serde_json`.
- The source has not completed its parser-only GitHub Actions check at the time of this audit update. A successful parser check would still not be a Cargo type-check or runtime validation.

**Disposition:** review candidate only. Do not wire into the recovered `main.rs`, merge as production code, or use on irreplaceable data until the policy/B+ tree integration blockers and full test gates are resolved.

## 11. Clean v2.1 policy integration module

A newly authored policy implementation was added at `implementation/cucfs-v2.1/src/policy.rs`. The historical `recovery/cucfs/candidates/policy-v2.1.rs.candidate` remains untouched.

The new module preserves the ingest-facing `DomainPolicy` fields and `evaluate_with_policy` function. It removes shell execution entirely, parses JSON with `serde_json`, checks configured required keys as actual top-level JSON object members, performs quoted-field and consistent-column checks for CSV, checks known container signatures, and limits source-code evaluation to delimiter/string/comment balance. Its diagnostics explicitly avoid claiming JSON Schema validation, language parsing, media decoding, or semantic truth.

A focused test harness was added at `implementation/cucfs-v2.1/policy-check/`. Its dependencies are for the isolated policy harness only; there is still no canonical complete CUCFS Cargo manifest. A new workflow obtains source through the GitHub tarball API rather than Git checkout because the repository's SHA-256 Git object format caused the standard checkout action to fail with a client SHA-1/server SHA-256 mismatch.

**Current status:** code and tests authored; latest workflow result must be inspected before claiming parser or unit-test success. The ingest and policy modules are not yet compiled together with the other recovered candidates.

## 12. B+ tree and on-disk layout integration findings

The recovered `btree-v2.1.rs.candidate` has serious reader hazards: unchecked block-to-byte slicing, potentially unaligned `bytemuck::from_bytes`, no cycle/duplicate-page detection, no traversal-depth bound, no leaf-chain verification, and incomplete validation of page headers, unused bytes, key order, and record digests. The candidate also contains a malformed section in `pack_internal_node_page`; it is not a validated Rust module.

A new integration implementation was added at `implementation/cucfs-v2.1/src/btree.rs`. It uses checked image geometry/offsets, unaligned-safe decoding, BLAKE3 page and child-digest checks, strict count/padding/header validation, ordered key checks, bounded traversal, duplicate/cycle rejection, leaf-chain verification, and stalk/RAG record validation. It also replaces the allocator's duplicate-prone free vector with a set and checked contiguous-allocation arithmetic.

The recovered layout candidate has a structural contradiction: `RagEdgeV2` is asserted and consumed as 64 bytes, but its `repr(C)` field ordering produces 72 bytes because the reserved 4-byte field follows an 8-byte-aligned timestamp. The new integration copy reorders the explicit reserved bytes before the timestamp, yielding the 64-byte layout required by the 64-byte B+ tree slot and the 48-byte digest-input boundary. The archived candidate is not changed. This is an integration-format decision that must be reviewed before any production format is frozen.

The isolated harness now compiles `layout.rs`, `btree.rs`, and `policy.rs` together. Latest observed CI: Rust parsing passed and 16 unit tests passed (0 failures). Ingest is syntax-parsed only; the complete module graph is not type-checked. No real volume images, fuzz tests, crash tests, or recovery tests have been run.

## 14. Genesis volume layout and mkfs integration

The recovered mkfs candidate formats the initial roots at blocks 2, 3, and 4, reserves block 5 for the genesis payload, and sets the fresh-allocation high-water mark to block 6. The prior B+ tree integration rejected all page blocks below 6, which would have made every freshly formatted image unreadable. The B+ tree integration now explicitly accepts tree pages in blocks 2-4, reserves block 5, starts fresh allocation at 6, and permits reclaimed root pages 2-4 to re-enter the allocator after copy-on-write replacement.

A new formatter at `implementation/cucfs-v2.1/src/mkfs.rs` writes the genesis image to a same-directory temporary file, syncs it, and renames it into place. It validates block alignment and configuration values, rejects symlink targets, and requires an explicit overwrite option for an existing regular file. The integration harness verifies a formatted image by reading all three genesis roots and checking the superblock/root digest relationship.

Latest observed CI on the formatter implementation passed Rust parsing and 25 unit tests. A follow-up cleanup commit remains to be confirmed. Fsck/extract are not yet integrated; no actual fsck repair or extraction workflow has been tested.

## 15. Fsck, extraction, and extent framing integration

A newly authored `src/fsck.rs` now uses a read-only memory map when repair is disabled and a writable map only for explicit repair. It validates primary/backup superblocks and their generation chain, verifies the active root digest, traverses all three B+ trees, audits records and payload extents, and checks RAG edge endpoints/resonance. Its repair scope is limited to mirroring a valid superblock; it does not reconstruct damaged B+ tree pages or payload data.

A newly authored `src/extract.rs` validates superblock and tree integrity, validates active/quarantine state, checks payload digests, rejects traversal and symlinked output paths, preserves relative paths under a quarantine directory, and refuses to overwrite existing files. It stages each output file and publishes it through a same-directory hard link. This avoids replacing an existing destination, though directory-component checks are not a race-proof openat/O_NOFOLLOW design against a concurrent hostile writer.

Compression framing was updated because the extent stores block_count and original byte_length but no compressed byte length. LZ4 and Zstandard payloads now carry an explicit original-length and compressed-length prefix. Decoding checks both lengths and verifies zero-filled block padding. Uncompressed extents likewise require zero padding after the declared payload.

The integration harness now compiles layout, B+ tree, policy, compression, ingest, mkfs, fsck, and extract together. Latest successful CI: source parsing passed, **36 unit tests passed**, and the end-to-end format → ingest → fsck → extract test passed. This is not a full CLI/FUSE crate build or production safety validation.

## 16. CLI and FUSE entry-point audit

The recovered `main-v2.1.rs.candidate` is not a buildable or functional executable. It contains incomplete generic types (`Result`, `Vec`, `Option`), an invalid FUSE request lifetime signature, an incomplete directory-only filesystem implementation, and a mount command that advertises functionality without implementing file reads or writes. It also verifies only the primary superblock and uses `std::mem::forget(file)`, leaking the backing descriptor. The custom `passthrough` mount option does not provide the missing filesystem operations.

A new complete crate root was added:
- `implementation/cucfs-v2.1/Cargo.toml`
- `implementation/cucfs-v2.1/src/lib.rs`
- `implementation/cucfs-v2.1/src/main.rs`
- `implementation/cucfs-v2.1/CLI.md`

The CLI supports mkfs, ingest, fsck, and extract. Mount is explicitly disabled until a complete read-only FUSE implementation exists. The complete crate compiled and passed 36 library unit tests, 3 CLI tests, and 1 end-to-end volume round-trip test in GitHub Actions. The former isolated `policy-check/` harness was removed as redundant.

The crate now includes a generated Cargo.lock. CI uses `cargo test --locked`; dependency updates require an explicit workflow dispatch with `refresh_lockfile=true`, after which the generated lock is committed back to the selected branch. No FUSE mounting, concurrent-writer, power-loss, or broad fuzz/corruption testing has been performed.
