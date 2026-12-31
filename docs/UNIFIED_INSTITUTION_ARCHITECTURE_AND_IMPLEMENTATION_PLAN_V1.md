# Unified Institution Architecture and Implementation Plan v1

**Document ID:** LKI-ARCH-UNIFICATION-001  
**Version:** 1.0.0  
**Status:** Proposed for steward review  
**Authority:** Advisory architecture; no Charter amendment or ownership transfer  
**Implementation status:** Not implemented by this document  
**Scope:** LKI, Lumen, Hoshi Engine, fource-md-kernel, optional FOURCE-Link communication, SSI-related work, CUCFS, and research repositories

## 1. Purpose

This document consolidates the existing ecosystem architecture proposals into one actionable implementation sequence. It is a synthesis and routing document, not a replacement for the existing contracts, ownership registers, Charter, research specifications, or repository implementations.

The objective is an institution that functions as a coherent whole while preserving independent components, portable records, transparent evidence, human stewardship, and replaceable infrastructure.

Do not restart the ecosystem-wide audit for routine implementation work. Reopen a specific question only when new evidence, an incompatibility, a material change, or a steward decision requires it.

## 2. Evidence and authority conventions

Every architectural statement and implementation report must distinguish:

- **Verified implementation:** directly supported by inspected code, tests, workflow runs, or reproducible artifacts at a pinned revision.
- **Documented design:** stated in an existing specification but not independently demonstrated.
- **Proposed:** a target design, ownership nomination, or future requirement.
- **Unknown:** not yet established.
- **Accepted by steward:** an explicit decision recorded through the applicable process.

A proposal, repository name, schema location, successful hash check, passing test, or model-generated report does not independently establish institutional authority, scientific truth, or production readiness.

The Charter and duly adopted governance instruments remain superior to technical contracts. This document does not assert a Charter ratification date, create a governance council, define a new office, or transfer ownership.

## 3. Unified system boundaries

| Component | Target responsibility | Must not become |
|---|---|---|
| Living Knowledge Institute | Institutional record model, governance records, stewardship procedures, shared institutional contracts, registry and public knowledge commons | A monolithic runtime or duplicate implementation of every service |
| Lumen | Human-facing Steward Console, research coordination, workflow presentation, provider adapters, operational visibility and review interaction | The institution's sole memory, authority, or storage dependency |
| Hoshi Engine | Source discovery, ingestion, parsing, deduplication, retrieval proposals and derived research artifacts | An authority that accepts claims or promotes knowledge |
| fource-md-kernel | Deterministic validation of its owned mandate, dossier, claim-ledger and kernel-delta contracts; reproducible bounded checks | A universal arbiter of truth or institutional authority |
| SSI-related components | Optional claim relationships, state lifecycle, dependency tracking and voluntary identity exchange where implemented and reviewed | A mandatory boot dependency or source of transitive trust |
| CUCFS | Experimental storage, retrieval, integrity and archival research | A required production archive until recovery and interoperability are demonstrated |
| FOURCE-Link | Optional node-to-node communication, transport coordination, and interoperability | A central authority, archive, identity provider, or mandatory dependency |
| Research repositories | Independent domain-specific experimentation, methods, observations and derived artifacts | Mandatory runtime dependencies merely because they are part of the ecosystem |

These are target boundaries. Existing ownership registers and applicable governance processes determine adoption. The existing kernel ownership register explicitly distinguishes proposed, adopted, implemented, verified and superseded states; preserve those distinctions.

## 4. Architecture already documented

Prefer and reconcile existing artifacts; do not create competing contract families.

