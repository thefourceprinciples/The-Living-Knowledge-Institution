# Core module reconstruction — phase 1

**Status:** two complete source candidates recovered; policy module remains an incomplete fragment.  
**Canonical status:** none. These are review candidates, not a release-ready crate.

## Candidate files

| Candidate | Origin | Source state | Promotion decision |
|---|---|---|---|
| `layout-v2.rs.candidate` | v2 development record, section `src/layout.rs` | Complete fenced source block, 153 lines | Retain as v2 layout candidate; compare with v2.1 before freezing |
| `btree-v2.rs.candidate` | v2 development record, standalone B+ tree code block 33 | Complete fenced source block, 215 lines | Retain as v2 B+ tree candidate; compare with v2.1 tree implementation |
| `policy-v2.1.fragment.txt` | v2.1 development record, fenced code block 4 | 294 lines but truncated mid-`match` expression | Do not compile or promote |

## Important findings

### Layout

The v2 source gives explicit `#[repr(C)]` structures and compile-time size assertions for:
- 4096-byte `SuperblockV2`
- 24-byte `ExtentRun`
- 256-byte `StalkRecordV2`
- 64-byte `RagEdgeV2`

The source describes a fixed 4 KiB block size and BLAKE3 checksums. This is a recoverable v2 layout snapshot, not yet the v2.1 canonical format. Endianness, alignment portability, reserved-byte validation, and format-version migration still require explicit tests/specification.

### B+ tree

The v2 B+ tree block is syntactically complete as a source excerpt and defines internal routing entries, page headers, leaf structures, write/read helpers, and page verification. It depends on the v2 layout types and bytemuck/BLAKE3.

It must not be paired automatically with v2.1 ingestion: the later transcript describes expanded tree publication and may change page/root assumptions. The v2.1 bootstrap-script rendition is transcript-escaped and must be reconstructed independently.

### Policy

The v2.1 policy source block ends in the middle of the evaluator dispatch. The separate earlier policy block also ends mid-function. Neither is a complete module. The fragment is retained as evidence only.

The policy implementation also needs design corrections before promotion:
- Replace ad-hoc JSON key scanning with a real JSON parser and JSON Schema Draft 2020-12 validation.
- Replace comma splitting with a standards-compliant CSV parser.
- Replace delimiter heuristics with language-specific parsers/compilers.
- Resolve policy paths only after canonicalizing and proving containment beneath the configured root.
- Treat failure to launch a configured validator as failure, and do not execute untrusted shell command strings.

## Compatibility gates before crate assembly

1. Compare every v2.1 layout definition against the v2 candidate field-by-field.
2. Compare v2 and v2.1 B+ tree page headers, routing entry layouts, node capacities, root semantics, and checksum ranges.
3. Reconstruct the complete v2.1 policy module from independently complete source submissions; do not infer missing tail code.
4. Recover matching v2.1 `ingest.rs`, `fsck.rs`, and `main.rs` revisions.
5. Add byte-level golden fixtures and compile-time size tests.
6. Add corruption, bounds, read-only verification, interrupted-commit, and recovery tests.
7. Create `Cargo.toml` only after the module API and dependency set are reconciled.

## Verification performed

- Source blocks were fetched from the preserved historical records and copied without semantic edits into candidate files.
- Candidate line counts and block boundaries were checked.
- No Rust compiler or Cargo test suite was run.
- No candidate is claimed to compile or pass tests.


## Phase 2 — v2.1 layout and B+ tree recovery

Two additional v2.1 sources were recovered from the generated setup script's here-documents:

- `layout-v2.1.rs.candidate` — complete `src/layout.rs` here-doc, 142 lines.
- `btree-v2.1.rs.candidate` — complete `src/btree.rs` here-doc, 772 lines after reversing transcript-added Markdown escapes on punctuation. The underlying code was not semantically rewritten.

### Compatibility result: layout

The v2 and v2.1 layout modules are structurally identical after removing comments and whitespace. The v2.1 version omits explanatory comments and has fewer lines, but the normalized Rust tokens match. This supports treating the v2 layout as the same format revision represented in v2.1; it does not by itself prove portability or correctness.

### B+ tree result

