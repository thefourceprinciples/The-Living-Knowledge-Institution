# Canonical Ownership and Dependency Mapping

## 1. Document Status

- Institution: Living Knowledge Institution
- Audit pass: 07
- Status: PROPOSED
- Scope: Canonical ownership and dependency architecture
- Authority: Advisory architecture
- Implementation: Not authorized
- Charter status: Proposed, not ratified

This document proposes ownership boundaries across the
Living Knowledge Institution ecosystem.

Ownership assignments require explicit institutional
review before becoming canonical.

---

## 2. Purpose

The ecosystem contains overlapping capabilities across
multiple repositories.

Some overlap is intentional and useful.

Other overlap creates risks involving:

- Conflicting definitions.
- Divergent schemas.
- Duplicate implementations.
- Inconsistent validation.
- Fragmented provenance.
- Ambiguous authority.
- Unnecessary dependencies.
- Maintenance complexity.

The institution should consolidate responsibilities
without eliminating useful independent implementations.

---

## 3. Ownership Principles

1. Every canonical contract should have one owner.
2. Ownership of a contract does not imply authority
   over every implementation of that contract.
3. Implementations may be independently replaceable.
4. Consumers must not silently redefine canonical terms.
5. Experimental systems must remain distinguishable
   from institutional infrastructure.
6. Shared contracts must be independently inspectable.
7. Dependencies must be explicit and reviewable.
8. Circular dependencies should be avoided.
9. Institutional authority must not be inferred from
   repository ownership or technical capability.
10. Consolidation must preserve historical provenance.

---

## 4. Ownership Categories

### 4.1 Institutional Owner

Defines institutional policy, governance boundaries,
and the meaning of institutional authority.

### 4.2 Contract Owner

Maintains the canonical definition of a shared schema,
interface, or data contract.

### 4.3 Implementation Owner

Maintains a particular implementation of a contract.

### 4.4 Consumer

Uses a contract or implementation without redefining
its canonical meaning.

### 4.5 Experimental Owner

Develops and evaluates capabilities that have not
been accepted as institutional infrastructure.

A repository may occupy multiple categories.

Each responsibility must nevertheless have a clearly
identified canonical owner.

---

## 5. Proposed Ownership Matrix

### 5.1 The Living Knowledge Institution

Repository:
The-Living-Knowledge-Institution

Proposed role:
Institutional governance and shared institutional
contracts.

Proposed canonical responsibilities:

- Institutional governance documents.
- Charter stewardship.
- Institutional record identity.
- Knowledge-record envelope.
- Institutional review decisions.
- Steward authority definitions.
- Institutional lifecycle events.
- Cross-component interoperability contracts.
- Ecosystem registry.
- Institutional conformance requirements.

The LKI should define institutional meaning.

It should not duplicate every implementation of
verification, storage, discovery, or presentation.

---

### 5.2 Lumen

Repository:
Lumen

Proposed role:
Human-facing institutional interface and
stewardship orchestration.

Proposed canonical responsibilities:

- Steward Console.
- Human-facing workflows.
- Institutional navigation.
- Review presentation.
- Decision submission interfaces.
- Operational visibility.
- Accessible knowledge exploration.
- Provider integration interfaces.

Lumen consumes institutional contracts.

Lumen must not independently redefine institutional
authority or epistemic promotion rules.

---

### 5.3 Hoshi Engine

Repository:
hoshi-engine

Proposed role:
Knowledge discovery and processing.

Proposed canonical responsibilities:

- Discovery workflows.
- Candidate extraction.
- Source ingestion.
- Deduplication mechanisms.
- Derived-content generation.
- Processing provenance.
- Discovery scheduling.

Hoshi produces candidate knowledge records.

Hoshi does not independently authorize institutional
acceptance or epistemic promotion.

---

### 5.4 Fource MD Kernel

Repository:
fource-md-kernel

Proposed role:
Deterministic verification infrastructure.

Proposed canonical responsibilities:

- Deterministic verification implementations.
- Research mandate validation.
- Research dossier validation.
- Supported physical constraint evaluation.
- Verification result generation.
- Reproducible technical checks.
- Kernel-specific conformance tests.

The Kernel may implement shared institutional
contracts.

Institutional contract definitions should not be
duplicated as independently authoritative schemas.

Existing kernel schemas require individual review
before any ownership migration.

---

### 5.5 Darkness Functional

Repository:
darkness-functional

Proposed role:
Scientific methodology and epistemic assessment
specification.

Proposed canonical responsibilities:

- Scientific evaluation methodology.
- Darkness and uncertainty assessment.
- Methodological constraints.
- Evidence evaluation procedures.
- Research assessment criteria.
- Methodological conformance requirements.

DSSP provides methodological definitions.

Its implementation status and institutional
acceptance must be evaluated separately.

DSSP must not independently confer institutional
authority.

---

### 5.6 Stewarded Stochastic Intelligence

Repository:
stewarded-stochastic-intelligence

Proposed role:
Executable claim-state and dependency infrastructure.

Proposed canonical responsibilities:

- Claim dependency representation.
- Claim-state transition implementation.
- Dependency traversal.
- Taint propagation.
- Reassessment mechanisms.
- Revocation propagation.
- Domain adapters.
- SSI-specific conformance tests.

SSI implements claim-state mechanisms.

Institutional policy determines which transitions
are authorized.

---

### 5.7 Fource CUC Core

Repository:
fource-cuc-core

Proposed role:
Experimental mathematical research.

Proposed canonical responsibilities:

- CUC mathematical models.
- Experimental formalism.
- Mathematical research artifacts.
- Reproducible research evaluations.
- Research-specific computational methods.

CUC Core is not a mandatory dependency for
institutional operation.

Research findings require appropriate review before
adoption into institutional policy or infrastructure.

---

### 5.8 CUCFS

Location:
Within The-Living-Knowledge-Institution.

Proposed role:
Experimental knowledge storage and retrieval.

Proposed canonical responsibilities:

- CUCFS storage implementation.
- Storage lifecycle mechanisms.
- Retrieval mechanisms.
- Storage integrity verification.
- Provider-specific storage adapters.

CUCFS is not the canonical owner of institutional
record identity.

CUCFS must remain replaceable.

Storage operations must not independently change
institutional authorization or epistemic status.

---

## 6. Proposed Contract Ownership

The following assignments concern canonical
definitions rather than implementation ownership.

| Contract family | Proposed owner |
|---|---|
| Institutional record identity | LKI |
| Knowledge record envelope | LKI |
| Record revision identity | LKI |
| Shared provenance | LKI |
| Shared evidence references | LKI |
| Institutional review decisions | LKI |
| Steward authority | LKI |
| Institutional lifecycle events | LKI |
| Artifact interchange | LKI |
| Shared verification results | LKI |
| Kernel verification implementation | Kernel |
| Research mandate implementation | Kernel |
| Scientific assessment methodology | DSSP |
| Claim dependency implementation | SSI |
| Discovery processing | Hoshi |
| Storage implementation | CUCFS |
| Mathematical research models | CUC Core |
| Steward Console interface | Lumen |

These assignments are proposed.

Existing schema ownership and compatibility must
be verified before consolidation.

---

## 7. Shared Contract Boundary

The LKI should maintain the minimum shared
institutional contracts necessary for interoperability.

Domain-specific contracts should remain with their
appropriate domain owners unless they become
institution-wide requirements.

Examples:

Shared institutional contract:
- Knowledge record identity.

Domain-specific contract:
- Physical constraint representation.

Shared institutional contract:
- Verification result envelope.

Domain-specific contract:
- Kernel-specific verification calculations.

Shared institutional contract:
- Stewardship decision.

Domain-specific contract:
- SSI dependency traversal implementation.

Shared contracts must not absorb every internal
implementation detail.

---

## 8. Dependency Direction

### 8.1 Institutional Foundation

The LKI shared contracts form the proposed
institutional interoperability foundation.

These contracts should remain usable without
requiring the complete ecosystem.

