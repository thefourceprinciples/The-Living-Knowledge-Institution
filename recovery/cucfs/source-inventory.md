# CUCFS Canonical Source Recovery Inventory

**Recovery phase:** 1 — provenance, source-family identification, and promotion boundary  
**Status:** source candidates identified; canonical implementation not yet reconstructed  
**Date:** 2026-12-25

## Purpose

This inventory records what can be recovered from the three preserved development records without pretending that transcript fragments are a complete, coherent source tree. It is deliberately conservative: no fragment is promoted to `src/`, no binary format is declared frozen, and no test is reported as passing.

## Immutable source records

| Historical record | Repository path | Blob SHA-256-like Git blob identifier | Bytes/chars observed | Role |
|---|---|---|---:|---|
| CUCFS v1 | `archive/development-records/cucfs/CUCFS_v1_test` | `57dd698ac8008ae9926fa41ef4f828fbb82f6dd3eea6a0ef8ec084f0ad9ca169` | 350,144 chars | Python/FUSE v0.1–v0.4 lineage, CLI tools, RAG graph, Hoshi bridge, test-suite material |
| CUCFS v2 | `archive/development-records/cucfs/CUCFS_v2_test` | `25601fbcfdb27d18afccf4f6f52005d895883c86f45ddfc1f39ae9931e0d8d55` | 305,637 chars | Python benchmark, Rust native-engine proposal and implementation fragments, binary layouts, mkfs/fsck/ingest/compression/FUSE |
| CUCFS v2.1 | `archive/development-records/cucfs/CUCFS_v2.1_test` | `d650e185d5fdbb67962a1cd6c3b0c0849fd56c6f336e86c9374c75c712efa073` | 190,123 chars | Policy evaluator, policy-aware ingestion, B+ tree/daemon fragments, integration-test material and bootstrap-script fragments |

The identifiers above are Git blob object IDs returned by GitHub, **not SHA-256 hashes of the file contents**. They are recorded to identify the exact archived objects.

## Recovered source families

### v1 — Python implementation lineage

The v1 record contains identifiable source submissions for:

- `cucfs_tools.py` — formatting and verification CLI; initial 0.1.0 and later 0.2.0 variants.
- `mount_cucfs.py` — FUSE driver; identifiable 0.1.0, 0.2.0, 0.3.0, and 0.4.0 revisions.
- `rag_graph.py` — 64-byte resonance-edge serialization and graph tooling.
- `cucfs_hoshi_bridge.py` — multiple bridge revisions, including later sheaf-gluing/healing behavior.
- `test_cucfs_suite.py` — end-to-end test-suite submission.

**Recovery decision:** treat v1 as a distinct historical Python implementation family. Do not mechanically port it into the v2 Rust layout. Its on-disk format, migration path, and test results need independent verification.

### v2 — Rust engine lineage

Identifiable Rust source families include:

- `layout.rs` — `SuperblockV2`, `ExtentRun`, `StalkRecordV2`, `RagEdgeV2`, constants, and size assertions.
- `mkfs.rs` — `format_volume` and initial volume/superblock/record creation.
- `compression.rs` — slab compression/decompression and codec selection.
- `btree.rs` — B+ tree page and indexing routines in later material.
- `fsck.rs` — `verify_volume` and record/extent/edge checks.
- `ingest.rs` — `ingest_into_volume`, directory collection, extent allocation, and record creation.
- `main.rs` — CLI/FUSE daemon entry point.
- Integration-test fragments — including `test_cucfs_v2_full_roundtrip_and_sb_recovery`.

The record contains more than one revision of important structures and functions. In particular, `SuperblockV2`, `StalkRecordV2`, `RagEdgeV2`, `format_volume`, `verify_volume`, and ingestion routines recur at multiple offsets.

**Recovery decision:** v2 is the origin of the Rust implementation family, but it is not yet a single canonical snapshot. Repeated definitions must be compared field-by-field and function-by-function before assembly.

### v2.1 — policy-aware Rust revision

Identifiable source families include:

