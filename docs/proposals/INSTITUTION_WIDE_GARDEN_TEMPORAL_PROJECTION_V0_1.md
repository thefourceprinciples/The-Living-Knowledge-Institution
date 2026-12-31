# Institution-Wide Garden Temporal Projection v0.1

**Status:** proposed architecture contract for review only. Not ratified, not a published schema, and not authorization to change source archive semantics.  
**Authority:** LKI-owned presentation/interchange proposal.  
**Scope:** temporal navigation across Garden records and relationships supplied by Hoshi or other compliant sources.  
**Related proposals:** `LKI_IDENTITY_AND_LIFECYCLE_RECONCILIATION_V0_1.md`, `LKI_ARTIFACT_INTERCHANGE_CONTRACT_V0_1.md`, Lumen `TEMPORAL_GARDEN_NAVIGATION_V0_1.md`, Hoshi Garden archive.

---

## 1. Purpose

Define the minimum semantics required before Lumen can present an institution-wide Garden timeline or reconstruct a historical Garden scene.

The contract must allow people to explore how records and relationships were recorded, changed, introduced, withdrawn, or left uncertain over time. It must not turn chronology, persistence, visual growth, event volume, or graph position into a measure of truth, evidence quality, importance, approval, or authority.

This is a **projection contract**, not a new canonical record store. Source archives remain responsible for their records and append-only events. LKI defines the shared interpretation envelope. Lumen renders that envelope but does not create missing history.

## 2. Current implementation facts and gaps

The current Hoshi Garden archive provides:
- append-only per-record growth events;
- an event identifier, Hoshi-local `framework_id`, event type, actor string, rationale, snapshot JSON, SHA-256 snapshot digest, and SQLite `created_at`;
- one-time `baseline_snapshot` events for pre-existing records, explicitly stating that earlier history is unknown;
- separate persistent relationship records and relationship-proposal events.

The current Hoshi event model does **not yet** provide all fields required for a globally ordered, complete institutional timeline:
- no portable, explicit source sequence is exposed by the per-record history API;
- SQLite `created_at` is a timestamp string without an explicit timezone offset in the current event representation;
- the internal row order used to break timestamp ties is not exposed as a stable public event sequence;
- the current history endpoint is per-record, not an institution-wide event feed;
- current relationship graph output is a present-state list; the relationship-event ledger is not yet exposed as a complete temporal relationship feed;
- source-level deletion, withdrawal, restoration, and retention semantics are not yet sufficient to infer historical presence intervals for every object.

Therefore, current per-Tree history is useful for local inspection but cannot yet support a claim that a single slider reconstructs the entire institution at an exact past instant.

## 3. Contract principles

1. **Source-preserving:** every event and subject retains its source-local reference and provenance.
2. **Identity-safe:** source-local IDs are not converted into canonical LKI IDs. Canonical `record_id` or immutable revision references appear only when supplied by an approved identity contract and the source can substantiate the mapping.
3. **Append-only interpretation:** corrections are additional events; consumers do not rewrite prior events.
4. **Temporal honesty:** event time, observation time, ingestion time, and projection time remain distinct.
5. **Coverage-aware:** absence from a response is not evidence that a record or relationship did not exist.
6. **Fail-closed:** invalid timestamps, duplicate event identities, broken references, unsupported event semantics, or missing required coverage metadata block a complete historical reconstruction.
7. **Non-epistemic:** temporal metadata never implies truth, support, approval, review, importance, or authority.
8. **Provider-independent:** the contract describes source behavior and temporal meaning, not SQLite, GitHub, CUCFS, or any specific storage engine.
9. **Offline-compatible:** a source may report a bounded local history, but it must not label that history institution-wide or complete unless it can substantiate that claim.
10. **View-only:** the projection cannot mutate source records, roll back archives, or authorize governance transitions.

## 4. Temporal vocabulary

The following timestamps must not be conflated:

| Field | Meaning |
|---|---|
| `occurred_at` | Time the source asserts that the underlying event occurred. |
| `recorded_at` | Time the source appended the event to its own event ledger. |
| `observed_at` | Time another component first observed or imported that event. |
| `projected_at` | Time the temporal projection was assembled. |
| `effective_from` / `effective_until` | Explicit validity interval, only when the source's domain semantics support one. |

All timestamps used for cross-source chronological comparison MUST be RFC 3339 strings with explicit UTC offset. A source that cannot provide a timezone-aware timestamp MUST expose its original timestamp string and mark normalized comparison as unavailable; consumers MUST NOT silently append `Z` or assume local/UTC time.

A timestamp is not a total ordering guarantee. When events share a timestamp or the source cannot establish order, consumers preserve the ambiguity. A source sequence may disambiguate order only within that source and only if the source guarantees it is monotonic and stable.

## 5. Projection envelope

A future machine-readable projection SHOULD use the following conceptual structure. This is descriptive, not a published JSON schema.

