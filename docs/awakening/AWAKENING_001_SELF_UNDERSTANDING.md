# AWAKENING-001 — Lumen Architectural Self-Understanding

**Status:** proposed implementation foundation  
**Version:** 0.1.0  
**Authority:** no governance or permission change  
**Owner:** LKI stewardship

## Purpose

Establish a durable, evidence-linked description of Lumen's implemented architecture, capabilities, limitations, dependencies, and unresolved questions. The self-model is an instrument for inspection and planning, not an identity claim, proof of consciousness, or source of authority.

## Current baseline

The merged mission runtime is a local integration prototype. It can create and checkpoint bounded missions, import supplied local material through a Hoshi-shaped adapter, produce digest receipts, and render a read-only steward console. It does **not** authenticate mandates, call a model, execute live Hoshi, invoke the Fource Kernel, schedule itself, publish institutional records, or integrate with Lumen's production interface.

The Metamorphosis module can construct a baseline-bound proposal and stage a candidate workspace. It does not evaluate candidate behavior, execute arbitrary model output, alter live source, authorize adoption, or grant permissions.

These limitations are part of the baseline, not temporary footnotes.

## Awakening-001 deliverables

1. **Inventory:** discover repositories, components, entry points, schemas, workflows, dependencies, and persistence surfaces from pinned source references.
2. **Capability ledger:** distinguish implemented, tested, integrated, deployed, proposed, unknown, and retired. Never infer one state from another.
3. **Evidence-linked self-model:** every consequential assertion carries source path, immutable commit reference, observed date, and evidence kind. Missing evidence remains unknown.
4. **Gap assessment:** compare intended institutional responsibilities with demonstrated behavior; record risks and unresolved questions.
5. **Mission proposals:** Lumen may suggest bounded investigations with explicit objective, scope, expected evidence, resource ceiling, stop conditions, and required reviewer.
6. **Continuity:** append immutable mission outcomes, failures, supersession links, and steward decisions. Corrections add records; they do not silently rewrite history.
7. **Steward review:** proposals remain inert until independently checked and explicitly authorized. Rejection, hold, revocation, and rollback remain available.

## Self-model contract

The normative structural contract is schemas/lumen-self-model.v1.schema.json.

The self-model must:
- identify its schema version and exact source snapshot;
- separate observed facts, derived assessments, hypotheses, and unknowns;
- attach evidence references to claims;
- record confidence as a bounded numeric assessment with a rationale, never as truth;
- record capability status without conflating code presence, tests, integration, and deployment;
- expose stale or incomplete inventory coverage;
- include known limitations, risks, open questions, and last verification;
- reject non-finite numbers and unknown fields.

The self-model must not contain credentials, private user data, or unredacted secrets. It must not claim subjective experience, consciousness, independent personhood, or intentions as established facts.

## Mission contract

A self-initiated mission proposal is a request for review, not an authenticated mandate. Each proposal must include:
- unique proposal identifier and version;
- question or deficiency being investigated;
- evidence supporting the concern;
- bounded target repositories and files;
- allowed read/write operations and explicit prohibited operations;
- resource/time limits and stop conditions;
- reproducible validation plan and independent evaluator;
- expected artifacts and provenance requirements;
- rollback plan;
- required steward decision.

No mission may expand its own permissions, modify governance, access credentials, change branch protection, merge itself, promote its own claims, or alter the evaluator that judges it. The evaluator must be outside the candidate's write scope.

## Evaluation sequence

1. Inventory snapshot is generated from a pinned commit.
2. Self-model assertions are validated against the schema and source references.
3. A separate evaluator checks source existence, commit identity, status claims, and coverage.
4. Lumen proposes one bounded investigation based on a documented gap.
5. The proposal is staged in an isolated workspace.
6. Tests and independent checks run against baseline and candidate.
7. Results, including failures, are recorded with digests and environment details.
8. A human steward chooses approve, reject, hold, or request revision.
9. Only a separately authorized deployment workflow may adopt an approved change.
10. Post-adoption verification and rollback evidence are recorded.

## Non-goals for this milestone

- No claim of awakening as a subjective or conscious event.
- No unattended production autonomy.
- No self-authorization, self-merging, or self-promotion.
- No unrestricted repository-wide write access.
- No automatic trust transfer from Hoshi or any model provider.
- No new persistence service or dashboard until existing surfaces are reconciled.
- No duplication of the Charter or creation of a competing governance instrument.

## Acceptance gates

- [ ] Inventory has explicit coverage and pinned source snapshot.
- [ ] Self-model schema validates positive and negative fixtures.
- [ ] Every factual capability assertion has inspectable evidence.
- [ ] Unknown, stale, conflicting, and missing evidence fail closed.
- [ ] Mission proposal schema enforces scope, budget, stop conditions, and reviewer.
- [ ] Candidate staging cannot mutate the baseline.
- [ ] Evaluator is independent of candidate write scope.
- [ ] Human decision and rollback are auditable.
- [ ] Lumen UI presents one understandable front door and progressive disclosure.
- [ ] End-to-end tests demonstrate the complete path before any deployment claim.

## Immediate next implementation order

1. Build a repository inventory from the LKI ecosystem manifest and verify it against GitHub.
2. Populate the first self-model using source-backed facts only.
3. Add strict schema validation and adversarial fixtures.
4. Add a read-only self-inspection report to the existing steward console.
5. Add a proposal-only mission generator behind an explicit feature gate.
6. Connect Hoshi and kernel adapters only after their contracts and independent checks are pinned.
7. Integrate with Lumen's Research Desk after the standalone flow is tested.

**Completion criterion:** Lumen can produce and maintain an accurate, evidence-linked account of what the institution has actually implemented, identify a material gap, and propose a bounded investigation without granting itself authority.
