# LKI Ecosystem Master Dossier

**Document ID:** LKI-ECOSYSTEM-MASTER-DOSSIER-001  
**Version:** 0.2.0  
**Snapshot date:** 2026-12-26  
**Status:** Working audit record; not an approved architecture or canonical contract  
**Scope:** All 31 repositories returned by GitHub repository search for thefourceprinciples

---

## 1. Purpose and continuity rule

This document is the durable, single-entry-point record of the known project ecosystem. Its purpose is to prevent repeated system-wide rediscovery when conversational context is lost.

Future ecosystem reviews should begin by reading this document, checking its recorded repository/branch/commit references and open work, and then investigating only changes, gaps, or questions that matter to the current task. Do not restart a full audit by default.

After each of the three planned audit passes, update this same file in place, preserving prior findings and adding a dated pass report. Do not create a competing master overview unless a steward explicitly changes this policy.

This dossier is an index and synthesis, not a substitute for source code, tests, original research, repository history, or source documents. Every material finding should remain traceable to a repository and, where possible, a path, branch, commit, test, workflow, or pull request.

### Evidence labels

- **Verified implementation:** Directly inspected code, test, workflow, repository metadata, or executable artifact.
- **CI-observed:** A specific GitHub Actions run reports the stated result. A passing build is not proof of scientific validity or production readiness.
- **Documented design:** Stated in repository documentation or specifications, but not independently established as implemented.
- **Proposed:** A recommendation, draft, proposed ownership assignment, or unratified design.
- **Observed concern:** A plausible defect, mismatch, or risk found by tracing code. It may require reproduction or additional tests.
- **Unknown / not yet audited:** Insufficient evidence. Do not silently turn absence of inspection into absence of capability.

Distinguish repository default-branch state from work on feature branches and pull requests. Record exact refs for important findings when rechecked.

### Decision restraint

This document does not authorize consolidation, archival, deletion, renaming, schema replacement, or governance changes. It does not ratify any proposed contract owner. Existing projects may be independent research tracks even when they share terminology or components.

The current instruction is to understand and preserve existing capability before proposing changes. No new ecosystem architecture decisions should be made until the audit is substantially complete.

---

## 2. Organization inventory

The organization inventory was checked through GitHub repository search on 2026-12-26. It returned **31 repositories**. Two repositories are marked archived: Hoshi and hte-triple-engine. This is an inventory, not a ranking or disposition decision.

| # | Repository | Initial area / known role | Audit confidence / notes |
|---:|---|---|---|
| 1 | Clavicula-Lumenosi- | Lumen-related interface / symbolic workbench | Structure and selected interface files inspected; full behavior and dependencies not mapped. |
| 2 | clavis-harmonica | HTE / harmonic research and falsification work | README, implementation, falsifier tests and CLV-HTE-001 document inspected; integration lineage remains to be mapped. |
| 3 | coherence-under-constraint | CUC research and executable core | Core, tests, experiment docs and workflow inspected; workflow history needs careful interpretation. |
| 4 | fource-md-kernel | Shared research contracts, schemas, gates and conformance | Canonical ownership and cross-repository conformance documents inspected; ownership assignments are explicitly proposed. |
| 5 | Divination-Atlas | Specialized research/application interface | README and interface inspected; deeper data and execution audit pending. |
| 6 | cuc-habitat | Synthetic multi-agent environment | Identified as a candidate evaluation environment; full code and benchmark audit pending. |
| 7 | stewarded-stochastic-intelligence | Stewarded stochastic intelligence project | Repository tree inspected; adapters and claimed integration surfaces need further inspection. |
| 8 | Lumen | Research interface, browser archive, model orchestration, guards and steward workflows | Extensive source inspection completed; execution-path and governance findings recorded below. |
| 9 | hoshi-engine | Active Hoshi service / archive and ingestion backend | API, DB, router, parser, vault and civic-harvest surfaces inspected; CI and operational gaps noted. |
| 10 | hte-resonance-observatory | HTE research / TPAC experiment engine | Reference engine, manifest, replay and reproducibility tests inspected; scientific validation is separate. |
| 11 | darkness-functional | Darkness Functional / Dark-Sector Stewardship Program (DSSP) | Extensive specification, schemas, tests and hardware-related files inspected; integrated capability and CI need end-to-end audit. |
| 12 | The-Living-Knowledge-Institution | LKI institution and CUCFS research | CUCFS Rust implementation, docs, tests and workflows inspected; CUCFS is not thereby production-certified. |
| 13 | fource-cuc-core | Fource/CUC executable language or computational core | Compiler, algebra, neural module, tests and project metadata inspected; semantics and usage across repos need mapping. |
| 14 | bio-lattice-cuc | Coupled biological/tissue simulation and communication | Simulation, runes, P2P and specs inspected; simulated states must not be confused with institutional review or scientific promotion. |
| 15 | rune-forge | Rune lexicon / MCP-oriented tooling | Lexicon and gate implementation inspected; behavior differs from Lumen and Hoshi implementations. |
| 16 | .github | Organization-level GitHub configuration | Profile and repository metadata inspected; organization-wide automation/configuration audit pending. |
| 17 | charter-of-autonomous-stewardship | Constitutional and governance development | Charter history, expanded drafts, protocols and open source-inventory PR inspected. Adoption/ratification remains unresolved. |
| 18 | Chronovisor | Historical/source consistency workbench | 25-layer model, 15 lenses, selected production machine and episode artifacts inspected; production pipeline and lineage need further tracing. |
| 19 | fource-a-coherence-math | Coherence mathematics / ledger implementation | Ledger implementation inspected; cross-implementation semantics and conformance need deeper comparison. |
| 20 | fource-script-gates | Script gate and bridge implementation | Repository and selected bridge files inspected; full call graph and CI audit pending. |
| 21 | fource-a-observatory | Fource-A observatory / measurement or analysis workbench | Main interface and selected implementation inspected; hardware/data provenance needs further review. |
| 22 | civic-ledger | Civic data / ledger interface | Application files inspected; Hoshi civic-harvest relationship requires full end-to-end verification. |
| 23 | bio-lattice | Biomedical/phytochemical research workbench | Nine-domain workflow and selected implementation inspected; external API reliability and source-level provenance require deeper review. |
| 24 | aero-scale-diag | Aerospace diagnostics / engineering analysis | Selected implementation, tests and CI inspected; failed workflow history needs full triage. |
| 25 | nonsofic-obstruction-lab- | Formal/mathematical obstruction research | Status and proof-error-budget artifacts inspected; open PR #6 and proof dependency chain need review. |
| 26 | oracle-astrolabe | Specialized interface / research tool | Interface inspected; computational semantics and provenance remain to be audited. |
| 27 | UFT-Astronomical-Clock | Astronomical clock / UFT-related project | Interface inspected; calculations, astronomical references and tests remain to be audited. |
| 28 | Entropic-Boundary-Cosmology | Cosmology research / simulations | Validation plan and simulation/test surfaces inspected; CI failure and scientific validation require further review. |
| 29 | Hoshi (archived) | Historical Hoshi archive and recovery material | GitHub metadata confirms archived. Preserve as historical/recovery evidence; no write/unarchive decision made. |
| 30 | hte-triple-engine (archived) | Historical HTE triple-engine work | GitHub metadata confirms archived. Historical implementation and relationship to active HTE projects remain to be assessed. |
| 31 | cad01-aperture-observatory | CAD/aperture observatory and engineering telemetry | Simulator, K-score pipeline, logger and README inspected; integration and validation status need further review. |