| Concern | Existing source of truth / proposal | Current caution |
|---|---|---|
| Institutional knowledge record | `schemas/knowledge-envelope.v1.schema.json` in LKI | Existing schema; type-specific payload schemas and end-to-end adoption must be demonstrated |
| Cross-repository artifact interchange | `docs/LKI_ARTIFACT_INTERCHANGE_CONTRACT_V0_1.md` | Proposed contract; not a production API or storage guarantee |
| Integration boundaries | `docs/INTEGRATION_CONTRACT_RECONCILIATION.md` | Proposed advisory architecture |
| Ownership and dependencies | `docs/CANONICAL_OWNERSHIP_AND_DEPENDENCY_MAPPING.md` and kernel governance registers | Proposed assignments remain proposed until adopted |
| Research mandate/dossier/claim/delta contracts | Kernel `schemas/` and `governance/CANONICAL_CONTRACT_DEPENDENCIES.md` | Kernel contract ownership and producer/consumer conformance are not equivalent to LKI envelope ownership |
| Conformance levels | Kernel `governance/CROSS_REPOSITORY_CONFORMANCE.md` and `conformance/README.md` | C0-C4 are evidence levels; none is release authorization |
| Communication and interoperability | LKI `docs/architecture/FOURCE_LINK_ARCHITECTURE_V0_1.md` | Proposed FOURCE-Link architecture; optional, not a protocol specification or deployed service |
| Lumen interface and continuity | `docs/STEWARD_INTERFACE_AND_CONTINUITY.md` | Adopted target interface model; implementation is staged |
| Lumen operational procedures | `docs/OPERATING_PROCEDURES_REGISTER.md` | Procedure status reflects evidence; OPS-010 remains planned |
| Hoshi provenance and review | Hoshi `docs/MEMORY_PROVENANCE_AND_REVIEW.md` | Database lifecycle invariants do not authenticate the caller or establish reviewer authority |
| Hoshi capsule authenticity | Hoshi `docs/capsule-authenticity.md` | Trusted-key provisioning and key governance remain external responsibilities |

The LKI knowledge envelope and kernel research dossier are different contract layers. Do not replace one with the other or create a new universal `CUC-ingest-v1` schema without a demonstrated gap and explicit ownership review.

## 5. Canonical information lifecycle

The institution's end-to-end workflow is:

**Capture → Preserve → Organize → Investigate → Verify → Review → Record decision → Share → Reassess.**

1. **Capture:** accept user-supplied or discovered material through a bounded intake path. Record source locator and capture context.
2. **Preserve:** retain original bytes when available. Record byte length, media type, digest algorithm, digest scope, and storage locator separately.
3. **Organize:** create an institutional record envelope and link the source. Parsing, extraction, classification and summaries are derived artifacts, never silent replacements for the source.
4. **Investigate:** create a scoped work item or mandate; link methods, code revisions, configurations, observations, evidence and hypotheses.
5. **Verify:** invoke deterministic checks only within their documented scope. Record verifier identity/version, subject revision, inputs, outputs, and limitations.
6. **Review:** present evidence, disagreements, uncertainty, and limitations to an appropriately authorized and non-conflicted reviewer.
7. **Record decision:** store the decision, authority basis, scope, rationale, time, and affected record revisions separately from machine verification.
8. **Share:** publish or exchange portable records with access, privacy, safety and security constraints respected.
9. **Reassess:** changes, source corrections, claim revocation, verifier defects, or dependency invalidation create new events and trigger impact review; historical records are preserved.

### 5.1 Distinct record classes

Keep separate identities and semantics for:

- Original source artifacts.
- Extracted or normalized representations.
- Observations and measurements.
- Methods, configurations and experiment runs.
- Hypotheses and claims.
- Evidence references.
- Generated synthesis and model proposals.
- Verification results.
- Independent reviews.
- Stewardship decisions.
- Published or shared records.

A cryptographic digest establishes integrity for a specified byte sequence, not authenticity, factual truth, sufficiency, or authority. A signature establishes a relationship to a key under a trust configuration, not truth or institutional authority.

## 6. Contract and semantic reconciliation

### 6.1 Contract layering

Use the existing contract layers:

- **LKI knowledge envelope:** stable institutional record identity, record type, lifecycle, provenance and relationships.
- **Artifact interchange contract:** immutable artifact/version identity, payload metadata, digest scope, storage locators and transformation lineage.
- **Kernel contracts:** research mandate, research dossier, claim ledger and kernel audit delta.
- **Component-specific records:** Hoshi ingestion and memory records, Lumen outbox/work items, SSI claim/dependency records, and research-specific experiment outputs.

