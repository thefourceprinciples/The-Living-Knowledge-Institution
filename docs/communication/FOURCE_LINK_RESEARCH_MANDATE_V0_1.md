# FOURCE-Link Research Mandate v0.1

**Project:** Living Knowledge Institution  
**Status:** Proposed research mandate — open for review  
**Version:** 0.1.0  
**Classification:** Architecture and research direction; not a ratified protocol or implementation contract  
**Working component name:** FOURCE-Link Adaptive Multipath Orchestrator (FAMO)

---

## 1. Purpose

FOURCE-Link investigates and develops an open, modular communication fabric through which independently governed systems, institutions, devices, and knowledge repositories can exchange information reliably without surrendering their identity, autonomy, archives, or governance.

Its central research question is:

> How can independent systems maintain reliable, secure, and coherent communication across changing communication environments by intelligently coordinating multiple available channels?

The objective is not to build another centralized network, universal operating system, or institutional authority.

The objective is to make communication more resilient, adaptable, transparent, and accessible while preserving the independence of participating nodes.

FOURCE-Link is developed within the Living Knowledge Institution as a research and engineering capability. Its protocol specifications should remain open, portable, and independently implementable.

## 2. Institutional relationship

FOURCE-Link occupies a bounded role within the LKI architecture.

| System | Responsibility |
|---|---|
| LKI | Institutional environment, research, stewardship, and governance |
| Lumen | User-facing interaction, coordination, and service navigation |
| CUCFS | Storage research and qualified storage responsibilities |
| Hoshi Engine | Intake, provenance-preserving processing, retrieval, and export within its adopted scope |
| FOURCE-Link | Communication, transport coordination, and interoperable exchange |

These boundaries are intentional.

FOURCE-Link must not:
- Become the authoritative owner of institutional records.
- Define the identity or governance of participating institutions.
- Make epistemic judgments about transmitted information.
- Grant trust or authority merely because a connection succeeds.
- Require participating systems to adopt LKI's internal architecture.
- Become a prerequisite for ordinary LKI operation.

FOURCE-Link transports information. Participating systems independently determine what they accept, preserve, review, publish, or act upon.

**Foundational principle: Information can travel without authority transferring.**

## 3. Foundational objectives

FOURCE-Link shall investigate six objectives.

### 3.1 Interoperability

Enable independently implemented systems to exchange structured information through documented, versioned interfaces.

A participant should not need to use Lumen, CUCFS, Hoshi Engine, a particular AI provider, or a particular operating system to participate.

### 3.2 Adaptive communication

Allow communication to use one or multiple available paths according to measured conditions and the requirements of the information being transmitted.

The system should be capable of:
- Selecting a suitable communication path.
- Maintaining alternative paths.
- Using multiple paths simultaneously when beneficial.
- Allocating traffic dynamically.
- Detecting degradation and reallocating traffic.
- Preserving transfer state during interruption.
- Resuming interrupted transfers when connectivity returns.

Using every available path is not an objective in itself. Selecting the appropriate combination is.

### 3.3 Resilience

Communication should degrade gracefully rather than fail unnecessarily when one path becomes unreliable or unavailable.

Redundancy, failover, parallel transfer, retransmission, and resumable exchange should be independently testable capabilities.

No architecture should assume that any communication medium is permanently available or immune to interference.

### 3.4 Security and independence

Participating nodes must retain control over:
- Their identity.
- Their authentication credentials.
- Their local archives.
- Their institutional policies.
- Their authorization decisions.
- Their participation and withdrawal.

Successful transport does not establish the trustworthiness of a sender or the truth of a message.

### 3.5 Transparency

Communication decisions should be inspectable.

The system should record sufficient information to explain:
- Which paths were available.
- Which paths were selected.
- Why traffic was allocated in a particular way.
- Which paths degraded or failed.
- What recovery actions occurred.
- Whether the exchange completed and passed integrity verification.

### 3.6 Practical accessibility

The architecture should work with existing devices and communication infrastructure wherever possible.

Early development should favor software, existing radios, standard networking interfaces, and portable implementations rather than requiring custom hardware.

Technical complexity should remain behind approachable user-facing workflows.

## 4. Communication architecture

