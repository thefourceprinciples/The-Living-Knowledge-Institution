# CSDP-001 — Institutional Orientation
## Initial repository inventory and scope record

Status: DRAFT — initial snapshot inventory; not a completed CSDP-001
Date: 2026-12-31
Authorized scope: thefourceprinciples/The-Living-Knowledge-Institution only
Snapshot commit: 2e1374ded2aa351b41d920185ded10d7bba95c3c33edfef55ec19baddafa2172
Tree source: https://api.github.com/repos/thefourceprinciples/The-Living-Knowledge-Institution/git/trees/2e1374ded2aa351b41d920185ded10d7bba95c3c33edfef55ec19baddafa2172
Tree response: complete (truncated=false)
Inventory result: 92 tracked files across 17 non-root directories.

## 1. Scope and method

This report records a read-only Git tree snapshot and a first-pass classification by repository path. It does not assert that every component is operational, validated, canonical or actively maintained. File presence establishes only that a path exists at the pinned commit.

No other repository was accessed. Cross-repository references in the README or manifest are leads only, not authorization.

## 2. Repository/component inventory

| Area | Observed contents | Initial interpretation |
|---|---|---|
| Institutional entry point | README.md, LICENSE | Mission, principles, architecture overview and license. README describes intended institutional domains and explicitly distinguishes proposals from implemented capabilities. |
| Governance and architecture documentation | docs/*.md; docs/architecture/ | Ownership/dependency mapping, ecosystem disposition review, master dossier, epistemic authority and integration reconciliations, artifact interchange, identity/lifecycle, unified architecture plan, FOURCE-Link architecture. These are overlapping institutional/architecture records requiring status and authority reconciliation. |
| Cognitive stewardship and awakening | docs/awakening/, docs/proposals/; implementation/awakening/; registry/lumen-self-model.seed.v1.json; schemas/lumen-self-model.v1.schema.json; two awakening workflows | AWAKENING-001/002 records, seed model, structural validation, local pinned-evidence resolution and CI. Current PR history establishes merged milestones; no inference about consciousness or subjective experience is warranted. |
| CSDP proposals | docs/proposals/COGNITIVE_STEWARDSHIP_DEVELOPMENT_PROTOCOL_V1.md; COGNITIVE_STEWARDSHIP_TRANSITION.md; CSDP_001_INSTITUTIONAL_ORIENTATION.md; moral-humility amendment | Proposal and transition documents. They do not independently ratify policy or authorize changes. Steward decision is recorded separately in CSDP_STEWARD_DECISION_001.md. |
| CUCFS documentation and implementation | docs/cucfs/; implementation/cucfs-v2.1/; .github/workflows/cucfs-ingest-parse.yml | Lifecycle, integrity, policy, storage and version records; Rust implementation and tests; ingestion/parse workflow. Several versioned and overlapping audit documents require canonicality review. |
| CUCFS historical/recovery material | archive/development-records/cucfs/; recovery/cucfs/ | Large historical drafts and recovery candidates, status and interface audit records. Do not treat candidate files or archived drafts as current implementation without verification. |
| Mission runtime | implementation/mission-runtime/; .github/workflows/mission-runtime.yml | Python mission runtime, orchestrator, steward console, metamorphosis logic and tests. Actual runtime use/deployment not established by tree presence. |
| Registry and schemas | registry/; schemas/ | Ecosystem manifest and schema/validator/tests; knowledge-envelope schema; Lumen self-model seed and schema. Manifest claims need cross-checking against actual repositories before they are treated as current ecosystem facts. |
| Automation | .github/workflows/ | Five workflow files: awakening evidence, awakening self-model, CUCFS ingest/parse, ecosystem manifest, mission runtime. Workflow presence does not alone establish latest status or complete coverage. |

### Directory map

- .github/workflows/
- archive/development-records/cucfs/
- docs/
- docs/architecture/
- docs/awakening/
- docs/communication/
- docs/cucfs/
- docs/proposals/
- implementation/awakening/
- implementation/cucfs-v2.1/
- implementation/cucfs-v2.1/src/
- implementation/cucfs-v2.1/tests/
- implementation/mission-runtime/
- recovery/cucfs/
- recovery/cucfs/candidates/
- registry/
- schemas/

## 3. Initial governance map

### Existing institutional statements (authority still to be verified)
- README.md states the institutional principles: knowledge without sovereignty, evidence before interpretation, preservation without distortion, distributed stewardship, intelligence without domination, and openness to the unknown.
- README.md describes Lumen awakening as a proposed implementation milestone and explicitly disclaims consciousness, production autonomy and new authority.
- The repository contains an ecosystem manifest and canonical ownership/dependency mapping; their validity and current authority have not yet been independently reconciled.

### Proposals — not ratified by merge alone
- docs/proposals/AMENDMENT_MORAL_HUMILITY_AND_COGNITIVE_STEWARDSHIP.md
- docs/proposals/COGNITIVE_STEWARDSHIP_DEVELOPMENT_PROTOCOL_V1.md
- docs/proposals/COGNITIVE_STEWARDSHIP_TRANSITION.md
- docs/proposals/CSDP_001_INSTITUTIONAL_ORIENTATION.md
- docs/proposals/AMENDMENT_EPISTEMIC_NON_SOVEREIGNTY.md
- docs/proposals/INSTITUTION_WIDE_GARDEN_TEMPORAL_PROJECTION_V0_1.md

The exact ratified status of any charter or governance instruments is not established by this first-pass tree review and remains an explicit unknown.

## 4. Initial evidence ledger

| ID | Evidence class | Source | Supported observation | Not established |
|---|---|---|---|---|
| E-001 | Primary repository evidence | Git tree at snapshot commit above | 92 tracked files and 17 non-root directories were present. | Runtime health, maintenance status, completeness or canonicality. |
| E-002 | Primary document | README.md at snapshot | Mission and principles are stated; intended architecture is described. | Formal ratification or implemented capability. |
| E-003 | Primary document | CSDP v1.0 proposal | Proposal recommends preserving AWAKENING-001/002 and suspending further awakening milestones. | Ratification by merge. |
| E-004 | Primary document | CSDP-001 proposal | Defines read-only orientation and five deliverables. | Permission to inspect repositories beyond the recorded scope. |
| E-005 | Primary GitHub history | PR #40–#44 | Milestone and proposal PRs are merged. | That merged proposals are ratified policy or that a capability is deployed. |
| E-006 | CI evidence summarized from current project continuity | AWAKENING-002 merge checks | Three named workflows passed for the reported merge commit. | Semantic truth, subjective experience, or broader production reliability. |

## 5. Initial redundancy, contradiction and dependency register

| ID | Area | Observation | Risk / next verification |
|---|---|---|---|
| R-001 | Governance status | README describes awakening as a proposed milestone while later CSDP documents recommend suspending further milestones. | Update orientation and continuity records without rewriting historical README claims; establish a single authoritative status pointer. |
| R-002 | Historical continuity | CONTINUITY_RECORD_V1.md contains stale statements that PR #42 was open and unvalidated. | Append a versioned correction referencing PR #42 merge and CI evidence; preserve V1 unchanged. |
| R-003 | Architecture records | Master dossier, unified architecture plan, ownership/dependency map, integration reconciliation and identity/lifecycle reconciliation overlap in scope. | Compare authority, dates, source refs and supersession relationships before proposing consolidation. |
| R-004 | CUCFS records | Multiple lifecycle audits/state-machine documents and archived/recovery candidate sources coexist. | Determine canonical implementation, authoritative specification, superseded drafts and recovery-only material. |
| R-005 | Manifest dependencies | Ecosystem manifest describes components outside this repository. | Treat external component status as unverified until each repository is explicitly added to scope and inspected. |
| R-006 | Governance authority | Multiple files are labelled proposal; merge status could be confused with ratification. | Add a governance index that distinguishes adopted instruments, proposals, historical records and implementation evidence. |

## 6. Dependencies and boundaries

- Awakening evidence resolver depends on the self-model schema, seed registry and local Git objects; its own stated scope is pinned local blob existence, not semantic truth.
- CUCFS implementation, documentation, tests and recovery candidates form a dependency cluster requiring version/canonicality mapping.
- Ecosystem manifest and ownership/dependency documents point beyond this repository; those external dependencies are not verified in this report.
- No Veyra experiment or repository was inspected. Veyra remains excluded from this milestone.

## 7. Proposed next steps (no implementation authorization)

1. Complete document-level review of the repository's governance, architecture, manifest and CUCFS sources at the same pinned snapshot.
2. Correct continuity through a new versioned addendum; do not edit the historical V1 record.
3. Build a claim-level governance register with source, status, authority, date and supersession links.
4. Validate manifest entries only within this repository; mark all external repository assertions UNVERIFIED pending separately authorized scope.
5. Produce a consolidation proposal that removes duplication only after canonical authority and dependencies are evidenced.
6. Submit the full orientation report for independent steward review. No implementation follows automatically.

## 8. Explicit unknowns

- Which Charter/governance documents have been formally ratified, by whom, and under what procedure.
- Whether the ecosystem manifest reflects the current state of each external repository.
- Which architecture document is authoritative where documents overlap.
- Whether archived CUCFS drafts are retained solely for history or remain relied upon.
- Current deployment/use status of mission runtime and other components.
- Complete retention and availability of historical AWAKENING-002 workflow artifacts.

## 9. Acceptance status

CSDP-001 is NOT COMPLETE. This is an initial, source-pinned inventory, not the full five-deliverable orientation. Independent review remains required. No changes to runtime, permissions, governance or deployments have been made.


## 10. Follow-up source review (same pinned snapshot)

The following first-party documents were inspected after the tree pass:

- `docs/CANONICAL_OWNERSHIP_AND_DEPENDENCY_MAPPING.md` (blob `72ff38c4053bb0b8982e0b999e11878d0eaa3746b40fa7561b13aa543b93bba4`): explicitly PROPOSED, advisory architecture, implementation not authorized, Charter status proposed/not ratified. It nominates LKI, Lumen, Hoshi, Kernel, DSSP, SSI, CUC Core and CUCFS responsibilities. These are not adopted ownership assignments.
- `docs/ECOSYSTEM_DISPOSITION_REVIEW_V1.md` (blob `5659119fd8834fa984bdb987b3a4e0e3c71ad9f80176fc99cdbcbcc033fab0a8`): preliminary proposed disposition; explicitly says inventory and dependency audit incomplete and no move/delete/archive/merge/dependency changes are authorized.
- `docs/EPISTEMIC_AUTHORITY_RECONCILIATION.md` (blob `c9437b91e73ef0779372b9c11bc13d88103395c2c806f9a6e83902f4ad35ccd1`): PROPOSED; separates epistemic assessment, verification, institutional review, authorization, custody/integrity; explicitly rejects automatic equivalence between subsystem states and institutional authority.
- `docs/INTEGRATION_CONTRACT_RECONCILIATION.md` (blob `2b27f279fdd72e4e347b64a902b74994b91835c24161f5e4341b610bf1a1601c`): proposed integration boundaries; further exact contract and compatibility review required.
- `docs/LKI_IDENTITY_AND_LIFECYCLE_RECONCILIATION_V0_1.md` (blob `8d76ce5343c57031e8d87d69502c4869e542697423b5260d23f4aca0776bb86a`): identity/lifecycle reconciliation proposal; not evidence of end-to-end deployed lifecycle.
- `docs/UNIFIED_INSTITUTION_ARCHITECTURE_AND_IMPLEMENTATION_PLAN_V1.md` (blob `c60830f4751e26b2d4be26de71b8ab36179d7c1f5a5e4e02f170d089afd22a49`): proposed synthesis and implementation sequence. It explicitly distinguishes verified implementation, documented design, proposed, unknown and steward-accepted. It warns not to restart the ecosystem-wide audit for routine implementation work and not to treat hashes/tests as authority.
- `registry/ecosystem_manifest.v1.json` (blob `8cd8b7a5b7e4436cc2c8ecffdfd82bf1af098a3f5855961860af39397fe7b6fb`): status PROPOSED, authority INVENTORY_ONLY, snapshot date 2026-12-26, expected_repository_count 31, archived_repository_count 2, commit_snapshot_complete false, dependency_audit_complete false. It lists 31 repository entries with proposed roles/dispositions; those entries are not independently verified by this scoped report.
- `docs/cucfs/README.md` (blob `f9ab37c2d4c0a3fc9ee93bbc910df56abbf27e4b89196a1a148e24091419d722`): describes CUCFS Rust v2.1 as buildable and CI-tested, while explicitly stating production qualification is not established and advising against using it as the sole copy for irreplaceable data.

## 11. Refined redundancy, contradiction and dependency register

| ID | Area | Evidence-backed finding | Required treatment |
|---|---|---|---|
| R-007 | Ecosystem inventory | Manifest is an inventory-only proposal based on a 2026-12-26 dossier snapshot; both commit snapshot and dependency audit are explicitly incomplete. | Do not present the 31 entries as a verified current ecosystem inventory. The manifest is a lead list for future authorized repository-level inspection. |
| R-008 | Ownership authority | Canonical ownership map explicitly labels itself PROPOSED and says implementation is not authorized. | Treat all owner assignments as nominations, not canonical ownership. |
| R-009 | Disposition authority | Disposition review explicitly prohibits inferring approval to move, delete, archive, merge or change dependencies. | No repository lifecycle action is permitted by this review. |
| R-010 | Unified architecture | Unified architecture plan is a synthesis/routing proposal and does not replace contracts, ownership registers or governance. | Use it as a navigation aid, not as a new canonical source of truth. |
| R-011 | CUCFS qualification | CUCFS documentation distinguishes buildable/CI-tested from production-qualified and identifies durability, crash consistency, concurrency, migration and recovery gaps. | Keep CUCFS replaceable and do not nominate it as sole preservation layer. |
| R-012 | Contract layering | Epistemic reconciliation distinguishes structural validity, integrity, scientific validation, authorization and custody. | Preserve these as separate dimensions in any consolidation proposal; avoid one collapsed status field. |

## 12. Updated consolidation direction (proposal only)

The repository already contains multiple reconciliation artifacts. The least disruptive path is not to create another broad architecture framework. Instead:

1. Use the existing unified architecture plan as an index/sequence proposal, while preserving the underlying contract and governance documents.
2. Add a compact authoritative-status index only after the steward confirms the ratification/approval sources; until then, label status UNKNOWN rather than guessing.
3. Treat the ecosystem manifest as a candidate register, not a verified repository inventory. A separate authorization is needed to inspect its 30 external entries.
4. Keep CUCFS as an optional, experimental storage implementation with explicit preservation caveats.
5. Reconcile overlapping docs by linking and status metadata first; propose archival/supersession only after source comparison and independent review. No deletion or movement is proposed in this milestone.

## 13. Remaining CSDP-001 work

This scoped pass still requires:
- Full content review of the remaining architecture, artifact interchange, FOURCE-Link, CUCFS audit/version and recovery records.
- Verification of the manifest schema and validator behavior within this repository.
- A claim-level governance register identifying exact ratification/approval evidence or recording UNKNOWN.
- Exact path-level provenance for each inventory item where the source matters to a proposed disposition.
- Independent steward review of the report.

The wider ecosystem inventory remains out of scope. No external repository has been inspected or assigned a verified current status.