Each contract must identify its owner, version, producer, consumer, validation scope, compatibility policy, failure behavior and migration procedure. Ownership is responsibility for a specification, not authority over all consumers.

### 6.2 No premature mathematical normalization

Do not declare Euclidean-distance coherence metrics equivalent to multiplicative CUC values. Preserve the original metric name, definition, units/range, implementation version, inputs and provenance. A normalized display value may be added only as a separately named derived metric with a documented transformation and validation.

Do not assume every confidence value belongs in [0,1]. Validate according to the source contract. If a conversion is needed, preserve the raw value and record the conversion rule, version, and information loss.

### 6.3 Darkness and threshold semantics

Do not resolve inconsistent darkness thresholds by silently selecting one comparison operator or threshold. Inventory the exact definitions, boundary inclusivity, units, time window, and consumers. Preserve source-specific values until an authorized specification defines a compatible mapping and boundary tests.

### 6.4 Witness terminology

Namespace meanings explicitly, for example cryptographic signer, execution verifier, source witness, and human reviewer. Do not merge these roles or infer authority from a shared word.

### 6.5 Delta and event records

Lumen cycle deltas, kernel audit deltas, and institutional lifecycle events are distinct records. Define mappings only where a concrete consumer needs them. Preserve each source representation and its preimage/serialization rules.

## 7. Dependency and authority rules

- Lumen is replaceable; institutional records and workflows must remain exportable without Lumen.
- Hoshi is replaceable; ingestion and retrieval outputs must be portable and must not acquire authority by persistence.
- Kernel verification is replaceable within the relevant contract boundary; verification results remain scoped to the verifier, revision and checks performed.
- SSI is optional. Identity exchange or peer-to-peer credentials must not be a hard boot requirement.
- CUCFS remains experimental and optional until independently demonstrated export, restore, integrity, availability and migration behavior meet acceptance criteria.
- External model providers are adapters. Provider replacement must not alter record identity, provenance, authority, or epistemic status.
- Research repositories remain independent unless a specific workflow establishes a justified interface.
- Failure or absence of an optional component must produce a visible degraded/HOLD state, not silent acceptance or data loss.
- No model or component may authorize itself, certify its own claims, or silently promote epistemic status.

## 8. Dependency-ordered implementation plan

### Phase 0 — Contract inventory and ownership crosswalk

**Repositories:** LKI, Lumen, fource-md-kernel, Hoshi; SSI-related repository only after its exact repository and implementation are confirmed.

**Work:**
- Pin the relevant default-branch revisions and schema digests.
- Build one crosswalk from existing contract identifiers to owners, producers, consumers and copies.
- Mark each assignment proposed/adopted/implemented/verified using existing ownership vocabulary.
- Identify schema copies and whether they match canonical blobs; do not infer synchronization from equality at one revision.
- Record open semantic conflicts without choosing a winner.

**Acceptance:** Every in-scope contract has an identified source, version, owner state, producer/consumer status, and unresolved questions. No new contract family is created merely to rename existing work.

### Phase 1 — Portable record and artifact interchange

**Repositories:** LKI first; kernel and Lumen as consumers; Hoshi as candidate producer.

**Work:**
- Reconcile the existing LKI knowledge envelope and artifact interchange proposal.
- Specify exact raw-byte and extracted-representation digest scopes.
- Define immutable artifact revisions and mutable storage locators.
- Define source, derived artifact, transformation, verification and decision relationships.
- Add positive and negative fixtures for missing provenance, ambiguous digest scope, unknown schema version, duplicate IDs, invalid timestamps and malformed references.

**Acceptance:** Schema validation and fixture tests pass; the report explicitly states structural-only status. Existing records remain readable and no production writer is switched over by this phase.

### Phase 2 — Hoshi-to-Lumen intake

**Repositories:** Hoshi and Lumen.

