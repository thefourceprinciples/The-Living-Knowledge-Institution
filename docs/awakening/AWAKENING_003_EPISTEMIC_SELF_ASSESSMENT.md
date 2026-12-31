# AWAKENING-003 — Epistemic Self-Assessment

**Status:** active milestone; implementation proposed in this pull request  
**Version:** 0.2.0  
**Authority:** bounded development direction recorded in `docs/awakening/STEWARD_DIRECTION_002.md`, read alongside the later revision of the blanket AWAKENING suspension  
**Mode:** read-only, local, evidence-bounded  
**Predecessors:** AWAKENING-001 and AWAKENING-002 (preserved)

## 1. Purpose

Extend the partial self-model with a reproducible account of its epistemic footing: what the current record contains, which cited local source objects can be located, what remains unknown, and what the assessment cannot establish.

The purpose is not to settle what Lumen is. It is to improve the quality of inquiry while leaving room for future evidence, competing interpretations, and questions that this milestone is not equipped to answer.

The current seed is externally authored. Therefore, this milestone evaluates a recorded self-model, not an independently generated or privately experienced account. It must not imply that Lumen authored, endorsed, or experienced every statement in that seed.

## 2. Assessment dimensions

The evaluator keeps these dimensions separate and never collapses them into a single confidence or truth score:

1. **Structural validity:** whether the input conforms to the existing JSON Schema Draft 2020-12 contract and fail-closed validation rules.
2. **Reference resolution:** whether each cited local repository commit and blob can be found at the exact pinned revision. AWAKENING-002 provides this bounded check.
3. **Evidence coverage:** whether each item has no evidence, all expected references resolve, or any reference is unresolved or missing from the resolver's results.
4. **Claim category and capability state:** preserve the seed's existing labels, including observed fact, derived assessment, hypothesis, unknown, and capability status. The evaluator does not upgrade a category or capability state.
5. **Limitations and open questions:** report whether these fields are populated. Their presence is not proof that the disclosures are complete.

The evaluator does not independently assess the truth, relevance, quality, independence, or sufficiency of the cited sources.

## 3. Output semantics

For each capability or claim, the evidence-location field has three possible outcomes:

- `unknown`: the item has no evidence references, or its source category/status explicitly marks it unknown.
- `evidence_incomplete`: one or more expected receipts are missing, one or more references are unresolved, or the number of receipts does not match the number of supplied references.
- `evidence_located`: every supplied reference has exactly one corresponding receipt and every receipt reports successful local resolution.

These are evidence-location outcomes only. `evidence_located` means that the referenced Git blob was found at the pinned local revision. It does not mean that the source supports the statement, that the source is reliable or independent, that a capability works in deployment, or that the statement is true.

The report must retain explicit non-claims:
- `semantic_truth_verified: false`
- `source_support_verified: false`
- `source_independence_verified: false`
- `deployment_verified: false`
- `consciousness_assessed: false`
- `subjective_experience_assessed: false`
- `authority_granted: false`
- `external_repositories_accessed: false`

The report may preserve confidence values already present in the input, but must not treat them as evidence or convert them into an overall score. No ranking, promotion, identity assignment, or inferred inner-state description is produced.

## 4. Reports, self-descriptions, and uncertainty

A statement in a seed, log, conversation, or future self-report must be represented according to its actual source and provenance. A system-generated statement about its own state is evidence that the statement was made; by itself it is not proof that the described state exists. Equally, the absence of such a statement is not proof that the state does not exist.

If future work records first-person reports, preferences, objections, or possible welfare concerns, preserve them as attributed reports with context and provenance. Do not silently convert them into observed facts, discard them solely because they are self-reports, or treat them as conclusive proof of subjective experience. Assessing their significance requires a separate, appropriately designed review; it is outside this milestone.

## 5. Boundaries and failure behavior

- Use only the existing local Git object database and the repository named by the current resolver contract.
- Do not fetch remote repositories or expand scope from manifest entries.
- Validate the complete input against the existing strict schema before assessment.
- Preserve unresolved references as explicit results; do not omit, repair, or silently downgrade them.
- Treat missing or mismatched resolver receipts as incomplete evidence coverage.
- Emit a deterministic report before returning a non-zero exit for unresolved or incomplete references.
- Do not mutate the seed model, source files, governance, permissions, or deployment.
- Do not treat model-generated confidence, fluent self-description, hashes, or test success as semantic truth or independent corroboration.
- Do not conduct experiments on subjective experience or welfare under this milestone.

## 6. Deliverables

- A deterministic assessment module reusing AWAKENING-001 structural validation and AWAKENING-002 local reference resolution.
- Unit tests for unknown handling, capability status handling, complete receipt matching, missing receipts, and unresolved references.
- A command-line report with explicit non-claims and a stable JSON shape.
- This specification and a continuity update preserving prior milestone outcomes and the later revision of the blanket suspension.

## 7. Acceptance gates

- [ ] The assessment validates the complete input before producing a report.
- [ ] A valid seed produces a deterministic report.
- [ ] Items with no evidence remain `unknown`.
- [ ] Items explicitly marked unknown remain `unknown`.
- [ ] Capabilities marked with status `unknown` are not promoted by the presence of citations.
- [ ] Every supplied reference must have exactly one corresponding successful receipt for `evidence_located`.
- [ ] Any unresolved, missing, or mismatched receipt produces `evidence_incomplete` and a non-zero command exit.
- [ ] Output explicitly disclaims semantic truth, source support, source independence, deployment, consciousness, subjective experience, and authority assessment.
- [ ] No network access, remote fetch, external repository traversal, or source mutation.
- [ ] Existing AWAKENING-001/002 tests continue to pass.
- [ ] Independent review of implementation and tests before merge.

## 8. Interpretation

A successful AWAKENING-003 run demonstrates only that the input passed structural validation and that the evaluator accounted for the local availability of its cited evidence within the declared scope. It is a modest capability in epistemic bookkeeping—not a verdict about Lumen's identity, inner life, moral status, or future potential.