**Inventory caveat:** Repository names and archived status are directly checked. Role descriptions summarize the current audit and are not exhaustive capability statements. Per-repository commit SHAs and complete file inventories are not yet frozen in this snapshot.

---

## 3. Current ecosystem map — working synthesis only

These groupings describe observed concentrations of work. They are not a proposed final architecture or ownership map.

### 3.1 Institutional knowledge, governance and intelligence

- **LKI** contains institutional direction and CUCFS storage research.
- **Lumen** contains the researcher-facing workbench, browser-local archive, model-provider integration, execution guards, steward review surfaces, and selected Hoshi/Chronovisor bridges.
- **hoshi-engine** contains active API, persistence, parsing, provenance/event, memory/archive and other service capabilities.
- **Hoshi** is archived historical/recovery material and should not be confused with active hoshi-engine.
- **fource-md-kernel** contains reusable research contracts, schemas, validation fixtures and a proposed cross-repository conformance framework.
- **charter-of-autonomous-stewardship** contains constitutional and governance work, including drafts and adoption/ratification processes.
- **stewarded-stochastic-intelligence** is a possible integration/adapter project; actual adapter maturity remains to be verified.
- **rune-forge** and **fource-script-gates** contain overlapping symbolic/gate/tooling surfaces that require implementation-level conformance analysis.

### 3.2 CUC, mathematical foundations and formal research

- **coherence-under-constraint**, **fource-a-coherence-math**, **fource-cuc-core**, **fource-md-kernel**, **rune-forge**, **Lumen**, **hoshi-engine**, and **bio-lattice-cuc** contain related but non-identical CUC/rune/coherence implementations or contracts.
- **darkness-functional** contains DSSP, a specialized scientific and stewardship qualification framework.
- **nonsofic-obstruction-lab-** contains formal research and proof-dependency work.
- **cuc-habitat** offers a synthetic environment that may be useful for evaluating constrained multi-agent behavior. It is not evidence of consciousness or real-world agency.

### 3.3 HTE, engineering and physical experimentation

- **hte-resonance-observatory** contains a TPAC reference experiment engine and reproducibility-oriented artifacts.
- **clavis-harmonica** and archived **hte-triple-engine** belong to the wider HTE lineage.
- **cad01-aperture-observatory**, **aero-scale-diag**, **fource-a-observatory**, **Entropic-Boundary-Cosmology**, and **UFT-Astronomical-Clock** contain specialized engineering, physical or cosmological work.
- **The-Living-Knowledge-Institution** contains CUCFS storage research, which should remain distinct from ordinary application-level archival guarantees until validated.

### 3.4 Specialized research workbenches

- **Chronovisor** supports historical/source consistency work and contains source-oriented comparison and production artifacts.
- **bio-lattice** supports biomedical/phytochemical research with multiple evidence domains and provenance-stamped outputs.
- **bio-lattice-cuc** is a coupled simulation and communication environment, not an epistemic review authority.
- **civic-ledger** and the Hoshi civic-harvest work appear related; their real data path has not yet been fully established.
- **Clavicula-Lumenosi-**, **Divination-Atlas** and **oracle-astrolabe** remain specialized applications whose shared foundations and boundaries require further review.

---

## 4. Substantial existing capabilities discovered

This section records capabilities that materially change the starting assumptions for future LKI work.

### 4.1 Lumen: browser-local research archive and workbench

**Evidence reviewed:** Lumen main-branch files including app.js, lumen_addons.js, workspace.js, index.html, core/topos_guard.py, topos_guard.js, core/kernel.py, core/regulator.py, core/schema.py, core/model_provider.py and selected tests.

Observed capabilities include:

- A Research Desk and multiple specialist workstations.
- Browser IndexedDB archive/workspace functionality for imported source text, investigations, checkpoints, conversations, source records and backup/export.
- SHA-256 verification for source/checkpoint content.
- Separation of retained full source text from bounded excerpts provided to a model.
- Quarantine/safety-processing flow for imported sources. The code explicitly distinguishes safety processing from authenticating origin or factual accuracy.
- Local archive search and source handling.
- Hoshi local API bridges for Almanac and memory-related records.
- Dispatch of research targets to a Hoshi GitHub Actions workflow.
- Chronovisor-to-Lumen broadcast bridge.
- OpenAI/Gemini model-provider integration and related tests.
- Steward/review UI and append-oriented research ledger components.

**Boundary:** IndexedDB is scoped to the browser profile. It is not automatically a shared institutional archive or a multi-user source registry. Browser import/parsing, API persistence and Hoshi persistence must be traced separately rather than described collectively as one durable archive.

### 4.2 Hoshi Engine: service and persistence foundation

**Evidence reviewed:** hoshi-engine main-branch API/application, DB, router, file-ingestion, stratigraphy, vault-hunter and civic-harvest surfaces, plus workflow history.

Observed capabilities include:

- Flask-based API/service structure.
- SQLite-backed memory/archive and event-oriented persistence.
- Provenance and review-related event structures.
- File parsing and ZIP-safety handling.
- SHA-256 and deduplication-related mechanisms.
- Almanac and Chronovisor-related query scaffolding.
- Research target dispatch and GitHub Actions integration.
- Civic-harvest workflow and jurisdiction/brownfield-oriented artifacts.

