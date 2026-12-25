# CUCFS Integrity and Recovery Model

**Status:** requirements baseline; no production recovery guarantee is asserted.

## Three different kinds of validity

### Physical integrity

Answers: do the stored bytes and storage structures match the expected committed state?

Examples: cryptographic digests, bounds checks, metadata consistency, allocation invariants, COW publication, recovery.

### Structural validity

Answers: can the bytes be parsed according to a specified format or schema, and do they satisfy its structural constraints?

Examples: JSON parsing and JSON Schema, CSV parsing, media container checks, source-language parsing.

### Epistemic validity

Answers: what evidence supports a claim, where did it originate, how was it transformed, and who reviewed or authorized its status?

This belongs to LKI research and governance layers. It is not established by a checksum or parser.

These dimensions must never be collapsed into one generic “coherence” or “verified” flag.

## Digest requirements

- Store the digest algorithm identifier with each digest.
- Define exactly which byte sequence is hashed, including metadata canonicalization rules.
- Verify digests on every trust boundary where data is consumed.
- A digest mismatch must produce a failed or quarantined result; callers must not be able to ignore a boolean and continue as if verification succeeded.
- Record the verification result and algorithm/version in an audit record.
- Do not treat a digest as proof of source identity unless the digest is bound to an authenticated signature or trusted manifest.

SHA-256 and BLAKE3 appear in the historical revisions. The canonical implementation must select and version algorithms explicitly; no migration or compatibility behavior is implied.

## Copy-on-write and commit protocol

A complete COW design must specify:

1. Allocate new data and metadata without overwriting the currently committed tree.
2. Write all referenced content and metadata.
3. Flush data and metadata according to the platform's durability contract.
4. Validate the new candidate root.
5. Publish the new root/superblock using a defined atomicity mechanism.
6. Flush the publication.
7. Retain the previous committed root until the new root is recoverably established.

The exact protocol depends on the target platform and must be tested under simulated interruption. Merely having two superblocks does not prove crash safety.

## Recovery requirements

A recovery candidate is acceptable only if:

- its superblock checksum and format version are valid;
- its generation/commit metadata is internally consistent;
- all referenced root and index nodes are valid;
- all required metadata references resolve;
- all referenced extents are within bounds and non-overlapping;
- required data digests validate;
- the commit protocol says the candidate was committed.

If no candidate passes, the volume must be reported unavailable or requiring intervention. Do not silently mount a partially verified volume as healthy.

## Verification API behavior

- Read-only verification must use read-only file access and immutable mappings.
- Repair mode must be explicit and separately reported.
- Verification must not mutate the volume unless repair was requested.
- A failed check must propagate as a failed overall result.
- Reports should identify checks skipped, unavailable, failed, and passed; “not checked” is not “passed.”

## Test requirements

- Bit flips in payload, metadata, index nodes, and superblocks.
- Truncated and out-of-range extents.
- Integer overflow and allocation-boundary cases.
- Interrupted writes at every commit phase.
- One valid and one invalid superblock; both invalid.
- Valid superblock with invalid referenced root/index.
- Corrupted record whose digest is rejected by every loading path.
- Read-only verification on a genuinely read-only handle.
- Repeated recovery must produce deterministic results.
- Repair mode must preserve an auditable before/after record.

## Heuristic scores

Entropy, file characteristics, or drift scores may be useful diagnostics, but they are not cryptographic integrity checks and cannot establish semantic coherence, correctness, or truth. Such scores must be labeled heuristic and kept separate from pass/fail integrity status.
