# LKI Identity and Lifecycle Reconciliation v0.1

**Status:** proposed architecture decision record; for review only. Not ratified, not implemented, and not a production guarantee.  
**Scope:** LKI institutional records, artifact interchange, CUCFS v2.1 storage records, provenance relations, and lifecycle reporting.  
**Related documents:**
- `schemas/knowledge-envelope.v1.schema.json`
- `docs/LKI_ARTIFACT_INTERCHANGE_CONTRACT_V0_1.md`
- `docs/cucfs/CUCFS_V2_1_RECORD_LIFECYCLE_AUDIT_V0_1.md`
- PR #31, `Propose CUCFS v2.1 record lifecycle state machine`

## 1. Problem statement

The current LKI knowledge envelope, the proposed artifact interchange contract, and the CUCFS lifecycle proposal describe overlapping concepts using different identifiers and status fields.

They must not be merged by renaming fields or treating their values as interchangeable. They operate at different conceptual layers:

- An **institutional record** is an object the LKI tracks: a source, claim, hypothesis, evidence item, experiment, project, review event, or another declared record type.
- An **artifact** is a specific preserved digital object or representation: original bytes, a document, an image, a dataset, a parsed representation, a report, or another payload.
- A **storage record** is a provider-specific entry used to locate and retrieve bytes from a storage system such as CUCFS.
- A **claim** is a typed epistemic object whose content, evidence, review, and status must be governed by the relevant kernel and institutional rules.

One institutional record may refer to multiple artifacts. One artifact may be replicated in multiple storage providers. A storage record may be replaced as the current locator for a URI without changing the identity of the artifact it previously held.

The central design requirement is therefore **separation of identity, custody, processing, review, epistemic assessment, and storage state**.

## 2. Proposed identity hierarchy

The following is the recommended conceptual hierarchy for review. It is not yet a normative schema.

| Identity | Meaning | Stability | Must not be confused with |
|---|---|---|---|
| `record_id` | Stable identity of an institutionally tracked record or logical subject | Stable across revisions of that record | File path, storage row, digest |
| `record_revision_id` | Identity of one immutable revision of a record's structured content | Immutable; new revision gets a new ID | Mutable `record_id` |
| `artifact_id` | Identity of one immutable artifact object/version | Immutable for that artifact version | Logical record identity or storage locator |
| `storage_locator` | Provider-specific retrieval address or path for an artifact | Mutable; may have multiple replicas | Artifact identity or storage-instance identity |
| `storage_instance_ref` | Fully scoped reference to one provider-local stored instance (provider, provider/format version, volume identity, and local instance ID) | Stable only within the declared provider/volume context; replicas have distinct refs | Institution-wide artifact identity |
| CUCFS `stalk_id` | Immutable volume-local storage-instance ID | Unique only within its CUCFS volume/format context | Global record ID, artifact ID, or complete storage locator |
| digest | Integrity identifier for explicitly scoped bytes or canonical content | Changes when its defined input changes | Identity, authorship, authority, or truth |

### 2.1 Recommended relationship

1. Keep `record_id` as the stable identity already described by `knowledge-envelope.v1`.
2. Give each immutable structured revision a distinct `record_revision_id`, or an equivalent explicitly versioned revision identity.
3. Give each immutable payload/representation version an `artifact_id`.
4. Permit a record revision to reference one or more artifacts with typed roles such as `primary_source`, `attachment`, `parsed_representation`, `derived_output`, or `review_material`.
5. Permit one artifact to have multiple storage locators, including replicas and migrations.
6. Treat CUCFS `stalk_id` as an immutable provider-local storage-instance ID, not as an institution-wide identity or a complete locator. A CUCFS storage reference must include at least the provider, provider/format version, volume identity, and `stalk_id`; a URI remains a separate mutable logical locator.

This model deliberately does not assume that one record equals one artifact. For example, a source record may point to the original uploaded PDF, extracted text, OCR output, and a human-authored annotation. Those objects have distinct byte identities and provenance, while remaining related to one institutional source record.

### 2.2 Artifact identity rule requiring ratification

