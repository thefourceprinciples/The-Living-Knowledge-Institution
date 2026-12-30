# CUCFS v2.1 Record Lifecycle State Machine v0.1

**Status:** proposed lifecycle contract for review; not ratified and not implemented.  
**Scope:** accepted storage records, replacement, quarantine candidates, supersession, restoration, storage access withdrawal, tombstones, RAG reconciliation, and export.  
**Compatibility:** design-only. This document does not change the v2.1 on-disk format, CLI, or current behavior.

## 1. Purpose

The lifecycle audit and characterization tests establish that CUCFS v2.1 has an incomplete record lifecycle:

- successful same-URI ingestion replaces the prior active index entry without retaining a supported historical retrieval path;
- failed same-URI ingestion preserves the current accepted record and appends a quarantine candidate;
- multiple quarantine candidates with one URI cannot all be exported to distinct destinations;
- a successful replacement can leave RAG edges pointing to a record no longer present in the active index.

This proposal defines target semantics before runtime changes. It is not a claim that these semantics are already present.

## 2. Design invariants

1. **Record-instance identity is immutable.** A `stalk_id` identifies one volume-local record instance and is never reused.
2. **URI is a locator, not identity.** A URI may be reused by successive record instances and must not identify a unique historical version.
3. **Accepted content is not silently destroyed by replacement.** A new accepted version supersedes the previous current version; it does not erase its retrievable historical record.
4. **A rejected candidate does not silently revoke accepted content.** Failed ingestion creates a quarantined candidate while leaving the prior current accepted version unchanged, unless a separate institutional revocation decision is made and expressed through an authenticated storage instruction, or a distinct storage tombstone operation is committed under policy.
5. **Lifecycle transitions are auditable.** State changes must be represented by validated metadata and/or append-only lifecycle events; absence from an index is not a sufficient history record.
6. **Indexes are projections.** The active index and current RAG graph are derived views over lifecycle records/events and must be reconcilable.
7. **Storage state is not epistemic status.** Quarantined, current, superseded, access-withdrawn, or tombstoned in CUCFS does not establish whether a claim is true, false, supported, or institutionally approved. Institutional revocation remains a separate governance decision.
8. **No implicit authority.** CUCFS records the outcome and the supplied actor/event reference; it does not authenticate an actor or grant institutional authority.

## 3. Proposed record and lifecycle concepts

Keep these concepts distinct:

- **Record instance:** immutable payload and metadata addressed by volume-local `stalk_id`.
- **Logical URI:** mutable name/locator that can have multiple record instances over time.
- **Lifecycle event:** immutable transition record with event ID, target record ID, event type, timestamp, prior/current state, and optional caller-supplied actor/authorization reference.
- **Current pointer:** derived mapping from logical URI to at most one current accepted record instance.
- **Historical record:** an accepted record that was current previously but has been superseded, had retrieval access withdrawn, or been tombstoned. Historical records remain addressable unless a separately specified retention policy says otherwise.
- **Quarantined candidate:** an ingested storage record that failed a defined CUCFS storage-integrity or provider-policy check, or was placed on a documented storage hold. It is not current retrievable content. This state does not express institutional review or epistemic assessment.
- **RAG edge:** derived relationship between exact record-instance IDs in the current accepted set. It is not a claim-evidence relation.

A byte-identical re-ingestion is still a distinct ingestion event. Whether it creates a new record instance or resolves to an existing immutable instance is a future deduplication decision; it must not be inferred from the current BLAKE3 digest field.

## 4. Proposed state model

The following are lifecycle states, not necessarily literal on-disk flags. A future implementation may represent them as an event log plus materialized indexes.

| State | Meaning | Current URI pointer? | Payload retained? |
|---|---|---:|---:|
| `candidate` | Ingested; validation decision not yet committed | No | Yes |
| `current` | Accepted version selected as current for its URI | Yes | Yes |
| `quarantined` | Candidate withheld after a defined CUCFS storage-integrity or provider-policy check/hold | No | Yes, subject to retention policy |
| `superseded` | Previously current accepted storage instance replaced by a newer accepted instance | No | Yes, subject to retention policy |
| `access_withdrawn` | Provider has applied an authenticated instruction to deny ordinary retrieval; CUCFS records the instruction reference but does not adjudicate its institutional authority | No | Policy-dependent |
| `tombstoned` | Explicit storage visibility/retention marker; payload retention/deletion remains a separate policy | No | Policy-dependent |

Do not collapse `quarantined` and `access_withdrawn`: quarantine concerns a candidate or storage/policy hold; access withdrawal applies an explicit instruction to deny retrieval of a stored instance. Institutional revocation is a governance decision outside CUCFS; CUCFS may enforce a properly authenticated storage instruction without deciding whether the issuing actor had legitimate institutional authority. Do not equate `tombstoned` with physical erasure.

