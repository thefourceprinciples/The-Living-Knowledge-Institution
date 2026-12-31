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