The v2.1 B+ tree is a substantially expanded implementation candidate compared with the shorter v2 excerpt. It includes a dynamic block allocator, B+ tree page creation/verification, hierarchy construction, and traversal/readback routines. The recovered here-doc is mechanically de-escaped because the transcript escaped Rust punctuation for Markdown display. That normalization is recorded and must be reviewed before compilation.

### Remaining policy blocker

The policy module is not present as a complete clean here-doc in the recovered setup script. The visible standalone policy blocks end mid-function. The policy candidate remains incomplete; no missing code has been invented.

### Next gates

1. Review the mechanically de-escaped v2.1 B+ tree for transcript damage and compare it against the ingestion and daemon call sites.
2. Recover the complete policy module from any additional source submission; otherwise record it as a reconstruction task requiring a new implementation, not source recovery.
3. Recover the matching v2.1 `compression.rs`, `mkfs.rs`, `fsck.rs`, `ingest.rs`, `extract.rs`, and `main.rs` here-docs.
4. Build a Cargo workspace only after all module APIs are reconciled.
5. Add golden layout tests and fault-injection recovery tests before treating the filesystem as safe for real data.

No compiler or test execution was performed in this phase.


### Transcript cleanup note

The v2.1 B+ tree here-doc contained one transcript-inserted Markdown fence and the phrase `Use code with caution.` inside a Rust error-construction expression. Those 29 transcript-only characters were removed; the Rust expression itself was retained. A post-write fetch confirmed that the candidate no longer contains that marker or Markdown fences. This is a mechanical transcript cleanup, not a compile verification.

### Source completeness boundary

The v2.1 setup script contains complete here-docs for `layout.rs` and `btree.rs`, but not a complete set of all required modules. The policy material remains separate and truncated; matching complete here-docs for compression, mkfs, fsck, ingest, extract, and main were not all recoverable from that setup-script section. Those modules must be sourced from their own complete submissions or reimplemented transparently as new code with new provenance.


## Phase 3 — v2.1 supporting-module recovery

The preserved v2.1 record contains additional complete source here-documents. The following were extracted from the generated bootstrap-script section, with transcript-added backslash escapes before punctuation mechanically removed. They remain candidates, not validated implementation files.

| Candidate | Recovered content | Status |
|---|---|---|
| `compression-v2.1.rs.candidate` | `src/compression.rs` | Complete here-doc boundary recovered |
| `policy-v2.1.rs.candidate` | `src/policy.rs` | Complete here-doc boundary recovered; implementation has known validation/security defects |
| `mkfs-v2.1.rs.candidate` | `src/mkfs.rs` | Complete here-doc boundary recovered |
| `fsck-v2.1.rs.candidate` | `src/fsck.rs` | Complete here-doc boundary recovered |
| `extract-v2.1.rs.candidate` | `src/extract.rs` | Complete here-doc boundary recovered |
| `main-v2.1.rs.candidate` | `src/main.rs` | Complete here-doc boundary recovered |
| `ingest-v2.1.fragment.txt` | `src/ingest.rs` | **Not promoted:** transcript continuation text and an embedded Markdown fence interrupt the here-doc body; preserve as fragment only |

### Transcript normalization

- The bootstrap script encodes source punctuation with Markdown backslash escapes. The recovered Rust candidates reverse those escapes mechanically.
- The extraction stops at the corresponding here-doc terminator.
- No semantic code changes or inferred missing logic were applied.
- The ingest body contains an inserted continuation instruction and a fenced source excerpt inside the apparent here-doc. It is not safe to present as a clean Rust source file; it remains a fragment pending reconstruction from independent submissions.
- Candidate files are not compiled. A complete here-doc boundary does not guarantee syntactic validity, module compatibility, safe behavior, or a coherent disk format.

### Newly visible blockers

- `policy-v2.1.rs.candidate` is a complete historical source snapshot but its policy parser is ad hoc, JSON validation is not JSON Schema, CSV parsing is simplistic, path containment is not canonicalized, and linter execution uses a shell command. It is recoverable history, not acceptable production policy code.
- `fsck-v2.1.rs.candidate` and `extract-v2.1.rs.candidate` must be reviewed for bounds checks, read-only mapping behavior, untrusted on-disk lengths, and path traversal before any use.
- `main-v2.1.rs.candidate` includes the daemon/CLI wiring but depends on the full set of modules and platform-specific FUSE support.
- `ingest.rs` remains the major missing source module. Do not fill its gaps by guessing from function names or downstream call sites.

