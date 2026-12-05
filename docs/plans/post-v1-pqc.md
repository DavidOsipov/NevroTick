# Post-V1 post-quantum cryptography plan

| Field | Value |
| --- | --- |
| Document | NV-PQC-001, revision 1.1 |
| Date | 5 December 2026 |
| Roadmap workstream | [PQC-0](../../ROADMAP.md#pqc-0--post-v1-cryptography-migration) |
| Owner decision | [OD-24](../nevrotick-owner-decisions.md#28-od-24--post-v1-post-quantum-cryptography) |
| Status | Deferred until after actual V1 release and CLK-C01; before KHR-0; planning only; no provider, dependency, runtime policy or implementation adopted |
| First implementation checkpoint | PQC-C01: implemented and qualified hybrid NTS-KE capability for a precisely declared profile |
| Source baseline inspected | `64a70291401988cdec5f50ce534939fca025d536`; rebind to the actual candidate before implementation |

## 1. Decision, scope and scheduling

David's 5 December 2026 decision places PQC implementation in the post-V1 roadmap.
His assessment is that recording ordinary time traffic now and decrypting it much
later has low impact for NevroTick. This is the owner's risk assessment for that
specific use case, not a claim that every NevroTick cryptographic dependency has
the same exposure. It supersedes the earlier assistant recommendation to make
hybrid NTS-KE a V1 objective.

PQC-0 is a separately tracked deferred workstream. It introduces no new V1
implementation, acceptance or release blocker. The initial revision left its
serial placement unassigned. David's subsequent [OD-24 §28.1 amendment](../nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026)
selects CLK-C01 → PQC-0 / PQC-C01 → KHR-0: the current explicit CNG provider and
missing negotiated-group evidence make it more than a simple upgrade (§3).
The full order is NTS-SRV → MATH → TRUST → MT → CLK → PQC → Khronos/Ananke →
GeoIP → Android. [ROADMAP](../../ROADMAP.md) and the [development plan](development-plan.md#7-next-executable-task-for-a-development-agent)
retain the ordinary next task and current holds. No task below is activated by
publishing this document.

The first useful implementation scope is hybrid key establishment for NTS-KE,
with strict existing peer authentication and explicit evidence of the negotiated
group. Full post-quantum certificate authentication, Roughtime signatures and
publication trust are separate later decisions. The first checkpoint must not be
marketed as a fully post-quantum time service or product.

The planning outcome is concrete enough for a future bounded implementation
slice, while provider admission, exact versions, policy defaults, compatibility
behavior and native qualification remain open. Reuse the existing Engine,
crypto-feasibility, storage and Windows task owners. This work creates no new
generic crypto framework, plugin registry, configuration UI or receipt system.

## 2. Threat scope and what a hybrid exchange changes

[RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html) separates TLS-protected
NTS key establishment from subsequent NTP packets protected with negotiated
symmetric AEAD. NTP header timestamps remain visible. Adding a hybrid TLS group
changes establishment of the NTS traffic keys; it does not run a KEM for every
NTP packet or change the meaning of authenticated time.

| Exposure | Assessment for this workstream | Consequence for the plan |
| --- | --- | --- |
| Passive recording of old ordinary time exchanges | Owner-assessed low impact. Much time information is already public; later recovery cannot retroactively alter a clock decision already made. The last statement is an inference about completed effects, not a cryptographic guarantee. | Post-V1 scheduling is accepted. Avoid claiming a general confidentiality emergency from the Rust ecosystem discussion. |
| Recovery of still-usable association keys or cookies | Distinct from merely reading old timestamps. Usability depends on actual retained secrets, server state, current policy and original lifetime. | Preserve key ages, cookie custody, replay defenses and strict restoration. Do not apply the low-impact assessment to every retained secret. |
| A live break of key establishment or peer signatures | Could undermine current authentication or key secrecy. Hybrid key establishment alone does not replace classical certificate signatures. | Track KEX and authentication independently; material compromise enters the existing security decision process. |
| Traffic analysis and retained diagnostics | Endpoint identity, activity, timing and any protected extension data can have separate privacy value. Hybrid KEX does not conceal all transport metadata. | Retain minimization and redaction; inventory concrete retained data before making privacy claims. |
| Long-lived storage roots, catalogue/update/package signatures | Their useful or trusted lifetime can exceed a single NTS association. Their verification and recovery owners differ. | Inventory and plan separately under existing storage and release owners; no automatic inclusion in the low-impact time-traffic assessment. |
| Incorrect source time, delay, correlated operators or local clock effects | Cryptographic authentication does not establish correct time or bounded delivery delay. Multiple operators also need not be independent against a common cryptographic break. | Keep existing source selection, quorum, freshness and broker authority checks. Quorum is not a substitute for future authentication migration. |

[RFC 9954](https://www.rfc-editor.org/rfc/rfc9954.html) supplies the TLS hybrid
design framework. [RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html)
standardizes the ECDHE/ML-KEM groups. `X25519MLKEM768` is the preferred candidate
to investigate for this plan, not an admitted provider or selected runtime
default. Its hybrid design must come from a maintained implementation of the
standard; NevroTick will not write a KEM, hybrid combiner, TLS construction or
replacement signature algorithm.

The relevant claims must remain separate:

1. **Key establishment:** the group actually negotiated in a completed handshake,
   including the defined classical and ML-KEM components for a hybrid group.
2. **Peer authentication:** the actual full-handshake authentication basis,
   certificate validation and applicable signature algorithms. Classical
   authentication remains labelled classical even with hybrid KEX.
3. **Packet protection:** the negotiated NTS AEAD and its actual key construction.
4. **Current eligibility:** current source identity, policy generation, original
   authentication age, current local trust assessment and packet freshness.

An offered group, installed Windows primitive, provider feature, cipher-suite
name or server-directory label cannot stand in for any completed-handshake fact.

## 3. Inspected source baseline and authority

These are source observations at the pinned baseline, not production or native
qualification claims. The future implementation owner must inspect the then
current source and reconcile changes before using this map.

| Boundary | Inspected source or canonical owner | Baseline and implementation implication |
| --- | --- | --- |
| Engine dependency graph | [Engine manifest](../../crates/nevrotick-engine/Cargo.toml), [workspace manifest](../../Cargo.toml) | The opt-in `ke-association-prototype` uses pinned `rustls = 0.23.46`, `rustls-cng-crypto = 0.1.2` and `rustls-platform-verifier = 0.7.1`, with defaults disabled. Local provider/verifier patches are part of the exact graph. A new upstream default does not replace them. |
| TLS provider and transport | [NTS-KE transport](../../crates/nevrotick-engine/src/nts_ke_experiment/transport.rs) | Explicit `rustls_cng_crypto::default_provider()` is passed to `builder_with_details`; the code changes cipher-suite ordering, not the supported KX group set. TLS 1.3 and `ntske/1` are required; resumption and early data are disabled. |
| Supported KX groups | [Vendored provider KX](../../tools/crypto-cng-lifecycle/vendor/rustls-cng-crypto/src/kx.rs) | The group list is `X25519`, `SECP256R1`, `SECP384R1`. The inspected route has no hybrid ML-KEM group. An otherwise ordinary Rustls version or feature change does not add one to this explicit provider. |
| Completed-TLS evidence | [Strict profile](../../crates/nevrotick-engine/src/nts_ke_experiment/profile.rs) | Existing `StrictProfile` carries native receipt/time provenance and the original handshake bracket. It must not be described as already carrying the proposed negotiated PQ group/authentication evidence. Those producers and consumers need explicit source work. |
| Packet AEAD and exporter | [Architecture §18.7.3](../windows-time-architecture.md#1873-nts-packet-aead-entropy-and-parser-reuse) | Current route fixes AEAD ID 15, `AES_SIV_CMAC_256`, using `Aes128Siv` with a 32-byte total key. The exporter label, five-byte protocol/AEAD/direction context and separate directional keys are existing contracts. |
| Provider and licence admission | [Architecture §18.7.1](../windows-time-architecture.md#1871-license-gate-and-finite-provider-choice), [crypto feasibility task](../../tasks/s0.1-crypto-feasibility.md) | CNG is the current finite candidate route. Existing alternative-provider and native holds remain. Wrapper licensing cannot establish compatibility of the complete graph. |
| NTS lifetime and local trust | [Architecture §7.4](../windows-time-architecture.md#74-nts-implementation-contract), [OD-04 §6.8](../nevrotick-owner-decisions.md#68-ordinary-nts-authentication-and-trust-lifetime--1-december-2026) | Original full-authentication/key lifetime is at most 48 hours; renewal is jittered over 23–24 hours and due by 24 hours. Local trust grants last at most 60 seconds from assessment start, with 30-second reassessment. Unknown continuity supplies no age authority. |
| Selective protected restoration | [OD-04 §6.8.1](../nevrotick-owner-decisions.md#681-protected-selective-restoration--2-december-2026), [architecture §12.1.2](../windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback), [storage task](../../tasks/windows-protected-storage.md) | Only the exact committed encrypted/authenticated snapshot is eligible for inactive loading and fresh admission. Original age and current policy/algorithm binding remain necessary; prior grants and outstanding requests do not revive. RTC time is not proof of elapsed age. |
| Windows, runtime and clock effects | [Windows task](../../tasks/windows11-integration.md), [Engine task](../../tasks/engine-transport-pilot.md), [architecture](../windows-time-architecture.md) | Existing separation of network engine, pure Core, privileged broker, UI and lifecycle helper remains. PQ evidence does not create sample eligibility or clock authority. |

The [Rust Foundation article](https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/)
is a useful trigger for this inventory. Its ecosystem discussion is not evidence
that NevroTick's explicit provider acquired a new group. Dependency maintenance
and relevant security advisories retain their normal owners and urgency; this
post-V1 decision does not defer ordinary security fixes.

### 3.1 Packet AEAD is a separate decision

[RFC 5297](https://www.rfc-editor.org/rfc/rfc5297.html) splits the AES-SIV key
into two equal component keys. The algorithm name's suffix is the total key
length, not the AES component-key length.

| IANA AEAD ID | Algorithm | Total key bytes | Component keys | Status here |
| --- | --- | --- | --- | --- |
| 15 | `AEAD_AES_SIV_CMAC_256` | 32 | Two AES-128 keys | Existing route; preserve its independent protocol and vector evidence. |
| 17 | `AEAD_AES_SIV_CMAC_512` | 64 | Two AES-256 keys | Possible separate feasibility item; not adopted by this plan. |

RFC 8915 requires NTS servers to support ID 15. It permits negotiation of other
offered AEADs; a server may select any algorithm offered by the client. Therefore
ordering an offer is not evidence of the selected strength. Check the current
[IANA AEAD registry](https://www.iana.org/assignments/aead-parameters) and
[NTS registry](https://www.iana.org/assignments/nts) at implementation time.
Cookie encryption is a server responsibility and need not use the packet AEAD;
the client cannot infer its implementation from the packet negotiation.

Do not make AES-256-SIV support a hidden prerequisite for scoped hybrid KEX, or
describe present AES-128-SIV as equivalent to a broken classical public-key
algorithm. If stronger symmetric protection is selected later, separately admit
the algorithm, key lengths, exporter binding, parser/state representation,
vectors and interoperability. No substitution with AES-GCM-SIV is permitted.

## 4. Delivery packages and finite exits

All packages below are **planned and deferred**, with no execution evidence from
this documentation change. Reuse the existing task for each affected owner and
record a compact source/candidate, scope, budget, result and next-action entry.
One coordinator owns integration; one writer owns the Cargo graph and each
shared state schema. Independent implementation slices begin only after their
shared contracts are settled.

| Package | Existing owner and work | Exit and dependency |
| --- | --- | --- |
| **PQC-W01 — baseline and finite feasibility** | Crypto-feasibility/Engine owners rebind the source map, supported Windows profiles, exact graph/licences, upstream status, needed group APIs and controlled peer availability. Declare the review routes, total work/time/resource budget and allowed evidence before beginning. | A dated disposition: viable candidate with evidence and remaining gates; blocked with a concrete missing prerequisite; or no adoption with reasons. A bounded review may finish in any of these states. It cannot complete PQC-C01. Stop dependent work on budget exhaustion or an unadmitted route; re-enter only on changed relevant evidence or a new authorized bounded slice. |
| **PQC-W02 — provider and profile decision** | Crypto, dependency, Windows and security owners compare the smallest maintained provider route that preserves existing TLS/verifier/exporter contracts. Freeze the exact source/feature/native graph, supported targets, intended service token, lifecycle and negotiation policy. Use the existing decision procedure for material unresolved tradeoffs. | One admitted candidate and explicit scoped profile, with a qualified classical comparison baseline. If no compatible provider exists, leave implementation blocked/deferred; do not relabel classical operation as PQ completion. Depends on W01. |
| **PQC-W03 — completed-handshake evidence and negotiation** | Engine TLS/strict-profile owners implement actual negotiated-group and authentication provenance, bounded handshake/HRR behavior, strict Windows validation, exporter and current-policy admission under §5. | Source-level positive/refused controls reach the real producer and consumers, preserving classical-compatible behavior where selected. No inferred PQ facts or weaker retries. Depends on W02. |
| **PQC-W04 — association, restore and policy transitions** | Engine association/UDP, storage and policy owners bind those facts to the current association and optional committed snapshot. Implement the original-age, migration and generation rules in §6 through existing guarded constructors/consumers. | Changed policy, cancellation, restart and restore cases cannot publish obsolete or incorrectly classified state; useful current-policy neighbors still work. Depends on W03's settled evidence contract. |
| **PQC-W05 — observations and controlled interoperability** | Engine diagnostics/presentation and crypto QA owners expose the separate facts in existing redacted status paths. Use controlled peers with independently declared TLS/group/AEAD/authentication configuration and exact build identity. | Actual hybrid and permitted classical outcomes, strict refusal, exporter-to-protected-packet flow and truthful presentation are observed. A public service advertisement supplies no pass. Depends on W03/W04; no new configuration UI is required. |
| **PQC-W06 — Windows, resources and independent qualification** | Existing Windows, security and performance owners qualify the frozen integrated candidate on the supported profiles. Reconcile affected CHECK-11/21/26/27 and other reached trust/custody requirements, the case matrix and native resource ownership. | Required evidence, independent review, compatibility limitations and residual classical authentication are recorded. Only an implemented and qualified scoped profile can close PQC-C01. Depends on W05 and applicable prerequisites. |
| **PQC-W07 — later authentication and trust migration** | Existing certificate/trust, Roughtime, storage, catalogue and release owners separately inventory and decide signature/root/format/platform migration under §9. | Separate bounded decisions and later milestones. These remain visibly deferred; they are not silently folded into, or represented as completed by, PQC-C01. |

### 4.1 Provider selection constraints

The feasibility result must identify actual maintained code and supported APIs,
not merely an algorithm present in an OS or library catalogue. Windows CNG
primitives and Schannel TLS are different integration routes. New Windows ML-KEM
support by itself proves neither RFC 10024 TLS integration nor usable exporters,
peer validation, cancellation or deployment on every supported profile.

Retain the current GPL-2.0-only Core/Engine and approved GPL-3.0-only GUI grants.
Review complete transitive, vendored, native, generated, build and proc-macro
inputs for the selected features/target. A compatible wrapper licence does not
erase an incompatible mandatory dependency; a new process boundary is not an
assumed licence remedy. Previously held providers stay held until their actual
admission issue is resolved through the existing owner.

Preserve [OD-19's 14-day registry cooldown](../nevrotick-owner-decisions.md#23-od-19--14-day-registry-dependency-cooldown)
and the configured dependency workflow. A recently published version or new
default is research evidence, not an admitted upgrade or policy exception.
Record exact Rustls/provider/verifier versions and patches, native DLL/source
identity, SDK/toolchain, feature unification and relevant advisories. Verify
required export and group-observation APIs before investing in integration.

The Windows target remains `x86_64-pc-windows-msvc`, with the accepted
**x86-64-v3** minimum and existing hardening requirements. Do not substitute v4,
`native`, ambient flags or a global AES/VAES requirement. Qualify actual provider
dispatch, minimum-CPU operation, native handle/secret lifetime and the declared
Windows 11 26H2 / Windows Server 2025 Desktop Experience profiles. Existing TLS
cipher-suite preference is separate from KX choice and remains unchanged unless
its own owner approves a justified change.

## 5. NTS-KE integration contract

### 5.1 Ownership and evidence

The existing Engine path remains policy/source selection → explicit TLS provider
and strict Windows verifier → completed NTS-KE/exporter → checked profile and
association → authenticated fresh UDP exchange → ordinary source/Core admission
→ existing broker guards. Each actual producer must supply its fact; consumers
must not reconstruct authority from a display string or configuration offer.

Extend the current private checked profile/association representation as needed,
rather than introducing a parallel PQ receipt hierarchy. The implementation
must retain actual negotiated group, full-handshake authentication basis, packet
AEAD and issuing/current policy identity with unambiguous semantics. Identify
which fields are immutable original evidence and which require current-state
checks. The precise data types and any persisted schema version are settled in
W02/W04; raw strings or unknown numeric values cannot acquire hybrid status.

Constructors must reject absent, inconsistent or unsupported required facts.
Direct callers, migrations and restored records use the same checked admission
path. Existing validated immutable values need not be reparsed at every call,
but transformations and changed policy/generation require their own guard.
Provider identity and offered groups are useful diagnostics, not substitutes
for completed TLS evidence. A hybrid KEX claim must cite the actual negotiated
standard group, while authentication remains separately classified.

### 5.2 Strict trust and exporter continuity

Preserve TLS 1.3, `ntske/1`, source hostname/identity, complete chain and signature
validation, candidate-time handling, strict required revocation/status policy
and the original native receipt/handshake bracket. A hybrid-capable public peer
does not justify a private root, self-signed exception, permissive verifier or
global Windows trust-policy change. Retain usable current cached trust evidence
only under the existing strict-trust rules.

Preserve the complete KE request/flush/response contract, admitted protocol and
AEAD selection, `EXPORTER-network-time-security`, the correct protocol/AEAD/
direction context, and separate C2S/S2C keys of the selected AEAD's required
length. The independently specified exporter/AEAD flow must reach a valid
protected NTP exchange. Cipher-suite names and TLS success alone cannot prove
this binding. Keep resumption and 0-RTT disabled for the first scoped profile;
any future resumption decision must separately preserve original authentication
age and accurately describe the contributing key-establishment history.

### 5.3 Negotiation, HRR and compatibility

The starting profile candidate is a qualified hybrid offer with explicitly
declared classical compatibility. W02 must select and document its actual
allowed group set, preference, server selection and refusal behavior; this plan
does not select a shipped default. A future require-hybrid profile is a separate
policy choice with source-availability and quorum consequences.

The TLS implementation handles standard HelloRetryRequest (HRR). A legitimate
HRR selecting an allowed classical group can be compatible with a declared
classical-compatible profile and must be labelled classical. It is not evidence
of hybrid protection. A require-hybrid profile refuses a result outside its
allowed set. Neither profile permits application retries that remove the hybrid
offer, disable validation or weaken configured policy merely because a previous
attempt failed. Never fall back to ordinary unauthenticated NTP through this path.

Bound handshake bytes, key shares, certificates, allocations, work, queues,
attempts and deadlines using the existing resource owners. Freeze concrete
limits and the expected behavior for fragmented/larger legitimate handshakes
before qualification. Standard HRR does not authorize an application retry loop.
Do not implement custom TLS parsing or cryptographic combination to obtain a
desired group. A failed replacement leaves an old association usable only while
that association independently satisfies current policy and its original bounds.

Native verification or crypto work can outlive cancellation of its awaiter.
Capacity permits, input buffers, secret custody and native handles remain owned
until actual completion and cleanup. Late results cannot publish into a changed
generation. Adding queues or replacement workers must not evade saturation or
block the current-thread Engine's control/lifecycle path.

## 6. Association lifetime, policy changes and protected restore

The existing 48-hour original full-authentication/key limit, renewal by 24 hours,
23–24-hour jitter, 60-second local grant from assessment start and 30-second
reassessment remain authoritative. Hybrid KEX does not lengthen these periods,
turn a cached receipt into a fresh trust grant or make an RTC reading an elapsed
age proof. Packet freshness remains distinct from both KE age and local trust.

Policy changes must be observed at actual KE publication, association admission,
sends, response/cookie commit, queued handoff and downstream sample eligibility.
An association created under an older classical-compatible policy cannot regain
require-hybrid eligibility through a queued result, refreshed display state or
restoration. The existing source/policy generation owner decides current
eligibility; the original cryptographic facts must not be rewritten to match a
new preference. Preserve valid current-policy state when replacement fails.

For protected selective restoration, bind the original negotiated provenance
and relevant policy/algorithm identity inside the existing authenticated and
encrypted committed representation. An unauthenticated sidecar or catalogue
claim cannot supply missing evidence. Load only an eligible exact committed
snapshot into inactive state, then perform current admission and trust checks.
Do not restore old grants, outstanding requests or already-consumed cookie state;
preserve the existing commit/custody rules for legitimately retained cookies.

Define a versioned compatibility decision for older records before writing a
new format. Missing group/authentication evidence means **unknown**, never
hybrid. If the selected policy requires unavailable proof, obtain fresh KE
rather than inventing provenance. Any permitted classical restoration still
needs the ordinary integrity, original-age, identity and current-trust evidence.
Unknown/expired original age refuses restoration. Saving, migration, restart,
resumption or successful packet exchange must not restart the original 48-hour
clock. Storage failures retain the existing explicit fallback and secret
retirement rules; this plan does not authorize a broader storage rewrite.

## 7. Acceptance and evidence plan

Each planned refusal below needs a useful accepted neighbor and an independent
expected result at the real receiving owner. Tests and fixtures must stay within
controlled peers and owned disposable environments. This document authorizes no
public endpoint campaign, trust-store change, service replacement or clock effect.
Bind every result to the exact candidate, feature graph, peer configuration,
fixture, runner, environment and source contract. Mocks and cross-compilation
retain their narrower meaning; native claims require native observation.

| Case | Required paired behavior | Existing owner / evidence |
| --- | --- | --- |
| **PQC-T01 — negotiated facts** | Controlled hybrid and allowed classical peers both reach the expected NTS flow. Actual group, authentication and packet AEAD match independent peer configuration. Advertising/offering a group cannot manufacture a hybrid result. | Crypto/Engine; CHECK-6/9 behavior and CHECK-26 graph admission. |
| **PQC-T02 — HRR and required strength** | A legitimate supported HRR completes under the declared profile. Unsupported group, unusable key share or no common/required hybrid group refuses within bounds; no weaker application retry or false hybrid label occurs. | TLS/provider and Engine; CHECK-6/27. |
| **PQC-T03 — strict Windows identity** | A trusted same-profile peer succeeds. Wrong identity, unusable chain/signature or required revocation/status failure refuses even when hybrid KEX is available. Preserve candidate-time and cached-status semantics. | Existing strict-trust/Windows owners; exact native OS and intended service-token evidence. |
| **PQC-T04 — exporter and AEAD** | Correct directional exporter contexts produce a valid protected exchange; wrong protocol, AEAD, direction or key length cannot form an admitted association. Retain ID 15 independent vectors and parser/replay/correlation controls. If ID 17 is later selected, add its own 64-byte-key controls and interoperability evidence. | Protocol/crypto/Engine; CHECK-6 and existing primitive tests; CHECK-26 for any changed graph. |
| **PQC-T05 — current policy at effects** | Change policy/generation between KE issue/completion/publication and between packet preparation/send/response commit. Exercise reached suspend/resume, VM restoration, mapping and network-change invalidation. Obsolete candidates cannot publish or produce downstream eligibility; useful current-policy state still operates. | Existing source/policy, UDP, platform and Core handoff owners; CHECK-11/27 and state/lifecycle evidence. |
| **PQC-T06 — restore and age** | Eligible same-profile committed state can be considered for inactive restore. Expired/unknown-age, wrong-policy, absent-provenance or modified-metadata state cannot gain authority or reset age. No old grant or pending request revives. | Protected-storage and association owners; CHECK-11/15 and existing ST-T/custody checks. |
| **PQC-T07 — real native lifetime** | Normal completion and cancellation/late completion preserve actual job bounds, custody and cleanup. Timeout of an awaiter cannot release the underlying job's permit early or admit stale output. Observe retained handles, buffers and tasks before harness teardown. | CHECK-27; native lifecycle and applicable memory diagnostics. |
| **PQC-T08 — larger valid input and saturation** | Admitted-size fragmented handshakes and normal startup/reacquisition remain useful. Slow/refused work, maximum configured concurrency and full queues remain bounded and preserve control responsiveness; no unbounded retry/replacement path. | CHECK-21/27; separate uninstrumented resource budgets from instrumented fault evidence. |
| **PQC-T09 — source agreement** | Valid independent source agreement remains eligible. Multiple PQ endpoints of one operator still count once; require-hybrid incompatibility cannot reduce configured q, erase dissent or create a new vote. Successful KE or a PQ label alone grants no clock authority. | Existing source/Core/broker owners; CHECK-8 and current downstream guards; no new time-correction semantics. |
| **PQC-T10 — evidence and presentation** | Existing status/log/export paths accurately distinguish offered capability, negotiated KEX, authentication basis, AEAD and current eligibility. Missing facts are unknown. Healthy and refused outcomes are useful and bounded; no keys, cookies, shared secrets or sensitive certificate material leak. | Existing diagnostics/presentation/security owners; CHECK-14/17. |
| **PQC-T11 — target and performance** | The actual admitted candidate operates on the supported Windows profiles and minimum CPU policy. Compare equivalent classical/hybrid full KE, renewal/reacquisition, CPU/latency/bytes/peak memory and retained resources; keep ordinary packet cost separate. Required budgets and cleanup hold. | CHECK-21/27; existing Windows and performance owners. |
| **PQC-T12 — construction and regression** | Direct constructors, transformed/persisted records and public consumers cannot bypass required invariants; legal-use controls still succeed. Reconcile affected strict TLS, NTS, storage and downstream regressions against their exact current contracts. | CHECK-25/26 and existing contract/security review; applicable 90% security-primitive coverage and 95% critical-file mutation requirements. |

Use the [testing contract](../../.agents/skills/testing/CONTRACT.md) and existing
CHECK definitions; this table adds scoped case identities, not a replacement
qualification system. Preserve applicable native, security, fuzz, sanitizer,
licence and package gates and all current holds. Formal work remains under its
separate post-V1 policy; no proof is a prerequisite for this documentation edit.
Select future checks for changed guarantees, reuse demonstrably valid evidence,
and run expensive campaigns at the declared coherent checkpoint. Missing,
skipped, cancelled or held required evidence leaves that scope incomplete.

### 7.1 Interoperability and performance evidence

Start with controlled, independently configured peer implementations and pinned
versions/build options, retaining the existing P2 expectation of at least two
independent interoperable NTS implementations where practical. Cover a hybrid
peer, a classical-compatible peer and a
peer that cannot satisfy the selected require-hybrid profile if that profile is
adopted. Record actual negotiated group and signatures separately from provider
capability. Reconfirm then-current supported groups and packet AEADs instead of
assuming all NTS implementations share them.

The captured [NTS server list](../server-lists/2026-11-28/nts-servers-README.md)
contains PQ-labelled discovery metadata. The [BeatQuantum operator note](https://beatquantum.com/nts.pdf)
is a research lead about advertised NTS-KE support, not an observed handshake,
qualified endpoint, approved trust anchor, accurate-time result or independent
operator vote. No public endpoint was qualified by this plan. Do not make a
third-party service a required regression fixture.

Measure costs where they occur: complete KE and renewal/reacquisition separately
from the ordinary symmetric packet path. Include actual successful and refused
work, concurrency saturation, cancellation and cleanup; an isolated KEM
microbenchmark cannot establish product responsiveness, native lifecycle or
security. Freeze limits and comparison conditions through the existing
performance owner. Retain required existing baseline/soak obligations where
applicable without inventing a new blanket campaign for every source edit.

## 8. PQC-C01 completion and handoff

PQC-C01 closes only when the declared hybrid NTS-KE profile is implemented and
qualified on its actual supported deployment scope. Its record must contain:

- The exact source/patch/lockfile/feature/native graph, admitted licences,
  provider versions, supported Windows/CPU profiles and selected policy.
- Actual completed-handshake hybrid evidence, strict peer authentication and a
  correctly bound exporter-to-protected-NTP flow through the real consumers.
- Current-policy, original-age, restore, native lifetime and redacted-status
  behavior, with required cases and affected CHECK obligations reconciled.
- Independent review, reproducible evidence locations, measured resource
  outcomes, remaining limitations and precise user-facing claim boundaries.

The allowed claim is scoped: **qualified hybrid NTS-KE key establishment under
the recorded profile, with separately described peer authentication and packet
AEAD**. It is not a claim of PQ certificates, PQ Roughtime, PQ package signing,
correct time from every peer or complete product quantum resistance.

A W01 finding of blocked/no adoption, a design review, a compiled feature, a
provider benchmark or an unchanged classical baseline cannot complete PQC-C01.
Record that disposition honestly and keep the checkpoint open. KHR-0 follows
PQC-C01; a blocked or deferred checkpoint may be bypassed only by an explicit
owner scheduling decision under OD-04, never by relabelling feasibility as a pass.
Later signature
work can remain separately deferred without making a genuinely implemented and
qualified scoped hybrid checkpoint impossible to complete.

The next agent receives one existing-task handoff: current source/candidate,
selected finite slice and spent budget, authority/contract, actual producer and
consumer owners, completed evidence, unresolved prerequisites and the exact
condition for resuming. Do not create an indefinite survey/retry loop or move
the checkpoint to avoid a missing required result.

## 9. Separately gated future authentication and publication trust

These are later inventory/decision scopes, not selected algorithms or implicit
dependencies of PQC-C01. Their implementation requires a separately bounded
plan under the existing owner once there is a concrete supported route.

| Scope | Required future decision and evidence | Existing owner |
| --- | --- | --- |
| TLS certificate authentication | Supported standards and actual Windows/provider validation across the relevant chain and handshake signatures; trust-anchor/issuance availability, revocation, rotation and compatibility. A hybrid KEX or a PQ leaf alone cannot establish a complete PQ authentication path. | Strict Windows trust/crypto owners; separate TRUST roadmap work retains its priority and scope. |
| Roughtime | [RFC 10049](https://www.rfc-editor.org/rfc/rfc10049.html) uses Ed25519. Any future PQ signature protocol needs interoperable wire/size/transport/verification, pinned-root distribution and rotation, resource limits and bootstrap/broker evidence. The [Tanner experimental implementation](https://github.com/tannerryan/roughtime) is a research lead, not an adopted protocol replacement. | Existing Roughtime/bootstrap and source/protocol owners. |
| Local retained secrets and roots | Inventory actual secret lifetimes, wrapping/signing algorithms, threat model and Windows key custody. Evaluate any change under protected-storage format, rollback, recovery and native-lifetime contracts. | Storage/security owners; no wholesale store rewrite in the first KE slice. |
| Catalogue and update metadata | Identify each signed object, algorithm, trusted root, expiration, rollback/freeze protection, key rotation and recovery. A new transport group does not migrate the signature trust chain. | Catalogue and TUF/update owners under the accepted update architecture. |
| Final packages, code signing and build trust | Qualify actual direct-distribution MSIX/Authenticode and all required shipped-file signatures, supported verification platforms, timestamp/long-term validation and key recovery. Treat source acquisition, build provenance and package authenticity as separate layers. | Existing signing/release/deployment owners and David's publication authority. |

Ordinary security maintenance for any of these layers continues under its
existing policy. Deferral of a new PQ migration is not acceptance of a known
current vulnerability or permission to weaken existing signing/trust controls.

## 10. Re-entry, reevaluation and present status

Ordinary implementation re-entry needs actual V1 release, an accepted CLK-C01
disposition, a selected bounded PQC slice with owner/budget and satisfied relevant prerequisites. Concrete new
evidence may justify earlier **decision reevaluation**: a confirmed relevant
primitive compromise or authoritative active-threat advisory; a material
supported provider/platform/interoperability change; or an applicable externally
required policy that changes the risk assessment. Record the evidence and its
specific relevance through existing security/owner decision channels.

Reevaluation is not automatic implementation authorization, a change to the
selected roadmap slot, a new V1 gate, a dependency-policy exception or an execution-hold waiver.
Availability of a new crate, OS API, paper or public endpoint alone supplies no
qualification. Changes to risk acceptance or delivery priority belong to David.

Present status: this is a documentation plan and primary-source/source-code
inventory. No PQ provider was adopted, no dependency or runtime behavior was
changed, no application/native/performance/security qualification was executed,
and no public server was probed. PQC-W01–W07 and PQC-C01 remain deferred/open.

## 11. Independent documentation review — 5 December 2026

This receipt applies to the original revision 1.0 eight-file candidate and its then-unassigned placement, not to the subsequent revision 1.1 sequencing amendment. It retains its exact historical identities and verdict.

**Reviewer:** `pqc_judge_clean`, an independent read-only agent with fresh
conversation context (`fork_turns: none`); it did not participate in authoring
and retrieved no personal KB, private discussion or memory. Three planning
roles covered the detailed plan, security/acceptance and owner/roadmap routing.
**Completion:** completed. **Stage:** publication of this documentation plan
and its routing; provider admission and implementation remain future stages.

The frozen candidate comprised this plan and seven routing documents on source
`64a70291401988cdec5f50ce534939fca025d536`. Its combined patch SHA-256 was
`9c4efa1b5630ce34e98763bc61d0b9f886fc52ecd813e0c78b16f9ce6122612b`;
the eight-file manifest identity was
`475a702de6e7c0427c93c1e4476fb6484bc3b062216ee773098ba6eb2da2f16d`.
This plan's pre-receipt SHA-256 was
`299731889bb65e43dedbd2428547e1b282ee8d8a30f64c03f9437f3383fff273`.
The reviewer independently matched every file's SHA-256 and Git blob identity
and the complete patch. This receipt was appended after review; it changes no
reviewed requirement or runtime behavior.

**Reviewer comprehension — verbatim:**

> The candidate records PQC as a deferred post-V1 workstream, preserves the existing serial roadmap, and gives future work a bounded implementation and qualification sequence. Its first checkpoint is a specifically qualified hybrid NTS-KE capability. Certificate authentication, packet AEAD, Roughtime signatures, retained secrets and publication trust remain separately identified. David’s low-impact assessment is confined to passive recording and later decryption of ordinary time traffic; the documents do not extend it to active impersonation or all retained cryptographic material.

> The current source has an opt-in NTS-KE prototype using explicitly configured Rustls, locally patched CNG and Windows-verifier dependencies. The inspected CNG group list contains X25519, P-256 and P-384, with no hybrid ML-KEM group. The existing strict profile retains handshake and certificate-time provenance but does not already provide the proposed negotiated PQ evidence. Production trust integration and native qualification remain open. The candidate adds documentation and routing; it changes no dependency, source implementation, runtime policy or execution hold.

**Raw verdict and finding disposition — verbatim:**

> Verdict: READY for documentation publication
>
> Completion: completed. I found no material defect requiring correction before this documentation stage proceeds. This verdict does not admit a provider, complete PQC-C01, qualify native behavior, accept additional residual risk or authorize runtime experiments.
>
> Material findings: none. Required corrections: none.

**Inspected inputs and evidence:** the reviewer read the complete plan and all
eight files' changed hunks, applicable root instructions, independent-review
and handoff guidance, testing contract, relevant architecture and CHECK catalogue,
current lifetime/restoration/strict-trust decisions, established post-V1 order,
development continuation and task routing. Direct source inspection covered
workspace/Engine manifests, relevant lockfile entries, TLS construction,
strict-profile evidence and the CNG group list. The reviewer checked the
consequential RFC 8915/5297/9954/10024/10049 and IANA facts against primary
sources. Direct retrieval of the Rust Foundation article and BeatQuantum PDF
was unavailable to that reviewer; neither supplied implementation evidence or
a required qualification claim. Their limited research-lead role remains.

**Checks and reconciliation:** the independent review found no missing material
consumer or changed serial prerequisite, preserved the owner-scoped risk
assessment and existing contracts, and kept feasibility distinct from PQC-C01.
It independently checked 51 added local Markdown links, including 28 fragments,
and `git diff --check`, with no errors. Root source/whitespace/link checks and the
plan author's scoped link checks agreed. No application, dependency, crypto,
public-server or native/performance campaign was run. The permitted next action
was the already-authorized documentation publication; implementation remains
deferred. Relevant source, policy or contract changes invalidate affected
conclusions and require only the corresponding bounded reassessment.