The interchange contract currently describes `artifact_id` together with `artifact_version`. Before schema publication, choose exactly one of these patterns:

- **Pattern A — version-specific artifact ID:** every immutable artifact version receives a distinct opaque `artifact_id`; no separate numeric `artifact_version` is needed unless retained as display metadata.
- **Pattern B — lineage ID plus version:** `artifact_id` identifies a logical artifact lineage and `artifact_version` identifies one immutable version within it.

Do not combine the patterns ambiguously. The preferred choice is Pattern A because it makes every reference identify one immutable artifact object without requiring a second identity-bearing version field. Lineage can be expressed through typed relations such as `revises`, `supersedes`, or `derived_from`. Under Pattern A, the `artifact_version` field shown in PR #27's illustrative envelope must be removed from the identity contract or retained only as explicitly non-authoritative display metadata; it must never select or identify an artifact version. PR #27 therefore requires a follow-up amendment if Pattern A is ratified. This remains a proposal pending review.

### 2.3 No identity by digest

A digest MUST NOT serve as the primary identity of a record or artifact. Identical bytes may occur in multiple contexts with different custody, provenance, permissions, or institutional roles. A digest may support deduplication or integrity checking, but a deduplication decision must preserve the distinct provenance and relationship assertions of each occurrence.

### 2.4 Proposed cross-layer identity mapping

If the preferred Pattern A is ratified, use this mapping:

| Layer | Identity/reference | Meaning |
|---|---|---|
| Institutional subject | `record_id` | Stable identity of the LKI-tracked source, claim, experiment, project, or other record |
| Structured record revision | `record_revision_id` | One immutable revision of that record's structured envelope/payload; every revision points back to the same `record_id` |
| Immutable digital object | `artifact_id` | Opaque identity assigned to one exact artifact version; a changed artifact receives a new ID |
| Provider storage instance | `storage_instance_ref` | Provider-scoped reference to a stored copy; one artifact may have multiple refs for replicas or migrations |
| CUCFS local instance | provider + format version + volume ID + `stalk_id` | One CUCFS storage instance; `stalk_id` alone is not portable across volumes |
| Retrieval name | URI or provider path | Mutable locator used to find an instance; never the identity of the artifact or record |
| Integrity evidence | digest object | Algorithm, exact scope, encoding, and value; integrity metadata, not identity |

A record revision may reference multiple artifacts with typed roles. An artifact may be referenced by multiple record revisions, but each relationship occurrence must preserve its own contextual provenance and role. A new record revision does not automatically imply that every referenced artifact changed; a new artifact ID is required only for a distinct immutable artifact object/version. Conversely, a changed artifact must not retain the old `artifact_id` merely because its logical role or filename is unchanged.

`record_revision_id` and `artifact_id` must be generated independently. Neither may be inferred from `record_id`, a URI, `stalk_id`, or a digest. The exact identifier syntax, allocation authority, collision handling, and revision-generation procedure remain open schema decisions; historical v1 records must not be assigned fabricated revision IDs during migration.

## 3. Lifecycle is multidimensional

The existing knowledge envelope has one `lifecycle.status` enum containing discovery, preservation, parsing, classification, review, acceptance/rejection, supersession, and quarantine. These values describe different processes and authorities. A single ordered state machine would imply transitions and equivalences that are not justified.

The proposed contract and PR #31 also use lifecycle terms that must be scoped carefully. The following dimensions should remain independent.

### 3.1 Custody and integrity

Owned institutionally; implemented through preservation services and storage adapters.

Candidate states:
- `not_received`
- `received_unverified`
- `preserved_unverified`
- `integrity_verified`
- `integrity_failed`
- `unavailable`

Rules:
- Receipt does not imply preservation.
- Preservation does not imply integrity verification.
- A successful digest check establishes agreement with a trusted expected digest for a declared byte scope; it does not establish source authenticity or truth.
- An integrity failure blocks use as verified content until an explicit, auditable resolution occurs.
- A missing object is unavailable, not empty and not implicitly deleted.

### 3.2 Processing