### Next gates

1. Recover a clean ingest submission from the earlier v2/v2.1 conversation records or mark it as a transparent rewrite.
2. Compare every recovered module's imports, public functions, struct fields, and call sites against the recovered B+ tree.
3. Review the full candidate sources for transcript artifacts and logic defects.
4. Only then assemble a buildable crate and run CI in GitHub Actions.
5. Do not use CUCFS for irreplaceable data until crash-consistency and corruption-recovery tests pass.

No Rust compilation or Cargo test execution was performed in this phase.


### Additional ingest source check

A separate v2.1 conversation submission titled "Updated `src/ingest.rs` (Policy-Aware Multi-Page B+ Tree Ingestion)" was recovered as `ingest-v2.1-policy-aware.fragment.txt` (270 lines). It ends inside the per-file policy evaluation section, before the function and module are closed. It is therefore an independent, more focused fragment, not a complete source module.

A focused recovery pass found a complete, separately fenced **v2.0** ingest submission in the v2.0 archive. It is preserved as `ingest-v2.rs.candidate` with source boundaries, blob provenance, and mechanical normalization documented. The 859-line block contains `IngestOptions` and `ingest_into_volume`; coarse brace counts balance, but the source contains a suspicious `sum::()` expression and has not been compiled or tested.

This does **not** fill the v2.1 gap. The v2.0 source depends on the v2.0 layout/compression API and does not implement the v2.1 policy-aware interface. The v2.1 bootstrap-script rendition remains transcript-contaminated, and the separate policy-aware submission ends mid-function.

**Decision:** historical ingest source is now recovered for v2.0 only. The v2.1 source-module gap remains. Do not mix versions or silently adapt the v2.0 candidate. Continue searching for a complete v2.1 submission; if none exists, request explicit authorization for a separately labeled new implementation.


## Phase 4 — static interface audit

Added `recovery/cucfs/INTERFACE_AUDIT.md` documenting the candidate dependency graph, public API surface, normalization correction, and build/safety blockers.

The initial extraction left some escaped underscores in Rust identifiers. This was corrected mechanically across the eight v2.1 Rust candidates. Remaining backslashes are legitimate Rust string/byte escapes. A static text scan found no Markdown fences, transcript phrases, escaped identifiers, TODO/FIXME markers, or `unimplemented!` markers; one ellipsis token in `main` requires manual inspection. This is not a Rust parser or compilation result.

The interface audit confirms a hard compile blocker: `main.rs` imports `crate::ingest::{ingest_into_volume, IngestOptions}`, but only incomplete ingest fragments have been recovered. No crate manifest or compile/test evidence is established. See the audit for required next gates.

### Final targeted v2.1 ingest search

The full v2.1 transcript was searched again for complete ingest submissions and continuation boundaries. No complete, internally consistent v2.1 policy-aware `ingest.rs` could be recovered:

- The explicit “complete file” replacement is only 271 lines and stops inside `ingest_into_volume`, before policy evaluation and function closure.
- The bootstrap-script version is interrupted inside `compute_rune_resonance`. A later response labeled as its continuation starts at `fn sign_rag_edge`, then proceeds through `collect_items` and the ingest body. It does not continue the interrupted function at the point of interruption. The later transcript tail is escaped and cannot be joined without reconstructing missing/duplicated structure.

These are useful corroborating fragments, not a complete source file. They remain fragments; no stitching or inferred code was added.

**Final recovery status:** v2.0 has a separate complete historical ingest candidate (still uncompiled and requiring review). v2.1 remains incomplete. To proceed with v2.1, either explicitly authorize a newly authored implementation with separate provenance, or leave the historical recovery incomplete. No v2.1 implementation was created during this recovery pass.

### Authorized new v2.1 ingest implementation

The steward authorized a new implementation after the final historical recovery search. The new code is stored separately at `implementation/cucfs-v2.1/src/ingest.rs`, with provenance and integration limits in `implementation/cucfs-v2.1/INGEST_IMPLEMENTATION_NOTES.md`. It is not historical source and does not modify or replace the recovered fragments.

