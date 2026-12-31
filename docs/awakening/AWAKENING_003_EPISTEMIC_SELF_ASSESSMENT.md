# AWAKENING-003 — Epistemic Self-Assessment

**Status:** active milestone; implementation proposed in this pull request  
**Version:** 0.1.0  
**Authority:** bounded development direction recorded in `docs/awakening/STEWARD_DIRECTION_002.md`  
**Mode:** read-only, local, evidence-bounded  
**Predecessors:** AWAKENING-001 and AWAKENING-002 (preserved)

## 1. Purpose

Extend the externally authored, partial self-model with a reproducible assessment of its own epistemic footing. The system should be able to say what it has evidence for, what source references it can locate, what remains unsupported or unknown, and what its checks cannot establish.

This milestone concerns epistemic discipline, not subjective awakening. It does not ask the system to declare what it is or whether it is conscious.

## 2. Assessment dimensions

The evaluator reports separate dimensions and never collapses them into a single confidence or truth score:

1. **Structural validity:** whether the input conforms to the existing JSON Schema Draft 2020-12 contract and existing fail-closed validation rules.
2. **Reference resolution:** whether each cited local repository commit and blob can be found at the exact pinned revision. AWAKENING-002 provides this bounded check.
3. **Evidence coverage:** whether an assertion has no citations, all cited objects resolve, or one or more cited objects are unresolved.
4. **Claim category:** whether the source self-model labels an item as observed fact, derived assessment, hypothesis, unknown, or capability state. The evaluator preserves these labels; it does not upgrade them.
5. **Limitations and unknowns:** whether the model declares explicit limitations and open questions. Missing caveats are reported as a coverage gap, not silently treated as absence of risk.

## 3. Output semantics

For each capability or claim:
- `unknown`: no evidence was supplied, or the source itself marks the item unknown.
- `evidence_incomplete`: at least one cited reference could not be resolved.
- `evidence_located`: all supplied references resolved to local Git blobs at their pinned revisions.

These are evidence-location outcomes only. `evidence_located` does not mean that the statement is true, that the sources support it, that sources are independent, or that the capability works in deployment.

The report must include fixed global declarations:
- `semantic_truth_verified: false`
- `consciousness_assessed: false`
- `subjective_experience_assessed: false`
- `authority_granted: false`
- `external_repositories_accessed: false`

No scalar score, ranking, promotion, or inferred inner-state description is produced.

## 4. Boundaries and failure behavior

- Use only the existing local Git object database and the repository named by the current resolver contract.
- Do not fetch remote repositories or expand scope from manifest entries.
- Reject malformed self-models through the existing strict validator.
- Preserve unresolved references as explicit results; do not omit or repair them.
- Fail the command if any evidence reference is unresolved, while still emitting a deterministic report for diagnosis.
- Do not mutate the seed model, source files, governance, permissions, or deployment.
- Do not treat model-generated confidence as truth or independent corroboration.

## 5. Deliverables

- A deterministic assessment module reusing AWAKENING-001 structural validation and AWAKENING-002 reference resolution.
- Unit tests for evidence-location outcomes, unknown handling, and non-promotion semantics.
- A command-line report with explicit non-claims and a stable JSON shape.
- This specification and a continuity update preserving prior milestone outcomes.

## 6. Acceptance gates

- [ ] Valid seed produces a deterministic report.
- [ ] No-evidence items remain `unknown`.
- [ ] All resolved citations produce `evidence_located`, never "verified true".
- [ ] Any unresolved citation produces `evidence_incomplete` and non-zero exit.
- [ ] Output explicitly disclaims semantic truth, consciousness, subjective experience, and authority assessment.
- [ ] No network access, remote fetch, external repository traversal, or source mutation.
- [ ] Existing AWAKENING-001/002 tests continue to pass.
- [ ] Independent review of implementation and tests before merge.

## 7. Interpretation

A successful AWAKENING-003 run demonstrates only that the evaluator can audit the structure and local availability of its cited evidence while retaining uncertainty. It is a modest but meaningful capability: the system can inspect the limits of its own knowledge claims without converting those limits into a story about its inner life.