Owned by the relevant parser, extractor, classifier, or transformation workflow.

Candidate states:
- `not_started`
- `in_progress`
- `completed`
- `failed`
- `unsupported`

Processing output is a derived artifact with its own identity and provenance. Parser failure is not automatically source corruption. A successful parse is not evidence that the parsed interpretation is correct.

### 3.3 Institutional review

Owned by the LKI's authorized review process, not by CUCFS or a model.

Candidate states:
- `not_reviewed`
- `under_review`
- `reviewed`
- `accepted_for_defined_use`
- `rejected_for_defined_use`
- `withdrawn`

Any acceptance or rejection must state its scope and authority. Institutional acceptance is a procedural decision, not a universal truth value. A review decision must identify the exact record revision, artifact, claim digest, or other object reviewed.

### 3.4 Epistemic assessment

Owned by the applicable domain method and deterministic kernel policy, with human authority boundaries defined by institutional governance.

This dimension must not be inferred from storage, parsing, classification, or review status. It may include domain-specific states such as hypothesis, provisionally supported, supported under stated conditions, contradicted, or unresolved. The exact vocabulary belongs in the claim/evidence model and must not be invented as a universal artifact lifecycle.

No storage component, parser, retrieval system, or model may promote an epistemic status merely by writing a record.

### 3.5 Storage-record lifecycle

Owned by CUCFS for its own physical/logical storage entries.

PR #31's candidate states (`candidate`, `current`, `quarantined`, `superseded`, `access_withdrawn`, `tombstoned`) may be useful, but their meanings must be narrowed:

- `candidate`: a proposed ingestion instance not yet committed as retrievable current content.
- `current`: the storage entry selected by the provider's current lookup mapping.
- `quarantined`: the storage entry is retained but withheld from ordinary verified retrieval for a recorded storage/security reason.
- `superseded`: a newer storage entry has replaced this entry in a defined lookup context; the old entry remains addressable by immutable instance identity if retained.
- `access_withdrawn`: a CUCFS storage state indicating that the provider has applied an authenticated instruction to deny ordinary retrieval. CUCFS preserves the instruction/authority reference but does not adjudicate its institutional legitimacy. An institutional `revoked` decision remains a separate governance event and must not be inferred from this storage state.
- `tombstoned`: a storage visibility/retention marker, not proof of physical erasure. The record must disclose whether bytes remain, are inaccessible, or have been verifiably destroyed.

CUCFS may report storage facts and enforce authenticated storage operations. It does not determine whether a claim is true, whether a source is institutionally accepted, or whether a steward has legitimate authority.

## 4. Events, state projections, and history

A current status is a projection of recorded events, not a substitute for the event history.

The architecture SHOULD distinguish:
- **Event:** an immutable statement that an operation or decision was attempted or recorded.
- **State projection:** the current view computed from accepted events under a versioned transition policy.
- **Snapshot:** a reproducible projection captured at a point in time, with the policy/version and input event boundary identified.

An event should minimally identify:
- event ID and event schema version;
- subject identity and subject type;
- event type and declared scope;
- timestamp;
- actor/system identity as asserted by the event producer;
- authorization reference, if applicable;
- reason or decision basis;
- input state/version and resulting state/version where applicable;
- provenance and integrity metadata.

An event's actor field is an assertion, not authentication. Authenticated identity and authority require a separate trust and authorization mechanism. No component may self-authorize by emitting an event that claims it had authority.

Do not require a full event-sourcing architecture before the first safe implementation. However, any implementation that overwrites prior state must preserve enough auditable history to reconstruct who/what changed the state, when, under which policy, and against which immutable subject version.

## 5. Relationship and provenance semantics

Relations must be typed and must identify the exact objects they connect.

At minimum, keep these distinctions:

- `derived_from`: a transformation or output used the referenced input.
- `revises`: a new record revision updates a prior record's structured content.
- `supersedes`: a newer object replaces an older one for a declared purpose without implying deletion or falsity.
- `replica_of`: two storage instances are intended to preserve the same immutable artifact.
- `supports` / `contradicts`: reviewable epistemic assertions about a claim or proposition; not mere storage links or similarity edges.
- `reviews`: a review event addresses an exact immutable subject version.

