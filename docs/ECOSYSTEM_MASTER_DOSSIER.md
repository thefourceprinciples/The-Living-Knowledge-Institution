# LKI Ecosystem Master Dossier

**Document ID:** LKI-ECOSYSTEM-MASTER-DOSSIER-001  
**Version:** 0.4.0  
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

The 32-rune glyph/name table is present in Lumen, Hoshi Engine and Rune Forge, but the implementations are not semantically interchangeable.

- Lumen JavaScript ToposGuard treats D >= 0.150 as halted. Hoshi and Rune Forge use D > 0.150. Lumen's separate Almanac planting check also uses > 0.150, creating an internal boundary inconsistency with the JavaScript state evaluator.
- Lumen's JavaScript and Python guard paths explicitly reject non-finite vital values and record an overflow/fallback. Hoshi and Rune Forge use Python max/min clamping without an explicit finite check. In the inspected expression max(0.0, min(1.0, float("nan"))), NaN evaluates to 1.0 in Python, which can become an optimistic maximum score rather than a rejected input.
- The darkness formulas differ. Lumen JavaScript uses O/E/H/X, lambda, interface mismatch and text penalties; Hoshi uses coherence, constraint, contamination and ambiguity; Rune Forge uses its own C-based expression and fixed offset. A shared threshold number does not make the gates equivalent.
- Hoshi emits HARMONIA_WITNESS_LOCKED when coherence and constraint scores exceed thresholds; the inspected function does not require a source witness or reviewer identity for that status.
- Rune Forge's direct compile_rune_envelope tool accepts witness_locked as a caller-supplied boolean. Its evaluator also derives a witness-locked state from caller-supplied O >= 0.99, not an authenticated witness record.
- Rune Forge's seal_almanac_capsule function creates a SHA-256 content digest; it does not create a cryptographic signer signature. This differs from Hoshi's Ed25519 capsule authentication.
- Lumen's resolveRuneControlEnvelope labels any nonempty attachedContext as a TIER-A LOCK and allows Almanac writes, without checking that the attachment is an authenticated primary witness. Other Lumen code correctly labels attached material as SYNTHESIS_DERIVED or prospective, so the Tier-A control wording is stronger than the demonstrated provenance.

**Interpretation:** Treat CUC scores as implementation-specific diagnostics until normative semantics, finite-value behavior, threshold boundaries, trusted inputs and conformance fixtures are agreed. A score, rune signature or digest is not witness identity, source authenticity or human authorization.

### 4.10 Lumen quarantine and action-boundary concerns

Pass 2 traced both the Python kernel service and the browser workbench. They are distinct execution paths.

**Python kernel path:** Lumen's FastAPI /cycle endpoint constructs a LumenKernel and calls kernel.step(). The kernel validates the ledger, runs the regulator and audit checks, and halts before invoking cognitive_fn when inputs or history fail validation. Tests cover NaN/infinite vital values, malformed constraints and a corrupted ledger chain, asserting that the cognitive callback is not called. This is meaningful fail-closed behavior on this endpoint.

**Browser workbench path:** app.js queryModel() calls provider APIs directly (Gemini, Ollama, Groq, OpenRouter and open-core fallback). lumen_addons.js wraps queryModel() with resolveRuneControlEnvelope(), but that wrapper evaluates the state-level D(t) gate; it does not consume the I_V / allowExecution / allowMemoryWrite verdict returned by ToposGuard.inspectPayload(). Therefore an input classified QUARANTINED_VIRION by the interface guard can still reach a provider if the separate D(t) gate does not halt. The wrapper is a real guard, but it is not enforcement of the advertised zero-throughput quarantine state.

**Observed side-effect ordering:** sendMessage() processes the push repo command before its promptQuarantined checks. pushToGardenRepo() is separately wrapped by a D(t)-based allow_almanac_write check, not the prompt's I_V verdict. Thus a quarantined prompt can still reach a GitHub write when D(t) is otherwise admissible. Queue and recognized Garden commands have local promptQuarantined checks, but those checks do not cover every action.

**Attached-source reset path:** A quarantined file is represented in attachedFullText / attachedContext with a quarantine capsule and attachedQuarantined flag. The normal model wrapper blocks while the flag remains active because it contributes a Merkstave fault. However resetToposBridge() clears attachedContext, attachedHash and attachedQuarantined but does not clear attachedFullText. sendMessage() can later call selectRelevantContext() on that retained full text after the flag is cleared. This is a concrete stale-quarantine-state concern; a dedicated runtime reproduction is still required.

**OCP limitation:** runOcpDryRun() promotes a quarantined capsule using entropy comparison and keyword/protected-key regular expressions. It does not authenticate source origin, establish semantic safety, or prove that a prompt is inert. It should be treated as a heuristic screening function, not a security sandbox or independent review.

**Test coverage:** Lumen's Python kernel tests exercise the real kernel callback boundary. The browser security suite contains useful static-source checks for bridge inspection, source provenance, backups, and DOM safety, but no test was found that drives a QUARANTINED_VIRION prompt through sendMessage(), push repo, the provider wrapper, or resetToposBridge() and asserts every side effect is blocked. Existing browser E2E tests do not cover these quarantine execution cases.

**Status:** Critical enforcement gap established by source-path inspection; runtime reproduction and remediation remain pending. Do not equate the Python kernel's fail-closed tests with coverage of the separate browser workbench.

### 4.11 Hoshi service authority and local-browser trust boundary

- Hoshi's Flask service binds to 127.0.0.1, which limits direct network exposure. However, TRUSTED_ORIGINS includes the organization's GitHub Pages origin and the opaque origin "null".
- /api/command accepts POST JSON and calls engine_step() without bearer-token or caller-identity authentication. The route can reach memory and Garden operations. CORS is a browser response policy, not authentication.
- The loopback binding reduces exposure, but a script executing under the allowlisted GitHub Pages origin can make browser requests to the user's local Hoshi service. This is a local-browser trust-boundary risk, not evidence of a publicly internet-exposed Flask service.
- /api/files/parse has a bearer-token check when configured and otherwise restricts use to loopback. /api/capsule/import is different: it requires a capsule signed by a key in the configured Ed25519 trust registry and rejects unsigned/untrusted/tampered capsules.
- Hoshi's memory review function is a database primitive whose docstring explicitly says it does not authenticate its caller. The actor field is a supplied string. No HTTP review endpoint or review-event API was found; /api/memories returns current memory records, not the review/provenance event stream.

### 4.12 Charter, kernel validators and DSSP implementation boundaries

- The Charter of Autonomous Stewardship v0.2 explicitly labels itself proposed language for deliberation. The inspected charter repository has no completed ratification record; its PROVENANCE.md is effectively empty. It is a substantial normative draft, not an adopted executable authority registry.
- fource-md-kernel's research-mandate gate validates expiry, revocation input, distinct role labels, read-only allowlists, resource limits, release conditions and self-release separation. The authority records are input objects with IDs and role/type strings; the validator does not itself authenticate the human identity behind those IDs or verify a cryptographic mandate signature. Its revoked flag and explicit clock are caller-supplied inputs.
- The research-dossier gate checks review references, review scope, pass status, membership in a caller-supplied trusted-reviewer set and exclusion from a caller-supplied prohibited set. Its own documentation states that this does not establish the legitimacy of the registry. These are valuable pure validators, not a complete identity, credential, revocation or authorization service.
- Lumen's visual steward review module similarly validates structure, target digest and actor_id text while explicitly leaving actor identity to an external authority.
- Hoshi's Ed25519 capsule verification establishes that a trusted key signed a capsule and that its content has not been tampered with. It does not establish that the capsule's claims are true, that the signer has epistemic authority, or that the import should be promoted beyond a seed.
- DSSP specifies typed claims/evidence/reviews/decisions, separate epistemic and workflow states, contradiction relations, dependency rollback, scientific gates and stewardship qualification. The inspected repository does not yet contain the complete executable claim/gate/event-sourcing engine described in the documents; its executable source and tests primarily implement numerical darkness/simulation and AI-memory benchmark functions. One CI workflow runs only test_darkness_core.py; a second workflow runs the full pytest suite, which still does not instantiate the full documented gate engine.
- bio-lattice-cuc Q1-Q5 states are simulation-specific lifecycle states. They must not be interpreted as LKI review, human authorization or scientific claim-promotion states.

### 4.13 LKI knowledge-envelope baseline update

LKI PR #22, HOSHI-001, is now merged into main at merge commit 60d121ccfc34705d3f01ef9d31c69842f00a5068b774af97500cffde97a86769. The merged PR adds one file, schemas/knowledge-envelope.v1.schema.json. It is now part of the LKI repository baseline.

