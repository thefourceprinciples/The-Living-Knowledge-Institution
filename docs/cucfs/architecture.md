# CUCFS Architecture

**Status:** working consolidation document; requirements below are not yet implementation-certified.

## Purpose

CUCFS is intended to provide a durable, verifiable storage substrate for the Living Knowledge Institution. It should preserve records and their relationships while making corruption, incomplete writes, and validation failures visible rather than silently accepting them.

CUCFS is not the institution's complete knowledge or truth-evaluation system. It stores and verifies artifacts; higher layers interpret evidence, claims, provenance, and uncertainty.

## Architectural layers

### 1. Physical storage and recovery

Responsibilities:

- Allocate and address storage blocks or extents.
- Maintain metadata structures and volume roots.
- Provide copy-on-write (COW) update semantics where adopted.
- Detect corruption through cryptographic digests.
- Recover from interrupted updates using a specified commit protocol.
- Keep recovery decisions deterministic and auditable.

### 2. Structural and domain validation

Responsibilities:

- Parse structured formats with real parsers.
- Apply versioned schemas and domain policies.
- Report validator identity, version, inputs, and results.
- Distinguish malformed data from valid data that violates a domain rule.
- Fail closed when a required validator is missing or cannot run.

### 3. Epistemic and institutional services

Responsibilities belonging to LKI/Hoshi and adjacent research services, not the storage engine:

- Claim provenance and lineage.
- Evidence classification and uncertainty.
- Distinguishing primary witness material from derived synthesis.
- Human review and authorization for changes in claim status.
- Semantic relationships and historical interpretation.

A checksum proves that bytes match a digest; it does not prove that the contents are true, safe, complete, or authoritative.

## Core design principles

- **Preservation before transformation:** never silently rewrite or discard source records.
- **Fail-closed verification:** unknown, malformed, incomplete, or unverifiable state is not reported as healthy.
- **Explicit versioning:** formats, schemas, policies, and validators have independent versions.
- **Reproducibility:** verification outcomes record enough information to repeat the check.
- **Separation of concerns:** storage integrity, structural validity, and epistemic confidence remain distinct.
- **Least authority:** validation configuration is trusted configuration, not arbitrary content-supplied commands.
- **Recoverability:** recovery behavior is specified and tested before production claims are made.

## Proposed component boundaries

| Component | Responsibility |
|---|---|
| Volume manager | Volume lifecycle, superblocks, geometry, allocation |
| Metadata/index layer | Record lookup and index consistency |
| Extent/data layer | Payload placement, bounds, read/write |
| Integrity verifier | Digest checks, metadata/data consistency |
| Recovery manager | Select and validate recoverable committed state |
| Domain validator | Format parsing and policy evaluation |
| Audit/report layer | Machine-readable outcomes and provenance |

These are proposed boundaries, not confirmed modules in the existing source.

## Trust boundaries

- Stored payloads are untrusted input.
- Policy files are untrusted unless authenticated and loaded from an explicitly trusted administrative boundary.
- Linter and validator executables are trusted dependencies and must be allowlisted or otherwise controlled.
- A successful structural validator must not promote a claim's epistemic status.
- A record's provenance and validation result must be independently inspectable.

## Non-goals

CUCFS should not independently decide whether a research claim is true, authorize its own governance changes, or turn heuristic entropy/coherence scores into evidence of semantic correctness.
