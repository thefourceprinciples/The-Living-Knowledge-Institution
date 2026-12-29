# LKI Cross-Repository Artifact Interchange Contract v0.1

**Status:** proposed interface contract; not ratified, not implemented as a cross-repository API, and not a production storage guarantee.  
**Scope:** LKI, CUCFS v2.1, Lumen, Hoshi, and deterministic verification services such as `fource-md-kernel`.  
**Purpose:** define how systems identify, preserve, retrieve, transform, and verify the same artifact without confusing storage identity, byte integrity, claim identity, provenance, or epistemic status.

## 1. Executive decision

LKI should use one institution-wide artifact model over multiple storage and execution environments. It should not require every repository to implement the same database or storage engine.

The proposed responsibility split is:

- **CUCFS:** durable volume storage, record indexing, payload preservation, byte-integrity checks, extraction, and storage-level quarantine.
- **fource-md-kernel:** deterministic schemas and domain gates; canonical claim-content hashing; claim/review binding; evidence and dossier validation.
- **Lumen:** user-facing institutional workflows, coordination, provider gateway, review surfaces, and adapters to storage and verification services.
- **Hoshi:** discovery, parsing, retrieval proposals, and derived research artifacts. Hoshi output must not silently replace or overwrite original source artifacts.
- **Research spokes (including Veyra):** produce observations, experiment outputs, models, and derived artifacts with explicit links to inputs and methods.

This is a proposed ownership boundary. It does not assert that the systems are currently integrated or that any repository has adopted this contract.

## 2. Five identities that must remain distinct

1. **Artifact identity** identifies an institutionally tracked artifact version. It is stable and opaque; it is not a path, database row number, or digest.
2. **Storage locator** tells an adapter where that artifact is currently stored. It may change during migration or replication.
3. **Byte digest** identifies a specified byte sequence under a named algorithm. It detects changes to those bytes; it does not establish who created them or whether they are true.
4. **Claim identity/content digest** identifies a versioned claim and its meaning-bearing content under a separately defined kernel contract. It is not interchangeable with a raw-file digest.
5. **Institutional status** records procedural state (for example, proposed, under review, accepted for a defined use, quarantined, superseded, or revoked). Status is not a truth value.

A URI, CUCFS `stalk_id`, SQLite primary key, IndexedDB key, SHA-256 digest, or BLAKE3 digest MUST NOT be silently promoted into another identity class.

## 3. Artifact envelope (proposed)

Every artifact crossing a repository boundary SHOULD be accompanied by a versioned envelope. The envelope describes the artifact; it is not a replacement for the payload.

Illustrative JSON (field names are normative candidates; this example is not yet a published JSON Schema):

```json
{
  "contract": "LKI_ARTIFACT_ENVELOPE_V1",
  "artifact_id": "urn:lki:artifact:01JEXAMPLEOPAQUEID",
  "artifact_version": 1,
  "record_type": "source_document",
  "schema": {
    "id": "LKI_SOURCE_DOCUMENT_V1",
    "version": "1.0.0"
  },
  "created_at": "2026-12-28T00:00:00Z",
  "custody_status": "preserved",
  "payload": {
    "media_type": "text/markdown",
    "byte_length": 1234,
    "digests": [
      {
        "algorithm": "BLAKE3-256",
        "scope": "raw_payload_bytes",
        "encoding": "lowercase_hex",
        "value": "<64 lowercase hexadecimal characters>"
      }
    ]
  },
  "storage": [
    {
      "provider": "cucfs",
      "provider_version": "2.1",
      "volume_id": "<volume UUID>",
      "record_id": "<volume-local stalk_id>",
      "logical_uri": "sources/example.md"
    }
  ],
  "provenance": {
    "origin_type": "user_supplied",
    "source_artifact_ids": [],
    "derived_from": [],
    "transformation_ids": []
  },
  "relations": [],
  "limitations": [
    "Byte integrity does not establish source authenticity or factual truth."
  ]
}
```