The merged schema describes a source-neutral envelope for record identity, type, lifecycle, provenance, classification, relationships and a generic payload. Its own description explicitly says type-specific payload schemas must be added before production ingestion. No fixture suite or payload-specific validator was added by the one-file PR. The envelope also does not itself authenticate origin authors, reviewers or lifecycle transitions; fields such as origin_author and lifecycle.status are descriptive data.

This merge is a repository state change, not evidence that the envelope has been reconciled with fource-md-kernel's proposed ownership contracts or DSSP's richer typed objects and state machines. Treat it as an existing LKI schema baseline to evaluate in Pass 3, not as proof of cross-ecosystem canonical ownership or a complete institutional governance model.

### 4.14 Pass 2 conclusions

1. Strong fail-closed components exist, especially Lumen's Python kernel, fource-md-kernel's mandate/dossier validators, Hoshi's signed-capsule verifier and DSSP's documented gate logic.
2. Enforcement is fragmented. The browser Lumen workbench, Python Lumen kernel, Hoshi local service and pure contract validators have different trust and action boundaries.
3. The most important immediate technical concern is that Lumen's I_V quarantine verdict is not enforced at every provider and side-effect boundary. A UI warning or local command check is not a universal execution gate.
4. Hoshi's review model records review history but does not authenticate the actor or expose a complete steward-review API. Its local command API also relies on a browser-origin trust boundary rather than caller authentication.
5. CUC/rune scores, signatures and witness labels are not consistent across implementations and do not independently establish witness identity, source authenticity or human authority.
6. DSSP and the Charter contribute substantial normative design, but must not be mistaken for fully implemented, ratified institutional governance.
7. The HOSHI-001 envelope has been merged into LKI main, but remains incomplete without type-specific payload validation and reconciliation with existing contracts.
8. No production code or governance contracts were changed by this audit. The next pass should map the ecosystem-wide capabilities and dependencies before recommending any remediation or consolidation.

**Pass 2 disposition:** Complete as a source/test/workflow audit. Several high-priority findings require dedicated runtime reproduction and should remain open; completion of this audit does not mean the controls are secure or fixed.



### 4.15 Pass 3 capability and maturity map — all 31 repositories

**Method and confidence:** On 2026-12-26/27, checked repository metadata, default branch, archived flag, latest commit, root contents and recursive Git tree for all 31 repositories. Inspected selected READMEs, source, schemas, tests and workflows where present. Maturity labels describe evidence observed, not a quality ranking: *integrated/CI-tested*, *prototype/CI-tested*, *application/deployment-only*, *specification/research record*, or *minimal/dormant*. A passing software test does not establish scientific validity; a Pages deployment does not establish behavioral testing.

| Repository | Capability evidenced | Maturity / key limitation | Main SHA |
|---|---|---|---|
| `Clavicula-Lumenosi-` | Standalone symbolic/ledger browser model and historical-framework visualization. | HTML/JS application; Node workflows, no test directory. README explicitly bounds historical/supernatural claims. | `4e84924b20e1` |
| `clavis-harmonica` | Harmonic/material coherence research, stoichiometric parser and falsifier suite. | Python package, falsifier test and passing CI; physical/material validity remains separate. | `66496581b89e` |
| `coherence-under-constraint` | CUC v0.2 research framework, core, experiments and simulations. | Python source, one main test module and two workflows; latest main validation passed. | `78b64beed18e` |
| `fource-md-kernel` | Shared schemas, Fource algebra, mandate/dossier gates, conformance fixtures and CAD contracts. | Python library with multiple focused tests/fixtures; latest main CI passed. Contract ownership remains proposed. | `3b9fcb5551a7` |
| `Divination-Atlas` | No substantive capability established. | Default tree contains only `.gitkeep`; no README, tests, workflow or executable artifact. | `8819130ce158` |
| `cuc-habitat` | Stateful synthetic world and agent benchmark for CUC behavior. | Python CLI, studies/results and two test modules; latest CI passed. Benchmark is not consciousness evidence. | `ade9f44e1308` |
| `stewarded-stochastic-intelligence` | Probabilistic proposal, claim DAG, retrieval, validation, action gate and domain adapters. | Shared `ssi_core`, four adapters and six test modules; latest CI passed. External identity/authority services remain outside its demonstrated boundary. | `30eff0c7e48a` |
| `Lumen` | Browser research workbench, Python API/kernel, provider orchestration, local archive, ToposGuard, steward and CAD interfaces. | Largest active app; six workflows and extensive Python/JS/E2E tests. Core CI and gatekeep passed; heartbeat failed. Browser/Python enforcement differs (Pass 2). | `391a4272d2de` |
| `hoshi-engine` | Local-first Flask/SQLite archive, ingestion/harvest, Almanac, memory, civic research and signed capsules. | Python service, four workflows, seven test modules; latest sweep and Pages passed. Local caller/review authority gaps remain. | `f7b7bc050ac6` |
| `hte-resonance-observatory` | Materials/metrology workbench, MDS/LOOCV research, Python atlas and TPAC replay/reproducibility. | Browser/Python app, two workflows and ten test modules; latest rigor CI and Pages passed. TPAC reference input is synthetic. | `e6359ab8d1b0` |
| `darkness-functional` | Darkness Functional numerical core and DSSP specifications/research. | Python source and two test modules; latest workflows passed. Full documented DSSP claim/gate engine not found in inspected source. | `d00360fb1856` |
| `The-Living-Knowledge-Institution` | Institutional architecture, CUCFS v2.1 Rust storage prototype, knowledge-envelope schema and audit dossier. | Rust implementation with smoke/round-trip tests; current ingest/parse workflow passed. Envelope is generic, not payload-complete. | `a9d9bf425d7c` |
| `fource-cuc-core` | Python Fource algebra/CUC core and `.cuc` CLI example. | Package, one test module and multi-version Python CI; latest main CI passed. | `20e68103f0b7` |
| `bio-lattice-cuc` | Coupled bioelectric/epigenetic tissue simulation, P2P BroadcastChannel and SHA-256 capsule functions. | TypeScript/Vite app and deploy workflow; no separate tests directory or behavioral test workflow found. Deployed prototype, not independently biophysically validated. | `b8a1c0296b0b` |
| `rune-forge` | 32-rune CUC gate compiler and MCP server/capsule tool. | Small Python implementation and Docker/MCP metadata; no tests or CI found. Prototype; witness and gate semantics diverge (Pass 2). | `4dd9d8019267` |
| `.github` | Organization profile and shared GitHub metadata. | Small configuration/content repository; no application or tests. | `28cb643f00cb` |
| `charter-of-autonomous-stewardship` | Charter, governance proposals, provenance and adoption records. | Extensive documents; no executable tests/workflows. Charter v0.2 remains proposed; no ratification evidence found. | `df77a7ddfeca` |
| `Chronovisor` | Browser historical-analysis/episode interface with Hoshi source fetch and Lumen BroadcastChannel bridge. | Six-file JS/browser app; no tests/workflow. Source pinning and production release pipeline incomplete. | `2c0c98943e59` |
| `fource-a-coherence-math` | Constrained algebra, sheaf/tropical methods, simulations, curriculum and research papers. | Python package, thirteen test modules and five workflows. Latest main CI failed in pytest; Pages deployment passed. | `8eb600529495` |
| `fource-script-gates` | Browser script/glyph gate packs and shared JavaScript core. | Small static/browser codebase; no tests/workflow. | `b6a2e6ef9d12` |
| `fource-a-observatory` | Browser observatory and Python/JSON research packs. | Small HTML/Python artifact; no tests/CI. | `72ccb76a8f07` |
| `civic-ledger` | Browser civic/jurisdiction interface consuming Hoshi public artifacts. | Five-file JS app; no tests/CI. Current producer path has no live site rows (ECO-024/025). | `537e396a6044` |
| `bio-lattice` | Standalone browser Bio-Lattice interface. | Five-file HTML/JS/CSS app; no tests/CI. Distinct from newer `bio-lattice-cuc` simulation. | `8503731a4a2c` |
| `aero-scale-diag` | Python/browser CFD scale-redistribution diagnostic and benchmark. | Python module, one test module and CI; Pages passed, latest CI failed. Independent physical validation remains open. | `59ad074b9e50` |
| `nonsofic-obstruction-lab-` | Reproducibility-first mathematical proof investigation and Lean/certificate lineage. | Staged research directories and one reproduction workflow; no conventional tests directory and no run observed. No new theorem claimed. | `4cc76c2b2c4e` |
| `oracle-astrolabe` | Minimal browser astrolabe interface. | Four-file static artifact; no tests/workflow. | `bdf4539e778b` |
| `UFT-Astronomical-Clock` | Single-page astronomical clock artifact. | Two tracked files, no tests/workflow; last commit 2025-11-25. Minimal/dormant. | `ed8a0a2bfa77` |
| `Entropic-Boundary-Cosmology` | EBC-SIM-001 classical toy simulator and manuscript/research scaffold. | Python/browser simulation and one test module; latest Python 3.10/3.11/3.12 test matrix failed. | `da7b1a0fa761` |
| `Hoshi` (archived) | Earlier Hoshi predecessor documentation and lineage. | GitHub reports archived; current tree is README/docs. Historical artifact, not active service. | `7f622eaa226a` |
| `hte-triple-engine` (archived) | Earlier HTE browser engine and documentation. | GitHub reports archived; static HTML/JS/docs, no tests/workflows. Historical HTE lineage. | `c5e4d471483d` |
| `cad01-aperture-observatory` | CAD, firmware, telemetry, simulation and K-Score pipeline for a benchtop testbed. | Python/CAD/firmware tree, one test module and CI; verification and Pages passed. Physical calibration remains separate. | `ecc0e6307f82` |

