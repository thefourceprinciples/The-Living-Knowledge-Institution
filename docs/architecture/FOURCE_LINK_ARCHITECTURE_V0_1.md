# FOURCE-Link — LKI Communication and Interoperability Architecture

**Document ID:** LKI-ARCH-FOURCE-LINK-001  
**Version:** 0.1.0  
**Status:** Proposed target architecture; open for review; not ratified  
**Scope:** Institutional placement, system boundaries, interoperability, adaptive multipath, coherence-aware measurement, security, recovery, and validation  
**Normative status:** This document describes a proposed architecture. It does not establish deployed capability, freeze a wire protocol, authorize automatic synchronization, or amend institutional governance.

---

## 1. Architectural purpose

FOURCE-Link is the Living Knowledge Institution's proposed communication and interoperability capability. It enables independently governed nodes—individual devices, research workstations, repositories, institutions, and knowledge agents—to exchange information over available communication paths while retaining local identity, governance, archives, and decision-making authority.

Its central design question is:

> How can independent systems maintain useful, secure, and coherent communication across changing environments by coordinating multiple available communication paths without creating a central authority or mandatory shared infrastructure?

FOURCE-Link is an LKI architectural capability, not a new institution, archive, universal runtime, or required service. Its protocol specifications are intended to be open and independently implementable by systems outside LKI.

**Foundational invariant: Information can travel without authority, trust, ownership, or institutional status automatically transferring.**

## 2. Placement in the LKI architecture

The LKI architecture consists of institutional responsibilities and replaceable technical components. FOURCE-Link adds an explicit communication and interoperability responsibility alongside preservation, research, experimentation, collaborative intelligence, and stewardship.

| Institutional capability | Primary responsibility | Relationship to FOURCE-Link |
|---|---|---|
| Knowledge preservation | Preserve records, sources, provenance, and history | Supplies and receives information; retains local custody |
| Research and evaluation | Investigate questions, assess evidence, preserve uncertainty | Exchanges research packages without asserting their validity |
| Experimental laboratory | Execute reproducible experiments and simulations | Exchanges inputs, methods, outputs, and run manifests |
| Collaborative intelligence | Support synthesis and voluntary collaboration | Provides transport; model outputs remain proposals |
| Stewardship and governance | Define authority, permissions, review, accountability, and revocation | Defines rules under which nodes participate and accept changes |
| Communication and interoperability | Connect independent nodes and move information reliably | FOURCE-Link's institutional responsibility |

These are responsibilities, not a requirement for separate repositories, applications, or microservices.

### 2.1 Relationship to existing systems

| System | Responsibility | Explicit boundary |
|---|---|---|
| LKI | Institution, policies, stewardship, research environment | Does not delegate institutional authority to the transport fabric |
| Lumen | User-facing Research Desk, coordination, review surfaces, service navigation | May configure and observe exchanges; is not the transport authority or archive |
| Hoshi Engine | Source/artifact intake, provenance-preserving processing, retrieval, export, health within its adopted scope | May provide exchange adapters; caller-supplied actor fields do not establish authority |
| CUCFS | Separate storage research and qualified storage responsibilities | Not required for initial FOURCE-Link operation; not a network identity system |
| fource-md-kernel | Deterministic, domain-bounded contract validation | May validate adopted interchange contracts; does not own transport sessions |
| FOURCE-Link | Node-to-node communication, transport coordination, interoperability | Does not own records, institutional identity, epistemic assessment, or governance |

The communication fabric must remain replaceable. LKI must remain usable when FOURCE-Link, a carrier, a model provider, or a specialist subsystem is unavailable.

### 2.2 Optional capability, not critical-path dependency

The first functioning LKI must not depend on distributed synchronization, a mesh network, simultaneous multipath, or CUCFS qualification.

FOURCE-Link is an optional capability with explicit service boundaries. Ordinary local research, record preservation, review, export, and recovery must continue without it.