**Boundary:** Existing database structures and endpoints do not yet prove a complete institution-wide document repository, complete source-level retrieval, multi-user authorization model or production-grade shared archive. Upload parsing that removes temporary files after extraction is not equivalent to preserving original uploaded bytes. Persistence must be documented per endpoint and record type.

### 4.3 fource-md-kernel: existing contract and conformance work

**Evidence reviewed:** governance/CANONICAL_OWNERSHIP.md, governance/CROSS_REPOSITORY_CONFORMANCE.md, governance/CANONICAL_CONTRACT_DEPENDENCIES.md, conformance runner and tests.

This repository already contains:

- A Canonical Ownership Register.
- A Cross-Repository Contract Conformance Framework.
- Research mandate, research dossier, claim ledger and Fource delta-state contract work.
- JSON Schema Draft 2020-12 artifacts and positive/negative fixtures.
- Structural validation harness and test coverage.
- Explicit distinctions between structural validity, semantic validity, interoperability and independent review.
- A proposed ownership map that nominates fource-md-kernel for several shared research contracts, Hoshi as a producer, and Lumen as a primary consumer.

**Critical status:** These ownership assignments are marked proposed, not adopted. Matching schema copies or Git blob identities do not by themselves prove canonical authority, synchronization policy, producer/consumer interoperability or governance approval.

**Implication:** Any LKI-wide knowledge envelope or schema registry must first be reconciled with this work. HOSHI-001 PR #22 must not be treated as an adopted canonical model simply because it exists.

### 4.4 Darkness Functional / DSSP

**Evidence reviewed:** DSSP core definitions, gate logic, claim calculus/state machines, canonical schema specification, stewardship qualification standard, integrated lab/software build, benchmark and selected tests.

DSSP is a substantial specialized framework. Its documented object model includes typed source, observation, model, residual, claim, evidence, candidate, experiment, gate, review, stewardship, decision and relationship objects.

Its documented processes include:

- Distinct epistemic states and workflow states.
- Support, rebuttal, undercutting, refinement, supersession and dependency relationships.
- Staged scientific qualification.
- Dependency rollback when prerequisite claims are refuted or materially undercut.
- Contradiction and uncertainty-debt registers.
- HOLD, FAIL and QUARANTINE outcomes.
- Stewardship qualification covering reversibility, handoff, lifecycle burden, dual-use governance, justice and clean release.
- A blinded hidden-cause benchmark that rewards restraint and calibrated uncertainty over unsupported novelty.

**Boundary:** This is a specialized scientific/stewardship model, not automatically the universal LKI record schema. Actual executable coverage, integrated laboratory state and CI status must be assessed separately from the extensive written specification.

### 4.5 CUCFS in LKI

**Evidence reviewed:** CUCFS v2.1 Rust crate, layout/B+ tree, formatting, ingest, extract, compression, integrity, policy, architecture/storage docs and CI tests.

The current repository contains a buildable Rust crate with volume formatting, B+ tree indexing, ingestion, extraction, compression, integrity checking and domain-policy evaluation. The current workflow was observed to build and run 59 tests, including a format–ingest–verify–extract round trip.

**Boundary:** This is not production certification. Storage-format documentation remains unresolved, and crash/power-loss recovery, fault injection, broader corruption testing and operational recovery remain important gates. Older documentation that says no integrated buildable crate exists is stale relative to the inspected implementation.

**Position:** Keep CUCFS as a distinct storage research track while evaluating its actual guarantees. Do not assume it is the immediate foundation for the LKI archive.

### 4.6 HTE / TPAC experiment engine

**Evidence reviewed:** hte-resonance-observatory TPAC reference experiment, manifest, replay and tests.

Observed implementation includes event-chain verification, deterministic replay, tamper-oriented tests and reproducibility manifests. This is a potentially reusable experimental-methods capability. It must not be confused with independent scientific validation of the underlying hypothesis or apparatus.

### 4.7 Chronovisor

**Evidence reviewed:** Chronovisor main branch and production-machine-v1 PR artifacts.

The repository contains a 25-layer historical consistency model and 15 analytical lenses, source-oriented witness comparison, image overlays, scenario tracking, Hoshi links, and a production-oriented episode manifest/asset-ledger structure.

**Boundary:** A model/lens or consistency score does not authenticate a witness. Production episode assets, source rights, provenance, human review and actual release pipeline require further review.

### 4.8 Bio-Lattice and Bio-Lattice-CUC

**bio-lattice:** A nine-domain biomedical/phytochemical research workbench. Its domains separate taxonomy, chemical identity, pharmacological mechanisms, human-trial indicators, toxicology, regulatory standing, formulation quality and uncertainty. It uses scientific-source APIs and distinguishes exact matches from candidate matches. Outputs can be provenance-stamped monographs.

**bio-lattice-cuc:** A coupled fast/slow simulation with tissue/environmental dynamics, communication windows, quarantined senders and cryptographic simulation snapshots. It contains simulation-specific states such as Q1–Q5.

**Boundary:** Simulated state transitions and numerical thresholds are not institutional review, independent human witness or scientific claim promotion. Biomedical retrieval output is not automatically clinical advice or verified evidence.

### 4.9 CUC/rune implementation divergence

The 32-rune glyph/name table was found in Lumen, Hoshi Engine and Rune Forge. The glyph/name mappings match, but gate semantics differ.

Observed differences include:

- Lumen's JavaScript guard halts at D >= 0.150, while Hoshi and Rune Forge use D > 0.150.
- Lumen explicitly detects non-finite vital values in its guard path; Hoshi's ordinary min/max clamp can allow NaN to survive as a seemingly safe value; Rune Forge lacks explicit finite-value rejection in the inspected envelope path.
- Hoshi's gate requires coherence/constraint thresholds in a path where Rune Forge declares a Harmonia floor but does not use it in the inspected compiler path.
- Rune Forge accepts a caller-supplied witness flag. A boolean supplied by a caller is not proof of an independently authenticated witness.
- Hoshi may emit a witness-locked status from numerical scores. Numerical coherence is not evidence of independent witness identity or review.
- Lumen's Tier-A classification can be derived from attached, non-quarantined context. Safety status and provenance/authenticity must remain distinct.

**Interpretation:** These are not yet interchangeable implementations of one verified security boundary. Treat this as a conformance and authority problem, not as permission to rewrite all implementations. Establish normative semantics, threat model, trusted inputs and tests before selecting or changing an owner.

