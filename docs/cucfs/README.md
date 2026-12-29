# CUCFS

CUCFS is the Living Knowledge Institution's integrity-aware indexed storage and knowledge-preservation implementation. Its current Rust v2.1 crate provides volume creation, ingestion, read-only verification, limited superblock-replica repair, and extraction. It is not a production-certified filesystem or a strict content-addressable object store.

This directory separates the material into three distinct classes:

1. **Historical development records** — preserved verbatim under `archive/development-records/cucfs/`.
2. **Current working documentation** — architecture, storage-format, integrity, and policy documents. These describe requirements and unresolved decisions; they are not proof that every requirement is implemented.
3. **Executable implementation and tests** — the buildable Rust crate and CLI under `implementation/cucfs-v2.1/`, with automated tests and a GitHub Actions workflow.

## Start here

- [Architecture](architecture.md) — system boundaries and design layers.
- [Storage format](storage-format.md) — format questions and requirements still to settle.
- [Integrity model](integrity-model.md) — physical integrity and recovery requirements.
- [Policy system](policy-system.md) — domain validation and fail-closed behavior.
- [Version history](version-history.md) — what v1, v2, and v2.1 contribute and what remains unresolved.
- [v2.1 integrity audit dossier](v2.1-integrity-audit-dossier.md) — implementation evidence, merged hardening, and unresolved lifecycle risks.
- [LKI artifact interchange contract v0.1](../LKI_ARTIFACT_INTERCHANGE_CONTRACT_V0_1.md) — proposed cross-repository artifact identity, digest, provenance, and adapter boundaries.

## Current implementation status

**Implementation status: buildable and CI-tested; production qualification: not established.**

The current crate has operational `mkfs`, `ingest`, `fsck`, and `extract` commands. Mounting is deliberately disabled because the recovered FUSE candidate is incomplete. The latest audited GitHub Actions run passed its Rust test and release-build jobs; this is evidence for the tested code paths, not a general durability or security certification.

The current record format uses volume-local numeric `stalk_id` values and BLAKE3 payload/record digests. The payload digest supports byte-integrity checks; it is not the primary B+ tree lookup key. Until content-derived addressing and its deduplication/collision semantics are implemented and tested, describe CUCFS as **integrity-aware indexed storage**, not strict content-addressable storage.

Do not use CUCFS as the sole copy or preservation layer for irreplaceable data. The on-disk format, record lifecycle semantics, crash-consistency behavior, concurrency model, migration rules, and production recovery guarantees still require specification and qualification.