**Capability-map result:** these 31 repositories fall into at least six different classes: shared libraries/contracts; integrated applications/services; scientific/mathematical research engines; simulation/benchmark environments; specialized static workbenches; and historical/specification archives. They are not 31 interchangeable modules.

### 4.16 Dependency and integration graph

| Source | Destination | Observed mechanism | Boundary / limitation |
|---|---|---|---|
| Lumen | Hoshi Engine | Browser/API calls to local Hoshi service; Almanac/memory retrieval; command/write bridge. | Browser archive, loopback service and Hoshi DB are separate stores; caller/review limitations in ECO-032/033. |
| Lumen | Model providers | JavaScript provider routing and Python service integrations. | Browser and Python kernel have different enforcement boundaries (ECO-027/031). |
| Lumen ↔ fource-md-kernel | Four byte-identical JSON Schema files. | Matching bytes do not prove canonical owner or runtime semantic parity. |
| Lumen ↔ Hoshi Engine | Identical `file_ingest.py` parser blob. | Extraction/preview only; no durable upload persistence. |
| Hoshi Engine | HTE Observatory | HTE workbench reads Hoshi-published OpenAlex/Almanac candidate artifacts. | GitHub artifact projection, not a live authenticated DB query or commit-pinned source stream. |
| Hoshi Engine | Chronovisor | Chronovisor fetches up to 40 Markdown files from Hoshi `canon/` via GitHub Contents API. | Not pinned to commit/blob SHA; tier assignment is heuristic. |
| Chronovisor | Lumen | Same-origin BroadcastChannel derived audit payload and browser localStorage seed handoff. | Derived/truncated data; localStorage handoff is not a direct Hoshi SQLite write or witness authentication. |
| Hoshi Engine | civic-ledger | Public GitHub jurisdiction JSON and civic compendium consumed by browser app. | Current compendium is a pending-fetch placeholder; malformed EPA URL prevents live site rows. |
| fource-a-coherence-math | bio-lattice-cuc | Explicit foundational-math relationship and linked workbench. | Linkage does not prove the browser app imports/version-pins the Python package. |
| bio-lattice-cuc | Other browser tabs | BroadcastChannel multi-sheet coupling. | Same-origin coordination, not durable distributed storage or authenticated peer networking. |
| HTE Observatory | fource-md-kernel | SHA/provenance exports and shared research/contract references. | No complete kernel-mediated validation path established. |
| Lumen | CAD/hardware research | CAD spec contract, bridge and workbench modules; related CAD01 repository. | No end-to-end Lumen-to-CAD01 physical actuation/measurement loop verified. |
| LKI | CUCFS storage | Rust CUCFS v2.1 implementation, round-trip/smoke tests and ingest/parse workflow. | Storage prototype is distinct from JSON envelope and other repositories' stores. |
| SSI | Domain adapters | Four adapters share `ssi_core` proposal/claim/retrieval/validation/action-gate engine. | No production integration into Lumen/Hoshi or shared durable LKI store found. |
| HTE Observatory | TPAC | TPAC engine, manifest, replay and CI artifacts internal to the observatory repository. | Reference input is synthetic, not instrument raw data. |

**Graph result:** the strongest observed runtime spine is Lumen ↔ Hoshi plus one-way artifact and browser bridges. Most other edges are GitHub-published artifacts, schema copies, browser-local messages or documented links. No end-to-end institutional ingestion → typed record → evidence/review → decision → durable archive → export chain spans the ecosystem.

### 4.17 Contract ownership and compatibility matrix

| Contract/concept | Current location(s) | Observed status | Compatibility |
|---|---|---|---|
| `research_mandate.v1`, `research_dossier.v1`, `claim_ledger.v1`, `fource_delta_state.v2` | fource-md-kernel and Lumen schemas | Four files byte-identical; kernel has fixtures/validators. | Kernel ownership proposed, not ratified; Lumen runtime parity not established. |
| `knowledge-envelope.v1` | LKI `schemas/` | Merged HOSHI-001 generic envelope. | LKI baseline, but no type-specific payload schemas/fixtures or cross-repo adoption. |
| DSSP typed claim/evidence/review/decision model | darkness-functional docs | Rich normative model; complete executable engine not found. | Do not equate specification with deployed validator/service. |
| Hoshi Almanac/garden/capsule | Hoshi JSON, SQLite, Turso and Ed25519 code | Multiple record shapes/projections. | Not interchangeable with LKI envelope or kernel ledger; field loss and digest-scope differences in Pass 1. |
| SSI claim-state DAG | SSI `ssi_core/` | Executable internal ledger and adapters with tests. | Similar purpose to DSSP/kernel but independent object/state semantics; no conformance proof. |
| CUC/rune state and gate | Lumen, Hoshi, Rune Forge, CUC core, CUC Habitat, Bio-Lattice CUC and related apps | Repeated vocabulary and code with divergent formulas, thresholds, NaN handling and witness semantics. | No single normative executable contract or cross-implementation conformance suite. |
| TPAC event/manifest | HTE Observatory `TPAC/` | Specific replay/manifest schemas and tests. | Strong internal reproducibility contract; physical-source lineage separate. |
| CAD part/spec | Lumen CAD contract, kernel CAD bridge, CAD01 artifacts | Specialized CAD constraints and generator/test code. | Cross-repo compatibility should be verified before selecting a canonical representation. |

**Ownership result:** no ecosystem-wide canonical owner can be declared from current evidence. Potential roles (not adopted decisions): fource-md-kernel for shared validators/contracts; LKI for institutional record envelope/storage direction; DSSP/SSI for richer epistemic workflows; Hoshi for local-first source/memory service; Lumen for user-facing orchestration. These roles overlap and require steward review.

### 4.18 CI, tests and operational maturity snapshot

Recursive default-branch tree inspection found workflow files in **17 repositories**. Recent Actions runs checked:

| Repository | Run IDs / result | Interpretation |
|---|---|---|
| Lumen | Core CI `52007620007` and Gatekeep `52012981952` passed; Heartbeat `52053056163` failed at “Execute Lumen Heartbeat Cycle”. | Failure cause not classified; inspect logs before inferring the failing invariant. |
| Hoshi Engine | Autonomous sweep `52026355702` and Pages `52026417066` passed. | Does not cure local API authority or source-lineage gaps. |
| fource-md-kernel | CI `51890306713` passed. | Current main contract/conformance CI green. |
| coherence-under-constraint | Main validation `49057434804` passed. | Research tests green at inspected commit. |
| HTE Observatory | Rigor CI `49955594347` and Pages `49955591680` passed. | Reproducibility suite green; TPAC reference input still synthetic. |
| darkness-functional | CI `46106824858` passed. | Tested numerical scope only, not full DSSP runtime. |
| fource-a-coherence-math | CI `51503723157` failed in pytest; Pages passed. | Current main CI red. |
| CUC Habitat | Python CI `46102525505` passed. | Benchmark suite green; scientific interpretation remains bounded. |
| clavis-harmonica | Falsifier CI `44971791715` passed. | Falsifier tests green. |
| SSI | Core/workbench CI `50684964640` passed. | Adapter/core tests green. |
| aero-scale-diag | CI `49058918093` failed; Pages passed. | Failure job detail not returned in summary; root cause unclassified. |
| CAD01 | Verification `46091448582` and Pages `46091447967` passed. | Software tests do not establish apparatus calibration. |
| Entropic Boundary Cosmology | EBC-SIM-001 `29026545133` failed across Python 3.10/3.11/3.12. | Current CI red. |
| LKI | CUCFS checks `52056750351` passed. | Current Rust volume-operation checks green. |
| bio-lattice-cuc | Pages deploy `50696264080` passed. | Deployment only; no behavioral test workflow found. |
| fource-cuc-core | Python CI `46091245362` and Pages `46091244540` passed. | Multi-version Python test workflow green. |
| nonsofic-obstruction-lab- | Reproduction workflow exists; no run returned in Actions query. | Workflow existence is not proof of completed reproduction. |