### 4.1 Transition rules

- `candidate -> current`: the defined CUCFS storage-integrity and provider-policy checks succeed and the storage acceptance operation commits. This does not mean the institution accepted the source or claim.
- `candidate -> quarantined`: a CUCFS storage-integrity check fails or a defined provider-side hold condition is recorded. CUCFS validation must not infer institutional review or epistemic outcomes.
- `current -> superseded`: a different candidate for the same logical URI is accepted and atomically becomes current.
- `current -> access_withdrawn`: an authenticated storage instruction to deny ordinary retrieval is committed and its authority reference is preserved; CUCFS records enforcement, not the legitimacy of the institutional decision.
- `current -> tombstoned`: an explicit storage tombstone event is committed under a defined policy. Institutional revocation, storage access withdrawal, tombstoning, and physical erasure remain distinct events and decisions.
- `superseded -> current`: restoration is an explicit event that selects the historical record as current; it must not rewrite the old record's identity or payload.
- `quarantined -> current`: only after a new, explicit re-evaluation/acceptance event; quarantine history remains visible.
- `quarantined -> superseded` is not a normal transition: a rejected candidate was never an accepted current version.
- Terminal or otherwise unsupported transitions fail closed. A new evaluation creates a new event rather than editing prior history.

The institutional authorization policy for revocation and restoration belongs to LKI governance/operations. CUCFS may enforce a storage access-withdrawal or tombstone instruction only under the provider's authenticated command boundary; it validates event structure and preserves the supplied authorization reference but does not decide who has institutional authority or whether an institutional revocation is justified.

## 5. Ingestion transaction semantics

### 5.1 Accepted replacement

For a passing candidate at URI U:

1. Allocate a new immutable record-instance ID.
2. Preserve the complete payload and raw-byte digest.
3. Record an acceptance event for the new instance.
4. If U already has current record A, record that A is superseded by the new instance B.
5. Atomically publish the new current pointer U -> B and reconcile all current-state indexes.
6. Keep A retrievable by its record-instance ID and lifecycle history.

If the operation fails before the commit point, the previous current pointer and indexes remain valid. The implementation must define a crash-safe commit protocol before claiming this property.

### 5.2 Rejected candidate

For a failing candidate at URI U:

1. Allocate a distinct record-instance ID.
2. Preserve candidate bytes and digest if the configured policy permits retention.
3. Record the rejection/hold reason using a bounded, versioned reason code and optional diagnostic.
4. Mark the candidate quarantined for the defined CUCFS storage-integrity or provider-policy reason.
5. Leave any existing current accepted pointer U -> A unchanged.
6. Do not create current RAG edges from the rejected candidate.

A later accepted candidate does not silently erase or relabel earlier quarantine events. Resolution is represented by a new event.

### 5.3 Idempotency and duplicate bytes

The system must distinguish:
- repeated request delivery (same operation/event ID);
- a new ingestion event with identical bytes;
- a new ingestion event with changed bytes;
- a new version at an existing URI.

Retries using the same idempotency key should not create duplicate lifecycle events. Distinct ingestion events must not be merged solely because their payload digests match. The exact idempotency-key and deduplication contract remains open.

## 6. Lineage and `parent_stalk_id`

The existing `parent_stalk_id` field is not currently enforced as a resolvable, acyclic version-history reference. Do not silently assign it several meanings.

**Proposal:** define a version lineage relation explicitly as `supersedes` (new accepted instance -> prior accepted instance), and keep general containment/parent-child relationships separate. A predecessor must remain retrievable if the relation is intended to provide navigable history.

For compatibility, existing `parent_stalk_id` values should be treated as legacy hints until their semantics are migrated and validated. A future format revision may deprecate the field or define one precise meaning. It must not be treated as proof of derivation, provenance, or claim support.

## 7. RAG current-index reconciliation

**Proposal:** treat the current RAG graph as a derived index over the exact set of current accepted record-instance IDs.

After any operation that changes the current accepted set:

- remove or retire edges whose endpoints are no longer current;
- recompute or incrementally reconcile edges for affected current records;
- ensure every active edge endpoint resolves to a current accepted record;
- publish the record-index and RAG-index roots atomically, or use a recovery protocol that can detect and repair an incomplete publication;
- make read-only fsck verify the same invariant.

RAG similarity/association is not evidence, provenance, or a reviewed semantic relation. Historical relationships, if needed, belong in a separately versioned relation/event ledger and must name exact record-instance IDs.

## 8. Export and retrieval

Retrieval should support exact record-instance ID and, separately, current-by-URI resolution. A URI-only request must never silently return an arbitrary historical or quarantined version.