Distributed exchange can become more capable as its security, conflict, and recovery properties are demonstrated.

## 3. Design principles and invariants

1. **Node sovereignty:** each node controls its own identity, archive, policy, and participation.
2. **Voluntary exchange:** nodes may accept, restrict, suspend, or terminate communication.
3. **Non-transitive trust:** authentication of one participant does not authenticate its sources, claims, peers, or upstream institutions.
4. **Information/authority separation:** receiving information does not authorize a write, review decision, publication, or governance action.
5. **Local-first operation:** useful operation must remain possible without internet connectivity or a central relay.
6. **Interoperability:** specifications must be documented, versioned, and independently implementable.
7. **Replaceable carriers:** no single radio, network provider, or physical medium is indispensable.
8. **Preservation:** exchange must not silently overwrite local records or destroy provenance and history.
9. **Fail-closed trust boundaries:** authentication, authorization, integrity, and policy failures must not be bypassed for performance.
10. **Graceful degradation:** path loss should reduce capability predictably rather than create false completion.
11. **Inspectable behavior:** path selection, transfer state, failures, and recovery must be explainable.
12. **Measured optimization:** adaptive and coherence-aware features must demonstrate benefit against conventional baselines.
13. **Privacy by design:** expose only metadata required for a specific exchange.
14. **Accessibility:** ordinary users should not need to understand radios, routing, or protocol internals to perform an authorized exchange.

## 4. Logical architecture

FOURCE-Link is divided into six logical functions. These may be modules in one application or services in a later deployment; the architecture does not require six processes.

### 4.1 Node and session identity interface

Responsibilities:
- Identify a participating node within a defined namespace.
- Authenticate the peer using an explicitly supported credential mechanism.
- Negotiate protocol versions and supported capabilities.
- Establish session identifiers, expiry, and replay protections.
- Record the identity and credential context used for a session.
- Support credential rotation, suspension, and revocation through an adopted policy.

Node identity is not institutional authority. Authentication proves control of a credential under a defined scheme; it does not prove that the node is honest, that its operator is authorized for every action, or that its content is true.

The precise identity and credential formats remain to be specified separately.

### 4.2 Interchange and information envelope

Responsibilities:
- Carry structured messages and references to immutable information.
- Preserve source, provenance, version, and digest metadata.
- Support bounded manifests, chunking, and transfer identifiers.
- Identify content type and schema version.
- Distinguish transport receipt from local acceptance.
- Report conflicts, rejection, unsupported formats, and partial completion.

The envelope must reuse adopted LKI record and artifact conventions rather than creating a competing identity hierarchy.

### 4.3 Transfer and continuity manager

Responsibilities:
- Create and track transfer sessions.
- Divide large payloads into independently verifiable chunks.
- Track acknowledged ranges and completion state.
- Retry according to bounded policies.
- Resume after disconnection.
- Detect duplicate requests and replay attempts.
- Verify the complete object before reporting successful delivery.
- Produce a transfer manifest and outcome record.

A partially received object must never be represented as a complete, accepted record.

### 4.4 Adaptive Multipath Orchestrator (FAMO)

The FOURCE-Link Adaptive Multipath Orchestrator (FAMO) evaluates available communication paths and coordinates traffic allocation.

Responsibilities:
1. Discover available paths and their exposed capabilities.
2. Measure path performance and known failure dependencies.
3. Classify traffic according to delivery requirements.
4. Select one or more eligible paths.
5. Allocate, duplicate, stripe, or fail over traffic as appropriate.
6. Monitor changing conditions and reallocate traffic.
7. Coordinate path-specific retries and transfer continuity.
8. Respect energy, bandwidth, privacy, and policy limits.
9. Explain decisions and record observed outcomes.

FAMO is a transport coordinator. It cannot change institutional permissions, alter record identity, approve incoming content, or weaken security controls.

### 4.5 Signal and channel assessment

This function collects physical-layer measurements where hardware and drivers expose them, and communication-layer measurements from the transport stack.

