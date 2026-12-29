# CUCFS v2.1 Record Lifecycle Audit v0.1

**Status:** source-trace audit; design decisions and lifecycle tests remain open.  
**Scope:** record replacement, quarantine retention, lineage, extraction, and RAG edge rebuilding.  
**Implementation reviewed:** `implementation/cucfs-v2.1/` on the repository main branch after the LKI artifact interchange contract merge.  
**Non-claim:** this is not a security audit, storage-format freeze, crash-consistency proof, or production qualification.

## 1. Executive finding

CUCFS v2.1 currently provides an integrity-aware indexed volume with separate active and quarantine B+ trees. It does **not** yet provide a complete, queryable version-history model for records sharing a URI.

The current writer behavior is asymmetric:

- A passing re-ingestion replaces the URI's prior active record in the active map.
- A failing re-ingestion appends a new quarantined record while retaining the prior active record.
- Quarantine records are retained across later ingests, but there is no observed resolution/supersession state.
- `parent_stalk_id` is set from the prior active record only.
- Extraction has no version-selection or version-addressed destination scheme.
- RAG edges are rebuilt as a mixture of retained existing edges and newly generated edges; replacement-by-URI is not translated into invalidation by predecessor ID.

The system therefore preserves some rejected candidates, but successful active replacement can make the previous active version unreachable through the current indexes. This is a lifecycle contract gap, not merely a missing convenience API.

## 2. Evidence and source paths

Primary source paths:

- `src/ingest.rs`: reads active/quarantine/RAG trees, builds `active_by_uri`, evaluates candidates, writes records, rebuilds RAG edges, and publishes new roots.
- `src/layout.rs`: `StalkRecordV2` includes `stalk_id`, `parent_stalk_id`, timestamps, URI, payload digest, and record digest; flags include active and quarantined.
- `src/extract.rs`: reads both record trees and exports quarantine under a `quarantine/` prefix.
- `src/fsck.rs`: validates record/tree state and requires active RAG endpoints to resolve in the active record index.
- `src/btree.rs`: B+ tree read/write functions enforce ordering and structural integrity; the trees are keyed by numeric stalk/edge IDs.
- `tests/volume_roundtrip.rs` and `tests/cli_smoke.rs`: integration coverage currently demonstrates a basic format/ingest/fsck/extract round trip, not the lifecycle matrix below.

## 3. Observed lifecycle behavior

### 3.1 Passing replacement of an active URI

In `ingest.rs`, the writer obtains `previous_id` from `active_by_uri.get(&uri)`. When evaluation passes, it inserts the new record into `active_by_uri` under the same URI. This replaces the prior map value. The prior record is not copied into quarantine or a version-history tree.

The allocator advances from the high-water mark and writes new extents. The previous record's metadata is no longer emitted into the rebuilt active tree. The old payload bytes may remain physically in the image, but no current B+ tree entry provides a supported retrieval path to them.

**Consequence:** the new record may contain a nonzero `parent_stalk_id` that points to the prior record ID, while that prior record is absent from both current record trees. The parent link is therefore not, by itself, a recoverable version-history chain.

### 3.2 Failed replacement of an active URI

When evaluation fails, the candidate is appended to `quarantine_records`; the existing active map entry is not removed. The rejected candidate is flagged active-plus-quarantined and is stored in the quarantine tree.

**Consequence:** last-known-good active content remains available while a rejected candidate is preserved. This is a defensible default, but the contract must state that quarantine means a rejected candidate and does not automatically revoke the active version.

### 3.3 Re-ingestion after quarantine

Existing quarantine records are loaded and retained at the start of ingestion. A later passing candidate replaces the active map entry (or adds one if no active version exists), but the old quarantine record is not visibly resolved, superseded, or removed. A later failing candidate appends another quarantine record.

**Consequence:** multiple quarantine records can share a URI. The data model does not currently distinguish unresolved, superseded, restored, or historically rejected candidates.

### 3.4 Parent pointer semantics

For file records, `parent_stalk_id` is populated from the currently active record for that URI. If no active record exists, it is zero—even if quarantine contains prior candidates. Directory records use zero.

The reviewed fsck path validates record digests, flags, scores, extents, payloads, and RAG relationships, but does not validate `parent_stalk_id` as a resolvable, acyclic, semantically valid reference.

**Consequence:** the field currently behaves as a best-effort pointer to the previous active record, not a guaranteed predecessor link to the immediately preceding ingestion attempt. Its meaning is not encoded or enforced.

### 3.5 Extraction collisions for repeated quarantine URIs

Extraction writes quarantined records beneath `quarantine/<URI>`. It refuses to overwrite an existing destination. Multiple quarantined records with the same URI therefore compete for the same destination path; after one is written, later versions fail rather than being exported under distinct version identifiers.

**Consequence:** the current extraction interface cannot reliably export all retained quarantine candidates sharing one URI in a single extraction run.

## 4. RAG replacement risk

