# CUCFS v2.1 Record Lifecycle Audit

**Status:** source-level engineering audit; no runtime changes.
**Scope:** current `implementation/cucfs-v2.1/` record ingestion, active/quarantine indexes, lineage fields, RAG index rebuild, fsck, extraction, and available lifecycle tests.
**Purpose:** establish observed behavior before defining a durable LKI artifact/version contract.
**Non-claim:** this is not a security certification, durability qualification, or proof that every historical volume behaves identically.

## 1. Executive finding

CUCFS v2.1 currently implements an indexed active-record set, an accumulating quarantine-record set, and a derived RAG index. It does **not** yet implement a complete, verified historical-version lifecycle.

The most consequential findings are:

1. A passing same-URI replacement replaces the active-tree entry with a new record. The new record stores the prior active `stalk_id` in `parent_stalk_id`, but the prior record is not retained in either the active or quarantine tree.
2. The verifier does not validate `parent_stalk_id` resolution or lineage semantics.
3. A failed replacement leaves the previous active record in place and appends the rejected candidate to quarantine. This differs from the successful-replacement path.
4. RAG rebuild filtering compares old edge endpoints against the IDs of newly created records. Edges to the replaced old record can therefore survive even though that endpoint is no longer active; fsck then rejects the stale endpoint.
5. Quarantine records are retained across ingestion, but there is no explicit promote/restore/delete lifecycle command. Extraction with `--include-quarantine` exports candidates under a separate `quarantine/` path; it does not restore them to active status.
6. Available end-to-end tests cover a basic format/ingest/fsck/extract round trip, not the state-transition matrix described below.

These are observed implementation limitations, not a judgment that every behavior is necessarily unintended. The semantic policy must be decided before code is changed.

## 2. Evidence standard

- **Observed:** directly follows from the current source path.
- **Tested:** a test currently exercises the behavior.
- **Not checked:** no corresponding verifier assertion or lifecycle test was found in the reviewed implementation.
- **Decision required:** source behavior exists, but the intended institutional/storage semantics are unspecified.

Relevant implementation files:

- `src/ingest.rs` — reads both record trees, builds the active URI map, evaluates and writes records, rebuilds the RAG tree, and commits the image.
- `src/fsck.rs` — validates superblocks, records, extents, payload digests, and active RAG edges.
- `src/extract.rs` — exports active records and optionally quarantined records.
- `src/layout.rs` — defines `StalkRecordV2`, `parent_stalk_id`, state flags, and RAG edge fields.
- `tests/volume_roundtrip.rs` and `tests/cli_smoke.rs` — current integration-level round-trip coverage.

## 3. Record transition findings

### F-01 — Successful same-URI replacement drops the prior record from the indexes

**Observed source path (`ingest_into_volume`):**

- Existing active records are loaded into `active_by_uri`.
- For an incoming file, `previous_id` is taken from the currently active record with the same URI.
- A newly evaluated record receives a new monotonically incremented `stalk_id` and stores `previous_id` in `parent_stalk_id`.
- If evaluation passes, `active_by_uri.insert(uri, record)` replaces the old map entry.
- The active B+ tree is then rebuilt from the map values; the old record is not added to quarantine or another history tree.

**Consequence:** after a successful replacement, the predecessor may no longer be discoverable through either record tree even though the new record points to its ID. The predecessor's old payload blocks are not automatically reclaimed by this path; they become unreachable from the current record indexes while the allocator remains append-oriented.

**Not tested:** no end-to-end test re-ingests the same URI and verifies whether the earlier version remains retrievable.

**Decision required:** Should a passing replacement retain every prior immutable version, retain only a configured history window, or explicitly declare the prior version superseded while preserving a durable tombstone/lineage record? For an institutional archive, silently losing indexed access to the predecessor is not an acceptable default.

### F-02 — Failed replacement preserves the old active record and appends a quarantine candidate

**Observed source path:**

- `previous_id` is still taken from the active URI map.
- When evaluation fails, the new record is appended to `quarantine_records`.
- The failure branch does not remove the existing active URI map entry.
- The new quarantined candidate carries `parent_stalk_id = previous_id` when an active predecessor existed.

**Consequence:** the last accepted active version remains active while the rejected candidate is separately retained. This is a useful last-known-good behavior, but it is asymmetric with F-01.

**Decision required:** Explicitly adopt or reject this policy. If adopted, define the quarantined candidate as a rejected ingestion attempt, not the current artifact version. Specify how a later passing attempt relates to both the last accepted version and earlier rejected attempts.

### F-03 — Quarantine history accumulates without an explicit resolution lifecycle