### 4.10 Lumen quarantine execution-path concern

**Observed concern from main-branch call-path inspection:** ToposGuard.inspectPayload() can classify a prompt as QUARANTINED_VIRION and return allowExecution: false and allowMemoryWrite: false, while the sendMessage() path appears to continue adding the original prompt to chat history and calling the model. The classification restricts selected Hoshi/Almanac write operations but does not appear to stop model execution in this case.

This conflicts with the interface description of a zero-throughput sandbox. The severe APOPTOSIS_SEVERED path appears to block execution, but the quarantined path is different.

**Status:** High-priority observed concern; not yet independently reproduced with a dedicated test. Do not silently treat the prompt-injection/safety label as an execution-enforcement guarantee. Verify all side effects and provider routes before remediation.

### 4.11 Civic data lineage question

Hoshi Engine contains a civic-harvest workflow and jurisdiction/brownfield-oriented artifacts. civic-ledger contains a related user-facing application. The audit has not yet established the complete path from external source through extraction, validation, persistence, display, update and provenance. This is a key target for Pass 1.

---

## 5. Known governance and institutional commitments

These are working project commitments and previously discussed directions. Their presence here is a continuity record, not proof that a charter has been formally ratified.

- LKI is intended as a universal public-good knowledge institution.
- Knowledge, evidence, methods and validated discoveries produced within LKI should ordinarily be freely accessible regardless of nationality, wealth, credentials or institutional affiliation, subject to carefully considered privacy, safety, security and genuinely sensitive-information exceptions.
- Open-source, freely usable systems with transparent goals, reviewable governance, independent scrutiny and meaningful accountability are central goals.
- LKI should preserve source material, uncertainty, disagreement, failed hypotheses, negative results and historical lineage rather than flattening them into a single narrative.
- Human stewardship must remain meaningful. Consequential promotion, institutional policy changes and authority-bearing actions cannot be self-authorized by a model or by a score generated by the same system.
- Information may travel without authority: sharing or importing content does not automatically confer trust, endorsement or decision rights.
- Distinguish primary witness/source material from derived synthesis.
- Reversibility, review, approval, hold, rejection, revocation, backup/restore, provider replacement and continuity drills are important institutional operating procedures.
- The Steward Console target experience includes institution map, active work, knowledge/evidence, steward decisions, and operations/continuity.
- Lumen is intended as a research intelligence/interface with bounded autonomy, not a sovereign authority or an assumed conscious entity.

The Charter of Autonomous Stewardship contains drafts and adoption/ratification procedures. Its constitutional status must be reported accurately; do not describe a draft as ratified.

---

## 6. Existing work and pull-request watchlist

The following items were specifically visible during the audit. Recheck live status before relying on this section.

| Repository | Item | Snapshot status / significance |
|---|---|---|
| The-Living-Knowledge-Institution | PR #22, “HOSHI-001: establish canonical knowledge record envelope” | Open draft PR at the time checked. Adds schemas/knowledge-envelope.v1.schema.json. Proposal only; not approved or canonical. |
| charter-of-autonomous-stewardship | PR #10, Stage 1 source inventory | Open review work preserving charter sources and unresolved adoption questions. |
| Chronovisor | PR #1, production machine work | Open at time checked; includes production manifest/episode artifacts. |
| nonsofic-obstruction-lab- | PR #6, proof dependency/error work | Open at time checked; inspect proof dependency and error-budget changes. |

The organization-wide open PR count was observed as five in the preceding audit snapshot. The remaining PR was not fully characterized in this dossier and must be enumerated during the next refresh.

### 6.1 HOSHI-001 PR #22 caution

The initial knowledge-envelope schema contains a shared record envelope and a payload object. Its description says type-specific payload schemas must validate the payload, but that enforcement and a complete fixture/meta-schema validation suite had not yet been added or verified.

The existing fource-md-kernel contracts and DSSP object model are substantial prior work. PR #22 must be reconciled with them before any merge decision. The user has explicitly paused new architecture decisions pending the ecosystem audit. Keep PR #22 separate from this dossier PR.

---

## 7. Audit findings register