The writer retains existing active RAG edges unless either endpoint ID is present in `updated_ids`. `updated_ids` is built from the IDs of newly written active records.

On a URI replacement, the new record receives a new stalk ID. Existing edges still refer to the old stalk ID, so those edges are not necessarily removed by the `updated_ids` test. The old record is no longer in the active index. Fsck subsequently requires both endpoints of every active edge to resolve in the active index and rejects an unresolved endpoint.

**Assessment:** this is a concrete code-path inconsistency and a high-priority regression target. A two-file fixture should create an edge, replace one URI with passing content, and then require fsck to pass. Until that test is run, describe this as a source-derived failure risk rather than a reproduced failing test.

RAG should be explicitly classified as either:
1. a derived current-state index that is fully rebuilt from active records; or
2. a historical relationship ledger with separately modeled edge retirement and endpoint-version semantics.

The current implementation appears closer to a derived current-state index, but its retention algorithm does not fully enforce that interpretation during record replacement.

## 5. Test coverage audit

The two crate integration tests currently present are:

- `tests/volume_roundtrip.rs`: one file is formatted, ingested, fsck-verified, and extracted.
- `tests/cli_smoke.rs`: CLI help/mount-disabled behavior and a basic one-file round trip.

The inspected integration tests do not cover:

- active → passing replacement;
- active → quarantined candidate;
- quarantine-only → passing candidate;
- quarantine-only → quarantined candidate;
- repeated quarantine attempts for one URI;
- parent pointer resolution or cycle rejection;
- extraction of multiple same-URI quarantine candidates;
- replacement of one endpoint in an existing RAG edge graph;
- directory/file URI collisions or type changes.

Unit tests elsewhere cover B+ tree integrity, extraction path safety, fsck invariants, and RAG endpoint/modifier rules. Those tests do not substitute for end-to-end lifecycle tests across repeated ingestion epochs.

## 6. Required semantic decisions

Before changing runtime behavior, the institution should decide:

1. **Record history:** Are successful prior versions retained as first-class historical records, or is CUCFS intentionally current-version-only?
2. **Quarantine semantics:** Is quarantine an append-only rejected-candidate history, a current unresolved queue, or both via separate views?
3. **Current version:** Does a failed replacement leave the last accepted version current? Recommended default: yes, unless a distinct explicit revocation action is recorded.
4. **Lineage:** Does `parent_stalk_id` mean prior accepted version, immediately prior ingestion attempt, or a general parent relation? One field should not silently represent multiple meanings.
5. **Identity:** Is URI a mutable locator/name while stalk ID is an immutable volume-local record ID? Recommended default: yes.
6. **RAG:** Is the RAG index purely derived from current active record IDs? Recommended default: yes; history belongs in a separate relation/event structure.
7. **Export:** How are multiple versions and quarantine candidates exported without path collisions?
8. **Deletion and restoration:** Are deletion, supersession, restoration, and revocation explicit events or simply absence from the current tree?

## 7. Recommended target model (proposal, not adopted)

Keep the storage concerns separate:

- **Stalk ID:** immutable, volume-local record-instance identifier.
- **URI:** mutable logical locator/name, not a global artifact identity.
- **Version relation:** explicit predecessor/supersedes relation, with documented semantics.
- **Record state:** active/current, quarantined candidate, superseded historical, revoked, or tombstoned—only after the state machine is agreed.
- **Payload digest:** verifies exact raw payload bytes; does not identify the artifact globally or prove authenticity.
- **RAG current index:** derived only from current active record instances and rebuilt/reconciled consistently.
- **Lifecycle history:** append-only events or explicit version records, not overloaded into the current-state B+ tree.

This proposal should be reconciled with the LKI artifact interchange contract before a schema or adapter is frozen.

## 8. Test-first implementation sequence

1. Add fixture helpers that can ingest the same URI across multiple epochs with both passing and failing policy outcomes.
2. Add transition tests for active/pass, active/quarantine, quarantine/pass, quarantine/quarantine, and repeated attempts.
3. Decide and test predecessor semantics, including missing, cross-tree, and cyclic parent references if parent pointers remain.
4. Add a two-file RAG test: ingest both files, replace one, then require fsck and extraction to succeed.
5. Add a multiple-quarantine export test with unique, deterministic version destinations.
6. Add tests for URI type changes (file ↔ directory), duplicate logical names, and deletion/tombstone behavior if supported.
7. Only then modify writer, fsck, and extractor behavior.

## 9. Safety and scope

This audit does not authorize a runtime change. It does not establish crash consistency, power-loss recovery, concurrent-writer safety, format compatibility, FUSE mounting, or production readiness. Preserve independent backups; do not rely on the current implementation as the sole copy of irreplaceable material.

---

**Audit conclusion:** CUCFS has useful record and payload integrity checks, but its current active/quarantine model is not yet a complete versioned archive. The next correct milestone is a reviewed lifecycle state machine plus end-to-end regression tests—not a premature adapter or schema freeze.
