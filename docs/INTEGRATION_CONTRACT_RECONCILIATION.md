# Integration Contract Reconciliation

## 1. Document Status

- Institution: Living Knowledge Institution
- Audit pass: 06
- Status: PROPOSED
- Scope: Ecosystem interoperability
- Authority: Advisory architecture
- Implementation: Not authorized
- Charter status: Proposed, not ratified

This document establishes proposed integration boundaries
between the institution's existing components.

It does not authorize implementation, migration, promotion,
deployment, or modification of existing repositories.

---

## 2. Purpose

The Living Knowledge Institution must operate as a unified
knowledge institution without requiring every component
to share the same implementation, runtime, or storage system.

Integration shall occur through explicit, versioned,
reviewable contracts.

Unity shall not require architectural uniformity.

---

## 3. Foundational Integration Principles

1. Knowledge must remain portable.
2. Provenance must survive component boundaries.
3. Evidence must remain distinguishable from synthesis.
4. Processing must not confer institutional authority.
5. Storage must not determine epistemic status.
6. Verification must not imply truth.
7. No component may authorize its own claims.
8. Components must remain independently replaceable.
9. Optional infrastructure must remain optional.
10. Complexity must not burden ordinary users.

---

## 4. Component Responsibilities

### 4.1 LKI

Institutional governance and stewardship.

Responsibilities:
- Institutional record identity.
- Stewardship decisions.
- Review authority.
- Governance policies.
- Institutional continuity.

### 4.2 Lumen

Human-facing Steward Console.

Responsibilities:
- Present institutional knowledge.
- Surface evidence and uncertainty.
- Facilitate authorized review.
- Explain system decisions.
- Present operational status.

Lumen must not independently certify claims.

### 4.3 Hoshi

Discovery and knowledge-processing system.

Responsibilities:
- Discover information.
- Extract candidate records.
- Identify duplicates.
- Produce derived material.
- Preserve source provenance.

Hoshi outputs remain untrusted proposals until reviewed.

### 4.4 Fource MD Kernel

Deterministic verification infrastructure.

Responsibilities:
- Validate structured contracts.
- Evaluate supported constraints.
- Produce reproducible verification results.
- Preserve verification provenance.

A successful verification result shall not automatically
promote a claim's epistemic status.

### 4.5 DSSP

Scientific governance methodology.

Responsibilities:
- Define methodological requirements.
- Describe epistemic assessment procedures.
- Establish applicable evaluation criteria.

Implementation conformance must be demonstrated separately.

### 4.6 SSI

Claim-state and dependency infrastructure.

Responsibilities:
- Represent claim relationships.
- Track dependencies.
- Support state transitions.
- Support invalidation and reassessment.

SSI transitions must respect institutional authority.

### 4.7 CUC Core

Experimental mathematical research.

Responsibilities:
- Develop mathematical models.
- Evaluate research hypotheses.
- Produce reproducible research artifacts.

CUC Core is not a mandatory institutional dependency.

### 4.8 CUCFS

Experimental storage and retrieval infrastructure.

Responsibilities:
- Store and retrieve records.
- Preserve integrity.
- Support portable references.
- Provide lifecycle mechanisms.

CUCFS must remain replaceable by another compliant
storage implementation.

---

## 5. Proposed Shared Contract Families

The ecosystem should converge on the following contract
families rather than one universal schema.

### 5.1 Knowledge Record

Represents an institutional knowledge object.

Proposed minimum identity:

- record_id
- schema_version
- record_type

A record_id identifies the continuing institutional
record, not a particular serialized representation.

### 5.2 Record Revision

Represents an immutable version of a knowledge record.

Proposed fields:

- record_id
- record_revision_id
- content_digest
- created_at
- provenance

A revision must not be silently overwritten.

### 5.3 Artifact Reference

Represents an associated immutable artifact.

Proposed fields:

- artifact_id
- media_type
- content_digest
- storage_reference

Artifact identity is optional when no external artifact
exists.

Storage locations shall not serve as institutional identity.

### 5.4 Evidence Reference

Represents a source or evidence object.

Proposed fields:

- evidence_id
- evidence_kind
- source_reference
- content_digest
- provenance

Primary evidence and derived synthesis must remain distinct.

### 5.5 Verification Result

Represents a bounded technical evaluation.

Proposed fields:

- verification_id
- subject_revision_id
- verifier_id
- verifier_version
- result
- evaluated_at
- supporting_evidence

Verification results must identify what was evaluated.

### 5.6 Stewardship Decision

Represents an institutional review action.

Proposed fields:

- decision_id
- subject_revision_id
- reviewer_reference
- decision
- rationale
- decided_at
- authority_reference

Decisions must be attributable to an authorized steward.

### 5.7 Lifecycle Event

Represents an append-only institutional event.

Proposed fields:

- event_id
- record_id
- event_type
- occurred_at
- actor_reference
- subject_revision_id

Lifecycle events must preserve historical accountability.

---

## 6. Identity and Integrity

Identity and integrity are distinct.

A record identifier establishes continuity.

A revision identifier establishes a specific version.

A digest establishes content integrity under a defined
hashing procedure.

A storage reference establishes a retrieval location.