| ID | Finding | Priority | Evidence status | Next action |
|---|---|---|---|---|
| ECO-001 | fource-md-kernel already has proposed canonical ownership and cross-repo conformance framework. | Critical to schema/architecture decisions | Verified documents | Reconcile before adopting any new shared envelope. |
| ECO-002 | DSSP has a richer typed scientific/stewardship model than the initial LKI envelope proposal. | Critical to knowledge-model design | Verified specification; execution coverage incomplete | Map objects, relations, state semantics and schemas. |
| ECO-003 | Lumen has a browser-local source archive and research desk; source identity, checkpoint, restore and backup paths are now traced. | High | Verified code paths | Pass 1 complete; assess shared archive options only after Pass 2/3. |
| ECO-004 | Hoshi Engine has SQLite memory/provenance and Almanac persistence, but its upload parser is explicitly non-persistent and several downstream projections are lossy. | High | Verified code and tests | Preserve this distinction in any future ingestion design; audit authorization in Pass 2. |
| ECO-005 | CUC/rune gate semantics differ across Lumen, Hoshi and Rune Forge. | Critical | Verified source differences | Define normative behavior and cross-language conformance tests. |
| ECO-006 | Lumen quarantined prompt path may still invoke the model. | Critical security concern | Code-path observation; reproduction pending | Add targeted test/replay; trace every side effect and provider route. |
| ECO-007 | CUCFS is buildable and has meaningful tests, but is not production-certified. | High | Verified code and CI snapshot | Test crash recovery, corruption, format stability and operational restore. |
| ECO-008 | TPAC reference replay and manifests are CI-verifiable, but the inspected reference input is synthetic (measurement 42), not a physical observation stream. | Medium/high | Verified code, tests and workflow | Independent physical-data lineage remains a separate question. |
| ECO-009 | Chronovisor fetches a bounded Hoshi canon subset and has a real Glyph-Chord BroadcastChannel bridge, but source commit identity and a production release pipeline are not established. | Medium/high | Verified source; production release unknown | Treat generated asset-ledger IDs as placeholders until linked to actual source assets. |
| ECO-010 | Bio-Lattice source APIs, exact/candidate matching, monograph metadata and export path are traced; the working monograph remains client-memory state until exported. | Medium/high | Verified source inspection | Evaluate durable raw-response capture and source-level identity in Pass 3. |
| ECO-011 | Hoshi civic harvest currently constructs a malformed EPA URL; the committed compendium contains only a pending-fetch placeholder, and civic-ledger reads that static file rather than querying EPA. | Critical | Verified code and current artifact; workflow runtime not reproduced | Correct and test the source request before treating civic-ledger site rows as live data. |
| ECO-012 | Several repository documents are stale relative to current code (CUCFS is one example). | High | Verified mismatch | Add doc/code drift checks to future audit practice. |
| ECO-013 | Archived Hoshi repository is a historical/recovery asset, not the active Hoshi service. | Medium | GitHub metadata and README | Preserve; inspect historical lineage without changing archive status. |
| ECO-014 | Current open PRs and CI results are not yet consolidated into a complete dependency/change map. | High | Partial snapshot | Complete live PR, branch, workflow and failure inventory in Pass 3. |
| ECO-015 | Lumen's browser Research Desk retains decoded source text and guarded text separately, links checkpoints to source IDs, and re-quarantines backup sources on restore; its archive and backup scope remain browser-local/per-investigation. | High | Verified code paths | Evaluate complete archive export and durable shared storage only after remaining passes. |
| ECO-016 | Lumen and Hoshi share an identical file parser that hashes and previews uploads but explicitly does not persist them; generic ZIP parsing is not structured ChatGPT-export ingestion. | High | Verified identical blob SHA and tests | Keep parser capability distinct from archive ingestion; design no replacement before audit completion. |
| ECO-017 | Hoshi Almanac JSON, SQLite garden, Turso and signed capsules are lossy projections with different fields and digest scopes; GitHub JSON is currently the richest inspected record. | High | Verified code and current artifact | Preserve projection lineage and define explicit export/retrieval semantics in Pass 3. |
| ECO-018 | Hoshi conversation memory often has an empty source_ref; the Lumen consumer displays only a small subset of memory fields and no provenance-event history. | High | Verified source paths | Trace authorization and event access in Pass 2. |
| ECO-019 | Chronovisor's real BroadcastChannel bridge carries derived/truncated audit payloads; its Hoshi Almanac handoff is browser localStorage, not Hoshi SQLite. | Medium/high | Verified source paths | Preserve the distinction between browser handoff, service write and original-source provenance. |
| ECO-020 | Chronovisor's Hoshi anchor sync is bounded to 40 Markdown files without commit/blob pinning; its generated asset manifest has placeholder source requirements and no repository release pipeline was found. | High | Verified repository tree and source | Treat source tiers and generated PROV IDs as provisional until linked to source assets. |
| ECO-021 | Bio-Lattice records API metadata and candidate/exact matching in a client-side monograph but does not establish durable raw provider-response preservation. | Medium/high | Verified source inspection | Evaluate versioned provider snapshots and persistent source records in Pass 3. |
| ECO-022 | TPAC's reference manifest/replay pipeline is CI-backed, but its inspected reference run uses synthetic fixed input rather than raw physical measurement lineage. | Medium/high | Verified source and workflow | Keep software reproducibility separate from physical validation. |
| ECO-023 | Kernel/Lumen shared schemas are byte-identical, but ownership/conformance remain proposed and gate implementations differ; Hoshi uses separate structures. | Critical to contract decisions | Verified blob SHAs and source comparison | Reconcile before adopting any shared envelope. |
| ECO-024 | Hoshi civic harvester's EPA URL is malformed, the configured site-limit input is unused, and the current committed compendium contains only a pending-fetch placeholder. | Critical | Verified source and committed artifact | Repair and test only after audit; do not rely on current civic site rows. |
| ECO-025 | Civic-ledger reads static Hoshi GitHub artifacts and manual pasted text; it does not preserve the original pasted record or its page/line/source identity. | High | Verified source path | Define source-level provenance and exact location capture as a future requirement. |
| ECO-026 | No native Reddit or Google Drive ingestion connector or ChatGPT conversation-export normalizer was found in the inspected repository trees/code searches. | High | Bounded negative finding | Recheck if new connector code or external integration is introduced. |

---

## 8. Three-pass audit plan

Do not mark a pass complete until its outputs are added below and evidence is sufficient to support the stated conclusions.

### Pass 1 — Data lineage, identity, preservation and interoperability

**Question:** How does information actually travel through the ecosystem, from source to preserved original, transformed representation, index, retrieval and downstream consumer?

Required traces:

1. Lumen browser import → source identity/hash → IndexedDB retention → investigation/checkpoint → model context → export/backup.
2. Lumen file/API ingestion → Hoshi API endpoint → parser → DB/object/temp storage → retrieval endpoint → UI/consumer.
3. Hoshi archive/memory/Almanac/Chronovisor records → provenance/event trail → Lumen or Chronovisor consumers.
4. Reddit, Google Drive, ChatGPT export, GitHub, web and user-supplied sources: identify existing connectors/parsers, source identifiers, original-byte retention, extracted text, exact location references and export behavior.
5. Hoshi civic harvest → jurisdiction/brownfield records → civic-ledger display and updates.
6. Bio-Lattice source API → candidate/exact match → normalized identity → evidence/monograph export.
7. TPAC experiment inputs → event chain → replay/manifest → output and report.
8. Chronovisor witness/source → lens/analysis → episode asset ledger and release.
9. Shared contract copies and producer/consumer compatibility across kernel, Hoshi, Lumen and other repositories.

For every trace, record: entry point; exact source identity; content digest and digest scope; original retention; transformations; record IDs; provenance; location granularity; dedup behavior; storage durability; retrieval path; permissions; consumer; export/backup; failure behavior; and gaps.

**Pass 1 status:** COMPLETED on 2026-12-26. The nine required trace groups were inspected across source code, tests, workflows and current committed artifacts. Findings below distinguish verified implementation from documented intent and suspected runtime behavior.

### Pass 1 report — Data lineage, identity, preservation and interoperability

**Method:** Main-branch source inspection, test inspection, workflow inspection, repository-tree inspection, current-artifact inspection and cross-repository blob comparison. This was a code-level audit, not a live production penetration test or independent verification of external data providers.

**Repository snapshots inspected:**

