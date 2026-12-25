# CUCFS Version History and Consolidation Notes

**Status:** reconstructed from the historical files currently stored in the LKI repository. This is not a complete commit-level history.

## Source records

The following files were retained byte-for-byte under [archive/development-records/cucfs/](../../archive/development-records/cucfs/):

- `CUCFS_v1_test`
- `CUCFS_v2_test`
- `CUCFS_v2.1_test`

They are large development records containing discussion, implementation fragments, and embedded tests. They are not treated as standalone executable test suites.

## v1 — initial storage concepts

The v1 material introduces:

- 4 KiB block alignment;
- copy-on-write concepts;
- SHA-256 checksums for payload/metadata;
- record and claim-lineage concepts;
- quarantine for rejected records;
- early Merkle/superblock recovery ideas.

Review notes:

- A record unpacking path calculates a `hash_valid` value; every caller must enforce it before accepting a record.
- Entropy/file-characteristic heuristics are not semantic correctness or integrity proofs.
- Crash consistency and recovery guarantees were described but not demonstrated by an executable fault-injection suite.

## v2 — storage-engine transition

The v2 material moves toward:

- Rust implementation;
- BLAKE3;
- compressed extents;
- active/quarantined record separation;
- B+ tree indexing;
- dual-superblock recovery.

Review notes:

- The verification path appears to use a mutable memory map even when repair is not requested, despite opening the file without write permission in that mode. A read-only verifier should use an immutable mapping.
- Dynamic B+ tree claims need reconciliation with excerpts showing fixed 16-slot structures.
- Recovery must validate referenced metadata and extents, not only the superblock.
- Embedded round-trip and recovery tests do not establish that the project builds or that the tests pass.

## v2.1 — domain validation

The v2.1 material adds domain-specific policy/evaluator concepts for research records, JSON, CSV, media, and source code.

Review notes:

- JSON checks based on delimiters and substring search are not JSON Schema validation.
- Splitting CSV rows on commas does not correctly handle quoted fields or embedded newlines.
- Balanced-delimiter checks are not source-language parsers.
- Policy path resolution must verify containment beneath its root before ancestor traversal.
- Required external validator launch failures must not be treated as success; shell command execution must be restricted to trusted configuration.

## Consolidated assessment

| Area | Assessment |
|---|---|
| Conceptual direction | Promising |
| Physical storage integrity | Partially specified |
| Binary format | Not authoritative |
| Crash recovery | Unproven |
| Index consistency | Requires reconciliation |
| Domain validation | Valuable direction; incomplete |
| Automated test evidence | Insufficient |
| Production readiness | Not established |

## Required next milestones

1. Extract canonical source files from the historical records without rewriting history.
2. Establish a buildable implementation layout and dependency manifest.
3. Freeze a byte-level storage format and explicit migration policy.
4. Correct read-only verification and digest enforcement paths.
5. Implement robust domain parsers and strict policy-root containment.
6. Add independent unit, integration, corruption, recovery, and compatibility tests.
7. Run CI and publish the exact commit, toolchain, and test results.

Until these milestones are met, CUCFS should be described as an experimental design and development effort, not a production-ready filesystem or archival substrate.