### 3.1 Envelope requirements

- `contract` MUST identify a versioned envelope contract.
- `artifact_id` MUST be an opaque, institutionally assigned identifier and MUST NOT be derived solely from payload bytes.
- `artifact_version` MUST distinguish immutable content versions under one logical artifact lineage. Revisions create a new artifact version or new artifact ID according to a documented lineage rule; they do not silently mutate a previously preserved version.
- `record_type` and `schema` MUST be explicit. Unknown mandatory schema versions fail closed at a validator boundary.
- `payload.byte_length` MUST refer to the exact payload byte sequence being digested.
- Each digest MUST state its algorithm, scope, encoding, and value. No algorithm may be inferred from digest length alone.
- `storage` entries are locators, not identity. Multiple replicas are permitted. A locator can be retired without changing artifact identity.
- `provenance` records origin and transformations. Missing provenance MUST be represented as unknown or unavailable, not fabricated.
- `relations` MUST be typed and versioned; free-form text is not sufficient for machine-enforced relations.
- `limitations` MUST remain visible to consumers and must not be dropped during interchange.

The final schema must use JSON Schema Draft 2020-12, reject unexpected properties where appropriate, and define bounded strings, arrays, and numeric values. A schema and cross-language test vectors are a follow-up implementation deliverable, not implied by this design document.

## 4. Digest layers and exact scope

### 4.1 Raw payload digest

A raw payload digest covers the exact bytes stored or retrieved. CUCFS v2.1 currently stores a BLAKE3 payload digest in its record structure and verifies it during extraction and fsck paths. This is a storage-integrity mechanism.

The envelope MUST name the algorithm and scope. For the current CUCFS adapter, the candidate mapping is:

- algorithm: `BLAKE3-256`;
- scope: `raw_payload_bytes`;
- encoding: lowercase hexadecimal;
- value: the digest recomputed from the exact uncompressed payload bytes returned to the caller.

The adapter MUST verify the digest after extraction and before passing bytes to a parser or consumer. If compressed on-volume bytes are also to be identified, that requires a separately named digest scope; it must not be conflated with the uncompressed payload digest.

### 4.2 Structured-record digest

A structured-record digest, if needed, covers a defined canonical serialization of an envelope or record. It requires its own versioned canonicalization contract, including Unicode, number, null/absent, key-order, and encoding rules. It is not defined by this document.

### 4.3 Claim-content digest

The kernel must define a separate versioned claim-content projection and canonical serialization. The digest must be recomputable from the complete claim content available to the verifier.

The current dossier `claim_hash` field is not sufficient by itself: the dossier reference contains a digest-shaped value but not the full claim object, and the current gate does not recompute the digest from that object. PR #18 must not claim exact content binding until the kernel defines how it obtains the complete immutable claim content and recomputes its digest.

### 4.4 Review-binding digest

The review-binding digest is a fourth, separate digest layer. It commits to a specific claim-content digest and review context. It does not replace the raw payload or claim-content digest.

No digest establishes source authenticity, reviewer identity, truth, safety, or institutional authority.

## 5. CUCFS v2.1 mapping and current limitations

The current CUCFS implementation is a buildable Rust crate and CLI with volume creation, ingestion, read-only fsck, limited superblock-replica repair, and extraction. Its record structure includes a numeric `stalk_id`, `parent_stalk_id`, a fixed-size `name_or_uri`, `payload_blake3`, and `record_blake3`.

For interchange purposes:

- `stalk_id` is a volume-local storage record identifier. It is not an institution-wide artifact ID.
- `name_or_uri` is a logical storage path/URI field. It is not immutable identity.
- `payload_blake3` verifies the payload bytes. It is not currently the primary B+ tree lookup key.
- `record_blake3` protects the record structure according to the implementation's record digest routine. It is not a signed provenance statement.
- `parent_stalk_id` is a storage lineage field whose exact lifecycle semantics require further specification; do not map it directly to institutional `derived_from` without a reviewed rule.
- RAG edges are storage/index relationships and must not automatically be interpreted as epistemic evidence or validated claim relations.
- CUCFS quarantine is a storage state. It is not identical to kernel claim quarantine or an institutional review decision.