**Observed source path:**

- Existing quarantine records are loaded at the start of ingestion.
- New failed candidates are appended.
- A passing candidate does not remove or mark earlier quarantine records as resolved.
- Repeated failed attempts can therefore create multiple quarantined records with the same URI.

**Consequence:** quarantine currently behaves more like an accumulating record collection than a single current rejected-state index. However, the on-disk record has no explicit quarantine reason code, resolution state, or review-event reference in the reviewed layout.

**Extraction limitation:** `extract --include-quarantine` writes quarantine candidates below a separate `quarantine/` output directory. It does not promote them, clear quarantine flags, or record a restoration event. Multiple quarantined records with the same URI map to the same relative extraction destination and can cause a duplicate-destination failure.

**Decision required:** Define whether quarantine is append-only history, a current-state index, or both (with distinct structures). Define resolution, supersession, promotion, retention, and export behavior.

### F-04 — `parent_stalk_id` is not a verified lineage contract

**Observed source path:**

- The field is assigned from the active record currently mapped to the same URI, or zero if none exists.
- The reviewed verifier builds record-ID maps for active and quarantine records but does not validate parent references.
- No rule is enforced for whether a parent must exist, whether it must share the URI, whether cycles are prohibited, or whether a parent may be quarantined.

**Consequence:** a nonzero parent can be dangling after a successful replacement (F-01), and fsck can still pass because it does not check the parent relationship.

**Decision required:** Choose one exact meaning. Recommended distinction:
- `previous_accepted_version_id`: prior accepted version of the same logical artifact;
- `previous_attempt_id`: immediately preceding ingestion attempt, including rejected attempts;
- `derived_from_artifact_id`: provenance relation to source material.

Do not overload one field with these different meanings. If `parent_stalk_id` is retained, define its semantics and make fsck validate the invariant.

### F-05 — RAG edges can remain attached to replaced, no-longer-active IDs

**Observed source path:**

- The rebuild collects IDs from `updated_active`, which contains the newly created records.
- It retains an existing active edge when neither endpoint ID is in that new-ID set.
- Existing edges refer to the predecessor's old `stalk_id`, not the newly created replacement ID.
- The old record is absent from the rebuilt active tree after successful replacement.
- fsck resolves active edge endpoints only against the current active-record map and reports unresolved endpoints as invalid.

**Consequence:** when a replaced record had active RAG edges, those edges can survive the rebuild while pointing to a record no longer present in the active tree. A subsequent fsck can fail the volume because of those stale edges. This is a concrete consistency risk, not merely an unresolved graph-history preference.

**Decision required:** Treat the current RAG index as a derived projection of the current active set. On any active-set mutation, rebuild or invalidate every edge whose endpoint is removed/replaced, using the set of *retired old IDs* as well as new IDs. If historical relationships are needed, store them separately as immutable, version-bound relation records rather than retaining stale active edges.

### F-06 — RAG history semantics are not implemented

**Observed source path:**

- Only existing edges marked active are candidates for retention.
- Inactive edges are not copied into the rebuilt edge collection.
- The writer derives new edges from rune resonance and current active file records.
- fsck checks active-edge endpoint and derived metadata consistency; it does not establish historical relation retention.

**Consequence:** the RAG index behaves as a current-state derived graph, not a historical evidence ledger. Edge IDs and creation timestamps do not by themselves provide durable history if edges are discarded during rebuild.

**Decision required:** Document RAG as a disposable/rebuildable current-state similarity projection. Keep reviewed semantic relations and historical graph assertions in a separate version-bound relation/event layer.

## 4. Additional lifecycle observations

### 4.1 Duplicate URI policy

The ingestion path rejects duplicate URIs while constructing the active URI map. Quarantine records are loaded separately and can contain repeated URIs. The verifier checks duplicate stalk IDs across trees but does not enforce a single cross-tree URI uniqueness rule.

This can be valid if active and quarantined records represent distinct states/attempts, but consumers need a defined selection rule and a stable way to enumerate all versions/attempts.

### 4.2 Directory/file collisions

Directory ingestion skips a URI already present in the active map. A file ingested at a URI currently represented by a directory follows the file path and can replace that active-map entry. The reverse transition and its intended policy are not specified. Tests should cover file-to-directory and directory-to-file collisions.

### 4.3 Delete and restore

The current CLI exposes `mkfs`, `ingest`, `fsck`, and `extract`; `mount` is deliberately disabled. There is no explicit record delete, tombstone, quarantine-resolution, or promote-to-active command in the reviewed CLI. Extraction is export, not an in-volume restoration operation.