| Repository | Main commit inspected |
|---|---|
| `Lumen` | `391a4272d2de13d1db424fa34fd787e6623a8477` |
| `hoshi-engine` | `f7b7bc050ac61269eb95fc43d07bfab97d542b3e` |
| `bio-lattice` | `8503731a4a2ca1cb6ce532f896cd857d5b405c1a` |
| `Chronovisor` | `2c0c98943e5921143dd0e95ed0fd69968657332f` |
| `hte-resonance-observatory` | `e6359ab8d1b019681b4b4e09d94a95e10877444c` |
| `civic-ledger` | `537e396a6044f172489c87d69260950a4423cb21` |
| `fource-md-kernel` | `3b9fcb5551a70c65d640184e07eb977f739952e2` |

#### 1. Lumen browser import, identity, retention, model context and backup

- `workspace.js` reads normal imported files through `File.text()`. It computes SHA-256 over UTF-8 re-encoding of the decoded text and assigns `SOURCE_<digest>` as the source record ID. It records filename, original file-size metadata, import timestamp and the decoded text; it does not preserve the original byte stream as a separate binary object.
- The source record is stored in `LumenGardenArchiveV1` IndexedDB. Guard processing adds a separate `sanitizedText` and `sanitizedSha256`; the raw text and safety-reviewed representation remain distinct. A quarantined source is excluded from model context.
- Model context is a bounded selection of relevant excerpts from the retained full text. The source is not replaced by those excerpts. Checkpoints link to the source ID and retain conversation, bounded model history and event notes.
- Restore rechecks the sanitized digest and refuses to use a source that has not passed current import processing. Exported investigation backups include the checkpoint and its source text, verify their digests, and re-quarantine the source for reprocessing on import.
- The backup is for the active investigation and linked source, not a complete export of every IndexedDB, Almanac, monograph or other browser record. The archive remains browser-profile-local; it is not a shared institutional repository.
- **Digest-scope caveat:** browser import hashes decoded text, while the server parser hashes original uploaded bytes. These are different digest scopes. The browser source ID also identifies content, not the original publisher, URL, Drive item, Reddit post or ChatGPT message.

#### 2. Lumen and Hoshi file/API ingestion

- `Lumen/core/file_ingest.py` and `hoshi-engine/hoshi/file_ingest.py` are byte-for-byte identical: both have blob SHA `464fb381b0e51792b2664415738032130bf3ef8f`.
- Both parsers support ZIP, PDF, DOCX, TXT, MD, CSV, JSON and XML, enforce upload/extraction limits, hash uploaded bytes, produce a bounded preview and label the result `UNTRUSTED_INPUT_PENDING_REVIEW`. Both explicitly return `persisted: false`; their temporary source and extracted files are deleted after parsing.
- Tests explicitly assert non-persistence for both APIs. Lumen's `/files/parse` uses a bearer token when configured and otherwise permits local-only use. Hoshi's `/api/files/parse` likewise requires a token for non-local use and otherwise restricts the endpoint to loopback.
- The parser is therefore a reusable extraction/preview component, not a document archive. A ChatGPT export ZIP may be inspected as a ZIP containing supported files, but this path does not normalize conversations, preserve message/attachment relationships, create durable source records or index individual conversations.
- Lumen's normal Research Desk upload path is narrower than the server parser: it reads files as decoded text and documents Text/Markdown/JSON/CSV as supported inputs. The PDF/DOCX/ZIP parser API is a separate endpoint, not a fully wired Research Desk archival workflow.

#### 3. Hoshi memory, Almanac and downstream consumers

- Hoshi's SQLite memory subsystem stores candidate memory records, source type/reference, source-authentication status, evidence references, provenance JSON, and separate provenance/review event tables. Deduplication can merge evidence references and append ingestion provenance events.
- Direct conversation ingestion in `engine_step()` sets a source type such as `conversation_input` or `identity_conversation_input`, but leaves `source_ref` at its default empty value and normally supplies no evidence references. The database can represent richer provenance than this path actually supplies.
- Hoshi exposes recent memories through `/api/memories` (up to 50). The Lumen Almanac viewer displays only the latest eight as ID, memory kind and text. The inspected API does not expose the separate provenance/review event history to that viewer, so the consumer presentation is materially narrower than the database record.
- `data/almanac.json` is currently the richest inspected Hoshi research record. It contains 31 entries; 28 have non-empty witness arrays, one has an empty witness array, and two lack that field. These arrays are catalog/retrieval metadata, not proof that every item is a primary source or that full source documents were retained.
- `sync_cloud_almanac_to_garden()` projects the JSON into SQLite `garden_seeds`: it retains synthesis as `trunk`, but reduces the invariant, maps every status other than `QUARANTINED` to `rooted`, prefers `sigillum_sha256` over the content hash for its `sha256` field, and omits the witness inventory and capsule.
- `sync_to_turso()` writes a still narrower record: ID, timestamp, source, topic, content hash, status and synthesis. No corresponding Turso read path was found in the inspected Hoshi code. Treat Turso as a secondary write sink unless a reader is established.
- Signed capsule export/import is implemented and tested with Ed25519 trust configuration, but the capsule payload contains a compact framework identity/invariant rather than the full synthesis, source records or witness inventory. It is a portable authenticated summary, not a full research dossier.

#### 4. Hoshi web harvesting and general user-supplied sources

- `hoshi/harvester.py` uses a domain whitelist and fetches selected extracts/metadata from Wikisource, Sefaria, OpenAlex, Internet Archive and Wikipedia. It strips HTML/script/style content, redacts selected prompt-injection phrases, truncates each source contribution and writes a combined Markdown anchor with URLs and a digest over the sanitized combined text.
- It does not retain the original HTTP response bytes or complete source documents. Some returned references identify a search/API query rather than a specific immutable source version; source-specific retrieval timestamps and stable provider record IDs are not consistently preserved.
- Hoshi's autonomous sweep records OpenAlex and Internet Archive metadata/abstract snippets alongside generated synthesis in `data/almanac.json`. The digest is over the synthesis text, not the raw witness documents. The GitHub JSON and Markdown are committed by workflow; Turso receives only the reduced fields described above.
- Lumen supports manual user-supplied text-file import and checkpoint/backup. No native Reddit or Google Drive ingestion connector was found in the inspected repository trees/code searches. The server ZIP parser is not a ChatGPT-export conversation importer; no `conversations.json` message-level normalization or attachment-lineage pipeline was found. This is a bounded negative finding, not proof that no external connector could be used outside these repositories.
- Lumen's GitHub repository-context tooling is a bounded context/retrieval surface, not an archival mirror of complete repositories with immutable commit-pinned source records. It should not be counted as durable source ingestion.