The current CLI is file/volume-image oriented. A stable remote service API, concurrent-writer protocol, frozen byte-level format, complete migration contract, and production durability guarantee are not established here. No repository should assume that CUCFS already exposes a network endpoint or a stable cross-platform SDK.

The README's earlier description of CUCFS as “content-addressed” is broader than the current lookup implementation demonstrates. Until content-derived addressing and its collision/deduplication semantics are implemented and tested, documentation and adapters SHOULD describe the present system as **integrity-aware indexed storage**, not strict content-addressable storage.

## 6. Repository adapter responsibilities

### 6.1 CUCFS adapter

The adapter SHOULD provide these logical operations, regardless of whether they are initially exposed as CLI wrappers or library functions:

- `put(payload, envelope_metadata) -> storage_receipt`
- `get(storage_locator) -> payload_bytes + integrity_report`
- `verify(storage_locator) -> structured_verification_report`
- `list_versions(artifact_id) -> versioned_locators`
- `quarantine(storage_locator, reason, event_id)`
- `restore_from_quarantine(storage_locator, authorized_event_id)`

These are interface proposals, not current CUCFS API functions. The adapter must not silently overwrite an existing immutable artifact version. Re-ingestion and same-URI replacement semantics must be specified before `put` can be treated as idempotent.

### 6.2 Kernel adapter

The kernel SHOULD accept a complete claim object or a resolvable immutable artifact reference plus a verified retrieval result. It must:

1. Resolve the exact claim version.
2. Verify raw artifact bytes where applicable.
3. Parse and validate the declared claim schema.
4. Recompute the versioned claim-content digest.
5. Validate the review binding against that exact digest.
6. Return distinct storage-integrity, schema-validity, claim-digest, review-binding, and epistemic-status results.

A missing artifact, unavailable locator, unsupported digest algorithm, schema mismatch, or failed digest check MUST NOT be downgraded to a warning that permits a successful content-binding result.

### 6.3 Lumen adapter

Lumen SHOULD coordinate import, preservation, retrieval, review, and export. It may retain local IndexedDB and SQLite working stores, but must label them as local working copies or replicas unless they have been reconciled with the institution's preservation service.

Lumen must preserve source bytes separately from extracted text, normalized text, summaries, embeddings, and model-generated interpretations. Each derived artifact must link to its inputs and transformation record.

### 6.4 Hoshi adapter

Hoshi may parse, classify, deduplicate, summarize, and propose relations. Parser output and generated summaries are derived artifacts. The original uploaded bytes and their original digest must remain independently retrievable.

Hoshi's parser success is not CUCFS integrity verification, and Hoshi's retrieval score is not claim validation or authority to promote a claim.

## 7. Provenance and relation model

The initial relation vocabulary SHOULD include:

- `derived_from`: output was produced using one or more input artifacts;
- `transformed_from`: a transformation changed representation while retaining a declared source link;
- `supports`: an evidence artifact is asserted to support a claim (requires a reviewable assertion, not automatic truth);
- `contradicts`: an artifact is asserted to conflict with a claim or another artifact;
- `reviews`: a review artifact addresses a specific claim version/digest;
- `supersedes`: a newer version replaces an earlier version for a defined purpose without deleting the earlier version;
- `replica_of`: two stored objects are intended to represent the same immutable artifact version.

Relations MUST include their own stable IDs, schema version, asserting actor/system, timestamp, and provenance. A relation's existence does not prove its semantic correctness. RAG similarity edges must remain distinguishable from reviewed semantic relations.

## 8. Failure, quarantine, and recovery semantics