Potential observations include:
- Received signal strength or amplitude.
- Signal-to-noise ratio where available.
- Frequency and timing stability where measurable.
- Phase information only where supported by hardware and interface.
- Noise, interference, and channel occupancy where exposed.
- Attenuation and observed path loss.
- Packet error and retransmission rates.
- Latency, jitter, loss, and goodput.
- Available capacity and congestion.
- Energy consumption where measurable.
- Path availability and observed recovery behavior.

The implementation must distinguish measured, estimated, inferred, and unavailable values. It must not imply access to raw phase, frequency, or spectrum measurements when the device exposes only coarse link statistics.

### 4.6 Observability and audit

Record sufficient information to reconstruct communication outcomes without unnecessarily recording private payload content.

Potential records:
- Session and transfer identifiers.
- Authenticated peer identifier and authentication-method reference.
- Negotiated protocol and capability versions.
- Path identifiers or privacy-preserving local references.
- Path-selection rationale and policy constraints.
- Chunk acknowledgments and integrity outcomes.
- Retry, failover, interruption, and recovery events.
- Final delivery and receiver-side acceptance status, when explicitly reported.

Audit records must distinguish local observations from peer assertions. They are not proof of institutional authorization unless validated against the relevant governance process.

## 5. Carrier architecture

FOURCE-Link is carrier-independent at the information and orchestration layers. Carrier adapters expose a common, bounded interface to the orchestrator.

### 5.1 Initial software carriers

Initial candidates:
- Wi-Fi networking.
- Ethernet and other wired IP networking.
- Bluetooth and Bluetooth Low Energy where supported and appropriate.
- Standard internet transports and optional relays.
- Removable-media exchange for disconnected or air-gapped operation.

The initial prototype should use existing operating-system networking interfaces. It should not require custom radios or privileged access to raw RF signals.

### 5.2 Future carrier research

Potential later adapters:
- Additional RF bands and dedicated radios.
- Free-space optical or other optical links.
- Acoustic communication for suitable environments.
- Specialized multi-radio and hybrid devices.

Each carrier must have a defined capability profile, security model, measurement availability, resource cost, and failure behavior.

### 5.3 Independence and shared failure domains

Two logical connections are not necessarily two independent paths. Wi-Fi and Bluetooth may share spectrum, antenna resources, power, or device constraints. Multiple IP routes may share the same access point, ISP, power source, or upstream infrastructure.

A path profile should therefore represent:
- Carrier and interface class.
- Local radio/device dependencies where known.
- Frequency band or medium where exposed.
- Network/provider dependencies where known.
- Shared power and hardware dependencies where known.
- Confidence in the independence assessment.

Unknown dependencies must remain marked unknown. FAMO must not count paths as independent merely because their interface names differ.

## 6. Multipath operation

FOURCE-Link supports three capability levels, introduced progressively.

### Level 1 — Redundancy and failover

A primary path carries traffic while one or more alternatives remain eligible. When degradation or failure crosses a defined policy threshold, the transfer manager moves eligible traffic to an alternative path.

Critical messages may be duplicated over sufficiently independent paths. Duplicate reception must be handled using message identifiers and replay protection.

### Level 2 — Simultaneous multipath

Multiple paths carry portions of the same exchange concurrently.

Possible strategies:
- Chunk striping across paths.
- Parallel independent object transfers.
- Selective duplication for critical control messages.
- Separate control and bulk-data paths.
- Path-aware scheduling based on measured capacity and latency.

Reassembly must verify the complete object against its manifest. The receiver must not accept partial or inconsistent assemblies.

### Level 3 — Adaptive orchestration

FAMO dynamically adjusts:
- Path selection.
- Allocation ratios.
- Redundancy.
- Chunk scheduling.
- Retry behavior.
- Energy/performance trade-offs.
- Traffic-class handling.