These concepts must not be treated as interchangeable.

SHA-256 is the proposed baseline digest algorithm.

Canonical serialization and digest coverage must be
specified before implementation.

---

## 7. Independent State Dimensions

The institution shall avoid a single overloaded status
field.

The following dimensions should remain independent:

1. Epistemic assessment.
2. Technical verification.
3. Institutional review.
4. Institutional authorization.
5. Custody and storage lifecycle.

A record may be technically valid while remaining
epistemically unverified.

A record may be provisionally supported while awaiting
institutional review.

A record may be historically preserved after authorization
has been revoked.

No state dimension shall silently determine another.

---

## 8. Proposed Integration Flow

Discovery
  -> Candidate Record
  -> Provenance Preservation
  -> Contract Validation
  -> Evidence Assessment
  -> Institutional Review
  -> Authorized Institutional State
  -> Publication or Controlled Access

The flow is conceptual.

It does not imply that every record must pass through
every component.

Independent implementations may satisfy the same
contractual obligations.

---

## 9. Epistemic Authority Boundary

Q0 through Q2 remain within the hypothesis and exploration
domain.

Q3 through Q4 may represent provisional support under
applicable assessment rules.

Q5 promotion requires distinct authorized human review.

No automated component may independently authorize
Q5 promotion.

Review must bind to the exact revision being reviewed.

A changed revision must not silently inherit approval.

---

## 10. Provenance Requirements

Every derived institutional record should preserve:

- Originating sources.
- Transformation history.
- Producing component.
- Relevant model or tool identity.
- Applicable verification results.
- Review history.
- Content integrity references.

WITNESS_PRIMARY and SYNTHESIS_DERIVED must remain
distinguishable.

Provenance may establish origin without establishing truth.

---

## 11. Revocation and Reassessment

Revocation must preserve historical records.

Revocation shall not silently delete evidence or rewrite
prior decisions.

When a supporting claim is revoked or materially changed:

1. Identify dependent records.
2. Mark affected assessments for reconsideration.
3. Preserve previous assessment history.
4. Surface consequences to authorized stewards.
5. Require appropriate review before renewed promotion.

Dependency reassessment must not automatically establish
the truth or falsity of downstream claims.

---

## 12. Provider Independence

Institutional contracts must not require:

- A specific language model provider.
- A specific database vendor.
- A specific cloud platform.
- A specific storage engine.
- Continuous internet connectivity.

Provider-specific details belong in adapters.

Institutional identity and governance must remain
independent of those adapters.

---

## 13. Existing Proposal Reconciliation

### PR 27 — Artifact Interchange

Revise artifact identity and immutable version semantics.

Ensure artifact references align with record revisions.

### PR 31 — CUCFS Lifecycle

Retain storage lifecycle concepts.

Remove any implication that storage state confers
institutional or epistemic authority.

### PR 32 — Identity and Lifecycle

Retain stable record identity and immutable revisions.

Reduce mandatory identity fields.

Separate institutional decisions from storage events.

### PR 33 — Architecture Audit

Use the audit findings as the basis for contract
reconciliation.

Do not treat audit recommendations as ratified governance.

---

## 14. Required Conformance Tests

Future implementations should demonstrate:

- Stable record identity across revisions.
- Immutable revision preservation.
- Digest verification.
- Rejection of malformed contracts.
- Rejection of non-finite numeric values.
- Preservation of primary evidence distinctions.
- Rejection of unauthorized promotion.
- Rejection of self-certification.
- Exact revision binding for review decisions.
- Revocation propagation.
- Provider-independent retrieval.
- Round-trip record portability.

Shared test fixtures should precede broad integration.

---

## 15. Open Questions

1. Which repository owns canonical shared schemas?
2. What is the canonical serialization procedure?
3. Which fields are included in each digest?
4. How are steward authorities represented?
5. How are schema migrations recorded?
6. How are conflicting institutional records reconciled?
7. What minimum contract is required for offline use?
8. How are access restrictions represented portably?

These questions remain unresolved.

No implementation should silently assume their answers.

---

## 16. Proposed Integration Sequence

1. Complete architecture reconciliation.
2. Review and accept component boundaries.
3. Establish canonical identity contracts.
4. Establish revision and provenance contracts.
5. Establish assessment and decision contracts.
6. Create shared conformance fixtures.
7. Validate existing component compatibility.
8. Implement adapters incrementally.
9. Integrate the Steward Console.
10. Simplify the user-facing experience.

Each stage requires explicit review.

---

## 17. Acceptance Criteria

Integration is successful when:

- Knowledge remains portable.
- Provenance remains intact.
- Authority remains explicit.
- Components remain replaceable.
- Governance remains independently reviewable.
- Experimental systems remain optional.
- Users can participate without understanding
  internal infrastructure.

Integration shall strengthen the institution without
concentrating unreviewable authority.

---

## 18. Final Principle

Information may travel across the ecosystem.

Authority must not travel implicitly with it.

The institution shall achieve unity through accountable
relationships, not through the elimination of boundaries.

---

## 19. Disposition

This document is a proposed architectural reconciliation.

It does not authorize implementation or ratification.

Further review is required before contracts become
canonical institutional infrastructure.