Several small/static apps have no test/workflow files in their default-branch trees. Green Pages deployment is not behavioral correctness. Failure causes for Lumen heartbeat, fource-a-coherence-math, aero-scale-diag and EBC remain unclassified here beyond the observed failing step/job.

### 4.19 Duplication, overlap and migration-risk register

| Overlap | Repositories | Risk / interpretation |
|---|---|---|
| Shared schema copies | fource-md-kernel, Lumen | Four files match now; drift risk without release/conformance policy. |
| File parser copy | Lumen, Hoshi Engine | Identical parser; moderate maintenance risk, no durable persistence and distinct auth contexts. |
| 32-rune/CUC gates | Lumen, Hoshi, Rune Forge, CUC core, CUC Habitat, Bio-Lattice CUC and related apps | High semantic risk: threshold, formula, NaN and witness differences. Do not unify by textual replacement. |
| Epistemic ledgers | SSI, DSSP, kernel, LKI envelope, Hoshi memory/review, Lumen review | High migration risk: different objects, states and authority assumptions. |
| Almanac projections | Hoshi JSON, SQLite garden, Turso, signed capsules, Lumen consumer | High lineage risk: dropped witnesses/status/synthesis and differing digest scopes. |
| Bio-Lattice family | bio-lattice, bio-lattice-cuc, fource-a-coherence-math | Related subject matter, but not proven duplicate implementations; preserve distinct lineage. |
| HTE family | clavis-harmonica, HTE Observatory, archived hte-triple-engine, fource-a-observatory | Historical/scientific overlap; no evidence supports collapsing into one repo. |
| Browser symbolic workbenches | Clavicula, fource-script-gates, fource-a-observatory, Oracle Astrolabe, UFT clock, Chronovisor | Similar delivery format does not mean duplicate capability. |
| Civic producer/consumer | Hoshi Engine, civic-ledger | Complementary split, but producer currently emits no live site rows. |
| Historical Hoshi | archived Hoshi, active hoshi-engine | Preserve predecessor history; not two active services. |

**Duplication result:** the most consequential duplication is repeated *governance semantics* (CUC gates, witness status, claim lifecycle, source authenticity and review authority), not repeated HTML. Shared parser/schema copies are narrower maintenance concerns.

### 4.20 Archived lineage, security, privacy and persistence boundaries

- GitHub reports exactly two archived repositories in the inventory: `Hoshi` and `hte-triple-engine`. Both remain readable historical artifacts. Active successors are `hoshi-engine` and `hte-resonance-observatory`; completeness of migration should not be inferred from names alone.
- Persistence is distributed across browser IndexedDB/localStorage, local Hoshi SQLite, GitHub-committed JSON/Markdown, optional Turso writes, GitHub Actions artifacts, static Pages deployments and user-managed external archives. These have different durability, privacy, backup, deletion and access properties.
- Lumen archive/checkpoints are browser-profile-local unless exported. Hoshi SQLite is local to the service host. GitHub repository files and artifacts are remote and may be public. Turso is a separate cloud write target; no corresponding Hoshi read path was found.
- Actions success proves only that configured workflow steps passed with runner inputs. It does not prove long-running local services, provider credentials, scheduled harvests, cloud DBs or backups are healthy.
- Hoshi's loopback API and allowlisted origins create a local-browser trust boundary (ECO-032); its review actor fields are not authenticated by the DB primitive (ECO-033). Lumen browser quarantine enforcement gaps remain open (ECO-027–029).
- Lumen has provider credential/configuration surfaces and repository-write capabilities. This pass did not perform a secrets scan or inspect secret values. Secrets management, token scopes and provider retention policies remain unresolved operational review items.
- No institution-wide data classification, retention/deletion schedule, multi-steward access model, disaster-recovery drill or verified backup-restore exercise was established. Individual export/backup features do not amount to a unified continuity policy.

### 4.21 Pass 3 conclusions and options

1. The ecosystem already contains reusable libraries, research engines, archival services, interfaces, simulators and reproducibility infrastructure; LKI need not rebuild every capability.
2. The strongest reusable foundations evidenced are fource-md-kernel (schemas/validators/conformance), SSI (claim DAG/adapters), Hoshi (local-first service), Lumen (research interface/orchestration), HTE/TPAC (replay/reproducibility) and CUC/math libraries. Each has distinct limitations; none alone is the LKI.
3. The closest practical integration spine is Lumen ↔ Hoshi, but trust, provenance, persistence and review boundaries need remediation and end-to-end tests before it can be treated as institutional infrastructure.
4. LKI CUCFS and the generic knowledge envelope are separate foundations. The envelope needs typed payload schemas, fixtures, validators and explicit identity/authority semantics; CUCFS needs a documented mapping to records and recovery.
5. The biggest cross-repository risk is semantic duplication. Compatibility/conformance tests and adapters are safer to investigate than a mass rewrite.
6. Independent research tracks (nonsofic reproduction, EBC, HTE/materials, aero diagnostics, CAD01 and clavis harmonica) should not be folded into institutional infrastructure merely because they share framework vocabulary.
7. The archived repositories retain historical value. No evidence supports deleting or rewriting their histories.
8. CI is mixed: core workflows pass, while Lumen heartbeat, fource-a-coherence-math, aero-scale-diag and EBC show failures. Some failure causes remain unclassified.
9. Institution-wide privacy, retention, access, backup and recovery operations remain unverified.
10. No consolidation, archival, deletion, renaming, schema replacement or canonical-owner decision is approved.

**Options for steward consideration, not decisions:**
- **A — Preserve and connect:** keep repositories independent; add explicit versioned adapters and source-linked exports. Lowest migration risk, but preserves semantic duplication and integration complexity.
- **B — Compatibility/conformance first:** define test vectors and adapters for knowledge envelope, claims/evidence, CUC gates, provenance and review before selecting owners. Moderate effort; strongest evidence-based interoperability path.
- **C — Selective consolidation later:** only after runtime reproductions and steward review, consolidate narrowly proven duplicates while retaining independent research histories. Highest migration/governance burden; consider last.

**Pass 3 disposition:** Complete as a repository-wide capability/dependency/CI snapshot. Runtime, operational, secrets, backup, recovery and physical-science validation remain separate follow-up work.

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
| The-Living-Knowledge-Institution | PR #22, “HOSHI-001: establish canonical knowledge record envelope” | Merged into main at 60d121c. Adds one generic envelope schema; type-specific payload validation and cross-repository ownership remain unresolved. |
| charter-of-autonomous-stewardship | PR #10, Stage 1 source inventory | Open review work preserving charter sources and unresolved adoption questions. |
| Chronovisor | PR #1, production machine work | Open at time checked; includes production manifest/episode artifacts. |
| nonsofic-obstruction-lab- | PR #6, proof dependency/error work | Open at time checked; inspect proof dependency and error-budget changes. |

The organization-wide open PR count was observed as five in the preceding audit snapshot. The remaining PR was not fully characterized in this dossier and must be enumerated during the next refresh.

### 6.1 HOSHI-001 PR #22 — merged baseline, reconciliation still required

PR #22 is now merged into main at commit 60d121ccfc34705d3f01ef9d31c69842f00a5068b774af97500cffde97a86769. The merged change adds one file, schemas/knowledge-envelope.v1.schema.json.

The schema is a useful source-neutral envelope for record identity, type, lifecycle, provenance, classification and relationships. Its own description states that type-specific payload schemas must be added before production ingestion. The merged PR did not add payload schemas, fixtures or a runtime validator. It also does not itself authenticate origin authors, reviewers or lifecycle transitions.

Treat this as the current LKI repository baseline. Do not infer from the merge that it is already the canonical cross-repository contract: fource-md-kernel's ownership register remains proposed, and DSSP contains a richer typed scientific/stewardship model. Reconcile those before building production ingestion around the envelope.

---

## 7. Audit findings register