Adaptation must operate within explicit policy bounds. It may optimize delivery, but may not alter authorization or integrity requirements.

### 6.1 Conditions where multipath may be harmful

Simultaneous paths can reduce performance when coordination, duplicate traffic, reassembly, synchronization, energy use, or shared interference outweigh the additional capacity or resilience.

The system must be allowed to choose one path. Evaluation must report cases where multipath performs worse, not merely showcase favorable conditions.

## 7. Traffic classes and scheduling

Traffic classes express delivery requirements, not institutional rank or authorization.

| Class | Examples | Transport behavior |
|---|---|---|
| Critical control | Session control, security events, emergency coordination | Authenticated, bounded, acknowledged; redundant delivery only where justified |
| Identity and authorization | Credential rotation, access changes, revocation notices | Strong authentication, integrity, replay protection, explicit acknowledgment and expiry |
| Research records | Dossiers, source packages, experiment manifests | Reliable transfer, provenance preservation, integrity verification |
| Bulk artifacts | Large datasets, images, simulation outputs | Chunked parallel transfer when beneficial; resumable |
| Interactive collaboration | Shared work sessions, live review | Latency-aware path selection and bounded jitter |
| Routine synchronization | Optional indexes and non-urgent updates | Opportunistic, resource-aware, policy-limited |
| Disconnected exchange | Removable media and delayed forwarding | Verified manifests, replay-aware import, explicit receiver review |

No priority class bypasses receiver policy. An emergency or critical label does not create a write permission.

## 8. Coherence-aware measurement

FOURCE-Link may investigate coherence as a multi-domain analytical concept, but it must not collapse unrelated properties into one authoritative score.

### 8.1 Physical coherence

Concerns signal and carrier behavior:
- Stability and fluctuation.
- Synchronization.
- Interference and noise.
- Frequency/timing behavior.
- Channel variation and decoding reliability.

### 8.2 Communication coherence

Concerns the continuity of the exchange:
- Session stability.
- Path availability.
- Packet loss and retransmission.
- Latency and jitter.
- Routing and failover behavior.
- Transfer completion and recovery.

### 8.3 Informational coherence

Concerns the information and institutional state:
- Provenance preservation.
- Version identity.
- Manifest consistency.
- Conflicting records.
- Duplicate detection.
- Local acceptance and synchronization state.

These domains have different units, timescales, evidence sources, and control implications. They must remain separately observable.

CUC or related coherence mathematics may be tested as an optional model. Conventional networking metrics must remain available as baselines. A composite score must never substitute for authentication, authorization, integrity verification, or epistemic review.

## 9. Interoperability and record identity

A future FOURCE-Link interchange contract should support:
- Versioned message envelopes.
- Node and session references.
- Immutable record-version references.
- Optional artifact references where independent binary objects are required.
- Explicit digest algorithm and digest scope.
- Source and provenance references.
- Transfer and idempotency identifiers.
- Chunk manifests and completion status.
- Capability negotiation.
- Conflict and rejection reports.
- Expiry and replay controls.

### 9.1 Reuse of LKI identity decisions

The proposals in PR #31 (CUCFS storage-record lifecycle), PR #32 (LKI identity and lifecycle reconciliation), and PR #33 (architecture simplification audit) have now been merged into `main`. Their merge status records that the proposal documents are part of the repository; it does not by itself ratify their recommendations or implement their target behavior.

FOURCE-Link must reconcile with the reviewed and explicitly adopted outcomes of those documents before freezing an interchange contract. Until then:
- Do not freeze a competing identity schema.
- Do not assume every text record needs a separate artifact identity.
- Do not use a storage locator as a stable record identity.
- Do not treat CUCFS stalk_id as institution-wide identity.
- Do not infer provenance or truth from a digest.
- Do not upgrade legacy relationships into reviewed evidence relations.
- Preserve unknown and legacy semantics explicitly.