FOURCE-Link should be organized into distinct functional layers.

### 4.1 Information and governance interface

Responsible for the structured exchange of information and the boundaries governing that exchange.

Expected responsibilities include:
- Node identification and authentication.
- Exchange permissions and capabilities.
- Message and transfer metadata.
- Provenance preservation.
- Integrity verification.
- Protocol version negotiation.
- Replay protection and message identification.
- Explicit rejection and conflict reporting.

The interface must distinguish transport authorization from institutional authority.

A node may be authenticated and permitted to transmit without being authorized to alter another node's records.

### 4.2 Adaptive communication coordination

The proposed FOURCE-Link Adaptive Multipath Orchestrator (FAMO) coordinates available communication paths.

Its responsibilities are:

1. Discover available paths.
2. Measure their performance and relevant failure characteristics.
3. Classify traffic according to its requirements.
4. Select suitable paths.
5. Allocate traffic across selected paths.
6. Monitor changing conditions.
7. Reallocate traffic when conditions change.
8. Maintain transfer continuity.
9. Report its decisions and outcomes.

FAMO does not own identity, institutional governance, or durable knowledge storage.

### 4.3 Signal and channel assessment

The system should support measurement of relevant physical and communication characteristics, including:

- Signal amplitude and strength.
- Frequency stability.
- Phase and timing stability where measurable and relevant.
- Noise and interference.
- Attenuation.
- Packet loss and error rates.
- Latency and jitter.
- Available throughput.
- Energy consumption.
- Channel availability and recovery behavior.

Not every measurement will be available through every hardware or operating-system interface.

The system must explicitly represent unavailable measurements rather than inventing values.

### 4.4 Carrier interfaces

The architecture should permit modular carrier implementations.

Initial candidates:

- Wi-Fi.
- Ethernet and other wired networking.
- Bluetooth and Bluetooth Low Energy where supported.
- Internet-based relays and standard networking transports.
- Removable-media transfer for disconnected environments.

Future research candidates:

- Additional radio-frequency bands and dedicated radios.
- Optical and free-space optical communication.
- Acoustic communication where appropriate.
- Specialized hardware and hybrid carrier systems.

These are potential interfaces, not a requirement to implement every medium.

Radio-frequency communication is the recommended initial physical research direction because existing devices already provide substantial infrastructure. However, the first software prototype should remain carrier-independent.

## 5. Adaptive multipath strategy

FOURCE-Link should investigate three progressively more capable communication modes.

**Mode 1 — Redundancy and failover**

Maintain alternative communication paths and move traffic when the primary path becomes unavailable or unsuitable.

**Mode 2 — Simultaneous multipath**

Use multiple paths concurrently, distributing data or duplicating selected messages according to their requirements.

**Mode 3 — Adaptive orchestration**

Continuously evaluate path conditions and dynamically allocate traffic based on measured performance, reliability, energy requirements, latency, and recovery characteristics.

Predictive optimization belongs to a later research stage.

The system must not assume that multiple logical connections represent independent physical paths. Shared radios, frequency bands, power supplies, network infrastructure, and upstream providers may create common failure domains.

Path independence must therefore be measured or explicitly marked as unknown.

## 6. Traffic classes

Different information requires different delivery strategies.

| Traffic class | Desired behavior |
|---|---|
| Emergency control | Redundant delivery across sufficiently independent paths |
| Authentication and revocation | Authenticated, integrity-protected, acknowledged delivery with replay protection |
| Research records | Reliable delivery with provenance and integrity preservation |
| Large datasets | Parallel chunk transfer where beneficial |
| Live collaboration | Low-latency path selection and continuity |
| Routine synchronization | Opportunistic, energy-conscious delivery |
| Interrupted transfers | Persistent transfer state, verification, and resumption |

Traffic priority must not bypass authentication, authorization, integrity checks, or institutional governance.

Emergency priority is a transport scheduling property, not permission to override another node's policies.

## 7. Coherence-aware communication

FOURCE-Link will investigate whether coherence-related measurements improve communication decisions.

Three distinct timescales must remain separate.

**Physical coherence:** Signal stability, interference, synchronization, modulation, and decoding.