### 8.2 Component Dependencies

Proposed conceptual dependency direction:

LKI Shared Contracts
  |
  +-- Kernel
  |
  +-- Hoshi
  |
  +-- SSI
  |
  +-- Lumen
  |
  +-- Storage Adapters

DSSP supplies methodological requirements.

CUC Core supplies optional research capabilities.

CUCFS supplies an optional storage implementation.

This diagram represents logical dependencies,
not necessarily package installation dependencies.

---

## 9. Prohibited Dependency Patterns

### 9.1 Circular Authority

A component must not authorize itself by passing
a decision through another component.

### 9.2 Circular Implementation Dependencies

Shared institutional contracts must not require
a specific consumer implementation.

### 9.3 Provider Lock-In

Institutional records must not depend on one
storage or model provider for their meaning.

### 9.4 Experimental Dependency Leakage

Experimental components must not become mandatory
dependencies through undocumented assumptions.

### 9.5 Interface-Owned Governance

Lumen must not become the sole implementation
of institutional governance rules.

Governance must remain independently reviewable.

### 9.6 Storage-Owned Authority

A storage provider must not determine whether
a claim is institutionally authorized.

---

## 10. Contract Consumption Rules

Consumers should:

- Reference canonical contract versions.
- Preserve unknown extension data where supported.
- Reject unsupported required contract versions.
- Preserve provenance.
- Preserve immutable revision identity.
- Report validation failures explicitly.
- Avoid silently rewriting canonical fields.
- Document local extensions.
- Maintain compatibility tests.

Consumers must not silently fork the meaning
of shared institutional fields.

---

## 11. Existing Overlap Reconciliation

### 11.1 Knowledge Identity

Potential overlap:

- LKI knowledge envelopes.
- Artifact interchange proposals.
- CUCFS storage identifiers.
- SSI claim identifiers.

Proposed resolution:

LKI owns institutional record identity.

Other components maintain local identifiers
through explicit mappings.

Local identifiers must not replace institutional
record identity.

---

### 11.2 Lifecycle Management

Potential overlap:

- LKI lifecycle fields.
- CUCFS storage lifecycle.
- SSI claim-state transitions.
- Stewardship review decisions.

Proposed resolution:

Separate lifecycle dimensions.

LKI owns institutional lifecycle semantics.

CUCFS owns storage lifecycle implementation.

SSI owns claim-state transition implementation.

Institutional authority governs authorized decisions.

---

### 11.3 Verification and Assessment

Potential overlap:

- Kernel verification.
- DSSP methodology.
- SSI claim-state evaluation.
- Hoshi evidence processing.

Proposed resolution:

Kernel verifies supported technical constraints.

DSSP defines assessment methodology.

SSI implements dependency and claim-state
mechanisms.

Hoshi produces candidate evidence and synthesis.

Institutional stewardship governs authorization.

---

### 11.4 Provenance

Potential overlap:

- Hoshi ingestion metadata.
- Kernel verification provenance.
- SSI dependency history.
- CUCFS storage metadata.
- LKI knowledge envelopes.

Proposed resolution:

LKI defines shared provenance requirements.

Each component produces provenance for its
own operations.

No component should erase upstream provenance.

---

### 11.5 Human Review

Potential overlap:

- Lumen review interfaces.
- LKI stewardship decisions.
- SSI review-state transitions.

Proposed resolution:

LKI defines institutional review semantics.

Lumen presents review workflows.

SSI implements compatible state transitions.

Authorized human stewards remain responsible
for decisions requiring human authority.

---

## 12. Existing Pull Request Reconciliation

### PR 27 — Artifact Interchange

Proposed disposition:
AMEND

Align artifact references with canonical
institutional identity and revision semantics.

Avoid introducing a competing identity system.

### PR 31 — CUCFS Lifecycle

Proposed disposition:
RETAIN AS EXPERIMENTAL DESIGN

Preserve useful storage lifecycle concepts.

Separate storage state from institutional
and epistemic authority.

### PR 32 — Identity and Lifecycle

