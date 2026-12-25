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