**Communication coherence:** Connection stability, routing, retransmission, continuity, and recovery.

**Informational coherence:** Provenance, record consistency, synchronization, conflicting information, and institutional boundaries.

These are separate measurement and control domains.

A single coherence score must not replace their underlying measurements.

CUC may be investigated as a supplementary analytical framework. Its value must be demonstrated experimentally rather than assumed.

In particular:
- Good signal quality does not establish sender trust.
- Successful decoding does not establish information accuracy.
- Successful delivery does not establish institutional acceptance.
- Similarity between records does not establish that they should be merged.

Cryptographic authentication and integrity verification remain mandatory regardless of channel quality or coherence measurements.

## 8. Interchange and information preservation

FOURCE-Link must eventually define a versioned interchange contract.

The contract should support:
- Structured messages and transfer manifests.
- References to immutable record versions.
- References to independently stored artifacts where necessary.
- Content digests with explicitly defined scope.
- Provenance and source references.
- Transfer identifiers and idempotency.
- Chunked transfer and resumable exchange.
- Explicit conflict and rejection reporting.
- Protocol and schema version compatibility.

It must reuse adopted LKI identity and lifecycle contracts wherever applicable.

It must not invent a competing institutional record identity, storage-instance identity, or archive lifecycle.

In particular:
- A CUCFS `stalk_id` remains a volume-local storage-instance identifier.
- A mutable storage locator is not a permanent record identity.
- A digest demonstrates integrity against a specified byte sequence, not authenticity, truth, or authority.
- Conflicting records must remain distinguishable.
- A receiving node independently decides whether information enters its archive.

FOURCE-Link is not an automatic archive-merging system.

## 9. Security invariants

The following are non-negotiable design requirements.

1. No unauthenticated node may be treated as an authenticated participant.
2. No transport optimization may silently weaken authentication or integrity.
3. No successful transfer may automatically authorize a write or institutional decision.
4. No remote participant may silently replace or erase an accepted local record.
5. No model or communication subsystem may grant itself authority.
6. No path-quality measurement may substitute for cryptographic verification.
7. Interrupted or partially completed transfers must not be presented as complete.
8. Repeated messages and retries must be handled with explicit replay and idempotency protections.
9. Transfer metadata must not unnecessarily expose private institutional or personal information.
10. Nodes must retain the ability to refuse, suspend, or terminate participation.

Security failures must fail closed at the relevant trust boundary.

## 10. Research and implementation sequence

Development should proceed through measurable generations.

### Generation 1 — Carrier-independent software fabric

Build a two-node simulation and software prototype.

Establish:
- Node identity and authenticated sessions.
- Structured exchange.
- Message integrity.
- Transfer identifiers.
- Retry and interruption handling.
- Explicit acceptance and rejection.
- Transfer logs and reproducible tests.

No custom hardware is required.

### Generation 2 — Redundancy and simultaneous multipath

Introduce multiple simulated and then actual communication paths.

Test:
- Failover.
- Parallel transfer.
- Redundant delivery.
- Chunk allocation.
- Recovery after path interruption.
- Shared failure-domain detection.

### Generation 3 — Adaptive orchestration

Introduce dynamic path allocation and measurable optimization.

Evaluate:
- Throughput and goodput.
- Latency and jitter.
- Reliability.
- Recovery time.
- Energy consumption.
- Coordination overhead.
- Performance under changing channel conditions.

### Generation 4 — Predictive coherence research

Investigate whether historical measurements can predict degradation and improve path allocation.

Evaluate CUC-related measurements as optional predictors or diagnostic tools.

Retain explicit baseline measurements so that any claimed improvement can be independently evaluated.

### Generation 5 — Additional physical carriers

Investigate dedicated RF, optical, acoustic, and hybrid hardware interfaces where a demonstrated use case justifies them.

Hardware expansion must follow evidence of practical benefit rather than precede it.

## 11. Initial validation experiment: FL-001

**Name:** Independent Two-Node Exchange  
**Status:** Proposed first validation target.

Two independently configured nodes must demonstrate the ability to:

1. Discover and authenticate one another.
2. Establish an authorized exchange.
3. Transmit a structured research dossier.
4. Preserve source and provenance metadata.
5. Verify transmitted content integrity.
6. Use multiple available paths when the test configuration supports them.
7. Continue or recover when one path fails.
8. Resume interrupted transfers without silently duplicating or corrupting records.
9. Identify conflicting incoming information without overwriting either version.
10. Independently decide whether received information enters the local archive.

### Required comparison

The experiment should compare:

- Fixed single-path communication.
- Single-path communication with failover.
- Simultaneous multipath communication.
- Adaptive multipath communication when implemented.

### Measurements

At minimum:

- Successful delivery rate.
- Goodput.
- End-to-end latency.
- Packet loss and retransmission overhead.
- Recovery time.
- Energy consumption where measurable.
- Coordination overhead.
- Integrity verification results.
- Behavior under shared and independent failure conditions.

### Initial success criterion

Neither node must surrender its identity, governance, or archive to participate.

The experiment must demonstrate that communication can remain useful under changing path availability while preserving information integrity and independent acceptance decisions.

The experiment must also document conditions where multipath performs worse than single-path communication.

FOURCE-Link succeeds by choosing appropriate paths, not by maximizing path count.

## 12. Boundaries and non-goals

FOURCE-Link is not initially intended to:

- Replace the internet.
- Build a new global telecommunications infrastructure.
- Guarantee uninterrupted communication.
- Defeat deliberate interference or jamming.
- Create a universal network operating system.
- Require specialized hardware.
- Replace institutional archives.
- Automatically synchronize or merge all participating records.
- Establish a global trust hierarchy.
- Make autonomous institutional decisions.
- Require AI-driven optimization for ordinary communication.

These may be subjects for separate future research, but they are not prerequisites for the first functioning system.

## 13. Architectural dependencies and review gates

FOURCE-Link development must respect the existing LKI architecture review.

Relevant outstanding proposals include:

- PR #31: CUCFS record lifecycle state machine.
- PR #32: LKI identity and lifecycle reconciliation.
- PR #33: Apophatic architecture simplification audit.

These remain proposals until reviewed and adopted.

Before freezing the interchange contract, the project must reconcile:

1. Stable institutional record identity and immutable record versions.
2. Optional artifact identity and references.
3. Provider-specific storage references.
4. Storage lifecycle versus institutional review and revocation.
5. Authentication and authorization boundaries.
6. Transfer idempotency and conflict semantics.
7. Interrupted-transfer recovery.
8. Ownership of durable storage and archival decisions.

FOURCE-Link may proceed with simulation and isolated transport experiments while these questions are reviewed. It must not assume unresolved institutional semantics.

Distributed archive synchronization must remain outside the institutional critical path until its safety and recovery behavior are demonstrated.

## 14. Open research questions

The following questions remain deliberately open:

1. Which existing networking interfaces provide genuinely independent communication paths?
2. How should path independence and shared failure domains be represented?
3. When does simultaneous multipath outperform failover?
4. How much coordination overhead is acceptable?
5. Which traffic classes benefit from redundancy rather than parallel transfer?
6. How should channel-quality measurements influence allocation without creating false confidence?
7. Can coherence measurements provide predictive value beyond conventional networking metrics?
8. How should nodes negotiate capabilities without exposing unnecessary information?
9. What is the smallest practical interchange contract?
10. How can disconnected nodes exchange information safely and resume later?
11. Which existing protocols should be reused rather than reinvented?
12. What hardware capabilities are genuinely necessary beyond the software-first generations?

Answers must be supported by documented tests, measurements, or clearly identified uncertainty.

## 15. Governing principle

FOURCE-Link should make independent systems more capable of communicating without making them more dependent on one another.

Its architecture should support cooperation without compulsory centralization, resilience without claims of invulnerability, and information exchange without automatic transfer of authority.

It should remain modular enough to evolve, simple enough to implement, transparent enough to inspect, and open enough for independent institutions to adopt.

**The ultimate measure of success is not how much communication infrastructure FOURCE-Link controls. It is how much useful, trustworthy communication independent systems can achieve while retaining the freedom to govern themselves.**

---

**End of mandate — v0.1.0**

**Review status:** Proposed. No protocol, schema, governance, or implementation decision is ratified by this document.