The interchange contract should be minimal and extensible. It should only require fields needed for safe exchange and unambiguous interpretation. In particular, keep `record_id`, `record_revision_id`, `artifact_id`, provider-scoped `storage_instance_ref`, mutable storage locator, transfer ID, and digest scope distinct. Do not choose between PR #32's Pattern A and Pattern B artifact identity models by implication; record the steward decision and update the PR #27 contract and examples consistently before publishing a wire schema.

### 9.2 Transport receipt versus institutional acceptance

At least four events must remain distinguishable:
1. **Transmitted:** sender attempted delivery.
2. **Received:** receiver obtained the bytes or message.
3. **Verified:** receiver validated the defined integrity and format requirements.
4. **Accepted:** receiver independently authorized local admission or use.

A transport acknowledgment cannot stand in for receiver acceptance.

## 10. Security and privacy architecture

Security is enforced at multiple boundaries.

### 10.1 Required controls

- Authenticated peer sessions using documented mechanisms.
- Explicit authorization for each consequential operation.
- Integrity verification for messages, manifests, and payloads.
- Replay protection and bounded idempotency.
- Credential rotation and revocation.
- Least-privilege carrier and service permissions.
- Safe parsing and bounded resource consumption.
- Secure handling of temporary and partial data.
- Explicit session expiry and disconnect behavior.
- Auditability of consequential transport decisions.

Cryptographic algorithms and exact credential formats must be selected in a separate threat-modelled protocol specification. This architecture does not prescribe an unreviewed custom cryptographic scheme.

### 10.2 Threat model

The design must consider:
- Impersonated or compromised nodes.
- Stolen or revoked credentials.
- Malicious or malformed payloads.
- Replay and duplicate delivery.
- Partial transfer and truncation.
- Path manipulation and downgrade attempts.
- Denial of service and resource exhaustion.
- Traffic analysis and metadata leakage.
- Compromised relays or carrier infrastructure.
- Malicious content that attempts to trigger unauthorized local actions.
- Conflicting or stale synchronization messages.

A successful connection is not evidence that the peer is benign.

### 10.3 Privacy

Collect the minimum metadata required for routing, security, and recovery. Avoid global tracking identifiers where local or scoped identifiers suffice. Provide explicit retention and visibility rules for operational logs. Do not expose detailed topology or location information to peers unless required and authorized.

## 11. Transfer continuity, conflict, and recovery

FOURCE-Link preserves transport continuity; it does not decide institutional record lifecycle.

### 11.1 Resumable transfer

A transfer manifest should eventually identify:
- Transfer ID.
- Sender and intended receiver context.
- Object or record-version reference.
- Content length and digest scope.
- Chunking parameters.
- Chunk digests or equivalent verifiable ranges.
- Protocol/schema version.
- Expiry and retry policy.
- Current acknowledged ranges.

The exact schema remains open. Resume requests must be authenticated and bound to the original transfer context. Reassembled content must be verified before delivery is reported complete.

### 11.2 Duplicate and idempotent operations

Repeated delivery of the same transfer operation must not silently create duplicate accepted records or repeat consequential side effects.

Transport idempotency and institutional record deduplication are related but distinct. The protocol must not merge distinct records merely because their payload digests match.

### 11.3 Conflicts

If two nodes hold different versions or competing records:
- Preserve both identities and provenance.
- Report the conflict explicitly.
- Do not select a winner based only on arrival time, node priority, or transport performance.
- Do not overwrite the receiver's accepted record.
- Refer resolution to the receiver's adopted review and governance process.

### 11.4 Interrupted exchange

When all paths become unavailable:
- Preserve transfer state according to local policy.
- Mark the exchange interrupted or pending.
- Do not report completion.
- Resume only after session and authorization requirements are re-established.
- Verify all received content before presenting it as complete.

Removable-media and delayed-forwarding exchanges must use the same integrity and receiver-acceptance distinctions.

## 12. Lumen and user experience

Lumen is the preferred user-facing entry point for ordinary LKI participation, but FOURCE-Link must not be inseparable from Lumen.