### 4.4 Integrity versus identity

BLAKE3 payload digests verify extracted bytes against the record's stored digest. They do not provide immutable version identity, prove source authenticity, or guarantee that every historical version remains indexed. Numeric `stalk_id` values are volume-local record identifiers.

## 5. Current test coverage

The two integration tests currently visible in `tests/` cover:

- format, ingest one payload, fsck, extract, compare bytes;
- equivalent executable CLI smoke flow and explicit refusal to mount.

The reviewed tests do not establish:

- same URI + identical bytes;
- same URI + changed bytes;
- active -> rejected candidate;
- active -> passing replacement;
- quarantine-only URI -> passing candidate;
- repeated quarantine attempts for one URI;
- parent reference validity and cycle rejection;
- stale RAG edge removal after replacement;
- RAG rebuild determinism;
- file/directory URI collision transitions;
- promotion, deletion, tombstone, or restoration semantics;
- crash interruption during image commit.

This list describes the reviewed integration coverage; module-level unit tests cover additional binary/integrity cases but do not replace the missing lifecycle matrix.

## 6. Recommended lifecycle contract

Before implementation, adopt these separations:

1. **Logical artifact identity** — stable opaque identity for the logical source/object.
2. **Immutable artifact version** — a distinct version for each accepted byte/structured-content state.
3. **Ingestion attempt** — an event that may be accepted, rejected, retried, or abandoned.
4. **Storage record/locator** — volume-local `stalk_id`, extent, and index location.
5. **Raw payload digest** — integrity check over exact uncompressed source bytes.
6. **Review/quarantine state** — explicit, reason-coded state with its own event history.
7. **RAG projection** — rebuildable similarity graph over currently selected active versions.
8. **Reviewed relation history** — separate immutable, provenance-bearing assertions bound to exact artifact versions.

Recommended baseline rules:

- Never silently discard indexed access to a prior accepted version when replacing it.
- Preserve rejected attempts separately from accepted version history.
- A failed candidate must not displace the last accepted version.
- A passing candidate may supersede the current accepted version, but must retain a resolvable predecessor/version relation.
- A RAG active edge must always resolve to the exact active versions it names.
- Historical relations must not be represented by stale active RAG edges.
- fsck must fail closed on dangling mandatory lineage references, duplicate IDs, invalid state/tree combinations, and active RAG endpoints that do not resolve.
- Restore/promote/delete operations must be explicit, auditable, and non-destructive by default.

## 7. Required transition test matrix

| Scenario | Expected invariant to specify and test |
|---|---|
| First ingest passes | One accepted version; no predecessor |
| First ingest fails | One quarantine attempt; no accepted version |
| Same URI, identical bytes | Explicit idempotency or distinct-attempt rule; no silent ambiguity |
| Same URI, changed bytes, passes | New immutable version; predecessor remains resolvable |
| Same URI, changed bytes, fails | Previous accepted version remains current; rejected attempt retained |
| Quarantine-only URI later passes | Accepted version linked to prior attempt without mislabeling it as accepted predecessor |
| Repeated failures | All retained attempts enumerable; extraction does not collide |
| Replace record with RAG edges | No active edge points to retired version ID |
| Rebuild same logical active set | Deterministic graph projection or explicitly documented nondeterminism |
| File/directory collision | Explicitly reject or define conversion semantics |
| Restore/promote | State transition recorded; source candidate remains auditable |
| Delete | Tombstone/retention policy explicit; no silent loss of lineage |
| Corrupt/dangling parent | fsck rejects if parent is mandatory; otherwise field semantics explicitly permit it |

## 8. Recommended implementation order

1. Approve the lifecycle semantics and distinguish artifact version from ingestion attempt.
2. Add transition tests first, including a regression test that demonstrates the stale-RAG-edge replacement case.
3. Add fsck checks for the adopted lineage and state invariants.
4. Correct RAG rebuild filtering against retired old record IDs.
5. Implement explicit quarantine resolution and restoration only after the data model supports auditable transitions.
6. Reconcile the binary storage specification and migration policy before freezing the format.
7. Run fault-injection, concurrency, and recovery qualification before any production-readiness claim.

## 9. Conclusion

CUCFS v2.1 has meaningful byte-integrity and structural-validation work, but the current record lifecycle is not yet a safe institutional version-history contract. The immediate engineering priority is to specify accepted versions, rejected attempts, predecessor relations, and current RAG projection semantics, then test those transitions before changing runtime behavior.

Until then, use CUCFS as experimental integrity-aware indexed storage with independent backups—not as the sole preservation authority for irreplaceable LKI records.