| ID | Finding | Priority | Evidence status | Next action |
|---|---|---|---|---|
| ECO-001 | fource-md-kernel already has proposed canonical ownership and cross-repo conformance framework. | Critical to schema/architecture decisions | Verified documents | Reconcile before adopting any new shared envelope. |
| ECO-002 | DSSP has a richer typed scientific/stewardship model than the initial LKI envelope proposal. | Critical to knowledge-model design | Verified specification; execution coverage incomplete | Map objects, relations, state semantics and schemas. |
| ECO-003 | Lumen has a browser-local source archive and research desk; source identity, checkpoint, restore and backup paths are now traced. | High | Verified code paths | Pass 1 complete; assess shared archive options only after Pass 2/3. |
| ECO-004 | Hoshi Engine has SQLite memory/provenance and Almanac persistence, but its upload parser is explicitly non-persistent and several downstream projections are lossy. | High | Verified code and tests | Preserve this distinction in any future ingestion design; audit authorization in Pass 2. |
| ECO-005 | CUC/rune gate semantics differ across Lumen, Hoshi and Rune Forge in formula, finite-value handling, threshold boundary and witness semantics. | Critical | Verified source and test comparison | Define normative behavior and adversarial cross-language conformance tests. |
| ECO-006 | Lumen's I_V quarantine verdict is not enforced by the browser queryModel wrapper or every side-effect boundary; quarantined prompts may still reach providers or GitHub writes when D(t) is otherwise admissible. | Critical security concern | Verified call-path inspection; runtime reproduction pending | Add end-to-end tests for prompt/file quarantine, provider calls, GitHub writes and reset behavior before remediation.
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
| ECO-018 | Hoshi memory review actor identity is not authenticated by the database primitive, and no HTTP review/event API was found; Lumen's memory consumer omits provenance/review history. | High | Verified source and route inventory | Design a separately authenticated review service only after Pass 3. |
| ECO-019 | Chronovisor's real BroadcastChannel bridge carries derived/truncated audit payloads; its Hoshi Almanac handoff is browser localStorage, not Hoshi SQLite. | Medium/high | Verified source paths | Preserve the distinction between browser handoff, service write and original-source provenance. |
| ECO-020 | Chronovisor's Hoshi anchor sync is bounded to 40 Markdown files without commit/blob pinning; its generated asset manifest has placeholder source requirements and no repository release pipeline was found. | High | Verified repository tree and source | Treat source tiers and generated PROV IDs as provisional until linked to source assets. |
| ECO-021 | Bio-Lattice records API metadata and candidate/exact matching in a client-side monograph but does not establish durable raw provider-response preservation. | Medium/high | Verified source inspection | Evaluate versioned provider snapshots and persistent source records in Pass 3. |
| ECO-022 | TPAC's reference manifest/replay pipeline is CI-backed, but its inspected reference run uses synthetic fixed input rather than raw physical measurement lineage. | Medium/high | Verified source and workflow | Keep software reproducibility separate from physical validation. |
| ECO-023 | Kernel/Lumen shared schemas are byte-identical, but ownership/conformance remain proposed and gate implementations differ; Hoshi uses separate structures. | Critical to contract decisions | Verified blob SHAs and source comparison | Reconcile against the now-merged LKI envelope in Pass 3. |
| ECO-024 | Hoshi civic harvester's EPA URL is malformed, the configured site-limit input is unused, and the current committed compendium contains only a pending-fetch placeholder. | Critical | Verified source and committed artifact | Repair and test only after audit; do not rely on current civic site rows. |
| ECO-025 | Civic-ledger reads static Hoshi GitHub artifacts and manual pasted text; it does not preserve the original pasted record or its page/line/source identity. | High | Verified source path | Define source-level provenance and exact location capture as a future requirement. |
| ECO-026 | No native Reddit or Google Drive ingestion connector or ChatGPT conversation-export normalizer was found in the inspected repository trees/code searches. | High | Bounded negative finding | Recheck if new connector code or external integration is introduced. |
| ECO-027 | Lumen's browser queryModel wrapper enforces state-level D(t) but does not consume ToposGuard.inspectPayload() I_V / allowExecution verdicts; prompt quarantine is therefore not a universal model-execution boundary. | Critical | Verified call-path inspection; runtime test absent | Add central execution gate and end-to-end tests before relying on quarantine. |
| ECO-028 | Lumen handles push repo before prompt-quarantine checks, and the repository-write wrapper checks D(t)/allow_almanac_write rather than the prompt's I_V verdict. | Critical | Verified call-path inspection | Test and enforce quarantine at every write/dispatch boundary. |
| ECO-029 | Lumen resetToposBridge clears attachedContext/hash/quarantine flag but leaves attachedFullText; a later sendMessage can retrieve that stale content after the flag is cleared. | High | Verified source path; runtime reproduction pending | Clear or re-quarantine all representations and test reset/reload paths. |
| ECO-030 | Lumen's OCP dry-run promotion uses entropy and keyword/protected-key heuristics; it does not authenticate origin or establish semantic safety. | High | Verified implementation | Treat as heuristic triage, not sandbox, authentication or independent review. |
| ECO-031 | Lumen's Python /cycle endpoint uses a genuinely fail-closed LumenKernel, but the browser workbench sends provider requests through a separate JavaScript path. | Critical architecture boundary | Verified API and UI source paths | Make enforcement parity explicit and test both execution surfaces. |
| ECO-032 | Hoshi /api/command has no caller authentication; loopback binding limits network exposure, but the allowlisted GitHub Pages origin can make browser requests to the local service. | High | Verified route, CORS and bind configuration | Add authenticated, scoped local commands and origin/CSRF protections. |
| ECO-033 | Hoshi record_memory_review requires actor/rationale fields but explicitly does not authenticate the caller; no steward-review HTTP endpoint or event API was found. | High | Verified database primitive and route inventory | Separate identity, authorization and review-event access from DB validation. |
| ECO-034 | Hoshi capsule import has strong Ed25519 signer/key verification tests, but signature authenticity does not establish claim truth or epistemic authority. | Medium/high | Verified implementation and adversarial tests | Preserve authenticity/epistemic/authorization distinctions. |
| ECO-035 | Hoshi and Rune Forge Python clamps do not reject non-finite values; NaN becomes 1.0 in the inspected max/min expression and may yield optimistic gate scores. | Critical | Verified source and Python evaluation | Add finite-value rejection and adversarial NaN/Infinity tests. |
| ECO-036 | Rune Forge accepts caller-supplied witness_locked booleans and its capsule seal is a SHA-256 digest, not a signer signature; Hoshi's witness-locked label is score-derived. | Critical | Verified source paths | Require authenticated witness records and use cryptographic signatures only for signer authenticity. |
| ECO-037 | Kernel mandate/dossier validators and Lumen visual-review helpers validate structure and supplied authority IDs but do not authenticate human identity or registry legitimacy themselves. | High | Verified validator source/tests | Connect to an external identity/trust registry before treating records as authorization. |
| ECO-038 | DSSP's detailed claim/gate/event-sourcing model is substantially normative; the inspected executable repository does not implement the complete documented gate engine. | High | Verified repository tree, source and CI workflows | Keep documentation maturity separate from executable governance maturity. |
| ECO-039 | Charter v0.2 remains explicitly proposed; no completed ratification evidence was found in the inspected charter repository. | High | Verified draft status and repository tree | Establish adoption, amendment, authority and revocation records before treating it as binding governance. |
| ECO-040 | LKI HOSHI-001 PR #22 has since merged, adding a generic knowledge envelope, but no type-specific payload schemas or conformance fixtures; cross-repository canonical ownership remains unresolved. | Critical to contract decisions | Verified merged PR and main-branch schema | Reconcile with kernel and DSSP in Pass 3 before adding ingestion code. |
| ECO-041 | The 31-repository ecosystem spans shared libraries, integrated apps/services, scientific research engines, simulation benchmarks, static workbenches and historical/specification archives; repository count is not a count of interchangeable modules. | High | Verified default-branch metadata and recursive trees for all 31 repos | Maintain capability/maturity map and refresh only changed repos. |
| ECO-042 | The strongest observed runtime integration spine is Lumen ↔ Hoshi, but it crosses browser-local, loopback service, GitHub artifact and database boundaries. | Critical | Verified API, browser bridge and consumer paths | Define and test end-to-end identity, auth, provenance, persistence and recovery boundaries. |
| ECO-043 | HTE Observatory consumes Hoshi-published research artifacts; Chronovisor fetches Hoshi canon; civic-ledger consumes Hoshi civic artifacts. These are mostly GitHub artifact handoffs, not a shared transactional knowledge service. | High | Verified source paths and repository trees | Pin source commits/blobs and preserve raw-source lineage before relying on cross-repo sync. |
| ECO-044 | LKI CUCFS v2.1 Rust storage prototype and HOSHI-001 JSON envelope are distinct foundations; no complete mapping between storage objects, envelope payload types and evidence/review lifecycle was established. | Critical to LKI architecture | Verified LKI tree, schema, tests and workflow | Specify and test the mapping before production ingestion. |
| ECO-045 | Four kernel/Lumen JSON schemas are byte-identical, but owner and runtime conformance remain proposed; LKI's envelope is separate and incomplete. | Critical to contract decisions | Verified schema blobs and main-branch files | Add cross-repository versioned conformance fixtures before declaring a canonical contract. |
| ECO-046 | SSI, DSSP, kernel, Hoshi and Lumen contain overlapping claim/evidence/review/promotion concepts with materially different object and state semantics. | Critical | Verified source, tests and specification comparison | Build a state-transition/authority compatibility map; do not merge by vocabulary alone. |
| ECO-047 | CUC/rune gate semantics are repeated across multiple repositories and diverge in formula, threshold, finite-value handling and witness meaning. | Critical | Verified source and tests; Pass 2 ECO-035/036 | Establish normative test vectors and fail-closed cross-language conformance before reuse. |
| ECO-048 | The ecosystem has mixed current CI: Lumen heartbeat, fource-a-coherence-math, aero-scale-diag and EBC runs failed, while several core library/service workflows passed. | High | Observed Actions run IDs in section 4.18 | Classify failure logs and add branch protection/required checks only after steward review. |
| ECO-049 | Several browser/static apps have no tests or workflow in their default-branch trees; Pages deployment alone does not establish behavioral correctness. | Medium/high | Verified recursive tree inventory | Add proportionate smoke/E2E tests for maintained apps; retain no-test status as explicit evidence. |
| ECO-050 | Research projects vary in maturity: some have reproducible tests and CI, while others have only a simulator, manuscript, static interface or workflow without an observed run. | High | Verified tree and Actions snapshot | Keep software maturity separate from scientific/physical validation. |
| ECO-051 | The two archived repositories, Hoshi and hte-triple-engine, preserve predecessor lineage and remain distinct from active successors. | Medium | GitHub archived metadata and current trees | Preserve historical records; map migration lineage before any future archival or consolidation decision. |
| ECO-052 | Persistence is fragmented across browser IndexedDB/localStorage, local SQLite, GitHub files, Turso, Actions artifacts and static Pages; no institution-wide retention/backup/recovery protocol was verified. | Critical | Verified source and workflow boundaries; operational policy not found | Define classification, retention, deletion, export, backup and restore requirements with tested drills. |
| ECO-053 | Hoshi's civic-ledger producer/consumer path is structurally complementary but currently lacks live site rows because the Hoshi fetch path is defective. | High | Verified Hoshi harvester and committed compendium; Pass 1 ECO-024/025 | Fix and validate the producer before claiming a functioning civic data capability. |
| ECO-054 | LKI ecosystem-wide privacy, secrets, credential scope and external provider retention were not fully audited; current evidence is insufficient to claim a complete security/privacy posture. | High / unresolved | Bounded static inspection; no secrets-value scan or operational audit | Conduct a dedicated access/retention/backup review without exposing secret values. |
| ECO-055 | Similarity of project names, UI format or framework vocabulary does not establish safe consolidation; several scientific tracks and specialized workbenches have independent research purposes. | High | Verified capability map and project claim boundaries | Preserve independent lineage; consider adapters/conformance before selective consolidation. |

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

