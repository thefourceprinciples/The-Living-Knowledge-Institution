# CUCFS

CUCFS is the working name for a content-addressed, integrity-aware storage and knowledge-preservation system being developed for the Living Knowledge Institution (LKI).

This directory separates the material into three distinct classes:

1. **Historical development records** — preserved verbatim under `archive/development-records/cucfs/`.
2. **Current working documentation** — the architecture, storage-format, integrity, and policy documents here. These are consolidation documents, not proof that the implementation meets them.
3. **Executable implementation and tests** — not yet established by the three historical files. Do not treat code excerpts embedded in transcripts as a buildable project.

## Start here

- [Architecture](architecture.md) — system boundaries and design layers.
- [Storage format](storage-format.md) — format questions and requirements to settle.
- [Integrity model](integrity-model.md) — physical integrity and recovery requirements.
- [Policy system](policy-system.md) — domain validation and fail-closed behavior.
- [Version history](version-history.md) — what v1, v2, and v2.1 contribute and what remains unresolved.

## Status

**Consolidation status: documentation baseline; implementation status: unverified.**

The v1, v2, and v2.1 source records are retained as historical inputs. No claim is made here that they compile, pass tests, provide crash-safe recovery, or are safe for irreplaceable data. The next engineering milestone is to extract canonical source into a real implementation repository layout, reconcile the on-disk format, and establish reproducible automated tests.