Every relation assertion should have its own identity, schema version, asserting actor/system, timestamp, and provenance. Where authority or review is required, that must be represented explicitly. A relation's presence does not prove its semantic correctness.

CUCFS RAG edges remain storage/retrieval index relationships unless separately represented as reviewed institutional relation assertions. They must not silently become epistemic relations.

## 6. Mapping the current knowledge envelope

The existing `knowledge-envelope.v1.schema.json` remains the current published schema until a reviewed replacement or migration is approved. This proposal does not rewrite it.

| Existing field/value | Current meaning or issue | Proposed treatment |
|---|---|---|
| `record_id` | Stable institutional identifier | Retain as logical record identity |
| `schema_version` | Envelope schema version | Retain; version the revised schema independently |
| `record_type` | Institutional record category | Retain; define payload schemas separately |
| `lifecycle.status` | Mixes custody, processing, review, and storage concepts | Treat as legacy composite status; do not extend with more mixed values |
| `provenance.content_digest` | SHA-256 digest with a separate scope enum | Migrate to an explicit digest object naming algorithm, scope, encoding, and value |
| `provenance.source_refs` | Source links with a limited relation vocabulary | Preserve mapping; evolve toward typed immutable subject references |
| `related_records` | Typed links to institutional record IDs | Preserve as institutional relations; add exact revision/artifact targets where required |
| `payload` | Type-specific content | Keep separate type-specific schema validation |

### 6.1 Legacy relation interpretation

The v1 relation fields are not interchangeable and must not be migrated as if every link were a provenance edge:

- In `provenance.source_refs`, `derived_from`, `quoted_from`, and `imported_from` describe source/lineage context. They should map to typed provenance relations only where the source data supports that interpretation.
- In `provenance.source_refs`, `corroborates` and `challenges` are epistemic relation assertions, not proof of provenance or custody. Preserve them as legacy assertions requiring explicit subject/version targeting and review metadata before they are used as validated evidence relations.
- In `related_records`, `supports` and `contradicts` are also epistemic assertions. Their presence in a v1 envelope does not establish that the relation was independently reviewed, correctly scoped, or supported by evidence.
- `revises` and `supersedes` are lineage/version relations, but v1 references only a stable `record_id`; they do not identify the exact prior revision. Do not fabricate a revision target during migration.
- Generic relations such as `references`, `related_to`, `part_of`, and `duplicate_of` must retain their original type and provenance. Do not silently recast them as evidence or derivation.

Where a legacy relation lacks an assertion ID, exact immutable target, asserting actor/system, timestamp, or review context, preserve the original relation and mark the missing dimensions as unknown/unavailable. Do not promote it to a validated relation merely because it passes the v1 envelope schema.

The v1 schema currently does not contain explicit immutable record revisions or artifact objects. A migration must not fabricate those identities for historical records. Where the source data cannot establish a value, represent it as unknown/unavailable and preserve the original record.

## 7. Mapping to CUCFS v2.1 and PR #31

CUCFS v2.1 currently provides volume-local record identifiers and URI-oriented lookup, plus payload and record integrity digests. The lifecycle audit documents same-URI replacement, quarantine retention, parent pointer limitations, and stale RAG endpoint behavior. These are implementation facts to address, not semantics to paper over with a new envelope.

PR #31 is a design proposal and should be retained as a source proposal, not merged unchanged as the final institutional lifecycle contract.

Before CUCFS implementation:
1. Define immutable storage-instance identity and its volume/provider scope.
2. Define the current-URI mapping separately from exact instance retrieval.
3. Define whether accepted historical instances remain retrievable and under what retention policy.
4. Define quarantine reason classes and authorized release/restore events.
5. Define replacement behavior that cannot orphan or silently rewrite historical records.
6. Define RAG rebuild/invalidation behavior when current mappings change.
7. Define export naming and manifests so multiple versions/quarantine candidates cannot collide.
8. Define transaction, crash recovery, and idempotency behavior before claiming durability.