The intended experience:
- Show available communication status at an understandable level.
- Present peer identity and requested permissions clearly.
- Allow a user or authorized process to approve, decline, or hold an incoming exchange.
- Show transfer progress and whether content is partial, received, verified, or accepted.
- Explain interruptions and recovery without exposing unnecessary networking complexity.
- Provide advanced diagnostics for stewards and technical operators.
- Preserve an offline path for local work.

The user should not need to select modulation, radio channels, chunk sizes, or routing algorithms during ordinary use. Advanced configuration should be progressively disclosed.

Lumen may present FAMO decisions and diagnostics, but it must not silently grant the permissions those decisions require.

## 13. Hoshi, storage, and archive integration

FOURCE-Link may deliver information to Hoshi Engine or another receiver-side intake adapter. The receiving service must preserve source material and provenance according to its own adopted contracts.

Storage backends remain replaceable:
- Local filesystem or application storage.
- Existing Hoshi persistence.
- Browser-local workspace storage where appropriate.
- Qualified future storage adapters.
- CUCFS only within its demonstrated and qualified capabilities.

FOURCE-Link must not make CUCFS a prerequisite for exchange or imply that transport replication makes an unqualified storage engine durable.

No automatic multi-store synchronization should be introduced until identity, idempotency, conflict, withdrawal, retention, and recovery semantics have been reviewed and tested.

## 14. Implementation generations

### Generation 0 — Contract and threat-model preparation

- Reconcile LKI identity/lifecycle proposals.
- Define node/session concepts.
- Define transport/acceptance state distinctions.
- Select initial standard transports.
- Document threat model and trust boundaries.
- Identify what existing platform interfaces actually expose.

### Generation 1 — Carrier-independent two-node fabric

Build two independently configured software nodes with:
- Authenticated sessions.
- Version/capability negotiation.
- Structured message exchange.
- Integrity verification.
- Transfer IDs and idempotency.
- Bounded retries.
- Explicit receipt and acceptance states.
- Interrupt/resume behavior.
- Inspectable logs.

Use a simulated or ordinary single path first. Do not introduce adaptive AI.

### Generation 2 — Failover and simultaneous multipath

Add multiple simulated paths, then supported real interfaces:
- Failover.
- Redundant control delivery.
- Parallel chunk transfer.
- Reassembly and verification.
- Shared failure-domain modeling.
- Recovery tests.

### Generation 3 — Adaptive multipath orchestration

Add bounded path allocation based on observed metrics. Compare against fixed-path and failover baselines. Record the reason for each allocation change.

### Generation 4 — Predictive and coherence research

Test whether historical measurements improve allocation or recovery. Compare conventional metrics with any CUC-derived or composite model. Keep experimental optimization optional and reversible.

### Generation 5 — Additional physical carriers

Introduce specialized RF, optical, acoustic, or hybrid interfaces only when a concrete use case, hardware capability, and measurable benefit justify them.

## 15. Validation program

### 15.1 FL-001 — Independent Two-Node Exchange

Two independently configured nodes must:
1. Discover and authenticate one another.
2. Negotiate a supported protocol version.
3. Establish an authorized exchange.
4. Transfer a structured research dossier and manifest.
5. Preserve source and provenance references.
6. Verify content integrity.
7. Distinguish received, verified, and locally accepted states.
8. Interrupt and resume a transfer without silent corruption or duplicate side effects.
9. Report conflicting information without overwriting either version.
10. Demonstrate that each node independently controls local admission.

Success means neither node surrenders its identity, governance, or archive to participate.

### 15.2 FL-002 — Failover and Path Independence

Compare a single path with a primary/alternate configuration. Test path failure, degradation, recovery, and shared infrastructure dependencies. Verify that the system does not misrepresent correlated paths as independent.

### 15.3 FL-003 — Simultaneous Multipath