**Pass 2 status:** COMPLETED on 2026-12-26 as a source/test/workflow audit. Runtime reproductions remain open for several high-priority findings.

**Pass 2 report:** The detailed findings are recorded in sections 4.9–4.14 and ECO-027 through ECO-040. The central result is that the ecosystem contains several strong components, but they do not yet form one continuous authority and enforcement chain:

- Lumen's Python /cycle endpoint uses a tested fail-closed kernel; the browser workbench is a separate provider path whose wrapper does not enforce the ToposGuard I_V quarantine verdict across every provider and side-effect boundary.
- Hoshi has meaningful signed-capsule verification and append-only review-event storage, but its local command API lacks caller authentication and its memory review primitive does not authenticate the actor.
- fource-md-kernel mandate/dossier gates are valuable validators, but supplied authority IDs and trust registries are not authenticated by those functions themselves.
- DSSP's claim, evidence, gate, rollback and stewardship model is extensive as a specification; the inspected repository does not yet implement the full documented gate engine. The Charter v0.2 remains proposed, not ratified.
- CUC/rune implementations differ in formula, finite-value handling, threshold boundaries and witness semantics. Their scores and hashes must not be treated as independent authority.
- LKI HOSHI-001 PR #22 is now merged as a repository baseline, but its generic envelope still requires type-specific payload schemas and reconciliation with the kernel/DSSP models.

**Pass 2 disposition:** Complete as a source/test/workflow audit. Several high-priority findings require dedicated runtime reproduction and should remain open; completion of this audit does not mean the controls are secure or fixed.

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

**Pass 3 status:** COMPLETED on 2026-12-26/27. All 31 default-branch repository trees and metadata were inventoried; capability, integration, contract, CI, duplication, archival and persistence maps are recorded in sections 4.15–4.21 and ECO-041 through ECO-055.

**Pass 3 report:** The ecosystem has substantial reusable infrastructure but no single institution-wide end-to-end knowledge and authority chain. The strongest current integration spine is Lumen ↔ Hoshi; the most important cross-cutting risk is divergent governance semantics across CUC/rune, claim-ledger, witness and review implementations. Core CI is mixed, and persistence/privacy/backup operations remain fragmented. Options are recorded without selecting an architecture or authorizing consolidation.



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

The most consequential immediate risks are fragmented lineage, lossy projections, missing original-source identity, unpersisted parser output, inconsistent gate semantics, incomplete action-boundary enforcement, unauthenticated local/review actions, unclear canonical ownership and uncertain persistence boundaries. The civic data path also contains a concrete ingestion defect.

Pass 2 confirms that strong fail-closed components exist, but their protections are not uniformly connected across the browser workbench, Python kernel, Hoshi local service and governance validators. The most urgent security work is to reproduce and close Lumen's quarantine/action-boundary gaps and establish authenticated Hoshi local command and review paths. These should be addressed only after the remaining ecosystem capability/dependency audit clarifies the right owner and integration boundary.

The LKI HOSHI-001 envelope is now merged as a repository baseline, but it is not yet a complete production record model or a demonstrated cross-repository canonical contract. Pass 3 confirms substantial reusable capabilities already exist, especially in fource-md-kernel, SSI, Hoshi, Lumen, HTE/TPAC and the CUC/math libraries. It also confirms there is no single end-to-end institutional knowledge/authority chain and no ecosystem-wide operational policy for retention, backup, recovery or access. No consolidation or replacement decision is approved.

**Current status:** 31 repositories inventoried; Passes 1, 2 and 3 complete as bounded source/tree/test/workflow audits; runtime, operational and scientific-validation follow-ups remain open; no ecosystem consolidation decision approved.

---

## 12. Change log

- **0.1.0 — 2026-12-26:** Initial ecosystem master dossier assembled from preliminary organization-wide reconnaissance. Includes 31-repository inventory, existing capability findings, initial risk register, open-work snapshot and the three-pass audit plan.
- **0.2.0 — 2026-12-26:** Completed Pass 1 data-lineage audit. Added nine trace reports, repository commit snapshots, verified ingestion/persistence boundaries, civic-harvest defect, lossy Almanac projections, Chronovisor bridge details, TPAC synthetic-input boundary, Bio-Lattice export boundary, shared-schema comparison and findings ECO-015 through ECO-026.
- **0.3.0 — 2026-12-26:** Completed Pass 2 governance/trust/safety/execution audit. Added findings ECO-027 through ECO-040; distinguished Lumen's Python kernel from browser provider execution; traced quarantine, reset, OCP, Hoshi local API/review trust boundaries, finite-value and threshold divergences, pure validator limitations, DSSP implementation maturity, Charter proposal status, and the newly merged HOSHI-001 envelope.
- **0.4.0 — 2026-12-26/27:** Completed Pass 3 across all 31 default-branch repositories. Added the repository capability/maturity map and commit snapshot, observed dependency/integration graph, contract compatibility matrix, current CI/test snapshot, duplication/migration-risk register, archived lineage, persistence/security/privacy boundaries, options and findings ECO-041 through ECO-055. No production code, contracts or governance decisions changed.


---

## 5. Pass 4 — Apophatic architecture simplification audit

**Audit date:** 2026-12-28  
**Status:** Preliminary source-based audit; recommendations are not adopted architecture.  
**Scope:** Focused review of LKI, Lumen, Hoshi Engine, fource-md-kernel, fource-cuc-core, CUCFS, Veyra, and the Charter. This pass reuses the Pass 3 inventory; it is not a fresh line-by-line audit of all 31 repositories.

### 5.1 Governing test

This pass asks what can be removed, consolidated, simplified, or deferred without impairing the Institute's ability to preserve knowledge, investigate questions, evaluate evidence, reproduce research, govern decisions, and maintain continuity.