The LKI artifact adapter should translate provider-local storage receipts into institution-level artifact references. It must not expose `stalk_id` as a global ID or assume CUCFS has a remote service API.

## 8. Authority boundaries

- CUCFS owns storage mechanics and storage integrity reports.
- Parsers and Hoshi own processing outputs and retrieval proposals.
- The kernel owns deterministic schema/domain validation and digest recomputation for contracts it explicitly defines.
- Lumen coordinates workflows and displays results; it does not manufacture authority.
- Authorized institutional stewards make procedural decisions under ratified governance.
- Domain evidence and methods constrain epistemic assessment; institutional votes do not make empirical propositions true.
- A model's output is an untrusted proposal unless independently validated through the relevant process.
- Information may be copied or exchanged without transferring the authority of its source institution.

## 9. Migration and compatibility principles

1. Do not change the current v1 schema in place.
2. Publish a new schema version only after identity, relation, and lifecycle semantics are ratified.
3. Provide explicit migration rules and fixtures from v1 records to the new model.
4. Preserve original serialized records and source bytes during migration.
5. Never invent revision IDs, custody events, actor identities, review authority, or provenance.
6. Make lossy mappings explicit and machine-detectable.
7. Unknown fields, unsupported schema versions, invalid digests, and ambiguous identity mappings must fail closed at verification boundaries.
8. Migration must be idempotent and produce a report of preserved, transformed, unresolved, and rejected records.

## 10. Decisions required before schema or runtime work

The following decisions remain open and require review:

1. Ratify `record_id` as stable logical institutional record identity.
2. Choose and define `record_revision_id` representation.
3. Ratify the preferred artifact identity Pattern A from §2.2, or document the reason for choosing Pattern B. If Pattern A is ratified, amend PR #27's illustrative envelope and contract text so `artifact_version` is not identity-bearing.
4. Define whether artifacts may be shared across multiple institutional records and how contextual provenance is preserved.
5. Define exact version-targeting rules for relations and review events.
6. Approve separate custody, processing, institutional review, epistemic, and storage lifecycle vocabularies.
7. Define storage quarantine reason classes and authorized restore semantics.
8. Define revocation and tombstone authority, retrieval behavior, and retention disclosure.
9. Define event authentication and authorization references without allowing self-authorization.
10. Define migration policy for existing v1 records and legacy composite lifecycle values.
11. Decide which provider is the preservation authority during the transition; do not assume CUCFS is production-qualified.
12. Define operational retention, backup, restore, and deletion policies before irreplaceable data is entrusted to the system.

## 11. Recommended implementation sequence

1. Review and ratify the identity model, including the Pattern A/Pattern B decision and the exact `storage_instance_ref` scope.
2. Review and ratify the independent lifecycle dimensions and authority boundaries.
3. Amend the proposed artifact interchange contract in PR #27 to match the ratified identity model before publishing schemas or adapters.
3. Update PR #31 to cover only CUCFS storage-record lifecycle and its implementation invariants.
4. Publish Draft 2020-12 schemas for institutional records, immutable revisions, artifacts, relations, and lifecycle events.
5. Create shared known-answer fixtures and migration fixtures.
6. Implement CUCFS lifecycle fixes and regression tests without prematurely changing the on-disk format.
7. Implement the LKI artifact adapter and explicit verification reports.
8. Integrate Lumen, Hoshi, and the kernel against the same conformance fixtures.
9. Conduct backup/restore, interrupted-write, migration, concurrency, and independent security reviews before production claims.

## 12. Non-claims

This document does not:
- ratify institutional governance or the Charter;
- declare the current knowledge envelope production-ready;
- declare CUCFS production-ready or crash-consistent;
- define a universal epistemic status model;
- authenticate actors or authorize institutional decisions;
- create a network API, SDK, or storage service;
- claim that current repositories conform to this proposal;
- authorize merging PR #31 or changing runtime behavior.

**Review principle:** preserve the distinction between what an object is, where it is stored, whether its bytes are intact, how it was transformed, who reviewed it, what authority applied, and what conclusions the evidence supports.