Compare single-path, failover, and parallel transfer under controlled bandwidth, latency, loss, and failure conditions. Measure goodput, completion time, overhead, energy, recovery, and integrity.

### 15.4 FL-004 — Adaptive Allocation

Evaluate dynamic scheduling under changing path conditions. Compare against fixed and non-predictive baselines. Record decisions, constraints, and adverse outcomes.

### 15.5 FL-005 — Independent Node Governance

Demonstrate that:
- A sender cannot force local admission.
- A receiver can reject or quarantine an exchange.
- Revoked credentials are not accepted after defined policy propagation/expiry constraints.
- Conflicting versions remain distinct.
- A node can withdraw from participation without surrendering its local archive.

### 15.6 Required metrics

At minimum:
- Delivery success rate.
- Goodput and completion time.
- Latency and jitter.
- Packet loss and retransmission.
- Energy use where measurable.
- Coordination and duplicate-traffic overhead.
- Failover and recovery time.
- Integrity verification outcomes.
- Resume correctness.
- Conflict handling correctness.
- Path independence confidence.
- User-visible clarity of transfer state.

Report baseline, test conditions, sample size, uncertainty, failures, and limitations. Do not claim resilience or optimization from a single successful demonstration.

## 16. Governance and change control

FOURCE-Link protocol specifications should be versioned and publicly reviewable. Independent implementations should be able to test conformance without adopting LKI governance.

Within LKI:
- Institutional policies determine who may authorize consequential actions.
- Node operators control local participation and admission.
- FAMO cannot expand its own permissions.
- Model-generated routing suggestions remain proposals unless implemented as bounded, testable policy.
- Security and compatibility changes require review and regression tests.
- Protocol deprecation must include a migration and interoperability plan.
- A transport feature must not silently change record lifecycle or institutional authority.

This document itself is proposed. It does not ratify governance, establish a protocol authority, or authorize implementation of unreviewed security-sensitive behavior.

## 17. Explicit non-goals

FOURCE-Link is not initially intended to:
- Replace the internet or global telecommunications infrastructure.
- Guarantee uninterrupted communication.
- Defeat deliberate jamming or denial of service.
- Create a centralized global trust network.
- Merge independent archives automatically.
- Replace LKI governance or record lifecycle.
- Require CUCFS, Lumen, Hoshi, or a particular AI provider.
- Require custom hardware for the first generations.
- Use every available communication path at all times.
- Treat a composite coherence score as proof of trust, truth, or authority.

## 18. Open decisions

The following remain unresolved and must be decided through review and testing:
1. Exact node identifier and credential model.
2. Initial wire/session protocol and supported transports.
3. Capability negotiation and version compatibility.
4. Minimal interchange envelope and relationship to adopted LKI record schemas.
5. Transfer manifest, chunking, idempotency, and expiry formats.
6. Authentication, authorization, revocation, and key-rotation procedures.
7. Privacy and retention rules for operational metadata.
8. Path independence and shared failure-domain representation.
9. Traffic-class policy and bounded scheduling behavior.
10. Storage adapter contract and receiver-side intake boundary.
11. Conflict reporting and local review workflow.
12. Offline/removable-media exchange profile.
13. Whether CUC-derived measurements add predictive value.
14. Conformance testing and independent implementation process.

## 19. Architectural conclusion

FOURCE-Link becomes part of the LKI architecture by giving communication and interoperability a clear, bounded responsibility. It connects independent participants without becoming their authority, archive, or mandatory infrastructure.

Its technical ambition is adaptive, coherence-aware multipath communication. Its institutional discipline is non-sovereignty, provenance preservation, voluntary exchange, local control, and reviewable behavior.

The system should make independent nodes more capable of cooperating without making them dependent on a central service or one another.

**The measure of success is not how much infrastructure FOURCE-Link controls. It is how much useful, trustworthy communication independent systems can achieve while retaining the freedom to govern themselves.**

---

**End of proposed architecture — v0.1.0**