A parser-only GitHub Actions workflow has been added. The initial run attempted to check out an earlier branch SHA after the branch had advanced and failed during checkout, before Rust installation or source parsing. A new run for the latest branch head is pending. No compiler/type-check, Cargo tests, runtime tests, or filesystem safety tests have been completed.

The historical candidate set remains distinct from this implementation. The implementation must not be wired into the executable candidate crate until the policy module is repaired, the B+ tree reader is hardened, and the integration/test gates in the implementation notes pass.

### Clean v2.1 policy integration implementation

A newly authored integration policy module now lives at `implementation/cucfs-v2.1/src/policy.rs`; it is not recovered historical source. The malformed historical policy candidate remains unchanged in the recovery archive. The new module avoids shell execution, uses real JSON parsing, and labels its limited structural checks accurately.

An isolated test harness was added under `implementation/cucfs-v2.1/policy-check/`. The parser/test workflow now downloads a GitHub source archive instead of using Git checkout, addressing the observed SHA-256 object-format incompatibility. No passing CI result is claimed until the latest workflow completes.

### B+ tree and layout integration implementation

New integration sources are present under `implementation/cucfs-v2.1/src/`:

- `layout.rs`: integration copy of the recovered layout candidate with a documented `RagEdgeV2` field-order correction to make the record exactly 64 bytes, matching the B+ tree slot and 48-byte digest-input boundary. Historical source remains unchanged.
- `btree.rs`: newly authored fail-closed reader/writer and allocator, with bounds checks, page/child digest validation, duplicate/cycle detection, depth limit, ordered-key checks, leaf-chain validation, and record checks.
- `policy.rs`: newly authored structural policy evaluator; no shell execution.

The isolated harness compiles layout, B+ tree, and policy together. Latest observed CI passed source parsing and all 16 unit tests. The ingest file is syntax-parsed only and has not been type-checked against the full module graph. No filesystem image, corruption, crash, or round-trip end-to-end validation has been completed.

### Genesis formatter integration

A new formatter is present at `implementation/cucfs-v2.1/src/mkfs.rs`. It writes a genesis image through a same-directory temporary file and rename, validates volume geometry/configuration, rejects symlink targets, and requires explicit overwrite permission.

The B+ tree now matches the genesis layout: roots at blocks 2-4 are readable and reclaimable, block 5 is reserved for genesis payload, and fresh allocation starts at block 6. The isolated harness exercises formatted genesis volumes and the fixed roots.

Latest observed CI on the formatter implementation passed parsing and **25 tests (0 failures)**. A follow-up cleanup commit is pending its own run. Fsck/extract integration and real-volume safety validation remain outstanding.

### Fsck and extraction integration

Newly authored operational modules are present at `implementation/cucfs-v2.1/src/fsck.rs` and `src/extract.rs`.

- Fsck maps read-only unless explicit repair is requested; repair only reconciles superblock replicas and does not reconstruct damaged data/pages.
- Extraction validates tree/payload integrity, rejects unsafe traversal and symlinked output components, preserves quarantine-relative paths, and never overwrites an existing destination.
- Compression frames now encode both original and compressed byte lengths and require zero block padding.

The isolated harness compiles layout, B+ tree, policy, compression, ingest, mkfs, fsck, and extract together. Latest CI passed **36 unit tests and 1 end-to-end format → ingest → fsck → extract integration test**. CLI/FUSE, dependency pinning, concurrency, crash, fuzz, and broad corruption-recovery gates remain.

### Complete crate and CLI integration

The current operational modules are now exposed through a real crate manifest and library root. The CLI provides mkfs, ingest, fsck, and extract with checked argument parsing. Mount is deliberately disabled because the recovered FUSE daemon is an incomplete directory skeleton, not a working filesystem. The superseded isolated `policy-check/` harness has been removed.

Latest complete-crate CI passed 36 library unit tests, 3 CLI tests, and 1 end-to-end format → ingest → fsck → extract test. A generated Cargo.lock is now committed and CI uses `--locked`. Dependency refresh is explicit through the workflow-dispatch input `refresh_lockfile=true`. FUSE, CLI-to-real-device safety, concurrency, crash, fuzz, and broad corruption-recovery gates remain.