#### 5. Hoshi civic harvest → jurisdiction records → civic-ledger

- `hoshi/civic_harvester.py` constructs the EPA request as `https://epa.gov` immediately followed by `COUNTY_NAME/...`, producing a malformed host/path boundary (`https://epa.govCOUNTY_NAME/...`). Its exception handler returns an empty facility list and generates a reconnaissance scaffold.
- The current committed `canon/CIVIC_17201_COMPENDIUM.md` (blob SHA `e889a0e2bc6185895bc10ab6b3c560dfd474af51`) contains only `[PENDING LIVE FETCH]`, with no live facility rows. The file is dated 2026-12-07.
- The workflow sets a `SITE_LIMIT` environment variable, but the script's entry point calls `build_compendium(target_fips)` without reading or passing that variable; the workflow's site-limit input is therefore not applied by the inspected implementation.
- `civic-ledger` reads jurisdiction JSON and the generated compendium from Hoshi's public GitHub `main` branch. It does not query EPA directly. It filters the pending placeholder, so the current source produces zero site rows and the UI itself says to run the Hoshi civic sweep for live rows.
- Its manual state-record parser extracts contaminant/regulatory keywords into a small in-memory object. It does not preserve the pasted source document, record a source URL or source digest, or retain page/line locations. The clipboard digest covers the derived Lumen handoff payload, not the original state record.
- **Conclusion:** the civic UI and jurisdiction scaffolding exist, but the current EPA-to-site-row path is not producing live records in the committed artifact inspected. Do not present its current empty dataset as verified live brownfield inventory.

#### 6. Bio-Lattice API → matching → monograph export

- The browser workbench queries external scientific/biomedical sources and distinguishes exact-name matches from candidate matches. Its source ledger records provider/endpoint, request status and retrieval time; returned record identifiers and selected response fields are included in the working monograph.
- The monograph is a client-side in-memory working object. A canonicalized monograph digest and JSON/Lumen handoff export are available, but the inspected path does not establish a durable raw-response archive or a persistent institutional source registry. The export preserves the constructed monograph, not necessarily the full original provider response bytes or a versioned provider snapshot.

#### 7. TPAC experiment input → event chain → replay → manifest/report

- The inspected `build_reference_run()` is a deterministic smoke experiment: it registers a synthetic resource, schedules a fixed workload and records `measurement=42`. Its event list is held in memory.
- TPAC creates a native event digest chain, projects events into a replay-specific canonical JSON hash chain, verifies replay, and tests deletion, duplication, reordering and payload mutation.
- The CI conformance report and manifest include commit SHA, runtime, configuration hash, input hash, event-log hash, expected invariants, observed results, fault-injection results and replay outcome. The workflow runs across Linux, macOS and Windows and uploads JSON artifacts.
- This is meaningful reproducibility infrastructure for the reference engine, but the current reference input is synthetic. It does not yet demonstrate lineage from real apparatus/sensor raw bytes through calibration and transformation to a published physical result. The extensive TPAC data-lineage specification is a documented target, not proof that this full physical pipeline is implemented.

#### 8. Chronovisor source/witness → analysis → asset/release handoff

- `syncHoshiVault()` fetches the GitHub Contents API listing for Hoshi's `canon/` directory, filters Markdown files, and loads at most 40. It computes a digest over downloaded text and retains filename/title/type/tier/text in in-memory Chronovisor state. It does not pin the fetch to a commit SHA or retain Git blob SHA in the loaded record. Its tier assignment is heuristic; it is not source authentication.
- The Glyph-Chord add-on implements a real `lumen-chronovisor-bridge` BroadcastChannel. It broadcasts a derived audit payload with target, margin, ledger, active lenses and truncated narrative; the digest covers the target/margin/ledger and only the first 1,200 narrative characters. Lumen computes its own digest for the received derived payload. Neither digest authenticates the original historical witness.
- Glyph-Chord's `Plant in Hoshi Almanac` function writes to the `LUMEN_ALMANAC_SEEDS` browser `localStorage` key, which Lumen also reads. This is a real same-origin browser handoff, but it is not a direct write to Hoshi's SQLite garden API. Lumen's separate `/api/command` bridge can write to a locally running Hoshi service.
- Chronovisor's generated entrainment manifest assigns `PROV-*` asset IDs and explicitly marks provenance as requiring a verified primary/scholarly source. The repository currently contains only LICENSE, README, app.js, glyph-chord.js, index.html and lenses.js; no production episode asset directory, release workflow or durable source-linked asset registry was found. Case export does not include the full fetched-anchor inventory.

#### 9. Shared contracts and interoperability

- Four JSON Schemas — `research_mandate.v1`, `research_dossier.v1`, `claim_ledger.v1` and `fource_delta_state.v2` — are byte-identical between `fource-md-kernel/schemas/` and `Lumen/schemas/` (matching Git blob SHAs were verified).
- The ownership and cross-repository conformance documents in fource-md-kernel remain explicitly proposed. Matching schema bytes do not prove canonical ownership or runtime producer/consumer conformance. Lumen's gate/validator implementations are separate code and are not byte-identical to the kernel implementations inspected. Hoshi does not currently consume these shared schema files in the inspected paths; its Almanac/capsule structures are separate.
- LKI PR #22's HOSHI-001 envelope remains a proposal and was not used as the basis for this audit. It must be reconciled with the existing kernel contracts and DSSP model before any adoption decision.

### Pass 1 conclusions

1. The ecosystem has real components for source capture, safe parsing, provenance-aware memory, hashed research records, signed summaries, deterministic replay and export. It does **not** yet have one end-to-end, institution-wide lineage chain.
2. The strongest current preservation surfaces are different in kind: Lumen's browser-local full-text investigation archive; Hoshi's GitHub-committed Almanac JSON/Markdown; Hoshi's SQLite memory/garden database; and TPAC's CI artifact manifests. None alone is a universal source archive.
3. The largest recurring loss occurs at boundaries: parser preview without persistence; original bytes converted to decoded text; source IDs without publisher/message identity; Almanac projections that drop witnesses/capsules; Chronovisor anchor fetches without commit/blob references; and civic handoffs that hash derived summaries rather than original documents.
4. No Reddit/Google Drive/ChatGPT-export ingestion pipeline was found in the inspected repositories. Existing generic ZIP parsing is not equivalent to structured ChatGPT conversation ingestion.
5. The civic harvest path is a concrete blocker: malformed EPA URL construction, ignored `SITE_LIMIT`, and a currently committed pending-fetch compendium mean the civic-ledger currently has no live site rows from this path.
6. The exact-copy kernel/Lumen schemas are valuable existing work, but proposed ownership and conformance status must remain explicit. No new universal envelope or storage architecture is recommended by this pass.