The governing test is institutional necessity, not conceptual elegance. A subsystem belongs in the mandatory institutional core only if the Institute cannot reliably perform an essential function without it. A research tool may be valuable without being a mandatory institutional dependency.

This is a subtraction audit, not authorization to delete repositories, erase history, weaken safety, collapse epistemic distinctions, or centralize authority.

### 5.2 Minimum coherent institution

The smallest credible LKI must retain:

1. **Preservation:** source material and institutional records with stable identity, provenance, timestamps, integrity metadata, and recoverable history.
2. **Epistemic distinction:** sources, observations, claims, hypotheses, interpretations, reviews, decisions, and unknowns remain distinguishable.
3. **Research:** questions, methods, inputs, code/configuration, outputs, limitations, and reproducible run records.
4. **Evaluation:** evidence review, contradiction, correction, uncertainty, explicit HOLD/rejection, and non-self-certifying decisions.
5. **Stewardship:** authority, conflicts, approvals, revocation, access, and accountability without model or subsystem self-authorization.
6. **Continuity:** export, backup, restore, migration, provider replacement, and steward handoff.
7. **Access and utility:** a comprehensible interface and practical ways to search, learn, contribute, and apply knowledge.

These are institutional functions. They do not require seven services, seven repositories, a custom filesystem, a universal AI runtime, proprietary algebra, or autonomous-agent mesh.

### 5.3 Initial subtraction findings

#### A. CUC/rune machinery is not a prerequisite for institutional legitimacy

**Evidence:** fource-cuc-core describes itself as research software/prototype and acknowledges overlap with fource-md-kernel. Lumen, Hoshi Engine, Rune Forge, CUC-related projects, and bio-lattice-cuc contain related gate vocabulary but materially different formulas, thresholds, finite-value handling, and witness/authority semantics. Pass 3 recorded these divergences.

**Recommendation:** Keep CUC algebra, rune systems, coherence scores, and simulation-specific Q-states as optional research/diagnostic instruments. Do not make them mandatory for record admission, source authenticity, epistemic promotion, steward authorization, or ordinary LKI operation. Use explicit, inspectable predicates and recorded decisions for institutional tasks.

**Do not remove:** deterministic validation, finite-number checks in numerical code, provenance, evidence/interpretation separation, independent review, or fail-closed behavior.

#### B. CUCFS should not be on the critical path for the first functioning Institute

**Evidence:** LKI's CUCFS README describes a buildable, CI-tested Rust v2.1 implementation with mkfs, ingest, fsck, and extract. It explicitly says production qualification is not established, mounting is disabled, crash consistency and recovery remain unresolved, and CUCFS must not be the sole copy of irreplaceable data.

**Recommendation:** Keep CUCFS as a distinct storage research track. Do not make the LKI archive, record model, or daily research workflow depend on CUCFS lifecycle implementation. Prefer replaceable storage adapters and ordinary export/backup formats while durability qualification proceeds independently.

**Do not remove:** CUCFS source history, tests, lifecycle characterization, integrity work, or the option to adopt it after qualification.

#### C. Persistence complexity must be classified before integration

**Evidence:** Lumen contains browser workspace/storage and IndexedDB functionality, a Python SQLite/Turso-capable ledger, and other persistence surfaces. Hoshi Engine has a separate SQLite database. CUCFS is a separate volume-based prototype. GitHub repositories, Pages, Actions artifacts, and external archives have different access, privacy, durability, and deletion properties. Pass 3 found no end-to-end institutional archive spanning these stores.

**Recommendation:** Stop describing these stores collectively as one archive. Classify each as working draft/cache, local operational state, durable institutional record store, immutable source/artifact store, publication/export, or backup. Select one primary operational record store only after testing security, export, backup, restore, and migration. Keep other stores as replaceable workspaces, adapters, or research tracks. Do not introduce automatic multi-store synchronization before conflict, idempotency, deletion, and recovery semantics are tested.

**Do not remove:** local-first/offline capability, portable exports, independent copies, or distributed participation. One operational source of truth per record is not one centralized institution or one physical copy.

#### D. Lumen should be a coherent front door, not the mandatory home of every capability

**Evidence:** Lumen contains the Research Desk, ten specialist workstations/archetypes, model-provider routing, CAD tooling, Veyra research, source ingestion, evidence/review modules, visual retention, hardware surfaces, and multiple guard/persistence paths. Its README already presents the Research Desk as the default entry point and places specialist tools under advanced controls. Its older ARCHITECTURE.md describes a different six-module topology and a broader central-runtime role.

**Recommendation:** Preserve the Research Desk as the ordinary user experience. Treat specialist workstations as optional modules with explicit boundaries. Limit Lumen's mandatory role to research navigation, interaction, coordination, review surfaces, and transparent service connections. Keep domain computation, durable storage, and authoritative validation independently testable rather than hidden inside UI flows.

**Documentation action:** Reconcile stale architecture descriptions with the current entry point and actual service boundaries. Do not create another competing overview.

#### E. Hoshi Engine's core should be narrower than its research and cognitive features

**Evidence:** Hoshi Engine combines Flask/SQLite service and memory structures with file ingestion, parser/router, Garden/Almanac, signed capsule import, academic/catalog harvesting, stratigraphy, civic/environmental harvesting, and scheduled research workflows. Pass 3 identifies local API caller-authentication and review-authority limitations.

**Recommendation:** Define the minimal Hoshi service boundary as source/artifact intake, provenance-preserving storage, retrieval, export, and explicit health. Keep catalog hunters, civic harvesters, stratigraphy, Almanac presentation, cognitive routing, and specialized sweeps as optional jobs/adapters. Do not treat memory scores or caller-supplied actor fields as institutional review or authenticated authority. Resolve the local-browser/API trust boundary before expanding write-capable browser integrations.

**Do not remove:** existing research outputs or provenance; optional harvesters may remain useful independent tools.

#### F. md-kernel and CUC-core need less overlap, not a universal shared runtime

**Evidence:** fource-md-kernel contains versioned mandate/dossier/claim/delta contracts, validators, schemas, fixtures, and conformance work. fource-cuc-core contains experimental algebra, compiler, VM, CLI, and neural prototypes. Both contain overlapping algebraic concepts; CUC-core's README says canonical ownership and conformance must be established rather than inferred from similar names. The kernel ownership/conformance register remains proposed.

**Recommendation:** Keep md-kernel focused on deterministic, domain-bounded validation of explicit research and engineering contracts. Keep CUC-core focused on experimental algebra/VM research. Do not make LKI depend on the CUC VM or phase-layer neural prototypes. Do not add cross-repository runtime dependencies merely to eliminate duplicated formulas; first establish whether the formulas are the same mathematical object and publish conformance fixtures. Keep ownership assignments proposed until adopted through governance.

#### G. Veyra and other domain workbenches belong in the laboratory, not the institutional kernel

**Evidence:** Veyra is located under Lumen's research tree and has its own engine, atelier, run workflow, and tests. Its outputs are simulation artifacts with bounded assumptions, not direct evidence of biological viability or a general theory of imagination.

**Recommendation:** Keep Veyra as a versioned experimental project with reproducible inputs and outputs. It should use LKI research-record and provenance conventions, but the Institute must not require Veyra-specific mechanics to ingest, review, preserve, or publish other research. Apply the same boundary to CAD, HTE, Chronovisor, Bio-Lattice, and other specialized instruments.

### 5.4 Identity and lifecycle: reduce the mandatory surface

PR #32 proposes distinct institutional record identity, immutable record revision identity, artifact identity, provider-scoped storage-instance reference, mutable retrieval locator, and digest metadata. These distinctions can be valid, but the full hierarchy is not required for every first-stage record.

**Recommendation for the next review of PR #32:**

- Define the minimum record as one immutable, versioned record object with stable identifier, record type, schema version, provenance, explicit status/review references, and precisely scoped integrity digest.
- Represent revisions as new immutable record versions linked to predecessors. Do not require both a stable logical record ID and separate revision ID in every context until a concrete producer/consumer requires both.
- Introduce a separate artifact/blob identity only when a binary or independently reusable object must be referenced by multiple records, replicated, or stored independently. Do not require an artifact object for every text record.
- Keep storage locators provider-specific and mutable; do not expose CUCFS stalk_id as a global identity.
- Keep digest scope explicit. A digest is integrity evidence, not provenance authentication, truth, review, or authority.
- Preserve v1 schema and legacy relations during migration. Do not fabricate revision history or promote old links into reviewed evidence relations.

This reduces the mandatory schema surface; it is not a ratification or finalized identity decision. PR #27, #31, and #32 remain review artifacts; no schema/runtime migration is authorized.

### 5.5 Documentation and coordination subtraction