Quarantine-inclusive export must give each candidate a deterministic, collision-free destination, for example a URI-safe path containing the record-instance ID. The export must also emit a manifest mapping:

- record-instance ID;
- logical URI;
- lifecycle state;
- event/version reference;
- payload length and digest;
- exported relative path;
- verification result.

Export must refuse path traversal, symlink escapes, and overwrites unless an explicit safe policy is supplied. One failed item must be reported distinctly from a successful partial export; callers must not receive a success status that hides omitted candidates.

## 9. Revocation, tombstones, and retention

Institutional revocation, storage access withdrawal, tombstoning, and physical erasure are distinct. A CUCFS access-withdrawal event records enforcement of an authenticated storage instruction; it is not itself an institutional revocation decision. Neither access withdrawal nor tombstoning automatically implies secure physical erasure.

A future retention policy must separately specify:
- whether payload bytes remain retrievable after revocation;
- whether tombstones preserve metadata/digests;
- who may authorize physical erasure;
- how replicas and backups receive deletion/retention events;
- how legal, privacy, safety, or security holds interact with retention;
- how a restored record is reintroduced as current without rewriting its historical events.

Do not implement physical deletion semantics until these policies and recovery behavior are reviewed.

## 10. Required regression matrix

The implementation must eventually test at least:

1. first accepted ingestion creates one current record;
2. accepted same-URI replacement retains and retrieves the predecessor;
3. rejected same-URI candidate leaves the current accepted record unchanged;
4. repeated rejected candidates remain individually retrievable/exportable;
5. quarantined-only URI followed by accepted ingestion retains quarantine history;
6. restoration of a superseded record is explicit and auditable;
7. revocation removes a record from current resolution without silently erasing its payload;
8. tombstone behavior is distinct from revocation and physical erasure;
9. RAG endpoints remain valid after replacement, revocation, and restoration;
10. RAG graph contains no rejected or non-current endpoint;
11. exact-ID retrieval and current-by-URI retrieval cannot be confused;
12. export manifests cover every exported record and report every omitted/failed record;
13. repeated operation IDs are idempotent;
14. distinct same-byte ingestion events do not collapse accidentally;
15. interrupted writes at each commit boundary recover to a valid old or new state, never a mixed index state;
16. fsck validates lifecycle references, event ordering, and all current-index invariants.

Tests 15 and 16 require explicit recovery and event-format designs; they cannot be satisfied by ordinary round-trip tests alone.

## 11. Implementation sequence

1. Review and decide this lifecycle model with LKI maintainers/stewards.
2. Define lifecycle event schema and exact transition table; keep it separate from the existing record layout initially.
3. Add read-only inspection/query support for current, historical, and quarantined records.
4. Design a transactional publication/recovery protocol for record and RAG index roots.
5. Implement accepted-version retention and explicit supersession.
6. Implement quarantine version-addressed export and manifests.
7. Reconcile RAG edges on every current-set transition.
8. Define restoration, revocation, tombstone, retention, and authorization integration.
9. Add crash/interruption fault-injection and migration tests.
10. Only after the above, consider a storage-format revision or cross-repository adapter.

## 12. Open decisions

This proposal intentionally leaves the following unresolved:

1. Should history be retained indefinitely, or under a defined retention policy?
2. Should lifecycle events live in a dedicated B+ tree, an append-only journal, or another structure?
3. What transaction/commit protocol fits the current volume format and allocator?
4. Should a same-byte re-ingestion create a new record instance, a new event referencing an existing immutable payload, or depend on caller intent?
5. What is the exact event identity/idempotency contract?
6. What are the bounded reason codes for quarantine, storage access withdrawal, and tombstone events? Institutional revocation reason codes belong to the LKI governance process.
7. What actor/authorization evidence must be carried into the storage layer?
8. What compatibility treatment is required for existing `parent_stalk_id` values and existing volumes?
9. What exact deterministic export naming and manifest schema should be standardized?
10. What RAG rebuild strategy is safe and efficient for current volumes?

## 13. Non-claims

This document does not:
- change current CUCFS behavior;
- define a frozen on-disk format or migration;
- prove crash consistency, durability, or concurrent-writer safety;
- establish institutional authority or ratify LKI governance;
- turn RAG edges into evidence;
- define content-addressable storage or deduplication;
- authorize physical deletion or retention of user data;
- qualify CUCFS for sole-copy preservation of irreplaceable material.

**Conclusion:** CUCFS should move from implicit URI replacement and partially retained quarantine toward explicit, auditable record-instance lifecycle semantics. The next implementation should follow a reviewed state machine and transaction design, not guess at runtime behavior.