- `policy.rs` — `DomainPolicy`, policy parsing, `resolve_policy_for_path`, evaluator dispatch, JSON/media/CSV/code checks, and optional linter invocation.
- `btree.rs` — multi-page B+ tree page serialization and hierarchy-building fragments.
- `ingest.rs` — policy-aware ingestion and active/quarantine/RAG tree publication.
- `main.rs` — expanded FUSE daemon and policy-aware file handling.
- Integration tests — temporary workspace setup and round-trip/recovery/policy scenarios.
- Bootstrap script — a generated-crate script is described, but its transcript is split into separate continuation fragments.

**Recovery decision:** v2.1 is the leading candidate for the next Rust baseline because it adds domain policies and dynamic indexing. It is not yet canonical: source fragments are split, duplicated, and in places visibly damaged by transcript/Markdown escaping and formatting.

## Conflicts and blockers discovered

1. **Multiple source revisions:** repeated definitions of core structs and routines occur within the same record. Last occurrence is not automatically the best or correct version.
2. **Incomplete module boundaries:** some source is embedded in long generated bootstrap-script fragments; continuation boundaries and heredoc boundaries must be reconstructed before extraction.
3. **Transcript damage:** some snippets contain escaped underscores/operators, Markdown escape sequences, inserted commentary, or truncated boundaries. Blind copy/paste would create invalid Rust.
4. **Format compatibility is unproven:** v1's Python binary format and v2's Rust layout cannot be assumed compatible. v2 and v2.1 also need explicit layout comparison.
5. **Index layout conflict:** dynamic multi-page B+ tree descriptions coexist with fixed-slot page/record excerpts. Actual storage structures and roots need reconciliation.
6. **Recovery claims exceed evidence:** dual superblocks and `sync_all()` do not by themselves establish atomic crash recovery. Write ordering, flush semantics, metadata validation, and fault injection are absent or unverified.
7. **Tests are not execution evidence:** embedded test source does not prove a Cargo crate exists, compiles, or passes. No build or test run was performed in this recovery phase.
8. **v2 verifier concern remains:** `verify_volume` opens read-only when repair is false but uses `MmapMut::map_mut`; this path needs a read-only mapping or explicit writable open, and a regression test.
9. **v2.1 policy boundary concern remains:** `resolve_policy_for_path` does not first establish that the target is beneath the configured root; canonicalization and symlink policy are unspecified.
10. **v2.1 validators are not standards-complete:** raw key searching is not JSON Schema; comma splitting is not a CSV parser; delimiter balancing is not language syntax validation. A failed-to-launch external linter must not silently pass.

## Canonical promotion rules

A recovered file may move into `implementation/cucfs/` only when all of the following are true:

- Its full source boundary is identified and preserved without transcript artifacts.
- Its originating record, revision, and exact source range are documented.
- Duplicate revisions have been compared and the selected revision justified.
- All referenced types, functions, modules, and dependencies are present.
- The module compiles in a reproducible Cargo workspace.
- Its binary layout has explicit size, alignment, endianness, and version tests.
- Safety-critical paths fail closed and have focused regression tests.
- No test is described as passing until CI actually runs it.

## Next recovery sequence

1. Extract v2.1 module candidates individually, starting with `layout.rs`, `btree.rs`, and `policy.rs`.
2. Reconstruct each candidate from transcript segments; record unresolved gaps instead of guessing missing code.
3. Compare v2 and v2.1 layouts and public interfaces; choose a baseline only after a written compatibility decision.
4. Recover `mkfs.rs`, `compression.rs`, `ingest.rs`, `fsck.rs`, `extract.rs`, and `main.rs` against that baseline.
5. Recover tests into independent test files and mark them as unverified until CI executes.
6. Only then create the canonical Cargo crate and publish the v2.1 specification.

## Scope of this phase

This phase performed source discovery and provenance mapping from the archived records. It did **not** extract damaged snippets into executable source files, alter the archived records, define a canonical disk format, compile Rust, or run tests. That restraint is intentional: a false canonical source tree would be worse than an explicit recovery backlog.