Proposed disposition:
REVISE

Use as a basis for shared identity and lifecycle
contracts.

Reduce unnecessary mandatory identity fields.

Clarify ownership and independent state dimensions.

### PR 33 — Architecture Audit

Proposed disposition:
REVIEW FOR ADOPTION

Preserve the audit findings as architectural
evidence.

Do not treat recommendations as ratified policy.

These dispositions are recommendations only.

No pull request is authorized for merging,
closing, or modification by this document.

---

## 13. Proposed Dependency Registry

The ecosystem should eventually maintain
a machine-readable dependency registry.

Proposed information:

- Component identifier.
- Repository reference.
- Canonical responsibilities.
- Consumed contracts.
- Produced contracts.
- Required dependencies.
- Optional dependencies.
- Experimental dependencies.
- Supported contract versions.
- Implementation status.
- Conformance status.
- Ownership review status.

The registry should distinguish between:

- Observed implementation.
- Proposed architecture.
- Accepted architecture.
- Verified conformance.

These categories must not be conflated.

---

## 14. Proposed Repository Dispositions

Each repository should eventually receive
an explicit institutional disposition.

Proposed categories:

### KEEP_CANONICAL

Retain as the canonical owner of an accepted
institutional responsibility.

### KEEP_IMPLEMENTATION

Retain as an implementation of shared contracts.

### KEEP_EXPERIMENTAL

Retain as independent research or experimental
infrastructure.

### MERGE_INTO_TARGET

Consolidate overlapping responsibilities into
an explicitly identified repository.

### ARCHIVE

Preserve historical material without active
institutional dependency.

### UNRESOLVED

Insufficient evidence or review to assign
a disposition.

No repository should be archived or consolidated
solely because its functionality overlaps another.

Unique research, provenance, and historical
dependencies must first be evaluated.

---

## 15. Canonical Ownership Acceptance Criteria

An ownership assignment should be accepted only
when:

1. Existing implementations have been inspected.
2. Existing contracts have been inventoried.
3. Overlapping responsibilities are identified.
4. The proposed owner has a clear purpose.
5. Consumers are identified.
6. Migration consequences are documented.
7. Historical provenance is preserved.
8. Compatibility requirements are defined.
9. An authorized steward reviews the assignment.
10. The decision is recorded.

Proposed ownership is not equivalent to
demonstrated ownership.

---

## 16. Open Questions

1. Should shared schemas remain directly within
   LKI or become a separately distributed package?

2. Which existing schemas are already consumed
   by other repositories?

3. Which kernel schemas should remain domain-specific?

4. Which DSSP definitions require executable
   institutional contracts?

5. How should shared contract versions be distributed?

6. How should independent implementations demonstrate
   conformance?

7. Which repositories contain unique capabilities
   that prevent consolidation?

8. Which dependencies currently exist only
   through documentation or convention?

9. What migration path preserves existing records?

10. Which experimental capabilities are ready
    for institutional review?

These questions remain unresolved.

---

## 17. Next Audit Stage

Pass 08 should establish an evidence-backed
repository responsibility inventory.

For each repository, inspect:

- Existing files.
- Existing schemas.
- Existing implementations.
- Existing tests.
- Existing dependencies.
- Existing documentation.
- Duplicate responsibilities.
- Unique capabilities.
- Proposed canonical ownership.
- Unresolved conflicts.

The inventory should distinguish verified
repository contents from architectural proposals.

No destructive consolidation should occur
before this inventory is reviewed.

---

## 18. Final Principle

The institution should have one coherent
understanding of its responsibilities.

It does not need one implementation of every
capability.

Canonical meaning should be centralized
where necessary.

Implementation should remain distributed
where useful.

Authority must remain explicit, reviewable,
and revocable.

---

## 19. Disposition

This document is proposed architectural guidance.

It does not authorize:

- Repository deletion.
- Repository archival.
- Schema migration.
- Pull request merging.
- Implementation changes.
- Charter ratification.
- Institutional promotion.

Further evidence and steward review are required.