```json
{
  "contract": "LKI_GARDEN_TEMPORAL_PROJECTION_V0_1",
  "authority": "visualization_only",
  "projection_id": "source-generated opaque identifier",
  "projected_at": "RFC3339 timestamp with offset",
  "query": {
    "mode": "event_stream",
    "as_of": null,
    "range_start": null,
    "range_end": null
  },
  "coverage": {
    "status": "partial",
    "scope": "declared source and record set",
    "sources": [],
    "limitations": []
  },
  "sources": [],
  "subjects": [],
  "events": [],
  "relationship_events": [],
  "limitations": []
}
```

Unknown or unavailable values are explicit. Consumers MUST reject unknown mandatory contract versions and MUST NOT silently interpret missing coverage as complete coverage.

### 5.1 Source declaration

Each source declaration SHOULD include:
- stable source-system identifier and source instance identifier where available;
- source software/version;
- source-local mode (for example, live backend, local replica, static cache);
- declared event-history coverage interval or explicit unknown value;
- earliest known event and whether that event is a migration baseline;
- pagination/completeness metadata;
- retrieval/observation timestamp;
- limitations and integrity metadata.

A source name alone does not establish that two replicas share the same history or event namespace.

### 5.2 Subject reference

Each subject reference MUST preserve:
- `source_system`;
- `source_instance`, if required to disambiguate local identity;
- `local_id`;
- `subject_type`.

Optional institutional identity fields:
- `record_id`;
- `record_revision_id`;
- `artifact_id`.

Optional institutional fields are valid only when supplied by an approved identity implementation with provenance. A digest, filename, URL, Hoshi `framework_id`, SQLite rowid, or storage locator MUST NOT be substituted for institutional identity.

### 5.3 Event record

A temporal event SHOULD include:
- source-scoped `event_id`;
- subject reference;
- event type from a source-declared vocabulary;
- `occurred_at` and `recorded_at`, each independently nullable only with an explicit reason;
- optional monotonic `source_sequence`;
- actor reference as asserted by the source, preserving unknown identity;
- rationale and event payload/snapshot;
- digest algorithm, scope, encoding, and value for any supplied snapshot digest;
- event provenance and source contract version;
- ordering quality (`source_sequence`, `timestamp_only`, or `unordered`);
- explicit limitations.

Event identity is scoped by source. Two systems may emit the same event ID without referring to the same event.

### 5.4 Relationship event

Relationships MUST be represented as event histories, not merely as a current edge list, before historical Mycelium reconstruction is enabled.

A relationship event SHOULD include:
- source-scoped relationship identity;
- source and target subject references;
- typed relation assertion;
- assertion event identity and time;
- review state as a procedural field, if supplied;
- evidence references and provenance;
- explicit events for proposal, review, revision, withdrawal, or supersession when those operations are supported.

A current relationship record MUST NOT be projected backward as though it existed throughout the past. If the source does not provide relationship history, historical edges are unavailable, not assumed stable.

## 6. Coverage and completeness semantics

The projection-level `coverage.status` is one of:
- `complete_for_declared_scope`: the source or aggregator can substantiate complete event coverage for the explicitly declared source/subject set and time interval;
- `partial`: some events, subjects, intervals, or relationship histories are missing or unverified;
- `unavailable`: the source cannot provide the requested history;
- `unknown`: coverage has not been established.

Completeness is always relative to a declared scope. It does not mean that the institution has captured every real-world event or every historical fact.

A consumer MUST NOT infer any of the following from absence in a projection:
- that a record did not yet exist;
- that a relationship did not exist;
- that a record was deleted or withdrawn;
- that no activity occurred;
- that the source has no additional pages or older events.

A historical scene may be labelled **reconstructed** only when every source contributing to the declared scene has sufficient event coverage and ordering semantics for the selected interval. Otherwise the scene MUST be labelled **partial reconstruction** and show which sources, records, relationships, or intervals are unavailable.

## 7. Query modes

### 7.1 Event-stream navigation

Shows events in their source-declared order, preserving source boundaries and uncertain ordering. It is the safest initial institution-wide view.

Events from different sources may be interleaved by normalized timestamps only when those timestamps are comparable. Equal or incomparable timestamps remain grouped as unordered/ambiguous rather than arbitrarily sorted into a false sequence.

### 7.2 As-of projection

Requests a view of the archive as of a specified instant.

This mode requires enough source history to establish, for every included subject and relationship:
- whether it existed at the selected instant;
- which immutable revision or source snapshot was applicable;
- whether it was withdrawn, superseded, or otherwise unavailable;
- whether the relevant source interval is complete.

If any required fact is unknown, the affected item is marked unknown/unavailable. The projection MUST NOT infer a past state by simply selecting the newest event earlier than the slider position unless the source contract explicitly guarantees that event semantics support that reconstruction.

### 7.3 Comparative projection

Compares two explicitly selected instants or events. Each side retains its own coverage status. A difference view MUST distinguish actual source-recorded changes from differences caused by missing coverage or source availability.

## 8. Garden rendering requirements