- A failed byte digest means the retrieved payload is not verified and must not be consumed as verified content.
- An unavailable artifact is not an empty artifact.
- A missing provenance field is unknown, not proof of no provenance.
- A parser failure is structural-validation failure, not proof that the source is corrupt.
- A schema failure is not automatically a storage-integrity failure.
- Storage quarantine, parser quarantine, security quarantine, and epistemic dispute must have distinct reason codes and lifecycles.
- Repair must be explicit, narrowly scoped, and auditable. A repair operation must preserve a before/after record and must not silently rewrite source evidence.
- A successful CUCFS fsck report does not establish that all artifacts in the volume are epistemically valid or even all retrievable through every higher-level adapter.

## 9. Security and authority boundaries

- Payloads, envelopes, filenames, URIs, parser output, model output, and relation proposals are untrusted input.
- Storage locators must be validated by the storage adapter; path traversal and symlink behavior must fail closed.
- Algorithms and schema versions must be allowlisted by trusted configuration, not selected as executable instructions by a payload.
- Hashes provide integrity relative to a trusted digest; signatures or authenticated custody events are required when source identity or actor attribution matters.
- A system cannot authorize itself. Lumen, Hoshi, CUCFS, and the kernel cannot grant themselves institutional authority through a stored record or digest.
- Institutional approval cannot make a false physical proposition true.
- Information may be replicated or exchanged without transferring the authority of the originating institution.

## 10. Conformance and implementation sequence

Do not implement all adapters at once. Use this order:

1. **Contract review:** resolve identity, versioning, relation vocabulary, digest scopes, quarantine semantics, and authority boundaries.
2. **Schema:** publish Draft 2020-12 envelope and relation schemas with strict limits and examples.
3. **Known-answer vectors:** shared byte-level vectors for raw payload digests, canonical envelope digests (if adopted), claim-content digests, and review bindings. Each layer has a distinct test suite.
4. **CUCFS adapter prototype:** map current volume records to opaque artifact IDs and storage locators without changing the on-disk format prematurely.
5. **Kernel resolver:** fetch complete immutable claim content and recompute its digest before review binding.
6. **Lumen/Hoshi integration:** preserve originals, record derived outputs, and expose explicit verification reports.
7. **Cross-repository conformance tests:** mutation, missing object, wrong locator, digest mismatch, duplicate URI, changed bytes, unsupported schema, stale version, quarantine transition, restore, replica mismatch, and provenance-link preservation.
8. **Operational qualification:** backup/restore drills, interrupted-write testing, concurrency tests, migration rehearsal, and independent security review before irreplaceable data is entrusted to CUCFS.

## 11. Non-goals and explicit non-claims

This v0.1 document does not:

- declare CUCFS production-ready or its on-disk format frozen;
- create a content-addressable object store;
- define a network protocol or authentication mechanism;
- make CUCFS the sole source of truth for institutional records;
- define a universal truth score or claim-promotion policy;
- treat a hash as evidence of truth, authorship, or reviewer independence;
- ratify LKI governance or change the Charter;
- claim that current Lumen, Hoshi, CUCFS, and kernel code already conforms.

## 12. Open decisions for review

1. Should `artifact_id` be a UUIDv7, ULID, or another opaque identifier? It must not be derived from content.
2. What immutable versioning rule applies when the same logical source is re-ingested with identical or changed bytes?
3. Should raw payload digest agility require BLAKE3 and SHA-256 dual digests during a transition, or one algorithm per artifact version?
4. What is the canonical relation schema and how are relation assertions independently reviewed?
5. What authenticated custody-event mechanism is required for actor attribution and cross-institution exchange?
6. What are the exact lifecycle semantics for CUCFS active, quarantine, replacement, and historical records?
7. What adapter form should be implemented first: Rust library API, stable CLI JSON protocol, or a local service?
8. Which storage is the preservation authority during the transition while CUCFS remains volume-image/CLI oriented?

Until these decisions are reviewed, this contract is a design baseline only.
