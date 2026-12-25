# CUCFS Storage Format

**Status:** unresolved working specification. This document records questions and minimum requirements; it does not declare a finalized binary format.

## Versioning

The historical material describes three development stages:

- **v1:** 4 KiB block alignment, copy-on-write concepts, SHA-256 checksums, record/claim lineage, quarantine, and early recovery structures.
- **v2:** Rust-oriented implementation direction, BLAKE3, compressed extents, index-tree concepts, active/quarantined record separation, and dual-superblock recovery.
- **v2.1:** domain validation policies layered over storage and record handling.

These labels are historical revision labels. Compatibility between their on-disk layouts has not been demonstrated.

## Format decisions required before implementation freeze

1. **Volume geometry:** block size, alignment, volume size limits, reserved regions, and integer widths.
2. **Byte order:** explicitly define endianness for every multibyte field.
3. **Superblocks:** exact offsets, magic, version, generation, checksum algorithm, and root references.
4. **Commit protocol:** write ordering, flush/barrier requirements, atomic publication of a new root, and recovery selection rules.
5. **Metadata structures:** exact B+ tree or other index node layout, fanout, key ordering, split/merge rules, and maximum depth.
6. **Record layout:** field widths, optional-field encoding, metadata/payload separation, and forward-compatible extension rules.
7. **Extents:** logical and physical ranges, compression identifier, compressed/uncompressed lengths, alignment, overflow checks, and overlap rules.
8. **Digest agility:** algorithm identifier and digest length must be encoded; algorithm changes require versioned compatibility rules.
9. **Quarantine:** define whether quarantined records remain addressable, how reasons are recorded, and how restoration is authorized.
10. **Limits:** maximum sizes/counts/depths must be bounded and checked before allocation or mapping.

## Required invariants

- Every offset-plus-length calculation is checked for integer overflow.
- Every referenced extent is within the volume and does not overlap forbidden metadata or another live allocation.
- Every index reference resolves to a correctly typed and versioned object.
- A root is not considered valid until all required metadata references and integrity checks pass.
- A committed state is distinguishable from an incomplete write.
- Unknown mandatory format features cause a safe refusal, not best-effort interpretation.
- Readers never assume that a metadata checksum authenticates the payload unless the format explicitly binds them.

## B+ tree consistency

The v2 material describes dynamic B+ tree indexing, while some excerpts appear to use a fixed 16-slot root/page structure. The canonical design must state whether the fixed array is:

- a bootstrap/root-page representation,
- a bounded small-volume optimization,
- a temporary prototype, or
- the actual index design.

The code and specification must agree. Tests must cover root growth, node split/merge, full-page boundaries, duplicate keys, and recovery after interrupted index updates.

## Compatibility policy

Do not silently reinterpret v1 bytes as v2 or v2.1. Define explicit format identifiers and migration tooling. A migration must preserve the source volume or a verified snapshot, produce a report, and permit independent verification of the result.

## Not yet specified

The existing historical records do not establish a single complete, authoritative byte-level format. Do not use this document as an implementation parser specification until the above decisions are resolved and reviewed.