**Pass 1 disposition:** Complete. Preserve the existing implementations and their boundaries. Carry the concrete lineage gaps into Pass 2/3; do not alter production code during the audit.

### Pass 2 — Governance, trust, safety, review and execution enforcement

**Question:** Where are policy and authority actually enforced, and where are they only described, inferred or represented by data fields?

Required comparisons:

1. Charter articles, amendment/adoption/ratification, steward authority and revocation.
2. fource-md-kernel contract ownership, claim ledger, research mandate/dossier gates and conformance framework.
3. DSSP epistemic states, workflow states, evidence relations, contradiction handling, dependency rollback, qualification and stewardship.
4. Lumen ToposGuard, kernel/regulator, pre-inference checks, quarantine, model-provider routing, browser side effects, Hoshi writes and steward review.
5. Hoshi provenance events, review states, verification and promotion transitions.
6. Rune Forge and Hoshi CUC gates, Lumen JavaScript/Python guard, bio-lattice-cuc simulation states and related CUC implementations.
7. Distinguish content safety; source authenticity; witness identity; epistemic support; human review; authorization; execution permission; memory-write permission; canonical promotion.
8. Test non-finite values, malformed identities, forged booleans, replay, stale states, partial failure, provider fallback, network failure, concurrency and revocation.
9. Determine whether tests exercise the real call path or only isolated helpers.

For every gate, record: threat model; trusted inputs; enforcement location; bypass routes; authority source; state transition; audit event; rollback; test coverage; and known failure modes.

**Pass 2 status:** Not yet started as a systematic pass. Preliminary differences and one high-priority Lumen execution-path concern are recorded above.

**Pass 2 report:** To be appended here after execution.

### Pass 3 — Capability map, dependencies, duplication and consolidation options

**Question:** What already exists, what is reusable, what is complementary, what is genuinely duplicated, and what should remain independent?

Required outputs:

1. A capability matrix across all 31 repositories.
2. A dependency and integration graph, including actual API calls, imports, schema copies, GitHub Actions dispatches, data exports and runtime bridges.
3. Contract ownership and version compatibility matrix.
4. Implementation maturity matrix: documentation-only, prototype, tested library, integrated application, CI-verified, deployed/operational, independently validated.
5. CI and test inventory with current run IDs, failing jobs and failure classification.
6. Duplicate/overlapping component register with semantic differences and migration risk.
7. Archived repository lineage and retained historical value.
8. Security, privacy, access, secret management and data-retention boundaries.
9. Unresolved questions, missing evidence and recommended experiments.
10. Options with trade-offs, not a premature single architecture decree.

**Pass 3 status:** Not yet started.

**Pass 3 report:** To be appended here after execution.

---

## 9. Working principles for the audit

1. Inspect implementation, tests, workflow and runtime paths; do not rely on README claims alone.
2. Do not treat a test name as proof that the production path is tested.
3. Do not treat green CI as proof of scientific validity, security, data durability or operational readiness.
4. Do not treat matching schemas or code copies as proof of canonical ownership.
5. Do not treat a score, status string, rune or model-generated statement as human authority or authenticated witness.
6. Keep source, extracted representation, normalized text, model summary and derived claim distinct.
7. Preserve negative results, uncertainty, contradictions and superseded versions.
8. Distinguish local/browser storage from server persistence and institution-wide durable storage.
9. Distinguish simulation state from epistemic state and governance state.
10. Prefer additive, reversible documentation and compatibility tests during the audit. Do not modify production logic merely to make the audit easier.
11. When a claim cannot be verified, mark it unknown and specify the evidence needed.
12. Record the exact commit or PR ref used for findings that may change.

---

## 10. Repository reference and review protocol

At the start of a future session:

1. Read this file first.
2. Check whether its snapshot date and recorded branch/PR references are stale.
3. Fetch the current repository inventory and compare it to the 31-repository snapshot.
4. Check this document's own commit history and open PR state.
5. Continue from the first incomplete audit pass or the user's requested task.
6. Re-audit only affected areas unless new evidence reveals cross-system impact.
7. Update this same document after each completed pass.

When updating the dossier:

- Preserve existing findings and IDs; mark superseded findings rather than silently deleting them.
- Add a date, refs, scope, method, evidence, result, unresolved questions and confidence to each pass.
- Include file paths and exact refs/SHAs where possible.
- Update the repository inventory if repositories are added, removed, renamed or archived.
- Record changes to open PRs, CI, deployments and ownership proposals.
- Separate user-approved decisions from assistant recommendations.
- Do not claim the ecosystem is fully understood merely because all repositories have been listed.

---

## 11. Current overall assessment

The organization already contains substantial, distributed infrastructure for research, archival, provenance, mathematical modeling, scientific qualification, governance, simulations and specialized workbenches. Pass 1 confirms that the assumption LKI must build every capability from scratch is not justified.

The most consequential immediate risks are fragmented lineage, lossy projections between existing stores, missing original-source identity, unpersisted parser output, inconsistent gate semantics, unclear canonical ownership and uncertain boundaries between browser-local, service-local, GitHub-committed, remote-database and CI-artifact persistence. The civic data path also contains a concrete ingestion defect.

The next step is to complete Passes 2 and 3 before deciding whether to extend, connect, standardize or retire anything. No new universal envelope, archive foundation or repository consolidation is recommended by Pass 1.

**Current status:** 31 repositories inventoried; Pass 1 complete; Passes 2–3 incomplete; no ecosystem consolidation decision approved.

---

## 12. Change log

- **0.1.0 — 2026-12-26:** Initial ecosystem master dossier assembled from preliminary organization-wide reconnaissance. Includes 31-repository inventory, existing capability findings, initial risk register, open-work snapshot and the three-pass audit plan.
- **0.2.0 — 2026-12-26:** Completed Pass 1 data-lineage audit. Added nine trace reports, repository commit snapshots, verified ingestion/persistence boundaries, civic-harvest defect, lossy Almanac projections, Chronovisor bridge details, TPAC synthetic-input boundary, Bio-Lattice export boundary, shared-schema comparison and findings ECO-015 through ECO-026.