The existing LKI master dossier already declares itself the durable ecosystem index and asks future reviews to update it rather than create competing master overviews. Lumen also contains an ecosystem reinforcement plan and older architecture/manifest documents with overlapping role and roadmap content.

**Recommendation:**
1. Retain one ecosystem master dossier as audit index and capability/dependency map.
2. Keep repository READMEs operational: purpose, status, start-here link, limitations.
3. Keep normative contracts in one nominated location, with derived copies clearly marked and tested.
4. Keep research manuscripts, domain specifications, and historical records; do not mistake intellectual breadth for architectural duplication.
5. Track implementation tasks in bounded PRs/issues rather than competing roadmap documents.
6. Mark architecture statements as implemented, proposed, deprecated, or unknown.

### 5.6 Minimal target topology

| Responsibility | Minimal implementation boundary | Optional extensions |
|---|---|---|
| Institutional governance | Charter principles, adopted policies, steward procedures, decision record | Distributed councils, delegated roles, advanced autonomy policy |
| Research workspace | Lumen Research Desk or replaceable interface | Specialist archetypes, CAD, manuscript, visual/hardware tools |
| Record validation | Small deterministic schemas/validators; explicit evidence/review distinctions | Advanced conformance tiers, domain gates |
| Archive/service | One operational record store with source retention, search, export, backup, restore | Hoshi adapters, CUCFS backend, replicated storage |
| Research execution | Reproducible packages with inputs, methods, code revision, environment, outputs, limitations | Veyra, HTE, CAD, Bio-Lattice, Chronovisor |
| Intelligence assistance | Optional model-provider adapter; model output remains untrusted proposal/synthesis | Multi-agent routing, autonomous sweeps, model ensembles |

A first Institute can begin with one steward, one reliable archive, one usable research interface, a small record vocabulary, reproducible research packages, and documented review/backup procedures. It need not wait for a universal storage engine, distributed mesh, general-purpose cognitive OS, or complete algebraic runtime.

### 5.7 Complexity that must not be subtracted

- Preservation of original sources and historical versions.
- Traceable provenance and explicit digest scope.
- Distinction among source, observation, claim, hypothesis, synthesis, review, and decision.
- Contradictions, failed experiments, uncertainty, and unknowns.
- Independent review and separation of proposal from authorization.
- Explicit HOLD/rejection and correction/revocation paths.
- Export, backup, restore, and steward continuity.
- Privacy, safety, least privilege, and protection against unauthorized side effects.
- Reproducible research methods and limitations.
- Accessible workflows and practical public benefit.

Do not replace these with one confidence score, opaque coherence metric, unreviewable model, or centralized authority.

### 5.8 Prioritized simplification sequence

**Priority 0 — preserve safety and truthfulness**
1. Continue the previously identified Lumen browser quarantine/action-boundary remediation. Quarantined inputs must not reach providers or side effects.
2. Retain Hoshi local API trust-boundary work as a prerequisite for expanding browser-originated writes.
3. Keep unratified ownership, schema, Charter, and storage proposals labeled proposed.

**Priority 1 — reduce institutional coupling**
1. Revise PR #32 so the minimum record/revision model is explicit and optional artifact identity is not mandatory for every record.
2. Define persistence classes and test the primary-store decision; do not treat IndexedDB, SQLite/Turso, GitHub artifacts, and CUCFS as one archive.
3. Make CUC/rune scores and CUC-core runtime optional research capabilities, not institutional prerequisites.
4. Keep PR #31 draft while CUCFS remains outside the critical institutional path.

**Priority 2 — simplify user and service boundaries**
1. Keep Lumen Research Desk as default; move specialist tools behind optional modules.
2. Narrow Hoshi's mandatory service role and separate optional harvesting/research jobs.
3. Align Lumen architecture documentation with the actual Research Desk and service boundaries.
4. Establish one documentation index and avoid parallel master roadmaps.

**Priority 3 — qualify optional infrastructure**
1. Continue CUCFS durability, crash-consistency, recovery, and lifecycle qualification independently.
2. Test actual Lumen/Hoshi/kernel producer-consumer exchanges at pinned revisions.
3. Add distributed synchronization or multi-agent coordination only when a real use case and recovery protocol justify them.

### 5.9 Non-actions and limits

- No repositories were deleted, archived, merged, renamed, or consolidated.
- No runtime code, schema, branch protection, credentials, or governance settings were changed.
- No PR was merged or closed by this audit.
- No claim is made that the proposed minimum topology is already implemented.
- This pass uses selected default-branch documentation/source and the Pass 3 inventory; a subsequent implementation-level audit must trace concrete call paths and tests before code removal or subsystem retirement.

**Pass 4 preliminary conclusion:** The principal over-complexity is not the number of repositories. It is the tendency for optional research machinery, repeated gate semantics, multiple persistence mechanisms, and aspirational architecture descriptions to become entangled with essential institutional functions. The safest subtraction is to narrow the mandatory core, make specialist capabilities optional, and preserve provenance, evidence, governance, and continuity as non-negotiable functions.


### 5.10 Pass 4 — final scope clarifications (proposed)

1. **Institutional independence.** The Institute must remain usable if any
   model provider, storage backend, or specialist subsystem is unavailable.
   Preserve portable records, export, restore, and replaceable adapters.
   This is a design requirement, not a claim of demonstrated recovery.
2. **Practical utility.** Evaluate the minimum topology against real research
   and public-benefit workflows, not merely successful component execution.
   A steward should be able to preserve a source, examine a claim, record a
   decision, and recover the record without specialist infrastructure knowledge.
3. **Distributed participation.** A minimal starting deployment does not
   imply centralized authority. Participation and exchange should remain
   voluntary, portable, and reviewable; information transfer does not confer
   authority or inherited trust. Advanced federation remains optional.
4. **Governance status.** The target topology, ownership assignments,
   disposition candidates, and charter amendments are proposals until
   explicitly reviewed and adopted by authorized stewards. Validation of
   a registry establishes structural consistency only, not approval,
   factual completeness, or authority to execute a disposition.

These clarifications do not authorize runtime changes, repository merges,
archival, deletion, or governance ratification. Individual repository
reviews must establish dependencies, unique capabilities, preservation needs,
and consumer compatibility before any consolidation decision.


---

## 6. Proposed LKI communication architecture — FOURCE-Link

**Recorded:** 2026-12-30  
**Status:** Proposed target architecture; open for review; not ratified or implemented.  
**Canonical proposal document:** docs/architecture/FOURCE_LINK_ARCHITECTURE_V0_1.md

FOURCE-Link is proposed as an optional LKI communication and interoperability capability for voluntary exchange among independently governed nodes. It is an institutional responsibility, not a mandatory service, separate authority, or required dependency for ordinary LKI operation.

### 6.1 Proposed role

- Provide a modular communication fabric and open, independently implementable interchange specifications.
- Coordinate available communication paths through a proposed Adaptive Multipath Orchestrator (FAMO).
- Support failover, simultaneous multipath, adaptive allocation, and resumable transfer in progressively validated stages.
- Preserve node identity, local governance, archive independence, provenance, and receiver-controlled admission.
- Keep physical signal assessment, communication continuity, and informational consistency as distinct measurement domains.
- Begin with existing software networking interfaces; defer custom carrier hardware until demonstrated need.

### 6.2 Architectural boundaries

- Lumen may provide the user-facing exchange and review experience; it does not become the transport authority.
- Hoshi may provide intake/retrieval adapters; receipt does not imply institutional acceptance.
- CUCFS remains a separate storage research track and is not a prerequisite for initial exchange.
- fource-md-kernel may validate adopted contracts but does not own transport sessions.
- FAMO cannot grant permissions, adjudicate claims, or alter record lifecycle.
- No automatic archive synchronization or multi-store synchronization is authorized by this proposal.

### 6.3 Validation direction

Initial validation is FL-001, Independent Two-Node Exchange, followed by failover/path-independence testing, simultaneous multipath, adaptive allocation, and independent-node governance tests. Conventional single-path and failover baselines must be retained; multipath must demonstrate measurable benefit rather than be presumed superior.

### 6.4 Review dependencies and non-actions

The design must reconcile with the proposal documents merged through PR #31 (CUCFS storage-record lifecycle), PR #32 (LKI identity/lifecycle), and PR #33 (architecture simplification). Their merge into `main` does not itself ratify their recommendations or implement their target behavior. The identity choices and lifecycle boundaries remain subject to explicit review and adoption before a FOURCE-Link wire schema or adapter is frozen.

This entry records a proposed architecture addition. It does not represent deployed capability, protocol ratification, schema migration, repository consolidation, or authorization to change governance. The master dossier remains an audit index; the dedicated architecture document is the proposal source.