The temporal interface SHOULD provide:
- a shared navigation axis with visible source/coverage boundaries;
- separate event-stream and as-of modes;
- per-source provenance and ordering quality;
- explicit markers for baseline snapshots and unknown earlier history;
- distinct visual states for known present, known withdrawn, unknown, and unavailable;
- a way to inspect the exact source event and snapshot;
- a comparison view that does not conceal partial coverage;
- keyboard and screen-reader accessible controls.

Tree rings may visualize recorded event accumulation or revision count only when their meaning is explicitly labelled. Ring count MUST NOT imply maturity, credibility, importance, or evidentiary strength.

Mycelium edges may appear in a historical view only when their temporal existence and review state are supported by relationship events. Unreviewed or proposed edges remain visually distinguishable and must never be rendered as validated evidence.

The Garden's vertical, horizontal, and temporal growth dimensions are presentation metaphors, not a replacement for the institution's record and relation models.

## 9. Security, integrity, and authority boundaries

- A projection is untrusted input and must be schema-validated before rendering.
- Source identity and actor identity are assertions with provenance, not automatically authenticated facts.
- Snapshot digests verify only their declared canonical byte/content scope.
- No timestamp, sequence, digest, or event count establishes truth or authority.
- No projection may perform archive mutation, lifecycle transition, review acceptance, epistemic promotion, or rollback.
- A source cannot certify completeness of another independent source's history.
- Cross-source aggregation must retain source-local evidence and must not merge records solely because labels or digests match.
- Revocation, withdrawal, and deletion semantics require explicit source events and retention policy; a missing event is not a revocation.

## 10. Compatibility with current Hoshi history

The current Hoshi per-record history can be adapted as a **source-local event stream** with these limitations:
- `framework_id` is preserved as a Hoshi-local `local_id`;
- `created_at` is preserved as the original `recorded_at` string;
- timezone normalization and cross-source ordering are unavailable until Hoshi emits timezone-aware timestamps;
- stable ordering for equal timestamps is not externally guaranteed until Hoshi emits a monotonic source sequence;
- a `baseline_snapshot` marks only the migration capture point; all earlier history remains unknown;
- relationship history remains unavailable until Hoshi exposes its append-only relationship event ledger with stable event and ordering semantics;
- institution-wide completeness and historical as-of reconstruction are unavailable from the current endpoint.

These limitations MUST travel with the projection. An adapter MUST NOT repair them by inventing timestamps, sequences, identities, or edges.

## 11. Conformance gates before implementation

A future Draft 2020-12 schema and shared test fixtures MUST cover at least:

1. Reject unknown mandatory contract versions.
2. Reject malformed or timezone-naive normalized timestamps.
3. Preserve original timestamps when normalization is unavailable.
4. Detect duplicate event IDs within the same source namespace.
5. Permit equal timestamps without fabricating total order.
6. Reject invalid source-sequence regressions where monotonicity is declared.
7. Reject subject references whose source namespace is missing.
8. Reject canonical identity fields without provenance/authorization evidence.
9. Distinguish missing event pages from a complete empty result.
10. Distinguish `unavailable`, `unknown`, `partial`, and complete coverage.
11. Prevent current-only relationships from appearing in historical scenes.
12. Preserve baseline snapshot limitations.
13. Prevent a partial source from contributing to a complete global reconstruction.
14. Prevent event counts, tree rings, or lifecycle labels from being interpreted as epistemic status.
15. Ensure projection and UI operations are read-only.

## 12. Proposed implementation sequence

1. Review this temporal contract alongside the identity/lifecycle proposal; do not assume either proposal is ratified.
2. Resolve source-scoped event ordering and timestamp semantics in Hoshi.
3. Expose a bounded, paginated source-wide growth-event endpoint.
4. Expose the append-only relationship event ledger with equivalent provenance and ordering guarantees.
5. Define a LKI-owned Draft 2020-12 temporal projection schema and known-answer fixtures.
6. Implement source adapters that preserve all limitations and coverage metadata.
7. Add Lumen event-stream navigation across sources.
8. Add as-of reconstruction only for sources that pass the coverage and event-semantics gates.
9. Add historical Mycelium and comparative views after relationship event coverage is validated.
10. Conduct independent review of identity mapping, event authenticity, retention, and offline synchronization semantics.

## 13. Non-claims and open decisions

This proposal does not:
- ratify the LKI identity/lifecycle model;
- publish a normative schema;
- define canonical institutional event identity or event authentication;
- establish a globally synchronized clock;
- assert that Hoshi's current event stream is complete or totally ordered;
- make Hoshi the canonical LKI archive;
- implement a global time slider or historical scene reconstruction;
- define retention, deletion, or revocation policy;
- confer governance or epistemic authority on Lumen, Hoshi, or a temporal projection.

Open decisions include event authentication, source-instance identity, canonical event sequence allocation, clock-skew handling, pagination snapshots, event retention, relationship assertion versioning, and migration of existing source histories.

**Governing principle:** a temporal view may show what the institution has recorded about its past. It must also show what the institution does not know about that past.