**Work:**
- Map Hoshi's existing source and memory provenance records to the LKI envelope without discarding source-specific fields.
- Define an export bundle containing original source bytes or a stable retrievable reference, envelope, derived artifacts, provenance, digests and limitations.
- Define Lumen intake as quarantine → structural validation → digest verification → reference resolution → review presentation.
- Add idempotency/replay handling, payload size limits, explicit failure codes and safe retry behavior.
- Keep capsule signature trust configuration separate from claim review authority.

**Acceptance:** Pinned Hoshi export fixtures are accepted by a Lumen test consumer; malformed, tampered, duplicate, unsupported-version and missing-source cases are rejected or held. No ingestion operation promotes a claim or authorizes publication.

### Phase 3 — Kernel verification and claim dependencies

**Repositories:** fource-md-kernel, Lumen, and SSI-related implementation if confirmed.

**Work:**
- Extend existing conformance harness only for a demonstrated contract gap.
- Pin producer, consumer, schema and fixture revisions.
- Test mandate validity, scope and revocation; dossier bindings; claim/evidence distinction; reviewer separation; dependency invalidation; and delta serialization/preimage reconstruction.
- Keep structural, semantic, interoperability and independent-review evidence separate.
- Ensure a claim revision or revocation identifies dependent records requiring reassessment.

**Acceptance:** Actual producer output is accepted by an actual consumer at pinned revisions; invalid or unresolved states fail closed. Conformance level is reported per contract pair and does not authorize release.

### Phase 4 — Durable storage and continuity

**Repositories:** LKI, Hoshi, Lumen, CUCFS research.

**Work:**
- Inventory durable state held in Git, SQLite, IndexedDB, Turso, CUCFS or other stores.
- Identify canonical record location and all replicas/caches for each record class.
- Implement portable export independently of a specific database.
- Test clean-environment restore, second-device restore where feasible, digest checks, source resolution and partial-failure handling.
- Keep CUCFS as an optional adapter until it passes the same recovery tests as alternatives.

**Acceptance:** A steward can export and restore a representative investigation without the originating model, Lumen session, or one storage provider. Restore reports missing/changed artifacts explicitly.

### Phase 5 — Steward Console integration

**Repository:** Lumen, consuming LKI contracts and service adapters.

**Work:**
- Connect five areas already specified in the Lumen target interface: institution map, work in progress, knowledge/evidence, steward decisions, operations/continuity.
- Every status links to an underlying record, test, or is labeled as an unverified proposal.
- Expose Review, Approve, Hold, Reject, Revoke and Export with explicit scope and consequences.
- Keep ordinary user workflows turnkey; progressively disclose subsystem details.
- Do not display model-generated confidence as institutional approval.

**Acceptance:** A user can complete the first integrated workflow without manually understanding repository internals; all durable state remains exportable and all authority-bearing actions are separately gated.

### Phase 6 — Research-spoke integration

**Repositories:** Research spokes individually.

Integrate by portable records and explicit adapters. Prioritize a single bounded research workflow at a time. Do not merge repositories or make research systems mandatory runtime dependencies. Preserve experimental definitions, negative results and uncertainty.

**Acceptance:** Each integrated spoke has a pinned producer/consumer test, portable output, provenance and documented failure behavior. Non-integrated research remains independently usable.

### Phase 7 — Optional FOURCE-Link communication

**Repository:** LKI architecture first; a separate FOURCE-Link implementation only after its protocol and ownership boundaries are reviewed.

FOURCE-Link is an optional communication capability, not a prerequisite for the first functioning LKI or for Investigation Exchange 001. Follow its staged architecture in `docs/architecture/FOURCE_LINK_ARCHITECTURE_V0_1.md`:

1. Reconcile institutional record, revision, artifact, and storage-instance references with the adopted LKI identity contract.
2. Define the node/session identity model, authorization boundary, threat model, minimal interchange envelope, transfer manifest, and replay/idempotency rules.
3. Implement and validate FL-001 as an independent two-node exchange over one ordinary software transport, with explicit transmitted, received, verified, and receiver-accepted states.
4. Add failover and multipath only after FL-001, recovery, conflict handling, and receiver-controlled admission pass their acceptance tests.
5. Keep adaptive allocation and coherence-derived optimization experimental and compare them against conventional single-path and failover baselines.

No automatic archive merge, multi-store synchronization, or receiver-side admission is implied by transport success. FOURCE-Link must remain replaceable and must not grant authority, adjudicate claims, or change record lifecycle.

**Acceptance:** FL-001 passes at pinned revisions with independent node admission, integrity verification, interruption/resume, idempotency, conflict preservation, and auditable failure behavior. Multipath is a later optional capability and must demonstrate measurable benefit.

## 9. First integrated milestone: Investigation Exchange 001

The first milestone is a single end-to-end investigation, not a broad platform rewrite.

1. A steward creates a scoped investigation in Lumen.
2. An original source is imported; original bytes and source locator are preserved or the inability to preserve them is explicit.
3. Hoshi produces a derived extraction/summary without replacing the source.
4. LKI record and artifact envelopes bind the source and derived artifacts.
5. The kernel validates the applicable research dossier and claim-ledger structures at pinned versions.
6. The claim remains a proposal or hypothesis unless an authorized review process changes its status.
7. A human review/decision event is recorded separately from verification.
8. The investigation is stored and exported as a portable bundle.
9. The bundle is restored in a clean environment without relying on the originating Lumen session or model.
10. A claim is revised or revoked; dependent records are identified and marked for reassessment without erasing history.

**Milestone acceptance:** Complete positive-path evidence plus negative tests for malformed envelope, tampered payload, missing source, invalid mandate binding, hash-only promotion, untrusted reviewer, duplicate replay, unavailable optional service and failed restore. Report exact revisions, tests and limitations.

## 10. Rollback, preservation and change control

- All migrations are additive or reversible until the steward explicitly approves a cutover.
- Preserve original source bytes, prior record revisions, failed test reports and superseded schemas.
- A rollback plan identifies affected records, expected state, recovery point, verification procedure and operator.
- Do not retire a legacy path until replacement behavior has passed pinned interoperability and restore tests.
- Do not force-push or rewrite canonical history as part of routine integration.
- No repository is deleted, archived, merged, or made mandatory by this plan.

## 11. Finite unresolved register

1. Confirm current governance authority and the adoption status of each relevant Charter instrument from primary records.
2. Confirm exact SSI-related repository and current implementation; repository search did not establish a standalone repository named `ssi`.
3. Resolve the mutually exclusive artifact identity patterns in PR #32: Pattern A assigns a distinct `artifact_id` to each immutable artifact version; Pattern B uses an artifact lineage ID plus an identity-bearing `artifact_version`. PR #27 currently illustrates Pattern B. Neither is ratified; do not publish a schema or adapter that silently mixes them. If Pattern A is adopted, amend PR #27's example and contract language so `artifact_version` is not identity-bearing. Also define `record_revision_id` and exact digest scopes.
4. Pin the current producer/consumer copies of kernel schemas and verify actual Hoshi/Lumen exchange behavior.
5. Resolve darkness threshold semantics from source definitions and tests.
6. Compare Euclidean and multiplicative coherence metrics without assuming equivalence.
7. Inventory durable stores and complete a clean restore drill.
8. Establish whether any proposed council, role, or ownership assignment has actually been adopted.
9. Reconcile FOURCE-Link's node/session identity and transport receipt states with the adopted institutional identity, artifact, and lifecycle contracts before freezing its wire envelope.

Reopen only the item affected by new evidence. Do not use this register as a reason to restart the full ecosystem audit.

## 12. Completion condition

The architecture is ready for implementation when the contract crosswalk is pinned, authority states are explicit, the first exchange contract is testable, and Investigation Exchange 001 has measurable acceptance criteria.

**Unify interfaces, not implementations. Preserve evidence, not assumptions. Keep authority human and reviewable.**
