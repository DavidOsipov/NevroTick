# Rust Windows Time Client

**2 December 2026 owner amendment — operative V1 scope.** Ordinary NTS requires `W >= 2` and `A >= max(q, floor(W/2)+1)` over the complete fresh admitted pre-disagreement working operator population. Apply additionally requires `q <= W` and `W >= 2` against the current proposed set. Default q=3 permits unanimous 3/3, not 2/3; q=1/W=1 remains refused. Preserve saved q, unique-component/common-witness, freshness/current trust, separate physical UTC enclosure and broker authority. No automatic downgrade or removal of dissenters.

Five qualified ordinary groups are the planning target for the worked q=3, F=1 faulty and O=1 additionally unavailable honest group scenario. Count-only bound `n >= max(max(q,2)+F+O, 2*F+O+1)` gives five, including faulty silence. Provider admission and physical fault model remain open. Freeze finite authorized defaults/reserves, fair progressive acquisition, promotion/retirement independent of agreement, useful acquisition at lost quorum, actual-work bounds and preserved obligations.

S2.2 remains initially in-memory; selective protected restoration is selected for V1 through existing S2.3, not a new S2.2 storage subsystem. Preserve original 48h full-authentication lifetime, 23–24h jittered renewal, 60s max trust grant and 30s bounded reassessment. Load inactive encrypted/authenticated purpose-specific NTS checkpoints only with exact committed generation/digest, proven upper bound on original elapsed age, current strict Windows trust/source/algorithm/destination/custody and cookie guards. Old grants, requests and pending work are not restored; use fresh requests and measurements. Unknown age requires fresh strict KE where permitted; RTC alone is not age proof. Retain mandatory restrictions, consumed budgets, uncertain effects independently; cookie-use reservation/commit and exact key/provider/native profiles remain open. No weaker trust or plaintext/DPAPI fallback; full-environment rollback protection is not implied.

Prefer admitted restored NTS or fresh full strict NTS-KE. Separately authorized bounded Roughtime assessment may establish whether the clock is materially wrong; proof of material error is not an acquisition precondition. NTSN, TLS date failure or timeout alone is not proof. Coarse effect only after independent complete Roughtime evidence establishes material error, no independently usable strict NTS recovery exists, and current broker predicates pass. After acknowledged coarse correction use fresh strict NTS; if unavailable retain approximate time with precision pending. No ordinary Roughtime vote, certificate bypass or repeated uncertain effect.

V1 Q retains typed SQLite, one serialized blocking writer, and one bounded transaction per actual terminal round (including failure/manual/recovery). Persist compact typed observations with sliding 48h retention target; retain existing compatible short cohorts/preliminary views and seal separate fixed disjoint 48h final summaries. Exact window median is over the admitted retained population, with counts/mean/M2/extrema, compatible context and explicit coverage; no median-of-medians or double count of raw and sealed representations. Preserve original identities, finite late cutoff and stable window chronology across restart/clock changes; close even during pause. Confirm finalization and required durability barrier before normal raw retirement; pressure/loss is explicit. Former production 10 MB cap is superseded by workload-derived hard complete-family B_Q; 100 MB is only a candidate within 50–200 MB evaluation. Preserve historical Q0 limits and receipts. Include all journals, temporaries, held objects and migration/recovery headroom; Q failure leaves valid live acquisition and mandatory state intact.

Earlier dated receipts retain their exact historical scope. This records design, not runtime/native qualification or a hold release.

## Architecture and creation specification

**Prepared for:** David Osipov  
**Plan ID:** RWTC-ARCH-001  
**Revision:** 1.4 - full independent document review and applicability reconciliation, 28 October 2026  
**Product name:** NevroTick  
**Scope:** a chrony-derived Rust NTP/NTS client for Windows, with a small native UI

**5 November UI toolkit amendment:** [OD-13](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects Slint as the complete replacement for the Win32 UI. DEC-3 and §16 reflect
the selected direction; the checked-in Windows entry now selects Slint against
v0.4, while the old Win32 adapter and measurements remain historical. The
[current GUI handoff](../tasks/slint-gui-handoff.md) and
[existing S0.5 task](../tasks/s0.5-ui-comparison.md) own implemented fixture scope
and portable evidence; native, complete-graph/distribution and production gates
remain open. OD-13's 6 November licence amendment separately selects GPL-3.0-only
original GUI composition while preserving GPL-2.0-only Core/engine.

**Documentation amendments:** 29 October 2026 - explicit upstream-code verification and stress-testing policy; owner-directed adoption of garde-backed construction and explicit function/module contracts; adopted native memory diagnostics with separate retention evidence; and [owner decisions NV-DEC-001](nevrotick-owner-decisions.md). The owner decisions record derived reuse, large authenticated recovery as a qualification goal, the Pool/default-profile question and case-by-case risk decisions. The historical initial OpenPGP release exception was superseded on 8 November by OD-05 §7.7 and section 19.7's all-signable shipping requirement. These are design and agent-policy requirements, not application execution evidence.

**CPU and hardening correction, 6 November 2026:** [OD-07](nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization)
requires **x86-64-v3** and the current target configuration/enforcement now
selects it. OD-05 requires all applicable final-product protections at their
strongest supported compatible settings. Sections 15 and 18.2 and hardening
§6.2–6.7 distinguish selected build inputs from the still-required final-image,
startup, native and performance evidence; the old generic build is historical.

**30 October contract review:** the [critical assessment](supporting-reviews/architecture-contract-review.md)
records verified specification gaps, existing controls and unresolved policy choices.
Sections 4, 7–12, 18–20 and the OPEN register refine ownership, correction durability,
adjustment modes, trust lifetime and qualification. These amendments establish no
new implementation, Windows test result or accepted risk exception.

**3 November protected-storage amendment:** [the second upstream review](plans/windows-protected-storage-upstream-lessons-2.md)
refines operation outcomes, filesystem/native-adapter contracts and future
qualification in sections 12.1.2 and 15.4. The [storage task](../tasks/windows-protected-storage.md)
owns the bounded follow-up. This is a scoped documentary amendment to revision
1.4; construction/default decisions remain open and the native-experiment pause
remains in effect.

**3 November Windows integration amendment:** the [Microsoft-source review](plans/windows11-integration.md)
refines packet provenance, power/service lifecycle, network confinement and native
qualification at their existing owners below. Optional mechanisms remain
candidates; [the agent task](../tasks/windows11-integration.md) routes them to
existing phases and CHECK/DNS-C/ST-T owners. This records research without
changing current development priority, UI-M0, storage holds or release policy.

The [Microsoft Learn MCP follow-up](plans/windows11-integration-follow-up.md)
adds exact metadata/completion, COM, permission, diagnostic and replacement cases
to those same owners. Conditional APIs remain unselected; the current portable
Core work and Windows/fuzz/storage execution holds remain under the
[next-task plan](plans/development-plan.md#7-next-executable-task-for-a-development-agent).

This specification defines the proposed product, its security boundaries, failure behavior, implementation sequence and evidence required for release. Words such as **must** state product requirements; the linked tasks track their implementation and qualification. The original planning revision supplied no application execution evidence. Section 1 distinguishes the current workspace from that historical review baseline.

**4 November leap-policy amendment:** [NV-LP-001](plans/leap-second-policy.md)
selects release-bundled history and effective UTC rules, usable silent-LI sources,
bounded event protection and Windows as the sole explicit leap-event executor.
Section 10.5 owns the contract; [S1.4's task](../tasks/s1.4-leap-policy.md) owns
implementation and evidence. This is a design selection under OD-09, not a native
pass or a change to the current Core checkpoint, correction authority or execution holds.

**Current owner delivery decisions, 21 and 25 November 2026:** prepare **one complete hardened MSIX for direct distribution**, including UI, engine, broker, administration helper and all required payloads. [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026) rejects Microsoft Store publication because David rejects the publisher indemnity requirements; it supersedes the 3 November Store-submission direction. [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026) adopts §19.8's TUF-authenticated updater with one Update now decision. Exact client, signing/provider/trust, hosting, time/state and native deployment/recovery mechanisms remain unqualified. Source/package preparation continues without a Store submission, certification, refusal or signing-provider prerequisite. Sections 19.4–19.5 retain supported provisioning, actual artifact/native qualification and one-product ownership. Requalify Store-dependent image-loading assumptions for the direct artifact; do not silently weaken protections. MSI remains an unselected reference. Current Core priority and execution holds retain their scope.

**Revision 1.4 changes:** reconciles a fresh independent review of all maintained Markdown documents and all 345 ASVS clauses. It corrects 16 worksheet records, including seven draft classification changes; makes conditional native HTTP retrieval and legacy NTP entropy decisions explicit; aligns JSON/status wording; and adds a source-derived extreme-date verifier qualification case. Original verification text and prior additions remain traceable. At that planning review, all controls remained unimplemented/unexecuted. See the [full review report](windows-time-review.md).

**Prior revision 1.3 changes:** adds a component-owned dependency register, a concrete TLS-provider license gate and Windows certificate-policy qualification, bounded native-work lifetime rules, Windows security/diagnostic integration, development tools and exact-graph release evidence. It adds DEC-19, THR-26 and CHECK-26/27, and extends planned ASVS verification. Revision 1.2's strict Serde/domain contract and revision 1.1's complete single-package distribution remain the baseline. No crate was installed, dependency graph resolved or application tested for this revision. The maintained deliverables are Markdown.

The numerical core will port selected chrony client algorithms, preserving their source provenance and GPL-2.0-only obligations. The product will retain filtering, statistical estimation, source agreement, principal/supporting-source selection, oscillator discipline and holdover. It will omit chrony's server and specialist reference-clock features.

## Reading guide

1. Current state, source authority and requirements
2. Decisions and component architecture
3. Windows identities, IPC and data contracts
4. Time engine and NTS recovery
5. Clock ownership, persistence and lifecycle
6. Security baseline, threat model and exploit protection
7. Accessible UI, resource budgets and engineering standards
8. Verification, delivery phases and release readiness
9. Sources, guidance adaptation and review record

The companion [asvs-5.0.0-applicability.md](asvs-5.0.0-applicability.md) preserves all 345 requirements in the selected ASVS release. It distinguishes direct applicability, native adaptations, scoped exclusions and unresolved policy decisions. It is a planning worksheet, not a certificate or a completed assessment. [windows-time-diagrams.md](windows-time-diagrams.md) collects the plan's Mermaid views for convenient editing and review; this specification owns the authoritative diagrams and threat model.

Quick navigation: [architecture](#3-component-architecture-and-authority), [NTS recovery](#8-recovery-when-the-system-date-breaks-tls), [threat model](#14-threat-model), [Windows integration](#153-integration-with-windows-security-and-management), [dependency choices](#186-runtime-dependency-register), [TLS/provider gates](#187-tls-nts-and-windows-trust-decisions), [one-package distribution](#19-single-package-distribution-and-signing), [acceptance checks](#20-verification-strategy-and-acceptance-checks), [open decisions](#22-open-decisions-and-release-blockers).

---

## 1. Current-state capsule

**Current source inventory:** the [workspace manifest](../Cargo.toml) and
[lockfile](../Cargo.lock) contain eight members, including the separate native
Windows adapter crate. Source presence and task qualification are separate:
linked tasks retain exact candidates, environments, completed checks and remaining
work. Historical receipts do not qualify the combined integration candidate.

**Earlier implementation capsule, reconciled 12 November 2026:** source was
checked against
[main at `a0ad73a`](https://github.com/DavidOsipov/NevroTick/commit/a0ad73abcb587293016af84f77654d4d28613527).
That checkpoint and the initial capsule's
[5 November baseline `5e98c79`](https://github.com/DavidOsipov/NevroTick/commit/5e98c79901c90de77db6c6047cb483ec10b8cbd5)
remain historical; they do not identify later Core, engine, service or GUI
candidates. Use the current source inventory below and each owning task's latest
continuation for later changes.

| Component | Present implementation | Evidence owner and boundary |
| --- | --- | --- |
| [nevrotick-ui](../crates/nevrotick-ui/Cargo.toml) | Checked fixture model, Slint v0.4 views and narrow Windows adapters; old Win32 adapter retained as unexported historical source | [Current GUI handoff](../tasks/slint-gui-handoff.md), [S0.5](../tasks/s0.5-ui-comparison.md) and [original UI-M0](../tasks/ui-m0.md); no engine/Core integration, with D1–D3 still deferred |
| [ntp-wire](../crates/ntp-wire/Cargo.toml) | Bounded NTP decoding/framing, inert NTS-KE processing, NTS envelope/plaintext readers and a checked two-stage client request formatter | [Header](../tasks/s1.1-header.md), [framing](../tasks/s1.1-framing.md) and [protocol](../tasks/s0.1-protocol-comparison.md) tasks; the [formatter exit](../tasks/engine-transport-pilot.md#inert-request-formatter-final-qualification--8-november-2026) qualifies its three changed Linux owners. No TLS/AEAD, authenticated acquisition or sample authority |
| [time-domain](../crates/time-domain/Cargo.toml) | Checked timestamps, eras, exchange arithmetic, rounding, distinct clock domains and pure leap knowledge/interpretation | [S1.1c](../tasks/s1.1-time-domain.md) and [S1.4](../tasks/s1.4-leap-policy.md); scoped arithmetic/knowledge evidence establishes no production eligibility or clock effects |
| [ntp-exchange](../crates/ntp-exchange/Cargo.toml) | Single-slot unauthenticated fixture association and deterministic scenarios | [Association](../tasks/s1.1-exchange-association.md) and [harness](../tasks/s1.1-deterministic-harness.md) tasks; no production acquisition |
| [time-core](../crates/time-core/Cargo.toml) | Regression/history, fixture selection and principal/supporter combination, reference readiness, modeled correction accounting, conditioned-window/affine fitting, finite phase plans, requested/achieved-baseline feedback and conditional frequency-prior/holdover | [S1.2](../tasks/s1.2-regression-readiness.md) and [current Core task](../tasks/s1.3-source-selection-readiness.md) retain fixture evidence. The [finite phase-plan](../tasks/s1.3-source-selection-readiness.md#finite-phase-plan-final-qualification--two-selected-owners), [frequency-prior](../tasks/s1.3-source-selection-readiness.md#frequency-prior-final-qualification--four-selected-owners) and [baseline-feedback](../TOOLING.md#baseline-feedback-final-qualification) records retain their selected Linux source/qualification scopes; full S1.4/P1 and production history remain open |
| [nevrotick-engine](../crates/nevrotick-engine/Cargo.toml) | Controlled two-peer loopback observer and additive three-attempt same-source series with consume-once private receiver; conditional software-clock measurements, exact nominal values and common-origin relative views; `nevrotick-observe` remains the two-peer CLI. Bounded address rounds and a default-off NTS-KE/protected-datagram prototype are also present, as scoped below | Recorded [measurement](../tasks/engine-transport-pilot.md#three-owner-measurement-qualification--6-november-2026), [exact-nominal](../tasks/engine-transport-pilot.md#exact-nominal-terminal-qualification--6-november-2026), [rational-seconds](../tasks/s1.2-regression-readiness.md#exact-rational-seconds-final-qualification--two-selected-owners) and [common-run bridge](../tasks/engine-transport-pilot.md#common-run-reference-bridge--final-qualification-and-next-action) receipts retain their exact scopes. [N3a final qualification](../tasks/engine-transport-pilot.md#n3a-final-qualification--two-selected-engine-owners) completes its selected Linux scope on407-input `e71aab7...`:91 ordinary/91 optimized tests,42 doctests, external contracts, both line gates and357 accounted variants (214 fresh library plus143 explicitly reused receiver outcomes; four reviewed equivalents, no unresolved survivor or timeout). The receiving-contract card records four settled transaction choices; genuine supplier gates remain before integration. The observer/series measurements remain unauthenticated; all experimental observations remain ineligible for clock control. Later authenticated Windows laboratory results retain their scoped [current Engine handoff](../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026). Production Core history, complete product NTS qualification and P1 remain open |
| [windows-platform](../crates/windows-platform/Cargo.toml) | Portable lifecycle/status, SCM projection and checked privilege snapshots, with explicit completion custody | [W11-W05/S3.1 handoff](../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026); consumed by standalone laboratory hosts, with product adoption and native qualification open |
| [windows-platform-native](../crates/windows-platform-native/Cargo.toml) | Narrow Windows clock/resume, DNS and process/service observation adapters plus process-policy controls; separate from the portable service contracts | [Windows integration task](../tasks/windows11-integration.md) and [Engine task](../tasks/engine-transport-pilot.md) retain candidate-specific source/native results and remaining gates. Source presence does not qualify the complete service, clock-control or product lifecycle |

**Historical EP1 KE ownership checkpoint, 11 November:** the default-off Engine
feature `ke-association-prototype` took ownership of the strict Windows
KE/exporter path, its private association and the borrowed-key never-send request
consumer. The existing standalone probe delegated to that actual owner. The
[EP1 task](../tasks/engine-transport-pilot.md#ep1-graph-admission-and-first-compile--11-november-2026)
retains exact dependency admission, selected Linux component/CLI checks and
Windows-target source checks, including incomplete attempts. Nine external
compiler consumers passed their legal/private-module expectations; selected
coverage/mutation were unfinished at that checkpoint. Its consumer sent no UDP
request and introduced no Core Cargo edge or shipping provider adoption.

**Historical NTS integration checkpoint, 12 November:** the feature included
protected-request custody, authenticated-response admission and an explicitly
selected bounded UDP source path. The [EP3 source exit](../tasks/engine-transport-pilot.md#ep3-wsl-source-exit--11-november-2026)
records the connected association/request/datagram completion path. The
[recovery checkpoint](../tasks/engine-transport-pilot.md#materialized-cutoff-control-gnu-checkpoint--12-november-2026)
adds same-invocation failure/work/backoff ownership and consuming transfer of
prior cookie/UID history. The normal probe remains one-shot and defaults to a
never-send preview; `--protected-datagram` selects one protected UDP operation.
Repeated recovery/context-lifetime policies were selected through
private test-only constructors.

The [Windows scripted-component exit](../tasks/engine-transport-pilot.md#ep3-windows-scripted-component-exit)
records component execution, not execution of the real KE/TLS/CNG or UDP backend.
The complete native journey, worker stop/actual-completion integration, remaining
critical-owner gates and production Core admission were open at that checkpoint.
The feature introduced no Core Cargo edge, eligible time observation, fresh
synchronization claim or shipping provider adoption. All existing execution holds remain.
The [current Engine task](../tasks/engine-transport-pilot.md) owns later worker,
transport and native-component results and their remaining production gates.

**Historical 8–9 November engine/laboratory continuation:** the
[series-summary checkpoint repair](../tasks/engine-transport-pilot.md#final-series-summary-checkpoint-repair--8-november-2026)
serializes current control/time classification after historical completion
transfer; later controls cannot revise that selected summary. The engine also
owns a persistent pre-acquisition session chart, exclusive prepared/executing
lifetime and a report-owned exact reference view over original successful
measurements. Its [reference-view qualification](../tasks/engine-transport-pilot.md#report-owned-reference-final-qualification--8-november-2026)
records the bounded 424-input `e931838b...` Linux scope and explicit remaining
factory/generation observations. Historical reports preserve original identities
and ages; neither chart identity nor software brackets attest mapping continuity,
finite physical error or current authority. Actual capture/mapping suppliers
remain source-contract work under
[W11-W01 §4.26](../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026).
The later [session/coherence final join](../tasks/engine-transport-pilot.md#within-series-coherence--final-joined-qualification)
qualifies its three selected Linux source owners, including retirement on a
within-series contradiction under the original declared allowance. Compatibility
creates no mapping guarantee. Its separately completed runs, five exact
equivalences, source/cause controls and outstanding factory observations retain
their recorded scopes. The independent inert NTS request formatter has completed
its [selected qualification](../tasks/engine-transport-pilot.md#inert-request-formatter-final-qualification--8-november-2026).
The standalone [algorithm-15 sealing child](../tasks/s0.1-crypto-feasibility.md#s22-qualified-mutation-instrument--9-november-2026)
also has a bounded GNU exit. The subsequent [actual KE-to-request laboratory handoff](../tasks/s0.1-crypto-feasibility.md#s22-actual-ke-to-request-laboratory-handoff--9-november-2026)
had scoped ordinary/compiler/privacy evidence; per-file metrics and native gates
remained open at that checkpoint. It produced
one never-sent packet and no production association. No product crypto provider,
runtime or production receiver was adopted by those laboratory results.
Production history/Core integration, native Windows and P1 remain open.

**9 November service source checkpoint:** [windows-platform](../crates/windows-platform/Cargo.toml)
owns portable lifecycle/status, SCM projection and checked privilege snapshots for
the separate engine and broker roles. The standalone
[laboratory hosts](../tools/windows-service-fixture/README.md) consume it through
real Windows dispatcher, ServiceMain, callback, status and self-token adapter
source; the portable crate itself contains no native calls. The
[W11-W05/S3.1 handoff](../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026)
records integration prerequisites. The [portable privilege observer/consumer exit](../tasks/windows11-integration.md#portable-service-privilege-checkpoint-final-qualification--9-november-2026)
completes the selected platform/caller ordinary and per-file 90%/95% gates in
Linux fixtures, including bounded invocation diagnostics. These remain inert
laboratory compositions. Product worker/composition adoption, final
identities/provisioning and native service evidence remain open.

**6 November S2.1 amendment:** the engine now depends on `time-domain` alongside
`ntp-wire`, Tokio and `getrandom`. Its explicit experimental model preserves
exact conversion residuals and nominal phase/signed RTT; observed consistency
is no qualified UTC continuity or wire-time accuracy. It is not connected to
`ntp-exchange` or `time-core`. The UI has no engine/Core dependency.
These components therefore do not yet form a production synchronization pipeline.
Task records contain scoped host checks and native UI/engine observations for
named candidates. Historical results do not automatically qualify later source
or complete native teardown, memory, service, clock-control or package behavior.
Production NTP/NTS acquisition, complete discipline/holdover/leap integration,
services/IPC, real clock control, complete MSIX delivery and release qualification
remain open. No production-supported stable release is declared; the
[release policy](release-policy.md) owns support status.

**Current next action:** follow the
[development plan §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
and the latest addenda in its assigned task. This status correction changes no
task ordering, scoped Sandbox permission, blocked Windows artifact, separate
fuzz/storage hold, UI-M0 deferral or release requirement.

**Historical architecture-review capsule — 28 October 2026.** The table below
and the subsequent 29 October update preserve the original inspected state and
handoff. Their absent-workspace, evidence and next-work entries describe those
dated checkpoints, not the current repository.

| Field | Baseline |
| --- | --- |
| Authorized result | Research and documentation amendments; this record provides no application deployment or public-release authority |
| Product repository | [DavidOsipov/NevroTick](https://github.com/DavidOsipov/NevroTick), inspected at `77ad8c416db32d5edfdc9e6a538d76637eaf44f0`; application workspace/source absent in the inspected tree |
| User guidance inspected | DavidOsipov/personal-website-templated at commit 6530d3a8d44cbe4f829b1e09edd3a1c90cffc087 |
| Skill coverage | All 52 skill main files in the inspected guidance tree, relevant planning/implementation/security/testing contracts, and selected references; not every reference file in the directory |
| Chrony baseline | Version 4.9, commit 8df4f1263e206585e6c4e61352d042c2dd12916a |
| ASVS baseline | OWASP ASVS 5.0.0, commit 5cf9b032440be53ce345ab3c130fda46ba1ce7a2; all L1, L2 and L3 clauses considered |
| Current phase | Revision 1.4 full-document review and narrow corrections; bounded P0 investigation remains the next stage. Exact review scope, findings and recheck evidence are recorded in section 24 and the review report |
| Next executable work | UI-M0 under section 16.5 and authorized bounded P0 research in the existing project; native clock experiments require a disposable Windows environment |
| Evidence available | Primary-document research, pinned upstream source inspection and planning review |
| Evidence unavailable | Windows runtime tests, binaries, benchmark measurements, accessibility results, package qualification, signing approval or ASVS implementation evidence |

Research findings and proposed product decisions are kept distinct. A successful source inspection is evidence of what the source says; it does not qualify a new Rust implementation. The website's JavaScript commands and browser controls do not become Windows product requirements merely because the source guidance names them. [S01, S02, S03]

**Implementation update, 29 October 2026:** the capsule above preserves the
architecture-review baseline. The existing repository now contains the authorized
fixture-only `nevrotick-ui` Cargo workspace for §16.5. Its exact dependency graph,
shared verification entry point and scoped implementation/evidence are recorded in
[TOOLING.md](../TOOLING.md) and the [UI-M0 task](../tasks/ui-m0.md). This adds no
engine, broker, live transport, persisted policy, clock effects or release
qualification. P0 investigations and D1–D3 re-entry gates remain unchanged.

### 1.1 Interpretation of the nine requested properties

| ID | Required observable result | Important constraint | Acceptance checks |
| --- | --- | --- | --- |
| REQ-1 | Synchronization continues before login and after the UI closes; everyday UI use needs no elevation | Only the broker has clock-setting privilege; machine policy changes require elevation or explicit delegation | CHECK-1, 2, 3, 12 |
| REQ-2 | Security is designed against applicable ASVS 5.0.0 L1-L3 clauses plus native Windows/time controls | Applicability, implementation and verification are separate; unresolved literal L3 gaps remain visible | CHECK-4, 16, 17, 24 |
| REQ-3 | Exactly one cooperating product controller writes the clock; W32Time handover and restoration are reversible | Interpret the user's “turn on” as **turn off W32Time during takeover**, then restore its previous state; do not fight Group Policy | CHECK-5, 12, 13 |
| REQ-4 | Releases have verified artifact provenance under their declared profile; loading untrusted DLLs is prevented by design | Qualify the direct MSIX package/publisher identity, approved release, installed-code trust and exact DLL-admission policy. Signing does not supply helper authorization or runtime compatibility; signing/trust selection is deferred without blocking source/package preparation | CHECK-16, 18, 23 |
| REQ-5 | Strict, justified Rust and supply-chain checks block unsafe releases | Do not blindly enable contradictory lints; exceptions are narrow, documented and tested | CHECK-19, 20, 24 |
| REQ-6 | The service is quiet, small and efficient in steady state | Budgets below are proposed targets; publish measurements on named hardware and OS builds | CHECK-21 |
| REQ-7 | Minimal native UI works with keyboard, Narrator, UI Automation, contrast themes and scaling | Accessibility gates toolkit adoption and release; a toolkit feature flag is insufficient | CHECK-22 |
| REQ-8 | NTP and NTS operate correctly; one or two explicit plain NTP sources can assist recovery from a badly wrong date | Plain bootstrap hints never directly set Windows time and never silently replace NTS tracking | CHECK-6, 7, 8, 9, 10, 11 |
| REQ-9 | One complete package installs the UI, both services and helper as one product, with one version/update/repair/uninstall lifecycle | Prepare a complete direct-distribution MSIX under sections 19.4–19.5; qualify machine-service ownership, authority and restoration. No separate service prerequisite, MSI prerequisite, Store submission or UI-only package | CHECK-13, 18, 23 |
| REQ-10 | Source selection rejects inconsistent sources and uses a principal plus compatible supporters | Lowest latency alone is insufficient; failure to find agreement cannot silently select a single peer | CHECK-7, 8 |
| REQ-11 | Sleep, network changes, outages and crashes have explicit safe recovery | Windows rate changes have no documented process-lifetime expiry | CHECK-10, 11, 12, 13 |
| REQ-12 | UI status explains authentication, agreement, freshness and estimated uncertainty separately | An alive service or recent UDP reply is not proof of correct UTC | CHECK-14, 22 |
| REQ-13 | Configuration, secrets and logs have explicit owners, bounded storage and safe migration | Neither a valid message nor a code signature grants permission to perform an operation | CHECK-2, 3, 15, 17 |
| REQ-14 | The port has reproducible provenance and a legally compatible dependency set | Source translation preserves upstream licensing obligations; process separation is not a blanket license exemption | CHECK-20, 24 |
| REQ-15 | Every security/correctness claim is tied to reproducible evidence | Mocked clocks cannot qualify the real Windows clock adapter; planned tests are never reported as passes | CHECK-24 |

### 1.2 Scope and non-goals

Version 1 is a Windows NTPv4 client with NTS and Roughtime cold-date bootstrap, an automatic background service, secure local administration, clear diagnostics and packaging verified under its declared release profile. [OD-14](nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope) selects Windows 11 26H2 x64 and the current Server counterpart, Windows Server 2025 x64 with Desktop Experience, using `x86_64-pc-windows-msvc`. Pro and Standard are first engineering fixtures, not all-edition support promises. The [two-family evidence matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026) keeps exact build/UBR/servicing, CPU/protection, package applicability and native results open at their existing gates. Add ARM64 only after its own runtime, mitigation and package gates pass. An API/MSIX minimum or shared numeric build threshold does not select these two product families or establish support.

The initial product is not an NTP server, PTP client, GPS/PPS/refclock host, domain-controller time service, kernel driver, chronyc-compatible remote management endpoint or general clock laboratory. It does not need symmetric peers, broadcast/multicast operation, interleaved mode, hardware timestamping, RTC temperature compensation or a plugin/script system. Time zones and daylight-saving settings remain Windows settings; the service disciplines UTC.

Managed domain machines default to observation until an administrator explicitly authorizes takeover. The product does not promise defense against an already malicious administrator, kernel compromise, hostile firmware or a VM host that controls guest time. It still must avoid creating new privilege-escalation paths for ordinary users or network attackers.

---

## 2. Decision register

The following choices form the implementation baseline. A gated choice is selected for a prototype, with the named proof required before production adoption.

| ID | Decision | Reason and tradeoff | Reconsideration trigger |
| --- | --- | --- | --- |
| DEC-1 | Port chrony's selected client algorithms into a deterministic Rust core; independently test, fix and optimize with recorded evidence and provenance (OD-01) | Preserves the behavior the user values while replacing Unix integration; more fidelity work than a one-shot SNTP utility | License review or differential tests show the chosen translation strategy is unsuitable |
| DEC-2 | Use two own-process services: engine and clock broker | Network parsing has no clock privilege; SCM launches both without broker child-launch authority | P0 proves unacceptable resource cost or isolation cannot be enforced |
| DEC-3 | Replace the normal-user Win32 UI with Slint under OD-13; retain narrow Windows OS adapters | Owner-selected toolkit for the v0.4 interface, starting from the measured winit/software renderer and Fluent-style widgets; UI remains separate from service/clock authority. Historical Win32 and private-pilot results do not qualify the current Slint product candidate | Concrete licence, Windows accessibility, security or resource evidence prevents selected delivery; bring the bounded issue under OD-04. Choice alone lifts no gate |
| DEC-4 | Use secured named pipes as the initial local transport | Simple local deployment and explicit Windows authorization | Mutual server identity cannot be proven without races; then evaluate authenticated local RPC |
| DEC-5 | Retain the existing NTS-only selectable baseline while resolving OD-03's Pool/default-profile interaction; do not ship an unqualified preset | Prevents silent weakening of an authenticated configuration | An explicitly selected NTP-only profile is needed; it stays visibly unauthenticated |
| DEC-6 | Prefer cached NTS associations before any bootstrap hint | Fresh authenticated UDP replies can avoid certificate-time circularity | State is absent, rejected, expired under policy or cryptographically invalid |
| DEC-7 | Plain NTP bootstrap is opt-in and affects only a provisional TLS verification clock | Repairs gross date errors without writing globally untrusted time | An independent trusted time anchor becomes available; do not add accept-all TLS |
| DEC-8 | Preserve majority selection and configured minimum agreement; OD-23 sets NTS quorum `q=3` by default, configurable in Advanced, with `W >= 2`, `q <= W` working independent groups | No automatic quorum reduction or single-peer fallback after disagreement/source loss; retain saved policy and report missing fresh agreement | A deliberate single-source profile is approved and labelled separately |
| DEC-9 | One complete hardened MSIX is the direct-distribution target, including both services, UI and helper | OD-05 §7.9 rejects Store publication; retain one-product ownership, least privilege and reversible W32Time handover | OD-05 §7.10 adopts §19.8's TUF updater and one-consent flow; exact client/signing/trust/hosting/time/state/native mechanisms remain open. No automatic MSI fallback, split product or weaker privilege boundary |
| DEC-10 | Native, bounded local protocols and files; no embedded web server/WebView | Removes unnecessary network/browser surfaces and runtime overhead | A concrete user need justifies a new threat model and applicability review |
| DEC-11 | Only broker-acknowledged applied corrections update the engine model | Avoids assuming requested frequency/phase equals actual Windows behavior | Never relaxed; a changed backend must meet the same contract |
| DEC-12 | Fail to visible holdover/conflict/blocked states when trust is lost | Avoids reporting false synchronization or invoking W32Time as an implicit downgrade | An administrator selects a different explicit profile |
| DEC-13 | Prepare direct MSIX under OD-05 §7.9; retain section 19.7 signature requirements and David Osipov as human release approver | Required per-file signatures, package trust, project-specific admission and actual delivered artifacts need distinct evidence; signing/trust solution is deferred | Source/package preparation continues. MSI and any provider remain unselected; no Store trial, certification, developer-root installation or trust bypass |
| DEC-14 | Use ASVS L3 as a clause-by-clause design target with native supplements | Provides traceability without pretending a desktop daemon is a web application | A new surface, stricter deployment profile or ASVS version changes applicability |
| DEC-15 | Pin compiler, SDK, dependencies and checked feature combinations | Makes lint/build/evidence reproducible | Planned update review qualifies a replacement baseline |
| DEC-16 | Enforce a small portable unsafe-free core and isolate Windows FFI | Shrinks the manually reviewed memory-safety surface | An unavoidable low-level optimization has measured benefit and a reviewed proof |
| DEC-17 | Start with English and externalized typed message catalogs; OD-15's design uses editable JSON → validated CBOR resources and a Rust presentation bridge for Slint | Languages change data rather than UI/business logic; common labels/errors/tray/notifications/accessibility keep one locale policy | Qualify exact codec/formatter/interface/package profile and adopted locales; independently imported packs need a separate explicit contract |
| DEC-18 | Use bounded direct Serde decoding, mandatory shared garde validation inside private fallible domain construction, and separate current authorization/effect guards; specify and enforce every function/module contract | Makes omitted field validation visible and prevents ordinary callers from bypassing construction; typed invariants, checked transformations and current guards carry guarantees across internal calls. Library selection is not a qualified dependency graph | Owner adopted garde on 29 October 2026. Section 18.5 qualifies its exact graph/features; changes must preserve unavoidable construction and one rule owner. A real TypeScript client or dynamic-schema requirement may reopen code generation |
| DEC-19 | Admit a small dependency set per component, use Windows security facilities through owned adapters, and qualify the explicit TLS provider separately from Rustls | Dependencies should remove a specific bug class or integration burden; library defaults, native work and bundled code can introduce authority, resource and licensing problems | Failed exact-graph/license/Windows qualification or a measured unmet requirement. Sections 15.3, 17.1 and 18.6-18.10 govern changes; no library receives blanket security approval |

---

## 3. Component architecture and authority

**Owner-decision integration:** [NV-DEC-001](nevrotick-owner-decisions.md) records accepted instructions separately from proposed defaults. [NV-RESEARCH-001](nevrotick-research-handoff.md) supplies the remaining evidence assignments. These amendments preserve the component authority split and existing identifiers.

The process split exists to restrict authority. It does not prove the truth of time reported by the engine. A compromised authorized engine can still request incorrect corrections within broker policy. Limiting rates, steps and request freshness reduces damage but does not independently authenticate UTC.

### Runtime architecture

```mermaid
flowchart TD
    N["Configured NTP and NTS endpoints"]
    O["Local users and processes"]
    subgraph PRODUCT["One installed product"]
        direction TB
        U["Slint UI - normal user"]
        E["Engine service - no clock privilege"]
        B["Clock broker - narrow time privilege"]
        A["Admin helper - elevated on demand"]
        ES[("Engine cache and NTS secrets")]
        BS[("Broker policy and ownership journal")]
    end
    W["Windows system clock"]
    L["SCM and W32Time lifecycle"]
    N <-->|"F1 / BND-1,2: NTP, NTS and TLS"| E
    O -->|"F2 / BND-4: untrusted requests"| U
    O -->|"F2 / BND-4: direct public pipe requests"| B
    U <-->|"F2 / BND-4: authenticated local IPC"| B
    E <-->|"F3 / BND-3: proposals, policy and acknowledgements"| B
    U -->|"F4: request specific UAC action"| A
    A <-->|"F4 / BND-5: authorized policy transaction"| B
    E <-->|"F5 / BND-6: service-owned state"| ES
    B <-->|"F6 / BND-6: protected state"| BS
    B -->|"F7 / BND-7: bounded clock writes"| W
    A -->|"F8 / BND-5,7: installation and restoration"| L
```

The outer box is an **installation boundary**, not a shared privilege boundary. UI, engine, broker and helper run under different effective authorities. The numbered crossings map to the flow inventory in section 14. Other local processes can call the public pipe directly; the official UI is not an authorization boundary. F1 also covers conditional certificate AIA/root/revocation retrieval, potentially performed by delegated Windows services; the held verifier route and actual egress owner must qualify under section 18.7.2. The time-endpoint node is not proof that all retrieval is engine-only or limited to those endpoints. The installer also creates protected files and service configuration, as detailed in section 19.

The engine publishes bounded redacted status/support snapshots through the broker for authorized consumers. Each process writes its own diagnostic sinks; the broker does not relay the full engine log stream. Authoritative snapshots and acknowledgements determine UI status, independently of log delivery. The broker cannot establish that a compromised engine's claimed UTC is true merely by checking its service identity. SCM starts the two services; the UI is optional at runtime, and the helper is not a permanent daemon. Closing the UI has no effect on synchronization. The broker has no Internet data path.

### Correction request and acknowledgement

```mermaid
sequenceDiagram
    participant U as Slint UI
    participant B as Clock broker
    participant E as Engine service
    participant N as Time sources
    participant W as Windows clock
    U->>B: Request refresh under current policy
    B->>B: Authenticate caller, authorize and coalesce
    B->>E: Request measurements for current generation
    E->>N: Bounded NTP or NTS exchanges
    N-->>E: Untrusted responses
    E->>E: Admit scale, LI, exchange span and generations; select agreement
    E->>B: Typed bounded correction proposal
    B->>B: Check identity, ownership, epochs and total budget
    alt Current proposal is authorized and within bounds
        B->>B: Durably reserve operation identity and authority
        B->>W: Apply permitted correction
        W-->>B: API result and adjustment readback
        B->>B: Persist known outcome; retain unknown on failure
        B-->>E: Return confirmed outcome or explicit unknown
        E->>E: Reconcile confirmed actuation; hold unknown
    else Admission or ownership fails
        B-->>E: Reject with no new clock write
    end
    B-->>U: Coherent status, freshness and reason
```

An API success/readback acknowledges what the backend applied or accepted; it does not itself measure end-to-end UTC accuracy. Publish successful applied-state acknowledgement only after its durable outcome is recorded. Lost acknowledgements and crash-unknown effects follow section 10.2.1; they never authorize a duplicate relative correction. The UI request carries no target timestamp or destination. Both diagrams describe required future behavior, not tested implementation.

### 3.1 Component responsibilities

| Component | Owns | Must not own |
| --- | --- | --- |
| Pure time core | Packet-independent domain types, source histories, selection/combination, model and state transitions | Sockets, filesystem, Windows handles, ambient wall-clock reads, process privileges |
| Engine service | DNS/UDP/TLS, NTS secrets, bounded timers, sample admission, core event loop, correction proposals | Clock-setting privilege, machine-policy mutation, installation, arbitrary process launch |
| Clock broker | Final operation authorization, immutable active policy, correction limits, clock writes, generation/lease accounting, safe cancellation | Internet networking, TLS parsing, public NTP parsing, general-purpose privileged commands |
| UI | Presentation, local preferences, accessible interactions, permitted requests and redacted diagnostic export | Direct system clock changes, service binary replacement, hidden security-policy changes |
| Elevated helper/installer | Service registration/account rights, ACLs, installation, upgrades, W32Time takeover and policy changes | Long-lived network parsing or a general command execution API |

### 3.2 Suggested project boundaries

Proposed workspace members are `time-domain`, `time-core`, `ntp-wire`, `nts-client`, `ipc-contract`, `windows-platform`, `engine-service`, `clock-broker`, `desktop-ui` and `admin-helper`. These are ownership boundaries, not a requirement to create ten crates immediately. P0 may combine adjacent small modules while preserving dependency direction. The shared `diagnostics` module and role-specific Windows adapters are specified in section 3.4; they need no additional daemon or mandatory crate split.

`time-domain`, `time-core`, protocol parsing and IPC data types must forbid unsafe code. `windows-platform` contains reviewed Windows FFI and RAII ownership for handles/tokens/registrations. TLS and AEAD come from maintained libraries, with selected providers and licenses recorded. Do not rewrite cryptographic primitives to reduce dependency count.

The core takes typed events and returns decisions plus deadlines. OS shells obtain observations and perform effects. There is one event owner for each source/clock model and one writer for each persistent state class. No global service locator, event bus framework, reflection-based command router or speculative extension system is needed.

Each state transition has one implementation at its owner. Share the rule
between callers in the same trust boundary. Reacquire observations and
recheck current authority at every required decision. A caller cannot
transfer its authority by passing a previous success to another role.

For sample admission the Engine serializes the decision against the original
Broker revision and withdrawal. Core alone applies the checked history change.
Keep numerical preparation separate from publication. The Engine must keep
the original guards effective through the history and freshness update.
Tests can supply controlled observations to this path and independently
inspect the result. Test inputs must remain unavailable to live callers.
See the [Engine handoff](../tasks/engine-transport-pilot.md#shared-engine-to-core-publication)
for implementation status and prerequisites.

#### Experiments and product decisions

Prefer the simplest design that meets the same requirements. A Windows
clock, power or privilege boundary may require work absent from Chrony.
Keep a necessary safeguard when its contract and failure case justify it.
An optional claim of better accuracy, availability or efficiency needs
evidence at the affected consumer.

Use the existing task and work budget when a platform assumption is open.
Name the decision, the simplest viable baseline and the observation that
would distinguish the alternatives. For example, model a slew interrupted by
sleep and compare requested correction with independently observed delivery.
A model can expose a bookkeeping error. Only qualified native observations
can settle what Windows delivered. Keep the native question open if held.

At the agreed stop, integrate the supported behavior through its existing
owner, simplify it, or park the experiment with the missing observation and
re-entry condition. Keep negative results. Expose only the interface needed
by a current caller. Before retiring a parallel path, migrate its consumers
and preserve independent oracles, fault controls and compatibility obligations.
Apply this at the affected boundary without adding a separate review gate.

### 3.3 Trust boundaries

| ID | Crossing | Admission and authority | Failure result |
| --- | --- | --- | --- |
| BND-1 | UDP network to NTP/NTS parser | Bounded bytes, association correlation, authenticated protected data before mutation | Drop bounded packet; preserve good source state; count reason without log flooding |
| BND-2 | DNS/TLS/NTS-KE to association state | Endpoint policy, certificate checks, bounded KE records, exporter context, provenance | No new association or clock actuation; backoff with explicit cause |
| BND-3 | Engine to broker | Exact allowed service identity, current generation/configuration, typed bounded proposal, broker limits | Reject; no clock effect; cancel stale transient lease where required |
| BND-4 | UI/other local process to status/operator endpoint | Windows token and operation-specific rights; mutually authenticated endpoint | Deny operation; no elevation through UI assertions |
| BND-5 | Elevated helper to policy/lifecycle owner | Elevated administrator or explicit delegated role, revision check, narrow transaction | Reject stale/unauthorized change; preserve last accepted configuration |
| BND-6 | Files/registry to services | Protected ACLs, versioned bounded parse, integrity/provenance and atomic replacement | Distinguish corrupt optional cache from invalid mandatory policy; never default to weaker trust |
| BND-7 | Broker to global Windows clock/SCM | Exclusive product ownership, actual capabilities, finite correction contract | Stop unsafe actuation and expose blocked state; recover through explicit lifecycle |
| BND-8 | Source/dependencies/build to approved installation | Pinned origins, review, license/SBOM, isolated build, profile-specific artifact authentication, David's release approval and protected deployment | Block unqualified release/install; broad signer trust alone establishes neither the approved NevroTick release nor helper authority |

### 3.4 Shared Windows adapters and diagnostics

Use the existing `windows-platform` boundary for reusable Windows integration. Add a small platform-neutral `diagnostics` module for the contract in section 12.3. Shared code is linked into the relevant processes and runs under each process's effective token; it neither shares the broker's authority nor creates another resident service. Logical modules may become separate crates when their dependency boundary warrants it.

| Boundary | Responsibility | Authority and dependency limit |
| --- | --- | --- |
| `windows-platform` | Reviewed native resource ownership, error capture, service hosting, clock observations, pipe/identity mechanics, notifications, protected storage and Windows diagnostic sinks | Narrow role-specific adapters; no source selection, generic command executor or global `WindowsManager` |
| `ipc-contract` | Portable versioned message types, bounded framing/strict decoding and checked conversions | No Windows handles, ambient OS access or claim that decoded identity/approval fields authorize an operation |
| `diagnostics` | Event IDs/fields, privacy rules, finite verbosity profiles, bounds and sink interfaces | Platform-neutral; no clock policy, service lifecycle control, log upload or subscriber installation by a library |
| Executable composition | Select its adapters, install its diagnostic subscriber/sinks and own their shutdown | Engine owns NTP/NTS networking; §19.8's ordinary worker owns update retrieval; broker owns current authorization and clock writes; helper/installer owns elevated lifecycle; UI owns Slint view state, widgets and UI-thread rules |

Separate clock observation from actuation: only the broker composition exposes the clock-write adapter, after its serialized current-state guard. Keep SCM service-host callbacks distinct from installer/helper service-registration and W32Time lifecycle operations. Common persistence mechanics preserve the separate engine-secret, broker-policy and journal writers/ACLs in section 12.1. Common pipe mechanics preserve the three independently authorized command surfaces in section 5. Native GUI bindings stay UI-owned so headless services do not acquire GUI dependencies.

Each adapter documents exact rights, owned/borrowed resources, native destructor, error semantics, thread affinity, cancellation and callback lifetime. Use the correct resource-specific RAII owner, not a universal handle destructor. Capture native errors at the failed call and return bounded typed outcomes; uncertain effects require owner-led reconciliation. Dropping a future does not prove native work stopped, and process termination does not promise destructor-based clock restoration. Preserve section 17.1's native-job admission and completion rules.

If a selected adapter uses COM, its composition owns per-thread apartment
initialization and balanced teardown, process-wide security initialization before
an unintended implicit initialization, and the actual proxy/callback direction.
Record the selected class's activation, authentication/impersonation, agility or
marshaling and object-release obligations. Final `CoUninitialize` can dispatch
pending COM messages; retain callback state and shutdown guards through that
potentially reentrant phase. Qualify activation under the final role's mitigations
without widening privileges or introducing a generic COM framework. The
[COM integration findings](plans/windows11-integration-follow-up.md#3-service-lifecycle-installation-and-com)
refine CHECK-16/27 only when that adapter is selected; a COM client is not thereby
an exposed remote server.

Module visibility, private constructors and selected features reduce accidental misuse; actual tokens, object ACLs, peer authentication and current broker guards enforce authority. Check each emitted binary's resolved dependency/feature closure so shared code does not pull TLS/networking, GUI or an unnecessary runtime into unrelated roles. Do not expose arbitrary commands, paths, service names, raw Win32 dispatch or caller-selected privilege escalation through a shared API.

Keep dependency direction acyclic: portable domain/contracts and the diagnostic facade do not depend on Windows adapters; Windows sinks implement the narrow diagnostic interfaces; executables assemble them. Platform failures return to their owner for one useful event rather than recursively logging inside a failing sink. Narrow traits are justified by a real effect seam or test substitute; a speculative cross-platform framework is unnecessary. CHECK-1/2/3/14/15/17/26/27 supply the relevant evidence; mock adapters prove logic only, not Windows enforcement.

---

## 4. Windows identities and privileges

### 4.1 Selected account topology

The authority design requires separate own-process engine and broker services. The retained MSI design uses a broker virtual service account, such as `NT SERVICE\RustTimeBroker`, and a LocalService engine with its own restricted service SID. That virtual account has no direct packaged-service manifest mapping. The selected MSIX target must establish a supported provisioning design meeting the same boundary before normal service work; neither that account mapping nor the alternative of two separate LocalService processes is qualified. Section 19.4 owns this open implementation question. Grant clock authority only to the broker and configure a required-privilege allowlist for each service; final names and SIDs are protected deployment constants.

LocalService is not sufficient isolation by itself. Windows policy can grant it change-system-time privilege, and its ordinary token includes other powerful rights. SCM's required-privileges setting removes unneeded privileges at process startup; services sharing a process receive the union, which is another reason to avoid shared-process hosting. `SetSystemTime` can enable a present clock privilege, so merely leaving it disabled is not a defense. [S04, S05, S06, S07]

The engine's effective token must lack `SeSystemtimePrivilege`, `SeDebugPrivilege`, `SeImpersonatePrivilege` and unnecessary process/token-management rights. [Section 4.1.1](#411-service-privilege-profiles) fixes the complete privilege sets for both services; checking only those three forbidden engine privileges is insufficient for product admission. Identity-level pipe authorization must be proven without retaining broad impersonation authority. Inspect actual tokens at startup and in qualification tests. An unexpected privilege, including a disabled one, is a configuration error, not an informational warning.

Track configured value, documented activation point, observed token/policy and
pending restart/reboot separately. Required-privilege changes apply at the next
service start; Microsoft documents service-SID and non-crash failure-actions-flag
changes at the next system start. Qualify first installation separately rather
than infer a universal reboot rule. Configuration readback alone cannot admit
clock takeover. Service-SID write restriction also does not replace explicit
read-confidentiality ACLs. See [service-state research](plans/windows11-integration.md#4-make-installation-and-service-state-reflect-actual-windows-behavior).

Use service SID restrictions, explicit process/token object security and non-inheritable handles. The engine must not open the broker for injection, token duplication or writable memory. ACLs must not grant broad LocalService access merely for convenience. A virtual account can present machine credentials on a network; under every candidate identity, deployment-owned service network restrictions must deny the broker's external networking. [S08, S09]

The exact token/ACL configuration is a P0 proof gate. If the LocalService/service-SID combination cannot meet isolation tests, the distinct engine virtual-account design remains a comparison requiring supported package provisioning. No account alternative is automatically admitted, and failure is not permission to run both services as LocalSystem. A concrete unsupported requirement blocks the affected implementation/release claim and goes to David for delivery reconsideration.

Object ownership is part of that proof. A service SID in a DACL does not by itself
change the default owner: a LocalService-created file can remain owned by the
shared account. Owner-mediated DACL changes can defeat an otherwise narrow allow
list, subject to the actual token and access checks. Qualify a per-service default
owner, an appropriate `OWNER RIGHTS` descriptor, or the permitted distinct-account
alternative. Record owner SID, DACL, effective rights and inheritance for runtime
creation, staging/replacement, logs and relevant process/token/kernel objects.
Use a second LocalService service to challenge owner-mediated access after creation
and replacement, alongside intended-service positive controls. Do not assume every
restricted token can exploit this, or that DPAPI cures shared-account access. [S115]

TokenOwner/defaults for later object creation are distinct from the security of
the token object itself and from the initial process/thread descriptors. If a
per-service default owner is selected, its SID must be eligible in the actual
creation token; primary and impersonating paths need separate accounting.
A ServiceMain fixup cannot prove
protection before it ran. The selected launch path must establish creation-time
isolation before even a controlled management start, then qualify later runtime
creation/replacement under the existing object matrix. The
[pre-start provisioning refinement](plans/windows-msix-store.md#75-pre-start-provisioning-authority-and-admission--5-november-2026)
retains the source basis and native proof obligations; it selects no account,
topology, TokenOwner mechanism or new authentication protocol.

#### 4.1.1 Service privilege profiles

**Selected design, 9 November 2026, Asia/Tbilisi:** David requested explicit
privilege choices for each service. These profiles refine the existing
least-privilege boundary; they do not establish an installed token, settle the
MSIX account/provisioning mapping or authorize Windows execution. W11-W05/S0.2
and W11-W10 own implementation and qualification through
[the privilege handoff](../tasks/windows11-integration.md#438-service-privilege-profile-handoff--9-november-2026).
The [API/source rationale](plans/windows11-integration.md#service-privilege-source-review--9-november-2026)
and [paired checks](windows-time-development-hardening.md#service-privilege-profile-qualification)
retain the same CHECK owners.

| Runtime role | Explicit SCM `RequiredPrivileges` names | Complete admitted primary-token privilege set |
| --- | --- | --- |
| `engine-service` | `SeChangeNotifyPrivilege` | Exactly that privilege. Clock, debug, impersonation and every other privilege must be absent, even if disabled. |
| `clock-broker` | `SeChangeNotifyPrivilege`; `SeSystemtimePrivilege` | Exactly those two privileges. System-time privilege is disabled outside the bounded authorized clock-effect scope below. |

These are privilege names, not service display names, configurable user input,
account rights assignments or object access masks. The installer/provisioning
record and runtime admission must consume the same reviewed role policy.
Use an explicit, correctly terminated, nonempty `MULTI_SZ`. An absent, empty,
malformed or extra-name list does not satisfy this NevroTick profile; do not
infer that an empty Windows list guarantees a privilege-free token.
Omitting a configuration update is not the same as setting this policy. [S06]

SCM filters privileges at the next service start; it does not grant missing
account rights or change an already running token. Services sharing a process
receive the union of their requirements, so own-process hosting remains
mandatory. SCM retains `SeChangeNotifyPrivilege` even when it is not requested;
including it explicitly avoids an ambiguous empty engine list. Its traversal
behavior does not grant arbitrary read/write access to the target object.
Keep account-policy assignment, SCM configuration, activation, token observation
and actual operation results distinct. [S06, S140]

**No other runtime privilege is admitted.** This is a complete allowlist,
not a blacklist of familiar dangerous privileges. In particular:

| Privilege family | Disposition and reason |
| --- | --- |
| `SeImpersonatePrivilege`, `SeDelegateSessionUserImpersonatePrivilege`, `SeTcbPrivilege`, `SeCreateTokenPrivilege`, `SeAssignPrimaryTokenPrivilege` | Absent from both services. Selected IPC captures an identification token and never performs effects as the client; neither role creates arbitrary logon identities or launches work as another user. |
| `SeDebugPrivilege`, `SeLoadDriverPrivilege` | Absent. Inspecting peers must use granted minimum object rights; neither service is a debugger or driver loader. |
| `SeBackupPrivilege`, `SeRestorePrivilege`, `SeTakeOwnershipPrivilege`, `SeSecurityPrivilege`, `SeRelabelPrivilege` | Absent. Required files/keys/objects need correct supported provisioning, owners and ACLs. Runtime services do not repair arbitrary ownership, bypass storage permissions or provision SACLs. |
| `SeIncreaseQuotaPrivilege`, `SeIncreaseWorkingSetPrivilege`, `SeLockMemoryPrivilege`, `SeIncreaseBasePriorityPrivilege`, `SeSystemProfilePrivilege`, `SeProfileSingleProcessPrivilege` | Absent. Resource tuning, process creation or diagnostic convenience does not justify expanding the runtime profile. Qualify required bounded memory/diagnostic operations under the selected token. |
| `SeTimeZonePrivilege`, `SeShutdownPrivilege`, `SeRemoteShutdownPrivilege`, `SeCreateGlobalPrivilege` and every unlisted privilege | Absent. UTC clock control is the broker's one exceptional privilege; display conversion, shutdown notification and an object name alone grant no additional authority. |

An API/provider that requires an additional privilege is a concrete compatibility
finding. Resolve it through the existing operation owner or bring the supported
design/security tradeoff to David; never silently widen the set, retain a more
powerful duplicate token, switch to LocalSystem or retry under another identity.
The normal-user UI and elevated lifecycle helper are different roles; do not
apply these service-token sets to their user/installer tokens. Helper object
rights and any necessary scoped privileges require their own actual operations;
this selection grants them no new authority.

**Complete runtime observation and admission.** Resolve the admitted privilege
names to LUIDs on the observed Windows instance; do not hard-code portable LUID
values. Enumerate the entire primary-token `TokenPrivileges` result and compare
the present set, not merely the enabled entries or three known forbidden names.
An extra/unknown LUID, missing required privilege, incomplete or failed capture
blocks normal service work. Keep actual attribute bits and lookup/capture errors;
an unrecognized entry cannot disappear from the observation.

Verify the expected account, service/restricted SIDs, own-process instance,
object security and effective thread context separately. Ordinary service work
and clock effects must not run with an unexpected thread impersonation token.
A captured client token in §5.4.2 is a separate authorization input; a legitimate
user/admin client's token is not required to match a service's privilege set.
Query-only startup observation must not silently repair/remove unexpected rights
and then claim the initial token conformed. Privilege/SID changes and
first-install/repair/update activation need the existing lifecycle evidence.

**Clock privilege lifetime.** The broker's ordinary-work admission requires
`SeSystemtimePrivilege` present but disabled. After current actor, generation,
ownership and correction-budget guards pass, the single clock-effect owner uses
a short synchronous enable/use/disable scope for the selected setter. No await,
callback, client impersonation or unrelated work belongs in that scope; primary
token adjustment affects the process, not only one Rust function or thread.
Serialize every product path that can change this privilege or clock state.

`SetSystemTime` enables a present system-time privilege internally and disables
it before return; disabled privilege therefore does not protect the engine.
`SetSystemTimeAdjustmentPrecise` requires the caller to enable it and disable
it afterwards. Check `AdjustTokenPrivileges`' Boolean result **and**
`GetLastError`, including `ERROR_NOT_ALL_ASSIGNED`, and verify the effective
disabled state before ordinary work resumes. Do not use irreversible
`SE_PRIVILEGE_REMOVED` for temporary scoping: authorized later cleanup/recovery
still needs the same privilege. [S07, S137]

If enablement fails, perform no clock effect. If a setter's outcome or the final
disable/readback is uncertain, stop normal actuation, retain the actual outcome
and custody, and use the existing bounded broker-fault/recovery owner in §10.4;
do not claim successful restoration, reset the clock blindly or rely solely on a
destructor. A live broker retains the ability to re-enable a present privilege;
temporary disabling is not a security boundary against compromise of that broker.

**Source/evidence limit — 9 November 2026.** The portable owner now retains the
complete bounded LUID/attribute set, and laboratory native adapter source resolves
four fixed names. Both laboratory callers compare the exact role profile before
worker preparation. The [current qualification record](../tasks/windows11-integration.md#438-service-privilege-profile-handoff--9-november-2026)
separates completed platform measurements, caller qualification and native gaps.
Historical three-fact receipts retain their narrower scope. Native capture,
cleanup, account/SID/ACL, effective SCM policy and installed behavior remain
unqualified. Reviewed owned-Sandbox jobs follow the
[current execution scope](../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026);
this supplies no live-host mutation permission. Separate fuzz/storage/UI holds and
post-V1 formal deferral remain.

### 4.2 Operation authorization

| Operation | Default authority | Required protection |
| --- | --- | --- |
| Read redacted status and source quality | Local interactive users allowed by installation policy | Local-only endpoint; bounded snapshots; do not expose NTS keys or private diagnostics |
| Request refresh of existing configuration | Same users, subject to broker policy | Rate limiting, coalescing and no server/address arguments |
| Change UI theme, window size, display preferences | Current user | Per-user storage, no effect on machine policy |
| Change own UI diagnostic profile | Current user | Bounded process-local collection, no service effect |
| Start/stop scoped service diagnostic collection | Elevated administrator through the helper/broker path | Current authorization and diagnostic revision; finite profile/scope/duration, local expiry, no arbitrary filters or paths (section 12.3.3) |
| Change sources, minimum agreement, bootstrap profile, step/rate bounds | Elevated administrator | Broker rechecks token and expected policy revision |
| Approve a large exceptional correction | Elevated administrator or explicitly delegated operator | Single-use, current-generation action bound to the proposed correction and policy |
| Install, update, remove, alter service identity or take over W32Time | Elevated installer/helper | Signed protected binaries, transaction journal and rollback |

A future delegated operator group may receive a documented subset of product operations. It must not receive `SERVICE_CHANGE_CONFIG`, general filesystem/registry write authority or `SeSystemtimePrivilege`. Windows account permissions apply to other processes under that identity; UI signing alone creates no executable-exclusive boundary. The additional application-admission policy below must be established separately. [S10]

The normal UI profile specifies `asInvoker`. This preserves the permission level
of the launching process; it does not remove inherited elevation, and an
explicitly elevated launch can still produce an elevated UI. The manifest setting
or absence of an elevation request in source therefore proves no unelevated
effective token. Existing P0/P5/P6 native/package qualification must inspect the
delivered manifest, supported activation path and actual token. Section 19.2's
installer handoff rule still applies; this does not select an automatic
de-elevation mechanism. [S139]

The UI may invoke the approved installed elevated helper through a supported UAC flow for a specific operation. The direct MSIX profile must bind installed package/publisher identity, approved release and actual protected payload to helper/IPC authorization under sections 19.4–19.5; an unrelated validly signed executable is not authorized. Exact capability and activation requirements outside the Store remain unqualified. Retained MSI profiles have their own installed-file trust requirements; missing signatures cannot become successful verification. The helper re-reads authoritative service state and validates a bounded request; it must not trust a user-writable temporary command file or accept arbitrary executable paths, registry keys, shell commands or Windows service names. UAC cancellation leaves policy unchanged.

**Profile-separated elevation, 24 November 2026:** the elevated helper's actor
and profile need not be those of the initiating UI. Do not infer that user's
preferences, paths, HKCU or credentials from the helper's current-user context.
Keep personal preferences in the ordinary UI user's context and machine policy
under section 12's existing service owner. Authenticate the actual connected
actor, admitted component and current operation under section 4.2.1; a
caller-supplied original-user/profile field supplies no authority. Elevation
alone does not admit an unrelated program to normal protected IPC, while direct
Windows-object access and deliberate administrative recovery retain their
separate rights and threat scope. The [dated Microsoft source review](plans/windows11-integration-follow-up.md#profile-separated-elevation--24-november-2026)
and [W11-W05 qualification card](../tasks/windows11-integration.md#configuration-and-elevation-review--24-november-2026)
cover supported activation modes and profile compatibility. This introduces no
interactive-login or Windows Hello dependency for unattended service startup.

#### 4.2.1 Service management admission and administrative recovery

**7 November 2026 owner-requested hardening:** normal protected management must
use admitted installed NevroTick components and current operation authority.
Preserve deliberate elevated administration and owned recovery. Required
design/qualification target; no implemented-exclusivity claim. The [source review](plans/windows11-integration.md#service-management-hardening--7-november-2026)
records Windows mechanisms, limits and evidence owners.

| Operation | Normal route and required authority | Administrative/recovery scope |
| --- | --- | --- |
| Redacted status; argument-free measurement refresh under current configuration (§5.3) | Existing local interactive-user policy, rate limits/coalescing and bounded product IPC; retain minimum SCM/process query rights required for genuine-server verification | These existing public operations are outside the application-only protected-management target; they grant no machine-policy or lifecycle rights |
| Protected policy, scoped service diagnostics, exceptional correction approval | Admitted installed UI/helper as appropriate; actual elevated/delegated actor permitted for this verb; broker rechecks current policy, revision, generation and finite authority | Any separately supported administrative product entry point requires its own explicit verb/actor policy; elevation creates no implicit bypass on normal IPC |
| Engine correction proposal | Current intended engine service identity plus admitted installed component; private IPC and independent broker limits | UI, helper or administrator membership does not turn a request into an engine proposal or bypass broker effect guards |
| Start, stop, restart or configure product services | Approved elevated lifecycle owner, fixed product targets and exact per-operation SCM/service rights; ordinary UI requests the approved helper flow | Deliberately elevated administrative utilities may use rights granted by the reviewed service descriptor; record remote administration separately |
| Change service security, identity, image or recovery configuration; delete service | Installer/repair owner under supported package/SCM lifecycle, fixed targets and separately justified mutation rights | Explicit elevated administrative recovery remains possible; service runtimes and ordinary clients receive no general configuration, deletion or security-descriptor authority |
| Recover with UI/service unavailable; update, repair or remove | Independently usable compatible code, protected current journal, current authority and invocation under section 11.2 | Recovery must not require a healthy UI or the failed normal IPC path; preserve ownership, successor/GPO checks and durable outcomes |

Normal protected IPC requires all three: **OS-derived actor may
perform this verb; connected component satisfies the installed NevroTick
admission policy; current request/state permits the effect**. Genuine OS package
identity is useful evidence, distinct from a sender's package-name field. Bind
it to the actual connected peer, approved package/publisher/component/release and
protected payload under the selected MSIX profile. A package-family match,
filename, path, bare PID, signer-class pass or successful signature check alone
is insufficient. Keep full-trust activation distinct from AppContainer and
inspect the actual token; packaging does not fix elevation or live-process trust.

Before claiming this boundary, qualify native peer/process/token binding,
identity-query failures, replacement/PID-reuse races, injection, inherited or
duplicated handles and proxying by an admitted process. Holding a process handle
does not retroactively close its acquisition interval. Unknown/inconsistent identity blocks the affected protected route. Compromised admitted
UI/engine remain adversaries under section 14.3; valid component identity never
expands their finite rights. No embedded UI secret, unqualified AppContainer/
custom-capability scheme or PPL shortcut satisfies this gate.

SCM/service DACLs authorize security principals and handle rights, not executable
names. The SCM control callback supplies no authenticated original-caller
application credential. Keep product commands requiring application/request
identity behind qualified IPC; unsupported custom controls have no protected
effect. Tightening a DACL does not establish revocation of existing handles;
qualify pre-existing authority across repair/update and retain current broker
checks. Local-only pipes do not disable remote SCM. Normal product management
uses local paths; any administrative remote allowance/denial must be explicit
and observed under host policy, without weakening global SCM/RPC/UAC controls.

Retain bounded redacted decision evidence: observed route/actor/component,
operation, current policy/generation, decision and actual outcome. Record unknown
caller origin as unknown; an SCM event cannot supply missing application identity.
Malicious local administrator/kernel control remains outside the guarantee.
S0.2/S0.3, W11-W05/W11-W10 and P3/P6 own these obligations under existing checks;
MSIX provisioning, native execution holds and current development priority remain.

---

## 5. Secure local IPC

### 5.1 Transport requirements

Use separate logical interfaces for public status/refresh, administrative policy and private engine corrections. They share bounded transport/identity mechanics through section 3.4's Windows adapters and portable types through `ipc-contract`; permissions, handlers and command sets remain independently testable.

The initial transport is Windows named pipes with an explicit protected DACL, local-client restriction and first-instance creation. Use `PIPE_REJECT_REMOTE_CLIENTS` on service instances and `FILE_FLAG_FIRST_PIPE_INSTANCE` for initial endpoint acquisition; failure to acquire the genuine endpoint is a blocked service state. Section 5.4.1 defines subsequent instances and continuous name ownership. Grant clients specific data rights. Do not grant `FILE_GENERIC_WRITE`, which also grants pipe-instance creation. Keep server-instance ownership under the intended service SID. [S11, S12]

Clients request identification-level security QoS. The broker obtains the OS client token, authorizes the requested operation, and rejects failures without substituting its own identity. Token acquisition errors deny the request; failed reversion triggers the fatal-process rule in section 5.4.2. Recheck authorization on sensitive requests and invalidate sessions after relevant policy changes; do not trust a serialized `is_admin` field. [S13]

Application delegation has a broker-owned authorization revision. A revoked product grant invalidates outstanding approvals and existing sessions before another protected effect; reconnection does not revive that grant. Existing Windows tokens can retain old OS group/account information. P0 must define a bounded authorization lifetime and fail behavior when current OS/directory status cannot be established; simply rechecking the same token cannot promise immediate Windows account revocation. Keep that ASVS gap explicit. Any exceptional step approval is single-use and bound to the exact correction, authorizing identity, policy revision, clock generation and short broker-measured validity interval.

The [21 December private-status decision](nevrotick-owner-decisions.md#610-private-engine-status-authorization--21-december-2026)
selects the first fixed local Engine role's development profile. At each
reply submission and confirmation, acquire a fresh complete observation
of the original pipe, process, fixed SCM role, primary token, captured
request token, effective activation/protection and approved installed
component. Require the final checked monotonic decision within the original
request cutoff and strictly less than one second from observation start.
Use the original power context and current serialized product-grant
revision. Reject unavailable or expired authority. Withdraw on relevant
generation or grant changes, including observed power discontinuity, and
retain charged native work through actual retirement. Previously submitted
bytes may arrive after withdrawal, with confirmation and a second reply
withheld. This is an initial qualification maximum for the private read-only
status operation. SCM presentation/propagation, actual installed authority,
broader actor/directory policy, native enforcement and the shipping limit
remain open.

Authentication is bidirectional. Before sending a policy request or trusting status, the client verifies the connected server against trusted SCM/service/process identity. A PID returned by the pipe API is only a building block: the design must hold appropriate handles and address PID reuse and service restart races. First-instance creation alone does not stop a client connecting to a squatter before the real service starts. If this proof cannot be completed, P0 evaluates local `ncalrpc` with expected server SID and per-method authorization. No release may proceed with server authentication merely assumed. [S14, S15]

### 5.2 Message contract

Use a small versioned protocol with explicit message types, a fixed bounded header and a length-delimited body. Start with a human-inspectable UTF-8 JSON body using strict typed deserialization, duplicate/unknown-field rejection, integer time units and frame limits before body allocation. Section 6.1 defines the bounded decoder and its additional schema, field and work limits. A binary encoding is an alternative only if it measurably improves the product without weakening independent inspection/fuzzing.

Proposed initial bounds: 64 KiB per IPC frame, 16 clients, 4 in-flight requests per client, 256 queued service events, a 5-second ordinary request deadline and coalesced status notifications. Large diagnostic exports are generated by the UI from paged redacted data, not by granting the service arbitrary file-write paths. These are test-profile values to finalize in P0, not protocol standards.

Every request carries protocol major/minor, request ID and expected configuration revision where relevant. A correction also carries broker-issued engine generation, clock generation, sequence number, active-time freshness, source snapshot ID and policy revision. The broker uses its own time readings for expiry; it does not trust the worker's claim that a request is fresh. Duplicate IDs cannot repeat a step or policy transaction. Future major versions fail with an actionable compatibility error.

Authorization and schema admission are separate operations. Each handler identifies the protected effect, caller rights, bounds, idempotence behavior, deadline, cancellation path and error code. A valid schema never authorizes an operation. Partial reads, client disconnection, shutdown and cancellation must release handles and memory before test teardown. Section 5.4 specifies request identity, partial-frame progress, finite deadlines and actual native-completion custody.

### 5.3 Broker command surface

The private engine protocol may request capability/status reads, a bounded stable frequency estimate, a finite phase-slew budget, cancellation of a transient correction, and a specifically policy-authorized step. It must not expose raw Win32 APIs.

The broker clamps or rejects proposals against hard product ceilings and active administrator policy. Prefer rejecting semantically invalid proposals over silently changing their meaning. Any permissible quantization/clamping returns the actual applied result. The engine commits its model only after acknowledgement; a timeout requires reconciliation with broker state, not blind retry of a non-idempotent step.

The broker also enforces **cumulative correction accounting**, not just a per-message ceiling. Repeated individually valid phase requests must consume a rolling budget measured by the broker's monotonic clocks. Account for the actual integrated rate contribution, including a malicious proposal relabelled as stable frequency; cancelling, reconnecting, restarting the engine, or flipping sign must not refund consumed authority. Separate instantaneous rate, absolute accumulated phase movement, signed net displacement, authorized steps and changes to the retained base estimate. Counting only net displacement permits alternating-sign abuse. Conservative restart recovery must not clear consumed budgets, and an unknown ledger blocks new corrections until safely reconciled.

These bounds limit how quickly damage can accumulate; they do **not** prove UTC or impose a permanent absolute-error limit against an engine that paces its lies below the limits. Legitimate oscillator correction also consumes relevant rate/phase allowances. S0.7 must define defensible windows, units, hard ceilings, restart/boot semantics and a constrained recovery procedure using measured oscillator behavior. No invented permissive defaults are authorized by the requirement. See THR-19 and CHECK-3/10/12.

For scale, a constant 100 ppm contribution integrates to 8.64 seconds per day;
this is arithmetic, not an adopted oscillator allowance. OPEN-5 must record the
measured legitimate-drift envelope and the residual authority available to a
compromised engine. Budget policy needs an evidence-backed owner decision. Apply
the durable reservation protocol in section 10.2.1 before budget-consuming effects.

The administrative interface also admits the finite start/stop diagnostic-session operations in section 12.3.3. Only current administrative authority can change service collection; ordinary status readers may inspect its redacted effective state. These operations accept no filter expressions, sink paths or service-control commands and grant no time-setting authority.

The UI's “Sync now” requests earlier measurement under existing policy. It does not mean “set the clock to this supplied value.” Responses distinguish queued measurement, waiting for agreement, slewing, completed correction, holdover and blocked authorization.

### 5.4 Native IPC implementation and qualification

The 29 October 2026 comparison with Microsoft documentation and pinned upstream implementations supports the existing named-pipe, strict-contract and per-operation authorization design. The following refinements make native failure/lifetime rules explicit. They admit no transport library, new privilege, cryptographic overlay or application implementation. The existing `security-local-ipc` skill already directs agents to sections 4–6; this section is its canonical implementation detail.

#### 5.4.1 Endpoint lifetime and genuine-server proof

Use first-instance protection when initially acquiring a pipe name. Subsequent service-owned instances use the established protected descriptor without repeating the first-instance-only flag. Never retry a failed initial acquisition by silently omitting that protection. Keep continuous service ownership of the name while the endpoint is advertised ready: retain an owned anchor/pending instance or a qualified equivalent across idle periods, connection handoff, disconnect churn and recoverable accept errors. Reserve this listener capacity within the finite handle/connection budget. If the last owned instance is lost, stop admission, invalidate the endpoint incarnation and reacquire through the full initial checks. Kestrel's pinned listener illustrates maintaining a pending stream; it is evidence for the invariant, not adopted code or proof of our error paths. [S107, S110]

A pipe name, owner SID, first-instance result, executable name or bare PID alone does not authenticate the connected server. Microsoft documents that multiple instances share the first security descriptor, so an attacker-created instance can report the same owner. The selected SCM/service/process proof must bind the connected handle to the current intended service with stable process/token handles and account for status lag, invalid start/stop-pending PIDs and restart/reuse races. No sensitive request or trusted status is admitted while that proof is incomplete. Preserve section 5.1's local-RPC fallback gate; these examples do not select TLS, gRPC or a shared-secret scheme. [S107]

Apply [section 4.2.1](#421-service-management-admission-and-administrative-recovery)
to application admission on protected routes. Captured token authorization and
peer component admission establish separate facts; neither replaces current
effect guards. Qualify acquisition races and handle delegation as well as PID
reuse. Identification-level client QoS must be explicit at the native open, and
remote-client rejection must hold for every exposed pipe instance.

#### 5.4.2 Caller identity, impersonation and reversion

Freeze the request-to-token binding procedure for the selected native byte/message mode, framing and security-context tracking before P3. `ImpersonateNamedPipeClient` applies to the calling thread and the last message read. Bound any initial read needed for identification; capture and bind identity before another read can replace the context attributed to that request. Fragmentation, read-ahead, pipelining and changing thread security contexts must not mix principals within an admitted request. Reject ambiguous/changing attribution and qualify the exact adapter behavior. [S106]

Keep impersonation, token acquisition and reversion in one short synchronous thread-bound scope. Do not await, yield, dispatch application work, invoke callbacks or perform unrelated privileged I/O while impersonating. After successful reversion, dispatch only the explicit captured token/identity and immutable request context; the serialized effect owner still rechecks current rights, revisions and budgets. Unknown/anonymous identity or failed token acquisition rejects the request without substituting the broker's identity. Qualify identification-level token opening, including `OpenThreadToken`'s `OpenAsSelf` semantics, without adding broad impersonation privilege. [S106]

The [service privilege profiles](#411-service-privilege-profiles) retain no
`SeImpersonatePrivilege`. Every native client open/reconnect explicitly requests
`SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION`; freeze context-tracking and
effective-only choices separately in the selected adapter contract. Validate the
captured impersonation-token type and `SecurityIdentification` level, rather
than assuming absence of the privilege prevents every impersonation path.
`OpenThreadToken` with `TOKEN_QUERY` and `OpenAsSelf=TRUE` still requires the
appropriate object access; failure rejects without a broader-privilege fallback.
Revert successfully before authorization/dispatch, and pass the captured handle
explicitly to token checks. The client's token is evidence, not a context in
which the service may perform a clock, file, registry or SCM effect. [S13, S106]

Authorize against effective token semantics: enabled versus deny-only groups, restrictions, the required service identity and any operation-specific elevation requirement. Finding an Administrators SID in raw token groups is insufficient. Where a token-check helper permits an ambient/null-token fallback, pass the captured client token explicitly. These rules do not remove section 5.1's OS-account/group revocation limits. [S106]

**Failed reversion is a fatal process fault.** If `RevertToSelf` fails, do not return the thread to an executor, handle another request, or attempt privileged clock cleanup under the uncertain context. Trigger the qualified fatal-process/SCM recovery path; no logging success, unwinding or destructor is a prerequisite for stopping request execution. Qualification must include the retained-rate and ownership limits in section 10.4/CHECK-12. The existing broker-crash envelope must cover this path before production actuation; no new watchdog or unconditional clock reset is implied. Microsoft explicitly recommends shutting down the process after failed reversion. [S106]

#### 5.4.3 API selection must preserve the security policy

Before admitting a pipe wrapper, prove it can express the protected descriptor, non-inheritable handles, precise requested client rights, identification-level QoS and local-only behavior on every connection/reconnection. Distinguish a client's requested access mask from the DACL's granted rights; test the actual combination. Do not broaden client ACEs or permit server-instance creation just to satisfy a convenience API. Use a narrow native handle constructor and documented ownership transfer where necessary, with explicit cleanup on failed transfer. No generic raw-handle escape belongs in `ipc-contract`.

The inspected Tokio 1.54.1 source passes null security attributes from `ServerOptions::create`; its client convenience options request generic read/write rights. Helpful defaults do not supply NevroTick's full security policy. Its raw security-attribute/handle routes need reviewed ownership and feature admission if selected. This comparison does not add Tokio to the broker or UI; the engine-only initial runtime decision in section 18.6 remains. [S108]

Map native outcomes to typed states before application dispatch. For example, `ERROR_PIPE_CONNECTED` can mean a valid connection won a creation/connect race; `ERROR_IO_PENDING` indicates unfinished native work, and a message-mode `ERROR_MORE_DATA` result contains only part of a message. Qualify the selected mode and actual wrapper mapping. None of these outcomes by itself admits an application frame or authorizes its effect. [S107, S109]

#### 5.4.4 Framing, cancellation and native completion

Give each connection one bounded frame-reading owner and a serialized frame writer. Preserve header/body progress and response write offsets across resumable cancellation, or discard the connection when progress is uncertain. Never reinterpret a partial body's remainder as a new header, interleave response bytes, or restart a partially written frame from byte zero. Tokio documents partial progress on cancelled `read_exact`/`write_all`; a cancellation-safe individual I/O primitive alone does not prove that the surrounding frame protocol is safe. Keep request/response correlation and existing ambiguous-effect reconciliation. [S109]

Set finite absolute elapsed deadlines for connection establishment, identity admission, header/body assembly and response delivery; a byte trickle cannot renew them indefinitely. Bound pending accepts, unauthenticated clients, partial buffers, reply queues and retries in the aggregate. Public-client floods and slow/nonreading clients must not starve private correction/control capacity or necessary broker cleanup. Qualify fairness/reserved capacity within existing limits instead of inventing larger queues. No unbounded flush waits on the clock-control path.

Native operation state, handles, buffers, overlapped structures and admission permits remain owned until actual completion. `CancelIoEx` requests cancellation without waiting; completion can still report success, cancellation or another error. Dropping a future or pipe wrapper proves neither completed writes nor bounded shutdown. The inspected Mio 1.2.0 pipe destructor cancels reads/connects but deliberately leaves writes to flush. It is the inspected lower-bound release of Tokio's declared dependency, not a resolved NevroTick graph. Qualify the actual locked adapter with stalled peers and stop/disconnect races; apply section 17.1's bounded work and recovery rules without releasing capacity early. [S108, S109]

#### 5.4.5 Evidence and threat coverage

Use the matrix in [development hardening section 9.9](windows-time-development-hardening.md#99-ipc-identity-framing-and-native-lifetime-verification), under existing CHECK-1/2/3/12/25/27. These refinements address THR-6/7/8/22/23/26 across BND-3/4/5, without changing the accepted command authority or adding an identifier family. Pure framing/token-substitute tests support narrower claims; actual identities, DACLs, remote rejection, instance races and native completion require isolated Windows evidence.

Retain adversarial tests for a caller with the actual authorized engine identity. OpenVPN's historical fixes provide concrete examples: CVE-2024-24974 added local-only pipe enforcement; CVE-2024-27459 checked message length before reading data from a compromised authorized process. Those C implementation defects do not establish a NevroTick vulnerability; they reinforce independent size/authority checks after identity authentication. No upstream code is copied by this amendment. [S111]

---

## 6. Domain types and state authority

Represent UTC, monotonic time, active-awake time, NTP wire timestamps, durations, phase offsets, frequency and uncertainty as distinct types. Never pass unlabelled floating-point timestamps across a privilege boundary.

**Public sign convention:** a positive offset means Windows is behind the estimated reference and needs to advance. The four-timestamp offset is `((T2 - T1) + (T3 - T4)) / 2`. Chrony's internal layers use differing conventions in places; the port must translate at a named boundary and test the complete sign through actual Windows actuation. Keep timestamp differences in checked integer/fixed-point form before converting small deltas for regression. [S16, S17]

| Record | Canonical owner | Essential fields and invariants |
| --- | --- | --- |
| LogicalSource | Administrator-approved configuration | Stable ID, intended NTS identity, endpoints, independence group, time scale, trust profile; several IPs do not create several votes |
| Exchange | Engine association | Request token/UID, endpoint, send/receive timestamp pairs, association and clock generations, deadline; one accepted response |
| ValidatedSample | Protocol admission | Offset/delay/dispersion, stratum and raw LI claim, full possible exchange span, time of observation, authentication and certificate-time provenance; current scale-segment/leap-policy/mapping admission under §10.5 |
| SourceEstimate | Pure core | Offset at a stated common instant, frequency/skew, uncertainty interval, aged statistics and reason for eligibility/rejection |
| SelectionSnapshot | Pure core | Eligible set, interval majority, principal, supporters, rejected set, configured minimum and generation |
| CorrectionProposal | Engine; authorized by broker | Finite phase/rate request, expected revision/generation, deadline, source evidence reference and step permission |
| AppliedCorrection | Broker | Operation identity, durable outcome or explicit uncertainty, actual mode/rate/phase, quantization, application instant, remaining budget and generation |
| StatusSnapshot | Broker publication owner | Coherent versioned view with freshness, authentication, agreement, uncertainty, next action and last failure |
| TrustState | Protected persistence | Floor/model with uncertainty assumptions, evidence and supersession history; drift prior; separate NTS key/full-authentication ages and trust-policy revision; version/validation bounds |
| LeapKnowledge / LeapContext | Reviewed release data / pure core | Separate historical ledger, future coverage and effective UTC rule; current true-date interval, event guard and policy/mapping generation. Neither network LI nor raw Windows ticks establish this authority (§10.5) |

Network samples, administrator policy and measured actuation are different authorities. Status is a projection, not an alternative controller state. A cached observation has its own age/provenance and does not become fresh when the UI reloads.

Configuration changes and lifecycle discontinuities create generations. Replies from a previous configuration, resumed connection or pre-suspend clock mapping cannot publish current status or alter the clock. Cancellation is cooperative: late completions still check generation at the final publication/effect boundary.

### 6.1 Validation architecture and enforcement order

**Owner clarification, 6 November 2026:** all JSON/CBOR file and programmatic
input is potentially malicious at raw admission, including contributor changes,
English/translation sources, metadata/schemas, generated artifacts and signed
or packaged resources. Origin, review, earlier acceptance and signature checks
do not establish safe payload structure/content, bounded work or authorization.
Apply bounded strict decoding, private checked construction and the current
effect guard at their actual owners. Reuse immutable admitted internal values
only while their invariants/context remain valid; a fresh load is a fresh boundary.
The [catalog threat controls](plans/ui-localization.md) specialize this rule
without admitting a second schema engine, runtime dependency or execution path.

**Hostile-input assumption:** treat all user-entered product data and external programmatic data as potentially malicious at admission. This includes UI typing/paste, direct or automated IPC requests, peer/DNS/TLS data, configuration/imported/persisted records, and externally supplied process/native result fields where those surfaces exist. A UI widget, local process, authenticated channel, administrator identity, protected storage location or earlier acceptance does not establish that a payload is well-formed, bounded, semantically valid or authorized for the requested effect. Identity and origin supply only their specific verified guarantees; validation and current effect authorization remain mandatory. This rule introduces no new input surfaces or UI-M0 integrations.

Preserve the representation needed to detect malformed input, bound reads/work before allocation or expensive processing, and route accepted values through the protocol decoder or strict DTO path and checked domain construction. Keep data separate from format strings, executable commands, action identifiers and filesystem/destination authority. Reject invalid or unauthorized input without partial protected state changes, with bounded redacted diagnostics and cleanup. Test direct handler calls that bypass UI checks, well-formed but unauthorized/stale requests, and repeated individually bounded inputs that exceed aggregate budgets; valid neighboring inputs must still work. Immutable internal values whose enforced invariants remain unchanged retain the guarantees described in section 6.3.1.

**Selected approach:** `serde` plus `serde_json` for fixed JSON boundaries; `garde` for shared pure DTO/settings validation, invoked obligatorily by private fallible domain construction; explicit trusted-service checks for current authority and state. Every function and module has an enforced contract as specified in section 6.3.1. The owner adopted this baseline on 29 October 2026. The current [Cargo workspace](../Cargo.toml) and [locked graph](../Cargo.lock) include garde-backed bounded components; [section 1](#1-current-state-capsule) routes their source and task evidence. The complete production boundary/authority path and product qualification remain open. A small diagnostic adapter, `serde_path_to_error`, remains a gated convenience. No Zod-related crate or second annotation validator is selected. Section 18.5 pins garde and retains exact-graph admission. Rust's type checks and a successful garde validation do not establish source truth or current permission. [S62, S64–S66]

The decoder produces inert wire records with no network, filesystem, clock, service-control or logging side effects. `ipc-contract` owns versioned wire types and decoding; `time-domain` owns private invariants and pure checked conversions; each receiving service owns operation authorization and current state. Keep JSON and UI dependencies out of `time-core`. These may begin as modules rather than separate crates.

#### 6.1.1 Input-to-effect validation flow

```mermaid
flowchart TD
    I["IPC bytes or protected file bytes"] --> B["Bounded read and decoder"]
    B --> W["Strict inert wire record"]
    W --> D["Private fallible construction: garde and domain rules"]
    D --> G["Current authority and state guard"]
    C["OS caller identity and broker policy"] --> G
    G --> E["Serialized protected effect"]
    E --> A["Actual result and acknowledgement"]
    B -->|"invalid"| R["Bounded redacted rejection"]
    D -->|"invalid"| R
    G -->|"denied or stale"| R
```

The guard uses trusted caller identity, current policy/ownership and broker-maintained budgets; none is supplied by the wire record as proof. Transport authentication and coarse endpoint access checks already occur before a client is allowed expensive work. Decode and construction failures have no protected effect. A successful clock operation updates the model only through the actual acknowledgement. A file read has a file/schema-specific authority context, not a fabricated IPC caller.

Apply these layers in order:

1. **Admit and bound the input.** Verify the genuine endpoint and permitted connection; cap frame/file bytes, concurrent work, deadlines and queues. Decode only the stated protocol version/record kind. Read a file through the already-authorized fixed-path/handle procedure in section 12.
2. **Decode the complete representation.** Require the specified JSON shape, fields, primitive types and one complete message. Reject duplicate/unknown keys and invalid encodings before a domain object exists. Do not first normalize the payload into a generic `Value` tree.
3. **Construct a domain value.** The private fallible constructor invokes the shared garde validator and domain rules before publishing the value. Use checked conversion, exact units, field bounds, canonical identity and cross-field/profile rules. Consumers receive this checked output; the raw record must not later become the execution input. Deriving `Validate` without an unavoidable call does not satisfy this requirement.
4. **Authorize against current state.** At the trusted effect owner, check operation rights, revision, generation, request reuse, monotonic freshness, ownership and remaining cumulative authority. Tie validation and effect to the same serialized state transition or stable handle. Do not cache a blanket authorization in a long-lived `Validated<T>` marker.
5. **Apply and reconcile.** Recheck representability at the Windows adapter, record the actual result and publish only a coherent current-generation state. An ambiguous outcome follows reconciliation, not an automatic duplicate effect.

Pure invariants need not be reparsed between internal functions that preserve the same immutable validated type. A process boundary, deserialization, unchecked transformation, mutable escape or change to relevant policy/state creates a new validation obligation. Syntactic validation never establishes UTC accuracy, source independence, freshness, certificate trust or permission to set time.

### 6.2 Exact JSON and resource contract

The following is the default for security-relevant IPC, machine policy and broker journals. UI-only preferences may have a separately documented compatibility schema; they cannot supply authority-bearing defaults to these boundaries.

| Concern | Required behavior and qualification fixture |
| --- | --- |
| Object shape | Require objects for named records at every level. A derived Serde struct with serde_json can also accept a positional array; use reviewed map-only DTO handling and prove array substitution fails. `deny_unknown_fields` alone does not impose object shape |
| Unknown and duplicate keys | Reject unknown keys in every security-relevant nested record. Direct named-struct deserialization rejects duplicate recognized fields; test duplicate optional fields, discriminator fields and escaped spellings of the same decoded key. Avoid dynamic maps; if one is required, use a bounded visitor that detects all duplicate keys before insertion |
| Representation preservation | Do not validate after `serde_json::Value`/map normalization: repeated keys can already have been replaced. No generic JSON patch, `flatten`, `untagged` fallback, arbitrary extension map, or raw-value bypass on an authority-bearing record without a new reviewed contract |
| Complete consumption | Accept exactly one JSON document followed only by permitted JSON whitespace within its frame. When using a raw `Deserializer` or path adapter, explicitly call `end()` after the record parses. Test a second object, trailing scalar, garbage and partial frame |
| Required, optional and null | Each field documents presence separately from value. Security policy fields are explicit; missing or null is rejected unless the versioned contract permits it. Ordinary `Option<T>` commonly treats both as `None`; use an explicit presence representation or custom field decoder where they differ. Reject invalid supplied values rather than substituting a default |
| Integer spelling and range | Exact wire times, durations, revisions and counters use documented fixed-width signed/unsigned integers with named units. Reject strings, fractions, exponent forms and out-of-range values in these fields; reject `-0` under the chosen integer syntax. Never route exact integers through f64, `usize`, unchecked `as`, or a float-based schema |
| Floating-point computation | Regression/estimation may use f64 for deliberate numerical reasons. Reject NaN/infinity and out-of-envelope results at construction and after arithmetic/conversion; ordinary comparisons alone do not reject NaN. This is distinct from JSON syntax, which has no NaN/Infinity literal |
| Enum and version rules | Known string discriminators and explicit supported versions only; no catch-all success variant. Freeze each version's meanings, conversions and limits. A future version is rejected or handled by an explicit reviewed migration, never guessed |
| Identity and normalization | Decode escaped text once, canonicalize only as required by the field's domain, validate that canonical form and use it for comparison and effects. Keep an optional display label separate. Host identities are not arbitrary URLs or filesystem paths; DNS/IDNA/IP and endpoint admission follow the selected network policy |
| Limits | Preserve 64 KiB maximum IPC frames, 16 clients and 4 in-flight requests/client. Initial schema budget: no recursive records and at most 16 container levels; maximum 16 logical sources and 2 bootstrap helpers; explicit bounded strings, collections, cookies and per-file bytes. P1 freezes the field/file limit table before those inputs are enabled |
| Decoder work | Bound reads before body allocation, retain the JSON parser's recursion protection, and count collections during decoding. Never reserve directly from an untrusted length/size hint or read an unbounded file into memory. Decoder scratch space, escaped strings, error paths and queued responses belong to the budget; a post-parse `len()` check alone is not an allocation defense |
| Failure atomicity | Admission rejection causes no partial policy activation, network work, secret-store replacement or clock mutation. Proven precommit policy rejection keeps the prior valid revision; committed/indeterminate outcomes follow §12.2 reconciliation. Invalid mandatory startup policy/journal blocks effects. Invalid optional statistical cache is discarded as an explicitly documented recovery case |

Serde's unknown-field, conversion and default attributes are building blocks, not a complete strict-input policy. The source review confirmed direct-struct duplicate detection, Value-map replacement, the JSON struct array path, and explicit `Deserializer::end()` behavior. All must be qualified through the selected parser version, adapters and features. A bounded visitor does not mean every intermediate allocation is zero: the whole-frame cap limits parser scratch allocation, while narrower field/collection limits govern accepted state and further construction. [S62, S63, S64]

### 6.3 Domain construction and invariant preservation

Domain types have private fields and fallible construction through `TryFrom` or named constructors. Examples are `ServerIdentity`, `PollInterval`, `PhaseOffsetNs`, `FrequencyPpb`, `PolicyRevision`, `SelectionSnapshot` and `CorrectionProposal`. Positive offset retains the sign defined above; conversions to Windows units use checked arithmetic and validated post-conversion bounds. Immutable policy construction checks combinations such as poll minimum versus maximum, source caps, NTS-only selection versus bootstrap-only helpers, and configured agreement versus the actual deduplicated logical source set.

Evidence-bearing types have stricter construction rights than ordinary scalar newtypes. Only the protocol-verification path may construct an authenticated sample; only the broker's actual authorization path may create an internal approved operation. A sender-controlled `authenticated`, `admin` or `validated` field is not a construction proof. Recovered markers must regain their required provenance/freshness checks before use.

**Do not derive unrestricted `Deserialize` on an invariant-bearing newtype.** A constructor is ineffective if generated deserialization or another public path can create an invalid inner value. Prefer a separate DTO plus explicit fallible conversion; where direct domain deserialization is justified, route it through `#[serde(try_from = "WireType")]` or an audited equivalent. No public tuple field, unchecked `From`, mutable inner accessor, permissive `Default` or builder bypass may defeat the invariant. Restrict any test-only bypass to test code. [S62]

Share pure field and cross-field validators between the UI and the receiving service so a rule has one maintained definition. The UI uses them for immediate accessible feedback, then serializes an ordinary request. The receiver still decodes, constructs and authorizes it independently. An attacker need not use the UI. In-process callers must use the same constructors, and mutation/migration must produce a new validated value before publication.

For DTO/settings contracts, the constructor's shared validation path uses `garde::Validate`; complex cross-field rules use the same pure functions through garde custom rules or the constructor, with one maintained definition. Do not duplicate a rule in UI annotations and independent constructor arithmetic. Prohibit `#[garde(allow_unvalidated)]`. A field-level `#[garde(skip)]` requires a nearby reason identifying its actual enforcement owner, plus independent review; it must not silently exempt attacker-controlled values. Require an actual validation rule, recursive validation or the independently justified skip; metadata-only annotations do not discharge a field contract. Compile-time field coverage detects a missing annotation, not an incomplete or incorrect rule. [S66]

Keep the invariant-bearing representation private to the smallest owning module. No alternate constructor, deserializer, builder, mutable reference or interior-mutable handle may bypass the checked path. `garde::Valid<T>` proves that validation occurred; use it only where its wrapped value cannot invalidate the relevant invariant through mutation, and never as a token of current authorization. Failed construction returns a bounded error and publishes no partial value. Bound strings/collections before garde traverses them; its report allocation is not a decoder resource limit. [S66]

Some invariants are inherently contextual: a syntactically valid generation can be stale; a finite correction can exceed the remaining budget; a valid server name can resolve to a prohibited destination. Those checks belong to the authoritative owner at the point of use, including after asynchronous work. Typestate may represent an internal transition, but cannot freeze mutable Windows or network reality. Broker bounds constrain a malicious engine's proposals; schema success cannot prove its time estimate truthful.

#### 6.3.1 Contracts for every function and module

Every function, including private helpers, trait implementations and callbacks, has preconditions, output/postconditions, failure behavior and permitted effects. Its typed signature must express the guarantees it can enforce; document semantic units, ranges, ownership/lifetimes, relevant state, cancellation and non-obvious postconditions beside the API. Module contracts identify the owner of each invariant and the public routes that can construct or change it. Simple total helpers may use a concise Rust doc comment referencing a shared invariant, with precise types carrying the details; a separate report or runtime validator for each trivial call is unnecessary. The adopted public/private documentation lints require documentation presence and do not prove those semantic contracts.

| Contract crossing | Required enforcement |
| --- | --- |
| Raw, decoded, FFI, persisted or caller-supplied values enter a domain | Bounded admission followed by private checked construction; garde is mandatory for shared DTO/settings field rules, with checked domain conversion and custom semantic rules |
| An unchanged immutable validated value passes between internal functions | Accept the validated type and preserve its invariant; no repeated JSON parsing or duplicate garde call is needed solely because a function/module boundary was crossed |
| Arithmetic, normalization, aggregation, migration or mutation changes meaning | Check overflow, units, finiteness, ranges and cross-field postconditions before returning/publishing the new validated value; reuse the same constructors/rule owner |
| A function depends on mutable policy, generation, capability or external state | Check the current trusted context at use, including after awaits; serialize the guard/effect transition and retain actual native-operation ownership through completion |
| A function fails, is cancelled or obtains an ambiguous effect result | Preserve documented prior valid state, resource ownership and authority; reconcile uncertain effects before retry; return an explicit error or state instead of an unchecked partial success |

Consumers must use the checked return value, not an earlier unchecked copy. Production input/postcondition checks cannot exist only in `debug_assert!`, tests or a caller's convention. Use fallible APIs for invalid input and recoverable faults; fail closed at protected effects without using panic as routine hostile-input validation. Rust types do not prove all semantic postconditions: independent positive/negative tests, external consumer compile-fail checks for bypasses, and selected property/Kani checks must substantiate the guarantees they claim. Kani proofs retain explicit assumptions and bounds. Revalidation is required when a guarantee can change, not merely when control enters another function.

##### Source-visible types and assumptions — 18 November 2026

David requires explicit code, including types and assumptions, because AI agents
author, refactor and review it. The purpose is to keep intended choices local and
visible, reducing what agents must reconstruct from surrounding context. Correct
compiler inference or apparent obviousness alone does not waive this requirement.
For new or materially changed handwritten code, make intended types and semantic choices
visible at declarations and operations. Declare API and stored-field types;
default to explicit type annotations for named local bindings. Preserve domain
and role types through intermediate values. Pin numeric width/sign, units,
clock/epoch, collection shape and conversion/error destinations where they
affect interpretation, admissibility or effects. An inference placeholder alone
does not satisfy an explicit-type obligation.

Rust inference is statically checked. Genericity alone is not an exemption:
bindings expressible as declared generic parameters or named associated types
follow the same explicit-binding default. Anonymous or intentionally opaque local
implementation types may remain inferred when their governing input/output,
trait, ownership and semantic contracts are explicit. Do not add casts, boxing,
dynamic dispatch or wrapper layers solely to spell an anonymous type. Types that
must remain interchangeable may share a representation; meanings that must not
be substituted require distinct domain/role types or an enforcing owner check.
A type alias or repeated primitive annotation supplies no such separation.

Every consequential assumption has one disposition: established by a named
type/checked operation; checked dynamically by the current authoritative owner;
or documented with its evidence, validity/scope and unavailable/refusal behavior.
Place this beside the owning contract and reuse shared invariants. No unsupported
default, guessed conversion, caller convention or comment may replace a required
fact. Types cannot freeze external state, freshness, origin or native completion.

Apply the [shared implementation method](../.agents/skills/implementation/implement-rust-contracts/references/contract-enforcement.md#make-types-and-assumptions-source-visible)
and existing CHECK-25/affected owner checks. Review source-visible choices and
independent semantic controls separately. This instruction establishes no
repository-wide code audit, new analysis tool or completed implementation; apply
it within each authorized owner's existing work and qualification scope.

### 6.4 Boundary ownership and failures

| Boundary / owner | Validation responsibility | Failure and preserved authority |
| --- | --- | --- |
| UI/helper to broker / `ipc-contract` and broker | Strict wire DTO; shared policy rules; real caller/verb rights; current revision and replay controls | Bounded error; no policy or clock effect. UI displays a field-level error or elevation/action requirement |
| Engine to broker / broker | Strict correction DTO; exact units; finite envelope; current generations, freshness, ownership and cumulative budget | Reject/reconcile and preserve prior coherent state; no raw set-time command or constructor grants new rights |
| Broker to UI/engine / receiving client | Genuine server identity; supported snapshot schema; consistent revision, age, bounds and trust labels | Show unavailable/stale/incompatible, never synthesize a synchronized state from a malformed snapshot |
| Policy and journal / broker or installer | Bounded file read, strict versioned schema, validated migration, integrity/provenance and ownership procedures | Preserve prior valid policy on precommit rejection; reconcile committed/indeterminate outcomes under §12.2. Block unsafe startup/recovery when mandatory authority state is invalid |
| Drift/cache/secrets / engine | Size/version/source binding; range and age checks; secret integrity and permitted association use | Discard invalid optional state and reacquire; corruption never authorizes plain-NTP fallback or resets broker budgets |
| NTP and NTS / `ntp-wire`, `nts-client`, engine | Explicit bounded binary/TLS parsers, length arithmetic, record/authentication/replay/association checks, then domain sample admission | Packet or association rejection with bounded retry. No JSON-schema library validates these protocols |
| Installer maintenance / installer and broker | Fixed allowed operation, bounded properties/journal, effective caller rights, safe paths/handles and version transitions | No privileged file/service/process effect from a valid-looking but unauthorized request; retain recovery machinery |

### 6.5 Errors, diagnostics and proof obligations

Use stable error codes and allowlisted field paths, for example `sources[2].poll_min` plus `invalid_range`. Do not return parser `Debug`, raw offending values, full requests, NTS cookies/keys or detailed authorization internals. Map unknown/attacker-chosen field names to a generic bounded location. Proposal: at most 16 reported field errors and 4 KiB total validation-error payload, within the ordinary frame and rate limits. Truncate safely at a text boundary and signal omitted details without hiding the rejection.

`serde_path_to_error` can locate a parse failure; it neither validates domain rules nor makes a raw error safe to display. Its adapter also does not replace the complete-consumption check. Convert garde reports to the same bounded redacted product errors; never serialize arbitrary library errors directly. Bound traversal/allocation before report construction as well as emitted output. User-facing field errors associate with their UI widgets and preserve keyboard focus. Secret-bearing types avoid derived broad `Debug`. [S65, S66]

CHECK-25 qualifies the whole admitted-input-to-effect path, not just a library's `.validate()` result. Tests require valid neighboring inputs, exact integer round trips and independent expected results, bounded resource behavior, constructors that cannot be bypassed, and no effects for invalid input. Include external consumer compile-fail cases for private fields and prohibited construction/mutation routes, plus passing supported-constructor controls; runtime invalid/valid controls must enter the real constructor and consumer. Exercise transformed-output postconditions, cross-field rules, finite-value rejection and guard invalidation after asynchronous work. Checks of actual pipe authorization and Windows actuation stay in CHECK-2/3/10. This separation improves reliability without treating a validation library as a security boundary by itself.

The depth budget is a product schema/adapter requirement, not a claimed serde_json setter. The inspected parser has a built-in recursion guard but no public arbitrary depth-limit setter. Keep records nonrecursive, reject unexpected nesting through the actual DTO path, and qualify a bounded adapter if the desired lower bound cannot otherwise be enforced. Never disable recursion protection to make an input pass. [S64]

---

## 7. Chrony-derived numerical and protocol core

### 7.1 Port map and retained behavior

| Proposed Rust responsibility | Chrony 4.9 reference | Retain |
| --- | --- | --- |
| Exchange validation | ntp_core.c, ntp.h, ntp_ext.c, ntp_auth.c | Request correlation, sample admission, delay/outlier checks, reachability and polling |
| NTS client | nts_ke_client.c, nts_ke_session.c, nts_ntp_client.c, nts_ntp_auth.c | KE framing, exporter keys, cookie management, authenticated requests/responses |
| Source regression | sourcestats.c, regress.c | Weighted offset/frequency estimates, skew, sample aging and history pruning |
| Selection and combination | sources.c | Interval majority, eligibility gates, principal hysteresis and supporting-source combination |
| Reference discipline | reference.c, local.c, sys_generic.c | Drift learning, correction accounting, step/slew decisions, holdover and leap state |
| Source lifecycle | ntp_sources.c plus scheduler/resolver behavior | Source identity, endpoint replacement, retry and generation ownership |

Key reference functions include `SRC_SelectSource`, `combine_sources`, `SST_DoNewRegression`, `SST_GetSelectionData`, `REF_SetReference` and `update_slew`. Use exact pinned upstream source and fixtures. Maintain a deviation register whenever the Rust implementation intentionally differs. This is a behavior port with a new Windows shell, not a declaration of compatibility with every chrony option. [S17]

Chrony is a fallible reference. Do not preserve a confirmed upstream defect merely to achieve behavioral parity. Establish the correct result from an independent requirement, protocol contract or numerical oracle; add a regression test and record the correction, affected upstream revision and upstream fix/report disposition in the port ledger and deviation register. Apply the verification policy in sections 20.1 and 20.3 to retained algorithms and their Windows integration.

Use pinned NTPsec as an additional comparison for packet admission, send guards,
failure transitions and diagnostics, alongside the existing ntpd-rs reference.
This role neither replaces OD-01's Chrony-derived controller nor establishes an
independent truth oracle: upstream implementations can share ancestry and defects.
Do not prepend NTPsec's eight-stage filter or add its PLL/FLL without a separately
reviewed algorithm change and full trajectory evidence. The
[mechanism assessment](../tasks/s0.1-protocol-comparison.md#chrony-and-ntpsec-mechanism-assessment)
records inspected behavior, limits and retained source pins. [S122]

### 7.2 Sample-to-clock pipeline

1. **Admit the response.** Check bounds, association, endpoint, request correlation, authentication and clock continuity before any time-bearing state mutation.
2. **Estimate each source.** Accumulate a bounded history; estimate offset, oscillator frequency and uncertainty using chrony's regression behavior. Do not confuse the controller's own applied slew with oscillator drift: transform old samples for acknowledged corrections or keep them in a stable coordinate system.
3. **Age to one instant.** Extrapolate candidate estimates to a common reference instant and grow their uncertainty with elapsed time and frequency uncertainty.
4. **Reject inconsistent sources.** Apply eligibility gates and interval-majority selection. Enforce the configured minimum as an additional rule. No majority means no new disputed phase correction.
5. **Choose a principal.** Preserve chrony's distance/stratum scoring and reselection hysteresis so nearly equal peers do not cause rapid switching.
6. **Combine supporters.** Use compatible survivors within the relevant distance/frequency limits. Offset weights and frequency weights are different: chrony's checked code uses inverse root distance for offsets and inverse squared frequency standard deviation for frequency. Retain uncertainty rather than promising independent-sample averaging gains.
7. **Propose discipline.** Separate long-term oscillator correction from a finite phase correction. Account for actual backend results, limits and quantization; prevent integrator wind-up.
8. **Publish honest state.** Report the principal, supporters, rejection reasons, fresh agreement and uncertainty. Tracking requires more than socket reachability.

[OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy),
amended 2 December 2026, accepts **default NTS quorum q=3, Advanced configurable**. Ordinary NTS requires `W >= 2` and `A >= max(q, floor(W/2)+1)` over the complete fresh admitted pre-disagreement working operator population. Apply additionally requires `q <= W` and `W >= 2` against the current proposed set. Default q=3 permits unanimous 3/3, not 2/3; q=1/W=1 remains refused. Preserve saved q, unique-component/common-witness, freshness/current trust, separate physical UTC enclosure and broker authority. No automatic downgrade or removal of dissenters. Five qualified ordinary groups are the planning target for the worked q=3, F=1 faulty and O=1 additionally unavailable honest group scenario. Count-only bound `n >= max(max(q,2)+F+O, 2*F+O+1)` gives five, including faulty silence. Provider admission and physical fault model remain open. Freeze finite authorized defaults/reserves, fair progressive acquisition, promotion/retirement independent of agreement, useful acquisition at lost quorum, actual-work bounds and preserved obligations.

Before production admission, implement the versioned population contract in
§7.2.2: configured identities, working groups and agreeing witnesses are distinct
sets. Qualify current evidence, timeout/statistical rejection, deduplication,
maximum observation age and uncertainty growth, separately for routine tracking
and exceptional recovery. Require `W >= 2`, `q <= W` alongside the unchanged configured
minimum and strict majority of `W`; no filtering of dissent can shrink that
evaluation's population. Qualify four working groups with three agreeing, three
working groups beside two unavailable, only two fresh groups, duplicate operators,
a 2–2 split and one fresh source with older usable models.
Two malicious agreeing sources with two honest sources blocked illustrates a
policy/fault-model question, not a disproof of a one-fault guarantee. [S117]

Keep model eligibility for prediction/holdover, fresh independent corroboration
and exceptional-correction authority separate. An older selectable Chrony model
does not establish a fresh vote. NTS-KE, cookie renewal, NAK and reachability alone
never refresh the last accepted-time-observation timestamp. Existing S1.3 fixture
selection does not implement the production profile or exceptional-recovery
authority; OPEN-5/6 and research R-02 own the remaining dependent choices.

#### 7.2.1 Estimate lifecycle and anomaly evidence

Carry each estimate's reference instant, last accepted observation identity/time,
clock/source generations, offset/frequency and their distinct uncertainty terms to
the actual consumer. Re-evaluation, projection, reselection and a restored prior
cannot manufacture a new observation or fresh independent corroboration. With no
new evidence, grow uncertainty under the declared model and expire quality claims
under the adopted age/uncertainty policy even if the service remains responsive.
Model uncertainty is conditional on its delay/fault assumptions, not a guaranteed
UTC error bound. [S17, S122]

Complete the source-statistics and reference-control callers as well as their
numerical kernels: retained-history adaptation and confidence-weighted frequency
updates answer different questions. Preserve disagreement in the updated
uncertainty; an uncertain new fit must not erase a sound prior merely because it
is newer. Follow actual correction notifications through every dependent history
and estimate, with effective time, achieved effect and generation. A refusal
leaves coordinates unchanged; an unknown outcome follows section 10.2.1, and an
unexplained clock discontinuity invalidates affected history. Qualify equivalent
physical conclusions in stable and correctly remapped coordinates. [S17]

Treat an anomalous observation as evidence to assess within the existing runtime
states. Freeze how fresh observations, independent agreement and known clock
events distinguish a transient spike, route change, disagreement and sustained
local error. Replaying or selecting the same observation is not confirmation.
Hysteresis cannot retain an ineligible principal, and persistence of an error
alone grants no exceptional correction authority. Borrow transition discipline
without importing upstream spike/step thresholds or a second controller. [S122]

#### 7.2.2 Production quorum and evidence profile — 29 November 2026

**Decision and scope:** amended OD-23 accepts default quorum `q=3`, an Advanced
setting, and `W >= 2`, `q <= W` working independent NTS groups. The table below is the
engineering contract for applying that decision with the existing majority,
lifecycle and uncertainty rules. The five-group roster and initial
one-incorrect-group fault model remain recommendations for qualification;
numerical freshness/error limits and admitted providers remain open. The HTML
prototype demonstrates interaction states only. Neither it nor the current
`select_fixture` API implements the production policy/authority chain.

| Field | Production contract / current disposition |
| --- | --- |
| Cohort | Versioned configured group identities; recommended target five qualified NTS groups. Catalogue entries, IPs and eligible models are separate populations. |
| Configured quorum | Saved `q`, default 3, explicitly configurable in Advanced. Whole numbers `1..15` under the current maximum-16 active-source bound; a larger bound needs a separate reviewed policy change. Read stored configuration independently of current availability; an outage must not make a previously valid record unreadable or rewrite `q`. |
| Working population | `W` counts enabled, fresh, admissible authenticated ordinary NTS operator groups with current observation/model/generation evidence, frozen before cross-group disagreement filtering for this evaluation. Unresolved grouping never creates extra votes. Disabled, expired, unmeasured or authentication-failed entries and non-NTS/bootstrap helpers do not count. A dissenting but otherwise admissible group does count. |
| Operational and Apply gate | Require `W >= 2` and `q <= W`; default 3 can qualify with three unanimous groups. Unknown/checking/stale availability is not a usable `W`. Validate the proposed enabled source set at policy Apply and recheck current evidence at every consumer; no automatic clamp or fallback. |
| Group construction | One vote per operator group. Freeze the representative or group estimate using declared local criteria before cross-group selection. Record known shared-reference/path dependencies; operator diversity alone proves no complete independence. |
| Selection | Required agreeing witnesses `A >= max(q, floor(W / 2) + 1)`, in addition to `W >= 2`, `q <= W`. Project evidence to one qualified instant with aged uncertainty; retain a unique maximum component and complete common witness. Freeze `W` before disagreement selection; do not remove dissenters and recompute a smaller majority. |
| Witnesses/contributors | Retain distinct counts and identities. Every witness relied upon stays valid; every numerical contributor has current admission. Multiple endpoints cannot regain duplicate group influence through combination. |
| Authentication/scale | Normal votes remain NTS-only, with compatible admitted UTC/era/leap interpretation. Plain helpers, Roughtime bootstrap ancestry, KE success and authentication alone supply no additional independent vote. |
| Freshness anchor | Original accepted observation identity/time supporting a valid current model, plus clock/source/path generations. A newly received but statistically rejected packet does not renew it. |
| Expiry | Finite observation-age deadline and aged-uncertainty ceiling; enforce both at selection and current consumption. Age does not stop while a proposal is queued. |
| Missing agreement | Preserve saved `q` and publish the cause: availability unknown, `W < max(q,2)`, too few agreeing witnesses or ambiguous regions. Historical predictors retain only separately admitted prediction/holdover roles; no automatic smaller quorum and no false synchronized state. |
| Exceptional recovery | Same configured `q`, `W >= 2`, `q <= W` and majority gates for ordinary NTS evidence, plus separately qualified OD-02 recovery/broker requirements. The Roughtime coarse correction in §8.1 uses its own qualified cohort and authority; it supplies no ordinary NTS votes or floor-supersession authority. |
| Fault assumptions | Proposed initial qualification: at most one incorrect group, with missing/expired groups exercised separately and together. Shared path/reference failures need explicit assumptions; no general accuracy or availability guarantee follows. |

**Working is an evidence state.** Directory membership, a reachable socket, a
recent KE or a green service indicator does not establish `W`. A failed poll or
statistically rejected new sample never renews freshness; an already admitted
model can count only until its own original deadline and other admission rules
allow it. Freeze the source-group identities, `W`, witness set, evaluation time
and policy/evidence generations together. Later genuine expiry or new admission
requires a new evaluation; removing a dissenter from the same evaluation cannot
manufacture a majority. This count describes the enabled ordinary NTS profile,
not every public catalogue record or every configured endpoint.

**Configurable minimum and majority are distinct.** For `q=3, W=4`, at least
three agreeing witnesses can qualify; `q=3,W=3,A=3` can also pass count gates. For `q=4, W=5`, four must agree. For `q=3, W=8`, the retained majority rule
requires five; the GUI must not promise that three suffice. The minimum value
`q=1` still requires at least two working groups and their strict majority, so it
does not select the separately labelled single-source profile. A lower explicit
setting reduces the minimum corroboration floor; a higher setting can reduce
availability. Neither setting promises a particular fault tolerance or accuracy.

**Configuration and runtime states.** Keep a bounded parsed draft, the last
acknowledged saved policy and current operational evidence separate. The static
domain rule is a whole number `1..15`; the current Apply limit is
`1..min(15, W)`, with no applicable value when `W < 2` or is unknown. Invalid,
empty, fractional, negative, nonfinite or oversized input never reaches a
protected policy operation. The receiving domain/authority owners enforce the
same rules independently of GUI validation. A value retained after source loss
remains the saved policy; fresh agreement is suspended while it cannot operate.

Changing quorum follows the existing elevated machine-policy path (§4.2): show
its effect, require explicit Apply, compare expected policy and evidence/source
revisions, and recheck current `W` before acknowledgement. Combined source/quorum
changes validate the resulting enabled set atomically. Newly enabled entries
need accepted evidence through a separately permitted acquisition path; adding
a name cannot fabricate working capacity or let an invalid configuration Apply
authorize that acquisition implicitly. Keep a source-maintenance/acquisition
route that can restore enough working groups without first lowering quorum.
On stale evidence, denied authorization, cancellation or failure, preserve the
draft and last acknowledged policy. On unknown outcome, reconcile the operation
identity/current policy before retry; never claim that a submitted draft is saved.
An acknowledgement confirms configuration, not fresh agreement or a clock effect.

The current-`W` Apply gate belongs to quorum and combined source/quorum changes.
An otherwise authorized cadence-only edit, pause/resume or separately permitted
source-maintenance acquisition follows its own revision, activation and resource
guards even when `W=0` or unknown. It cannot fabricate working capacity, change
saved `q`, contact an unselected identity without acquisition authority, or grant
a clock effect. Unknown effective policy still requires §12.2 reconciliation.
Exercise these useful outage controls beside a source/quorum Apply that correctly
refuses insufficient or stale evidence.

Advanced mode exposes the field, default reset and exact current range with
working, agreeing and required counts. Initial/load states do not show a typing
error. Validate edited input on blur or Apply, clear resolved errors on input,
associate visible hints/errors with the control and focus the invalid field after
an Apply attempt. Announce meaningful state transitions without a per-keystroke
or per-poll stream. Explicit lower-than-default settings explain reduced
redundancy; larger settings explain the extra required working/agreeing groups.
Simple mode keeps the saved quorum and any unavailable/custom-policy status
visible while hiding its editor. Mode/navigation/reset actions retain existing
unsaved-change handling; source recovery reevaluates the unchanged saved policy.
The [feature contract](windows-time-features.md#332-advanced-nts-agreement--29-november-2026),
[HTML prototype](nevrotick-design-v0.4/README.md) and
[native handoff](../tasks/slint-gui-handoff.md#advanced-nts-quorum-handoff--29-november-2026)
share these semantics; UI-M0/D1–D3 deferrals remain unchanged.

**Freshness and model validity.** Keep last authenticated response, last useful
observation, model reference instant, evaluation instant and authentication
lifecycle distinct. New KE/cookies, NAK, reachability, projection, reselection,
restored state and polling backoff cannot refresh the original observation age.
Use a qualified monotonic/lifecycle basis; sleep/restart or clock/path changes
must preserve age or invalidate incompatible evidence. A fresh final observation
cannot validate history spanning an incompatible regime without a justified
transformation or requalification. Expired source models do not enter a
combination reported as supported by current quorum; valid internal fit history
and explicitly aged holdover remain separate claims.

The research candidate `fresh_limit = min(3 * P_anchor, profile_age_cap)` uses the
admitted poll policy attached to the last useful observation. Freeze that
observation's deadline; later retry backoff cannot extend it. The multiplier,
absolute cap, history window, uncertainty ceiling and oscillator-growth terms
need qualification against the intended accuracy/availability targets and
provider limits. They are not adopted production constants. Schedule acquisition
consistently with the accepted deadline; a profile must not routinely expire
evidence before its next permitted poll.

**Uncertainty meaning.** Keep statistical precision, selection distance,
arithmetic enclosure, conditional physical UTC-error envelope and unapplied
system-clock correction separately typed/interpreted. Propagate each justified
component to the actual estimate, evaluation time and current clock frame.
Source/upstream error, path asymmetry, common bias, local mapping, age/drift and
arithmetic contributions retain their assumptions; standard deviations and
worst-case bounds are not interchangeable. Shared error receives no automatic
`1/sqrt(N)` reduction. Publish a physical error bound only when its propagation
is justified; otherwise report estimate, statistical precision, evidence age and
fresh agreement with physical accuracy explicitly not established.

Selection geometry alone is insufficient: with true offset zero, three honest
`[-10, 10] ms` intervals and one incorrect `[1, 2] ms` interval have a unique
four-way maximum overlap `[1, 2] ms` that excludes truth. This mathematical
example explains the claim boundary; it is not an executed protocol result.
Likewise, five configured groups can leave enough potential witnesses after an
outage and an incorrect source, but competing maximum regions can still require
refusal. Quorum is an agreement gate, not a guaranteed UTC enclosure or liveness
claim.

**Main quorum mechanism — separate agreement, enclosure and authority,
29 November 2026.** OD-23's current population and count gates remain mandatory.
Preserve their distinct outputs through Engine → Core → NTS/broker:

1. Admit a versioned population with one current observation/model contribution
   per evidenced operator group, original age and the declared shared-failure
   assumptions. Freeze it before cross-group disagreement filtering.
2. Apply the saved `q`, `W >= 2`, `q <= W`, majority and existing unique-component/
   common-witness rules. Retain the witnesses and numerical contributors
   separately. Passing selection establishes only its stated agreement.
3. Before a physical time bound is consumed, establish a conservative enclosure
   under the admitted source-fault, delay, drift, scale and mapping assumptions.
   An estimate or selection interval cannot be relabelled as that enclosure.
4. At the actual dependent consumer, recheck the complete interval, original
   validity/context and applicable conflict restrictions. The broker additionally
   checks current correction authority and spent budgets. No new votes or effect
   authority arise from a successful earlier step.

**Conservative feasible-time reference contract.** For a role-specific frozen
cohort of `N` current group intervals `I_i` at one qualified instant and scale,
let `f` be its explicitly admitted maximum number of intervals that may fail
to contain true UTC, with `0 <= f < N`. Define:

```text
U_f = { t | at least N - f of the original N group intervals contain t }
```

If at most `f` group intervals are wrong and every remaining interval is a
conservative enclosure, true UTC belongs to at least `N-f` intervals and hence
to `U_f`. This is a conditional engineering argument, not an established
production fault model or a formal-qualification result. For the ordinary NTS
enclosure, `N=W` from that evaluation. Roughtime retains its own separately
qualified cohort and fault assumptions; it never adds to ordinary `W`.
If a working group lacks the required enclosure input, do not silently remove
it from `W` and reuse the old agreement; the dependent enclosure remains
unavailable until its complete input/profile contract is satisfied.

**Correlated and acquisition-window faults, 1 December 2026:** this containment
argument requires no stochastic independence. A single shared-reference event
invalidating three retained group intervals consumes three units of `f`; keeping
`f=1` would exceed the premise. Cover all invalid observations evaluated together,
including serial acquisition, retained history and projection. A fault that
moves between sources during acquisition can invalidate several retained inputs
even when only one source is faulty at an instant. Correlation alone therefore
does not require replacing `U_f` with a generalized runtime fault-family engine.
The [accepted scope](nevrotick-owner-decisions.md#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026)
retains the existing model while requiring evidence for its actual assumptions.

The production representation/algorithm must preserve every component of this
feasible set or an independently justified conservative enclosure of it. A
bounded enclosing hull is allowed to lose precision, never to exclude a feasible
time. Do not choose the densest component, the component nearest the host clock,
or an intersection of only preferred supporters. Keep all original admitted
groups in this calculation; a new population or expiry requires a newly bound
evaluation. Do not shrink `f` because a source disappeared, increase it until a
desired answer appears, or derive it from the same agreement being checked.

For the four-interval example above with `f=1`, the reference set is
`[-10,10] ms`, not `[1,2] ms`. With `[-10,10]`, `[-10,-5]` and `[5,10]`
at `f=1`, both separated components remain possible. Their hull cannot be
presented as unique precise agreement. Empty support, unqualified fault
assumptions or uncertainty too broad for the requested consumer yields an
explicit unavailable/insufficient result. A nonempty enclosure neither clears
signed conflict nor bypasses ordinary selection's ambiguity refusal.

Use checked units, compatible scale/era hypotheses, the admitted endpoint
inclusion rules and outward rounding. Preserve exact geometry before any
conversion; rounding or a hull cannot turn an invalid zero-width result into
useful evidence. Every time and regime still admitted by the enclosure must
satisfy the requested correction predicate or, when separately selected, the
interval-wide certificate predicate; choosing a convenient point is insufficient.
For §8.1's selected V1 path, this complete enclosure justifies the broker's coarse
correction. Ordinary strict Windows PKI then runs using restored bounded-error
Windows time; its success does not prove certificate/status validity throughout
the full enclosure. The stronger isolated interval-wide validation profile in
§18.7.2 is a separate alternative, not a universal V1 prerequisite. Preserve
ordinary certificate checks and OPEN-8. Missing enclosure evidence blocks that
dependent security/effect claim; it need not prevent bounded acquisition or a separately qualified
independent path. TA-W02/R-02/R-04 freeze group/fault semantics and the consumer
contract before production use. A known shared failure may affect several
operator groups and must be covered by that model; names, keys or geography
cannot justify `f`.

If a separate estimator reports `x` and the conservative hull is `[L,U]`,
a symmetric physical error bound about `x` is at least
`max(abs(x-L), abs(x-U))`, with conservative conversion/rounding. Half the
hull width applies only about its midpoint; it is not automatically the bound
about the estimator output or the still-uncorrected Windows clock. Keep the
unapplied correction and each uncertainty meaning separate.

**Roster sizing for an explicit loss budget.** This planning calculation checks
the count gates only. Let `n` be the authorized, qualified roster size, `F`
the maximum faulty groups (which may reply or stay silent), and `O` additional
unavailable nonfaulty groups. Assume the remaining honest groups supply fresh,
admissible compatible evidence. Covering all allocations of those losses needs:

```text
n >= max(max(q, 2) + F + O, 2*F + O + 1)
```

If all faulty groups are silent, `n-F-O >= max(q,2)` is required. If all respond, honest witnesses must exceed half of `n-O`, requiring `n >= 2*F+O+1`; intermediate mixtures impose no stronger count requirement. Thus `q=3,F=1,O=1` needs five groups for count feasibility. Both response and silence cases can pass under the compatible-evidence premise.

This calculation chooses no `F`, `O`, provider or shipping preset. Even a
count-feasible roster can fail interval usefulness, unique-selection, shared-path,
freshness, permission or resource requirements. Qualify those separately under
R-04/OPEN-CAT-02; five names are not five qualified groups. The 16-source active
limit remains; an infeasible loss budget cannot silently raise it or lower
saved `q`. Report actual working/agreeing counts and the limiting condition.

**V1 source composition, 1 December 2026:** R-04/DATA review the intended shipping
defaults and complementary reserves, with overlapping primary/fallback reference,
site/upstream/implementation evidence, dates and unknowns kept separate from
administrative voting groups. A curated composition/reserve order is the simple
baseline; exact membership and activation stay under OPEN-CAT-02/OD-03. Fresh
authorized admission precedes reserve votes. Preserve the original evaluation,
applicable conflicts, deadlines and consumed work when membership changes.
Missing reference ancestry limits independence claims without automatically
excluding otherwise eligible ordinary evidence; unknown operator identity still
follows the grouping contract. This reduces known concentration without proving
immunity to a coherent wrong population. The [deferred-clock plan](plans/post-v1-deferred-clock.md)
adds no new ordinary observer, anchor, veto or release gate; existing recovery,
mapping and broker duties remain.

**Consumer ownership and completion.** Configuration/R-04 owns cohort identity,
revision and admitted providers; Engine owns authenticated observation admission
and original provenance; Core owns valid model transformations, grouping,
selection and combination; the broker rechecks current evidence/policy/generation
validity before its separate correction-authority gate; status publishes the
same admitted meanings. Carry witness observation IDs, generations and earliest
validity deadline through this chain. The production profile must preserve its
configured `q`, frozen `W`, ordinary two-group minimum and majority when constructing
a Core batch: fixture population is merely batch size.
R-02/R-04, S0.7 and the existing Core/Engine tasks own implementation and
qualification under CHECK-7/8/14 and admission CHECK-25.

| Controlled case | Independent expected result |
| --- | --- |
| Default `q=3`, five healthy fresh groups agree | Useful selection and truthful published evidence; at least three agreeing witnesses. |
| `q=3`, four working groups, three share one unambiguous region | Can qualify: configured minimum and majority both hold, subject to admission/uncertainty/deadlines. |
| `q=3`, three fresh groups share one region, two unavailable | Count gates can pass with unanimous fresh survivors; separate evidence/effect gates remain. Saved `q=3` remains. |
| `q=3`, only two fresh groups, or a 2–2 split with fifth unavailable | No new default-profile agreement; no automatic quorum or majority reduction. |
| `q=4`, five working with four agreeing; then one working group lost | Both can pass count gates with four unanimous survivors; all other guards remain. Preserve saved `q=4`. |
| `q=3`, eight working groups with only three agreeing | No agreement: strict majority requires five. Removing dissenters cannot change that evaluation's denominator. |
| Explicit `q=1`, two working groups; one later unavailable | Both must agree initially; one survivor cannot satisfy `W >= 2` or become a single-source fallback. |
| Several endpoints represent only two operators | Two votes; no restored influence through duplicate contributors. |
| Faulty responder plus another outage versus faulty silence plus another outage in a five-group, `q=3` profile | Both may satisfy count gates (`W=4` or `W=3`) under compatible evidence; neither proves usable enclosure or provider admission. |
| Three truthful broad intervals plus one narrow wrong interval; independently bounded healthy control | Preserve the full fault-model-feasible enclosure. A smaller maximum overlap cannot narrow TLS/clock authority; a genuinely qualified complete enclosure may pass its consumer's separate predicate. |
| Disjoint or empty feasible-time support; changed/unknown faulty-group budget | Preserve all supported hypotheses or a conservative hull; refuse a dependent predicate that is not valid across them. Do not tune the budget or choose a component to force agreement. |
| One fresh group plus historical predictors | Preserve admitted prediction history; no manufactured fresh quorum. |
| Authenticated packet rejected by estimator; KE/cookie renewal or NAK | Appropriate transport/control state may change; observation freshness does not renew. |
| Projection, reselection, restored prior or retry backoff | Original age/deadline retained; aged uncertainty grows under its declared model. |
| Witness expires before consumption; incompatible clock/path generation | Revalidate/reacquire or refuse the dependent proposal; no stale correction authority. |
| Multiple equally supported maximum regions | Refuse ambiguous selection without lowering the minimum. |
| One incorrect group with outages; more faults/common bias as limitation controls | Evaluate the declared scope honestly; no guaranteed selection or accuracy beyond it. |
| Tight overlap/low scatter with shared bias or unapplied correction | Keep physical-error claim and actual clock state distinct from consensus/precision. |
| Empty/fractional/negative/oversized draft; `q>W`; `W<2` or unknown/checking `W` | Explain input or availability failure; no policy mutation or automatic clamp; preserve draft and last saved policy. |
| Valid draft, then source loss, expiry or policy/source revision changes before Apply | Revalidate and refuse stale application; recover/review current evidence without reporting an unacknowledged save. |
| Source/quorum edit removes or adds an unmeasured group | Validate the resulting deduplicated working set atomically; draft names and aliases add no observed capacity. |
| Default reset while `W<3`; switch to Simple with dirty/custom setting | Reset edits only the draft; no invalid Apply. Follow dirty navigation handling and keep saved custom/unavailable status visible. |

These are planned consumer checks, not executed production or Windows evidence.
Retain current development ordering, execution holds and post-V1 MATH-0; this
decision replaces no controller and opens no native timing campaign.

### 7.3 NTP client behavior

Version 1 sends NTPv4 client-mode requests and accepts server-mode replies for current configured associations. Use ephemeral randomized client ports; do not open an NTP server listener. Associate a response with the saved real transmit timestamp even if the wire token uses anti-spoofing randomization. Validate era interpretation, essential timestamps, LI/scale/segment admission under §10.5, valid time stratum, root properties, local clock continuity and one-response-per-request behavior. LI=3 rejects ordinary time; LI=0 alone never rejects a silent source or proves no leap. A stratum-zero Kiss-o'-Death response is control information, never a time sample. [S16, S19, S125]

**NTPv5/F323 research boundary — 21 November 2026.** The
[pinned assessment](supporting-reviews/ntpv5-benefits-and-adoption.md) records
optional acquisition/metadata experiments; it changes neither this V1 wire
profile nor DEC-1's Chrony-derived Core. A future version adapter belongs at the
wire/association/measurement boundary, preserving independent date/scale admission,
qualified local timestamp mapping, checked uncertainty and the current broker
authority. Peer metadata and finer representation do not establish UTC accuracy.

The proposed F323 path carries a separately typed, optional remote claim alongside
the unchanged NTPv4 header, through authenticated response staging, receipt and
final currentness checks. It needs explicit request budgets and authentication
coverage, a remote-history owner distinct from acknowledged local corrections,
and explicit invalidation when metadata becomes unavailable or the epoch or
association changes. A future NTPv5 path needs its own exact draft grammar,
semantic admission and protocol-bound NTS negotiation; enabling a
wire version never relaxes authentication policy. These are conditional design
constraints, not selected implementations. The
[existing protocol task](../tasks/s0.1-protocol-comparison.md#ntpv5-and-f323-research-handoff--21-november-2026)
routes their CHECK-6/7/8/9/11/21/25/26/27 evidence. Current product work and all
qualification obligations continue through development-plan §7.

The [S2.1 integration card](../tasks/engine-transport-pilot.md#s21-preparation--real-transport-to-an-admitted-time-measurement--5-november-2026)
binds the real acquisition owner to preserved wire metadata, timestamp provenance
and final current-generation/deadline admission. Its first controlled measurement
remains unauthenticated and ineligible; later statistical admission requires a
separately justified reference time, uncertainty/divisor and actual Core consumer.
The existing exchange-to-Core fixture composition does not supply that runtime
bridge. Preserve exact phase and signed raw delay through checked transformations;
diagnostic projection creates no observation, freshness or correction authority.

Before S2.1 socket admission, qualify RFC 9109's recommendation that a randomized
client port **SHOULD NOT** be shared across associations. Choose per-association
or per-request randomization explicitly, accounting for path changes and measurement
stability. If using per-request ports, define bounded socket closure and any
delayed-response grace period; the RFC's example duration is not a product constant.
Test the actual Windows socket lifecycle, association isolation and stale replies.
Port isolation supplies neither authentication nor source independence. [S19]

**Kiss-o'-Death support is required in S2.1/S2.2.** Extend the existing [protocol comparison](../tasks/s0.1-protocol-comparison.md#kod-reuse-and-rfc-8915-alignment-follow-up) and Chrony port ledger before implementation: inspect pinned Chrony and at least one independent implementation, then reuse/adapt their qualified algorithms. Cover `RATE`, `DENY`/`RSTR`, unknown/experimental codes, correlation/replay, NTS KoD/`NTSN`, polling and source lifecycle. Reconcile differences against RFC 5905 section 7.4, verified erratum 3007 and RFC 8633 section 5.4; `RATE` increases the interval (reduces request frequency). KoD receive/transmit timestamps supply no time observation. Freeze bounds and recovery/re-enable behavior from that review rather than inventing a scheduler here. The current opaque stratum-zero fixture result is not implemented KoD policy. [S16, S18, S20]

**Accepted bounded same-process policy — 15 November 2026:**
[NV-DEC-001 §6.5](nevrotick-owner-decisions.md#65-kod-source-lifecycle--15-november-2026)
selects saturating RATE doubling with continued probes at the checked local
maximum. Unhandled controls preserve the healthy pending request, original
deadline and spent receive budget. Keep separate stable logical-source and
canonical remote-endpoint records (IP, UDP port and required IPv6 scope/zone).
Aliases of the same endpoint share its state/allowance; a source retains its
own restriction across DNS, address, port, session and association/KE changes.
Apply the source and exact endpoint guards at the actual post-readiness send.
Do not copy inherited restrictions into other source/endpoint records or take
a transitive closure through aliases. DENY/RSTR stops the affected source and
restricted endpoint until an explicit authorized, current-revision re-enable
names the records changed, preserves other restrictions and never shortens an
admitted earliest-send floor. Ordinary success does not reset RATE. Checked
arithmetic, bounded non-evicting state, replay/deadline/work guards and current
send admission remain mandatory. This approval selects no shipped intervals or
persistence mechanism and proves no implemented/native behavior. Heavy
qualification uses its separate restart instruction and fresh resource admission;
recording this policy does not grant either.

Cap datagram size, extension count, source history, outstanding requests and allocation work. Check lengths/alignment and numeric conversions before slicing or allocation. Distinguish parser rejection from statistical rejection. A malformed unauthenticated packet must not flush healthy source history or alter clock state.

Inventory the unpredictability and actual entropy of every anti-spoofing value. Plain-NTP origin/correlation fields and source ports are protocol-constrained; they do not individually meet ASVS V11.5.1's 128-bit entropy floor merely because they are not bearer credentials. Retaining legacy compatibility requires an explicit scoped exception/risk decision under OPEN-9/S0.7. Do not sum timestamp and port widths to claim per-value conformity. An optional standalone UID extension is a separate interoperability decision, not an assumption about every legacy server. [S03, S19, S20]

The ordinary four-timestamp delay expression is `(T4 - T1) - (T3 - T2)`, but the port must preserve chrony's treatment of precision and frequency error rather than adding an unjustified “negative delay always invalid” shortcut. Delay checks, root distance, jitter and chronology checks have different purposes. Advertised source uncertainty is a source claim, not independent proof against a malicious server. [S16, S17]

Qualify a permanent increase in path delay with intermittent spikes. The delay
model needs an explicit bounded aging/relearning or reacquisition policy so an
obsolete low-delay baseline cannot reject every otherwise eligible future sample
indefinitely. Retain absolute delay, authentication, agreement and uncertainty
limits; a path outside those limits remains diagnosed as unavailable. A route
change does not prove symmetric delay or accurate time. Chrony's `maxdelayquant`
is a specialized, default-disabled alternative for mostly static short-poll LANs,
not an adopted mobile-client default. [S17]

The engine owns one scheduling policy across acquisition, ordinary polls, resume,
network changes, user refresh, DNS/KE retries and admitted KoD responses. Separate
operations retain their own deadlines and budgets, but all triggers pass current
generation, earliest-permitted-operation, per-source and aggregate guards.
Coalesce refresh/events; reconnect and repeated online notifications cannot
replenish unrestricted bursts. Adaptive polling consumes estimator quality and
history without overriding these limits. Reset KE backoff only after successful
KE and a subsequent authenticated NTP exchange using that transaction's keys and
data; an old association's success cannot reset a failing replacement's retry.
This policy requires no shared timer or blocking DNS/TLS work in the core.
[S17, S20, S122]

**Retry-delay and lifecycle continuity.** At S2.1/S2.2 integration, freeze the
failure-to-next-operation table at that existing scheduler, not a generic
retryable-error loop. Distinguish transient transport loss, local admission or
resource refusal, persistent configuration/trust/protocol errors, and admitted
control messages. Immediate refusal must not create an unbounded immediately due
resubmission loop for the same operation; waiting must not spin. Preserve finite
already-eligible progress to another permitted address/peer under the existing
round and aggregate guards. Bound both
concurrent work and cumulative attempts/work over the declared observation
window, including refused submissions and diagnostic work. A local refusal is
not evidence of a dishonest server. For transient failures, recovery must retain
a permitted healthy neighbor and a finite policy-eligible reprobe, not silence
all work to satisfy a budget. Persistent refusal/configuration errors instead
need their reviewed correction or authorized re-enable condition; this rule
does not automatically retry DENY/RSTR or bypass an administrative restriction.

Keep ordinary NTP polling/KoD limits distinct from NTS-KE retry timing. Freeze
checked delay growth, lower/upper bounds, jitter support and the saturation
behavior before implementation. Randomization must not shorten an applicable
minimum or earliest-permitted operation, including RATE; redraws, arithmetic
overflow and timer granularity cannot create zero-delay retries. A correlated
KoD still uses the existing protocol-specific admission and control-only effects;
do not require AEAD on every NTS KoD/NAK or turn correlation into time authority.

Distinguish same-boot service restart, reboot, suspend/resume and ordinary
network churn. Reconcile clock-domain/boot identity before reusing a deadline;
never restore a process-local monotonic instant or trust corrected UTC to decide
that a wait expired. Freeze how mandatory provider/administrative restrictions
and retry obligations survive each lifecycle separately from disposable path
hints. Missing, stale or corrupt continuity state must not grant a fresh burst:
define conservative bounded recovery admission and its policy-permitted recovery
exit, or the explicit correction/re-enable action when automatic work is denied.
Recompute eligible waits after resume without replaying missed ticks. This is a
product continuity obligation, not an RFC requirement to persist every retry or
permission to add a new store; the persistence/trust choice remains with its
existing owners before claiming cross-restart/boot enforcement. Qualify these
cases through [the existing engine task's anti-hot-retry controls](../tasks/engine-transport-pilot.md#anti-hot-retry-integration-controls--11-november-2026).

Define an explicit NTP-era pivot and plausible date range. The 32-bit seconds field wraps in 2036; a grossly wrong OS date cannot safely serve as the only era anchor. A persisted authenticated floor, operator date anchor and release policy can constrain interpretation. If interpretation remains ambiguous, block automatic stepping and explain the required remedy.

#### Address-family admission and alternative progress

Before scheduling a destination, the engine classifies local IPv4/IPv6 usability
for its actual interface/source-address/route context. Distinguish a disabled
family, no current local path, a locally usable candidate and unknown evidence.
A current, conclusive local exclusion skips that candidate without waiting for a
connection timeout or recording a failed peer exchange. A family disabled on one
adapter is not disabled on every adapter. A configured address alone may be
unusable; qualify source-address selection, including duplicate/tentative or
expired state. An absent default Internet route or negative Internet-connectivity
hint cannot exclude an otherwise permitted LAN/VPN destination. [S126]

Dormant/on-demand state is not administrative disablement. Where ordinary
policy-permitted network activity can activate an OS-configured path, absence of
an already active path is not a conclusive exclusion. Preserve a bounded ordinary
attempt or resolution/recovery path; observation-only polling must not prevent
that activation. This grants no authority to enable or reconfigure adapters/VPNs.
[S126]

The platform adapter supplies bounded observations; the engine owns admission and
scheduling. Bind observations to current network/resolution context, obtain an
initial snapshot and reconcile interface/address/route, VPN and resume changes
through the existing generation lifecycle. Reads are not assumed atomic: known
context changes invalidate the result. Failed, incomplete or stale inspection is
unknown, not proof of a disabled family; preserve bounded attempts or rechecks
under current destination policy. Unknown local evidence alone cannot indefinitely
suppress an otherwise permitted candidate. Local exclusions require a bounded
recovery path even if no further notification arrives. Cache and refresh observations
outside packet-timing work, retain actual native-job custody under §17.1, and
handle changes/errors between inspection and send. `GetAdaptersAddresses` and
`GetBestRoute2` are candidates pending selected SDK/binding and native
qualification, not an implemented adapter. [S126]

For each logical source, freeze a finite candidate-set limit, address/family
ordering, time to try an alternative and total attempt/deadline/concurrency
bounds. While other currently admitted candidates remain, a silently failing
first address/family cannot indefinitely monopolize acquisition. Preserve progress
under repeated refreshes and unchanged/reordered DNS answers; report bounded
exhaustion when no attempt is available. All candidates share §7.3's source and
aggregate budgets, earliest-operation guards and retry state. DNS/network events
cannot refill them. RFC 8305 informs address interleaving and staggered TCP
connection attempts; its timing defaults, parallelism and a particular library
are not adopted automatically. [S127]

Apply this policy separately to NTS-KE acquisition and the negotiated protected
NTP path. A TCP connection is not completed KE, and completed KE is not usable
protected UDP. A failed UDP path must permit bounded alternative progress under
§7.4's authenticated identity, delegation, key/cookie and association rules;
changing an IP never authorizes arbitrary cookie migration or extra independent
votes. Preserve the existing full-transaction KE-backoff reset rule, no-downgrade
policy and final current-generation/consume-once guards. S2.1/S2.2's
[engine task](../tasks/engine-transport-pilot.md#address-family-admission-and-bounded-acquisition-progress--5-november-2026)
owns the implementation sequence and paired controls. This refinement leaves the
first controlled measurement, ordinary product queue, deferred post-V1 proofs and native qualification distinct.
[S20, S127]

#### Observed path history and user network policy

**Later 5 November scope decision:** [OD-11](nevrotick-owner-decisions.md#15-od-11--socks5-scope-and-deferral)
moves all proxy-specific implementation and product controls to
[SOCKS-0](../ROADMAP.md#socks-0--optional-socks5-time-acquisition), beyond first
Windows delivery. Direct family/interface admission, upstream-failure handling
and path reuse remain in current P2/P5. Shared contracts below still govern those
features; proxy clauses are future requirements, not current release blockers or
implemented capabilities. Reject unsupported proxy configuration/imports without
silently resetting the route to Direct.

**5 November 2026 refinement:** David requested upstream IPv4/IPv6 failure
handling, reuse of successful paths, and user selection of interface, IP-family
policy and proxy. Local admission above establishes only a candidate: an enabled
adapter, suitable address and route can coexist with an ISP/upstream black hole.
Use actual bounded acquisition outcomes to learn reachability to the configured
destination. A UDP `connect`/send, generic Internet probe, successful proxy login
or completed KE does not establish a usable protected NTP path. Do not diagnose
an ISP-wide outage from one failed server, or suppress usable LAN/VPN/proxy paths
because another destination fails. [S20, S126, S127]

The engine refines the existing scheduler's finite, initially memory-only
contextual path state (DATA-08/09/10/17), rather than adding a second cache owner
or database. Reuse its current context, attempt identities and transitions;
§12.1.3 maps live state and optional history to the existing storage inventory.
Keep it separate from DNS answers, keys/cookies, accepted time and correction
authority. Key it by logical
source/delegation and concrete destination, transport stage, interface identity
and source-address context, network/route epoch, active policy revision, and
direct/proxy/resolver context. Track monotonic observation age, outcome and bounded
cooldown/recheck deadlines. A concrete proxy address identifies the immediate
peer; a forwarded target name retains its logical identity and explicit unknown
proxy-resolved address until observed. Do not invent a local DNS result to fill
the key. Reuse a still-admitted successful path before repeating
a known failing attempt; ordinary polling need not race both families again.
Stage-local success stays stage-local. Mark an NTS acquisition usable only after
a current correlated authenticated NTP reply; plain-profile replies retain their
unauthenticated status and all measurement checks. Cache hits grant no fresh time,
extra vote, authentication exception or budget reset. RFC 8305 permits historical
ordering but forbids transferring that history between interfaces and recommends
flushing it on network attachment changes. [S127]

Reconcile network/VPN, route/source address, resume, proxy, resolver, policy and
association changes before reuse; unchanged interface names do not identify the
same attached network. An unchanged/reordered DNS refresh must not refill retry
budgets. Current destination membership and DNS validity still apply: do not pin
an expired address indefinitely. Freeze finite cache size, age limits, failure
penalties, reprobe cadence and switch hysteresis in the existing engine task.
Repeated transport failures temporarily demote their path; certificate/AEAD or
policy failures retain their actual cause and are not evidence that an entire
family is unavailable. One permitted recovery attempt must remain schedulable
under the common budgets, even without another network notification. Prefer
ordinary scheduled acquisition for rechecks; add no fleet-wide ping/beacon service.
Switches partition/requalify path-specific delay history and uncertainty through
the existing estimator owner; they do not reset security budgets or invent source
independence. RTT may order acquisition, never authorize the fastest server's time.

One active acquisition profile initially applies to time-source and recovery-helper
traffic, under the existing machine-policy revision and Apply authorization.
Keep network family separate from the source's NTP/NTS trust profile:

| Choice | Required semantics |
| --- | --- |
| Automatic | Use permitted OS candidates and current successful-path history; retain bounded alternatives. This is the proposed initial default. |
| IPv4 only / IPv6 only | Hard filter on the relevant NevroTick-owned IP leg; never cross families to hide failure. Canonicalize IPv4-mapped literals before classification. |
| Prefer IPv6 / Prefer IPv4 | Soft ordering among permitted candidates. Reuse a working fallback while the preferred path is penalized; probe recovery within budget and return only under the qualified hysteresis rule. |
| Interface: Automatic | Follow current permitted OS routing, reconciling changes at the engine owner. |
| Interface: selected adapter | Pin the actual owned sockets to that interface; show unavailable on removal or inability to honor the pin. Do not substitute another adapter silently. Resolve a stored stable identity to current indices; names and recycled indices are not durable identity. |

Persist that profile through §12.1's existing strict versioned machine-policy
JSON and broker/helper revision transaction, not UI preferences or Q history.
Keep **saved policy revision** separate from **effective acquisition revision**.
At cutover, stop admitting old-profile work, retire its publication eligibility,
and reconcile owned sockets, DNS/verifier jobs and proxy associations through
§§6/17.1's actual-completion rules. Recheck the current revision at each send or
delegated-I/O boundary, including after awaits. Do not report the new profile as
effective until its owned-I/O boundary is established; blocked or indeterminate
activation is visible and cannot silently resume the old route. Already submitted
traffic cannot be recalled from the OS or a remote proxy. Cancellation requests,
closing a waiter and a durable policy write do not prove wire-level quiescence.
Qualify the exact adapter's retirement/activation semantics under CHECK-2/6/14/27;
this selects no machine-wide firewall or ability to stop another process. [S109]

Apply the family/interface rule to the socket's **immediate peer**: the time
destination for direct traffic, or the proxy/control/UDP-relay endpoint for
proxied traffic. UI labels must change accordingly. Remote target families are
separate: IPv4 to a proxy can carry a request for an IPv6 time destination and
vice versa. Local family checks must not filter a proxy-side destination using
the client's capabilities. NAT64/OS translation likewise means an IPv6 socket
is not proof of native IPv6 at the remote server. Pinning NevroTick's socket
cannot select a different process's egress; a loopback proxy's onward interface
is controlled by that proxy. Reject a profile that promises a physical-adapter
pin it cannot enforce. `IP_UNICAST_IF` and `IPV6_UNICAST_IF` are platform-adapter
candidates pending qualification; their input byte orders differ. [S127, S128, S129]

**Deferred SOCKS5 integration:** the limited first future subset is defined below.
SOCKS5 uses UDP ASSOCIATE for NTP/NTS packets and, when NTS is selected, TCP CONNECT
for NTS-KE. Direct is the only route in first Windows delivery.
Qualify the actual server's UDP relay; a SOCKS5 label/TCP success is insufficient.
Keep the UDP association's controlling TCP connection alive independently of
the short KE tunnel. Its loss invalidates relay work; recreate it within the
existing budgets. Admit the returned relay endpoint and each bounded encapsulated
datagram before the unchanged inner NTP/NTS parser, correlation and authentication
guards. Qualify the relay's expected client-source context, including NAT and
control/relay address-family compatibility. The initial profile accepts standalone
SOCKS datagrams only (`FRAG=0`);
reject unsupported fragmentation and account for wrapper bytes/MTU. [S129]

Proxy selection is strict: failure cannot send time traffic directly, silently
resolve target names locally, use a different proxy or enable plain NTP. The
initial future subset explicitly uses local DNS; proxy-side DNS remains a later
extension. Configure their different privacy/routing consequences explicitly.
A SOCKS domain
request carries no independent desired-family selector: with proxy DNS, show
the target family as proxy-selected/unknown. A hard target-family/address policy
and §7.4/THR-21 destination-scope admission require admitted numeric destinations
or a separately qualified resolving/enforcing path **before target I/O**. A
forwarded hostname or an address learned after sending cannot establish that
precondition. Reject unenforceable combinations instead of promising a guarantee;
this does not admit a new trusted-proxy enforcement mechanism. Preserve the
original NTS TLS identity through proxying and authenticated UDP delegation,
including §7.4's actual-KE-peer requirement when no server is negotiated.
Proxy-host bootstrap resolution is separately declared (or use an IP literal).
Do not claim all acquisition I/O stays inside the profile until DNS and the
selected verifier's AIA/OCSP/CRL retrieval also satisfy it; OPEN-8 verification
requirements cannot be disabled to make proxy mode work. An interface selector
is not a machine-wide traffic filter. [S20, S129, S131]

Proxy credentials belong only to a later authenticated SOCKS5 extension, not the
initial no-authentication subset. If supported, they require bounded admission,
redaction and a separately scoped purpose under the existing engine secret-storage owner
(§12.1.3). The current NTS/DNS allowlists do not already admit proxy passwords.
Machine policy carries only a bounded opaque credential reference/revision;
no plaintext password belongs in policy, Q/H, UI preferences, logs or exports,
and the broker does not become a secret custodian. Do not forward ambient Windows
credentials. Bind credential use to the admitted proxy identity/endpoint and
authentication/channel profile as well as its purpose and revision. A changed
proxy or a different process claiming a loopback port cannot inherit permission
to receive an existing credential; later NTS server authentication does not
authenticate that earlier proxy-credential recipient. Freeze the actual authorized
credential-input, replacement, restart and unavailable-secret behavior through
the existing storage task before enabling authentication. Missing credentials
cannot select no-authentication, another proxy or Direct; a persistence fallback
does not manufacture a credential for unattended restart. RFC 1929 username/password
does not encrypt the proxy hop. Qualify the authentication/channel/storage profile;
a limited no-authentication profile must not claim complete SOCKS5-method support.
Existing protected-storage holds remain.
SOCKS4, ordinary HTTP CONNECT as a complete time path, PAC/WPAD, automatic system
proxy import, split KE-only proxying and CONNECT-UDP remain outside the selected
proxy direction. Ordinary CONNECT supplies a stream; HTTP UDP proxying is a distinct
protocol, and interactive-user proxy settings are not service configuration.
[S129, S130, S131]

A proxy introduces a shared path and additional delay/asymmetry; NTS authenticates
the server response, not relay timing. Preserve route-generation/timestamp
provenance, bounded uncertainty, source/operator independence and existing quorum
policy. Do not claim independent paths when sources share a relay, or repair
poor quality by lowering the agreement/accuracy gates. The engine and Windows
tasks qualify actual encapsulated TX/RX timestamp locations and estimator effects;
no code, dependency or native support is adopted by this planning amendment.
[S20]

##### Limited SOCKS5 profile — deferred

This is the concrete first candidate for SOCKS-0, not an implemented profile or
an admission of every RFC 1928 authentication method. Its narrow compatibility
envelope is intentional; expand it only through a separately reviewed extension.

| Profile field | First future subset |
| --- | --- |
| Route and proxy endpoint | Manual SOCKS5; explicit numeric `127.0.0.1` or `::1`, port 1–65535. No hostname bootstrap, remote endpoint, discovery or implicit default port. The supplied `127.0.0.1:10808` is an example only. |
| Authentication | Offer exactly method `0x00` (no authentication); accept only that selected method. Reject a request for credentials, any unoffered method or no acceptable method. No username/password field, credential reference or ambient Windows authentication. |
| DNS and target identity | Explicit local resolution through the existing admitted resolver; send numeric admitted KE/NTP/helper destinations to SOCKS. Do not discard remote A/AAAA candidates merely because that family is unavailable for local sockets. Preserve the original TLS name and the numeric KE target for RFC 8915's omitted-server default. Proxy DNS/domain target forwarding is unsupported. |
| Interface and family | Automatic interface for the proxy profile, with NevroTick's sockets bound to loopback. Physical-adapter pinning is unsupported here. Family policy applies to the immediate proxy/relay leg: a hard family inconsistent with the literal is invalid; preferences cannot create another endpoint. The proxy owns its onward interface/family and may reach an admitted target of the other family. |
| UDP relay | One active relay association for the single acquisition profile; separately accounted retiring work may remain during cutover. Bind a loopback UDP socket first and advertise its actual client address/port in UDP ASSOCIATE. Accept only a numeric relay address equal to the configured loopback IP, with nonzero port and matching immediate family. Domain/wildcard/other relay addresses are unsupported; do not guess how to replace `0.0.0.0` or `::`. |

The engine's existing transport owner retains the control TCP connection and
actually observes close/error; merely storing an unread stream is insufficient.
Each NTS-KE CONNECT uses its own bounded stream and original TLS identity. Closing
KE does not close the UDP association. A lost control connection retires the
relay epoch and pending exchanges; packet timeouts and relay stalls enter existing
bounded recovery. Re-establish within the common budgets, never per poll or by
opening an unbounded parallel association. Preserve source-specific NTS keys,
cookies, request correlation and retry state under their existing owners.

Validate the selected method/command, reserved fields, address type and complete
reply before using a returned endpoint. Validate actual relay sender, `FRAG=0`,
numeric inner source/address/port, bounded lengths and current association before
passing the payload to unchanged NTP/NTS admission. Check destination-buffer
capacity before copying; truncation, oversized wrappers and stale data are errors,
not panics or valid time. Account for wrapper/MTU overhead. Use the actual client
socket TX/RX timestamp provenance and admit the resulting delay/uncertainty;
relay send timestamps are neither supplied by SOCKS5 nor authenticated by NTS.
[S20, S129]

Local DNS is an explicit exception to tunnelling, visible before Apply. This
subset promises proxy carriage of time and recovery-helper traffic, not remote
DNS privacy or machine-wide tunnelling. Before activation, the verifier owner
must qualify required AIA/OCSP/CRL I/O through the selected route, or establish
that the selected valid verification path needs no such online I/O. A required
unroutable retrieval blocks the profile; never silently bypass it or disable
OPEN-8 checks. No TLS provider or verifier-transport implementation is selected
by this requirement. The shared no-escape and policy-cutover rules still apply.

Treat the local proxy as untrusted and independently managed. The engine must
work under its actual service token when the proxy is available, and report a
bounded unavailable state when it starts late, stops, restarts or disappears at
logout. A process replacing a loopback listener does not acquire NTS identity;
plain NTP remains explicitly unauthenticated. No browser configuration, interactive
credential or assurance about the proxy's onward route is inherited. [S131]

Reuse DATA-06 policy and DATA-08/09/10/17 live ownership; optional Q history is
neither required for acquisition nor a credential store. The first subset creates
no proxy secret purpose. A later authenticated extension must first satisfy the
conditional secret contract above. An authorized observation-only connection
check uses configured sources and the same bounded admission path, reports SOCKS
negotiation, UDP association, KE and valid packet stages separately, and grants
no clock, trust or voting authority. A port-open/TCP-only check cannot say
"time connection works". Exact checks and release scope belong to the
[existing engine task](../tasks/engine-transport-pilot.md#socks5-feasibility-and-deferral--5-november-2026)
and SOCKS-C01.

### 7.4 NTS implementation contract

NTS requires a TLS 1.3-or-later KE channel with `ntske/1`, verified server identity, bounded record parsing and exporter-derived direction-specific keys. Implement the interoperable AES-SIV-CMAC-256 profile using a maintained compatible library. Each protected request uses a fresh UID containing at least 32 CSPRNG-generated octets, cookie handling and authenticated response validation. NTS authenticates time data; it does not make an inaccurate server correct or remove network delay attacks. [S20]

**Replay and delayed-response admission:** an ordinary protected response must
match the exact UID of a current outstanding request and authenticate with that
request's associated S2C key. Bind admission to the saved endpoint/socket and
configuration, association and clock generations. At publication, require trusted
local monotonic readings satisfying `send <= arrival <= processing_now < deadline`;
arrival before expiry alone cannot admit a response processed after expiry.
Serialize final revalidation, permitted packet/cookie publication and consume-once
completion at the association owner. Rejected malformed, unauthenticated or
uncorrelated traffic cannot consume a healthy current request. Genuine timeout,
cancellation and lifecycle invalidation retire requests independently. Time-sample
eligibility still requires the separate numerical, delay and uncertainty checks;
this rule changes no statistical-rejection policy or control-only KoD/NAK admission.
[S20]

Restoring qualified keys/cookies never restores an outstanding exchange or makes
an accepted response pending again. New queries after restart use fresh CSPRNG
UIDs; discard exchanges crossing suspend or a clock/association discontinuity.
An internal sequence number or generation absent from the wire cannot repair
reused wire correlation. The unauthenticated S1.1 fixture's caller-supplied token
is not the production NTS UID issuer. Duplicate or obsolete packets grant no new
time/cookie publication or freshness. These rules require bounded pending state,
not an unbounded database of every historical UID.

A first response delayed while its UID and authentication remain valid is a
different case from replay after completion. Enforce the qualified monotonic
deadline, absolute delay/uncertainty limits, fresh agreement and broker correction
budgets; none proves symmetric paths or a permanent absolute UTC-error bound.
A common path attacker can affect several independently operated servers. When
the current eligible evidence no longer meets the qualified freshness and
configured minimum agreement requirements, stop admitting new corrections from
that evidence and retain only policy-valid holdover with aging uncertainty; never
lower agreement or enable plain NTP to hide the outage. OPEN-5/6 retain the production bounds;
the S1.1 fixture's one-second ceiling is not an adopted timeout. Qualify the
[recorded-replay and first-delivery-delay cases](../tasks/s0.1-protocol-comparison.md#replay-and-delayed-response-qualification)
under CHECK-6/7/8/9/21; ordinary protected admission does not replace the separate
correlated KoD/NAK exception below. [S20]

Track accepted-observation freshness, cookie issuance/receipt age, C2S/S2C key age,
the last full certificate-authentication time and the trust-policy revision
separately. Fresh UDP authentication, cookies and resumed TLS do not reset the
original full-authentication age. [OD-04 §6.8, accepted 1 December 2026](nevrotick-owner-decisions.md#68-ordinary-nts-authentication-and-trust-lifetime--1-december-2026)
selects the initial ordinary S2.2 lifetime and local trust policy below.
OPEN-8/R-05 retain issuer/provider integration and native qualification; S2.3
persistence, resumption and cumulative lineage remain separate future work.
Wall time being repaired cannot manufacture trustworthy association age.
[S20, S116]

**Accepted ordinary lifetime and trust contract — 1 December 2026:**

| Authority or schedule | Selected bound and enforcement |
| --- | --- |
| Original full authentication, association and C2S/S2C keys | Hard **172,800-second (48-hour)** lifetime from the earlier monotonic reading bracketing the original accepted full certificate-authenticated handshake. Use checked elapsed-time/deadline arithmetic; failure or unknown continuity retires authority. Never reset age through UDP, cookie renewal, reassessment, resumed TLS or failed replacement. |
| Proactive replacement | Draw an independent earlier jitter once per association in **23–24 hours**, with renewal due by **86,400 seconds (24 hours)** from the same origin. Retry/backoff does not move the original due time or 48-hour deadline. Admission/provider limits still govern attempts; successful completion by 24 hours is not guaranteed. Full strict TLS only, resumption and early data disabled initially. |
| Local trust grant | At most **60 seconds from the assessment's start**, further clamped by applicable evidence-validity boundaries and the original association deadline. Publish only a qualified result still inside its grant, original native-job deadline and current generation. A delayed result cannot receive a new 60 seconds on completion. |
| Trust maintenance | Target reassessment **every 30 seconds** with bounded, coalesced work, plus invalidation on relevant detected change. If renewal of the local grant does not finish in time, pause affected use. No mandatory remote CRL/OCSP fetch per tick; cache use needs the selected evidence freshness profile and does not reset evidence age. |
| Initial lifecycle | S2.2 initially memory only; V1 S2.3 selective protected restoration selected. Retire pending exchanges and old grants. Re-admit under original-age/current-trust guards or require fresh strict KE. |

The existing Engine owns scoped association/trust authority and its generation;
the narrow Windows adapter owns native trust observations, handles and cleanup.
Freeze the effective service principal, selected inputs, original authentication
evidence, current trust/source/algorithm policy bindings, applicable validity
boundaries and actual-job limits under OPEN-8/R-05. No new privileged service or
Broker watcher is selected. Incomplete or obsolete observations cannot issue a
grant. The earlier handshake bracket is an age origin, not proof that current
Windows trust inputs are known.

Distinguish **temporary suspension** from **retirement**. Grant expiry, transient
assessment failure or an unclassified relevant local store change suspends sends
and current admission and retires affected outstanding exchanges. A fresh
qualified assessment of current policy may restore the same retained association
while its original 48-hour bound and all other limits still hold; issue fresh
requests. A benign store change alone does not require new TLS. Applicable
revocation/compromise, source or algorithm prohibition, hard-age expiry and the
initial lifecycle discontinuities instead retire affected authority. New KE
does not override a prohibition that remains active.

Prepare replacement KE privately and publish only the complete qualified
association atomically. A temporary replacement failure may preserve the old
association only while its original age, current trust/source/algorithm,
endpoint, exchange, cookie and work limits all remain valid. Never partially
overwrite it, extend its deadline, or expose two unrestricted send authorities.
At handover retire superseded authority and affected pending exchanges. Grant
reassessment never revives obsolete native jobs, old grants, retired requests,
used cookies or consumed authority; a benign pause need not discard otherwise
eligible unused cookies retained under the same original bounds.

Enforce applicable currentness at actual send admission/submission,
response/cookie commit, delayed handoff and later eligibility, derived-evidence
and effect consumers. Keep useful estimator history through routine renewal or
normal expiry under its existing observation freshness, uncertainty and holdover
rules. Retained history does not authorize new requests through an expired
association or renew old observation timestamps. Routine expiry does not undo
previously applied clock corrections.
Confirmed compromise separately fences affected evidence/current derived
authority. Saved quorum, strict NTS and no automatic plain-NTP fallback remain.

The 30-second work is local security maintenance, independent of the GUI's
synchronization/recovery cadence. The 60-second grant bounds local authority,
not remote CA/CTL publication/delivery or a complete Windows-global trust epoch.
Relevant detected changes must invalidate affected grants, but the complete
input coverage and detection/reaction behavior require native qualification.
An admission/submission guard cannot retract an OS-queued datagram or guarantee
zero physical emission after expiry. The durations are accepted initial policy,
not measured optimal values; inability to meet them returns through OD-04,
without silent extension.

Keep original authentication-time certificate identity/validity evidence
separate from current applicable distrust, revocation and algorithm policy.
Current-time full validation of an old leaf must not accidentally turn its
`notAfter` into the association deadline; old-time validation alone must not
hide subsequent revocation. No generic ignore-time flag or weakened revocation
exception is approved. [OD-04 §6.9](nevrotick-owner-decisions.md#69-strict-windows-native-certificate-trust-for-v1--1-december-2026)
selects the strict Windows-native profile in §18.7.2. Qualify its original-proof
and current-status separation under OPEN-8/R-05 before runtime use.

RFC 8915 section 8.2's cookie-key compromise can permit an intercepting attacker
to continue impersonation after genuine-server key rotation; cookie renewal alone
does not resolve it. Section 8.5 does not normally require fresh KE solely because
the original certificate reaches `notAfter`. Qualify a deliberate lifetime policy
rather than that blanket expiry rule. Chrony 4.9's four-week `ntsrefresh` default
is a port-ledger reference, not a NevroTick constant. [S20, S116, S117]

The KE parser has explicit cardinality/length/end-of-message rules, rejects unknown critical records, and accepts only an offered supported protocol/AEAD. Support authenticated NTP endpoint/port delegation within the configured destination policy. Do not concatenate unchecked hostnames, file paths or shell commands. Bounded DNS re-resolution revalidates destinations; broadcast/multicast and unintended local/private destinations are rejected unless a managed local-source policy explicitly permits them.

Proposed KE qualification limits are an overall 128 KiB response budget, acceptance of at least 65,536 bytes, a 20-second connection/handshake budget and at most two simultaneous KE operations. These values require interoperability testing and cannot override mandatory protocol acceptance. UDP receive buffers remain bounded; outbound requests target a path-MTU-friendly size and reduce cookie requests instead of depending on fragmentation.

For ordinary NTS replies, stage all cookie and association changes until the complete protected response validates; the control-only KoD/NAK exception below has its own admission and permitted effects. Never disclose keys/cookies in status, logs, debug formatting or crash uploads. Correlate NTS NAK with an outstanding request, back off re-establishment, and never interpret it as authorization for plain NTP tracking.

Construct a replacement KE association privately from the complete validated
negotiation, exporter keys, cookies, admitted endpoint and current policy/generation;
publish it atomically only when the complete contract succeeds. Failed replacement
preserves a still-valid existing association, unless a separate current trust or
lifetime rule invalidates it. Incremental parser writes into active state do not
establish this contract. Test every split point of bounded representative KE
messages, coalesced records and truncation; separately test permitted NTP packet
nonce/padding/cookie alternatives under the negotiated AEAD.

At the actual normal-time-query sender, require a current usable NTS association
and successful protected-packet construction. Cookie exhaustion, incomplete KE,
cancellation, expired/invalid state and restart enter bounded recovery or
unavailability; none may emit a plain request as a shortcut. Recheck invalidated
policy/generation facts between construction and send. Explicit plain-NTP profiles
and authorized bootstrap hints use their separate authority paths. Preserve the
real local T1 separately from the correlation token and minimize unnecessary
client header disclosure within the protocol contract. Qualify emitted datagrams,
not merely configuration or constructor tests. [S20, S122]

RFC 8915 section 5.7 permits trailing unauthenticated extension fields and requires discarding those fields. Accept an otherwise valid protected response with well-framed trailing fields while giving them no semantic effect; malformed framing remains a separate rejection. The inspected Chrony 4.9 authenticator-last behavior is a recorded upstream difference, not an alternative RFC-alignment claim. Test the protected prefix and forbidden influence of trailing fields independently. [S17, S20]

Freeze the relevant contracts before S2.2 integration and close the [RFC 8915 alignment checklist](../tasks/s0.1-protocol-comparison.md#kod-reuse-and-rfc-8915-alignment-follow-up) across S2.2–S2.4 before P2 exit: KE record/error handling, retry reset, exporter/nonce/associated-data mapping, cookie lifecycle and the special KoD/NAK path. Ordinary time responses require packet authentication; the correlated KoD exception in section 5.7 is control-only and supplies neither authenticated time nor permission to downgrade. Keep the existing TLS/provider/trust gates; documentation alignment is not protocol qualification. [S20]

The outstanding-UID requirement applies to all applicable NTS KoD controls,
including RATE/DENY/RSTR, under RFC 8915 §5.7's previously-authenticated-server
condition. It is not confined to NTSN. NTSN separately retains its forbidden
cookie/authenticator fields and delayed, bounded recovery procedure. Discard
unhandled codes without consuming a healthy pending request or refunding its
spent receive budget; a control supplies no time/cookie/freshness authority.

The [ordinary S2.2 composition card](../tasks/engine-transport-pilot.md#ordinary-full-nts-composition--s22-preparation-5-november-2026)
joins the existing kernels to fresh KE, atomic association publication, protected
UDP and the real numerical consumer. Implement and qualify the accepted ordinary
lifetime/local trust contract above before ordinary runtime use, even without
caching; the controlled 60-second invocation guard is a separate existing scope.
Initial KE cookies and zero replacement cookies in a protected UDP reply are
different questions. David's [11 November cookie decisions](nevrotick-owner-decisions.md#61-s22-cookie-reissuance)
select fresh cookies on the wire: only an explicit never-invoked return may make
an unchanged reservation issuable again, after retiring its UID and checking the
same live association and original expiry. Drop, error, short completion,
cancellation or ambiguity after invocation grants no reuse. Cookie exhaustion
uses bounded KE recovery or unavailability, never plain fallback.

Under the separately [accepted zero-cookie rule](nevrotick-owner-decisions.md#62-s22-zero-replacement-cookies),
reject a protected reply containing zero encrypted replacement-cookie fields
without publishing time or cookies. Preserve a healthy pending request's original
deadline and remaining receive-work budget; a conforming neighbor may complete
once. Charge admitted processing work before its parsing/crypto stage. Rejection
does not refund that charge, restore the initial budget, renew the deadline or
restore request credit. Budget exhaustion retires the request through its existing
terminal path. Cookie exhaustion requires bounded KE recovery with backoff or
another suitable configured trusted source, under aggregate recovery limits;
there is no tight retry loop or silent plain-NTP fallback. Failed attempts cannot
renew last-success time or freshness in published/UI state. Preserve any older
valid result's original age separately from the failed current attempt.
Initial KE cookie count, a zero-length cookie body and zero replacement
fields are distinct. The RFC requires the server's encrypted cookies but does not
prescribe this local client disposition. Implementation and qualification remain
open under S2.2; neither choice supplies numerical eligibility or lifts a provider
or native hold. The [protocol appendix](../tasks/s0.1-protocol-comparison.md#ordinary-s22-composition-clarifications--5-november-2026)
retains the precise RFC/source distinction, TLS completion boundaries and RFC
SHOULD strength for size guidance. Packet/cookie completion never establishes
numerical eligibility.

Endpoint admission distinguishes the authenticated TLS server identity from any negotiated NTP hostname/address and port. A valid NTS-KE message is not permission for unrestricted outbound access. Validate the actual resolved destination against an administrator-approved network scope on initial connection, reconnect and DNS changes. Explicitly configured private/LAN servers remain supported; unsolicited loopback/private/out-of-scope redirection and unapproved ports are rejected. P0/P2 must choose an interoperable policy for legitimate provider delegation. Record the endpoint identity and policy reason without exposing secrets. See THR-21, OPEN-8 and CHECK-6/8/9/21. [S20]

If the NTS-KE response omits Server Negotiation, the NTP destination is the
actual KE server IP, not a fresh lookup of its name. SOCKS CONNECT `BND.ADDR`
identifies the proxy's bind address, not that server. Keep TLS identity, KE target,
delegated NTP target and immediate proxy/relay separate in DATA-08, with known
address provenance or explicit unknown state. A numeric admitted KE target can
satisfy the default while retaining the TLS name. Proxy-side resolution with an
unknown KE peer requires a valid explicit server delegation or a separately
qualified way to establish the required peer; either remains subject to pre-send
destination admission. Otherwise the route is unsupported: use bounded recovery
within the profile, never substitute the proxy address or silently use local DNS
or Direct. This adds no resolver/metadata mechanism or persistence dependency.
[S20, S129]

### 7.5 Operating profiles

**NTS profile:** only authenticated eligible NTS sources contribute to normal selection. Optional bootstrap helpers have zero selection weight. TLS/authentication failure is never converted to plain time acceptance.

**NTP profile:** explicitly configured plain NTP sources use the same quality/selection machinery, but all status and diagnostics identify the result as unauthenticated. This profile does not meet the NTS trust claim or the encrypted-communications interpretation of ASVS.

**Observe-only profile:** query and estimate time without clock actuation. Use it on managed machines, during initial comparison and for diagnosis. “Observe only” must be enforced at the broker, not by disabling a UI control.

Do not add mixed authenticated/unauthenticated voting in version 1. It complicates trust ordering and permits an unauthenticated majority to undermine the intended NTS policy. OD-03 records the NTP Pool provider preference; the public Pool cannot populate an NTS preset and redistributed Pool defaults require an assigned vendor zone. The supplied NTS directory is candidate discovery, not a qualified preset. Resolve the default-profile interaction explicitly; see NV-DEC-001 section 5 and research R-04.

---

## 8. Recovery when the system date breaks TLS

### 8.1 Recovery order

**Selected V1 coarse recovery — 29 November 2026.**
[OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
and [NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
select qualified Roughtime evidence → one authorized coarse correction by the
existing broker → ordinary strict NTS using restored Windows time → normal
refinement/tracking. Eligible cached or strict NTS retains priority. The first
effect must be justified by Roughtime independently of any later NTS success.
RGT-C01 must qualify this extension before V1; this is required behavior, not an
implemented or native-qualified result. The separately requested one or two
plain-NTP backup servers remain **bootstrap-only time hints** under explicit
administrator-enabled policy, disabled in the strict default profile. Neither
bootstrap route is a normal NTS source-set member. Roughtime failure does not
enable plain helpers, clear signed conflict or activate the post-V1 reserve.

1. Load protected state and assess whether there is a usable authenticated time model or floor. Derive the saved floor conservatively from an accepted estimate minus a precisely defined uncertainty quantity, not from an arbitrary OS timestamp or an estimate's center. Record the model/version, source evidence, provenance and delay/fault assumptions. Regression standard error, a confidence interval and root distance are not interchangeable hard bounds. The floor is a lower-bound hint under the declared assumptions across an unknown powered-off interval, not proof of current UTC or infallible accepted evidence.
2. Try cached NTS cookies and keys with fresh request UIDs only when section 7.4's lifetime/current-trust policy permits. Packet authentication can work without a new certificate-time check. A server may reject old cookies; that causes bounded re-establishment, not plain tracking.
3. Try normal NTS-KE with ordinary validation. Independently usable strict or cached NTS acquisition takes precedence. A failed handshake, restart or service start alone supplies no recovery or correction authority.
4. When independently usable NTS recovery is unavailable and bounded assessment is indicated and permitted, use admitted Roughtime assessment to establish whether the clock is materially wrong. Require the selected wire/profile, trusted root-key binding, request freshness, independent support and qualified complete time enclosure under NV-TA-001. Missing or unusable evidence produces an explicit unavailable result; signed contradictions retain their conflict state. A material clock error and an admissible correction must be established from current evidence before any effect, not inferred from NTS failure alone.
5. Preserve every fault-model-feasible UTC component, or a justified conservative hull, under §7.2.2. At the actual effect, retain the original observations, cohort/fault assumptions, dependencies, age, delay/drift/rounding allowance, scale/era and current mapping generations. Check the complete enclosure against the qualified uncertainty/materiality, absolute date, leap interpretation, saved-floor and correction predicates. A selected center is not the evidence bound; never compare solely against a narrow range around the faulty OS date. The current controlled all-three intersection does not qualify tolerance of any `f > 0` faulty source, a production roster or this clock effect.
6. The Engine may submit that qualified coarse proposal to the existing broker. The broker independently rechecks current ownership, authority, policy, generations, evidence age, supported target/direction and cumulative budgets, then reserves, applies and settles one bounded operation under §10.2.1. Freeze the admitted evidence representation and its enforcing owners before integration; an unchecked Engine “Roughtime valid” flag supplies no authority, and the broker gains no network/protocol-parsing surface. Roughtime evidence must justify the effect even if all subsequent NTS attempts fail. No second privileged writer, direct Engine clock call, floor deletion or budget reset is introduced. An incompatible intact floor requires the existing qualified supersession route; it cannot be bypassed by the coarse proposal.
7. After the actual acknowledged correction, invalidate old-frame work or apply the qualified rebase, preserving the original evidence age and applied-effect accounting. Attempt ordinary strict NTS-KE/Windows certificate validation using the restored bounded-error Windows clock. Keep hostname, chain, trust-anchor, signature, algorithm, revocation/offline and retrieval policy unchanged. An uncertain effect outcome must be reconciled before another proposal; never replay the step or report an unacknowledged effect as completed.
8. Fresh protected NTS observations must meet §7.2.2's ordinary agreement, current scale/era, freshness and correction rules before refinement/tracking. If NTS fails or lacks agreement, retain the independently justified approximate clock with precision pending, age its uncertainty and retry at §8.6's GUI-configured effective synchronization period subject to protocol limits. NTS failure does not automatically roll the clock back, repeat the coarse step, alternate hypotheses or renew its evidence. A later correction needs fresh applicable evidence and authority.
9. Preserve Roughtime ancestry and unresolved conflicts through the full handshake, protected observations and later refinements. Ordinary PKI acceptance at restored Windows time does not establish certificate or status validity across the whole Roughtime enclosure. Later NTS success cannot retroactively justify an unsafe first effect.

**Separate provisional-verifier routes.** Explicitly enabled plain helpers may
supply only an isolated candidate date, with no direct Windows correction.
Their existing date/era/floor/delay/agreement checks, protected NTS acquisition,
configured agreement and fresh isolated final validation remain required before
an NTS-based broker proposal. They do not gain the signed coarse-recovery
authority above. Two-helper mode still requires both helpers. A stronger
interval-wide isolated verifier is a separately chosen alternative under
§18.7.2; its accepted-path/status proof is not an extra prerequisite for the
selected direct V1 route.

RFC 8915 discusses certificate-time bootstrapping, saved-time floors, delay threats and downgrade avoidance. This design narrows that recovery into an explicit state transition. One or two unauthenticated sources cannot establish cryptographic time authenticity. In particular, an attacker with an expired compromised certificate key and influence over the hinted date remains a threat. [S20]

For a separately selected isolated route, rustls exposes a configurable time provider, making process-local provisional verification feasible without setting global UTC first. The implementation must pin and test the exact library version, crypto provider, certificate verifier and session-resumption behavior. A time provider changes the time used for checks; it is not permission to disable certificate verification. [S21]

**Windows verifier qualification:** a supplied process-local date does not shift every Windows trust/revocation check. Microsoft documents that CRL validity itself depends on current system time; the pinned upstream platform-verifier observations remain historical, distinct from §18.7.2's stricter laboratory derivative. The selected direct route first restores Windows time within its qualified error bound, then applies ordinary strict policy. OPEN-8 still owns exact service-context trust/revocation/offline/egress and native qualification. A failed required NTS check leaves precision pending with the cause visible; it cannot undo or justify the prior coarse effect. No certificate bypass, weak revocation fallback, new root set or complete-interval PKI guarantee follows. [S80, S81]

### Recovery decision flow

```mermaid
flowchart TD
    S["Need authenticated time"] --> C{"Usable cached NTS association?"}
    C -->|"Yes"| P["Request fresh protected NTS samples"]
    C -->|"No or rejected"| K["Attempt strict NTS-KE"]
    K -->|"Valid TLS"| P
    K -->|"No independent usable NTS"| D{"Recovery assessment indicated and permitted?"}
    D -->|"No"| H["Holdover or blocked; report cause"]
    D -->|"Yes"| G["Acquire qualified Roughtime enclosure"]
    G --> J{"Material error established, complete evidence and coarse authority pass?"}
    J -->|"No"| H
    J -->|"Yes"| W["Existing broker applies one coarse correction"]
    W -->|"Unknown outcome"| X["Reconcile effect; never replay"]
    W -->|"Acknowledged"| R["Rebase or invalidate mapping"]
    R --> N["Attempt ordinary strict NTS"]
    N -->|"Fresh protected observations"| Q
    N -->|"Failure"| A["Approximate time retained; precision pending"]
    A --> E["Age evidence; retry on effective synchronization period"]
    E --> N
    P -->|"Cached association rejected"| K
    P --> Q{"Fresh evidence meets source policy?"}
    Q -->|"Yes"| B["Broker checks normal correction authority"]
    Q -->|"No"| L["Retain only qualified state; show cause and retry limits"]
    L -->|"If separately indicated/permitted and no usable strict NTS recovery"| D
    B -->|"Authorized"| T["Refine and track; preserve ancestry"]
    B -->|"Rejected"| H
```

The diagram shows the selected direct route. Roughtime supplies only the
qualified coarse evidence for the existing broker; it never joins ordinary NTS
votes or makes a TLS success a clock-accuracy proof. The separately enabled
plain-helper/isolated-verifier route above leaves Windows time unchanged until
its complete NTS-based broker gate. Its subsequent handshake cannot erase the
expired-compromised-key residual or manufacture trusted UTC from plain hints.
Neither the diagram nor a restart supplies implementation, native qualification
or additional correction authority. The detailed rules in §§8.1–8.6 govern.

An intact protected floor can nevertheless be ahead of true UTC after previously
accepted bad evidence. Before enabling persisted-floor recovery, define a narrowly
authorized re-anchor/supersession operation with suitable independent evidence,
current authority and a durable audit trail preserving the superseded record.
Specify dependent model/association invalidation. Re-anchoring grants no clock
write and resets no correction budget, step count or installation ownership.
Until that route and its policy are qualified under OPEN-6/R-02, contradictory
evidence produces a visible recovery requirement; neither silent floor deletion
nor permanent unexplained lockout is an acceptable completed recovery design.
CHECK-9/15 must exercise a wrong but intact future floor followed by correct sources.

### 8.2 One-server and two-server policies

In two-server mode, both configured sources must produce compatible bounded intervals. One timeout, disagreement or duplicate endpoint cannot silently reduce the policy to one. Repeated samples from one endpoint are not independent sources.

One-server mode is allowed only as an explicitly selected weaker bootstrap policy. Its UI explanation must say that an unauthenticated source is providing the date used to check certificates. Neither mode is described as Byzantine consensus, a secure quorum or a substitute for NTS.

A starting test profile uses three accepted replies per server, at most eight probes per server, a 60-second overall window, a one-second RTT ceiling and a two-second coarse disagreement ceiling. These are proposed test parameters, not an authenticity proof or a promise to work on every network. Respect server rate limits and apply jittered backoff between attempts. The absolute earliest/latest acceptable date is a separate release/admin policy; do not hide it inside a generic timeout.

If bootstrap fails, retain holdover where available and display the exact remedy: conflicting helper dates, no usable date anchor, wrong certificate identity, blocked network, exhausted attempt budget or administrator approval required. A manual approximate date entered by an administrator is another explicitly labelled hint, not a silently trusted time source.

### 8.3 Trust data shown to users and diagnostics

Keep separate fields for packet authentication (`none`/`NTS`), certificate-time basis (`trusted-local`, `saved-authenticated-model`, `roughtime-bootstrap`, `plain-bootstrap`, `operator-approximate`), current time quality, source agreement and retained bootstrap history. `roughtime-bootstrap` identifies admitted signed approximate-date ancestry. Record whether it supported an acknowledged brokered coarse correction followed by ordinary strict NTS or a separately selected isolated-verifier route; it is not another NTP packet-authentication mode or a claim of exact UTC.

Before the coarse effect, say that signed approximate-time evidence is being
checked and the clock has not yet changed. After its acknowledged application,
use wording such as: “Approximate time restored using Roughtime. NTS precision
pending.” Show the original evidence age, conservatively aged uncertainty,
actual applied/uncertain effect status and next eligible attempt or refusal
reason. If its bound expires, remove the current qualified-time claim without
rolling the clock back. For the separately enabled plain-helper route, retain:
“Checking secure time servers using an unauthenticated time estimate. The system
clock has not changed.” Show “NTS synchronized” only after fresh protected
observations, current agreement and normal readiness/effect requirements pass;
a TLS handshake alone cannot establish it. Preserve the original basis through
the actual connection, full handshake and protected receipt. Do not claim that
NTS, Roughtime signatures or two helpers guarantee absolute UTC against every
attacker.

**27 November provenance refinement:** these are required production data and
presentation meanings. TA-W02 freezes their typed representation and failure
categories; TA-W04/07/08 qualify the consumers. Current laboratory provenance
variants and UI previews do not implement this production route or authorize
relabeling a laboratory result as Roughtime-authenticated evidence.

### 8.4 Required negative behavior

DNS failure, packet loss, NTS server outage, a wrong-name certificate, an unknown trust anchor, invalid signature, prohibited algorithm, forged NTS NAK or AEAD failure must never enable ordinary plain-NTP discipline. Bootstrap evidence cannot enter regular source statistics, persisted drift or leap scheduling. Plain hints never directly change Windows time; qualified Roughtime may justify only §8.1's independently authorized brokered coarse effect. Subsequent NTS failure cannot grant another step, rollback or relaxed trust path. Every gate requires a valid neighboring case so an implementation that rejects all recovery cannot pass.

Leap-policy selection uses the whole independently supported date/era interval,
not the faulty host date. Provisional acquisition remains available while scale
or event interpretation is unresolved; discipline admission must not become a
circular prerequisite for the bootstrap that resolves it. Section 10.5 defines
the event-free interpretation required before a resulting clock proposal.

### 8.5 V1 Roughtime bootstrap and post-V1 reserve

[OD-02's 27 November scope clarification](nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
moves RGT-0/RGT-C01 into V1 P2 recovery and P7 integrated acceptance.
[NV-TA-001](plans/time-assurance-integration.md) and the
[shared task](../tasks/time-assurance-integration.md) retain the implementation
and qualification work. [OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
now selects §8.1's qualified Roughtime enclosure for one authorized brokered
coarse correction before ordinary strict NTS, then fresh protected observations,
configured agreement and normal refinement. Healthy eligible cached/strict NTS
needs no additional bootstrap query. The coarse correction is independently
justified and remains honestly approximate when subsequent NTS cannot complete.
Provider/key, interval, dependency and OPEN-8 qualification remain open; this
requirement is not a claim of implemented or admitted production support.

The [27 November implementation-source review](plans/time-assurance-integration.md#82-implementation-source-review--27-november-2026)
recommends RFC 10049 with selected Roughenough protocol/validation reuse,
separately admitted cryptography and Engine-owned acquisition/evidence policy.
The complete upstream client graph is not admitted, and the inspected
`roughtime` 0.2.1 client does not satisfy this profile or evidence contract.
The [RFC client contract](plans/time-assurance-integration.md#84-rfc-10049-client-contract-and-acceptance-mapping--27-november-2026)
now maps the v1 codec, exact signature/Merkle inputs, exponential UDP/TCP-establishment
backoff and authenticated reset, three chained traversals, all-pairs causal
consistency and current-time interval propagation. Keep protocol validity,
measurement success and NTS interval admission distinct. The existing DATA-18
owner retains a bounded reconstructible transcript; local alert, remeasurement
and user-controlled export do not select automatic uploads or identify a culprit
from one signed contradiction. TA-W02/03 still own checked construction, limits,
aggregation, source and graph admission; the documentary baseline adds no crypto
provider, runtime, clock writer or native-qualification result. Section 8.2's
plain-helper retry parameters do not replace the Roughtime-specific retry rule.

Khronos/Ananke-inspired NTP sampling remains a post-V1 conditional reserve when
Roughtime is unavailable or unusable for NTS. Roughtime-only V1 qualification
does not depend on that reserve. Preserve an honest blocked cold-bootstrap
outcome or usable retained/strict NTS under the existing policy when no usable
bootstrap evidence exists. The future reserve supplies a bounded provisional
TLS date through sections 8.1–8.4 and the same complete NTS/broker checks.

The selected future reserve is automatic within its qualified envelope. This is
a scoped future supersession of the opt-in helper default in section 8.1/DEC-7,
not a claim that its implementation or exact source/default policy is ready.
OPEN-6/OD-03 still own concrete defaults, vendor deployment and source admission;
the existing baseline remains until the extension and OPEN-8 path are qualified.
Continuous monitoring remains a separately deferred alternative. The future
reserve and plain hints gain no preliminary global clock authority from source
priority; only the separately qualified Roughtime route in §8.1 has the selected
coarse-effect contract.

Classify no/insufficient compatible Roughtime operators, invalid replies, signed
conflict and date-specific NTS incompatibility separately from name, trust,
revocation, network and source-agreement failures. A date change cannot bypass
those other gates. Keep signed contradictions across reserve selection/timeouts;
an arbitrary certificate-valid date or manipulated Pool consensus cannot resolve
them. Distinct bootstrap hypotheses need isolated verification/session state and
fresh applicable certificate evidence, not stale resumption assurance.

Keep evidence ancestry, authentication, source independence, uncertainty and
comparison epochs distinct. A Roughtime-conditioned NTS association or a second
calculation over dependent observations creates no extra independent vote.
Status must distinguish signed Roughtime from any later unauthenticated reserve
ancestry without erasing bootstrap history after successful NTS. Auxiliary mechanisms have no separate
clock writer, ordinary NTS vote or implicit veto authority. The explicit narrow
exceptional-correction gate adopted in §8.6 does not create a general tracking veto.
The existing engine
policy and broker retain their respective admission and effect responsibilities.
OPEN-8 and the current source/clock/resource contracts still apply.

### 8.6 Exceptional recovery and synchronization-period scheduling — 29 November 2026

**Accepted design; production implementation and qualification open.**
[OD-02 §4.6](nevrotick-owner-decisions.md#46-exceptional-recovery-and-shared-synchronization-period--29-november-2026)
adds bounded post-startup re-verification to the startup path above.
[OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
selects §8.1's coarse recovery when independently usable NTS cannot bootstrap a
materially wrong clock; startup/restart alone does not authorize it.
[NV-TA-001 §6.1](plans/time-assurance-integration.md#61-exceptional-recovery-and-the-configured-synchronization-period)
and [the existing task](../tasks/time-assurance-integration.md#43-exceptional-recovery-acceptance-refinements--29-november-2026)
own the receiving consumers and independent cases. This amendment adds no current
clock authority, production default numerical envelope or native qualification.

#### Trigger, evidence and correction ownership

1. Admit an unexplained anomaly using fresh evidence, its uncertainty and the
   expected effects of any authorized correction. An offset greater than one
   second is a planning candidate; freeze its observation window, materiality,
   hysteresis and re-entry rule before production admission. A noisy reply is
   not proof of clock error. Latch an active recovery/repair so an explained
   remaining offset does not repeatedly cancel and restart it. New independent
   faults still follow current generation, ownership and cancellation rules.
2. Check clock/mapping/boot continuity, competing ownership and outstanding
   correction outcomes. Reconcile ambiguous effects rather than replaying them.
   Invalidate old-frame observations or use only the qualified rebase.
3. Acquire fresh eligible NTS evidence; expand through the approved diverse
   roster only within shared source/request/elapsed-time limits. Use the admitted
   Roughtime procedure for needed date bootstrap or a bounded event-triggered
   exceptional-recovery cross-check. No all-public-server burst, resampling until
   agreement, newly enabled plain helper or premature Khronos activation follows.
4. Compare complete UTC intervals at one qualified reference instant and scale,
   propagating source/network uncertainty, observation age, applied correction
   and bootstrap ancestry. Never independently vote or set date/hour/minute/second.
   A broad interval containing conflicting precise candidates cannot adjudicate
   them or supply a narrower precision claim. RFC 10049's seconds/radius format
   supplies no universal guarantee to resolve every error just above one second.
   [Roughtime §§4.1.4 and 5.2.5](https://www.rfc-editor.org/rfc/rfc10049.html).
5. For ordinary NTS evidence, apply §7.2.2 unchanged: default `q=3`, `W >= 2`, `q <= W`, and agreement
   `A >= max(q, floor(W/2)+1)` over the bound pre-disagreement working independent
   NTS population. Preserve roster/evidence revisions when expanding it.
   Roughtime/plain NTP cannot fill missing NTS votes. Same-operator and shared
   trust/path dependencies remain recorded; mechanism labels do not prove
   independence or statistical significance. The selected initial Roughtime
   coarse effect instead requires its own complete qualified cohort/enclosure
   and broker authority under §8.1; ordinary NTS quorum is not a circular
   prerequisite for that first effect.
6. Only a qualified estimate may reach the broker, which rechecks current
   ownership, policy, freshness, supported date/direction, authorization and
   cumulative limits. Automatic verification grants no additional step/slew
   authority. After an acknowledged coarse correction, a failed NTS refinement
   retains the justified approximate clock with precision pending and aged
   uncertainty; no automatic rollback or repeated coarse effect follows. Retain
   only still-qualified coarse evidence or holdover, then expose unavailable/
   expired synchronization without renewing age. Retries use the shared period
   below, not a fresh step allowance.

**Narrow contradiction gate:** a proposed exceptional correction is withheld
when a fresh, independently established and qualified Roughtime result materially
contradicts its NTS evidence after the common-frame and uncertainty checks above.
TA-W02 freezes useful separation, independence/fault assumptions and the permitted
clearance rule; TA-W04 and the broker enforce it at the receiving effect boundary.
A Roughtime-dependent bootstrap candidate inconsistent with its date basis remains
rejected under §8.1. Independent corroboration must not be manufactured from that
dependency. Preserve unresolved signed conflicts across new rounds, route changes
and timeouts; lower-trust agreement cannot clear them. New resolving evidence or
an explicitly authorized qualified resolution is required. Relabelling an
exceptional correction as repeated ordinary changes cannot evade existing bounds.

An unavailable, stale, invalid or insufficiently discriminating optional check
does not create this contradiction. Independently healthy ordinary NTS keeps its
existing policy; no periodic Roughtime requirement or general watchdog veto is
introduced. Acquisition may continue while an exceptional effect is withheld.

**Conflict lifecycle and useful resolution — 29 November 2026.** TA-W02 must
freeze the following distinction before dependent production recovery:

| Logical record / existing owner | Required meaning and transition |
| --- | --- |
| Historical signed evidence — DATA-18 | Original proof/provenance and its disposition, with bounded custody. A signed causal contradiction establishes at least one wrong assertion, not the culprit. Product cross-protocol disagreement is a separate evidence class; malformed/invalid packets are neither. |
| Current scoped inhibition — evidence-policy owner | Identify which bootstrap hypothesis or exceptional proposal is withheld, why the evidence is qualified/material, and its source/key/policy/clock bindings. Preserve ordinary independently healthy NTS under the existing rule; no global source ban follows from a mechanism label. |
| Qualified resolution and re-admission — TA-W02/04/08 with broker | Record the independently justified evidence or explicitly authorized qualified decision, its scope, current generations and applicable policy rule. Discharge only the covered inhibition, then require fresh qualified evidence and every current gate for the selected coarse or NTS effect. Preserve the historical evidence/disposition and consumed authority. |

A later healthy round, proof pruning, elapsed retry period, route change or a
fresh process is not itself a resolution. Source withdrawal or correction may
be an input to the frozen rule, but excluding sources until the remainder agrees
is not proof of resolution and cannot manufacture a smaller quorum/fault budget.
An authorized resolution cannot waive required cryptographic, interval, quorum
or clock-ownership checks. Historical proof alone does not reactivate a duly
resolved restriction; new relevant evidence or changed applicability follows
the same qualified policy.

Freeze sufficient evidence, materiality, conflict scope, invalidation and
clearance before the actual consumer. The freeze must also decide any required
mandatory-state minimum, restart/missing-state behavior and indeterminate
commit/activation handling under DATA-18/OPEN-DATA-05 and §12.2. Optional proof
loss cannot silently clear an active restriction; an uncertain durable outcome
requires reconciliation before dependent effect admission. This selects no
blanket quarantine store, indefinite packet archive or automatic expiry.

Acceptance must demonstrate both refusal while the qualified inhibition stands
and useful recovery after its specified resolution, with original evidence
history, current independent support and spent budgets preserved. A permanently
rejecting implementation cannot satisfy the positive case. Bounded attempt work
does not establish a bounded conflict lifetime or eventual availability.

#### One synchronization-period policy

The Engine schedules subsequent automatic recovery rounds from the **same
reconciled effective synchronization-period policy configured in the GUI**.
**Time check interval — Automatic** uses the ordinary scheduler's effective
period; **Custom** uses the admitted whole-minute setting. There is no separate
recurring recovery period, hidden five-minute default or UI-owned timer. Reuse
the ordinary scheduler's qualified monotonic cadence anchor and freeze its
Automatic-period/deadline-update semantics through TA-W02/04 before integration.

This outer cadence is neither an in-round timeout nor a replacement for NTP
polling, NTS-KE/Roughtime backoff, ordered measurements, rate limits, KoD or denied
source disposition. At actual send/connect admission, retain per-peer floors,
aggregate work and current policy/route state. Eligible alternatives can proceed
without resetting a restricted peer. Elapsed periods do not re-enable DENY/RSTR
sources or turn an unavailable route into an allowed one.

Under §12.2, unsaved drafts and proven not-committed refusals leave effective
policy unchanged. Committed-but-applying or indeterminate outcomes require
reconciliation; neither UI nor Engine may guess that the old/new period is
effective. Admit affected scheduling only from the reconciled policy and current
schedule evidence. A successful period change updates one schedule without
erasing peer debt, restarting evidence age or creating overlapping/catch-up rounds.

Retry now requests one bounded eligible assessment. Explicit one-off postponement
or pause/resume preserves the recurring synchronization setting and uses existing
authorization/current-state guards. Retry, reconnect and network return cannot
silently clear a pause, postponement, exclusion or backoff. Coalesce repeated
triggers; wake does not replay missed ticks. Preserve required restriction and
pause state through the existing restart/epoch owner; unknown elapsed-time mapping
requires reconciliation, not a deadline reset based on the wrong Windows clock.

The UI shows the actual next eligible attempt and limiting reason, or states
that the schedule is unknown/action is required. Use current service snapshots
and qualified monotonic/generation deadlines. Muting reminders is a separate
per-user presentation choice and does not stop recovery. Pausing acquisition
does not pause evidence aging, holdover expiry, already-applied-effect cleanup,
settlement or cumulative accounting. Coalesce repeated incident notifications.

#### Failure explanations and trust limits

Keep insufficient sources, excessive uncertainty, authenticated disagreement,
certificate-validation failure, coarse-date-only evidence and local discontinuity
distinct. Authentication establishes provenance under its trust basis, not UTC
accuracy. Network loss/delay does not identify intent; an installed root,
unfamiliar issuer or certificate failure alone is not proof of interception.
Record the actual service verifier/trust policy and cross-source dependencies.
Several NTS identities sharing a compromised trust authority do not remove that
dependency by agreeing. Roughtime's separately admitted keys can supply another
trust basis; catalogue/client integrity and evidence independence remain required.
See [RFC 8915 §8](https://www.rfc-editor.org/rfc/rfc8915.html#section-8) and
[Windows chain-engine selection](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain).
No new pinning/root-store policy, certificate bypass or automatic trust-store
modification is selected; OPEN-8/§18.7.2 retain their existing ownership.

---

## 9. Runtime state machine

Service health and clock trust are independent. Retry deadlines use a monotonic domain and do not depend on the UI or on a correct calendar date.

| State | Permitted clock behavior | Entry/exit rules and user meaning |
| --- | --- | --- |
| Initializing | Verify active product ownership before any base-rate/reset write; no network-derived correction | Observe-only or conflicting/ambiguous ownership means read-only initialization; invalid critical policy goes to Blocked |
| Acquiring | Retain only a policy-valid prior model | Gather fresh current-generation samples using cached NTS and/or strict KE; agreement leads to Tracking |
| BootstrapHints | No OS change based on plain hints | Separately enabled isolated-verifier branch for certificate-time circularity; accepted interval leads to BootstrapNts; failure remains visible |
| BootstrapNts | Provisional authenticated measurements only | Separately selected isolated TLS time/session state; complete applicable certificate/time/agreement gate before an NTS-based correction |
| CoarseRecovery | At most the single currently authorized brokered coarse operation | Qualified complete Roughtime evidence and current broker guards justify the effect independently; reconcile uncertain outcome before continuation; restart grants no fresh authority |
| PrecisionPending | Retain acknowledged approximate clock; no automatic rollback or repeated coarse step | Ordinary strict NTS uses restored Windows time; age the coarse bound, retry on the effective synchronization period and enter normal refinement only on qualified evidence; expiry removes the bounded-time claim |
| Tracking | Acknowledged base frequency plus one finite phase plan | Continuous age/uncertainty/consensus checks; no indefinite green status after source loss |
| Holdover | Learned stable frequency; bounded residual only if policy explicitly permits | No new phase correction from missing sources; uncertainty increases; fresh agreement leads through Acquiring |
| Conflict | No new correction from disputed sources | Retain a valid prior model while it remains within budget; plain helpers cannot arbitrate an NTS disagreement |
| Reacquiring | Cancel transient slew; preserve a bounded drift prior | Increment generation, invalidate old exchanges, rebuild clock mapping after resume/external step/backend mismatch |
| Expired | Conservative base-rate policy; clearly unsynchronized | Age/error budget exhausted; automatic bounded retries continue |
| Blocked | No unauthorized or unsafe actuation | Concrete policy, ownership, privilege or trust problem; specify the action needed to recover |
| Stopping | Cancel transient correction and finalize protected state | SCM stopped acknowledgement follows cleanup, or cleanup failure is durably reported |

Events may arrive more than once or after cancellation. Stop, power, network and service-restart transitions must be idempotent. A fresh valid request after the fault is removed must succeed; permanent self-disablement is not acceptable recovery unless required by an unresolved security condition.

Leap knowledge is a separate qualifier: unknown future coverage can coexist
with Tracking outside ambiguous boundaries. Section 10.5's event guard uses
Holdover, then fresh Reacquiring; elapsed guard time alone cannot restore votes.
Expose historical coverage, current UTC rule and native-event uncertainty without
turning a legacy file-expiry warning into permanent loss of synchronization.

Runtime trust state and actuator mode are separate. Initializing, bootstrap and
acquisition never acquire clock ownership implicitly; without current ownership
they observe only. Tracking uses the owned base plus at most one admitted
transient plan. Holdover/Conflict retain only the allowed base and any explicitly
permitted bounded residual; Reacquiring cancels transient work while ownership is
valid. Expired uses the qualified conservative owned base. Blocked/observe-only
never reset a foreign or ambiguous adjustment. Stopping cancels owned transient
work, then retains the base until explicit handover. Section 10.1 defines the
independent mode/value fields and their qualification; no state name alone
authorizes release to Windows.

---

## 10. Windows clock backend

### 10.1 Read and correction contracts

**Ownership precedes every clock write.** This includes startup normalization, crash recovery, cancellation and restoring a base/default rate, not only ordinary engine proposals. A saved journal records prior intent; it does not grant current ownership. Observe-only initialization never resets the global adjustment. Before a write, verify the current product ownership generation and absence of a known successor/competing controller. If ownership is ambiguous, enter Blocked and report the condition without overwriting a potentially foreign adjustment.

Where a competing controller may have replaced the rate during an outage, matching an old numeric rate alone is not proof of ownership. Cancellation of a known active product correction occurs before an orderly handover. Once ownership is lost or uncertain, cancel pending internal work but do not blindly issue a global rate reset. Windows exposes no ownership-aware compare-and-swap for this adjustment; administrator/host races remain outside the cooperating-controller guarantee and need an explicit recovery procedure.

Use precise UTC reads paired with high-resolution monotonic readings, accounting for read uncertainty. The broker exposes capabilities, observed adjustment state, applied corrections and generation. It never assumes a requested rate is precisely representable. Conversion, sign, quantization, API success and actual clock trajectory are separate checks. [S22, S23]

For acquisition, the [S2.1 provenance handoff](../tasks/engine-transport-pilot.md#honest-local-timestamps-and-final-admission)
keeps application send-call brackets and receive-return readings distinct from
packet egress/ingress. Adjacent software reads and QPC continuity alone establish
neither a stable UTC mapping nor its uncertainty. Carry the qualified local
mapping and full possible exchange span to the final consumer; all four
coordinates need compatible scale, while the remote clock retains its own
calibration. [W11-W01](../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026)
has a settled finite supplier/receiver contract and partial implementation
preparation; actual mapping issuance, physical profile and native evidence remain open.

**V1 hardware boundary:** the [current owner scope](nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
excludes local PPS/GNSS/refclock product inputs. An independent lab instrument
qualifies a physical operating envelope; it is separate from the runtime mapping
supplier and is not a user-owned hardware prerequisite. The [reference disposition](../tasks/windows11-integration.md#reference-feasibility-disposition--26-november-2026)
retains its blocked evidence and changed-input resume condition. Continue admitted
supplier/receiver source work while keeping physical accuracy and dependent
positive Core-admission claims open; do not substitute synthetic truth or known
relative ordering for calibration.

**Optional packet-timestamp adapter:** evaluate software support and activation
first; where available, compare Winsock software RX/TX timestamps with the
qualified application-boundary path before considering NIC timestamps.
Software timestamps use QPC; a hardware value needs supported/enabled capability
and a current NIC-to-QPC correlation. Bind each record to the exchange, socket
generation and **actual packet interface**, using qualified RX metadata and TX
interface selection; a default-route observation or per-NIC model alone is
insufficient. Reject ambiguous/stale attribution and bound missing, delayed or
dropped TX metadata. Retain an honest source/uncertainty-labelled fallback.
Later TX observations are separate local measurements, not rewrites of already
transmitted/authenticated bytes. Neither timestamp precision nor NIC capability
proves remote UTC accuracy. The [research and two-interface cases](plans/windows11-integration.md#1-measure-packets-closer-to-the-network-stack)
remain candidates under CHECK-6/11/21/27, not a new accuracy claim.

For that adapter, reconcile timestamp configuration changes even when route and
interface identities are stable. A change callback is an invalidation signal,
not atomic proof of the configuration behind queued packet metadata. Validate
payload and ancillary data separately, including truncation, capacities, returned
lengths, framing/alignment and reset of reused output fields. Keep peer identity
distinct from the local destination/interface; qualify IPv4 packet information
on dual-stack sockets as well as IPv6. `WSAEMSGSIZE` can report either payload or
control-data truncation: inspect `MSG_TRUNC` and `MSG_CTRUNC`, retain the distinct
failure reason and reject incomplete timestamp/interface evidence. Size control
storage for all enabled messages with the selected SDK's alignment rules.
Resolve `WSARecvMsg` for the actual socket's Winsock service provider, or establish
compatible provider/protocol identity before reusing a cached extension pointer;
the extension GUID alone is not that identity. A fallback sample must satisfy
its own admission/provenance contract. Use the selected SDK/generated ABI
declarations, resolving the documented type/return-value inconsistencies in the
[follow-up](plans/windows11-integration-follow-up.md#2-packet-timestamps-socket-metadata-and-completion).
Do not mix older cross-timestamp layouts with the selected public API or substitute
the reserved `GetInterfaceCurrentTimestampCapabilities` for the public active query.

**Timestamp qualification refinements — 18 and 26 November 2026:** preserve per-direction
capture source/domain separately from logical source identity and authentication.
API availability, supported flags, active mode and observed packet metadata are
distinct admission facts. For a selected packet-timestamp path on generic NTP/NTS
UDP, RX needs `AllReceive`; TX needs `AllTransmit` or `TaggedTransmit` in the
selected active source set. PTP-only
support is insufficient. Hardware and software modes are qualified separately.
The documented NDIS configuration gives hardware precedence when both standardized
settings are enabled; supported software capability is no automatic per-packet
fallback. Miniport software timestamping is optional in that NDIS model. Socket
subscription alone establishes neither the active adapter mode nor that a
particular packet received a valid timestamp. Any selected adapter-configuration
operation belongs to an explicitly authorized lifecycle owner, with restart effects, active-state
readback and affected model/observation retirement; ordinary acquisition must not
silently change adapter settings. The selected timestamped TX path must not use
unsupported `UDP_SEND_MSG_SIZE` coalesced sends.
Use the [source detail](plans/windows11-integration-follow-up.md#additional-packet-timestamp-checks--18-november-2026)
and [W11-W01 TQ-01–10](../tasks/windows11-integration.md#timestamp-qualification-matrix--18-november-2026)
for implementation/acceptance rather than inferring support from a NIC label.

NIC-to-QPC correlation and QPC-to-UTC mapping are separate, generation-bound
conversions. Both need justified uncertainty and validity covering the full
exchange; nominal NIC frequency, a midpoint or a fit residual alone supplies no
physical error guarantee. Preserve calibration brackets and drift/age allowances;
equal nonzero QPC endpoints are an optimized form in the NDIS cross-timestamp
contract, not a zero-uncertainty guarantee. Reject invalid NIC cross-capture output,
including zero fields under that contract; distinguish it from unavailable nominal
NIC frequency, which alone does not invalidate an independently qualified measured
model. The driver-level missing-packet-timestamp representation does not establish
how a Winsock provider exposes absence; qualify the selected public API path.
Retain the packet/frame association and capture-point semantics rather than
assigning a batch's timestamp to every constituent packet. Continue to
retire affected models and queued observations on relevant mode/device/power/path
or UTC-mapping changes. Recheck current identity/validity at the existing serialized
final admission. Late TX retrieval cannot renew age or revise a committed estimate.
A fallback uses the original independently valid application capture and its own
mapping/error budget; absent/stale fallback evidence refuses measurement admission.
Mixed-source RX/TX requires explicit conversion/error composition. Neither failure
nor fallback relaxes source, route, authentication or correction authority.
The actual supplier/native evidence remains open. Required V1 provenance does
not require adoption of optional packet timestamping or hardware support.

Keep stable oscillator compensation separate from transient phase correction. A phase plan has a finite budget, deadline and maximum rate. On new source evidence, cancellation or generation change, account for the actual correction delivered before replacing it. Prevent multiple controllers from integrating the same phase error twice.

The intended backend uses `GetSystemTimePreciseAsFileTime`, `QueryPerformanceCounter`, `GetSystemTimeAdjustmentPrecise`, `SetSystemTimeAdjustmentPrecise` and policy-authorized `SetSystemTime`. The exact semantics and achievable rate resolution must be qualified on supported Windows builds and hardware. Do not reuse Linux `adjtimex` constants or assume chrony's Linux slew limits transfer. [S07, S22, S23]

The precise API pages do not specify the legacy setter's 100 ns interpretation.
Preserve raw adjustment, increment, mode and QPC frequency; qualify the sample's
QPC-scaled conversion, rounding and delivered slope. Neither its 1,000 ppm guard
nor integer width establishes a maximum or effective quantum. Its restore calls
always use `FALSE`, irrespective of saved mode, and are not a general restoration
recipe. `AdjustTokenPrivileges` may report Boolean success with
`ERROR_NOT_ALL_ASSIGNED`; check the documented result and effective token rather
than copying the sample's Boolean-only privilege check. [S137]

Model these actuator states explicitly, independently of the numerical adjustment:

| Actuator state | Mode and transition contract |
| --- | --- |
| Product-owned base | Programmed application control with the qualified stable/conservative base; no transient phase plan |
| Product-owned base plus transient | Same application-control mode, with one budgeted temporary contribution |
| Released to Windows management | Authorized handover permits Windows internal synchronization |

For `SetSystemTimeAdjustmentPrecise`, `bTimeAdjustmentDisabled=TRUE` ignores the
numeric argument and returns synchronization to Windows internal mechanisms;
the getter documents possible wall-clock jumps in that mode. It is not a synonym
for cancelling the transient part. Retaining product ownership normally retains
programmed mode (`FALSE`), with a separately qualified base value. Neither stopping
W32Time nor observing a matching number proves that mode or ownership is correct.
Read back and test both mode and value, then observe the trajectory. No universal
neutral adjustment constant is selected here. [S114]

### 10.2 Steps and large errors

Normal operation should prefer bounded slewing. An initial or exceptional step is governed by explicit fields: threshold, maximum magnitude or accepted target-date interval, direction permissions, count budget, boot/acquisition window and required evidence. After normal tracking, a surprising large offset first triggers reacquisition and conflict checks.

An eligible cached/strict NTS path or a separately qualified isolated-verifier branch can recover a usable association even when a subsequent global step exceeds policy; acquisition and clock authority remain separate. The selected §8.1 coarse route requires the existing broker's authority before its initial Roughtime correction and cannot rely on later NTS success to justify it. OD-02 adopts very large authenticated recovery, including a local error near 100 years, as a behavior goal requiring qualification. Define supported true-date/era bounds separately from local error; retain the selected evidence profile and all section 8 checks. The default safety profile requires administrator approval outside its tested automatic limits until a wider preauthorized recovery policy is qualified. Twelve hours is only a tentative plain-NTP research candidate, not an approved constant. An unattended-recovery profile can preauthorize a wider target-date range at installation; its consequences must be visible. Do not claim that a narrow step bound both repairs arbitrary multi-year errors automatically and tightly limits global clock changes.

Persist step-budget consumption across SCM restarts within the same Windows boot. A crash loop must not reopen unlimited “first three updates” opportunities. Bind a one-time approval to a generation, evidence snapshot, target interval and expiry, not a reusable “allow all future steps” flag.

#### 10.2.1 Durable authority reservation and uncertain outcomes

The broker serializes each budget-consuming operation with durable accounting:

1. Validate current identity, ownership, policy, clock/boot generations and remaining
   allowances. Durably reserve the uniquely identified operation and its bounded
   authority before issuing its Windows effect. Failed/uncertain reservation
   persistence permits no clock call.
2. Recheck current mutable guards before the call. Apply at most the reserved
   operation; Windows APIs provide no transaction shared with this journal.
3. Persist the known outcome, actual mode/rate/step result and generation before
   publishing successful applied-state acknowledgement. A persistence failure after
   the call leaves an explicit uncertain operation; it is not a successful receipt.
4. Reconcile duplicates and reconnects by the same operation identity. An absent
   acknowledgement never authorizes another relative step or refunds consumption.

After an effect/outcome crash window, rereading the moving wall clock cannot
generally prove whether that specific operation ran. Keep unresolved reservations
conservatively charged and block unsafe follow-on effects until current ownership,
actuator state and ledger permit reconciliation. A proven no-effect result may
settle a reservation only through a defined durable transition; an interrupted
record or missing reply is not such proof. This provides at-most-once use of a
reserved authority with explicit unknown outcomes, not guaranteed exactly-once
successful clock effects. [S07, S114]

For slews distinguish authority reserved, delivered integrated contribution,
cancellation and durable settlement. Reconcile actual active-time intervals and
uncertainty conservatively; no reset/reconnect or sign change refunds delivery.
A finite reservation cannot expire a still-programmed Windows rate after broker
death. Qualify filesystem write/flush/replacement semantics and retain section
10.4's external recovery requirement. CHECK-10/12/15 inject failures before/after
reservation write and flush, the API call, outcome write and flush, and reply.
Test duplicate replay and a healthy operation beside every rejected/unknown case.

Durable physical settlement and current model publication have separate owners.
The broker retains custody of a native operation and reconciles its late actual
outcome against the original reservation even after engine cancellation,
generation invalidation, model rejection or loss of Ready. Persisting that old
effect grants no new actuation authority; any further clock write still requires
current ownership. Core separately checks current model identity/generation and
qualified physical mapping before consuming feedback. Stale results cannot
restore Ready, publish fresh confidence or authorize a correction. Unknown
effects remain conservatively charged with unsafe follow-on work blocked. The
existing pure Ready-only fixture receiver is not this durable owner; the
[preparation handoff](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
reuses its mathematical contract without claiming native or persistent custody.

### 10.3 Sleep, resume and external steps

QPC includes standby/hibernation time, while `QueryUnbiasedInterruptTimePrecise` excludes sleep. Consequently, elapsed QPC alone is not proof that a temporary frequency correction was actively delivered throughout an interval. Use explicit power events, an active-time domain and measured backend behavior; qualify Modern Standby as well as ordinary sleep. [S22, S24]

Modern Standby throttles session-0 work; from Windows 11 24H2 additional services
**may** be suspended. This is conditional, not a guarantee for every device or
service. A system clock excluding sleep does not measure the broker's execution
time or prove it ran its cancellation callback. Notifications, timers and SCM
recovery create no finite lease on a programmed rate; retain section 10.4's
cleanup uncertainty and measured residual-rate envelope.

Treat timer delivery as a request to recheck the actual deadline and generation.
Windows 8+ relative waitable timers exclude low-power time; absolute timers
respond to wall-clock changes. Coalescing is a candidate for optional background
work, with broker deadlines separately qualified; high resolution needs measured
benefit. The [power/timer source review](plans/windows11-integration.md#1-measure-packets-closer-to-the-network-stack)
supplies cases, not evidence that cleanup executes before suspension.

On suspend notification, promptly cancel transient slew; do not perform slow network or storage operations inside the short notification deadline. On resume, increment clock generation, discard exchanges crossing sleep, rebuild the UTC/monotonic mapping, retain only a bounded drift prior and collect fresh samples. Windows time-change events and sampled discontinuity detection cover manual adjustments, VM restoration and external controllers. Self-induced changes are correlated with broker operations so they are not misclassified as attacks. [S25]

Define the persisted budget/boot epoch across cold boot, explicit restart, sleep,
hibernation, Fast Startup and VM restore. Fast Startup restores kernel state;
user-visible shutdown/startup does not establish a new trustworthy budget epoch.
Qualify the chosen identity/clock sources and conservative unknown-epoch behavior;
these transitions must not silently replenish consumed authority. This selects
neither a new driver nor a specific boot-identifier API. [S114]

### 10.4 Crash semantics and residual error

The Windows precise-adjustment API has no finite lease argument and does not document automatic reset when the caller exits. The broker can cancel a dead engine's transient plan while it still owns the clock, but it cannot run cleanup after its own abrupt death. Configure SCM recovery and make recovery startup query adjustment state and re-establish current ownership first. Only then may it clear attributable stale transient work and establish a known safe base before accepting proposals. A successor/ambiguous owner means read-only Blocked recovery, not an automatic reset. [S23]

Define residual rate as the difference between the actual retained rate and the
intended recovery state in the same qualified actuator coordinate; it need not
always equal the named transient contribution. Additional phase is approximately
`abs(residual_ppm) * delivered_exposure_seconds / 1,000,000`, with quantization,
mapping and model uncertainty retained. For illustration, 500 ppm retained for
10 delivered seconds contributes about 5 ms; neither value is a product limit.
The bound is conditional on both rate and exposure bounds and qualified delivery
semantics. A measured maximum, stop target or configured SCM delay establishes no
all-failures deadline. If recovery can remain unavailable indefinitely, a nonzero
retained rate has no demonstrated unconditional finite residual ceiling. [S138]

Set production rate and recovery policy only after the relevant bounded native
evidence and owner decision. Record supported environments, unsuccessful/censored
attempts, uncertainty and any statistical assumptions; observe product cleanup
before independent fixture restoration. The [existing S0.4/S0.7/P4 handoff](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
prepares those inputs without selecting a watchdog, lease or production values.

Orderly stop, update and uninstall must restore the policy-approved base/default-owner behavior. Do not restore an arbitrary stale rate from a previous controller. If SCM recovery repeatedly fails, diagnostics must explain that adjustment cleanup is uncertain; an independent kernel-expiring slew guarantee is outside this API's documented contract.

### 10.5 Leap seconds and time scales

**Selected v1 contract, 4 November 2026:** use reviewed release-bundled leap
history and separately effective UTC policy. Preserve historical validity when
future coverage expires or is absent. A missing `#@`, LI=0 or an unkeyed checksum
cannot establish unlimited future authority. The separately sourced continuous
UTC rule becomes effective on **20 May 2027**; it creates no leap, epoch reset or
37-second correction. Evaluate it against the whole admitted true-date/era
interval, never the incorrect startup wall clock. Retain both signs and
historical transitions in the model and tests. [S125]

Only explicitly admitted **unsmeared UTC** sources join this population.
Unknown scale and unknown LI-announcement behavior are different: an unsmeared
source that never announces remains usable. LI=0 is an ordinary candidate and
does not veto a local event; LI=3 is ineligible for ordinary time; stratum zero
remains control-only. LI=1/2 corroborates or conflicts with the local rule, but
never schedules a leap or rewrites history. A demonstrated contradiction excludes
that observation, not healthy peers; fresh consistent evidence may re-enter.
Unknown future coverage permits ordinary same-segment tracking outside guards,
with its qualifier visible. Keep existing authentication, minima, freshness and
correction budgets; no dynamic LI-majority event authority is adopted.

**One explicit-event executor: Windows.** NevroTick leaves global leap settings
and OS event history unchanged and injects no synthetic ±1-second operation.
Stopping W32Time does not prove kernel leap handling is disabled. Qualify the
default process compatibility presentation and supported Windows conversions;
FILETIME, UTC/NTP coordinates and elapsed time are distinct domains. Process
presentation flags do not transfer global ownership. Do not use undocumented
event setters or a `w32tm` output parser as the runtime contract. [S125]

Before a known or conservatively possible event, reconcile/cancel transient
work under existing ownership and durable-outcome rules. Protect a finite window
covering source realizations, native presentation, uncertainty, exchange lifetime
and actuation latency; when future coverage is unknown, cover each possible
month-end in the leap-capable regime. No periodic legacy guard is needed inside
covered continuous UTC. Advance mapping generation once per boundary, reject
crossing/late work, retain only the qualified holdover base and grow uncertainty.
Afterward require fresh post-guard exchanges wholly within one compatible segment
and the ordinary independent quorum. Correct **only the measured residual**;
predicted OS action is not an acknowledgement and timeout restores no authority.

The [focused policy](plans/leap-second-policy.md) specifies ingestion, LI cases,
bootstrap, guards, Windows limits and source pins; the
[S1.4 task](../tasks/s1.4-leap-policy.md) owns implementation cases. OPEN-7/S0.4/P4
still require supported-build mapping, finite bounds and real recovery evidence.
Without verified native event knowledge, exact UTC during a leap is not promised;
the qualified guard and subsequent residual-convergence contract remains. Absence
of an internet leap during development is not evidence that this path works;
synthetic and native evidence must exercise the stated cases.

---

## 11. W32Time ownership and installation lifecycle

### 11.1 Transactional takeover

The product must disable W32Time while it controls the clock, rather than run two competing controllers. Preserve the existing service's configuration. Do not unregister/re-register W32Time or overwrite its peer/domain settings merely to acquire ownership.

The elevated installer creates a protected transaction journal before mutation. Record the installation/ownership generation, original W32Time start configuration and running state, applicable policy observations, installed service identities, applied product changes and rollback progress. Preserve any service setting that the installer actually changes; do not invent a universal “restore Automatic” state.

Preflight artifact authentication under the declared section 19.5 profile, protected binaries, service account rights, data ACLs, IPC and backend readiness before handing over. A staged observation mode can validate the new engine without clock writes; it grants no clock ownership or normal-start admission.

Separately admitted managed-machine observation remains a supported product
mode, distinct from inert laboratory management/preflight. Its Engine/Broker
admission must enforce no takeover and no clock effects. In this section,
normal startup means synchronization-capable product operation; an observation
process cannot transition into that operation until the fresh W32Time handover
and normal admission gates below pass. Managed policy refusal keeps it in
observation instead of disabling a policy-controlled W32Time service.

Under [OD-05 §7.11](nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026),
the elevated lifecycle helper must preserve the prior state, establish pre-start
isolation and arm independently usable recovery before W32Time mutation. During
initial takeover, keep normal product-service startup inhibited, disable W32Time
startup, stop its running instance, and verify fresh **SERVICE_DISABLED** and
**SERVICE_STOPPED** readbacks. Only then permit normal startup/admission of the
Engine and Broker; fresh process protection and current clock authority remain
additional gates before functional synchronization. Sending STOP, observing
STOP_PENDING, or disabling a still-running service is insufficient. Denial,
timeout, policy conflict or an unknown outcome leaves normal startup blocked.

The helper's provisioning/recovery invocation remains available independently
of the normal services. If startup/admission fails after W32Time changes, quiesce
any partially started controller and restore the applicable prior configuration
and running state through current-owner reconciliation. Preserve the obligation
and usable recovery path if restoration is incomplete. Do not overwrite
peer/domain settings or later administrator/GPO decisions. Update recovery
preserves the current generation handoff under §11.2; it does not toggle W32Time
on between product versions or recapture the already-disabled takeover state as
the original baseline. W11-W05/W11-W10 qualify this sequence first in the
[selected Sandbox proof](../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026).

Group Policy can overwrite ordinary W32Time configuration. Detect managed policy and avoid repeatedly fighting it. If W32Time or another detected controller becomes active, cancel transient work safely, stop new actuation and display an ownership conflict. A private mutex coordinates this product's instances; it cannot prohibit other administrators or VM host integration from changing the clock. [S26]

#### Product coordination and crash recovery

Freeze that coordination primitive's representation, namespace, creator, actual
owner/DACL, requested rights, native owner, lifetime and recovery owner before
implementation. Distinguish new creation, trusted existing open, wrong-type
collision, access denial and abandoned ownership. A name or acquired handle is
not clock authority. Rejecting a foreign object preserves integrity but does not
alone prevent precreation denial of service; qualify reservation resistance or
record that availability limit. Never recover by relaxing rights or starting an
unprotected second controller.

Always reconcile the protected journal, consumed correction allowance, generation
and current controller before effects. `WAIT_ABANDONED` indicates potentially
inconsistent state, not clean recovery. Last-handle destruction can instead leave
a fresh object with no abandonment indication; the same reconciliation is still
required. For a Win32 mutex, acquisition/release belong to the owning native
thread and acquisition is recursive. An async task or actor label supplies
neither native-thread ownership nor serialization between tasks on that thread.
Freeze both contracts without selecting a new thread or topology.

"Private mutex" does not select `CreatePrivateNamespace`; namespace scope and
object security remain separate. Use the [reviewed API distinctions and paired
cases](plans/windows11-integration-follow-up.md#additional-service-practices--7-november-2026)
under W11-W05 with the broker/lifecycle/mandatory-state owners, CHECK-1/5/12/13/15/27.

### 11.2 Upgrade, rollback and uninstall

The [management exception](#421-service-management-admission-and-administrative-recovery)
must preserve the independent recovery path below when normal UI/application
admission is unavailable. Administrative recovery retains operation-specific
authority and current ownership; it grants no stale journal replay or budget reset.

| Operation | Required sequence | Failure behavior |
| --- | --- | --- |
| Upgrade | Quiesce engine; broker cancels transient slew; persist versioned state; replace protected binaries; start one broker generation; verify version/capability compatibility | Use only a qualified compatible code/state transition, preserving current mandatory authority and uncertain outcomes; do not enable W32Time beneath the successor |
| Failed activation | Keep journal authoritative; stop partially started new services; restore previous clock owner | Report restoration result and preserve diagnostic evidence |
| Uninstall | Stop engine; cancel broker corrections; remove product-owned changes; restore original W32Time state if ownership still matches | Respect later administrator/GPO changes; explain divergence rather than overwriting it |
| Repair | Verify files, account rights, ACLs, effective mitigations and journal | Do not reset trust policy or resurrect a consumed step allowance |
| Interrupted transaction | Resume or roll back using explicit durable stages | Never infer completion solely from the presence of an executable |

Rollback here means qualified transaction recovery, not restoration of all
pre-update data. Restored code must admit the current mandatory schemas and
preserve reserved/consumed authority, uncertain outcomes, policy and ownership
history. A source reversion, package rollback, release-download change and recovery
of installed state are separate operations. Follow the
[release-policy compatibility and recovery procedure](release-policy.md#6-mandatory-state-compatibility-and-owned-recovery)
for a higher-version direct correction or any permitted binary fallback. The
existing narrow time-floor supersession contract remains; release recovery
grants no generic floor deletion or budget refund and cannot itself authorize
a clock effect.

The complete package owns UI, helper and both services as one installation. The selected MSIX design must identify a supported lifecycle/recovery mechanism under section 19.4; package transactions and service stops alone do not settle application-owned clock recovery. Elevated lifecycle actions receive validated operation-specific state, not arbitrary user-controlled script paths. Unavailable required rollback/recovery blocks takeover before mutation. Repair invoked by an ordinary user is still a privileged input surface. Removal of an old package during update is not ordinary uninstall and must respect successor ownership. Test failure after every reached stage and after reboot interruption. Retain recovery code and the protected journal until restoration has a durable outcome; secrets are removed according to uninstall policy. The retained MSI design in section 19.3 additionally requires correctly conditioned custom actions with paired rollback. See section 19 and CHECK-13/23. [S27, S57, S59, S60]

Independent removal/Reset with an already-stopped/crashed service and an
outstanding obligation requires a supported independently invocable owner.
Trusted compatible code, protected mandatory data, current operation authority
and invocation must remain usable together until durable settlement; retained
bytes or a journal alone are insufficient. For qualification, establish a pending
inert obligation at removal and observe fresh activation, actual effect and
durable outcome. A clean
earlier STOP, manual laboratory launch or package-absence observation cannot
substitute. The [focused recovery refinement](plans/windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026)
keeps the production retained-package/task composition unselected while
[OD-05 §7.11](nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026)
selects its bounded feasibility direction and Sandbox proof. Separate completed
restoration, a verified retained path and an authorized successor/divergence
disposition. This introduces no new recovery authority or parallel journal.

Automatic fallback to W32Time on NTS outage is excluded. That would change authentication policy and could create simultaneous control. Use holdover and clear failure reporting. A future explicit “release ownership to Windows” action is an elevated transaction with the same cancellation/restoration guarantees.

Quiescence includes previously queued SCM recovery. A pending restart cannot be
cancelled merely by stopping a service. Qualify transactional disabling of the
product-owned services and a protected durable maintenance-startup inhibition;
every boot, manual, SCM-recovery or Restart Manager startup checks maintenance
and current ownership before protected work.
Restore the exact permitted configuration with administrator/GPO/successor guards.
Exercise delayed restart during update, rollback, repair and removal, including
interruption and re-enable. The existing service adapter guide already requires
queued-restart handling; this makes its startup interlock explicit. [S120]

For the retained MSI route, Windows Installer's Restart Manager integration is
another start source, not a separate lifecycle owner. `MSIDISABLERMRESTART` affects
restart only when RM is in use; public MSI input cannot clear the protected guard.
That route qualifies commit/rollback with RM enabled and unavailable. The selected
MSIX route must qualify its actual stop/restart/update sources under the same
maintenance and ownership admission, retaining honest reboot results.
If preshutdown is used, select/query a justified finite per-service cleanup budget
rather than copy an old default. Broker cancellation and mandatory journal work
remain independent of optional cache saves; this orderly path supplies no cleanup
guarantee after abrupt death. See [lifecycle research](plans/windows11-integration.md#4-make-installation-and-service-state-reflect-actual-windows-behavior).

---

## 12. Configuration, persistence and diagnostics

### 12.1 State separation

| State class | Writer | Protection and recovery |
| --- | --- | --- |
| Installed executables/libraries | Elevated installer only | Protected Program Files or MSIX package location; ordinary users/services cannot replace code |
| Bundled leap history and UTC rules | Reviewed complete release | Public immutable data with source/revision/digest bound to package provenance; not optional encrypted cache. Unknown future coverage differs from corrupt package content; update/rollback never resets protected correction continuity (§10.5) |
| Machine security/source policy | Broker after authorized helper request | Protected ProgramData path, strict schema, revision compare-and-swap, atomic durable replacement |
| Broker journal and boot/step state | Broker/installer with explicit ownership | Separate ACL and schema; corruption blocks unsafe writes, not a reset to permissive defaults |
| Authoritative updater metadata trust | Narrow privileged maintenance owner under §19.8 | Protected retained root and protocol-required metadata progress; a per-user check/cache cannot write or reset machine history |
| Installed release identity and updater security floor | Same maintenance owner, with distinct commit rules under §19.8 | Actual reconciled installation, approved recovery eligibility and monotonic security policy remain separate from metadata acceptance and clock authority |
| Current path preference and recovery state | Existing engine scheduler | Bounded RAM under DATA-08/09/10/17; disposable hints, no independent database or authority; §12.1.3 |
| Optional source-quality summaries/history | Existing engine quality/storage owner | Advisory Q/H allocation and format decision remain with the catalogue/statistics plan; never required for live path selection; §12.1.3 |
| Drift/statistical prior | Engine | Bounded validated values; corruption discards optional prior and enters acquisition |
| NTS keys/cookies | Engine association owner | Service-SID ACL plus Windows-protected encryption; version/source/provenance binding; never UI-readable |
| UI preferences | Current user | Per-user storage; cannot affect time policy or authorize operations |
| Diagnostic logs | Each component to its bounded sink | Structured codes, redaction, retention limits, no secret payload dumps |

Use atomic replace with validated staging, appropriate flush behavior and tested crash semantics on the selected filesystem. Guard against reparse points, symlinks/hardlinks, path traversal and time-of-check/time-of-use replacement when privileged code opens files. Prefer fixed installer-owned paths and already-open validated handles over accepting paths from IPC.

Apply this filesystem authority to every reached privileged side effect, including
startup/error reporting, log rotation, product-owned crash records, rollback and
cleanup. Admit the directory before creation and retain verified handle/object
authority before append, truncation, replacement, deletion or permission changes.
Shared logging code or a service-writable location does not establish the elevated
helper's authority over that destination. Failure of the principal operation
grants no path-based logger bypass or weaker fallback. Unsafe or unavailable sinks
follow the existing bounded loss/failure policy without arbitrary privileged
writes or blocking necessary broker cleanup. ST-W03 and
[hardening §9.8](windows-time-development-hardening.md#98-diagnostics-and-shared-adapter-verification)
own the paired failure-side and useful-diagnostics checks.

Windows-managed per-service directories/registry state are optional placement
candidates, initially for disposable or optional state. Their lifetime follows
the service installation: deleting/recreating a service can delete that state,
including during an upgrade that actually performs those operations. Do not move
mandatory clock journals, consumed authority, trusted floors or restoration
evidence there without the existing durable migration/restoration contract.
Documented service-SID write restrictions establish neither all read/owner rights
nor child-object isolation, encryption or secure erasure. The
[service-state comparison](plans/windows11-integration-follow-up.md#3-service-lifecycle-installation-and-com)
leaves current paths and separate state owners unchanged.

Replacement must preserve the intended owner-rights isolation from section 4.1,
not just the visible allow ACEs. The correction journal implements section
10.2.1's reservation/outcome ordering. NTS persistence retains section 7.4's key,
full-authentication and policy ages; the saved floor retains section 8.1's evidence
and supersession history. An authentic record can be semantically wrong; neither
integrity protection nor atomic replacement proves the underlying time evidence.

The preferred optional-secret storage candidate is the VBS/TPM/no-persistent-cache design in section 12.1.2. This 2 November 2026 planning amendment supersedes DPAPI as the first candidate for new NTS/DNS optional persistence; it adopts no automatic DPAPI/software/plaintext fallback. DPAPI remains a comparison mechanism, not a deprecated Windows API. Its account/machine scope still does not establish per-service secrecy or full-memory encryption. Actual identity, key ownership, reboot/profile/upgrade and recovery require qualification. [S28, S123]

A protected file MAC/encryption detects corruption or tampering within its threat model; it does not make an old valid state impossible to restore. VM snapshots, offline disk rollback and a malicious administrator can roll back the authenticated floor. Record that residual risk. Hardware-backed monotonic/rollback protection is a separate scope decision, not a claim supplied by ACLs.

#### 12.1.1 Restoration validity

Before enabling a saved-state class, qualify this matrix at its actual loading
and consuming owners (CHECK-9/11/15/25). A bounded validated drift prior is the
initial warm-start mechanism. Full sample-history persistence is not adopted by
this matrix; it needs a separate continuity contract and evidence. Neither prior
nor cached secrets establish current synchronization or clock-write authority.

| Event | Drift prior / optional history | NTS association |
| --- | --- | --- |
| Same-boot service restart | Revalidate provenance, units, age/uncertainty and clock continuity. Reuse a bounded prior where qualified; same boot alone cannot qualify full history. | Load privately, validate complete state and section 7.4's ages/source/trust binding before publication. |
| Reboot, Fast Startup, suspend/resume | Apply the qualified epoch/power policy; invalidate crossing exchanges and affected coordinates. Retain only an applicable bounded prior. | Recheck elapsed-age basis and current identity/trust; unknown age follows the conservative lifetime policy. Cookies do not make observations fresh. |
| External clock change or VM/hardware change | Invalidate affected histories; reassess oscillator-prior applicability and uncertainty. A restored clock or file is no continuity proof. | Reassess time/trust/age and generation dependencies; a clock change alone neither authenticates nor cryptographically invalidates a key. |
| Source/security configuration change | Revalidate affected source histories and provenance against the new revision. | Enforce source/algorithm/trust invalidation; an old record cannot bypass the new policy. |
| Corrupt, truncated, incompatible or interrupted state | Discard optional prior and reacquire. Mandatory journals/policy retain their fail-closed rules. | No partially usable association; bounded recovery must retain the NTS requirement. |

Record the successful compatible-restart control as well as rejection cases.
Restoration never resets durable correction authority from section 10.2.1.

#### 12.1.2 Protected optional storage and explicit fallback

**Planning amendment, 2 November 2026:** David requested the independently
reviewed design be recorded in architecture and plan before experiments.
The preferred candidate is CNG VBS protection of a storage root-key set, then a
separately qualified TPM root set for fresh optional state, then no
application-managed persistent secret cache where policy permits continuation.
The [protected-storage plan](plans/windows-protected-storage.md) owns staged
work, scoped threats, review dispositions and evidence gates. This direction
does not select exact algorithms, prove Windows compatibility, change a shipped
default or authorize a native experiment.

The [3 November source follow-up](plans/windows-protected-storage-upstream-lessons-2.md)
and [agent task](../tasks/windows-protected-storage.md) make the contracts below
more precise. They refine existing ST-T/CHECK owners; RedirectionGuard,
hardware revocation epochs, attestation and alternative storage formats remain
conditional investigations rather than newly required mechanisms.

This covers optional NTS association persistence and separately future DNS
learning. Broker policy, correction/ownership journals and saved trusted floors
retain sections 8.1/10.2.1/12.1's independent owners and failure rules. Optional
loss never refunds correction authority, clears a floor, relaxes TLS/NTS/DNSSEC
or silently emits plain NTP.

**Protection boundary:** CNG VBS key custody and a custom application VBS enclave
are different choices. The root may remain isolated while returned DEKs, TLS
exporter values and working NTS state occupy ordinary engine memory. TPM key
custody does not put the complete snapshot in TPM memory. Their preference order
is product policy, not a universal strength ranking. This design does not satisfy
full-memory encryption or isolation of every cryptographic operation. A full
enclave must separately cover secret creation, ingress, use and outputs, including
the TLS/NTS path. [S123, S124]

**Custom-enclave planning, 24 November 2026:** the owner requested the
[supporting NTS boundary/feasibility plan](plans/windows-vbs-enclave.md), with the
[existing storage task](../tasks/windows-protected-storage.md#8-custom-enclave-planning--24-november-2026)
as its evidence owner. It proposes fixed association/request/reply operations
and an immediately actionable source-only card. Actual host TLS exporters,
independent change authority, trusted freshness/ingress and the exact enclave
crypto/import/build graph remain gates. Planning changes neither section 14.1's
general threat scope nor elevated administrative recovery, C1's storage design,
product defaults, execution holds or current development order.

##### Policy, readiness and mechanism claims

Keep platform capability, authorized policy, actual root evidence, persistence
readiness, NTS/learning readiness and required process protection independent.
Mechanisms are `VbsKeyProtected`, `TpmKeyProtected` and `NoPersistentCache`;
Unknown/Unavailable/RecoveryRequired/Blocked describe evidence or readiness,
not another crypto backend. Report per store and committed root epoch.

The policy product separates allowed persistence from behavior when unavailable.
Names below specify semantics, not a frozen public API:

| Persistent policy | Unavailable-persistence policy | Required behavior |
| --- | --- | --- |
| PreferVbsAllowTpm | ContinueWithoutRestore | Use fresh qualified TPM state when capability fallback is admitted; otherwise permit fresh nonpersistent operation under unchanged NTS/privacy rules. Live NTS state continues only while ordinary lifetime/current-generation checks admit it. |
| PreferVbsAllowTpm | SuspendSensitiveOwner | Use qualified TPM if permitted and ready; while neither allowed persistent root is ready, suspend affected NTS acquisition/use/publication or optional DNS learning. Resume only with current root/data generation and ordinary admission. |
| VbsOnly | ContinueWithoutRestore | No TPM persistence. Fresh NTS acquisition and still-admissible live associations may operate without an application-managed persistent secret cache. |
| VbsOnly | SuspendSensitiveOwner | Suspend affected NTS acquisition/use/publication or optional learning until qualified VBS persistence is ready; invalidate affected publication generations and source readiness. |
| PersistenceDisabled | ContinueWithoutRestore | Deliberately create no persistent secret snapshot; apply current nonpersistent learning/forget policy. |
| PersistenceDisabled | SuspendSensitiveOwner | Reject this contradictory configuration. |

The recommended optional-cache default is PreferVbsAllowTpm +
ContinueWithoutRestore; product-default adoption remains a policy decision.
The table governs initial admission, restart and live failure. Ordinary DNS
answering/validation and ownership-aware cleanup do not depend on learning
persistence. Failed required process protection independently blocks normal
affected role work, even when a storage backend works.

`NoPersistentCache` explicitly encodes **no expected provider root and no secret
snapshot**, retaining necessary protected nonsecret lifecycle, retirement and
privacy metadata. Deliberate absence is not missing-key recovery. It promises no
NevroTick-created secret restart cache, not absence of pagefile, dump, hibernation,
provider-cache or backup exposure. Checked VirtualLock/wiping covers only
qualified owned allocations/copies. Pagefile-backed memory is not a durable
vault. Hello may support a separately authorized interactive operation, but is
not an unattended-service dependency or substitute for admin authority.

##### Ownership and generations

Preserve the topology and narrow `windows-platform` adapters. Add no generic
sign/decrypt service, permissive launcher, raw-key IPC or secrets in the broker.

| Owner | Bounded responsibility |
| --- | --- |
| Installer / elevated lifecycle owner | Protected installation and actual service identity, fixed namespaces/owners, allowed policy and specific Provisioning or Recovery transaction. |
| Sensitive-state owner: engine; separately selected future DNS owner | Provider operations under its final token, service-isolated root catalogue, bounded transition intent, DEKs and snapshots. |
| Broker | Existing policy/correction/lifecycle authority; only a fixed public provisioning acknowledgement if required by that transaction, never arbitrary key operations. |
| UI | Redacted current status and notice acknowledgement; no provider/provisioning/policy authority. |

The installation witness distinguishes Provisioning(transaction), Initialized
and authorized Recovery(transaction). After matching initial catalogue commit,
the lifecycle owner durably consumes initial authorization. An interrupted
acknowledgement reconciles that same transaction. Missing expected catalogue/key
in an initialized installation is recovery, not a new installation. Missing
optional association snapshot can be normal.

The catalogue binds installation/store/purpose, exact provider/key identities,
generated/imported origin, admitted public fingerprints, use/export policy,
cross-boot lifetime, root epoch, policy/privacy revision and active/prepared/
retired disposition. Untrusted headers, arbitrary enumeration or successful open
by name are not origin evidence. The catalogue is within its owner's trust
boundary; moving an engine report into broker storage does not attest it.

Separate **root epochs**, **association/data epochs** and **snapshot sequences**.
Routine KE refresh/save uses the current admitted root and specified fresh-DEK/
nonce handling, without another root rotation or elevation. Prior authorized
policy can permit bounded fallback/return without prompting an administrator
on every restart.

##### Record protection and exact committed save

The construction to qualify uses separate provider-held nonexportable wrapping
and record-signing private keys per root set, plus admitted AEAD and random DEKs.
Both roots qualify before publication; partial/mixed-mode sets cannot receive a
single stronger label. Freeze algorithms, sizes, padding, digest/signature
encoding, RNG/nonce limits, exact bytes and bounds before implementation. No
provider or dependency graph is admitted here.

Sign the complete unambiguous envelope: domain/version, installation/store/
purpose, root/data/privacy/policy identities, snapshot sequence, algorithms,
wrapped DEK, nonce, ciphertext and tag. The verification key comes from the
admitted root identity outside that envelope. Public wrapping plus AEAD does not
authenticate the writer: an attacker can choose a DEK and construct a valid
substitute. More attacker-supplied AAD does not fix it. A smaller independent
authentication construction may be evaluated against the same anchored-writer
property; it cannot be silently substituted.

Bound framing/allocation before expensive work; admit fixed references;
authenticate the envelope before unwrap; verify AEAD; construct strict bounded
typed state; then enforce section 7.4/12.1.1's current semantic/age/policy checks
before one current-generation publication. Never restore outstanding exchanges.

The file owner must admit store-directory authority and a bounded relative
namespace before save/restore operations. Validate the actual opened object's
identity, type and applicable owner/link/reparse policy before truncation or
other destructive effects. Retained directory handles and no-follow relative
opens are implementation candidates, not proof that every rename/replace path
is safe. Qualify initial root admission, replacement and release for legitimate
installer lifecycle together. [Directory-adapter source lessons](plans/windows-protected-storage-upstream-lessons-2.md#3-borrow-directory-authority-and-delayed-destruction-from-cap-std)
select no filesystem dependency.

Specify fresh data-key handling for independent snapshot attempts and the
nonce/RNG failure contract. Crash/retry/concurrency/restored counters cannot cause
forbidden reuse; entropy failure blocks persistence. Do not derive storage keys
from traffic keys or reuse protocol nonces.

Catalogue commit binds authenticated snapshot identity and sequence to a
cryptographic digest of the **exact committed envelope**, or explicit empty
store. Routine saves use the same binding. Another valid signed snapshot under
the same root/data epoch is not interchangeable with that save. This protects
selective record replacement only while the catalogue is trustworthy; it is
not a hardware rollback counter.

##### Commit, fallback and recovery

One owner serializes transitions and retains real native-job custody. The
proposed finite inventory is one active root set, one prepared set and at most
one attributable retired set awaiting cleanup, with bounded snapshot slots.
Exhausted retirement capacity stops new persistence transitions instead of
accumulating roots. Exact resource budgets remain qualification inputs.

Prepare authorized intent and fresh keys without overwrite; apply and verify
the supported creation/finalization/descriptor sequence; prepare a private
bounded snapshot or explicit empty store; durably publish the catalogue
reference; then retire old objects and acknowledge completion. Empty initialized
state can make persistence ready before initial KE, avoiding a strict-mode
cold-start cycle. UI mode follows committed state, not key creation. Provider
keys, snapshots and catalogue are separate OS objects: exact flush/replace/
reconciliation semantics remain unproven.

Prepared uncommitted keys/snapshots never become current through enumeration.
After commit old generations stay retired even if they decrypt. Missing/corrupt/
conflicting authoritative metadata blocks restoration and follows explicit
recovery. Late native results retain permits/handles/buffer custody until actual
completion but cannot publish after root/policy/privacy invalidation.

Private mutation/commit results distinguish **definitely not applied**, **committed
with an attributable receipt**, and **outcome requiring reconciliation**. Keep
this separate from the affected transaction/owner's usability: ready, partially
modified or poisoned, recovery-required, and closed. These names describe
semantics, not a frozen public enum. An error after possible durable publication
does not prove rollback or authorize another root set, generation reuse, a
destructive retry or refunded authority. Reconcile the same operation identity
against admitted catalogue/epoch/exact-content evidence. A rejected poisoned
transaction and an uncertain commit have different recovery contracts; do not
poison the entire store merely because one validly rejected operation failed.
Only a demonstrated valid rollback or successful reconciliation may restore the
affected owner's permitted operations. Native permits, handles and sensitive
buffers remain owned through this recovery until actual completion. The
[transaction and durability lessons](plans/windows-protected-storage-upstream-lessons-2.md#4-an-error-is-not-always-evidence-that-nothing-happened)
refine ST-T06/07/10/16/17 without changing mandatory-state ownership.

If `ReplaceFileW` is selected, classify its documented partial failures before
retry or cleanup: `FALSE` does not establish an unchanged namespace, object or
metadata. Retain attributable recovery material, validate resulting identities,
content and owner/DACLs, and qualify the actual flush sequence; its unsupported
write-through flag supplies no durability. The [failure-state matrix](plans/windows11-integration-follow-up.md#4-diagnostics-replacement-and-protected-storage)
concretizes this outcome model without selecting a new commit protocol.

| Condition | Permitted outcome |
| --- | --- |
| Authorized fresh optional epoch; qualified VBS capability unavailable/off/unsupported | Evaluate only policy-allowed TPM or NoPersistentCache under an admitted required process profile. |
| Existing VBS state unavailable | Do not decrypt/relabel it as TPM. If permitted, commit distinct fresh optional state: fresh admissible NTS-KE or empty DNS learning. |
| Access denied; missing expected key; wrong provider/identity; invalid signature/tag/schema/generation | RecoveryRequired, not capability downgrade. Policy may permit fresh volatile acquisition or explicit same-protection optional reset; never silently alter policy or overwrite the expected key. |
| Slow native operation, resource or I/O failure | Stop new affected publication, retain actual custody and bounded same-generation recovery; no backend hopping per operation. |
| VBS returns | Controlled new root/data epoch; prefer fresh NTS secrets and rebuilt DNS learning. No retired-state resurrection or claim that rewrapping erases earlier exposure. |
| Mandatory journal/policy/floor continuity unavailable | Existing class-specific refusal/recovery; no new correction allowance. |

Keep no weaker second wrap of the same secret as automatic fallback. Retention
defaults to bounded transition need, not a forensic archive. DNS forget/exclusion/
persistence-off barriers invalidate active/prepared/retired/inaccessible snapshots,
readers and late results before the declared acknowledgement. Returning VBS
cannot restore forgotten history; deletion failures/remnants are reported honestly.

Creation claiming VBS uses REQUIRE, not PREFER. Provider-wide implementation
flags, OS configuration and the provider name are not per-key evidence;
Microsoft's VBS example uses its Software KSP. OpenKey has no documented
REQUIRE_VBS reopen flag. Qualify actual key origin/identity/reopen evidence or
report Unknown/RecoveryRequired. Use a finite API-and-phase map: unavailable
creation, name collision, missing expected key, invalid flags, silent-context
failure and unknown errors have different outcomes. Unknown errors authorize
no flag stripping, weaker provider, service prompt or broader rights. [S123]

That map covers each actual native call's documented flags, key policy, account
and session. Silent opening alone does not qualify later private use; an
interactive refusal cannot trigger a retry that permits UI. Cap native-property
allocations, validate advertised and returned lengths plus version/flags,
decode fields safely and preserve absent/unsupported/denied/unknown outcomes.
For the frozen suite, check exact returned lengths and independent known-answer
or interoperability fixtures as well as roundtrips. Shared defaults on both
sides can hide a wrong parameter. [CNG source lessons](plans/windows-protected-storage-upstream-lessons-2.md#6-cng-admission-per-call-silence-real-lengths-and-explicit-parameters)
do not select ECIES, a KDF, new provider or dependency.

VBS-specific `NCryptCreateClaim`/`NCryptVerifyClaim` extensions are a conditional
lead for this actual-key evidence gap. Their prerelease status, supported row,
trusted origin, exact subject, freshness, accepted flags/debug/version and update
behavior require investigation. Attestation-key/hash/padding prerequisites do not
authorize adding an attestation role to wrapping/signing roots or provisioning
another root. Successful verification alone establishes no accepted protection
label, cross-boot origin or rollback resistance. The [claim research](plans/windows11-integration-follow-up.md#6-conditional-mechanisms)
retains Unknown/RecoveryRequired where evidence is absent.

##### Process compatibility, UI and residuals

Section 15.4 remains independently binding. No ACG opt-out/remote downgrade,
disable-load-reenable, relaxed signer policy, extra privilege or machine-wide
policy change is a compatibility fix. Qualify actual create/open/wrap/sign/
unprotect/retire paths under final SCM identity, package/import graph, effective
ACG/CFG/StrictCFG/CET/CIG/image/Win32k/child profile, and no-login, wrong-date/
offline startup. Timeouts are not cancellation; heed NCrypt's service-start
deadlock caveat. No per-packet TPM operation or protection probe is required.

A full enclave has separate supported-build, ABI/runtime/import, production
signing, debug and strict-memory gates. Microsoft requires CFG for enclave DLLs;
neither blanket conflict nor complete host-profile compatibility follows.
The current Microsoft runtime row is Windows 11 build **26100.2314+** or
**Windows Server 2025+**, with **VBS/HVCI** enabled;
development-tool/SDK requirements and production enclave-signing eligibility are
separate. These are full-enclave requirements, not CNG VBS-root eligibility or a
requirement to install development tools on users' machines. Ordinary release
signing does not prove enclave admission. [S123, S124]
The [current integration review](plans/windows11-integration.md#9-conditional-mechanisms-worth-understanding)
refines this conditional row without lifting the storage experiment pause.
The [24 November admission table](plans/windows-vbs-enclave.md#5-platform-build-and-signing-admission)
records the dated source/SDK successor, exact two-family/build/signing gates and
pre-handler resource-admission issue; no native or dependency qualification follows.

Future D2 status carries bounded store/instance/sequence/policy/root/data
identity, actual mechanism/evidence, readiness, reason and freshness.
Distinguish historical successful storage, current availability, NTS
authentication, source agreement and clock readiness. Stale/disconnected/
incoherent status is Unknown. Exclude key/container names and raw secrets.

Show persistent fallback/recovery status and a meaningful notification on the
**first subsequent authenticated UI connection**, including after unattended
boot. Deduplicate by state/epoch/reason; acknowledging never changes policy or
hides current status. Say keys use VBS/TPM while working data remains in service
memory, or NevroTick creates no secret restart cache. Do not infer deliberate
user disabling from unavailability. UI-M0/D1–D3 boundaries remain unchanged.

A nonexportable root does not stop its compromised authorized consumer.
ACL-only catalogues/witnesses do not defeat **selective offline anchor replacement**,
even without full VM rollback. Signatures, sealing and sequences inside
rollbackable files do not establish independent freshness, correct UTC or
whole-environment rollback resistance. Live host plaintext, platform compromise
and remnants remain limits, not accepted risk or completed ASVS controls.
The plan maps these obligations to existing BND/THR/CHECK and DNS-C owners;
source review establishes no native pass.


#### 12.1.3 Network state reuses existing storage owners

**5 November 2026 reconciliation:** the owner requested reuse of the repository's
cache/database design. The [DATA inventory and allocation](plans/server-catalogue-and-statistics-draft.md#5-proposed-storage-allocation),
[storage tables](plans/server-catalogue-storage-tables.md),
[catalogue/statistics task](../tasks/server-catalogue-and-statistics.md) and
[protected-storage task](../tasks/windows-protected-storage.md) retain their
owners and staged decisions. The network refinement adds no `network-cache`
file, new database, storage daemon, generic cache framework or selected backend.
These are design contracts; the current loopback transport pilot implements
neither learned routing nor Q/H or a production secret store.

| Information | Reused owner and placement | Admission and lifecycle |
| --- | --- | --- |
| Authorized interface/family/proxy/resolver profile | DATA-06; existing broker/helper machine-policy JSON in the protected ProgramData namespace | One schema/revision and shared checked construction. Engine receives its admitted projection. Invalid mandatory policy cannot reset to Direct/Automatic; effective activation is separately acknowledged under §7.3. Exact filename/schema bounds remain with the policy owner. |
| Current endpoint and network context | DATA-08/09; existing resolver/network/association owners in bounded RAM | Reference admitted resolver results and existing network, policy, association and clock generations. Do not mirror an answer cache or invent a parallel generation for the same authority. Stable adapter identity is policy; live indices/source addresses are current observations. |
| Successful-path ordering, failure penalty and recovery deadline | DATA-17; the existing scheduler's bounded RAM state | Use DATA-10 stage outcomes. Initial service restart discards these hints and reacquires within existing guards. A hit, inspection, export or restored descriptive row is not a new network success. Eviction cannot clear mandatory restrictions, active retry/rate guards or consumed authority. |
| Attempt facts and optional explanations | DATA-10/16/17/19/20; live counters plus the existing Q writer if separately enabled | One terminal/stage identity feeds both path state and bounded aggregation. Local exclusions, not-run stages, local resource loss and real transport failures remain distinct. Each admitted retry has its own attempt identity; repeated processing of the same outcome cannot count it twice. Optional history backpressure cannot block acquisition or manufacture a peer failure. |
| Durable path summaries or later restart hints | Optional Q under the existing catalogue/statistics task; H only for separately justified detail | [OD-04 §6.7](nevrotick-owner-decisions.md#67-sqlite-advisory-statistics--29-november-2026) selects SQLite typed rows; Q0 now qualifies that backend and Q-J is historical/reference material. One serialized engine writer atomically commits related summaries, contexts, coverage and commit identities using parameter-bound SQL, schema constraints and validated domain values. Exact schema/build/settings remain open. Cycle-completion batching follows OD-04 §6.7.4 below; it adds no per-packet raw archive or second file family. Loading Q is outside timing-critical work; absent/corrupt Q leaves ordinary bounded acquisition available. A future hint loader must re-admit current policy/destination/context and qualified age; process-local monotonic deadlines are not portable across restart. Unqualified old penalties cannot exclude current candidates. |
| NTS secrets and authentication ages | DATA-22; existing private association RAM and separately qualified optional protected snapshot | Keep the complete association/lifetime/current-trust contract. Path history stores only nonsecret references; it neither duplicates cookies/keys nor refreshes their ages. |
| Conditional proxy credentials | Existing engine secret-storage manager, with an explicitly frozen purpose/allowlist and credential revision before support | Reuse §12.1.2's provider, namespace, exact-envelope, outcome and lifecycle contracts where applicable; do not put credentials in NTS/DNS payloads or automatically share their keys/epochs. ST-W01 must freeze the separate purpose, authorized input/readers and binding to the admitted proxy identity/endpoint and authentication/channel profile. The current NTS/DNS optional-state matrix alone does not qualify a persistent proxy credential or credential-free restart. |
| DNS, UI and mandatory safety state | Existing independent DNS, U and E owners | Future DNS learning/privacy epochs are not time-source Q. UI receives redacted requested/effective projections, never database access. Broker journals, trusted floors, restrictions and clock recovery retain their independent failure and durability rules. |

**Schema planning follow-up, 29 November 2026:** the
[SQLite Q schema candidate](plans/statistics-sqlite-schema.md) refines these owners
into bounded tables, keys/units, cohort coverage, per-metric compatibility,
query projections, commit/frontier, retirement and upgrade contracts. The
[existing task §12](../tasks/server-catalogue-and-statistics.md#12-sqlite-schema-preparation--29-november-2026)
owns the physical DDL/fixture and remaining qualification. It is a proposed schema,
not a new authority, production retention/quality policy or implemented consumer.

**Protection follow-up, 29 November 2026:**
[OD-04 §6.7.3](nevrotick-owner-decisions.md#673-statistics-protection--29-november-2026)
accepts complete-family service ownership/access isolation, verified SQLite and
typed-data admission, advisory-only use and bounded unavailable/recovery behavior.
[Draft §5.6](plans/server-catalogue-and-statistics-draft.md#56-how-can-unauthorized-sqlite-changes-be-prevented)
and [task §13](../tasks/server-catalogue-and-statistics.md#13-statistics-protection-preparation--29-november-2026)
own the detailed controls, including shared-account owner rights and newly created
sidecars. SQLCipher remains a separately evaluated graph/key/temp-file profile;
neither page authentication nor root-key isolation proves fresh or honest history.
Existing E, NTS/DNS purposes, VBS/TPM qualification and §4.1's actual-token/service
topology requirements remain. No production encryption dependency or native pass
is adopted by this protection direction.

**Statistics cadence, 30 November 2026:** [OD-04 §6.7.4](nevrotick-owner-decisions.md#674-statistics-follow-synchronization-cycles--30-november-2026)
requires per-cycle updates under the existing effective GUI synchronization policy.
Collect in bounded RAM; on an actual scheduled/manual/recovery round's terminal
outcome, send one bounded changed-state batch to the existing writer, including
unsuccessful outcomes. No independent five-minute timer or whole-database dump is
selected. [Schema §4.1](plans/statistics-sqlite-schema.md#41-cycle-driven-updates-and-persistence--30-november-2026)
and [task §14](../tasks/server-catalogue-and-statistics.md#14-cycle-driven-statistics-preparation--30-november-2026)
own the cadence/failure controls. Aggregation windows, maintenance/checkpoints and
mandatory-state durability retain their distinct contracts.

**Statistics review refinement, 30 November 2026:** the same schema/task owners
must route a distinct admitted late assessment through a bounded event-driven
handoff when it is not already in a pending round-completion batch, even if no
next round occurs. Preserve original fact/cohort identities and the bounded
later-fact window; this is no synthetic round or permission to reopen sealed
history. Health queries select the newest comparable original attempt cohort,
including unsuccessful cohorts, rather than the last-mutated database row.
Original evidence age, history segment and persistence revision remain distinct;
unknown cross-segment chronology stays explicit. [Schema §§4.1/6](plans/statistics-sqlite-schema.md#41-cycle-driven-updates-and-persistence--30-november-2026)
and [task §15](../tasks/server-catalogue-and-statistics.md#15-independent-statistics-review-closeout--30-november-2026)
own the paired controls. SQLite calls use one serialized blocking owner outside
the async scheduler, with bounded read/write/maintenance service and §17.1's
actual-completion/resource rules. Interruption is not proof of completed I/O;
handled Q failure and process-fatal engine recovery retain their different scopes.

The scheduler updates admitted live state without awaiting a database, snapshot,
compression or diagnostic write. Only a bounded handoff feeds optional Q/H; its
producer-incarnation/attempt/stage identity makes duplicate processing harmless
and reports gaps explicitly. One observation remains one fact across RAM and Q.
Share compatible immutable IDs/records, not secret payloads or authority-bearing
objects across owners. No future system-wide DNS service is required to implement
the direct NTP/NTS path.

Freeze total RAM bytes, live/retired path and context counts, queued handoffs,
reader-held copies, outstanding native work and maintenance/reprobe work before
dependent implementation. Count all families/stages/proxies against the existing
source and aggregate budgets; 16 active sources alone does not bound this product
of contexts. If Q is later enabled, its rows, dictionaries, sidecars, staging and
migration consume the workload-derived hard complete Q-family ceiling `B_Q`
selected by [OD-04 §6.7.1](nevrotick-owner-decisions.md#671-statistics-size-and-automatic-cleanup--29-november-2026);
there is no extra allowance per cache or generation. Reserve transaction, cleanup
and recovery capacity inside that limit and enforce growth admission across every
Q-owned file class. Retire oldest eligible committed statistics in bounded batches,
preserving coverage, referenced contexts and replay rules; reuse freed pages rather
than requiring file shrink after every deletion. Failed cleanup pauses optional Q
writes with explicit gaps, while ordinary acquisition and mandatory state continue.
The former 32 MiB disk example is superseded; §17's RAM targets are separate.
Reuse DATA-20 accounting; clearing or evicting advisory state never replenishes
independent retry/security budgets. Freeze a useful bounded recovery control beside every
exhaustion/unknown-continuity refusal.

Clear-history and restart affect only their declared optional classes. Delayed
writers/readers cannot republish retired history as current after a reset or
policy change. Preserve explicit unavailable coverage and current generation
checks; do not reset policy, credential references, NTS full-authentication age,
DNS privacy barriers, mandatory conflict state or broker authority. Runtime
implementation, exact SQLite schema/settings, Q retention and enforcement of
its selected size/cleanup contract, protected-storage qualification and native profile cutover remain separate pending work in their
existing tasks.

#### 12.1.4 Mandatory-state lifetime and bounded recovery

**Direction accepted — 29 November 2026:** [OD-04 §6.6](nevrotick-owner-decisions.md#66-bounded-mandatory-state-and-broker-ledger-proof--29-november-2026)
selects bounded mandatory state under the existing owners. Preserve strict JSON
machine-policy/broker-journal boundaries and the other owners' encoding decisions.
Retain necessary current authority, protocol-required history, spent allowances,
replay refusal and pending or uncertain operations. Completed detail may retire
only when retained records preserve those meanings and recovery obligations;
a particular snapshot/checkpoint algorithm is not selected.

**Closure requirement, 26 November 2026:** S3.3 and each existing mandatory-state
writer must freeze the physical lifetime contract before its first production
write. This refines §§10.2.1/12.1 and [release §6](release-policy.md#6-mandatory-state-compatibility-and-owned-recovery),
not the optional Q/H cache policy. The broker owns clock reservations/outcomes;
the lifecycle owner owns maintenance/restoration; the authorized policy and
time-floor owners retain their revisions/provenance; the narrow maintenance
owner owns §19.8 updater trust, installed identity and security-floor transitions.
ST-W03 supplies filesystem/object evidence without acquiring those policy roles.

For each class, the existing schema/transition record must state:

| Required field | Closure obligation |
| --- | --- |
| Representation and custody | Version, units, identity/revision/epoch, canonical writer, protected location/object ownership, lock scope, admitted readers and mandatory validation before use. Retain the selected strict versioned UTF-8 JSON machine-policy and broker-journal boundaries; other existing encodings keep their own decisions. |
| Finite allocation | Maximum record/count/byte and recovery-work bounds, with aggregate peak disk/RAM including staging, replacement, migration, concurrent readers and interrupted generations. A per-record cap alone does not bound the installation. Values remain decisions for the owning profile. |
| Retained authority | Identify live/unresolved reservations, spent-authority summaries, replay-prevention state, required floors/evidence, source restrictions and pending restoration. Specify what terminal history may retire and why its removal cannot restore authority or erase an obligation. Age, optional-history deletion and a new executable alone are no clearance. |
| Commit and recovery | Write/flush/publication/acknowledgement order, serialization, old/new reader behavior, interruption reconciliation and current-authority checks. A checkpoint or compaction, if selected, must preserve the same semantic state and replay refusal across its own crash windows. |
| Saturation | Admit new protected work only with an evidenced capacity/recovery allowance for its owned settlement; this cannot guarantee against external disk exhaustion. Define admission refusal and bounded diagnostics. Full storage cannot silently delete unresolved effects, reset a floor/budget or convert unknown to success. Preserve the existing obligations and recovery path; recovery itself has finite work and an observable blocked/retry/authorized-remedy state. |
| Continuity and retirement | Bind supported restart/boot/power/VM transitions to §§7.3/10.3, and repair/Reset/reinstall/version changes to §11.2. Define full decommission and later reenrollment separately. Retire the last required record or recovery code only after durable settlement or a qualified current transfer. |

Qualify useful compatible commit, restart and permitted terminal retirement
beside disk-full, interrupted write/flush/replacement or compaction, duplicate
old operation, concurrent/stale writer, incompatible/bad-writer schema and
unknown-epoch cases. Observe bounded restoration work and actual current
authority at the receiving owner; retaining bytes alone does not prove them.
If a summary replaces detailed history, independently challenge that summary
with an old request and unresolved original operation. Preserve a usable current
operation after qualified recovery. These are ordinary implementation/native
checks under CHECK-9/10/12/13/15/25/27, not pre-V1 formal-proof work.

The accepted [first S3.3 proof](../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026)
uses one broker reservation/effect/outcome/acknowledgement lifecycle with a
simulated clock effect. Section 10.2.1's charged-unknown and current-authority
rules remain; there is no transaction shared with a Windows clock or SCM action.
A useful operation and compatible restart/recovery must survive the paired
interruption, replay, stale-writer, capacity and lawful-retirement controls.
Its result proves only its declared source/host persistence model. Native
filesystem durability, real clock effects and item 5's independently usable
W32Time recovery keep their existing qualification owners.

The [S3.3 task](../tasks/development-backlog.md#p3-service-boundary)
and [Windows closure inventory](../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026)
own the next schema/transition and physical-evidence handoffs. The
[mandatory-state table](plans/server-catalogue-storage-tables.md#4-table-c--mandatory-state-diagnostics-and-other-owners)
keeps caps explicitly open until that profile exists. This requirement selects
no new database, checkpoint algorithm, boot API or hardware rollback guarantee;
it does not resolve §19.8.4's separate surviving-invocation gate.

### 12.2 Configuration semantics

Use a versioned strict schema with explicit defaults and validation before activation. Reject duplicate/unknown security-critical keys, invalid integers, NaN/infinite values, ambiguous units, excessive source counts and conflicting profiles. Display-only preferences may use separately defined compatibility behavior.

Validate source identity, endpoint and independence-group references. Preserve order only where it has meaning; do not accidentally make list order a security priority. A policy update publishes one immutable revision to broker and engine; late requests under the old revision cannot change the current clock.

Distinguish a proven **not-committed rejection** from a committed revision and an
**indeterminate commit/activation outcome**. Invalid input, stale revision,
cancelled authorization and a persistence refusal known to precede commit leave
the prior policy active. A lost acknowledgement, uncertain commit or failure
after commit does not establish rollback. Reconcile the operation and revision
through the existing policy owner before retrying or admitting affected work;
do not silently resume the old route. Report the known saved revision separately
from effective acquisition and its applying/blocked/unknown state under §7.3.
Successful policy persistence is not an atomic transaction with native I/O
retirement and cannot recall already submitted traffic. No second policy store
or UI-owned recovery authority is introduced.

No external config `include`, environment-variable expansion, command substitution, arbitrary executable hooks or dynamically loaded plugins are needed. Import/export, if added, uses the same bounded schema and authority path; importing a file does not grant its author administrator rights.

For services, record deployment process arguments, transient SCM per-start
arguments and protected durable machine policy as separate inputs. Establish the
selected wrapper's actual callback bounds/encoding and distinguish native
metadata from product options. Give extra per-start options an explicit
unsupported/ignored, rejected or bounded admitted disposition; never silently
merge them into an effect-capable console parser. Neither argument channel may
replace protected role, policy, endpoint, state-root, maintenance or clock-owner
authority. Ordinary recovery cannot depend on a vanished prior start option.

Inventory actual service/dependency environment and profile inputs affecting
those authorities, trust/provider configuration or diagnostics. Admit or disable
authority-relevant overrides explicitly; lookup failure cannot silently redirect
into foreign/user-writable storage. Qualify the real account before login and
across missing/inaccessible/redirected paths. An OS temporary-path string proves
neither private storage nor object identity; retain SEC-A02's live spill and
creation-time-rights checks. Do not erase the environment indiscriminately,
assume services never have profiles or infer ordinary caller control of SCM's
environment. [Source and owner map](plans/windows11-integration-follow-up.md#additional-service-practices--7-november-2026).

### 12.3 Logging and support

This is the canonical shared diagnostics contract, approved for planning on
29 October 2026, with the requested importance bands and delivery handoff refined
on 17 November 2026. The existing service fixture and Engine console diagnostics
are partial implementations; they do not establish the production logger below.
The [production event logger plan](../tasks/windows11-integration.md#43511-production-event-logger-plan--17-november-2026)
owns staged delivery under W11-W08 and the existing component owners. `tracing`
remains the candidate facade, with a qualified minimal subscriber/sink composition
from section 18.6. This amendment selects no dependency version or native API. [S74]

#### 12.3.1 Ownership, records and status

The shared `diagnostics` module owns stable event IDs, versioned field meanings, typed allowlisted fields, privacy policy, finite verbosity profiles, limits and sink interfaces. Each executable initializes one process-owned subscriber/composition and its bounded sinks. Libraries emit events or return typed errors; they do not replace the process subscriber. There is no logger daemon and no forwarding of complete engine logs through the privileged broker. Windows sinks belong in the platform adapters described in section 3.4. [S74]

Record service lifecycle, policy revision changes, authorization denials, source state transitions, bootstrap entry/exit, step/slew decisions, ownership conflicts, recovery outcomes and diagnostic-session changes. Coalesce routine repeated decisions instead of recording every packet/poll. Include event code/version, component and process-instance discriminator, sequence within that instance, relevant policy/clock generation, operation/request correlation and UTC with its time-quality label. Monotonic ordering remains meaningful across wall-clock repair; separate process sequences do not imply a global total order or correct UTC.

Freeze those producer facts and any admitted diagnostic-session provenance before
asynchronous handoff; preserve explicit unavailable states through consumption.
A delayed writer's native timestamp, thread or ambient activity has a separate
meaning and cannot replace the producer's instance, sequence, observed UTC/quality,
generation or operation correlation. A selected native activity mapping needs
explicit ownership; this does not require a second correlation system.

Leap diagnostics add bounded policy-revision, coverage/regime, source-claim
conflict, guard/reacquisition and native-knowledge qualifiers (§10.5). A silent
LI=0 source is not an error. Coalesce stale-calendar notices; do not emit recurring
expiry errors once the independently covered continuous-UTC rule applies.

Log a failure at its decision owner with the useful outcome; lower layers propagate typed errors rather than repeatedly logging and returning the same failure. UI synchronization/authorization state comes from coherent authoritative snapshots and acknowledgements, never parsing log text. Diagnostic events and session state are neither the durable correction journal nor proof of caller identity, clock ownership or UTC.

#### 12.3.2 Levels and required events

| Level/profile | Intended use | Production rule |
| --- | --- | --- |
| `ERROR` | A requested operation failed or a component cannot perform required work | Bounded actionable code and permitted context; no raw error-chain dump |
| `WARN` | Degradation, suspicious rejection or repeated recoverable trouble | Coalesce repetition with first cause and counters |
| `INFO` | Lifecycle and meaningful state/policy/correction transitions | Normal application threshold; no routine packet-by-packet output |
| `DEBUG` | Additional bounded decision context for troubleshooting | Temporary scoped session with finite elapsed duration and resource caps |
| `TRACE` | Detailed controlled developer/qualification observations | No unrestricted production UI switch; same secret prohibition and finite test budget |

**Operational importance — 17 November 2026 owner request.** The planned shared
event schema also carries one closed importance band: `Critical`, `High`,
`Medium` (the requested mid importance), `Low` or `Info`. This is independent of
technical level and required-event routing. `DEBUG`/`TRACE` describe additional
detail; they are not substitutes for low/medium importance.

| Importance | Classification criterion | Example requiring the stated context |
| --- | --- | --- |
| `Critical` | Observed failure threatens clock safety, ownership or necessary recovery; immediate attention | Required restoration failed, or unresolved ownership prevents safe cleanup |
| `High` | Significant security or required-service failure needs attention | Required service startup is refused, or sustained authentication failure prevents required operation |
| `Medium` | Persistent degradation needs investigation without evidence of the critical condition above | Sustained insufficient source availability or agreement |
| `Low` | Isolated recoverable condition with limited observed impact | One transient source failure while sufficient healthy sources remain |
| `Info` | Expected meaningful operational transition | Acknowledged start/stop, policy revision change or diagnostic-session expiry |

Freeze each event's ID/version, producer decision, outcome, technical level,
importance, required route and permitted fields in the shared catalogue before
wiring that emitter. Use closed descriptors/checked typed variants; arbitrary
caller text, dependency severity, remote input or translated wording cannot pick
the classification. Context-dependent bands need explicit outcome variants or
checked context at the decision owner. An isolated hostile packet is not proof
of compromise; retries do not become separate incidents merely to raise urgency.

Keep native Event Log level/keyword mapping explicit at the Windows adapter;
do not reuse Rust discriminants, fixture byte codes or importance ordinals as
native values. Preserve importance in selected outputs and UI filters without
changing the underlying outcome or losing required-event attempts. Importance
alone grants no notification, diagnostic-session, policy or clock authority;
[W11-W09](../tasks/windows11-integration.md#w11-w09-add-truthful-native-notifications-at-the-deferred-ui-stage)
owns the separate incident eligibility and presentation handoff, including every
emergency's explicit route/disposition under §12.3.6;
W11-W08 owns event recording. Band names and these contracts are planned behavior,
not implemented coverage.

Admitted dependency messages default to `WARN` or a stricter threshold. Admission reviews their actual fields and error paths; a high severity does not make arbitrary dependency output safe. Map unsafe library errors to product codes. Production profiles are typed finite choices, not user-supplied filter strings, regular expressions, module targets or `RUST_LOG`/other environment directives.

Required security/operational records have a separate routing policy, independent of optional diagnostic verbosity. Lowering an optional sink's threshold cannot suppress a required lifecycle, authorization or policy event, even when its honest severity is `INFO`. With `tracing-subscriber`, qualify per-sink filters and the complete callsite/global-filter path; a global filter must not discard a record before its required sink can see it. Compile-time maximum-level features must retain required events and the promised production `DEBUG` capability: runtime reload cannot restore removed instrumentation. Inspect any `log` compatibility bridge for duplicate or unreviewed output. [S105]

Required routing means an attempt under the specified bounded policy, not guaranteed delivery through full disks, unavailable channels or a compromised producer. Qualify loss/retention and producer identity separately; do not relabel every required event as `ERROR` or claim an immutable audit trail.

#### 12.3.3 Authorized temporary troubleshooting

An ordinary user may change diagnostics for that user's own UI process. Service collection is machine-wide: starting, changing or stopping a service diagnostic session uses the existing administrative helper/broker authorization path, with current authorization and independently checked command rights. Status-read or ordinary refresh permission grants no service-verbosity rights. This refinement adds no generic service-control operation.

The broker owns ephemeral service-session control. Admit only a predefined profile, allowlisted component scope, requested finite duration, request ID and expected diagnostic revision; choose sink paths and hard ceilings locally. Bind activation/stop to a unique session, exact target process instance and authorization revision. Each target enforces its own finite limits and acknowledges the effective profile/session. Publish per-component pending/active/failed/expired outcomes; partial activation must not appear as global success. Duplicate requests do not extend collection, and a late stop/reply for an earlier session cannot alter its successor. After acknowledged admission, normal UI/helper disconnection neither ends nor renews the finite broker-owned session; the elevated helper exits normally.

Expire collection on manual stop, duration/size limit, observed product-authorization revocation, loss of the authenticated broker-to-target service control connection or target restart; default startup is the normal profile. The broker's own collection follows its process lifetime; broker restart invalidates all earlier service diagnostic sessions. This is independent of the short-lived helper/UI request connection. Windows account/group revocation retains section 5.1/THR-22's limits. Measure duration on a qualified elapsed-time basis that includes suspend, never corrected UTC. On resume or elapsed-clock discontinuity, expire conservatively if continuity cannot be established. Each target enforces expiry locally without relying on a broker stop message; check admission against the deadline, not just timer delivery. Previously admitted records may drain within the bounded flush policy with their original session provenance. No automatic renewal, indefinite setting or restart-persistent debug session is permitted. The exact maximum duration, record/queue/rate/session-byte caps and component allocations must be finite and measured in P0, then frozen before P3; this amendment invents no accepted number.

Change only the optional filter/profile in process, without restarting clock services. `tracing-subscriber::reload` is a candidate; qualify its errors/overhead and prefer reloading only the filter. Failed activation retains the previous effective profile and reports failure. An independent session guard must stop accepting verbose records when expiry/revocation/cancellation applies even if filter reload fails, so a failed reset cannot leave troubleshooting active. [S105]

Qualify that live guard through the actual callsite/filter composition, including
cached interests and maximum-level optimizations. Validate replacement state
before mutation, keep reload mutation brief and nonlogging, and acknowledge the
actual effective state. A reload API does not itself guarantee rollback of an
arbitrary partial mutation or panic. The concrete cases and dated source evidence
remain in the [W11-W08 research handoff](../tasks/windows11-integration.md#windows-logging-research-and-judge-dispositions--17-november-2026).

Diagnostic revisions are separate from clock/source-policy generations: changing verbosity alone must not reset the estimator, cancel a valid correction or consume/refund clock authority. It does not change persistent security/source policy. Required session-change and denial events use bounded redacted fields and remain subject to the required-event route.

For ETW, effective provider enable/keyword state may aggregate several sessions;
another controller can keep it enabled after one session stops. Neither that
state nor a controller-supplied `SourceId` authorizes product diagnostics or
extends their deadline. Apply the local admission guard also to capture-state
work. It controls emission, not exclusive delivery to one approved trace session
or erasure of already captured ETL data. Provider registration/enable rights,
session-control/consumer rights and ETL-file access/retention remain separate
controls. See the [ETW composition cases](plans/windows11-integration-follow-up.md#4-diagnostics-replacement-and-protected-storage).

#### 12.3.4 Privacy, sinks and resource limits

Apply field policy at emission, before formatting and buffering. For every field record purpose, sensitivity, owner, recipients and retention. Never emit NTS keys/cookies, TLS key material, credentials, approval tokens, full IPC/packet objects or arbitrary memory, at any level. Avoid broad derived `Debug`, automatic argument capture, free-form dependency error chains and attacker-chosen field names. Central formatting cannot reliably remove a secret already embedded in an arbitrary string. Bound/escape allowed text so control characters cannot forge records. [S74]

The proposed **10 MiB rotating local diagnostic budget is aggregate per installation**, divided into fixed component allocations; it is not multiplied by processes, sessions or users. Use bounded per-process queues/recent-event memory and fixed protected service sink paths. The normal UI may retain bounded memory instead of creating a persistent file at every launch. Explicit user-saved support exports have their own size cap; Windows Event Log retention is separately configured and qualified under section 15.3. Choose actual allocations, overflow counters and writer lifetimes before service integration.

Apply [§12.1's filesystem authority](#121-state-separation) to privileged diagnostic
failure paths and their fallback sinks. Product-owned crash files and
administrator-controlled WER/LocalDumps/debugger collectors retain their separate
ownership and qualification scopes.

Keep expensive formatting and sink I/O off the time-control critical path with bounded admission and writer work. Guard optional expensive work before evaluation; bound encoded bytes after escaping, rate-limit keys/cardinality and counter arithmetic. Prioritize required records within a finite allocation, coalesce floods and retain first relevant cause/counters. Expose queue loss, unavailable sinks and incomplete export through bounded diagnostic health/status; never recursively log a sink failure into itself. A failed logger must not turn rejection into success, corrupt mandatory state or block necessary clock cleanup. Shutdown flush is finite; distinguish a drain request or acknowledgement from actual worker, flush and native-cleanup completion. Retain custody and truthful incomplete status for outstanding work; loss after the deadline or abrupt termination is a limitation, not a durability guarantee.

Account for work and bytes before enqueue: evaluation, formatting, encoding and
copying, concurrent producer staging, and any retained span/worker state. Queue
entry count, inline buffer capacity or truncating an already formatted string
does not establish an aggregate memory or producer-work bound. Enforce limits
before an unbounded transformation/allocation; a nonblocking writer name alone
establishes neither bounded producer latency nor absence of blocking behavior.

Keep record/queue admission and known local refusals, registration availability,
actual native invocation/result, and independently observed retained/readable
history distinct. Preserve bounded safe encoding, write, flush and teardown
outcomes where observed; partial writes can leave an uncertain result. A facade
return, native success or zero queue-drop count is not a delivery receipt or proof
of complete history. Unknown downstream loss remains unknown; do not derive
delivered counts by subtracting local drops. This requires no synchronous
per-event readback or new durable-receipt protocol.

Required security/operational events use the installed Windows event channel contract in section 15.3; optional ETW needs its own admission and does not replace that durable channel. Keep provider/channel rights, registration resources, retention and unavailable-sink behavior explicit. Crash dumps, raw EVTX and externally collected OS traces have separate access/content risks; they are not automatically redacted support exports.

Before integrating a native encoder, freeze checked descriptor count, schema field
order/types, actual encoding and terminators, and applicable header/metadata and
session-buffer limits. Preserve admitted field meaning or reject an
unrepresentable record explicitly. Native API ceilings and upstream sample caps
are not adopted product budgets; qualify the chosen smaller limits at the
Windows delivery stage.

Record process WER policy separately from administrator-controlled LocalDumps and
debugger collectors. NOHEAP or a memory-exclusion registration cannot be presumed
to cover every collector; a recovery callback cannot retroactively protect a dump
already collected. Qualify only named artifact paths with synthetic secrets and
permitted useful diagnostic context, without changing global dump policy. The
[collector-specific findings](plans/windows11-integration-follow-up.md#4-diagnostics-replacement-and-protected-storage)
refine CHECK-17 and the existing storage privacy boundary.

For unattended services, the per-role startup record also names the effective
process/thread error policy, establishment owner and activation phase. Selected
critical OS failure paths must make bounded progress without awaiting a dialog.
Keep critical-error handling, WER invocation, WER UI, submission/queue policy and
collector privacy distinct. Preserve useful approved diagnostics and
administrator policy; no-UI implies neither no dump nor no upload. Account for
inheritance, runtime and dependencies before adding setters, avoid competing
process-wide changes, and qualify GUI/helper behavior separately. See the
[service-source refinement](plans/windows11-integration-follow-up.md#additional-service-practices--7-november-2026);
W11-W05 and W11-W08/ST-W07 retain the existing CHECK-17/21/27 cases.

When WPR/WPA or another ETW trace supports a timing/lifecycle claim, retain
monotonic correlation, session loss counts, the actual capture-clock mode and
raw/converted timestamp provenance. FILETIME-shaped output alone establishes
neither corrected UTC nor a total order; preserve ambiguity across clock repair
and equal cross-CPU timestamps. An absent event in an incomplete trace is not
proof that the operation never occurred. PerfLib V2 is an optional
aggregate operator-counter candidate, intended for coarse monitoring, not
profiling or collection faster than once per second. Define trust/freshness and
queue/resource semantics without raw names or secrets. The [diagnostics review](plans/windows11-integration.md#7-diagnose-actual-windows-behavior-and-inject-native-failures)
adds no resident telemetry service or replacement for mandatory journals.

The UI obtains bounded redacted support data, previews it and writes the user-selected export. Redact private endpoints, usernames and private paths by default; caller filenames never become arbitrary privileged writes. No telemetry or remote crash upload is enabled by default. A local file alone does not satisfy ASVS's logically separate analysis/alerting requirement. Assess the actual Windows/managed-forwarding boundary and retain any desktop-profile gap without silently enabling telemetry.

When S5.3 implements **Copy summary**, require explicit current user action and
publish only the bounded redacted preview. Exclude the diagnostic payload from
Windows clipboard history and cloud synchronization using the documented
[clipboard formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats#cloud-clipboard-and-clipboard-history-formats):
`ExcludeClipboardContentFromMonitorProcessing`, or both
`CanIncludeInClipboardHistory` and `CanUploadToCloudClipboard` with serialized
DWORD zero values. Establish the selected exclusion format(s) before publishing
readable diagnostic text; exclusion failure means no diagnostic text publication.
Preserve actual partial effects, including a previously emptied clipboard, rather
than claiming transactional rollback. These controls do not make the
[shared clipboard confidential](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard)
or erase prior copies; redaction remains mandatory. S5.3/ST-W07 and CHECK-17/22/27
own useful paste, busy/failing clipboard, exclusion failure and actual supported
history/cloud behavior. UI-M0's unavailable actions remain disconnected.

#### 12.3.5 Qualification

Extend CHECK-17 with the matrix in [development hardening section 9.8](windows-time-development-hardening.md#98-diagnostics-and-shared-adapter-verification). CHECK-2 covers actual diagnostic-control authorization; CHECK-14 covers partial/stale status; CHECK-27 covers cancellation and native lifetimes; CHECK-21 measures normal/debug overhead; CHECK-26 verifies the selected feature/dependency closure. P0 freezes limits and filter/sink design, P3 proves service control and required events, and P5 implements preview/export. UI-M0 remains fixture-only and gains no live diagnostic control, production IPC or persistence.

This refinement treats diagnostic control as an instance of THR-6/22 (unprivileged or stale authority), output flooding as THR-8, secret exposure as THR-10 and misleading partial collection/status as THR-18. The broker, per-process diagnostic owner and UI retain the corresponding controls across BND-3/4/5/6; shared source changes no Windows privilege boundary. Sink loss and compromised-process records remain explicit residuals. It supplies no additional ASVS conformance or native-evidence claim.

#### 12.3.6 Emergency reporting and user notification

**Accepted owner direction — 3 December 2026:** every emergency must have a
required diagnostic record attempt and user-visible information through the GUI
and/or local native Windows notifications. The [owner amendment](nevrotick-owner-decisions.md#emergency-reporting-amendment--3-december-2026)
and [implementation plan](plans/emergency-handling.md) assign this work to the
existing decision, diagnostics, lifecycle and UI owners. This is planned product
behavior; neither current fixture diagnostics nor sample-toast source completes it.

Before connecting an emergency producer, W11-W08 and that decision owner freeze
one checked catalogue row: stable event/version, component and instance, observed
outcome and uncertainty, technical level, operational importance, incident scope
and generation, permitted fields, required recording route, current GUI state,
native eligibility/disposition and recovery/remedy. Cover power/interruption
recovery, failed or unstartable required components, lost service observation,
unresolved clock ownership/effects, mandatory-state failure, unavailable trusted
time and material optional-storage/resource degradation. Distinguish an observed
emergency from an isolated fault with healthy alternatives; no remote text or
untrusted severity chooses the classification. Every recognized emergency gets
a complete reporting route, including emergencies below Critical/High.

| Reporting surface | Required behavior and honest limit |
| --- | --- |
| Required diagnostics | Attempt bounded structured occurrence, material-update and recovery/disposition records independently of optional verbosity. Reuse §12.3's privacy, queue, sink and retention rules. Record actual local refusal/loss/uncertainty; an API return does not prove retained history. |
| Current GUI | The existing secured status/incident owner preserves the unresolved condition and permitted remedy. Show what failed, its known effect, uncertainty and next action; reconcile on the next observer launch. A disconnected or absent producer cannot publish an invented healthy state. |
| Local native Windows notification | W11-W09 uses the admitted unelevated per-user UI/tray observer. Classify native eligibility, bounded coalescing and observed attempted/accepted/refused/suppressed/unavailable/uncertain outcomes for each emergency. Appropriate GUI-only presentation has an explicit policy reason; importance alone cannot erase all user-visible reporting. |

Required logging is a bounded attempt, not guaranteed emission while powered off,
after process death, before a component starts, or through unavailable/full
storage. The first surviving or restarted qualified lifecycle/state owner reports
the evidence it can establish: unexpected termination, failed startup, unresolved
operation or missing history. Do not invent a last-gasp event, exact failure cause
or successful recovery. An IPC disconnect proves lost observation, not binary
damage; a missing interval alone proves neither a power failure nor an attack.
The startup-failure observer cannot depend on the failed component's normal IPC.

Retain or reconstruct unresolved status from admitted current state and bounded
diagnostics; freeze responsibility, retention and explicit missing-history behavior
before integration. This adds no parallel authority journal or unbounded incident
database. Coalescing and finite loss counters must preserve the first useful cause,
material changes and unresolved consequences without a log or restart storm.
Logging/notification failure cannot block necessary cleanup, weaken admission or
turn unknown mandatory authority into defaults. No fallible sink is a prerequisite
for returning an already-owned clock effect to its permitted safe state.

Keep incident occurrence/update/recovery separate from notice submission, OS
acceptance, display, dismissal and activation. Windows acceptance is not evidence
that a banner appeared or was read. DND, notification settings, organization policy
and unavailable observation have distinct known/unknown outcomes; do not infer a
suppression cause without evidence or retry merely because visibility is unknown.
Muting/dismissing notices does not resolve the incident, suppress required records
or hide current unresolved GUI status. Only current authoritative evidence or a
specified authorized disposition changes the underlying incident state.

Closing the last permitted observer prevents new local submissions; already
submitted notices have their own Windows lifetime. A live tray can report while
the window is closed. With no observer or interactive session, immediate popup
delivery is not promised; the next observer reconciles current/retained incidents
and uncertainty with bounded catch-up. Recovery cannot depend on that observer,
login or notification acknowledgement. This selects no new daemon, driver,
privileged presenter or always-on watcher, and grants no DND/permission bypass.

Use bounded public-safe notification text and the existing local-only mirroring
policy. Activation navigates to current Status/Diagnostics after scope/generation
checks; it does not approve a correction, invoke repair or issue a service command.
Recovery and observer replacement must not let stale callbacks or owned-history
cleanup delete a successor's or unrelated notice. Preserve separate native,
accessibility, resource and installed-identity evidence at P5/W11-W09.

ER-W01–06 in the implementation plan join this reporting contract to the existing
ER-C01–05 and component-failure cases. The current rich-toast deferral excludes
this required emergency path; unrelated richer notifications remain deferred.
UI-M0 D1–D3 triggers, development §7 ordering and native execution holds remain.
Every owning task must prove a useful healthy/recovered neighbor and a truthful
failure/reporting outcome; safe refusal alone does not complete recoverable cases.

---

## 13. ASVS L3 scope and native supplements

ASVS 5.0.0 is primarily an application-security verification standard for web applications/services. Its useful generic controls apply to this product, but its browser/login/HTTP assumptions must be examined individually. “L3 target” includes applicable L1 and L2 requirements as well as L3-specific clauses. [S03]

The companion Markdown applicability worksheet retains every one of the 345 versioned requirement IDs. Each row identifies a short summary, disposition, rationale, native mapping, owner and planned evidence. **All implementation and execution fields remain unimplemented/unexecuted.** A native analogue is not automatically literal ASVS conformity. A missing test is not a reason to mark a requirement N/A. The source assigns 70 rows to L1, 183 to L2 and 92 to L3; some L1/L2 text adds stronger L3 conditions, so reviewing only the 92 L3-labelled rows would miss obligations.

After the [29 November SQLite scope correction](asvs-5.0.0-applicability.md#v500-124), the current planning classifications are **110 directly applicable, 28 native adaptations, 180 proposed N/A and 27 needing an explicit decision**. The earlier revision 1.4 counts were 109/28/181/27; only database-query clause `v5.0.0-1.2.4` changes classification in this follow-up. These counts describe scope proposals, not passed controls. **Thirty-nine rows** contain an open question, including conditional questions within otherwise applicable/adapted rows. Revision 1.4 explicitly reconciles seven classifications after full independent review; all 345 records retain their canonical IDs/levels and unimplemented/unexecuted status. Every row remains subject to owner review against the eventual implementation.

### 13.1 Material interpretation and conformity gaps

| ASVS clause | Why it matters here | Proposed disposition before implementation/release |
| --- | --- | --- |
| V6.3.3 | L3 authentication expects a hardware-based phishing-resistant factor and user intent | Windows token/UAC checks alone do not demonstrate this; document OS-authentication assumptions and a scoped exception or qualify an appropriate managed profile |
| V7.4.2, V7.5.2, V8.3.2 and V8.4.2 | Existing Windows tokens, reusable connections and device posture affect authorization assurance | Per-operation checks of the same cached token do not guarantee immediate account/group revocation; define authority lifetime and managed/offline limitations |
| V11.5.1 | All values intended to be non-guessable require a CSPRNG and at least 128 bits of entropy | The NTS UID follows its stronger 32-octet requirement. Protocol-constrained plain-NTP origin/correlation fields and ports require a scoped exception and risk decision under OPEN-9; non-bearer semantics do not establish compliance |
| V4.2.1–V4.2.3, V4.2.5, V12.2.1 and V15.3.2 | Conditional native/delegated certificate retrieval may introduce client HTTP framing, length, transport and redirect duties | Resolve exact component/OS scope, HTTP versions, evidence and any exceptions under OPEN-8; no HTTP server is inferred and no unconditional absence is assumed |
| V11.7.1 | Requires full memory encryption for sensitive in-use data | Ordinary Rust process isolation and zeroization do not satisfy it; hardware/platform dependency remains unresolved |
| V13.3.1 and V13.3.3 | L3 secret custody and all cryptographic operations expect hardware-backed/isolated protection | Protecting optional storage roots does not isolate live DEKs, TLS/NTS secrets or every crypto operation; section 12.1.2 and in-process rustls/AEAD do not establish satisfaction |
| V12.1.4 and V12.1.5 | Revocation and Encrypted Client Hello require real client/provider support | Test the selected TLS verifier and NTS endpoints; rustls defaults are not proof of either capability |
| V12.3.1 | Calls for encrypted connections without insecure fallback | Ordinary NTP and parts of NTS packets are not fully encrypted; explicit protocol/profile exception is necessary for the requested functionality |
| V12.3.2 | Requires certificate validation before communicating with a TLS peer | Ordinary mode performs full validation; hinted verification time needs documented policy, tests and residual risk, not accept-all verification |
| V12.3.5 | Contains a literal PKI requirement for mutual authentication | Windows SID/pipe authorization is a native adaptation; it must not be described as satisfying the specified PKI mechanism |
| V4.1.5 | Sensitive multi-system messages may require digital signatures beyond transport protection | NTS AEAD and local Windows ACLs are not per-message digital signatures; determine applicability and record any alternative assurance |
| V2.3.5 | High-impact flows may require multiple-user approval | Assess exceptional time/policy changes and release signing separately; do not silently impose a second administrator on every home workstation |
| V16.4.3 | Logs should reach a logically separate analysis/alerting system | Assess the chosen Windows event subsystem or managed collector; local file rotation alone is insufficient; record any remaining gap |
| V16.5.4 | Last-resort handling aims to preserve process availability | Rust abort/SCM restart can be safer than continuing a corrupted privileged controller; document the native fault-containment interpretation and prove recovery |

Owner instruction OD-04 requires individual evidence-backed exception decisions by David, recorded with the exact affected clauses, compensating controls, residual risk and revisit trigger. An agent must investigate and present concrete options before asking; routine work within accepted contracts continues. No blanket ASVS exception is accepted.

These are not reasons to abandon the standard. They prevent a false promise. A lightweight desktop baseline can be described as **designed and assessed against an ASVS 5.0.0 L3 applicability profile with disclosed exceptions** after the work is actually assessed. Do not advertise unqualified “ASVS L3 compliant” while these gaps or unexecuted checks remain.

Adopting exceptions is a future product-policy decision, not something inferred from this document's existence. It blocks the corresponding conformity claim and dependent release gate, while allowing bounded P0 research to proceed. The requested NTP/NTS feature set must not be silently replaced to make a checklist appear green.

### 13.2 Supplemental native controls

| Control family | Mandatory product requirement | Main checks |
| --- | --- | --- |
| WIN-1 | Service privilege allowlists and identity/object isolation | CHECK-1, 2 |
| WIN-2 | Bidirectional local IPC authentication, per-operation authorization and bounded messages | CHECK-2, 3 |
| WIN-3 | Protected binary/data locations and deterministic DLL loading | CHECK-15, 16 |
| WIN-4 | Effective build/runtime exploit mitigations verified per binary/OS | CHECK-16 |
| TIME-1 | No unauthenticated input directly actuates an NTS-profile clock | CHECK-6, 9 |
| TIME-2 | Majority/minimum agreement, separate trust and uncertainty, no hidden single-source fallback | CHECK-7, 8, 14 |
| TIME-3 | Generation-safe correction, finite phase budget, actual actuation accounting | CHECK-10, 11 |
| TIME-4 | Transactional ownership and bounded crash/resume recovery | CHECK-5, 12, 13 |
| SUPPLY-1 | Compatible provenance, pinned dependencies, reviewed isolated build and signing | CHECK-18, 19, 20, 23 |
| A11Y-1 | Actual UIA/Narrator/keyboard/contrast/scaling qualification | CHECK-22 |

---

## 14. Threat model

**Model:** RWTC-TM-001, revision 1.4, 28 October 2026. **Status:** design analysis; all controls are proposed, implementation is absent and tests are not executed. This section is the canonical threat model within RWTC-ARCH-001; it does not create a separate audit or conflicting plan.

This model examines how network data, local callers, persisted state and installation inputs could cross into privileged clock changes or misleading time-trust claims. It is not a penetration test, a vulnerability finding against an existing application, or evidence of ASVS conformity. All controls and checks below are requirements for future implementation. Existing identifiers retain their meaning: revision 1.1 added `THR-19`–`THR-24`; revision 1.2 added `THR-25` for differences between validated and consumed representations and bypassed construction paths. Revision 1.3 adds `THR-26` for library/native work that survives cancellation and escapes resource or current-generation admission.

### 14.1 Method, scope and evidence

The method follows OWASP's decomposition, threat, response and review approach and the inspected repository's `plan-threat-model` skill [S01, S56]: trace attacker-controlled input to a protected effect; identify the trusted decision point; place the control before the effect; define a hostile test and a legitimate neighboring test; name the remaining risk and its decision owner. STRIDE is a coverage prompt, not a requirement to invent one threat per category. Risk statements describe reachability and consequence rather than unsupported numerical probabilities.

The source basis is the architecture specification, chrony 4.9 source pin `8df4f1263e206585e6c4e61352d042c2dd12916a`, ASVS 5.0.0 release pin `5cf9b032440be53ce345ab3c130fda46ba1ce7a2`, and the Windows/RFC primary sources listed in the architecture's Appendix A. These establish upstream behavior and platform contracts. They do not establish that a future Rust port enforces them.

In scope: native UI; public status/refresh IPC; administrative and engine IPC; DNS, NTP and NTS-KE; selected numerical algorithms; Windows clock adapter; service accounts and process isolation; files, registry, cookies, logs and exports; signing/build/release; one-package install, upgrade, repair, rollback and uninstall; sleep/resume and other clock owners. The 25 November owner amendment additionally adopts §19.8's explicitly initiated TUF-authenticated complete-MSIX updater design. There is no remote administration server, NTP server, plugin system, embedded browser, general script runner or new resident privileged updater service. Design adoption establishes no implemented updater or native qualification.

The operating system, kernel, SCM and cryptographic platform are trusted components. A malicious administrator, compromised kernel, offline disk owner, hostile firmware or controlling VM host is outside the prevention boundary. Their accidental actions, policy changes and time discontinuities still require safe detection/recovery. An attacker who begins without administrative privileges and gains them through this product is fully in scope.

#### Evidence terminology

| Label | Meaning in this model |
| --- | --- |
| Established platform fact | Supported by the primary source cited in the architecture; implementation still needs qualification |
| Selected design | An intended component, authority or behavior defined by the current architecture |
| Proposed mitigation | A concrete implementation requirement that has not been built or demonstrated |
| Open proof/decision | A platform experiment, policy limit or authorized risk decision is required before the dependent stage |
| Residual risk | Harm the proposed controls do not eliminate; description is not acceptance |

### 14.2 Protected assets and security invariants

| Asset | Why it matters | Required invariant |
| --- | --- | --- |
| A-1: Global UTC and clock rate | Other software uses time for authentication, certificate validity, audit order, schedules and expiration | Only the current broker owner performs policy-authorized, accounted clock writes; unsafe or untrusted inputs do not acquire clock authority |
| A-2: Privileged Windows authority | Clock privilege, service configuration and file-write authority could amplify an input bug into machine compromise | Engine/UI lack clock privilege and cannot inject into, impersonate or replace privileged components |
| A-3: Machine trust policy | Sources, identities, agreement thresholds and bootstrap/step limits determine whose time is accepted | Only an authorized elevated or delegated operation changes policy; revision checks prevent lost updates |
| A-4: Ownership, generation and step state | Stale state can repeat a step, revive a transient slew or overwrite another controller | Ownership precedes every write; duplicates/restarts do not replenish consumed authority |
| A-5: NTS secrets and trust history | Keys/cookies and saved time provenance support authenticated recovery | Secrets remain confined to the engine's protected state; history is not silently relabelled as stronger trust |
| A-6: Software and release provenance | A signed malicious payload receives substantial local trust | Only reviewed, pinned, reproducible-source artifacts enter signing; installed code is not writable by ordinary users/services |
| A-7: Status, diagnostics and availability | A false green state conceals an unsynchronized or insecure clock | Authentication, agreement, freshness and uncertainty remain separate; failures remain visible and ordinary valid use can recover |

The principal invariants are:

1. **No direct plain-bootstrap clock write.** A plain bootstrap hint can affect a private certificate-verification time only; it cannot become a normal source, leap vote or drift observation. Qualified Roughtime uses §8.1's separate brokered coarse-evidence contract and gains no ordinary NTS vote or second clock writer.
2. **No silent authentication downgrade.** NTS failure does not enable plain NTP discipline or W32Time fallback.
3. **No authority from well-formed data.** Deserialization and authorization are separate gates; a source snapshot is not proof that the engine is honest.
4. **No freshness from the wall clock being corrected.** IPC deadlines, correction budgets and retry expiry use broker-owned suitable monotonic/active-time observations and generations.
5. **No automatic reset without ownership.** Startup, cancellation and crash cleanup are clock writes too. A matching old rate or saved journal is not sufficient evidence of current ownership.
6. **One product lifecycle.** One installed product/version owns all payloads and service state. Upgrade, repair and removal do not leave a UI-only or engine-only installation silently functioning under another version.
7. **No security claim stronger than the evidence.** NTS proves authenticated exchange under the selected trust model, not absolute UTC; a signature is not DLL isolation; MSIX is not automatically AppContainer; proposed tests are not passes.

### 14.3 Actors and capabilities

| Actor | Assumed capabilities | Boundary to defend |
| --- | --- | --- |
| Remote unauthenticated sender | Send arbitrary UDP and connection responses; exploit any accidental listener; flood bounded ingress | Parser/state admission and service resource budget |
| On-path adversary or hostile network | Observe, delay, drop, replay or redirect traffic; influence DNS; block secure acquisition | NTS validation, association correlation, time uncertainty and downgrade prevention |
| Malicious or faulty configured time source | Return valid authenticated but false or misleading time/quality; control advertised NTS endpoints | Source selection, independence assumptions, endpoint admission and honest residual reporting |
| Ordinary local user/process | Invoke accessible IPC repeatedly, create user-writable files and pipe names, launch copied binaries, alter its own UI preferences | Operation authorization, genuine server identity, quotas and privileged path safety |
| Another low-privilege service | May share a base Windows account, but has a different intended service SID | Effective token/process/file/pipe isolation; do not grant broad base-account access |
| Compromised engine | Exercise all legitimate engine credentials, secrets and protocol authority; submit malicious yet syntactically valid proposals | Broker's independent limits and general OS privilege boundary |
| Compromised UI | Present false local text and exercise that user's allowed operations | Broker must independently authorize all effects; no official-UI-only trust assumption |
| Malicious dependency/build contributor | Influence code/build scripts in an untrusted contribution or upstream package | Review, hermetic/restricted execution, protected signing workflow and exact-artifact release approval |
| Authorized administrator/operator | Change permitted policy and explicitly approve exceptional corrections | Correctly bounded operations, consent clarity, auditability and transaction safety; malicious admin prevention is out of scope |

Windows account grants apply to other processes under that identity; signing the official UI creates no separate Windows user identity. Section 4.2.1 additionally requires qualified component admission for normal protected management, while preserving public operations and explicit administrative recovery. This does not remove the compromised-UI/engine threat: an admitted process can still abuse its own credentials or proxy requests. Independent broker authorization, budgets and ownership remain required.

### 14.4 Data flow and trust boundaries

Normal operation uses three separately authorized process roles: UI, engine and broker. The elevated helper runs only for lifecycle or administration work. Pure numerical modules run inside the engine and do not gain separate OS authority merely because they are separate crates.

The authoritative runtime data-flow and correction-sequence diagrams are in section 3. They show the same flow IDs used below.

This flow is not an independent correctness proof. The broker checks authority, lifecycle and limits; it does not repeat NTS authentication or infer true UTC from an engine claim. Runtime/network and privileged install boundaries stay distinct even though one complete package ships all components.

| Flow | Boundary | Input and trusted decision point | Failure behavior |
| --- | --- | --- | --- |
| F1: Network exchange and association | BND-1/2 | Packet bytes, DNS, TLS, KE records and optional hints → engine parsing/correlation/AEAD/trust/endpoint/bootstrap gates → admitted observation or association. Conditional AIA/root/revocation retrieval may involve delegated Windows services; qualify its actual owner, destinations and policy under section 18.7.2 | Invalid data changes neither source/cookie/time state nor trust profile; bounded backoff and reasons. A verifier unable to satisfy required direct/delegated retrieval policy is not admitted |
| F2: User operation | BND-4 | Local UI/other process IPC message → broker OS-token and per-operation authorization → refresh/status | Deny disallowed effect; bound and coalesce allowed refresh |
| F3: Correction and acknowledgement | BND-3 | Engine request → broker identity/revision/generation/limits → clock operation; broker policy/actual result → engine | Reject stale, unauthorized or out-of-budget action; reconcile actual outcome |
| F4: Administration | BND-5 | UI requests a specific UAC helper operation → helper and broker fresh authorization/revision → policy transaction | Cancellation or denial leaves policy unchanged |
| F5: Engine persistence | BND-6 | Engine cache/key/cookie bytes → bounded schema/provenance/ACL checks → engine state | Invalid optional cache discarded; no permissive trust fallback |
| F6: Broker persistence | BND-6 | Policy/journal bytes → broker bounded schema/provenance/ownership checks → authoritative state | Invalid mandatory policy/ownership state blocks effects |
| F7: Actuation | BND-7 | Broker plan plus actual Windows observations → ownership and actuation contract → global clock | Conflicting or ambiguous owner blocks every write, including resets |
| F8: Lifecycle | BND-5/7 | Elevated installer/helper → SCM/service/W32Time state → durable handover or restoration | No arbitrary service mutation; rollback/recovery preserves one current owner |
| F9: Distribution | BND-8 | Source/dependencies → build/review → approved direct MSIX package → one complete protected installation | Reject unqualified payloads/versions; bind delivered identity and durable recovery |

### 14.5 Risk treatment and priority

**P0 gates** must be proven before production clock actuation or adopting a platform design: effective service privilege isolation, mutual IPC identity, clock API semantics/ownership/crash behavior, and reversible complete-package installation. Tiny disposable-VM experiment writes need their own explicit bounded experiment card before execution; production limits are decided from those experiments.

**Implementation/release gates** cover network/core behavior, storage, presentation, hardening, supply chain and exact-package lifecycle. A security-sensitive branch is not ready because its happy path works.

**Owner decisions** remain necessary for acceptable step/rate/cumulative limits, source independence, plain bootstrap, revocation policy, administrator delegation and literal ASVS gaps. Reviewers can recommend a choice but cannot silently accept the remaining risk.

The following are design threat scenarios, not confirmed application vulnerabilities.

### 14.6 Threat register

#### THR-1 — Forged, malformed or replayed packet becomes accepted time

**Links:** REQ-8/10/15; BND-1. **STRIDE:** spoofing, tampering, denial of service. **Reachability/impact:** any network response parser is exposed; a bad admission decision can corrupt time models or consume unbounded resources.

**Path and preconditions:** Attacker-supplied UDP bytes, replayed response, wrong origin/UID, truncated length, malicious extension count or unauthenticated fields → protocol parser/admission → source statistics, cookie cache or correction evidence.

**Control and failure:** Protocol owner checks packet size before allocation, parses without unsafe code, validates exchange/endpoint/generation/one-response correlation, authenticates NTS protected fields before mutation, and separates syntax from semantic validity. Section 7.4 requires current monotonic expiry and serialized consume-once publication, including after restoration; a valid tag alone proves neither a current request nor acceptable delay. Accepted trailing unauthenticated extension policy must have no effect on authenticated state. Failure drops the packet with bounded counters rather than logging every byte.

**Residual and owner:** An on-path adversary can still drop/delay traffic. Protocol/core owners must document the measured effect on uncertainty and availability. **Verification:** CHECK-6, P1/P2: malformed/replayed packet causes no time/cookie/statistics mutation; a valid neighboring packet is admitted once. CHECK-21 confirms bounded sustained bad-input costs.

#### THR-2 — Authenticated sources agree on incorrect time

**Links:** REQ-8/10/12; BND-1/2. **STRIDE:** tampering, spoofing of truth. **Reachability/impact:** a source's real operator or compromised key can legitimately authenticate false time; correlated providers/path bias can defeat naïve majority assumptions.

**Path:** Plausible offset/quality or false stratum/dispersion/leap data → source estimates/selection → accepted principal and supporting sources → correction.

**Control and failure:** Core retains bounded source histories, uncertainty aging, interval-majority selection, configured minimum, one vote per logical identity and configured independence groups, principal hysteresis and compatible-supporter combination. No fastest-server rule or automatic one-peer fallback after disagreement. Source provenance identifies operator/time-scale assumptions; NTS alone does not justify a zero-uncertainty estimate.

**Residual and owner:** Colluding sources or a common asymmetric path can still bias time. Independence groups are administrator-supplied policy, not a proven absence of shared infrastructure. Product/security owner selects the default population and acceptable risk. **Verification:** CHECK-7/8, P1/P2: independent known-truth simulations with conflicting/faulty sources, duplicate identities and asymmetric delay; valid coherent populations still select expected principal/supporters.

#### THR-3 — NTS failure causes silent plain-NTP tracking

**Links:** REQ-8/12; BND-2/3. **STRIDE:** tampering, elevation of data trust. **Reachability/impact:** ordinary packet loss or a network attacker can trigger a downgrade branch if implementation uses generic fallback logic.

**Path:** DNS error, NTS NAK, failed TLS/AEAD or timeout → retry/fallback code → unauthenticated observations enter the normal model.

**Control and failure:** Engine uses explicit separate NTS-only, NTP-only and observe-only profiles. Bootstrap hint types cannot convert into normal samples. Broker policy identifies the active profile and cannot accept a worker-selected downgrade; any explicit mode change requires administrative policy revision. Failed NTS remains acquiring/holdover/conflict/blocked, or precision pending after an independently justified coarse correction, with truthful aged status and no automatic rollback.

**Residual and owner:** Explicit NTP-only mode remains unauthenticated. Product owner owns its availability and labeling. **Verification:** CHECK-9/14, P2/P5: every listed failure keeps plain samples from actuation/model/leap history; explicitly selected NTP-only mode works and is labelled unauthenticated.

#### THR-4 — Forged bootstrap date enables an expired compromised certificate

**Links:** REQ-8/12; BND-2. **STRIDE:** spoofing, tampering. **Reachability/impact:** an on-path attacker controlling the plain date and possessing a suitable expired compromised key may make that key appear valid.

**Path:** Plain helper replies → provisional certificate-validation date → apparently acceptable certificate/NTS session → false secure-time conclusion.

**Control and failure:** Plain-hint bootstrap is disabled by default; ordinary certificate validation remains strict. Try protected saved state and cached NTS associations first. Explicit enabled recovery uses absolute date/era/floor bounds, bounded sample/RTT/attempt rules, both helpers in two-helper mode, a separate TLS time provider, unchanged hostname/chain/signature/algorithm checks, protected NTS observations, and fresh isolated validation at the resulting candidate date. Hints never write the OS clock. Wrong-name/bad-chain/invalid-signature errors never qualify as certificate-time recovery. No shared relaxed resumption state or accept-all verifier.

**Residual and owner:** One or two unauthenticated helpers cannot create an authenticated date. The subsequent handshake does not erase the weak bootstrap basis, and compromised expired-key risk remains. Product/security owner must explicitly decide acceptable use, range and UI wording. **Verification:** CHECK-9, P2: independent expired-key adversarial fixture, one/two-helper disagreement/timeout, grossly wrong OS date, successful cached-cookie path and valid new NTS path. Expected result distinguishes blocked attack from documented unavoidable residual.

#### THR-5 — Compromised engine abuses clock proposals

**Links:** REQ-1/11/13; BND-3/7. **STRIDE:** elevation of privilege, tampering. **Reachability/impact:** after engine compromise the attacker has a legitimate engine identity; schema and service-SID authentication alone do not constrain its proposed time.

**Path:** Validly authenticated malicious engine → bounded but false correction or replayed approval → broker → global clock change.

**Control and failure:** Broker owns hard ceilings, active policy, boot/engine/clock generations, sequence/revision/freshness checks, single-use step approval, actual applied state and reconciliation. No raw Win32 call, arbitrary path, process command or caller-supplied clock authority is exposed. The engine lacks clock/debug/impersonation and broker process/token access.

**Residual and owner:** Broker cannot independently know true UTC or prove a claimed NTS snapshot; harmful corrections within the permitted envelope remain possible. THR-19 covers accumulation. Security/product owner must evaluate this residual before selecting automatic limits. **Verification:** CHECK-1/3/10/12, P0/P3/P4: a test engine with its real service identity submits arbitrary extreme/stale/replayed requests; prohibited effects fail while current bounded legitimate corrections work.

#### THR-6 — Ordinary user changes privileged policy or tricks the elevated helper

**Links:** REQ-1/13; BND-4/5. **STRIDE:** elevation of privilege, tampering. **Reachability/impact:** every local user can attempt accessible IPC; helper arguments and temporary files can accidentally become a privileged command channel.

**Path:** Caller-supplied role flag, service name, path, registry key or alternate policy representation → UI/helper/broker → privileged machine effect.

**Control and failure:** Broker authorizes the OS caller token per operation, independently of UI assertions. Helper has fixed verbs and product-owned identities/paths; it rereads authoritative state and binds changes to a revision. UI preferences never control machine policy. UAC cancellation changes nothing. No delegated `SERVICE_CHANGE_CONFIG`, generic file-write or process-launch permission.

**Residual and owner:** Processes under an already authorized identity share that identity's permitted rights. Product/security owner defines any future delegation. **Verification:** CHECK-2/3/15, P0/P3: standard user, filtered admin, elevated admin, service and delegated identities; unauthorized current/fresh valid-schema requests fail; legitimate elevated operation succeeds and stale revisions fail.

#### THR-7 — Fake pipe endpoint impersonates the service

**Links:** REQ-1/12/13; BND-4/5. **STRIDE:** spoofing, information disclosure. **Reachability/impact:** a local unprivileged process can create a known pipe name before the real service starts unless both endpoints are authenticated.

**Path:** Pipe squatter or PID-reuse/service-restart race → client connection → false status or stolen administrative command.

**Control and failure:** Protected pipe DACL, local-only restriction, first-instance creation, exact data rights, identification-level QoS and OS-token authorization. Client verifies the connected service identity using race-safe trusted service/process evidence before sending sensitive data or trusting status. Named pipes remain a P0 candidate; authenticated local RPC is the fallback if a safe proof cannot be completed.

**Residual and owner:** Same-identity UI malware can draw deceptive windows; genuine IPC authentication does not repair a compromised UI. Platform/security owner must establish the complete server-authentication mechanism. **Verification:** CHECK-2, P0/P3: squatter before service launch, fake service under wrong SID, PID turnover, restart during handshake, valid genuine reconnection; no sensitive request is sent to the impostor.

#### THR-8 — IPC/network abuse exhausts resources or triggers excessive polling

**Links:** REQ-6/13; BND-1/2/4. **STRIDE:** denial of service. **Reachability/impact:** repeated ordinary refresh commands or malformed replies can consume resources even when authorization is correct.

**Path:** Oversized length, stalled frame/KE, many clients, duplicate refresh, rejection-log flood → allocations/tasks/timers/server probes → service unavailability or abuse of configured servers.

**Control and failure:** Limits before allocation/expensive parsing; bounded queues, clients, in-flight work and timers; per-operation deadlines; global and per-caller quotas; refresh coalescing and server backoff. Separate lifecycle/clock cancellation work from exhaustible user-request queues. Emit aggregated rejection reasons rather than packet logs. A denied request does not trigger new network work.

**Residual and owner:** Machine-wide CPU/disk/handle exhaustion cannot be prevented by this process. Platform/performance owner sets and measures limits. **Verification:** CHECK-3/6/17/21, P2–P5: hostile sustained load plus legitimate control traffic; bounded resources and shutdown/cancellation remain operable; a valid request succeeds after load subsides.

#### THR-9 — Privileged file access follows an attacker-controlled path

**Links:** REQ-4/13; BND-6/8. **STRIDE:** elevation of privilege, tampering. **Reachability/impact:** a writable ancestor, reparse point, hardlink or time-of-check/time-of-use replacement can redirect elevated file effects outside product state.

**Path:** Attacker-prepared filesystem object or request path → broker/installer open → overwrite, disclosure or execution in a protected location.

**Control and failure:** Fixed protected roots and leaf names, narrowly owned ACLs, handle-based identity/path checks, no arbitrary IPC export path and atomic bounded state writes. Validate staging and final objects under the intended directory identity. UI writes exported diagnostics itself using its own user authority. Installer repairs do not reuse attacker-writable payload paths.

**Residual and owner:** Malicious administrator/offline disk modification is outside scope; severe filesystem corruption may require manual recovery. Platform/installer owner proves actual Windows behavior. **Verification:** CHECK-15/23, P3/P6: reparse/hardlink/parent-swap fixtures and valid existing-directory case; protected unrelated file remains unchanged and ordinary valid state update succeeds.

#### THR-10 — Secrets escape through diagnostics or state

**Links:** REQ-13; BND-6. **STRIDE:** information disclosure. **Reachability/impact:** network errors, panic paths, packet debug formatting and support exports can expose active keys/cookies to ordinary users or uploaded reports.

**Path:** Secret-bearing protocol/configuration structure → generic formatting/crash/log/cache/export → unauthorized reader.

**Control and failure:** Secret-specific types without general `Debug`; allowlisted structured diagnostics; no raw key/cookie/packet dumps; bounded redacted logs; explicit crash policy; service-SID ACL plus appropriate protected encryption on persistent secrets. DPAPI under a shared base account alone is not per-service isolation. No telemetry/upload by default.

**Residual and owner:** Engine compromise exposes live engine secrets; protected storage does not encrypt all process memory or defeat an administrator. Security/protocol owner defines retention/export schema. **Verification:** CHECK-17/15, P2/P3/P5: known dummy secrets through every success/error/export/crash path; ordinary reader cannot obtain cache; useful non-secret diagnostics still present.

#### THR-11 — Sleep, discontinuity or leap semantics makes old evidence actionable

**Links:** REQ-8/11; BND-1/3/7. **STRIDE:** tampering through stale state; also correctness failure. **Reachability/impact:** ordinary laptop sleep and VM/manual time changes exercise this path without an attacker.

**Path:** Pre-sleep exchange or prior UTC/monotonic mapping, leap/smear mismatch → resumed model → incorrect offset or delivered-slew accounting.

**Control and failure:** Distinct typed clock domains; power/time-change and sampled discontinuity detection; new clock generation; invalidate cross-discontinuity exchanges; explicit active-awake accounting for finite slew; bounded drift prior and reacquisition. Section 10.5 adds reviewed local leap knowledge, silent-LI admission, bounded event guards and Windows-only explicit event execution; no synthetic second or incompatible smear population. Self-induced steps correlate with broker acknowledgements.

**Residual and owner:** Windows build/power-mode behavior and VM integration must be measured. Platform/core qualifies the selected leap policy and limits exact event-time claims when OS knowledge is unverified. **Verification:** CHECK-7/10/11, P1/P4: S3/S4/Modern Standby, manual step, VM restore, silent-LI positive/negative events, expired/unknown calendars and false announcements; no old completion writes current state; fresh post-event recovery succeeds without requiring nonzero LI.

#### THR-12 — Broker death leaves a transient rate active

**Links:** REQ-3/11; BND-7. **STRIDE:** denial of service/tampering through lifecycle failure. **Reachability/impact:** a crash, service kill or update interruption can leave the global clock rate changed after its owner stops running.

**Path:** Finite phase correction implemented through Windows rate API → broker abruptly dies → no immediate cleanup → continued phase accumulation.

**Control and failure:** Keep transient phase budget distinct from stable compensation; bound rate and correction duration; configure/test SCM recovery; durable ownership and consumed step state; successor-aware startup reconciliation. Cleanup after engine death is possible while broker remains alive. Broker's own death cannot be described as a kernel-enforced lease expiry.

If independent removal begins after broker death with recovery still pending,
section 11.2 also requires an authorized owner that can actually be invoked
through that boundary. A queued restart, retained package or clean earlier stop
does not establish this. The inert removal discriminator observes invocation
and dummy-state recovery; it measures none of this threat's retained-rate or
residual-phase envelope.

**Residual and owner:** Recovery may be delayed or fail; additional error depends on retained rate and elapsed recovery. Numeric rate equality alone does not prove ownership. Platform/product owner must accept measured worst-case envelopes or change architecture. **Verification:** CHECK-12, P4: kill broker/engine during positive/negative transient; crash loop; no-login boot; successor writing during outage. Recovery acts only with current ownership; ambiguous/observe-only startup issues no reset.

#### THR-13 — Competing clock controller creates oscillation or unsafe reset

**Links:** REQ-3/11; BND-7. **STRIDE:** tampering/availability through conflicting authority. **Reachability/impact:** W32Time, GPO, administrator or VM integration may legitimately regain control.

**Path:** Competing controller changes startup/rate/UTC → product ignores ownership loss or blindly resets → controllers fight or valid successor adjustment is overwritten.

**Control and failure:** Protected handover journal, prior-state preservation, managed-machine observation default, one current product generation, ownership check before every write. Cancel internal work on ambiguity; no unconditional global reset after authority is lost. Detect/report conflicts rather than repeatedly disable GPO's controller. No automatic W32Time fallback during NTS outage.

An independently invoked recovery actor follows the same current-owner checks.
Stale A cleanup must not restore W32Time beneath admitted B; a staged newer
package or an empty current-user package query establishes neither successor
admission nor final machine removal. Preserve a durable authorized no-restoration
disposition beside the valid current-owner completing control.

**Residual and owner:** A product mutex cannot constrain arbitrary admin/kernel/host writes, and Windows adjustment has no owner-aware compare-and-swap. Platform/installer owner documents manual recovery. **Verification:** CHECK-5/12/13, P0/P4/P6: active/disabled/managed W32Time, takeover failure, successor race and valid uninterrupted ownership.

#### THR-14 — Signed binary loads an attacker-controlled DLL

**Links:** REQ-2/4; BND-8. **STRIDE:** elevation of privilege, tampering. **Reachability/impact:** a trusted service image can execute an untrusted dependency if path/search/import behavior is permissive.

**Path:** Writable CWD/PATH/dependency location or delay-load target → Windows loader → code execution in service identity.

**Control and failure:** Protected installed paths and quoted absolute service images; trusted working directory; import/delay-load/runtime-load inventory; explicit safe load/search policy; no plugin directory; reviewed static linking where suitable; per-executable mitigations and early imports inspected. Signing is independent of load isolation. Do not claim Microsoft-only code-integrity policies accept the project's arbitrary Authenticode publisher.

**Residual and owner:** Early loader behavior precedes some runtime policies; native dependencies and legitimate accessibility integrations require qualification. Security/build owner selects enforcement per executable. **Verification:** CHECK-16, P0/P6/P7: harmless canary DLLs in candidate writable locations fail to load, legitimate dependencies and accessibility continue, effective PE/runtime mitigations are observed.

#### THR-15 — Build or signing pipeline publishes trusted malware

**Links:** REQ-4/5/14/15; BND-8. **STRIDE:** tampering, elevation of privilege. **Reachability/impact:** upstream/build-script/CI compromise can bypass runtime defenses by modifying the trusted binary itself.

**Path:** Dependency/source/workflow/artifact substitution → build or submission with exposed release authority → trusted compromised package/payload.

**Control and failure:** Pinned source/features/lockfile/toolchain/SDK; review procedural macros/build scripts/native code and licenses; bounded isolated untrusted builds without signing secrets; protected release branch and workflow; separate exact-artifact approval; verify the declared release profile's expected signer, artifact/payload inventory and hashes; SBOM/provenance and reproducible unsigned output where achievable. Signing provider eligibility and policy remain external facts to verify.

Apply [section 19.6](#196-authenticated-artifact-content-and-consumer-trust)
to post-signing substitution and partial signature coverage: a valid carrier
signature alone cannot authorize excluded application data or a downstream payload.

Section 19.8's adopted in-app route requires TUF release authorization separately
from delivery and Windows publisher signing. A compromised host alone cannot
supply that authorization; compromise of sufficient trusted release/root roles
or an admitted external installation route remains a distinct risk. Qualify the
implemented boundary and role recovery before claiming this defense.

**Residual and owner:** Compromised authorized maintainers, signing provider or toolchain remain meaningful risks. Release/security owner defines recovery and rotation. **Verification:** CHECK-18/19/20/24, P0/P6/P7: wrong-source/wrong-publisher/tampered artifacts and untrusted workflow attempts fail; the approved exact candidate signs/installs normally. Independent reproducible builds remain optional under OD-05 §7.5.

#### THR-16 — Lifecycle interruption leaves no valid time owner

**Links:** REQ-3/9/11; BND-5/7/8. **STRIDE:** tampering/availability through transaction failure. **Reachability/impact:** normal upgrade failure or power loss can leave W32Time disabled while new services cannot run, or leave conflicting versions active.

**Path:** Install/upgrade/uninstall stage modifies services/privileges/W32Time → crash/reboot/denied subsequent action, or independent removal/Reset with the service already stopped and recovery pending → inconsistent global state without a usable recovery owner.

**Control and failure:** One complete package/product/version, protected durable staged journal, preflight in observation, quiesce/cancel old owner, validated handover and narrowly scoped recovery. Old-package removal during update does not enable W32Time between versions. Removal restores only product-owned prior state and respects subsequent admin/GPO changes. Repair preserves policy and consumed step budgets; Reset cannot erase the last mandatory recovery mechanism. Reboot-interrupted operations reconcile before new actuation. Missing required rollback/recovery blocks dependent mutations before takeover; a journal cannot retroactively make an unsupported installation safe. The retained MSI route additionally rejects disabled required rollback. [S57]

Under section 11.2, qualify running and already-stopped/crashed removal with the
same durable obligation pending at removal, independent activation and separate
clean-STOP/successor controls. Keep one-user, final/all-user removal, Reset and
update distinct. Dependency criteria retaining B cannot substitute for a usable
recovery path for A; B's correct normal-admission refusal must not strand A's
obligation. Observer-assisted restoration or artificial code retention supplies
no product recovery result.

**Residual and owner:** Severe OS/disk failure may require admin repair; selection of MSIX establishes no recovery mechanism or native pass. Installer/platform owner must demonstrate these guarantees for the supported package lifecycle. **Verification:** CHECK-13/23, P0/P6: fault at every mutation boundary plus upgrade/downgrade/repair/remove through supported entrypoints, Reset and last-user transitions; one coherent working version or visible recoverable failure; clean success installs all components and fully removes them together.

#### THR-17 — Valid old state restores obsolete trust or repeats consumed authority

**Links:** REQ-11/13; BND-6/7. **STRIDE:** tampering, repudiation. **Reachability/impact:** stale caches, backups or VM snapshots can reintroduce a validly encoded old floor, approval or step counter.

**Path:** Rolled-back state or duplicate journal stage → schema/integrity check accepts bytes → trust floor/step allowance/ownership reused.

**Control and failure:** Bind state to boot/product/engine/policy generations; monotonic per-session sequence and consumed-operation records; distinguish optional model cache from authoritative approval/journal; reject incompatible versions and reconcile side effects. Startup does not invent a fresh first-sync budget on every SCM restart. Restore/snapshot events invalidate mappings and reacquire.

**Residual and owner:** Ordinary protected files/DPAPI are not hardware anti-rollback counters. An administrator/offline snapshot can restore the whole observation environment. Security/platform owner must not advertise stronger rollback resistance. **Verification:** CHECK-12/15, P3/P4: old valid cache/journal and VM restore, interrupted write, disk-full; benign usable prior still improves acquisition without granting new step authority.

#### THR-18 — UI misrepresents trust or obstructs a safe decision

**Links:** REQ-7/12; BND-4. **STRIDE:** spoofing/repudiation of status; human-error path. **Reachability/impact:** stale snapshots, ambiguous green icons or inaccessible warnings can make a user believe time is secure/current when it is not.

**Path:** Malformed, stale or partially updated status; bootstrap warning hidden from screen reader → presentation → user makes consequential decision using false confidence.

**Control and failure:** Broker-owned coherent versioned status; explicit evidence age and authentication/agreement/uncertainty; bounded untrusted display strings; no control-character/log injection; separate admin confirmation from generic refresh. Native accessibility, focus preservation, keyboard/Narrator/UIA tests and non-color-only states. Do not expose secrets to make diagnostics look richer.

**Residual and owner:** A compromised same-user UI can always draw a false local screen; trusted service authorization prevents that screen gaining additional rights. Product/UI/security owner approves truthful wording and authority semantics. **Verification:** CHECK-14/17/22, P3/P5: source outage, stale/mixed snapshots, long/localized/bidi/control text and assistive-technology flows; valid status remains understandable and refresh does not authorize a step.

#### THR-19 — Repeated individually allowed corrections accumulate into large error

**Links:** REQ-1/11/13; BND-3/7. **STRIDE:** tampering. **Reachability/impact:** a compromised engine may remain inside each message's magnitude/rate limit while moving time persistently away from UTC.

**Path:** Sequence of small fresh valid proposals, restart-triggered renewed allowance or transient correction disguised as base frequency → broker accepts every request → unbounded cumulative phase displacement.

**Control and failure:** Broker applies both per-operation bounds and rolling monotonic/active-time **aggregate** budgets. The actuation ledger accounts for **all actually applied steps and rate-integrated phase**, including stable oscillator compensation; it does not sum requested values or exempt a correction because the engine labels it “stable.” Record combined rate, actual duration, absolute applied work where sign changes matter, renewal and same-boot consumed authority. Separate stable/transient policies may support legitimate oscillator discipline, but the combined rate and window damage envelope still apply and cannot reset through relabelling, policy reload or SCM restart. On exhausted authority, stop new automatic corrections and expose reacquisition/approval requirements. Exact ceilings and legitimate-drift allowances are P0/P4 decisions, not arbitrary permissive constants.

**Residual and owner:** Even an honest bounded oscillator compensation integrates over time; limiting finite windows cannot prove absolute UTC or eliminate slow malicious drift. A compromised engine can still lie within the selected envelope. Product/security/core owner must accept that authority or require a separate trusted time verifier at additional complexity. **Verification:** CHECK-3/10/12, P3/P4: many just-below-limit proposals, alternating sign, repeated resets, base/transient relabelling and clock rollback must not replenish budget; legitimate persistent oscillator correction and gradual drift changes remain usable within documented policy.

#### THR-20 — One approved installer becomes a privileged confused deputy

**Links:** REQ-4/9/13; BND-5/6/8. **STRIDE:** elevation of privilege, tampering. **Reachability/impact:** elevated package provisioning/helper actions can run with authority exceeding their input source; repair and maintenance are additional entrypoints even when first installation is safe. MSI custom actions remain one retained example of this boundary.

**Path:** Untrusted maintenance request, package/activation identity, command-line value, executable path, journal or rollback field → elevated lifecycle action → arbitrary process, service, registry or filesystem effect. The retained MSI route additionally exposes public properties, transforms and custom-action data.

**Control and failure:** Product-owned identifiers and installation roots, strict allowlisted properties and bounded action-specific data; reject unsupported transforms/configuration paths for privileged behavior; no shell interpreter or arbitrary helper path; protected helper with identity/integrity established from the verified package under section 19.5; scoped rollback record validated as strictly as forward execution. Validate in the privileged effect owner, not only in an unelevated UI sequence. Repair/uninstall reauthorize and validate rather than trusting historical input. Avoid advertised/per-user entrypoints that unexpectedly trigger privileged repair.

The [artifact consumer contract](#196-authenticated-artifact-content-and-consumer-trust)
also applies before helper/maintenance code turns file content into an action.
Unauthenticated certificate content supplies no command, destination or payload
authority merely because its containing executable passes a signature check.

**Residual and owner:** An authorized administrator can intentionally install arbitrary trusted/untrusted software; that is outside this boundary. The product must not turn a standard user's maintenance request into unintended elevated effects. Installer/security owner owns the lifecycle-action design. **Verification:** CHECK-13/15/18/23, P6: standard-user repair/maintenance requests, malformed operation/rollback data, wrong package identity, path replacement and normal complete install/repair/remove; forbidden external files/services/processes remain untouched.

#### THR-21 — Negotiated or resolved server endpoint becomes an unintended network destination

**Links:** REQ-8/13; BND-1/2. **STRIDE:** tampering, information disclosure/availability. **Reachability/impact:** a legitimate NTS-KE server can advertise another NTP address/port; DNS changes can resolve a configured name into an unexpected network zone.

**Path:** NTS-KE endpoint record or DNS result → engine network connection → scanning/polling of an unauthorized local, internal or unusual-port destination.

**Control and failure:** Explicit endpoint policy distinguishes TLS identity, negotiated NTP destination and administrator-approved network scopes. Validate port/address/hostname representation and final resolved destination before use, including reconnect and DNS rebinding. Permit legitimate configured LAN/private NTP deliberately rather than globally blocking private addresses; restrict redirects outside the approved scope. Network requests remain fixed NTP/NTS operations with strict budgets, not caller-supplied arbitrary payloads. Broker has no external network egress.

**Residual and owner:** DNS/NTS routing may legitimately change; overly narrow policy can break providers. Protocol/security owner must select a documented interoperable policy in P0/P2. **Verification:** CHECK-6/8/9/21, P2: redirected loopback/internal/unapproved port, IPv4/IPv6 alternate forms and DNS change; permitted negotiated endpoint and explicitly configured LAN server work.

#### THR-22 — Revoked privileges remain usable through a live session or stale token

**Links:** REQ-1/13; BND-4/5. **STRIDE:** elevation of privilege. **Reachability/impact:** delegation removal or a policy revision can leave an old connection holding previously sufficient authorization.

**Path:** Previously authorized pipe session/token → role removed or policy revoked → buffered request/long-lived session still invokes sensitive operation.

**Control and failure:** Authorize every sensitive operation; bind requests to current policy/security revision; invalidate affected sessions and outstanding approvals on product-policy revocation. Do not claim that re-reading the same Windows token reflects changes to Windows group membership: existing token semantics must be addressed through a supported revocation mechanism or documented session/credential refresh policy. Delegation may remain unavailable in v1 until this proof/decision is complete.

**Residual and owner:** Instant OS-account/group revocation and offline contexts may exceed the available mechanism. Security-policy owner resolves ASVS `v5.0.0-8.3.2` and related session clauses; documentation alone is not compliance. **Verification:** CHECK-2/3/4, P0/P3: remove product delegation during live session, old queued approval, logoff/relogin and policy revision; revoked action fails while a freshly authorized valid operation succeeds.

#### THR-23 — Mixed component versions or generations bypass current policy during update

**Links:** REQ-3/9/11/13; BND-3/5/7/8. **STRIDE:** tampering, elevation of stale authority. **Reachability/impact:** one package removes deployment fragmentation but processes, cached messages and old binaries can still overlap during replacement.

**Path:** Old engine/UI/helper still running, downgrade/rollback state, delayed correction → new broker/installer → incompatible or formerly valid action applied.

**Control and failure:** One product transaction quiesces the old engine/broker, binds protocol compatibility to product/policy/clock/engine generation, starts a single current owner, migrates state explicitly and refuses unsupported major versions. Rollback restores a compatible binary/state set without reopening consumed step authority. UI displays unavailable/updating rather than treating incompatible replies as fresh status. Never run old and new brokers simultaneously to maintain apparent availability.

For the adopted in-app route, apply [§19.8](#198-tuf-authenticated-direct-msix-updater): bind the user's one update intent to the exact eligible target, independently reverify at the privileged owner, retain accepted metadata progression across deployment failure and qualify recovery after the old packaged helper terminates. A stale UI result, package-signature success, OS request acceptance or loss of the old process cannot commit installation or refund authority. CHECK-9/12/13/15/18/23/25/27 cover the associated trust, time, custody and lifecycle cases.

**Residual and owner:** Administrator-launched copied binaries remain possible; mutual service identity and generation checks must make them ineffective at privileged boundaries. Installer/platform owner defines allowed version transitions. **Verification:** CHECK-3/12/13/23, P3/P6: delayed old proposal, live old UI, supported upgrade/rollback, unsupported downgrade, reboot between replacement stages; only one current owner can act and valid post-update use recovers.

#### THR-24 — Valid-looking numeric input becomes a wrong signed or scaled correction

**Links:** REQ-8/10/11/15; BND-1/3/7. **STRIDE:** tampering through representation; also accidental correctness risk. **Reachability/impact:** crafted wire timestamps, era ambiguity or ported sign/unit conversions can turn a bounded-looking value into a very large or wrong-direction effect.

**Path:** NTP-era wrap, precision/dispersion overflow, NaN/infinite estimate, integer truncation, sign error or ppm/unit mismatch → core/proposal/backend conversion → incorrect clock step/rate.

**Control and failure:** Distinct domain types; checked integer/fixed-point subtraction; finite bounded floating outputs; explicit era/date policy; public offset sign; single reviewed conversion boundary; broker validates post-conversion representable operation and acknowledges actual application. No reliance on an unchecked cast or on the same implementation calculating its own test oracle.

**Residual and owner:** Numerical correctness cannot be inferred from Rust memory safety or lint success. Core/platform owner must qualify selected algorithms and Windows backend together. **Verification:** CHECK-6/7/9/10, P1/P4: independently calculated vectors, 2036 wrap, extreme boundary values, finite/NaN/overflow cases and real Windows positive/negative effects. Known fixture T1=0, T2=70, T3=80, T4=110 ms requires +20 ms offset and 100 ms network delay; legitimate near-boundary corrections remain representable and correctly directed.

#### THR-25 — A checked representation differs from the value that reaches an effect

**Links:** REQ-2/5/8/13/15; BND-1/3/5/7/8. **STRIDE:** tampering, elevation through validation bypass, denial of service and information disclosure. **Reachability/impact:** an ordinary caller or compromised engine can submit bounded-looking JSON; corrupted state or a migration can reach the same constructors. The defect appears when one representation is checked but another is consumed, or a derived/mutable construction path bypasses the check.

**Path:** Duplicate/escaped keys lost in a generic map, unknown keys silently erased, positional array accepted as a record, null/default ambiguity, trailing document, float-based numeric validation or alternate Deserialize/From/Default/mutation path → apparently validated policy/proposal → unintended protected state or clock effect. Oversized input/error accumulation can exhaust resources before the semantic validator runs; raw validator reports can expose secrets.

**Control and failure:** The one admission path in section 6 directly decodes bounded bytes into strict object-only DTOs, consumes the complete frame, constructs private domain values through canonical fallible conversions and passes only those outputs forward. All boundaries use the same field semantics but perform their own receiving-side validation. Current caller authority, ownership, generations, freshness and cumulative budgets remain separate effect guards. Bounded redacted errors and fail-atomic updates prevent amplification or partial activation. No panic-based parser or default-on-invalid critical state.

**Residual and owner:** Source review and type wrappers cannot prove parser correctness, numerical truth, or current OS authority. Unknown dependency defects and truthful-looking false UTC from an engine remain possible within the existing residual model. IPC/domain owners qualify representation preservation; platform/security owners qualify the protected effect. **Verification:** CHECK-25 with CHECK-2/3/10/15/17/20, P1/P3/P4: directly exercise every construction/decoding path, escaped duplicates, object/array alternatives, null/missing, trailing data, exact integer neighbors, finite computation, bounded resource/error output, and valid-shaped unauthorized/stale operations. Each rejection has no forbidden effect; independent valid neighboring requests still work. THR-24 continues to own the numerical algorithm and backend sign/unit failure path.

#### THR-26 — Native work survives cancellation and escapes bounded admission

**Actor and precondition:** A hostile endpoint, failed DNS/revocation service or local refresh/cancellation flood causes the engine to submit slow blocking work. A dependency owns a worker that cannot be interrupted merely by dropping its awaiting future.

**Path and protected effect:** Request admission releases its slot on timeout while native work continues; replacement requests accumulate workers, queued allocations or network retrieval. A late result can also enter a new generation if only the original request was checked. Availability, truthful status, endpoint policy and fresh correction proposals are affected across BND-1/2/3; native certificate retrieval adds destinations to the existing THR-21 path.

**Required controls:** Admission occurs before submission. A bounded owned permit stays with the actual job until it returns, including after caller cancellation. Bound payload bytes, queued jobs, worker count and retry attempts separately. Do not create replacement pools for stuck work. Use monotonic request deadlines, current-generation checks at result consumption and broker effect guards. Explicitly qualify direct/delegated certificate-retrieval policy and bounded stop/escalation under the real service identity. See sections 17.1 and 18.7.2. [S73, S80, S81]

**Residual and owner:** A non-terminating native call can consume a slot until controlled process termination; cancellation is not forced thread termination. Availability may degrade to visible holdover/Blocked. Engine/platform/security owners retain that residual and preserve broker cleanup independently. **Verification:** CHECK-27 with CHECK-8/9/11/12/21: block a certificate/DNS fixture beyond the deadline, cancel and flood replacements, change generation and stop the service. Observe fixed worker/queue/byte limits, no stale proposal or unauthorized network effect, bounded diagnosed shutdown, and recovery once a slot or process is safely restored. After bounded recovery restores capacity, an independent normal request must complete within the documented budget.

### 14.7 Attack chains that determine the design

#### 14.7.1 Network compromise to machine clock authority

An NTP/NTS parser or dependency bug first compromises the engine. Effective privilege removal and process/token DACLs must stop direct clock calls, broker injection and privileged file replacement. The attacker then has the legitimate proposal interface; broker ceilings, aggregate budgets, generations and approvals constrain that interface. This stops arbitrary OS authority, but it still does not prove the engine's time is true. Claiming otherwise would erase the principal residual of the architecture.

#### 14.7.2 Bootstrap manipulation to false authenticated confidence

An attacker suppresses normal secure acquisition, supplies a chosen plain date and presents an expired compromised certificate. The design first avoids this branch with saved authenticated state/cookies, requires explicit opt-in, retains identity/chain checks and keeps provisional time local. The attack remains possible within some allowed trust/date assumptions. No wording such as “two backups guarantee secure recovery” is permitted. Testing must verify both the prevented clock writes and the residual cryptographic limitation.

#### 14.7.3 Ordinary user to elevated lifecycle effect

A user controls a pipe name, maintenance request, temporary path or rollback representation. Genuine endpoint identity and operation-specific token checks stop IPC spoofing; fixed lifecycle verbs/paths and privileged-side validation stop arbitrary maintenance effects. One-package installation improves version and lifecycle coherence but concentrates machine changes at privileged deployment boundaries, so provisioning inputs and rollback receive the same scrutiny as broker IPC. Public properties and transforms remain additional inputs if the retained MSI route is revisited.

#### 14.7.4 Benign crash to persistent time error

A finite transient slew exists only in user-mode bookkeeping while Windows maintains a rate. Broker death removes that bookkeeping owner; an impatient restart that blindly resets may then overwrite a successor. The correct path is measured recovery plus current ownership proof, with a visible blocked state on ambiguity. A process timer called a “lease” does not make this kernel-enforced.

### 14.8 ASVS relationship

The full [ASVS applicability worksheet](asvs-5.0.0-applicability.md) remains the clause-level inventory. A 26-scenario threat model does not replace its 345 requirements. All relevant L1/L2/L3 clauses and stronger conditions embedded in lower-level entries remain in scope. The following confirmed identifiers connect this revision to the existing mapping; they are not new compliance claims.

| ASVS 5.0.0 ID | Relationship to this model | Current planning treatment |
| --- | --- | --- |
| `v5.0.0-2.3.4` | Exclusive clock ownership, THR-13/16/23 | Native adaptation; clock resource ownership needs real Windows evidence |
| `v5.0.0-8.2.1` | Per-operation authorization, THR-5/6/20 | Direct applicability; token authorization precedes effect |
| `v5.0.0-8.3.2` | Live-session permission revocation, THR-22 | Needs explicit mechanism/decision; stale token refresh is not assumed |
| `v5.0.0-12.3.2` | Certificate validation with provisional date, THR-4 | Needs explicit bootstrap-policy decision; default strict validation retained |
| `v5.0.0-12.3.5` | Mutual local service identity, THR-5/7 | Native adaptation; SID-secured pipes are not literal PKI equivalence |
| `v5.0.0-15.1.5` | Document dangerous clock/installer behavior, THR-5/12/19/20 | Direct applicability; this model contributes design documentation only |
| `v5.0.0-15.2.5` | Separate dangerous capabilities, THR-5/14/20 | Direct applicability; runtime isolation remains unproven |
| `v5.0.0-16.5.4` | Fatal fault versus continuing unsafe privileged state, THR-12 | Needs explicit fail-stop/recovery interpretation, not silent conformance |

Packaging consolidation does not resolve hardware-backed secrets, continuous device posture, all-connection encryption, revocation, PKI internal authentication or logging/availability interpretation gaps already recorded in the worksheet. It also does not justify changing those rows to “passed.”

#### 14.8.1 Bounded applicability delta for THR-19–THR-24

The revision 1.1 IDs below were checked against both the then-current worksheet and the pinned canonical JSON. Those verification additions preserved the then-current dispositions and all classification/implementation/evidence statuses. They remain intact. The explicit revision 1.4 full-review reconciliation in section 14.8.4 is separate; no planned verification is promoted to executed evidence.

| Threat | Exact affected ASVS IDs | Why affected | Precise planned verification addition |
| --- | --- | --- | --- |
| THR-19 | `v5.0.0-2.1.3`, `v5.0.0-2.3.2`, `v5.0.0-2.2.3` | Documented limits must cover the sequence and combined effect, not just individually valid fields/requests | CHECK-3/10/12: repeated just-below-limit corrections, alternating signs, actual applied rate integration, relabelled stable compensation and restart must consume the same bounded aggregate authority; legitimate oscillator discipline has an independent acceptable trajectory |
| THR-20 | `v5.0.0-2.2.1`, `v5.0.0-2.2.2`, `v5.0.0-8.2.1`, `v5.0.0-8.3.1`, `v5.0.0-8.3.3`, `v5.0.0-13.2.2`, `v5.0.0-15.4.2` | Package provisioning/maintenance/rollback data crosses into a more privileged intermediary and can race privileged filesystem effects | CHECK-13/15/23: hostile requests, wrong package identity, rollback records and user-controlled paths through actual install/repair/remove entrypoints cannot trigger arbitrary service/file/process effects; forward and rollback use effective caller/operation authority and stable validated handles; normal complete lifecycle succeeds. MSI properties/transforms remain format-specific controls if that route is revisited |
| THR-21 | `v5.0.0-13.1.1`, `v5.0.0-13.2.4`, `v5.0.0-13.2.5` | DNS and negotiated NTP destinations are outbound-resource choices even when received through authenticated TLS | CHECK-6/8/9/21: denied negotiated/resolved loopback/internal/out-of-scope address or port, DNS rebinding and reconnect produce no unauthorized network operation; explicitly approved LAN and legitimate permitted negotiated destinations succeed; retain existing native-adaptation treatment where applicable |
| THR-22 | `v5.0.0-8.3.2`, `v5.0.0-8.2.1`, `v5.0.0-8.3.1` | A valid old session/token can preserve permissions after policy or role removal | CHECK-2/3/4: revoke delegation during a live real IPC session and before queued sensitive action; test product-policy revision separately from existing Windows token group membership; prohibit effect after effective revocation and record any unresolved literal immediate-revocation gap without calling a later correction equivalent |
| THR-23 | `v5.0.0-2.3.1`, `v5.0.0-2.3.3`, `v5.0.0-2.3.4`, `v5.0.0-15.4.2` | Install/update ordering, coherent rollback and exclusive ownership constrain which generation may perform effects | CHECK-3/12/13/23: old delayed proposal and mixed-version helper/UI cannot mutate the new generation; fault/reboot at upgrade stages leaves one valid owner or explicit blocked recovery; rollback restores compatible state without replenishing consumed authority; successful permitted upgrade remains usable |
| THR-24 | `v5.0.0-2.2.1`, `v5.0.0-2.2.3`, `v5.0.0-15.3.5` | Correct types and related numeric bounds must survive wire/core/IPC/backend conversions | CHECK-6/7/9/10: independent era/overflow/NaN/unit/sign vectors and actual positive/negative Windows effects; validate post-conversion representability and actual acknowledgement; valid near-boundary values still work |

No web redirect or HTTP parser clause is repurposed merely because NTS has an endpoint negotiation mechanism; the matching existing communication-resource controls are the relevant rows. Native clock ownership remains an explicit adaptation of limited-resource locking, not a literal theater-seat transaction claim.

#### 14.8.2 Validation-contract delta for THR-25

DEC-18 and CHECK-25 refine existing input, authorization, resource and error controls. The exact IDs and clause-specific additions are recorded in the companion worksheet; revision 1.2 preserved the then-current applicability, level, owner-decision and unimplemented/unexecuted status fields. Revision 1.4's explicit corrections are separate. A crate selection is not an ASVS control pass.

| Contract area | Exact ASVS 5.0.0 IDs | Planned verification refinement |
| --- | --- | --- |
| Documented representations and limits | `v5.0.0-2.1.1`, `v5.0.0-2.1.3` | Freeze per-boundary byte/element/depth/error limits, field/null/default/unit rules, permitted versions and failure behavior before implementation of that input |
| Canonical typed admission at the service | `v5.0.0-1.1.1`, `v5.0.0-2.2.1`, `v5.0.0-2.2.2`, `v5.0.0-2.2.3`, `v5.0.0-15.3.3`, `v5.0.0-15.3.5` | Decode once; reject ambiguous/extra/duplicate/positional input and generic protected-field patches; use checked output and exact integer constructors; validate related fields and every alternate construction path directly at the receiver |
| Resource and flow admission | `v5.0.0-2.3.1`, `v5.0.0-2.3.2`, `v5.0.0-2.4.1` | Well-shaped out-of-order actions still fail; cap allocation/work before growth and repeated invalid requests/error amplification; legitimate bounded flows succeed |
| Current authority and destination use | `v5.0.0-8.2.1`, `v5.0.0-8.3.1`, `v5.0.0-13.2.4`, `v5.0.0-15.4.2` | Valid DTOs cannot grant caller rights, preserve stale policy authority, bypass resolved/negotiated destination rules or separate a resource check from its effect |
| Safe observable failure | `v5.0.0-16.2.5`, `v5.0.0-16.3.3`, `v5.0.0-16.4.1`, `v5.0.0-16.5.1`, `v5.0.0-16.5.3` | No raw rejected values/secrets or injected error fields in diagnostics; bounded useful bypass events; whole-operation failure with no permissive default or partial effect |

#### 14.8.3 Dependency and native-integration delta

Revision 1.3's DEC-19 and CHECK-26/27 extended planned verification for **23 existing clauses**, preserving the then-current applicability, owner-decision, implementation and evidence fields. Revision 1.4 explicitly reconciles stale scope fields without altering those historical additions. THR-26 adds a native-work lifetime path; dependency provenance, secret handling and Windows integration also refine existing threats. The complete clause-specific additions are in the companion worksheet.

| Area | Exact ASVS 5.0.0 IDs | Evidence refinement |
| --- | --- | --- |
| Dependency lifecycle, origin and surface | `v5.0.0-15.2.1`, `v5.0.0-15.2.3`, `v5.0.0-15.2.4` | Exact graph/source/artifact/feature checks, remediation deadlines and positive/negative release-gate fixtures |
| Encapsulation and privilege | `v5.0.0-15.2.5`, `v5.0.0-13.2.2` | Actual service tokens, narrow native ownership, dependency placement and effective protections |
| Resource and scheduling limits | `v5.0.0-15.2.2`, `v5.0.0-2.4.1`, `v5.0.0-13.2.6`, `v5.0.0-15.4.4` | Retained job permits, bounded submission/bytes/retries, lifecycle responsiveness and recovery from saturation |
| Shared ownership and fresh effects | `v5.0.0-15.4.1`, `v5.0.0-15.4.2`, `v5.0.0-15.4.3`, `v5.0.0-2.3.2` | SCM callback lifetimes, no unsafe thread termination, stale-result rejection and current authority |
| TLS and retrieval policy | `v5.0.0-12.3.2`, `v5.0.0-13.2.4`, `v5.0.0-13.2.5` | Actual Windows service-account trust/revocation/date behavior and direct/delegated destination policy |
| Diagnostic metadata, destination and secrecy | `v5.0.0-16.2.1`, `v5.0.0-16.2.2`, `v5.0.0-16.2.3`, `v5.0.0-16.2.4`, `v5.0.0-16.2.5` | Protected Windows channels, wrong-clock correlation, bounded retention and redacted structured data |
| Bypass and failure events | `v5.0.0-16.3.3`, `v5.0.0-16.3.4` | Observable TLS/policy/saturation/stale-result failures without secret output or blocked clock cleanup |

#### 14.8.4 Full independent review reconciliation

Revision 1.4 changes six HTTP-related rows from Proposed N/A to Needs decision: `v5.0.0-4.2.1`, `v5.0.0-4.2.2`, `v5.0.0-4.2.3`, `v5.0.0-4.2.5`, `v5.0.0-12.2.1` and `v5.0.0-15.3.2`. OPEN-8 must establish actual direct/delegated retrieval ownership, HTTP versions, message framing, URI/header limits, transport and intended redirects before the held route is admitted. This does not turn NTP/NTS-KE into HTTP or introduce a web server. Server-only exclusions are narrowed to their literal surfaces.

`v5.0.0-11.5.1` changes from Directly applicable to Needs decision because requested legacy NTP support needs an explicit entropy deviation under OPEN-9. The NTS UID and other eligible security values retain their CSPRNG and minimum-entropy obligations. `v5.0.0-1.2.3` now records the already-selected JSON contract, and `v5.0.0-6.1.3` names broker-mediated status. Six server/sensitive-action rationales and the sensitive-query rationale are made precise. The worksheet lists every changed field and current planned verification; original verification and all earlier additions remain. No row is marked implemented, executed or conformant.

### 14.9 Verification plan and evidence required

Every scenario's `CHECK-N` reference is a planned test family. Execution records must include actual entrypoint, attacker identity/input, legitimate neighboring input, independently derived expected result, forbidden side effect, target build/configuration, observed effect, resource bounds, and cleanup outcome. A mock token or clock cannot qualify the OS authorization/actuation boundary. A passing reject-all stub cannot qualify protocol recovery.

| Gate | Required evidence before proceeding | Threats primarily covered |
| --- | --- | --- |
| P0 service isolation | Actual service/UI tokens; prohibited clock/injection/token access denied; broker legitimate bounded probe works under disposable-VM experiment limits | THR-5/6/14 |
| P0 mutual IPC identity | Real pipe/RPC impostor, restart and PID-reuse tests; unauthorized operations fail and genuine connection works | THR-6/7/22 |
| P0 clock/lifecycle | Backend units/sign/quantization; pre-write ownership; finite-slew failure envelope; complete-package handover and rollback | THR-11/12/13/16/24 |
| P1/P2 protocol/core | Independent numeric oracle, malformed/replay/adversarial sources, NTS downgrade and explicit bootstrap residual cases, negotiated destination policy | THR-1/2/3/4/21/24 |
| P1/P3 input contract | Real selected decoder/constructor paths, unknown/duplicate/object/null/integer/trailing cases, bounded error/resource behavior and successful neighboring controls | THR-25; supports THR-1/8/17/24 |
| P0/P2/P3 dependency/native integration | Exact compatible source/feature graph; Windows trust/egress policy; non-preemptible verification isolation, retained admission permits and actual callback/shutdown lifetimes | THR-15/21/26; supports THR-2/3/8/10/11/12/14 |
| P3/P4 broker/state | Real authorizations, cumulative budgets, duplicate/late operations, partial acknowledgements, persistence path attacks and rollback | THR-5/6/8/9/11/12/17/19/22 |
| P5 UX | Real keyboard/UIA/Narrator and status trust/freshness scenarios; admin consent and update/removal messaging | THR-18/23 |
| P6 package/release | One complete artifact authenticated under its declared section 19.5 profile, all supported install/update/repair/remove paths, hostile maintenance inputs, effective mitigations and canary DLL tests | THR-9/14/15/16/20/23 |
| P7 exact candidate | Evidence matches final unsigned/signed artifact identities, dependencies, settings and Windows support matrix; open risks and ASVS decisions explicitly resolved | All; no substituted evidence |

All clock-changing experiments run in disposable Windows VMs with bounded known initial ownership, maximum raw API value/phase/rate, duration/count, independent observations and a stop/recovery procedure. Never use the user's real workstation as a speculative clock test bed. No such experiment was executed to create this document.

### 14.10 Open decisions and risk ownership

| Decision | Required resolution | Owner and gate |
| --- | --- | --- |
| Broker correction envelope | Per-step and rolling aggregate budgets; stable compensation rate/age; large date recovery policy; behavior at exhausted limits | Product/core/security, existing OPEN-5, P0/P4 |
| Engine trust residual | Whether bounded within-policy UTC deception is acceptable or warrants an additional independent verifier | Product/security, OPEN-5, before production actuation |
| Genuine IPC identity and revocation | Race-safe mutual identity; product revocation versus Windows group-token lifetime; delegation availability | Platform/security, OPEN-4/9, P0/P3 |
| Bootstrap trust | Absolute date/era range, saved floor policy, one/two helper mode, retained provenance and expired-key residual | Product/security/protocol, OPEN-6/8/9, P0/P2 |
| Egress/negotiation policy | Legitimate NTS redirection, approved LAN/private targets, DNS rebinding/reconnect behavior | Protocol/security, OPEN-8, P0/P2 |
| Crash/ownership limits | Measured restart envelope; ambiguous successor behavior; rate cleanup recovery instructions; leap owner | Platform/core, OPEN-7, P0/P4 |
| Package maintenance authority | Supported MSIX provisioning/recovery mechanism, bounded action inputs, rollback schema and version transitions | Installer/security, OPEN-12/14, P0/P6 |
| Signing and release trust | Direct-distribution build/signed/delivered identity, protected roles/workflow, package/catalog and installed-file integrity, project-specific helper admission and compromise response | David Osipov/release/security, OPEN-11, P0/P6 |

No entry in this table is a request to stop planning. It identifies the fact or authorized decision needed before a specific implementation/release claim. The current model supports bounded P0 experiments; it does not authorize broad clock mutations, accept residual risks, or certify the product.

### 14.11 Review and maintenance

Reopen the model when the service account, IPC mechanism, cryptographic provider, source policy, provisional-time verifier, correction limits, package format, updater, dependency tree, state schema or Windows support matrix changes. Adding remote management, a plugin mechanism, arbitrary export paths, user-installed trust anchors or a third-party UI runtime creates new surfaces and requires an explicit delta review.

Before release, the independent reviewer checks the complete input-to-effect paths and at least one cross-component attack chain. Reviewer agreement records readiness for the next bounded phase; risk acceptance remains with the product/security owner. Evidence status stays **not implemented / not executed** until the actual candidate and enforcement mechanism have been tested.

---

## 15. Exploit protection and DLL loading

### 15.1 Build-time and runtime protection are complementary

Apply mitigations per executable and verify their effective state. A linker option, manifest entry or successful API call is not enough to establish complete protection. Some protections require compiler instrumentation; others depend on CPU, OS, dependencies or the APIs used by a particular process. [S29]

| Protection | Required qualification target | Evidence and compatibility rule |
| --- | --- | --- |
| DEP/NX | All executables; non-executable data and stacks | Inspect PE characteristics and effective process policy; do not allocate executable writable memory |
| ASLR/high-entropy ASLR | All supported native executables; relocations retained | Verify `/DYNAMICBASE`, `/HIGHENTROPYVA` where supported, PE metadata and actual loading behavior |
| Control Flow Guard | Rust `-C control-flow-guard=yes` plus compatible linker CFG | Verify instrumentation, function tables and linked-library coverage; metadata-only mode is insufficient |
| CET shadow-stack compatibility | The selected bundled-LLD x64 vector uses `/CETCOMPAT` and `/CETCOMPATSTRICT` | Inspect both extended image bits and require strict effective enforcement on the supported hardware/OS class. Marking is not runtime proof; v3 does not imply CET hardware |
| Restricted static imports | `/DEPENDENTLOADFLAG:0xA00` for the common build; tighten to `0x800` where the role's actual import closure permits | Inspect the emitted load-config field, actual dependency paths and valid/denied loads; this does not replace runtime DLL policy |
| Reduced switch jump-table generation | Stable Rust `-C jump-tables=no` in the Windows target vector | Applies to rebuilt Rust code; supplied std/native/assembly code may retain tables. It is not complete JOP prevention or a substitute for CFG |
| Dynamic-code prohibition | Broker and engine; UI if its complete accessibility stack permits it | No JIT needed; apply early and verify actual denial of test allocation/execution paths |
| Extension-point restrictions | Services; assess UI compatibility separately | Validate required system and assistive-technology integration |
| Strict handle checks | Services and UI after qualification | Treat invalid handle use as a defect; verify failure and clean valid operations |
| Image-load restrictions | No remote or low-integrity images; prefer trusted system locations | Check effective process policy and imports/dynamic loads |
| Win32k syscall restriction | Headless services if all required APIs work | Never apply blindly to the GUI, which needs windowing functions |
| Child-process restriction | Broker and engine, which should not launch children | Installer/helper is separately launched through approved UI/OS flow; prove no service dependency needs child execution |
| Heap corruption termination | All applicable processes | Fail safely rather than continue with corrupted state; qualify recovery |
| Signature-only image policy | Qualify the selected MSIX per-role CIG target under section 15.4 and the MSIX hardening plan | Exact Microsoft/Store/WHQL signer modes and DLL closure matter; this is not an arbitrary allowlist of our publisher or a package-identity check |

Rust's CFG option is documented, but complete coverage must include linked code and the selected standard-library build. Inspect the actual shipped toolchain rather than assuming all prebuilt dependencies are instrumented. If rebuilding the standard library is needed, qualify that controlled toolchain separately; do not silently introduce an unpinned nightly compiler to satisfy a flag. Microsoft's CFG requires compatible compiler/linker output, and `/CETCOMPAT` currently concerns x64. [S30, S31, S32, S35]

Set supported runtime policies as early as practical and read back effective policy. Late policy cannot retroactively secure every module already loaded before application startup. Maintain a mitigation manifest per binary and OS/architecture: required, supported/enforced, unsupported with reason, or incompatible with a documented necessary feature. Every applicable protection is required for the final product; unimplemented or untested means open work, not an optional control. A required unavailable control blocks the relevant release profile. Hardware-conditional enforcement must be enabled on the supported class without silently expanding the v3 CPU floor; accurately record unavailable hardware and its remaining protection limits.

Section 15.4 defines the role, activation phase, failure handling and evidence fields for that manifest. Strict CFG is a required target wherever the complete executable-module graph supports it; it is not an implied consequence of the ordinary CFG compiler flag. Qualify that graph and resolve incompatible dependencies rather than indefinitely retaining a weaker setting as a preference. The selected flags and concrete toolchain exclusions are maintained in [hardening §6.2–6.3](windows-time-development-hardening.md#62-target-specific-windows-compilerlinker-settings).

The binary-signature mitigation is particularly easy to misstate. Store catalog trust does not prove that every image satisfies the exact selected CIG mode, and a valid SignPath-signed executable does not automatically admit its own publisher-signed DLLs. UI accessibility tools may also need compatible interaction. Keep precise loading/ACL controls and qualify the MSIX hardening plan's exact signer modes on the intended installed artifact. [S33]

### 15.2 DLL and executable search safety

Install services only in administrator-protected locations. Quote absolute service executable paths and choose a protected working directory. Ordinary users and the network engine must not modify code directories. Do not run an elevated service from Downloads, a user profile, an extracted portable folder or a writable temporary directory.

Avoid optional app DLLs and plugins where static linking is practical and license-compatible. Inventory every remaining imported/dynamically loaded module. Use full trusted paths or explicit `LoadLibraryEx` search flags for system DLLs; configure `SetDefaultDllDirectories` early. Do not depend on CWD, user PATH, relative executable names or implicit user-writable search directories. Safe DLL search mode alone is insufficient. [S34]

Early imports load before application initialization, so late API calls alone do not prevent every sideloading path. Inspect release imports, delay loads, packaged dependencies and helper activation. For the selected MSIX profile, bind package/catalog trust and actual loaded files to the expected installed package and approved release before protected admission. Keep executable code in immutable package locations and mutable state outside them; qualify the exact package-integrity and CIG mechanisms in [the MSIX plan, sections 3.1–3.4](plans/windows-msix-store.md). Rust crates linked into an executable are not separate runtime DLLs; inspect the emitted PE and native/provider loads instead of treating Cargo dependencies as a DLL inventory. Retained MSI profiles separately qualify their signature/installed-file and custom-action paths under section 19.5. Neither self-signature checks nor a colocated attacker-writable hash substitutes for protected installation paths.

The selected static-import mask `0xA00` permits application-directory and System32
search for that loader mechanism. The application directory must be protected;
ordinary assets do not justify app-local executable dependencies. Require the
narrower `0x800` System32 search where the final role/import closure allows it;
otherwise record the exact necessary app-local modules. LLD accepting the flag
does not prove it emitted `DependentLoadFlags`: inspect the real load config.
Package-graph resolution, delayed/explicit loads and legitimate CRT/provider
loads retain their own checks. Standard packaged-app search already omits the
ordinary unpackaged CWD/PATH fallbacks; do not claim this flag newly fixes them
for every MSIX path. See the pinned sources and controls in hardening §6.3.

Qualification places harmless canary DLLs in controlled user-writable candidate directories in a disposable VM, then exercises all entry points from different working directories. Observe actual loaded module paths using Windows tooling. The valid dependency must still load; a test that prevents the application from launching is not a passing security control.

---

### 15.3 Integration with Windows security and management

For service and diagnostic metadata, apply the [canonical field contract](plans/windows-package-metadata.md#12-service-and-diagnostics-metadata-refinement--7-november-2026)
and existing W11-W05/W11-W08/W11-W10 owners. Stable service/provider identity,
localized display/purpose text, configured behavior and runtime observations are
different facts. Inspect actual installed SCM resource resolution and event
publisher/message rendering across legitimate servicing. Catalogue membership
grants no configuration authority, account, privilege, channel or counter feature;
generated strings and observed metadata authenticate neither executable nor caller.


Windows integration means using the host's identities, protection and management facilities correctly. The `windows` bindings expose these facilities; they do not enforce a correct policy automatically. Keep the following ownership contract with the complete installer and narrow platform adapters. [S71, S89–S91]

| Facility | Product owner and intended behavior | Required evidence / limitation |
| --- | --- | --- |
| SCM, service identities and privileges | Installer configures own-process services, service SIDs and required-privilege allowlists; platform adapter inspects actual tokens | CHECK-1/27 proves engine clock/debug/injection rights are absent and broker rights are narrow. A service SID is not an AppContainer, and service configuration rights remain administrative |
| Object ACLs and private IPC | Installer protects code/state/service objects; broker owns authenticated local endpoints, non-inherited handles and current rights | CHECK-2/3/15 tests real caller/server identity, remote rejection, creation races and protected effects. A library's convenient pipe defaults are not the contract |
| Protected optional-secret storage | Section 12.1.2's qualified CNG VBS root-set candidate, separately qualified fresh-state TPM route, or explicit NoPersistentCache under current policy; final service identity, no UI prompts | CHECK-1/9/15/16/17/25/27 qualify key origin/reopen, separate object/file ownership, authenticated exact snapshots, fallback/recovery and final process profile. DPAPI/DPAPI-NG are comparison alternatives, not automatic persistence fallback; no plaintext escape |
| Windows crypto and entropy | Engine provider uses qualified CNG/OS facilities and checked error handling | No new crypto privileges or product-level FIPS claim. Explicit provider/algorithm policy and secret lifetimes remain necessary |
| Modern Windows Event Log | Installer owns provider resources and a protected product Operational/Admin channel, or an explicitly chosen Application channel; diagnostics writes fixed structured events | Stable IDs for lifecycle, denied privileged operations, policy changes, trust failures and correction decisions; bound retention, ACLs and rate. Do not request `SeAuditPrivilege` or imply arbitrary writes to Windows's Security log. Failed logging cannot block safe clock cleanup |
| ETW | Optional measured performance/diagnostic provider; disabled events must be inexpensive | Not a substitute for persisted operational events. Test enabling/filtering/unregistration, permissions and redaction; no packet/key/cookie dumps |
| Defender Firewall / applicable WFP policy | Installer owns product-scoped policy; engine also applies application-level destination admission, broker has external networking denied | Default outbound allow plus a few allow rules is not an allowlist. Windows block precedence means blanket-block-plus-allow-exceptions is not automatically correct. Qualify service SID scope, IPv4/IPv6, DNS/NTS negotiation and delegated certificate retrieval without changing machine-wide policy or adding a kernel driver |
| Package/catalog trust, Authenticode, SmartScreen, Smart App Control and App Control for Business | Qualify the directly distributed MSIX's identity, content trust, actual loaded code and supported host policies. Retained MSI profiles follow section 19.5 if later selected | Signature establishes integrity/publisher evidence, not helper authority or guaranteed host acceptance. Qualify install/run/update/repair/removal and approved recovery paths. Do not install broad enterprise allow policies to bypass an existing deny decision |
| Defender, Memory Integrity and other host protections | Test the actual release with the declared supported protections enabled | No antivirus exclusions or disabling host security as a product requirement or performance shortcut. Managed-policy incompatibility produces a useful diagnosed failure |

**Service-network candidate:** qualify `INetFwServiceRestriction::RestrictService`
and its distinct Windows Service Hardening rule collection within the existing
broker-denial/engine-restriction policy before custom WFP management. Preserve
each service's selected SID/token profile; copying a sample's
`serviceSidRestricted = FALSE` would not qualify the restricted engine. Observe
actual rule activation, IPv4/IPv6 effects, delegated retrieval and managed-policy
conflicts; ordinary block/allow precedence remains as stated above. Custom WFP
needs a demonstrated gap and its own object/lifetime design, including whether
denial survives its owner's exit. The [network-confinement research](plans/windows11-integration.md#3-constrain-service-networking-with-a-windows-owned-mechanism)
adopts no policy mutation, driver or machine-wide rule.

Current Smart App Control guidance supports trusted RSA and ECC signatures; older RSA-only advice is not the basis for the signing plan. The free SignPath route remains conditional on acceptance and exact release signing, and has no special exemption from Windows reputation or enterprise policy. [S91]

Use event metadata that remains meaningful while the clock is wrong: UTC plus time-quality/generation, monotonic sequence and operation correlation where appropriate. Persisted log timestamps do not prove correct UTC. Event-channel readers, writer permissions, clear/export authority, retention and failure behavior are part of the diagnostics inventory; no extra always-running logging service is required.

Native UI integration follows section 16's selected Slint replacement under
OD-13; the old Win32-control adapter is retained as unexported historical source.
Qualify the exact Slint backend/renderer, manifest, DPI, theme, control semantics
and Windows UIA provider; toolkit or binding availability supplies no application
accessibility evidence. Keyboard, Narrator, contrast, text scaling and DPI
qualification retain the D1/D3 re-entry gates in §16.5. Keep narrow Windows
adapters for required manifest, power, network, SCM and other OS facilities.
Native notifications feed the single-owner event model at their admitted stage.
Avoid WMI polling and routine PowerShell/`sc.exe` subprocesses for APIs already
exposed by the adapter. [S90]

### 15.4 Per-process mitigation profiles and startup admission

**29 October 2026 refinement:** the supplied PDFCraft hardening proposal sharpens WIN-3/WIN-4 and CHECK-16; it does not adopt PDFCraft's dependency graph, static-CRT choice or process topology. NevroTick already separates network parsing from privileged clock effects. Use the existing `windows-platform` adapter and small role-specific policy tables; no new security framework, resident checker or user-facing mitigation switches are required. These are implementation/qualification contracts, not observed application protection. UI-M0 keeps section 16.5's scope and deferrals.

**MSIX hardening target, reconciled 21 November 2026:** use the strongest supported controls compatible with each role's required work, as specified in [the MSIX plan, sections 3.1–3.4](plans/windows-msix-store.md). OD-05 §7.9 requires direct-artifact qualification of the former Store-dependent image-admission assumptions; ordinary publisher trust does not establish Store-signer admission and no required protection may be silently disabled. Map its CIG signer mode, package integrity, immutable-code and per-role requirements into this existing manifest and CHECK-16/18/20/23/26; do not create a second acceptance catalog. Exact startup/SCM activation, legitimate imports, denied neighboring loads and ownership-aware recovery must all be demonstrated. A build flag, Store signature, audit event or unsupported required setting is not a pass. Required incompatibility stays a blocker for the affected profile, not a silent weaker retry; optional hardware controls retain an explicit disposition. This target adopts no AppContainer/PPL topology and does not lift execution holds.

**6 November owner clarification:** this maximum-compatible-hardening target is
mandatory for the final product. Use the strongest supported setting for every
applicable role and platform class, including Strict CFG and strict CET where
their prerequisites exist. Build-vector selection happens now; missing runtime
adapters and native/package results remain required work at the existing gates.
Do not interpret a held test, absent implementation, performance preference or
old word "candidate" as permission to omit a protection. Record an exact
toolchain/platform limitation or reproduced necessary-feature conflict for each
exclusion, its evidence and owner. A weaker supported release profile needs
David's explicit decision under OD-04/OD-05. Unstable or inapplicable switches
cannot satisfy this obligation merely by appearing in `rustflags`.

The [concrete MSIX source profile](plans/windows-msix-store.md#71-concrete-source-inventory-and-manifest-profile)
and [28 November artifact coverage snapshot](windows-time-development-hardening.md#642-complete-artifact-and-process-coverage)
bind that work to the current eight-member workspace and the still-missing
complete production service/helper roles. Historical six-member receipts retain
their original scope. The [Trusted Launch target](plans/windows-msix-store.md#311-trusted-launch-for-the-supported-package-profile)
adds catalog-backed executable admission under package identity on supported
builds (documented minimum 26100). Keep this boundary distinct from CIG image
loading and helper/IPC authorization. Freeze the SDK/OS matrix and observe each
real activation path before claiming it; this continuation changes no supported
OS floor, service topology or runtime policy by itself.

#### Role ownership

All product executables retain section 15.1's build protections and section 15.2's load-path rules. The following runtime directions require evidence for the final dependency graph and entry point; a row is not a compatibility pass.

| Process or host | Profile to qualify | Legitimate operations and limits |
| --- | --- | --- |
| `engine-service` | Dynamic-code prohibition, image-load restrictions, extension-point restrictions and strict handles; qualify headless Win32k and child-process restrictions | DNS, sockets, NTS-KE, TLS/crypto providers, protected secret storage, IPC and SCM lifecycle must work under the final account. No intentional JIT does not prove native-provider compatibility. |
| `clock-broker` | Same compact headless direction, with no networking or child-launch capability added to make a test pass | Clock adapters, authenticated pipes, owned recovery and SCM lifecycle remain usable. A mitigation-triggered exit cannot reset correction budgets or authorize a global clock reset. |
| `desktop-ui` | Common build/load protections; separately qualify dynamic-code, extension-point and strict-handle policy | Keep Win32k available. Do not impose a general child prohibition without proving approved elevation and other adopted OS-activation flows. Full assistive-technology/IME compatibility belongs to the applicable production UI gate, not UI-M0. |
| Standalone `admin-helper` | Common protections plus a profile for its exact elevated lifecycle operations | Qualify package/SCM/UAC interactions and installed-package identity. Do not inherit a service's no-child or no-Win32k profile solely because the helper is privileged. |
| On-demand update retrieval worker | Common build/load protections and the strongest compatible ordinary-user process profile for the selected retrieval/verification work | Bound network/content handling and qualify its actual activation and child requirements. Privileged apply remains the narrow maintenance/helper operation; this row introduces no resident updater service. |
| MSI custom-action DLL, only if that retained route is revisited | Inspect the DLL's build/load properties and actual installer host separately | A library initializer must not apply process-wide service policy to a Windows Installer host. The standalone-helper result does not qualify an in-process custom action. This ownership rule follows the calling-process scope of the mitigation API. [S29, S103] |

AppContainer/LPAC remains the separate experiment in section 19.4, requiring a
named worker benefit and explicit capability, IPC, launch and lifecycle evidence.
Neither package identity nor a service SID supplies that isolation. The separate
Win32 app-isolation route is documented as preview, not an admitted SCM topology.
Protected Process Light is excluded as a general utility-service option: Windows
levels are reserved and the third-party antimalware route has special eligibility
and signing requirements. See [conditional mechanisms](plans/windows11-integration.md#9-conditional-mechanisms-worth-understanding).
Mitigations establish neither correct UTC nor authority to bypass broker validation.

#### Exact policy semantics

- **Dynamic-code prohibition:** an enforced profile requires `ProhibitDynamicCode=1`, with `AllowThreadOptOut=0` and `AllowRemoteDowngrade=0`. Audit-only observation is not enforcement. A compatibility failure must not silently activate these weakening options; resolve the dependency or document a concrete policy decision. [S95]
- **CFG and CET activation:** `SetProcessMitigationPolicy` cannot change `EnableControlFlowGuard`, `EnableExportSuppression`, `EnableUserShadowStack` or `SetContextIpValidation`. Record image/creation/host policy separately from runtime setters, including CFG export suppression as its own applicability decision. The selected `/CETCOMPAT` and `/CETCOMPATSTRICT` image markers require effective enabled/strict and audit-state observations; they do not themselves prove active HSP or select new hardware. Qualify supported non-CET/EHCONT module-admission restrictions against the complete closure. Rust EHCONT generation remains unavailable in the pinned stable profile; linker-only `/GUARD:EHCONT` is not an acceptable substitute for correct compiler metadata. The exact supported/excluded build controls belong to hardening §6.3. [S32, S96, S97]
- **Strict CFG:** separately qualify its code-bearing DLL admission rule, including the resource-only DLL exception. Once enabled it cannot be disabled through the setter. It does not prove that every statically linked native object or Rust standard-library path contains checks. [S96, S102]
- **Image restrictions:** record `NoRemoteImages`, `NoLowMandatoryLabelImages` and `PreferSystem32Images` individually. Low mandatory integrity is not Mark of the Web; System32 preference changes search order and is not a System32-only allowlist. These controls restrict executable images, not ordinary NTP network traffic or arbitrary data-file access. They supplement section 15.2. [S98]
- **Strict handles:** when setting the policy, the invalid-handle and permanent-enable fields must match. Record actual query results and debugger/verifier presence: Application Verifier can produce the documented non-permanent exception state, which is not evidence of the product's permanent setting. [S99]
- **Compatibility trials:** use audit mode only where the specific mitigation supports it. Ordinary CFG, extension-point disabling and strict-handle validation have no audit mode; use isolated enforced tests. Record the exact CIG signer mode and its allowed/denied images for the declared delivery profile; Microsoft-only, Store-enabled and project authorization are not interchangeable claims. [S33, S102]

The [complete catalog dispositions](windows-time-development-hardening.md#64-per-process-mitigation-qualification)
also require explicit decisions for EAF/EAF+, IAF, GDI non-system font
restriction, Windows-signed module dependency integrity and FSCTL restriction.
FSCTL policy has documented named-pipe exceptions: use of pipes alone cannot
justify exclusion. Keep unsupported `ProcessSystemCallFilterPolicy` distinct
from the unresolved public contract for `ProcessActivationContextTrustPolicy`;
neither an enum nor an accepted bitmask establishes a supported protection.
The maximum-compatible requirement applies to every supported relevant control;
assessment pending is open work, not a passing exclusion.

**RedirectionGuard applicability and qualification, updated 6 November 2026:** evaluate
`ProcessRedirectionTrustPolicy` separately for the file-owning service and
lifecycle helper. Its documented scope concerns selected filesystem junctions
marked as created/modified by a non-administrator; administrator-created and
legacy unmarked junctions can remain traversable. It does not replace admitted
directory/handle checks or establish a general path/symlink/registry boundary.
The [source review](plans/windows-protected-storage-upstream-lessons-2.md#2-redirectionguard-one-additional-windows-defense-worth-investigating)
leaves supported builds and activation/query behavior unqualified. Under the
maximum-hardening requirement, implement enforcement where the exact role/OS
supports it and preserves required work, or record a concrete exclusion. An
unexecuted evaluation is open final-profile work, not proof of inapplicability.
This creates no current Core/native execution permission. Preserve the independent
installer-host rule above.

**Side-channel-policy reserve:** evaluate individual fields of
`PROCESS_MITIGATION_SIDE_CHANNEL_ISOLATION_POLICY` only for a named role and
threat: `SmtBranchTargetIsolation`, `IsolateSecurityDomain`, `DisablePageCombine`,
`SpeculativeStoreBypassDisable` and `RestrictCoreSharing` each need a disposition.
Hardware, scheduler, common-page exceptions and irreversible transitions
limit their meaning; readback is not measured protection. The [conditional review](plans/windows11-integration-follow-up.md#6-conditional-mechanisms)
requires compatible normal operations and timing/resource evidence under existing
CHECK-16/21. Apply every supported relevant field justified by that threat/role
analysis; record concrete exclusions. Do not invent a blanket hardware floor,
grant stronger privilege or describe an unmeasured setting as measured protection.

**SCM child-process proof gap:** preserve the engine/broker no-child design, but establish the supported installation mechanism, effective state and denied creation under their actual SCM launch path. A policy enum, header declaration or custom-parent test is insufficient. Parent-side process-creation attributes do not establish control over SCM's launch attributes. App-specific Exploit Protection is a research candidate, not an adopted installer change. Do not introduce a launcher or change service topology merely to claim this control. [S29, S101, S104]

Child restriction also depends on inaccessible powerful handles to other
processes. Extend the access matrix to `PROCESS_CREATE_PROCESS`,
`PROCESS_VM_WRITE` and relevant inherited/duplicated handles; use harmless rights
requests to dummy peers alongside permitted read-only queries. A queried bit and
one denied child launch cannot establish this composition. [S101]

If later evidence selects persistent per-image settings, qualify no-login boot, restart and package update/repair/removal, collisions with administrator/enterprise policy, and ownership-preserving restoration. Such settings identify an image by name/path rather than product version; requalify changed binaries and MSIX versioned package paths. No machine-wide reset, administrator-policy overwrite or manual user setup step is introduced here. [S102]

#### Startup and failure contract

Include §12.3's effective noninteractive error-policy record in this startup
ownership and activation order. It is distinct from exploit-mitigation bits;
query/setter source alone does not establish unattended progress or crash privacy.

The executable's trusted startup path selects its role profile; untrusted arguments, UI requests or writable configuration cannot replace it with a weaker profile. The platform adapter must:

1. Separate image/build controls, creation-time controls, supported early runtime settings and externally managed settings. Initialize supported runtime controls before accepting normal untrusted work or issuing new protected effects, while retaining the early-loader limitation in section 15.2.
2. Validate supported fields and API results; capture the native error on failure and query the actual effective settings. A support mask must not silently discard a required bit. A successful setter, an audit event and a successful query establish different facts. [S29, S100]
3. Compare the observed state with the profile before declaring normal readiness. A missing, unreadable or mismatched required protection blocks the affected normal operation; an explicitly optional hardware enhancement may remain unavailable with an accurate diagnostic. Do not retry with a weaker profile or clear stronger host policy.
4. Preserve ownership-aware cleanup and bounded recovery already required by sections 8 and 11. Failure grants no new clock authority and must not skip necessary owned cleanup, reset budgets or produce an unbounded SCM restart loop. Installation/takeover preflight must detect an unusable required profile before transferring clock ownership; upgrade failure follows the existing rollback contract.
5. Emit a bounded structured status through the existing diagnostics path, with role, policy, expected/observed state and safe error information. Keep startup/readback work bounded and out of the per-packet path. Diagnostic reports are not IPC credentials, remote attestation or proof that a process remains uncompromised.

Own startup transitions in a private state model enforced in release builds;
debug-only order assertions and a generic enabled log are insufficient. Keep
requested policy, successful readback, observed denial and legitimate-operation
success distinct. Repeated tightening cannot reopen an earlier weaker admission
phase. An observer must preserve unsupported/error/terminating results as
uncertainty rather than collapsing them into a successful zero-valued query.
The [Chromium and observer references](plans/windows-protected-storage-upstream-lessons-2.md#7-mitigations-need-ordered-startup-and-behavioral-evidence)
inform qualification; they supply no NevroTick native pass.

#### Mitigation manifest and evidence

Implement this machine-readable role/image authority through the existing
artifact and verification owners. At the 28 November `a95da288` snapshot,
[`policy/verification-manifest.toml`](../policy/verification-manifest.toml) records
verification ownership; it does **not** implement this complete runtime schema.
Keep one policy authority and separate required disposition from observed result.
The executable owns process-wide settings; libraries and Rust submodules record
their actual executable/host and compilation coverage instead of installing
competing process policies.

| Field group | Required record |
| --- | --- |
| Candidate identity | Role, executable/code-bearing DLL/resource-only DLL or diagnostic-host kind, actual parent/host and launch path; source revision and source-map digest; target, compiler/linker, profile and resolved features; distinct built, signed, distributed and installed artifact/package identities and SHA-256 values |
| Expected control | Exact PE condition or Windows API/field values; required control and any explicit OS/CPU/VM/dependency condition; decision owner, evidence and refusal/readiness behavior. Optional enhancement needs an existing owner-authorized basis; unimplemented, unsupported or incompatible required work cannot silently become optional |
| Activation and support | Compiler/linker, loader/creation, early-runtime or external-policy owner and order; before/after opt-in module boundary; exact documented support contract and observed OS/CPU/VM support. Record justified inapplicable/unsupported/incompatible dispositions separately from a pending assessment or query failure |
| Observed control | Requested values, setter outcome, query status and effective field values, native error, enforced/audit-only/unavailable/failed/not-executed state; exact binary, account, package/SCM/UAC launch and relevant debugger/verifier/host policy. A support mask or zero-valued failed query is not enforcement |
| Evidence stage | Separate configured build inputs, implemented startup/source logic, static artifact checks and native/installed qualification, with dated source/artifact-bound receipts. No stage inherits a later stage's pass |
| Coverage | Normal versus dev/build/optional edges; generated Rust, path patches, host build scripts/procedural macros, native/assembly/prebuilt/std/CRT inputs; static imports and cold/lazy/recovery/shutdown loaded-image identities. Unexamined or unavailable portions remain explicit |
| Behavioral evidence | Independent prohibited-operation result and passing legitimate control under the exact enforced profile; readiness refusal, startup/SCM/package path, cleanup/recovery and evidence custody. Bind qualification to toolchain, feature, image, provider, activation and support matrix so affected changes invalidate the receipt |

An isolated negative fixture proves its exercised boundary, not complete binary instrumentation or every loaded dependency. Reconcile this record with the delivered SBOM/payload inventory and the existing CHECK-16/18/20/23/26 evidence, retaining CHECK-19's verification-gate validity requirements. The [development-hardening qualification matrix](windows-time-development-hardening.md#64-per-process-mitigation-qualification) and [artifact coverage requirements](windows-time-development-hardening.md#642-complete-artifact-and-process-coverage) define closure at the existing gates; none is marked passed by this amendment.

## 16. Minimal, accessible user experience

The first UI implementation slice is the owner's restricted **UI-M0** milestone in [section 16.5](#165-restricted-first-ui-milestone-ui-m0). Its temporary scope overrides immediate UI-specification and UI/testing-skill obligations for D1–D3. Sections 16.1–16.4 retain the full product and later qualification requirements; they must not turn those deferred groups into UI-M0 prerequisites.

### 16.1 Toolkit and interaction model

**Owner-selected default, 5 November 2026; GUI licence amended 6 November:**
use **Slint** as the complete Win32 UI replacement under
[OD-13](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit),
against the [current v0.4 design](nevrotick-design-v0.4/README.md). The measured
starting configuration is Slint 1.18.1, explicit winit/software rendering and
Fluent-style widgets. Freeze and qualify the exact product graph; the toolkit
direction is accepted and requires no renewed comparison. `windows`/`windows-sys`
remain appropriate for narrow OS adapters, rather than the application-widget
layer. The UI remains an ordinary-user process without service or clock authority;
no second product UI, automatic Win32 fallback or browser runtime is selected.
[S40, S50, S52]

The checked-in Windows entry now selects Slint/Winit/software and Fluent-style
widgets. The old Win32 adapter remains unexported historical source. Follow the
[current GUI handoff](../tasks/slint-gui-handoff.md) and
[S0.5 source/evidence record](../tasks/s0.5-ui-comparison.md#current-nativetext2-integration--gui30-and-later)
for the implemented fixture scope and exact receipts. Source implementation,
portable rendering and Linux-hosted Windows-target checking establish no native
Windows, live-service or release qualification.

Slint's Fluent-style widgets are toolkit-drawn, not Win32 child controls. P0/P5
must demonstrate the actual status view, source list, settings, approved elevation
and optional tray interactions with Windows accessibility tools at their existing
gates. The private software pilot omitted accessibility; it waives no product
keyboard, UIA or Narrator requirement. Preserve input/domain validation and
UI-thread, weak-callback and teardown ownership. Explicitly review generated-code
unsafe/lint boundaries; a private prototype's lint choice is no workspace-policy
waiver.

Slint's framework is not generally MIT merely because examples are. Its
GPLv3/royalty-free/commercial grants and the measured Apache-2.0-only winit graph
led to OD-13's accepted 6 November GUI composition amendment: the original GUI is
separately **GPL-3.0-only**, while Chrony-derived Core/engine remain
**GPL-2.0-only**. The UI package now records that grant and its
[source/provenance inventory](../crates/nevrotick-ui/LICENSING.md). Review rights
over original/shared GUI code, actual runtime/build/transitive graph, notices
and complete distribution under section 18.3. No Core relicensing, incompatible
linkage clearance or blanket dependency admission follows; a process split alone
supplies no legal clearance. [S52]

The [S0.5 record](../tasks/s0.5-ui-comparison.md) preserves the earlier Win32,
egui, GPUI, Reactor and iced candidates and their bounded observations. David
rejected the tested egui configuration's approximately 145 MiB private-memory
use; the 30 October retain-Win32 direction is historical and superseded by
OD-13. The
[5 November Slint pilot](../tasks/s0.5-ui-comparison.md#slint-software-renderer-live-host-result--5-november-2026)
measured 7.730 MiB visible private memory and 23.629 MiB working set, with no
detected CPU-time increment in three short visible/minimized idle trials. Those
results support the owner's selection; they establish no sustained workload,
accessibility, package or complete-graph qualification of the current product.
Keep the resource targets and exact provenance. Existing Win32 receipts cannot
qualify Slint; S0.5, CHECK-21/22 and D1–D3 retain their stated scope and gates.

No full-screen dashboard, animated charts or permanent GPU rendering is required. The normal experience is one small window with progressive disclosure and an optional tray icon. Closing the window exits the UI unless the user enabled the tray; service state is unchanged and running services continue. “Quit UI” and “stop synchronizing” must be distinct actions with accurate consequences.

**Tray exit clarification, 5 November 2026:** before Quit UI, confirm that only
the observer closes and running background services remain running; show stopped
or unconfirmed state honestly. Offer a navigation-only route to Settings →
Background service, explaining Stop versus Disable NevroTick. That route neither
quits nor issues a service command. Confirmed exit changes no service startup or
clock ownership; the last observer's exit stops new local app notifications.
The HTML tray demonstration supplies design evidence only; native lifecycle,
authorization, notification and accessibility gates remain at their existing stages.

### 16.2 Main window

The top section answers four questions: Is synchronization working? Is time authenticated? How fresh is the evidence? What action, if any, is needed?

Show a text status such as Tracking, Acquiring, Holdover, Conflict or Blocked; authentication and source agreement; last accepted observation age; estimated offset/uncertainty with units; and the next retry or corrective action. Avoid a single green shield implying authenticated packets prove perfect time.

The primary action is “Sync now,” meaning request new measurements. Secondary actions are Sources, Settings and Diagnostics. Display elevation requirements before invoking UAC. During service startup/disconnection, retain a clearly stale last snapshot rather than inventing an empty successful state.

The source view shows identity, NTS/NTP status, principal/supporting/rejected role, last reply age, offset, delay, estimated uncertainty and a plain-language rejection reason. Keep row order stable while focused. Detailed statistical values belong in an expandable area rather than the default view.

The settings page groups source/trust policy, clock correction policy and UI preferences. A security-affecting change shows the resulting behavior, including when a large correction may wait for approval. Users should not need to understand process IDs, pipe names or TLS implementation choices to operate the app.

Advanced settings expose the NTS quorum under [§7.2.2](#722-production-quorum-and-evidence-profile--29-november-2026):
default 3, `W >= 2`, `q <= W`, current working/agreeing/required counts and explicit
draft/Apply/reset behavior. Simple mode retains the saved quorum summary and
source-loss explanation. A saved policy is not a synchronization result; machine
authorization and current evidence remain service-owned. The HTML reference
demonstrates these states; native integration retains its existing D2 trigger.

### 16.3 Accessibility acceptance

Expose correct UI Automation names, roles, values, states, relationships and control patterns. Provide complete keyboard operation, visible focus, meaningful access keys, predictable tab order, Escape/cancel behavior and focus restoration after dialogs/UAC. Test Narrator's actual spoken output separately from programmatic UIA assertions. [S40]

At D2/D3 re-entry, evaluate native UIA state notifications and local app
notifications through the unelevated UI. Qualify processing modes by supported
build, Narrator behavior, deduplication and fresh-state/action authorization.
Unpackaged local notifications do not themselves require package identity;
Windows App SDK deployment/Singleton costs need their own graph review.
These [UI candidates](plans/windows11-integration.md#8-present-live-state-through-native-ui-facilities)
introduce no live UI-M0 status, dependency or accessibility gate.

The planned emergency notification path binds the §12.3.2 catalogue's real
decision owners to current typed incidents and the unelevated per-user observer.
The [W11-W09 handoff](../tasks/windows11-integration.md#w11-w09-add-truthful-native-notifications-at-the-deferred-ui-stage)
adopts the existing design's eligibility, suppression, lifecycle and safe-navigation
rules into production acceptance. Importance or log history alone creates no
alert; unavailable observation is not proof of service failure. Keep application
preference, Windows permission, submission and observed presentation distinct.
UIA announcements and app/toast delivery need separate evidence. The
[3 December emergency contract](#1236-emergency-reporting-and-user-notification)
requires a reporting route/disposition for every emergency severity within the
existing V1/P5 plan. The [rich-toast deferral](windows-time-features.md#10-defer-from-the-basic-release)
continues for unrelated richer features. Last-observer lifetime, D2/D3 triggers
and native qualification remain; sample-toast source is no production completion.

Support Windows contrast themes, system text scaling, at least 200% display scaling without lost content, multi-monitor DPI changes and reduced motion. Use text/icon/shape distinctions in addition to color. Error messages identify the failing action and remedy; they must be associated with the relevant control and reachable without a mouse.

Do not announce offset changes every second or reorder focused source rows. Announce meaningful state transitions at a controlled rate. Make charts optional and provide equivalent text/tabular values. A tray-only workflow must not be required to reach critical settings or recovery actions.

Use applicable WCAG 2.2 A/AA criteria through WCAG2ICT as an evaluation framework for native software. WCAG2ICT is guidance, not a standalone certification label. Maintain a native accessibility checklist with evidence from UIA inspection, Accessibility Insights, keyboard testing and Narrator. [S41]

### 16.4 Localization and presentation

Start with English, but centralize messages in a typed catalog with stable error IDs. Add Russian when the locale is explicitly adopted, preserving placeholder/plural parity and accessible names. Locale selection never changes wire identifiers, policy keys, numerical units or authorization semantics.

**[OD-15](nevrotick-owner-decisions.md#19-od-15--externalized-ui-translations-and-binary-catalogs), 5 November 2026:** use translator-editable UTF-8 JSON catalogs and
validated deterministic CBOR language resources through the
[localization design](plans/ui-localization.md). A typed Rust presentation owner
provides messages to Slint properties/models, tray, local notifications and
accessible names; Slint does not consume those CBOR files directly. Its bundled
PO workflow is an alternative with different delivery behavior; the inspected
Windows gettext/MO path and private translation hooks are not the selected bridge.

Validate the complete candidate catalog before publication, with finite byte,
count, depth and string/argument limits; exact bounds and codec/formatter inputs
must be frozen before implementation. Reject duplicate/unknown IDs, mismatched
interface versions, malformed placeholders and incompatible argument/plural
contracts without replacing the current language. Keep complete built-in English
and explicit per-message fallback for permitted omissions. Catalogs contain
inert text/data, never code or arbitrary plural expressions. Initially load only
reviewed package resources; presentation fallback cannot waive package integrity
or executable-admission failure. Additional locales and independent user imports
remain separately adopted scope. Changing language preserves drafts, focus and
current service/clock authority; historical Windows notifications need not be
rewritten. Existing S0.5/P5 and D1–D3 gates apply.

**Catalog security refinement, 6 November 2026:** independently code-owned
message/action/type/plural/critical-group contracts constrain every JSON/CBOR,
including English. Isolate contributor-data conversion from checker/release
authority, re-admit final runtime bytes, bind paths and output publication to
owned inventory/exact bytes, and bound aggregate decoding/format/render work.
Literal-text sinks cannot gain markup, links, accelerator/notification commands
or severity/authority from translated content. Critical visible/spoken warning
groups require exact-content per-locale semantic approval; approved English group
fallback differs from ordinary per-message fallback. Whole malformed catalogs
still reject atomically. No automatic check proves truthful natural-language
meaning or complete parser/renderer safety. The same plan owns adversarial and
legitimate neighboring cases under existing CHECK-14/17/19/20/21/22/25/26.

Original JSON catalog bytes must be strict UTF-8 without BOM: no auto-detection,
transcoding, replacement decoding or repair. Reject invalid UTF-8 and unpaired
JSON surrogate escapes; encoding validity alone cannot admit decoded characters.
Apply one
versioned code-owned closed schema at every object layer, exact types/required
fields, decoded-key duplicate rejection and existing finite admission bounds
before any CBOR generation. Schema declarations cannot choose/fetch validators;
runtime independently checks the final CBOR semantic contract. The localization
plan owns the exact source profile and its hostile/healthy qualification cases.

The owner's emoji/unknown-symbol restriction applies to all decoded catalog
keys/strings, including English and metadata, before JSON packing and again at
runtime CBOR admission. Use pinned Unicode/UCD/emoji tables, a closed code-owned
locale/field repertoire and hard emoji/pictographic/component denial. Plain
digits/`#`/`*` are not forbidden merely for having the Unicode `Emoji` property.
Reject unlisted symbols, private-use/unassigned/noncharacters, U+FFFD/U+FEFF,
authored bidi controls and unapproved invisible/control/format content. Letters,
marks, spaces/punctuation/units and narrowly justified orthographic joiners need
explicit profile membership. Escape syntax and text presentation cannot bypass
this guard; code-owned argument isolation is separate. On violation retain the
admitted state and reject the whole candidate. The localization plan owns exact
classification/exception/budget fixtures; the
[current GUI handoff](../tasks/slint-gui-handoff.md) owns implemented guards and
their bounded evidence, which do not establish independent critical-meaning
approval.

Show local date/time where useful, with UTC available in diagnostics. Label milliseconds, seconds and ppm explicitly and handle negative signs consistently. Screen-reader text should expand abbreviations where necessary. Long translations, bidi text and non-ASCII source display names must not break layout or create ambiguous security-sensitive identifiers.

### 16.5 Restricted first UI milestone: UI-M0

**Original owner scope, 29 October 2026; toolkit amended 5 November:** the
first UI slice is a small unelevated visual and interaction prototype,
disconnected from production services. OD-13 selects its complete replacement
with Slint through the existing S0.5 task. The original Win32 source and its
exact-candidate observations remain historical evidence. Keep the fixture-only
scope and M0-01–M0-08 expectations below. This restriction applies to the UI
workstream; engine, broker, protocol, installer and other work may proceed under
their own requirements, and admitted Slint fixture work can parallel Core.
UI-M0 does not complete P0 toolkit qualification, S0.5, P5, complete-product
distribution or release gates.

**Current fixture-source amendment, 6 November:** the checked-in Windows entry
uses Slint against v0.4, with Simple/Power views, bounded local policy/recovery
previews and source for an opt-in tray and explicit sample test-notification
adapter. The [current GUI handoff](../tasks/slint-gui-handoff.md) and
[S0.5 evidence](../tasks/s0.5-ui-comparison.md#current-nativetext2-integration--gui30-and-later)
own that implementation and its exact portable evidence. Those additions confer
no native Windows pass, production effects or D1–D3 re-entry. The paragraphs and
M0 table below retain the original milestone's restricted acceptance contract.

The slice contains an ordinary resizable window with NevroTick branding, Status, Sources and Settings, source details and a small source-edit preview. Checked-in deterministic fixtures feed plain presentation types and Slint widgets. Time/offset/uncertainty/authentication/health are sample values, not live measurements. Keep a persistent **Prototype — sample data** label, including equivalent context in standalone preview dialogs. **Sync now is disabled** with an explanation. Machine-policy controls are visibly unavailable; other protected actions are disabled with explanations or omitted. No Apply transaction, UAC imitation or fabricated synchronization/admin success is permitted.

Local field validation may update an in-memory source preview through **Update preview**. An invalid edit shows an error and preserves the prior preview; Cancel discards unaccepted editor changes. Close exits normally and discards all preview edits. Normal minimize/restore/close must use native window behavior. This transient editor state introduces no production drafts, policy revisions, persistence or review/apply workflow. Do not require every scene in the design package. Written UI specifications control layout/content intent; HTML/JSX and screenshots are illustrative, not behavioral authority.

| ID | Status and boundary during UI-M0 | Re-entry trigger |
| --- | --- | --- |
| D1 | **Deferred:** light/dark/system theme selection, custom themes, contrast, enlarged text, mixed-monitor DPI adaptation and qualification. Use stock toolkit widgets in one documented reference display configuration; record their actual Windows appearance and behavior without claiming native-control parity. | Before a general-user preview/release or an earlier milestone claiming these display modes. |
| D2 | **Deferred:** production fresh/stale/unavailable snapshots, connection generations/reconnects, policy drafts/revisions/conflicts/review/apply, UAC and confirmed/failed/unknown administrative results. Only fixture data and transient local editor values are allowed. | Restore status freshness/connection/generation rules before live status, even read-only; restore policy, receiver authorization and result rules before real settings or protected commands. |
| D3 | **Deferred:** full keyboard workflows, comprehensive focus management, Narrator/UIA qualification and custom accessibility providers. Retain toolkit-provided basic keyboard/editing behavior and meaningful labels without adding a full qualification campaign; toolkit-drawn widgets do not inherit Win32 child-control accessibility. | Before a general-user preview/release or an earlier accessibility/usability qualification claim. |

Agents must **not implement or qualify D1–D3 during UI-M0, or make completing them a prerequisite for finishing it**. Record them as Deferred, never Passed, Removed or Not applicable. The UI workstream owner carries all three items and their triggers into the backlog and next-stage plan; a later independent reviewer verifies the restored requirements. The owner has already selected this scope; no additional permission round is required. UI-M0 completion does not automatically satisfy the re-entry gates.

Use one available Windows 11 x64 environment and one monitor. Prefer 100% scaling, default text size and a light theme only where already available; document the actual theme, display/text scaling and manifest settings. Do not change machine-wide preferences to force a preferred fixture. Essential content must fit and ordinary resizing remain usable through simple layout/scrolling in that configuration. No alternate-theme, contrast, text-scaling or mixed-DPI campaign is in scope.

Reuse the real UI crate and shared checked preview model for the selected Slint
replacement. Pin the toolkit, backend/renderer and features with the approved
toolchain and preserve exact dependency/licence admission. Ordinary buttons,
tabs, text fields, lists and dialogs suffice; a conventional source list/details
panel may replace browser-specific variable-height rows. One owner controls the
shared model/schema, Cargo graph, Slint event loop/view/callback state, weak
component references, generated-code safety/lint boundary and narrow native
adapter lifetimes/teardown. Disjoint presentation/model/view work may proceed in
parallel; serialize shared desktop interaction and build-output writes. Retain
applicable compiler/format/lint/dependency checks, narrow documented unsafe FFI
and independent review. OD-13 amends the old Win32-only framework restriction;
no other toolkit, browser runtime, plug-in loader or updater is admitted by this
milestone.

There must be no actual NTP/NTS/DNS traffic, production IPC, service installation/control, registry policy writes, persistent preview state, elevation or host-clock action. The only data paths are fixture → presentation → controls and locally validated input → in-memory preview. Keep the fixture provider replaceable behind a small presentation boundary; do not add a service client, reconnect supervisor, generalized event/command system or hidden live-service switch. Restore the relevant D2 contracts before connecting real data or commands.

The following are **planned acceptance checks, not completed results**:

| ID | Observable acceptance |
| --- | --- |
| M0-01 | The real UI candidate builds for its selected Windows target/binding features and applicable repository checks; record actual commands and results. |
| M0-02 | Native Windows observation establishes unelevated launch, normal minimize/restore and process exit/resource release on Close. |
| M0-03 | Status, Sources and Settings fit the documented reference environment and retain essential content and the persistent sample-data label. |
| M0-04 | One valid edit updates the preview; an invalid edit preserves it with visible error text; Cancel discards unaccepted edits; process restart retains no preview edits. |
| M0-05 | Sync now and displayed protected actions are unavailable with explanations; no real sync, persisted policy or administrative success is claimed. |
| M0-06 | Source/configuration review confirms fixture-only data and no live transport/privileged effect paths. Native lifecycle observation supplements source review. |
| M0-07 | Independent review finds no unresolved material ownership/lifetime/error-handling defect in the changed native adapter; checks retain real failures/skips. |
| M0-08 | The completion record identifies the exact candidate and dirty inputs, build/lockfile configuration, screens/fixtures, observed Windows/display environment, commands/results, evidence, gaps and D1–D3 as Deferred with their owners/triggers. No general accessibility/security-conformance/release claim is made. |

Use small independent behavioral checks for the editor and meaningful mouse-driven native window observations. Do not add a broad production test campaign. A cross-build, screenshot or zero-test success cannot satisfy native M0-02/M0-03. If native execution is unavailable, record it as incomplete and continue only work independent of that observation; UI-M0 is not complete. A live-service path is a scope violation to remove or move to later work, not a reason to implement D2 now. Scoped completion authorizes no signing, deployment or host-state change.

---

## 17. Resource and performance targets

The following are **unmeasured proposed budgets**, not inherited website mandates or achieved results. P0 records a reference configuration for each claimed client/Server row in the [platform matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026): edition/install mode, build/UBR, CPU/RAM, power profile, antivirus/effective protections, network fixture and measurement tool. Attach matching physical timing/power evidence where applicable and named-hardware CHECK-21 measurements to each claimed OS profile; client measurements cannot fill Server cells. Preserve the one-hour and 72-hour contracts below at their existing phase gates. After the first working slice, revise budgets only through an explicit decision with measured reasons.

| Resource | Initial target | Measurement contract |
| --- | --- | --- |
| Engine plus broker memory | At most 32 MiB combined steady-state private bytes | p95 of one-second samples over a one-hour admitted-profile run after warm-up; qualify the proposed five-group cohort and retain the four-source control; report peaks separately |
| UI memory | At most 48 MiB private bytes when visible | Same reference machine, sources/settings/diagnostics exercised; service memory reported separately |
| Closed UI | No UI process by default | Optional tray process is separately budgeted and disabled unless chosen |
| Idle CPU | At most 0.1% of one logical CPU averaged over ten minutes | Include both services; report wakeups and burst CPU, not only whole-machine percentage |
| Idle wakeups | At most four timer-driven wakeups per second across services | Tracking state without an active step/slew or visible UI; avoid high-resolution busy polling |
| Package size | At most 20 MiB compressed complete MSIX as an initial goal | Include all required payloads; no hidden large runtime download; measure the actual delivered inventory |
| UI responsiveness | Typical local actions below 100 ms; cold usable window below 500 ms | p95 on named reference machine; network/UAC work is asynchronous and separately explained |
| Log storage | 10 MiB rotating diagnostic budget | A hostile packet stream cannot grow storage indefinitely |
| Source/history bounds | Recommended default five logical sources qualified as distinct groups (§7.2.2); hard configured cap 16; at most 64 regression samples/source | Bootstrap helpers are a separate maximum-two list; record fixed queue/cookie limits. Roster/resource qualification remains open. |
| Long-run resource stability | No unexplained growth in handles, threads or private allocations over 72 hours | Normalize for bounded caches and log rotation; test fault/reconnect cycles before teardown |

Use one bounded engine event loop and a small explicit blocking-work budget. A current-thread async runtime is a candidate, not a requirement to spawn one worker thread per CPU. DNS, certificate work and diagnostics must not create unbounded background tasks. Network retry and UI refresh are event-driven; visible values update at most once per second unless an interaction needs immediate feedback.

Native power-mode, connection-cost and memory-pressure notifications are optional
inputs for later cache/statistics/prefetch policy, not security authority or
replacement resource caps. Unknown connection cost is not free; system-wide
level-signaled memory pressure needs coalescing/hysteresis, not a spin loop, and
does not guarantee warning before allocation failure. Apply EcoQoS only to
qualified background execution threads; do not lower the entire current-thread
time engine's QoS because it also owns optional work. Measure foreground latency,
wakeups and energy with the [resource-hint candidates](plans/windows11-integration.md#5-make-adaptive-caching-cooperate-with-the-operating-system).

CNG MultiHash is a separate conditional optimization for measured eligible
SHA-256/384/512 batches. SIMD throughput within a worker does not supply bounded
multicore scheduling or automatically accelerate TLS/NTS/AEAD. Preserve fairness,
foreground tail latency, actual native-job custody and independent crypto
expectations; provider-handle reuse changes no admitted algorithm/provider policy.
The [crypto candidate](plans/windows11-integration.md#6-use-native-cryptographic-acceleration-for-a-measured-workload)
closes no held backend choice or performance gate.

Poll intervals begin with chrony's common 64-1024-second range and adapt within policy. Startup/reacquisition bursts are bounded and respect provider rules. Never increase global Windows timer resolution merely to make a status display smoother. Package size optimization must preserve safety checks, useful failure diagnostics and accessible controls. [S17, S54]

Do not promise microsecond or sub-millisecond internet accuracy in advance. Publish measured error distributions under a declared network/oscillator/load model, convergence time and holdover interval. Authentication, timestamp resolution, estimated uncertainty and actual UTC error are distinct measurements.

---

### 17.1 Bounded async and native work

The selected engine experiment uses a current-thread Tokio runtime, but that does not imply one process thread. Tokio's blocking pool is separate; its documented default permits 512 blocking threads and queues work without backpressure after the limit. Set an explicit small limit and impose application admission **before** calling `spawn_blocking` or any API that can submit equivalent work. A bounded channel limits message count, not total payload bytes. Account for every queue, task, connection, decoded allocation and retained buffer. [S73]

Start the P0 resource experiment with at most **two submitted native jobs**, including jobs waiting for a worker, and no separate application backlog for such work. Permit at most one such acquisition job per endpoint and schedule ready endpoints fairly when capacity returns. Coalesce or return a bounded busy/retry result when admission is full; lifecycle and broker control must not wait behind this network-work queue. This is an unmeasured initial experiment budget, not a universal library setting or an achieved performance claim. Freeze or revise it with the section 17 measurements before product admission; include hidden DNS/file/provider work in the graph review.

At a worker boundary, inspect progress dependencies within the shared blocking
pool: outer jobs must not occupy every thread while depending on nested jobs
that can only start in that same pool. Tokio DNS resolution is one possible
hidden submitter. Independently driven deadlines may release outer waits, but
do not prove disposal of queued or started nested work. Resolve the dependency
within the selected aggregate limits; a larger cap or replacement pool alone is
no progress guarantee. Pre-resolution preserves destination/path re-admission
at actual connection and effect. This refines the future KE contract; the current
numeric-address laboratory establishes no such failure. [S73]

Move an owned admission permit **into the actual blocking job** and release it only when the job returns. Dropping a request future, hitting a deadline or cancelling a token must not release that job's capacity early. A started blocking task cannot be stopped by ordinary Tokio abort; a runtime shutdown timeout limits waiting but does not terminate the native call. Do not create replacement runtimes, pools or detached retry threads to evade saturated limits. [S73]

Use explicit request/source/policy/clock generations and check them again when results arrive. Cancelled, expired or old-generation results are discarded with bounded diagnostics and cannot change the model, publish fresh confidence or reach a broker correction. Network destinations are re-admitted where actual connection/retrieval occurs. Define whether a native library delegates network work to Windows services; product-process thread and firewall limits alone do not prove limits on delegated work.

If a call stalls indefinitely, its slot remains occupied and the engine reports diagnosed degraded/Blocked behavior while retaining policy-valid holdover only where the existing model allows it. P0 must set a finite service-stop deadline and choose coordinated engine process stop/restart behavior with SCM, generation invalidation and restart backoff. Do not use `TerminateThread`. Broker clock cleanup and ownership remain independent; an engine restart never renews correction budgets or permits stale results. CHECK-27 measures actual shutdown/recovery rather than treating cancellation as proof.

Tokio timers schedule activity; they are not the precision timestamp source. Its sleep granularity can be milliseconds or coarser on Windows, while packet/model timing uses the qualified monotonic/UTC adapter. Compare proposed container/runtime changes against private bytes, thread/handle counts, wakeups, CPU, cold start and 72-hour growth with declared Windows protections enabled. Do not adopt a custom allocator or increase global timer resolution to meet an unmeasured expectation. [S73]

**Allocation and ownership costs — 5 December 2026.** Within existing CHECK-21
qualification, assess whether allocation/freeing, cross-thread result ownership
or synchronous processing materially delays receive observation or control.
Correlate CPU and waiting evidence with allocation rate, retained bytes and
actual native-job activity under the same useful workload. Current-thread Tokio
does not make the process single-threaded; its blocking-thread ceiling does not
bound manually created native workers or queued payloads. Preserve capture
placement and distinguish receive-return time from kernel arrival. The
[Engine qualification item](../tasks/engine-transport-pilot.md#allocator-contention-qualification--5-december-2026)
owns cases, observations and disposition. Attribute a material cost before
changing allocation ownership, allocator or scheduler; compare any candidate on
the actual Windows target with existing correctness/resource guards. This refines
existing measurement work and selects no new dependency, runtime, campaign or
execution permission. MT-0 retains its post-V1 activation.

If direct overlapped sockets are selected, qualify immediate and pending results
against the actual completion-notification mode, including any skip-on-success
setting. Settle each operation once; serialize issue/close, distinguish reused
socket generations, and retain buffers/permits through actual terminal completion
after cancellation or close. The [socket-specific cases](plans/windows11-integration-follow-up.md#2-packet-timestamps-socket-metadata-and-completion)
do not imply that dropping a Tokio receive future issues native cancellation or
justify changing the selected runtime.

## 18. Rust, dependencies and engineering policy

### 18.1 Strictness with a stated purpose

Pin a supported Rust toolchain, Windows SDK/linker and minimum compiler version in source. Use edition 2024 if the selected dependency/toolchain matrix supports it. Treat compiler, rustdoc and selected Clippy warnings as errors in CI. Do not let a floating toolchain silently redefine release gates.

Enable Clippy `all` and `pedantic`, then select useful restriction/nursery lints individually. Official Clippy guidance discourages enabling those entire groups because rules can conflict or are unsuitable in general. This is compatible with a strict standard: every enabled rule must protect a stated property, and every exception must be narrow and reviewable. [S36]

Required policy includes forbidden unsafe code in the pure core, explicit unsafe blocks and safety contracts in FFI adapters, denial of ignored must-use results, and reviewed handling of production unwrap/expect/panic/todo/unimplemented paths. Checked conversion/arithmetic rules apply at untrusted boundaries. Do not require secret-bearing types to implement broad Debug just to satisfy a style rule.

Use lint expectations with reasons where appropriate and fail stale/unfulfilled expectations on the pinned toolchain. Tests may legitimately assert/panic; scope their exceptions to test code. Avoid blanket module/workspace allows. Prove checker admission with isolated valid/invalid fixtures through the actual CI entry point; a passing command that discovered no relevant files is not evidence. [S37]

For privileged processes, choose and document panic/fault policy. Never unwind across Windows FFI. A compromised/inconsistent clock model must not continue applying corrections merely to keep the process alive. If abort plus SCM recovery is selected, qualify that path and retain the resulting ASVS interpretation gap. Destructors are not guaranteed to run on abort.

### 18.2 Dependency and build controls

Commit Cargo.lock and use locked dependency resolution. Inventory all runtime/build/proc-macro/native components and enabled features. Admit dependencies from documented registries or exact reviewed git revisions; review `build.rs`, proc macros, native compilation and newly introduced network/filesystem behavior. Keep release jobs free of untrusted PR code and signing credentials.

Run advisory/license/origin checks with a pinned RustSec/cargo-deny-compatible workflow, secret scanning and a reviewed data-flow SAST configuration. CodeQL currently documents Rust support, but supported language detection does not prove useful coverage of Windows-specific IPC/FFI. Supply project-specific sources/sinks and valid/invalid controls where needed; track analysis gaps. [S38]

Release builds use clean ephemeral environments, reviewed cache provenance and pinned actions/tools. Record compiler/linker flags, dependencies, generated sources, feature combinations and unsigned binary hashes. Reproducibility applies to unsigned build inputs/outputs; subsequent signing or packaging may change delivered bytes. Generate an SPDX or CycloneDX SBOM and source/provenance manifest. Every published version makes its validated, reconciled SBOM and source/provenance assets available for the identified complete package and final delivered bytes. Record build, signed/package and downloaded identities separately. The [repository SBOM tooling](../TOOLING.md#release-sbom-tooling) prepares the Rust inventory; CHECK-26/S6.4 retain native/generated/resource/package reconciliation and exact publication identity.

The selected workspace release optimization candidate uses `opt-level=3`, thin LTO, one codegen unit and no incremental compilation; `verify-release` inherits it with debug assertions enabled. Retain checked overflow, the existing unwind policy, debugging symbols and Windows mitigations. [OD-07](nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization) requires the `x86-64-v3` minimum, now selected by the current configuration and exact admission controls. Its runtime-optimization workstream remains required: separately compiled higher-feature functions may be selected only after exact CPU/OS feature checks and useful-work qualification. A compatible prerequisite must reject unsupported machines before any v3 payload starts; configured v3 does not itself establish that launch gate or native compatibility. No global v4 or build-host `native` requirement is adopted. The optimization settings remain unmeasured, not performance or native qualification. The [hardening guide section 6.5](windows-time-development-hardening.md#65-windows-x64-optimization-policy-and-evidence-limits) records compiler-versus-application scope, the specific open Windows dylib-LTO issue, CPU compatibility, PGO/flag custody and PE/COFF limitations. PGO, BOLT, cross-language LTO and a rebuilt standard library are not adopted. Compare representative correctness, CPU, latency, memory, startup, size and build cost before claiming gains; section 17, CHECK-21 and native/package/release gates remain unchanged. Forbid unsafe fast-math assumptions that invalidate estimator invariants, and inspect emitted PE protections after linking. Do not substitute “release mode” for hardening verification. [S112]

Preserve pure-core unsafe prohibitions and numerical operation/rejection contracts during CPU specialization; provider-owned AES dispatch remains separate. The package must reject an unsupported CPU/VM through a compatible prerequisite path before starting v3 payloads. [Hardening §6.7](windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch) and [the execution workstream](plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream) define owners, candidate admission and native/measurement exits. This changes the selected compatibility direction, not the current compiler flags or any CHECK threshold.

### 18.3 Licensing and provenance

The inspected chrony core headers grant GPL version 2 without “or later.” The sample boilerplate near the end of COPYING is not a replacement grant for those files. A close Rust translation must be planned around GPL-2.0-only compatibility, notices, modification provenance and corresponding-source/build obligations. Changing languages does not erase upstream copyright. [S17, S48]

Review every transitive license and selected alternative. MIT/Apache dual-licensed dependencies can generally use the MIT option for the GPLv2-derived components; Apache-2.0-only code is a compatibility concern for GPLv2-only combinations. `windows-rs` and rustls themselves offer compatible alternatives, but crypto providers, native code and other dependencies still require inspection. OD-13 selects Slint and separately GPL-3.0-only original GUI composition; keep GPL-2.0-only Core/engine independent. The UI-specific grant does not clear shared-code rights, incompatible linkage or the exact framework/backend/runtime/build/native graph. Preserve the [GUI licensing inventory](../crates/nevrotick-ui/LICENSING.md), selected grants and notices alongside the Core port ledger. [S49, S50, S51, S52]

Keep a port ledger mapping each translated file/algorithm to exact upstream source, original notices, intentional behavior changes and validation cases. Maintain a narrow upstream-monitoring process for chrony fixes affecting retained behavior. Never label source-by-source translation “clean room.” If a permissive-only implementation is later required, revisit the implementation strategy before porting.

This document does not grant a new software license or legally clear a dependency graph. The existing [workspace manifest](../Cargo.toml) declares `GPL-2.0-only`; the original [UI package](../crates/nevrotick-ui/Cargo.toml) separately declares `GPL-3.0-only` under OD-13. [OD-05 §7.14](nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026) keeps new code in both updater roles GPL-2.0-only and requires a compatible client/crypto graph before linkage. Component provenance, shared-code rights and the actual locked graph have their own admission records. Licensing of the complete delivered graph and signing-provider eligibility retain their P0/release evidence requirements.

### 18.4 Inherited coverage and mutation gates

Carry forward the website security contract's minimum **90% coverage for modules touching security primitives** and **95% mutation score for each critical source file**. For the Rust project, define executable line coverage as the initial 90% metric, publish branch coverage separately, and require the named adversarial branch cases. This metric choice is a new explicit adaptation because the source rule does not specify line versus branch coverage. [S01]

Maintain a reviewed critical-file manifest covering packet/KE parsers, authentication admission, selection/controller safety, IPC authorization, clock limits, state migration and lifecycle transactions. Do not shrink it to make a gate pass. The 95% gate is per file, not a favorable whole-repository average.

Surviving mutants require stronger tests or independently justified equivalence/exclusion. Compile-failing mutants are unviable, not killed; timeouts require diagnosis; an empty mutant set is not a pass. Unsupported mutation tooling for a critical Windows path is an unresolved gate, not proof that the path is noncritical. [S39]

For every critical file also reconcile requirement-bearing functions/guards with
generated mutants, automatically skipped or unmodeled behavior, and independent
alternative evidence. cargo-mutants 27.1.0 skips `unsafe fn` and cannot generally
see macro/build-generated bodies. A nonempty mixed file can score 100% while a
critical callback or derived validator generates none. Such absent code is neither
a test kill nor an equivalent missed mutant. Use independently specified raw
handler/Serde/garde tests, fault injection and reached native memory/lifecycle
checks as applicable; identify remaining gaps. Preserve the 95% threshold and
historical pure-core receipts within their actual safe-code scope. [S118]

Coverage and mutation are evidence aids, not substitutes for actual protected-effect tests, Windows integration or accessibility observations. Apply the smallest relevant verification campaign to each change; full release qualification belongs to a candidate release, not every documentation edit.

### 18.5 Validation-library selection and admission gates

The following versions were inspected on 28 October 2026, with garde's selection amended by the owner on 29 October. They identify **selected or held design dependencies, not an installed, locked or qualified application graph**. The choice defines one coherent contract path for this product.

| Candidate | Decision for v1 | Evidence and tradeoff |
| --- | --- | --- |
| `serde` / `serde_derive` 1.0.229 | Select for bounded DTO prototype | Structural serialization/deserialization with generated code. Strict field handling and fallible conversion are available; object shape, resource limits and domain rules still need our contract. Inspect proc-macro/build supply chain as well as deployed code [S62, S63] |
| `serde_json` 1.0.154 | Select for fixed IPC/configuration prototype | Direct integer DTOs avoid a floating intermediate. Use the raw bounded decoder with full-consumption checks and map-only DTO handling; avoid a generic Value normalization stage [S64] |
| `serde_path_to_error` 0.1.20 | Optional diagnostic adapter, selected only where useful | Field-path reporting can improve settings errors; apply redaction/bounds and explicit `end()`. It supplies no semantic validation or authorization [S65] |
| `garde` 0.23.0 | Adopt for mandatory shared DTO/settings validation inside private fallible construction | Default derive field coverage, custom rules and reusable reports make rules explicit; the constructor must execute validation. `Valid<T>` proves a validation occurred, not current permission or immunity to invariant-changing mutation. Reports allocate; float ranges alone do not reject NaN [S66] |
| `validator` 0.21.0 | Do not add to initial graph | A viable derive-based alternative if a future comparison favors it; it still needs an explicit validation call and domain construction. Error parameters can include rejected values. Do not install two annotation systems [S67] |
| `zod-rs` 1.1.1 | Do not add to engine, broker or native UI baseline | Runtime schema composition exists, but NumberSchema validates through f64, JSON convenience methods first build Value, and unknown fields are preserved unless strict mode is requested. Adds a schema/representation layer without a current dynamic-schema requirement [S68] |
| Distinct `zod` 0.1.0 | Exclude from this product baseline | Generates TypeScript bindings/SDKs, documents that it is not production-ready, and defaults to its RPC feature. It is a different project from zod-rs; the native UI has no TypeScript boundary to generate [S69] |

The `zod-rs` 1.1.1 package reports release VCS commit `7dc5915c5f915a37d933b542cd7b2f558f723630`. Its core manifest includes serde, serde_json, regex and zod-rs-util, with macros enabled by default; the homepage's zero-dependency claim is not supported by that manifest. This is not a measured binary-size result: shared dependencies, feature unification and linker elimination determine marginal deployed cost. Its panic-on-error `parse` convenience is unsuitable for hostile service input; Result-returning APIs exist. [S68]

The exact-integer mismatch is material. The inspected numeric schema converts through `Value::as_f64` and stores/computes bounds as f64. Thus it cannot distinguish every adjacent integer above 2^53. For example, a bound of 9007199254740992 must distinguish input 9007199254740993; that distinction is lost in a binary64 comparison. **Do not overstate the finding:** the derive's typed `validate_and_parse` later deserializes the original Value, so it need not round every typed output. The preliminary numeric validation is nevertheless floating based, while dynamic reconstructed outputs can expose that representation. This is source-derived suitability analysis, not an executed exploit or a claim that the whole crate is unsafe. [S68]

Likewise, the quoted blanket zero-allocation claim for garde is unsupported: its report stores a vector of errors/paths and messages use storage. The inspected floating range code uses ordinary less/greater comparisons; explicit finite validation is still required for in-memory arithmetic/FFI results. Garde's validated wrappers are useful tools when their semantics fit, but neither they nor Rust newtypes certify input provenance or future context. [S66]

**Feature and license policy:** start from explicit minimal features (`std` and required derive support for the selected Serde crates); leave serde_json `unbounded_depth`, `arbitrary_precision`, `raw_value` and `preserve_order` disabled unless a reviewed need appears. The initial garde declaration is `garde = { version = "=0.23.0", default-features = false, features = ["derive"] }`. Inspect the resolved feature graph, since transitive feature unification can change it. Garde `full`, optional regex/URL/phone rules and web-framework integrations are not selected; a concrete changed contract and reviewed dependency graph are required before enabling more. The inspected Serde/json/path/garde and Zod-related metadata offer MIT/Apache alternatives; record a compatible selected grant under section 18.3 and inspect every transitive component. Validator's published release metadata must be re-pinned before any future alternative selection. [S63–S69]

Before adding any candidate, record its exact package/checksum/origin, release source, supported compiler/Windows targets, runtime/build/proc-macro/native dependencies, enabled features, selected licenses, advisory status and maintenance/security process. Resolve the graph in a bounded project, inspect `cargo tree -e features`, and run the actual parser/constructor fixtures and measured size/peak-memory/error-budget comparisons. No downloaded source or build script was executed for this planning revision.

The direct-name RustSec inventory at commit `40f5be6fb12ed93fc591bf4ab23b7d793b3f2239` contained no advisory files for the seven named candidates (serde, serde_json, serde_path_to_error, garde, validator, zod-rs, zod). That limited observation is **not** a vulnerability clearance: transitive dependencies, procedural macros, exact artifacts and future disclosures remain unassessed until the real locked graph is checked. Package-score signals do not substitute for that assessment. [S70]

The owner has reopened DEC-18 and adopted garde-backed construction to make agent-authored field contracts explicit and validation unavoidable. Future implementation must qualify the real shared constructor/consumer path, demonstrate bounded error/resource behavior within section 17 budgets, and preserve one definition of every invariant. This adoption does not clear dependency, Windows or release gates, and does not require creating a Cargo workspace merely to validate documentation. A TypeScript client would still require exact integer wire semantics, generated-schema parity and an expanded surface review before choosing code generation.

### 18.6 Runtime dependency register

This register records research observed on 28 October 2026, not a Cargo.lock or permission to enable a package's defaults. **Prototype** means the preferred bounded experiment; **held** means a specific unresolved gate prevents adoption; **optional** means add only for a demonstrated need. All production candidates still require CHECK-26. Package versions, repository main and associated VCS revisions are different evidence: a source commit is not a registry archive checksum.

**Historical dependency refresh, 29 October 2026:** the selected Serde, Windows, runtime, error, entropy and diagnostic versions below were the stable registry candidates observed for that refresh. Keep `windows-core` 0.62.2 with `windows` 0.62.2: the latter requires `^0.62.2`, so independently upgrading the projection core to the newer 0.100.0 family would change the generation contract. The held AWS-LC and Schannel references in section 18.7 were refreshed below. No application Cargo manifest/lockfile existed in that research snapshot; the refresh installed no crates, selected no additional defaults and cleared no CHECK-26 gate. The later workspace and its task evidence are summarized in [section 1](#1-current-state-capsule); this historical table is not the current dependency inventory. [S94]

| Candidate and observed version | Owner and intended benefit | Decision, features and limits |
| --- | --- | --- |
| Standard library ownership and checked types | Every component; private newtypes, checked arithmetic, explicit enums, bounded slices and OS-resource ownership remove avoidable invalid states without another runtime | Baseline. `OwnedHandle`/`BorrowedHandle` apply only to compatible `CloseHandle` resources; registry, SCM, crypto, windows and registrations need their correct destructors/lifetimes. Ownership is not exclusive OS authority [S72] |
| Microsoft `windows` 0.62.2 | Role-specific `windows-platform` adapters (section 3.4) and required UI OS integration alongside selected Slint views; generated Win32/COM/WinRT bindings avoid hand-written ABI declarations | Prototype, matching `windows-core` 0.62.2 generation, explicit required `Win32_*` features. This does not select a second Win32 widget UI. Unsafe validity, ownership, thread affinity and policy remain our responsibility [S71] |
| `windows-sys` 0.61.2 family | Small raw adapters and service-wrapper dependency | Use deliberately where a raw projection suffices; do not implement the same boundary twice or force handles/types across incompatible projection generations. Verify exact package metadata at admission [S71] |
| Mullvad `windows-service` 0.8.1, singular | Thin lifecycle adapters for the two services; status results, checkpoints, wait hints and typed SCM controls | Preferred prototype, subject to CHECK-27. It does not establish the account, token, service SID, ACLs or safe stop behavior by itself. Choose one SCM dispatcher/owner [S71] |
| `thiserror` 2.0.21 | Domain, protocol and platform error enums; compiler-checked failure categories reduce ad hoc strings and missed propagation | Prototype; keep public errors typed and bounded. Generated `Display`/`Debug` can still leak fields, so the crate does not provide automatic redaction. An arbitrary error string never selects a recovery policy [S74] |
| `tokio` 1.54.1 | Current Engine prototype for event-driven sockets, deadlines and bounded channels | Current engine selects defaults disabled and `rt`, `net`, `time`, `sync`, `macros` for its current-thread prototype. `io-util` is a conditional future addition that brings `bytes`; admit its actual closure when needed. No `full`, multithread scheduler, subprocess or filesystem feature by default. Qualify the separate on-demand updater runtime candidates under §18.6.1. Broker and UI remain runtime-free [S73] |
| `tracing` 0.1.44 | Shared diagnostics facade with per-process composition, section 12.3 | Prototype with `std` and explicit fields; attributes off initially. `instrument` otherwise records arguments through Debug unless excluded. Do not hold a span-enter guard over await. Sink integration and persisted Windows events are separate; freeze the admitted feature graph so required events and bounded production DEBUG remain available [S74, S105] |
| `getrandom` 0.4.3 | NTS request identifiers/nonces and approved local random values | Prototype when direct OS entropy is needed; no broad PRNG/distribution stack. Current Windows backend uses `ProcessPrng`. The CNG provider separately uses `BCryptGenRandom`. Failure blocks the operation; time is never a seed [S83] |
| `zeroize` 1.9.1 | Engine-owned NTS keys, transient secrets and supported key schedules | Prototype with only needed features. Audit copies, reallocations and key-object drop paths. Abort/forced termination need not run destructors, and this is not a dump/debugger defense [S83] |
| `secrecy` 0.10.3 | Engine secret wrapper where explicit exposure and redacted Debug prevent accidents | Prototype where it improves the API; no automatic secret serialization. Avoid unnecessary clones and wipe temporary plaintext around protected persistence. It does not lock memory or eliminate every prior copy [S83] |
| `arrayvec` 0.7.8 | Optional bounded small buffers or source collections with measured allocation benefit | Use fallible insertion and measured stack/object sizes; capacity exhaustion is a normal typed failure. A fixed-capacity container does not automatically bound aggregate tasks or connection memory [S73] |
| `tokio-util` 0.7.20 | Optional engine cancellation token if lifecycle composition warrants it | Enable only required `rt` capability and count its dependencies. Cancellation communicates intent; it does not terminate a blocking native call. A simpler existing owner/channel is preferred when sufficient [S73] |
| `tracing-subscriber` 0.3.23 / Microsoft `tracelogging` 1.2.4 | Optional diagnostics adapter or ETW profiling | Add only required registry/filter/sink features; qualify optional-filter reload and required-event separation under section 12.3. No environment-controlled production filter or ANSI output by default. ETW provider lifecycle and published artifact parity remain gates; ETW alone is not the durable operational channel [S74, S90] |

The existing Serde selections remain in section 18.5. TLS, certificate verification and AEAD are held separately in section 18.7; they belong only in the engine's NTS adapter, never the clock broker. Protocol/core crates remain portable and forbid unsafe code even when their dependencies contain reviewed unsafe internals.

The published `windows` 0.62.2 package points to source `32c3144490c016fe496a0aed769bce60987a2e9d`. Mullvad `windows-service` 0.8.1 points to `aab40570b50c05b8e6f3c375171727e666ee42a0`. Microsoft also publishes the distinct plural `windows-services` 0.100.0, associated with `a57cc321bfdbac6bb98c488ba49f399da8fcb98a`. Its inspected status API does not expose `SetServiceStatus` failure or the detailed checkpoint/wait-hint control this plan needs, and its start callback is followed by an automatic Running transition. Hold that alternative unless a qualification or upstream change resolves the mismatch. This is an API-fit finding, not a vulnerability claim. Current Microsoft repository main declaring umbrella 0.100.0 is not evidence that the umbrella 0.62.2 package should be replaced by that main version. [S71]

The preferred Mullvad wrapper also needs scrutiny: its inspected control wrapper releases the boxed callback after Stop, Shutdown or Preshutdown returns. Prove callback/context lifetime across permitted late/repeated controls and actual service termination; do not infer safety from the public signature. Callbacks must return promptly, avoid unwinding across the ABI and communicate stop to the owner. If neither wrapper supports the contract cleanly, use a small direct SCM adapter through the same Windows bindings, with one lifecycle owner and the same CHECK-27 gates.

Do not add a UI framework, registry abstraction, general parser, custom allocator, concurrent map or parallel scheduler without a concrete need. `smallvec` can spill to the heap; `bytes` can retain a larger backing allocation; `zerocopy`/`bytemuck` layout checks do not enforce NTP rules. Start with checked byte slices and owned bounded records. No new direct dependency on those libraries, Rayon, DashMap, a web runtime or a calendar-time framework is justified by the present scope. A transitive dependency still belongs in the inventory.

#### 18.6.1 Engine runtime decision and alternatives

Retain DEC-19's **current-thread Tokio Engine prototype**. The reason is maintained coordination of independent UDP reception, DNS, NTS acquisition, retries, control messages and stop requests. Four default sources and the section 17 cap do not establish a need for high throughput or a worker per CPU. No measurement yet proves this runtime faster, smaller, more accurate or more secure than a bounded native design. The feature register above and section 17.1's actual-work limits govern the experiment. [S73]

[OD-05 §7.13](nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026)
permits qualification of narrow on-demand Tokio runtimes for the ordinary
update retrieval/preview worker and independent privileged maintenance
verifier. The initial candidate is current-thread with a finite work owner,
current authorization checks and observed retirement for each role. Qualify
their exact feature, crypto/licence, native, storage and lifetime graphs before
product admission. Keep Tokio outside the UI, clock Broker, pure Core and
unrelated helper paths.

Apply section 3's event-owner rule inside the engine: one serialized owner accepts results into synchronization state and invokes the pure core; acquisition workers return bounded typed results with request/source/policy/clock generations. Recheck current state at acceptance, and preserve the broker's separate authorization/effect owner. Keep the pure core runtime-independent. Broker, native UI and administrative helper do not gain a runtime merely for shared contracts. Section 5.4's IPC wrapper findings require qualified Windows adapters; they do not reject Tokio for engine orchestration or admit it to another component.

A bounded synchronous-worker design or native readiness loop is a credible alternative. It still needs independently responsive control, fair admission, timers, stale-result rejection and the same native completion/recovery rules. Avoiding an executor does not remove those obligations. Choosing Tokio also does not require an async TLS transport; section 18.7.1 permits a qualified synchronous NTS-KE worker. [S73, S75]

Qualify one representative Tokio slice first, following the existing phase boundaries and CHECK-21/26/27: measure section 17 resources with the actual feature graph and security settings; exercise stalled DNS/certificate work, saturated native-job admission, reconnects and stop while observing control responsiveness and timestamp placement. Reconsider the runtime only for a demonstrated budget miss, unresolved platform/security/lifecycle incompatibility, or evidence that a direct design materially reduces complexity while satisfying the same contracts. Compare equivalent workloads if such a problem warrants an alternative; two complete engines are not a prerequisite. Existing later integration/soak gates remain, and this adds no blocker or live behavior to UI-M0.

#### 18.6.2 Windows component reuse and binding coverage

**Source review integrated 5 November 2026.** The inspected NevroTick baseline
`e82f3f6b352fde88beceece4d3084862d8778338` already uses `windows-sys` 0.61.2 in
the native UI and plans the Windows projections above. Preserve that reuse and
section 3.4's narrow role-specific adapters. Generated ABI declarations, typed
COM/WinRT projections and suitable focused wrappers remove routine interop work;
authorization, bounded input, actual native completion, recovery and product
state remain with their existing owners. No general Windows framework or new
runtime dependency is selected by this review. [S132–S136]

Keep upstream source, published package and admitted product graph separate.
The reviewed Microsoft source is `276aec3bebe45c63d9d64ff18134ba6c7f7d279a`;
the inspected crates.io index is `12b557a3fe84361740ee09a3cac32bd447afd53d`.
At that snapshot `windows-sys` ends at published 0.61.2, although upstream
manifests describe a newer generation. `windows-pickers` has only the empty
0.0.0 package in the index; its useful upstream API is not an admitted published
dependency. Focused `windows-registry`, `windows-window`, `windows-threading`,
`windows-time`, `windows-version`, `windows-services` and `windows-reactor`
0.100.0 are published candidates, not automatic upgrades. The Reactor registry
dependency list already differs from current upstream. Verify the selected
archive/checksum/source/features rather than importing examples from main.
The focused candidates' declared Rust 1.95 minimum fits the current workspace's
1.99 floor; this establishes no target, licence or runtime qualification. [S132]

| Existing owner or candidate | Reuse disposition and remaining contract |
| --- | --- |
| Clock, SCM, IPC, IP Helper/Winsock/DNS, mitigation, files and diagnostic adapters | Use the selected generated Windows APIs and compatible wrapper first. Retain resource-specific destructors, actual error results, callback/thread ownership, exact rights and bounded completion. The [W11 reuse map](plans/windows11-integration-follow-up.md#windows-component-reuse-at-the-adapter-boundary) assigns existing W11/CHECK owners; bindings do not replace domain/protocol algorithms, network-path policy or protected-state recovery. |
| Service hosting | Retain the preferred Mullvad `windows-service` experiment and Microsoft plural `windows-services` hold above. The inspected Microsoft source still discards `SetServiceStatus` failure, hides checkpoint/wait-hint/exit-code control and automatically reports Running/Stopped after callbacks. Extended controls exist, but a callback returning `()` cannot return every native handler result. This is API fit, not a demonstrated vulnerability; do not duplicate SCM dispatchers. [S71, S133] |
| `windows-registry` | Conditional candidate when a concrete settings/state adapter is reached. Owned keys, typed values and access options can remove boilerplate. Project DACL/path policy and bounded allocation remain explicit: inspected variable-size getters allocate from the reported value size, and default creation requests read/write. Registry transactions do not atomically cover files or service effects. Do not add a registry layer without a consumer. [S133] |
| `windows-window` | Conditional comparison for top-level window/message-loop plumbing only; it is not a control/layout toolkit. The checked-in Win32 adapter remains reference evidence while OD-13 selects the Slint successor; do not wrap Slint's event loop with this helper by assumption. NevroTick distinguishes `GetMessageW` error `-1`, quit `0` and messages; the inspected upstream `run()` uses a boolean conversion and returns `()`, and destruction errors are not returned by `Drop`. Require equivalent lifecycle/error observability before replacement. This source observation is not a reproduced runtime failure. [S133] |
| `windows-reactor` | Retained source alternative; OD-13 already selects Slint. Revisit only when a concrete issue prevents selected delivery and the existing decision process admits a bounded comparison. Current upstream calls it a preview and requires Windows App Runtime. Compare an equivalent representative fixture, startup/private memory/idle/handles, keyboard/Narrator/UIA, final MSIX payload and UI mitigation compatibility. The closed egui result does not measure Reactor; the [separate live-host Reactor pilot](../tasks/s0.5-ui-comparison.md#windows-reactor--winui-3-live-host-result--5-november-2026) retains actual narrower observations. This source review reopens no general toolkit selection, runtime bundling or UI-M0 scope. [S134] |
| `windows-pickers` | Recheck a real published release when S5.3 export needs a picker; current useful API remains source-only in this review. Standard OS dialogs are reusable, but returned paths still need ordinary-UI file handling, cancellation/error distinction and safe bounds. Never turn a selected filename into an arbitrary privileged service write. [S134] |
| `windows-threading` / `windows-future` | Conditional implementation helpers, not replacements for the selected engine runtime. A pool thread limit does not bound accepted work; waits do not establish a finite shutdown deadline. WinRT async projection is not an executor, and cancellation need not terminate the running closure/native operation. Preserve section 17.1 custody and section 18.6.1's Tokio decision. [S136] |
| `windows-time`, `windows-collections`, `windows-version` | Use only at a concrete WinRT/diagnostic boundary. WinRT 100-ns date/duration values do not replace checked UTC/monotonic/active-time or NTP types or the post-V1 OD-10 proof obligations; collection projections do not replace internal bounded storage. A version query is diagnostic context, not proof of API/policy/hardware support. [S136] |
| `windows-bindgen` | Conditional way to generate a small missing private ABI surface from pinned metadata. First establish the exact gap; keep generator/metadata/output provenance and compatible types. No blanket regeneration of working imports or generator execution on every consumer build is required. [S132, S136] |

**VBS binding names and compatibility:** the release-associated `windows` 0.62.2 cryptography module
at `32c3144490c016fe496a0aed769bce60987a2e9d` contains
`NCRYPT_USE_PER_BOOT_KEY_FLAG` but lacks `NCRYPT_REQUIRE_VBS_FLAG` and
`NCRYPT_PREFER_VBS_FLAG`; the reviewed new header-based `Win32/ncrypt` module
contains both. Do not assume main's namespaces or symbols exist in the selected
published projection. ST-W01/ST-W04 and CHECK-26 own a compatible binding/SDK
choice before dependent storage implementation; supported actual-key behavior
still needs its existing native evidence. REQUIRE and PREFER retain different
fallback semantics, and Microsoft's VBS-flag prerelease notice remains material.
This closes a documentation inventory gap, not the implementation/OS gate. [S135]

**10 November source correction:** that same published projection already exposes
`NCRYPT_USE_VIRTUAL_ISOLATION_FLAG`, which Microsoft's inspected header aliases
as REQUIRE VBS. An explicit conversion through its existing `NCRYPT_FLAGS` is a
viable single-projection engineering option for a VBS-only row. Missing newer
names alone do not require a dependency upgrade or private regeneration. The
[ST-W01 source card](../tasks/windows-protected-storage.md#72-binding-evidence-and-per-call-admission)
records exact source identities and the remaining SDK/status/actual-key gates.
This admits no dependency, target build, key mode, account or native result.

Apply the [development-plan handoff](plans/development-plan.md#44-apply-windows-component-reuse)
at each existing consumer's entry. Preserve Rustls/CNG and Schannel dispositions,
the selected storage fallback, Core priority, Windows/fuzz/storage holds and
UI-M0 D1–D3 deferrals. Candidate evaluation creates no new global release blocker
and does not schedule every alternative. Record measured savings only after a
bounded comparison; no percentage or performance improvement is established here.

### 18.7 TLS, NTS and Windows trust decisions

#### 18.7.1 License gate and finite provider choice

The normal Rustls provider choices are **blocked from admission under the current chrony-derived GPL-2.0-only plan** until authoritative review resolves the exact linked distribution. The 29 October refresh records held `aws-lc-rs` 1.19.0 with `aws-lc-sys` 0.47.0. The checksum-verified published wrapper manifest requires optional `aws-lc-sys ^0.47.0` with dependency defaults disabled; the native package's license expression retains a mandatory `AND Apache-2.0`. The earlier 1.18.2/0.46.0 source findings remain historical evidence. The reviewed `ring` 0.17.14 manifest declares `Apache-2.0 AND ISC`. Those are conjunctive obligations, not an MIT/ISC alternative available for every file. Rustls's own MIT/ISC option does not remove them; Apache-2.0/GPLv2 incompatibility is documented by the relevant licensors. `ring` package VCS metadata also reports a dirty source tree, so archive/source parity must be resolved. This is an admission gate, not legal clearance of a hypothetical final graph. [S76, S94]

Do not silently relicense chrony's translated code, move linked logic into another process as a presumed exemption, or select an old unmaintained provider version solely to avoid this issue. Keep the existing provenance decision until OPEN-1 is resolved.

| Route | Concrete candidate | Qualification and decision |
| --- | --- | --- |
| Rustls plus Windows CNG | `rustls` 0.23.46 with `rustls-cng-crypto` 0.1.2 | First finite prototype route; held for complete graph/license/source parity, unsafe lifetime review, support and NTS interoperability. Explicit provider, defaults disabled, TLS 1.3 only. The CNG provider's default `tls12` must also be disabled [S75, S77] |
| Native Schannel | Existing Windows APIs plus a narrowly owned SSPI/exporter adapter or an upstream wrapper enhancement | Second bounded route if CNG qualification fails. Qualify TLS 1.3, `ntske/1` ALPN, exporters, certificate-time policy, buffer ownership and cancellation on supported Windows. An ordinary HTTPS wrapper is insufficient evidence [S78] |
| Rustls plus SymCrypt | `rustls-symcrypt` 0.2.3 / `symcrypt` 0.5.1 with a qualified native SymCrypt artifact | Secondary held alternative. Documented Windows use requires a separately deployed DLL/import library, not an assumed public ABI into a built-in Windows DLL. Its inspected manifest enables Rustls TLS 1.2 unconditionally; protocol negotiation must still prohibit it [S79] |

`rustls-cng-crypto` is a real complete provider, distinct from `rustls-cng`, which bridges Windows private keys for certificate signing. The inspected source revision `955b52e27ac76041e04459122ab4652875ab39a8` declares 0.1.2/MIT and uses Windows crypto plus Rust support libraries. Published-archive parity and the full graph remain unverified. Its documented Windows CI and Wycheproof tests are useful evidence, not an independent audit, ARM64 qualification or proof of this product's NTS exchange. Review CNG resource destructors, Send/Sync assumptions, global initialization/shutdown and error paths. Cargo feature unification must not reintroduce another crypto provider. [S77]

CNG supplies cryptographic operations; it does **not** turn Rustls into Schannel or automatically inherit Schannel's protocol/cipher registry configuration. Specify the product's TLS policy and supported enterprise restrictions, and diagnose incompatibility without editing global TLS policy. No use of CNG or a FIPS-capable library establishes a product-level FIPS validation.

**AES preference, owner instruction of 30 October 2026:** for the TLS 1.3 NTS-KE client, prefer `TLS_AES_128_GCM_SHA256`, then `TLS_AES_256_GCM_SHA384`, then `TLS_CHACHA20_POLY1305_SHA256` where the admitted provider supports it. This is a client offer preference, not a guarantee of the server's choice or a measured speedup. Preserve mandatory AES-128-GCM support and a compatible non-AES option where available; record provider/enterprise restrictions and test the negotiated result. The pinned Rustls 0.23 provider owns `cipher_suites`; do not copy newer API examples or change machine-wide Schannel policy. [S113]

Qualify accelerated AES through the selected provider's runtime dispatch. x64 alone does not establish usable AES-NI, including under virtual machines; preserve the supported CPU floor and safe fallback. Do not add global `+aes`, `+vaes` or `target-cpu=native` flags for this preference. Measure representative KE handshakes separately from small NTS packet operations, on accelerated and fallback paths, with correctness and latency controls. Hardware capability alone proves neither provider usage nor end-to-end benefit. This instruction admits no new provider/dependency and does not replace section 18.7.3's separate AES-SIV requirement. [S113]

Schannel's exporter primitives are documented: set `SECPKG_ATTR_KEYING_MATERIAL_INFO`, then query `SECPKG_ATTR_KEYING_MATERIAL` and release the returned buffer with its correct API. Microsoft describes RFC 5705; qualify exact TLS 1.3/RFC 8446 label/context/output behavior against independent NTS peers. The checksum-verified published `schannel` 0.1.30 archive, associated with VCS commit `91c925d987e6b1180bfb21fb29959ab3677adc8a`, retains ALPN/TLS 1.3 support and provides no public exporter wrapper in its Rust source. Its changes from 0.1.29 add certificate-store builder options; the required NTS exporter integration and native qualification remain held. Do not improvise cryptographic primitives to bridge this gap. [S78, S94]

The async transport adapter candidate is **`tokio-rustls` 0.26.6**, associated with tag commit `8aebb7c9556ea8024c1b974b84a4a6f2e306889a`. Hold it with the TLS graph, using defaults disabled: its defaults re-enable AWS-LC, TLS 1.2 and logging. Its MIT option and Rustls/Tokio dependencies do not clear the complete provider graph. It preserves access to the Rustls client connection for negotiated ALPN and exporter checks, avoiding an application-written async TLS transport state machine. Explicitly flush the complete NTS-KE request after writing; a buffered successful write is not proof of transmission. [S75]

**Synchronous verification is an execution gate:** the Windows certificate verifier can block inside a Rustls callback while an async TLS future is being polled. A Tokio timeout around that future cannot preempt the callback. Do not poll that handshake on the engine's only responsive event-loop thread. P0 must qualify one bounded execution arrangement for the complete handshake/KE operation, such as fixed admitted worker jobs with independently driven network I/O, retaining the job's permit through actual completion. Calling `spawn_blocking` elsewhere does not make the verifier callback asynchronous; adding a second nested runtime per request is not the design. CHECK-27 proves main-loop/control responsiveness, cancellation, stale-result disposal and bounded stop before admitting this adapter/verifier combination.

If such a worker uses `Handle::block_on` for async I/O/timers, freeze the owner
concurrently keeping `Runtime::block_on` active on the same current-thread
runtime through dependent work's terminal disposition. Entered context and a
cloned Handle supply neither that driver nor runtime lifetime. Preserve §17.1's
shared-pool progress and actual-work custody. Keep original stage/total deadlines
within the operation and a fresh strict expiry/generation/policy guard at actual
publication/effect: `timeout_at` may return `Ok` for an immediately ready value
even at/after expiry. Neither that value nor a wrapper timeout settles native
work. The existing [S2.2 follow-up](../tasks/engine-transport-pilot.md#tokio-refinements-at-the-ke-boundary--9-november-2026)
owns the pending integration cases. [S73]

Keeping that driver active does not by itself qualify Windows TCP progress when
an offloaded worker polls I/O concurrently with it. Before admitting that route,
apply the [selected-version Windows findings](supporting-reviews/windows-os-integration-risk-research.md#92-concurrent-tcp-polling-needs-a-windows-qualification-at-the-ke-choice)
at the actual KE adapter and the existing CHECK-21/26/27 owners. Separately,
[W11-W02](../tasks/windows11-integration.md#w11-w02-reconcile-sleep-timers-and-clock-presentation)
owns the native resume-to-generation/wakeup path: final elapsed-time guards and
same-driver control timers do not establish prompt post-suspend execution.

**Synchronous NTS-KE remains an allowed prototype route:** Rustls `StreamOwned` exposes ordinary `Read`/`Write` with access to its connection. A fixed, admitted worker can own the complete exchange instead of using `tokio-rustls`; choose and qualify one arrangement before integration. The same provider/license, certificate-policy, TLS 1.3, ALPN/exporter, complete-request flush, bounded parsing and generation checks apply. A socket timeout does not establish a deadline for native certificate verification or the whole exchange. Retain the actual job's permit and apply section 17.1's stop/recovery contract whichever transport is selected. This option clears no held TLS or Windows-trust gate. [S73, S75]

#### 18.7.2 Certificate policy is a separate Windows integration decision

**Current-source clarification and item-4 continuation — 29 November 2026:**
the workspace patches the verifier to the existing
[laboratory derivative](../tools/crypto-cng-lifecycle/vendor/rustls-platform-verifier/src/verification/windows.rs).
It uses separate chain/revocation cache-only controls, chain-excluding-root
revocation, no SSL-policy ignore flags and checked normal-date conversion through
2100-01-01. Unknown revocation refuses. These are laboratory facts, not a shipping
profile, full native-job bound or production date envelope. The following pinned
upstream soft-failure/overflow observations retain their historical source scope;
they do not describe those corrected derivative operations.

**Selected V1 profile:** [OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
and [NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
select §8.1's brokered bounded-error clock restoration followed by ordinary
strict Windows PKI at restored Windows time. The complete Roughtime enclosure
must justify the first effect independently; subsequent NTS retains ordinary
identity/chain/signature/algorithm/revocation/offline, service-context and native
work qualification. This profile does not claim TLS, root/CTL/distrust or status
validity at every instant in that enclosure, and requires no new root set or
weak certificate/revocation fallback. NTS failure retains only the justified
approximate-time claim, with precision pending and uncertainty aging.

**Separately selected stronger alternative:** the preceding
[NV-TA-001 §§9.1–9.5](plans/time-assurance-integration.md#91-current-baseline-and-scope--29-november-2026)
and [TA §4.6](../tasks/time-assurance-integration.md#46-windows-wrong-date-profile--29-november-2026)
preserve the bounded isolated Windows-aware verifier candidate. If this
interval-wide profile is selected, complete-time admission must be bound to the
actual accepted path, current profile and supporting status evidence at the same
TLS/NTS consumer. Two opaque endpoint successes may use different paths with an
uncovered middle; they cannot replace its whole-interval predicate. Its first
candidate uses one path covering the complete set, with root/CTL/distrust and
status currentness separately qualified. A new final full handshake may use a
renewed certificate/path with its own complete proof; preserve original basis
and ancestry. These stronger interface/proof obligations are not universal V1
prerequisites for the selected direct profile. The 1 December strict Windows
direction below governs V1; exact route integration, native qualification and
existing execution holds remain open.

`rustls-platform-verifier` 0.7.1, associated with source `252e25161a91af476cbea620e29d277592d27ec7`, is the preferred **normal-operation candidate**, not an approved bootstrap solution. Its inspected Windows path uses the supplied validation time with the OS chain builder, checks leaf revocation, permits unknown revocation status, and uses the default chain engine. A null engine handle selects the current-user context, so test the actual service account and effective stores, not only an interactive user's browser. Its URL retrieval timeout is not proof of an overall connection deadline. Keep certificate debugging/logging/test features disabled. [S80, S81]

Microsoft explicitly documents that a supplied chain-validation time does not control all trust-list, root or revocation checks; a CRL itself must be valid at current system time. Therefore section 8's provisional TLS clock cannot promise unchanged Windows revocation behavior while Windows UTC is grossly wrong. OD-04 §6.9 now selects chain-excluding-root revocation and strict refusal on unusable required status, including offline operation without usable evidence. OPEN-8 must implement and qualify the exact service trust sources, enterprise CA/distrust behavior, evidence freshness, retrieval/cache rules and bootstrap refusal behavior. Never label unknown revocation as a confirmed non-revoked result. A failed required policy blocks acquisition; plain NTP does not become authorized tracking. [S81]

Windows chain validation may retrieve intermediates, roots or revocation material and may block. Observe whether each fetch is made by the engine or delegated Windows services; an engine firewall rule cannot be assumed to constrain delegated traffic. Apply explicit allowed resource/protocol policy, finite retrieval settings, bounded work and residual disclosure. If the chosen verifier cannot express the required policy, it fails admission until a qualified configuration/adapter resolves it. System-wide root updater behavior must not be silently disabled to make this application fit.

Use [R-05's retrieval refinement](nevrotick-research-handoff.md#7-r-05--windows-trust-with-a-wrong-system-date)
for the selected wrapper's separate chain/revocation cache controls, revocation
retrieval timeout scope and paired native observations. These settings supplement
section 17.1's actual-job lifetime contract; they establish neither an overall
handshake deadline nor permission to weaken the selected trust policy.

**HTTP scope gate:** OPEN-8 must identify each direct/delegated retrieval owner, protocol version and enforcement boundary. Resolve incoming/outgoing HTTP framing, prohibited HTTP/2/3 fields, receiver-compatible URI/header limits, encrypted transport and intended redirect behavior against the six conditional ASVS rows in section 14.8.4. If a route intentionally retrieves signed PKI material over plain HTTP, its object signatures do not satisfy literal transport encryption; record the scoped exception and residual exposure. Every permitted redirect hop and final destination must meet policy. Server-only HTTP exclusions remain distinct.

**Extreme-date source lead:** the pinned Windows verifier source computes its FILETIME interval through `(since_windows_epoch * 1_000_000_000) / 100` in `u64`. Independent integer arithmetic puts the first overflowing multiplication at **2185-07-21 23:34:34 UTC** (Unix second 6,802,270,474). This is a static-source qualification lead, not a reproduced failure of an installed artifact. Before normal or provisional certificate verification, qualify supported date ranges and checked epoch/unit conversion; a grossly wrong OS date can reach the normal path too. Do not silently clamp or wrap an invalid date into a valid-looking certificate time. Reject it into the explicit recovery/Blocked policy, or qualify an upstream-corrected adapter/artifact with new provenance. OPEN-8/CHECK-9/27 require boundary and far-future fixtures in the actual selected build. [S80]

`rustls-native-certs` 0.8.5 is a different held alternative: it loads roots for a Rust verifier and does not reproduce Windows chain-policy/revocation semantics. Do not silently enable certificate-file environment overrides in a service. Choosing a controlled root snapshot for bootstrap would require its own trust-update and revocation specification, not an unreviewed fallback after normal validation fails. Normal and provisional sessions/tickets remain isolated, with bootstrap resumption disabled initially. [S80]

The normal/provisional session split does not settle association authentication
lifetime. Section 7.4 now records the accepted ordinary 48-hour lifetime,
renewal by 24 hours and 60-second local trust grant with 30-second reassessment.
R-05 must qualify its current trust issuer and actual consumers. S2.3 cache reuse
still requires a separately selected cumulative resumption/full-authentication
and lifecycle continuity contract. Certificate expiry alone is not association
expiry, and old authentication time alone is not current revocation evidence.
[S116]

For ordinary S2.2, the [crypto profile card](../tasks/s0.1-crypto-feasibility.md#ordinary-s22-trust-profile-and-native-work--5-november-2026)
owns the required freeze of actual principal/profile, effective stores, validation/
date range, revocation/offline, retrieval/egress and policy-change contracts; the [W11 owner](../tasks/windows11-integration.md#430-ordinary-s22-windows-qualification--5-november-2026)
qualifies the selected lab path and later installed-service context separately.
The selected V1 policy requires evidence that the actual adapter enforces its
strict status checks. An opaque success from an upstream soft-fail path cannot
issue a V1 trust grant. Qualify the existing native adapter or a narrow upstream
change where its interface lacks required policy control or evidence; this is
not permission to replace Windows validation with a new validation algorithm.

##### V1 Windows-native strict trust — 1 December 2026

[OD-04 §6.9](nevrotick-owner-decisions.md#69-strict-windows-native-certificate-trust-for-v1--1-december-2026)
settles the policy direction. This contract applies to new ordinary full KE and
the current-status issuer required by §7.4; neither the laboratory derivative
nor the written policy establishes shipping qualification.

| Boundary | Required V1 contract |
| --- | --- |
| Native full-handshake validation | Use `CertGetCertificateChain` with `CERT_CHAIN_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT`, then `CertVerifyCertificateChainPolicy(CERT_CHAIN_POLICY_SSL)`. Require successful API execution, no disqualifying chain/status error and `CERT_CHAIN_POLICY_STATUS.dwError == 0`. |
| Identity and cryptography | Supply the intended KE server name, `AUTHTYPE_SERVER` and expected server-auth usage. Retain chain signatures, algorithm/strength policy, full-handshake date checks and TLS handshake-signature verification. Peer-supplied intermediates are supporting inputs, never added trust anchors. |
| No ignored failures | Do not enable unknown-revocation, invalid-name/date/usage, untrusted-CA or revocation ignore flags. A positively validated current status under the selected native profile is required; unknown, unavailable, missing, stale or unsupported status is not success. |
| Service trust context | Identify the actual service principal, profile loading, chain engine and effective machine/service/enterprise stores and distrust inputs. A null engine means current-user context, not automatically the intended installed-service context. No GUI-user store, environment-supplied CA file, extra root or peer-trust shortcut is an implicit fallback. Root removal/explicit distrust and applicable managed restrictions still apply. |
| Result binding | Bind the exact TLS leaf, actual accepted chain/path, expected name, source identity, original full-authentication proof, policy generation and usable evidence boundaries to the association. Preserve typed refusal reasons. Recheck current generation and all deadlines before publication and at §7.4's actual consumers. |
| Cached evidence | Admit only authenticated, applicable evidence whose current validity and finite reuse boundary are established by the qualified native profile. Rechecking cached data does not refresh its publication time or extend its expiry. Unsupported/missing freshness information cannot create a reusable grant. A usable cache may permit operation while retrieval is unavailable; there is no stale-evidence grace or soft-fail mode. |
| Grant and invalidation | Clamp the local grant to assessment start + 60 seconds, the earliest applicable evidence boundary and original association expiry. The 30-second reassessment is bounded/coalesced local maintenance, not mandatory remote retrieval each tick. Invalidate affected grants on detected relevant changes; qualify the covered stores/policy/cache inputs without claiming a global instantaneous epoch. |
| Refusal and recovery | Unclassified change or temporary inability to establish current trust pauses affected sends/admission and retires pending exchanges. A fresh qualified current assessment can restore a still-young retained association for fresh requests. Confirmed applicable revocation, distrust, root removal or prohibition retires authority and fences affected current evidence. A new handshake cannot override an active prohibition. |

The native API mapping is deliberate NevroTick policy. Microsoft's general TLS
guidance favors leaf-only checking and tolerating unavailable revocation; those
availability choices are not adopted here. The root's exclusion from ordinary
revocation checking does not exempt it from current trust and explicit distrust.
Windows-root import alone and use of CNG cryptographic primitives establish
neither this native certificate policy nor Schannel behavior.

**Two distinct time questions:** new full KE validates its certificate at the
current admitted ordinary Windows time. Ongoing association maintenance preserves
the original authentication-time certificate-validity proof and separately
checks applicable current revocation/distrust/algorithm policy. The original
leaf's `notAfter` is not automatically an association cutoff. Passing the old
authentication time to chain building alone is insufficient: Windows also uses
that argument to decide whether a listed revocation applies, while CRL validity
uses current system time. Require a qualified native arrangement that detects
revocation occurring after authentication without generic ignore-time flags;
if unavailable, the dependent runtime remains blocked. Retain §8.1's qualified
Roughtime → broker coarse correction → strict NTS sequence for a badly wrong
clock. A provisional `FILETIME` cannot substitute for its prerequisites.

**Retrieval and resource contract:** distinguish
`CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL` from
`CERT_CHAIN_REVOCATION_CHECK_CACHE_ONLY`; neither setting alone means every
native/delegated lookup is confined. The laboratory's both-cache-only settings
do not select a production cache-only policy. Implement bounded refresh through
permitted native/evidence paths and fail closed if required evidence cannot be
obtained within the effective policy. Trace AIA, roots/CTLs, CRL/OCSP, DNS and
redirects to their actual process/service owners. No silent bypass of required
proxy, interface, IP-family, DoQ or destination policy, and no new HTTP exception
or machine-wide trust/update-policy change, follows from native validation.
The existing HTTP scope gate and §17.1 remain. An accumulative revocation URL
timeout does not bound the complete native call; retain job permits, inputs and
handles through actual completion/cleanup and reject late/obsolete results.

**Qualification exit:** the [crypto case matrix](../tasks/s0.1-crypto-feasibility.md#v1-strict-windows-trust-acceptance--1-december-2026)
binds original/current evidence semantics, finite freshness/retrieval/work
profiles and actual issuer/consumer behavior to CHECK-8/9/15/21/26/27.
Strictness can reduce source availability and does not guarantee immediate CA
publication/delivery, complete Windows distrust data or protection against a CA
already trusted by the selected policy. Saved quorum and no automatic plain-NTP
fallback remain. No accepted production graph or native pass is claimed.

Primary API evidence, checked 1 December 2026:
[chain construction and time/revocation controls](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain),
[SSL policy result semantics](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certverifycertificatechainpolicy),
[server identity and ignore flags](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-httpspolicycallbackdata),
[freshness/cache parameters](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cert_chain_para)
and [RFC 8915 §8.5](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.5).

**Supplementary distrust deferred after V1 — 14 November 2026; scheduling amended 29 November:**
[OD-20](nevrotick-owner-decisions.md#24-od-20--supplementary-certificate-distrust-after-v1)
places OneCRL/CRLite integration in post-V1 TRUST-0, now third under
[OD-16 §20.4](nevrotick-owner-decisions.md#204-nts-pool-srv-first--29-november-2026),
after NTS-SRV-C01 and MATH-C01 and before MT-0.
[NV-TRUST-001](plans/post-v1-certificate-distrust.md) owns the proposed
authenticated-data, actual accepted-chain, coverage/currentness and
association-invalidation contract. Separate root removals and distrust-after
constraints require their own scoped policy; the two feeds do not establish
complete Firefox trust-policy parity. Strict error handling does not establish
the freshness or completeness of Windows distrust data.

This supplemental feature adds no V1 implementation or release requirement and
does not weaken the existing OPEN-8/R-05 profile, native, retrieval, bootstrap or
association-lifetime gates above. The initial future integration may add
rejection decisions; it may not silently override native rejection. Any later
use of CRLite to replace only missing native leaf-revocation evidence requires
separate qualification and the existing policy-decision process. A bundled
snapshot proves only snapshot-scoped capability; timely emergency response
requires separately qualified update/currentness and reaction behavior. No
feed/provider/updater or production result is adopted by this amendment.

#### 18.7.3 NTS packet AEAD, entropy and parser reuse

NTS algorithm 15 is `AES-SIV-CMAC-256`. The candidate `aes-siv` 0.8.0 uses `Aes128Siv` with a **32-byte total key**, comprising two AES-128 keys. `Aes256Siv` uses a different total key length, and AES-GCM-SIV is a different algorithm. Qualify the low-level SIV associated-data/nonce mapping and permitted nonce lengths against RFC 8915 and independent vectors. For NTPv4, test the exporter label `EXPORTER-network-time-security`, the five-byte protocol/AEAD/direction context, and distinct 32-byte C2S/S2C keys. TLS cipher suites and NTS packet AEAD are separate choices. [S20, S82]

This AEAD candidate is **held** until its entire dependency graph, features, key-schedule zeroization, release provenance, vectors, invalid-tag behavior, target support and native mitigation footprint qualify. Its maintainers explicitly state no independent security audit and an incomplete constant-time assessment; do not borrow an audit claim from another RustCrypto crate or from a downstream daemon. Disable unused default allocation/randomness or alternative algorithm features only when the required API and tests still work. Use maintained cryptography; do not implement AES/SIV ourselves. [S82]

Stable ntpd-rs 1.9.0 at `46ec9bb4d5b6cb24f814f5543d85b9138afb4cba` is a useful source of reference behavior, vectors and an interoperability peer. Its `ntp-proto` API explicitly lacks stability guarantees and its graph includes broader runtime/crypto behavior; it is not admitted as a tiny packet-only crate. Wholesale controller adoption would change DEC-1 and must be evaluated separately. Repository main's 2.0 alpha is not the selected stable reference. [S84]

#### 18.7.4 Deferred post-quantum migration

[OD-24, 5 December 2026](nevrotick-owner-decisions.md#28-od-24--post-v1-post-quantum-cryptography)
places [PQC-0](../ROADMAP.md#pqc-0--post-v1-cryptography-migration) in a separately
tracked post-V1 workstream. [OD-24 §28.1](nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026) places it after CLK-C01 and before KHR-0 without changing V1 gates. David's low-impact assessment is limited to passive recording and later
decryption of time traffic; active peer authentication, still-usable/restored
keys, privacy and signing trust retain separate threat assessments.

[NV-PQC-001](plans/post-v1-pqc.md) owns the current-source inventory, bounded
provider comparison and future implementation/qualification. A hybrid TLS key
exchange does not make classical certificate signatures, NTS packet AEAD,
Roughtime or update signatures post-quantum. Preserve strict Windows trust,
TLS 1.3/ALPN/exporter separation, actual negotiated provenance, current policy
at consumers, original association age and native-completion custody. Neither
a Rustls upgrade nor Windows support alone changes the explicitly selected
provider. The plan selects no new provider, fallback policy, cryptographic
implementation or native execution; §§18.7.1–18.7.3 and existing holds remain.

### 18.8 Development dependencies that target real bug classes

These tools run in development/CI and are excluded from the installed runtime. Their licenses, build behavior and source integrity still need review. Tool availability is not evidence that a product property has been tested.

| Candidate | Specific use and evidence | Limits / selection rule |
| --- | --- | --- |
| `proptest` 1.12.0 | Generate NTP era/overflow/bounds, exact integer round trips, interval/selection invariants and lifecycle event sequences; retain minimized failures as regression fixtures | Prototype. Pair properties with independent analytic/reference expectations; properties copied from implementation can agree with the same bug [S85] |
| `cargo-fuzz` 0.13.2 with libFuzzer | Fuzz bounded packet/KE/IPC/state decoders and pure transition sequences; assert resource bounds and absence of unauthorized effects | Prototype portable harnesses; pin and qualify the exact sanitizer/toolchain/target lane. Official guidance includes Windows MSVC ASan; some repository README guidance is older. Do not claim every Windows FFI path is thereby covered [S85] |
| Miri | Find undefined behavior in supported portable unsafe-adjacent harnesses and internal ownership abstractions | Selected targeted lane where supported; cannot certify Windows kernel/API contracts or unrestricted native FFI [S85] |
| Application Verifier, GFlags/PageHeap and CDB | Observe reached Windows heap/API misuse and capture faults on owned native candidates | Adopted development tools with healthy/heap-overrun/invalid-handle bootstrap controls; see [native memory workflow](windows-time-development-hardening.md#951-adopted-native-memory-workflow). Per-image configuration and cleanup are required; installation and crash-free execution establish no application, allocator-wide, leak or soak qualification |
| Loom 0.7.2 **or** Shuttle 0.9.8 | Model a concrete shared-state protocol such as admission ownership, stop handoff or stale generation delivery | Optional after a real concurrency problem exists. Loom explores instrumented models; Shuttle supplies reproducible randomized schedules. Neither automatically explores the entire Tokio/SCM/Windows system [S86] |
| Kani | Actual-source finite arithmetic proofs, or selected authority-state invariants | Mathematical proof is mandatory under §20.1.1; Kani is one verifier choice, with admitted toolchain, complete domain and explicit bounds/assumptions. Unmodeled Win32 behavior remains outside its claim [S86] |
| `cargo-llvm-cov` 0.9.1 | Produce the actual executable coverage evidence required by section 18.4 | Prototype x64 MSVC lane; tool binary support is not equivalent to instrumentation support. ARM64 Windows has a separate toolchain/instrumentation gate [S87] |
| `cargo-mutants` 27.1.0 | Challenge tests of every named critical source file and enforce the inherited per-file gate | Prototype; report excluded/equivalent/unviable/time-out cases honestly. Qualify Windows-critical code rather than deleting it from scope [S87] |
| `cargo-nextest`, exact version to pin | Faster feedback, process isolation and explicit test groups if measured suite complexity warrants it | Optional. Clock/service mutation needs an external exclusive VM lease; a runner-local serial group is not a machine-wide lock. Never add Defender exclusions to improve benchmark or test throughput [S87] |
| `cargo-deny` 0.20.2 | Advisory, license, duplicate/banned package and expected-source checks over the actual graph | Prototype release gate with reviewed policy. A broad license allowlist or stale database can still accept an inappropriate graph; add positive/negative checker fixtures [S88] |
| `cargo-vet`, exact version to pin | Preserve scoped dependency review/audit decisions and import only trusted, relevant review records | Optional review system once there is reviewer capacity. It records assessments; installing it does not perform an audit. Do not count another scanner of the same advisory database as independent assurance [S88] |
| `cargo-auditable` 0.7.7 | Embed dependency metadata in the built binary so later incident review can identify actual shipped Rust components | Prototype build-only addition; verify the PE section survives linking/stripping/signing. It complements, rather than replaces, the full native/build/SBOM and artifact manifest [S88] |

Use compiler/doctest compile-fail cases for private-constructor and domain API guarantees. `trybuild` 1.0.122 is optional only if maintaining those fixtures becomes materially simpler. Do not add a test framework for every possible concern. A crate requiring all-new build machinery must justify that cost against an actual unresolved failure mode.

### 18.9 Admission, upgrades and the advisory snapshot

For **each** admitted runtime, build, proc-macro and native dependency, maintain a record with: owner and removed bug/complexity class; exact package/version/source/checksum; selected license and notices; MSRV/targets; enabled features and complete transitive closure; unsafe/native/build-script surface; network/file/process behavior; advisory and maintenance evidence; negative/positive qualification cases; measured size/memory/startup cost; update/remediation owner and rollback constraints. Unknowns remain explicit blockers for the affected choice.

CHECK-26 resolves the actual production graphs for x64 and any supported ARM64 target, separately from developer tooling. Use Cargo.lock, locked builds and feature-tree inspection; check additive features and duplicate Windows projections. Review generated code, archives and native objects rather than assuming the top-level manifest is complete. Keep test providers, TLS 1.2, debug certificate logs, example servers and broad framework defaults out of production unless expressly required. A lean source graph is a candidate for lower overhead, not a measured performance result.

A direct-name RustSec review at commit `40f5be6fb12ed93fc591bf4ab23b7d793b3f2239` inspected the non-truncated tree and matching records for 35 additional named candidates, followed by the separately added `tokio-rustls` adapter. Its historical RUSTSEC-2020-0019 memory-growth record was fixed well before the observed 0.26.6 candidate. This was **not a resolved lockfile, transitive, native or vulnerability audit**. Advisory absence does not establish safety. Relevant observed fixed-version floors include: [S70, S93]

| Package / record | Observed fix relevant to the candidate | Design consequence |
| --- | --- | --- |
| Rustls, RUSTSEC-2026-0285 and RUSTSEC-2026-0346 through 0349 | The proposed 0.23.46 includes the observed fixes; 0.23.45 alone does not cover all four later records | Do not relax the candidate to an earlier 0.23 patch; disable unused compression/ECH/logging surface and recheck current advisories before locking |
| Tokio, RUSTSEC-2026-0384 | Interval race fixed in 1.54.1 after introduction in 1.54.0 | Use the patched candidate; timer/state tests remain necessary. Other records and target applicability still require graph review |
| `bytes`, RUSTSEC-2026-0007 | For the affected newer family, fix is 1.11.1 or later | Even without a direct `bytes` declaration, inspect Tokio's resolved transitive version and feature closure |
| `tracing` / `tracing-subscriber` | RUSTSEC-2023-0078 fixed by 0.1.40; RUSTSEC-2025-0055 by 0.3.20 | Candidate versions clear those known floors; do not infer that log values, ANSI output or secret redaction are automatically safe |
| `ring` / `aws-lc-sys` | The observed 0.17.14 / 0.46.0 exceed relevant known patched floors | This does not remove the independent license blocks. The blanket ring unmaintained report RUSTSEC-2025-0007 was withdrawn; do not repeat it as current fact |

The snapshot only supports these scoped historical observations. The 29 October held AWS-LC candidate refresh is 1.19.0/0.47.0; its license gate remains unchanged, and registry/source freshness does not establish a new complete-graph advisory audit. P0 establishes a fresh policy for advisory update age and documented remediation deadlines; releases rerun it against the complete locked graph and exact binaries. Do not globally ignore warnings because a record appears Unix-only, informational or outside a presumed execution path; document precise reachability or withdrawal evidence. Conversely, do not report an unexecuted source concern as an exploitable product vulnerability.

### 18.10 Packaging tools and dependency limits

Keep one complete MSIX and no separate service/runtime prerequisite. Qualify the actual packaging SDK/tool, manifest schema, CPU/OS requirements and exact payload under OPEN-14; an authoring tool is a build dependency, not permission to split the product. The retained MSI/WiX route is fallback/reference material only. If David revisits it, current WiX 7 licensing includes an Open Source Maintenance Fee/EULA; OSS status alone does not establish free eligibility. At the research date, the documented 7.0.1 release is a security update. Resolve its exact version, security baseline and EULA/eligibility before adoption; no purchase or license acceptance occurred here. Do not select an unsupported old tool to avoid qualification. [S92]

The initial dependency outcome is deliberately incomplete where evidence matters: Windows bindings, owned error/state handling and the bounded runtime are prototype selections; TLS crypto, certificate/bootstrap policy, AEAD and the exact MSIX toolchain remain explicit admission gates. All can be researched and prototyped within the existing process and single-package design. No general-purpose “hardening crate” can replace service isolation, current authorization, Windows policy, source agreement or safe clock discipline.

---

## 19. Single-package distribution and signing

### 19.1 Mandatory single-product contract

**The selected v1 delivery target is one complete hardened MSIX for direct distribution**, under [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026). Signing and publisher-trust arrangements remain deferred; their unresolved state does not block source/package preparation or establish public-installation trust. The package contains the native UI, engine service, clock broker service, administration helper, required runtime payloads, resources and licenses for the supported architecture. Qualify package registration and machine-service ownership together; a per-user registration alone does not define service lifetime. Normal installation includes all required components. Optional shortcuts and tray preferences are not separate products. The selected direction proves no complete package, native or release qualification.

The user sees one product name, release version, Installed apps entry, update operation, repair operation and uninstall operation. They never need to find a second engine installer, match independent UI/service versions, run a privilege-provisioning script or discover that removing the visible app left a hidden service. A nominally single downloader that creates independently managed UI and service products does not meet REQ-9.

This is a distribution and lifecycle decision. Keeping separate runtime processes is still necessary to restrict authority. Install-time elevation does not make the UI elevated at runtime. All required payloads are present in the package; no hidden unsigned download or externally installed WebView runtime is part of setup.

### 19.2 Lifecycle and user expectations

| Operation | User-facing contract | Security and recovery contract |
| --- | --- | --- |
| Install | One setup explains background synchronization and W32Time takeover, requests the normal installation elevation, then reports readiness | Preflight tokens/ACLs/IPC, journal prior state, activate one broker generation; no clock write before ownership |
| Everyday use | Open a normal-user UI; closing it leaves synchronization running | No inherited installer elevation; privileged settings invoke a specific UAC helper operation |
| Update | Check for updates; when a verified eligible target exists, ask “Update now?”; Yes downloads, verifies and installs that complete package, with normal UAC/OS prompts and any required restart shown | §19.8 binds consent to the exact target; independently admit before quiescence, stage a compatible generation, reconcile state and resume only after validation; no separate routine Download/Install click or silent reboot |
| Repair | One repair restores installation integrity while preserving configuration | Validate all privileged inputs; preserve trust policy, consumed correction budgets and ownership journal; do not revert to permissive defaults |
| Uninstall | One removal removes UI, helper and both services and explains the restoration outcome | Cancel only currently owned corrections, restore prior W32Time state if still applicable, remove product-only rights/rules/secrets; preserve recoverability if restoration fails |
| Failed or interrupted operation | A clear incomplete/failed state with a bounded recovery route | Durable transaction stages; no success solely because files were copied or removed; later admin/GPO choices are respected |

The installer must not launch the everyday UI with its elevated token. If a safe unelevated launch is not available, leave launching to the user. Setup must support operation without a logged-in UI and handle another user's old UI process. A package update reduces independent-version confusion but cannot eliminate old in-memory code: every connection checks protocol, release compatibility, policy revision and runtime generation before a protected action.

Do not delete the only recovery code or journal before restoration has a durable outcome. Removal via Windows Settings and the supported unattended administration route must behave consistently. Failure to restore is reported honestly; an unrecoverable OS failure may still require administrator intervention. This specification promises an engineered recovery path, not transactional control over arbitrary host/kernel failures.

### Installation and removal ownership flow

```mermaid
flowchart TD
    P["One complete approved package"] --> V["Preflight complete payload, identities, policy and recovery"]
    V -->|"Fail or required rollback disabled"| X["Stop before clock takeover"]
    V -->|"Pass"| J["Durably record prior W32Time state and ownership generation"]
    J --> O["Quiesce prior owner and activate one broker generation"]
    O --> C{"Activation verified?"}
    C -->|"Yes"| A["One installed product: UI, engine, broker and helper"]
    C -->|"No"| R["Recover transaction using current ownership evidence"]
    A -->|"Update or repair"| Q["Quiesce and validate complete replacement"]
    Q -->|"Compatible and verified"| A
    Q -->|"Failure"| R
    A -->|"Uninstall"| U["Quiesce owned corrections; begin removal"]
    U --> D{"Captured restoration still authorized?"}
    R --> K{"Prior working product can be restored safely?"}
    K -->|"Yes"| A
    K -->|"No"| D
    D -->|"Yes"| W["Restore prior W32Time state and commit result"]
    W -->|"Durable success"| F["Finalize removal of product components or rollback cleanup"]
    W -->|"Restoration failed"| B["Preserve recovery mechanism; report incomplete state"]
    D -->|"No or uncertain"| X2{"Safe removal without restoration established?"}
    X2 -->|"Yes; record later administrator or policy choice"| F
    X2 -->|"No"| B
```

The removal node is a transaction, not an instruction to delete recovery code first: section 11 and section 19.2 require durable restoration results before removing the last recovery mechanism. Update-driven removal of the old version does not release ownership to W32Time. Every rate reset, including cleanup, requires current ownership. A private journal cannot overrule a later administrator or Group Policy decision.

“Prior working product” requires current release eligibility and compatibility
with retained mandatory state, not merely a valid old signature or an earlier
successful run. The [release policy](release-policy.md#6-mandatory-state-compatibility-and-owned-recovery)
separates listing containment, corrective code and owned state recovery.

### 19.3 MSI implementation and maintenance security

**Retained fallback/reference only:** this section preserves the earlier MSI design if David later reconsiders delivery on concrete technical evidence. It is not a parallel implementation, required intermediate installer or source of MSIX lifecycle hooks. The selected MSIX design must establish its own supported mechanisms under section 19.4 while retaining sections 11 and 19.2's authority/recovery guarantees.

Apply section 11.2's durable maintenance-startup inhibition and queued SCM restart
qualification throughout install/update/repair/rollback/removal. A stopped-status
observation alone does not establish maintenance quiescence. [S120]

Prefer Windows Installer's declarative service registration/configuration tables where they express the intended operation. `MsiServiceConfig` supports required-privilege and service-SID settings; these do not grant a missing user right and do not prove the resulting token is correct. Any additional service-right/ACL/W32Time action is narrow, typed and reversible. Actual tokens are checked before actuation. [S58]

Evaluate `MsiLockPermissionsEx` before custom ACL actions for package-owned
resources it can express. Qualify fixed descriptors, account/service-SID resolution
and parent-before-child installation ordering. Ordinary MSI properties are not
substituted in its `SDDLText`; ambient user/environment examples establish no
privileged product identity. Inheritable parent permissions can protect later
children, but the table does not reapply an individual descriptor to every runtime
replacement. Final owner/inheritance/DACL checks remain necessary. The
[declarative-permissions research](plans/windows11-integration-follow-up.md#3-service-lifecycle-installation-and-com)
selects no authored MSI table or new runtime dependency.

Direct system-changing custom actions need deliberately authored rollback. Schedule the corresponding rollback action before its deferred action, handle interruption midway, and combine it with the protected product journal. Windows Installer does not automatically undo every direct external effect. If required rollback is disabled, reject installation before ownership or other dependent machine-state changes; do not continue and hope the journal is enough. [S57]

Treat public properties, custom-action data, repair sources, feature selection, transforms and temporary paths as potentially hostile at the elevated boundary. A standard-user-initiated maintenance operation may run privileged. Use fixed service identities, protected code/destination paths, bounded allowlisted values, handle-safe file operations and safe dependency loading. No shell command, arbitrary registry path, arbitrary executable or arbitrary target file is accepted from those inputs. An authenticated MSI is not a reason to trust its invocation parameters. Administrative deployment transforms require their own trusted policy and must not widen ordinary-user control. [S59]

Select and qualify major-upgrade sequencing explicitly. MSI distinguishes upgrade-driven old-product removal; both those conditions and the durable ownership generation must protect the new controller. The old uninstall phase cannot enable W32Time, reset a successor's rate, remove successor-owned account rights or delete migrated state. [S60]

Repair and downgrade are separate from rollback. Repair cannot silently reset sources, bootstrap settings or consumed step/correction budgets. An old valid signature is insufficient permission to install an older security policy or incompatible schema. Reject unsupported downgrades; provide an explicit elevated recovery operation only for a qualified compatible version. OS policy and a malicious administrator remain outside the application's guaranteed anti-rollback boundary.

### 19.4 Future complete MSIX gate

**Selected delivery direction, qualification outstanding:** one complete hardened MSIX distributed directly; Microsoft Store publication is rejected under [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026). The [existing MSIX plan](plans/windows-msix-store.md) retains supported package, service, recovery and hardening work. The 25 November [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026) adopts the in-app TUF-authenticated updater design in §19.8; signing/provider, qualified trust/time/client integration, actual hosting and surviving Windows deployment/recovery remain unresolved. No Store submission or refusal is a prerequisite. Source/package preparation continues, while native work retains its existing scope and execution requirements. No tool, signer, provisioner or public-release qualification is asserted.

Windows supports packaged services and requires administrator installation for them. The declared service account choices are LocalService, NetworkService and LocalSystem; the reference virtual-account broker is not a direct manifest fit. A different account mapping must prove equivalent isolation. The package format never justifies broadening the broker to LocalSystem by default. [S43, S44]

Restricted service capabilities and custom installation/removal hooks also affect the distribution route. The documented custom-action mechanisms have narrow game/partner restrictions; they are not a generally available cleanup hook for this utility. Direct distribution does not waive platform-enforced capability or supported-lifecycle requirements. [S45, S61]

The [retained MSIX/Store research](plans/windows-msix-store.md) supplies useful platform evidence, but its former Store-submission and free-signing route is superseded by OD-05 §7.9. Reconcile the actual direct package identity, required capabilities and supported provisioning without assuming Store approval, Store-assigned identity or Store signer admission. A service capability or machine-scope event registration may still have platform requirements outside the Store; identify and qualify the reached mechanism rather than treating sideloading as a universal bypass. Signing and hosting decisions remain deferred, and source/resource preparation must continue without speculative provider onboarding.

A separate-process LocalService/service-SID design is a candidate to compare,
not an adopted substitute for section 4.1. Default LocalService clock authority
does not prove a suitable effective token. The supported provisioning method
must remove engine privileges and establish object/process isolation before
normal work, preserve them through repair/update and tolerate managed-policy
differences. Manifest validity alone establishes none of this; a mandatory first
UI launch or a wider LocalSystem broker does not close the gap.

Before setters or orchestration, establish the proposed actor's exact required
rights on the actual deployment-created service objects. Generic default DACLs,
elevation and account names cannot substitute. Separately establish supported
invocation before first functional work without UI launch and reentry for each
claimed servicing path. Apply [plan §7.5](plans/windows-msix-store.md#75-pre-start-provisioning-authority-and-admission--5-november-2026):
disabled/quiescent configuration and activation prerequisites precede a controlled
SCM start into bounded authenticated management/admission behavior; fresh process
identity, token/object and mitigation checks precede normal functional exposure.
SCM launch/Running is not that admission, and prior markers cannot admit a new
process. Creation-time protection already applies; safe refusal must preserve
the separately authorized recovery path for an earlier takeover.

Public delivery of the selected MSIX requires **every** applicable gate below for the actual distribution route. These are qualification/release conditions, not prerequisites for source work or preparing an honestly labelled package candidate:

1. The complete UI, engine, broker, helper and required payloads are included; there is no separate MSI prerequisite or manual rights-provisioning step.
2. Effective service identities, privileges, process/token/file isolation and broker network restrictions meet the same security boundary.
3. Required provisioning is supported and configures the effective boundary before service exposure. Record platform capability requirements and actual admission for direct distribution; unresolved required capabilities keep the dependent native/release claim open, without recreating a Store submission prerequisite.
4. Installation, update, repair/reset, ordinary Settings uninstall and supported administrative removal work before any application UI launch, across reboot/interruption, with correct W32Time restoration. Normal administrative installation authorization is still required.
5. Multi-user installation/removal has a clear machine-service owner and cannot leave invisible privileged components or remove another user's required engine unexpectedly.
6. State migration, publisher identity, rollback and format migration are qualified. MSI/MSIX coexistence cannot create two active clock controllers.

If required conditions remain unproven, the affected public-release claim stays open while independent preparation continues. Present any concrete direct-MSIX incompatibility to David under the existing decision process. MSI and other formats remain unselected; no automatic fallback, simultaneous deliverable or package split is introduced. Any later selected format must preserve the same complete-product boundary.

Package replacement/removal must not erase the only mandatory recovery journal
or executable recovery path before ownership-aware rate cleanup and W32Time
restoration are settled. An ordinary service stop is not an uninstall signal;
old-version cleanup cannot restore a competing controller during update. Repair,
Reset, last-user removal, delayed payload removal and interrupted migration need
separate observations under CHECK-5/12/13/15/23/27. Restoring an older package at
the download location does not roll back machines already updated to a higher version;
plan a higher-version corrective release without replenishing clock authority.
Optional `UpdateWhileInUse=defer` on supported Windows builds proves no recovery
transaction and must not indefinitely prevent security updates.

Apply [MSIX plan §7.6](plans/windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026)
to independent removal with recovery pending after service stop/death. Native
main-package retention plus an independent invoker is the owner-selected
feasibility target under [OD-05 §7.11](nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026),
with the exact production composition still unselected; retained content is not
supported activation, current authority or
completed restoration. Its feature floor does not lower the full hardening
profile's OS floor, and any surviving privileged state needs a qualified final
retirement. No copied helper or external installation owner is adopted.

Qualify package-aware installed-code trust under CHECK-16/18/23: the expected
package/publisher identity, approved release and actual loaded files must be
bound to helper authorization and the selected DLL-admission profile. Common
catalog trust is real evidence, but neither an unrelated Store-signed executable
nor an unqualified extracted PE is admitted by that fact alone. Under the
8 November owner amendment, every shipped PE also requires its own verified
embedded signature; section 19.7 covers all other supported shipped formats.
Use the [signing guidance](windows-time-signing-guide.md#61-store-msix-trust-and-publication-boundaries)
and existing wrong-clock/offline matrix for actual installed and recovery paths.

MSIX full trust is not AppContainer. Full-trust packaged desktop applications retain ordinary desktop permissions. AppContainer is a separate isolation choice requiring explicit capabilities and IPC/accessibility proof; the broker's time authority is not sandboxed merely by using an `.msix` extension. [S42]

An AppContainer UI/worker remains a separate experiment if it improves the measured threat boundary. It must not cause a second installer, broad all-AppContainers pipe access or a new user-visible setup chore. Do not conflate that experiment with packaging qualification.

A package identity with external location is a distinct conditional candidate:
if the MSI route is later selected, it can remain file/lifecycle owner for a named identity-dependent
feature. Identity alone supplies no sandbox or automatic integrity for external
files. Qualify trusted package signing, publisher continuity, per-user
registration, repair/update and complete removal before adoption; OpenPGP sidecars
do not satisfy that package-signature requirement. Local notifications alone do
not justify the branch. The [packaging research](plans/windows11-integration.md#9-conditional-mechanisms-worth-understanding)
changes no full-MSIX gate or one-product contract.

### 19.5 Free signing plan

**Selected route:** prepare one complete direct-distribution MSIX under OD-05 §7.9, with §19.8's adopted TUF-authenticated in-app update design. Signing provider, publisher trust, actual hosting and implementation qualification remain open; this section's retained free-signing research is not a provider selection. Continue source/package preparation. Before public installation claims, qualify package/publisher identity, approved release and installed content together, plus the required per-file signatures under section 19.7. Keep source/build, signed package and actually downloaded/installed identities distinct, with protected release authority and a reconciled SBOM. Store acceptance, certification and Store-delivered artifacts are no longer release gates. The [signing guide](windows-time-signing-guide.md) and [MSIX plan](plans/windows-msix-store.md) own the direct-route continuation.

Qualify the [signing guide's broken-clock lifecycle matrix](windows-time-signing-guide.md#51-wrong-clock-and-offline-activation-matrix)
for installed startup/helper activation, first installation, update/repair and
removal/restoration under CHECK-9/18/23. Name the actual verifier, execution owner,
allowed retrieval, time basis, finite native-work custody/deadline and supported
refusal/recovery route. TLS-only work limits do not cover UI/helper/package verification.
Timestamped Authenticode can survive signer-certificate expiry; this does not
settle the selected trust/revocation policy. `WTD_REVOKE_NONE` alone is not a
no-network guarantee. [S119]

The expected signer must identify the approved component and release. A valid
Foundation publisher display alone does not identify NevroTick; reject an
unrelated legitimately Foundation-signed artifact. The former OpenPGP profile
and its key-policy limitations remain historical in OD-05 §§7.2–7.3; its release
permission is superseded by §7.7, not an automatic fallback. [S119]

**SignPath Foundation** remains a plausible free OSS provider for required inner-file signatures on MSIX or a later selected MSI, not an entitlement or selected service. Its conditions include suitable open-source licensing, maintained/released/documented software and controlled signing roles/review. Confirm treatment of chrony-derived code and all bundled components before relying on it. The direct package/publisher identity and actual inner-signature preservation must be established separately; Foundation eligibility does not settle them. [S46]

**Historical unselected option:** Microsoft Store signs accepted MSIX packages, while MSI/EXE submissions require publisher signing. OD-05 §7.9 rejects that channel, so its free outer-package signature and certification are not a solution or prerequisite for NevroTick. Azure Artifact Signing and SignPath remain research candidates only; this amendment selects no signing provider or contractual terms. [S47]

**Current OD-05 policy:** Foundation publisher-display acceptance and David's human release authority remain. A later complete MSI still needs an explicit delivery decision and all signatures required by section 19.7. The earlier unsigned-MSI/OpenPGP exception is historical and superseded. Do not install development roots on ordinary users' machines, weaken OS protection or require manual detached-signature checks as the consumer trust path. OpenPGP, Sigstore and provenance attestations do not supply Windows Authenticode or SmartScreen reputation.

CHECK-18 records package/catalog and individual-signature evidence separately.
Preserve legitimate upstream signatures and all security/licence/lifecycle gates.
Signing-provider treatment of Chrony derivation, proprietary brand assets and the
first release remains unresolved; do not infer rejection or change the brand
licence. Missing signing capability required by the declared profile blocks its
release, not independent source/design work. OD-05 §7.8's interim self-signed
MSI profile remains conditional on a later MSI delivery decision; it is not
the selected direct-MSIX trust solution. If selected later, absence of a public
CA certificate alone does not block that named controlled profile. R-06 owns
its approved-key, public-trust and installed-code questions
under [signing guide §7.1](windows-time-signing-guide.md#71-interim-self-signed-msi-profile).

Sign and verify required inner artifacts before assembling and signing enclosing
containers; qualify actual packaging/signing processing and repeat delivered-artifact checks.
Use [signing guide §4.1](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory)
for scope, timestamp/identity policy, upstream signatures and exact-byte custody.
Separate signing approval from untrusted build/test jobs.

Direct MSIX delivery preserves the complete-package update lifecycle. [Section 19.8](#198-tuf-authenticated-direct-msix-updater) now selects TUF release authentication and a user-initiated download/verify/install transaction through one narrow privileged maintenance owner. Actual hosting, client/provider integration and the supported Windows invocation remain to qualify. No Store-managed update path or new resident privileged updater service is adopted. Preserve quiescence, state migration, higher-version correction and compromise recovery under sections 11 and 19.4.

The [release policy](release-policy.md) owns current support status, the proposed
first-stable maintenance commitment, release records, containment and publishing-
authority recovery. Its [qualification matrix](release-policy.md#9-qualification-matrix-and-remaining-decisions)
adds operational cases to existing CHECK owners. Documented procedures still
need their actual rehearsals and exact-candidate evidence before public release.
A package authorized by compromised sufficient release-signing authority can
replace the enforcement boundary. Section 19.8's TUF design separates delivery
compromise from release authorization on its own route; it is not implemented
evidence or a guarantee against sufficiently authorized malicious code or every
external installation path. Retain [THR-15](#thr-15--build-or-signing-pipeline-publishes-trusted-malware)
and OPEN-11's explicit risk/evidence decision; signer-category admission and a
release-status table do not supply that guarantee.

### 19.6 Authenticated artifact content and consumer trust

**Refinement, 8 November 2026:** this specializes sections 6.1 and 19.1 under
THR-15/20 and existing CHECK-18/23/26. A verifier result establishes only the
content and identity covered by its admitted signature mechanism. Keep that
result separate from approved project/release identity, complete final-file
custody, safe data admission and current authority for an effect.

Never use unauthenticated certificate padding, unvalidated signature attributes
or additional signature material as an authority for application commands,
download destinations, executable payloads or trusted release configuration.
This applies to producers and consumers, including metadata readers, helpers,
service activation and maintenance. Keep inspection inert; legitimate
certificate, chain and timestamp processing remains with the admitted verifier.
Do not implement a custom PE/signature parser for this control or reject every
additional signature/attribute merely because some such content can be
unauthenticated.

Every admitted package member or extracted component needs its expected
component/release identity and applicable content authentication, through the
qualified package/catalog mechanism or its other admitted profile. Preserve the
verified object's identity and protection through actual consumption/loading;
replacing it invalidates admission. A downloader's signature alone does not
authenticate its later download. The complete-package contract permits no hidden
or independently hot-replaced native code. Section 19.8 separately authorizes
acquisition of an approved complete signed MSIX; this content-trust refinement
itself creates no additional download or executable-loading channel.

Apply [signing guide section 5.2](windows-time-signing-guide.md#52-pe-certificate-padding-and-exact-final-bytes)
for complete-file SHA-256/length bound to protected approved records, stage
transitions, actual verifier policy and applicable embedded-padding controls.
Catalog/package evidence cannot qualify an embedded-padding check. Section 19.7
now requires an individual signature on every supported signable shipped file;
a catalog-only shipped PE no longer satisfies acceptance. Safe parsing and effect
authorization remain mandatory even for authenticated content.

W11-W10/S6.4 and the existing consumer/security owners retain the
[qualification assignment](../tasks/windows11-integration.md#pe-content-trust-refinement--8-november-2026).
CHECK-18 owns signature coverage/custody; CHECK-23/26 retain package/inventory
evidence, CHECK-25 applies to reached data consumers, and CHECK-27 applies to
reached native verification work. Documentation closes no implementation or
native gate and lifts no execution hold.

### 19.7 Signatures for the complete shipped inventory

**Owner amendment, 8 November 2026:** [OD-05 §7.7](nevrotick-owner-decisions.md#77-sign-every-supported-shipped-artifact--8-november-2026)
requires a signed installer/package and a verified individual signature for every
actually shipped file with supported format-appropriate signing, including
nonbinary files. The [signing guide §4.1](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory)
is the canonical format/inventory/receipt procedure; do not maintain competing
extension lists in skills or add a second release gate hierarchy.

Every shipped PE needs embedded Authenticode regardless of filename, nesting,
first-party/third-party ownership or package catalog coverage. Include installer
streams/custom actions and nonstandard extensions. Already admitted signable
script/data/container formats require their own supported signature; remaining
data stays authenticated by the complete signed package. Determine signability
from the real format and compatible admitted consumer, not key/provider
availability. This requirement creates no new script host, data envelope or
bespoke verifier. The complete-package updater is separately adopted in §19.8;
there is no independent per-file runtime download channel.

Preserve acceptable verified signatures of approved upstream components; do not
mass replace them or falsely attribute their authorship. Resolve unsigned inputs
through the provenance/licence/provider owner before shipment. Bind verification
to expected signer role/identity, component/version and approved release, with
explicit chain/timestamp/revocation outcomes and signature source. Neither any
generic valid signer nor a broad Store/Microsoft category supplies that authority.

Complete metadata/content first, sign and verify inner artifacts, assemble and
sign containers inside-out, then reconcile the actual delivered package and
individual signatures. Keep stage-specific full-file hashes/lengths and protected
approval through final use. Packaging/signing transformation must preserve the required
inner signatures or the release remains blocked pending resolution/owner choice;
it cannot be passed using catalog-only trust. Missing signing capability required
by the declared profile is likewise open work, not N/A. The unsigned-MSI/OpenPGP exception is
superseded; ordinary users do not supply manual detached verification.

**Later owner qualification, 8 November:** [OD-05 §7.8](nevrotick-owner-decisions.md#78-signpath-and-interim-self-signed-msi--8-november-2026)
permits interim self-signed MSI, including required owned payloads, if MSI
delivery is later selected. This preserves individual-signature coverage while
explicitly accepting absent public CA trust for that profile. Verify against the
independently approved key in the declared controlled verifier context; retain
clean-machine untrusted-chain results and actual policy/runtime outcomes
separately. A lab trust substitution is not public publisher qualification.
No blanket trust-error suppression, customer trust-store installation or weakened
helper/CIG/loader admission follows. Existing signed-helper assumptions must be
resolved for the profile before claiming compatibility; the selected direct MSIX
trust requirements are separate and remain unresolved. [Signing guide §7.1](windows-time-signing-guide.md#71-interim-self-signed-msi-profile)
owns the precise evidence and later public-signer transition.

Signature presence does not establish automatic checking on every launch/load
or safe behavior. Preserve PackageIntegrity, required process/loader controls,
protected code paths, helper/IPC authorization and section 19.6's content-trust
boundary. PE padding checks and full-byte custody remain necessary. Optional
enhanced provenance remains optional under OD-05 §7.5.

W11-W10/S6.4/P6 and CHECK-18/23/26 own coverage, actual delivered-signature preservation and
unsigned/tampered/wrong-signer/omitted-nested-file controls beside valid artifacts;
CHECK-25/27 apply only when existing consumers/native verification are reached.
This is documentary integration: no implemented signing pipeline, native result,
provider approval or direct-distribution qualification is asserted, and all execution holds remain.

---

### 19.8 TUF-authenticated direct-MSIX updater

**Adopted design, 25 November 2026:** [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
selects TUF authentication for a user-initiated update of the complete directly
distributed MSIX. It supersedes current “TUF/updater unadopted” routing and the
preceding proposal's separate Check → Download → Install interactions. The
[assessment §12](windows-time-update-assessment.md#12-adopted-direct-msix-updater--25-november-2026)
preserves historical research and the unresolved feasibility choices;
[W11-W10/W11-W05](../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
own implementation and qualification. This is an accepted contract, not an
implemented client, existing keys, deployed host, signed package or native pass.

#### 19.8.1 Scope and one update intent

The first scope is one stable channel and full complete-package downloads.
Reuse About and its existing tray entry in Simple and Power modes under the
[manual update journey](windows-time-features.md#manual-update-journey--25-november-2026):

1. **Check for updates** performs bounded metadata retrieval and verification
   without elevation or package-byte download. Offer an update only when its
   metadata, freshness basis and application policy establish an eligible target.
2. Ask **“Update now?”** for that target, showing its version/channel, relevant
   interruption/restart implications and other material terms. No or dismissal
   starts neither package transfer nor installation.
3. **Yes** creates one bounded update intent and automatically proceeds through
   download, complete verification and installation of that exact target. There
   is no separate Download action or second routine Install-now confirmation.
   Normal Windows UAC, credential and unavoidable OS prompts remain; denying
   them is not permission to bypass authorization or report success.

The intent binds product/package identity, channel, version, authorized release
sequence/security policy, exact final SHA-256 and byte length, current installed
identity, operation generation and the disclosed material terms. A changed
target, changed material terms or expired/stale intent requires renewed consent.
A metadata refresh may continue without another routine click only when the
same target remains eligible, intent remains current and the disclosed terms
remain unchanged. A UI Boolean, arbitrary command line or saved consent is not
privileged authority: qualify its operation-specific handoff, authenticated
actor, current policy and effect guard at the maintenance owner.

Cancellation before the protected effect revokes admission. Native work and
resources remain owned until actual completion; a cancelled waiter is not a
completed operation. After deployment begins, expose the actual bounded outcome
or reconciliation state rather than promising rollback/cancellation that the OS
cannot supply. Never silently reboot, substitute a newer target or resume a
stale intent after restart. Required recovery of an already-started transaction
is distinct from permission to initiate a new update.

Scheduled/background checking, unattended installation, delta/component updates
and rich update notifications are outside this first scope. UI-M0 stays
fixture-only; real worker/service/administrative-result integration requires
the existing D2 re-entry. Live network, hashing, certificate and deployment work
does not run in Slint callbacks or introduce Tokio into the UI. Use typed bounded
projections, observer/operation generations and current-target receiver guards.
Authenticated release notes are bounded literal text; code/catalog-owned consent
and action wording cannot come from remote notes. Freeze byte, Unicode,
rendering/speech and aggregate-work limits before implementation.

#### 19.8.2 Authority and separate durable state

Use an ordinary on-demand retrieval/preview worker and the existing narrow
privileged maintenance role. There is one privileged updater trust writer and
lifecycle admission owner; no permanent privileged updater service is added.
The clock broker accepts no updater HTTP, TUF, arbitrary URL/path, execution or
package-install command. Engine clock observations do not grant update authority.
Under §18.6.1 and [OD-05 §7.13](nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026),
qualify an on-demand Tokio runtime for each of these two roles. The actual
client/runtime/crypto graph must meet each role's dependency, licence and
resource gates.

| State | Writer and meaning |
| --- | --- |
| Per-user preview and download cache | Ordinary worker; disposable candidate metadata/bytes and UI status, never machine trust or installation authority |
| `UpdateTrustState` | Privileged maintenance owner; authenticated root and protocol-required retained metadata progress, with explicit schema, revisions, protected location and cross-process lock |
| Installed product identity | Maintenance owner after actual deployment/reconciliation establishes the installed package and component state; metadata discovery is not installed success |
| Security floor and recovery eligibility | Protected application-policy state with its own commit/recovery rules; neither a metadata version nor an installation acknowledgement alone advances it |
| Clock policy, floors, reservations and lifecycle journal | Existing clock/lifecycle owners; update, repair and recovery never refund consumed/uncertain correction authority or restore an obsolete ownership snapshot |

The ordinary worker may read an admitted protected-trust snapshot for preview;
its Check cannot advance machine-wide highest-observed metadata history. Each
privileged attempt independently loads current protected state and bounded raw
metadata, verifies TUF and product policy, and validates the final package.
Do not deserialize an ordinary worker's `VerifiedTarget`, cached digest or
success flag as authoritative. Missing metadata requires bounded refetch through
the ordinary owner or safe failure, not an arbitrary privileged downloader.

Bootstrap the root and expected application identity through the initial approved
installer. Retain authenticated progress in the protocol's required order even
when a later role, download or deployment fails. Sequential root rotation uses
the old and new root thresholds and the actual expiry/history-reset rules; no
remote root becomes trusted through a trusted-state constructor. Do not roll all
TUF state back with the MSIX transaction or replace it with an invented universal
never-reset counter. [The TUF workflow](https://theupdateframework.github.io/specification/latest/#detailed-client-workflow)
is the protocol authority; the application supplies durable storage and policy.

Bound and strictly validate stored records; qualify atomic replacement/journaling,
flush/order, cross-process ownership, interrupted publication and acknowledgement.
Previously established missing, corrupt, incompatible or unwritable trust blocks
update admission; it does not silently rebootstrap from the executable. Repair,
Reset and ordinary reinstall must preserve established trust and required clock
state. Full uninstall and later reenrollment need an explicit authorized
decommission/bootstrap policy before implementation. Ordinary ACLs cannot defeat
a malicious administrator or full disk/VM snapshot rollback; no hardware-backed
irreversibility is claimed.

Cryptographic validity precedes strict fallible application-domain admission.
Bind complete-MSIX format, product/package name/family/publisher, architecture,
OS/x86-64-v3 profile, channel, exact version, signed release sequence, security
epoch/minimum eligibility, schema compatibility, final SHA-256 and exact length.
Preserve raw TUF representation for the admitted signature verifier; do not
normalize it through a generic JSON map first. Authentic data remains potentially
malicious parser input and may still be ineligible under current policy.

#### 19.8.3 Trustworthy time and client admission

TUF freshness needs independently qualified updater time evidence. A compromised
Engine is within the threat model: its `trusted_time` flag, an unchecked interval,
the current wall clock, HTTP Date, a release date or NTS transport authentication
alone cannot authorize privileged freshness. The exact evidence producer,
bootstrap, source independence, uncertainty and continuity policy remain open.
If a qualified model supplies current UTC in `[L,U]`, conservative expiry
admission requires `E > U`; this is application interval reasoning, not a TUF
secure-time guarantee. A saved historical lower bound gives no present upper
bound after unknown offline time.

Use one owner-captured fixed start time for each TUF verification workflow, as
the specification requires. Separately bind a finite admission lease to evidence,
policy and operation generations and recheck it immediately before protected
effect. Suspend, invalidating evidence/generation change or excessive duration
requires a fresh verification workflow; stale consent also requires renewed
consent under §19.8.1. Do not replace the fixed-start protocol with ad hoc moving
wall-time checks. If freshness cannot be established, decline the update while
the installed client continues under its existing clock-safety rules. The update
host never supplies a privileged “set Windows time to unblock updates” command.

An updater-owned UTC interval does not cause Windows certificate/deployment APIs
to use that interval. Qualify actual Windows package/publisher, timestamp,
revocation, wrong-clock/offline and delegated-retrieval behavior independently
under [signing §5.1](windows-time-signing-guide.md#51-wrong-clock-and-offline-activation-matrix).
Recovery when the installed Engine cannot acquire acceptable time needs a
separately qualified authenticated maintenance/time route. It is not automatic
fallback after expiry, signature or policy rejection.

[OD-05 §7.12](nevrotick-owner-decisions.md#712-tough-verification-time-patch--29-november-2026)
selects a constrained Tough 0.24.0 source patch for this time interface; no Rust
TUF client is admitted to the product graph. The
[pinned patch bundle](../tools/tough-clock-patch/README.md) adds
`RepositoryLoader::verification_time(jiff::Timestamp)`, retained as one immutable
workflow point through target reads. Its explicit mode bypasses Tough's saved
system-time high water without clearing or replacing it; the default mode keeps
that clock path. Metadata expiry equality is corrected to strict `<` in both
modes. A fresh, independently qualified interval can narrow to `U₂ < U₁`, so
never persist `U` as a historical lower floor or require it to exceed a prior
workflow's upper bound. All existing evidence, lease and invalidation obligations
above remain with the caller.

The [assessment](windows-time-update-assessment.md#125-tough-source-patch--29-november-2026)
and bundle retain the isolated default-profile C288 regression and lint
evidence. Under [OD-05 §7.14](nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026),
the AWS-LC graph is held before linkage. Qualify the compatible client and
crypto graph, including metadata verification and streaming target integrity,
in each updater role. Persistence, the actual maintenance issuer and integrated
Windows behavior remain unqualified. Use maintained cryptographic libraries
and qualify the actual runtime per role. The earlier `rust-tuf` explicit-time
API correction remains research evidence.

#### 19.8.4 Final-byte custody, installation and surviving recovery

TUF target authorization and Windows package/publisher trust are independently
required. Sign supported inner files, then assemble/sign/timestamp the complete
MSIX, then compute its TUF target SHA-256 and exact length. Never authorize an
unsigned/pre-signing digest or bytes changed after approval. Expected package
and signer identity, chain/use, timestamp, revocation and publisher-transition
policy are separate from a display name or permanently pinned leaf thumbprint.
OpenPGP does not supply Windows MSIX trust and adds no detached-signature user step.

At privileged admission, copy the complete candidate into newly created objects
in an owned protected local stage. Validate ancestors, final object identity,
ACLs, reparse/alias/hardlink and open-handle substitution risks, then independently
verify the complete copied bytes, length, TUF target and Windows trust. Retain
custody through actual deployment completion/reconciliation. The selected Windows
API may reopen a URI/path rather than use the verifier's handle; native evidence
must establish continuity. Allow only the fixed local package and admitted
options, without remote/UNC/user-selected execution paths or arbitrary flags.
[Microsoft's AddPackageAsync contract](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager.addpackageasync)
illustrates current-user registration and URI input; it is not a selected
machine-provisioning mechanism or proof of product compatibility.

Before disturbing synchronization, establish trust/time/intent, disk space,
permissions, stage, compatible state and an eligible usable recovery path.
Persist required accepted metadata progress. Then enter the existing durable
maintenance generation, inhibit uncoordinated restarts, quiesce actual original
work and preserve charged uncertainty. Deploy the complete package; observe
installed identity, service configuration/rights, schema, effective protections
and one current controller. Bounded local health checks establish product
readiness; public time-source availability alone is not a binary-regression
oracle. Commit installation only after the actual result is reconciled. An OS
accepted request, progress event or lost acknowledgement is not success.

**Surviving recovery is a live-apply gate.** The helper is itself in the package
being replaced; the selected deployment may terminate old package processes.
An in-memory future, destructor, restart registration or healthy next-version
helper is not durable recovery ownership. Qualify supported invocation that
survives old-helper/UI termination, failed successor launch, no logged-in user,
interruption and reboot, retaining compatible trusted code, protected data and
current authority together. Existing [independent-removal work](plans/windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026)
remains open. No copied-out helper, scheduled task, off-package watchdog or new
resident privileged service is adopted as the solution. API documentation alone
does not establish the chosen invoker's lifecycle. [DeploymentOptions](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.deploymentoptions)
documents a force-shutdown option, not safe NevroTick recovery.

Prefer a higher-version forward corrective release. Lower-version emergency
recovery needs separately signed narrow authority and compatible-state policy;
no generic force-downgrade flag, trust-history rollback, security-floor reduction
or clock-budget refund follows. Define security-floor advancement separately
from metadata acceptance and installed success: prove an eligible recovery path
before a floor change can exclude the previous installation. A minimum-install
policy does not authorize a remote runtime kill switch. Once maintenance starts,
unknown outcome requires reconciliation before another attempt.

#### 19.8.5 Delivery, external authority and resource boundaries

TUF authenticates the in-app update route; DNSSEC, HTTPS, an allowed host,
GitHub's latest label and adjacent checksums do not authorize a release. The
delivery direction uses David's `david-osipov.vision` domain; the proposed
`updates.david-osipov.vision` endpoint, static `/metadata/` and `/targets/` layout,
Cloudflare R2 configuration and exact-byte GitHub immutable-release mirror remain
deployment choices to qualify, not configured infrastructure. DNSSEC is
owner-reported configuration, not an independent audit or release authority.
Bootstrap trust never comes from an unauthenticated fresh root
download. The client requires no host API secret, remote script or installation
identifier. [Signing §10](windows-time-signing-guide.md#10-updater-signing-and-key-operations)
and the release policy own role separation, renewal, recovery and final-byte
publication. Optional enhanced provenance remains optional under OD-05 §7.5.

Direct acquisition, the pre-V1 WinGet route, App Installer association if ever
admitted, enterprise management, repair and uninstall have distinct authority
and lifecycle paths. Declare one supported update owner per route and honor
admitted external-management policy. Installed WinGet or a guessed acquisition
origin alone does not mean “managed externally.” These routes are not an
automatic fallback after in-app TUF denial. Do not add a competing App Installer
auto-update association and then claim every installation is TUF-mediated.
Do not claim that every service-bearing MSIX universally lacks auto-update
support. Qualify the selected API/caller's rights, standard-user and alternate
administrator contexts, multi-user registration/provisioning and both target OS
families. A capability table is not evidence that every full-trust caller needs
`packageManagement`; apply [Microsoft's caller-specific capability rules](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations).

The network owner enforces actual proxy, DNS/address-family, metered/roaming and
enterprise policy, with no silent direct fallback. Bound wire/decoded bytes,
nesting/fields, roots/delegations/signatures, requests/redirects, retries,
concurrency, disk use and cumulative native/cryptographic work before expensive
processing. Restrict actual destinations and refetches; finite per-message size
does not bound aggregate work. Exact production limits remain to freeze and
qualify. Use existing bounded typed diagnostics and the shared installation
budget; no raw metadata/notes/headers/tokens/remote errors or arbitrary paths in
logs, no remote log upload and no log-derived UI authority. Diagnostic loss never
converts rejection into acceptance.

#### 19.8.6 Qualification and readiness

The existing W11 task carries one staged evidence chain. Source contracts and
GUI fixtures may proceed within their admitted scopes. The two investigations
below can proceed independently where existing holds permit, but **live apply
requires both**:

- **Trust/time/client/state:** qualified freshness authority, maintained client
  and exact crypto/runtime/licence graph, protected durable metadata progression,
  final target policy, publisher trust and key operations. Exercise future-clock
  poisoning/backward repair, long offline/root rollover, malformed/oversized and
  well-formed unauthorized input, multi-user races, interrupted persistence and
  accepted progress followed by failure beside healthy neighbors.
- **Windows deployment/recovery:** an admitted inert complete N → N+1 MSIX proves
  the selected supported invocation, same-byte consumption, standard/alternate
  administrator and multi-user/Server behavior, and recovery after helper/UI
  termination, failed successor, reboot, disk full, lost acknowledgement, queued
  SCM restart and incompatible state. Observers must not perform the recovery
  being claimed. Test-signing substitutions qualify only their recorded scope.

Join these at the independently qualified privileged effect boundary; only then
integrate real product apply, followed by exact final signed/distributed/native
release qualification and operational rehearsals. The feature plan's AC-23–26
bind the one-consent journey, independent admission, lifecycle outcomes and
truthful accessible status to these owners. Reuse THR-15/16/17/20/23/25/26
and CHECK-9/12/13/15/18/20/21/23/24/25/26/27 with existing owners. Reassess affected
ASVS client-HTTP, URL/redirect, crypto, storage and authorization clauses before
their implementation; no HTTP-server surface or conformity claim is inferred.
The 90% security-primitive executable-line and 95% per-critical-file mutation
gates apply when implemented. Current Core ordering, Windows/fuzz/storage holds,
UI-M0 deferrals, x86-64-v3 and pre-V1 WinGet remain. The narrow updater Tokio
qualification scope follows OD-05 §7.13 and §18.6.1.

## 20. Verification strategy and acceptance checks

### 20.1 Independent numerical truth

**Upstream origin is not an assurance of correctness or security.** NevroTick must not presume that chrony, any other upstream project, library or tool, copied/ported code, generated code or native dependency is free of bugs or vulnerabilities. Project maturity, upstream tests, signed artifacts, a clean advisory scan and agreement between implementations do not establish that guarantee. Every adopted component needs verification of the behavior and boundaries NevroTick relies on, using its actual revision, features, target and integration. Reuse upstream tests as additional evidence; derive independent expectations and adversarial cases rather than relying on those tests or the upstream implementation as the sole oracle.

Build a deterministic simulator that generates timestamps from a known true UTC trajectory, oscillator error, delay/asymmetry, loss and source faults. Production code must not compute its own expected results. Use independently authored packet/crypto vectors, analytic scenarios and model properties alongside differential comparison with pinned chrony behavior.

For example, with millisecond-relative readings `T1=0, T2=70, T3=80, T4=110`, the expected offset is +20 ms and round-trip network delay is 100 ms. This fixture comes from a known +20 ms server offset, 50 ms each-way network delay and 10 ms server processing. A separate asymmetric-delay case must demonstrate the resulting estimation bias rather than claiming authentication removes it.

Compare selected/supporting/rejected membership, reason codes, polling, uncertainty and full correction trajectories, not only the final offset. Floating-point results use predeclared tolerances and physical error envelopes; protocol encoding/crypto vectors use exact values. Include independent checks so the Rust port and chrony cannot validate the same copied bug merely by agreeing.

clknetsim is useful for reference trajectories, but its Linux syscall interception is not a Windows service harness. Pin its revision and prove that the Rust adapter's I/O/timer paths are actually intercepted, or use an explicit simulation interface and compare captured chrony trajectories. Real Windows tests remain mandatory. [S53]

Use the [upstream testing-tool reference](../.agents/skills/testing/references/chrony-upstream-tools.md)
for the pinned clknetsim/Chrony simulation cohort and chrony-fuzz testcase ideas.
Start with captured Chrony trajectories through the existing pure event seam;
qualify nonzero seeds, replay and per-event comparisons. clknetsim's simplified
kernel/CPU model supplies neither resource measurements nor native enforcement.

chrony-fuzz uses an AFL++/clknetsim patch-based harness. Some patches deliberately
simplify origin/authentication/UID checks and bypass SIV/TLS; its accepted outputs
are not security or protocol-semantic truth. Pin its complete source/patch/tool
tuple, review seed rights/framing and qualify forwarding/reset before adapting
cases to existing Rust targets. Keep independent numerical and real-provider
crypto expectations, the admitted libFuzzer lanes and existing CHECK scopes.
Neither project is installed or executed by this research amendment. [S121]

#### 20.1.1 Mandatory mathematical proofs — 5 November 2026

**Current policy, 6 November 2026:** [OD-10 §14.1](nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers formal proof work until after the first released software version (V1).
The proof-first instructions and receipts below are historical; missing proofs
are no V1 prerequisite, acceptance blocker or release gate. Do not execute formal
compiler/solver/proof jobs, extend verifiers or repair pending proof metadata
consumers before V1. Preserve exact historical proof scope and track remaining
obligations in the existing tasks for post-V1 bounded resumption. Continue the
ordinary product plan. Runtime/garde/private invariants, checked arithmetic,
independent behavioral/property/boundary tests, security, 90% coverage/95% mutation
within their required scopes, native/package/release gates and all existing
Windows/fuzz/storage/UI holds remain unchanged.

**Historical policy and receipts before the amendment:**

[OD-10](nevrotick-owner-decisions.md#14-od-10--mandatory-mathematical-proofs)
requires machine-checked proofs for NevroTick's mathematical algorithms. This supersedes earlier optional-proof
wording. Each existing and future product numerical algorithm needs an
independently specified contract and completed proof covering its full admitted
input domain, required successful results, error classification, invariant
preservation, machine ranges and rounding/error semantics, and promised
termination/work bounds. A proof over mathematical reals alone does not establish
binary floating-point behavior. Preserve exact units and distinguish helper raw
ranges from caller-reachable ranges.

Keep the proof-obligation inventory in each algorithm's existing task, with its
source owner and applicable CHECK IDs. CHECK-7/8 own the numerical/selection
properties, CHECK-25 owns checked representation/construction and transformation
properties, and CHECK-10 retains correction-accounting properties where relevant.
Do not claim the dependent mathematical acceptance or phase complete with an
unproved required obligation. Historical fixture checkpoints keep their original
scope; the stronger requirement is outstanding for their unproved mathematics.

Qualify nonempty actual-source proofs with independent specification review,
reachable healthy/error witnesses, meaningful compiled defect controls and
restored healthy results. Retain source/configuration/dependency and
verifier/compiler/solver identities, assumptions, trusted components, complete
outcomes and source correspondence. Explicitly account for unproved constructors,
callees and callers. Subset bounds, unsupported operations, timeouts or a proof of
a separate model leave the omitted implementation obligations open. Reuse proof
evidence only while all relevant inputs remain unchanged.

Tool choice remains conditional on capability and admission; no particular new
verifier or installation is selected by this instruction. The existing
[rounding/era handoff](../tasks/s1.1-time-domain.md#mandatory-proof-continuation-and-remote-integration--5-november-2026)
is the first bounded continuation. It does not qualify other domain arithmetic,
leap interpretation, exchange mathematics or Core regression/selection/correction.
The [hardening workflow](windows-time-development-hardening.md#961-mandatory-product-mathematical-proof-gate--5-november-2026)
owns proof execution discipline. Runtime validation, tests, fuzzing,
coverage/mutation, native Windows and package qualification remain required.
OD-05 §7.5's enhanced release-build provenance remains separately optional.

**Conditional tool evaluation, 5 November 2026:** the
[existing Core task](../tasks/s1.3-source-selection-readiness.md#verus-addition-pilot--5-november-2026)
owns the justified bounded Verus comparison after Kani's recorded addition timeout
and David's instruction to use Verus if better. The three-command readiness attempt
is now terminal with candidate **DEFER**: required `u64::checked_shl` was rejected
during VIR translation, before SMT execution; no product-proof command ran.
Mandatory addition remains open. The independent Kani
[`ScaledValue::split` checkpoint](../tasks/s1.3-source-selection-readiness.md#split-terminal-qualification--5-november-2026)
qualified that full-raw-domain leaf. The
[6 November representation checkpoint](../tasks/s1.3-source-selection-readiness.md#representation-terminal-qualification--6-november-2026)
also qualified full raw-bit `from_bits` admission/exact Q33 decomposition and
raw-payload `signed_whole` magnitude/sign/fraction independence, including each
leaf's three semantic defects and restored healthy proof. Addition,
`EndpointParts::new`, full enclosure, joint Garde admission/callers and Core/P1
remain open. Reconsider this Verus route only after official
support for the unchanged API and a newly reviewed finite checkpoint. Actual-source
equivalence, full-domain success/error properties, verified callees, compiled
semantic controls and restored health remain required. Completed Kani proofs keep
their scopes; held extensions and execution holds remain held. Broader Verus
adoption/CI remains deferred; documentation or an admitted tool closes no product
proof or phase gate.

The [6 November addition contract-mode assessment](../tasks/s1.3-source-selection-readiness.md#addition-contract-mode-terminal-assessment--6-november-2026)
is also terminal **DEFER**. Its first primitive mechanism command reached CBMC,
which aborted with status 134 on an internal closure type inconsistency and
exported empty checks. No product-proof command or callee certificate followed;
the checkpoint stopped without retries, tool patches or adoption. Existing
ordinary Kani proofs remain reusable within their unchanged scopes, and all
unproved mathematical obligations remain open.

The [ordinary partition assessment](../tasks/s1.3-source-selection-readiness.md#ordinary-addition-partition-terminal-assessment--6-november-2026)
is terminal **DEFER**. The union and cases 0–2 completed 631 checks: 575 `Success`,
22 satisfied covers and 34 accounted unreachable checks. Case 3 timed out at
60,018 ms with empty checks; later leaves, fault controls and restorations did not
run. These four completed commands retain their individual scopes.

The [full-addition compute-budget assessment](../tasks/s1.3-source-selection-readiness.md#full-addition-compute-budget-terminal-assessment--6-november-2026)
is terminal **DEFER**: its first healthy command timed out at 300,011 ms with zero
checks; negative controls and restoration did not run. All 37 source inputs, the
60-entry snapshot and tool/solver identities remained intact. The larger budget
leaves addition unproved; valid ordinary proofs retain their scopes and all holds
remain. This card is closed, with no automatic new profile, retry or SDK patch.

The [manual composition assessment](../tasks/s1.3-source-selection-readiness.md#manual-composition-terminal-assessment--6-november-2026)
is terminal **DEFER / incomplete**. Thirteen commands supplied scoped actual-callee
Post/actual-return seed proofs and controls; addition command 14 timed out at
60,016 ms with zero checks and commands 15–18 did not run. An audit's unsuppressed
Python imports also added four `.pyc` files to the frozen source island. All 45
bound sources, addition inputs and earlier certificate receipts remained unchanged;
the surviving evidence has only its earlier lemma scopes. The pure-composition
rule and compiler name resolution remain explicit trusted boundaries. The closed
card permits no addition adoption, certificate import or retry. Its incident
remains preserved alongside the subsequent isolated query-split checkpoint.

The [query-split terminal assessment](../tasks/s1.3-source-selection-readiness.md#fraction-query-split-terminal-assessment--6-november-2026)
is also **DEFER / incomplete**. Its fresh 13-command prefix establishes only the
scoped actual-callee Post/seed premises and controls. Universal command 14 timed
out at 60,018 ms with zero checks; commands 15–20, including both direct-witness
and restored lanes, did not run. All 49 sources, 14 input/permission bookends,
three certificate seals and tool identity passed final custody checks. Query
reduction statistics establish no completed universal property. Addition and
Core/P1 remain open. The subsequent
[pure-bridge card](../tasks/s1.3-source-selection-readiness.md#fraction-verus-bridge-terminal-assessment--6-november-2026)
closed DEFER after its first healthy command: seven private-`open` annotation
errors stopped VIR before SMT; no Z3 or qualified proof. An exact seven-modifier
source-only correction preserves every body and private type, with fourteen
source checks passing. The subsequent
[private-spec v2 card](../tasks/s1.3-source-selection-readiness.md#private-spec-verus-bridge-v2-terminal-assessment--6-november-2026)
reached Z3 without VIR errors, then closed DEFER with five failed equalities.
Constructor Post's success is conditional on failed helpers; three Clone bodies
also succeeded. No job qualified, and semantic controls/restoration did not run.
The complete six-equality bridge remains incomplete. The later
[bit-length dependency campaign](../tasks/s1.3-source-selection-readiness.md#bit-length-dependency-terminal-assessment--6-november-2026)
completed five jobs: full-raw lemma/two predicate equalities, three intended
contract defects and byte-identical restored health. All62 focused Python checks
pass;22 source files, exact executable erasure and final source/input/receipt/tool
bookends are bound. Reuse this unchanged scoped evidence for remaining
arithmetic/representation work; it supplies no complete bridge, native Ordering
correspondence/import, actual addition or Core/P1 pass.
The subsequent [constructor-Post campaign](../tasks/s1.3-source-selection-readiness.md#constructor-post-terminal-assessment--6-november-2026)
completed five jobs: full-raw Post/lemma/helpers, three isolated Post defects and
restored health, with93 focused Python checks and24 bound source files. Old
generated Rust/proofs remain preserved; the new unit re-verifies dependencies.
This is the third predicate equality, with every typed raw Result admitted.
It does not itself prove the constructor execution or caller integration.
The later [complement v2 qualification](../tasks/s1.3-source-selection-readiness.md#complement-v2-terminal-qualification--6-november-2026)
passed seven jobs: four full-raw predicate equalities/three arithmetic lemmas,
five isolated contract failures and restored health. Its30 source files and11
executed-Python records bind the exact candidate;143 selected checks pass.
The subsequent [rational-order qualification](../tasks/s1.3-source-selection-readiness.md#rational-order-terminal-qualification--6-november-2026)
passed nineteen jobs: five full-raw predicate equalities/seven total lemmas,
seventeen intended defects and restored health. All161 selected checks pass;
33 sources/11 executed-Python records and final guards bind that candidate.
Source inspection confirms missing pinned checked-shift support; native Ordering
equality/comparison Post, caller import and full bridge/addition/Core/P1 remain
open. Independent [RequestTiming qualification](../tasks/s1.1-exchange-association.md#request-timing-terminal-qualification--6-november-2026)
passed five full raw-pair/three-defect/restored ordinary Kani jobs,158 Python
checks and34-input/nine-executed-Python guards. This is constructor/getter
arithmetic only. Subsequent [actual append_depth qualification](../tasks/s1.3-source-selection-readiness.md#selection-append-depth-terminal-qualification--6-november-2026)
passed six full raw-state/four-defect/restored jobs,671 checks and208 Python
checks, with34 bound inputs/nine executed-Python records. Its exact state/frame
theorem preserves separate initialized-prefix/depth/topology/whole-selection
obligations. Subsequent [actual lifecycle ordinal qualification](../tasks/s1.3-source-selection-readiness.md#lifecycle-ordinal-terminal-qualification--6-november-2026)
passed five full raw-u64/three-defect/restored jobs,263 checks and248 Python
checks;38 inputs/nine executed-Python records and complete23-enum closure bind
the actual successor/exhaustion theorem. Subsequent [actual source-counter
qualification](../tasks/s1.3-source-selection-readiness.md#lifecycle-source-counter-terminal-qualification--6-november-2026)
passed five full raw2^80/three-defect/restored jobs,145 properties and291 Python
checks;32 inputs/nine executed-Python records bind the real constants/predicate/
From/min. The later [constructor source checkpoint](../tasks/s1.3-source-selection-readiness.md#source-state-constructor-source-checkpoint--6-november-2026)
prepares actual mandatory Garde/callback/constructor source and six Cargo cases,
authenticates14 selected vendor packages, and passes51 source checks plus independent
review. It runs no compiler/proof; source-specific admission/target/allocator/drop/
unwinding and full constructor theorem remain unqualified. Known model/private-
patch holds remain; source correctness does not confer execution readiness.
Transactional lifecycle/currentness/commit/reset and global uniqueness remain
separate obligations.
The existing no-cheating gate
still rejects `external_body`; no weaker profile, SDK patch or adoption follows.
The old kit, ordinary defaults and all execution holds remain unchanged.

### 20.2 Acceptance catalog

For restricted UI-M0, use [M0-01–M0-08 in section 16.5](#165-restricted-first-ui-milestone-ui-m0). They do not discharge the full product CHECK catalog, P0 toolkit qualification or the deferred D1–D3 groups.

Every check below is **planned / not executed**. Owners are future engineering roles, not a claim that staffing is assigned. A check spanning several phases is qualified incrementally: a P0 experiment supplies only its named subset of evidence, not an overall release pass. In particular, S0.6 may test CHECK-23 lifecycle/authority with isolated test signing; production publisher trust is established in P6/CHECK-18.

| ID | Scenario and independent expected result | Protected effect / valid control | Stage and owner |
| --- | --- | --- | --- |
| CHECK-1 | Start both services under final accounts; inspect tokens and attempt clock calls | Engine/UI fail; broker succeeds within policy; no broker token/memory injection access | P0, platform/security |
| CHECK-2 | Real IPC with standard user, filtered/elevated admin, delegated role, revoked grant, old token/session, remote client and fake server; section 5.4 native identity/instance cases | Correct operations succeed; wrong identity/role/endpoint and revoked application grant cannot gain effects; OS-token revocation limits remain explicit | P0/P3, platform/security |
| CHECK-3 | Oversized/malformed/duplicate/stale/version-skew requests, partial-frame cancellation, slow readers/senders, refresh storms and repeated within-ceiling correction requests | No unauthorized effect; cumulative broker budget cannot be reset by caller/reconnect/sign change; bounded resources and valid current request still succeeds | P3/P4, IPC/security |
| CHECK-4 | Review every ASVS row against actual surfaces and evidence | No omitted IDs, unsupported N/A or native analogue described as literal conformity | P0/P7, independent reviewer |
| CHECK-5 | W32Time active/disabled/managed-policy states; detected competing controller | One cooperating owner; correct prior state restored; no fight with GPO | P0/P4/P6, installer/platform |
| CHECK-6 | Raw NTP/NTS vectors, replay, malformed extensions, wrong UID/key/origin, KoD/NAK handling and storms; RFC 8915 alignment checklist | Invalid packet has no time/cookie effect; valid neighboring packet accepted exactly once; admitted KoD changes only permitted control state, never supplies a time sample | P1/P2, protocol |
| CHECK-7 | Symmetric/asymmetric delay, variable drift, one/two falsetickers, 2-source disagreement; §10.5 calendar/LI/segment cases | Expected selection/principal/supporters and no-majority behavior; healthy all-LI=0 admission, no crossed-event fit or LI-created leap; no fastest-peer shortcut | P1, numerical core |
| CHECK-8 | Identity/operator/endpoint duplication, source loss and configured quorum changes; §7.2.2 profile cases | One group cannot obtain duplicate votes or contributor influence; saved `q` survives loss/rejection, `W >= 2`, `q <= W` and pre-disagreement majority hold at consumption | P1/P2, core/security |
| CHECK-9 | Clock years wrong, eligible cached/strict NTS priority, qualified Roughtime coarse recovery with NTS success/failure, expired/future certificates, 1/2 helpers and expired-compromised-key attack | Complete Roughtime enclosure independently justifies the first broker effect; ordinary strict NTS refines only on current evidence. Failure retains approximate time with aged uncertainty/precision pending, no rollback/repeated step. No plain-clock actuation or trust bypass; optional interval-wide proof is separately scoped | P2/P4/P7, protocol/security and clock backend |
| CHECK-10 | Actual Windows rate/step sign, units, quantization, cancellation, acknowledgement loss and cumulative correction accounting; native handled/missing/unexpected leap cases | Actual integrated effects consume policy budgets; no double step or synthetic leap correction, arithmetic overflow or stale correction; independently known safe residual correction succeeds | P0/P4, clock backend |
| CHECK-11 | S3/S4/Modern Standby, manual step, VM restore, network/VPN switch; leap guard and mapping/presentation changes | Generations invalidate old/crossing work; no integration of sleep as delivered active slew; fresh post-guard recovery succeeds even with all LI=0 | P4, platform |
| CHECK-12 | Kill engine/broker during transient slew; crash loops, boot before login, UI exit and a successor setting a rate during outage | Owned recovery cleans up within measured bounds; successor/ambiguous state and observe-only restart emit no fresh reset; step budget survives SCM restart | P4, platform/security |
| CHECK-13 | Fault injection at each single-product install/update/repair/uninstall stage, including disabled rollback, hostile repair inputs, old-generation cleanup and reboot | Correct owner/restoration; no successor reset or privileged path oracle; no conflicting generations; legitimate maintenance completes | P0/P4/P6, installer/security |
| CHECK-14 | Source outage, stale evidence, disagreement and malformed snapshot; leap coverage/conflict/guard/native-knowledge qualifiers | UI/CLI show correct trust/freshness/uncertainty; unknown future coverage may accompany legitimate Tracking; no fabricated exact event-time or synchronized status | P3/P5, core/UI |
| CHECK-15 | Corrupt/old/incompatible state, reparse/hardlink/path swap, disk-full and interrupted replacement | Protected files cannot redirect privileged writes; invalid critical policy does not become permissive | P3/P4, platform/security |
| CHECK-16 | Inspect build/PE/runtime evidence against section 15.4's role manifest; test activation/startup failure, actual SCM child-policy enforcement, DLL canaries, import/load paths and valid dependencies | Required protection enforced before normal protected work; valid workflows and applicable UI accessibility remain functional; failure preserves ownership-aware recovery | P0/P6/P7, security/build |
| CHECK-17 | Secret-bearing paths/exports; required-event filtering; diagnostic-session expiry; sink failure/flooding | Allowlisted useful output at every enabled level; authorized finite collection; non-suppressible required routing; bounded aggregate storage/loss and safe cleanup. See section 12.3 and hardening section 9.8 | P2/P3/P5, security |
| CHECK-18 | Verify the signed package and complete per-file signature inventory under section 19.7/signing guide §4.1, expected identities, build/signed/delivered lineage and inner-signature preservation; challenge missing/removed/wrong-signer signatures and omitted nested content. Apply section 19.6/guide §5.2 for padding/custody and guide §7.1 only if the distinct interim self-signed MSI delivery profile is later selected; qualify actual installed-code/helper trust and policy behavior | Invalid signatures/key identities are rejected; supported valid behavior succeeds without customer trust-store changes or disabled protections. Interim self-signed MSI records controlled approved-key verification and clean-machine public-trust failure separately, never as publicly trusted `Valid`. Package/catalog trust cannot replace required individual signatures or supply missing component/effect authority | P6/P7, release |
| CHECK-19 | CI valid/invalid lint/SAST/source-origin controls, test-discovery and exit propagation | Relevant bad input fails actual gate; valid code passes; no zero-test success | P1/P7, tooling |
| CHECK-20 | Complete dependency/feature/license/source and build-provenance inventory | Compatible selected grants, pinned origins, no hidden native/build dependencies or signing exposure | P0/P1/P7, release/license |
| CHECK-21 | One-hour baseline and 72-hour reconnect/fault soak on named hardware | CPU/memory/wakeups/size/handles meet declared budgets; no teardown-masked leaks | P4/P5/P7, performance |
| CHECK-22 | Actual UIA, Narrator, keyboard, contrast, scaling, localized long text and tray actions | Every critical action usable; clear trust/error semantics; no focus theft or status spam | P0/P5/P7, accessibility |
| CHECK-23 | One complete MSIX under its declared profile on a clean machine: install, unelevated launch, update, repair/Reset, downgrade rejection, removal before UI launch and with other-user sessions, last-user and interrupted transitions | One product entry/version/lifecycle; all required components installed/removed coherently; no separate engine prerequisite; recovery completes before its last mechanism is removed; honest reboot/restoration outcome. Laboratory mechanics and actual directly distributed evidence remain distinct | P0/P6, packaging |
| CHECK-24 | Independent exact-candidate review of checks, risks, gaps and artifact identity | No planning evidence promoted to runtime pass; unresolved release blockers remain explicit | Each phase/P7, independent reviewer |
| CHECK-25 | Actual strict decoder, mandatory garde-backed construction and function/module invariant preservation: nested object/array shape, unknown/duplicate/escaped keys, null/missing/defaults, trailing data, exact integer neighbors, transformed-output/finite arithmetic, collection/depth/error bounds and construction/mutation bypass attempts | Invalid input produces no protected effect or secret-bearing output; valid neighbors and exact integer round trips succeed; valid-shaped unauthorized/stale requests still fail current guards | P1/P3/P4, domain/IPC/security; real Windows effects remain CHECK-2/3/10 |
| CHECK-26 | Exact dependency/native/build/proc-macro graph, package parity/checksums, selected licenses, feature closure, advisory remediation, generated-code provenance and final binary inventory | Deliberately incompatible/unexpected/outdated/feature-expanded fixtures fail the actual release gate; the approved graph succeeds. No crypto license assumption or native component omission; embedded metadata, SBOM and shipped artifacts reconcile | P0/P1/P2/P6/P7, dependency/license/release; graph remains unbuilt in this plan |
| CHECK-27 | Real service-wrapper/native adapter lifetimes, failed startup/status, late controls, correct destructors, stuck DNS/certificate work, cancellation, generation changes and stop/restart | Callback and resource ownership remain valid; permits stay with actual jobs, queue/byte/thread limits hold, stale results have no effect, required retrieval policy holds, bounded diagnosed shutdown/recovery works and a valid neighboring request succeeds | P0/P2/P3/P4, platform/engine/security; combine with CHECK-1/2/8/9/11/12/15/17/21 |

#### 20.2.1 Contract-review acceptance refinements

Apply these scenarios alongside the catalog; they refine existing IDs and do not
record execution. [Hardening §9.10](windows-time-development-hardening.md#910-contract-review-qualification-matrix)
owns the corresponding evidence instructions.

| Checks | Added discriminating case and required result |
| --- | --- |
| CHECK-1/15 | A second LocalService service attempts owner-mediated `WRITE_DAC` and data/process access after runtime creation and atomic replacement. Actual owner/effective rights enforce isolation; the intended service still works. |
| CHECK-10/12/15 | Fail around reservation write/flush, effect, outcome write/flush and acknowledgement. Duplicates/unknown results cannot repeat a step or replenish authority; durable current-owner recovery permits a healthy subsequent operation. |
| CHECK-10/11/12 | Inspect adjustment mode and numeric value, then trajectory, across cancellation, holdover, expiry and handover. Retaining ownership does not silently release Windows control. |
| CHECK-8/9/15 | Exercise the selected 48-hour original lifetime, 23–24-hour full-renewal schedule, 60-second trust grant measured from assessment start, and 30-second bounded/coalesced reassessment. Keep protected UDP arriving beside failed replacement; verify pause and fresh-assessment restoration without deadline extension, retirement on hard expiry/compromise/lifecycle discontinuity, stale-job refusal and currentness at actual send/commit/later consumers. Preserve observation timestamps/history under existing policy; pair each refusal with permitted genuine traffic. Cookies/tickets do not launder original age. |
| CHECK-9/15 | Persist an intact future floor derived from bad accepted evidence; correct sources return. The qualified narrow supersession preserves history, budgets and ownership; unauthorized reset fails. |
| CHECK-7/8/14 | Default `q=3`: four working/three agreeing and three working/three agreeing can pass counts (including two missing from a five-group roster); two agreeing among three refuse. `W < 2` refuses even with `q=1`. Custom values, equality-positive and excess-refusal, stale Apply/use-time evidence, aliases, 2–2 disagreement and old predictors follow §7.2.2 without changing saved `q` or shrinking the evaluation's denominator. |
| CHECK-11/12 | Cold boot, restart, Fast Startup, hibernation, sleep and VM restore follow the qualified epoch policy without implicit allowance resets. |
| CHECK-13/23 | Queued delayed SCM recovery fires during update/repair/rollback/removal and interrupted re-enable. Maintenance inhibition prevents protected work; authorized recovery restores only owned configuration. |
| CHECK-19/25 | A mixed file has killed safe-function mutants but no generated mutants for a critical unsafe/generated path. Reporting preserves the missing behavior and its alternative evidence; a passing percentage alone cannot qualify it. |
| CHECK-9/18/23 | Wrong-clock/offline startup/helper/install/repair/removal reaches the declared verifier/retrieval/deadline/refusal/recovery behavior. Reject unrelated Store-signed packages and unauthorized copied-out/old-release artifacts; supported intended candidates succeed. Required per-file signatures and package trust keep their own expected issuer/identity and timestamp/revocation results on either delivery route. |

**Compound emergency recovery — 2 December 2026:** the owner-approved
[ER-C01–05 cases](../tasks/server-catalogue-and-statistics.md#compound-emergency-and-recovery-cases--2-december-2026)
compose these existing obligations: active slew plus mandatory I/O failure and
broker recovery; bad RTC/cold caches with delayed network return; checkpointed
cookie use across repeated restart; Q saturation with interrupted local telemetry;
and W32Time handover recovery without interactive login. Existing owners retain
current-authority cleanup, charged unknown outcomes, useful recovery controls
and honest unavailable/authorized-remedy states. Handled Q failure and native
process-fatal recovery remain distinct. Source/process-interruption evidence
does not establish native power-loss behavior. These are planned acceptance
refinements within the existing campaign, not executed results or a new phase.

Apply the [release-operations matrix](release-policy.md#9-qualification-matrix-and-remaining-decisions)
to the same existing CHECK families: support transitions, download/rollout containment and
corrective delivery, bad-version state, publication-authority recovery and
incident closure need distinct evidence and successful neighboring controls.
Written procedures, tabletop reasoning and source review are preparation;
they do not execute account, Store, native or installed-device recovery cases.

### 20.3 Test layers and execution safety

UI-M0 uses section 16.5's bounded editor/native-window evidence and applicable Rust/FFI/dependency checks. D1–D3 and broad production stress/soak/coverage/mutation campaigns are not prerequisites for this fixture-only slice. The following product verification requirements retain their applicability to later integration and release; they are not completed by a prototype result.

Unit/property/model tests cover the pure core, bounded parsers and transitions. Fuzz raw UDP, NTS-KE, IPC/configuration/persistence boundaries with allocation/time limits. Use Miri and sanitizers where the selected targets support them; record unsupported target coverage rather than inventing it. Differential tests cover chrony behavior, and Windows integration covers actual SCM, privileges, IPC, clock operations and power transitions.

Changes to unsafe Windows adapters, native buffers/callbacks or handle lifetimes require scoped native memory evidence using the adopted Application Verifier/full-PageHeap/CDB workflow in [development hardening section 9.5](windows-time-development-hardening.md#95-fuzzing-and-native-memory-diagnostics). Changes to retained state, task/queue ownership or cleanup require separate bounded lifecycle measurements before teardown; instrumented fault detection does not replace resource-budget or soak evidence. Trace acquisition/transfer/release and actual native-job completion through cancellation and failure. Record unsupported paths and missing required execution explicitly. The tools supplement CHECK-21/27 and the affected native checks without changing their acceptance criteria or UI-M0's deferrals.

Include adopted upstream code in the requirement-to-test inventory, with no exemption based on its origin. Select unit, integration, boundary, property/model, differential, fuzz/adversarial, concurrency, fault/recovery and load/stress/soak tests for its risks and integration; use the matrix in [the development-hardening guide, section 9.7](windows-time-development-hardening.md#97-verification-of-upstream-code-and-stress-testing). Test sustained and burst workloads, controlled overload, combined source/network faults and repeated lifecycle transitions. Observe correctness, forbidden effects, bounded CPU/memory/handles/queues/logging, responsiveness and recovery before teardown. CHECK-21 retains its one-hour baseline and 72-hour reconnect/fault soak; a short fuzz smoke or crash-free run cannot replace those measurements. Select methods by the component's failure modes rather than requiring every technique for every file, and record missing evidence explicitly.

Clock-changing tests run only in disposable VMs or dedicated machines with recorded host-time integration, snapshots/recovery access and controlled local time sources. They must not run on an ordinary shared developer workstation or public production servers. The harness restores state and checks cleanup before teardown can hide leaked handles or active adjustments.

The [tooling record](../TOOLING.md) identifies adopted bootstrap commands and tool controls. Product commands include `cargo fmt --check`, locked Clippy/test/doc invocations, the selected feature-matrix runner, fuzz targets, mutation/coverage tools and Windows package tests, applied only to an actual admitted workspace and selected target/features. P1 connects and validates application entry points, discovers nonzero relevant cases and proves failure propagation; existing bootstrap checks do not complete those application gates.

A release report identifies source commit, lockfile, toolchain/SDK, configuration, features, hardware/OS, unsigned/signed artifact hashes, exact commands, first failures, retries/skips, substitutions and remaining risks. Aggregate pass counts alone are insufficient. Native UI/OS claims require native evidence, not only mocks or a cross-compile.

### 20.4 CHECK-25 fixture and evidence plan

The validation suite exercises public production decoding/construction entry points with the actual pinned dependencies and features. Build it incrementally with the relevant P1/P3 implementation; this document has not executed those tests.

| Family | Negative case and independent positive control |
| --- | --- |
| Representation | Duplicate recognized/discriminator/optional keys, escaped-equivalent keys, unknown nested fields, positional arrays in place of records, invalid UTF-8, truncation and trailing second document all fail. The exact supported object shape and permitted final whitespace succeed |
| Presence and version | Missing/null/invalid security fields, unsupported versions and unrecognized command variants fail. A documented optional display field may be absent; an explicit supported migration and ordinary valid policy replacement succeed |
| Numeric truth | Primitive decoding preserves 2^53−1, 2^53 and 2^53+1 distinctly, plus i64/u64 endpoints where applicable; neighboring overflow, strings, exponent/fraction and `-0` spellings fail the integer contract. Domain tests independently reject values outside the narrower clock policy, even if primitive parsing succeeded |
| Construction integrity | External consumer compile-fail/public-API fixtures demonstrate private field/constructor restrictions with a passing supported-use control. Runtime tests cover the mandatory garde call and every admitted Deserialize/TryFrom/migration/builder/mutation path. NaN/infinity from computation or FFI fail finite constructors; independently chosen finite neighbors succeed |
| Function/module postconditions | Review each changed signature and caller against its pre/postconditions, ownership, failure/effect and state contract. Transformations reject overflow, wrong units and invalid combinations before publication; unchanged valid typed values preserve their invariant. A faulted transform or omitted construction check must be detected by an independent test or a qualified bounded proof |
| Declared garde rules | An unannotated field fails derivation; `allow_unvalidated` is prohibited and every justified `skip` names an independently reviewed enforcement owner. Test custom and cross-field rules through the real constructor, including rejected input and accepted neighbors; do not count macro compilation as runtime validation |
| Resource behavior | Oversized headers/files, growth during reads, escaped strings, long numeric tokens, excessive collections/nesting and invalid-request storms remain within the declared byte/work/error budgets. Valid maximum-size cases still work; fuzzing is supplemented with measured peak allocation and bounded-work analysis |
| Protected effect | Feed malformed and valid-shaped unauthorized/stale/replayed/overbudget requests directly to real handlers, bypassing UI. Assert no clock, policy, secret, network or installer effect as applicable; an authorized current neighboring request has the expected acknowledged effect. Mocks qualify only pure admission, not Windows enforcement |
| Errors and recovery | Rejected secret-bearing input and hostile field names produce bounded allowlisted diagnostics without values/keys/cookies; logs cannot be flooded beyond limits. Proven precommit policy rejection retains the prior revision; committed/indeterminate outcomes follow §12.2 reconciliation. Invalid mandatory journal blocks writes; optional invalid drift state follows explicit reacquisition |

Fuzz frame/DTO parsing, DTO-to-domain conversion, configuration migration, numeric conversions and safe error projection independently, seeded with valid inputs. Keep NTP/NTS binary/crypto fuzz targets separate. A reject-all stub, zero discovered cases, parser-only pass or caught panic is not a successful admission test. Update critical-file coverage/mutation manifests for the decoder and invariant-bearing constructors under section 18.4.

---

### 20.5 Dependency and native-integration evidence

CHECK-26 includes exact published-package/source comparison, production/development graph separation, selected license grants and complete native obligations. Test the checker itself with a known blocked provider, unexpected source, deliberately stale advisory floor and a transitive feature that reintroduces an unwanted TLS provider. The actual approved neighboring graph must build and qualify; a configuration that rejects every dependency is not a passing admission policy.

CHECK-27 includes actual SCM start-pending/running/stop-pending/failure reporting, preshutdown and permitted late controls, no unwind across ABI, cancellation before/during native calls, failed registration and correct resource release. Induce a retrieval call that outlives its caller; demonstrate that no new permit is fabricated, stale results are rejected, shutdown reports truthfully and controlled restart does not reset broker budgets. Collect thread/handle/byte counts and the exact process/service responsible for observed network retrieval.

Extend CHECK-8/9 with Windows service-account trust stores, enterprise roots/distrust, revoked/expired/not-yet-valid/unknown-revocation certificates, offline state and dates far in both directions. Include normal and provisional verifier entry with pre-epoch dates, supported-range edges, the pinned source's 2185-07-21 23:34:34 UTC multiplication boundary and very large dates. Range rejection must preserve control-loop responsiveness and enter only the documented recovery/Blocked state; no silent clamp, panic-induced restart loop or wrapped certificate time is accepted. Exact-artifact overflow behavior remains unexecuted until this gate is run. Independently validate NTS exporter context/direction, algorithm-15 vectors, invalid authentication and TLS 1.3/ALPN negotiation. A correct handshake in a browser or on Linux does not qualify the selected Windows verifier.

Extend CHECK-17/18/21/23 with actual Event Viewer channel/provider ACLs, missing/full sinks, secret redaction, profile-authenticated/protected payload loading and package lifecycle under declared Defender/Smart App Control/App Control configurations. Performance measurements retain the supported security profile. The full controlled Windows probes are implementation gates; this revision executes document checks only.

## 21. Delivery phases and readiness gates

This planning document itself grants no implementation authority. The separately
authorized UI-M0 work now uses the existing repository, pinned sources, adapted
Rust policy and [task record](../tasks/ui-m0.md). Other implementation follows its
applicable authorization and phase gates. Preserve one canonical architecture
rather than separate conflicting agent plans.

The current first UI slice is [UI-M0](#165-restricted-first-ui-milestone-ui-m0): real native shell → deterministic presentation/editor model → integrated selected screens → independent restricted-candidate review. Its M0-01–M0-08 exit and D1–D3 restoration gates stand separately from P0/S0.5 and P5. It is not a new global prerequisite for the other workstreams; the full phases below remain in force.

### P0 - Prove the platform and policy assumptions

**Outcome:** evidence sufficient to commit to the selected process, IPC, clock, UI and packaging architecture. Start with small isolated experiments, not the entire product.

| Stage | Question and finite experiment | Exit / stop condition |
| --- | --- | --- |
| S0.1 | Review exact chrony-derived files, the section 18 candidate graph and prospective UI/tool licences. Run the finite CNG-provider/source/licence feasibility investigation. S0.6 owns isolated lab signing, and P6 owns the later production signer/trust decision under OD-05 §7.9. | CHECK-26 scope and compatible source/licence decision. AWS-LC/ring remain blocked unless authoritatively resolved. CNG qualification first, Schannel as the bounded second route. Incompatible choices stop without changing DEC-1 silently. |
| S0.2 | Two minimal own-process services under intended accounts; inspect tokens, wrapper status/callback lifetimes and denied/successful clock/handle operations | CHECK-1 and CHECK-27 lifecycle subset pass in a disposable VM; otherwise change the narrow adapter/account topology without broadening to LocalSystem by default |
| S0.3 | One real status method and one protected method over named pipes, including fake-server and PID-reuse/restart scenarios | CHECK-2 proves bidirectional identity and per-operation authorization; switch to local RPC if the pipe design cannot be proven |
| S0.4 | Measure read/rate sign, quantization, step, cancel, kill/restart and power behavior with controlled reference time | CHECK-10/11/12 produce actual backend limits; no unsupported finite-expiry guarantee |
| S0.5 | Qualify the owner-selected Slint UI with representative window, source list, settings/elevation dialog and tray actions at their admitted stages | CHECK-21/22 and licence/graph evidence establish selected toolkit resource/accessibility viability before production qualification; OD-13 already settles toolkit choice, while UI-M0 D1–D3 remain deferred |
| S0.6 | Qualify MSIX tool/schema and supported provisioning design, then a minimal complete laboratory package containing UI stub, both services and helper; takeover/recovery/repair/Reset/removal with hostile inputs | Exercise CHECK-5/13 and lifecycle/authority subset of CHECK-23, including unavailable recovery and unattended removal; isolated test signing permitted only in the owned lab. Signing/provider selection is deferred without blocking preparation; execution holds still apply, and public trust/capability evidence remains P6/CHECK-18 |
| S0.7 | Review ASVS dispositions, native exception profile, automatic step/date/holdover limits, supported Windows builds and service-account trust/revocation/egress policy; set finite native-work/stop budgets | Explicit owner decisions or blockers, including OPEN-8 bootstrap/current-system-time limits and CHECK-27 admission/escalation contract; no unqualified L3 or Windows-security claim |

**P0 package-signing scope:** S0.6 may use a locally built package and test certificate trusted only inside the disposable laboratory VM when public signing is not yet available. This exercises component identity, package lifecycle, privileges and recovery, not production publisher trust. Record the certificate/trust-store substitution and artifacts explicitly. It cannot satisfy CHECK-18 or the signed public-release portion of CHECK-23. No development root certificate is installed on an ordinary user's machine, and free public-signing acceptance is not a prerequisite for beginning this bounded experiment.

Time-box each experiment to roughly two to five focused engineering days before a review, with one bounded alternative where needed. This is a planning budget, not a delivery estimate. A failed proof stops the dependent choice; unrelated experiments continue. Record actual commands, VM state and results in a future `evidence/P0/` directory.

**Entry condition for the clock-writing subcase of S0.2 and all writes in S0.4:** create a temporary experiment card before execution. Specify a disposable guest/dedicated machine, current ownership, independent recovery access, narrow raw-API and phase/rate bounds, maximum duration/attempt count, stop trigger and restoration procedure. Begin with read-only observations and denied unprivileged calls. Permit only the smallest independently checked positive operation needed to answer the question; unset bounds mean no write. These temporary laboratory limits precede experiments. They are distinct from production defaults/ceilings derived from the measurements in S0.7.

### P1 - Deliver the deterministic core and evidence harness

**Outcome:** a tested core can consume independently generated exchanges, select principal/supporting sources and produce bounded correction decisions without network or Windows authority.

S1.1 establishes private domain types, mandatory shared garde validation inside fallible constructors, explicit function/module contracts, strict DTO/decoder contracts, fixed field/file/resource limits, independent analytic vectors, generation semantics and packet-parser limits. Implement the pure CHECK-25 fixtures before connecting the decoder to effects; qualify map-only nested records, full consumption, constructor non-bypassability and transformed-output invariants with the selected Serde/garde features. S1.2 ports regression/history behavior. S1.3 ports majority, principal hysteresis and supporter combination. S1.4 implements the abstract discipline/holdover/leap state and records chrony differences. S1.5 establishes actual lint, property/fuzz, coverage, mutation, SAST and CHECK-26 provenance entry points with valid/invalid controls; optional model tools target a concrete remaining invariant rather than expanding every CI job.

Dependencies are S0.1 and a frozen numerical/input contract. Exit requires CHECK-6/7/8/19/20 and CHECK-25's pure admission subset, defined simulation envelopes and reviewed critical-file scope. Do not claim Windows correctness from this phase. Each stage has its first discriminating failing case before or alongside minimal implementation, then focused passing and recovery cases; tests must not simply mirror the new code.

### P2 - Deliver NTP/NTS acquisition and recovery

**Outcome:** an unprivileged engine acquires and explains authenticated time under normal and badly skewed-clock conditions.

S2.1 implements bounded UDP/DNS lifecycle, NTP-only observation and KoD handling derived from the section 7.3 upstream review. S2.2 implements NTS-KE/exporter/AEAD/cookies and NTS KoD/NAK semantics against the RFC 8915 checklist using the provider and exact graph admitted through CHECK-26; test AES-preferred TLS negotiation and independent interoperability. S2.3 adds protected cache reuse, strict KE and §8.1's selected Roughtime evidence/coarse-proposal handoff, followed by ordinary strict NTS after acknowledged restoration. OPEN-8 qualifies the actual Windows trust/revocation profile; separately enabled plain hints and a separately selected interval-wide verifier retain their own gates. S2.4 verifies downgrade prevention, replay, endpoint changes, retry budgets, secret handling and CHECK-27 native-work retention/cancellation, closing the remaining checklist evidence before P2 exit.

Exit requires the P2 portions of CHECK-6/8/9/17, the NTS graph subset of CHECK-26 and engine native-work subset of CHECK-27 using controlled endpoints and at least two independent interoperable NTS implementations where practical. Public endpoint testing obeys published rate policies and does not substitute for adversarial local fixtures. P2 source/controlled handoff checks require no new privileged experiment; they cannot qualify the complete coarse-restoration journey. Actual broker effects retain P4/CHECK-10 and integrated V1/P7 qualification, including subsequent NTS failure and uncertain-effect recovery.

The [W11-W01 reference trial](../tasks/windows11-integration.md#w11-w01-application-timing-reference-trial--20-november-2026)
and [S2.1/S2.2 admission handoff](../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026)
bind calibrated mapping, validity and uncertainty to the actual Core history
consumer. Complete reached CHECK-7/11/14/21/24/25 under their recorded timing,
admission and status scopes. P4 actuation remains separate.

### P3 - Deliver the secure service boundary

**Outcome:** production-shaped broker/engine services and a small diagnostic client operate with final token/ACL and IPC contracts.

S3.1 implements the qualified SCM adapter, service identities and CHECK-27 status/callback/stop lifetimes. S3.2 integrates section 6's selected bounded decoder and domain conversion at authenticated endpoints, followed by current per-operation rights. S3.3 adds strict policy/state revisions, migration and protected persistence. S3.4 integrates engine proposals with a simulated backend and coherent status snapshots. CHECK-25 now exercises real service handlers and all invalid-input no-effect guarantees; actual clock effects remain P4/CHECK-10.

Use minimum authenticated management admission alongside controlled S3.1
startup. Creation-time protection and fresh service-generation admission
precede functional IPC and network exposure under §19.4.

Exit requires CHECK-1/2/3/14/15/17, the service-adapter subset of CHECK-27 and the real-handler subset of CHECK-25; its actual Windows clock-effect subset is completed in P4. Untrusted local clients cannot obtain privileged effects; normal permitted requests and reconnects work. The diagnostic client is an engineering acceptance tool, not a substitute for the accessible UI.

### P4 - Deliver safe real clock discipline and lifecycle

**Outcome:** the service disciplines Windows within measured limits and recovers correctly from source loss, sleep, external steps and crashes.

S4.1 integrates the measured backend with acknowledgement/accounting. S4.2 implements finite slew, initial/exceptional step policy and durable boot budget. S4.3 integrates power/network/time-change generations. S4.4 implements ownership monitoring and transaction recovery. S4.5 performs soak and fault experiments against a controlled reference.

Begin S4.1 with read-only backend and simulated accounting. Before the first
product-backed write, join the minimum S4.2 durable reservation and authority
limits with S4.4 current ownership and recoverable handover under §§10.1, 10.2.1
and 11. The independent S0.4 raw-API experiment has its own temporary authority
and bounds.

Exit requires CHECK-5/10/11/12/13/15/21, declared convergence/error/recovery envelopes and explicit unresolved platform limitations. No “synchronized” status may survive an expired quality budget merely because the process is healthy.

### P5 - Deliver the accessible minimal UI

**Outcome:** normal users understand status, request refresh, inspect source choices and safely request administrative changes.

S5.1 implements main status and source views from the canonical snapshot. S5.2 implements settings, UAC/helper flow and cancellation. S5.3 adds diagnostics/export and optional tray behavior. S5.4 qualifies accessibility, resource use, localization structure and user-facing failure recovery.

Exit requires CHECK-14/17/21/22 on actual Windows. Manual Narrator/keyboard evidence accompanies automation. Closing or crashing the UI, or refreshing its displayed status, cannot interrupt service synchronization. A complete product update deliberately quiesces services under the controlled lifecycle in section 19; it is not an independent UI update.

### P6 - Deliver hardened packages under the selected release profile

**Outcome:** a supported clean machine can install, upgrade, repair and remove the complete direct MSIX with correct clock ownership, qualified package/publisher trust and the complete per-file signature inventory under section 19.7. Resolve the deferred signing/trust solution before claiming that outcome. Source/package preparation continues meanwhile. A later selected MSI needs its own format/native evidence; the unsigned-MSI/OpenPGP exception remains superseded.

S6.1 prepares per-binary mitigations and DLL load policy for the complete direct
MSIX. S6.2 prepares provisioning, lifecycle and fault recovery. S6.3 prepares
one-product behavior, unelevated launch, old in-memory component rejection,
repair/Reset/downgrade policy and complete removal before or without UI launch.
S6.1/S6.3 cover the pre-v3 CPU/OS decision on every activation path under §19.4.
Qualify those local mechanics as admitted while signing is deferred. When the
direct signer, trust and controlled delivery are selected, S6.4 freezes the
payload and required inner signatures before outer assembly/signing. Reconcile
exact downloaded and installed identity, SBOM and provenance, and complete the
dependent S6.1–S6.3 mitigation, activation and lifecycle observations on that
profile. Former Store-signer assumptions require requalification. Store
submission, certification, refusal, a separate MSI and a UI-only package are
outside the selected route.

Exit requires CHECK-13/16/18/20/23/26 for the declared direct MSIX profile, with applicable authority, dependency and recovery evidence. Signing is deferred, not declared implemented or waived; existing public-trust and exact-candidate gates remain for release. A concrete direct-package incompatibility returns to David, without automatic MSI fallback. A lab certificate, local schema pass or detached signature does not establish public publisher trust or native qualification.

Prepare and rehearse the [release operations](release-policy.md#9-qualification-matrix-and-remaining-decisions)
under those same owners: approved support/transition record, usable account and
access-recovery arrangements, containment, deliverable compatible correction and
state-preserving recovery. The present document supplies no rehearsal result.

### P7 - Qualify the exact release candidate

**Outcome:** a reviewer can reproduce the claimed functionality and see every limitation against the exact shipped artifacts.

Run the applicable integrated checks, per-critical-file mutation/coverage gates, supported OS/architecture matrix, long-run resource checks, accessibility evidence and final ASVS/native-control assessment. Reconcile source/dependency/configuration changes since earlier results; invalidate affected evidence. Preserve first failures and rerun reasons.

A fresh reviewer checks requirement coverage, protected effects, provenance, unresolved ASVS interpretations and rollback. Product/security-policy owners decide explicit exceptions; reviewer agreement is not authority to accept risk. Public release requires complete required evidence, approved exceptions with accurate claims, compatible licensing, actual artifact authentication for its declared profile and David's approval. OD-05 supplies only its stated release-policy exception, not blanket risk acceptance.

That exact-candidate decision also identifies the supported platform/version
matrix, corrective transitions, operational rehearsal evidence and actual release
status from [the release policy](release-policy.md). Its proposed first-stable
baseline is not an approved support commitment until David records that choice.

### 21.1 Planning estimates and staffing

This is a multi-month systems-engineering project if the intended release includes the stated security, lifecycle and accessibility evidence. A useful first milestone is P0 plus a headless observation engine; it is not the same deliverable as a release-qualified, recoverable consumer application.

Do not commit a calendar or accuracy guarantee before P0. Estimate the port after measuring selected chrony behavior coverage, Windows backend complexity and the cost of the inherited mutation gates. Parallel work is possible on the core, Windows adapter and UI once shared contracts are frozen. Ownership of those contracts remains with one coordinator; multiple agents changing different files do not isolate shared VM clocks, service names, ports or test artifacts.

---

## 22. Open decisions and release blockers

These decisions have proposed directions, not missing research disguised as implementation detail. Each blocks only the dependent stage or claim.

| ID | Decision/evidence needed | Proposed direction | Owner and gate |
| --- | --- | --- | --- |
| OPEN-1 | Future repository license, crypto-provider artifact parity and exact compatible dependency/native graph | Preserve GPL-2.0-only chrony derivation and OD-13's separately GPL-3.0-only original GUI composition; retain exact shared-code/graph/distribution review. AWS-LC/ring graphs blocked pending authoritative resolution. Qualify MIT CNG-provider route first, Schannel second; record compatible grants and all transitive obligations | Product/license/security owners, S0.1/CHECK-26 |
| OPEN-2 | Exact supported Windows builds, x64 baseline and ARM64 scope | OD-14 selects intended Windows 11 26H2 x64 and Server 2025 x64 Desktop Experience; the [two-family matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026) retains open profile, admission, delivery and candidate-specific evidence. Required v3 is configured; CPU/OS/VM startup and native qualification remain open. Qualify ARM64 separately | Platform owner, S0.4 |
| OPEN-3 | Final account/token/object-owner/DACL topology, including runtime replacement | Virtual-account broker plus restricted LocalService engine | Security/platform, S0.2 |
| OPEN-4 | Race-safe mutual IPC authentication and revocation semantics | Named pipes with OS identity proof; local RPC fallback. [OD-04 §6.10](nevrotick-owner-decisions.md#610-private-engine-status-authorization--21-december-2026) selects fresh per-effect observations with an exclusive one-second development bound for the first private fixed-role status operation. Actual issuers, installed/native qualification and broader OS/directory revocation remain open | Security/platform, S0.3/P3 |
| OPEN-5 | Automatic step threshold/range/direction/count, cumulative correction windows/ceilings, durable reservation/settlement, boot epochs, production profile/freshness and holdover budgets | Amended OD-23 accepts default `q=3`, Advanced configuration and `W >= 2`, `q <= W`; qualify remaining profile/consumer behavior. OD-02 retains era/target/correction authority. Plain-NTP 12 hours remains tentative; no arbitrary constant or session/repair budget reset | Product/core/platform, S0.4/S0.7 |
| OPEN-6 | Roughtime coarse-recovery cohort/fault/uncertainty/materiality and absolute date/era profile; one/two-plain-helper default, Pool role and NTS preset | OD-02 §4.7 selects the brokered Roughtime route, with numerical policy and provider qualification open. Plain helpers retain the opt-in baseline pending OD-03; evidence-defined protected floor and narrowly authorized supersession preserve spent budgets. Pool vendor zone/provider qualification required | Product/security, S0.7/P2/P4 |
| OPEN-7 | Qualify selected leap mapping/presentation, OS event knowledge/behavior, finite guard/cancellation/recovery and finite-slew failure envelope | §10.5 selects Windows-only explicit events, local reviewed knowledge and guard plus measured-residual recovery; exact event-time claim needs native evidence | Platform/core, S0.4/P4; pure S1.4 cases in NV-LP-001 |
| OPEN-8 | Service-context trust stores, enterprise/distrust, revocation/offline policy, supported verifier-date conversions, ECH/session limits and all direct/delegated certificate/DNS/NTS destinations; ordinary lifetime/local trust selected in §7.4, S2.3 protected restoration selected for V1 with concrete age/custody/native qualification open; TLS resumption and isolated provisional-time profile only when separately selected | Implement and qualify the accepted 48h/24h/60s/30s policy, actual issuer/input coverage, bounded native work and send/commit/later consumers. Qualify ordinary strict Windows PKI after §8.1's bounded-error restoration without claiming interval-wide validity. Preserve leaf/chain/unknown-status policy, retrieval owner and HTTP versions/framing/length/transport/redirect obligations, historical extreme-date source scope, checked conversion and approved LAN sources; supplied process-local time does not shift every OS check. No weakened fallback or remote-publication SLA | Security/protocol/platform, S0.7/P2/CHECK-9/27 |
| OPEN-9 | Literal ASVS hardware/authentication/encryption/logging and legacy plain-NTP entropy exceptions | OD-04: David decides concrete evidence-backed exceptions individually; transparent applicability profile, no blanket acceptance or L3 claim | Product/security-policy owner, S0.7/P7 |
| OPEN-10 | Slint Windows accessibility, lifecycle and measured resource fit | OD-13 selects the complete v0.4 Slint replacement, with winit/software as the starting configuration; current fixture source and portable evidence do not close exact graph/distribution, native resource/accessibility or delivered-candidate gates | UI/accessibility, S0.5/UI-M0; CHECK-21/22 |
| OPEN-11 | Direct MSIX package/publisher trust, updater qualification, delivered-artifact and release operations | OD-05 §7.9 selects direct MSIX; §7.10 adopts §19.8's TUF-authenticated user-initiated updater. Exact client/provider/keys/hosting, protected trust/time and surviving deployment/recovery remain unqualified; both qualification tracks must pass before live apply. Installed-code/helper admission, wrong-clock/offline behavior, exact downloaded/installed evidence, support terms and compromise recovery remain open. Source/package preparation continues; Store is rejected and MSI unselected | David/release/security with W11-W05/W11-W10, P0/P6; exact support/release decision at P7 |
| OPEN-12 | Selected complete MSIX privilege/provisioning/recovery feasibility | Direction is selected; supported pre-start identities/rights, recovery before removal, multi-user lifetime and all section 19.4 release conditions remain unqualified. No external MSI prerequisite or automatic account broadening | Packaging/platform, S0.6/P6; source preparation can proceed under current holds |
| OPEN-13 | Final runtime/native-work/stop budgets and permitted deliberate chrony deviations | Measure first slice with Windows protections active; keep permits with actual work, no replacement-pool growth, traceable changes | Core/platform/performance/product, P0/P1/P4 |
| OPEN-14 | MSIX tool/schema admission, supported elevated lifecycle mechanism, transaction/recovery schema, durable maintenance inhibition/queued restart handling and permitted version transitions | One complete package; exact authoring-tool gate, fixed protected identities/paths, strict lifecycle-input policy, hostile repair/Reset tests and no unintended downgrade. Corrective releases must qualify bad-version/partial/skipped-migration states and retain mandatory authority under the release policy. MSI/WiX-specific gates apply only if that retained route is later selected | Installer/security/license owners, S0.6/P6 |

Use [NV-DEC-001](nevrotick-owner-decisions.md) for owner decisions and [NV-RESEARCH-001](nevrotick-research-handoff.md) for future research. Bring concrete decisions to David only when the next dependent action needs them; preserve accepted choices and record supersession explicitly.

The absence of a final value for a rate/date limit does not authorize an implementer to insert an arbitrary permissive constant. P0 must turn each into a named configuration field, default, hard ceiling, test fixture and observable failure before enabling production actuation outside the approved P0 experiment harness.

### 22.1 Architectural closure coverage — 26 November 2026

David requested extensive coverage of the assessed gaps across technical docs,
plans and tasks. The inventory below routes the eight architectural closure
areas and the already designed temporal integration dependency to their existing
owners. It adds no independent gate IDs or second product plan. A documented
requirement, accepted decision, implemented consumer and qualified candidate are
separate states; completion of this coverage amendment closes none of the
remaining product decisions or evidence gates.

| Assessed area and current disposition | Required closure output in the canonical owner | Existing plan/task owner and dependent trigger |
| --- | --- | --- |
| Production source/vote/freshness profile — configurable quorum accepted; remaining profile/consumers open | Amended OD-23 / §7.2.2: default `q=3`, Advanced configuration, `W >= 2`, `q <= W` and retained majority. OPEN-5/6 retain group/fault/age/uncertainty qualification and routine/exceptional details; OD-03/R-04 retain shipped role and admitted preset. | [R-02 decision/consumer](nevrotick-research-handoff.md#r-02-decision-and-consumer-closure--26-november-2026) and [R-04 preset/admission](nevrotick-research-handoff.md#r-04-preset-admission-and-consumer-closure--26-november-2026), Core/Engine, catalogue and GUI owners; S0.7 before production selection/default claims. Controlled-profile measurement and unrelated Core work retain their own scope. |
| Correction/holdover/epoch profile — values and dependent evidence open | §§5.3/10 and OPEN-5/7/13: measured capability versus approved defaults/ceilings, units/windows/rounding, one-use authority, delivered contribution, boot transitions and known/unknown settlement. Broker-death residual claims remain conditional on delivered exposure. | [W11 §4.31](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026), S0.4/S0.7 and S4.1–S4.5; freeze before production clock effects. |
| Three time authorities — distinct open contracts | §8/OPEN-6/8: NTS date/era and authorized intact-floor supersession; §19.8.3/OPEN-11: independent updater UTC evidence and maintenance bootstrap; Windows verifier/deployment time and revocation need their own exact-profile evidence. | [R-02 recovery](nevrotick-research-handoff.md#r-02-decision-and-consumer-closure--26-november-2026), [R-05 authentication](nevrotick-research-handoff.md#r-05-ordinary-and-reused-authentication-closure--26-november-2026) and [updater UTC deliverable](windows-time-update-assessment.md#independent-updater-utc-evidence), with [wrong-clock PKI matrix](windows-time-signing-guide.md#51-wrong-clock-and-offline-activation-matrix); separate P2 and P5/P6 consumers. One authority cannot waive another's prerequisite. |
| Windows security realization — mechanism/admission choices and native evidence open | §§4/5/15 and OPEN-3/4/8/12/14: supported pre-start actor, creation-time owner/token/object isolation, actual actor/component/request binding, bounded OS-account revocation, and installed direct/delegated network policy. Exact privilege sets are already selected. | W11-W04/W05/W10, [current provisioning order](../tasks/windows11-integration.md#service-provisioning-and-direct-msix-order--23-november-2026) and [closure inventory](../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026); S0.2/S0.3/S0.6 before the corresponding functional P3/P6 boundary. |
| Surviving recovery — feasibility open | §§11.2/19.8.4 and OPEN-12/14: compatible trusted code, protected data, current authority and supported independent invocation must coexist through replacement/Reset/removal; qualify version handoff and final retirement. | [MSIX §7.6](plans/windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026), W11-W05/W10 and lifecycle owners; before takeover, dependent P4 effects and live update Apply. Retained data or staged bytes alone do not close invocation. |
| Durable state and admitted updater integration — concrete profiles open | §§7.3/12.1.4/19.8: actual schemas/writers/locks/commit/acknowledgement, finite retention and recovery, mandatory retry/restriction continuity, permitted old/new transitions, separate security-floor advancement/decommission and exact maintained client/publisher/provider graph. | S3.3, [Engine retry continuity](../tasks/engine-transport-pilot.md#production-retry-continuity-closure--26-november-2026), [release state transitions](release-policy.md#transition-and-retirement-evidence--26-november-2026) and [updater closure deliverables](windows-time-update-assessment.md#concrete-closure-deliverables--26-november-2026); before each production writer/reuse path and live Apply. ST-W03 supports object durability; optional-cache pause grants no mandatory-state reset. |
| Supported product profile and allocations — direction selected, concrete rows open | §§15.4/17/19.8.5 and OPEN-2/11/13/14: exact OS/CPU/protection/activation/caller/registration/update-owner rows; finite aggregate bytes/work/concurrency/lease/stop limits and useful saturation behavior. Hard caps and measured performance objectives remain distinct. | [Two-family matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026), W11-W04/W05/W08/W10 and existing build/UI/WinGet owners; freeze at dependent P0/P3/P5/P6 integration, qualify each claimed delivered profile. |
| Sustainable publisher operations — operational profile and rehearsal open | §19.8/OPEN-11, [publisher readiness record](windows-time-signing-guide.md#104-publisher-readiness-record--26-november-2026) and [release rehearsals](release-policy.md#publisher-rehearsal-evidence--26-november-2026): actual interoperability/custody, renewal/expiry, offline/absence/root retention, backup/loss/compromise, publication/readback and useful corrective delivery. | David/release/security and W11-W10, P6/P7 before the first live updater release. Signing remains deferred at the current stage; a written runbook grants no operational observation or delegation. |
| Existing temporal integration — contract settled; implementation/qualification open | §§7.2/10.1: actual independent reference and qualified mapping/withdrawal issuer, date/era/scale and error evidence, original receipt/age custody, final consume-once Core history and later current actual-effect feedback. | [Current development §7](plans/development-plan.md#current-v1-continuation) routes the clock revision/withdrawal supplier and Core admission. The original-receipt source checkpoint passed under the [Engine handoff](../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026). W11-W01 holds physical qualification pending changed evidence or an owner decision. |

At the dependent gate, the owning card records the current rule and unresolved
choice; the actual producer, writer and consumer/effect; prerequisite evidence;
versioned decision/configuration/schema or mechanism output; one useful allowed
journey plus malformed, unauthorized, stale, exhausted and indeterminate cases
as applicable; observable forbidden effects; bounded environment/work/cleanup;
and the exact candidate/result that closes the claim. Reuse the relevant
REQ/BND/THR/CHECK/AC mappings already assigned there. A documented refusal must
also identify its permitted recovery or explicit authorized remedy.

The task records distinguish **decision open**, **implementation incomplete**,
**qualification incomplete** and **intentionally deferred**. A component or
source fixture cannot mark the integrated journey complete. Conversely, an open
later gate does not stop a separately admitted earlier slice. Numerical values,
mechanisms or risk changes needing David's choice use the existing NV-DEC-001
card only when the dependent action needs it.

The [development workstream](plans/development-plan.md#architectural-closure-workstream--26-november-2026)
and [backlog intake](../tasks/development-backlog.md#architectural-closure-intake--26-november-2026)
route preparation and activation. Preserve direct complete MSIX, one target-bound
Update now journey, exact service privileges, v3/intended Windows-family scope,
current Slint/licence choices, D1–D3 triggers and post-V1 formal deferral. This
inventory neither broadens product scope nor lifts Windows/fuzz/storage holds.

---

## 23. Adaptation of the website guidance

The supplied repository was read at a pinned commit through authorized read-only access. Its relevant principles are adopted as native product requirements; its website-specific tooling is not copied mechanically. This document does not modify or amend the website's existing policies. [S01]

| Guidance family read | Native adaptation | Explicitly excluded/limited transfer |
| --- | --- | --- |
| plan-architecture, plan-code-change | Current-state capsule, source pins, owner/boundary/decision/check IDs, phased exits and bounded experiments | No assumption that future Rust files already exist |
| plan-threat-model, ASVS applicability | Dataflow to protected effect, concrete threats/residual risk, full standard denominator and separate evidence state | No invented exploit findings or automatic N/A for missing evidence |
| plan-independent-review | Fresh review of a frozen plan; readiness scope and findings recorded | Review agreement is not runtime verification or risk acceptance |
| Implementation contract and TypeScript/Zod skills | Strong types, parsed trust boundaries, explicit missing/invalid cases, state ownership, generation/cancellation and contract evolution | No requirement for TS, Zod or parsing every internal typed call |
| Semantic HTML skill | Use meaningful Slint widget semantics and Windows accessibility exposure, accessible names/relationships and real assistive-technology checks | ARIA/DOM attributes and inherited Win32 child-control semantics do not directly qualify Slint widgets; toolkit support alone proves no native accessibility |
| Security contract and seven security mains | Least privilege, fail-safe admission, dependency scrutiny, bounded resources, redaction, adversarial evidence and documented decisions | CSP, Trusted Types, browser storage, service workers and HTTP headers do not secure a native daemon |
| 36 testing skill mains and testing contract | Independent expectations, real entry points/protected effects, positive controls, lifecycle/fault/model/property tests, evidence provenance | No empty full-suite rituals, mock-only OS claims or automatic application builds for this document-only task |
| Dependency-update skill | Pin origins/versions, inspect changes, requalify affected behavior and preserve rollback | No npm/Vitest/Cloudflare commands in the Rust release contract |
| Security Constitution selected sections | Secure defaults, auditable simplicity, accessibility, coverage/mutation gates, review and isolated builds | Browser visibility cancellation must not stop a background time service; website telemetry is not enabled here |

The original 90% security-module coverage and 95% critical-file mutation thresholds are retained explicitly. Numeric memory/CPU budgets, English-first locale scope and the Windows architecture are new product proposals. The source's candidate security-policy amendment is not treated as automatically adopted. Implementation requires an adapted Rust policy that reconciles conflicts rather than hiding them.

Revision 1.2 specifically applied `plan-architecture/references/zod-boundaries.md` and `data-contracts.md`: consume the validated/transformed output, explicitly define unknown/presence/default semantics, preserve guarantees through transformations, and keep source truth/current authorization separate. The dependency-update guidance informs the read-only candidate review; its npm-specific execution workflow is not applied to this unwritten Rust project. Revision 1.3 applies dependency-updates in read-only discovery mode and the security-audit skill in guidance mode: primary package/source evidence, explicit unknown graphs, provenance, scoped concerns and qualified claims. No website skill or repository file was modified. Revision 1.4 supplies fresh independent reviewers with the pinned independent-review, architecture, threat-model and relevant QA/security skills, adapted to this native design-only scope. The review report records actual skill use and independence limits.

---

## 24. Review, document validation and handoff

### 24.1 Independent review record

Revision 1.0 received an independent READY-for-bounded-P0 review after clarifying ownership before every clock write and temporary laboratory limits before clock-writing probes. Those invariants are retained. That earlier verdict does not automatically qualify the revised package and threat model.

**Revision 1.1 verdict: READY for bounded P0 experiments.** A fresh independent reviewer examined the complete revised architecture/threat model, single-product lifecycle, diagrams and affected ASVS clauses. A separate diagram reviewer checked the flow semantics. Four low-severity clarifications were resolved and target-rechecked: show other local callers reaching the public broker endpoint directly; retain recovery machinery until uninstall/restoration has a durable outcome; permit isolated laboratory test signing for only the P0 lifecycle/authority evidence subset; and distinguish ordinary UI activity from a whole-product update that deliberately quiesces services. No substantive architecture finding remains open from this review.

The revision 1.1 substantive architecture candidate reviewed was `8c2224d80a039fb3cee0b8baf4869312ebd45fff51613f888b05ce1cb450bb90` (SHA-256). That historical verdict does not automatically qualify the new validation delta. Readiness applies to bounded P0 experiments, not production implementation, deployment, public signing or ASVS conformance. Outstanding policy choices and native evidence remain the gates in sections 20-22.

**Revision 1.2 verdict: READY for bounded P0/design handoff.** A fresh independent reviewer checked the validation-contract delta, significant pinned parser/crate source, constructor and authority separation, CHECK-25, the new Mermaid flow and the exact 20 affected ASVS clauses. Two low-severity clarifications were resolved and independently rechecked: the threat-model revision label and explicit inclusion of CHECK-25’s real-handler subset in P3’s exit. No substantive finding remains open within that review scope.

The revision 1.2 substantive architecture candidate reviewed was `cf9b39fcfc684fa4c6d0394d8f793f0133d2039caedde5bae47b8c42aee601a2` (SHA-256). Its subsequent edits recorded review/document-validation metadata only. The reviewer confirmed preservation of all 345 worksheet record tables and prior verification additions, plus five matching Mermaid blocks. That historical readiness did not qualify an installed dependency graph, Windows controls, measured performance, production distribution or ASVS conformity.

**Revision 1.3 verdict: READY for bounded P0/design handoff only.** A fresh independent reviewer examined the dependency and native-integration delta, held license/provider choices, certificate-time/revocation/egress semantics, native-work admission and shutdown, service/secret/diagnostic ownership, exact ASVS additions and preserved product boundaries. One clarity finding was resolved and target-rechecked: the runtime caption and F1 inventory now explicitly include conditional AIA/root/revocation retrieval and possible delegated Windows services.

The final substantive architecture candidate reviewed was `73c6934eb79d5465439da255bcc412f8bccf83868996873611d028e0f4cc4f11` (SHA-256). Subsequent edits finalize review/count/current-phase/navigation and next-action metadata. Independent checks confirmed all 345 original ASVS record tables, all prior verification additions, 23 new clause refinements and five matching Mermaid blocks. No blocking design finding remains within this review scope. Provider licensing/artifact parity, exact graphs, Windows trust/bootstrap and callback/worker execution, performance, public signing and release qualification remain explicit gates. All application controls remain planned and unexecuted.

**Revision 1.4 full review:** three fresh reviewers, each with separate initial context and assigned skills, read the complete main plan, all five diagrams and worksheet front matter. Primary semantic review of the 345 canonical ASVS clauses is partitioned 98/122/125 with no omitted IDs. First-pass observations are preserved before reconciliation. One reviewer disclosed incidental exposure to embedded author review history; no prior review report or peer verdict was used as proof. The [review report](windows-time-review.md) records initial findings, the broader HTTP seam reconciliation, exact reviewed identities, corrections, targeted rechecks and final readiness limits. No native execution or release qualification is implied.

### 24.2 Document-level checks

The 29 October owner-decision amendment has its own scoped documentation review. Earlier full-review conclusions do not automatically cover the new release alternative or unqualified correction goals. No native, signing or ASVS execution result is added.

This revision's deliverables are Markdown: the complete architecture and threat model, an extracted Mermaid views document, and the full 345-requirement ASVS applicability profile. The architecture is canonical for diagrams, threat IDs and product decisions. The worksheet remains canonical for clause-level dispositions. Revision 1.4 explicitly changes seven draft classifications and narrows stale rationale fields; the correction ledger preserves their prior values. No implementation or evidence status changes.

Required document checks are unique stable requirement/decision/boundary/threat/check IDs, resolved source/internal links, complete ASVS ID/level/chapter/section parity with the pinned source, preserved original fields except exact recorded review corrections, all added ASVS IDs valid, balanced Markdown/Mermaid fences, diagram-flow consistency and no remaining split-package recommendation. These are document checks; they do not count as application security tests or Windows qualification.

Revision 1.4 retains **15 requirements, 19 decisions, 8 trust boundaries, 26 threat scenarios, 27 acceptance checks, 14 open-decision records and 93 source entries**. All **345 ASVS records** retain exact pinned IDs/levels/chapters/sections and unimplemented/unexecuted statuses. Exactly **16 records** receive explicit review corrections, including **seven classification changes**; the other **329 records** retain their original field values. Original planned verification remains in every record. Revision 1.1 additions cover 18 clauses; revision 1.2 adds detail to 20; revision 1.3 adds detail to 23, for **42 unique clauses** with preserved historical additions. Revision 1.4 correction notes are separate. Final document-check results and exact candidate identities are recorded in the review report.

The **five Mermaid source blocks** remain the same architecture views, with exact companion parity required. Independent reviewers assess their semantics; GFM table/navigation, fence, relative-file-link, identifier and split-package checks are recorded for the final documents in the review report. A native Mermaid rendering engine was not run, and these checks do not validate Windows behavior or application controls. No updated PDF is part of this revision.

### 24.3 Next action

**Current routing, updated 28 November 2026:** use
[development plan §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
and the latest assigned-task addenda. The eight-member workspace and current Core
continuation are summarized in [section 1](#1-current-state-capsule). The original
handoff below does not supersede later owner decisions, task order or execution
holds.

**Historical revision 1.4 handoff:**

The next development action, when requested, is to use the existing repository and execute the bounded S0.1-S0.3 investigations with a minimal Windows harness. S0.1 now prioritizes the actual compatible TLS/provider/native graph alongside Serde and the other selected candidates. S0.2/S0.3 establish effective service privileges, safe lifecycle ownership and authenticated local control; the limited positive clock probe follows its P0 experiment card. S0.7 must resolve the verifier/bootstrap/egress and bounded handshake execution policy before P2 depends on it. S1.1 implements the bounded decoder/domain contract before connecting inputs to effects. Numerical porting and production clock actuation retain their separate gates.

Do not begin by translating the whole chrony tree, building an elaborate UI, or assuming that an MSI/MSIX file has already solved service authority and recovery. The specification makes those engineering decisions concrete enough to test first.

---

## Appendix A. Primary sources and source pins

Accessed or inspected during this planning work on 28 October 2026. The website guidance and chrony/ASVS baselines are pinned. Living platform/provider documentation must be rechecked when implementation or release depends on it. Source IDs refer to facts and reference behavior; the proposed architecture and budgets remain this document's engineering decisions.

- **S01 - User repository guidance.** [Pinned repository](https://github.com/DavidOsipov/personal-website-templated/tree/6530d3a8d44cbe4f829b1e09edd3a1c90cffc087), especially AGENTS.md, .agents planning/implementation/security/testing contracts and skill mains, and the selected Security Constitution sections. Private repository; requires the user's access.
- **S02 - Chrony 4.9 baseline.** [Pinned source tree](https://github.com/mlichvar/chrony/tree/8df4f1263e206585e6c4e61352d042c2dd12916a).
- **S03 - OWASP ASVS.** [Project and stable-release information](https://asvs.owasp.org/) and [pinned 5.0.0 requirement JSON](https://github.com/OWASP/ASVS/blob/5cf9b032440be53ce345ab3c130fda46ba1ce7a2/5.0/docs_en/OWASP_Application_Security_Verification_Standard_5.0.0_en.json).
- **S04 - LocalService account.** [Microsoft account and privilege documentation](https://learn.microsoft.com/en-us/windows/win32/services/localservice-account).
- **S05 - Change system time right.** [Microsoft policy/defaults](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/security-policy-settings/change-the-system-time).
- **S06 - Required service privileges.** [SERVICE_REQUIRED_PRIVILEGES_INFOW](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_required_privileges_infow).
- **S07 - SetSystemTime.** [Privilege and UTC semantics](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtime).
- **S08 - Service identities.** [Service accounts](https://learn.microsoft.com/windows-server/identity/ad-ds/manage/understand-service-accounts) and [service SID information](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_sid_info).
- **S09 - Windows service hardening.** [Service hardening, recovery and network restrictions](https://learn.microsoft.com/en-us/windows/win32/services/service-changes-for-windows-vista).
- **S10 - SCM access rights.** [Service security and access rights](https://learn.microsoft.com/en-us/windows/win32/services/service-security-and-access-rights).
- **S11 - Named pipe security.** [Access rights and instance-creation hazard](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights).
- **S12 - Pipe creation.** [CreateNamedPipe flags](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createnamedpipew).
- **S13 - Pipe client identity.** [ImpersonateNamedPipeClient](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient) and [impersonation levels](https://learn.microsoft.com/en-us/windows/win32/secauthz/impersonation-levels).
- **S14 - Pipe server identity.** [GetNamedPipeServerProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getnamedpipeserverprocessid).
- **S15 - Local RPC alternative.** [RpcServerRegisterIf3](https://learn.microsoft.com/en-us/windows/win32/api/rpcdce/nf-rpcdce-rpcserverregisterif3) and [RPC_SECURITY_QOS_V3_W](https://learn.microsoft.com/en-us/windows/win32/api/rpcdce/ns-rpcdce-rpc_security_qos_v3_w).
- **S16 - NTPv4.** [RFC 5905](https://www.rfc-editor.org/rfc/rfc5905.html), section 7.4 KoD handling with verified [erratum 3007](https://www.rfc-editor.org/errata/eid3007): RATE increases the polling interval.
- **S17 - Chrony client algorithms and license headers.** [sources.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sources.c), [sourcestats.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c), [regress.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/regress.c), [reference.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/reference.c), [sys_generic.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sys_generic.c), [ntp_core.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/ntp_core.c) and the NTS modules in the same pinned tree.
- **S18 - Source diversity and operational practice.** [RFC 8633](https://www.rfc-editor.org/rfc/rfc8633.html).
- **S19 - Client port randomization.** [RFC 9109](https://www.rfc-editor.org/rfc/rfc9109.html).
- **S20 - Network Time Security.** [RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html), especially sections 4-5 and 8.5-8.7; [30 October alignment review and pending implementation checks](../tasks/s0.1-protocol-comparison.md#kod-reuse-and-rfc-8915-alignment-follow-up).
- **S21 - rustls configurable verification time.** [ClientConfig and builder_with_details](https://docs.rs/rustls/latest/rustls/client/struct.ClientConfig.html) and [TimeProvider](https://docs.rs/rustls/latest/rustls/time_provider/trait.TimeProvider.html), with current 0.23.x support inspected. Pin the implementation version and verify API behavior when adopted.
- **S22 - Windows timestamps.** [Acquiring high-resolution time stamps](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps).
- **S23 - Windows rate adjustment.** [SetSystemTimeAdjustmentPrecise](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtimeadjustmentprecise) and [GetSystemTimeAdjustmentPrecise](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtimeadjustmentprecise).
- **S24 - Awake elapsed time.** [QueryUnbiasedInterruptTimePrecise](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryunbiasedinterrupttimeprecise).
- **S25 - Service power/time events.** [HandlerEx](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nc-winsvc-lphandler_function_ex) and [PBT_APMSUSPEND](https://learn.microsoft.com/en-us/windows/win32/power/pbt-apmsuspend).
- **S26 - W32Time policy/configuration.** [Windows Time service tools and settings](https://learn.microsoft.com/en-us/windows-server/networking/windows-time-service/windows-time-service-tools-and-settings).
- **S27 - MSI lifecycle actions.** [Custom actions](https://learn.microsoft.com/en-us/windows/win32/msi/about-custom-actions) and [uninstalling custom actions](https://learn.microsoft.com/en-us/windows/win32/msi/uninstalling-custom-actions).
- **S28 - Windows data protection.** [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata).
- **S29 - Process mitigation policy.** [SetProcessMitigationPolicy](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessmitigationpolicy).
- **S30 - Rust code generation controls.** [rustc codegen options](https://doc.rust-lang.org/rustc/codegen-options/).
- **S31 - Microsoft CFG.** [/guard:cf](https://learn.microsoft.com/en-us/cpp/build/reference/guard-enable-control-flow-guard?view=msvc-170).
- **S32 - CET.** [/CETCOMPAT](https://learn.microsoft.com/en-us/cpp/build/reference/cetcompat?view=msvc-170).
- **S33 - Signature-only image policy.** [PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_binary_signature_policy).
- **S34 - DLL loading security.** [Dynamic-link library security](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-security) and [SetDefaultDllDirectories](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-setdefaultdlldirectories).
- **S35 - CFG coverage of linked Rust code.** [Rust CFG explanation and standard-library considerations](https://doc.rust-lang.org/unstable-book/compiler-flags/control-flow-guard.html). Use current stable -C syntax from S30; this reference explains coverage concerns.
- **S36 - Clippy lint groups.** [Official lint guidance](https://doc.rust-lang.org/clippy/lints.html).
- **S37 - Rust lint expectations.** [Diagnostic attributes](https://doc.rust-lang.org/reference/attributes/diagnostics.html).
- **S38 - CodeQL Rust support.** [Supported languages and frameworks](https://codeql.github.com/docs/codeql-overview/supported-languages-and-frameworks/).
- **S39 - Mutation evidence semantics.** [cargo-mutants result interpretation](https://mutants.rs/using-results.html).
- **S40 - Native Windows accessibility.** [Windows accessibility development guidance](https://learn.microsoft.com/en-us/windows/apps/develop/accessibility).
- **S41 - Non-web accessibility adaptation.** [W3C WCAG2ICT overview](https://www.w3.org/WAI/standards-guidelines/wcag/non-web-ict/).
- **S42 - MSIX trust models.** [MSIX containerization overview](https://learn.microsoft.com/en-us/windows/msix/msix-containerization-overview).
- **S43 - MSIX services.** [Converting an installer with services](https://learn.microsoft.com/en-us/windows/msix/packaging-tool/convert-an-installer-with-services).
- **S44 - MSIX service account choices.** [desktop6:Service schema](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-service).
- **S45 - Restricted capabilities.** [App capability declarations](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations).
- **S46 - Free OSS signing eligibility.** [SignPath Foundation terms](https://signpath.org/terms.html) and [artifact signing formats](https://docs.signpath.io/artifact-configuration/reference).
- **S47 - Windows signing distribution choices.** [Microsoft code signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) and [Artifact Signing FAQ](https://learn.microsoft.com/en-us/azure/artifact-signing/faq).
- **S48 - Translation and GPL obligations.** [GNU GPL FAQ on translating code](https://www.gnu.org/licenses/gpl-faq.en.html#TranslateCode) and [GPLv2 text](https://www.gnu.org/licenses/old-licenses/gpl-2.0.en.html).
- **S49 - Apache/GPL compatibility.** [Apache Software Foundation compatibility explanation](https://apache.org/licenses/GPL-compatibility.html).
- **S50 - Rust Windows bindings.** [microsoft/windows-rs](https://github.com/microsoft/windows-rs), including its exact selected version's license files.
- **S51 - rustls licensing.** [rustls license](https://github.com/rustls/rustls/blob/main/LICENSE); inspect the selected provider and all transitive licenses separately.
- **S52 - Slint licensing.** [Slint 1.18.1 licence grants](https://github.com/slint-ui/slint/tree/v1.18.1/LICENSES) and [winit 0.30.13 Apache-2.0 licence](https://github.com/rust-windowing/winit/blob/v0.30.13/LICENSE); selection follows OD-13, exact combined-graph admission remains open.
- **S53 - Clock/network simulation.** [clknetsim on GitLab](https://gitlab.com/chrony/clknetsim) and [maintainer mirror](https://github.com/mlichvar/clknetsim), checked reference revision `e9f11e60c72f2c0674a072c4ddcfe343f8634e58`; both advertise the same pin on 30 October 2026. Verify harness compatibility before use; reference scenarios do not establish native Windows behavior.
- **S54 - Chrony configuration defaults.** [chrony.conf 4.9](https://chrony-project.org/doc/4.9/chrony.conf.html).
- **S55 - ASVS attribution/license.** [Pinned ASVS license](https://github.com/OWASP/ASVS/blob/5cf9b032440be53ce345ab3c130fda46ba1ce7a2/LICENSE.md), Creative Commons Attribution-ShareAlike 4.0.

- **S56 - Threat modeling method.** [OWASP Threat Modeling Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html); decomposition, data-flow boundaries, STRIDE prompts, controls and review.
- **S57 - MSI rollback contract.** [Rollback custom actions](https://learn.microsoft.com/en-us/windows/win32/msi/rollback-custom-actions), including required rollback being disabled; [system-changing custom actions](https://learn.microsoft.com/en-us/windows/win32/msi/changing-the-system-state-using-a-custom-action).
- **S58 - Declarative service configuration.** [ServiceInstall table](https://learn.microsoft.com/en-us/windows/win32/msi/serviceinstall-table) and [MsiServiceConfig table](https://learn.microsoft.com/en-us/windows/win32/msi/msiserviceconfig-table).
- **S59 - Elevated maintenance inputs.** [Securing MSI custom actions](https://learn.microsoft.com/en-us/windows/win32/msi/guidelines-for-securing-custom-actions), [Windows Installer and UAC](https://learn.microsoft.com/en-us/windows/win32/msi/using-windows-installer-with-uac), and [REBOOT property](https://learn.microsoft.com/en-us/windows/win32/msi/reboot).
- **S60 - Major-upgrade sequencing.** [RemoveExistingProducts](https://learn.microsoft.com/en-us/windows/win32/msi/removeexistingproducts-action), including UPGRADINGPRODUCTCODE and rollback scheduling differences.
- **S61 - Restricted MSIX lifecycle hooks.** [desktop6:CustomInstall](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-custominstall) and [desktop6:UninstallActions](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-uninstallactions).
- **S62 - Serde contract attributes.** [Container attributes](https://serde.rs/container-attrs.html) and [field attributes](https://serde.rs/field-attrs.html): deny_unknown_fields, default, flatten, from/try_from and custom field conversion. Living documentation; qualify the selected pinned implementation.
- **S63 - Serde 1.0.229 source and metadata.** [Struct deserializer generation](https://github.com/serde-rs/serde/blob/v1.0.229/serde_derive/src/de/struct_.rs), [missing-field behavior](https://github.com/serde-rs/serde/blob/v1.0.229/serde/src/private/de.rs), [primitive visitors](https://github.com/serde-rs/serde/blob/v1.0.229/serde_core/src/de/impls.rs), [Serde manifest](https://github.com/serde-rs/serde/blob/v1.0.229/serde/Cargo.toml) and [derive manifest](https://github.com/serde-rs/serde/blob/v1.0.229/serde_derive/Cargo.toml). Tagged source inspected; no package build/checksum reproduction.
- **S64 - serde_json 1.0.154 decoder.** [Deserializer source](https://github.com/serde-rs/json/blob/v1.0.154/src/de.rs), [Value deserializer](https://github.com/serde-rs/json/blob/v1.0.154/src/value/de.rs), [manifest/features](https://github.com/serde-rs/json/blob/v1.0.154/Cargo.toml), and [Deserializer API](https://docs.rs/serde_json/1.0.154/serde_json/struct.Deserializer.html). Sources for integer/array/recursion/end-of-input and map insertion behavior.
- **S65 - serde_path_to_error 0.1.20.** [Diagnostic adapter](https://docs.rs/serde_path_to_error/0.1.20/serde_path_to_error/) and [tagged manifest](https://github.com/dtolnay/path-to-error/blob/0.1.20/Cargo.toml). Optional helper, not a semantic or authorization validator.
- **S66 - garde 0.23.0.** [Documentation](https://docs.rs/garde/0.23.0/garde/), [manifest](https://github.com/jprochazk/garde/blob/v0.23.0/garde/Cargo.toml), [workspace metadata](https://github.com/jprochazk/garde/blob/v0.23.0/Cargo.toml), [derive field checks](https://github.com/jprochazk/garde/blob/v0.23.0/garde_derive/src/check.rs), [validation wrappers](https://github.com/jprochazk/garde/blob/v0.23.0/garde/src/validate.rs), [range rule](https://github.com/jprochazk/garde/blob/v0.23.0/garde/src/rules/range.rs) and [error storage](https://github.com/jprochazk/garde/blob/v0.23.0/garde/src/error.rs). Selected source inspection, no runtime or allocation benchmark.
- **S67 - validator 0.21.0.** [Released API documentation](https://docs.rs/validator/0.21.0/validator/) and [error types](https://docs.rs/validator/0.21.0/src/validator/types.rs.html). Current latest resolved to 0.21.0 during research; the README's older installation example is not a release pin. Re-pin published manifest/checksum before adoption.
- **S68 - zod-rs 1.1.1 suitability evidence.** [Published metadata](https://docs.rs/crate/zod-rs/1.1.1), [release VCS metadata](https://docs.rs/crate/zod-rs/latest/source/.cargo_vcs_info.json) observed as 1.1.1, and [reported release source](https://github.com/maulanasdqn/zod-rs/tree/7dc5915c5f915a37d933b542cd7b2f558f723630). Pinned files: [core manifest](https://github.com/maulanasdqn/zod-rs/blob/7dc5915c5f915a37d933b542cd7b2f558f723630/zod-rs/Cargo.toml), [number schema](https://github.com/maulanasdqn/zod-rs/blob/7dc5915c5f915a37d933b542cd7b2f558f723630/zod-rs/src/schema/number.rs), [object schema](https://github.com/maulanasdqn/zod-rs/blob/7dc5915c5f915a37d933b542cd7b2f558f723630/zod-rs/src/schema/object.rs), [schema trait](https://github.com/maulanasdqn/zod-rs/blob/7dc5915c5f915a37d933b542cd7b2f558f723630/zod-rs/src/schema/mod.rs), [derive implementation](https://github.com/maulanasdqn/zod-rs/blob/7dc5915c5f915a37d933b542cd7b2f558f723630/zod-rs-macros/src/lib.rs) and [workspace license metadata](https://github.com/maulanasdqn/zod-rs/blob/7dc5915c5f915a37d933b542cd7b2f558f723630/Cargo.toml). Homepage/README claims were checked against these sources; no claim of a complete crate audit.
- **S69 - Distinct zod 0.1.0.** [Purpose and production warning](https://docs.rs/zod/0.1.0/zod/), [published manifest](https://docs.rs/crate/zod/0.1.0/source/Cargo.toml.orig) and [project identity](https://github.com/nicolaiunrein/zod). TypeScript interop/code generation; unrelated to the zod-rs implementation above.
- **S70 - RustSec direct-name inventory.** [Advisory database at inspected tree commit](https://github.com/RustSec/advisory-db/tree/40f5be6fb12ed93fc591bf4ab23b7d793b3f2239). Complete non-truncated tree inventory checked for the seven exact crate directories named in section 18.5; no resolved dependency graph or full vulnerability audit was performed.

- **S71 - Windows bindings and SCM wrappers.** [windows 0.62.2 release-associated manifest](https://github.com/microsoft/windows-rs/blob/32c3144490c016fe496a0aed769bce60987a2e9d/crates/libs/windows/Cargo.toml), [windows-sys 0.61.2 docs](https://docs.rs/windows-sys/0.61.2/windows_sys/), [Mullvad 0.8.1 manifest](https://github.com/mullvad/windows-service-rs/blob/aab40570b50c05b8e6f3c375171727e666ee42a0/Cargo.toml), [its callback/status implementation](https://github.com/mullvad/windows-service-rs/blob/aab40570b50c05b8e6f3c375171727e666ee42a0/src/service_control_handler.rs), [Microsoft plural release-associated source](https://github.com/microsoft/windows-rs/blob/a57cc321bfdbac6bb98c488ba49f399da8fcb98a/crates/libs/services/src/lib.rs), [focused crate guidance](https://github.com/microsoft/windows-rs/blob/2b5f63797a464bbe571b444b1f19dbd26d98c228/docs/readme.md). Published package and repository-main evidence are kept separate; exact archive parity remains an admission gate.
- **S72 - Windows resource ownership.** [Standard-library Windows I/O](https://doc.rust-lang.org/stable/std/os/windows/io/index.html), [OwnedHandle](https://doc.rust-lang.org/stable/std/os/windows/io/struct.OwnedHandle.html). Correct destructor family, validity and borrowing matter beyond a raw handle's integer representation.
- **S73 - Runtime and bounded collections.** [Tokio 1.54.1 manifest](https://github.com/tokio-rs/tokio/blob/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8/tokio/Cargo.toml), [Builder](https://docs.rs/tokio/1.54.1/tokio/runtime/struct.Builder.html), [Handle driver requirements](https://docs.rs/tokio/1.54.1/tokio/runtime/struct.Handle.html#method.block_on), [Runtime ownership/shutdown](https://docs.rs/tokio/1.54.1/tokio/runtime/struct.Runtime.html), [absolute timeout](https://docs.rs/tokio/1.54.1/tokio/time/fn.timeout_at.html) and its [pinned poll order](https://github.com/tokio-rs/tokio/blob/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8/tokio/src/time/timeout.rs#L205-L238), [spawn_blocking](https://docs.rs/tokio/1.54.1/tokio/task/fn.spawn_blocking.html), [timeout behavior](https://docs.rs/tokio/1.54.1/tokio/time/fn.timeout.html), [runtime suitability guidance](https://tokio.rs/tokio/tutorial), [timers](https://docs.rs/tokio/1.54.1/tokio/time/fn.sleep.html), [tokio-util 0.7.20 cancellation](https://docs.rs/tokio-util/0.7.20/tokio_util/sync/struct.CancellationToken.html), [arrayvec 0.7.8](https://docs.rs/arrayvec/0.7.8/arrayvec/struct.ArrayVec.html), [smallvec 1.16.4](https://docs.rs/smallvec/1.16.4/smallvec/), [bytes 1.12.1](https://docs.rs/bytes/1.12.1/bytes/), [zerocopy 0.8.63](https://docs.rs/zerocopy/0.8.63/zerocopy/).
- **S74 - Typed errors and diagnostics.** [thiserror 2.0.21](https://docs.rs/thiserror/2.0.21/thiserror/), [tracing 0.1.44](https://docs.rs/tracing/0.1.44/tracing/), [instrument attributes](https://docs.rs/tracing/0.1.44/tracing/attr.instrument.html), [tracing-subscriber 0.3.23](https://docs.rs/tracing-subscriber/0.3.23/tracing_subscriber/). Generated formatting and automatic instrumentation require explicit redaction.
- **S75 - Rustls candidate and configuration.** [0.23.46 manifest](https://github.com/rustls/rustls/blob/v/0.23.46/rustls/Cargo.toml), [ClientConfig](https://github.com/rustls/rustls/blob/v/0.23.46/rustls/src/client/client_conn.rs), [time provider](https://github.com/rustls/rustls/blob/v/0.23.46/rustls/src/time_provider.rs), [exporter implementation](https://github.com/rustls/rustls/blob/v/0.23.46/rustls/src/conn.rs), [tokio-rustls 0.26.6 manifest](https://github.com/rustls/tokio-rustls/blob/8aebb7c9556ea8024c1b974b84a4a6f2e306889a/Cargo.toml), [synchronous Rustls stream](https://docs.rs/rustls/0.23.46/rustls/struct.StreamOwned.html), [synchronous certificate-verifier interface](https://docs.rs/rustls/0.23.46/rustls/client/danger/trait.ServerCertVerifier.html), [async TLS buffering contract](https://docs.rs/tokio-rustls/0.26.6/tokio_rustls/). Explicit provider, features, protocol versions and verification/session behavior require separate qualification.
- **S76 - Native crypto license gate.** [aws-lc-rs 1.18.2 manifest](https://github.com/aws/aws-lc-rs/blob/v1.18.2/aws-lc-rs/Cargo.toml), [aws-lc-sys manifest](https://github.com/aws/aws-lc-rs/blob/v1.18.2/aws-lc-sys/Cargo.toml), [bundled license](https://github.com/aws/aws-lc-rs/blob/v1.18.2/aws-lc-sys/LICENSE), [ring 0.17.14 associated manifest](https://github.com/briansmith/ring/blob/2723abbca9e83347d82b056d5b239c6604f786df/Cargo.toml), [ring VCS metadata](https://docs.rs/crate/ring/0.17.14/source/.cargo_vcs_info.json), [Apache's GPL compatibility explanation](https://www.apache.org/licenses/GPL-compatibility.html), [GNU license compatibility](https://www.gnu.org/licenses/license-compatibility.en.html). This records a combination/admission concern, not clearance of a final distribution.
- **S77 - CNG provider candidate.** [rustls-cng-crypto 0.1.2 release](https://docs.rs/crate/rustls-cng-crypto/0.1.2), [API](https://docs.rs/rustls-cng-crypto/latest/rustls_cng_crypto/), [inspected manifest](https://github.com/tofay/rustls-cng-crypto/blob/955b52e27ac76041e04459122ab4652875ab39a8/Cargo.toml), [provider and lifetime code](https://github.com/tofay/rustls-cng-crypto/blob/955b52e27ac76041e04459122ab4652875ab39a8/src/lib.rs), [algorithm handles](https://github.com/tofay/rustls-cng-crypto/blob/955b52e27ac76041e04459122ab4652875ab39a8/src/alg.rs), [distinct rustls-cng purpose](https://docs.rs/rustls-cng/latest/rustls_cng/). Source/package parity and full graph remain unresolved.
- **S78 - Schannel feasibility.** [TLS versions](https://learn.microsoft.com/en-us/windows/win32/secauthn/protocols-in-tls-ssl--schannel-ssp-), [SCH_CREDENTIALS](https://learn.microsoft.com/en-us/windows/win32/api/schannel/ns-schannel-sch_credentials), [SetContextAttributes](https://learn.microsoft.com/en-us/windows/win32/api/sspi/nf-sspi-setcontextattributesa), [QueryContextAttributes exporter](https://learn.microsoft.com/en-us/windows/win32/secauthn/querycontextattributes--schannel), [keying material info](https://learn.microsoft.com/en-us/windows/win32/api/schannel/ns-schannel-secpkgcontext_keyingmaterialinfo), [inspected Rust stream wrapper](https://github.com/steffengy/schannel-rs/blob/91c925d987e6b1180bfb21fb29959ab3677adc8a/src/tls_stream.rs), [Schannel registry-policy scope](https://learn.microsoft.com/en-us/windows-server/security/tls/tls-registry-settings). TLS 1.3/NTS exporter compatibility is a test gate, not established by API availability.
- **S79 - SymCrypt alternative.** [rustls-symcrypt 0.2.3](https://docs.rs/rustls-symcrypt/0.2.3/rustls_symcrypt/), [release-associated manifest](https://github.com/microsoft/rustls-symcrypt/blob/9f904b08338015d5dea6559857138f9edd78be0e/rustls-symcrypt/Cargo.toml), [symcrypt 0.5.1 native prerequisites](https://docs.rs/symcrypt/0.5.1/symcrypt/), [native 103.4.2 license](https://github.com/microsoft/SymCrypt/blob/171f6973dab9b76f0dc61d966d3e977021325bc1/LICENSE). Exact native binary provenance/ABI/deployment is not qualified.
- **S80 - Platform verification versus root loading.** [Platform-verifier 0.7.1 Windows source](https://github.com/rustls/rustls-platform-verifier/blob/252e25161a91af476cbea620e29d277592d27ec7/rustls-platform-verifier/src/verification/windows.rs), [manifest](https://github.com/rustls/rustls-platform-verifier/blob/252e25161a91af476cbea620e29d277592d27ec7/rustls-platform-verifier/Cargo.toml), [rustls-native-certs 0.8.5](https://docs.rs/rustls-native-certs/0.8.5/rustls_native_certs/). A root snapshot does not reproduce native chain policy.
- **S81 - Windows certificate-chain time and context.** [CertGetCertificateChain](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain). Supplied validation time does not change every root/trust-list/revocation check; default engine context and current-time CRL validity are material.
- **S82 - NTS AES-SIV candidate.** [aes-siv 0.8.0 and security caveat](https://docs.rs/aes-siv/0.8.0/aes_siv/), [tagged manifest](https://github.com/RustCrypto/AEADs/blob/aes-siv-v0.8.0/aes-siv/Cargo.toml), [SIV API](https://github.com/RustCrypto/AEADs/blob/aes-siv-v0.8.0/aes-siv/src/siv.rs), [ntpd-rs stable integration](https://github.com/pendulum-project/ntpd-rs/blob/v1.9.0/ntp-proto/src/packet/crypto.rs); RFC 8915 is S20.
- **S83 - Entropy and secret handling.** [getrandom 0.4.3](https://docs.rs/getrandom/0.4.3/getrandom/), [tagged manifest](https://github.com/rust-random/getrandom/blob/v0.4.3/Cargo.toml), [zeroize 1.9.1](https://docs.rs/zeroize/1.9.1/zeroize/), [secrecy 0.10.3](https://docs.rs/secrecy/0.10.3/secrecy/), [secrecy associated manifest](https://github.com/iqlusioninc/crates/blob/70eaa76ea3f4bacd67f3027c4a52948485a67d32/secrecy/Cargo.toml). Zeroing/redacted wrappers do not guarantee protected memory or eliminate every copy.
- **S84 - ntpd-rs reference scope.** [Stable 1.9.0 workspace](https://github.com/pendulum-project/ntpd-rs/blob/46ec9bb4d5b6cb24f814f5543d85b9138afb4cba/Cargo.toml), [ntp-proto manifest](https://github.com/pendulum-project/ntpd-rs/blob/46ec9bb4d5b6cb24f814f5543d85b9138afb4cba/ntp-proto/Cargo.toml), [API stability warning](https://github.com/pendulum-project/ntpd-rs/blob/46ec9bb4d5b6cb24f814f5543d85b9138afb4cba/ntp-proto/src/lib.rs). Reference/interoperability value does not establish Windows or whole-graph suitability.
- **S85 - Property, fuzz and interpreter tools.** [proptest 1.12.0](https://docs.rs/proptest/1.12.0/proptest/), [cargo-fuzz 0.13.2](https://docs.rs/crate/cargo-fuzz/0.13.2), [official Windows fuzzing guide](https://rust-fuzz.github.io/book/cargo-fuzz/windows.html), [Windows setup](https://rust-fuzz.github.io/book/cargo-fuzz/windows/setup.html), [Miri limitations](https://github.com/rust-lang/miri/blob/master/README.md), [trybuild 1.0.122](https://docs.rs/trybuild/1.0.122/trybuild/).
- **S86 - Conditional model/proof tool selection.** [Loom 0.7.2](https://docs.rs/loom/0.7.2/loom/), [Shuttle 0.9.8](https://docs.rs/shuttle/0.9.8/shuttle/), [Kani setup](https://github.com/model-checking/kani/blob/main/docs/src/install-guide.md), [bounded loop reasoning](https://model-checking.github.io/kani/tutorial-loop-unwinding.html). Scope and instrumented/model assumptions must accompany results; mathematical proof acceptance is mandatory under §20.1.1.
- **S87 - Coverage, mutation and test execution.** [cargo-llvm-cov support matrix](https://github.com/taiki-e/cargo-llvm-cov), [0.9.1 package](https://docs.rs/cargo-llvm-cov/0.9.1/cargo_llvm_cov/), [cargo-mutants 27.1.0](https://docs.rs/crate/cargo-mutants/27.1.0), [mutation changelog](https://mutants.rs/changelog.html), [nextest Windows guidance](https://nexte.st/docs/installation/windows/), [test groups](https://github.com/nextest-rs/nextest/blob/main/site/src/docs/configuration/test-groups.md). No Defender-exclusion workaround is adopted.
- **S88 - Dependency review and binary inventory.** [cargo-deny 0.20.2](https://docs.rs/cargo-deny/0.20.2/cargo_deny/), [policy documentation](https://embarkstudios.github.io/cargo-deny/), [cargo-vet book](https://mozilla.github.io/cargo-vet/), [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable), [0.7.7 release history](https://github.com/rust-secure-code/cargo-auditable/releases). Embedded Rust metadata is not a complete native/build inventory.
- **S89 - Native service and secret facilities.** [Service security/access rights](https://learn.microsoft.com/en-us/windows/win32/services/service-security-and-access-rights), [service SID](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_sid_info), [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata), [DPAPI-NG descriptor](https://learn.microsoft.com/en-us/windows/win32/api/ncryptprotect/nf-ncryptprotect-ncryptcreateprotectiondescriptor), [BCryptGenRandom](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptgenrandom).
- **S90 - Windows diagnostics and accessible controls.** [Modern Event Log](https://learn.microsoft.com/en-us/windows/win32/wes/windows-event-log), [tracelogging 1.2.4](https://docs.rs/tracelogging/1.2.4/tracelogging/), [Microsoft TraceLogging](https://github.com/microsoft/tracelogging), [UI Automation control support](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-controlsupport), [providers](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-providersoverview). ETW and durable channel policy are distinct.
- **S91 - Firewall and Windows application policy.** [Windows Firewall rules](https://learn.microsoft.com/en-us/windows/security/operating-system-security/network-security/windows-firewall/configure), [Smart App Control signing](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/code-signing-for-smart-app-control), [app testing](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/test-your-app-with-smart-app-control), [SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation), [application/driver control](https://learn.microsoft.com/en-us/windows/security/book/application-security-application-and-driver-control). Actual policy enforcement is a Windows release gate.
- **S92 - Installer authoring-tool gate.** [WiX maintenance fee](https://docs.firegiant.com/wix/osmf/), [current release notes](https://docs.firegiant.com/wix/whatsnew/releasenotes/). Research observed WiX 7.0.1 security release dated 26 October 2026; exact EULA/eligibility and artifact admission remain unresolved.
- **S93 - Scoped advisory records.** [Rustls 2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285.html), [2026-0346](https://rustsec.org/advisories/RUSTSEC-2026-0346.html), [2026-0347](https://rustsec.org/advisories/RUSTSEC-2026-0347.html), [2026-0348](https://rustsec.org/advisories/RUSTSEC-2026-0348.html), [2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349.html), [Tokio 2026-0384](https://rustsec.org/advisories/RUSTSEC-2026-0384.html), [bytes 2026-0007](https://rustsec.org/advisories/RUSTSEC-2026-0007.html), [tracing 2023-0078](https://rustsec.org/advisories/RUSTSEC-2023-0078.html), [tracing-subscriber 2025-0055](https://rustsec.org/advisories/RUSTSEC-2025-0055.html), [withdrawn ring report](https://rustsec.org/advisories/RUSTSEC-2025-0007.html), [historical tokio-rustls record](https://rustsec.org/advisories/RUSTSEC-2020-0019.html). Raw records were checked at S70's pinned commit, not through a resolved product graph.

- **S94 - 29 October 2026 dependency refresh.** [Serde registry metadata](https://crates.io/api/v1/crates/serde/1.0.229), [Tokio registry metadata](https://crates.io/api/v1/crates/tokio/1.54.1), [Windows 0.62.2 dependency requirements](https://crates.io/api/v1/crates/windows/0.62.2/dependencies), [AWS wrapper 1.19.0 manifest](https://docs.rs/crate/aws-lc-rs/1.19.0/source/Cargo.toml), [AWS native 0.47.0 manifest](https://docs.rs/crate/aws-lc-sys/0.47.0/source/Cargo.toml), [Schannel 0.1.30 source](https://docs.rs/crate/schannel/0.1.30/source/). Refreshed published archives matched registry SHA-256: `aws-lc-rs` = `048006790404103c488e6c5616b3e7e702a71292aadda08e8f7698a9e0d2eb53`, `aws-lc-sys` = `8bfbe32ac36b3c428696ce315464181bc4029d689fd58e3f2a4e58c252242f52`, `schannel` = `9cb23c424d8ee841bb4d813677ca237e2a610067d594fec130f87d6093495ab5`. This is metadata/source inspection, with no crate execution, resolved graph or native qualification.

- **S95 - Dynamic-code restrictions.** [PROCESS_MITIGATION_DYNAMIC_CODE_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_dynamic_code_policy). Enforcement, thread opt-out and remote-downgrade semantics.
- **S96 - Runtime CFG policy.** [PROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_control_flow_guard_policy). Immutable base-CFG state and separately enabled Strict CFG.
- **S97 - Hardware shadow-stack policy.** [PROCESS_MITIGATION_USER_SHADOW_STACK_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_user_shadow_stack_policy). Initial activation limits, compatibility/strict modes and audit state.
- **S98 - Executable-image loading policy.** [PROCESS_MITIGATION_IMAGE_LOAD_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_image_load_policy). Remote/low-integrity images and System32 search preference.
- **S99 - Strict handle policy.** [PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_strict_handle_check_policy). Matching setter bits, permanence and Application Verifier exception.
- **S100 - Effective-policy query.** [GetProcessMitigationPolicy](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocessmitigationpolicy). Query access, result and error handling.
- **S101 - Parent-controlled process attributes.** [UpdateProcThreadAttribute](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute). Creation attributes do not establish a product-controlled SCM launch path.
- **S102 - Exploit Protection behavior and compatibility.** [Microsoft Exploit protection reference](https://learn.microsoft.com/en-us/defender-endpoint/exploit-protection-reference). Per-image setting scope, audit availability, Strict CFG resource-only exception, Win32k and child-process compatibility.
- **S103 - Windows Installer DLL hosting.** [Dynamic-Link Libraries](https://learn.microsoft.com/en-us/windows/win32/msi/dynamic-link-libraries). Distinguish DLL custom actions from standalone product helpers.
- **S104 - App-specific mitigation configuration.** [Set-ProcessMitigation](https://learn.microsoft.com/en-us/powershell/module/processmitigations/set-processmitigation). Documented child-process setting is a research input, not proof of lifecycle-safe service enforcement.

- **S105 - Diagnostic filtering and reload.** [tracing-subscriber 0.3.23 per-layer/global filtering](https://docs.rs/tracing-subscriber/0.3.23/tracing_subscriber/layer/index.html), [filter reload](https://docs.rs/tracing-subscriber/0.3.23/tracing_subscriber/reload/index.html), and [tracing 0.1.44 compile-time filters](https://docs.rs/crate/tracing/0.1.44/source/src/level_filters.rs). Runtime changes cannot restore removed instrumentation; optional filters must preserve required-event routing. These APIs provide no product authorization, secret policy or delivery guarantee.

- **S106 - Native client-token capture and fatal reversion.** Microsoft [ImpersonateNamedPipeClient](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient), [RevertToSelf](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-reverttoself), [OpenThreadToken](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-openthreadtoken) and [CheckTokenMembership](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-checktokenmembership). Thread/message context, explicit effective-token semantics and checked reversion require a qualified adapter.
- **S107 - Pipe instances and service-identity limits.** Microsoft [CreateNamedPipe](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createnamedpipea), [QueryServiceStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-queryservicestatusex), and [named-pipe IPC security guidance](https://learn.microsoft.com/en-us/aspnet/core/grpc/interprocess-namedpipes?view=aspnetcore-10.0). The latter's .NET/TLS examples are not selected architecture; its Windows instance/owner-SID limitations inform the existing peer-proof gate.
- **S108 - Inspected Rust pipe wrappers.** Tokio 1.54.1 [named-pipe source](https://github.com/tokio-rs/tokio/blob/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8/tokio/src/net/windows/named_pipe.rs) and [manifest](https://github.com/tokio-rs/tokio/blob/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8/tokio/Cargo.toml), commit `b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8`; Mio 1.2.0 [pipe destructor](https://github.com/tokio-rs/mio/blob/ce39a6be2cc739165daaeb10cce609b9b77242ac/src/sys/windows/named_pipe.rs), commit `ce39a6be2cc739165daaeb10cce609b9b77242ac`. These pins establish inspected behavior, not a resolved/admitted product dependency graph.
- **S109 - Partial I/O and cancellation semantics.** Tokio 1.54.1 pinned [AsyncReadExt](https://github.com/tokio-rs/tokio/blob/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8/tokio/src/io/util/async_read_ext.rs) and [AsyncWriteExt](https://github.com/tokio-rs/tokio/blob/b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8/tokio/src/io/util/async_write_ext.rs); Microsoft [CancelIoEx](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelioex), [ConnectNamedPipe](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-connectnamedpipe) and [ReadFile](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-readfile). Preserve actual progress/completion and owned storage.
- **S110 - Maintained listener-ownership example.** Microsoft [Kestrel named-pipe security considerations](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/servers/kestrel/security-considerations?view=aspnetcore-10.0) and .NET 10.0.0 [listener source](https://github.com/dotnet/aspnetcore/blob/7387de91234d3ef751fa50b3d1bfede4130213ff/src/Servers/Kestrel/Transport.NamedPipes/src/Internal/NamedPipeConnectionListener.cs), commit `7387de91234d3ef751fa50b3d1bfede4130213ff`. Initial acquisition and keeping an owned pending instance are separate requirements; NevroTick must qualify its own exception/recovery paths.
- **S111 - Historical privileged-pipe fixes.** OpenVPN upstream [remote-client rejection fix](https://github.com/OpenVPN/openvpn/commit/a95e665041466ec7d4ca6dbf89d22c7950e9ef26), [pre-read message-size fix](https://github.com/OpenVPN/openvpn/commit/9b2693feff9c49b9485cf94797c1c3502259dbe1), and [vendor advisory](https://openvpn.net/security-advisory/ovpnx-vulnerability-cve-2024-27903-cve-2024-27459-cve-2024-24974/). Historical examples justify hostile authorized-client and reached remote-boundary tests; they do not characterize current NevroTick code or admit upstream code.
- **S112 - Windows x64 optimization scope.** [Cargo profile controls](https://doc.rust-lang.org/cargo/reference/profiles.html), [optimized builds of rustc itself](https://rustc-dev-guide.rust-lang.org/building/optimized-build.html), [open unstable Windows dylib ThinLTO issue #109114](https://github.com/rust-lang/rust/issues/109114), and [Rust 1.99.1 Windows x64 target source](https://github.com/rust-lang/rust/blob/1.99.1/compiler/rustc_target/src/spec/targets/x86_64_pc_windows_msvc.rs). Checked 29 October 2026; selected application settings establish no measured improvement or native/release qualification. Additional PGO, format and toolchain sources are recorded in development hardening section 14, C26–C29.

- **S113 - TLS cipher preference and AES dispatch, checked 30 October 2026.** [RFC 8446 §9.1](https://www.rfc-editor.org/rfc/rfc8446.html#section-9.1), pinned [Rustls 0.23.46 CryptoProvider](https://github.com/rustls/rustls/blob/f04804fa13341a9b1dc02b5d1dd8a746f2c4b7fb/rustls/src/crypto/mod.rs), and [RustCrypto aes 0.9.0 backend documentation](https://docs.rs/aes/0.9.0/aes/#supported-backends). The latter illustrates runtime detection and software fallback in the prospective AES-SIV graph; it proves neither CNG dispatch nor the final resolved package version. Context7 returned newer Rustls main APIs; the pinned source controls the 0.23 configuration.

- **S114 - Clock effects, adjustment modes and startup epochs, checked 30 October 2026.** Microsoft [SetSystemTime](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtime), [SetSystemTimeAdjustmentPrecise](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtimeadjustmentprecise), [GetSystemTimeAdjustmentPrecise](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtimeadjustmentprecise) and [Fast Startup](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/distinguishing-fast-startup-from-wake-from-hibernation). Journal/effect atomicity limitations are a design inference from separate interfaces, not an observed NevroTick failure.
- **S115 - Object ownership and owner rights.** Microsoft [owner of a new object](https://learn.microsoft.com/en-us/windows/win32/secauthz/owner-of-a-new-object) and [security identifiers, including OWNER RIGHTS](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/understand-security-identifiers). Actual service-token, owner and descriptor behavior remains native qualification.
- **S116 - Authentication lifetime.** [RFC 8915 §8.2](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.2), [§8.5](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.5) and [RFC 8446 §4.6.1](https://www.rfc-editor.org/rfc/rfc8446.html#section-4.6.1). These distinguish cookie-key compromise, original certificate expiry and cumulative resumed authentication age.
- **S117 - Chrony lifecycle comparison.** [Chrony 4.9 ntsrefresh](https://chrony-project.org/doc/4.9/chrony.conf.html#ntsrefresh), [pinned configuration source](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/conf.c#L264) and [unreachable-source FAQ](https://chrony-project.org/faq.html#_an_unreachable_source_is_selected). Reference defaults and retained predictors do not choose NevroTick lifetime or fresh-vote policy.
- **S118 - Mutation generation limits, cargo-mutants 27.1.0.** Pinned [excluded functions](https://github.com/sourcefrog/cargo-mutants/blob/v27.1.0/book/src/mutants.md#functions-that-are-excluded-from-mutation), [macros](https://github.com/sourcefrog/cargo-mutants/blob/v27.1.0/book/src/macros.md) and [limitations](https://github.com/sourcefrog/cargo-mutants/blob/v27.1.0/book/src/limitations.md). Enumeration completeness is separate from function/guard coverage.
- **S119 - Signing-policy dependencies.** Microsoft [Authenticode timestamps](https://learn.microsoft.com/en-us/windows/win32/seccrypto/time-stamping-authenticode-signatures) and [WINTRUST_DATA](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/ns-wintrust-wintrust_data), [GnuPG gpgv](https://www.gnupg.org/documentation/manuals/gnupg/gpgv.html) and [SignPath Foundation terms](https://signpath.org/terms.html). Profile-specific key policy, retrieval and project identity need implementation evidence.
- **S120 - Queued SCM recovery.** Microsoft [ChangeServiceConfig2W](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-changeserviceconfig2w). Disabling and later re-enabling services needs transactional ownership-aware qualification, not a stopped-state assumption.

- **S121 - Chrony fuzzing support, checked 30 October 2026.** [chrony-fuzz](https://gitlab.com/chrony/chrony-fuzz), revision `904a8789164ac294ab7e85523792ed906a7b5a57`, [README](https://gitlab.com/chrony/chrony-fuzz/-/blob/904a8789164ac294ab7e85523792ed906a7b5a57/README.adoc), invasive protocol/crypto patches and source preparation. The [tool reference](../.agents/skills/testing/references/chrony-upstream-tools.md) records full-tuple pinning, rights/framing/reset/resource gates and the distinction between reachability and production semantics. Source inspection is not execution or tool admission.

- **S122 - NTPsec mechanism comparison, checked 30 October 2026.** Revision `097ea276d9e1b860aac548830a8bc03f1ceb6889`: [packet/filter/polling paths](https://github.com/ntpsec/ntpsec/blob/097ea276d9e1b860aac548830a8bc03f1ceb6889/ntpd/ntp_proto.c), [loop-filter transitions](https://github.com/ntpsec/ntpsec/blob/097ea276d9e1b860aac548830a8bc03f1ceb6889/ntpd/ntp_loopfilter.c), [NTS client](https://github.com/ntpsec/ntpsec/blob/097ea276d9e1b860aac548830a8bc03f1ceb6889/ntpd/nts_client.c), [extension tests](https://github.com/ntpsec/ntpsec/blob/097ea276d9e1b860aac548830a8bc03f1ceb6889/tests/ntpd/nts_extens.c) and [file-specific licensing](https://github.com/ntpsec/ntpsec/blob/097ea276d9e1b860aac548830a8bc03f1ceb6889/docs/copyright.adoc). The [assessment](../tasks/s0.1-protocol-comparison.md#chrony-and-ntpsec-mechanism-assessment) distinguishes reusable invariants from buffer/state/tuning choices; no source, dependency graph or execution is admitted by inspection.

- **S123 - Protected CNG/TPM key and memory boundaries, checked 2 November 2026.** Microsoft [NCryptCreatePersistedKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptcreatepersistedkey), [NCryptOpenKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptopenkey), [key storage properties](https://learn.microsoft.com/en-us/windows/win32/seccng/key-storage-property-identifiers), [NCryptDecrypt](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptdecrypt), [NCryptSignHash](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptsignhash), [VBS example](https://techcommunity.microsoft.com/blog/windows-itpro-blog/advancing-key-protection-in-windows-using-vbs/4050988), [TPM provider boundary](https://learn.microsoft.com/en-us/windows/security/hardware-security/tpm/how-windows-uses-the-tpm) and [VirtualLock](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtuallock). REQUIRE/PREFER, provider versus key evidence and caller-memory boundaries do not establish application qualification; the VBS-flag documentation retains a prerelease notice.
- **S124 - Application VBS enclaves, separate from CNG root protection, checked 2 November 2026.** Microsoft [overview](https://learn.microsoft.com/en-us/windows/win32/trusted-execution/vbs-enclaves), [development guide](https://learn.microsoft.com/en-us/windows/win32/trusted-execution/vbs-enclaves-dev-guide) and [pinned tooling README](https://github.com/microsoft/VbsEnclaveTooling/blob/ec3ea90ddac245da7c96112dea0e27ee1a78f986/README.md). The selected path owns its OS/SDK/ABI/import/signing/debug/strict-memory requirements; the general enclave floor is not the CNG VBS-key feature floor. CFG is required for enclave DLLs; exact hardened-host compatibility remains unqualified.

- **S125 - Leap knowledge and Windows ownership, checked 4 November 2026.** [NV-LP-001 source map](plans/leap-second-policy.md#8-sources-and-inspection-pins) pins RFC/erratum, IERS/BIPM/IANA, Chrony/NTPsec/ntpd-rs and official Microsoft evidence. §10.5 selects the project policy; source inspection is not Windows qualification and does not change the adopted upstream-code pin.

- **S126 - Local address-family and destination-route evidence, checked 5 November 2026.** Microsoft [GetAdaptersAddresses](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getadaptersaddresses), [adapter flags/status](https://learn.microsoft.com/en-us/windows/win32/api/iptypes/ns-iptypes-ip_adapter_addresses_lh), [unicast address state](https://learn.microsoft.com/en-us/windows/win32/api/iptypes/ns-iptypes-ip_adapter_unicast_address_lh) and [GetBestRoute2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getbestroute2). Enablement is per adapter; enumeration can include duplicate addresses; a route query is local evidence. Adapter enumeration is synchronous. The existing [network reconciliation](plans/windows11-integration.md#exclusive-loopback-endpoints-and-reconciled-network-changes) and [connectivity-hint limits](plans/windows11-integration-follow-up.md#native-ip-helper-hints-may-satisfy-a-narrower-cost-requirement) retain their callback, generation and destination-specific qualification requirements.

- **S127 - Alternative-address connection progress, checked 5 November 2026.** [RFC 8305 §§3–5](https://www.rfc-editor.org/rfc/rfc8305.html#section-3) describes resolution, address ordering and staggered connection attempts; [§9](https://www.rfc-editor.org/rfc/rfc8305.html#section-9) limits what initial connection success establishes. Apply with RFC 8915's negotiated endpoint and retry requirements in S20. The required bounded NTP/NTS progress contract is NevroTick's adaptation; no complete Happy Eyeballs implementation, timing constant or Windows behavior is qualified by these sources.

- **S128 - Explicit outgoing interface selection, checked 5 November 2026.** Microsoft [IPPROTO_IP options](https://learn.microsoft.com/en-us/windows/win32/winsock/ipproto-ip-socket-options) and [IPPROTO_IPV6 options](https://learn.microsoft.com/en-us/windows/win32/winsock/ipproto-ipv6-socket-options) specify `IP_UNICAST_IF` and `IPV6_UNICAST_IF`. Their input indices use network and host byte order respectively; these are outgoing-socket controls, not control over another process's onward connection. Native binding, actual route/source and receive provenance still require qualification.

- **S129 - SOCKS relay and authentication semantics, checked 5 November 2026.** [RFC 1928 §§4–7](https://www.rfc-editor.org/rfc/rfc1928.html#section-4) defines typed IPv4/domain/IPv6 destinations, command/address failures, UDP relay/control lifetime and fragmentation. Its domain form has no separate requested-family field. [RFC 1929 §3](https://www.rfc-editor.org/rfc/rfc1929.html#section-3) documents cleartext username/password transport. The limited proposed NevroTick profile is not a claim that every SOCKS server relays UDP or that all RFC authentication methods are implemented.

- **S130 - HTTP proxy transport distinction, checked 5 November 2026.** [RFC 9110 §9.3.6](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.6) describes CONNECT tunnelling; [RFC 9298](https://www.rfc-editor.org/rfc/rfc9298.html) separately specifies proxying UDP in HTTP. Browser HTTP-proxy configuration does not establish an NTP UDP path; no HTTP proxy dependency or CONNECT-UDP implementation is selected here.

- **S131 - Interactive proxy settings versus service context, checked 5 November 2026.** Microsoft [WinHttpGetIEProxyConfigForCurrentUser](https://learn.microsoft.com/en-us/windows/win32/api/winhttp/nf-winhttp-winhttpgetieproxyconfigforcurrentuser) describes current-user/current-connection settings and the service impersonation caveat. This is evidence against assuming the logged-in browser's settings or credentials apply to the engine, not a recommendation to impersonate a user or add WinHTTP to the time transport.

- **S132 - Windows component and publication snapshot, checked 5 November 2026.** [Microsoft focused-crate guidance](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/docs/readme.md); immutable crates.io-index entries for [windows-sys](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-sys), [windows-registry](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-registry), [windows-window](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-window), [windows-threading](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-threading), [windows-time](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-time), [windows-version](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-version), [windows-services](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-services) and [windows-reactor](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-reactor). Registry metadata proves the recorded publication/checksum/dependency declarations, not archive parity, runtime behavior or admission of a new product graph.

- **S133 - Focused wrapper contracts, checked 5 November 2026.** Microsoft [registry key ownership/read allocation](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/registry/src/key.rs), [registry access options](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/registry/src/open_options.rs), [window scope](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/window/readme.md), [window loop/lifetime](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/window/src/window.rs), [service status/control source](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/services/src/lib.rs), and official [GetMessageW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmessagew), [SetServiceStatus](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-setservicestatus) and [HandlerEx](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nc-winsvc-lphandler_function_ex) contracts. Source suitability findings are not reproduced vulnerabilities; qualify the selected release itself.

- **S134 - UI candidates and release limits, checked 5 November 2026.** [Reactor preview/runtime contract](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/reactor/readme.md), [runtime staging](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/reactor-setup/readme.md), [picker source contract](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/pickers/readme.md) and [picker registry entry containing only 0.0.0](https://github.com/rust-lang/crates.io-index/blob/12b557a3fe84361740ee09a3cac32bd447afd53d/wi/nd/windows-pickers). Recheck publication and exact package behavior at the consumer trigger; examples on main are not an available Cargo release or a NevroTick toolkit decision.

- **S135 - VBS binding-generation coverage, checked 5 November 2026.** [windows 0.62.2 release-associated cryptography projection](https://github.com/microsoft/windows-rs/blob/32c3144490c016fe496a0aed769bce60987a2e9d/crates/libs/windows/src/Windows/Win32/Security/Cryptography/mod.rs), [new ncrypt projection](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/windows/src/Windows/Win32/ncrypt/mod.rs) and [NCryptCreatePersistedKey flag semantics/prerelease notice](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptcreatepersistedkey). Symbol presence, target-build support and protection of the actual key are separate evidence.

- **S136 - Windows interop helper boundaries, checked 5 November 2026.** Microsoft [thread-pool guidance](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/threading/readme.md), [WinRT futures](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/future/readme.md), [time values](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/time/readme.md), [collections](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/collections/readme.md), [version queries](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/version/readme.md) and [private binding generation](https://github.com/microsoft/windows-rs/blob/276aec3bebe45c63d9d64ff18134ba6c7f7d279a/crates/libs/bindgen/readme.md). Each applies only at its selected boundary; none establishes portable-core proof, bounded production scheduling or native capability by itself.

- **S137 - Precise adjustment and privilege sample limits, checked 5 November 2026.** Microsoft [legacy setter](https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtimeadjustment), [precise setter/sample](https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtimeadjustmentprecise), [precise getter](https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtimeadjustmentprecise) and [AdjustTokenPrivileges](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-adjusttokenprivileges). Legacy units, sample QPC conversion/guard/restoration and documented privilege results have distinct scopes; no sample supplies a tested Windows production envelope.

- **S138 - Recovery observations and conditional bounds, checked 5 November 2026.** Microsoft [precise setter](https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtimeadjustmentprecise), [service status](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-setservicestatus), [failure actions](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_failure_actionsw) and [queued restart behavior](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-changeserviceconfig2w); [NIST stability analysis](https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication1065.pdf), [NIST tolerance intervals](https://www.itl.nist.gov/div898/handbook/prc/section2/prc264.htm) and [PNNL upper tolerance limits](https://vsp.pnnl.gov/help/vsample/Design_UTL_Non_Parametric.htm). API configuration, observed maxima and statistical population coverage do not establish an all-failures cleanup deadline. The residual calculation remains conditional on qualified rate, exposure and uncertainty assumptions.

- **S139 - UI execution-level semantics, checked 6 November 2026.** Microsoft [/MANIFESTUAC](https://learn.microsoft.com/en-us/cpp/build/reference/manifestuac-embeds-uac-information-in-manifest?view=msvc-170) documents inherited `asInvoker` permissions and explicit elevated launch. Existing native/package qualification must establish the effective token and actual unelevated launch; manifest configuration alone does not supply that evidence.

- **S140 - Exact service privilege/profile semantics, checked 9 November 2026.** Microsoft [privilege names and meanings](https://learn.microsoft.com/windows/win32/secauthz/privilege-constants), [complete token query](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-gettokeninformation), [local privilege-name resolution](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-lookupprivilegevaluew), [service required privileges](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_required_privileges_infow) and [write-restricted service behavior](https://techcommunity.microsoft.com/blog/askperf/ws2008-windows-service-hardening/372702). Architecture §4.1.1 selects NevroTick's role policy; source/API documentation does not establish actual installed-token or provider compatibility.

## Appendix B. Worksheet attribution and use

The companion applicability worksheet is adapted from **OWASP Application Security Verification Standard 5.0.0**, by the OWASP ASVS project and contributors, at the pinned source in S03. Its requirement summaries are shortened and its applicability, native mapping, ownership and planned-evidence columns are new analysis; they are not OWASP endorsement or official interpretations.

The adapted worksheet is provided under **Creative Commons Attribution-ShareAlike 4.0 International**, with the original source/license attribution retained. See [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) and S55. This documentation license does not determine the future software's license or change chrony's GPL obligations.

Read each summary with the exact requirement text and any level-specific language in the pinned source. Preserve the versioned IDs and the history and reasons for any rationale/classification correction when updating the worksheet. A completed future assessment must link actual implementation and evidence, record authorized exceptions, and reassess changed surfaces.

## Appendix C. Worksheet control labels and architecture cross-reference

The worksheet's `CTRL-*` labels are local planning shorthand, not implemented controls. This map joins those labels to the specification and acceptance catalog. A row's own planned-verification text remains necessary; a broad check ID does not imply that every clause detail has been executed or covered.

| Worksheet control family | Specification owner/sections | Planned acceptance checks |
| --- | --- | --- |
| CTRL-AUTH-ASSURANCE, CTRL-AUTHZ, CTRL-PRIV | Windows identities/authorization, sections 4-5; ASVS interpretations, section 13 | CHECK-1, 2, 3, 4 |
| CTRL-IPC, CTRL-SESSION | Local IPC, authority lifetime and revision rules, sections 5-6; account/token gaps, section 13 | CHECK-2, 3, 4, 14 |
| CTRL-CLOCK, CTRL-CONCURRENCY | Core decisions, generations, actual actuation and ownership, sections 6-11 | CHECK-5, 7, 8, 10, 11, 12, 13 |
| CTRL-NTS, CTRL-TLS, CTRL-CERT, CTRL-CRYPTO | Protocol/crypto provider, validation and recovery, sections 7-8, 13 and 18 | CHECK-6, 9, 17, 20; row-specific provider evidence |
| CTRL-KEYS, CTRL-DATA, CTRL-STATE | Secret/state lifecycle, sections 6, 8 and 12 | CHECK-9, 15, 17 |
| CTRL-INPUT, CTRL-SERIAL, CTRL-CONFIG | Boundary admission and strict versioned contracts, sections 5-7 and 12 | CHECK-3, 6, 8, 15 |
| CTRL-EGRESS | Configured destinations, DNS and authenticated endpoint delegation, sections 4 and 7 | CHECK-1, 6, 9, 17 |
| CTRL-FILE, CTRL-PATH, CTRL-FFI | Protected storage, loader paths and audited OS adapter, sections 3-4, 12 and 15 | CHECK-1, 15, 16, 20 |
| CTRL-LOG, CTRL-ERROR | Truthful diagnostics, fatal/recoverable faults and bounded recovery, sections 9-13 and 18 | CHECK-12, 14, 17; row-specific audit evidence |
| CTRL-UI, CTRL-UI-DATA | Status projections, stale snapshots, accessible operation and export, sections 6, 12 and 16 | CHECK-14, 17, 22 |
| CTRL-RESOURCE | Pre-allocation limits, pacing, bounded queues and resource budgets, sections 5, 7, 12 and 17 | CHECK-3, 6, 17, 21 |
| CTRL-SUPPLY, CTRL-RELEASE | Provenance/dependencies/build/signing/packaging, sections 18-19 | CHECK-18, 19, 20, 23, 24 |
| CTRL-DOC | Requirement/architecture/threat/evidence documentation, sections 1-3, 13-14 and 20-24 | CHECK-4, 24 |
| CTRL-SCOPE | Feature absence and role inventory; changes reopen proposed N/A rows, sections 1 and 13 | CHECK-4, 24 plus checks for any new surface |
| CTRL-DECISION and every CTRL-DECISION-* label | Explicit unresolved interpretation/deviation, sections 13 and 22; worksheet open-question field | CHECK-4, 24 and the row-specific planned verification; no pass until resolved and evidenced |

The full worksheet has twenty-seven Needs-decision rows and twelve additional conditional open questions, for thirty-nine rows with open questions. In particular, preserve the literal PKI wording of V12.3.5, the external-effect/unknown-acknowledgement distinction of V2.3.3, and finite-resource audit limitations. Do not treat native authorization, NTS AEAD, packet confidentiality, certificate validity and source agreement as interchangeable security properties.




