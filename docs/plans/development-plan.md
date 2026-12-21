# NevroTick development and acceptance plan

**Emergency handling follow-through — 3 December 2026:**
The [accepted reporting amendment](../nevrotick-owner-decisions.md#emergency-reporting-amendment--3-december-2026)
requires bounded emergency logs and user-visible GUI/native information under
[architecture §12.3.6](../windows-time-architecture.md#1236-emergency-reporting-and-user-notification).
The [emergency implementation plan](emergency-handling.md) and
[existing task routing](../../tasks/development-backlog.md#emergency-handling-follow-through--3-december-2026)
assign ER-W01–06 to W11-W08/W09, S3.3/S4, W11-W05/W10, S2.3 and Q/Engine.
Freeze the shared reporting contract first within that work; join each reached
producer to required recording, current GUI state and a native-notice disposition,
with useful recovery and explicit unknown/loss cases. These are existing-phase
V1 duties, not a new serial campaign or replacement for §7. Preserve the latest
S3.3 fixture metric-reader continuation, Core/Engine priority and all current holds.
UI-M0/D1–D3 remain scoped; unrelated rich notification features remain deferred.

**2 December 2026 owner amendment — operative V1 scope.** Ordinary NTS requires `W >= 2` and `A >= max(q, floor(W/2)+1)` over the complete fresh admitted pre-disagreement working operator population. Apply additionally requires `q <= W` and `W >= 2` against the current proposed set. Default q=3 permits unanimous 3/3, not 2/3; q=1/W=1 remains refused. Preserve saved q, unique-component/common-witness, freshness/current trust, separate physical UTC enclosure and broker authority. No automatic downgrade or removal of dissenters.

S2.2 remains initially in-memory; selective protected restoration is selected for V1 through existing S2.3, not a new S2.2 storage subsystem. Preserve original 48h full-authentication lifetime, 23–24h jittered renewal, 60s max trust grant and 30s bounded reassessment. Load inactive encrypted/authenticated purpose-specific NTS checkpoints only with exact committed generation/digest, proven upper bound on original elapsed age, current strict Windows trust/source/algorithm/destination/custody and cookie guards. Old grants, requests and pending work are not restored; use fresh requests and measurements. Unknown age requires fresh strict KE where permitted; RTC alone is not age proof. Retain mandatory restrictions, consumed budgets, uncertain effects independently; cookie-use reservation/commit and exact key/provider/native profiles remain open. No weaker trust or plaintext/DPAPI fallback; full-environment rollback protection is not implied.

V1 Q retains typed SQLite, one serialized blocking writer, and one bounded transaction per actual terminal round (including failure/manual/recovery). Persist compact typed observations with sliding 48h retention target; retain existing compatible short cohorts/preliminary views and seal separate fixed disjoint 48h final summaries. Exact window median is over the admitted retained population, with counts/mean/M2/extrema, compatible context and explicit coverage; no median-of-medians or double count of raw and sealed representations. Preserve original identities, finite late cutoff and stable window chronology across restart/clock changes; close even during pause. Confirm finalization and required durability barrier before normal raw retirement; pressure/loss is explicit. Former production 10 MB cap is superseded by workload-derived hard complete-family B_Q; 100 MB is only a candidate within 50–200 MB evaluation. Preserve historical Q0 limits and receipts. Include all journals, temporaries, held objects and migration/recovery headroom; Q failure leaves valid live acquisition and mandatory state intact.

Use [bounded V1 campaign](../../tasks/server-catalogue-and-statistics.md#v1-source-selection-storage-and-lifecycle-qualification--2-december-2026)
through existing CHECK/TA/DATA/Q-S/Engine/ST/Windows owners. Its owner-approved
[ER-C01–05 compound emergency cases](../../tasks/server-catalogue-and-statistics.md#compound-emergency-and-recovery-cases--2-december-2026)
are planned acceptance refinements for the existing S2.3, S3.3/S4, TA/Q and W11
consumer/dependency boundaries. Owning tasks import the applicable sequence and
useful recovery/refusal controls when that consumer is implemented or qualified;
source and process-interruption results do not close native power-loss evidence.
No extra serial phase; §7 ordering and native/fuzz/storage holds remain.

Earlier dated receipts retain their exact historical scope. This records design, not runtime/native qualification or a hold release.

**Mandatory-state direction — 29 November 2026:**
[OD-04 §6.6](../nevrotick-owner-decisions.md#66-bounded-mandatory-state-and-broker-ledger-proof--29-november-2026)
accepts bounded mandatory state under the existing formats and writers. The
[first S3.3 broker-ledger proof](../../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026)
uses a simulated effect with interruption/replay/capacity/retirement controls.
Concrete schemas/caps, implementation and Windows qualification remain open.
This refines P3 when due; §7's current source order and scoped holds remain.

**Lifecycle proof direction — 29 November 2026:**
[OD-05 §7.11](../nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026)
requires verified W32Time stopped and disabled before normal NevroTick service
startup and selects a joint MSIX-first provisioning/recovery feasibility profile.
[W11 §4.44](../../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026)
owns the Windows Sandbox proof, starting with inert cases and then bounded
guest-only handover/restoration. Production actor rights, independent invocation
and native evidence remain open. Preserve §7's current source/receiving priority,
the existing scoped Sandbox authorization and unrelated execution holds.

**Distribution amendments — 21 and 25 November 2026:** [OD-05 §7.9](../nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026) selects one complete MSIX for direct distribution and rejects Microsoft Store publication because David rejects its publisher indemnity requirements. [OD-05 §7.10](../nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026) adopts the TUF-authenticated complete-MSIX updater with one Update now decision. Exact client/signing/trust/hosting, time/state and native deployment/recovery qualification remain open. Source/package preparation continues; no Store trial, refusal, certification or Partner Center identity is required. Existing complete-product, native/security and exact-release gates remain; former Store-specific CIG and metadata assumptions require direct-route reconciliation.

**Created:** 29 October 2026; **current-routing reconciliation:** 28 November 2026

**V1 scope clarification — 27 November 2026:** [OD-02](../nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
places NTP, NTS and Roughtime in V1. RGT-C01 belongs to P2/P7 below;
Khronos/Ananke, Chrony replacement and other post-V1 work retain their own gates.
GPS/PPS/refclock support and special timing hardware are not V1 runtime
requirements. A possible laboratory reference is a separate qualification input,
not a request that David inventory or acquire equipment.

**Status:** P0–P7 remain open. Core frequency-request/achieved-baseline feedback and the earlier laboratory KE-to-request handoff have completed their selected host exits. The default-off Engine NTS prototype now contains private association/request custody, authenticated-response admission, an explicitly selected protected-datagram path and bounded private recovery. Its latest source checkpoint retains unresolved recovery, generation and native gates; it is not a whole-Engine qualification. Production sample admission, integrated services/clock control, full S1.4/P1/P2, Slint backend/text approval and release qualification remain open. [Section 7](#7-next-executable-task-for-a-development-agent) owns the current Core/Engine continuation and exact evidence boundaries.

**Original planning baseline:** `f7ba1e7724a41cc846b1df6b9ddb20f095988b7a`

**Historical plan reconciliation baseline:** `4d8539b` plus the identified staged/unstaged S155 task updates

**Owner amendment — 6 November 2026:** [OD-10 §14.1](../nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers all formal-proof work until after the first released software version
(V1). Missing formal proofs block neither first-version implementation nor phase
acceptance or release. [Section 7](#7-next-executable-task-for-a-development-agent)
supersedes the historical proof-first queue; all runtime/test/security/native/
package/release requirements and existing execution holds remain.

**Current Slint continuation — 6 November 2026:** the [GUI handoff](../../tasks/slint-gui-handoff.md)
and [S0.5 active goal](../../tasks/s0.5-ui-comparison.md#active-goal--finish-the-complete-slint-gui)
own the implemented fixture GUI merged in PR10 as `3ff7e91`, the GPL-3.0-only
original GUI grant and bounded graph admission. Historical GUI42/43/44 receipts
retain their exact inputs; private raw evidence is absent locally. The
[hosted reconciliation](../../tasks/slint-gui-handoff.md#hosted-merge-reconciliation--6-november-2026)
records final-head/merge portable, Security gate and secret-scan passes alongside
the failed PR aggregate CodeQL/GitGuardian checks and open external dispositions.
The Windows entrypoint selects Slint; Win32 remains historical source.
Backend/native qualification, independent critical-text approval, GUI security
coverage/critical-file mutation and process/package hardening remain open. Earlier
M0-SL preparation states below are historical and do not require repeating their
completed source stages. Main's Slint/iced measurements and reaffirmation remain
retained, with no toolkit-choice rerun. One owner serializes shared graph/schema
changes; receipt reuse requires matching its actual candidate. Live P5 and D1–D3
retain their existing prerequisites and re-entry gates.

**Proof-purpose amendment — 6 November 2026:** [OD-10 §14.2](../nevrotick-owner-decisions.md#142-proof-purpose-and-completion--6-november-2026)
requires a named product guarantee, actual source/composition coverage,
independent semantic controls and a bounded stopping rule before choosing proof
work. The [consolidated post-V1 debt](../../tasks/development-backlog.md#product-guarantees-still-open)
records what remains and how each guarantee closes. Completed helpers and green
tooling do not complete their parent algorithm; this amendment schedules no
pre-V1 formal work and changes no current product acceptance gate.

**Immediate priority.** Follow the [current V1 continuation](#current-v1-continuation)
for the clock revision and withdrawal supplier through the receiver’s last
check at Core publication. Use the [dependency order](#resume-in-dependency-order--23-november-2026)
for prerequisites and independent work. The dates on historical instructions
identify their candidates. They do not schedule another run.

The [rebuilt authenticated timing pair](../../tasks/engine-transport-pilot.md#replay-the-rebuilt-authenticated-timing-pair)
completed its exact offline Windows laboratory scope. Physical-reference
qualification is **HELD/BLOCKED**: no admitted reference/evidence route is
identified. Ordinary resumption does not restart equipment questions, procurement
or a general hardware survey. The
[consume-once handoff for original joined protected receipts](../../tasks/engine-transport-pilot.md#consume-once-admission-handoff-for-original-joined-protected-receipts--27-november-2026)
passed its source checkpoint. Continue from the
[conditioned history handoff](../../tasks/engine-transport-pilot.md#exclusive-conditioned-history-append--13-december-2026).
The [November stock19 run](../../tasks/engine-transport-pilot.md#complete-current-stock19-capture--29-november-2026)
on `d1981b3` remains historical. Renew affected source, tool, graph,
roster and resource admission before any new per-file campaign.
Qualified mapping/withdrawal, date, era, scale and uncertainty remain prerequisites
for positive production Engine-to-Core history admission. The seven-owner Core union and earlier KE
Preview, configuration and worker-custody receipts retain their original
candidates; none supplies production calibration or a whole-Engine pass.
Independent service and package source work can continue when its own
prerequisites are satisfied. Existing scoped Windows authorization, the blocked
S134 artifact and the separate formal, fuzz, storage and UI holds remain.

**Earlier completed Core checkpoint:** the [frequency-request/achieved-baseline completion ledger](../../TOOLING.md#baseline-feedback-final-qualification) records 557 ordinary/557 optimized tests, 103 doctests, selected contracts and all five line gates. Its complete 1,145-variant union contains 701 caught, 435 compiler-unviable and nine reviewed equivalent misses, with no timeout or unresolved survivor and no added kills for equivalents. The [existing Core task](../../tasks/s1.3-source-selection-readiness.md#baseline-feedback-qualification-completion-routing--10-november-2026) retains frozen routing and source-specific evidence. These selected Linux fixture gates are complete; full S1.4/P1 and production/native qualification remain open.

**Earlier selected Core checkpoints:** the [finite phase-plan two-owner exit](../../tasks/s1.3-source-selection-readiness.md#finite-phase-plan-final-qualification--two-selected-owners) passes its selected Linux fixture gates with 455 ordinary/455 optimized tests, 92 doctests, scoped external contracts and complete per-file coverage/mutation reconciliation. Full S1.4/P1 remains open. Earlier [modeled settled active-time delivery](../../tasks/s1.3-source-selection-readiness.md#settled-rate-final-qualification--four-selected-owners) completed its selected four-owner Linux fixture qualification on the sealed 158-input V8 product: portable, contracts, coverage, four mutation cohorts and exact union passed. Its task retains exact bindings, original failures and evidence limits. The [pure-leap final qualification](../../tasks/s1.4-leap-policy.md#pure-leap-final-qualification--6-november-2026) and [three-owner controlled-measurement qualification](../../tasks/engine-transport-pilot.md#three-owner-measurement-qualification--6-november-2026) complete their recorded bounded scopes; section 7 routes the later Engine continuation; production observation-to-Core admission remains open. Do not repeat completed finite contract or qualification stages or infer production date policy. The preceding [S1.4c modeled achieved-phase checkpoint](../../tasks/s1.3-source-selection-readiness.md#s14c-final-qualification--one-selected-owner) retains its completed selected Linux-fixture gates on the sealed 156-input preimage. The [S1.4b composition checkpoint](../../tasks/s1.3-source-selection-readiness.md#s14b-final-qualification--three-selected-owners) retains its completed selected Linux-fixture gates on the preceding 156-input candidate. The [S1.4a reference-input checkpoint](../../tasks/s1.3-source-selection-readiness.md#s14a-final-qualification--one-selected-owner) retains its completed 154-input scope. The [S158 nine-owner checkpoint](../../tasks/s1.3-source-selection-readiness.md#s158-final-qualification--nine-selected-owners), [S157](../../tasks/s1.3-source-selection-readiness.md#s157-selected-three-owner-linux-fixture-checkpoint--complete), [S155](../../tasks/s1.2-regression-readiness.md#s155-selected-linux-fixture-checkpoint--complete) and [S156](../../tasks/s1.2-regression-readiness.md#s156-four-lint-compiler-cohort--complete) retain their earlier exact candidates and completed scopes; full S1.4/P1 remains open. [Section 7](#7-next-executable-task-for-a-development-agent) owns current routing; linked tasks retain historical candidates and detailed results.

The [engine controlled-measurement checkpoint](../../tasks/engine-transport-pilot.md#three-owner-measurement-qualification--6-november-2026)
records bounded, unauthenticated experimental acquisition and controlled host
qualification. Observations remain ineligible for estimator voting or clock
control; production acquisition and native qualification remain open. The [CNG cleanup checkpoint](../../tasks/s0.1-crypto-feasibility.md#s56s58-scoped-cleanup-correction-and-native-green--2-november-2026)
retains its scoped native results; complete TLS/provider adoption and native
memory/lifecycle qualification remain open. The [later owner-ready Sandbox
disposition](../../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
permits scoped owned-Sandbox management and separately admitted guest work. The
blocked S134 stager/artifact, separate AES fuzz no-retry hold and storage
experiment pause remain binding; general host Windows execution is not reopened.

Agent navigation: [implementation contracts](#3-mandatory-explicit-contracts-during-implementation),
[phase skill map](#5-required-skill-reading-and-use-by-phase),
[phase acceptance](#6-phase-implementation-and-acceptance-gates),
[selected leap-policy handoff](#42-apply-the-selected-leap-policy),
[next task](#7-next-executable-task-for-a-development-agent),
[protected-storage task](../../tasks/windows-protected-storage.md),
[Windows 11 integration task](../../tasks/windows11-integration.md),
[evidence and stop rules](#9-verification-commands-phase-records-and-stop-rules).

## 1. Purpose, authority and current state

This is the execution roadmap requested by David for subsequent development
agents. It adds an ordered backlog, mandatory skill-reading map, explicit
implementation contracts and phase acceptance gates. It does not replace the
[architecture](../windows-time-architecture.md), [owner decisions](../nevrotick-owner-decisions.md),
[feature plan](../windows-time-features.md) or their requirement IDs. Read the
[documentation guide](../README.md) first. Preserve `REQ`, `BND`, `DEC`, `THR`,
`CHECK`, `AC`, `M0`, `OPEN` and `OD` meanings; P0–P7 below are the existing
architecture phases, and S-0–S-6 are the existing integrated delivery slices.

The original request authorized planning/documentation. David's subsequent
whole-plan implementation goal authorizes progress through P0–P7, recorded in
section 10 and the linked task chain. Routine work within accepted contracts needs
no repeated approval. Material unresolved policy choices use the decision-card
procedure in NV-DEC-001; block only dependent work. Public release retains its
exact-candidate approval gate.

Protected optional storage has the narrower authorization in
[section 8.4](#84-protected-optional-storage-design-and-qualification): design
reconciliation is permitted; implementation, dependency adoption and native
storage experiments remain held. The general implementation goal does not lift
that workstream's experiment pause or select its product default.

| Area | Observed repository state | Consequence for the next agent |
| --- | --- | --- |
| Cargo | The [workspace](../../Cargo.toml) has eight members: fixture [UI](../../crates/nevrotick-ui/Cargo.toml), inert [wire](../../crates/ntp-wire/Cargo.toml), checked [time-domain](../../crates/time-domain/Cargo.toml), fixture [exchange](../../crates/ntp-exchange/Cargo.toml), pure [time-core](../../crates/time-core/Cargo.toml), bounded [engine](../../crates/nevrotick-engine/Cargo.toml), portable [windows-platform](../../crates/windows-platform/Cargo.toml) and narrow [windows-platform-native](../../crates/windows-platform-native/Cargo.toml) adapters. | Inspect current files and linked task evidence; fixture numerical source, native adapters and loopback acquisition do not establish the complete Core, installed services or production acquisition. |
| UI | `main` → `slint_host` → checked fixture/presentation/native-input owners → v0.4 Slint views. The original GUI is GPL-3.0-only; Core/engine retains GPL-2.0-only. Win32 is retained historical source. | Follow the [GUI handoff](../../tasks/slint-gui-handoff.md) and [S0.5 active goal](../../tasks/s0.5-ui-comparison.md#active-goal--finish-the-complete-slint-gui). Keep backend effects unavailable until their actual owners/contracts; reconcile the combined candidate before reusing branch receipts. One Slint product UI, no automatic Win32 fallback. |
| UI evidence | [S0.5](../../tasks/s0.5-ui-comparison.md) retains historical GUI42/43/44 and separate final-head/merge hosted results in the [GUI handoff](../../tasks/slint-gui-handoff.md#hosted-merge-reconciliation--6-november-2026). [UI-M0](../../tasks/ui-m0.md) retains exact Win32 history and its incomplete native-memory instrumentation. | Reconcile actual receipt inputs before reuse; private cloud raw evidence is absent locally. At the recorded hosted readback, portable/security/secret-scan passes coexisted with failed PR aggregate CodeQL/GitGuardian and open external dispositions; this audit does not refresh those external statuses. Native/backend/text approval, GUI coverage/mutation and package qualification remain open. The old Win32 instrumentation gap does not qualify or block independent Slint source work. |
| Production software | Header/framing, checked arithmetic, fixture exchange, pure regression/history/selection and achieved-baseline feedback exist, alongside bounded Engine acquisition and the default-off NTS association/protected-datagram/recovery prototype. Production sample admission, acquisition, broker, SCM services, production IPC and the complete MSIX remain incomplete. | Follow exact-candidate task receipts; create only what an authorized slice needs. |
| Dependencies | The workspace combines the Slint GUI GPL3 graph and minimal Engine Tokio/getrandom graph, plus the default-off `ke-association-prototype` TLS/provider/AEAD feature graph admitted for the bounded experiment. The separate default-off [Roughtime profile](../../crates/nevrotick-engine/Cargo.toml) uses `roughtime-verification`. The Roughtime and combined profiles in the product verifier admit dependency checks only. Exchange and Core keep reviewed local edges; production provider adoption and service integration remain gated. | Preserve both owners' exact feature/grant/source constraints and the compatible compiler repair; qualify the combined graph/configuration separately. Branch receipts and the [engine checkpoint](../../tasks/engine-transport-pilot.md#current-acquisition-evidence--1-november-2026) apply only to their recorded inputs. |
| Protected optional storage | [NV-STORAGE-PLAN-001 revision 1.5](windows-protected-storage.md) includes the V1 selective restoration amendment; exact construction/provider/account/profile freeze and native qualification remain open. | Prepare the bounded design handoff in section 8.4. Root protection does not qualify live-secret isolation, NTS restoration or mandatory broker-state continuity. |
| Windows 11 integration research | [Completed Microsoft-source investigation](windows11-integration.md) and [bounded agent assignments](../../tasks/windows11-integration.md) refine existing platform, DNS, lifecycle and resource owners. | Source-only follow-up is ready when its slice is assigned; documentation establishes no implemented mechanism, native support or installed-package result. Current task ordering and the native-experiment pause remain. |

Keep one evidence chain: this plan records phase readiness and links to concrete
task evidence; historical UI-M0 evidence stays in `tasks/ui-m0.md`, while the
selected Slint migration stays in `tasks/s0.5-ui-comparison.md`. New development tasks
may have bounded records under `tasks/`, linked here, without duplicating the
architecture. Raw generated logs/builds belong in owned external output locations
or the architecture's phase evidence location, not in the maintained design bundle.

### V1 progress check — 11 December 2026

The 11 December review estimated V1 engineering completion at about **38/100**
on [`94b8279`](https://github.com/DavidOsipov/NevroTick/commit/94b82799d68ee376fe5ce0580565c3bc16eb1348),
with a planning range of 30–45. The P0–P7 scores of 50/80/50/40/20/35/25/0
using the weights below give 38.25 points, up 3 points since 28 November.
The scores and range remain the reviewer's planning judgments.

The repository recheck through [`0579c8b`](https://github.com/DavidOsipov/NevroTick/commit/0579c8b0d6b3345ecaabe1198929d5631161d905)
confirmed scoped advances in Core correction selection, controlled Engine
timing, journal recovery and static package preparation. All eight P0–P7
acceptance exits remain open and release is blocked. Use the
[current V1 continuation](#current-v1-continuation) and its exact-candidate
task records to assign work.

On `0579c8b`, the hosted security gate passed with CodeQL deferred.
The Rust timing writer and default portable product steps passed. The explicit
KE step was still running at readback.
[Repository security results](https://github.com/DavidOsipov/NevroTick/actions/runs/48763660544)
and [Rust product job](https://github.com/DavidOsipov/NevroTick/actions/runs/48763660792/job/149909735962).

### V1 progress estimate — 28 November 2026

**Advisory estimate: approximately 35/100, with a planning range of 30–45.**
This dated assessment covers the complete accepted V1 at
[`ef446b9f473afdf36d7ce0ea9bd2113b3011fd42`](https://github.com/DavidOsipov/NevroTick/commit/ef446b9f473afdf36d7ce0ea9bd2113b3011fd42).
It gives partial credit for implemented components and their scoped qualification;
all P0–P7 acceptance exits remain open. It measures estimated engineering
completion, not elapsed or remaining time, probability of release, source volume,
test totals or the number of closed phases. The range is judgmental, not a
statistical confidence interval.

The denominator includes NTP/NTS and Roughtime, production sample admission,
secured Windows services/IPC/state, actual clock ownership and recovery, live
Slint UI, the complete direct MSIX and adopted TUF updater, WinGet capability and
required integrated/native/security/release qualification. Accepted post-V1 work,
including formal proofs and Khronos/Ananke, is excluded. Special timing hardware
is not a V1 runtime prerequisite; the separate physical-reference qualification
hold remains as routed in [section 7](#resume-in-dependency-order--23-november-2026).

| Phase | Weight in V1 | Estimated completion | Evidence and remaining boundary |
| --- | ---: | ---: | --- |
| P0 foundations and feasibility | 5% | 50% | Workspace, source controls and bounded feasibility exist; complete platform/provider qualification remains open. |
| P1 portable protocols and numerical Core | 15% | 75% | Substantial pure algorithms and scoped fixture exits; full coherent P1 acceptance and production integration remain open. |
| P2 acquisition, NTP/NTS and Roughtime | 15% | 45% | Controlled cryptographic/socket, receiving and Roughtime owners exist; eligible production Core admission and complete acquisition remain open. |
| P3 services, IPC and secured state | 15% | 35% | Lifecycle, privilege, SCM and IPC foundations exist; product workers, mandatory state and installed identity integration remain open. |
| P4 Windows clock integration and recovery | 15% | 20% | Native observation and preparation exist; production broker effects, W32Time ownership and effect recovery remain open. |
| P5 production UI | 10% | 35% | Slint presentation, localization and native controls exist; live backend, persistent configuration and product/native acceptance remain open. |
| P6 complete delivery and updater | 15% | 20% | Laboratory MSIX/artifact/metadata machinery exists; complete production payload, signing, TUF and maintenance lifecycle remain open. |
| P7 final integrated acceptance | 10% | 0% | No complete installed production candidate has passed final end-to-end acceptance; preparatory work is credited in its owning phases. |

The weighted sum is 35.25 points, reported as about 35 to avoid false precision.
Weights and phase scores are engineering judgments, not a verified hours-based
work breakdown. Giving Core/acquisition more weight and delivery/final acceptance
less weight (P0–P7: 5/20/20/15/15/10/10/5) yields about 40 using the same scores.
The 30–45 range reflects uncertainty in both partial completion and the remaining
integration/qualification work. P1 receives the modeled correction/accounting
credit; P4 does not count it again as an implemented production broker.

The assessment used source and task inspection, three independent specialist
reviews and a separate judge. The exact-candidate
[hosted Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/46163770301/job/141036737138)
passed ordinary portable product verification, including UI tests and doctests,
then failed the explicit KE profile on the pre-existing Clippy blocker recorded
as [CI-EF-01](../../tasks/engine-transport-pilot.md#current-receiving-qualification-continuation--28-november-2026).
Its later exact `5411d8c` [hosted successor](https://github.com/DavidOsipov/NevroTick/actions/runs/46173719256)
completed successfully, including the explicit KE graph and ownership steps.
That closes the configured CI blocker for that successor, not the remaining
receiving, per-file metric or native qualification.
The [Security](https://github.com/DavidOsipov/NevroTick/actions/runs/46163770341)
and [Push](https://github.com/DavidOsipov/NevroTick/actions/runs/46163770132)
workflows passed for that candidate. No repository-controlled local execution
was performed for this assessment; historical native and metric receipts retain
their original scope and were not promoted to fresh whole-candidate evidence.

Future updates should use the same accepted scope and explain weighting changes.
Material milestones remain with the existing [section 7 owners](#resume-in-dependency-order--23-november-2026):
an admitted authenticated sample reaches production Core history; actual service,
IPC and mandatory-state workers compose; the broker applies and recovers a real
authorized correction; UI journeys consume real outcomes; the complete signed
package installs, updates and recovers; and the exact installed candidate meets
the acceptance matrix. This estimate changes no task status, threshold, execution
hold or release gate and supplies no delivery date.

### Progress reconciliation — 9 November 2026

This is the retained assessment of the dated baseline below. The current source
summary is above and [section 7](#7-next-executable-task-for-a-development-agent)
owns the next action; this historical table is not the 12 November inventory.

This assessment reads committed `f2f0f52f7db3078e239f76d6780da1faa8175f4d`
and the then-uncommitted CNG handoff source/lock and task amendments. Source
presence, recorded bounded qualification and complete product exits are distinct.
The Core ordinary/coverage/union receipts are present and match their recorded
hashes; all four selected critical Core files still match. Fifteen of 466 broader
source/helper bindings have since changed, so this is scoped evidence reuse,
not a fresh whole-checkout qualification. No Rust/native/mutation campaign was
rerun for this documentation assessment.

| Phase | Progress supported by the current source and linked records | Remaining product exit |
| --- | --- | --- |
| P0 foundations | Seven-member workspace, source/provenance and configured checks; bounded crypto, UI and platform feasibility results exist. The [security repair checkpoint](../../tasks/codeql-cloud-handoff.md#imported-full-repository-findings--9-november-2026) records hosted portable/security passes at `f2f0f52`. | Complete relevant provider/trust, native/resource and platform qualification; a passing hosted source checkpoint does not close P0. |
| P1 deterministic Core | Numerical, selection, modeled correction, finite phase-plan and conditional frequency-prior children have scoped fixture exits. | Complete controller/physical assumptions, production source/history admission and full S1.4/P1 acceptance. |
| P2 acquisition | Controlled acquisition/session/coherence and inert request formatting are qualified in their recorded scopes. The standalone KE producer and algorithm-15 sealer exist; the real private KE-to-request receiver is newly authored. | Qualify that new handoff, then close actual provider/currentness/association, protected UDP/response, Core-consumer and native gates. No production authenticated pipeline exists yet. |
| P3 services and secured state | Lifecycle/SCM foundation, exact-role privilege admission and bounded fixture diagnostics exist; selected platform/caller portable gates are complete. | Adopt real product workers, final identities/provisioning, secured IPC/state and actual native lifecycle/security behavior. |
| P4 clock integration | Pure proposal/accounting and modeled acknowledged-delivery mechanisms exist in Core. | Implement and qualify the real broker, clock authority, W32Time handover/restoration and recovery in admitted Windows environments. |
| P5 UI | Slint v0.4 fixture workflows and presentation/localization source exist; later AccessKit repairs have bounded controls. | Independent critical-text approval, live backend integration, triggered D1–D3 work and exact native/accessibility/resource/security qualification. |
| P6 delivery | Complete direct MSIX, all-file signing, metadata and non-Store WinGet work have selected owners and contracts under OD-05 §7.9. The [source CLI](../../tasks/windows11-integration.md#direct-msix-source-projection-checkpoint--22-november-2026) emits checked partial direct-MSIX inputs and retires the Store CSV. The [Windows verifier](../../tasks/windows11-integration.md#direct-msix-inputs-bound-to-linked-windows-images--22-november-2026) binds the inspected assembly inputs to the generation used for both version resources. All four production payload slots remain open. | Complete metadata mutation qualification, real complete package/provisioning/signing/lifecycle and required WinGet capability evidence. OD-05 §7.10 adopts the TUF updater/one-consent design; exact client/signing/trust/hosting/time/state/native qualification remains open without blocking source preparation. MSI remains unselected. |
| P7 final qualification | Acceptance, support/incident and release procedures are documented. | An integrated exact candidate, required native/package/security/operational evidence, support decisions and David's release approval. |

The software still does not synchronize the user's clock. Completed subcomponents
are substantial progress, but neither task/test counts nor eight still-open
phases measure a percentage of remaining effort. Do not infer velocity or a
release date from the earlier rough 30% estimate. Formal work remains post-V1;
the scoped Sandbox authorization and all separate execution holds remain intact.

**Assessment validation:** three read-only reviewers checked Core/engine,
crypto/security/metadata and platform/UI claims against current source and retained
records. They used inherited context, not fresh-context review. Their review
accepted the bounded next qualification after correcting stale queue, service
status and GUI identities/counts; it supplied no new product pass. The 66-skill
metadata/link/inventory checker, changed local link/heading checks and whitespace
checks pass. Actual GUI lock/policy/checker identities agree. Existing dirty and
untracked bytes, HEAD and index were preserved; only this documentation
reconciliation was added, without staging or publication.

## 2. Development order and ownership

Prioritize ordinary, correct-date NTS communication and explicitly selected
plain-NTP observation. Large-date recovery, real clock correction and finished UI
follow their own gates. A useful headless observe-only client is an early outcome;
it must not be labelled the complete S-2 slice, which also requires secured
service status and a real read-only UI.

1. **P0 foundations:** start S0.1 provenance/provider feasibility and freeze the
   next pure input/numerical contracts. Resume independent Windows experiments
   only after the current execution stop is explicitly lifted and their
   environments and temporary bounds are ready;
   the separate protected-storage pause in section 8.4 remains binding.
2. **P1 deterministic core:** implement admission/parsers first, then regression,
   selection/combination and abstract discipline in separately tested slices.
3. **P2 acquisition:** bounded UDP/DNS and NTP observation, then ordinary NTS-KE
   and authenticated packets, then qualified cache/recovery behavior. Fixture
   preparation can overlap P1; do not claim P2 integration before its prerequisites.
4. **P3 services and secured state:** integrate final service identities, IPC,
   protected configuration and diagnostic status using a simulated clock backend.
5. **S-2 observe-only integration:** P2 + P3 + early P5 status UI, with D2 restored.
6. **P4 clock integration:** real bounded correction, ownership, recovery and
   lifecycle in disposable Windows environments.
7. **P5 finished UI; P6 complete hardened MSIX:** finish user journeys, accessibility,
   deployment protections and profile-specific artifact trust. Early P0 UI and
   package feasibility experiments precede these full implementations.
8. **P7 exact-candidate qualification:** reconcile all required evidence and
   obtain David's approval before public release.

P1 entry requires the S0.1 decisions relevant to its selected source/graph and a
frozen numerical/input contract. It does not wait for every unrelated P0 experiment
or UI-M0 completion. A completed pure slice does not close unrelated S0.1 TLS,
licensing or publisher work. Unresolved crypto/trust gates stop dependent NTS
integration, not read-only source analysis or independent pure work.

| Owner | Producer → state → consumer/effect | Boundary |
| --- | --- | --- |
| Domain/protocol owner | Raw bounded bytes → inert records → checked values/observations | No sockets, ambient clock, Windows calls or privileged effects in the pure core. Binary NTP/NTS has protocol-specific parsers. |
| Numerical owner | Admitted observations → bounded history → regression/majority/combination → estimate/proposal | An estimate or proposal is not authority and is not an applied correction. |
| Engine owner | Admitted endpoints → DNS/UDP/TLS/native jobs → authenticated observations → core | Network-facing, no clock privilege; engine-only bounded runtime. |
| Broker owner | OS-authenticated request + current policy/ownership/budgets → serialized guard/effect → actual acknowledgement | Sole application owner of ordinary clock correction; the Windows kernel executes explicit leap events under §10.5. Hostile authorized engine is part of the threat model. |
| Platform owner | Narrow role-specific Windows adapter → real token/handle/SCM/clock result | Shared `windows-platform` code grants no generic privilege or command surface. |
| UI owner | Coherent admitted snapshot → presentation; user intent → independently authorized receiver | Normal user, no direct clock/service-policy writes; UI checks convey no authority. |
| Lifecycle/release owner | Approved complete package + protected journal → install/maintenance/restoration | One complete MSIX, both machine services, UI and narrow helper; supported provisioning and recovery, no separate engine prerequisite. |

### Development delegation

Proactively delegate useful independent work across the development lifecycle
under the [development delegation workflow](../../.agents/skills/planning/references/testable-slices.md#development-delegation).
Use the available capacity selectively; small or tightly coupled work may remain
local. No fixed swarm quota. The coordinator owns dependency order, shared
contracts and final integration. Workers may investigate, design, implement,
debug, optimize, integrate, prepare packages or verify bounded slices. Use the
[lifecycle skill map](#development-lifecycle-and-skill-ownership) to assign the
required method and concrete deliverable; QA orchestration owns verification
within this development workflow.

One worker owns each shared schema, `Cargo.lock`, mutable Windows fixture,
installer identity and evidence output. Freeze interfaces/source identity and
assign exclusive write/resource scopes before dispatch. Parallel writers follow
[workstation isolation](../windows-time-development-hardening.md#33-agent-workstation-and-sandbox-rules);
serialize overlap and shared-contract changes. Preserve the existing aggregate
resource budgets, admitted per-lane limits and execution holds.

Advance unassigned nonoverlapping work while workers run; do not repeat delegated
work. Inspect returned patches and requirement-linked evidence, reconcile
incomplete workers, then verify the combined candidate and cross-worker seams.
Each worker applies its stage/phase/guarantee skills; all section 5 status
rules and prescribed review/qualification exits remain. Worker success does not
establish a phase pass. Keep assignments/results in the existing task chain.

### Bounded feasibility and qualification — 26 November 2026

**Accepted workflow direction:** resolve material external prerequisites through
a finite feasibility task, and finish coherent changes before expensive
qualification. Use the existing task/evidence chain and acceptance IDs.

Apply [next-stage planning](../../.agents/skills/planning/plan-code-change/SKILL.md)
when a required physical reference, native capability or other external input is
unavailable or uncertain. Identify the required guarantee, actual method and
availability evidence, responsible owner, next permitted observation, finite
stop condition and what changed input permits resumption. A blocked disposition
keeps the dependent claim open; continue independently admitted source work.
Prepare concrete alternatives against the same guarantee before escalating a
material unresolved choice through the existing owner-decision procedure.

For the current S2.1/W11-W01 child, use the
[reference feasibility disposition](../../tasks/windows11-integration.md#reference-feasibility-disposition--26-november-2026).
Its [27 November routing amendment](../../tasks/windows11-integration.md#v1-reference-routing-and-documentation-reconciliation--27-november-2026)
holds physical qualification until concrete reference/access/calibration/route
evidence changes or an explicit owner decision changes that approach. Handoff
alone does not reopen an inventory, purchase request or survey. Section 7 routes
the independent source child; neither disposition establishes calibration,
runtime mapping, sample eligibility or new native-execution permission.

Apply the [qualification lifecycle](../../.agents/skills/testing/CONTRACT.md#execution-efficiency)
to a bounded slice with an observable exit. Keep prerequisite and focused
behavioral checks during implementation; freeze the coherent source, tests and
relevant inputs before expensive qualification. Run required gates at their
declared checkpoints, justify unaffected evidence reuse and requalify invalidated
scope. Stop local expansion when the exit is met; a failed gate or exhausted
budget stays incomplete with its diagnosed next action.

These rules change execution discipline, not V1 scope, dependency order,
90%/95% thresholds, required security/native/release evidence or existing holds.

## 3. Mandatory explicit contracts during implementation

Every new or changed **module, function, private helper, method, trait
implementation and FFI callback** needs an explicit contract before or with its
implementation. Read [implement-rust], [implement-rust-contracts], the
[implementation contract](../../.agents/skills/implementation/CONTRACT.md) and
[contract-enforcement reference](../../.agents/skills/implementation/implement-rust-contracts/references/contract-enforcement.md).
Place contracts beside their source owners; small helpers can refer to shared
invariants and typed signatures rather than duplicate a large template.

| Contract item | Required content and enforcement |
| --- | --- |
| Inputs | Exact units/sign, range, representation, identity/provenance, ownership and allowed states. Distinguish UTC, monotonic, active-awake, NTP-era timestamps, phase and frequency. Positive offset means Windows is behind. |
| Explicit types and assumptions | Apply the [source-visible type rule](../windows-time-architecture.md#source-visible-types-and-assumptions--18-november-2026): named local types by default, deliberate generic conversion/default choices, preserved domain roles, and each consequential assumption's enforcing type, current guard or evidenced validity/unavailable outcome. |
| Preconditions | Which immutable private types establish stable facts; which current policy, generation, freshness, destination, ownership and cumulative-budget checks remain necessary. |
| Successful outputs | Checked units/ranges, finite numeric values, invariants, exact state transition and guarantees to downstream consumers. Check transformations before publishing results. |
| Failure | Typed useful error, bounded redaction, preserved prior valid state, no partial protected effect; ambiguous effects enter reconciliation rather than blind retry. |
| Effects | Enumerate permitted network/file/state/clock effects or explicitly state purity. Identify the sole effect owner and actual acknowledgement. |
| Resources/lifecycle | Allocation/queue/byte/job/handle bounds; native destructor; cancellation, partial construction, stop/restart and eventual completion ownership. |
| Evidence | Requirement/CHECK IDs, actual consumer, independent valid and invalid cases, bypass/transition tests and required host/native environment. |

For JSON/configuration/persisted records, use bounded strict Serde decoding into
inert DTOs and mandatory shared garde/domain validation **inside private fallible
construction**. The consumer uses the checked result. No normalization through
`serde_json::Value`, optional caller-only validation, unrestricted domain
deserialization, unchecked factory/mutation or public raw fields may bypass it.
`garde(allow_unvalidated)` is prohibited; each `skip` needs its actual invariant
owner and independent review. Binary packet admission is not a JSON-schema task.

Required rejection must work in release builds. Comments, annotation presence,
`debug_assert!`, unchecked casts, silent clamps, fallback success and ignored
errors cannot enforce the contract. Reuse unchanged immutable validated values;
recheck transformed/external results and facts invalidated by an await, policy
change, reconnect, suspend or generation change. Serialize current guards with
the protected effect.

Use [qa-contract-tests] for external-consumer compile-fail cases paired with
compiling legal use, direct-handler bypasses, invalid mutations/migrations,
overflow/non-finite outputs and stale-context transitions. Inspect defining-module
bypasses as well as external privacy. A valid constructor does not permanently
authorize a clock operation. Native adapters require narrow unsafe obligations,
correct cleanup and native lifetime evidence.

## 4. Evaluate upstream code before reuse or replacement

OD-01 selects a source-derived Chrony port with independent repairs and measured
optimization. Keep the canonical Chrony **4.9** reference commit
`8df4f1263e206585e6c4e61352d042c2dd12916a`; do not silently advance it. Read the
[Chrony port/simulator recipe](../../.agents/skills/implementation/implement-rust/references/chrony-port-simulator.md),
[architecture port map](../windows-time-architecture.md#71-port-map-and-retained-behavior)
and [upstream verification/stress policy](../windows-time-development-hardening.md#97-verification-of-upstream-code-and-stress-testing).

| Behavior to inspect | Primary Chrony files | Additional comparison purpose |
| --- | --- | --- |
| Packet validation and polling | `ntp_core.c`, `ntp.h`, `ntp_ext.c`, `ntp_auth.c` | Independently derive protocol vectors; compare another implementation's rejection and correlation behavior. |
| Kiss-o'-Death control and recovery | `ntp_core.c`, `ntp_sources.c`, `nts_ntp_client.c`, relevant scheduler/callers/tests | Inspect pinned Chrony and at least one of ntpd-rs/NTPsec; reuse/adapt qualified `RATE`, `DENY`/`RSTR`, unknown-code and NTS `NTSN` behavior. Reconcile RFC 5905 erratum 3007, RFC 8633 §5.4 and RFC 8915 §5.7 before freezing bounds and recovery policy. |
| NTS exchange and association | `nts_ke_client.c`, `nts_ke_session.c`, `nts_ntp_client.c`, `nts_ntp_auth.c` | Compare pinned ntpd-rs/NTPsec behavior and controlled interoperability; review maintained TLS/AEAD library code. |
| Regression/history | `sourcestats.c`, `regress.c` | Analytic trajectories, independent high-precision reference and bounded differential traces. |
| Source selection/combination | `sources.c` | Verify interval majority, minimum agreement, principal hysteresis and distinct offset/frequency weighting. |
| Discipline/accounting | `reference.c`, `local.c`, `sys_generic.c` | Compare requested versus acknowledged corrections; replace Unix integration with qualified Windows adapters. |
| Source lifecycle | `ntp_sources.c`, scheduler/resolver paths | Inspect endpoint changes, cancellation, retry, identity and generation ownership. |

Use the [pinned upstream testing-tool reference](../../.agents/skills/testing/references/chrony-upstream-tools.md)
alongside that process. P1/S1.4–S1.5 can select a small clknetsim/Chrony trajectory
cohort through the existing pure event seam; compare healthy/asymmetric-delay/
majority-loss cases with independent truth and a challenged comparator. P1/P2
can adapt relevant chrony-fuzz testcase ideas to existing Rust targets after
rights, framing, forwarding/reset and finite-resource qualification. Its patched
origin/authentication/SIV/TLS outcomes supply no acceptance oracle. Keep the
current Chrony pin, admitted libFuzzer lanes, 12-core tool budget and narrower
lane limits. CHECK-6/7/8/10/19/20/25/26/27 keep their existing stage meanings;
source-only review neither runs these tools nor closes an implementation gate.

For each bounded component, the implementer must:

1. Read the exact source bodies, relevant callers, tests, notices, known issues
   and fixes. Evaluate at least one credible alternative where it can change the
   reuse decision; ntpd-rs and NTPsec are comparison candidates, not admitted
   dependency graphs or replacement controllers. Record unavailable evidence.
2. Write the required behavior and independent oracle **before** translating or
   changing it. Do not use the production algorithm to generate its own expected
   answers. Chrony parity and upstream test suites are supplemental evidence.
3. Record a port ledger: project/version/immutable revision, URL/hash, file and
   function, grant/notices, destination owner, retained behavior, test provenance,
   suspected defects, deviations and last upstream review. Keep corresponding
   source/build obligations and brand-asset notices separate.
4. Choose and justify reuse/translation, adapted reuse, or a new implementation
   against correctness, attack surface, resource bounds, Windows fit and
   maintenance. “New Rust” or “widely used upstream” proves neither safety nor
   better performance. Preserve derivation history and the GPL-2.0-only decision;
   rewriting or moving code to another process is not an automatic licence escape.
5. Preserve a reproducer for a bug and investigate differential disagreement:
   port, reference, fixture or assumptions may be wrong. Make a minimal causal
   repair and establish independent RED/healthy-control/GREEN where practical.
6. For a claimed improvement, use [optimize-rust-performance] and
   [qa-performance-resources]: predeclare metric/guard metrics, compare frozen
   baseline/candidate on identical useful workloads, retain raw samples and
   reject unsupported gains. Never weaken validation, precision, uncertainty,
   resource caps or Windows protections to win a benchmark.

Reused and newly written code both need varied applicable unit, contract,
property, differential, fuzz/adversarial, lifecycle, fault/recovery, load and soak
evidence. No project is presumed bug-free or vulnerability-free. Material changes
to algorithm semantics, trust, requirements or incompatible reuse use OD-04;
routine compatible repairs within accepted contracts continue.

Primary reading for protocol facts: [RFC 5905](https://www.rfc-editor.org/rfc/rfc5905.html),
[RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html), their current errata, the
[Chrony project](https://chrony-project.org/) and
[ntpd-rs documentation](https://docs.ntpd-rs.pendulum-project.org/).
Pin actual implementation sources during each evaluation. This plan's reference
check is not a source audit or dependency admission.

### 4.1 Apply the Chrony and NTPsec mechanism assessment

The [source assessment](../../tasks/s0.1-protocol-comparison.md#chrony-and-ntpsec-mechanism-assessment)
retains Chrony for the coherent estimator/controller and adds NTPsec as a bounded
protocol/operational comparator alongside ntpd-rs. Agreement among these projects
is supplemental evidence, not independent numerical or RFC truth. Keep current
S1.3 qualification first; the external proposal's priority order does not move
discipline ahead of its selection prerequisites or reopen qualified pure kernels.

| Existing workstream / owner | Added integration obligation and independent observation |
| --- | --- |
| S1.2 consumers → S1.3/S1.4, numerical owner | Carry estimate reference time, observation identity/age and distinct uncertainty terms through common-time projection. Repeated selection creates no fresh evidence; uncertain updates and drift changes have declared trajectories. CHECK-7/8/14. |
| S1.3 selection, then S1.4 discipline | Finish eligibility/majority → principal hysteresis → compatible combination before correction. Compare stable and remapped physical traces for known/refused/unknown effects; distinguish isolated anomalies from fresh sustained agreement without adopting another controller. CHECK-7/8/10. |
| P1 model → S2.1 transport, numerical/engine owners | A permanent admissible route-delay increase plus spikes reaches bounded relearning/reacquisition; a route exceeding fixed limits stays diagnosed unavailable. Qualify association port isolation/lifecycle under §7.3. No threshold relaxation or copied quantile default. CHECK-6/7/11/27. |
| S2.1–S2.4, engine/protocol owners | One scheduling policy enforces per-operation earliest times, per-source/aggregate budgets and current generations. Flapping/refresh/KE success with failed protected UDP cannot create storms or reset retry success incorrectly. CHECK-6/9/21/27. |
| S2.2–S2.4, protocol/security owners | Fragment/coalesce KE records, preserve complete-message atomic publication, and inspect actual outgoing packets through cookie exhaustion, failed/cancelled KE and restart. A failed replacement preserves only still-valid old state; an NTS-required sender cannot emit plain fallback. CHECK-6/9/17/27. |
| S2.3/P3/P4, persistence/platform owners | Qualify [restoration validity](../windows-time-architecture.md#1211-restoration-validity) independently for drift, optional history and NTS state, including a healthy warm restart. Existing bounded status and diagnostic budgets remain required. CHECK-9/11/14/15/17/25. |

Before each dependent implementation, freeze scenario bounds, expected transitions
and source/function provenance in its existing task. This amendment selects no
new numerical constants, crypto graph, full-history persistence or Windows effect.

### 4.2 Apply the selected leap policy

[NV-LP-001](leap-second-policy.md) and
[architecture §10.5](../windows-time-architecture.md#105-leap-seconds-and-time-scales)
select the design; implementation and native qualification remain pending. Use
the [S1.4 task](../../tasks/s1.4-leap-policy.md) for its bounded contracts and case
matrix. Preserve section 7's current Core checkpoint and existing execution holds.

| Existing stage / owner | Required handoff and observable exit |
| --- | --- |
| S1.4 leap child; domain/core | Use the [explicit pure-leap entry conditions](../../tasks/s1.4-leap-policy.md#11-entry-conditions-after-the-current-core-checkpoint) after the current Core checkpoint. Keep immutable historical offsets separate from future coverage and the effective-dated continuous-UTC rule. All-LI=0 remains usable; local knowledge drives the event guard, never LI-majority event learning. Exercise absent/expired metadata, unknown coverage and the 2027 no-impulse boundary. CHECK-7/25/26 and policy CHECK-6/8/11/14. |
| P2; protocol/engine | Carry raw LI, source-scale provenance, the whole possible T1–T4 span and current policy/mapping generations into admission. Reject a contradictory observation without resetting healthy peers. Unknown future coverage permits same-segment tracking with a qualifier outside possible-event guards. CHECK-6/7/8/11/14/25. |
| S0.4/P4 and W11-W02; platform/broker | Qualify kernel-only explicit leap execution, process presentation, mapping, finite guard/cancellation and fresh residual recovery. No extra scheduled leap, global leap-setting change or synthetic ±1-second correction. CHECK-10/11/12/27; native assumptions remain open. |

The authenticated complete release carries the reviewed dataset; no runtime leap
file, downloader or additional trust root is selected. Expiry does not erase
history or create a synchronization shutdown after the continuous rule applies.
Neither existing fixture results nor upstream source inspection closes these gates.

### 4.3 Apply the Hifitime verification lessons

The [critical disposition](../supporting-reviews/hifitime-lessons.md) verifies the
supplied recommendations against pinned upstream bodies and current NevroTick
owners. Apply its semantic/reachability refinements to existing OD-10 work; keep
§7's current product order and post-V1 formal deferral; preserve completed proof subscopes and execution holds.

| Existing owner | Disposition and observable next action |
| --- | --- |
| S1.1c; CHECK-7/8/25 | Review required input/output/error relationships and actual operation reachability. Close the public constructor and constructor-to-consumer composition through the existing isolated verifier-repair checkpoint; code generation or a valid-window consumer proof cannot close raw admission. Record exact expected/selected/completed proof scope and meaningful source defects/restoration. |
| S1.4/LP-C01; CHECK-7/8/25 | Reuse the recorded qualified scalar, calendar-helper and coverage-prefix leaves while their proof inputs remain valid. Retain remaining constructor/ledger/traversal/final-interpretation obligations for post-V1; do not restart closed leaves or any formal work before V1. |
| S1.4/LP-C02; CHECK-15/23/25/26 | Preserve complete input/output and metadata comparison plus failed-replacement preservation. Existing suffix/raw-input controls already cover the upstream prefix-comparison weakness; add only a concrete missing behavior. Provenance remains distinct from mathematical/lifecycle proof. |
| S1.2/S1.3 and later conversion/platform owners; CHECK-7/8/25, CHECK-10 where applicable | Pair inverse/round-trip laws with independent epoch/unit/scale answers and actual machine arithmetic. Reach custom trait/iterator bodies and sequence laws when such semantics exist; no speculative public API or duplicate campaign for derived comparisons. |

The [S1.1c reconciliation](../../tasks/s1.1-time-domain.md#hifitime-recommendation-reconciliation--5-november-2026)
and [S1.4 reconciliation](../../tasks/s1.4-leap-policy.md#hifitime-recommendation-reconciliation--5-november-2026)
carry these assignments. Retain exact Q32/Q33, explicit failures, bounded immutable
leap knowledge and offline import. Integer display decomposition is conditional
on an actual consumer with a frozen quantization/range/output contract. No
Hifitime/SOFARS dependency, saturation policy, live provider, astronomical scope,
new verifier mode or CI gate is selected. UI-M0 deferrals and native qualification
remain unchanged.

### 4.4 Apply Windows component reuse

**5 November 2026 documentation integration:** use the source-bound
[architecture reuse register](../windows-time-architecture.md#1862-windows-component-reuse-and-binding-coverage)
and [Windows admission rules](../windows-time-development-hardening.md#711-windows-api-and-wrapper-admission).
The current UI already uses `windows-sys`; broader Windows adapters remain
planned. Keep the OD-13-selected Slint UI direction and its Win32 reference,
engine Tokio route, service-wrapper
dispositions and portable domain/protocol owners. This handoff refines existing
work, selects no dependency/toolkit and changes no current Core next task or hold.

Before a dependent adapter is implemented, its owner records one small mapping:
operation -> selected published crate/API/features and source -> remaining
NevroTick invariants -> independent valid/failure observation -> disposition.
Source presence, publication/archive parity, target build and native behavior
remain separate evidence. Reuse qualified mappings when unchanged; do not
restart a repository-wide library survey for each slice.

For Windows services, use the [implementation comparisons](../supporting-reviews/windows-service-security-and-ipc.md)
to select a matching operation and healthy/refused pair. Record the upstream
symbol and licence, the local difference and the final observer. For a lost
reply, distinguish original Core publication from the Broker's durable outcome.
These are inputs to the existing W11, S2 and D2 tasks. Execution order is unchanged.

| Existing consumer / owner | Next bounded action and trigger | Observable exit / disposition |
| --- | --- | --- |
| S0.2/S0.3, P2–P4; W11 platform/IPC/network/clock owners | At the next dependent adapter, consume [W11 task §4.29](../../tasks/windows11-integration.md#429-windows-component-reuse-routing--5-november-2026). Map generated APIs and compatible wrappers before considering handwritten bindings. | Exact API/type/error/lifetime coverage and remaining product owner are explicit; CHECK-26/27 admission and the relevant native CHECK remain open until exercised. Microsoft plural services stays held; Mullvad stays a candidate. |
| ST-W01/ST-W04; storage/dependency/security | Before the VBS-dependent construction/provider freeze, resolve the absent REQUIRE/PREFER flags in the planned 0.62.2 projection via [storage task §6.7](../../tasks/windows-protected-storage.md#67-windows-binding-coverage-and-reuse--5-november-2026). | Source/API coverage card identifies compatible published binding or bounded pinned generation, then separate actual-key/native support evidence; no silent software fallback, probe execution or storage-pause release. |
| Concrete registry consumer; platform or UI owner | Compare `windows-registry` only when that existing settings/state slice needs it. | A smaller admitted adapter preserves access/DACL, value-size bounds and recoverable effects; otherwise retain the narrow current-binding approach. No generic registry layer is scheduled. |
| S0.5/P5; UI/dependency/accessibility | Follow [the conditional toolkit record](../../tasks/s0.5-ui-comparison.md#conditional-windows-toolkit-candidates--5-november-2026) only for a concrete issue preventing OD-13-selected Slint delivery and its bounded revisit decision. The current S0.5/GUI handoff supersedes completed preparation in the historical UI-M0 M0-SL queue. | Reuse the retained Reactor/Slint pilot observations; any changed candidate still needs equivalent fixture, lifecycle/error, accessibility, runtime/MSIX and mitigation evidence. No automatic Reactor/window migration or general toolkit reselection. |
| S5.3; UI/diagnostics | At export implementation, use [UI reuse handoff](../../tasks/ui-m0.md#windows-component-reuse-handoff--5-november-2026) and recheck actual `windows-pickers` publication. | Selected ordinary-UI picker preserves cancellation/errors, redaction and safe bounded writes; the reviewed placeholder release provides no implementation evidence. |

The [grouped backlog](../../tasks/development-backlog.md#windows-component-reuse-at-existing-stage-entry)
retains these entry conditions. Windows/fuzz/storage execution holds and UI-M0
D1–D3 deferrals remain separate. Existing CHECK-21/22/26/27 and ST-T owners
supply checks at the selected boundary; optional candidates are not first-release
blockers. No saving in time, memory or binary size is claimed before measurement.

### 4.5 Apply the ntp_usg comparison

**11 November 2026:** the [pinned assessment](../supporting-reviews/ntp-usg-reuse-assessment.md)
adds concrete comparison cases under existing contracts. Treat ntp_usg as a
secondary test-design source; retain the selected Chrony estimator/controller,
current §7 queue and completed bounded receipts. No donor dependency, numerical
law, provider/runtime, platform or tuning constant is selected.

| Existing owner | Refinement before the dependent integration |
| --- | --- |
| [S0.1/P2 protocol](../../tasks/s0.1-protocol-comparison.md#ntp_usg-comparison-handoff--11-november-2026); CHECK-6/8/9/17/27 | Check RATE interval direction and correlated KoD at the actual continuous caller and next-send guard. A correct one-shot helper is insufficient. |
| [S2.2 association/receiver](../../tasks/engine-transport-pilot.md#paired-acceptance-evidence--planned-not-run); AC-04, CHECK-6/8/9/17/21/25/26/27 | Compose a protected exchange using admitted primitives and independent expectations; run repeated inventory/control sequences with count and aggregate-byte bounds. Preserve the accepted zero-replacement/reuse decisions and the full KE/consumer exit. |
| [S1.3/S1.4 consumers](../../tasks/s1.3-source-selection-readiness.md#ntp_usg-consumer-integration-refinement--11-november-2026); CHECK-7/8/10/11/14/25/27 | Carry identity/age/uncertainty to publication; require controller-driven independent plant trajectories for convergence claims. Native effects retain the existing P4 owner. |
| §8 performance and S0.1 graph/feature owners; CHECK-21/26/27 as reached | Adapt stage/pipeline benchmark structure only for a concrete measurement question. Preserve exact tested feature/target rows; reconcile file grants and nested crypto features before any future reuse. |

These cases refine existing exits; a written scenario closes no CHECK or
implementation gate. Preserve all execution holds and post-V1 formal deferral.

### 4.6 Apply the chrony/NTPsec non-core literature

**13 November 2026:** [OD-18](../nevrotick-owner-decisions.md#22-od-18--literature-derived-qualification-before-v1)
and [LIT-0](../../ROADMAP.md#lit-0--literature-derived-qualification-before-v1)
put inexpensive additional tests/cases before the actual V1 release. The
[detailed research handoff](../supporting-reviews/chrony-ntpsec-noncore-research.md)
records evidence limits, concrete cases and longer-work prerequisites. Preserve
the current §7 queue and existing requirement owners; this adds bounded checks
at their dependent checkpoints, not a second acquisition or policy plan.

| Existing owner | Before-V1 work and observable boundary |
| --- | --- |
| [W11-W01/S2.1](../../tasks/windows11-integration.md#w11-w01-preserve-packet-timestamp-provenance); CHECK-6/11/21/27 and affected CHECK-7/25 | Test actual measurement invariance under processing delay and coherent send-completion variation. The engine task records source versus executed evidence. Required acquisition provenance remains a V1 obligation. |
| [Publisher R collector](../../tasks/server-catalogue-and-statistics.md); DATA-01/24 | Extend actual snapshot import/diff rejection cases for forged independence, time-quality and approval claims. A matching input digest cannot create publisher approval or client authority. |
| [TA-C01/04/06/07/08/10/13/14](../../tasks/time-assurance-integration.md#4-independent-acceptance-cases) | Prepare/refine independent inputs, healthy neighbors and forbidden effects now. Exercise applicable V1 Roughtime and shared consumers before their P2/P7 exit under OD-02's 27 November clarification. Absent post-V1 Khronos/Ananke consumers retain their later execution prerequisites; fixtures supply no implementation pass. |
| Existing P4 correction/recovery and S0.1/S2.2 polling/NTS owners; CHECK-6/8/9/10/12/15/17/21/27 | Reuse adequate current cases; retain restart-authority, actual next-send/backoff, cookie lifecycle and aggregate-budget regressions before relevant V1 acceptance. A one-shot helper does not qualify an absent continuous caller or privileged effect. |

Case preparation for a future mechanism does not require implementing it before
V1. Do not create a mock TPKI protocol to manufacture a pass. New TCA
infrastructure, NTxMon/live assignment and optional timestamp optimizations remain
conditional work under the roadmap's longer-work table and named owners.
Post-V1 NTS-SRV-C01 → MATH-C01 → TRUST-C01 → MT-C01 → CLK-C01 → PQC-C01 → KHR-C01 → GEO-C01 → Android and the separate
CHR-0 replacement retain their existing gates. RGT-C01 is now V1 P2/P7 and
remains a prerequisite to later CHR-0, without activating it. Formal/native/fuzz/storage/UI
holds and ordinary coverage/mutation/release obligations retain their scope.

The [13 November Tychron full-text assessment](../supporting-reviews/tychron-fulltext-assessment.md)
adds specific offset/asymmetry, adaptive-filter and fair-comparison cases to
existing MATH-W04/W05 and the [S1.3 handoff](../../tasks/s1.3-source-selection-readiness.md#tychron-full-text-research-handoff--13-november-2026).
Prepare the cases under LIT-0; run the estimator comparison after actual V1.
Its source-scoring observations remain advisory inputs under DATA/R/C owners,
without importing the paper's pool, constants or authentication description.

### 4.7 NTPv5 and F323 research disposition

**21 November 2026:** David requested documentation of the preceding software
comparison and improvement recommendations. The
[pinned assessment](../supporting-reviews/ntpv5-benefits-and-adoption.md) and
[existing protocol task](../../tasks/s0.1-protocol-comparison.md#ntpv5-and-f323-research-handoff--21-november-2026)
retain the findings and conditional owner/check map. F323 over NTPv4 + NTS is the
proposed narrower benefit experiment; a full NTPv5 adapter is a separate candidate
requiring an exact compatible draft and its own admission contract.

**Disposition:** the linked task records the completed documentation/source review;
experiments, implementation, interoperability and benefit measurements
remain unselected and unexecuted. Keep the NTPv4 + NTS baseline and DEC-1 Core.
This does not add a V1 exit, import a ready implementation item into §8.4's
hardening queue, or make the proposal an automatic MATH-0 assignment. Current
§7 records the qualified W11-W08 portable catalogue/routing checkpoint and
its delivery and retention continuation. The accepted post-V1 order is NTS-SRV-0 → MATH-0 →
TRUST-0 → MT-0 → CLK-0 → PQC-0 → Khronos/Ananke → GEO-0 → Android; native, fuzz, storage, UI and
formal-work restrictions retain their existing scope.

If a later bounded experiment is selected, first freeze its hypothesis, exact
endpoint/protocol/draft, ownership, independent oracle, limits and exit in the
existing protocol/Engine task. Revalidate the source pins then; route numerical
history and Windows mapping changes to their existing owners. A documented
comparison supplies neither measured accuracy nor production sample eligibility.

## 5. Required skill reading and use by phase

The repository's skills supply implementation and verification methods. Reading
them is mandatory where assigned below; successful execution and evidence, not
reading alone, establish quality. Prefer these repository skills over overlapping
plugins. Read full `SKILL.md` files and their triggered references, not only names
or summaries. Reuse already-read unchanged guidance within a continuing task.

### Development lifecycle and skill ownership

The lifecycle below repeats within the product phases P0–P7; it is not another
product roadmap or a compulsory sequence for every small edit. Select the
required stage, phase and changed-guarantee skills together. Architecture,
security, dependencies and integration can recur after P0. The development
coordinator owns the whole change; [qa-test-orchestrator] coordinates its
verification portion. Each stage produces actual decisions, source, artifacts
or evidence before the corresponding acceptance claim.

| Lifecycle stage and skill owners | Required work and useful delegation |
| --- | --- |
| Scope, investigation and planning — [plan-code-change]; [plan-architecture] for uncertain ownership | Reconcile the request, current source/task, accepted decisions, dependencies and next bounded outcome. Parallel read-only investigations may map separate owners or upstream evidence; the coordinator selects the executable stage and integrates their findings into one plan. |
| Architecture, threat model and contracts — [plan-architecture], [plan-threat-model], [implement-rust-contracts], affected security skills; [plan-independent-review] at its trigger | Trace producer → state → consumer/effect; settle interfaces, units, invariants, error/effect/lifecycle contracts and attacker paths/control owners. Independent design/security proposals may run in parallel; one owner reconciles shared decisions before dependent implementation. Review substantial plans and use NV-DEC-001 for material unresolved choices. |
| Dependency and environment preparation — [dependency-updates]; [manage-windows-sandbox] or [wsl-cleanup] only within their triggered, authorized scope | Establish the exact dependency/features/licence/toolchain cohort and actual execution/resource prerequisites. Prepare only admitted graphs and owned environments, preserving dependency-age policy and all holds. Assign one writer to lockfiles, tool policy and each mutable lab; independent source/licence research may proceed alongside it. |
| Implementation and refactoring — [implement-rust], [implement-rust-contracts], changed-boundary security skills; [implement-windows-service], [implement-native-ui] + [implement-slint], or [evolve-data-contracts] as applicable | Implement bounded real producer/consumer paths with checked private invariants, explicit types, safe error/resource ownership and current effect guards. Characterize behavior before a behavior-preserving refactor; handle intentional contract changes explicitly. Delegate independent components behind settled interfaces, with separate write/output scopes and their own relevant checks. |
| Diagnosis and repair — [implement-rust], [qa-failure-triage]; [rust-compiler-errors], [rust-borrow-semantics], [rust-send-sync] for actual diagnostic mechanisms | Reproduce the symptom, trace the first failing boundary, distinguish product/oracle/fixture/environment causes and make the smallest causal repair. Independent investigations may test separate hypotheses; serialize competing edits to the same owner. Retain failure and healthy controls, then verify affected consumers. |
| Measured optimization and CPU dispatch — [optimize-rust-performance], [implement-cpu-dispatch] when baseline admission or dispatch changes; [qa-performance-resources] | Measure a real workload and dominant cost before changing code or concurrency. Preserve correctness, numerical meaning, resource bounds and the x86-64-v3 policy. Delegate independent profiling or optimization slices; serialize contending measurements and compare equivalent baseline/candidate conditions. |
| Integration and compatibility migration — [evolve-data-contracts], affected Rust/service/UI/security owners and [qa-integration-tests]/[qa-contract-tests] | Connect actual producers, adapters and consumers; implement the agreed version/state/lifecycle transition and recovery/rollback behavior. Assign every cross-worker seam, inspect combined source/artifacts and exercise affected integrated paths. Component results retain their scope until the combined candidate is verified. |
| Build, package and release preparation — [maintain-windows-metadata], [security-build-deployment], affected dependency/service/security owners and [qa-package-artifacts] | Prepare the complete hardened MSIX, service/helper provisioning, metadata, shipped/signing inventory and install/update/recovery behavior under the existing delivery decisions. Independent source/metadata/package work can proceed when interfaces are settled; one owner controls each package/signing output. Preserve source, submitted and delivered identities, actual trust/lifecycle gates and David's submission/public-release authority. |
| Verification, independent review and qualification — phase-required/triggered QA leaves, [qa-test-planning], [qa-regression-selection], [qa-test-orchestrator] when needed, [qa-independent-review]/[qa-final-qualification] at prescribed exits | Design and execute complementary positive/negative/boundary, property/model, mutation, fuzz, security and other required strategies from the matrix below. Tie independent expectations to actual consumers and effects. Reconcile every obligation on the integrated candidate; reviews and test counts do not substitute for implementation or missing evidence. |
| Documentation, handoff and resume — [plan-code-change], [qa-context-checkpoint]; [qa-pre-commit] for staged-candidate review or authorized commit preparation | Update existing canonical/task records with actual decisions, implemented artifacts, source/patch identity, results, incomplete work, live effects, budgets and next action. Reconcile worker completion and integration before reassignment. Resume the next ready dependency under existing authorization, retaining required review, signing and release boundaries. |

### Checkpoint skill application

At milestone entry and each meaningful stage transition, explicitly list the
required lifecycle, common, product-phase and triggered skills **before affected
work**. Apply their full procedures and triggered references; naming or reading
a skill proves no application. Each delegated owner returns its stage deliverable
and evidence. The coordinator reconciles actual candidate, interfaces,
write/resource owners, patch/integration status, live work and spent budgets
before dependent work. Use [development delegation](#development-delegation),
[qa-subagent-dispatch] and [qa-context-checkpoint] where triggered.

Keep one compact record in the **existing task**, using:
`stage | skill/path + requirement/trigger | concrete action | evidence/status | gap owner/next condition`.
Before each stage, record the intended action and evidence. For behavior or
verification changes, name the actual consumer, a healthy case, an independently
chosen refusal and the target that can observe both.
Record the candidate, executed checks, unmet conditions and next action in
the same entry. Reload it after compaction or handoff. Reconcile actual files,
index, running work and budgets before continuing. Small edits need only a
short entry. Reuse evidence under the existing testing contract.

Account for every due obligation: **planned**, **executed with result**,
**qualified evidence reused**, **blocked/incomplete**, **N/A with applicability
evidence**, or **deferred by cited accepted decision**. Missing implementation,
tools, environment or permission is not N/A for an applicable requirement.
Required failures/skips/holds stay open; continue independent authorized work.
Full-phase review checks omitted required methods and underlying evidence.

Explicitly reconcile [qa-structured-fuzzing] at P1/P2 and P3 framing/decoding
seams, plus architecture-required conversion/migration/error targets. Record
actual consumer/invariant, admitted target/harness, independent oracle,
accepted seed/fault controls, finite resources and result/replay evidence.
Use [state-guided fuzzing](../../.agents/skills/testing/qa-state-guided-fuzzing/SKILL.md)
only for its concrete state/history search gap. Preserve the scoped AES fuzz
no-retry hold and wire-target admission restrictions in section 7/`TOOLING.md`;
neither grants a blanket fuzz exemption or permits another runner/agent bypass.

Keep one bounded milestone and fixed exit. Focused repair checks precede frozen
expensive qualification; full gates remain at their declared exits. Do not impose
a full campaign on every edit, repeat blocked attempts without changed cause,
or waive gates through renamed scope. Preserve existing evidence/acceptance rules.

Apply [OD-22](../nevrotick-owner-decisions.md#26-od-22--sanitizer-qualification-cadence)
through [qa-sanitizer-qualification]: routine sanitizer execution follows coherent
module completion and candidate freeze. Keep focused development checks and any
named early diagnostic/admission prerequisite. The existing module task records
applicable affected families, actual instrumented consumers, controls, evidence
and gaps; P7 reconciles the complete applicable V1 matrix. Reuse qualified evidence
only with immutable references and justified unchanged identities. Missing tools,
product instrumentation or held required execution stays incomplete, not N/A.
This schedules qualification without changing section 7's ready source work or
lifting any execution hold.

Apply [additional applicability guidance](../windows-time-development-hardening.md#954-additional-sanitizer-and-hardening-applicability)
when a target, contract or coverage question makes another mechanism relevant.
Keep native-product and portable-analysis scopes distinct. Define DFSan models
or RTSan prohibited-operation boundaries before their conditional qualification;
preserve permitted error-path allocations and separate timing evidence. Existing
CFG/CET owners continue required build/startup integration during implementation.
An unselected research candidate creates no automatic V1 campaign.

### Common requirements for every phase

- The development coordinator reads [plan-code-change], maps lifecycle/phase
  work and assigns the applicable architecture, implementation, security and
  environment owners before selecting checks. Apply [qa-environment-preflight],
  [qa-test-planning], [qa-regression-selection] and the
  [testing contract](../../.agents/skills/testing/CONTRACT.md) to verification.
  Use [qa-test-orchestrator] when coordinating the phase's multiple
  evidence layers. Each worker reads and applies the skills for its own changed
  guarantee, returning requirement-linked evidence; the coordinator reconciles
  all due obligations and combined-candidate acceptance.
- Every Rust implementer reads the two implementation skills and contract
  reference in section 3, plus [qa-contract-tests] and [qa-static-checks]. Before tests, read [qa-positive-paths],
  [qa-negative-paths] and [qa-boundary-edge-cases] to establish useful accepted
  controls, rejection cases and exact boundaries. These inform case design;
  they do not require three separate test suites.
- After **every phase**, including P0 experiments and intermediate executable
  slices, use the applicable testing skills in the table, then
  [qa-final-qualification]. Every full phase exit also uses
  [qa-independent-review] against the integrated candidate. A substantial plan
  or revised gate uses [plan-independent-review] before dependent implementation.
- Record skills read, why each applies, commands/observations, selected and
  executed counts, first failures, actual results and gaps. Missing required
  environment or failed/skipped/cancelled checks leave the affected phase open.
  Continue independent work; do not claim a phase exit or silently waive a gate.
- Security work also reads the [security contract](../../.agents/skills/security/CONTRACT.md).
  Qualification of native enforcement, protected persistence/resources, or
  firewall/service/event integration loads respectively
  [native proof](../../.agents/skills/security/references/native-proof.md),
  [persistence and resources](../../.agents/skills/security/references/persistence-and-resources.md),
  or [Windows host integration](../../.agents/skills/security/references/windows-host-integration.md).

### Phase-specific mandatory reading

Each row adds to the common requirements. Security/implementation leaves apply
to the owner performing the named subtask; a protocol worker need not load an
unrelated UI leaf. Testing leaves are used at the corresponding acceptance seam
and again at closeout when relevant evidence has changed.

| Phase | Before implementation or investigation | Required testing skills for its exits |
| --- | --- | --- |
| **P0 — foundations** | [plan-architecture], [plan-threat-model]; S0.1: [dependency-updates], [security-build-deployment], [security-crypto-secrets]; S0.2/4: [security-windows-privileges] and [implement-windows-service] for SCM/lifecycle; S0.3: [security-local-ipc]; S0.5: [implement-native-ui], [implement-slint], [security-native-ui]; S0.6: [security-build-deployment]; S0.7: affected security owner. | [qa-static-checks] for graph/tool gates; [qa-security-boundaries], [qa-integration-tests], [qa-state-concurrency-lifecycle], [qa-fault-recovery] for native experiments; [qa-performance-resources] for baseline budgets; S0.5 [qa-accessibility]/[qa-visual-dpi]; S0.6 [qa-package-artifacts]. Review source-only S0.1 as source evidence, not a native pass. |
| **P1 — deterministic core** | [security-protocol-inputs], [security-build-deployment]; [dependency-updates] for new graph; Chrony port/simulator and numerical/protocol references. [plan-architecture] fixes domain/state owners; section 3 contracts apply throughout. | [qa-unit-tests], [qa-component-tests], [qa-contract-tests], [qa-property-based-testing], [qa-golden-fixture-parity], [qa-adversarial-inputs], [qa-structured-fuzzing], [qa-static-checks], [qa-coverage-gap-analysis], [qa-mutation-testing]; [qa-model-based-testing] for abstract discipline/holdover transitions. Apply numerical/resource measurements to actual core workloads. |
| **P2 — NTP/NTS acquisition** | [security-protocol-inputs], [security-crypto-secrets], [security-privacy-logging], [dependency-updates]; [plan-threat-model] for destinations/trust/recovery; [security-windows-privileges] for service/native retrieval owners; Rust/Windows boundary reference for native jobs. | [qa-component-tests], [qa-contract-tests], [qa-integration-tests], [qa-security-boundaries], [qa-adversarial-inputs], [qa-structured-fuzzing], [qa-golden-fixture-parity] for protocol/crypto vectors, [qa-state-concurrency-lifecycle], [qa-fault-recovery], [qa-performance-resources], [qa-static-checks]. Preserve critical-file coverage/mutation gates. |
| **P3 — services, IPC, persistence** | [implement-windows-service], [security-windows-privileges], [security-local-ipc], [security-protocol-inputs], [security-privacy-logging], [evolve-data-contracts]; service adapter, strict boundary and Windows-memory references. | [qa-contract-tests], [qa-integration-tests], [qa-security-boundaries], [qa-state-concurrency-lifecycle], [qa-fault-recovery], [qa-adversarial-inputs], [qa-performance-resources], [qa-static-checks]; [qa-structured-fuzzing] for actual framing/decoding. |
| **P4 — real Windows discipline** | [security-windows-privileges], [security-local-ipc], [security-protocol-inputs], [security-privacy-logging], [security-build-deployment] for takeover/restoration; [security-crypto-secrets] for newly connected recovery/cache paths; service adapter, Chrony accounting, Windows evidence and Windows-memory references. | [qa-integration-tests], [qa-contract-tests], [qa-state-concurrency-lifecycle], [qa-fault-recovery], [qa-security-boundaries], [qa-model-based-testing], [qa-e2e-tests], [qa-performance-resources]. Use [qa-package-artifacts] for installed handover/lifecycle effects. |
| **P5 — production UI** | [implement-native-ui], [implement-slint], [security-native-ui], [security-local-ipc], [security-privacy-logging]; [security-windows-privileges] for helper flows; [evolve-data-contracts] for live snapshot/settings compatibility; design/brand references and D1–D3 re-entry rules. | [qa-component-tests], [qa-contract-tests], [qa-integration-tests], [qa-e2e-tests], [qa-accessibility], [qa-visual-dpi], [qa-i18n-localization], [qa-performance-resources], [qa-security-boundaries]. Restore full requirements at their triggers; none are retroactive UI-M0 blockers. |
| **P6 — hardened complete package** | [maintain-windows-metadata], [security-build-deployment], [security-windows-privileges], [security-local-ipc], [security-crypto-secrets], [dependency-updates], [evolve-data-contracts] for version/migration/rollback; [security-privacy-logging] for packaged event resources; signing and mitigation authorities. | [qa-package-artifacts], [qa-security-boundaries], [qa-integration-tests], [qa-e2e-tests], [qa-fault-recovery], [qa-state-concurrency-lifecycle], [qa-static-checks], [qa-performance-resources], [qa-black-box-acceptance]. |
| **P7 — exact release candidate** | [security-build-deployment] and the affected security owners; [qa-test-orchestrator] reconciles the full matrix. Re-read changed contracts/decisions, not the whole pack indiscriminately. | [qa-coverage-gap-analysis], [qa-regression-selection], [qa-mutation-testing], [qa-static-checks], [qa-sanitizer-qualification], [qa-e2e-tests], [qa-package-artifacts], [qa-performance-resources], [qa-accessibility], [qa-visual-dpi], [qa-i18n-localization], [qa-black-box-acceptance], [qa-independent-review], [qa-final-qualification]. Reuse unchanged qualified evidence with an explicit identity argument. |

UI-M0 history stays on its existing task; the selected Slint migration uses the
existing [S0.5 amendment](../../tasks/s0.5-ui-comparison.md#ordered-work-and-observable-exits): [implement-native-ui], section 3 Rust/contracts,
applicable [qa-component-tests]/[qa-contract-tests]/[qa-static-checks],
[qa-i18n-localization] for affected catalog and presentation paths, native
memory guidance and M0 observations. Full P5 reading/testing does not activate
D1–D3 early merely because an agent is working on the fixture UI. Read
[dependency-updates] for the newly selected Slint graph; apply full
accessibility/display qualification at the existing claim/re-entry checkpoints.

### Conditional skills and references

These are **mandatory when the trigger occurs**, not an invitation to run every
tool on every change.

| Trigger | Read and apply |
| --- | --- |
| Measured bottleneck or explicit optimization | [optimize-rust-performance] with [qa-performance-resources]; benchmark/profiler measurement reference. |
| CPU baseline admission or runtime feature dispatch | [implement-cpu-dispatch]; [optimize-rust-performance] for measured path selection. Preserve x86-64-v3 and qualify actual process/OS admission. |
| Unknown producer-to-consumer/effect path | [qa-data-flow-analysis]; its CodeQL reference when the source path cannot otherwise be established. Tool extraction coverage limits remain explicit. |
| Coherent module completion, V1 release reconciliation or a named early sanitizer diagnostic/prerequisite | [qa-sanitizer-qualification] and only its applicable manuals; use [hardening §9.5.3](../windows-time-development-hardening.md#953-sanitizer-qualification-at-module-completion-and-before-v1) and [additional applicability §9.5.4](../windows-time-development-hardening.md#954-additional-sanitizer-and-hardening-applicability). Keep ordinary development checks, separate native/analysis scopes, mechanism/product evidence and existing execution holds; route deployment protections to their existing owners. |
| A failure, regression or disputed result | [qa-failure-triage]; [qa-system-stabilization] for a bounded failure spanning stages or unclear dependencies. Preserve first failure and healthy control. |
| Requested independent audit of a commit, range or PR | [qa-independent-commit-audit](../../.agents/skills/testing/qa-independent-commit-audit/SKILL.md). Freeze the reviewed candidate and reconcile specialist and judge evidence. |
| New or materially revised skill, or demonstrated agent workflow failure | [qa-skill-evaluations](../../.agents/skills/testing/qa-skill-evaluations/SKILL.md). Use a bounded representative case and independent outcome checks. |
| Useful independent development slices, multiple delegated owners or interrupted work | [plan-code-change] and [development delegation](#development-delegation); [qa-subagent-dispatch]/[qa-context-checkpoint] as triggered. One record, exclusive mutable ownership and integrated acceptance. |
| Wire/persistence/version/units/validation acceptance changes | [evolve-data-contracts] with [qa-contract-tests], including old/new consumer and interrupted-migration cases. |
| Windows product/package/distribution metadata, manifests or generated resources | [maintain-windows-metadata], affected build/deployment owners and [qa-package-artifacts]. Resolve canonical fields and generated projections before signing or artifact claims. |
| More state transitions/interleavings than ordinary examples cover | [qa-model-based-testing], [qa-state-concurrency-lifecycle]; admit Loom only for a named feasible model. Kani follows the [post-V1 proof deferral](../nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026). |
| Concrete compiler diagnostic, borrow/drop issue, or Send/Sync problem | Respectively [rust-compiler-errors], [rust-borrow-semantics], [rust-send-sync]. Do not change architecture just to silence the compiler. |
| Available admitted native Windows UI automation | [winapp-ui-automation]; automation supplements actual keyboard/Narrator observations. Do not install a tool just to follow a preferred path. |
| Owned Windows Sandbox configuration or Windows/WSL-to-guest control | [manage-windows-sandbox](../../.agents/skills/environment/manage-windows-sandbox/SKILL.md). Check the incident and task holds before any Windows command, including preflight or launch. The skill does not clear a hold, admit a blocked artifact or qualify guest/product recovery. |
| Requested WSL storage analysis or authorized cleanup | [wsl-cleanup]; preserve active work, receipts and owned caches. Host maintenance is conditional and supplies no product acceptance or execution-hold waiver. |
| SCM service creation, management, hardening, logging or optimization | [implement-windows-service] and relevant [service adapter details](../../.agents/skills/implementation/implement-rust/references/windows-service-adapters.md), [Rust/Windows boundaries](../../.agents/skills/implementation/implement-rust/references/rust-windows.md), [Windows memory diagnostics](../../.agents/skills/testing/references/windows-memory.md). |
| Other native handles, callbacks, FFI or cancellation | [Rust/Windows boundaries](../../.agents/skills/implementation/implement-rust/references/rust-windows.md) and relevant [Windows memory diagnostics](../../.agents/skills/testing/references/windows-memory.md); service mechanics apply only when that owner is reached. |
| Optional NTS/DNS persistence, root protection or fallback | [Protected-storage plan](windows-protected-storage.md), [upstream lessons](windows-protected-storage-upstream-lessons.md), [security-crypto-secrets], [security-windows-privileges], [security-privacy-logging] and [evolve-data-contracts]; apply [qa-contract-tests], [qa-security-boundaries], [qa-state-concurrency-lifecycle] and [qa-fault-recovery] at the stage-specific exits in section 8.4. Native memory/resource and package checks join when those environments are admitted. |
| Numerical/protocol oracle or native acceptance | [Numerical/protocol truth](../../.agents/skills/testing/references/numerical-protocol.md), [Windows evidence](../../.agents/skills/testing/references/windows-evidence.md), as applicable. |
| Review a staged candidate or prepare an authorized commit | [qa-pre-commit]. A phase pass itself grants no commit, push, signing or release authorization. |

## 6. Phase implementation and acceptance gates

All results in this section are **required future observations**, not completed
tests. Each implementation task first states its bounded inputs, source owner,
independent expectation, accepted neighbor, failure/forbidden effect, environment,
resource/time limits, cleanup and exact exit. Use the complete canonical
[CHECK catalog](../windows-time-architecture.md#202-acceptance-catalog) and
[AC catalog](../windows-time-features.md#8-acceptance-scenarios-and-evidence)
when expanding a row; these operational criteria do not remove catalog cases.

The [task index](../../tasks/README.md) maps every phase/stage to its existing
record or a [deferred parent card](../../tasks/development-backlog.md). A future
parent assigns ownership and activation/exit criteria; it is not an executable
experiment or a completed phase. Expand only the next ready child in that chain,
with frozen contracts, scope, candidate, bounds and applicable authorization.

### P0 — admit sources and prove platform assumptions

Complete the existing S0.1–S0.7 cards in
[architecture §21](../windows-time-architecture.md#21-delivery-phases-and-readiness-gates):
exact source/graph licences; two service identities; mutual IPC; actual clock
semantics; accessible UI feasibility; complete laboratory MSIX mechanics; finite policy,
native-work and supported-environment decisions. Begin with the next task in
section 7, not a scaffold of the entire product.

Acceptance: rejected source/feature/provider controls fail admission and a
compatible neighboring graph passes (CHECK-20/26). Real final-account token and
SCM observations establish CHECK-1/27 subsets. One real status and one protected
IPC operation exercise allowed/denied callers and fake endpoints (CHECK-2).
Clock experiments establish measured limits (CHECK-10/11/12). UI feasibility
uses CHECK-21 for resource fit and CHECK-22 for accessibility.
The laboratory package uses CHECK-5/13/23. Review CHECK-4 applicability
and current OPEN decisions without claiming compliance.

For S0.5, the owner has selected Slint under OD-13 and the v0.4 fixture GUI is
implemented. Follow its current handoff for combined-candidate reconciliation,
remaining native/backend/text-approval and hardening obligations. Historical
graph/licence and source stages remain recorded; no fresh toolkit-choice
comparison is a prerequisite. Full feasibility stays open at D1/D3 re-entry.

For optional storage, P0 can prepare the exact design/provider/account/profile
row in [section 8.4](#84-protected-optional-storage-design-and-qualification).
The completed source inventory is input to that freeze, not admission of a CNG
storage provider or permission to run the held native-root experiment.

Before any laboratory clock write, record disposable guest/snapshot, independent
recovery access, current owner, exact operation, phase/rate/duration/attempt bounds,
stop condition and restoration. Start read-only and with denied unprivileged
calls. Unset experiment bounds mean no write. Test certificates, if needed for
S0.6, are confined to the owned guest and cannot establish public publisher trust.
Use the canonical two-to-five focused engineering-day experiment timebox and
one bounded alternative before reviewing a failed approach.

### P1 — pure protocols and independently checked algorithms

Implement S1.1 admission/types and deterministic harness; S1.2 regression/history;
S1.3 interval selection/principal/supporters; S1.4 abstract discipline/holdover/leap;
S1.5 actual application verification gates. Enforce `forbid(unsafe_code)` in pure
owners. Keep sockets/OS clocks outside them.

| Acceptance | Independent observation and valid/fault controls | Mapping |
| --- | --- | --- |
| Packet and numeric admission | Raw valid NTP vector is accepted once; malformed/truncated/oversized/duplicate/stale/wrong-correlation/invalid-extension vectors cannot mutate time/history. Checked era/unit/overflow and finite-result boundaries work in release builds. | CHECK-6/25 |
| Timestamp meaning | In one millisecond coordinate system, T1=0, T2=70, T3=80, T4=110 yields +20 ms offset and 100 ms round-trip delay. These are relative analytic coordinates, not literal zero-valued wire timestamps; packet fixtures need valid timestamp encodings. Derive independent asymmetric-delay, precision, rollover and ambiguous-era cases; do not replace upstream precision handling with a simplistic negative-delay rule. | CHECK-7/25 |
| Regression | Known offset/drift/noise trajectories meet predeclared error and uncertainty envelopes; sample aging/pruning remains bounded. Applied corrections use actual acknowledgements or a documented stable coordinate system. | CHECK-7/10, AC-19 |
| Selection | Independently specified survivor/principal/supporter sets and reasons match. Production integration binds [OD-23](../nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)'s configurable `q` (default three), working-group population `W`, `W >= 2`, `q <= W` and effective `max(q, floor(W/2)+1)` with unique-component/common-witness refusal. Default three may pass count admission with three working, agreeing groups; remaining evidence/effect gates still apply. Aliases, lost/rejected/expired observations and old predictors cannot manufacture votes or change saved `q`. Historical fixture minima retain their bounded scope. | CHECK-7/8/14/25, AC-03 |
| Combination/discipline | Preserve different offset/frequency weighting, principal hysteresis and uncertainty. Step/slew/holdover proposals remain pure, bounded and invalidated by modeled generation changes; no feedback from merely requested effects. | CHECK-7/8/10 |
| Leap knowledge and guard — S1.4 | Apply [NV-LP-001](leap-second-policy.md): separate history/future coverage, admit silent LI=0 sources, preserve complete date/exchange intervals and model guard/reacquisition without synthetic leap effects. Unknown future coverage alone does not prohibit event-free tracking. | CHECK-6/7/8/11/14/25/26 |
| Contracts/tooling | Real entry points reject construction/transform bypasses; healthy controls succeed. Nonzero tests, lint/SAST failure propagation, source provenance, reviewed security-module/critical-file scope and applicable coverage/mutation gates are established. | CHECK-19/20/25/26 |

Use exact/analytic and independently implemented reference calculations, adversarial
simulation and pinned upstream differential traces together. A matching translated
algorithm alone is not an oracle. Freeze tolerances before running the candidate;
there is no invented universal Internet-accuracy SLA. P1 exit is CHECK-6/7/8/19/20
and pure CHECK-25 with declared simulation envelopes; it proves no Windows effect.

### P2 — secure, bounded NTP/NTS communication

**Lifetime/local trust acceptance — 1 December 2026:** implement and qualify
[architecture §7.4](../windows-time-architecture.md#74-nts-implementation-contract)'s
48h/24h/60s/30s ordinary policy through the existing
[crypto issuer](../../tasks/s0.1-crypto-feasibility.md#ordinary-s22-lifetime-and-trust-issuer--1-december-2026)
and [Engine integration](../../tasks/engine-transport-pilot.md#ordinary-s22-lifetime-integration--1-december-2026)
owners. Initial S2.2 remains scoped; selected V1 S2.3 restoration needs independent implementation and qualification. Policy acceptance supplies no runtime/native qualification.

Deliver S2.1 NTP-only observation over real controlled UDP/DNS; S2.2 ordinary
NTS-KE/packets using admitted dependencies; S2.3 protected association reuse and
qualified opt-in recovery; S2.4 adversarial/resource/secret handling. A diagnostic
consumer must expose actual admitted results and failure reasons. Do not wire
production networking into UI-M0.

Under [OD-02's V1 clarification](../nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026),
also deliver [RGT-0/RGT-C01](../../ROADMAP.md#rgt-0--roughtime-bootstrap-for-a-badly-wrong-clock)
through the [existing time-assurance task](../../tasks/time-assurance-integration.md).
Its Roughtime source, protocol/key/provider, interval/freshness and guarded
NTS-bootstrap work belongs to P2, with integrated evidence reconciled at P7.
Roughtime supplies no direct clock-write authority, NTS vote or substitute for
qualified local timestamp mapping. Khronos/Ananke reserve work remains post-V1;
the V1 Roughtime-only path must disclose an absent reserve.

The [S2.1 integration card](../../tasks/engine-transport-pilot.md#s21-preparation--real-transport-to-an-admitted-time-measurement--5-november-2026)
prepares two distinct exits: first, one real controlled-UDP exchange through
checked mapping/era/arithmetic to an experimental measurement with
`authentication=none eligible=0`; later, justified uncertainty/reference-time
admission and the actual history/estimator consumer. Existing fixture composition
and its divisor `1.0` do not close the runtime bridge. Both exits retain the
existing numerical, KoD, DNS, resource and native owners. The first measurement
alone completes neither S2.1 nor P2. [OD-10 §14.1](../nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
routes formal work after V1.

The [ordinary S2.2 composition card](../../tasks/engine-transport-pilot.md#ordinary-full-nts-composition--s22-preparation-5-november-2026)
prepares fresh, normally verified KE → complete current association → protected
UDP → the same admitted numerical consumer. It assigns concrete producer/owner
transitions and paired useful/refused observations, reusing the protocol checklist.
Freeze the exact provider/transport and ordinary Windows profile, finite budgets/
lifetimes before dependent runtime work. Apply the
[accepted zero-cookie rule](../nevrotick-owner-decisions.md#62-s22-zero-replacement-cookies).
Refuse the response without publishing an observation or cookies.
Keep a healthy request pending only under its original deadline and
[remaining receive-work budget](../nevrotick-owner-decisions.md#63-mandatory-cookie-policy-acceptance--11-november-2026). Intermediate authentication success does not close the numerical bridge,
full S2.2 or P2. A declared ordinary-validation lab path has narrower evidence
than final service/store qualification; P3/P6 retain those installed-product checks.

Before the dependent S2.1/S2.2 acquisition integration, complete the same task's
[address-family admission and progress card](../../tasks/engine-transport-pilot.md#address-family-admission-and-bounded-acquisition-progress--5-november-2026).
It binds the engine's candidate scheduler to current local interface/address/route
evidence, explicit unknown/excluded outcomes and bounded progress through eligible
alternatives. The [architecture contract](../windows-time-architecture.md#address-family-admission-and-alternative-progress)
keeps NTS-KE and protected UDP stages separate. Freeze the finite ordering and
recheck profile before implementation; pair portable policy controls with later
actual Windows observations, including permitted on-demand activation versus
administratively disabled paths. This is later acquisition work, not an expansion of
the first fixed-peer measurement or a new prerequisite for the current product queue.

The [network-profile continuation](../../tasks/engine-transport-pilot.md#network-path-history-and-user-routing--5-november-2026)
adds observed upstream reachability, successful-path reuse, explicit adapter/family
policy. Under [OD-11](../nevrotick-owner-decisions.md#15-od-11--socks5-scope-and-deferral),
first Windows delivery uses Direct; the proposed SOCKS5 TCP/UDP route and all
proxy-specific controls/checks move to [SOCKS-0](../../ROADMAP.md#socks-0--optional-socks5-time-acquisition),
beyond P0–P7. Freeze direct/shared cache, cooldown, hysteresis and policy before
dependent S2.1/S2.2 work. Proxy qualification stays with the later SOCKS-0
owner. Preserve current provider and nonformal verification gates. Route native binding/service behavior through the
existing
[Windows task](../../tasks/windows11-integration.md#428-explicit-network-profile-qualification--5-november-2026),
and full-product controls through [feature §3.3.1](../windows-time-features.md#331-time-network-settings--5-november-2026)
and the [UI re-entry note](../../tasks/ui-m0.md#network-settings-handoff--5-november-2026).
The documented profile is unimplemented. The
[incoming-coordinator review and corrections](../../tasks/engine-transport-pilot.md#incoming-coordinator-review-and-corrections--5-november-2026)
record the completed source review, its context limits and three native review
dispatches that remained NOT RUN. Dependent implementation qualification remains
outstanding; the later [SOCKS5 disposition](../../tasks/engine-transport-pilot.md#socks5-feasibility-and-deferral--5-november-2026)
records the reduced future subset and its unexecuted proxy/native checks. This
keeps the first fixed-peer measurement bounded. Follow [§7](#7-next-executable-task-for-a-development-agent)
for the current acquisition order.

The [storage reconciliation](../windows-time-architecture.md#1213-network-state-reuses-existing-storage-owners)
reuses DATA-06 policy, DATA-08/09 context, DATA-10 outcomes and DATA-17 scheduler
RAM. Optional path history remains with the
[existing SQLite Q owner](../../tasks/server-catalogue-and-statistics.md#network-path-reuse-handoff--5-november-2026),
without a new database or live-acquisition dependency. Only a later authenticated
SOCKS5 extension enters the existing ST-W01 purpose/reader/recovery freeze; neither
Direct nor the first future no-authentication subset needs a proxy secret purpose.
The NTS/DNS cache matrix does not already admit proxy credentials. The engine's
PATH-15–20 cover history failure/restart, boundedness, secret purpose, policy
cutover and reset races.
Their checks remain planned; native/storage holds and current product priority stand.

The existing [protocol comparison follow-up](../../tasks/s0.1-protocol-comparison.md#kod-reuse-and-rfc-8915-alignment-follow-up)
owns the RFC 8915 alignment checklist and completed
[KoD source-to-scheduler review](../../tasks/s0.1-protocol-comparison.md#kod-source-to-scheduler-review).
Reuse that pinned evidence and the [accepted KoD lifecycle](../nevrotick-owner-decisions.md#65-kod-source-lifecycle--15-november-2026).
S1.1's opaque control remains a fixture seam. At the actual Engine owner,
classify before destructive commit. Unhandled codes preserve the pending
request and its original deadline with no receive-work refund. Qualify
saturating RATE backoff and continued probes
at the checked cap, plus DENY/RSTR cessation and revision-bound re-enable.
Use the stable source and exact UDP endpoint records, without transitive
propagation or shortening an admitted send floor. Observe actual send decisions
beside healthy neighbors. Production poll constants remain unselected.
S2.1 owns plain-NTP KoD integration. S2.2 adds
NTS control semantics and the [AES-preferred TLS policy](../windows-time-architecture.md#1871-license-gate-and-finite-provider-choice).
S2.3/S2.4 exercise cache recovery, retry and resource failure paths. The
[protected-storage workstream](#84-protected-optional-storage-design-and-qualification)
adds the reviewed optional-state contract and its paused native-evidence gates. Keep graph,
Windows trust and interoperability gates distinct from this documentation review.
The same task's [replay and delayed-response matrix](../../tasks/s0.1-protocol-comparison.md#replay-and-delayed-response-qualification)
binds S2.2–S2.4 to restoration, consume-once publication, monotonic processing-time
expiry and genuine first-delivery-delay cases. Existing fixture correlation is
not production NTS replay qualification; retain OPEN-5/6's unresolved bounds.

| Acceptance | Independent observation and valid/fault controls | Mapping |
| --- | --- | --- |
| NTP transport and KoD | Controlled IPv4/IPv6 peers exercise correlation, endpoints, eras and generations. Test reviewed RATE backoff, DENY/RSTR cessation, unknown codes, forged/stale/replayed controls and extreme poll claims. Observe sends and source state; KoD never enters time arithmetic/history or lowers agreement policy. A healthy neighboring source remains usable. | CHECK-6/8/27 |
| Local usability and alternative-address progress — S2.1/S2.2 | Conclusively disabled/no-local-path candidates emit no attempt and incur no peer-failure charge; unknown/stale inspection preserves bounded recovery. A usable LAN/VPN path survives another interface's disabled family or negative Internet hint. Blackholed first-family and KE-success/UDP-failure cases reach a permitted alternative within the frozen bounds; reordering/refresh cannot restart the failed candidate indefinitely or refill budgets. Preserve negotiated identity, one logical vote and native completion custody. | [Engine task card](../../tasks/engine-transport-pilot.md#address-family-admission-and-bounded-acquisition-progress--5-november-2026); CHECK-6/8/9/21/27, CHECK-25 for reached construction guards |
| Leap claims and source scale | Preserve authenticated bytes and raw LI through staged admission. All-LI=0 unsmeared UTC peers remain candidates; contradictory observations and smeared/unknown-scale sources cannot acquire discipline authority. Recheck whole exchange span, age and policy/mapping generations after delayed completion; preserve healthy identities. | [S1.4/P2 handoff](../../tasks/s1.4-leap-policy.md), CHECK-6/7/8/11/14/25 |
| Application timing to Core admission | Admit the actual W11-W01 reference and complete original capture brackets, current mapping/date/scale and finite uncertainty. Observe one current healthy admission and one after qualified reissue. Old, duplicate, crossing-span and excessive-error completions leave history and freshness unchanged and retain actual work accounting. | [Reference trial](../../tasks/windows11-integration.md#w11-w01-application-timing-reference-trial--20-november-2026), TQ-01/07/08/09, CHECK-7/11/14/21/24/25/27 |
| NTS-KE | TLS 1.3 baseline, `ntske/1`, verified identity, complete request flush, bounded framing/cardinality/end rules and offered protocol/AEAD negotiation. Wrong identity, unknown critical records, truncation and unoffered algorithms fail without a usable association. | CHECK-6/9/26 |
| RFC 8915 and cipher preference | Close the linked checklist with actual entry-point cases for KE errors/warnings/closure, exporter/nonce/AD, cookies, trailing fields, NTS KoD/NAK and retry reset. Observe AES-GCM offer order and negotiated suites; qualify provider acceleration/fallback without raising the CPU floor or admitting a new graph. | CHECK-6/9/17/26 |
| NTS packets | Independent exporter/AEAD known-answer and peer tests cover direction, UID, origin, replay, corrupt tag and wrong key. Fresh request UID has at least 32 CSPRNG octets; use the required AES-SIV-CMAC-256 profile through an admitted maintained library, not new cryptographic primitives. | CHECK-6/20/26 |
| Atomic association state | Commit cookie/key/time changes only after the complete protected response validates. Invalid responses leave healthy state intact. Correlated NAK permits bounded re-establishment only; uncorrelated storms create no downgrade or unbounded work. | CHECK-6/17/27 |
| [V1 selective association restoration](../nevrotick-owner-decisions.md#681-protected-selective-restoration--2-december-2026) — S2.3/S2.4 | Support is required. A usable cache may be absent. After construction/provider and existing NTS/OPEN-8 gates, accept the exact committed, independently authenticated envelope only after bounded decoding and current source/trust/algorithm/policy/age checks. A compatible restart succeeds beside unavailable, stale, substituted and well-formed unauthorized records. Restore no pending exchange or old request identity. Cache loss preserves TLS checks, trusted floors and NTS-only policy; it creates no clock authority. | [Section 8.4](#84-protected-optional-storage-design-and-qualification); ST-T02/05/08/09/18; CHECK-6/8/9/15/17/25/26/27 |
| Endpoint policy | Revalidate actual destination at initial connection, reconnect and DNS/delegation change. Authenticated delegation cannot reach unapproved local/private/other destinations; explicitly approved LAN sources still work. | THR-21, CHECK-6/8/9 |
| Trust and recovery | Cached NTS then strict KE precede any qualified provisional-time path. Test service-account roots/distrust, expired/future/revoked/unknown/offline certificates and extreme-date conversions. Plain hints never change global time or become authenticated votes; two-helper failure never silently becomes one-helper mode. | CHECK-8/9, AC-02/04/10 and proposal portion of AC-09 |
| Runtime ownership | Stalled DNS/certificate/KE work does not block lifecycle/control. Cancelling the awaiter retains native-job capacity until actual completion; old-generation results have no state effect. No replacement pools/retry threads evade saturation. | CHECK-27 |
| Useful interoperability | Real normal NTS acquisition succeeds against at least two independent implementations where practical, with a controlled bad peer beside healthy peers. An unavailable second implementation remains an explicit evidence gap. | P2 exit, CHECK-6/9 |

Normal NTS communication is a separately reportable milestone while exceptional
recovery remains open. P2 covers the bounded proposal and refusal cases of
[CHECK-9 and AC-09](../../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026).
The native correction belongs to P4 and the integrated outcome to P7.
Full P2 exit requires its portions of CHECK-6/8/9/17, NTS CHECK-26 and engine
CHECK-27, plus the applicable timing, admission and diagnostic checks in the
table. No global clock writes are needed. Keep plain NTP explicitly selected
and labelled unauthenticated; no mixed votes or silent fallback from NTS failure.

### P3 — Windows services, secure IPC and protected state

Implement two own-process services using qualified narrow SCM adapters. Bring
minimum authenticated management admission up with S3.1 and creation-time
protection. Admit the actual process generation before functional IPC or
acquisition. Then integrate the full S3.2 handlers, protected S3.3 mandatory
state and coherent S3.4 status. Start proposal integration with a simulated
clock backend. The [accepted first S3.3 proof](../../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026)
qualifies one durable broker reservation/outcome lifecycle before extending its
state-family coverage; the simulated effect does not qualify native clock writes.
The [same-owner reservation readback](../../tasks/development-backlog.md#same-owner-unattempted-reservation-readback--11-december-2026)
adds recovery for a proven unattempted operation under its original file lock.
The [same-owner outcome readback](../../tasks/development-backlog.md#same-owner-uncertain-outcome-confirmation--11-december-2026)
can confirm the exact known result of an uncertain append with a fresh barrier
on the original held file.
The production storage, current authority, unknown-effect reconciliation and
retirement gates still apply at the Broker.

The [8 November source handoff](../../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026)
provides portable lifecycle/SCM/privilege code and two inert laboratory hosts for
S3.1 integration preparation. Reuse this source; qualify its adoption and bind
actual worker/handler lifetimes before claiming production service integration.
Final identity/provisioning, native observations and the acceptance rows below
remain required; the laboratory control loop supplies none of those exits.

Apply [service management admission and administrative recovery](../windows-time-architecture.md#421-service-management-admission-and-administrative-recovery).
Use existing S0.2/S0.3 and W11-W05/W11-W10. Qualify normal protected component
admission separately from principal/verb authorization, SCM rights and deliberate
elevated recovery. Include same-user foreign clients, prior-handle authority and
recovery without a healthy UI/service under hardening §9.9/§9.11. Preserve public-operation
policy, phase order and all execution holds.

Apply the [additional service-practices refinement](windows11-integration-follow-up.md#additional-service-practices--7-november-2026)
through [implement-windows-service] and the existing W11-W05 card before its
dependent adapter: separate process/SCM/durable-policy inputs; effective
noninteractive error behavior; existing mutex realization and crash/thread
reconciliation; actual environment/profile/temp provenance; reachable startup
wait cycles only where present. W11-W08/ST-W07 and SEC-A02 retain diagnostics,
privacy and live-spill evidence. These source-ready refinements add no acceptance
IDs, runtime vulnerability claim, selected API/account/wrapper or native permission.

Implement the shared logger through the
[17 November W11-W08 delivery plan](../../tasks/windows11-integration.md#43511-production-event-logger-plan--17-november-2026).
Reuse the portable service diagnostics; freeze the production event catalogue,
independent importance/level/routing meanings and finite limits before connecting
per-process writers. Native channel delivery, authorized DEBUG and later S5.3
view/export retain separate exits. This route does not reschedule section 7.

| Acceptance | Required Windows observation | Mapping |
| --- | --- | --- |
| Service isolation | Actual engine/UI tokens cannot set time or inject/write into the broker; broker has only qualified rights and no external network role. No LocalSystem shortcut. Valid permitted broker operation remains possible in the owned fixture. | CHECK-1/2/27 |
| SCM lifecycle | Registration/status/callback lifetimes are correct; Running means available, not authenticated Tracking. Prompt callbacks, finite wait hints, actual readiness, single shutdown owner, correct destructors and no unwinding across ABI. Failure and delayed restart policies are separate per service and exercised. | CHECK-27, AC-01/13 |
| Mutual IPC identity | Real standard/filtered/elevated/delegated/revoked/remote/old-session/fake-server clients prove bidirectional identity and per-operation rights. Include endpoint squatting/restart/PID reuse, minimum pipe rights, thread-bound caller capture and fatal failed reversion. | CHECK-2/3 |
| Framing and native completion | Partial frames, slow readers/senders, trickle input, cancellation and storms cannot exceed byte/client/job bounds or duplicate effects. Native buffers/handles/OVERLAPPED/permits outlive actual I/O; cancellation request is not completion. Valid neighboring traffic remains usable. | CHECK-3/25/27 |
| State and persistence | Strict schema/garde construction precedes current guards. Invalid, stale or unauthorized requests have no protected effect. Corrupt critical policy blocks safely; bounded atomic replacement survives disk-full/interruption. Reparse/hardlink/path-swap cannot redirect privileged writes. | CHECK-15/25, AC-07 |
| Protected optional state — S3.3 | Apply [section 12.1.2](../windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback): consume provisioning authority durably once; distinguish deliberate no-root state from missing expected keys; deny another service key/file/owner-mediated access while the intended service succeeds. Qualify collision-safe creation, exact catalogue/envelope commit, every interruption, late-result rejection and bounded failed retirement. Authorized optional reset preserves mandatory broker policy, floors and charged authority. | [Section 8.4](#84-protected-optional-storage-design-and-qualification); ST-T03–07/10/16/17; CHECK-1/2/3/14/15/17/25/27, plus scenario-specific clock/continuity checks |
| Truthful status/diagnostics | Real snapshots distinguish availability, authentication, agreement, freshness, uncertainty and acknowledged correction. Events preserve typed importance/level/outcome; redacted required events survive optional level/importance filters. Authorized DEBUG expires locally and sink failure/flood remains bounded. Logs are not authoritative state or the clock journal. | CHECK-14/17, AC-05/16 |

P3 exit requires CHECK-1/2/3/14/15/17, service CHECK-27 and real-handler CHECK-25.
OS-token revocation limits remain explicit. “Sync now” requests fresh measurement
under current configuration; it carries neither arbitrary destination/target time
nor permission to alter machine policy. Real clock-effect qualification is P4.

### P4 — Windows clock integration, ownership and recovery

Only after relevant S0.2–S0.4/S0.7 and P3 evidence, connect the real backend in an
owned disposable Windows environment. Qualify read/rate/step sign, units,
quantization, achieved correction, cancellation and acknowledgement loss using an
independent reference. Reconcile ambiguous effects; never repeat a step blindly.

S4.1 read-only backend work and simulated accounting can proceed independently
of the first product-backed write. Before that write, join the minimum S4.2
durable reservation and cumulative limits with S4.4 current ownership and
recoverable cleanup. Recheck the owner, policy, revision and budget at the
serialized effect. Record known results before success acknowledgement and
retain the charged unknown on lost acknowledgement. The separate S0.4
raw-API lab measurements retain their own temporary bounds and restoration.

The [clock-limit preparation card](../../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
routes OPEN-5/7/13 through S0.4/S0.7 and W11-W02/04/05: native evidence →
concrete dependent policy → broker enforcement → qualified Core feedback →
transition/recovery observations → reference QA and decision. It separates actual
combined movement and durable late settlement from current model publication.
All field values, holdover assumptions and recovery exposure remain unresolved;
source preparation creates no prerequisite for unrelated current Core work.

Acceptance includes cumulative accounting across reconnect/sign change/crash;
no automatic budget renewal; sole W32Time/controller ownership; transactional
takeover/restoration; managed-policy refusal; suspend/S3/S4/Modern Standby, manual
step, VM restore and network transition invalidation. Sleeping time is not
delivered active slew. Engine/broker death during correction exercises measured
recovery, crash-loop limits and successor/ambiguous ownership without blind resets.
Observe-only startup performs no clock write; transition from active correction
completes only current-owner cleanup and does not implicitly hand back W32Time.

Apply [NV-LP-001](leap-second-policy.md) under S0.4/P4 and W11-W02: the Windows
kernel alone executes explicit leap events. Qualify process presentation and
conversion, cancellation before the event guard, mapping invalidation and fresh
post-guard quorum. Correct only the measured residual through existing authority;
do not add a scheduled leap or synthetic ±1-second correction. Unknown OS event
knowledge limits event-time accuracy; a portable guard model proves no native result.

Freeze supported date/era, native leap mapping/guard/recovery bounds,
automatic/exceptional correction envelopes and one-use approval rules before
enabling them. OD-02's approximately 100-year
authenticated-recovery target is not an unlimited step policy. “12 hours” is not
an approved plain-NTP constant. Test valid neighbors and forbidden effects for
CHECK-5/10/11/12/13/15, applicable CHECK-3/25/27 and AC-08/11/12/13/14/19.
Measure resource use and lifetime under CHECK-21 and AC-20. For the P4
portion of [CHECK-9 and AC-09](../../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026),
observe one qualified coarse Broker correction under current ownership
and durable reservation. On a lost acknowledgement or restart, reconcile
the effect, preserve spent authority and prevent a repeated step.

### P5 — truthful, accessible production UI

**25 November updater integration:** [OD-05 §7.10](../nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
adds the About Check → Update now/Later journey. Yes continues download,
verification and installation for the exact consented target without a separate
routine Download or Install decision; OS/UAC consent remains where required.
The [GUI handoff](../../tasks/slint-gui-handoff.md#manual-updater-contract-and-acceptance--25-november-2026)
owns fixture/receiver/text work; [W11 §4.40](../../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
owns the trust/time and Windows recovery joins. D2 precedes live checking/status
and commands; fixture source does not enable networking or privileged Apply.
The [HTML updater checkpoint](../../tasks/slint-gui-handoff.md#html-updater-prototype--25-november-2026)
records the offline presentation. Browser review remains open. Reuse the
[implemented Check/Yes/Later simulation](../../tasks/slint-gui-handoff.md#implement-the-one-consent-about-simulation--26-november-2026).
Live UP-UI acceptance remains open.

The [28 November About outcome continuation](../../tasks/slint-gui-handoff.md#continue-the-about-check-outcomes--28-november-2026)
advances the independent fixture child of UP-UI-09 / AC-26. Its code separates
no eligible update from unavailable and externally managed checks. The
later hosted UI tests and doctests passed on `ef446b9f`. That observation
does not renew the exhausted local run. Verify the current candidate and
obtain native observations before accepting the corresponding P5 behavior.

**Default toolkit — 5 November 2026:** [OD-13](../nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects Rust/Slint and incorporates the accepted local fixture migration and
separate original GUI GPL-3.0-only scope. The measured winit/software/Fluent
pilot and subsequent Slint/iced reaffirmation remain historical inputs. The
[S0.5 active goal](../../tasks/s0.5-ui-comparison.md#active-goal--finish-the-complete-slint-gui)
and [GUI handoff](../../tasks/slint-gui-handoff.md) own the implemented v0.4 fixture
GUI, bounded graph evidence and remaining merged-candidate/backend/native/text/
hardening work. Retain the source concerns in main's [UI-M0 queue](../../tasks/ui-m0.md#slint-migration-handoff--5-november-2026)
against the actually reached candidate; completed source stages need no rerun.
Live P5 remains deferred until its actual service/IPC/policy prerequisites.

[OD-15's localization design](ui-localization.md) separates translator-editable
JSON sources, generated CBOR resources and a shared typed Rust presentation
catalog feeding Slint/tray/local-notification/accessibility consumers. S0.5
records the implemented strict producer/loaders and text-contract2 source controls;
existing S5 children integrate and qualify their reached production consumers/locales. English stays the initial adopted
language; catalog data changes neither wire/policy IDs nor service/clock authority.
The format choice supplies no blanket codec/formatter or user-pack admission.
The actual selected GUI graph and source controls retain their exact receipts;
independent user-import mode, deferred D1/D3 and current Core priority are unchanged.

The [6 November hostile-catalog amendment](ui-localization.md#hostile-catalogs-security-amendment--6-november-2026-asiatbilisi)
requires bounded admission of every raw JSON/CBOR input, including English and
signed/generated resources. Protect the independent typed/semantic contract and
checker, isolate conversion and preserve exact file/output custody. Critical
wording requires independent exact-content approval or whole English-group
fallback; formatting, sinks and overlapping work need finite bounds. S0.5
records the implemented strict profile and affected source controls on its branch
candidates. Independent critical-text approval, combined-candidate verification
and actual native/P5 protections remain open.

Use the [current design v0.4](../nevrotick-design-v0.4/README.md),
[interactive preview](../nevrotick-design-v0.4/NevroTick-UI-v0.4.html),
[usage/scenes](../nevrotick-design-v0.4/README-RU.md) and
[brand kit](../NevroTick-AVIF-kit-v1/README.md). Keep asset notices separate from
code licensing. The [retained v0.2 specification](../nevrotick-design-v0.2/docs/02-ui-spec.md)
and its scene catalogue are historical references. Reference scenes are not
behavioral authority and richer simulated flows do not expand UI-M0. Do not execute
the archived React tooling before resolving its recorded dependency findings.

- **Fixture replacement:** preserve M0-01–M0-08, sample labels, disabled protected
  actions, transient shared checked editing and native window behavior in Slint.
  The legacy Win32 instrumentation gap remains on that old candidate; Slint
  supplies its own native/cleanup/resource evidence. Neither historical UI-M0
  results nor the fixture port complete P0/S0.5 or P5.
- **D2 re-entry:** restore freshness/reconnect/generation semantics before any
  live read-only status. Restore policy revisions, receiver authorization and
  confirmed/failed/unknown results before real settings/protected commands.
- **D1/D3 re-entry:** restore theme/contrast/text/DPI and full keyboard/Narrator/UIA
  requirements before general-user preview/release or an earlier corresponding
  qualification claim. UI ownership and the
  [production UI parent](../../tasks/development-backlog.md#p5-production-ui)
  track those triggers; UI-M0 retains its separate task and scope.

| Acceptance | Required observation | Mapping |
| --- | --- | --- |
| Honest status | Unavailable/stale/malformed/old-generation snapshots cannot look current or Tracking. Reply, accepted-estimate, applied-correction and snapshot ages remain distinct; principal/supporters and rejection reasons match real state. | CHECK-14/25, AC-02/03/05 |
| Storage protection status — D2 re-entry | Authenticated per-store status separates actual mechanism/evidence, persistence readiness and NTS/learning readiness. Stale/disconnected evidence cannot claim current protection. Show the current fallback/recovery/blocked condition on the first subsequent authenticated connection after headless boot; deduplicate notices without hiding persistent state. Acknowledgement changes no policy. Describe root protection without claiming all live secrets are isolated. | [Storage status contract](windows-protected-storage.md#6-production-status-and-notification); ST-T01/14; CHECK-14/17/22/25 |
| Real workflows | Valid refresh/settings/review/export work through the receiver. UAC cancellation, stale edit, denied command, storage failure and lost acknowledgement never become success. Exceptional approval applies only once to its exact current proposal. | CHECK-2/3/10/15/25, AC-06/07/11/16 |
| Independent lifecycle | Boot-before-login and synchronization continue when UI closes/crashes or user logs off. Default close leaves no UI process; optional tray/sign-in settings affect only the user observer. | CHECK-12/21/23, AC-01/18 |
| Accessible composition | Actual Windows keyboard, Narrator and UIA complete critical Status/Sources/Settings/Diagnostics, correction review, cancel and tray journeys; labels, focus/error association and announcements work. Qualify contrast, themes, text scaling, 200% scaling, mixed DPI and localized long/non-ASCII text. | CHECK-22, AC-17/18 |
| Resources | Native window/control/heap/GDI/USER/handle cleanup is observed before process exit; responsiveness and memory meet the declared profile. | CHECK-21/27, AC-20 |

P5 exit requires CHECK-14/17/21/22 on actual Windows. Screenshots, mock snapshots,
standard-control selection and cross-compilation cannot substitute for usability,
assistive technology or production state evidence.

Localization checks cover the adopted English UI, locale-sensitive presentation
and expansion fixtures; they do not add an unapproved translation/locale scope.

#### Follow one operation through Windows and back to Status

At P5, pair a user action with an independent observation of its result.
[Arke's live Delete and Undo test](https://github.com/Koimsurai/Arke/blob/b7254b96c246b9927871c9611f3a24505cf2d61f/crates/app/src/tests/live_recycle.rs#L65-L155)
drives the UI and checks both the Windows Recycle Bin and the restored contents.
Use that method for [one NevroTick journey](../../tasks/development-backlog.md#follow-a-check-across-reconnect)
after the relevant D2 entry. Use the service's actual decision and an
independent observation of any claimed effect to check what the user sees.
Keep UI-M0 on sample data.

Borrow the distinction between [work in progress and its history](https://github.com/Koimsurai/Arke/blob/b7254b96c246b9927871c9611f3a24505cf2d61f/crates/app/src/op_center.rs#L1-L6)
in the existing Status and Diagnostics views. Current status comes from the
authenticated snapshot. Recent events can explain an earlier result or show
a gap. A completed check alone cannot advance the last applied correction.
Use [W11-W08](../../tasks/windows11-integration.md#43511-production-event-logger-plan--17-november-2026)
for bounded redacted history. This adds no new store, control surface or retry.

### P6 — complete installation, hardening and release artifacts

Apply [the package-metadata contract](windows-package-metadata.md) under OD-05
§7.6: one maintained source of product/release/component values, complete
applicable PE/package/installed-app/direct-distribution fields, explicit version and locale
mappings, and independent emitted/installed readback. W11-W10 owns this work
within the existing package checks; MSI mappings remain conditional reference.
Use [maintain-windows-metadata](../../.agents/skills/implementation/maintain-windows-metadata/SKILL.md)
for the source → observation → reviewed record → generated output → independent
readback procedure. Its references and example records prepare the method;
the amendment below implements the bounded source record/generator. Complete
release metadata, actual build artifacts and native observations remain future
work under the same W11-W10/P6 owners and execution holds.

**7 November implementation amendment:** the owner-authorized
[metadata/ pipeline](../../metadata/README.md) and [five-stage contract](windows-package-metadata.md#13-metadata-pipeline-implementation--7-november-2026)
implement source admission, deterministic projection/check and focused CI now
(MD-P1–MD-P3). Existing actual build/consumer adoption and native/signing/delivery
stages remain MD-P4–MD-P5 under these same owners. The single authored source is
`metadata/product.toml`; versions/licenses/repository retain existing authorities.
Pending identities and prototype scope cannot be removed by data to authorize a
release. Independent package authoring can proceed alongside §7's acquisition work.
The [complete-register amendment](windows-package-metadata.md#134-complete-field-register-and-source-text-policy--7-november-2026)
extends this same implementation with exact field dispositions across the reviewed
SCM/artifact/diagnostic and shared project scopes. Unanswered values remain empty;
UTF-8/raw/decoded text checks reject emoji and hidden controls. Internal complete
register/coverage reports and explicit public projection allowlists retain separate
purposes. Actual consumer/native/signing/delivery stages remain MD-P4–MD-P5.

The [adopted delivery controls](windows-package-metadata.md#135-adopted-metadata-delivery-controls--7-november-2026)
add semantic identifier checks and source-derived destination obligations to this
same source-tool owner. At MD-P4, qualify independent emitted-resource readback,
consumed-input warm-build invalidation and actual selected compiler/SDK/target/
profile identity before accepting the reached consumer integration. MD-P4–MD-P5
package owners also reconcile
the exact allowed payload and private-authoring exclusions, namespace references
and final signed/directly downloaded/installed observations. The existing W11-W10 receipt owns
actual execution; none of these planned exits is a native pass or a new Core task.

The [source-tool finalization contract](windows-package-metadata.md#136-source-tool-finalization-and-failure-outcomes--7-november-2026)
closes the audited admission/observer and regression gaps at the same portable
checkpoint. W11-W10 records its integrated results and publication-uncertain
recovery; this continuation does not move the ordinary Core queue or close
MD-P4–MD-P5 by source-tool evidence.

The [7 November service/diagnostic metadata refinement](windows-package-metadata.md#12-service-and-diagnostics-metadata-refinement--7-november-2026)
adds bounded field dispositions, actual SCM/MUI propagation and servicing,
conditional signature/native-manifest descriptions, and installed event-resource
readback. W11-W05 retains service configuration effects; W11-W08 retains diagnostic
semantics/privacy. Before the dependent package slice, resolve applicable values
and independent readers in the existing register; source catalogue coverage does
not complete a generator, installed resource or release gate. This adds no new
provider, account, privilege, counter set, packaging route or Core prerequisite.

Apply [architecture section 19.6](../windows-time-architecture.md#196-authenticated-artifact-content-and-consumer-trust)
and the [W11-W10/S6.4 content-trust assignment](../../tasks/windows11-integration.md#pe-content-trust-refinement--8-november-2026)
before affected artifact consumers and release acceptance. Preserve actual
signature coverage/source, applicable padding controls, approved complete-byte
custody and independent consumer no-effect evidence. The
[signing guide](../windows-time-signing-guide.md#52-pe-certificate-padding-and-exact-final-bytes)
owns the padding procedure; the later [all-signable inventory requirement](../windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory)
requires per-file signatures in addition to package trust. These are planned CHECK-18/23/26 refinements, with CHECK-25
for reached consumers and CHECK-27 for native verifier work; current holds remain.

At the W11-W10/S6.4 review, exercise the
[release evidence controls](release-provenance.md#check-what-the-release-job-actually-produced)
and [staged package handoff](../../tasks/development-backlog.md#verify-the-package-handoff).
Keep optional attestations separate from required signatures and final-byte checks.

Deliver the owner-selected complete hardened MSIX containing UI, engine, broker,
helper and all required payloads. Follow the [MSIX plan](windows-msix-store.md#7-bounded-continuation-and-existing-acceptance-owners)
and [OD-05 §7.9](../nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026): source/package preparation proceeds while signing/trust/hosting decisions are deferred. Qualify local mechanics and the actual directly distributed artifact before broad release, without any Store submission or refusal stage. Observe install, unelevated launch,
upgrade, repair, Reset, downgrade rejection and uninstall without UI, with other sessions and at every relevant
interruption/reboot point. Preserve one product/version/controller, exact prior
W32Time state and ownership-aware rollback; do not fight GPO. Disabled required
rollback must stop takeover before mutation. Pending SCM recovery cannot escape
maintenance quiescence. Hostile maintenance inputs/paths cannot become privileged
commands; old-generation cleanup cannot damage successor ownership. Qualify
last-user removal, machine-service ownership and recovery before the last needed
code/journal disappears. MSI transactions/hooks are retained reference mechanics,
not automatically available MSIX operations.

Per-process mitigation manifests distinguish build, creation-time and runtime
requirements, effective state and valid workflows. Check actual SCM child-policy
behavior, DLL search/tamper canaries, native provider compatibility and UI/helper
requirements. Explicit package integrity, sealed executable content and
a delivery-compatible image-admission profile follow the [selected profile](windows-msix-store.md#3-package-trust-and-the-privileged-helper).
Requalify the former Store-dependent CIG assumptions for the actual signer and module closure; do not assume ordinary publisher trust grants Store signer admission. Required startup-protection failure blocks normal protected work
while preserving authorized recovery; compiler flags alone prove no full profile.

For any adopted optional storage route, qualify the installed provider's
create/use/reopen/retire path under final service identities and unchanged
required mitigations, including no-login boot, account changes, upgrade, repair,
interrupted removal and ownership-aware cleanup. Missing expected roots cannot
be silently replaced; optional cleanup cannot reset mandatory state. Native-root
fixtures do not qualify the package. Apply ST-T12/13/17 and the package gate in
[section 8.4](#84-protected-optional-storage-design-and-qualification); a custom
application enclave needs its separate admission only if later selected.

Reconcile exact Cargo/runtime/build/proc-macro/native graph, source grants/notices,
generated code, SBOM and **complete package payload**, including non-Cargo files.
Qualify the direct MSIX package/publisher trust profile with tamper/wrong-package/manifest/payload controls and installed-file trust, retaining built, signed and actually downloaded identities separately. A supported public production candidate must work without developer roots or disabled protections. OD-05 §7.10 now adopts the TUF-authenticated complete-package updater; exact signing/provider/trust/hosting and native implementation remain unresolved and do not block independent source/package preparation. Follow [architecture §19.8](../windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater) and [W11 §4.40](../../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026): independent protected admission, final-byte custody, durable history and surviving recovery precede live Apply. No resident privileged updater service, split UI package or automatic MSI fallback is added. Retain §7.7 signature coverage; no signing provider or key is selected here.

Use the [release policy](../release-policy.md) for the proposed support baseline,
exact release/status record, containment and compatible corrective releases.
W11-W10 owns account/access/renewal and publication-recovery preparation and
rehearsals; W11-W05 supplies current-owner and mandatory-state recovery evidence.
Qualify bad-version, partial and skipped migration states, actual corrective
delivery and useful authorized recovery beside refusal. The operational document
is written; its support commitment and actual rehearsals remain open.

**Pre-V1 WinGet capability, 7 November 2026:** [OD-17](../nevrotick-owner-decisions.md#21-od-17--winget-capability-before-v1)
adds [WGT-0](../../ROADMAP.md#wgt-0--winget-distribution-capability-before-v1)
to this existing delivery work. Follow [NV-WGT-001](winget-distribution.md) and
[W11-W10/W11-W05](../../tasks/windows11-integration.md#436-winget-distribution-before-v1--7-november-2026):
prepare non-Store acquisition of the selected complete direct MSIX, with
source-specific identity, metadata, actual WinGet/native lifecycle and bounded
release preparation. Community publication requires the authorized complete
artifact and its resolved signing/trust/hosting route; no `msstore` ID, Store
submission, alternate MSI or custom service updater is selected. WGT-C01 is due
before V1; WGT-C02 separately records public source visibility after external
publication. Planned commands, a PR or catalog merge supply no native pass.
Keep OS/CPU admission and package/recovery gates even when YAML cannot express
them. Current Core order and execution holds remain.

P6 requires CHECK-13/16/18/20/23/26, applicable CHECK-5/15/27 and AC-15/20, with
profile-specific signing/lifecycle evidence on supported clean Windows machines
and the applicable [operational evidence](../release-policy.md#9-qualification-matrix-and-remaining-decisions)
under existing CHECK-17/18/23/24/26 owners.

The adopted updater adds the [§4.40 acceptance families](../../tasks/windows11-integration.md#acceptance-and-adversarial-cases)
to these same exits: one target-bound consent, independent helper verification,
qualified time plus Windows PKI, protected trust/floor commits, actual staged-byte
custody, surviving maintenance recovery and separate external installation routes.
Both trust/time/storage and Windows provisioning/recovery feasibility must pass
before any live Apply integration. Supplied-time fixtures, ordinary download/hash
success and successful MSIX request submission cannot close that join.

### P7 — final integrated acceptance

Freeze source, lockfile, tools/SDK, feature/target rows, policy, fixtures and exact
packaged/installed bytes. Reconcile all applicable CHECK-1–CHECK-27 and
AC-01–AC-26, phase receipts, changed contracts and open findings. AC-23–26 cover
the adopted updater's consent, independent admission, lifecycle and truthful
presentation under W11 §4.40; every case remains planned until actually observed.
For CHECK-9 and AC-09, follow the P4 effect through fresh strict NTS
and normal refinement. During continued outage require justified
approximate time, aged uncertainty and precision pending. Exclude automatic
rollback, another coarse step and any restart budget reset.
For AC-21/22, retain the [OD-11 scope split](../windows-time-features.md#8-acceptance-scenarios-and-evidence):
direct-family/interface, path-history and shared Apply/reconciliation cases apply
to first delivery; proxy-specific cases retain their later SOCKS owners and
activation criteria. Reuse earlier
evidence only while its relevant state is unchanged; rerun affected observations
after invalidating changes. Required missing evidence is incomplete, not N/A.

Complete the [OD-22 sanitizer matrix](../windows-time-development-hardening.md#953-sanitizer-qualification-at-module-completion-and-before-v1)
through [qa-sanitizer-qualification] before V1 release. Reconcile ASan, LSan,
TSan, MSan and native C/C++ UBSan for the actual shipped components/graphs and
relevant profiles, with evidenced applicability, product-reaching cases and
candidate-specific results or justified immutable evidence reuse. Standalone
detector controls do not qualify a product graph. Retain required Windows memory,
handle/FFI and resource-lifecycle evidence separately; an unavailable/held
applicable row keeps the gate open. Use existing module records and this release
parent, without a parallel campaign plan or implied hold lift.

Reconcile relevant [additional mechanisms](../windows-time-development-hardening.md#954-additional-sanitizer-and-hardening-applicability)
in that same matrix, preserving required versus conditional status and exact
native/analysis targets. An unsupported native mode does not close its underlying
requirement or erase a useful portable question; a missing required supported
profile remains incomplete. Complete existing CFG/CET artifact and native-policy
obligations through their build/package/Windows owners. A clean DFSan or RTSan
result carries only its declared model or prohibited-operation scope.

Reconcile V1 RGT-C01 and the applicable TA-W/TA-C evidence in the
[time-assurance task](../../tasks/time-assurance-integration.md) alongside the
NTP/NTS gates. The [27 November scope decision](../nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
changes Roughtime's schedule, not its implementation or qualification status.
No absent post-V1 Khronos reserve is claimed or made an automatic V1 prerequisite.

Reconcile the selected storage route's applicable ST-T01–ST-T18 observations
against final installed bytes, policy and supported environments. Provider, key
origin, algorithms, serialization, account, Windows build, mitigation or package
changes invalidate the corresponding evidence. Future DNS and custom-enclave
cases remain conditional on their own scope/adoption; neither an unselected
default nor an unresolved required native gate becomes a release pass.

Require direct black-box input-to-output inspection, supported Windows matrix,
native authority/lifecycle/accessibility evidence, complete-package trust,
critical-file coverage/mutation gates and CHECK-21 baseline/soak. Independently
review ASVS dispositions and native adaptations; do not claim completed L3/WCAG
conformance from skill use or a narrow test suite. A fresh reviewer checks exact
artifacts, remaining risk, recovery and claims. Release needs complete required
evidence, resolved applicable blockers/explicit owner decisions, compatible
licensing and David's approval for the exact candidate.

That approval includes the actual supported platform/version and transition
matrix, the recorded maintenance commitment, operational rehearsal results and
corrective recovery limits. Reconcile WGT-C01 pre-V1 capability evidence and
the separate WGT-C02 source-availability status; publish only observed working
WinGet instructions. External moderation/propagation is not local qualification
and carries no promised deadline. The release-policy proposal is not itself that
decision. Direct-download/rollout containment, publishing-authority recovery and installed-case
restoration require distinct observations; unobserved/offline devices remain
explicit residual populations.

## 7. Next executable task for a development agent

### Current V1 continuation

**Chrony comparison intake — 14 December 2026.** The
[deviation register](../supporting-reviews/chrony-core-engine-deviations.md)
completes the requested source/rationale handoff and assigns concrete work to
[S1.2](../../tasks/s1.2-regression-readiness.md#chrony-regression-follow-through--14-december-2026),
[S1.3](../../tasks/s1.3-source-selection-readiness.md#chrony-selection-follow-through--14-december-2026),
[Engine](../../tasks/engine-transport-pilot.md#chrony-engine-follow-through--14-december-2026)
and [W11 §4.31](../../tasks/windows11-integration.md#chrony-startup-and-holdover-follow-through--14-december-2026).
Use these checklists at the existing dependent checkpoints below; they add no
serial phase or imported-hardening lane. The
[C59 conditioned replay](../../tasks/s1.2-regression-readiness.md#c59-replay-of-the-66-observation-history--15-december-2026)
measured the predicted 30-row fit at observation 66. The
[C60 selector replay](../../tasks/s1.3-source-selection-readiness.md#c60-disconnected-agreement-and-recovery--15-december-2026)
matched every decision on the 65,527-case interval grid and exercised
a timed recovery with saved quorum three. The
[C84 automatic controller comparison](../../tasks/s1.3-source-selection-readiness.md#c84-automatic-correction-after-loss-of-quorum--15-december-2026)
distinguished a two-source majority from the required three,
withheld correction after loss and checked the residual against
simulated delivery. A newer principal restored agreement with
two older peers.
[C100](../../tasks/s1.3-source-selection-readiness.md#c100-fresh-surviving-peer-and-unequal-phase-weights--16-december-2026)
checks the same surviving pair against saved minima of two and
three. A separate three-source case makes the choice of weights
observable in the correction branch and remaining phase.
Production freshness, authority and holdover remain open. In the
[C61 path experiment](../../tasks/engine-transport-pilot.md#c61-one-way-delay-through-engine-quality-and-core-history--15-december-2026),
three synthetic histories agreed on a 62.5 ms apparent lead at true
zero offset. The uncertainty interval still included zero.
[C68](../../tasks/engine-transport-pilot.md#c68-original-quality-and-path-history--15-december-2026)
also exercised a longer return path with the association unchanged.
Core retired one warm history on a declared path change and required
a fresh fit. In
[C71](../../tasks/engine-transport-pilot.md#c71-bounded-path-delay-and-recovery--15-december-2026),
the chart stayed fixed. The controlled source rejected two delay
increases that passed the absolute test. It could restart after the
last original cutoff and build a fresh fit, still biased at known
zero offset. The multiplier and lifetime are experimental.
Preserve original ages and require the supplier to
establish the path for the whole exchange and justify its bounds. The
[C62 comparison](../../tasks/s1.3-source-selection-readiness.md#c62-older-and-newest-raw-anchors-on-one-fitted-history--15-december-2026)
retained the fixture's newest anchor. Understated growth let two
narrower intervals miss the true time. The
[C63 retention comparison](../../tasks/s1.2-regression-readiness.md#c63-retention-cost-and-known-truth-sensitivity--15-december-2026)
found no consistent accuracy advantage from two additional decision
rows on the same trace. Production anchor policy, justified startup
and path uncertainty, and actual holdover behavior remain open.
Keep the 64-row cap and unique-component/common-witness policy until their
existing authorities admit any evidence-backed change. Basic V1 consumer and
bias checks remain required; advanced estimation stays post-V1 MATH-0 after
NTS-SRV-C01. The immediate production mapping/withdrawal/Core-admission priority,
native holds, formal deferral and existing historical receipt scopes remain.

**13 December 2026, signed baseline `bb79066c` and local development receipts.** Use this routing with the
[dependency order](#resume-in-dependency-order--23-november-2026) and
[evidence reuse rules](#qualification-coordination-and-evidence-reuse--30-november-2026).
The dated results below retain their original candidate and environment.

**P2 priority — S2.1/S2.2 with W11-W01 and S1.2/S1.4.** The bounded
[original-receipt receiving child](../../tasks/engine-transport-pilot.md#consume-once-admission-handoff-for-original-joined-protected-receipts--27-november-2026)
passed its source checkpoint. For ordinary protected receipts, the
[receiver](../../crates/nevrotick-engine/src/nts_ke_experiment/receiving.rs)
still reaches `MappingUnavailable` when its preceding checks succeed.
Continue the local-clock revision and withdrawal supplier through the
[broker reply consumer](../../tasks/windows11-integration.md#refuse-withdrawal-at-private-clock-reply-consumption--11-december-2026)
and the [Engine history boundary](../../tasks/engine-transport-pilot.md#clock-withdrawal-at-the-engine-history-boundary--11-december-2026).
The [withdrawal-event feasibility review](../../tasks/engine-transport-pilot.md#feasibility-of-an-original-broker-withdrawal-event--11-december-2026)
identifies the original handle access and channel-loss conditions to settle
before selecting a continuity transport.
Use the [OpenVMM and Mio comparisons](../supporting-reviews/windows-rust-ipc-upstream-lessons.md#openvmm-and-original-pipe-loss)
to distinguish client-side loss observation from ordering at the
[actual Core write](../../tasks/engine-transport-pilot.md#original-channel-loss-at-core-publication).
These source examples leave the native re-entry conditions below unchanged.
The [pending-read close cases](../../tasks/engine-transport-pilot.md#feasibility-of-an-original-broker-withdrawal-event--11-december-2026)
passed in one same-process and one distinct-process offline Windows lab run.
The distinct-process observation uses one elevated account and a private
acknowledgment. Intended service tokens, object rights and the final Core
history consumer remain the next continuity boundary.
The [C56 Broker guard](../../tasks/windows11-integration.md#c56-recorded-broker-wake-failures-at-reply-admission--15-december-2026)
checks the first recorded wake failure at capture and reply admission
before the callback closes the mailbox. The
[C89 connection guard](../../tasks/windows11-integration.md#c89-revoke-the-broker-revision-at-the-connection-decision--15-december-2026)
also withdraws the original reader before a terminal service decision
returns to the worker. [C92](../../tasks/windows11-integration.md#c92-withdraw-the-broker-reader-on-failed-running-polls--15-december-2026)
withdraws it before a failed Running poll returns to the host.
The five-second connection timeout keeps the mailbox live when
cancellation succeeds. Both GNU profiles passed these controls.
The [C97 coverage report](../../tasks/windows11-integration.md#c97-current-fixture-coverage-at-the-broker-handoff--15-december-2026)
passed the five selected Linux file gates. The same report
measured 289/383 executable lines in the separate Broker endpoint.
The [C98 test patch](../../tasks/windows11-integration.md#c98-broker-operation-and-retirement-controls--15-december-2026)
exercised unarmed operations, terminal failures and retirement.
Keep its failed 341/383 result on that source.
[C99](../../tasks/windows11-integration.md#c99-original-service-failures-and-execution-identities--15-december-2026)
preserves the actual order of service and worker failures. The
collection observer checks withdrawal before an inline read
returns. The coverage reader enforces all five executable roles.
[C103](../../tasks/windows11-integration.md#c103-current-service-graph-and-measurement-after-c101--16-december-2026)
repeated the measurement after the Engine input changed. The
Broker endpoint reached 358/384 executable lines on Linux.
[C104](../../tasks/windows11-integration.md#c104-configured-sid-types-and-resource-tool-checks--16-december-2026)
confirmed the six file results after the pre-start reader changed.
Both Windows-only endpoint files remain unmeasured.
[C110](../../tasks/windows11-integration.md#c110-settle-interrupted-pre-start-access-observations--16-december-2026)
keeps the original access relay under the same retirement deadline
after losing the native status. Linux controls observed the relay
before test cleanup.
[C111](../../tasks/windows11-integration.md#c111-service-source-admission-after-c105-through-c110--16-december-2026)
admitted the changed service graph and privilege checkpoint on
e7449474. The coverage runner still needs 6 GiB of free space on
the distro filesystem. Keep C104's measurements with their source.
[C116](../../tasks/windows11-integration.md#c116-broker-reader-at-first-reply-submission--16-december-2026)
withdraws the test Broker reader when the first reply fails
before the host regains control. Both GNU profiles exercised
four failure paths on f217f538. The MSVC target passed Clippy.
[C117](../../tasks/windows11-integration.md#c117-current-windows-test-link-and-split-reply--16-december-2026)
linked the Windows release test executable against that graph.
The offline Windows guest passed all five split-reply paths in
one native test, including the original session cutoff. The
separate scripted first-reply test passed on the same image.
[C119](../../tasks/windows11-integration.md#c119-original-native-first-reply-under-backpressure--16-december-2026)
used a real Windows pipe and scripted Suspend. A healthy first
reply completed. In the pending case Windows reported cancellation
before the client read any status bytes. In the completion case
the client received all 34 bytes and the Broker withheld
confirmation. Both withdrawals left the service reader open.
[C122](../../tasks/windows11-integration.md#c122-original-unavailable-reply-at-native-submission--16-december-2026)
exercised the unavailable decision after scripted Suspend on
the same test executable. The client received one confirmed
unavailable reply. Substituting an available frame or a different
request ID left the read pending without confirmation until Stop.
These are same-process lab results.
Coverage still needs its disk reserve.
Cross-process withdrawal through Core publication remains open.
Keep the earlier C55 lint failure
with its original source. Reenter native continuity with supported
provisioning and an independent observer for the intended service tokens.
Keep the Broker alive and the original event clear while breaking the
original channel before final publication, without a close acknowledgment.
Require zero new rows or renewed freshness after loss. Compare an intact
original, a same-numbered foreign revision and a genuine reissue.
The [adaptive history preparation seam](../../tasks/engine-transport-pilot.md#prepare-adaptive-history-before-the-final-continuity-check--12-december-2026)
now separates complete numerical preparation from consuming, infallible
publication into the same exclusively borrowed Core owner. Its development
checks passed. It retains fixture semantics; the production sample and
Engine consumer still need their actual suppliers and current final guard.
The [full-history check](../../tasks/engine-transport-pilot.md#full-history-at-the-retained-span-limit--13-december-2026)
now exercises the oldest retained row after eviction. The fixed-divisor
fixture publishes the fit at exactly 4,096 seconds and refuses a span
one nanosecond longer without losing a row. Both GNU Core profiles
passed 689 cases on `e5df6ac2`. The earlier Engine timing results
retain their original source identity. Re-admit the service inputs
before linking. The [updated resource checks](../../tasks/engine-transport-pilot.md#charge-preparation-and-report-inspection--13-december-2026)
reserve all six Core ownership transfers per attempt and all 288
adaptive history inspections per current package. The compiler and
accounting checks leave metric qualification open. The
[uncertainty control](../../tasks/engine-transport-pilot.md#verify-uncertainty-at-full-history-eviction--13-december-2026)
checks both nonzero standard errors against the surviving rows before
testing rollback. It also requires the original frame and three
residual runs in the minimum-size fallback.
The [aggregate counter-reader reconciliation](../../tasks/engine-transport-pilot.md#reconcile-aggregate-target-counter-formats-at-the-real-reader--12-december-2026)
now receives both complete retained ordinary outputs with every applicable
counter family required. Current resource and metric admission remain open;
that readout supplies no production sample or native qualification.
The [AUD15 development checkpoint](../../tasks/engine-transport-pilot.md#aud15-current-accounting-and-regression-contracts--12-december-2026)
corrects current error-chain accounting while retaining its historical fixture.
The hosted semantic query controls passed all 14 queries and 223 rows, and the
committed seven-control prepared-history compiler entry has now executed
successfully. The original Windows diagnostic attempt ran zero cases.
[C118](../../tasks/engine-transport-pilot.md#c118-native-child-diagnosis-and-original-close--16-december-2026)
ran all four on the current release test image in an offline
Windows Sandbox. Both child diagnostic cases, healthy collection
and the pending read after acknowledged server close passed.
Keep the single elevated account and private acknowledgment in
scope. Production admission still needs the original clock
revision and independent withdrawal through Core publication.
The [AUD16 repairs](../../tasks/engine-transport-pilot.md#aud16-reported-regressions--12-december-2026)
retain overlapping clock constraints before the first exact interval and
enforce the prepared-history deadline through dispatch. The
[hosted correctness job](https://github.com/DavidOsipov/NevroTick/actions/runs/49004127385/job/150727564570)
passed 14 queries with 239 decoded rows on `1a96b43`. The
[Engine pair check](../../tasks/engine-transport-pilot.md#p2-original-clock-supplier-continuity--12-december-2026)
now distinguishes a delivered idle power event from either job's own
observation. Exercise the native callback and aggregate refusal at Windows
re-entry. The [protected sender](../../tasks/engine-transport-pilot.md#check-original-tls-completion-before-protected-udp-observation--12-december-2026)
requires full TLS completion by the start of its pre-send capture.
At [managed protected publication](../../tasks/engine-transport-pilot.md#require-tls-completion-before-managed-protected-publication--13-december-2026),
the Engine checks completion at the guarded reading before publishing
the association or binding the UDP endpoint. Equality is allowed.
The sender independently checks the leading capture, and the
trailing read still governs expiry and both policy debits. The
[send-return check](../../tasks/engine-transport-pilot.md#protected-send-return-chronology-and-required-gate-cases--12-december-2026)
retains completed submission costs on a reversed bracket and stops
before read readiness. The two portable EP1 selections require the
chronology cases in both discovery and execution.
The [paired timing observer](../../tasks/engine-transport-pilot.md#p2-receiving-prerequisites-after-protected-publication--13-december-2026)
checks both original TLS intervals against their own leading sends
and checks the second job's start against the previous join. Retain
the native handoff check. The [sender checkpoint](../../tasks/engine-transport-pilot.md#c31-ordered-sender-and-joined-regressions--13-december-2026)
now preserves the publication time through archival and the archive
time through the leading send capture. An early archive leaves the
prepared request occupied. A later capture refusal keeps the request
archived and submits nothing. Retain the original costs on either path.
Both EP1 profiles require the first and successor chronology cases.
The [ordinary transfer guard](../../tasks/engine-transport-pilot.md#c33-enclose-ordinary-transport-observations--13-december-2026)
checks every retained header's six local capture readings and processing
instant against its original registration and terminal times. An outlier
prevents series or address-round publication. A reversed capture within
the attempt keeps its measurement diagnostic. Preserve this distinction
when consuming the original history and checking freshness at Core.
The [C47 acquisition checks](../../tasks/engine-transport-pilot.md#c47-original-acquisition-evidence-after-the-windows-cross-build--13-december-2026)
require the first pre-send reading to reach socket registration and
the scheduled Roughtime TCP worker to reach its original retry check
before submission. The earlier reply proposal failed the cutoff control.
The [C53 processing guard](../../tasks/engine-transport-pilot.md#c53-reply-processing-and-audit-follow-up--13-december-2026)
carries the first post-staging observation to the final Control check.
Stop, epoch changes and the original receive cutoff still take precedence.
A retry must reach every earlier Control reading on that reply. A managed
policy effect must reach the last Control reading. Reject a reversal once
and preserve the pending request for a new datagram. These ordinary
transport checks supply no production mapping or correction authority.
The [C54 serial control](../../tasks/engine-transport-pilot.md#c54-aud24-verification-boundaries--14-december-2026)
uses two actual policy conflicts and a fresh reply after reversal.
The [C55 continuation](../../tasks/engine-transport-pilot.md#c55-protected-read-chronology-and-aud25-follow-up--15-december-2026)
also exercises the initial transfer with one conflict. Keep the case
mandatory in ordinary and optimized default and KE runs.
The [C56 protected sender](../../tasks/engine-transport-pilot.md#c56-guarded-observations-at-send-and-withdrawal--15-december-2026)
carries the ledger's guarded Pending observation to the first consumed
read. The send-return tail must precede or equal Pending and the read
must start at or after Pending. C56 passed both KE test profiles, Windows
target lint and the five directed substitutions on product `1ea58f14`.
The C55 failures remain on their original inputs. This operation-level
evidence leaves the production receipt and history prerequisites above open. The
[C58 compiler checkpoint](../../tasks/engine-transport-pilot.md#c58-current-external-compiler-consumers--15-december-2026)
exercised Core, default Engine and Time Domain host contracts on the
same product. C68 repeated the four compiler selections on `cdff3c3a`
and C69 repeated them on `467d8c32` after adding the final contributor checks.
C71 repeated all 102 external specimens on `a794d193` after
the history and verification input changes.
[C73](../../tasks/engine-transport-pilot.md#c73-original-observation-through-managed-acquisition--15-december-2026)
requires the first processing read to reach the worker's terminal
commit for joint use. A premature read preserves both individual
histories and prevents the combined ages and controlled joint handoff.
The KE profiles and Windows facade build used `3c21cc1e`.
[C74](../../tasks/engine-transport-pilot.md#c74-managed-measurement-declaration-review--15-december-2026)
now checks that each controlled job carries only its own checked
measurement declaration to the original receipt and quality consumers.
The Windows facade has no such input. Ordinary sample admission
still needs an independent date basis, clock revision and continuous
withdrawal through final publication.
[C76](../../tasks/engine-transport-pilot.md#c76-external-compiler-consumers-on-the-managed-declaration-candidate--15-december-2026)
rechecked all 102 host compiler specimens on `91378fce` with the
default Engine library. [C93](../../tasks/engine-transport-pilot.md#c93-external-compiler-consumers-on-the-three-receipt-candidate--15-december-2026)
re-admitted the changed product `f7c08c29` and ran the same four
selections. Five legal callers ran and 97 invalid callers produced
the intended compiler errors. Re-admit changed bound inputs before
reuse. Keep the KE graph, per-file measurements, mutation campaigns
and native admission separate.
[C79](../../tasks/engine-transport-pilot.md#c79-controlled-protected-measurements-at-the-history-boundary--15-december-2026)
checked those protected measurement records in separate Core test
builds. The last successful calculation belongs to a different KE
association. Sharing a chart and configuration cannot turn the two
warmup rows and that later observation into one three-row fit.
Retain association identity through the supplier and final decision.
The private comparator conveys no authority to append in production.
[C82](../../tasks/engine-transport-pilot.md#c82-protected-history-supply-and-current-admission--15-december-2026)
confirmed the current protected operation ends after one authenticated
successor. The unused request budget cannot supply another continuation.
A third contributor needs a bounded association lifecycle with its own
admission checks. Keep the first two observations under their original
ages and charges. Preserve the existing plan's refusal of a second
continuation and the separate production prerequisites above.
[C85](../../tasks/engine-transport-pilot.md#c85-original-association-through-three-protected-observations--15-december-2026)
retains three original receipts on one managed association.
[C86](../../tasks/engine-transport-pilot.md#c86-worker-custody-of-three-protected-observations--15-december-2026)
carries them through physical worker join and guarded receipt transfer.
Both are private controlled selections. The public plan still ends
after its first successor.
[C87](../../tasks/engine-transport-pilot.md#c87-joint-decision-for-the-original-three-receipts--15-december-2026)
checks the three contributors together at the terminal observation.
The controlled numerical comparison requires the original power,
Stop, policy and mapping gates.
[C88](../../tasks/engine-transport-pilot.md#c88-same-association-measurements-at-conditioned-history--15-december-2026)
replays one complete decision in a separate Core test. The third
measurement produced a fit at the oldest inclusive receive cutoff.
Core refused the late append and preserved both warmup rows. A
changed precision required a new preparation. The fixture's large
date difference cannot produce a signed Q33 raw interval even
though numerical projection succeeds. Keep C79's foreign-owner
refusal and distinguish these three observations from three
independent operators.

[C90](../../tasks/engine-transport-pilot.md#c90-recheck-the-prepared-three-measurements-before-publication--15-december-2026)
closes the interval between the joint decision and controlled
Engine publication. On the same power binding the collector
rechecks Stop, source policy, mapping identity and revision, time,
weighting precision and each contributor’s two ages. Loss of the
original authority withholds all three rows. An identical mapping
issued again cannot restore them.

[C91](../../tasks/engine-transport-pilot.md#c91-original-inputs-at-the-conditioned-history-boundary--15-december-2026)
carries each published phase, peer distance and last eligible tick
into the controlled replay. The oldest acceptance sets the first
series limit. In the other series the oldest receive sets it, and
Engine publication follows the joint decision. Core must preserve
the two original warmup rows if the third commit misses its limit.
[C94](../../tasks/engine-transport-pilot.md#c94-precision-and-reweighting-at-a-prepared-retry--15-december-2026)
reuses the original observations to check a fresh preparation
after a precision change. Both Core profiles distinguished all
seven fitted and projected quantities from the stale calculation.
This fixture precision supplies no calibration for the live path.
[C99](../../tasks/engine-transport-pilot.md#c99-original-clock-evidence-at-the-guarded-receiver--15-december-2026)
checks each original signed phase against the published bytes,
including pending, refused and retried appends. It also checks the
second contributor’s original cutoff, occupied publication and a
peer distance that differs from the root distance. The unpaced
receive-limited trial lacked a weight change. Keep it incomplete.
Both profiles passed a separate trial that required a longer
measured middle flight and new weights on the original inputs.

[C101](../../tasks/engine-transport-pilot.md#c101-third-protected-operation-and-original-history--16-december-2026)
checks the first NAK across and within requests. A terminal
authenticated DENY keeps both earlier receipts and withholds the
batch. A history with two compatible outer clock captures still
cannot supply a pair span. These are controlled KE cases.

[C105](../../tasks/engine-transport-pilot.md#c105-controlled-protected-observation-custody--16-december-2026)
binds phase, peer distance and root distance to each original
receipt before preparation. Swapping two measurements or repeating
the second in the third position must leave nothing to publish.
C111 rechecked the shared inputs through C110. Its service builds
do not execute the protected KE path.
[C108](../../tasks/engine-transport-pilot.md#c108-managed-protected-restriction-after-retirement--16-december-2026)
carries the protected restriction's staging time through retirement.
Reject a decision earlier than staging or a receive tail later than
staging before either policy record changes. This check covers
managed protected control responses. It grants no timing authority.
[C130](../../tasks/engine-transport-pilot.md#c130-audit-follow-up-and-signed-development-checkpoint--16-december-2026)
checks the original assertion in each staged build, the first
measurement alone and distinct peer and root distances through
Core replay. Both C113-R1 failures are attributed to the original
shared three-row write. Keep that prediction incomplete.
The signed C130 checkpoint `03b057dd` passed CHECK-19 on hosted
attempt 2, including the semantic controls and both portable product
profiles. Keep the separate live authority and qualification requirements.
[C124](../../tasks/engine-transport-pilot.md#c124-engine-send-return-assertion-after-the-c108-test-additions--16-december-2026)
reproduced the hosted product failure on afec2c54 after these
additions moved the send-return assertion. The corrected verifier
passed all 13 Python checks and detected all five directed Engine
substitutions locally. The hosted result on afec2c54 remains
failed. C130 now resolves each original assertion from its unique
staged source and still rejects stale and neighboring locations.
Preserve the exact assertion identity when changing those source owners.

[C109](../../tasks/engine-transport-pilot.md#c109-guarded-measurement-consumption--16-december-2026)
also carries the exchange serial, both leading observations, the
trailing receive and the exact midpoint with the published measurement.
The separate Core replay checks each key against its record position
and derives the expected midpoint from the two original leading
observations. The six chart labels are fixture declarations.
Three exchanges on this association still represent one operator.
[C113](../../tasks/engine-transport-pilot.md#c113-original-protected-measurements-through-last-use--16-december-2026)
keeps the original checked date interval and residual allowance
with the three calculations. The controlled publisher checks
them again before its closing observation. In the separate
Core replay the first expired row ends projection. Restart
requires every committed row to have expired.
[C129](../../tasks/engine-transport-pilot.md#c129-original-quality-inputs-at-guarded-publication--16-december-2026)
keeps each calculation's checked quality inputs with its receipt.
The controlled publisher checks all eight values at preparation
and again under the original gates before the closing sample.
Changing both signed frequency bounds can leave dispersion
unchanged. Require the actual inputs even when all rows agree.
These declarations have no production calibration.
[C115](../../tasks/engine-transport-pilot.md#c115-external-callers-after-the-final-measurement-checks--16-december-2026)
checked all 102 external compiler cases on product `6f4c7068`
before the C127 and C128 deployment manifest changes.
Five legal callers ran and 97 cases failed compilation for
the expected reasons. Keep C113-R1 incomplete. Compiler evidence
does not cover the runtime handoff or the current service graph.

The separate C130 Core replay runs after the Engine releases its
guards. [C132](../../tasks/engine-transport-pilot.md#c132-keep-original-gates-through-core-history-commit--20-december-2026)
adds a disposable direct composition using one local development
dependency on Core. The third history write takes place inside the
original guarded Engine decision, after checking the original
allocation identities and cutoffs. The controlled late withdrawal
leaves both prior private rows intact. Removing the original guard
from the Core effect fails the independent post-commit observer.
Continue through the production owner and original cross-process
withdrawal, on the existing prerequisite order. Require current
trust, source scale and a qualified clock mapping before positive
production admission. A controlled Core history, original receipt or
fitted line supplies no independent live authority.
[C81](../../tasks/engine-transport-pilot.md#c81-original-time-evidence-at-the-receiver--15-december-2026)
applies C73's common processing observation to the six-row timing
export and both jobs of the Windows facade. An ordered native capture
pair alone cannot establish that observation. Preserve the individual
history and withhold timing rows if either age is absent or the two
endpoints disagree. Native execution and the original clock-revision
supplier remain open.
All four hosted workflows passed on `b18f1af6`. The
[product workflow](https://github.com/DavidOsipov/NevroTick/actions/runs/49135843545)
ran the default and explicit KE checks and skipped the PR41 service job.
The [external compiler checks](../../tasks/engine-transport-pilot.md#c33-external-compiler-results-on-the-retained-index--13-december-2026)
passed for their recorded Engine and Time Domain inputs. The corresponding
coverage, mutation and native obligations remain open.
The [AUD20 selection](../../tasks/windows11-integration.md#integrated-metadata-reconciliation-and-aud20--13-december-2026)
keeps those 864 product inputs unchanged. It repairs standalone
metadata delivery and descriptor cleanup and restores historical
reader tests. That selection excluded both the Windows caller and
the proposed compiler diagnostic reader. The [C44 build caller](../../tasks/windows11-integration.md#c44-bind-generated-metadata-to-the-resource-build--13-december-2026)
now checks the full resolved metadata inventory, preserves the first
failed check and withholds both resource compilers after a report
failure. Keep private readback separate from build admission.
The [C45 cross-build](../../tasks/windows11-integration.md#c45-exercise-the-windows-resource-consumer--13-december-2026)
reached the UI resource compiler. Its output matched the source facts.
The scratch reserve stopped the UI release build before linking.
With larger isolated scratch, the [C46 cold build](../../tasks/windows11-integration.md#c46-test-resource-invalidation-at-the-real-cargo-consumers--13-december-2026)
produced both images. Each embedded resource matched its compiled
input. The experiment stopped before the revision change because
the dependency observer found no matching libraries. The
[C48 Engine library check](../../tasks/windows11-integration.md#c48-cargo-library-reuse-before-resource-replacement--13-december-2026)
located the actual Windows dependency outputs using Cargo messages
and confirmed their reuse in a second development build.
The [C49 release comparison](../../tasks/windows11-integration.md#c49-version-resources-on-the-changed-engine-product--13-december-2026)
changed only the file version revision. Both executables received
the revised resources while Cargo reused Slint and the Engine library.
The revised resources matched a clean build. The [C50 resource checks](../../tasks/windows11-integration.md#c50-missing-windows-resources-and-changed-producer-inputs--13-december-2026)
rejected missing version resources in copies of both images and
reconciled compiler and reader evidence through guarded UI archive
inspection. The [C51 checks](../../tasks/engine-transport-pilot.md#c51-exact-compiler-and-service-consumers-after-resource-verification--13-december-2026)
exercised four external compiler roles on product `9a8297fb` and
the graph and privilege checks on service `98bad8e3`.
The [C52 cross-link](../../tasks/windows11-integration.md#c52-guarded-service-pair-on-the-current-compiler-inputs--13-december-2026)
passed for both fixture roles. The staging reader refused the older
C49 UI because its verifier differed.
The [C53 handoff](../../tasks/windows11-integration.md#c53-resource-source-and-first-check-consistency--13-december-2026)
checks both RC hashes against generation and reconciles the summary
with the original generation and check commands. The four scoped
compiler checks and service source admission passed on the new inputs.
That revision required fresh matching exports for the combined check.
The [C54 pairing checks](../../tasks/windows11-integration.md#c54-runner-and-paired-source-evidence--14-december-2026)
require complete shared product paths, matching checker digests and
the original prediction commands. The [C55 continuation](../../tasks/windows11-integration.md#c55-broker-wake-withdrawal-and-guarded-pairing--15-december-2026)
checks command uniqueness across the full receipt, preserves confirmed
exits after selector failure and exercises shared omissions and restored
pairs in both profiles. [C56](../../tasks/windows11-integration.md#c56-recorded-broker-wake-failures-at-reply-admission--15-december-2026)
passed the source prerequisite on service `747d4e65` with two additional
Broker tests. The [C57 guarded build comparison](../../tasks/windows11-integration.md#c57-matching-guarded-windows-build-inputs--15-december-2026)
used those original receipts and index. The configured Windows default
build and both guarded service links passed. The actual readers matched
all 864 shared sources on product `1ea58f14`, refused C49's older UI
and detected changed link maps for all three guarded roles. Preserve
both original receipt pins. Complete combined staging requires the
admitted native PRI pair, its independent receipt and the disabled
manifest. Assembly, installation and Windows execution remain open.
In [C64](../../tasks/windows11-integration.md#c64-omit-version-resources-at-the-actual-windows-links--15-december-2026)
the UI and Observe readers refused actual links without VERSIONINFO.
Restoring the original selections on the same Cargo target recovered
both expected payloads.
[C72](../../tasks/windows11-integration.md#c72-sdk-configuration-and-windows-resource-admission--15-december-2026)
exercised separate SDK configuration, acquisition receipt and library
digest changes. The build refused all three before compilation.
Both restored version resources matched the original linked payloads.
[C75](../../tasks/windows11-integration.md#c75-ui-resource-selection-and-tracked-file-on-a-warm-target--15-december-2026)
isolated the UI selector and resource timestamp on a reused Cargo
target. Removing the selector alone produced a manifest-only image.
Restoration and a later timestamp-only change each relinked the
expected resource bytes. With a selected but missing file, Cargo
failed before image admission. The previous output still existed.
[C95](../../tasks/windows11-integration.md#c95-observe-version-selection-and-the-consumed-file--15-december-2026)
compared Observe’s configured link with the base build on a reused
target. The reader
refused an omitted resource and a valid UI version leaf. A missing
input at a new digest failed in the linker while the previous image
remained. Restoring the original selection recovered the same file.
[C102](../../tasks/windows11-integration.md#c102-windows-build-tools-between-admission-and-export--16-december-2026)
exercised the shared caller with both base link commands and
modeled tool runs. Each of six changes after the second modeled
read stopped export. Unchanged and restored inputs reached export
once each. [C104](../../tasks/windows11-integration.md#c104-configured-sid-types-and-resource-tool-checks--16-december-2026)
extended the modeled check to five original schema-3 tool paths
and four private copies, including compiler replacement at a new
path with identical bytes. MD-P4 still needs the other consumed
files, environment settings and changes during actual builds.
[C107](../../tasks/windows11-integration.md#c107-windows-resource-selection-at-the-relocated-handoff--16-december-2026)
now joins the recorded compile, release link and readback for each
selected role. The historical C49 and C80 receipts establish
reader behavior on those builds.
[C112](../../tasks/windows11-integration.md#c112-guarded-windows-pairing-on-current-shared-inputs--16-december-2026)
paired a fresh UI export with both disabled service roles on
864 shared inputs of `4ec13f6a`. The older UI failed this pairing.
The services had equal entry addresses. Swapping either complete
map still failed by role. The new UI supplied all 51 assets to
the resource input stager. The images are unsigned fixtures.
C113 used product `6f4c7068`. C130 selects `4bb3be10` after
the Engine fixture and verification changes. Renew compiler,
coverage and mutation admission for those inputs. The C111 service
and C112 paired results stay with their original inputs. Recheck
both source inventories and graphs before new exports.
The local deployment manifest changed the shared product to `b24790cc`
at C127 and `c48edcf0` at C128. C129 changed four Engine test
inputs, yielding `b535d212`. The local C130 projection including
the withheld C127 and C128 work has identity `cc05002c`.
C131 retains that prior failure history and advances the local
mapped retirement case. The combined C132 candidate is
`1293820f`, including the renewed local Python tool pin.
[C133](../../tasks/engine-transport-pilot.md#c133-current-external-compiler-on-the-staged-c132-product--20-december-2026)
ran the four external caller groups on that product. All 102
specimens matched, including five legal executions and 97
required refusals. [C134](../../tasks/windows11-integration.md#c134-current-service-source-prerequisites-before-pairing--20-december-2026)
admitted the current 1,015 service inputs (fefd85e4) through the
six graph and twelve privilege commands, with unchanged
role rosters and refusal/restoration controls.
[C135](../../tasks/windows11-integration.md#c135-current-guarded-service-role-links-before-pairing--20-december-2026)
linked both current guarded service roles, with four successful
commands and original/relocated held reader controls.
[C136](../../tasks/windows11-integration.md#c136-matching-guarded-ui-service-and-pri-input-handoffs--20-december-2026)
completed the actual guarded UI and Observe export on the same
864 shared inputs. The current pair, all 40 selected build lanes,
235 control identities, ten pair/refusal controls and current PRI
inputs passed. Native PRI custody and W11-W05/OPEN-4 remain
held pending their original owner, mapping and retirement proofs. The effective native tokens, original
withdrawal and Core authority, coverage and mutation
retain their separate prerequisites.
[C137](../../tasks/s1.2-regression-readiness.md#c137-current-grouped-core-coverage-placement--20-december-2026)
verified the current three grouped Core policy bindings and exact
729-name coverage roster. The Phase/Step work placement refused
before any coverage command, and the independent full role remained
undispatched. Full nested admission feasibility timed out. Re-enter
through a separately proven permitted work placement and preserve
all file gates. [C138](../../tasks/s1.2-regression-readiness.md#c138-restore-coverage-workspace-capacity--20-december-2026)
retired fourteen obsolete worktree copies with verified recoverable
source and original receipt custody. That recovered 1.477 GiB of
distro space and restored the stable-core measurement prerequisite.
The actual private Linux Phase/Step run executed all 729 exact names
and passed every one of the ten selected per-file executable-line
gates on 1293820f. Its separate full-profile fit/window, current
critical-file mutation and durable service metric requirements remain
open. Reassess full-profile placement with the changed available
capacity and current admission. Preserve the failed C137 full nested
method and its stop condition. The current C132 source was signed and
pushed as [e84dd621](https://github.com/DavidOsipov/NevroTick/commit/e84dd621d6d19a752c3cb988f81b11b18dbc8150).
The later signed documentation-only commit
[c6231d06](https://github.com/DavidOsipov/NevroTick/commit/c6231d067c051baeb6861a546c1bfa858c820110)
retained the same product input map and completed all four hosted
workflows, including both portable product profiles. The original
e84dd621 product and correctness runs were cancelled. Refer to the
[exact-commit hosted results](../../tasks/engine-transport-pilot.md#signed-c132-development-publication--20-december-2026)
for their separate scope and skipped service row.
[C139/C140](../../tasks/engine-transport-pilot.md#c139-independent-december-20-audit-follow-up--20-december-2026)
address the December 20 measurement, verification and lifecycle findings.
The controlled Engine-to-Core experiment now distinguishes the newest
authenticated root contribution through a representable raw projection,
checks the original displaced phase bound and the middle advertised
terms, and observes the original mapping generation through Core.
The local mapped pre-thread rollback independently retires known ends
even when cancellation notification is interrupted. Preserve the
original uncertainty and the separate native [C140 service follow-up](../../tasks/windows11-integration.md#c140-mapped-host-rollback-and-build-evidence--20-december-2026).
The current local product bindings require their own compiler, metric
and Windows staging evidence before qualification. C138's completed
Phase/Step coverage retains its original 1293820f identity. Continue
the first actual production sample and original authority supplier
through the existing §7 prerequisites, with no clock effect until
admitted.
[C141](../../tasks/engine-transport-pilot.md#c141-current-compiler-qualification-and-independent-ready-source--20-december-2026)
completed the four ordinary external compiler-contract groups on
561b87c7 with 102 exact specimens, five legal executions and 97
required refusals. All original source and actual raw compiler
records matched the independent fresh-context review. The separate
FULL tool placement remained undispatched within that checkpoint's
original budget. Its independently reviewed direct-host inert
method is available for a new bounded entry with current inputs.
[C142](../../tasks/windows11-integration.md#c142-carry-complete-signing-requirements-through-the-scmfixture-archive-reader--20-december-2026)
adds the complete authored member signing requirement inventory to
the ScmFixture archive CLI, including the bounded resource-only DLL
format for the unsigned event profile. The current source roles and
all four portable archive profiles retain their existing selection
and signature-verification gates. The single stricter reader source
pin changes the 864-path product digest to 91103a0c. The current
policy readers re-admit that source; the actual C141 compiler
commands retain their 561b87c7 identity. Native package assembly,
complete shipping inventory, signer/trust, installed roles and all
current metric campaigns retain their original gates.
[C143](../../tasks/s1.2-regression-readiness.md#c143-admit-the-current-full-tool-and-work-placement--20-december-2026)
owns the bounded direct-host FULL placement preflight on 91103a0c.
It retains the original C137 timeout and C141 undispatched condition.
The actual placement and independent raw-result gate passed.
[C145](../../tasks/s1.2-regression-readiness.md#c145-current-grouped-conditioned-fit-coverage-and-window-readback--20-december-2026)
completed the separate one-run conditioned-fit coverage and exact current
window-role derived readback on 91103a0c. All 729 ordinary execution
identities and five per-file 90% gates passed. Keep that actual
physical FULL coverage evidence separate from the historical
Phase/Step run, mutation, baseline, native and runtime requirements.
[C144](../../tasks/windows11-integration.md#c144-reconcile-the-current-package-role-source-maps--20-december-2026)
recorded current clean UI (25ced140) and service (d635eaa0)
maps and eight actual changed shared digests from C134–C136. Its
independent readback returned late, so the planned gate remains
incomplete. The next actual graph/privilege source preflight needs
fresh service tool/vendor/owner and shared resource admission before
new guarded role links and matching UI staging.
[C146](../../tasks/windows11-integration.md#c146-current-service-graph-and-privilege-source-prerequisites--20-december-2026)
recorded a successful source preflight and observed graph completion
before the privilege run was interrupted. A WSL restart removed the
original private workspace, vendor and graph receipt. The current
prerequisite is incomplete. Restore the exact vendor and retain each
completed new lane's actual receipt in durable custody before continuing.
[C147](../../tasks/windows11-integration.md#c147-current-guarded-service-role-links-and-owned-scratch-handoff--20-december-2026)
was undispatched when interrupted. Preserve its original link and
capacity requirements; only the newly admitted source prerequisites
authorize the next guarded role-link stage. No installed role or
metric acceptance follows from either checkpoint.
[C148](../../tasks/engine-transport-pilot.md#c148-publish-the-verified-december-20-development-checkpoint)
reconciles the verified local development and qualification records
for the requested Git publication. It does not change the remaining
current production, native, mutation or complete-package prerequisites.
[C149](../../tasks/windows11-integration.md#c149-restore-current-service-source-prerequisites-after-wsl-restart--20-december-2026)
continues the actual current graph and privilege-source prerequisite
from signed C148. The exact recorded vendor was restored and admitted;
the current graph and its original durable receipt passed independent
review. The combined checkpoint could not dispatch privilege within
its original wall interval. [C150](../../tasks/windows11-integration.md#c150-receive-the-admitted-c149-graph-at-the-original-privilege-checkpoint--20-december-2026)
continues with that exact graph at the undispatched privilege lane,
charging against the remaining aggregate command budget. The actual
C150 privilege checkpoint and its independent source prerequisite
review passed. [C152](../../tasks/windows11-integration.md#c152-current-guarded-service-role-links-on-admitted-c149c150--20-december-2026)
uses those exact original receipts and current tool/source bindings at
the next guarded service role-link checkpoint. That actual four-command
link and independent original/durable artifact consumer passed.
[C153](../../tasks/windows11-integration.md#c153-conditional-preparation-for-current-guarded-ui-and-service-pairing--20-december-2026)
passes the actual matching guarded UI/Observe export, paired four-role
artifact checks and 51-asset Linux PRI-input handoff on those current
roles, with independent original and durable readback. C146 and C147 retain their
interrupted/undispatched dispositions. Native work needs its separate
original environment and ownership prerequisites.
The signed C148 Rust correctness workflow failed at the query timeout;
[C151](../../tasks/codeql-cloud-handoff.md#c151-rust-correctness-runner-retirement-after-hosted-timeout--20-december-2026)
reproduces and repairs the local subprocess retirement gap while
preserving the original queries, controls and limits. Its late affected
review remains incomplete. [C154](../../tasks/codeql-cloud-handoff.md#c154-integrated-correctness-runner-custody-before-process-identity-return--20-december-2026)
completes the bounded integrated launch/capture custody correction,
29 local methods and independent source review. Current complete hosted
correctness remains due. Hosted product, Repository Security and
automatic CodeQL on C148 passed.
[C155](../../tasks/engine-transport-pilot.md#c155-publish-the-current-runner-and-windows-build-follow-up--20-december-2026)
owns the separately authorized publication of the verified C149–C154
follow-up and the next exact-candidate hosted observations.
[C156](../../tasks/windows11-integration.md#c156-complete-receipt-operation-identity-and-sibling-readback-checks--20-december-2026)
owns the remaining QA-2 relative executable and sibling-readback
consistency controls. C153's original cross-build and pairing scope
remains on 91103a0c; the changed reader requires its own current source
map admission and affected artifact qualification.
[C157](../../tasks/s1.2-regression-readiness.md#c157-current-phasestep-stable-core-executable-line-coverage--20-december-2026)
passes the ten-file Phase/Step coverage gate on the admitted C156
product with current original and independent readback. Mutation,
baseline and other current qualification remain due.
[C158](../../tasks/engine-transport-pilot.md#c158-publish-the-verified-receipt-and-phasestep-follow-up--20-december-2026)
owns the separately authorized publication of C156/C157 and subsequent
exact-candidate hosted checks. The signed development revision is
`e904e4c9`.
[C159](../../tasks/engine-transport-pilot.md#c159-current-ordinary-external-compiler-contracts--20-december-2026)
passes the existing ordinary external compiler consumers on the
current product with 102 specimens, 111 commands, five legal
executions and 97 intended refusals. Current full-profile fit/window
coverage and other qualification and production/native prerequisites
retain their respective owners and acceptance conditions.
[C160](../../tasks/s1.2-regression-readiness.md#c160-current-full-conditioned-fit-coverage-and-matched-window-readback--20-december-2026)
passes current grouped FULL fit/window coverage using one original
physical execution with both current policy readers. Retain the
open baseline, mutation, native and production prerequisites.
[C161](../../tasks/s1.2-regression-readiness.md#c161-current-phasestep-stable-core-baseline--20-december-2026)
passes the current Phase/Step stable-core baseline (883 exact
named successes) in the admitted private nested Linux work
class. The distinct FULL baseline and other open gates retain
their existing conditions.
[C162](../../tasks/windows11-integration.md#c162-current-service-graph-and-privilege-source-admission--20-december-2026)
passes current service graph and privilege source prerequisites
before current guarded role links and pairing.
[C163](../../tasks/windows11-integration.md#c163-current-guarded-service-role-links--20-december-2026)
owns bounded current role-link preparation and the guarded
two-role static artifact prerequisite after C162 acceptance;
its original link was undispatched when the entry deadline
elapsed during pause.
[C164](../../tasks/windows11-integration.md#c164-resume-the-undispatched-current-guarded-role-link--20-december-2026)
passes the current guarded two-role static link within the
remaining original allowance after current prerequisite
reentry.
[C165](../../tasks/windows11-integration.md#c165-current-guarded-ui-and-service-pairing--20-december-2026)
passes the current guarded UI/Observe cross-build, four-role pairing and
portable PRI-input admission after exact completed-output custody. All 40
commands and 235 named tests are reconciled independently; native and
installed gates retain their existing prerequisites.
[C166/C167](../../tasks/development-backlog.md#emergency-handling-follow-through--3-december-2026)
pass the separately admitted current S3.3 journal compiler-role and
workspace journal line coverage (502/510 executable lines). The
changed shared test preserves exact reviewed/unreviewed campaign controls;
[C168](../../tasks/development-backlog.md#emergency-handling-follow-through--3-december-2026)
reconciles 127 current mutation descriptors covering 49 concrete
journal function bodies, with seven bodies ungenerated. Current campaign admission,
the distinct service fixture metric and native/production gates remain
with their existing owners.
[C169](../../tasks/s1.2-regression-readiness.md#c169-bounded-historical-checkout-custody-for-current-capacity--21-december-2026)
recovers 225,841,152 bytes from two independently reconstructed historical
source snapshots. Current baseline, service metric and mutation capacity
conditions remain open. [C170](../../tasks/engine-transport-pilot.md#c170-publish-current-compiler-coverage-and-windows-build-evidence--21-december-2026)
owns the separately authorized publication of the verified C159–C169
follow-up and current development candidate checks. Signed `c05229ac`
retains the same product identity and established staged verification.
[C171](../../tasks/s1.2-regression-readiness.md#c171-restore-direct-full-baseline-capacity-from-reconstructible-source-snapshots--21-december-2026)
reaches the direct five-GiB distro floor by retiring only reconstructed
index copies from eight historical snapshots. Unique local Git metadata,
changed working files, ignored evidence and all original staged object
dependencies remain retained. Re-admit the separate evidence placement
and current reserves before the FULL baseline. [C172](../../tasks/s1.2-regression-readiness.md#c172-current-full-conditioned-fit-and-window-baseline--21-december-2026)
passes the current selected FULL baseline (883 exact executions) with the
same actual execution accepted by both fit and window readers. Original
full tool, source, command and resource custody are reconciled. [C173](../../tasks/development-backlog.md#emergency-handling-follow-through--3-december-2026)
retains the current workspace journal mutation gate: changed storage still
does not establish its complete four-worker/export envelope, and current
descriptor dispositions remain open. C174 reviewed the current schema
and separate reservation/acknowledgment contracts. C178/C180 exercised
the current private settlement case and its directed local control.
[C181–C184](../../tasks/development-backlog.md#emergency-handling-follow-through--3-december-2026)
record the private successor's source binding, actual 26-command GNU
compiler result and 503/510 journal executable-line coverage, exact
output custody and scoped external-role controls. C186 at the same owner
refreshes the current schema-only reviewed catalog and exercises the
actual complete retained 127-descriptor inventory, including wrong
rendered diffs and the three distinct non-equivalent neighbors. All
166 selected current Python reader cases pass. The original product and
UI fingerprints remain identical and the active mutation policy is closed.
Actual generated mutation scoring remains due, subject to current resource
and descriptor admission. The historical physical results keep their
original role bindings.
[C175](../../tasks/s1.2-regression-readiness.md#c175-remaining-historical-source-and-generated-output-custody-feasibility--21-december-2026)
identifies a further conditionally reconstructible source subset and
holds the generated outputs pending exact vendor and ownership evidence.
[C176](../../tasks/codeql-cloud-handoff.md#c176-current-audit-follow-up-scratch-ownership-and-verifier-controls--21-december-2026)
addresses the next independent audit's runner scratch ownership, the
Windows test-only descriptor setup and live journal-policy refusal.
The current integrated Python controls and source-map re-admission pass.
Service and journal role identities retain the explicitly recorded test
and policy deltas, and interactive signing is pending. Current physical
qualification retains the applicable role-specific admission gates.
[C177](../../tasks/s1.2-regression-readiness.md#c177-remaining-index-exact-historical-source-recovery--21-december-2026)
records the verified retirement of 5,972 index-exact source copies,
complete dependency reconstruction and net recovered distro capacity.
C183 retired two exact newly owned producer copies with complete raw
custody. At its observation both thresholds remained unmet. C185 at the
same journal task retires only the verified duplicate source and excluded
derived-cache children of four completed outputs, preserving their complete
raw exports and original remaining results. Actual recovery leaves
5,569,892,352 distro bytes available, above the direct 5-GiB floor and
below the separate 6-GiB fixture floor. The full four-worker/export
journal campaign envelope is still unestablished. C182's journal line
scope passes on its recorded private source/role identity. C186's
current reader and prospective equivalence catalog retain the closed
live policy. C187 recovers a further 78,983,168 net distro bytes with
exact historical C36 intermediate custody. C188 identifies a scheduling
discrepancy at the journal mutation owner. C189 enforces zero additional
jobserver tokens with four outer workers, re-admits the changed role
sources, passes 106 focused source checks and obtains the actual current
127-descriptor listing. The descriptor and rendered diff identities
match C168. The campaign remains closed pending physical aggregate
worker and retained log/export resource admission. C190's ordinary
resource rehearsal observes four successful cold builds and seven
uncapped simultaneous four-compiler samples. The original artifact-reader
path premise refused the actual outputs before testing and warm builds;
retain the incomplete attempt and exact readback. The complete resource
envelope remains unestablished. The same journal owner records the
prospective artifact-path reader repair and exact derived scratch
retirement. Later actual entry needs materially changed capacity or
method evidence. The [independent P3 recheck](../../tasks/windows11-integration.md#c190-p3-current-secured-status-source-dependency-recheck--21-december-2026)
finds the existing approved-component and current actor/product-grant
issuer dependencies still govern source admission. The [C203 owner intake](../../tasks/windows11-integration.md#c203-first-protected-private-status-authorization-policy-intake--21-december-2026)
established the private fixed-role decision. David accepted the
[strict per-effect development profile](../nevrotick-owner-decisions.md#610-private-engine-status-authorization--21-december-2026).
[C206](../../tasks/windows11-integration.md#c206-private-status-observation-prerequisites--21-december-2026)
routes the missing Broker-side client observation and observation-age
consumer through the existing native adapter and reply owner. Its final
source checkpoint passed all 12 commands. [C208](../../tasks/windows11-integration.md#c208-current-candidate-and-cross-link-roster-re-admission--21-december-2026)
reconciles the old and current product maps. Preparation expired before
current policy/roster re-admission and compiler execution. [C209](../../tasks/windows11-integration.md#c209-keep-complete-scm-reports-on-the-original-service-object--21-december-2026)
adds a combined query-only SCM record owner and a same-object, guarded
peer consumer. Both GNU profiles passed 109 cases. The source checkpoint
remains incomplete after Windows-target Clippy diagnostics. [C211](../../tasks/windows11-integration.md#c211-bind-the-changed-current-source-and-fixture-roster--21-december-2026)
rebinds its exact analysis inputs and actual earlier fixture roster.
[C212](../../tasks/windows11-integration.md#c212-correct-the-newly-observed-msvc-diagnostics--21-december-2026)
addresses the two newly observed target diagnostics and rebinds the
successor candidate; all focused MSVC and current policy controls passed.
[C213](../../tasks/windows11-integration.md#c213-current-integrated-service-source-checkpoint--21-december-2026)
passes the current adapter's 109 cases in both GNU profiles and GNU
Clippy. The configured service checkpoint stopped on the actual host
storage floor. [C214](../../tasks/engine-transport-pilot.md#c214-current-external-compiler-contracts-and-nested-work-admission--21-december-2026)
retains the exact external compiler source and the inert preflight's
effective-limit refusal. Full service and external compiler qualification
require changed sustainable capacity and, for C214, admitted
effective-unit observation. [C215](../../tasks/windows11-integration.md#c215-recover-owned-historical-compiler-intermediate-space--21-december-2026)
addresses the scoped owned derived storage prerequisites.
[C216](../../tasks/windows11-integration.md#c216-re-enter-the-integrated-checkpoint-after-owned-space-recovery--21-december-2026)
passed the actual current 12-command service source checkpoint and the
independent cross-link prerequisite reader. [C217](../../tasks/engine-transport-pilot.md#c217-corrected-external-contract-environment-entry--21-december-2026)
passed the corrected inert entry and independently reconciled the current
private role inputs. [C219](../../tasks/engine-transport-pilot.md#c219-execute-the-previously-undispatched-current-external-compiler-contracts--21-december-2026)
executed all four current host external compiler groups. The corrected
[C223 independent readback](../../tasks/engine-transport-pilot.md#c223-correct-the-independent-external-compiler-result-readback--21-december-2026)
completed all 111 commands and 102 specimens, including five legal and
97 expected refusal cases. Preserve earlier incomplete attempts.
[C218](../../tasks/engine-transport-pilot.md#c218-recheck-the-standalone-peer-after-the-ordinary-dependency-cutoff--21-december-2026)
confirms ordinary peer dependency age eligibility and the missing fixed
nested resolver scope. [C220](../../tasks/engine-transport-pilot.md#c220-add-the-guarded-fixed-nested-peer-resolution-scope--21-december-2026)
and [C225](../../tasks/engine-transport-pilot.md#c225-independent-review-of-the-isolated-c220-peer-source-correction--21-december-2026)
prepare and independently review the isolated source correction. The
actual acquisition requires its quota, durable reserve, integrated source
and whole successor graph admission; preserve the verified private patch.
[C230](../../tasks/engine-transport-pilot.md#c230-preserve-the-isolated-peer-correction-for-later-integration--21-december-2026)
verified durable recovery of that patch and retired its isolated
worktree. The correction remains unintegrated.
[C221](../../tasks/windows11-integration.md#c221-scope-the-original-peers-effective-process-protection-query--21-december-2026)
identifies the documented original-process mitigation/descriptor read
rights and the still-missing installed creation-protection authority.
[C222](../../tasks/windows11-integration.md#c222-build-the-current-two-guarded-windows-service-roles--21-december-2026)
refused before build commands on the reserved vendor mount location.
[C227](../../tasks/windows11-integration.md#c227-correct-only-the-writable-parent-placement--21-december-2026)
independently admitted the corrected inert read-only alias and writable
child placement. [C229](../../tasks/windows11-integration.md#c229-retire-only-generated-c216-compiler-intermediates-before-alias-re-admission--21-december-2026)
recovered 315,588,608 scratch bytes while preserving direct and child
executed images; its 400-MiB objective remains incomplete.
[C228](../../tasks/windows11-integration.md#c228-re-admit-the-current-service-graph-and-source-through-the-accepted-alias--21-december-2026)
passed the six-command graph at the permitted canonical alias.
Its source checkpoint stopped at the optimized fixture compiler
on the host storage floor. [C233](../../tasks/windows11-integration.md#c233-preserve-the-historical-extracted-wsl-vendor-for-root-space-recovery--21-december-2026)
recovered 737,796,096 net distro bytes through verified historical
vendor custody. [C234](../../tasks/windows11-integration.md#c234-preserve-retired-partial-service-targets-and-reclaim-scratch--21-december-2026)
preserved both incomplete target trees and recovered 1,551,253,504
scratch bytes. [C235](../../tasks/windows11-integration.md#c235-re-enter-only-the-source-checkpoint-on-the-current-alias--21-december-2026)
passed the twelve-command source re-entry and independent actual
cross-link prerequisite readback. [C236](../../tasks/windows11-integration.md#c236-re-enter-the-guarded-two-role-cross-link-on-the-admitted-alias--21-december-2026)
passed the four-command guarded role link, original/relocated artifact
consumer and seven directed controls. Volatile build and vendor work
later vanished on interruption; the durable ten-file export and
receipts remain. [C237](../../tasks/windows11-integration.md#c237-prepare-matching-ui-and-portable-pri-work--21-december-2026)
prepares the current matching UI/portable pairing scope and requires
fresh actual environment and receipt binding before execution.
[C238](../../tasks/windows11-integration.md#c238-authorized-current-development-checkpoint-publication--21-december-2026)
owns the authorized development checkpoint publication. Current
installed identity, effective protection, product-grant supplier,
broader actor policy, P2/Windows authority and native holds remain open.
[C191](../../tasks/time-assurance-integration.md#c191-current-twelve-owner-roughtime-evidence-admission--21-december-2026)
re-admits the current twelve Roughtime owners. The exact inventory lists
765 descriptors in complete reservations of 376 and 389. The separate
actual GNU 40-library/68-integration line run confirms 317 filtered library
cases and passes all twelve 90% per-file line gates, including the changed
TCP owner. Fresh independent reviews reconcile the original inputs, actual
executions and retained results in their separate scopes. The 95% per-file
generated mutation qualification and admission, native verifier, physical
reference and production recovery remain open.
[C192](../../tasks/windows11-integration.md#c192-current-metadata-coverage-tool-and-control-entry--21-december-2026)
recovers and binds the exact previously absent portable metadata coverage
wheel. Two independent setup entries held actual control dispatch on
startup and original named-unit ownership. The latter remains open after
the spent C192 bound. A changed ownership method and current source,
resource and durable-output admission must precede the healthy and
missing-subprocess controls. Current portable line and mutation, native
and release results remain open.
[C196](../../tasks/windows11-integration.md#c196-actual-portable-metadata-collector-controls--21-december-2026)
resolves the C192 owner-entry hold with the observed original invocation
and both independently reconciled real collector controls. Current full
portable line and mutation roles require separate fresh entry and execution.
[C197](../../tasks/windows11-integration.md#c197-current-portable-metadata-executable-line-qualification--21-december-2026)
passes the actual current 296-case metadata line role, all five 90%
file gates, raw identity and independent context reconciliation. The
current source-bound context is available. Full generated mutation and
its exact tool and resource admission remain separate and open.
[C198](../../tasks/windows11-integration.md#c198-current-pinned-metadata-mutation-tool-artifact-acquisition--21-december-2026)
acquires and reconciles all 30 exact pinned distribution archives.
The separate offline tool/build and current mutation baseline,
inventory and critical-file gates remain due.
[C199](../../tasks/windows11-integration.md#c199-current-offline-metadata-mutation-tool-and-runner-controls--21-december-2026)
passes the exact current offline tool graph, source-built wheel
and independent runner controls. The current full generated
inventory and ordinary baseline precede mutation campaigns.
[C200](../../tasks/windows11-integration.md#c200-current-full-metadata-mutation-inventory-and-incomplete-baseline--21-december-2026)
generates 9,341 unfiltered descriptors. Actual ordinary discovery and
execution stop on omitted signing-test support dependencies. Preserve
the failed baseline and repair the frozen input and context binding
before another ordinary run or any mutation variants.
[C202](../../tasks/windows11-integration.md#c202-bind-signed-resource-test-inputs-in-the-frozen-metadata-qualification-tree--21-december-2026)
repairs the test-support closure; the frozen signing tests pass and all
296 intended names are discovered.
[C204](../../tasks/windows11-integration.md#c204-restore-original-portable-metadata-evidence--21-december-2026)
restores the exact original evidence after the recorded setup failures.
[C205](../../tasks/windows11-integration.md#c205-re-admit-metadata-context-and-complete-the-ordinary-baseline--21-december-2026)
establishes the historical context's exact relevant current inputs and
completes the 296-case ordinary baseline with the unchanged 9,341-descriptor
inventory. [C207](../../tasks/windows11-integration.md#c207-complete-current-generated-field-register-cohort--21-december-2026)
completed all 12 `fields.py` variants and their independent dispositions:
11 behavioral kills and one equivalent survivor, 11/11 adjusted. The
other five critical files (9,329 descriptors), full mutation gate and
separate native acceptance remain open. Continue bounded cohorts against
the exact current source, baseline and capacity. [C210](../../tasks/windows11-integration.md#c210-complete-current-generated-cli-entrypoint-cohort--21-december-2026)
stopped on the existing storage guard with 80 of 175 CLI descriptors
completed, four partial and 91 unstarted. Preserve the actual results and
resume the incomplete identities only with changed capacity evidence.
[C193](../../tasks/time-assurance-integration.md#c193-current-roughtime-requirement-to-mutation-reconciliation--21-december-2026)
reconciles the twelve current Roughtime requirement-bearing owners and
actual current test rosters against the generated inventory. The earlier
silent UDP-only peer gap is covered. The next separate controlled cases
are the final accepted-receipt closing cutoff and fixed fallback-plan
public admission, including invalid waits and no advertised route.
The current 95% generated mutation and native/authority gates stay open.
[C194](../../tasks/time-assurance-integration.md#c194-final-verified-receipt-cutoff-and-fixed-fallback-admission--21-december-2026)
adds the final late verified-receipt and fixed fallback public admission
controls and completes the current 766-descriptor inventory.
The new actual line role reports all 110 selected GNU cases and twelve 90% per-file gates passed. Current generated mutation, applicable compiler/lint,
production authority and native/package gates remain open.
[C195](../../tasks/time-assurance-integration.md#c195-current-roughtime-static-check-entry--21-december-2026)
retains the reviewed direct GNU/MSVC static-entry method and the spent
preparation/entry bound. That entry launched no Clippy command.
[C201](../../tasks/time-assurance-integration.md#c201-current-roughtime-and-windows-platform-static-checks--21-december-2026)
completes all four current controlled Roughtime and Windows Platform
GNU/MSVC-target Clippy rows with original retirement and matching
source/tool/vendor bookends. Production/native and mutation gates
retain their existing owners.
Other current critical-file mutation, service, production and native
requirements retain their existing owners.
[C80](../../tasks/windows11-integration.md#c80-signed-source-readback-for-the-windows-handoff--15-december-2026)
matched the guarded UI and both disabled service exports on the 864
shared product inputs of `91378fce`.
[C81](../../tasks/windows11-integration.md#c81-windows-input-readiness--15-december-2026)
staged those 51 artwork files with the pinned MakePRI inputs and
checked the disabled-role manifest. Before combined staging, W11-W10
still needs an admitted Windows run with the full and 50-asset maps,
original PRI, detailed XML and independent receipt after retirement.
[C114](../../tasks/windows11-integration.md#c114-deadline-evidence-for-the-owned-pri-run--16-december-2026)
bounds dispatch credit at command return, raw capture and private
export confirmation.
[C120](../../tasks/windows11-integration.md#c120-retain-interrupted-pri-controller-observations--16-december-2026)
keeps an interrupted local child's original wait result when known,
its bounded stream prefixes and the EOF observed on each pipe.
Even an exit of zero cannot confirm that operation.
[C130 Windows checks](../../tasks/windows11-integration.md#c130-original-entry-object-and-child-exit-evidence--16-december-2026)
join the entry compile to the UI link, reject relabeled resource
commands and require waitable pre-start children. Keep the
mapped deployment path on hold through original pipe retirement.
[C126](../../tasks/windows11-integration.md#c126-attribute-controller-cleanup-failures-to-the-original-call--16-december-2026)
records up to five fixed cleanup operation names on the affected
incomplete call. This distinguishes Start from Stop even when both
return the same bytes and exit code. The Windows supervisor, writable
capacity and effective mapping remain prerequisites. Native dispatch
stays disabled.
[C121](../../tasks/windows11-integration.md#c121-original-relay-exit-with-a-live-output-writer--16-december-2026)
retains the failed directory transfer.
[C123](../../tasks/windows11-integration.md#c123-original-writer-after-individual-guest-transfers--16-december-2026)
verified all six individual transfers. A surviving writer answered
after relay exit and exited normally. A Sandbox agent timeout
prevented the post-case census and recovery case.
[C125](../../tasks/windows11-integration.md#c125-original-writer-exit-and-inventory-in-one-observation--16-december-2026)
returned each process and file inventory with its original
result. In one offline guest the relay exited with zero twice.
The surviving writer answered in both cases. Normal release
emptied the job before the deadline. Recovery found the blocked
writer in the job, terminated it and observed an empty job
before the retirement cutoff. The host PRI controller still
needs its own Windows supervisor, capacity and mapping evidence.
[C127](../../tasks/windows11-integration.md#c127-confirm-mapped-worker-pipe-retirement-at-the-supervisor--16-december-2026)
withholds the pre-start result after either worker pipe reports
a failed close. Its review found a gap during readiness signalling.
[C128](../../tasks/windows11-integration.md#c128-keep-the-launching-attempt-responsible-through-notification--16-december-2026)
keeps the host with the launching attempt before the worker starts.
The Linux launcher checks both sides of an interrupted notification.
An unidentified or still-running worker leaves retirement unconfirmed.
[C131](../../tasks/windows11-integration.md#c131-mapped-bridge-ownership-before-thread-creation--20-december-2026)
checks C128-R5 through actual local stream and pipe acquisition
before thread creation. Retain each returned identity immediately
and attempt its release through the original launch owner.
Loss of an acquisition identity or release acknowledgement
withholds confirmed retirement. Keep guest activation, native
mapping, deployment and installed service behavior open.
The [event resource builder](../../tasks/windows11-integration.md#event-resource-publication-and-report-delivery--13-december-2026)
has a separate two-file publication. Preserve the output after a
failure to confirm either the filesystem operation or report delivery.
Recheck the original inputs and DLL before retry. The SDK, native
link and installed provider checks retain their own evidence requirements.
The [series completion check](../../tasks/engine-transport-pilot.md#c35-series-lifetime-and-protected-sender-observations--13-december-2026)
compares the final reading after teardown with the original series
origin, each outstanding registration and each transferred terminal.
A reversal retires the issuer. The collection result, timer failures
and previous charges survive. The fixture worker checks the final
reading separately from cleanup. This changes the product and service
inputs again. Keep the earlier compiler and native records attached
to their original candidates.
The [current Domain check](../../tasks/engine-transport-pilot.md#c36-continuity-ownership-and-pending-domain-admission--13-december-2026)
completed the separate compiler role on that product. The
[Broker split reply checks](../../tasks/windows11-integration.md#confirmed-bytes-at-split-reply-retirement--13-december-2026)
now observe the confirmed write count when a header expires
and when a revision changes during a short completion. C117
exercised the revised split trial. Keep OPEN-4 and the original
actor and channel-loss requirements through the final Core commit.
The [conditioned history controls](../../tasks/engine-transport-pilot.md#c37-conditioned-history-minimum-and-compiler-evidence--13-december-2026)
check the configured floor before retry and the effective minimum
after commit. The shared compiler reader compares the entire
diagnosed type identifier. These test and tooling changes require
their own product and service input records. Keep the generated
campaigns closed pending the existing capacity and admission checks.
The [MSIX staging and controller checks](../../tasks/windows11-integration.md#completed-controller-calls-and-cleanup--13-december-2026)
change the Inert producer attribution in the verification manifest.
The selected external compiler roles ran on `797dc96b` at that
checkpoint. Preserve the earlier package, coverage and
mutation records under their original inputs. For these staging
commands require a complete report in addition to successful exit.
The controller records an observed child exit even on loss of its
raw files. Any capture or cleanup loss leaves the run incomplete.
Retain the native dispatch hold.
The [S1.2 projection](../../tasks/s1.2-regression-readiness.md#project-a-committed-fit-to-a-common-instant--13-december-2026)
now evaluates a committed line at a supplied instant and preserves
the exact anchor. Use the [C40 record](../../tasks/engine-transport-pilot.md#c40-common-evaluation-of-a-committed-conditioned-history--13-december-2026)
for product `a53e0d46` and its affected compiler and service inputs.
The [C41 projection](../../tasks/s1.2-regression-readiness.md#fitted-phase-uncertainty-at-a-common-instant--13-december-2026)
preserves the selected line's geometry and reports the fitted mean
standard error at that instant on product `95d430eb`. The
[C42 fixture](../../tasks/engine-transport-pilot.md#c42-contribution-lifetime-at-selection--13-december-2026)
compares up to sixteen declared groups on one synthetic chart.
It checks all original contributor lifetimes and uses raw phase
with projected frequency, declared delay, dispersion and skew.
The [C43 comparison](../../tasks/engine-transport-pilot.md#c43-original-exchanges-at-comparison--13-december-2026)
checks for a common integer tick inside the original interval of
every winning source. A rounded overlap alone can bridge a gap.
Retain the outer result and the separate inner result.
The next S1.3 integration needs physically justified error bounds,
current receipt eligibility and a complete admitted population
under the saved quorum. Preserve dissent and original ages.
Keep clock revision, live withdrawal, receipt eligibility and the
final admission decision with the existing P2 and Windows owners.
The [Broker wake checks](../../tasks/windows11-integration.md#broker-clock-admission-on-a-failed-scm-wake--12-december-2026)
close the local mailbox on a failed control signal and carry the original
failure to connection admission and the terminal decision. Exercise the
actual handler, pending waits and service identities at native re-entry.
The [signed source checkpoint](../../tasks/engine-transport-pilot.md#signed-core-and-engine-source-checkpoint--12-december-2026)
records the verified product and service inputs. **Hosted Rust product
checks failed** in the [optimized Engine series](https://github.com/DavidOsipov/NevroTick/actions/runs/49004127289/job/150727564656)
on `1a96b43`. The [local follow-up](../../tasks/engine-transport-pilot.md#engine-series-and-calendar-checkpoint)
isolates seven port checks and preserves a bounded failure reason.
The hosted cause remains unknown. The [corrected product run](https://github.com/DavidOsipov/NevroTick/actions/runs/49089850380)
passed on `3dd389c7`. The PR41 service checkpoint was skipped.
All four hosted workflows passed on signed `17eed3fb`, including
[the product run](https://github.com/DavidOsipov/NevroTick/actions/runs/49117846464).
Its PR41 service checkpoint was again skipped. Keep those runs
separate from the [C43 product run](https://github.com/DavidOsipov/NevroTick/actions/runs/49121472688)
on signed `26c63ebd`, where all four workflows also passed.
All four workflows passed on signed `722beb3e`. The
[C44 product run](https://github.com/DavidOsipov/NevroTick/actions/runs/49124422124)
completed the default and explicit KE rows on those inputs.
The skipped PR41 service checkpoint gives no service execution credit.

The [AUD17 Engine checks](../../tasks/engine-transport-pilot.md#aud17-receive-chronology-and-publication-outcomes--12-december-2026)
extend that local run to 769 cases per profile. Each consumed datagram
constrains the next receive, even if it carried a NAK or was discarded.
Both the successor and two-job chronology cases must be present in
discovery and execution. The [joined calendar checkpoint](../../tasks/engine-transport-pilot.md#p2-joined-calendar-withdrawal-and-mandatory-identities--12-december-2026)
passed all 770 Engine cases in each local KE profile. It withdrew the
calendar lease after joined capture. Only new receipts could use the
replacement span. The [EP1 resource fixture](../../scripts/tests/test_verify.py)
now checks the exact optimized plan and additional discovered case.
The [independent roster](../../scripts/tests/test_engine_ke_dependency_profile.py)
requires 36 ordinary and 37 optimized cases on that candidate. All
406 verifier controls passed. Retain the earlier failed count check
as historical evidence. Require a current service source receipt before
linking, and keep production mapping and history admission open.

The [address-round and settlement checks](../../tasks/engine-transport-pilot.md#aud17-h1-ordered-address-attempts-and-t2-baseline-settlement--12-december-2026)
cover two additional time boundaries. Inside one round the Engine
refuses a claim earlier than the last transferred terminal before
setting up another socket. Across rounds the scheduler still needs
its own qualified chronology. Core checks a late baseline endpoint
against a longer retained reference without extending a shorter
issuing map. A coherent retry preserves actual delivery even when
the map can no longer supply feedback.
Local GNU ordinary and optimized profiles each passed all 771 Engine KE
and 686 Core cases. The separate doctest runs passed 103 and 119.
Two historical Core verifier fixtures now supply the manifest and chart
inputs their readers expect. The older metric bindings still refuse
that candidate. Preserve their original qualification scope.

The [Core clock-map checkpoint](../../tasks/engine-transport-pilot.md#clock-map-ownership-and-engine-admission-review--12-december-2026)
moved checked map construction and rebinding into a private module.
On `3fa65a36` all ten Phase/Step files passed the GNU line gate.
The listing contains 1,596 descriptors. The planner has 449 and
the clock map has 123. No new mutation score is available.
Keep the incomplete private-field compiler controls separate from the
passing public contracts.

The [two-job receiving handoff](../../tasks/engine-transport-pilot.md#p2-r1-receiving-time-before-second-job-submission--13-december-2026)
requires the next origin to meet the preceding terminal commit and
the greatest time observed while processing the joined receipts.
An expired first job can still supply a lower bound. The shared
cutoff remains independent. The local GNU Engine KE run on
`a42bf338` passed 776 tests per profile and 103 doctests.
The six-case baseline and all five directed substitutions passed
their checks. The generated Engine campaign remains closed.
Keep the original mapping, withdrawal and service-identity requirements
for production admission.

The [joined quality and split-reply checks](../../tasks/engine-transport-pilot.md#p2-actual-consumer-and-release-prerequisites--13-december-2026)
cover two points where the original owner still matters. Each quality
calculation receives one measured receipt. A peer timestamp outside the
declared window can disqualify the first measurement while leaving the
terminal measurement usable under the same declaration. Both Engine
profiles require this mixed outcome. The [Broker fixture](../../tasks/windows11-integration.md#withdrawal-before-split-reply-submission--13-december-2026)
rechecks a positive decision before offering each fragment and at the
Windows write slot. The [Windows operation test](../../tasks/windows11-integration.md#original-split-reply-through-windows-io-retirement--13-december-2026)
compares each original peer read with the writer's logical progress.
Sandbox refused setup on the first trial. The [later offline run](../../tasks/windows11-integration.md#split-reply-after-corrected-guest-input-admission--13-december-2026)
verified both setup inputs inside the approved copy-in root. On service
input `28cfd397`, the Windows test completed a 34-byte reply and
withheld success at four withdrawal points, including after all 34
bytes had been charged. It exercised one elevated guest process.
Keep original channel loss, intended service identities and continuity
until the final Core history publication as separate requirements.
On local product `8f9a8f07`, GNU Engine KE passed 777 cases per profile
and 103 doctests. Service input `a5236995` passed 244 cases per GNU
profile. The source reader accepted that receipt and rejected
all six changed test identities. Recheck the exact inputs before
linking. The production mapping and current metric gates remain open.

The [midpoint and rate controls](../../tasks/engine-transport-pilot.md#common-midpoint-and-rate-controls--13-december-2026)
use three synthetic exchanges. Engine checks their midpoint labels.
Core fits the same phases independently. Spacing the phases by receipt
time gives a different clock rate even though the points still lie on
a straight line. Both portable test profiles require the named cases.
This example exercises the arithmetic outside the live acquisition
limits. Production history still needs a qualified clock mapping,
current quality and uninterrupted authority. Four inputs to the
earlier service receipt changed. Re-admit the service source before
using that checkpoint for a link.

The [peer distance and precision controls](../../tasks/engine-transport-pilot.md#peer-distance-and-current-weighting-precision--13-december-2026)
keep the original nominal phase and acquisition age with the Engine's
conditional quality result. A controlled numerical transfer exercised
Core's whole-window weighting and fit. Reusing the historical precision
or substituting root distance changed the fitted rate. The receiving
owner still needs a current precision supplier independent of the
capture assumptions. Retain the original chart and receipt identities
and recheck age and withdrawal at the effect. Production history
admission and the Engine-to-Core dependency remain held.

The [conditioned residual scale](../../tasks/engine-transport-pilot.md#same-fit-conditioned-residual-scale--13-december-2026)
uses the lifted sum and the retained count from one completed Core fit.
The [coefficient standard errors](../../tasks/engine-transport-pilot.md#coefficient-standard-errors-on-the-original-conditioned-suffix--13-december-2026)
now use the weight sum, weighted center and centered time sum from that
fit. A refusal leaves the scale and the fit available. Keep the fixture
uncertainty path separate. The historical N2a campaign predates these
APIs. The [grouped Core checks](../../TOOLING.md#grouped-conditioned-core-checks)
select the complete ordinary roster. Require separate line and mutation
results for window preparation and variance, and for fit, arithmetic
and history. Preserve the independent compiler controls. Earlier N1
and N2a scores and equivalences stay with their original candidates.
The [13 December check](../../tasks/engine-transport-pilot.md#c29-audit-corrections--13-december-2026)
passed all five line gates on the earlier product. The
[current grouped rosters](../../tasks/engine-transport-pilot.md#c31-ordered-sender-and-joined-regressions--13-december-2026)
include the terminal rollback and storage checks. The
[C65 checkpoint](../../tasks/s1.2-regression-readiness.md#c65-current-conditioned-core-line-and-mutation-inventories--15-december-2026)
on product `1ea58f14` passed all five line gates and listed 319
window and variance cases and 673 fit, arithmetic and history cases.
The earlier 555 belong to C29. The
[C67 window run](../../tasks/s1.2-regression-readiness.md#c67-window-and-variance-campaign-admission--15-december-2026)
ran all 319 on a private GNU scheduler with zero extra jobserver
tokens. Both file gates remain incomplete. Preserve the raw 130/134
and 34/35 with four and one unresolved misses respectively.
[C77](../../tasks/s1.2-regression-readiness.md#c77-current-window-and-variance-review--15-december-2026)
reviewed the five cases against their own contracts on product
`91378fce` and ran the complete new 328-variant inventory under a
private policy. Raw catches were 136/140 and 34/35. The four and
one actual misses matched the five reviewed equivalences. Keep
the private GNU results with that candidate. The original C67
record and gaps outside generated mutations remain unchanged.
[C70](../../tasks/s1.2-regression-readiness.md#c70-grouped-core-scheduling--15-december-2026)
applies eight workers and zero extra tokens to the two GNU groups.
All five files met the line threshold on product `467d8c32`.
The C70 listings contain 328 window and variance variants and
697 fit, arithmetic and history variants. On `a794d193` C71
verified the three fit-group line gates and listed 723 variants
including 284 for history. Keep both repository campaigns closed.
The [C78 capacity review](../../tasks/s1.2-regression-readiness.md#c78-fit-capacity-review--15-december-2026)
confirmed the fit reader refuses all seven proper subsets and
the oversized complete inventory. The proposed groups of 439 and
284 require an independently reviewed execution method under the
512 combined limit, with one 1,200-second budget and complete
results for all three files. The [C83 rebuild measurements](../../tasks/s1.2-regression-readiness.md#c83-fit-rebuild-feasibility--15-december-2026)
averaged 35.46 seconds for a successful rebuild at the earlier
file proportions. The available 13.28 seconds per variant must
also cover compiler refusals and other work across the group.
Feasibility remains open pending changed capacity or method.
Retain the separate per-file thresholds and prior spent work.
The shared analysis helper changed after C69. The C71 compiler
roles use the revised inputs. Re-admit service checks on the
new clean projection before building.
The [C66 follow-up](../../tasks/s1.2-regression-readiness.md#c66-earlier-row-rounding-and-agreement-boundaries--15-december-2026)
distinguished 476.5 from 477 ns between two earlier rows, a changed
mapping from the original anchor and a full 16-source set from 17.
Its three directed checks carry separate development evidence.
None of these diagnostics authorizes a history append.

The [residual runs](../../tasks/engine-transport-pilot.md#residual-runs-on-one-original-conditioned-fit--13-december-2026)
now compare the extended decision count against its own threshold
and keep the fitted count separately. A failed comparison leaves
the same line available. The [conditioned selector](../../tasks/engine-transport-pilot.md#select-a-suffix-of-the-original-conditioned-observations--13-december-2026)
starts with every current observation, drops one oldest row per
failed comparison above the effective floor and keeps the first
terminal line with its statistics. It preserves the original batch.
The [history preparation](../../tasks/engine-transport-pilot.md#retained-observations-in-conditioned-history--13-december-2026)
accepts earlier rows for the decision while deriving weights and
scales from current observations. It handles warmup and the effective
floor. The [S1.2 history owner](../../tasks/engine-transport-pilot.md#exclusive-conditioned-history-append--13-december-2026)
now stages one original observation and its selection. The caller
can inspect all contributors before committing the next population.
Cancellation keeps the previous rows, precision and statistics.
The [controlled third append](../../tasks/engine-transport-pilot.md#c30-controlled-third-append-and-aud19--13-december-2026)
carried the original trailing receive and processing offsets for
three plain loopback observations. Publication succeeded at the
oldest contributor’s modeled age limit. One nanosecond later it
preserved the two earlier rows, precision and absence of a report.
For production, bind each row to its original authenticated receipt
and clock revision. Keep all contributors subject to the receiver’s
last freshness, precision, authority and withdrawal checks through
commit. Recheck the controlled handoff on changed inputs before
relying on it. The earlier experiment grants no production authority.

The [C69 paired publication check](../../tasks/engine-transport-pilot.md#c69-contributor-checks-at-paired-publication--15-december-2026)
lets the fixture caller inspect the exact numerical input and its
original receipt times together. A row used to choose the fit still
has to be fresh at publication even if the fit discards it. A capacity
victim removed before the computation contributes nothing. The final
declared instant governs the next operation. A changed precision
requires fresh preparation. At the receiving boundary, retain the
original pre-acquisition chart, bind the genuine receipts and keep
the current owner guard through publication. A declared time,
precision or chart cannot establish those conditions.

The [controlled loopback transfer](../../tasks/engine-transport-pilot.md#controlled-loopback-quality-through-a-conditioned-fit--13-december-2026)
preserved three original midpoint coordinates, phase numerators and
peer distances from the Engine through Core's fitted line and both
coefficient errors. Two midpoints had a half nanosecond. Dropping
those fractions changed the predicted rate beyond its arithmetic
bounds. This development check used plain loopback NTP, disposable
test observers and two declared precision values. Production needs
a current supplier for every contributor, withdrawal through the
commit and an independent replay guard beyond the numerical window.

The [original quality check](../../tasks/engine-transport-pilot.md#direct-quality-results-on-each-original-loopback-observation--13-december-2026)
now compares the returned phase and age directly against each
completion's captures. It checks the row and anchor identities and
the exact relative midpoint. Both Engine profiles require the
integration binary and case in discovery and successful execution.
The underlying loopback observations remain unauthenticated.

Keep the five [offline split reply observations](../../tasks/windows11-integration.md#split-reply-after-corrected-guest-input-admission--13-december-2026)
with service source `28cfd397`. The [cutoff control](../../tasks/windows11-integration.md#original-session-cutoff-before-reply-io--13-december-2026)
on `1e54cb60` takes the expected deadline at session creation.
C117 ran the revised trial on the admitted f217f538 build.
The next production crossing still requires the original
clock mapping, current quality and uninterrupted authority through
publication under the intended identities.

The [joined age controls](../../tasks/engine-transport-pilot.md#original-receipt-age-at-delayed-quality-consumption--13-december-2026)
keep the delay from packet acceptance to each guarded processing read.
The [original receipt](../../tasks/engine-transport-pilot.md#p2-receiving-and-service-custody-continuation--13-december-2026)
adds the time from the trailing receive capture to authentication.
This gives the caller the full historical interval even without a
measurement declaration. Conditional quality uses the same receipt.
A mapping refusal can preserve the observation. An absent, reversed or
expired read supplies no age. This is historical evidence. A later
history operation must still observe current time, recheck the original
rows and establish uninterrupted authority under the same owner.

The [controlled full-age experiment](../../tasks/engine-transport-pilot.md#c34-original-clock-evidence-at-the-receiving-boundary--13-december-2026)
remains outside the product. It distinguished an expired first receipt
from a timely successor, but failed the Windows size check and then
Clippy on a revised representation. Preserve the 512-byte terminal
limit and the two spent corrections. Require a reviewed projection and
fresh target checks before integration.

The [terminal join](../../tasks/engine-transport-pilot.md#both-original-receive-ages-at-the-terminal-join--13-december-2026)
also measures both original receive ages at the successor's guarded
processing read. The paired lab witness checks that each job ended
before the shared cutoff and the first ended by the next pre-send.
An absent observation leaves the individual results intact and
withholds the combined ages. A later admission still needs a fresh
check of the original rows. On `09ec7196` both GNU Engine KE profiles
passed the same 779 tests. The paired Windows consumer compiled and
linked. Runtime observation remains open. The ordinary Engine library
and time-domain compiler checks passed on the same product within
their separate scopes.

The [two-job age check](../../tasks/engine-transport-pilot.md#four-original-protected-ages-at-the-second-terminal-processing-read--13-december-2026)
extends both first-job ages through the second terminal processing
read. It requires four original receipts on one chart, both guarded
observations in each job and no observed power event in either job
or the gap. A refused observation leaves the jobs individually
inspectable. Historical ages alone cannot establish physical
continuity, current mapping or eligibility for Core.

The [delayed history controls](../../tasks/engine-transport-pilot.md#preserve-exact-observations-through-delayed-history-work--13-december-2026)
check the first receipt again at the second guarded read of the
same job. In the controlled mapping, the older receipt can expire
even when both individual checks succeeded. Separately, Core
recomputes the earlier rows' weights when the population changes.
Keep the original exact midpoints and phases. A later publication
must check all retained rows at its own final read, with current
precision and the original authority. The production suppliers
and history transaction remain open.

The [controlled mapping reissue](../../tasks/engine-transport-pilot.md#original-mapping-reissue-between-joined-receipts--13-december-2026)
preserves the first decision when withdrawal occurs between receipts.
The replacement cannot complete the old pair even with identical
mapping values. A new job needs fresh receipts. The installed
services still need the original channel and continuous withdrawal
through the final history decision.

The [pre-start privilege observation](../../tasks/windows11-integration.md#configured-service-privilege-observations-before-activation--13-december-2026)
uses one role policy for configured names and the separate startup
token check. The private reader carries the measured disposition
through the provisioning access comparison. The [standard-user check](../../tasks/windows11-integration.md#original-standard-user-service-types-at-pre-start--13-december-2026)
also compares both status types with the final deployment samples.
Both [pre-start results](../../tasks/windows11-integration.md#c104-configured-sid-types-and-resource-tool-checks--16-december-2026)
retain the original Engine and Broker SID-type DWORDs. Evaluate
the role profile and later effective tokens separately.
Preserve the live opening check and both original service objects.
Rebuild and bind the observer together with its reader at the next admitted installed
run. W11-W05/W10 still need the original service objects, intended
accounts, current effective tokens, protected recovery and continuous
withdrawal through Engine history consumption.

The [package observations](../../tasks/windows11-integration.md#aud17-portable-publication-and-cleanup--12-december-2026)
distinguish the verified Linux behavior from outstanding cleanup and
Windows work.
The [ordinary compiler checkpoint](../../tasks/engine-transport-pilot.md#current-engine-and-time-domain-compiler-admission--13-december-2026)
passed on the 862-input product `a5dfc5ca`. Keep the original and copied
product checks together. Re-admit after any bound input changes. Engine
constructor and time-domain compiler results grant no mutation, fuzz,
native or production history credit. The changed shared verifier
invalidated the earlier service receipt. A fresh graph and source
checkpoint admitted the split-reply test link on service input
`a7424a09`. The terminal-join change invalidated that service input
at two Engine files and the shared analysis helper. The subsequent
[service checkpoint](../../tasks/windows11-integration.md#split-reply-after-corrected-guest-input-admission--13-december-2026)
re-admitted the graph, source and index before linking on `28cfd397`.
Recheck all three before another link.

The subsequent
[private Engine reader](../../tasks/engine-transport-pilot.md#completed-reply-binding-in-the-private-engine-reader)
checks exact completed Broker bytes. The original timed run remains
incomplete. The [later service checkpoint](../../tasks/windows11-integration.md#original-reader-and-completed-reply-checkpoint--12-december-2026)
admitted the final typed tests in both GNU profiles. It also exercised the
original Broker reader at the first accept. A missing-reader control
aborted before reporting its assertion. Keep that gap open. Require
current source and index admission at any subsequent link.
The [calendar interval check](../../tasks/engine-transport-pilot.md#p2-original-observations-for-the-first-qualified-history-entry--12-december-2026)
uses the complete exchange window at the controlled receiver. A transition
at the opening instant alone leaves the exchange on one side of the
boundary. A later known or possible transition through the closing instant
separates candidate times. Keep the independent event guard and date,
scale and calendar provenance requirements at production admission.
Keep the cross-process revision supplier and final history guard open.
Positive admission requires qualified full-span mapping and withdrawal,
current strict NTS trust, and independent date/era/scale and quality evidence.
The [physical-reference qualification](../../tasks/windows11-integration.md#reference-feasibility-disposition--26-november-2026)
is held until concrete reference, access, calibration or method evidence changes,
or David approves a different approach.

At the integrated exit, one authenticated, qualified current exchange appends
exactly once at the real Core history consumer. A fresh exchange succeeds after
qualified reissue. Unmapped, stale, foreign, duplicate, span-crossing and
excess-error exchanges add zero history and leave freshness unchanged.
Check withdrawal just before commit and late delivery at the same consumer.
Both preserve the original observation age, work charge and retirement.
Insufficient agreement stays below Tracking and the slice performs no clock write.

| Existing owner | Next work or re-entry condition |
| --- | --- |
| QA-CI-1 / S2.1, W11-W01 and Rust CI | Closed on `02955b5`. The [raw hosted readback](../../tasks/engine-transport-pilot.md#qa-ci-1--include-the-python-timing-reader-tests-in-hosted-verification) confirms the timing and cross-link case runs and the portable Rust writer-to-Python reader pass. |
| AUD11-T1 and AUD12-T1 / Engine timing | The [GNU KE suite](../../tasks/engine-transport-pilot.md#aud12-t1--isolate-the-between-job-reversal-from-member-containment) passed with modeled inputs. The Windows-specific matrix passed MSVC-target compile and Clippy. Rebind the changed receiving test and current roster before affected metric qualification. Native execution of the matrix and actual capture remain open. |
| PEER-01 / standalone NTS-KE peer and dependency owner | Both [standalone policy rows](../../tasks/engine-transport-pilot.md#restore-standalone-advisory-acquisition-and-reproduce-the-policy-stop) refused yanked `pin-project-lite 0.2.17`. The [ordinary-policy feasibility check](../../tasks/engine-transport-pilot.md#check-an-ordinary-eligible-standalone-peer-dependency--12-december-2026) independently rules out all older compatible releases: each is yanked. Version 0.2.19 reaches the existing 14-day threshold on 16 December at 20:29:14.589489 Tbilisi. Re-enter with a separately admitted successor lock, fresh metadata and both frozen policy checks. A matching peer link and in-window trust inputs gate its offline replay. |
| OPEN-8/R-05 / crypto and Windows platform | Advance the native access and custody matrix for the [three-root OPEN-8 binding](../../tasks/s0.1-crypto-feasibility.md#bind-all-open-8-output-roots-before-dispatch--11-december-2026). [C106](../../tasks/s0.1-crypto-feasibility.md#c106-open-8-original-enrollment-through-settlement--16-december-2026) joined live enrollment, grant and terminal acceptance in one offline invocation. Next compare the required operations and ordinary-token denials on the same effective objects at admitted native re-entry. Windows lifetime, resume bound and service-context revocation remain open. Renew and rebind expired signed inputs. |
| CORE-MUT / S1.3 and QA | The [`phase_plan` attempt](../../tasks/s1.3-source-selection-readiness.md#grouped-core-reader-cache-campaign-result--6-december-2026) stopped at 473 of 509 outcomes, with no accepted owner result or nine-owner union. The [closed Phase/Step source refresh](../../tasks/engine-transport-pilot.md#refresh-the-closed-core-phasestep-basis--12-december-2026) records an earlier candidate. The [full-file feasibility check](../../tasks/engine-transport-pilot.md#core-mut-full-file-accounting-feasibility--12-december-2026) confirmed that splitting a run cannot satisfy the 512-per-file limit for 567 descriptors. The [ten-owner listing](../../tasks/engine-transport-pilot.md#clock-map-ownership-and-engine-admission-review--12-december-2026) now fits the per-file and 2,048 aggregate listing limits. A campaign may cover at most 512 variants. Require current bindings, reviewed whole-file cohorts, complete union evidence and the revised observation method. Campaign admission is closed. Apply the [Core stop and re-entry rules](../../tasks/s1.3-source-selection-readiness.md#core-stop-and-independent-receiving-context--5-december-2026) before a new bounded attempt, preserving spent work and the 90%/95% gates. |
| AUD11-RT3/RT4 / TA-W03/04/06 | The [12-owner listing](../../tasks/time-assurance-integration.md#re-admit-the-vendor-snapshot-and-run-the-live-listing--11-december-2026) reproduced 761 descriptors on its original candidate. The [silent-peer regression](../../tasks/time-assurance-integration.md#refuse-tcp-fallback-for-the-silent-udp-only-peer--11-december-2026) reached both fallback refusals in the new 108-case GNU coverage run. Refresh the inventory for the new identity before relying on it. The bounded campaign recipe, per-file mutation qualification and native evidence remain open. |
| AUD11-W2 and AUD12 / W11-W02 and S3.3 | Use the [direct cutoff and exact fixture roster](../../tasks/windows11-integration.md#direct-reply-resolution-observes-the-original-cutoff--11-december-2026) and [locked-journal/compiler readback](../../tasks/development-backlog.md#aud12-locked-journal-and-compiler-evidence--11-december-2026) at their recorded GNU/static scopes. Native IPC, current journal metrics and physical durability have their own pending exits. |
| AUD13 / S3.3, W11-W02 and S2.1 | Use the [journal archive and compiler controls](../../tasks/development-backlog.md#aud13-journal-archive-and-compiler-evidence--11-december-2026), [cross-link receipt checks](../../tasks/windows11-integration.md#aud13-e1--admit-process-and-profile-evidence-at-cross-link-intake) and [joined coordinate-failure control](../../tasks/engine-transport-pilot.md#aud13-l1--preserve-joined-history-after-failed-clock-coordinates). Keep exact source and execution identities. Native controls and current mutation qualification remain open. |
| W11-W10 / delivery | The [guarded pack-input stager](../../tasks/windows11-integration.md#reconcile-the-guarded-replacement-ui-before-publishing-pack-inputs--11-december-2026) checks the replacement UI's original PE claims. Both guarded stagers and archive readers [reconcile the two service roles](../../tasks/windows11-integration.md#reconcile-the-linked-service-pair-at-the-guarded-msix-consumers--12-december-2026) with the lab policy and original PE, PDB and map bytes. Use a fresh source checkpoint before the next link. The [private PRI handoff](../../tasks/windows11-integration.md#aud16-private-pri-handoff--12-december-2026) passed portable controls. Bind the original native artifacts, confirm MakePRI and installed behavior, and complete supported CRT distribution, servicing and the runtime inventory for all shipped roles. Signing, TUF integration and final acceptance remain open. |

The [LOG-01 timing and QA-01 reporting repair](../../tasks/s1.3-source-selection-readiness.md#automaticadaptive-proposal-timing-repair--5-december-2026),
[QA-T01/QA-T02 oracle repairs](../../tasks/development-backlog.md#journal-retry-independent-audit-and-history-control--4-december-2026)
and [AUD9 fixture lockfile verification](../../tasks/build-optimization.md#aud9-dependency-admission-and-exact-fixture-replay--10-december-2026)
are resolved within their recorded scopes.
Independent service, delivery and fixture UI source work can proceed under the
existing [execution holds and accepted deferrals](#resume-in-dependency-order--23-november-2026).
The [OD-10 proof deferral](../nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
places formal verification after V1.

**B1 source checkpoint — 6 December:** the
[selected Engine image and managed-observer binding](../../tasks/build-optimization.md#b1-selected-engine-native-image-and-managed-observer-source-child--6-december-2026)
distinguishes the alternative Cargo libtest/facade image, its actual feature
selection, and the separate PowerShell, generated script and CLR adapter roles.
The focused source controls and independent review passed. This is partial
source attribution: the other B1 images, selected module graphs, emitted and
loaded bytes, effective native policy and installed package remain open. The
manifest/checker edit changes exact product candidate identity; closed Core
metric policies retain their historical candidate and require full readmission
before a new campaign.

The exact `1635b3e` [hosted Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/47572552680)
stopped in portable-analysis setup before Rust execution. One synthetic
equivalence fixture omitted newly bound Engine source files. The fixture repair
passed the affected 268 Python controls locally. Its hosted Rust run was
cancelled after the succeeding source push, so it supplies no full Rust pass.
The failure and repair are recorded in the
[B1 task](../../tasks/build-optimization.md#b1-selected-engine-hosted-fixture-repair--6-december-2026).
This does not change the next source slice or grant Rust/native qualification.

**B1 service fixture source checkpoint — 6 December:** the
[separate Cargo libtest role](../../tasks/build-optimization.md#b1-service-fixture-libtest-source-child--6-december-2026)
now binds the implicit library test target, selected development edges, copied
cross-link recipe and hash-suffixed emitted-image attribution without making it
a third SCM service. Focused source, consumer and exact-type admission controls
passed locally. This is source attribution only; current hosted Rust execution,
the complete selected module graph, native image policy and installed package
still need their own exact-candidate evidence.

The exact `dc8bd01` [hosted Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/47575101036)
stopped before Rust execution on one stale synthetic Phase/Step union identity;
Repository security passed. The [B1 task follow-up](../../tasks/build-optimization.md#b1-service-libtest-hosted-fixture-follow-up--6-december-2026)
records the narrow copied-roster repair and local 117/117 configured control
result. A separate historical Stock19 reader class initially had 23 failed
subcases because its 840-input receipt candidate is not the live 854-input
product. Its synthetic reader fixture has been repaired and the local module
passed 229/229, including an unpatched refusal of live input before receipt
read. Historical Engine metric bindings stay closed; no old receipt is promoted
to this candidate. A separate local readback admitted the retained original
840-input packet for its own historical binding; it supplies no current metric
pass. The corrective hosted result remains open.

The succeeding `7d8f2aa` [hosted Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/47576232515)
stopped still earlier: the environment control read a disappearing descendant's
`/proc` status and received `ESRCH`. The runner's owned-descendant refusal and
cleanup had completed. The [B1 task](../../tasks/build-optimization.md#b1-environment-descendant-status-test-race--6-december-2026)
records the narrow test repair and direct plus isolated 40/40 local results.
The subsequent signed `7142245` candidate passed its
[hosted Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/47578438910)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47578438925);
the PR41-only fixture job was skipped on this main push.

**B1 ScmFixture Inert source checkpoint — 6 December:** the
[source-only laboratory application role](../../tasks/build-optimization.md#b1-scmfixture-inert-application-source-child--6-december-2026)
binds seven current C, manifest, stager and package-reader sources and their
selected route shapes. The combined candidate passed 869 relevant Python tests
locally and independent source review. The historical `build-r4.sh` recipe is
unavailable, so exact compiler/link argv and current source-to-PE attribution
remain open. Emitted package membership, installed activation, effective native
policy and signed MSIX also require their own evidence. The x86-64 preentry
probe does not lower the required v3 product floor. Hosted Rust and security
results passed for the signed `7142245` source candidate; emitted and native
qualification remain open.

**B1 pre-start identity source checkpoint — 6 December:** the
[installed-identity source child](../../tasks/build-optimization.md#b1-w11-pre-start-installed-identity-source-child--6-december-2026)
binds the observer's System32 PowerShell launch to its installed-identity
script, imported module and named precompiled helper, with the intended C#
helper source pinned separately. Strict, copied-source and product admission
consume this closed roster. Compiler argv, emitted DLL identity, loaded modules,
effective native policy and installed package remain unqualified.

**B1 Inert static feasibility — 6 December:** the
[current WSL recipe](../../tasks/build-optimization.md#b1-scmfixture-inert-wsl-static-recipe--6-december-2026)
produced a source-bound unsigned PE/PDB pair with checked baseline/v3 ISA and
static image declarations. Its ten focused controls pass. A scoped LNK4099
exception means the full warning-fatal build is still open; at that checkpoint
B2's role-specific `0x800` import profile, emitted package membership, native
policy and signed installed behavior also remained open. The strict role pins
the recipe source without promoting this private build into final image or
package evidence.

**B2 Inert static profile — 6 December:** the
[System32-only source child](../../tasks/build-optimization.md#b2-inert-system32-only-static-profile--6-december-2026)
keeps the common PE reader's `0xA00` default for other roles and selects an
exact `0x800` profile for the Inert recipe. A fresh isolated WSL build
recorded the emitted flag, sole `kernel32.dll` direct import, zero delay
imports and matching PE/PDB; focused reader and recipe controls pass. This is
static/source evidence. The scoped LNK4099 exception, complete runtime
module closure, final package, native policy and signed installed operation
remain open under B1–B5 and W11-W05/W11-W10.

**B1 ScmFixture Inert payload handoff — 6 December:** the
[receipt-bound stager](../../tasks/build-optimization.md#b1-scmfixture-inert-receipt-to-payload-handoff--6-december-2026)
now requires a separately selected static build-receipt digest and checks the
held Inert PE/PDB pair against current source, recipe and reader pins before
payload publication. The affected portable suites and strict admission pass;
the retained B2 pair passes the new static reader. The historical ArtworkLab
route remains separate. Receipt selection is not compiler authentication or
package qualification; warning-fatal build, loaded modules, native policy,
signed installed package and release evidence remain open.
The [receipt command and tool follow-up](../../tasks/build-optimization.md#inert-build-receipt-command-and-tool-reconciliation--6-december-2026)
now rejects a repinned receipt whose compiler, linker, or inspection vectors
contradict the fixed recipe. It checks the selected tool and library digests,
Python invocation and declared limits before payload publication. The retained
B2 PE/PDB pair passes the revised stager.
The [guarded ScmFixture handoff](../../tasks/build-optimization.md#guarded-service-handoff-for-fresh-scmfixture-staging--6-december-2026)
now requires the entry object and both service maps before publishing pack
inputs. The actual stager refused the unguarded control and accepted the
retained guarded exports.
The [current guarded link and pack-input checkpoint](../../tasks/build-optimization.md#current-guarded-scmfixture-link-and-pack-inputs--6-december-2026)
then passed all 22 configured WSL commands and independently checked both
emitted service pairs. Fresh pack inputs use those pairs and the scoped B2
Inert image. The MakeAppx invocation and archive readback remain the next
package step after native admission, followed by signing and installed checks.
The [exact service entry readback](../../tasks/build-optimization.md#exact-scmfixture-pre-crt-entry-readback--6-december-2026)
confirmed empty executable TLS callback tables, the emitted refusal and CRT
edges, and unchanged direct import declarations. Module initializers and
installed startup retain separate native checks. The [warning-fatal Inert
checkpoint](../../tasks/build-optimization.md#inert-warning-fatal-link-with-the-original-type-server-pdb--6-december-2026)
now supplies the freshly staged Inert image and pack-input inventory. Both
guarded service images and all six SDK inputs keep their original byte pins.
The [TLS index follow-up](../../tasks/build-optimization.md#pe-pre-entry-tls-index-admission--6-december-2026)
checks the loader's index storage separately from the callback metadata.
The guarded service and Slint exports passed readback. The Inert receipt and
pack-input inventory now bind the updated reader. Native packing and loader
observations retain their existing prerequisites.

The [linked CRT TLS index follow-up](../../tasks/build-optimization.md#linked-crt-tls-index-readback--6-december-2026)
now ties the guarded UI and both service PE index pointers to the original
`_tls_index` public in their pinned linker maps. The three retained pairs
passed fresh readback, and neighboring in-memory pointers refused. A new
warning-fatal Inert static receipt and 13-file pack-input inventory bind the
updated reader. This is WSL static evidence; native MakeAppx, loader
initialization, installed startup, signing and package qualification remain
open under the existing W11-W05/W11-W10 owners.

The [guarded ScmFixture archive readback](../../tasks/build-optimization.md#guarded-scmfixture-archive-build-readback--7-december-2026)
joins the archived images to their original service link and Inert build
receipts. It passed on a synthetic archive using the retained emitted images.
Apply that profile to the exact MakeAppx output after native admission.

The [10 December Inert refresh](../../tasks/build-optimization.md#refresh-the-scmfixture-inert-reader-after-pr-47--10-december-2026)
restores the recipe's PE reader binding after PR #47. The warning-fatal WSL
build and actual stager produced a checked 13-file pack-input inventory.
The next packaging observation is the separately admitted offline MakeAppx
run and readback of its exact archive.

**B1 rendered deployment-owner source checkpoint — 6 December:** the
[rendered-entry source child](../../tasks/build-optimization.md#b1-w11-rendered-pre-start-deployment-owner-source-child--6-december-2026)
pins four candidate authoring/host sources: the full-mode Python renderer,
template, conditional mapped attempt and activation publisher. Strict and
product admission bind their source bytes and selected fragments, with explicit
test-composed and missing concrete guest/installed-activation status. The
PowerShell relay entry is test-generated, the receiver is not connected by a
concrete guest owner, and the template's declared session import has further
unclosed `prestart_child.psm1` dependency. This row claims no connected
host-to-guest route or fixed OS host image. Emitted/staged script bytes, CLR
compilation, loaded modules, effective native policy and installed package
remain open. The isolated local source checkpoint passed the affected 432
Python cases and standalone strict entry; no Windows or package qualification
ran. W11-W05 owns the concrete guest activation and module-closure next step.

**B1 imported module source follow-up — 6 December:** the
[PowerShell module-chain source child](../../tasks/build-optimization.md#b1-w11-pre-start-imported-module-source-follow-up--6-december-2026)
adds the directly imported session and child modules to that six-source role.
Strict and product admission now pin the template-to-session-to-child source
relationship and selected precompiled-helper load fragments. The separate
`Add-Type` branch is identified as source, without attributing a produced DLL
to it. The concrete mapped guest, helper compiler/output identity, staged entry,
actual loaded modules, native policy and installed MSIX remain open. The earlier
four-source checkpoint stays scoped to its original candidate and tests.

**B1 helper compiler-contract source child — 6 December:** the
[fixed helper source plan](../../tasks/build-optimization.md#b1-w11-pre-start-helper-compiler-contract-source-child--6-december-2026)
pins four C# inputs and one x64 Framework64 compiler argument sequence; its
readback requires an independently pinned fixed-name DLL. The rendered-owner
role now binds the plan and source files through strict/product admission.
No compiler, reference assembly, process or emitted DLL was admitted or run
in this source child. The historical private helper digest supplies no current
source-to-DLL attribution, and the native/installed holds remain.

**B1 guardian runtime Add-Type source child — 6 December:** the
[separate six-source role](../../tasks/build-optimization.md#b1-w11-pre-start-guardian-runtime-add-type-source-child--6-december-2026)
binds `prestart_deployment_guardian.ps1` to its ordered four existing helper
C# inputs plus `prestart_deployment_job.cs`. Strict/product admission pins the
guardian script in checker code and the manifest, and checks its literal
adjacent names-to-Add-Type block. This lexical source gate does not prove
PowerShell data flow or CLR execution. The job source names the
fixed PowerShell guardian/relay launch entries; upstream activation and relay
remain test-composed. No named DLL, loaded CLR module, concrete guest receiver,
staged script, watchdog image, native policy or installed package is qualified.
This is another partial B1/CHECK-20/26 source checkpoint.

**Next independent source slice — 6 December:** continue
[B1's Windows image/module roster](../../tasks/build-optimization.md#exploit-hardening-closure--28-november-2026)
with W11 pre-start emitted/loaded helper evidence under CHECK-20/26 and
W11-W05. The [helper-method feasibility check](../../tasks/build-optimization.md#b1-pre-start-helper-native-method-feasibility--6-december-2026)
found no admitted first compiler owner. Prepare and independently review a
fixed native owner for the four-source role and its image/build route before
guest execution. The
[source-feasibility follow-up](../../tasks/build-optimization.md#b1-pre-start-helper-native-method-feasibility--6-december-2026)
found no concrete guest owner image/build/export route or fixed work and receipt
locations at that earlier checkpoint. The [source-route reassessment](../../tasks/build-optimization.md#b1-pre-start-helper-native-method-feasibility--6-december-2026)
supersedes the initial C choice after finding that the retained xwin inventory
pins no SDK headers. The selected source route is one fixed diagnostic Rust
owner in the standalone service fixture, with narrow local Win32 calls and no
product native façade. Its source and feature graph are development-checked;
the Windows-target image, PE/PDB and role-specific v3/hardening profile remain
unadmitted. A C fallback needs a pinned header or reviewed ABI closure. Bind
the owner image/export, guest actor and protected staging/work/output/receipt locations,
compiler/reference identities and host/guest run correlation before guest
execution. No admitted compiler-owner image exists yet.
One [read-only preserved-guest predicate](../../tasks/build-optimization.md#b1-pre-start-helper-native-method-feasibility--6-december-2026)
observed an Administrator setup actor and presence of Framework64 `csc.exe`
and four named assemblies, while both proposed mapping directories were absent.
It supplies no byte, reference-resolution, owner-image or native-custody credit.
The fixed helper command now explicitly names those four absolute references
and disables implicit `mscorlib` selection; the guest still needs an admitted
legal compile and exact held assembly identities.
The [fixed share-plan source child](../../tasks/build-optimization.md#b1-pre-start-helper-native-method-feasibility--6-december-2026)
prepares two exact read-only-input/writable-output `wsb share` argument vectors
and has seven focused WSL controls. It has not shared a directory or observed
the guest mapping. Re-admit the mapped objects, source bytes and output custody
at the actual share effect before any compiler dispatch. The fixed two-leaf
owner-output reader checks `receipt.json` against the same DLL bytes and a
separately selected expected `FilePin`; the existing DLL-only reader remains
available for a dedicated transfer directory. Neither is native qualification.
The [helper pin readback follow-up](../../tasks/build-optimization.md#independent-compiler-input-pins-in-helper-readback--6-december-2026)
also requires an independently selected compiler digest and ordered reference
digests. Their actual held bytes remain a native method prerequisite.
The diagnostic Rust compiler owner now has a passing guarded six-command
GNU/MSVC graph, fixture formatting, GNU/Windows-target Clippy and host fixture
test on the final source candidate. The source-role and WSL reader controls pass.
The separate `prestart-link` export lane now binds this diagnostic target with
root/copied role admission, exact Cargo and linker attribution, static PE/PDB
readback and atomic WSL publication. The two SCM hosts retain their own lane.
The source-only recipe grants no native role status; a bound graph and privilege
checkpoint are required for each exact image-export candidate.
The [later B1 static image checkpoint](../../tasks/build-optimization.md#diagnostic-image-static-cross-link-checkpoint--6-december-2026)
records a passing WSL cross-link and independent PE/PDB readback for its exact
earlier staged tree. This roadmap update changes the index epoch; re-admit
before dependent image use. Native actor, mapping, compiler, DLL and complete
package gates remain open.
The [compiler completion cutoff repair](../../tasks/build-optimization.md#refuse-late-terminal-observations-in-the-guarded-compiler-owner--11-december-2026)
refuses a late process, job and pipe settlement before DLL transfer. The
portable cutoff control, configured source checkpoint and refreshed static
PE/PDB build passed. Native timeout and retirement observation remains
under the same actor, mapping and custody prerequisites.
The [diagnostic image handoff source checkpoint](../../tasks/build-optimization.md#b1-diagnostic-image-handoff-source-checkpoint--6-december-2026)
now prepares an exact third read-only image share and fixed guest command without
dispatch. It requires a fresh current-index image receipt before use; the prior
static receipt retains credit only for its recorded tree. The preserved guest's
ordinary actor, effective shares, protected work, compiler/reference and terminal
custody still gate any native run.
The [native actor/output feasibility card](../../tasks/build-optimization.md#b1-native-actor-and-bounded-output-method-feasibility--6-december-2026)
records a fresh static image readback, then stops native dispatch: the preserved
Sandbox `ExistingLogin` token had active Administrators membership, its fixed
route has no documented ordinary-user selector, and a writable host folder has no selected
hard quota. David selected one bounded standard-user sign-in feasibility trial
in the preserved guest; its first read-only `ExistingLogin` predicate still
observed active Administrators membership. The guest has no Switch user / Other
user route, so that trial stopped without account changes. A disposable VM was
considered as another way to obtain an ordinary Windows user. Its read-only
[preflight](../../tasks/build-optimization.md#vm-preflight-and-sandbox-only-reassessment--6-december-2026)
is blocked on Hyper-V inventory authority, owned media and current memory
headroom. The preserved Sandbox can still be used if a guest-local ordinary
child launcher and a hard C:-host output bound are separately source-bound and
observed. David confirmed the replacement instance. The
[read-only guest check](../../tasks/build-optimization.md#confirmed-sandbox-secondary-logon-check--6-december-2026)
observed an Administrator session and a stopped Secondary Logon service with
Manual or Automatic startup. David's original PowerShell session reported
`WDAGUtilityAccount` with High integrity and enabled Administrators membership.
The guest-local Run as trial then opened a separate Medium-integrity
`NevroTickB1Trial` shell with no Administrators membership. The native compiler
still needs its exact process-token check. The
[image handoff](../../tasks/build-optimization.md#b1-ordinary-user-handoff-data--6-december-2026)
now supplies only the fixed executable and UUID for that guest launch.
The [held output-reader follow-up](../../tasks/build-optimization.md#held-b1-output-transfer-readback--6-december-2026)
binds both WSL receipt/DLL reads to one checked directory descriptor. Its
parent-swap control rejects replacement bytes that the former path reader
accepted. This is source and portable fixture evidence; it supplies neither a
hard host/guest write limit nor effective native mapping identity.
The [capacity-method correction](../../tasks/build-optimization.md#b1-c-only-capacity-method-correction-and-owner-inventory--6-december-2026)
records David's host/guest read-only inventory and narrows the fixed-VHDX idea:
a small scratch volume cannot bound writes to other guest C: paths. Native
dispatch awaits an enforceable whole-writable-guest bound or filesystem
confinement, plus the separate hard host output cap and identity witnesses.
The [offline VC++ Sandbox provisioning trial](../../tasks/build-optimization.md#offline-vc-v14-sandbox-provisioning-trial--6-december-2026)
verified a pinned Microsoft-signed runtime in a fresh offline guest and retired
that guest after evidence export. It supplies the runtime prerequisite only;
the compiler actor, capacity, mapping and native execution holds above remain.
The subsequent template status-marker correction is source-checked but awaits
a fresh native run: Sandbox inventory timed out before another guest could be
owned. Keep the earlier runtime trial bound to its original script bytes.
The B1/W11 owner must
qualify the mapped-object, protected-volume, writer and terminal-output method
before dispatch. A direct host compile would supply only smoke-check evidence.
The task and roadmap
changes invalidate the static receipt for current-index image use. Its earlier
source and artifact evidence remains scoped.
The independent source review found and repaired missing DACL-protection
admission for pre-existing containers; effective ACL, actor, whole-run resource, writer, reference
and transfer custody remain open. A clean first DLL is observed-only;
the later load still requires separately selected expected bytes and admitted
transfer. After those prerequisites are bound, run the plan in the owned guest and independently
admit compiler, references and output before attributing its
emitted DLL; separately attribute the guardian's runtime
five-source in-memory CLR assembly and watchdog image before any runtime claim;
trace each actual generator, source and launch owner before naming other
PowerShell artifacts. Keep source, emitted bytes, loaded modules and native
policy separate. Use one frozen source candidate, healthy and crossed/omitted
controls, and independent review. Other B1 image classes remain open. This
work is independent of the closed Core mutation attempt and unresolved
OPEN-8/R-05 current-status method; coordinate any shared verification-manifest
change with the Core policy owner before admission. The required v3 floor and
final image, native, signed-MSIX and release gates remain in force.

**B1 watchdog/relay source row — 6 December:** the
[watchdog and relay roster](../../tasks/build-optimization.md#b1-watchdog-and-relay-source-roster--6-december-2026)
now binds the fixture-generated relay entry, activation import and watchdog
source alongside six intended C# inputs. Strict/product admission and selected
healthy/refusal controls pass; the managed host and fixed watchdog build recipe
were unselected at this checkpoint. The later fixed compiler-plan row below
selects a source recipe, while the managed host and emitted watchdog image stay
open. This is source-only progress. The explicit four-source helper
native step above still awaits an OS-enforced whole-guest writable boundary,
bounded host output and an observed ordinary actor. No native, package or
Core mutation hold is lifted.
The first hosted run found a handwritten copied-root fixture missing four of
these source leaves. The owning [B1 task](../../tasks/build-optimization.md#b1-watchdog-and-relay-source-roster--6-december-2026)
records the focused repair. The exact `f4121c8`
[Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47661134368)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47661134412)
both succeeded; the PR41-only job was skipped. This closes that hosted
integration repair. The observer row below retains separate source-only scope.

**B1 observer fixture EXE source row — 6 December:** the
[owning B1 task](../../tasks/build-optimization.md#b1-observer-fixture-exe-source-role--6-december-2026)
now distinguishes the fixture-generated C# observer EXE from the Cargo libtest
producer. It binds the fixture's source → x64 `csc.exe` command → hash/copy and
wrapper/direct-launch branches, while keeping emitted bytes, implicit compiler
inputs, staged image choice, CLR load, native policy and package status open.
The native Sandbox hold above remains; this source row grants no qualification.

**B1 watchdog compiler-plan source checkpoint — 6 December:** the
[bounded watchdog EXE source child](../../tasks/build-optimization.md#b1-watchdog-exe-fixed-compiler-contract-source-child--6-december-2026)
adds a distinct fixed six-source, x64 `csc` command plan and binds its source
through the existing B1 role manifest and strict/product admission. The actual
fixture still copies an assumed prebuilt watchdog EXE; no compiler, references,
emitted image, managed host or native protection was qualified. Local recipe,
role, copied-source and strict-policy controls pass. Independent final review
found no remaining material source issue. At that source checkpoint,
exact-candidate hosted evidence was still open. The first hosted security scan
failed on a public source-pin line; the owning task records the narrow repair.
At that checkpoint, the Sandbox inventory timeout, whole-guest/output bounds,
ordinary actor, mapping, input and output custody still prevent native B1
dispatch. B1–B5,
W11-W05/W11-W10, v3 and signed-package gates retain their existing owners
and holds.

**B1 fixture observer compiler-input source candidate — 7 December:** the
[owning B1 task](../../tasks/build-optimization.md#b1-fixture-observer-compiler-input-source-closure--7-december-2026)
now binds the fixture observer's ordered x64 `csc.exe` command with no ambient
`csc.rsp` or implicit standard-library reference and two named Framework64
references. The isolated source-role suite passed 89/89, and selected strict
and product-admission controls passed. Actual compiler/reference bytes, legal
Windows execution, emitted/staged image, actor, capacity, mapping, native
policy and signed-package qualification remain open. This fixture source
preparation does not lift the existing B1/W11 native hold.

**Guarded Slint build checkpoint — 8 December:** the
[compiler-object readback](../../tasks/slint-gui-handoff.md#bind-the-guarded-slint-entry-to-its-compiler-object--8-december-2026)
checks the executable bytes and the three startup transfers before export.
The fresh guarded Windows cross-build passed all 38 rows, and the export
readback matched its PE/PDB pairs and linker map. Native startup, loaded
dependencies, installed activation and complete signed MSIX remain open.

**B1 guest-only capacity method observation — 7 December:** the
[owning B1 task](../../tasks/build-optimization.md#b1-guest-only-fixed-volume-capacity-probe--7-december-2026)
records one owned offline Sandbox run. Guest DiskPart attached a fixed 64 MiB
NTFS VHDX and the requested 60 MiB write stopped on disk capacity; the guest
was retired and the MCP inventory returned empty. This resolves the prior
inventory timeout only for this new tool-managed run and supports a guest
scratch-capability candidate. Host C: mapped-output identity and hard capacity,
whole-guest writes, ordinary compiler token and descendant custody remain open;
no native compiler dispatch or B1 qualification follows.
Pinned `sandbox-mcp` source also exposes its own guest-writable host output
mailbox in offline runs, so a fixed B1 output share alone would not bound every
host write. The previously selected fixed-disk VM route still needs changed
ownership/media/headroom evidence or an alternative method meeting the same
whole-write guarantee.

**B1 guest C-volume capacity follow-up — 7 December:** the
[owned DiskPart and disk-full trial](../../tasks/build-optimization.md#b1-guest-c-volume-shrink-and-disk-full-feasibility--7-december-2026)
reduced a disposable Sandbox NTFS C: volume from 85.8 GB to about 8.59 GB.
An inert sequential write reached Windows disk-full `0x80070070` after
5,838,471,168 successful bytes. A further 4-GiB target failed despite a
larger `querymax`; that refusal remains recorded. Both guests were retired.
This supports a guest C: volume-cap method, not a bound on the MCP's writable
host mailbox or every later guest volume/share. Select and witness hard bounds
for all guest-writable backing and every host-output share, effective mappings,
the ordinary compiler token and terminal Job custody before the existing B1
native dispatch; no compiler or package qualification follows.

**B1 observer parser readback — 7 December:** an owned offline Sandbox parsed
the exact staged observer PowerShell fixture with PowerShell 5.1: zero syntax
errors and one active compiler-command AST node. The
[B1 task](../../tasks/build-optimization.md#b1-observer-fixture-powershell-parser-readback--7-december-2026)
retains the exact source and receipt identities. No source or compiler
execution occurred; native actor, output capacity and actual image admission
remain held.

**Later exact-head hosted readback — 6 December:** signed replacement head
`4bfa06f` passed [Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47678571937)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47678571884).
The Linux portable-model job and mandatory inventory, secret-scan, workflow-policy
and security-gate jobs succeeded. The PR41-only service job and four explicitly
deferred CodeQL jobs were skipped; this supplies no CodeQL SAST or Windows
qualification. The owning task preserves the earlier failed scan and local
setup errors. Compiler/reference custody, legal compile, emitted/staged image,
native actor and output bounds, Core/Engine metric re-admission, complete signed
MSIX and release gates remain open.

**Hosted Windows-target method — 6 December:** exact `db5b889` passed
[Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47664256679).
The separately dispatched
[bounded method run](https://github.com/DavidOsipov/NevroTick/actions/runs/47665138670)
passed four original-init retirement cases and its real phase-failure control,
then stopped in bootstrap when both nested xwin namespace subcases could not
create a namespace. Its sealed artifact records the original failure and
completed cleanup; SDK acquisition and compiler execution were not reached.
The [W11 §4.19 record](../../tasks/windows11-integration.md#windows-target-compiler-method-preparation--2-december-2026)
keeps the prior same-class failure and the changed-method re-entry conditions.
This is no hosted Windows-target compiler pass and lifts no native B1 or package
hold. The exact `db5b889`
[Rust product workflow](https://github.com/DavidOsipov/NevroTick/actions/runs/47664256734)
subsequently completed successfully, including the explicit portable KE step;
its PR41-only service job was skipped. That Linux product result does not
qualify the separately failed Windows-target method or native B1 execution.

**Q-S02/Q-S09 known cancellation fixture — 6 December:** the
[V1 terminal-batch checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s02q-s09-v1-known-cancellation-stage-fixture--6-december-2026)
now distinguishes known before-send and after-send cancellation in stage,
sent and RTT-absence counts. An intermediate writer candidate exposed the
old hardcoded sent overcount. A final precommit control also reproduced a
fresh append overwriting an inconsistent retained stage count; the writer
now checks the prior family before replacement. Follow-up controls also
closed empty-window count and fixed source/context admission gaps before
append or seal. A further control rejects unacknowledged cohort rows before
first append. At that checkpoint, the in-memory V1 fixture discovery passed
62/62 on Python 3.12.3 and SQLite 3.45.1. This advances the finite synthetic
producer-to-store contract. Unknown completion, real Engine/scheduler
handoff, durable protected storage and complete-family `B_Q` remain open
under the existing Q/W11 owners; no product or native admission follows.

**Q-S01 signed raw-delay row repair — 6 December:** the
[V1 row follow-up](../../tasks/server-catalogue-and-statistics.md#q-s01-signed-raw-delay-row-repair--6-december-2026)
corrects the candidate registry so four-timestamp NTP delay retains negative,
zero and positive exact values through checked construction and SQLite
write/read. The previous 62-case fixture receipt remains historical; the
current 63-case source candidate passed its selected in-memory suite. This
does not make negative monotonic RTT valid or grant production acquisition,
eligibility, durable storage or native qualification.

**Q-S02 original send-call source seam — 6 December:** the
[Engine source child](../../tasks/engine-transport-pilot.md#q-s02-original-send-call-disposition-source-child--6-december-2026)
adds a closed historical Tokio send-method disposition at the socket owner
and preserves it through `SlotReport` and the series receiver. Focused
controls cover no method entry after a pre-send refusal, a faulted method call
and confirmed-send neighbors. Tokio can return `WouldBlock` without an OS send
call; this field does not establish syscall entry. The pre-merge `8a8201f`
tree passed hosted portable Rust product and security checks. Later disposable
WSL `e11da3b` runs caught an early-mark fault in the
selected pre-send test and an unconfirmed-to-not-invoked projection fault in
the selected faulted-send test. PR #43 merged as `e4cd3a9`; its tree matches
the reviewed `9fe63e9` head, whose hosted Rust, security and separate dynamic
CodeQL jobs passed, with Rust extraction errors in 63 of 692 scanned files.
CodeRabbit found no new actionable comment on that head. These two focused
sensitivity checks supply no
current Engine 90%/95% metric qualification. Historical metric bindings are
invalidated and campaigns remain closed.
Q-S09's real scheduler, stable identity, qualified attempt-start/clock,
completion provenance and serialized Q handoff remain the next dependent
integration work.

**Q-S09 original attempt timing source child — 7 December:** the
[Engine timing checkpoint](../../tasks/engine-transport-pilot.md#q-s09-series-attempt-monotonic-timing-source-child--6-december-2026)
retains each successfully registered Tokio socket's process-local monotonic
instant and its first terminal transition with the same transferred series
report. The receiver checks the issued owner and chronology before
publication, including later registration after the prior terminal. The
private production loop couples no-facts reports to that owner; NotStarted
positions carry no timing. The original `7d22dd7` hosted Clippy
refusal remains failed. Signed `e11da3b` passed
[Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47693093708)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47693093594)
on its exact Q-S09 source tree. A new combined #43/#45 head needs its own
hosted readback. On a disposable WSL copy of `e11da3b`, passing selected
baselines caught a reversed prior-terminal registration guard and a substituted
terminal time at their intended receiver assertions. An earlier terminal
overwrite probe failed an existing setup guard and supplies no new-test
sensitivity credit. These two focused witnesses are not a generated mutation
score or current Engine 90%/95% qualification. UTC and suspend continuity,
Q's persisted attempt-start meaning, scheduler/effective policy, producer and
round IDs, completion provenance, serialized SQLite handoff and native custody
remain open.

**Q-S09 no-next-round assessment fixture — 7 December:** the
[bounded V1 checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s09-v1-no-next-round-late-assessment-fixture--7-december-2026)
adds a same-thread, in-memory supplemental handoff for an insufficient-evidence
assessment after its original round, without another round or repeated attempt
credit. A fresh input position, event, cohort count, two-receipt rolling
frontier and typed live-issuer readback remain coherent beside two distinct
assessments, a later terminal round, pruning and sealing. The 73-case local
Python suite and strict bootstrap checker passed. The stable assessment ID is
caller-supplied and cannot be recovered independently from SQLite after its
receipt is pruned. Q-S09 still needs the real Engine/scheduler handoff and
authoritative ID provenance; queue/loss, durable restart, complete-family
budget, native protection and release evidence remain open.

**Integrated staged verification — 7 December:** an earlier staged
source candidate passed configured WSL portable
default and explicit KE rows, including ordinary, optimized and doctest
execution, plus both Windows-target static cross-build rows. The exact
[build checkpoint](../../tasks/build-optimization.md#integrated-staged-portable-and-windows-cross-build-checkpoint--7-december-2026)
retains receipts, resource bounds and source identity. The Q-S09 fixture's
[empty-reader follow-up](../../tasks/server-catalogue-and-statistics.md#q-s09-empty-assessment-readback-follow-up--7-december-2026)
refuses changed seeded context before an empty read; that candidate passed
74/74. A subsequent [unissued-gap admission repair](../../tasks/server-catalogue-and-statistics.md#q-s09-unissued-coverage-gap-admission-follow-up--7-december-2026)
passed 76/76 on the then-staged fixture. The earlier 73-case and signed
PR #45 hosted receipts retain their historical candidates. This staged tree
has no exact-head hosted result or current mutation/coverage admission.
Native Windows, complete MSIX and release
gates remain open; the next dependent Q-S09 scheduler/identity/handoff work
above is unchanged.

**Earlier staged source checkpoint — 7 December:** the later Q-S02 send-position
projection and Q-S09 stored-gap repair passed the [new configured Rust
checkpoint](../../tasks/build-optimization.md#final-staged-q-s02q-s09-rust-source-checkpoint--7-december-2026):
52/52 and 53/53 portable lanes, and 35/35 Windows-target static lanes in each
profile. Exact-source dependency/advisory rows passed 30/30 in each profile
using a fresh, time-limited acquisition snapshot. The [statistics candidate](../../tasks/server-catalogue-and-statistics.md#q-s09-unissued-coverage-gap-admission-follow-up--7-december-2026)
passed 76/76 in-memory tests. These results are bound to staged source, not an
exact-head hosted or native run. Q-S09 still needs a real scheduler-owned
round, stable identity and qualified original timing before Engine facts can
become Q production input; the fixture's caller-supplied IDs cannot supply
that authority. Complete MSIX and current metric qualifications remain open.

**Q-S09 empty-window readback repair — 7 December:** an independent staged
review found that an empty assessment read accepted a changed seeded window
that the first append refused. The [focused fixture follow-up](../../tasks/server-catalogue-and-statistics.md#q-s09-empty-window-stored-state-readback-follow-up--7-december-2026)
records the failing count/coverage controls, the transactional read guard and
the repaired **77/77** in-memory result. The prior 76-case receipt remains
historical. The mapped Rust/dependency source is unchanged; exact staged-tree
and secret-scan readiness must be rebound. Production Q, native Windows,
complete MSIX and release gates remain open.

**Q-S09 historical series source context — 7 December:** the
[Engine source checkpoint](../../tasks/engine-transport-pilot.md#q-s09-original-series-source-context--7-december-2026)
retains the originally checked managed source and configuration in the real
series report even when no slot produces facts. A configured early Stop after
configuration replacement, completed managed transfers and unmanaged
neighbors test the borrowed history through actual acquisition paths. The
[configured Rust checkpoint](../../tasks/build-optimization.md#q-s09-historical-series-source-context-rust-checkpoint--7-december-2026)
passed 52/52 portable default, 53/53 portable KE and 35/35 Windows-target
static stages in each profile on exact source. Both current-source
dependency/advisory profiles then passed 30/30 stages with the time-limited
snapshot, as recorded in the same build checkpoint; four preceding failed or
stopped attempts retain their separate results. PR #45's unique timing and
send content was present in the staged integration. That candidate was later
signed and published as `5bf4d27`; PR #45 was closed as superseded. The
report's source identity is process-local and pre-report errors still need a
scheduler-owned round and loss account. Stable persisted IDs, qualified
timing/completion, serialized Q handoff, current 90%/95% Engine metrics,
native Windows, complete MSIX and release gates remain open.

**Q-S09 issued-without-report source child — 7 December:** the
[Engine follow-up](../../tasks/engine-transport-pilot.md#q-s09-issued-request-without-a-transferred-report--7-december-2026)
keeps a successfully registered request distinct from a genuinely unstarted
position if its terminal report cannot be transferred. Earlier reports remain
intact; no terminal time or metric is invented for the unreported request.
Independent review and the [configured combined
checkpoint](../../tasks/build-optimization.md#q-s09-issued-history-and-up-ui-07-sample-combined-rust-checkpoint--7-december-2026)
cover the classification: 52/52 portable default, 53/53 explicit KE and 35/35
Windows-target static stages in each profile passed on the r9 exact combined
source. Both r9 source dependency/advisory profiles passed 30/30 within the retained
snapshot's validity window. The real Q scheduler, qualified attempt time,
stable IDs, serialized handoff and native custody remain open.
The later UI-only r10 correction left this Engine source intact and passed the
same selected Engine case in ordinary and optimized tests in both portable
profiles; its full combined receipts are in the linked checkpoint.

**Q-S09 protected source history — 7 December:** a normally joined
[managed protected report](../../tasks/engine-transport-pilot.md#q-s09-original-protected-invocation-definition--7-december-2026)
now keeps the invocation's original checked source definition even without
an ordinary receipt. The configured isolated explicit KE Engine selection
passed 713 ordinary tests and 91 doctests. Production Q still depends on the
TA-W02/04 effective-policy and scheduler cadence contract, followed by stable
identity, qualified timing and bounded writer handoff.

**Q-S09 address candidate history — 7 December:** the [Engine receiver](../../tasks/engine-transport-pilot.md#q-s09-address-candidate-monotonic-timing--7-december-2026)
keeps an attempted address's local registration and first terminal instants
with its original slot report. Pre-registration refusals expose no such
attempt. This supplies the original two readings for later Q integration.
The [unreported registration follow-up](../../tasks/engine-transport-pilot.md#q-s09-registered-address-without-a-terminal-report--7-december-2026)
also preserves the exact registration when terminal transfer refuses. Both
configured GNU profiles and Windows-target static checks passed for this
source. Production Q identity, timing and submission remain separate duties.

**Q-S09 original address-round source — 7 December:** the
[Engine report](../../tasks/engine-transport-pilot.md#q-s09-original-address-round-source-context--7-december-2026)
retains its original managed source and configuration when no slot starts.
The original round and its refreshed successor each retain their own
membership. Production scheduling, persisted attempt identity, qualified
time and serialized statistics submission retain their own owners.

**Q-S09 cadence handoff — 7 December:** the [TA-W02/04 source contract](../../tasks/time-assurance-integration.md#ta-w0204-cadence-activation-handoff--7-december-2026)
defines the next Engine boundary from the service's saved-policy observation
to a confirmed effective revision and one guarded ordinary/recovery schedule.
The production issuer, cadence defaults, deadline rules and qualified clock
frame remain open. The [first controlled Engine activation and round](../../tasks/time-assurance-integration.md#first-controlled-cadence-activation-and-round)
fences the old schedule from issuance through settlement and consumes one
due claim before the real managed round. Both configured GNU profiles passed
the seven added cases. Both Engine Windows-target compiler and Clippy profiles
also passed on that published checkpoint. The
[controlled in-flight successor](../../tasks/time-assurance-integration.md#controlled-activation-during-an-original-in-flight-round)
orders replacement or withdrawal against A's actual guard and allows B to
claim only after exact original settlement. Its seven new controls passed
in both GNU profiles and both Windows-target compiler and Clippy profiles
passed. Protected production policy and clock-frame issuance, optimized
execution, native observations and metric qualification remain open.

The [combined signing candidate checks](../../tasks/time-assurance-integration.md#combined-signing-candidate-verification--7-december-2026)
passed both ordinary and optimized Engine profiles and the Windows-target
static rows. Native Windows and production integration remain separate.
The [owned cadence completion](../../tasks/time-assurance-integration.md#owned-cadence-completion-across-activation--7-december-2026)
now transfers an unread completed claim through activation with its
original revision and cutoff, or lets the caller take the current result
once. The default and KE GNU and Windows-target development checks passed.
Durable delivery and loss handling still belong to the production Q handoff.

The [running cutoff regression](../../tasks/time-assurance-integration.md#running-cadence-retains-its-installed-cutoff--8-december-2026)
observes the actual request, silent peer and timeout at the installed cutoff.
It passes in both configured GNU profiles and detects a two-second delay in
the cutoff forwarded to preparation. Both Windows-target static rows pass.
This closes the controlled cadence test gap AUD8-LG01.

**Audit standards follow-up — 8 December:** explicit types now cover the seven
reported UI-codegen and Q bindings. The Q SQLite rows remain raw objects through
the admission checks. The 145 UI controls and 87 statistics cases passed. The
UI text gate passed for all 546 IDs, and all 16 generated outputs match their
earlier bytes. The [hosted Rust extraction readback](../../tasks/codeql-cloud-handoff.md#hosted-extraction-follow-up-at-e41bd89--8-december-2026)
accounts for all 63 affected paths at `e41bd89`, including four Engine paths.
Rust extraction qualification remains incomplete.

**PR #47 hosted fixture repair — 8 December:** the
[Phase/Step fixture follow-up](../../tasks/build-optimization.md#pr-47-phasestep-fixture-compatibility--8-december-2026)
uses the original retained time-domain crate root for the synthetic
clock-order approval. The 119-test isolated batch passed. The hosted
failure stopped before Rust compilation. The [follow-up Rust product checks
on `main`](https://github.com/DavidOsipov/NevroTick/actions/runs/47929687311)
passed on merge commit `ced0f7e`. This closes the hosted portable regression
follow-up only; native Windows and Rust CodeQL qualification remain open.

**P6 guarded Slint handoff — 8 December:** the
[private compiler object checkpoint](../../tasks/slint-gui-handoff.md#retain-the-original-slint-compiler-object-in-the-private-handoff--8-december-2026)
retains the original entry object for the relocated handoff and the
guarded ArtworkLab consumers. The guarded Windows cross-build and exact
handoff readback passed. The [Rust SBOM readback](../../tasks/slint-gui-handoff.md#match-the-rust-sbom-to-the-guarded-slint-build--8-december-2026)
matches the default Windows x64 dependency and licence inventory to that
exact guarded Slint build. Current service links, native PRI evidence,
complete payload reconciliation and signed package qualification remain open.

**Root dependency checkpoint — 7 December:** the
[hosted Rust dependency gate](https://github.com/DavidOsipov/NevroTick/actions/runs/47810927691/job/146600934954)
refused the locked `serde_json 1.0.154` before product compilation. David
approved the root update to 1.0.157. The guarded resolver reproduced the exact
approved graph, and the archive/source review covered the new build-script
output and the unchanged selected features. Read the
[build checkpoint](../../tasks/build-optimization.md#serde_json-advisory-remediation--7-december-2026)
for the new graph and compile results. The standalone fixture's
[ordinary resolver](../../tasks/build-optimization.md#ordinary-successor-to-the-adopted-fixture-lock--7-december-2026)
now preserves its adopted pin-project-lite lineage. Its serde_json update
still needs separate admission and qualification.

**P5 UP-UI-07 sample continuation — 7 December:** the
[About fixture](../../tasks/slint-gui-handoff.md#up-ui-07-unknown-installation-sample-reconciliation--7-december-2026)
now keeps an unknown installation acknowledgement distinct from confirmed
installed and definite no-effect outcomes. Reconciliation uses the frozen
sample offer and cannot repeat installation. After definite no-effect, another
acceptance requires a fresh Check. Once this fixed target is confirmed installed,
repeated Checks report **No update** and cannot re-offer it until an explicit
different fixture scenario resets the sample. The text contract is revision 7
with 546 active/used IDs; the r9 configured combined checkpoint passed its new
UI controls. A subsequent r10 review repaired the repeat-offer path after a
second Check. Its two new Rust controls and configured portable, Windows-target
and dependency rows passed on the corrected combined source, as recorded in
the linked checkpoint. Production
semantic approval, durable helper/package reconciliation, native UI and
complete MSIX acceptance remain open.

**S0.5 Recovery capture prerequisite — 6 December:** the
[UI handoff](../../tasks/slint-gui-handoff.md#expanded-recovery-capture-feasibility--6-december-2026)
identifies one missing rendered view of the contract-six five-step path.
The exact cloud Fontconfig SDK is absent here, and the current host
`pkgconf` differs from the reviewed SDK pin, so the configured capture
lane was not run and no UI source was changed. Re-enter through the exact
reviewed SDK/host inputs or a separately reviewed SDK transition; the
source-order check and historical 50 frames provide no expanded-path
rendered or native approval.

**Core mutation checkpoint — 6 December:** the
[closed combined-candidate binding review](../../tasks/s1.3-source-selection-readiness.md#closed-phasestep-combined-candidate-binding-review--6-december-2026)
refreshes the 854-product fingerprint, eight protected hashes and 22 proof
file/candidate references after verifying unchanged Core source, tests and proof
sections. The policy remains closed; focused reader controls pass, while vendor
admission, the measured interval method and a new mutation campaign remain
open under the existing 90%/95% gates.

**Engine receiving control — 6 December:** the
[NAK original-facts follow-up](../../tasks/engine-transport-pilot.md#nak-joined-receiving-original-facts-control--6-december-2026)
adds one genuine NAK-then-ordinary joined case. Both selected Engine KE tests,
final Clippy and formatting passed on the isolated source candidate. This is a
test-source result; the Engine metric rosters and native/positive-Core gates
remain open. The closed Core policy binds the combined product identity without
admitting mutation.

**Earlier Core mutation checkpoint — 6 December:** the
[reader-cache campaign result](../../tasks/s1.3-source-selection-readiness.md#grouped-core-reader-cache-campaign-result--6-december-2026)
records an incomplete eight-worker `phase_plan` attempt: 473/509 mutant
outcomes before the unchanged inner wall timeout, a complete 790-test baseline,
and no accepted leaf or nine-owner union. The post-campaign parse cache was
not reached. The private campaign admission is closed and no later owner was
dispatched. The
[bounded build-observation source stage](../../tasks/s1.3-source-selection-readiness.md#grouped-core-build-observation-method--6-december-2026)
then ended
[incomplete](../../tasks/s1.3-source-selection-readiness.md#grouped-core-observer-source-stage-stop--6-december-2026):
an independent fault case showed that the private observer can report a
terminated wrapper as live. No instrumented campaign ran. Retained monotonic
phase records justify investigation but do not identify a CPU, scheduler or
I/O cause. The
[owned-observer method decision](../../tasks/s1.3-source-selection-readiness.md#grouped-core-owned-observer-method-decision--6-december-2026)
accounts for the failed source stage and defines one finite source/measurement
stage with an owned launch and terminal join. It authorizes no mutation
campaign. That [source stage also stopped incomplete](../../tasks/s1.3-source-selection-readiness.md#grouped-core-owned-observer-source-stage-stop--6-december-2026)
after one correction: a nonregular terminal directory is treated as pending,
and no owned-child CPU measurement or mutation attempt ran. Another method
decision was required before measurement. The
[diagnostic-completeness revision](../../tasks/s1.3-source-selection-readiness.md#grouped-core-diagnostic-completeness-method-revision--6-december-2026)
now defines a distinct, finite source stage for file-type admission and
owned-process versus optional context telemetry; it still authorizes no
mutation campaign. Its
[source-stage result](../../tasks/s1.3-source-selection-readiness.md#grouped-core-diagnostic-completeness-method-revision--6-december-2026)
is incomplete after the allowed correction: a reported error after creating
the terminal hardlink can leave a one-link success receipt before parent sync.
No owned-child measurement ran. Keep
exact source/tool/vendor admission, 90%/95% and 1200/90/60
limits, the 5 GiB floor, and native/module/sanitizer/Engine-Core/MSIX/release
gates. The exact `719dc3d` hosted Rust and security workflows succeeded;
those workflows supply no mutation score.

The [method reassessment](../../tasks/s1.3-source-selection-readiness.md#grouped-core-diagnostic-completeness-method-revision--6-december-2026)
checked the retained raw phase durations and outer exit. Build dominates the
completed work, but neither those totals nor a whole-run sidecar identifies
the late slowdown. This WSL owner has no delegated cgroup for isolated
interval accounting. The three observer source stages remain unadmitted;
diagnostic work re-enters only on an available, independently controlled
owner-isolated method. No mutation allowance or gate changes follow.
The [Docker terminal-accounting check](../../tasks/s1.3-source-selection-readiness.md#docker-terminal-accounting-stop--6-december-2026)
ruled out fresh counter reads after removal of the container's cgroup. The
retained-parent alternative needs an authorized dedicated parent with both CPU
and I/O accounting and an admitted runner. No diagnostic container ran. The
Core task retains the bounded control, re-entry condition and closed campaign gate.

**Earlier Core mutation reader checkpoint — 5 December:** the
[grouped artifact-reader checkpoint](../../tasks/s1.3-source-selection-readiness.md#grouped-mutation-artifact-reader-timeout-and-causal-repair--5-december-2026)
retains a third incomplete509-mutant `phase_plan` attempt. The mutator wrote all
raw outcomes, but the verifier timed out before its final bookend and accepted
leaf. A bounded, source-checked parse cache repairs the measured post-campaign
reader cost; its focused controls and read-only full-manifest diagnostic pass.
The [standalone lock follow-up](../../tasks/s1.3-source-selection-readiness.md#standalone-core-lock-name-collision-repair--5-december-2026)
repairs the actual local-versus-registry name collision in the pure fuzz-lock
projection. Its checked-in lock and negative controls pass; a separate stale
historical proof test remains unresolved under the post-V1 proof-admission
deferral. The complete broad verifier suite is not green.
That checkpoint called for a closed source/policy rebind and a separately
recorded owner attempt; the 6 December result and method above now govern the
next action. No raw outcome is promoted into a
current score or nine-owner union. Native, module, sanitizer, production
Core/Engine, complete MSIX and release gates remain open.

**Earlier Core continuation — 5 December:** the
[grouped Core GNU checkpoint](../../tasks/s1.3-source-selection-readiness.md#grouped-core-gnu-checkpoint--5-december-2026)
now preserves the complete398-integration/274-unit/118-doctest mapping through
actual compiler discovery and672 ordinary/672 optimized/118 doctest passes.
The root graph is reproduced unchanged and its new manifest context admitted;
488 selected admission/source controls pass, including the exact new CI profile.
Independent reviews retain their stated source/GNU scopes.
The [closed grouped-basis readmission](../../tasks/s1.3-source-selection-readiness.md#grouped-core-readmission--5-december-2026)
refreshes the854-product/72-protected-input candidate,790/672 test rosters and
all nine freshly generated mutation inventories. Generation observed1531
descriptors; actual full-inventory/proof readers retain the22 reviewed source
arguments. Campaigns remain closed. Continue with current coverage and the
separately admitted per-owner mutation work; enumeration supplies no new score.
The [grouped ancestry follow-up](../../tasks/s1.3-source-selection-readiness.md#grouped-ancestry-audit-follow-up--5-december-2026)
repairs ordinary-block external-module admission with rebound-source controls.
Its updated helper/test/task epoch has a new configured nine-owner listing and
actual complete-inventory/closed-policy readback; the earlier captured helper
epoch is retained separately. The current scheduling summaries also include
the accepted CLK → PQC → KHR order. These repairs grant no mutation or native
qualification.
The
[eight-worker result](../../tasks/s1.3-source-selection-readiness.md#eight-worker-complete-owner-result--5-december-2026)
remains incomplete:470/509 variants before timeout, no accepted leaf/union and
no inherited retry allocation. Keep all prior spend,90/95 and1200/90/60 gates.
Grouping changes fanout structurally; no performance benefit has been measured.
The [fixed compiler-owner design](../../tasks/s0.1-crypto-feasibility.md#fixed-native-compiler-owner-source-design--5-december-2026)
has independent design acceptance after two repairs; implementation/build/native,
production Core/Engine, sanitizer, complete MSIX and release remain open. The
signed `eee9e4a` has successful Rust/security metadata, separate from mutation.

**Complete-nine Core checkpoint — 5 December:** the
[current-domain refresh](../../tasks/s1.3-source-selection-readiness.md#current-nine-owner-equivalence-domain-refresh--5-december-2026)
prepares a separately enumerated22-entry current equivalence family after actual
lifecycle/numerical domain review. The old18 and automatic4 catalogues remain
unchanged. New reader controls have an intended RED and474 isolated Python
passes; fresh independent final adjudication accepts all22 source arguments
and reader integration. Actual final binding admission passed. The
[first509-mutant phase-planner attempt](../../tasks/s1.3-source-selection-readiness.md#complete-nine-first-attempt-timeout--5-december-2026)
then reached the existing aggregate wall limit and remains incomplete. Admission
and the attempt allocation are closed; no other owner or union ran. Continue
bounded failure triage before a new stage, preserving the failed attempt and
all limits. Preserve the accepted local207/20 results and their exact historical
maps; do not retag them or weaken identity equality. The published
64a7029 timing repair now has successful hosted Rust/security metadata. Native,
sanitizer, production Core/Engine, complete-package and release gates stay open.

**Automatic/adaptive timing repair — 5 December:** the
[LOG-01 follow-up](../../tasks/s1.3-source-selection-readiness.md#automaticadaptive-proposal-timing-repair--5-december-2026)
now closes LOG-01 with three stored timing accessors on the actual automatic
Phase view and genuine adaptive-owner controls. Fresh GNU672 ordinary/672
optimized tests,118 doctests and466 Python controls pass. All nine line gates
pass, including selector699/745; current complete207 selector and20 numeric
campaigns are independently accepted at128/128 and14/14 adjusted viable kills.
Three/one exact equivalents add no kills; unresolved/timeouts are zero. The
old-API compilation and three well-typed timing substitutions fail as intended.
Campaign admission closes after this ca36 checkpoint; the prior d415 and earlier
failures stay historical. Seven other file campaigns and full module/native/
package/release gates remain open. The documentation-only933afb7 pull preserves
the exact compiled candidate and adds only existing Engine CHECK-21 and deferred
MT-W05/MT-T13 allocation/ownership measurement duties.

**Preceding d415 Core checkpoint — 5 December:** the
[complete selector/numeric checkpoint](../../tasks/s1.3-source-selection-readiness.md#selector-and-numeric-mutation-checkpoint--5-december-2026)
now has actual selected per-file mutation acceptance: selector128/128 and
numeric14/14 adjusted viable kills, with three/one exact equivalents receiving
zero kills and no unresolved variants/timeouts. Both actual787-case baselines
match; independent raw readback covers411/43 artifacts. Fresh GNU669 ordinary,
669 optimized,118 doctests,465 Python controls and all-nine90% line gates pass.
The earlier failed/incomplete campaigns and all consumed work remain recorded;
current campaign admission closes after this checkpoint. Other seven file
campaigns, complete module/sanitizer and production/native/package/release gates
remain open. Reconcile the seven current owners before claiming full Core
mutation qualification; continue the independent receiving/current-status owners
below without fabricating their missing suppliers.

The prepared Sandbox remains preserved. The
[ordinary bridge source disposition](../../tasks/s0.1-crypto-feasibility.md#ordinary-guest-bridge-source-disposition--5-december-2026)
is partial and unintegrated: no account, image or native test was dispatched.
Its private same-owner continuation/snapshot source is now authored. The first
independent review identified inherited held-writer/job ordering and partial
pipe-handle custody gaps. After intervening source revisions, a scoped causal
pipe repair received a fresh combined source review on 7 December and remains
**REVISE**: the original process/thread and queued drain-task handoffs still have
interruption windows, and the bridge/setup bytes are not in the packet roster.
The original source budget stopped; the next distinct method pass must bind
those transfers and exact loaded bytes before parser/compiler or guest work.
No runtime result or native hold lift is claimed. Current original-status
OCSP/current-policy projection and genuine
mapping/date/scale prerequisites remain unchanged.


**Current continuation:** the [receiving retained-facts/work checkpoint](../../tasks/engine-transport-pilot.md#joined-receiving-retained-factswork-oracle--5-december-2026)
now passes706 ordinary and706 optimized Engine tests,91 doctests and the
Windows-target compiler/Clippy row. Original pre-receiving facts/work are compared
through real joined receiving and report projection. Its source review completed
with a recorded21s per-review-cap overrun; coordinator closeout also exceeded
the aggregate child deadline by75.907883s. Selected checks passed, but timing
conformance remains incomplete.
This source child grants no positive production mapping/Core admission or current
trust. Continue the existing OPEN-8/R-05 current-status method/profile freeze
before implementing its issuer; missing genuine mapping/date/scale still blocks
the positive Core path.

**S2.1 original power at joined receipt transfer — 7 December:** the
[Engine receiving boundary](../../tasks/engine-transport-pilot.md#s21-joined-receiving-checks-original-power-evidence--7-december-2026)
now checks original power evidence while consuming both receipts.
It preserves history and work on withdrawal or unavailable evidence.
Positive production admission still requires the actual qualified mapping
and current trust owners.
The [original cutoff control](../../tasks/engine-transport-pilot.md#s21-joined-receiving-checks-the-original-exclusive-cutoff--7-december-2026)
verifies both joined receipts one nanosecond before the cutoff and at its
exact boundary through the existing no-mapping receiver. The GNU explicit
KE tests and Windows-target compiler and Clippy checks passed.

The [original Windows clock-read check](../../tasks/engine-transport-pilot.md#s21-joined-receiving-checks-original-windows-clock-reads--7-december-2026)
now applies the observed presentation and adjustment pair at joined
receipt transfer. Both GNU profiles and Windows-target static checks passed.
The Windows-only fault controls await native execution. Healthy observations
still require qualified mapping, date and scale, and current trust for the
first Core sample.
The [held-out comparison](../../tasks/windows11-integration.md#refuse-backwards-filetime-before-comparing-a-retained-timing-pair--11-december-2026)
now refuses a backward FILETIME edge anywhere in the six original
application rows. Both comparison paths passed the portable controls.
The independent reference and calibrated validity prerequisites remain open.
The [checked-span handoff](../../tasks/engine-transport-pilot.md#carry-full-checked-native-captures-to-the-timing-export--11-december-2026)
now carries the original full triplets from the joined receiver to the
facade timing exporter. GNU, MSVC-target and facade cross-build checks
passed. Actual Windows timing export remains open.

**Q-S09 cadence reporting — 10 December:** the
[driver-entry checkpoint](../../tasks/time-assurance-integration.md#q-s09-address-round-driver-entry--10-december-2026)
records whether acquisition entered the driver, including when the driver
returns with zero attempts. This advances the Engine history needed by Q.
The [Q fixture readback](../../tasks/server-catalogue-and-statistics.md#q-s04q-s05q-s09-admit-the-complete-source-and-context-roster--11-december-2026)
also refuses unissued source or context rows in its current history before
reading, appending or sealing. Production handoff remains open.
The first production Engine-to-Core sample remains the P2 integration exit.
Continue the OPEN-8/R-05 current-status method and qualified mapping,
date/scale and quality inputs through their existing owners.

The [original attempt window](../../tasks/time-assurance-integration.md#q-s09-original-address-attempt-window--10-december-2026)
now keeps the original claim reading, enforced cutoff and shortening decision
in both terminal and registered-but-unreported history. The
[confirmed local send follow-up](../../tasks/time-assurance-integration.md#q-s09-confirmed-local-send-timing--10-december-2026)
retains the ordered original send readings through terminal transfer and
cadence settlement. The original cutoff still controls timing eligibility.
Both checkpoints passed the GNU Engine profiles and Windows-target static
checks. The [correlated receive follow-up](../../tasks/time-assurance-integration.md#q-s09-correlated-receive-capture--10-december-2026)
retains the first usable application capture within the original cutoff,
including when the next owner check retires the request. The exact GNU and
Windows-target rows passed. The [original claim receipt checkpoint](../../tasks/time-assurance-integration.md#q-s09-original-cadence-claim-receipt-identity--10-december-2026)
carries detached identity through current, replaced and historical transfers.
Equal numeric schedules from foreign issuers fail receipt matching. The
[cadence coordinate follow-up](../../tasks/time-assurance-integration.md#q-s09-original-cadence-claim-coordinates--10-december-2026)
carries the original due coordinate and guarded claim reading through those
same transfers. Native response-window coverage, the qualified clock frame,
stable serialized identity and production writer remain open.

The [original cadence clock frame](../../tasks/time-assurance-integration.md#q-s09-original-cadence-clock-frame-in-detached-receipts--11-december-2026)
now travels with the detached receipt. The consumer can match original
provenance across activation and withdrawal. Qualified clock semantics and
stable persisted identities remain required for the production writer.

The [TA-W04 post-verification withdrawal controls](../../tasks/time-assurance-integration.md#ta-w04-signed-receipt-publication-after-withdrawal--10-december-2026)
exercise both the round and recovery guards at signed reply publication.
GNU loopback observed the retained original receipt, refused successor
and charged retry, with healthy publication controls. Production
withdrawal delivery, calibrated mapping and Core admission remain open.

The [TA-W04 local observation checkpoint](../../tasks/time-assurance-integration.md#ta-w04-local-clock-observation-spans-the-signed-enclosure--10-december-2026)
binds a read-only Windows capture to the complete signed enclosure in the
isolated candidate. Signed loopback and exact arithmetic checks cover
both ends of the original capture window. Windows-target static verification
passed. The native observation and qualified scale and continuity remain open.
The [clock-frame withdrawal control](../../tasks/time-assurance-integration.md#refuse-a-clock-readback-withdrawn-during-sampling--11-december-2026)
shows that a change acknowledged during read-only sampling refuses publication
under the original guards. Production withdrawal delivery remains open.

The [AUD11 Roughtime reconciliation](../../tasks/time-assurance-integration.md#aud11-rt3-and-rt4--current-roughtime-coverage-and-inventory)
passed the recorded GNU line gate for all twelve owners with 107 actual cases.
The [AUD12 continuation](../../tasks/time-assurance-integration.md#roughtime-per-file-mutation-campaign-preparation)
reproduced all 761 descriptors and identifies two whole-file reservations
within the existing cap. Admission and mutation execution remain open, as
does native clock evidence. The
[journal recovery and compatibility checkpoint](../../tasks/development-backlog.md#aud11-journal-recovery-and-historical-compatibility--11-december-2026)
verified both readback capabilities, exact compiler refusals and the former
reader's byte-preserving refusal of the mixed file. Native persistence and
current journal metrics retain their separate prerequisites.

The [OPEN-8 singleton readback](../../tasks/s0.1-crypto-feasibility.md#singleton-collector-offline-readback--10-december-2026)
checks all three expected expired-leaf diagnostic arms. The
[linked collector checkpoint](../../tasks/s0.1-crypto-feasibility.md#open-8-linked-collector-and-outer-custody-checkpoint--10-december-2026)
records the statically checked collector and fixed process-owner images. The
[first-arm relay checkpoint](../../tasks/s0.1-crypto-feasibility.md#first-arm-outer-relay-source-and-offline-readback--10-december-2026)
binds the fixed launch, enrolled actor and bounded original-process evidence in
source and passes offline readback controls. The
[static managed compile](../../tasks/s0.1-crypto-feasibility.md#first-arm-static-managed-compile--10-december-2026)
binds the two pinned sources to the x64 DLL and checks its PE and CLI metadata.
[Held output readback](../../tasks/s0.1-crypto-feasibility.md#first-arm-held-output-readback--11-december-2026)
checks both bounded records against the independently retained attempt.
The [fixed output publisher](../../tasks/s0.1-crypto-feasibility.md#first-arm-fixed-output-publisher--11-december-2026)
prepares both files on the original setup thread and returns the original
attempt only after the writes close within the original deadline. Static
compilation and eight portable file controls passed. The next prerequisite
is an authenticated offline status route for that return, with effective
mapping, writer retirement and Windows load admission. The three cold
offline guest runs also need renewed signed inputs.
The [Sandbox MCP status-route readback](../../tasks/s0.1-crypto-feasibility.md#open-8-offline-status-transport-readback--11-december-2026)
verified the offline frame checks. Stock command collection still lacks
the setup actor's exclusive status custody and bounded actual retirement
required for OPEN-8.
The [exact output handoff](../../tasks/s0.1-crypto-feasibility.md#bind-both-open-8-files-to-the-publisher-return--11-december-2026)
binds the returned status to the exact two file buffers. The
[setup settlement fixture](../../tasks/s0.1-crypto-feasibility.md#hold-the-open-8-return-through-original-setup-settlement--11-december-2026)
passed the managed publisher's actual status through a Linux process and
pipe to the held reader. The
[fixed setup entry](../../tasks/s0.1-crypto-feasibility.md#link-the-fixed-open-8-setup-entry--11-december-2026)
now links that publisher and bridge into one x64 executable. WSL readback
confirmed its selected managed entry and closed native guard. The
[fixed supervisor candidate](../../tasks/s0.1-crypto-feasibility.md#retain-the-original-open-8-setup-through-observer-timeout--11-december-2026)
now binds the suspended setup, dedicated writer and original job in
source. Its WSL checks exercised status refusal on timeout and gated
retirement. The [ExistingLogin return candidate](../../tasks/s0.1-crypto-feasibility.md#bind-the-existinglogin-exit-to-the-protected-open-8-return--11-december-2026)
adds the bounded final status file to the fixed mapped output and admits
it through the held-directory reader only after an independently
authenticated zero guest exit. Isolated WSL exercised the producer and
reader with a modeled CLI reply. The
[pre-resume permit candidate](../../tasks/s0.1-crypto-feasibility.md#bind-the-open-8-permit-to-the-suspended-attempt--11-december-2026)
passed the portable guest/host witness exchange and exact-byte terminal
readback. It binds a separately supplied enrollment after dispatch and
preserves visible or uncertain permits even when host admission refuses.
The [direct dispatch candidate](../../tasks/s0.1-crypto-feasibility.md#retain-the-original-direct-open-8-invocation--11-december-2026)
retains one original host process across observation withdrawal and expiry.
Its portable process controls passed. Exact child-produced success and
failure replies reached the real guest-exit reader. The
[independent enrollment candidate](../../tasks/s0.1-crypto-feasibility.md#bind-the-original-open-8-enrollment-before-witness-admission--11-december-2026)
passed the joined portable setup pipe, supervisor publication and host
permit path with a fixture account lookup. A separate foreign SID withheld
the permit until the original setup expired. The
[supervisor retirement candidate](../../tasks/s0.1-crypto-feasibility.md#settle-the-original-open-8-supervisor-after-status-expiry--11-december-2026)
can observe and retire the original outer custody under the prebound
retirement cutoff after status refusal. Its 40 portable controls and
fixed-entry image readback passed. The
[inner setup writer candidate](../../tasks/s0.1-crypto-feasibility.md#retain-the-original-inner-open-8-setup-writer-through-refusal--11-december-2026)
retains unresolved writer custody independently of the original bridge,
with a cutoff guard on adoption, inheritance and the single close. The
setup and rebound supervisor passed 74 portable controls and fixed-entry
readback. The
[permit window candidate](../../tasks/s0.1-crypto-feasibility.md#bind-the-open-8-permit-to-the-original-guest-window--11-december-2026)
seals the original guest window before witness publication, checks host
time before linking the permit, and retains the original resume
disposition through retirement. Its portable joined cases include a
valid permit arriving after the guest has refused. The
[host terminal binding](../../tasks/s0.1-crypto-feasibility.md#bind-open-8-terminal-acceptance-to-the-original-host-dispatch--11-december-2026)
passes the original settled reply to one protected reader and checks
live host time and withdrawal through the completed result. The
[three-root binding](../../tasks/s0.1-crypto-feasibility.md#bind-all-open-8-output-roots-before-dispatch--11-december-2026)
joins the pre-dispatch directory identities, original permit owner and
held terminal reader in the portable fixture. Continue with the
effective native mappings and original reader and writer lifetimes,
and qualify the elapsed bound through the actual resume effect. Loaded-image
admission, bounded native I/O, actual custody observations and renewed
signed inputs remain open.
The independent [standalone service checkpoint](../../tasks/build-optimization.md#joined-standalone-service-cross-link-checkpoint--10-december-2026)
passed the current graph, source checks and fixed-role static cross-link.
The [W11 dynamic-code follow-up](../../tasks/build-optimization.md#w11-dynamic-code-prohibition-in-the-guarded-service-pack-inputs--10-december-2026)
requires the guard before either laboratory role connects to SCM. Its
refreshed guarded link and exact ScmFixture pack inputs passed static
readback. Effective native denial and installed startup remain open.
The [MakeAppx inventory check](../../tasks/build-optimization.md#verify-the-admitted-makeappx-inventory-at-archive-readback--11-december-2026)
now binds both fixture readers to the admitted SDK digests. The targeted
controls and retained ScmFixture input readback passed. The native pack
and installed release gates remain open.
The [ArtworkLab PRI archive check](../../tasks/windows11-integration.md#bind-the-complete-pri-readback-to-the-artworklab-archive--11-december-2026)
checks the archived PRI and 51 images against the original complete
readback when selected. Portable controls passed. The current native
cohort still needs its original Detailed XML and independently pinned
receipt, or a fresh admitted offline PRI run.
The [current VC runtime readback](../../tasks/build-optimization.md#current-guarded-fixture-vc-runtime-readback--11-december-2026)
confirms the dynamic import in the current guarded UI and both disabled
service images. A supported delivery and servicing route still needs
selection for the complete MSIX.
The [guarded-service comparison checkpoint](../../tasks/build-optimization.md#rebind-the-guarded-service-crt-comparison--11-december-2026)
restored the exact vendor and CRT symbol inputs and repaired the fixture's
bounded worker result layout. Its GNU and MSVC source checks passed.
The dynamic outputs passed independent static readback. The aggregate
deadline stopped final custody readback and the static arm. Runtime route
selection, native loading and servicing remain open.
The [first static-only link](../../tasks/build-optimization.md#first-static-only-guarded-service-link--11-december-2026)
then produced both guarded service images with no dynamic CRT imports.
Their original TLS indexes came from the static archive. The existing
dynamic provenance gate refused them. The [CRT comparison readback](../../tasks/build-optimization.md#guarded-service-crt-comparison-readback--11-december-2026)
now checks the static comparison profile against both retained service
roles. The [configured comparison](../../tasks/build-optimization.md#configured-guarded-service-crt-comparison--11-december-2026)
then passed both links under matching source and tool custody. The supported
distribution and servicing choice for all shipped roles and native loading
evidence remain open.
The [guarded UI CRT comparison](../../tasks/build-optimization.md#configured-guarded-ui-crt-comparison--11-december-2026)
extends warning-fatal cross-link and PE evidence to the current guarded
Slint UI. It keeps the configured baseline gate, x86-64-v3, CET, CFG and
`0xA00` policy. The [CRT startup and three-role readback](../../tasks/build-optimization.md#bind-the-guarded-ui-crt-startup-members-and-compare-package-roles--11-december-2026)
binds the selected UI startup and cookie code to its original CRT archive.
The [object-backed artifact reader](../../tasks/build-optimization.md#check-the-guarded-uis-linked-crt-transition-at-artifact-admission--11-december-2026)
now verifies both initial CRT transfers on the actual UI bytes and keeps
base relocations outside the checked startup. Both retained link profiles
and the 63-file handoff passed readback. All three matched dynamic roles
import the VC runtime. The retained static
comparisons remove that direct import. W11-W10 owns the complete runtime
inventory, distribution and servicing choice, and final installed evidence.

The [event-resource signing-output comparison](../../tasks/windows11-integration.md#event-resource-signing-output-layout-check--11-december-2026)
now checks a returned resource DLL against its exact original build without
loading either file. The portable layout controls passed. Signature
verification and installed resource resolution remain with W11-W10.

The [per-receipt Windows capture check](../../tasks/engine-transport-pilot.md#s21-per-receipt-windows-capture-check--8-december-2026)
now requires both ordinary receipts to supply their own checked application
span at joined receiving. Both GNU profiles and Windows-target static
checks passed. Native execution and the calibrated mapping and withdrawal
issuer remain open.

The [joined Windows capture pair](../../tasks/engine-transport-pilot.md#s21-joined-windows-capture-pair--8-december-2026)
now compares the two checked spans in one job and retains the outcome
alongside each receipt's admission. Both GNU profiles and both Windows-target
static rows passed. Native execution and the qualified mapping issuer remain
open.

The [10 December capture-pair follow-up](../../tasks/engine-transport-pilot.md#s21-detect-backward-filetime-between-joined-receipts--10-december-2026)
now also records a typed refusal when the successor starts at a lower raw
`FILETIME`. The guarded timing export requires a successful pair while
preserving the original receipt histories. Explicit KE GNU and Windows-target
static checks passed. The native joined refusal and qualified mapping still
require their own evidence.

The [within-receipt follow-up](../../tasks/engine-transport-pilot.md#check-all-three-wall-readings-at-receipt-admission)
checks both adjacent edges after QPC admission. A refused receipt keeps its
raw observations and leaves the pair unevaluated. GNU and Windows-target
static development checks passed.

The [controlled mapping expiry repair](../../tasks/engine-transport-pilot.md#s21-controlled-mapping-expiry-at-joined-receiving--8-december-2026)
enforces the same half-open interval for each original capture and the final
guarded receiving time. The genuine joined control distinguishes expiry
from the later job cutoff. The explicit KE GNU and Windows-target static
checks passed. The first production Core sample still needs a qualified
mapping issuer, current trust and independently admitted timing inputs.

The [original protected pair chart](../../tasks/engine-transport-pilot.md#retain-one-pre-acquisition-chart-across-original-protected-jobs--11-december-2026)
carries the same process-local origin through two independently prepared
jobs. The GNU controls checked all four original midpoints and refused a
foreign chart with the same numeric origin. The controlled chart supports
historical comparison. The first production sample still requires the
qualified same-source history transaction and current supplier evidence.
The [guarded native ordering follow-up](../../tasks/engine-transport-pilot.md#guard-native-capture-ordering-across-the-protected-pair--11-december-2026)
carries the original checked capture extents through each job's join and
refuses a backward wall reading across the job boundary. The GNU controls
exercise typed refusals and retained work. The MSVC facade build passed.
Native output and qualification retain their own evidence.
The [abnormal second retirement control](../../tasks/engine-transport-pilot.md#retain-the-first-join-across-abnormal-second-retirement--11-december-2026)
keeps the first completed join and refuses a complete pair projection
after the second worker unwinds. The GNU and Windows-target static
checks passed. The local-clock revision and withdrawal supplier
remains the next production admission dependency.
The [private status consumption control](../../tasks/windows11-integration.md#refuse-withdrawal-at-private-clock-reply-consumption--11-december-2026)
now checks the original Broker revision after correlated delivery and the
final service observation. Its controlled paths refuse withdrawal while
preserving request accounting. Actual cross-process withdrawal and
calibrated full-span validity remain requirements for the first admitted
Core sample.

The [source revision cutover control](../../tasks/engine-transport-pilot.md#recheck-source-revision-before-the-second-protected-job--11-december-2026)
checks that equal settings do not revive a withdrawn source revision between
jobs. The successor revision can complete both jobs while the original first
history remains available.
The [retired-response and public timing controls](../../tasks/engine-transport-pilot.md#retired-response-correlation-and-public-timing-readback--11-december-2026)
verify wrong-origin rejection after Stop and read all three timing types
through an actual public address-round report. Both GNU profiles and the
selected MSVC-target static checks passed.

The [S1.4 claim-day lookup](../../tasks/s1.4-leap-policy.md#calendar-knowledge-at-the-end-of-the-claim-day--7-december-2026)
can now distinguish the signed event at the peer day's ending midnight from
covered absence and incomplete calendar knowledge. The time-domain ordinary
and optimized checks passed. The joined receiver still needs the independent
claim-time hypothesis, original LI and admitted source scale, alongside the
separate full-exchange and event-guard checks.

The [controlled S1.4 joined-receipt checks](../../tasks/s1.4-leap-policy.md#leap-claims-through-the-controlled-joined-receiver--7-december-2026)
now exercise the authenticated warning, declared scale, independent
calendar and full-exchange support together under the original fixture
lease. Both GNU profiles and Windows-target static checks passed.
Production date, mapping, event-guard and current-trust evidence still
gates the first Core sample.
The [LP-C17 source-scale follow-up](../../tasks/s1.4-leap-policy.md#original-source-scale-at-joined-receipt-transfer--11-december-2026)
classifies the original declaration on the ordinary joined path. Raw
capture comparison and the W11 exporter keep the original evidence.

**OPEN-8 evidence checkpoint — 7 December:** the
[current-status task](../../tasks/s0.1-crypto-feasibility.md#open-8-typed-crl-evidence-control--7-december-2026)
defines a Windows CRL control for typed evidence and signed expiry readback.
The [offline CRL fixtures](../../tasks/s0.1-crypto-feasibility.md#open-8-offline-crl-context-fixtures--7-december-2026)
now distinguish base-only and base-plus-delta evidence across two required
certificates. They also exercise missing intermediate evidence and a validly
signed CRL without a finite end. The
[first native CRL control](../../tasks/s0.1-crypto-feasibility.md#open-8-first-native-crl-selection-control--7-december-2026)
fixes the private chain, store restrictions, same-decision context readback
and fixture window. The [collector static build](../../tasks/s0.1-crypto-feasibility.md#open-8-crl-collector-static-build--7-december-2026)
passed the isolated Windows-target build and PE/PDB readback. The
[offline readback](../../tasks/s0.1-crypto-feasibility.md#open-8-crl-collector-offline-readback--7-december-2026)
checks each arm's selected contexts, statuses and signed end. Native CRL
selection still requires an admitted cold offline guest and fresh
ordinary-user, process and output custody within the signed fixture window.
The [offline OCSP successor](../../tasks/s0.1-crypto-feasibility.md#open-8-offline-signature-and-responder-controls--7-december-2026)
adds verified signature and responder-authorization refusals for the exact
target. Native status-object selection and current grant issuance remain open.
The [ordinary bridge offline shelf checkpoint](../../tasks/s0.1-crypto-feasibility.md#ordinary-bridge-offline-source-shelf--7-december-2026)
verifies host source preparation. The [original pipe and job successor](../../tasks/s0.1-crypto-feasibility.md#ordinary-bridge-rooted-pipe-and-job-handles--7-december-2026)
adds rooted owners, non-owning stream views and close acknowledgements.
Windows mapping, Framework interop, compilation, assembly loading and
native dispatch still need their own observations.

The [Core stop/context record](../../tasks/s1.3-source-selection-readiness.md#core-stop-and-independent-receiving-context--5-december-2026)
retains the original4,500-second slice and4,473.679s consumed. Its campaign flag
is closed; another qualification-only invocation cannot reset that incomplete
allowance by renaming it. Explicit changed qualification allowance must preserve
spent work, exact inputs, prior failures and unchanged90%/95% gates. The witness
implementation is complete; do not repeat it or infer new kills from source.

The prior unsigned-file refusal is preserved. A [distinct native HOST metadata method](../../tasks/s0.1-crypto-feasibility.md#native-host-metadata-method-re-entry--5-december-2026)
now observes current policy/principal/package and CLI0.8.114.0 plus one native
inventory ID, with no policy change or GUEST action. Actual guest ownership/boot,
ordinary token, resources, transport and custody remain prerequisites; preserve
the prepared guest. The [current guest check](../../tasks/s0.1-crypto-feasibility.md#current-guest-token-readiness--5-december-2026)
subsequently observed enabled Administrators-role membership and stopped before
any test image; a genuinely ordinary prepared principal is still required. The [current-trust method result](../../tasks/s0.1-crypto-feasibility.md#current-status-exact-evidence-method-result--5-december-2026)
identifies public OCSP expiry data but leaves exact-response native acceptance,
complete contexts and current-policy projection unestablished. Resolve that
specific API/ownership seam before issuer implementation. The [exact OCSP
signature and selection review](../../tasks/s0.1-crypto-feasibility.md#open-8-exact-ocsp-signature-and-selection-review--6-december-2026)
identifies a documented Windows signature operation on exact signed bytes and
narrows the next native experiment to response selection and expiry. Current
Windows status for that same object and all required contexts remains open.
The [public OCSP fixtures](../../tasks/s0.1-crypto-feasibility.md#public-ocsp-response-selection-fixtures--6-december-2026)
now supply independently verified same-CertID responses with distinct signed
expiries, an intermediate response and a valid response for the wrong leaf.
Re-admit their time window and the native selection method before using them.
The [staged portable checkpoint](../../tasks/engine-transport-pilot.md#copied-product-admission-and-staged-portable-checkpoint--6-december-2026)
repairs copied admission of the new Windows role sources. It records passing
default and explicit Engine KE GNU Rust rows, 43 focused controls, and complete
198-case portable-analysis and 113-case Phase/Step control suites. Native
Windows status selection and current metric admission remain open.
Independent authorized work continues.
David has returned; normal signed commit/push authorization is active for verified work.
Earlier staged-only notices below retain their historical scope.

**Current selector regression checkpoint:** [actual verification and incomplete mutation gate](../../tasks/s1.3-source-selection-readiness.md#selector-regression-verification-checkpoint--5-december-2026)
records669 ordinary and669 optimized Core tests,118 doctests and460 Python
controls passing. Fresh all-nine line gates pass; selector690/736=93.75%.
The fixed four source-equivalence records grant zero kills. The predecessor's
selector105/131=80.1526717557% failure remains; the new complete selector/numeric
mutation runs were not dispatched within the original allowance. Continue only
through an explicitly admitted finite current mutation checkpoint, with current
source/helper/proof/roster bindings and unchanged90%/95% gates. Other module,
production/native/package/release obligations remain open. Verified changes stay
staged; no signing/publication while David is unavailable.

**Latest bounded checkpoint:** [current listing and staged-candidate checkpoint](../../tasks/s1.3-source-selection-readiness.md#current-listing-and-staged-candidate-checkpoint--5-december-2026)
retains GNU660/660/118,57 Python controls, all-nine line-gate acceptance
(selector664/736=90.217391%) and a fresh1,528-descriptor nine-file listing.
Compiler4/39 plus27/19 evidence has qualified narrow behavioral reuse, not a
fresh execution claim. Complete-index precommit uses the named exact-tree scan
receipt; absent/failed evidence remains incomplete. Mutation admission/score,
module sanitizer, production Core/Engine receiving, native/package/release
qualification remain open. No signing/publication while David is unavailable.
Retain prior failures, attempt deviations and consumed allowances.

**Current Core admission successor:** the [nine-owner/compiler preparation](../../tasks/s1.3-source-selection-readiness.md#current-automatic-selector-admission-successor--5-december-2026)
reconciles the automatic selector with the existing nonformal contract/validation
registry and current metric inputs. Historical seven-owner scores and reviews
supply no current exclusions. Fixture repair `92317c7` is signed and pushed, with complete hosted Rust/security
success. Later local preparation remains uncommitted; its local compiler/validation
checkpoint now passes. Current metric admission/results remain separately open.

**5 December Core continuation:** the [controlled automatic selector implementation](../../tasks/s1.3-source-selection-readiness.md#automatic-selector-implementation-checkpoint--5-december-2026)
now has a passing selected GNU checkpoint: 657 ordinary cases, 657 optimized
cases and 118 doctests. Explicit opt-in preserves the manual profile and separates
finite correction intent, current conditional physical prediction and chart debt.
The receipt-span repair was reproduced through the actual owner and independently
read back. This supersedes the preparation-only next action below. Continue with
current source/helper/roster and compiler/metric admission under the existing
Phase/Step owner; historical seven-owner metrics do not qualify the two new
critical files. The recorded repair-count overrun and all failed attempts remain
visible. Native/production receiving, sanitizer/module qualification, P1/P2,
package and release gates remain open; no new campaign or hold lift follows.

**Prior hosted failure and repair:** the signed selector commit `6c168c3` failed
[47437717494](https://github.com/DavidOsipov/NevroTick/actions/runs/47437717494)
in its Python preflight before Rust execution. The [historical-reader repair](../../tasks/s1.3-source-selection-readiness.md#hosted-preflight-reconciliation--5-december-2026)
passes the same isolated 267-case selection locally, retains the historical
review hashes and specifically refuses their use with changed current source.
The successor `92317c7` now has its own successful complete hosted Rust and
security runs, recorded above. The failed predecessor is retained separately.

**Previous published hosted readback:** exact `1cd8ac2` passed Rust run
[47413070769](https://github.com/DavidOsipov/NevroTick/actions/runs/47413070769),
including the explicit KE optimized build/execution, and Repository security
[47413070269](https://github.com/DavidOsipov/NevroTick/actions/runs/47413070269).
The PR41-only row was skipped. That observation excludes the later Core implementation and supplies no new
native/package qualification.

**4 December hosted closure:** exact Main `4098430` passes the complete default
and explicit KE portable rows in [Rust run 47404206233](https://github.com/DavidOsipov/NevroTick/actions/runs/47404206233),
including optimized Engine test compilation/execution; Repository security also
passes. The [owning closeout](../../tasks/engine-transport-pilot.md#exact-candidate-hosted-closeout--4-december-2026)
retains raw evidence and the skipped PR41-only row. This closes the current
hosted checkpoint, not native, metric, package or release qualification.

**Core continuation reconciliation — 4 December:** the earlier complete-cycle
draft's missing coordinate/base-feedback statement is superseded by implemented
later children and existing actuator-driven tests. Continue the
[automatic-operation contract preparation](../../tasks/s1.3-source-selection-readiness.md#automatic-operation-selection--source-preparation-4-december-2026):
freeze physical-phase/epoch conversion and real reference-update-window custody
at the existing Phase/Step owner before authoring its selector. Explicit checked
controlled profiles select no shipping defaults or production authority.

**4 December shared-guard checkpoint:** the
[actual original-bracket presence validator](../../tasks/s0.1-crypto-feasibility.md#shared-original-bracket-guard-checkpoint--4-december-2026)
now has two executed Linux controls and focused host/Windows-target compiler
and Clippy evidence. The separate ordinary-guest controller proposal remains
unimplemented and requires revision; native TLS/receipt construction, descendant
custody, current-trust issuance and positive production Core remain open.
Continue the existing receiving/Core and strict-trust owners below. This
checkpoint changes no execution hold, physical-reference prerequisite or
production/release acceptance gate.

**Correlated-source intake — 1 December 2026:**
[OD-23 §27.1](../nevrotick-owner-decisions.md#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026)
routes bounded shipping-default/reserve evidence to the [catalogue task](../../tasks/server-catalogue-and-statistics.md#bounded-v1-default-and-reserve-composition--1-december-2026)
and existing [Core/TA consumer cases](../../tasks/time-assurance-integration.md#48-correlated-source-review-integration--1-december-2026).
Prepare that finite admission/scenario table alongside authorized source work;
enforce its adopted composition at the dependent production integration. A new
ordinary observer, anchor lifecycle, runtime fault-family evaluator or veto is
not required for V1. The [deferred-clock plan](post-v1-deferred-clock.md) stays
at KHR-0 with Khronos/Ananke. Keep the current receiving/Core continuation,
all holds and actual qualification gates; no research agenda displaces it.

**Strict Windows trust intake — 1 December 2026:**
[OD-04 §6.9](../nevrotick-owner-decisions.md#69-strict-windows-native-certificate-trust-for-v1--1-december-2026)
settles Windows-native chain/revocation evaluation and strict refusal on unusable
required status, while allowing usable current cached evidence. Continue the
[existing crypto source/evidence child](../../tasks/s0.1-crypto-feasibility.md#v1-strict-windows-trust-acceptance--1-december-2026)
and [Engine consumers](../../tasks/engine-transport-pilot.md#v1-strict-windows-trust-integration--1-december-2026)
under OPEN-8/R-05 with W11 §4.30 native qualification still open. Preserve the
accepted lifetime contract, current receiving/Core order and every execution
hold. Supplementary OneCRL/CRLite stays post-V1; no new roadmap stage is added.

**1 December policy intake:** [OD-04 §6.8](../nevrotick-owner-decisions.md#68-ordinary-nts-authentication-and-trust-lifetime--1-december-2026)
settles the ordinary NTS numerical lifetime/local trust choice. The
[issuer continuation](../../tasks/s0.1-crypto-feasibility.md#ordinary-s22-lifetime-and-trust-issuer--1-december-2026)
and [Engine handoff](../../tasks/engine-transport-pilot.md#ordinary-s22-lifetime-integration--1-december-2026)
now prepare the actual currentness supplier and consumers under OPEN-8/R-05.
This does not reorder the receiving/Core continuation below, admit native work,
close production qualification or decide later S2.3 reuse.

The [4 December current-status API intake](../../tasks/s0.1-crypto-feasibility.md#current-status-method-feasibility--4-december-2026)
identifies the remaining time-basis, complete-context and evidence-expiry gaps.
Continue with one concrete current-assessment method/profile; the retained
original receipt and a revocation freshness age supply no reusable trust grant.

The [Phase/Step line checkpoint](../../tasks/s1.3-source-selection-readiness.md#exercise-the-full-clock-span-alignment-width--23-november-2026)
passed all seven 90% gates after the exact-ratio repair. Its 107-bit
boundary sensitivity retains its exact scope.
The [current inventory and development lanes](../../tasks/s1.3-source-selection-readiness.md#freeze-the-current-seven-owner-mutation-inventory--23-november-2026)
bind all 1,285 variants, the passing baseline and the compiler contracts to
the same candidate. The [Frequency Numeric cohort](../../tasks/s1.3-source-selection-readiness.md#run-the-current-frequency-numeric-cohort--23-november-2026)
executed all 316 variants. Five survivors kept that attempt open. The exact
private comparator replay verified the added assertion for the
non-equivalent survivor. The integrated test input passed the full
configured baseline and all seven line gates. The
[current equivalence review](../../tasks/s1.3-source-selection-readiness.md#current-phasestep-equivalence-review--23-november-2026)
and fresh enumeration bind the 18 exact records. The first E18 attempt reached a
[copied-source admission gap](../../tasks/s1.3-source-selection-readiness.md#preserve-cooldown-context-in-equivalence-captures--23-november-2026)
before native work. The repaired session and union bind the complete
manifest context. Their focused controls and fresh complete enumeration
passed. The [repaired Frequency Numeric cohort](../../tasks/s1.3-source-selection-readiness.md#pass-the-repaired-frequency-numeric-cohort--23-november-2026)
passed its complete file gate. The [current Phase Plan cohort](../../tasks/s1.3-source-selection-readiness.md#pass-the-current-phase-plan-cohort--23-november-2026)
also passed its complete file gate. The [Reference Input cohort](../../tasks/s1.3-source-selection-readiness.md#pass-the-current-reference-input-cohort--23-november-2026)
passed after correcting the shared launcher and retention paths. Rate
Delivery, Phase Numeric, Adaptive Horizon and Step also passed.
The [complete seven-owner union](../../tasks/s1.3-source-selection-readiness.md#complete-the-current-seven-owner-phasestep-union--23-november-2026)
passed the unchanged per-file mutation gates, with 852 caught, 415
compiler-unviable and 18 reviewed equivalents across all 1,285 variants.
The separate line and contract receipts retain their exact scopes.
The public mutation campaign remains closed.

The [architectural closure workstream](#architectural-closure-workstream--26-november-2026)
routes the remaining decision and mechanism deliverables into their existing
phases. It preserves the held reference/mapping qualification and ready source
work below without turning every
later production-policy choice into a prerequisite for controlled-profile work.

**30 November progress checkpoint.** The
[controlled S2.2 send guard](../../tasks/s0.1-crypto-feasibility.md#ordinary-s22-and-later-reuse-age-handoff--30-november-2026)
has selected local Engine checks and a signed source commit; its hosted
release-profile Engine test compilation stopped on an unresolved compiler
abort. The [isolated Tough patch checkpoint](../../tools/tough-clock-patch/README.md#application-and-qualification)
passed the selected Rust controls and retains open lint and broader upstream
checks. The [PRI controller finding](../../tasks/windows11-integration.md#retain-pri-mapped-directory-identity-finding--30-november-2026)
requires path-identity repair before native dispatch. These records preserve
their own source and environment boundaries; the Core/Engine order below
continues under its existing admission conditions.

**1 December continuation clarification.** The
[portable PRI path repair](../../tasks/windows11-integration.md#pri-mapped-path-source-repair-and-portable-controls--30-november-2026)
is complete in `d2f620d`. Native mapped-object identity, aggregate Windows
descendant custody, native output bounds and package qualification remain
open at the owning Windows task. The hosted explicit KE release-profile
compilation failed at that commit and requires bounded diagnosis before
hosted acceptance can be claimed.

The [1 December CI closeout](../../tasks/engine-transport-pilot.md#ci-gap-01-diagnostic-retention-and-bounded-diagnosis--1-december-2026)
records the subsequent allocation diagnostic, narrowly scoped archive allowance,
and successful configured ordinary/explicit-KE checks on signed `9343edc`.
The [statistics repair](../../tasks/server-catalogue-and-statistics.md#q-s04-stored-cohortloss-consistency-repair--1-december-2026)
also passed all 92 fixture tests in the owner-prepared Sandbox. Native product,
current metrics, positive Core admission and release gates keep their owners.

**2 December continuation:** the [receiving guard source child](../../tasks/engine-transport-pilot.md#receiving-guard-continuation--2-december-2026)
adds direct joined-receipt custody/order controls and has completed independent
source review and exact-file formatting in the prepared Sandbox. Its exact
signed `3552a12` subsequently passed the configured hosted ordinary/KE rows;
candidate-specific metric admission and positive production mapping/Core remain
open. The [catalogue worksheet](../../tasks/server-catalogue-and-statistics.md#bounded-candidate-admission-and-scenarios--2-december-2026)
and [three-operator follow-up](../../tasks/server-catalogue-and-statistics.md#three-operator-complement-follow-up--2-december-2026)
record candidate facts, a finite research recommendation and conditional
capacity cases. Shipping approval, reference/fallback facts and qualified
shared-event survivor evidence remain open. The independently reviewed
[original native acceptance receipt contract](../../tasks/s0.1-crypto-feasibility.md#original-native-acceptance-receipt-preparation--2-december-2026)
has progressed to an [isolated source checkpoint](../../tasks/s0.1-crypto-feasibility.md#original-native-acceptance-source-checkpoint--2-december-2026)
alongside receiving: the narrow pointer repair is source-reviewed and the draft
is guest-formatted. Actual compiler, consumer and native qualification remain
incomplete. The [Windows compiler-method preparation](../../tasks/windows11-integration.md#windows-target-compiler-method-preparation--2-december-2026)
owns its next execution prerequisite without changing receiving/Core order.
Neither source preparation supplies an ordinary trust grant or native acceptance.

**Later 2 December checkpoint:** signed `a50fc324` passed the configured hosted
ordinary/explicit-KE rows, as recorded in the
[receiving task readback](../../tasks/engine-transport-pilot.md#receiving-guard-continuation--2-december-2026).
The separate private [five actual Engine consumer controls](../../tasks/s0.1-crypto-feasibility.md#actual-engine-consumer-controls--2-december-2026)
are source-reviewed and guest-formatted, but uncompiled/unexecuted. The closed
Windows compiler-method attempt remains incomplete. Its
[original-init mechanism control](../../tasks/windows11-integration.md#original-init-retirement-control--2-december-2026)
has its own finite source/control allocation and admits no product compilation;
required workflow/security checks precede one hosted mechanism batch. Continue
receiving/Core under the existing gates while those exact prerequisites remain
open; no native or metric acceptance is inferred from source progress.

**First mechanism observation:** signed `2d922204` passed exact security/unit
and workflow checks, including all 21 new methods. Its separate Linux control
failed before the healthy ready observation; the other three cases did not run.
The [Windows task](../../tasks/windows11-integration.md#original-init-retirement-control--2-december-2026)
retains the failed batch and bounded changed-method/diagnostic successor. The
full Windows compiler route remains unadmitted. The
[current Rust readback](../../tasks/engine-transport-pilot.md#receiving-guard-continuation--2-december-2026)
also records cancellation during explicit KE qualification, preserving completed
rows without claiming a complete pass. Continue the same product/source order;
neither interruption lifts an existing gate or invalidates an unchanged earlier
receipt beyond its own candidate.

**Qualified mechanism and equality continuation — 2 December:** signed
`9352ff8b` completed configured default/explicit-KE hosted rows, security and
the separate dynamic workflow. The one
[Linux retirement successor](../../tasks/windows11-integration.md#original-init-retirement-control--2-december-2026)
passed four controls with physical init ACK, monitor reap and owned-directory
removal; continuation was limited to healthy and forced-timeout controls.
That finite mechanism child is complete; the first failure remains historical.
The private Windows compiler method still needs shared-owner integration, review
and requalification before its configured row; no native authority follows.

The operative `W >= 2`, `q <= W` amendment is integrated in the
[Core arithmetic child](../../tasks/s1.3-source-selection-readiness.md#operative-equality-correction--2-december-2026)
with fresh source review and guest formatting. The fixed-reference
[configured Rust readback](../../tasks/s1.3-source-selection-readiness.md#operative-equality-correction--2-december-2026)
completed in run `46907340124` at exact candidate `2e754ae5`, with default and
explicit-KE compiler/Clippy, Core ordinary/doctest/optimized rows and both final
portable summaries passing. The earlier watch and two cancelled main runs stay
incomplete. Relevant source/configuration bytes are unchanged through `7c5d963`;
this supports scoped reuse, not whole-current-main acceptance. Current 90%/95%
metrics, native Windows and positive receiving/Core gates remain open. The
[offline HTML checkpoint](../../tasks/slint-gui-handoff.md#equality-amendment-source-and-sandbox-checkpoint--2-december-2026)
passed 26 focused / 258 total ordinary tests, build and structural checks over
1,626 views in the prepared Windows Sandbox; both generated HTML files are
refreshed. Native Apply, real population/currentness, positive receiving-to-Core
admission and package/release work remain with existing owners. Continue the
same receiving/Core order and independent source work; no hold is lifted.

**Dependency prerequisite continuation — 2 December:** the
[PPL yank-remediation child](../../tasks/build-optimization.md#pin-project-lite-yank-remediation--2-december-2026)
records the owner-approved exact 0.2.17 → 0.2.19 exception, successful guarded
metadata resolution and independent complete graph/source readback. The generated
lock and existing policy bindings are integrated; current configured dependency
and product checks are still pending. Earlier source/dispatch failures remain
retained. The later exact `08844585` default dependency row passed; its first
Roughtime dependency row refused a Curve25519 AVX-512 advisory. The
[separately approved crypto cohort](../../tasks/build-optimization.md#curve25519-advisory-remediation--2-december-2026)
has completed guarded reproduction and full raw graph/source readback. Its
adopted candidate still needs current configured checks; no advisory ignore,
new Roughtime execution admission or current product pass follows. This repairs a qualification prerequisite without changing
the receiving/Core order, native prerequisites, 90%/95% gates or any hold.
The [standalone fixture child](../../tasks/build-optimization.md#standalone-fixture-ppl-reproduction--2-december-2026)
records a separate owner-approved 38-package PPL proposal for PR #41's existing
S3.3 journal source. Actual guarded reproduction and fixture graph/test admission
remain required; root approval and source reviews do not supply those results.
Preserve the active parent Rust run and the current receiving/Core phase order.
The exact crypto parent `dc8eab7` subsequently passed all configured dependency
and default/KE portable rows. The standalone proposal was reproduced and is
integrated with PR #41's source/target controls. PR #41 is now merged; its
required portable/security checks and selected twelve-command fixture checkpoint
passed. The [journal checkpoint](../../tasks/development-backlog.md#merged-source-checkpoint--3-december-2026)
retains the separate CodeQL disposition and open metric/native gates. S3.3's
next ready source child admits its exact journal subjects and parent-only-worker
receipt handling into existing metric owners before any campaign. This does not
displace the receiving/Core order or lift any hold. The [focused PR41 follow-up](../../tasks/development-backlog.md#pr41-independent-follow-up--3-december-2026)
records the passing ordinary/optimized capacity controls, 254 selected Python
controls (20 new), default/KE portable rows and current repository-security result.
Its [verification checkpoint](../../tasks/development-backlog.md#pr41-follow-up-verification-checkpoint--3-december-2026)
keeps authentic compiler cases unadmitted pending genuine stable-core
inventory/helper admission. The next independent source slice is exact
parent/worker accounting in the existing fixture metric reader before subject and
campaign admission; no broad ignored-output exception or metric credit follows.
Receiving/Core order, native prerequisites, thresholds and holds remain unchanged.

The [3 December metric-receipt checkpoint](../../tasks/development-backlog.md#metric-receipt-receiving-checkpoint--3-december-2026)
now records source preparation and 18 selected Windows receiving controls, with
both original fixture transcripts reconciled to parent-only ordinary rosters.
The ignored worker and seven nested observations supply no ordinary pass or
mutation kill. Next S3.3 source work maps exact journal subjects, roster/helpers
and the bounded recipe before campaign admission. Genuine GNU/static and
instrumented execution, current 90%/95% metrics and the authentic compiler role
remain separately unadmitted; Windows collaborator checks do not replace them.
Receiving/Core order and all existing native/fuzz/storage/UI holds remain.

The [journal registration source checkpoint](../../tasks/development-backlog.md#journal-registration-source-checkpoint--3-december-2026)
prepares the separate workspace and fixture metric owners. Its 38-control
Windows run predates a final shared-dispatch correction preserving the existing
compiler role. That precise new regression remains unexecuted after the finite
two-run limit. Keep the registration unstaged and qualification open; the earlier
reader's eighteen-case result retains its historical identity. No current binding or campaign is
admitted, and no integrated Core/native/release result follows.

The distinct [completed journal-parent failure receiving child](../../tasks/development-backlog.md#completed-journal-parent-failure-receiving--3-december-2026)
now prepares source-reachable parent assertions, a separately admitted library
roster and exact failed-command tails. It preserves the earlier registration's
exhausted allowance and incomplete status. Authoring/receiving controls do not
admit a GNU mutation campaign, supply native termination evidence or complete
S3.3; current source/graph/tool and per-file metric admission remain prerequisites.
Its [bounded receiving checkpoint](../../tasks/development-backlog.md#completed-parent-failure-receiving-checkpoint--3-december-2026)
passed 38 selected Windows-Python controls on the frozen receiving sources,
including nineteen new methods. The old registration correction was not tested
by this run; keep its status and the historical reader snapshot separate. Genuine
compiler/metric admission and the receiving/Core production supplier order remain
the next dependent frontiers, with all existing holds unchanged.
Readiness reassessment found the earlier staged reader also carries the known
formatter/footer limitations. Its exact `83ea` index patch/tree/blobs were
archived and only root's six paths unstaged, with every working file preserved.
At that earlier checkpoint there was no commit-ready staged candidate; the
remaining checkpoint was required before staging the coherent combined source.

The [3 December original-native-acceptance integration](../../tasks/s0.1-crypto-feasibility.md#original-native-acceptance-integration--3-december-2026)
now connects the prepared historical observation through actual verifier and
Engine callers in the working source, with unavoidable bracket-only Garde
construction and explicit unavailable outcomes. The later
[configured source checkpoint](../../tasks/s0.1-crypto-feasibility.md#original-native-acceptance-configured-source-checkpoint--3-december-2026)
records passing default/KE Windows-target compiler and Clippy rows, including
all-target type checking of seven Engine controls, plus final formatting and
exact source/checker readmission. Those seven controls remain unexecuted; the
eight verifier unit controls remain uncompiled and unexecuted because their
separate development graph is unadmitted. Linux results retain their original
receipts with explicit Windows-only-source and annotation-only-checker reuse.
The
[native verification inventory intake](../../tasks/s0.1-crypto-feasibility.md#native-verifier-verification-inventory-intake--3-december-2026)
records separate whole-file verifier/copier owners in their actual dependency
package, preserving 90%/95% gates. This supports a source-publication checkpoint;
native acceptance, current peer/revocation evidence, privacy consumers, current
trust, memory/lifetime, native-specific inventory enforcement and metric
qualification remain open. No positive mapping/Core authority or native hold
lift follows. The original source window and earlier registration budgets stay
closed; historical 38-case receiver evidence keeps its frozen identity.

The later [Engine Windows test artifact supplier](../../tasks/s0.1-crypto-feasibility.md#engine-windows-test-artifact-supplier--3-december-2026)
produced the actual default-test-profile Engine KE PE/PDB in isolated WSL, with
matching symbols, static hardening declarations and input bookends. The two
closed Garde launcher modes now have strict binary-roster/result readers,
107 passing Python controls, an actual admission RED/GREEN pair and configured
diagnostic format/Clippy/link evidence. Read-only Sandbox readiness then refused
the current Administrators-member guest login; no runtime image was staged and
neither Windows test ran. The broader product work is paused for publication
before the requested Windows reinstall. On resumption, reconcile retained
source/artifact receipts and admit the new host/guest, transport, genuinely
ordinary token and process custody before obtaining the complete native listing
or executing the two cases. Old installation observations grant no new readiness.
Do not use the broad KE/host-native lane or infer current trust/Core authority.
The owning task records the blocked observation and local-only evidence handoff.
The subsequently resumed goal first follows the
[diagnostic-role admission repair](../../tasks/s0.1-crypto-feasibility.md#resume-diagnostic-role-admission--3-december-2026):
the published producer's stale whole-file/two-span pins stopped the configured
admission/accounting tests before compilation. Preserve that failed receipt,
reviewed closed roles now have restored exact checker binding and 99 passing
isolated role/strict-policy controls. The broader accounting selection remains
incomplete after an import setup refusal and a bounded timeout; obtain successful
configured hosted evidence before claiming acceptance. This source repair does
not admit native execution or reorder Core.

The independent P3 continuation now has a
[current authority intake](../../tasks/windows11-integration.md#first-protected-p3-status-receiver--bounded-handoff-29-november-2026):
original-read/reply-binding custody is implemented in the test-gated laboratory
path. OD-04 §6.10 selects the first private fixed-role OPEN-4
lifetime/failure policy. Production protected status still needs the actual
complete OS-status, product-grant and installed-release suppliers.
Do not promote the fixture or invent a grant to fill them. Public redacted
status remains distinct, and truthful unavailable status needs no positive Core
mapping. Existing independent P5/P6 source work retains its own prerequisites.

The [first consumed test-notification feedback child](../../tasks/slint-gui-handoff.md#explain-the-first-consumed-test-notification-attempt--3-december-2026)
now supplies the existing no-repeat explanation after the first accepted or
uncertain attempt. It preserves native consumption/state/guards and catalogue
meaning. Focused render controls are authored but unexecuted; fresh source review
and exact guest-format readback completed. Compiler, behavioral/native feedback
and package qualification remain open, with source unstaged. The finite child
closes its source-only exit without reopening earlier exhausted allowances.

The [prepared-Sandbox compiler-closure reconciliation](../../tasks/windows11-integration.md#windows-target-compiler-method-preparation--2-december-2026)
found no admitted Windows-host closure in the examined retained receipts. The
genuine old Windows-target receipt is Linux cross-compilation, and the formatter
scope is unchanged; neither closes current compiler/behavioral gates. The
[contract-6 review preparation](../../tasks/slint-gui-handoff.md#current-text-identity-and-approval-routing--28-november-2026)
continues independently as inert, explicitly unapproved human-review material.
No old execution allowance, current approval or product qualification follows.

The [current contract-6 human-review packet](../../tasks/slint-gui-handoff.md#current-unapproved-contract-6-review-packet--3-december-2026)
is now prepared and independently read back: complete 539-message content,
coherent critical groups, separate bootstrap wording and 58 exact current source
snapshots. Its private ZIP remains **UNAPPROVED**. Independent human semantic
review is the next content action; no AI preparation, data agreement or archive
check supplies it. Compiler/runtime/native/package gates keep their own owners.



**Isolated WSL receiving checkpoint — 3 December 2026.** David subsequently
authorized portable checks in isolated WSL with WSL-only scratch; native Windows
work remains in the prepared Sandbox. The [existing build-task checkpoint](../../tasks/build-optimization.md#isolated-wsl-readiness-and-journal-checkpoint--3-december-2026)
records the real bootstrap pass, 59 journal/Linux-custody and 98 source-policy
controls, a deliberate exact verifier-source policy rebind, and all 595 approved
registry source archives. The initial space/linker failures and exhausted
allocations remain retained. The
[final source checkpoint](../../tasks/build-optimization.md#final-source-checkpoint-reconciliation--3-december-2026)
subsequently completed default/explicit-KE portable and Windows cross rows after
bounded scheduling/capacity and Windows-only lint repairs. Both portable profiles
executed the 248 UI cases, including the first-attempt feedback controls.
Exact source/checker changes and qualified reuse are reconciled in that task;
this is working-tree source evidence, not native Windows or full-index execution.
Do not repeat unchanged expensive rows. Native Garde/handshake/verifier controls,
actual Show/package behavior, current metric/advisory admission and independent
human semantic approval keep their existing prerequisites and holds.

**Verified source publication — 3 December 2026.** The later WSL controls
supersede the earlier journal-dispatch and first-attempt source-only statuses:
59 journal/Linux controls exercise the final dispatcher, 98 additional shared
consumer controls pass, and both portable profiles execute the 248 UI cases.
The [journal publication entry](../../tasks/development-backlog.md#journal-source-publication-readiness--3-december-2026)
retains exact identities, first outcomes and the closed metric policy. Curate
these verified source changes with the runner/bootstrap fixes; keep the separate
native-acceptance adapter and derivative pins unpublished until their selected
behavioral controls complete. The new emergency-reporting plan and S3.3/Core
order are preserved; sample-notification feedback is not a production emergency
route or observed native display. The complete curated index has fresh source/format and 398 focused controls;
its UI Rust reuse is independently bound to identical role inputs. The failed
collector remains incomplete, and no renewed full-workspace/native run is claimed.

**Journal source intake — 4 December 2026.** The later
[S3.3 owning task](../../tasks/development-backlog.md#current-journal-source-and-roster-intake--4-december-2026)
records fresh current WSL compiler/vendor/source admission, six selected GNU/MSVC
graph commands, 87 platform and 225 fixture ordinary passes, 37 platform
doctests and the explicitly empty fixture doctest roster. The one ignored
worker and seven nested child observations retain their separate accounting.
The subsequent [workspace binding result](../../tasks/development-backlog.md#workspace-journal-binding-result--4-december-2026)
first admitted the actual 846-input product identity, 33 protected inputs and
87/37 roster. The subsequent
[direct installation-control result](../../tasks/development-backlog.md#direct-installation-control-result--4-december-2026)
closes both named guard controls with final format/Clippy, 89 ordinary and 37
doctest passes, a refreshed 89/37 binding and 54 passing receiving controls.
The [actual descriptor inventory review](../../tasks/development-backlog.md#journal-descriptor-inventory-result--4-december-2026)
then received 99 descriptors across 38 functions and accounted for seven omitted
constructors and generated/trait scope. Its
[getter/formatter control result](../../tasks/development-backlog.md#projectionformatter-control-result--4-december-2026)
now passes final format/Clippy, 91 ordinary tests, 37 doctests and 54 receiving
controls with a refreshed 91/37 binding. The independently reviewed
[coverage-only child](../../tasks/development-backlog.md#journal-line-coverage-result--4-december-2026)
now passes 91 ordinary tests and **391/398 executable journal lines (98.241206%)**
through the configured, freshly admitted lane. Original LLVM targets/profiles and
raw receipts are retained. The subsequent
[mutation execution](../../tasks/development-backlog.md#journal-mutation-execution-and-causal-admission-result--4-december-2026)
admits all 99 reviewed descriptors and passes a fresh 128-test baseline, but
qualification remains **incomplete**: four caught arithmetic-trap variants lack
the reader's admitted assertion cause, and two prospective equivalences survive.
No exclusion or passing score was applied. Next close the causal-admission gaps
and review the actual survivors before selecting a corrective campaign; then
bind the distinct legal-first compiler-contract role. Native, mutation and
complete product qualification remain open under their existing owners.

The subsequent [corrective-source checkpoint](../../tasks/development-backlog.md#journal-corrective-source-verification--4-december-2026)
now passes format/Clippy, **92 ordinary tests, 37 doctests and 260 Python controls**
with a genuine 847/35-input binding. It adds explicit no-unwind and private
mismatched-settlement assertions, rejects that settlement exclusion, and binds
only the schema getter review through a bounded snapshot reader. The final new
coverage/mutation run was refused before dispatch when its finite window lacked
remaining time. That current metric checkpoint is **incomplete**; preserve the
recorded source results and first failures when reconciling the remaining work.

The later [qualification-only attempt and source-capture repair](../../tasks/development-backlog.md#journal-final-metric-admission-result--4-december-2026)
measures **391/398 lines with 92 tests**, but stops before mutation on 15 missing
strict role inputs in the copied source. The five canonical input rosters now
enter the existing source hashes/bookends; actual copied-product/equivalence
admission and 196 shared Python controls pass. The other 64 focused Python
controls and unchanged Rust source checks have explicit evidence-reuse records.
Keep the failed 600-second attempt closed and **mutation qualification
incomplete**. Continue from the repaired capture boundary and remaining actual
mutation/compiler-role gates; preserve the separate native and product holds.

The [authentic journal compiler-contract checkpoint](../../tasks/development-backlog.md#journal-authentic-compiler-contract-checkpoint--4-december-2026)
now has a genuine 847/28-input binding and actual stable-core admission. Its
first job built the library, then stopped on a shared-result receiver mismatch;
the legal consumer and eleven intended diagnostics remain unexecuted. The
two-file adapter/receiver repair now passes **23 registry + 47 wrapper controls**
and independent source review, preserving complete namespace/resource/raw-output
custody. Both exhausted first-attempt allocations remain incomplete; no second
authentic compiler or mutation job is claimed. The ordinary trust issuer still
needs its existing OPEN-8/R-05 service/store/evidence/retrieval profile; do not
invent a grant or repeat unchanged native readiness to fill that supplier.

The later [corrected authentic compiler result](../../tasks/development-backlog.md#journal-authentic-compiler-contract-checkpoint--4-december-2026)
now executes the legal consumer and all eleven intended diagnostics, with
independent complete 14-command/raw/export readback. This closes that selected
GNU/debug compiler-contract gap; the original failed attempt remains retained.
The full-file mutation gate, native journal and positive Core/Engine integration
still need their own evidence. No release or signing authority follows.

The next corrected full metric job executed all 99 variants but still refused
qualification: 17 raw caught rows lacked a selected assertion witness. Its
baseline passed 92 ordinary plus 37 doctests and reached 391/398 lines; no score
was admitted. The subsequent [assertion-source continuation](../../tasks/development-backlog.md#journal-final-metric-admission-result--4-december-2026)
now qualifies the two test-only setup/no-unwind corrections through fresh graph,
format, Clippy, 92 ordinary/37 doctest and 260 receiving controls. The refreshed
847-input candidate retains all thresholds and the single exact schema-getter
equivalence. The final metric job then completes within that same
900-second continuation deadline: 391/398 lines and 72 assertion-backed kills,
26 compiler-unviable variants, one exact reviewed equivalence, zero timeouts or
unresolved survivors. Independent full export/input/cause readback passes.
Raw mutation score is 72/73 (98.630137%); adjusted score is 72/72 (100%).
This closes the selected generated-file metric checkpoint; omitted-function,
guard/Garde semantic and real storage/backend obligations remain separate. The compiler
role's earlier eleven diagnostics retain their original candidate, with relevant
unchanged-input reuse assessed separately. Native and integrated S3.3/Core
acceptance remain open; do not substitute this portable journal evidence.

The resulting twenty-path checkpoint passed the isolated exact-index secret
controls, retained-history and complete 2,608-file tree scan at tree
`056e77e734170f314269fc3ead1de9f24565c42b`. The earlier insufficient-time refusal
and 4 GiB detector-allocation failure remain recorded; the same-input 8 GiB
corrected execution passed without changing detection rules. David later
authorized normal signed commit and push. Final documentation changes require
their own exact-index security closeout before publication.

The subsequent [same-owner known-outcome persistence child](../../tasks/development-backlog.md#same-owner-known-outcome-persistence-retry--4-december-2026)
initially failed its metric gate with two unresolved survivors. The
[guard-specific correction](../../tasks/development-backlog.md#guard-specific-corrective-continuation--4-december-2026)
now supplies actual-method controls with real retained knowledge and explicitly
private bookkeeping faults. Current source/compiler checks and the full metric
gate pass: **439/447 lines**, 80 assertion-backed kills, 32 compiler-unviable
variants, two reviewed equivalent misses and zero unresolved survivors. Raw
score is 80/82; adjusted score is 80/80. The current source candidate includes
that useful persistence-only retry. The same continuation fixes QA-T01's
dependency-test rejection oracles, with an observed before-fix failure and 45
passing controls; no dependency policy changes. Continue production suppliers,
unknown-effect reconciliation and reporting under their existing prerequisites.
Native journal and positive Core/Engine integration retain their holds.

The [independent retry audit and combined-history control](../../tasks/development-backlog.md#journal-retry-independent-audit-and-history-control--4-december-2026)
close the supplied QA-T01/QA-T02 follow-up and add the missing later-operation
retry case. The frozen `d62bc0d` audit found no introduced production defect;
the added test passes in the 100-case debug and release platform selections.
Historical metric/compiler receipts retain their original candidate, while
production suppliers, unknown-outcome recovery and native qualification remain
the continuation. No proof deferral, execution hold or acceptance gate changes.

### Qualification coordination and evidence reuse — 30 November 2026

Apply the existing [execution-efficiency contract](../../.agents/skills/testing/CONTRACT.md#execution-efficiency)
to [current Engine and Core work](#current-v1-continuation)
and [S1.3 Core continuation](../../tasks/s1.3-source-selection-readiness.md).
This is an execution-order clarification within the existing ready/held work,
not a new acceptance gate or a change to the phase order.

1. **Coordinate before freezing.** The qualification owner identifies the actual
   recipe-bound source, helpers, tests, generated inputs, configuration, graph,
   tools, fixtures and environment. In the existing task, agree one finite
   coordination time/attempt budget with affected writers, their ownership and
   the intended snapshot. Integrate ready, relevant coherent changes before
   freezing; serialize overlapping writes and protect the admitted candidate
   and evidence outputs while it runs. At the agreed stop, freeze an eligible
   coherent candidate or record the concrete blocker and next permitted action;
   defer unfinished overlapping work to a successor. Do not wait indefinitely
   for unrelated tasks or restart the coordination budget on handoff. Independent
   work outside the actual bound inputs can continue under its own gates.
2. **Execute cheap applicable controls first.** Before costly packet capture,
   inventory generation, cross-linking or campaign admission, check actual
   prerequisites (including resource placement, tool/target/feature identity,
   test discovery and fixture availability). Run the relevant configured portable
   tests and representative healthy/faulty fixture and compiler controls on the
   development candidate at their permissible checkpoint; record actual results,
   not merely test names or a successful build. Ordinary portable fixtures must
   not require a developer's private absolute path; preserve synthetic-reader
   controls and separately admit the real integration packet where required.
   A failed or unavailable prerequisite remains incomplete; diagnose or resume
   only on a relevant change. Apply signed-tip, packet, native or other specific
   admission conditions to the recipes that require them; neither impose them on
   unrelated portable development checks nor bypass them for a dependent gate.
3. **Qualify the frozen candidate and reuse evidence precisely.** Keep the
   declared full checkpoints and their required fresh runs. Record the exact
   bound identities, current prerequisites and reasons for any unaffected
   evidence reuse in the existing task. A new commit outside the bound inputs
   is not by itself a reason to repeat a campaign, but a changed bound input
   (including generated bytes, fixtures, relevant documentation, helpers,
   configuration or tool/environment identity) invalidates the affected
   candidate-specific claim until configured readmission and required
   requalification. Unknown impact or absent identity is an open gap, not
   reuse. Preserve the original receipt and failures; reconcile any concurrent
   change before claiming current applicability. Do not narrow configured
   binding sets merely to gain reuse; change a recipe only through its existing
   reviewed owner and contract.

Keep required RED/GREEN and independent expectations, regression selection,
90% security-primitive line coverage, 95% critical-file mutation, equivalent
review, all required security/native/package/release evidence, current
physical-reference and other execution holds, and the post-V1 proof deferral.
Do not move, waive or relabel a failing gate to improve throughput. No product
behavior, acceptance status or existing receipt changes through this amendment.
Once the declared bounded exit is satisfied, advance the next ready slice.

### Resume in dependency order — 23 November 2026

Use this sequence for current activation. The dated checkpoints below retain
their original candidates. The table routes existing requirements and does not
schedule execution while a hold applies. The 27 November owner clarification
separates independent source work from held physical-reference qualification;
earlier “next reference” directions in dated receipts do not restart that hold.

| Order and owner | Entry and allowed parallel work | Discriminating exit |
| --- | --- | --- |
| **Completed lab timing pair — S2.1/W11-W01, Engine and Windows platform** | The [rebuilt native pair](../../tasks/engine-transport-pilot.md#replay-the-rebuilt-authenticated-timing-pair) binds the admitted facade, peer and controller to the same-session loader and held-file parser. The two authenticated exchanges and their trust and resource retirement passed in the offline guest. | The retained candidate establishes relative order at application capture points. The report preserves unavailable measurement and zero sample eligibility. |
| **Implemented source child — S2.1/W11-W01 receiving handoff** | The [consume-once admission handoff for original joined protected receipts](../../tasks/engine-transport-pilot.md#consume-once-admission-handoff-for-original-joined-protected-receipts--27-november-2026) passed the selected GNU/MSVC development checks. The handoff preserves original receipt custody and refuses unavailable or withdrawn mapping before report projection. Production eligibility remains unavailable. | Follow the [current V1 continuation](#current-v1-continuation). In the [historical qualification record](../../tasks/engine-transport-pilot.md#current-receiving-qualification-continuation--28-november-2026), the [complete stock19 checkpoint](../../tasks/engine-transport-pilot.md#complete-current-stock19-capture--29-november-2026) passed on `d1981b3` with independent readback and actual resource retirement. The staged-index stock19 and changed-input admission passed for the `0ca3e11e` candidate. Its receiving coverage passed 93/94 executable lines. The [bounded receiving mutation result](../../tasks/engine-transport-pilot.md#bounded-receiving-mutation-result--29-november-2026) caught 8/8 viable mutants from 15 pinned descriptors, closing that file's 95% gate for the recorded candidate and helper snapshot. The [current process-admission result](../../tasks/engine-transport-pilot.md#current-process-admission-per-file-result--29-november-2026) passed 41/42 lines and caught its one viable mutant from three pinned descriptors on the same source map; its constructor, atomic ordering and native provider lifetime remain open as separate checks. Earlier registration/captures remain historical; CI-EF-01's fixture repair passed selected local explicit-feature compiler/Clippy and authentication controls; the complete hosted successor passed on `5411d8c`. The [current handoff per-file result](../../tasks/engine-transport-pilot.md#current-handoff-per-file-result--29-november-2026) passed 88/92 lines and caught 11/11 viable mutants from 18 pinned descriptors on that same source map; ungenerated and native behavior remain separate. The [current request result](../../tasks/engine-transport-pilot.md#current-request-per-file-result--29-november-2026) passed 48/50 lines and caught 3/3 viable mutants from six descriptors on that same candidate. The [current preview-target result](../../tasks/engine-transport-pilot.md#current-preview-target-per-file-result--29-november-2026) independently separates 40/43 production lines from 35/35 inline test lines and passed both line and independently classified mutation gates with 11/11 viable catches from 18 descriptors; the compiler-unviable Display replacement provides no runtime-format assertion. The [current association-custody result](../../tasks/engine-transport-pilot.md#current-association-custody-per-file-result--30-november-2026) passed its conservative 148/155 production coverage accounting and caught 35/35 viable mutants from 50 descriptors. The same section retains the incomplete full 15-file coverage checkpoint: all 695 ordinary tests passed, but recovery 804/904 (88.938%) refused the 90% gate. Its source/test partition and uncovered probe/cleanup paths are independently reconciled; the [combined test-hardening checks](../../tasks/engine-transport-pilot.md#combined-test-hardening-development-entry--30-november-2026) subsequently passed selected Engine default 318 ordinary/90 doctests and KE 698 ordinary/91 doctests, with fresh independent source/evidence review. The [current clean stock19 and metric readmission](../../tasks/engine-transport-pilot.md#current-clean-stock19-and-metric-readmission--30-november-2026) passed the full 19-lane capture on `5665967`, with the same 840-input `40fcde7d` product map, independent physical readback and actual resource retirement. The public readers now bind its exact 698/91 KE and 318/90 default rosters; focused source and actual-reader controls passed. The complete configured 15-owner GNU coverage checkpoint then passed all 698 ordinary cases and all per-file 90% gates; recovery reached 824/904 (91.150442%) with its denominator unchanged. The [current GNU KE inventory and bounded admission](../../tasks/engine-transport-pilot.md#current-gnu-ke-inventory-and-bounded-mutation-admission--30-november-2026) freshly lists and reviews all 1,339 descriptors across 15 files. Focused controls admit bounded KE cohorts and refuse all 1,339 under the unchanged 512-cohort cap; source-policy campaigns remain held. The [first recovery cohort](../../tasks/engine-transport-pilot.md#recovery-mutation-attempt-stopped-incomplete--30-november-2026) exhausted its original deadline with 90 completed variants and 53 without completed outcomes; no score is awarded. Independent classification confirmed the partial outcomes. The [matching-writer control](../../tasks/engine-transport-pilot.md#matching-writer-plan-guard-regression-control--30-november-2026) passed focused compiler/Clippy, 699 ordinary cases, 91 doctests and exact-survivor sensitivity. The changed `ddddb08d` source and 699-case roster were re-admitted through physical stock19 and both public readers. The complete configured DDDD coverage checkpoint then passed all 15 per-file 90% gates; recovery retained its 904-line denominator and reached 824 covered lines. The fresh DDDD listing and independent raw readback found 1,339 descriptors across all 15 files, with no baseline or mutant execution; the unchanged production sources and descriptor bindings permit the prior function map only as a review aid. The selected request cohort has since completed under separate temporary admission, as recorded below. Other cohorts require their own guard reconciliation and admission. Do not repeat the exhausted recovery cohort unchanged. The other registered GNU mutation owners, native Windows qualification, original mapping and positive Core admission remain open. The direct placeholder-boundary and literal Display controls are integrated in that development candidate; the recorded old scores retain their original `0ca3e11e` identities and do not qualify its changed test bytes. |
| **Implemented and development-checked source children — P2 TA-W03/04/06 Roughtime** | The [controlled three-traversal round](../../tasks/time-assurance-integration.md#312-rfc-m02-controlled-three-traversal-measurement) requires all nine replies from one fixed three-operator selection. The [shared binding](../../tasks/time-assurance-integration.md#314-rfc-w01-controlled-tcp-connect-and-shared-retry-floor) guards actual UDP and TCP effects across aliases. The [bound UDP recovery invocation](../../tasks/time-assurance-integration.md#316-rfc-w01-bound-recovery-and-retained-conflict) carries retry debt through both rounds and bars final date reset while a signed conflict stands. The [controlled fallback](../../tasks/time-assurance-integration.md#317-rfc-w01-controlled-udp-to-tcp-fallback-and-fresh-chain) reuses that debt and the original cutoff, starting a fresh chain on a selected TCP route after UDP silence. The [scheduled fallback admission](../../tasks/time-assurance-integration.md#318-rfc-w01-schedule-controlled-fallback-at-the-original-retry-floor) waits under that same floor and cutoff and wakes on acknowledged withdrawal. The [controlled worker handoff](../../tasks/time-assurance-integration.md#319-ta-w06-scheduled-tcp-connect-with-shared-worker-custody) dispatches through the shared DNS/TCP lane and retains retry custody through join. The [transport-qualified binding](../../tasks/time-assurance-integration.md#320-ta-w06-bind-retry-admission-to-the-selected-transport) checks both the address and transport before either adapter can act. The [controlled randomized selector](../../tasks/time-assurance-integration.md#321-ta-w06-select-one-retry-ready-independent-roughtime-round) chooses one feasible independent trio and retains that order and the original retry bindings through fallback. The same checkpoint separates Appendix B signature rejection and authenticated disagreement from healthy loopback agreement. The [historical conflict receiver](../../tasks/time-assurance-integration.md#322-ta-w04-reconstruct-the-retained-signed-conflict) rechecks the exact selected roots, frames, nonce links and first witness after retirement. The [audit controls](../../tasks/time-assurance-integration.md#323-ta-w06-independently-check-emitted-padding-and-reserved-tcp-withdrawal) check actual emitted padding and independent Stop paths before TCP dispatch. The [hostile-input checkpoint](../../tasks/time-assurance-integration.md#324-ta-w03-hostile-wire-and-keyed-verifier-coverage) adds generated wire cases, keyed verifier refusals and an isolated wire-only libFuzzer run. The [second-audit controls](../../tasks/time-assurance-integration.md#325-ta-w030406-second-audit-regression-controls) exercise the exact date-admission cutoff, deep signed Merkle proofs, actual UDP/TCP framing, TCP request padding and the retained retry count after Stop. | Carry [the retry contract](time-assurance-integration.md#842-acquisition-retries-and-the-complete-measurement) through production integration and restart. The [guarded Engine Roughtime GNU line lane](../../tasks/time-assurance-integration.md#326-ta-w030406-exact-engine-roughtime-line-coverage) met all ten per-file gates for the selected cohort. The [historical ten-file inventory](../../tasks/time-assurance-integration.md#327-ta-w030406-engine-roughtime-mutation-inventory) lists 601 descriptors for its recorded candidate. The [generation-gap controls](../../tasks/time-assurance-integration.md#328-ta-w030406-controls-for-gaps-in-the-generated-inventory) and [public cardinality follow-up](../../tasks/time-assurance-integration.md#329-ta-w06-public-roster-cardinality-controls) close their targeted gaps. The [partial TCP checkpoint](../../tasks/time-assurance-integration.md#330-ta-w06-partial-tcp-request-writes-and-retirement) passed its 90 selected GNU cases and all ten line gates for that candidate. The [private request-encoder controls](../../tasks/time-assurance-integration.md#333-ta-w03-private-request-encoder-command-and-result-controls) exercise the planned command and result checks and the Linux runtime's isolation and stop paths. The [exact unmodified GNU rehearsal](../../tasks/time-assurance-integration.md#334-ta-w03-exact-unmodified-request-encoder-rehearsal) passed all 90 selected cases with its original Build and Test vectors. The [request-encoder per-file result](../../tasks/time-assurance-integration.md#335-ta-w03-request-encoder-per-file-mutation-result) passed the 95% gate with five of five viable variants caught and three compiler-unviable variants. The fresh GNU mutation baseline passed all 90 selected cases. At that checkpoint, the other nine critical files still required per-file mutation evidence. The [conflict proof rehearsal](../../tasks/time-assurance-integration.md#336-ta-w04-conflict-proof-baseline-and-campaign-boundary) passed its eight focused GNU cases and bound its 26-descriptor file. The first campaign [stopped at graph input admission after the host linker update](../../tasks/time-assurance-integration.md#337-ta-w04-campaign-preflight-refusal-after-the-host-linker-update). The updated linker passed the P0 controls. Both affected dependency profiles passed and, at that checkpoint, the line and listing policies bound the refreshed product. The [renewed GNU metrics and proof rehearsal](../../tasks/time-assurance-integration.md#338-ta-w030406-renewed-gnu-metrics-and-proof-cohort-after-linker-refresh) passed 90 instrumented cases, all ten line gates and the eight uninstrumented proof cases. The listing reproduced all 601 descriptors. The [historical conflict-proof per-file result](../../tasks/time-assurance-integration.md#339-ta-w04-conflict-proof-per-file-mutation-result) met the 95% gate with all 22 viable variants caught and four compiler-unviable. Its fresh campaign baseline passed all eight cases. The [public reconstruction refusal](../../tasks/time-assurance-integration.md#340-ta-w04-public-conflict-reconstruction-refusal) checks the exact first witness on genuine authenticated receipts. Carry forward both earlier mutation results at their original candidate identities and bind the current per-file campaigns to the updated tests. Carry the controlled disclosure into the authorized production DATA-18 recipient when its identity, disclosure and custody contracts are ready. Bind live catalogue, key, policy, clock-frame and scale issuers to the controlled selection and qualify the live work budget. Qualify conflict resolution and [the selected coarse-recovery contract](time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026): complete Roughtime evidence, broker outcome/new generation and ordinary strict NTS with original ancestry. The [OPEN-8 offline matrix](../../tasks/s0.1-crypto-feasibility.md#open-8-certificate-interval-and-revocation-fixtures) supplies fresh laboratory certificates and CRLs for TA-W07. Its candidate/ambient split and exact image/controller requirements retain their scope for the separately selected isolated profile. Direct recovery instead requires its own admitted coarse effect and ordinary Windows PKI observations; no current native hold or spent budget is lifted. Per-file metrics, native Windows, TA-W06 trust/transport and interoperability prerequisites remain. |
| **HELD/BLOCKED — physical reference and positive mapping qualification, S2.1/W11-W01** | The [finite disposition and current routing](../../tasks/windows11-integration.md#v1-reference-routing-and-documentation-reconciliation--27-november-2026) identify no admitted reference/evidence route. Resume only for changed concrete reference/access/calibration/route evidence or an explicit owner decision changing the approach. Do not ask for a recurring device inventory, procurement or general hardware research. Independent service, package and UI source work continues under its own gates. | The [bench trial](../../tasks/windows11-integration.md#w11-w01-application-timing-reference-trial--20-november-2026) still needs traceable UTC, original-event pairing, finite placement/residual/drift bounds and full-span validity. Actual mapping/withdrawal and independent date/era/scale issuers must be qualified before positive production admission. Unavailability is not a pass. |
| **First admitted sample — S2.1/S2.2 with S1.2/S1.4** | Join ordinary authenticated KE/UDP and original receipt custody with the qualified mapping, date/scale and quality/reference-time inputs. Use the existing [Engine receiving owner and Core handoff](../../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026). Finish reached Core and Engine gates on the combined candidate. | A current exchange enters checked history once. Unmapped, stale, foreign, duplicate, crossing-span and excessive-error exchanges leave history and freshness unchanged. Insufficient agreement stays below Tracking and no clock write occurs. Direct address progress, KoD and exceptional-recovery gates retain their own exits. |
| **Secured service status — P3 and S-2** | Independent source preparation can proceed with the admitted service adapters and W11-W05/W11-W10 fixture. Bind exact roles and create protections before exposure. Qualify minimum authenticated management admission before functional IPC, then full handlers, mandatory state and simulated integration. Restore D2 freshness, connection and generation rules before connecting live status, including read-only. | Intended peers complete ready/stop and read status. Foreign identity, stale generations, failed state commit and retained native work cannot produce a false success. S-2 joins real admitted acquisition, secured status and ordinary-user read-only UI. |
| **Real clock control — P4** | Require the reached P3/S0 evidence, independent reference and finite owned-lab card. Join current ownership, durable reservation, checked budgets and recoverable handover before the first product-backed write. Keep measurement admission independent of actuation. | Observe actual delivered correction and cleanup with current authorization. Crash, lost acknowledgement, competing ownership or invalidation cannot repeat a step, restore spent authority or publish a current synthetic effect. |
| **Finished UI and complete package — P5/P6** | Source/metadata work and qualified lab mechanics can overlap. Restore D1–D3 at their canonical triggers and bind live UI journeys to their actual receivers. W11-W10/W11-W05 establish supported provisioning, final roles and protections before exposure, including pre-v3 admission on every startup path. | Reach ordinary-user status, accessibility and recovery controls plus complete direct MSIX install/repair/update/Reset/removal. Later owner-selected signer/trust and controlled delivery bind the exact built, signed, downloaded and installed artifacts. Recheck actual per-role mitigation and lifecycle on the final profile. |
| **Integrated V1 acceptance — P7** | Freeze the exact complete candidate and compare all applicable phase, CHECK/AC, native/platform, security, metric, operational, WinGet and V1 RGT-C01 evidence. Roughtime's P2 work stays with the existing time-assurance owners; post-V1 reserve/replacement work retains its separate gates. Reuse earlier evidence within its matching scope. | The actual healthy and refused journeys establish the supported behavior on the delivered artifact. Fresh CHECK-24 review and David's exact-candidate approval precede public release. |

The ten-file, 90-case and 601-descriptor results in the P2 row above retain
their original candidate identities; they do not describe the subsequent
eleven-owner candidate. The later [controlled DATA-18 disclosure slice](../../tasks/time-assurance-integration.md#341-ta-w020408-controlled-data-18-disclosure-boundary)
connects the retained conflict proof to one bounded, revocable in-memory
handoff. It is development evidence, not a production user, IPC or export
authorization. The [eleven-owner metrics reconciliation](../../tasks/time-assurance-integration.md#342-data-18-metrics-role-reconciliation)
binds the planned role and its reader controls to this candidate; complete
test discovery, current coverage and mutation work remain open under their
own preflight and campaign gates. The DATA-18 direction in the table continues
with the actual authorized product recipient and persistence/clearance owners.

The [DDDD request requalification](../../tasks/engine-transport-pilot.md#dddd-request-mutation-requalification--30-november-2026)
completed the selected GNU request file with 49/50 executable lines and
3/3 generated viable variants caught. Three variants were compiler-unviable.
The [DDDD process admission requalification](../../tasks/engine-transport-pilot.md#dddd-process-admission-requalification--30-november-2026)
completed with 41/42 lines and 1/1 generated viable variant caught. Both
receipts retain their original product map. The [Diagnostics route repair](../../tasks/slint-gui-handoff.md#restore-the-diagnostics-overview-on-contextual-entry--30-november-2026)
and the [process contention control](../../tasks/engine-transport-pilot.md#exercise-competing-process-claims--30-november-2026)
change the bound bytes. The [clean successor stock19 capture](../../tasks/engine-transport-pilot.md#capture-clean-stock19-for-the-process-contention-successor--30-november-2026)
passed on `88e8590`, including independent product and roster readback.
The [current readers and KE line checkpoint](../../tasks/engine-transport-pilot.md#readmit-the-clean-stock19-packet-in-both-engine-profiles--30-november-2026)
admitted the exact physical packet and passed all 15 selected GNU KE file
gates and the five default source-policy line gates. The
[signed-tip KE listing](../../tasks/engine-transport-pilot.md#current-signed-tip-ke-enumeration--30-november-2026)
now binds 1,339 descriptors across the 15 GNU owners, with no baseline,
mutant score or campaign admission. Review generated-invisible guards and
admit one bounded file cohort before claiming further mutation credit. The
exhausted recovery run stays incomplete. The physical reference re-entry
and positive Core gate above apply.

The [signed-tip process-admission cohort](../../tasks/engine-transport-pilot.md#signed-tip-process-admission-mutation-cohort--30-november-2026)
then passed its selected GNU file gate on the `40b4fbc` source: one of one
viable generated mutants was caught and two were compiler-unviable. Its
private campaign policy is not the published closed policy. The other KE
files, generated-invisible guards, native Windows and positive Core
admission retain their separate requirements.
The [signed-tip request cohort](../../tasks/engine-transport-pilot.md#signed-tip-request-mutation-cohort--30-november-2026)
then passed its selected GNU file gate on the unchanged request inputs:
three of three viable generated mutants were caught and three were
compiler-unviable. Its private campaign policy remains unpublished; the
remaining per-file and native obligations still apply.
The [signed-tip receiving cohort](../../tasks/engine-transport-pilot.md#signed-tip-receiving-mutation-cohort--30-november-2026)
then passed its selected GNU file gate: eight of eight viable generated
mutants were caught and seven were compiler-unviable. Its ungenerated
guards, other per-file gates, native Windows and positive Core admission
remain open.
The [signed-tip handoff cohort](../../tasks/engine-transport-pilot.md#signed-tip-handoff-mutation-cohort--30-november-2026)
then passed its selected GNU file gate on the unchanged handoff source:
eleven of eleven viable generated mutants were caught and seven were
compiler-unviable. Its private policy was not published. Individual currentness
and final commit checkpoints, entropy/sealer failure, byte wiping, other file
gates, native Windows and positive Core admission retain their own evidence.
The [signed-tip preview-target cohort](../../tasks/engine-transport-pilot.md#signed-tip-preview-target-mutation-cohort--30-november-2026)
then caught eleven of eleven viable generated variants from 18 descriptors
on the selected GNU file; seven were compiler-unviable. Its private policy
was not published. Garde expansion, individual scope/flow operands, TLS name
conversion, the other file gates and native/Core qualification remain open.

The [TA-W07 revocation refusal source slice](../../tasks/time-assurance-integration.md#344-ta-w07-distinguish-unavailable-certificate-revocation-status)
preserves a distinct Engine cause when Windows SSL policy cannot verify
revocation. The [receiving report projection](../../tasks/time-assurance-integration.md#351-ta-w07-carry-the-original-handshake-refusal-to-the-receiving-report)
carries the original typed refusal through Preview and the protected probe.
The [successor point observer](../../tasks/time-assurance-integration.md#345-ta-w07-prepare-the-typed-open-8-point-observer)
checks the distinct outcome offline and keeps the final collector bound to
the next exact image and its length. The native trial still needs the
cross-link, a cold guest and candidate-versus-ambient clock observations.
Whole-interval validation and the same-connection NTS receiving handoff
remain open. The [current OPEN-8 source binding](../../tasks/time-assurance-integration.md#353-ta-w07-rebind-the-open-8-overlay-after-the-authentication-bracket-change)
includes the original authentication bracket and the explicit fixture type.
The [Roughtime verification policies](../../tasks/time-assurance-integration.md#352-rebind-roughtime-verification-after-the-authentication-bracket-change)
also bind the current product map. The [earlier bounded cross-link](../../tasks/time-assurance-integration.md#349-ta-w07-bounded-cross-link-on-the-admitted-ext4-volume)
reached Cargo on the C:-backed ext4 work volume and timed out. Reentry needs
an admitted build placement with the same resource reserves. The [private
tmpfs and output-retention controls](../../tasks/time-assurance-integration.md#350-ta-w07-preserve-timeout-evidence-and-check-the-private-tmpfs-route)
exercise a candidate route and durable timeout output. Full-run memory
admission and build time remain open. The separate GNU sanitizer tool
preparation supplies installed inputs for future [OD-22](../nevrotick-owner-decisions.md#26-od-22--sanitizer-qualification-cadence)
module checkpoints.

The [guarded ArtworkLab readback](../../tasks/windows11-integration.md#check-archived-artworklab-ui-resources-against-the-guarded-link-receipt)
checks UI resources from the archived image against the original link
receipt. Its [common build-source check](../../tasks/windows11-integration.md#reconcile-guarded-artworklab-build-sources-at-archive-readback)
also joins the original UI and service build pins. The reader now [requires
the original complete UI source map](../../tasks/windows11-integration.md#require-the-complete-guarded-artworklab-ui-source-map)
before comparing shared inputs. The retained unsigned fixture passed. The
actual product package, signing and installed lifecycle retain their P6–P7 exits.
The [fresh guarded UI and service inputs](../../tasks/windows11-integration.md#artworklab-dependency-target-preparation--30-november-2026)
join the current lab roles and manifest projection at their original source
identity. The same task records portable checks for the pinned PRI pair
receiver and recovery of the original indexing configuration and 53-input
manifest. Native PRI generation requires a confirmed owned offline guest
and a Detailed dump bound to the emitted PRI.

The [owner's USB GNSS observation](../../tasks/windows11-integration.md#observe-the-owners-usb-gnss-time-source)
identified a concrete reference candidate. The user-provided NEO-M9N
supplied 600 accepted NMEA time rows at 10 Hz through COM10. The retained
Windows read comparison establishes serial feasibility. Independently
bounded timing transfer, UTC validity and original packet pairing remain
open; PPS is currently unused.

The [joined DNS adoption controls](../../tasks/engine-transport-pilot.md#refuse-a-joined-windows-dns-answer-after-source-replacement)
exercise W11-W03/S2.2 in parallel. The Windows loopback answer can reach a
successor. Replacing the source after the resolver joins leaves the original
membership selected and sends no successor packet. Ordinary WinDNS callback
routing and cancel retirement still need a controlled resolver that receives
the query in the admitted native lab.

The [plain managed receive continuation](../../tasks/engine-transport-pilot.md#diagnose-loss-of-a-selected-managed-reply-on-release--26-november-2026)
retains a single charged reply during policy-lock contention. GNU ordinary
and optimized Engine passed with real loopback controls for release,
Stop, invalidation, the original cutoff and a second packet left queued on the
same socket. The configured GNU EP1 archive replay passed 673 cases per mode
within the existing test limit. The preceding Engine-source checkpoint passed
cross-compilation and linking under both MSVC profiles. Native Windows and
per-file qualification remain open, alongside the independent timing reference
and other production admission prerequisites.
The [configured round contention control](../../tasks/engine-transport-pilot.md#exercise-final-policy-contention-through-the-configured-address-round)
now observes a real RATE through that direct driver. Timely release
commits the original receive once. Holding the guard through expiry
preserves the original debit and records one rejection with no successor
query. The isolated synchronous-receive control failed the new assertion.
The [local path observation handoff](../../tasks/engine-transport-pilot.md#bind-an-engine-local-path-decision-to-its-observation-owner)
identifies the exact candidate identity already available to the managed
sender and the missing current route observation owner. The fixture can
exercise the portable sender contract while the platform issuer is
qualified. This remains independent from first Core sample admission.
The [configured round bind fallback](../../tasks/engine-transport-pilot.md#continue-a-configured-round-after-its-local-address-fails-to-bind)
now retains an unavailable local address and advances to an admitted
successor with no peer debit for the refused candidate. The controlled
bind result reached a real loopback reply, and the Stop and occupied-bind
neighbors issued no successor query.

The [pinned bench comparison](../../tasks/windows11-integration.md#bind-the-two-timing-legs-to-the-original-bench-records)
checks both held-out legs and their original wire and residual record
digests within the declared QPC validity. The [paired wire order check](../../tasks/windows11-integration.md#refuse-a-paired-wire-interval-with-impossible-chronology)
refuses pairs that admit no transmit-before-receive order. Its replay used
the original Windows application bytes with synthetic reference values. The wired
reference and its admitted calibration and pairing remain required.
The [protected capture span](../../tasks/engine-transport-pilot.md#require-an-ordered-native-capture-span-before-exporting-protected-timing)
checks the original QPC brackets and frequency on each joined receipt
before timing export. The [joined managed power observation](../../tasks/engine-transport-pilot.md#retain-delivered-power-invalidation-through-the-original-managed-join)
retains event delivery through the original binding's serialized retirement
beside the original transport facts. Production mapping still needs the
independent reference, coverage of physical transitions and a validity issuer.
The [current protected timing facade build](../../tasks/engine-transport-pilot.md#rebuild-the-current-protected-timing-facade)
links the ordered-capture and power-observation changes. The
[rebuilt exact pair](../../tasks/engine-transport-pilot.md#bind-and-load-the-rebuilt-timing-pair-in-the-owned-offline-guest)
passed both standalone peer profiles, independent artifact readback,
and the certificate-free loader and held-file parser in the same
Windows guest. The [authenticated replay](../../tasks/engine-transport-pilot.md#replay-the-rebuilt-authenticated-timing-pair)
captured both exchanges and verified guest trust restoration. It supplies
the rebuilt pair's original application brackets for the bench reader.
The [paired QPC span guard](../../tasks/windows11-integration.md#bind-the-paired-qpc-span-to-the-original-exchange)
now refuses a timing span wholly outside the selected exchange. The
retained replay used synthetic reference inputs. Independent calibration
and the read-side validity issuer remain the next reference prerequisites.
The [joined observation guard](../../tasks/engine-transport-pilot.md#require-available-joined-observations-for-the-relative-timing-export)
requires the original power and process-presentation observations before
publishing timing rows. Five exact Windows component tests passed on the
same source as the rebuilt facade. The [matched authenticated pair](../../tasks/engine-transport-pilot.md#replay-protected-timing-with-the-joined-observation-guard)
passed on these inputs with guest trust restored. The independent
reference and production sample admission remain open.
The [managed adjustment guard](../../tasks/engine-transport-pilot.md#retain-the-original-adjustment-reads-through-the-managed-join)
adds raw opening and closing reads to the same worker lifetime. Six
native component selectors passed, including both query-failure edges.
The [field-specific joined controls](../../tasks/engine-transport-pilot.md#refuse-each-changed-adjustment-field-on-the-joined-report)
now exercise equal settings and a separate successful change to each
field. The current native component cohort passed seven selected tests.
The [field-specific native replay](../../tasks/engine-transport-pilot.md#replay-the-field-specific-timing-exporter-in-windows)
passed the same-session loader, parser and real authenticated exchange.
The six-row healthy export and guest restoration apply to the exact
component candidate. The [directed authenticated refusal](../../tasks/engine-transport-pilot.md#verify-the-authenticated-adjustment-refusal-emits-no-timing-rows)
preserved both authentic receipts and emitted zero timing rows after
the injected closing read. The next reference work still requires an
independent calibrated physical path and a read-side validity issuer.
The bench reader [replayed the retained spans](../../tasks/windows11-integration.md#rebind-the-reference-trial-to-the-guarded-timing-replay)
with synthetic inputs. The [wire-span controls](../../tasks/windows11-integration.md#check-that-a-paired-span-can-contain-the-original-wire-events)
now also refuse claimed spans wholly outside the wire interval bounded
by the original send and receive captures. Production admission still
needs the physical reference and the read-side validity issuer.
The [protected socket bind check](../../tasks/engine-transport-pilot.md#verify-the-original-local-bind-before-protected-socket-registration)
now verifies the exact requested local address before registration. Both
loopback families passed on Windows. The wired interface still needs its
own calibration and route admission.
The [broker presentation withdrawal](../../tasks/windows11-integration.md#withdraw-the-broker-revision-when-leap-presentation-becomes-unavailable)
keeps an unavailable query in the historical sample and withdraws the
old live revision. This supplies the broker-side guard under TQ-07 while
the independently qualified mapping and actual Core receiver remain open.
The [terminal broker read fence](../../tasks/windows11-integration.md#close-the-broker-revision-at-a-terminal-read-edge)
retires that invocation's mailbox before publishing a Stop, deadline or
owner-clock refusal. The portable controls preserve the original history
and cover a time-change notice arriving before terminal withdrawal.
The [terminal line and replay checkpoint](../../tasks/windows11-integration.md#measure-the-terminal-reader-and-bind-its-mutation-assertion)
reaches the mailbox close in GNU line instrumentation and attributes the
single replayed close-removal variant to the terminal revision assertion.
The [broker clock metric checkpoint](../../tasks/windows11-integration.md#measure-the-broker-clock-files-independently--25-november-2026)
passes both GNU implementation line gates, preserves the complete generated
inventories and records compiler refusals for all ten MSVC-only overlays.
Full-file replay and Windows-only line evidence remain open.
The [original Windows pending-write controls](../../tasks/windows11-integration.md#observe-cancellation-and-terminal-collection-on-the-original-windows-write)
passed healthy completion and terminal cancellation after scripted
revision withdrawal. The adjacent full-write control delivered the exact
bytes and withheld current confirmation. Installed peer admission and
per-file metric qualification remain open.
The [first-read prefill checkpoint](../../tasks/windows11-integration.md#recheck-the-first-read-after-backpressure-prefill)
now checks the original Stop and cutoff at read submission after the
marker settles. Portable controls cover refusal and continued collection
of already submitted reads. The offline Windows run observed the exact
marker, an idle server read at cutoff, and original Stop and cleanup.
The [marker submission follow-up](../../tasks/windows11-integration.md#recheck-the-original-connection-before-the-prefill-marker)
adds the original connection guard around retained-peer observation at
the marker's native write boundary. Both GNU modes and MSVC-target
Clippy passed. The exact Windows marker-refusal, post-prefill read
and backpressure selectors passed on the linked source.
The [joined measurement projection](../../tasks/engine-transport-pilot.md#calculate-each-original-joined-ordinary-receipt)
now checks conditional nominal arithmetic for both original ordinary
receipts through the actual Engine join. The Windows facade still supplies
no measurement declaration and production Core admission remains open.
The [successor refusal controls](../../tasks/engine-transport-pilot.md#retain-a-valid-first-measurement-after-a-refused-successor)
also check that authenticated DENY or an equal-valued configuration
replacement preserves the first receipt's nominal result without
publishing a measurement for the terminal outcome.

The [native local DNS route](../../tasks/engine-transport-pilot.md#run-the-native-local-dns-result-through-engine-adoption--24-november-2026)
now exercises actual Engine membership adoption and the excluded-port
refusal in the offline Windows guest. Ordinary Answer routing and live
callback cancellation remain open under W11-W03.

The [retained service-peer readback](../../tasks/windows11-integration.md#observe-both-component-names-on-the-original-service-peer)
now joins the bounded executable and package names on the original peer
for the W11-W05/S3.1 source path. The
[supervised exchange](../../tasks/windows11-integration.md#retain-the-supervisor-primary-token-through-the-first-exchange)
uses the shared token continuity check at the actual write and reply
acceptance. The signed installed role, effective protections and current
authenticated management journey remain required.

Keep the [S0.6/W11 service and direct-package handoff](../../tasks/windows11-integration.md#service-provisioning-and-direct-msix-order--23-november-2026)
independent of later production signer selection. The [pre-start ordinary-user
selector](../../tasks/windows11-integration.md#bind-the-pre-start-ordinary-user-selector-to-its-actor--23-november-2026)
now rejects a matching administrator token before launch. The signed installed
window still needs an independently admitted ordinary account in that route.
The [provisioning access selector](../../tasks/windows11-integration.md#retain-both-original-scm-status-handles-through-pre-start-access)
keeps both original status handles through the full access sequence, final
observations and retirement. The [paired SCM observation](../../tasks/windows11-integration.md#hold-both-original-scm-status-objects-through-pre-start-observation)
now uses the same handle owner before publishing its two rows. Its scripted
histories passed and its Windows test image linked. The
[paired SCM window lease](../../tasks/windows11-integration.md#retain-both-original-scm-objects-across-pre-start-samples)
adds retention through repeated status and configuration samples. The
[provisioning launcher](../../tasks/windows11-integration.md#bind-the-provisioning-access-child-to-the-admitted-actor)
checks the admitted SID before launch. The
[pre-start supervisor](../../tasks/windows11-integration.md#require-confirmed-retirement-before-returning-the-joined-pre-start-result)
requires the owner to confirm retirement before returning a joined result.
The [archive and SCM observation checkpoint](../../tasks/windows11-integration.md#bind-the-pre-start-archive-cutoff-and-retained-scm-observations)
keeps the original archive cutoff through capture publication and checks
the child's raw SCM types against the original window before access probes.
The [observer cutoff controls](../../tasks/windows11-integration.md#retain-the-original-cutoff-for-the-fixed-scm-observers)
also bind each fixed native observer launch and its capture publication to
the time remaining at admission.
The [archive publication guard](../../tasks/windows11-integration.md#recheck-the-held-archive-after-child-retirement)
withholds capture when the original lease is withdrawn before its final
post-retirement check.
The [verified deployment observation](../../tasks/windows11-integration.md#bind-the-fixed-deployment-observation-to-the-verified-archive-and-scm-window)
binds the fixed observer to the original actor, verified archive and both
SCM handles. It retains both original deadlines through publication.
The [paired identity handoff](../../tasks/windows11-integration.md#gate-the-fixed-observer-on-the-identity-capture-from-the-same-window)
uses the original window for both native launches. The Python supervisor
validates identity before requesting its dedicated deployment observation.
The [deployment receipt checkpoint](../../tasks/windows11-integration.md#validate-deployment-receipts-across-a-private-windows-host-pipe)
exercises the two-capture reader across Windows child pipes and the
deployment-only supervisor in portable controls. The
[native final confirmation](../../tasks/windows11-integration.md#confirm-the-original-deployment-window-after-both-receipts)
reuses the original observer's publication checks. The
[paired supervisor transport](../../tasks/windows11-integration.md#drive-the-deployment-window-through-the-live-receipt-supervisor)
routes that check after both receipts and requires retirement before return.
The [native outer job checkpoint](../../tasks/windows11-integration.md#contain-and-retire-the-deployment-supervisor-in-a-native-job)
exercises original process and job custody on the inert route, including
controller disconnect. The [independent native watchdog](../../tasks/windows11-integration.md#enforce-the-guardian-cutoff-from-its-native-parent)
now exercises cutoff and recovery while the inert guardian is blocked or
exits abruptly. The [native job readback and recovery](../../tasks/windows11-integration.md#read-back-the-original-job-limits-and-measure-watchdog-retirement)
confirms the configured limits before launch and records the blocked
owner's retirement timing. A repeated six-member sample included three
console-host processes. The [recovery census controls](../../tasks/windows11-integration.md#separate-the-recovery-census-from-confirmed-job-retirement)
verify that directed census refusals preserve the timeout without masking
confirmed retirement. Effective nested cap enforcement stays open.
The [pre-start observer](../../tasks/windows11-integration.md#require-exact-job-limits-before-creating-a-pre-start-observer)
now checks its own one-process job before child creation. The offline
Windows controls verified refusal on mismatched readback and quota
enforcement for that observer job.
The [fixed deployment entry](../../tasks/windows11-integration.md#wire-the-fixed-deployment-entry-to-the-original-native-window)
binds the original run and staged inputs to the typed native session.
The [failed-pipe continuation](../../tasks/windows11-integration.md#retain-the-original-deployment-failure-when-the-pipe-breaks)
preserves the first operation refusal and cleanup in bounded diagnostics
when the wire cannot acknowledge retirement.
The [confirmation cutoff repair](../../tasks/windows11-integration.md#enforce-the-work-cutoff-on-the-complete-deployment-confirmation)
withholds a host receipt whose completed confirmation reaches the work
deadline. The [full handle-only transport](../../tasks/windows11-integration.md#join-both-access-owners-to-the-original-deployment-window)
keeps the same window through both role captures and final confirmation.
Portable and Windows process-pipe controls passed with inert captures.
The installed caller still needs to admit and retain the real access
owners independently.
The [pinned access entries](../../tasks/windows11-integration.md#run-the-pinned-access-entries-under-the-existing-native-watchdog)
reuse the existing Windows watchdog and guardian. The matched inert
provisioning case and the typed refusal and deadline controls passed.
The [three-role launch coordinator](../../tasks/windows11-integration.md#retain-the-original-three-pre-start-launch-attempts)
signals every attempted role on partial activation and checks settlement
under the original retirement cutoff. It binds distinct pipes before handing
off. Portable pipe histories
passed. The [private capture reader](../../tasks/windows11-integration.md#retain-private-pre-start-captures-through-receipt-refusal)
now retains the original bytes and role when a received capture fails
receipt or retirement checks. The [native access fallback](../../tasks/windows11-integration.md#keep-complete-native-access-captures-when-the-reply-fails)
preserves a complete capture before ordinary frame publication on the
opted-in private file. Inert Windows controls passed. The
[held-file reader](../../tasks/windows11-integration.md#read-the-settled-private-access-capture-through-its-original-descriptor)
validated that retained output in WSL. The
[native settled-refusal control](../../tasks/windows11-integration.md#distinguish-settled-access-refusal-at-the-original-native-watchdog)
observed the full original watchdog disposition and drained the private
relay before recovering the inert capture. The
[access watchdog parent and provider](../../tasks/windows11-integration.md#carry-a-full-native-access-watchdog-exit-to-the-pre-start-supervisor)
now carry a full Windows status and settled diagnostic bytes for one admitted
actor. Windows process-pipe cases and portable coordinator cases passed.
The [native access recovery reserve](../../tasks/windows11-integration.md#reserve-native-retirement-time-for-the-original-access-job)
retired a hung watchdog and its descendant before the unchanged cutoff
with no success receipt. The [portable relay retirement controls](../../tasks/windows11-integration.md#reap-the-original-access-relay-after-a-bounded-output-refusal)
now preserve output refusals while observing the original relay. The
[native outer access owner](../../tasks/windows11-integration.md#retire-a-stalled-windows-access-parent-from-its-original-outer-job)
retired a stalled parent and its descendants in the offline guest and
withheld a complete premature status. The [live WSL relay](../../tasks/windows11-integration.md#settle-the-original-access-relay-through-wsl)
joined an inert access receipt and distinguished settled refusal from a
full native exit whose low byte is also `3`. The provider refuses a writable
diagnostic descriptor before launching. The [native access actor check](../../tasks/windows11-integration.md#check-the-access-subject-before-creating-the-native-child)
matches the admitted SID before creating the inner parent and refuses an
administrator in the standard role. The [access owner retains the original actor](../../tasks/windows11-integration.md#retain-the-original-access-actor-across-the-command-wait)
from before the command wait through the native observer's currentness check
and releases it before the reply. The [staged-role binding](../../tasks/windows11-integration.md#bind-the-rendered-access-entry-before-launching-either-role)
checks both role entries before launch and rechecks each at activation. The
rendered provisioning entry reached the full fixture receipt join with one
effective actor. A separate [native ordinary-user observation](../../tasks/windows11-integration.md#admit-the-native-observer-under-an-independently-enrolled-standard-user)
admitted the independently enrolled guest-local Users actor and retired the
inert observer. The [native standard-role access parent](../../tasks/windows11-integration.md#carry-the-standard-user-request-through-the-native-access-parent)
then carried a real cross-account request and both settled exits through
its original Windows pipes. The [live WSL supervisor](../../tasks/windows11-integration.md#join-the-live-windows-standard-actor-through-the-wsl-supervisor)
now reaches that actor and its rollback over the live relay, with scripted
provisioning and deployment peers. The
[two-role Windows/WSL checkpoint](../../tasks/windows11-integration.md#join-both-live-windows-access-roles-through-wsl)
joins both original access parents with a scripted deployment peer. The
healthy run confirms both settlements. The rollback retires Standard with
empty input after the earlier Provisioning refusal. Coupled deadline and
installed-role qualification remain open. The [service startup
guard](../../tasks/windows11-integration.md#restrict-the-default-dll-search-before-both-service-entries-connect)
requires System32 default DLL search and effective image restrictions
before the fixture attempts SCM connection. Both standalone entries
passed their exact native controls.
The [effective default-search controls](../../tasks/windows11-integration.md#exercise-default-dll-search-across-the-fixed-console-entries)
observed both entries exclude the application and working directories
for the selected data-file lookups while preserving the System32 lookup.
Installed startup and executable loading retain their existing checks.
The [critical-error startup checkpoint](../../tasks/windows11-integration.md#preserve-noninteractive-critical-error-handling-at-the-fixed-service-entries)
also keeps inherited process flags at both entries and refuses unconfirmed
configuration before SCM. The [native transition controls](../../tasks/windows11-integration.md#observe-the-fixed-service-entries-add-the-missing-critical-error-bit)
observed both entries set the initially missing bit while preserving
the other inherited flag. Installed worker-thread and critical-error
progress remain open.
The installed run still needs the admitted signed package, effective
actors, continuous quiescence and the actual installed observations.
The [installed-trial input inventory](../../tasks/windows11-integration.md#bind-the-available-inputs-for-the-signed-installed-trial)
pins the current unsigned payload, both service images and the real
observer for that handoff.
The [relocated role assembly](../../tasks/windows11-integration.md#pack-the-combined-artworklab-with-the-retained-hardened-roles)
also combined those service images with the retained Slint and PRI inputs in
a separate unsigned ArtworkLab package. Its exact archive and failure control
passed readback. The [maintained combined reader](../../tasks/windows11-integration.md#read-back-the-complete-unsigned-artworklab-with-the-maintained-cli)
now verifies the latest retained unsigned carrier against the independently
restaged authored bytes. The signed installed trial still uses its own ScmFixture.
The [extension-point startup checkpoint](../../tasks/windows11-integration.md#enforce-legacy-extension-point-policy-at-both-fixed-service-entries)
observed both standalone entries enable the new mitigation from an initially
clear flag. It rebuilt and checked the unsigned ArtworkLab with the matching
role images. Installed behavior and final signing retain their existing gates.
The [guarded combined archive](../../tasks/windows11-integration.md#pack-and-verify-the-guarded-slint-and-service-combination)
joins the exact supported-native Slint image with both baseline-first service
images. Its staging and MakeAppx readback keep the original metadata, artwork
and PRI pins. Cold refusal and installed activation remain open.
The [before-SCM observation](../../tasks/windows11-integration.md#observe-both-packaged-role-policies-before-the-scm-call)
verified the image-load and extension-point words on both exact archive
members during standalone execution. Actual loader denial and installed
behavior remain separate checks.
The [startup diagnostic and mutation checkpoint](../../tasks/windows11-integration.md#verify-startup-policy-diagnostics-and-enumerate-target-specific-mutations)
checks the 15 typed refusal messages and runs the complete generated
inventories on GNU. The matching instrumented MSVC images also passed
the leaf and both standalone entry controls. After attributing the
fixture's missing profile records to other modules, both selected
implementation files passed their 90% Windows line gates. The
[active-target replay](../../tasks/windows11-integration.md#complete-the-generated-startup-mutation-replay-on-the-active-windows-target)
accounts for the remaining 23 overlays and five exact equivalents. Both
files meet the 95% adjusted mutation gate. Native failure, effective
loader denial and installed-role checks remain with the adapter owner.
The [baseline-first ScmFixture](../../tasks/windows11-integration.md#pack-the-baseline-first-inert-application-with-both-disabled-service-roles)
now binds the supported direct-launch Inert image to the exact unsigned
archive. Readback refuses the earlier launcher with the same role images.
The physical CPU-refusal and signed installed-activation rows remain open.
The [guarded service link](../../tasks/windows11-integration.md#bind-the-laboratory-service-entries-to-the-baseline-gate)
puts the same CPU decision before CRT startup in each fixed-role laboratory
executable. Both exact images ran standalone on supported Windows.
The new unsigned fixture binds them to the original gated `Inert.exe`.
The [two-stop debugger observation](../../tasks/windows11-integration.md#observe-both-guarded-service-images-before-their-entry-instruction)
sampled the same ten dependencies for each unpackaged lab role before
its entry instruction. DLL initializer behavior, cold refusal and
installed activation retain their own exits.
The [held-file observation](../../tasks/windows11-integration.md#bound-the-windows-sandbox-loader-backing-file-observation)
refused the difference between the Sandbox mapped name and the local
held file name. Backing-file qualification needs independent evidence
of that relationship or the intended full Windows profile.
The [guarded UI debugger observation](../../tasks/slint-gui-handoff.md#observe-both-pre-entry-module-snapshots-on-the-guarded-slint-image)
recorded the same 28 images at the initial breakpoint and the entry
instruction of the exact unsigned ArtworkLab UI. It leaves DLL
initializer CPU compatibility and installed activation open.
The [current About-preview observation](../../tasks/windows11-integration.md#observe-the-current-about-preview-ui-before-its-entry-instruction)
repeats those two native stops on the changed package member and
its original map. Both tables again contained the same 28 images.
The [guarded package stager](../../tasks/windows11-integration.md#reconcile-the-service-linker-maps-again-at-guarded-staging)
now reconciles both retained service maps against the exact PE bytes it
stages and refuses incompatible CRT addresses. The original unsigned
ArtworkLab carrier retained its existing scope.
The [shared linker-map repair](../../tasks/windows11-integration.md#bound-the-shared-linker-map-symbol-reader)
bounds symbol-row matching in the service and UI readers while retaining
the receipt pins and PE address checks.
The [service artifact publication control](../../tasks/windows11-integration.md#preserve-a-destination-created-during-service-artifact-publication)
confirms that a late competing directory keeps its original identity.
An uncontended run exports both checked role pairs and the receipt.
The [Windows build-tool checkpoint](../../tasks/windows11-integration.md#preserve-the-selected-windows-tools-through-link-and-readback)
records exact private compiler, linker and reader inputs for both default
release links. All 35 configured cross-build rows and the 61-file export
readback passed. Guarded and installed candidates keep separate evidence.
The [guarded ArtworkLab pack-input producer](../../tasks/windows11-integration.md#stage-the-pinned-guarded-artworklab-pack-inputs-together)
now publishes the exact pinned SDK and payload trees together. The
portable replay reproduced the previous guarded inputs and archive
readback. Fresh packing and installed qualification remain separate.
The [guarded pack receiver](../../tasks/windows11-integration.md#reconcile-the-staged-sdk-inventory-at-the-guarded-pack-receiver)
now consumes that pinned tree with the original independent member
pins. It reproduced the prior transfer recipe and retained whether
publication had already occurred when cleanup failed.
The [fresh unsigned pack](../../tasks/windows11-integration.md#pack-the-guarded-artworklab-from-the-committed-stager)
exercised that receiver with the committed stager and the original lab
link inputs. MakeAppx produced the expected payload and refused the bad
startup declaration. The independent archive check matched all 56 authored
files and refused the earlier UI pin. The signed installed journey remains open.
The [signing-obligation readback](../../tasks/windows11-integration.md#derive-signing-obligations-from-the-guarded-artworklab-archive)
now classifies the exact authored bytes. It identifies the three images
requiring embedded signatures and the 53 data files requiring package
coverage. The final production inventory, signer and verified signatures
retain their existing gates.
The [dispatcher refusal receipt](../../tasks/windows11-integration.md#retain-the-first-dispatcher-refusal-with-its-required-diagnostic)
keeps the first typed refusal and its required local record, including
failures before a service invocation can publish its own receipt.
The [typed startup detail](../../tasks/windows11-integration.md#expose-the-original-typed-startup-detail-from-the-dispatch-receipt)
exposes the fields carried by the original error. The
[Windows controls](../../tasks/windows11-integration.md#run-the-typed-dispatch-receipt-controls-in-the-owned-windows-guest)
passed both standalone SCM refusals and the scripted typed policy cases.
Full policy observation and external startup diagnostic delivery remain open.
The [complete payload binding](../../tasks/windows11-integration.md#bind-the-complete-authored-payload-to-the-original-pre-start-archive)
also joins the expected manifest and all authored bytes to the original
archive lease before the installed window can verify its signer or launch
the observer. The portable and native readers agreed on the unsigned fixture.
Two [rendered owner controls](../../tasks/windows11-integration.md#run-the-rendered-pre-start-owner-through-the-payload-boundary)
reached the live presignature boundary. The crossed pin refused at archive
admission. The matched pin proceeded to the expected absent-service refusal.
The [composed replay](../../tasks/windows11-integration.md#run-the-rendered-owner-under-both-native-job-owners)
observed the same outcomes through both original native job owners and
confirmed their empty settlement. The signed installed positive journey
still requires the admitted carrier, signer and actor profiles.
The [native archive
reader](../../tasks/windows11-integration.md#read-package-identity-and-both-service-members-from-one-msix-snapshot)
now derives the package full name and both service-member hashes from the
same independently pinned bytes. The [owned identity launch](../../tasks/windows11-integration.md#bind-the-owned-identity-child-to-one-inspected-msix--23-november-2026)
supplies all child package arguments from those same facts and refuses a
crossed carrier pin before creation. The [held archive lease](../../tasks/windows11-integration.md#hold-the-inspected-msix-archive-through-identity-retirement--23-november-2026)
keeps that carrier through actual child retirement, including early caller
disposal. The [signature-gated lab capture](../../tasks/windows11-integration.md#bind-the-lab-signature-check-to-the-held-msix--24-november-2026)
passed the Windows unsigned refusal and lease controls. An admitted signed
lab package must establish same-archive verification and successful guarded
launch before installed admission. Optional storage and packet
adapters, later SOCKS and post-V1 formal work retain their separate
dispositions.

The [current MSIX authoring handoff](../../tasks/windows11-integration.md#rebuild-the-msix-authoring-handoff-with-the-current-calendar-graph--24-november-2026)
matches the current default Windows graph, its two linked fixture images,
and the checked authoring and artwork. The [artifact resource and declaration readback](../../tasks/windows11-integration.md#reconcile-the-full-ui-version-resource-in-the-msix-handoff--24-november-2026)
accepts the retained handoff and refuses contradictory UI version records or
PE declarations for either image.
The [calendar source record](../../tasks/windows11-integration.md#bind-offline-calendar-generation-to-the-msix-handoff--11-december-2026)
binds the offline generator and exact `time-domain` input to the private build
handoff. A [separately selected guarded UI export](../../tasks/windows11-integration.md#require-the-guarded-ui-exports-own-calendar-check)
must supply its own successful check. W11-W10 still needs the actual production
payload binding. The [matching ArtworkLab component readback](../../tasks/windows11-integration.md#build-the-matching-guarded-artworklab-inputs--11-december-2026)
joins the guarded UI and both inert roles on their shared source. Native PRI
readback still precedes any complete lab payload staging.
The [guarded archived UI hardening check](../../tasks/windows11-integration.md#recheck-guarded-ui-hardening-in-the-archived-member--11-december-2026)
now compares static declarations from the actual GUI member with the
pinned build receipt. The portable archive selection passed. Signature,
installed mitigation and complete assembly retain their existing gates.
The [current test-signed ScmFixture](../../tasks/windows11-integration.md#rebind-and-test-sign-the-current-scmfixture-for-the-owned-lab)
binds the signed archive, its original authored payload and the disposable
signer DER. The [held signer check](../../tasks/windows11-integration.md#bind-the-windows-verified-signer-to-the-held-msix-footprint)
now verifies the exact archive and signer in the owned offline guest. It
also refuses wrong, unsigned and untrusted inputs. The
[paired installed ScmFixture observation](../../tasks/windows11-integration.md#complete-the-paired-installed-scmfixture-observation)
verified the two installed images and their Disabled and Stopped states,
accepted the original paired receipts, and observed removal of the
package, services and test certificate. The full handle-only trial now
needs separate admission of the proposed provisioning and standard
actors, their actual access results, and the continuous-quiescence
evidence required by the existing plan.

The [full-mode render and launch join](../../tasks/windows11-integration.md#bind-full-pre-start-rendering-to-the-original-role-launches)
passed the portable original-process controls. Windows PowerShell parsed
the rendered entry and passed the scripted full-mode receiver controls.
The [activation staging checkpoint](../../tasks/windows11-integration.md#stage-the-committed-activation-at-the-fixed-guest-local-owner-path)
also passed the host publication and guest-local leased staging controls.
The [fixed watchdog launch checkpoint](../../tasks/windows11-integration.md#pass-the-staged-activation-to-the-fixed-windows-watchdog)
connects the exact local entry and pin to watchdog startup. The
[relay-worker native owner](../../tasks/windows11-integration.md#contain-the-fixed-relay-worker-before-resuming-it)
reuses the suspended job launch at the original guest deadline. The
[mapped deployment host endpoint](../../tasks/windows11-integration.md#drive-the-full-supervisor-through-the-mapped-deployment-pipe)
joins all nine commands to the full supervisor. The
[guest relay checkpoint](../../tasks/windows11-integration.md#relay-all-nine-deployment-commands-inside-the-enclosing-native-job)
passes the nested native deployment control. The
[live mapped checkpoint](../../tasks/windows11-integration.md#join-the-host-supervisor-to-the-live-sandbox-mappings)
joins the host and guest through the actual Sandbox mappings. The
[joined native access checkpoint](../../tasks/windows11-integration.md#join-both-native-access-owners-to-the-live-deployment-relay)
adds both native access owners under their original custody on the
inert fixture. The [Sandbox trace controls](../../tasks/windows11-integration.md#observe-a-short-lived-process-and-a-reverted-registry-change-in-the-sandbox)
distinguish short-lived processes and reverted writes on an owned HKCU
key. The [traced paired install](../../tasks/windows11-integration.md#observe-the-paired-installed-scmfixture-from-registration-through-retirement)
covered registration through original-owner retirement and restoration,
with no observed start of a fixture image. The [installed descriptor
checkpoint](../../tasks/windows11-integration.md#read-both-installed-service-descriptors-through-the-paired-window)
adds matched owner and DACL reads and independent SID resolution on
the two original objects. The full installed S0.6 child still needs
both real access actors and outcomes, and authoritative SCM property
continuity or an effective inhibition owner. The [SCM notification
controls](../../tasks/windows11-integration.md#discriminate-scm-description-and-dacl-notifications-on-disabled-controls)
observed description changes and no notification for the independently
observed DACL change and restoration. SCM property subscription
silence cannot close that gate. The [registry controls](../../tasks/windows11-integration.md#observe-registry-writes-from-the-owned-scm-dacl-round-trips)
observed both original controls' DACL writes and restorations. A
[classic registry run](../../tasks/windows11-integration.md#resolve-the-scm-parent-and-both-dacl-targets-in-a-classic-registry-trace)
matched the shared SCM parent handle to `ControlSet001\Services` and
linked all four writes to the absolute paths of the disposable controls.
The installed continuity gate still needs coverage of the required
mutation paths through the original transaction. The
[rendered mapped attempt](../../tasks/windows11-integration.md#connect-rendered-activation-to-the-original-mapped-relay-attempt)
now joins the maintained renderer and host bridge. It retains
pre-handoff retirement for partial guest preparation and either
activation marker outcome. The installed owner still has to supply
independent Sandbox actors and original native settlement. The
[installed elevated-login access probe](../../tasks/windows11-integration.md#record-the-elevated-guest-provisioning-actors-first-installed-denial)
opened and closed the first three Engine query rights and received
native `OpenServiceW` error 5 for `SERVICE_CHANGE_CONFIG`. This
guest-login profile cannot supply positive provisioning access to
the held fixture. The separate Standard control and a supported
provisioning actor and invocation remain open.
The [privilege-assisted ownership candidate](../../tasks/windows11-integration.md#privilege-assisted-service-ownership-candidate--pending-owner-disposition)
identifies a documented helper-only route. David authorized a separate bounded
Sandbox feasibility experiment; production adoption remains unselected. The
first child is limited to privilege and `WRITE_OWNER` observations. The
helper compiled in the current guest and the separate inert process controls
observed normal exit and timed-out child retirement. Installed dispatch is
held at surviving recovery of a lost dispatcher and its package transaction.
The original no-takeover probe remains intact; API availability and access
observations alone cannot close provisioning, restoration or servicing.
The [bounded Standard cohort](../../tasks/windows11-integration.md#retain-a-standard-cohort-refused-before-enrollment)
refused before enrollment when the original shared allowance could no
longer admit that child. Zero Standard native tests executed. Original
processes and jobs retired; the package, temporary trust, two exact
scratch roots and nonce transfers were removed. This cohort ends
incomplete without a retry or budget extension. Reduce the existing
admission cost or review a fitting integration before re-entry; keep
positive provisioning and full SCM continuity open.
The [permanent strict-handle startup check](../../tasks/windows11-integration.md#require-permanent-strict-handles-at-each-service-entry)
now runs before SCM at both fixed fixture entries. The same 885-input
candidate passed the selected compiler and service lanes, both guarded
role links and three fresh-process Windows selectors. Each role observed
policy `0 → 3`, and the typed diagnostic path passed. The
[current lab package refresh](../../tasks/windows11-integration.md#refresh-artworklab-after-the-strict-handle-source-change)
passed all 38 configured guarded-UI rows, the source/artifact staging
controls, actual MakeAppx healthy/refusal cases and the independent
58-member archive readback. Its UI and role receipts agree across all
761 common source paths; the complete union contains 899 paths. All
three new PEs are present in the retained unsigned lab archive.
Invalid-handle fault behavior, current per-file metrics, product roles,
supported provisioning, signing and installed-role qualification remain
open. The
[bounded GUI startup child](../../tasks/slint-gui-handoff.md#require-permanent-strict-handles-before-slint--26-november-2026)
now requires permanent strict handles before Slint. Its eighteen source
controls, fifteen policy tests, directed partial-word fault and all 38
configured Windows rows passed. The source-linked Windows process
observed `0 → 3`; the exact guarded UI opened and closed normally with
word `3` in the elevated unpackaged guest profile. Ordinary-user and
installed activation, actual invalid-handle faults, affected-file metrics
and the separate wrapper execution/diagnostic controls remain open.
The new UI has not replaced the preceding lab archive's UI. Rebind
common sources and roles before the next P6 assembly. The owner-confirmed
PC restart preserved the durable checkpoint and vendor archive. HOST
inventory identifies the replacement guest. A follow-up admitted the 29,510
restored vendor files and observed the reduced offline guest profile for the
service feasibility experiment. The original reentry remains incomplete as
recorded in the GUI handoff. Reference/mapping and secured-management dependency
gates remain unchanged; independent source work continues.

The [retained token generation checkpoint](../../tasks/windows11-integration.md#retain-the-token-generation-through-service-peer-reobservation--24-november-2026)
keeps the original token and its modification generation together across
peer observations. The [supervised fixture exchange](../../tasks/windows11-integration.md#reobserve-the-original-broker-before-request-and-reply-acceptance--24-november-2026)
now samples the original pipe and retained process before the first request
write and before publishing acceptance of the correlated reply. Installed
peer identity and the installed request and reply guards retain their own exits.
The [broker-side client continuity check](../../tasks/windows11-integration.md#bind-broker-side-client-continuity-to-the-original-token-generation)
also retains the original primary-token generation for request attribution and
reply admission and confirmation. The [native acquisition control](../../tasks/windows11-integration.md#exercise-primary-token-acquisition-and-confirmation)
now verifies statistics/SID ordering, both generation halves, refusal propagation
and release of the original query handle. Physical token transitions and
installed identities still need their own execution.
The [native submission and token checkpoint](../../tasks/windows11-integration.md#guard-the-native-request-and-read-the-retained-peer-privileges--24-november-2026)
places the request check on the exact writer after buffer preparation. It
also captures the peer's complete privilege list at its acquisition generation.
The Windows fixture now observes refused submission beside valid bytes on
the same pipe and compares the retained capture with a separate self query.
The [broker reply submission checkpoint](../../tasks/windows11-integration.md#recheck-the-broker-reply-at-native-submission--24-november-2026)
puts the original peer and cutoff check on the prepared reply writer. GNU
regression, MSVC-target build checks and three exact offline Windows Sandbox
cases passed on the bound fixture. The [reply completion guard](../../tasks/windows11-integration.md#confirm-a-broker-reply-against-its-original-clock-revision)
now rechecks the original positive revision after collecting the full
write count and reobserving the peer. GNU histories and MSVC-target
Clippy passed. Two [offline Windows completion controls](../../tasks/windows11-integration.md#prepare-the-native-control-for-confirmation-after-a-full-pipe-write)
observed the healthy full reply and withheld confirmation when the original
revision changed. Installed identity and affected-file qualification remain
open.

The [earlier Main-based laboratory pair](../../tasks/engine-transport-pilot.md#rebind-the-laboratory-timing-pair-to-main--23-november-2026)
passed its offline Windows exchange and established relative ordering on
one shared clock. The [timing pair after the CNG changes](../../tasks/engine-transport-pilot.md#verify-the-protected-timing-pair-with-current-cng-custody--23-november-2026)
passed its cross-builds and static paired reader. The subsequent
[managed observer checkpoint](../../tasks/engine-transport-pilot.md#keep-managed-power-notifications-armed-through-collection--23-november-2026)
keeps delivery armed through collection. The
[serial worker checkpoint](../../tasks/engine-transport-pilot.md#bind-serial-worker-collection-to-the-submitted-job--23-november-2026)
binds each join and take to its actual submission. The
[two-job facade](../../tasks/engine-transport-pilot.md#keep-one-native-acquisition-owner-across-two-protected-jobs--23-november-2026)
keeps one provider and observer across reissue. The shared coordinator
passed ordered loopback controls. The external PE linked, and the PDB
layout gate refused export at reserved MSF blocks. The
[two-peer witness preparation](../../tasks/engine-transport-pilot.md#prepare-the-two-peer-windows-witness-and-read-back-the-linker-diagnosis--23-november-2026)
checks a private diagnostic symbol copy and the host receipt reader. The
[explicit larger-page facade](../../tasks/engine-transport-pilot.md#export-the-two-peer-facade-with-a-fixed-larger-symbol-layout--23-november-2026)
now exports four verified raw pairs. The
[Main rebind and paired readback](../../tasks/engine-transport-pilot.md#rebind-the-two-peer-build-after-the-session-and-dependency-changes--24-november-2026)
built the facade and matching peer from `a17d499` and verified all five
PE/PDB pairs. The [native certificate-free preflight](../../tasks/engine-transport-pilot.md#pass-the-two-peer-certificate-free-windows-preflight--24-november-2026)
loaded the exact images in the owned offline guest. The next native action
for that exact candidate uses its preflight receipt and temporary lab-root
admission. The [managed power event fix](../../tasks/engine-transport-pilot.md#keep-delivered-suspension-closed-until-automatic-resume--24-november-2026)
now fences the current pair between a delivered suspend and automatic resume.
The [rebuilt timing pair](../../tasks/engine-transport-pilot.md#rebuild-and-preflight-the-protected-timing-pair-after-the-power-fix--24-november-2026)
passed the current facade and peer builds, paired readback and certificate-free
Windows preflight. The [witness binding](../../tasks/engine-transport-pilot.md#bind-the-retained-preflight-to-the-authenticated-timing-witness--24-november-2026)
admits that exact preflight locally. The next native check awaits host
capacity and the temporary lab-root confirmation. It must observe the
authenticated pair and trust restoration.
The separate [Windows certificate-date checkpoint](../../tasks/engine-transport-pilot.md#preserve-the-typed-refusal-of-an-unsupported-windows-certificate-date--24-november-2026)
passed the three certificate-bearing refusals in the offline guest,
with the laboratory root absent and physical trust inventories unchanged.
The exact patch is integrated. The [combined timing pair](../../tasks/engine-transport-pilot.md#rebind-the-timing-pair-after-integrating-the-certificate-date-fix)
passed the facade and peer builds, independent paired readback and
host-only dispatch binding on its original candidate.
The [joined protected receipt](../../tasks/engine-transport-pilot.md#retain-the-original-chart-on-joined-protected-receipts--23-november-2026)
now retains its original invocation chart with an exact nominal midpoint.
The [joined receipt endpoint checkpoint](../../tasks/engine-transport-pilot.md#preserve-original-udp-endpoints-and-exchange-identity-on-joined-receipts)
also carries the exact original UDP endpoints and exchange identity. Its
facade and peer builds, paired readback and host-only dispatch binding
passed on the same candidate. The [current timing socket pairing checkpoint](../../tasks/engine-transport-pilot.md#pair-the-protected-timing-rows-with-the-observed-loopback-sockets)
checks both producers' independently observed ports against each leg
and the peer's owned UDP listener. Its current facade and peer passed
paired readback and certificate-free Windows image preflight. The
[rebound controller checkpoint](../../tasks/engine-transport-pilot.md#parse-the-rebound-timing-controller-in-the-owned-guest)
adds the exact guest parser pass. The [ordinary timing coordinator](../../tasks/engine-transport-pilot.md#check-the-authenticated-timing-dispatch-coordinator-on-the-host)
passed host admission and the pending-intent and retirement controls.
Keep lease-only entrypoints outside the active guest assignment and obtain
confirmation for the exact temporary laboratory root and CRL before the
exchange.
The [certificate-time provenance checkpoint](../../tasks/engine-transport-pilot.md#keep-original-ke-certificate-time-provenance-on-protected-receipts)
retains the historical wall-input class of the accepted KE on each original
receipt. The combined development checks passed and the Windows timing
facade linked with both receipt checks. Its [matching peer and paired readback](../../tasks/engine-transport-pilot.md#rebind-the-matching-peer-to-the-provenance-facade)
passed, followed by the certificate-free Windows loader and a host-side
binding for that candidate's rendered timing controller.
The [original KE association checkpoint](../../tasks/engine-transport-pilot.md#retain-the-original-ke-association-through-joined-receipts)
lets the timing consumer distinguish two exchanges in one association from
two jobs using the same installed configuration. The
[association-aware pair checkpoint](../../tasks/engine-transport-pilot.md#rebind-the-matching-peer-to-the-association-aware-facade)
passed the matching peer build and independent paired readback. The rendered
controller and exact parser command passed the host input binding. The
[current native pair](../../tasks/engine-transport-pilot.md#complete-the-association-aware-windows-timing-pair--24-november-2026)
then passed the certificate-free loader and held-file parser in the same
offline Windows guest, followed by two authenticated exchanges and verified
retirement. This establishes relative capture order. Calibrated reference
and mapping admission remain open.
The [Windows constructor controls](../../tasks/engine-transport-pilot.md#verify-certificate-time-classification-at-the-windows-connection-constructor)
confirmed both wall-input labels and the epoch boundary before any
handshake I/O. The [first-round reply control](../../tasks/engine-transport-pilot.md#keep-the-original-address-selection-when-the-first-round-replies)
confirmed that a correlated reply preserves the original membership
despite a precredited replacement in the laboratory refresh fixture.
The [broker first-reply checkpoint](../../tasks/windows11-integration.md#revalidate-the-original-awake-revision-before-broker-reply-submission)
now includes two offline Windows pending-read results. The original pipe
delivered the healthy reply and withheld the stale one after revision
retirement. The [scripted Suspend control](../../tasks/windows11-integration.md#receive-a-normal-unavailable-reply-after-suspend)
also passed in the offline Windows guest, delivering an unavailable reply
on the original pipe and retiring it on Stop. Installed current
publication and physical clock changes remain separate exits.
The [independent reference trial](../../tasks/windows11-integration.md#w11-w01-application-timing-reference-trial--20-november-2026)
still needs traceable calibration and event-placement evidence before the
joined successor can enter production history. The
[wall/reference controls](../../tasks/windows11-integration.md#verify-the-local-wall-comparison-arithmetic--24-november-2026)
exercise local-wall versus UTC substitution through the Engine receiver
and verify the held-out interval comparison on bounded fixtures. The
[Engine process observation](../../tasks/engine-transport-pilot.md#retain-the-engine-process-presentation-around-each-joined-job--23-november-2026)
now preserves the raw presentation reads for each normally joined successor.

**Protected capture and retained SCM process — 22 November 2026.** The
[W11-W01 capture checkpoint](../../tasks/engine-transport-pilot.md#retain-windows-clock-coordinates-through-the-protected-receipt)
keeps original native clock observations through the actual protected
receipt. The selected GNU EP1 development and four Windows host cases
passed. The [adjacent protected send-return capture](../../tasks/engine-transport-pilot.md#capture-the-protected-udp-adapter-return-before-bookkeeping--23-november-2026)
now samples before return classification and send accounting. GNU EP1
development passed in both modes. The current Windows EP1 image passed
both native loopback successors and three neighboring controls. The
[paired Windows loopback timing case](../../tasks/engine-transport-pilot.md#pair-protected-capture-brackets-on-windows-loopback--23-november-2026)
now confirms relative ordering for both ordinary protected legs and
exact joined capture transfer. Continue with independent mapping and
uncertainty and affected-file qualification before positive Core
admission. The [private two-leg timing export](../../tasks/engine-transport-pilot.md#prepare-the-two-leg-protected-timing-export--23-november-2026)
passed build and native input refusal. The
[matching peer preflight](../../tasks/engine-transport-pilot.md#preflight-the-matching-protected-timing-peer--23-november-2026)
binds the private candidate inputs and exact local Windows graph delta.
The first build stopped before Cargo at the root cooldown manifest binding.
The guarded resolver reproduced the unchanged root lock with the current
complete manifest context. The reviewed private pin passed admission, and
the refreshed timing facade passed all 20 cross-link lanes. The offline
standalone lock reproduced exactly. The matching peer passed both frozen
dependency rows and all 12 development lanes, including the release image
and symbol readback. The [paired timing exchange](../../tasks/engine-transport-pilot.md#verify-the-paired-protected-timing-exchange-in-windows-sandbox--23-november-2026)
then passed on both exact images in the owned offline Windows guest.
The readback verified all ten brackets, both protected legs and the
restored trust baseline. Integrate the laboratory fixture with its exact
dependency checks. The production mapping and calibration exits stay open.
The
[protected capture facade witness](../../tasks/engine-transport-pilot.md#check-the-original-protected-capture-triplet-in-the-facade-fixture)
checks the original recorded triplet on the joined receipt. The
[matching peer and controller](../../tasks/engine-transport-pilot.md#build-the-matching-protected-capture-peer--22-november-2026)
pass frozen build and host-side admission. The [ordinary protected Windows exchange](../../tasks/engine-transport-pilot.md#observe-the-ordinary-protected-capture-in-windows-sandbox--23-november-2026)
passed on those exact images with two authenticated requests, checked
original capture order and restored the fixture's root and CRL store
rows. The [shared plain capture](../../tasks/engine-transport-pilot.md#retain-windows-clock-coordinates-through-plain-acquisition--23-november-2026)
now carries the same three raw clock dispositions through the actual
plain transport receipt. The repaired
[Windows capture fixture](../../tasks/engine-transport-pilot.md#preserve-the-windows-provider-input-through-the-exact-capture-child--23-november-2026)
passed both normal nested IPv4 and IPv6 runs on ordinary Windows. The
calibrated reference and broker-owned issuer remain prerequisites for
production mapping, validity, uncertainty and admission. The
[retained SCM process](../../tasks/windows11-integration.md#retain-the-running-scm-process--22-november-2026)
passes its portable custody cases. The native peer fixture retains a
query-only primary token, refuses an ambient thread token and matches
the original token after reversion.
[Retained peer qualification](../../tasks/windows11-integration.md#share-the-retained-windows-process-owner-with-the-broker-fixture)

The connected-pipe observation now rejects a differing SCM PID before
opening a process or token. The native fixture refused a live mismatched
pipe, and the shared ordered controls observed zero handle opens.
Continue the installed broker listener and restricted Engine identity
proof with the existing provisioning gates.
[Pipe and SCM checkpoint](../../tasks/windows11-integration.md#relate-the-original-connected-pipe-to-the-scm-process--23-november-2026)
The [retained-token service SID observer](../../tasks/windows11-integration.md#observe-the-expected-service-sid-on-the-retained-peer-token--23-november-2026)
reads both group lists through the original query-only token. The ordinary
Windows control found the foreign role SID absent. The
[token generation check](../../tasks/windows11-integration.md#bind-both-sid-list-observations-to-one-token-generation--23-november-2026)
now refuses a change between the two observations. The stable native
read, scripted failure controls and selected GNU line command passed.
The [retained fixture client](../../tasks/windows11-integration.md#retain-the-fixture-client-through-the-first-broker-reply--23-november-2026)
now binds the original read and reply to its retained process and token
and passes the protected same-pipe Windows cases. The [distinct-process
exchange](../../tasks/windows11-integration.md#exercise-a-distinct-process-through-the-first-broker-exchange--23-november-2026)
confirms the retained child receives the correlated reply and a different
live process with equal actor identity is refused without reply bytes.
Continue with the
supported pre-start bridge, installed-role identity and effective
Engine grants before enabling installed send or reply admission. The
[pre-start observation coordinator](../../tasks/windows11-integration.md#supervise-the-fixed-pre-start-observation-sequence--23-november-2026)
now connects the four fixed observations to the receipt reader with
early refusal and a final window check. The concrete Windows window
owner and exact signed lab inputs remain required for the installed run.
The [Windows child collector](../../tasks/windows11-integration.md#collect-raw-windows-child-results-for-the-s06-pre-start-probe--23-november-2026)
passed seven native capture and retirement controls with fixed inert children.
The [current cleanup checkpoint](../../tasks/windows11-integration.md#preserve-original-pre-start-child-custody-on-cleanup-failure--24-november-2026)
verifies the original child transfer during cleanup failures in six
controlled cases. The [native held-archive replay](../../tasks/windows11-integration.md#execute-the-held-archive-pre-start-controls-in-the-offline-sandbox)
also passed the compile, identity and observer cases, including actual
child and archive retirement. The independently admitted standard-user
positive, native directed cleanup faults and signed installed run remain due.
The [installed image readback](../../tasks/windows11-integration.md#retain-both-role-image-handles-through-pre-start-readback--23-november-2026)
now retains both original image handles through the final service and
registration observations. The offline guest confirmed conflicting writes
were refused during readback and possible again after release.
The [owned observer launcher](../../tasks/windows11-integration.md#launch-the-fixed-pre-start-observer-with-owned-native-custody--23-november-2026)
passed the inert same-actor job, deadline, and retirement controls. The
[primary-token handoff](../../tasks/windows11-integration.md#bind-the-pre-start-observer-to-its-held-primary-token--23-november-2026)
now checks the original suspended child against its retained launcher actor.
The [installed identity receipt](../../tasks/windows11-integration.md#emit-the-installed-identity-receipt-to-the-pre-start-reader--23-november-2026)
now reaches the pre-start reader in the controlled native fixture. The
[fixed identity launcher](../../tasks/windows11-integration.md#capture-the-fixed-identity-child-under-the-original-token--23-november-2026)
uses the original deployment token and deadline and holds the interpreter,
entry, module and precompiled helper through retirement. The
[subject binding](../../tasks/windows11-integration.md#bind-the-pre-start-identity-subject-before-child-creation--23-november-2026)
now refuses a mismatched deployment SID before child creation. The exact
predecessor and corrected controls ran in the owned Windows Sandbox.
The [current unsigned fixture](../../tasks/windows11-integration.md#restrict-the-default-dll-search-before-both-service-entries-connect)
contains both relinked roles with the pre-SCM DLL search and image-load guards.
The archive passed native MakeAppx assembly and byte readback. The matching Windows
pre-start libtest also linked. In the earlier [signature checkpoint](../../tasks/windows11-integration.md#bind-the-lab-signature-check-to-the-held-msix--24-november-2026),
the SDK signer images passed read-only native signature checks. SignTool
accepted the timestamped PE and refused the altered PE and earlier unsigned
fixture in the owned guest. The installed sequence
still requires independently admitted actor contexts, the signed package,
and the common native window owner that supplies the first receipt and the
three SCM observations. The [broker's sampled continuity check](../../tasks/windows11-integration.md#withdraw-a-sampled-broker-revision-after-a-known-leap-presentation-change--23-november-2026)
now withdraws the sampled revision after two different known presentation
modes. Actual Windows transition and mapping evidence remain open.


**Coordinator selection after the receipt checkpoint — 20 November 2026.**
David's later live instruction changed the active goal to “Complete accepted
NevroTick V1 P0–P7 and complete hardened MSIX”, followed by confirmation that he
had changed it. That instruction followed his assessment of the 18 November
`2dd3f88` checkpoint; its precise chat timestamp is not retained. Under that
renewed scope and the coordinator's stage-selection responsibility, select the
existing [W11-W05/S3.1 Engine composition child](../../tasks/windows11-integration.md#s31-real-engine-composition--20-november-2026)
as the bounded source prerequisite. Its [selected source qualification](../../tasks/windows11-integration.md#s31-real-engine-selected-qualification--21-november-2026)
now completes the None-schedule portable composition: current integrated development,
all four executable-line gates and the full current worker replay pass, with
explicit unchanged-owner reuse for the three native-tool cohorts. Signed commit
`65b8e9a` published that candidate to `main`. Native Windows,
general worker cleanup transfer and parent P3 remain separate. This narrowly
supersedes the temporary Core/Engine-only scheduling restriction for the selected
P3 source child, while retaining Core/Engine priority and every actual hold.

The [managed service address round](../../tasks/windows11-integration.md#run-a-managed-address-round-under-the-service-cutoff--23-november-2026)
now reaches real ordered loopback fallback through that fixture worker. It
binds the exact source revision at startup, retains the original service
cutoff in the Engine plan and keeps the original Stop and join owner. The
[final-cutoff and Windows fixture checks](../../tasks/windows11-integration.md#verify-the-managed-rounds-final-cutoff-and-windows-fixture--23-november-2026)
passed six focused Engine cases and all three selected Windows fixtures.
The [durable GNU line run](../../tasks/windows11-integration.md#export-current-service-worker-line-evidence)
reached 268/283 worker lines and passed all five selected file gates.
The [complete worker replay](../../tasks/windows11-integration.md#attribute-a-missing-managed-round-report-after-stop-and-join)
accounted for all 42 generated variants and passed the per-file gate.
The same candidate repeated the five GNU line passes.
The [round publication refusal control](../../tasks/windows11-integration.md#refuse-round-control-publication-through-physical-join)
now covers an empty result slot, closed admission and one charged
permit at the actual join tail. It reaches the refusal return and raises
worker coverage to 269/283. The [post-Running revision control](../../tasks/windows11-integration.md#retain-the-driver-cause-when-a-running-rounds-source-revision-changes)
preserves the original preparation Driver cause through join and then
exercises real fallback on the successor revision. Worker coverage reached
272/283. Outer execution error, timer cleanup and installed acceptance
remain with their existing owners.

**Qualified portable product checkpoint — 21 November 2026.** The
[W11-W08 first portable catalogue/routing stage](../../tasks/windows11-integration.md#w11-w08-first-portable-contract--21-november-2026)
connects actual service decisions to a shared checked catalogue and router,
bounded memory consumers and one retained result and health receipt.
Development41 passed all twelve lanes on `6ee49a91…`, including 112 fixture
and 67 platform cases per GNU test mode, 26 platform doctests, format checks,
GNU and Windows-target Clippy, and fixture rustdoc. The exact decoder and
passive-claim boundaries retain Fuzz32 and Contracts31 evidence. Shared41
covered 884/912 executable lines and caught 239/239 viable variants with
fresh artifacts. The fixture's four line gates and critical-file mutation
evidence carry forward through the reviewed source and caller scopes.
The repaired schema 7 reader accepted all 398 existing raw classifications
on readback and refuses stale Build artifacts. The public campaign stays closed.

The [22 November source metadata checkpoint](../../metadata/qualification/CHECKPOINT.md#direct-msix-activation-authoring--22-november-2026)
passes activation authoring CLI readback, strict typing and all five
declared executable-line gates on the current 262-test candidate, with
335 subprocesses and a current test-to-line context map. Its complete
mutation inventory has 9,244 variants. Full per-file qualification is
still open. Assembly depends on the actual admitted product roles and
release metadata pending under W11-W10.
The [unsigned package reader](../../tasks/windows11-integration.md#reconcile-zip-extractor-versions-and-root-namespace-bindings)
now checks ZIP extractor-version agreement and the authored manifest's
root namespace bindings. Four original MakeAppx archives passed current
readback under their retained pack and member pins.

The [desktop image-load guard](../../tasks/slint-gui-handoff.md#require-the-windows-desktop-image-load-policy-before-slint--23-november-2026)
now verifies all three required flags before the real Slint backend starts.
The release UI cross-link, import readback and selected inert Windows policy
case passed. The [local Low-integrity DLL control](../../tasks/slint-gui-handoff.md#observe-the-low-integrity-image-boundary--23-november-2026)
verified denial with only the Low-label bit added and a byte-identical Medium
DLL still loading. The [guarded native startup and close](../../tasks/slint-gui-handoff.md#observe-guarded-slint-startup-and-caption-close--23-november-2026)
ran the linked Slint fixture in the elevated offline guest and retains the
exact image for the separately admitted non-elevated desktop case.
Continue the remaining loader behavior, startup diagnostics and packaged
activation under CHECK-16 and the direct MSIX profile.
The [tray recovery repair](../../tasks/slint-gui-handoff.md#bound-tray-recovery-at-the-windows-worker)
shares one bounded registration budget across restart hints and failed
Modify operations. Projection updates while unregistered retain the latest
display state. Native Explorer, popup and shutdown qualification remain open.

Continue the existing delivery and retention stage under W11-W08, with
W11-W10 and the installed service owners. Freeze the provider and channel
mapping, access matrix, finite storage and flush behavior before a native
delivery claim. Final service identities, per-role configuration, installed
behavior and the supported MSIX pre-start bridge retain their existing
requirements and execution holds.

The [installed event delivery preparation](../../tasks/windows11-integration.md#installed-event-delivery-contract-preparation--21-november-2026)
identifies the declarative MSIX provider candidate and its machine-scope
capability prerequisite. Freeze the publisher/resource identity and bounded
pre-terminal writer contract first. Windows may terminate the process after
`SERVICE_STOPPED`, so terminal reporting and durable event delivery retain
separate exit evidence. The [two-event compiler input](../../tasks/windows11-integration.md#two-event-compiler-input-checkpoint--21-november-2026)
now reaches the metadata CLI and independent source readback. The
[portable pre-terminal handoff](../../tasks/windows11-integration.md#portable-pre-terminal-writer-handoff--21-november-2026)
connects those live records to a bounded writer control in the actual service
Stop owner. The original cutoff and independent worker/writer completion guard
the terminal call. The fixture host now handles a final writer wake followed by
a pending join. The portable writer connects a bounded real thread to that
host, with controls for admission, cutoff and physical exit. The repaired
653-input fixture candidate passed 121 ordinary and 121 optimized cases plus
GNU and Windows-target Clippy. The writer's per-file metrics, native provider
and installed delivery remain open. The fixture runner now binds the writer
to its own coverage subject and direct mutation lanes. Reader controls,
graph admission and GNU Clippy passed for the initial 654-input candidate.
That test rebuild stopped at the disk reserve. The
[current writer prerequisite](../../tasks/windows11-integration.md#portable-pre-terminal-writer-handoff--21-november-2026)
passes all six graph commands and 121 unfiltered GNU tests on the exact
654-input successor. The bounded private scratch retained the original
disk and memory guards. The matching test receipt is ready for the
durable writer metrics route when 6 GiB is free on ext4.
Current shared diagnostics passes 936/963 executable lines
and 240/240 viable generated variants. The fixture-wide metrics still
need durable WSL capacity and fresh exact bindings. The matching Microsoft
SDK archive and authoring fixture are frozen for Message Compiler and
linked-resource readback. David accepted the exact SDK agreement for the
offline pilot. All four SDK tools passed embedded-signature and code-signing
chain checks on the host, with a rejected changed-byte control and a healthy
restored copy. The [MD-P4 compiler and resource fixture](../../tasks/windows11-integration.md#md-p4-native-compiler-and-linked-event-resource-fixture--21-november-2026)
passed in David's offline guest after the generator supplied both validated
DLL filename attributes. Independent readback verified both exact event
descriptors, templates and full 32-bit message bindings on the resource-only
DLL. The wrong keyword and two message substitution controls refused as
intended. The [native resource readback](../../tasks/windows11-integration.md#md-p4-native-resource-readback-without-publisher-installation--21-november-2026)
also matched both descriptors, all five fields and both en-US messages
through Windows APIs. It distinguished wrong bindings, the omitted channel
keyword and absent resources, and observed no fixture metadata in a fresh
process after cleanup. The [maintained DLL build](../../tasks/windows11-integration.md#maintained-event-resource-dll-build--21-november-2026)
now consumes a checked generation and admitted compiler export, links in the
existing offline WSL namespace and checks the final resource bytes before
publication. It reproduced the previously observed DLL, refused stale
compiler inputs and independently read back a freshly compiled provider GUID
change. The [event-resource pack checkpoint](../../tasks/windows11-integration.md#pack-and-read-back-a-checked-event-resource--23-november-2026)
passed actual unsigned fixture assembly and independent archive readback,
including refusal of a crossed provider candidate. Continue the product
provider identity, package paths, capability and intended-token delivery
under W11-W08 and W11-W10.

The [portable submission layout](../../tasks/windows11-integration.md#portable-submission-of-the-compiled-event-layout--21-november-2026)
now passes the two exact compiled descriptors and five ordered fields into
the existing threaded backend. The actual service invocation controls
exercise acknowledgement and refusal, optional output off, original cutoff
and physical join. The [portable custody checkpoint](../../tasks/windows11-integration.md#final-writer-submission-and-unresolved-release--21-november-2026)
now checks the current mode and original cutoff immediately before the selected
effect. It preserves unconfirmed release and known loss after physical join
while keeping both `Stopped` and the final receipt unavailable. The
[Windows private trace fixture](../../tasks/windows11-integration.md#windows-private-trace-writer-fixture--21-november-2026)
now passes separate registration and guarded writes through actual Windows
APIs. Independent file replay observed the two exact service packets and
cleanup in the offline guest. Continue the installed provider identity,
effective access and recovery contract with W11-W05/W11-W08/W11-W10.
Writer coverage, mutation, installed retention and package evidence retain
their existing exits.

The [Engine collection and timer cleanup transfer](../../tasks/windows11-integration.md#engine-collection-and-timer-cleanup-transfer--21-november-2026)
preserves a final Stale decision beside a reaped timer failure. The private
joint fixture control reproduced the lost operation diagnostic under the
old classifier and passed with the repaired classifier. It exercised the
actual joined worker and both decoded causes on the current writer base.
Per-file metrics and native service qualification remain with W11-W05/S3.1.

In parallel, the [MD-P4 VERSIONINFO compiler and readback pilot](../../tasks/windows11-integration.md#md-p4-versioninfo-compiler-and-readback-pilot--21-november-2026)
verified generated UI and Observe resources in linked WSL-built PE carriers,
including the wrong-role, absent-resource and changed-input controls. The
corrected detached source then cross-linked the actual Slint UI executable,
and independent readback confirmed the exact selected version resource.
The [maintained runner build](../../tasks/windows11-integration.md#maintained-windows-ui-resource-build--21-november-2026)
passed the complete WSL Windows lane, independently inspected the selected
resource and exported both matched EXE/PDB pairs. The same-target Slint warm
build and clean comparison matched the changed resource. Removing the selector
produced the expected missing-resource refusal. The source-mode UI slice is
integrated in the main worktree. Its [Observe continuation](../../tasks/windows11-integration.md#maintained-observe-versioninfo-build--21-november-2026)
now links the diagnostic resource into the actual console executable. All
31 configured default Windows cross-build rows passed and independent readback
matched both resource and EXE/PDB pairs. Observe warm and clean builds matched
the changed metadata, and the real console readback refused wrong-component
and absent resources. The event compiler, installed delivery and complete
MSIX retain their separate prerequisites.

The [static import readback](../../tasks/windows11-integration.md#static-import-readback-for-the-linked-windows-images--22-november-2026)
now binds direct and delayed import names to the exact UI and Observe images in
the existing Windows link receipt. Scoped replay of the retained images found
`VCRUNTIME140.dll` in both. The actual provider, dynamic and transitive loader
closure, and installed role admission remain separate package requirements.

The [VC runtime comparison](../../tasks/windows11-integration.md#vc-runtime-linkage-for-a-complete-direct-msix--22-november-2026)
cross-linked the actual Observe release image with both original CRT PDBs
and the same hardening flags. The static image removes the direct
`VCRUNTIME140.dll` and UCRT API-set imports. The
[Slint continuation](../../tasks/windows11-integration.md#slint-ui-and-service-crt-continuation--22-november-2026)
also cross-linked the actual GUI release with those imports removed and no
new direct modules. The two disabled service fixture roles now have exact
dynamic and static comparisons with the same hardening. Their fresh graph
and twelve-command checkpoint passed with private derived scratch and the
existing disk reserve on both filesystems. Both static service fixture
images remove the direct VC runtime and UCRT API-set imports. Complete
package delivery still requires final role images, exact redistribution
terms, installed loader observations, role-specific hardening and runtime
servicing.
The [live dynamic Observe comparison](../../tasks/windows11-integration.md#observe-the-dynamic-vc-runtime-in-a-live-windows-process)
reached the mapped System32 VC runtime during ordinary loopback acquisition
in the offline Windows Sandbox. The [paired Observe run](../../tasks/windows11-integration.md#compare-both-exact-observe-crt-images-in-windows-sandbox--23-november-2026)
rebuilt both variants from one snapshot. The DLL was present in the
dynamic module sample and absent in the static sample. Both mapped
`ucrtbase.dll`. Installed loading and redistribution remain open.

The [linked PE hardening gate](../../tasks/build-optimization.md#linked-windows-pe-hardening-gate--21-november-2026)
now checks each emitted UI and Observe image before metadata acceptance or
export. The configured default Windows build passed all 32 rows. The
new check rejects the observed DEP-cleared counterexamples, binds both
images to export, and separates static declarations from the native
mitigation and installed MSIX gates.

The [EXE/PDB pair admission follow-up](../../tasks/build-optimization.md#configured-export-needs-exepdb-pair-identity--21-november-2026)
now binds both PDBs to the actual UI and Observe executables before export.
The configured Windows replay passed all 32 rows. Independent readback
matched the new pairs, and the live receiver refused both a wrong-role PDB
and an age-only mismatch with empty destinations. The [fixture follow-up](../../tasks/build-optimization.md#engine-and-service-fixture-symbol-admission)
extends the same checks to the service and Engine exporters. All four actual
Engine facade pairs passed fresh cross-link and independent readback. The
service exporter passed focused host controls and both configured service
roles cross-linked after the receiver admitted the fresh graph and source
checkpoint. Independent readback matched both actual service PE/PDB pairs.

The child composes one real, explicit managed-loopback Engine series with the
existing portable service invocation. Its first source stage changes neither
native service entrypoints nor the two inert executable defaults. It advances
actual acquisition/lifecycle wiring, not production service readiness or the
missing mapping issuer. This is an initial integration stage within P3, not a
replacement for the final real workers, secure IPC, broker and native exits.
The completed source child freezes readiness/activation, sticky Stop, physical
thread join, paired operation/cleanup failure handling and its exact local graph.
Do not repeat the inert lifecycle qualification or add another historical-field
wrapper as a substitute. Positive Engine-to-Core admission still needs the real
clock-effect/invalidation owner, finite mapping evidence and independent date/scale.

The [broker-owned raw adjustment observation](../../tasks/windows11-integration.md#broker-owned-raw-adjustment-observation--21-november-2026)
binds the existing Windows getter to the broker's acknowledged Running
transition in a selected fixture. Its receipt separates a bracketed read,
native failure and retirement under the original Stop and time guards. The
[paired QPC and FILETIME observer](../../tasks/windows11-integration.md#broker-owned-qpc-and-precise-filetime-observation--21-november-2026)
feeds the same fixture receipt through the existing guarded slot and passed
the selected read-only Windows Sandbox cases. Portable coordinate metrics
and Windows-only FFI metrics retain separate scopes. The
[broker power invalidation child](../../tasks/windows11-integration.md#broker-power-invalidation-of-an-in-flight-read--21-november-2026)
binds that selected receiving path to one subscribed observation context. The
[broker SCM time-change child](../../tasks/windows11-integration.md#broker-scm-time-change-and-renewable-raw-observation--22-november-2026)
wires renewable raw observation into the fixed Windows laboratory broker
entry. The Engine laboratory entry retains its control-only behavior. Continue
through the [broker SCM power child](../../tasks/windows11-integration.md#broker-scm-power-delivery-and-repeatable-observation--22-november-2026),
which binds delivered suspend and automatic resume to the same revision owner.
The [broker sampled-discontinuity child](../../tasks/windows11-integration.md#sampled-broker-clock-discontinuity--22-november-2026)
compares consecutive quiet brackets and retires a conflicting raw revision.
The exact 667-input child passed configured development and its selected
Windows read-only observation. The [live availability child](../../tasks/windows11-integration.md#live-broker-availability--22-november-2026)
adds an observed current-revision decision under the same serialized owner.
Its 668-input candidate passed configured development and its selected
Windows Sandbox control. The [private Engine–broker exchange](../../tasks/windows11-integration.md#private-enginebroker-availability-exchange--22-november-2026)
now connects a bounded request and reply to that owner in a same-process
fixture. Its 672-input candidate passed configured development and the
selected Windows Sandbox control. The [fragment receive child](../../tasks/windows11-integration.md#private-availability-frame-receive-progress--22-november-2026)
connects bounded partial input to the guarded receiver. The
[service poll child](../../tasks/windows11-integration.md#service-polling-during-a-private-frame-receive--22-november-2026)
advances the broker lifecycle while the frame is pending. The
[native pipe receive child](../../tasks/windows11-integration.md#native-private-pipe-receive-and-cancellation--22-november-2026)
adds Windows overlapped read and cancellation custody in the private
fixture. The
[native reply child](../../tasks/windows11-integration.md#native-private-pipe-reply-and-write-custody--22-november-2026)
connects the broker's response to the original Engine request with
checked write progress. The
[broker Stop child](../../tasks/windows11-integration.md#broker-stop-retains-native-pipe-custody--22-november-2026)
binds the selected native write to the original service worker and
holds its permit through terminal observation. The
[native caller identity child](../../tasks/windows11-integration.md#identify-the-native-private-pipe-caller--22-november-2026)
binds the selected request fragments to local identification-level
token evidence before broker dispatch. The
[client cutoff child](../../tasks/windows11-integration.md#client-cutoff-and-distinct-process-broker-pid-observation--22-november-2026)
checks current fixture ownership before request admission and after reply
correlation. The [native submission child](../../tasks/windows11-integration.md#guarded-native-client-fragment-submission--22-november-2026)
applies the current-owner guard to each paired request write and gives
each queued read one exact contiguous submission. The
[native reply provenance child](../../tasks/windows11-integration.md#bind-native-reply-completion-to-its-original-pipe--22-november-2026)
binds each physical read completion to the original writer before
assembly and rechecks the pair before returning availability. The
[SCM status child](../../tasks/windows11-integration.md#read-only-scm-status-for-the-connected-broker-proof--22-november-2026)
adds a retained, query-only service handle and a checked historical
Running PID observation. The
[retained-peer child](../../tasks/windows11-integration.md#retain-the-original-pipe-process-and-token-objects--22-november-2026)
ties the fixture's original connected pipe to query-only process and primary
token objects and checks the same handles after child exit. The
[shared process owner](../../tasks/windows11-integration.md#share-the-retained-windows-process-owner-with-the-broker-fixture)
now supplies that handle from the maintained Windows adapter and passed
the distinct-process test in the existing offline lab. The
[live package identity observation](../../tasks/windows11-integration.md#observe-the-package-full-name-of-the-retained-pipe-peer)
uses that same handle. The copied-out child and its parent independently
observed package absence. Installed identity and restricted-token checks
remain open. The
[broker request drain child](../../tasks/windows11-integration.md#broker-stop-retains-the-original-native-request-read--22-november-2026)
binds an in-flight native request and its cancellation to the worker's
existing Stop permit. Both exact selectors passed on the linked x64-v3
MSVC image in the admitted offline Windows lab. The runner's refusal of
two expected diagnostics was reconciled against the original output.
The completed-read control now waits for the original native event before
Stop and verifies exact-length discard without request dispatch. The
[broker presentation observation](../../tasks/windows11-integration.md#read-the-broker-process-mode-in-the-terminal-clock-receipt--22-november-2026)
records default Compatibility in its terminal Windows fixture receipt.
The [Engine process observation](../../tasks/engine-transport-pilot.md#observe-the-engines-own-windows-leap-presentation)
records the same setting from its own bounded ordinary Windows CLI
invocation. Installed broker behavior, native leap event behavior and
mapping qualification remain open.
The [broker reservation child](../../tasks/windows11-integration.md#reserve-the-broker-endpoint-through-service-stop--22-november-2026)
now holds the fixed local name in the actual broker `ServiceMain` from
preparation through explicit Stop release. Three selected Windows cases
passed, including client data-open refusal, collision and reacquisition.
The [broker accept child](../../tasks/windows11-integration.md#retain-the-broker-accept-through-stop--22-november-2026)
now queues a single accept under Running and retains its exact native
completion through Stop. The configured development checks, both role links
and seven selected Windows fixture cases passed. The
[completion wake child](../../tasks/windows11-integration.md#wake-the-broker-owner-on-accept-or-control--22-november-2026)
now couples the same native operation to the owner wait while retaining the
original deadlines and release requirements. Current development checks,
both role links and twelve selected Windows cases passed. Continue one
bounded inert availability exchange and genuine installed-peer proof under
S0.3/S3.2. The [retained peer image observation](../../tasks/windows11-integration.md#observe-the-executable-name-on-the-retained-pipe-peer)
now compares the literal image name in the same connected-process check as
the token, original cutoff and liveness checks. The ordinary Windows child
control refused a wrong image and accepted the original launch input. The
installed Engine must demonstrate access to the genuine broker process,
token and installed role under its restricted profile. The
[operation-bound wake and reply child](../../tasks/windows11-integration.md#bind-broker-wakes-and-reply-bytes-to-each-operation--22-november-2026)
ties completion hints to the queued accept and reply fragments to their
original frame. Both role links and thirteen selected offline Windows
fixture cases passed. The
[same-connection fixture](../../tasks/windows11-integration.md#carry-the-identified-request-and-reply-over-one-duplex-pipe--22-november-2026)
now carries an identified request and its correlated reply on the same
native duplex pipe. Two offline Windows selectors passed. The
[actual accept handoff fixture](../../tasks/windows11-integration.md#carry-the-observed-native-accept-into-the-guarded-duplex-exchange--22-november-2026)
takes that connection from the native accept record into the same
broker fixture permit. Four offline Windows cases passed, with the
fixed deny and cancellation neighbors. The
[fixed broker accept cutoff](../../tasks/windows11-integration.md#bound-the-fixed-broker-accept-with-the-service-owners-cutoff)
now shares the service owner's time and Stop checks. The four host
controls and one real Windows accept cancellation case passed. The
[owned first-read handoff](../../tasks/windows11-integration.md#carry-the-broker-connection-into-its-first-owned-read--23-november-2026)
extends the same permit and cutoff through native read retirement. Both role
links and seven offline Windows fixture cases passed. The
[first-read attribution child](../../tasks/windows11-integration.md#attribute-the-first-broker-read-before-availability-dispatch--23-november-2026)
now carries the exact attributed bytes into the guarded availability receiver
under the original cutoff. Three offline Windows selectors passed, including
the seven new attribution and dispatch histories. The
[same-pipe reply child](../../tasks/windows11-integration.md#return-the-guarded-broker-reply-on-the-original-pipe--23-november-2026)
sends the exact guarded reply back to the original fixture client. Linux
and Windows controls passed through write count, cancellation and retirement.
Continue from the installed-peer and pre-start requirements to qualify
effective restricted-Engine rights and installed request/reply admission.
The [selected-revision worker startup](../../tasks/windows11-integration.md#keep-a-dormant-acquisition-bound-to-its-selected-source-revision--23-november-2026)
refuses a same-address successor before admitting the original dormant
selection. Both focused fault controls and the restored loopback passed.
Combined development passed in both GNU modes with MSVC Clippy. The
[original service cutoff](../../tasks/windows11-integration.md#carry-the-original-service-owner-cutoff-through-ordinary-acquisition--23-november-2026)
now bounds the actual fixture worker's ordinary sends and reply
admission. Both causal faults and their restored controls ran. The
[protected cutoff entry](../../tasks/engine-transport-pilot.md#preserve-the-original-cutoff-through-managed-protected-acquisition--23-november-2026)
now preserves one owner deadline in the Windows EP1 worker. The native
facade passed expired refusal and the timely real loopback EOF neighbor.
The [startup observation guard](../../tasks/windows11-integration.md#observe-stop-before-starting-the-service-token-query--23-november-2026)
fences the token query when the startup clock read observes Stop. Continue
the existing protected supplier and installed worker handoff.
The [pending cleanup diagnostic](../../tasks/windows11-integration.md#report-a-failed-cleanup-while-broker-custody-remains-pending--22-november-2026)
preserves the earlier status failure and reports the unresolved close
in the live required memory route. Both GNU modes passed. External
Windows delivery during unresolved custody stays with W11-W08.
The retained wake libtest image lists all three pre-start selectors.
The
[SCM configuration child](../../tasks/windows11-integration.md#observe-configured-service-startup-before-provisioning--22-november-2026)
provides a separate query-only readback and exact two-role linked inputs
for the held pre-start MSIX probe. The
[unsigned S0.6 fixture package](../../tasks/windows11-integration.md#pack-the-disabled-service-s06-msix-fixture--22-november-2026)
binds those two images to disabled service declarations. Packing and
independent member readback passed. The
[bound package readback](../../tasks/windows11-integration.md#bind-unsigned-package-readback-to-the-recorded-makeappx-run--22-november-2026)
now checks the recorded input inventory, output digest and local ZIP records
on those exact unsigned bytes. The
[compressed block readback](../../tasks/windows11-integration.md#verify-the-compressed-blocks-of-the-unsigned-makeappx-fixture--22-november-2026)
checks the original package's declared block spans and refuses three metadata
discrepancies that the earlier fixture reader accepted. The
[XML encoding readback](../../tasks/windows11-integration.md#check-the-original-xml-encoding-during-unsigned-package-readback)
checks the original XML bytes and retains local CLI regressions. The
[ZIP directory readback](../../tasks/windows11-integration.md#check-the-original-zip-directory-and-footer-in-s06-readback--23-november-2026)
now independently confirms the single-disk directory and footer.
The [element-only XML readback](../../tasks/windows11-integration.md#refuse-character-data-in-element-only-unsigned-package-xml)
refuses unexpected text in block-map, content-type and manifest containers.
All three retained MakeAppx outputs passed, including the event-resource
profile. The
[SCM security child](../../tasks/windows11-integration.md#read-scm-service-owner-and-dacl-without-mutation--22-november-2026)
matched the separate owner and DACL readback on two existing offline
guest services. The
[SCM configuration identity child](../../tasks/windows11-integration.md#observe-the-configured-scm-binary-path-and-start-name--22-november-2026)
preserves the stored binary path and start name in the same bounded query as
the startup fields. Its Windows fixture matched both fields against WMI on
two reference services and refused both wrong-field controls. The
[configured privilege child](../../tasks/windows11-integration.md#observe-scm-configured-required-privileges--22-november-2026)
adds bounded raw `MULTI_SZ` observations through the same query-only handle.
The [configured SID-type child](../../tasks/windows11-integration.md#observe-the-configured-scm-service-sid-type--22-november-2026)
adds the stored DWORD through a separate bounded query. Portable checks and
scoped MSVC consumer compilation passed. The
[two-role pre-start selector](../../tasks/windows11-integration.md#observe-the-two-installed-s06-service-roles-at-pre-start--22-november-2026)
now composes those query-only handles for the two fixed installed fixture
keys. Its
[installed-image companion](../../tasks/windows11-integration.md#bind-disabled-scm-roles-to-their-installed-msix-images)
binds both SCM image paths and observed file bytes to the exact registration
and the approved signed artifact inputs. The strict path and file-handle
controls passed in the owned guest. The
[pre-start receipt join](../../tasks/windows11-integration.md#join-the-s06-installed-identity-and-pre-start-receipts)
passed its portable controls for exact run, artifact, process and actor
correlation and the original SCM transcripts. The installed supervisor and
signed lab run remain open. The
Windows-target source and focused query/close pairing control
passed. Its [scoped MSVC link and readback](../../tasks/windows11-integration.md#link-the-selected-pre-start-scm-observer--22-november-2026)
matched the PE/PDB pair and expected SCM query imports. The full fixture
now [links in private WSL scratch](../../tasks/windows11-integration.md#link-the-current-pre-start-probe-and-inert-service-roles--22-november-2026)
under the existing reserve and retains the current test image and both
fixed-role pairs. Native readback, installed identity and the provisioning
actor's access decisions remain open. The
[pre-start access probe](../../tasks/windows11-integration.md#observe-pre-start-service-access-for-the-proposed-provisioning-actor--22-november-2026)
prepares separate handle-acquisition observations for the required rights
and a standard-user denied configuration neighbor. The
[status-handle custody child](../../tasks/windows11-integration.md#hold-one-scm-status-handle-through-each-pre-start-observation--23-november-2026)
keeps the same SCM object across each pre-start row. Two offline Windows
controls passed. Installed role and actor observations still follow §7.5.
The [current pack-input stage](../../tasks/windows11-integration.md#stage-the-current-disabled-service-pack-inputs-in-wsl--22-november-2026)
binds the new roles, the seven payload files and the six retained SDK
inputs. The [maintained WSL stage](../../tasks/windows11-integration.md#publish-the-disabled-service-pack-inputs-as-one-tree--22-november-2026)
now publishes those inputs and the inventory together. A real file-size
failure leaves the final slot absent and permits a retry. The historical
archive correctly refuses the new payload identity. The
[earlier unsigned lab package](../../tasks/windows11-integration.md#pack-the-current-disabled-service-input-set-in-the-offline-lab)
passed native MakeAppx and independent archive readback, including the
missing-logo and crossed-payload controls. The
[23 November relink and pack](../../tasks/windows11-integration.md#relink-and-pack-the-current-disabled-service-fixture--23-november-2026)
binds both current role images and the matching observer.
Test signing, installation and actor-bound native observations remain held
under §7.5.
The [direct-MSIX branding candidates](../../tasks/windows11-integration.md#prepare-direct-msix-branding-pngs--22-november-2026)
provide three exact base PNGs from the approved artwork for the separate
product package. The [Windows build handoff](../../tasks/windows11-integration.md#bind-base-artwork-to-the-windows-build-handoff--22-november-2026)
now exports their exact bytes when selected and binds them to the same
checked generation as both linked images. All 35 configured WSL cross-build
rows passed in that checkpoint. The [checked authoring paths](../../tasks/windows11-integration.md#bind-the-selected-artwork-paths-to-checked-msix-authoring)
now bind each selected base PNG to its exact manifest field before export.
The [scale and target-size artwork export](../../tasks/windows11-integration.md#export-scale-and-target-size-msix-artwork--23-november-2026)
passed the configured Windows cross-build and independently matched all 51
exported files to their pinned bytes, dimensions and manifest roles.
The [executable icon resource probe](../../tasks/windows11-integration.md#probe-the-executable-icon-resource-before-gui-linkage--23-november-2026)
linked five neutral sizes in a resource-only PE and independently refused
missing or substituted image leaves. The same five sizes now link into
the actual GUI in a private Windows-target build. The checked image
preserves the ordinary version, manifest and imports, and removing the
resource restores the original executable bytes. The final product
profile and native shell selection retain their own admission.
[Provisional GUI link](../../tasks/windows11-integration.md#link-the-provisional-icon-into-the-actual-gui--23-november-2026)
The [offline MakePri run](../../tasks/windows11-integration.md#index-the-51-msix-artwork-variants-in-the-offline-lab--23-november-2026)
indexed all 51 files in one lab PRI. Independent readback checked the three
logo resource families and refused the native dump with one missing variant.
The [checked Properties and unsigned assembly fixture](../../tasks/windows11-integration.md#bind-package-properties-and-the-artwork-pri-in-an-unsigned-assembly-fixture)
exports the canonical metadata, package logo and explicit integrity setting.
The final Windows cross-build emitted the same fragment as the native pack input.
MakeAppx accepted the exact fragment with the artwork and PRI in an unsigned
inert fixture, and refused the wrong-case enforcement value. Native
installation, final identity and the production closure retain their exits.
The checked Properties fragment now also requires Trusted Launch
`true`. MakeAppx accepted the exact unsigned fixture and refused a
malformed Boolean in the same namespace. Signed-catalog and installed
enforcement remain separate.
[Trusted Launch authoring](../../tasks/windows11-integration.md#require-trusted-launch-in-the-checked-properties-fragment--23-november-2026)
The [private authoring export](../../tasks/windows11-integration.md#retain-checked-msix-authoring-alongside-the-linked-images)
retains the original checked inputs and generation receipt next to both
linked images. It passed the full Windows cross-build and the exact export
readback. The [relocated handoff readback](../../tasks/windows11-integration.md#verify-the-relocated-direct-msix-build-handoff--23-november-2026)
checks all 61 real exported files and keeps all production roles unadmitted.
The [ArtworkLab stage and pack](../../tasks/windows11-integration.md#verify-the-maintained-artworklab-staging-and-unsigned-package)
uses that exact handoff to stage 54 lab payload files. Separate readback
matched every file in the unsigned native package. The malformed
Trusted Launch control failed at the expected manifest field.
The [combined unsigned lab package](../../tasks/windows11-integration.md#pack-the-linked-slint-ui-with-both-disabled-laboratory-services)
now carries the linked Slint UI, both disabled laboratory services and
the checked artwork and PRI in one MakeAppx output. Independent readback
matched all 58 archive entries and the native packer refused the invalid
service startup declaration. The [maintained combined stager](../../tasks/windows11-integration.md#stage-the-combined-artworklab-package-from-pinned-inputs)
reproduces all 56 authored bytes and rejects crossed role evidence before
publication. Direct PE readback on the archive keeps runtime provider
admission open. The signed installed experiment retains its own
package and prerequisites.
The [publication check](../../tasks/windows11-integration.md#confirm-the-original-staged-tree-at-the-requested-package-path)
requires the requested path to name the original staged tree and
retains uncertainty and cleanup diagnostics after rename.
The [UI startup DLL search](../../tasks/slint-gui-handoff.md#configure-the-default-dll-search-before-slint-backend-selection)
sets the fixed Application Directory and System32 default before Slint
backend selection. The [startup path observation](../../tasks/slint-gui-handoff.md#observe-the-loaded-modules-at-slint-window-startup)
records the original process's 39 paths and a separate exact Common
Controls check. Installed dependency admission stays under WIN-3/WIN-4
and CHECK-16.
The [UI execution manifest](../../tasks/windows11-integration.md#embed-and-verify-the-ordinary-ui-execution-manifest)
now reads back `asInvoker` and `uiAccess=false` from the linked image.
The [Windows handoff publication](../../tasks/windows11-integration.md#publish-the-checked-windows-build-handoff-as-a-single-tree)
publishes both image pairs, selected authored inputs and the receipt as
one tree. Fault controls distinguish an absent, retryable slot from a
completed rename with unconfirmed path or durability.
Complete assembly still needs the product roles and approved identity and
activation inputs. Verify the effective UI token after installed activation.
Final package PRI binding, native resource selection and appearance, and
complete assembly remain open. Observe resource choice through the installed
application and shell. The documented inbox unpackaged resource path supplies
string lookup without the required scale context, and the standalone MRT Core
path requires the Windows App SDK runtime.
Actual SCM delivery, the calibrated forward-step envelope and correction
acknowledgement have their own exits. Qualify finite error,
drift and full-exchange validity before Engine admission. Production recovery
still needs ownership inputs, a qualified consumer and installed service evidence.

The [Phase reference chronology repair](../../tasks/s1.3-source-selection-readiness.md#phase-reference-projection-chronology--22-november-2026)
refuses a genuinely future batch before the Core phase producer consumes
its credit. The old-source regression failed and the corrected candidate
passed ordinary and optimized tests, both target Clippy checks and the
changed-file GNU line threshold. The [current phase-plan mutation run](../../tasks/s1.3-source-selection-readiness.md#current-phase-plan-mutation-results--22-november-2026)
completed all 497 variants with a 99.06% raw viable score and no timeouts.
The [separate report-only adjudication](../../tasks/s1.3-source-selection-readiness.md#phase-file-report-only-adjudication--22-november-2026)
admits the three exact equivalents and closes this file's GNU fixture gate at
317/317. The original wrapper failure and all raw results remain available.
The six other owners' predecessor evidence retains its scope. The later
[seven-owner union](../../tasks/s1.3-source-selection-readiness.md#complete-the-current-seven-owner-phasestep-union--23-november-2026)
qualifies the current GNU fixture mutation scope. Production Engine-to-Core
admission still needs the mapping and uncertainty trial.

The [fixed-window actuator feedback trajectory](../../tasks/s1.3-source-selection-readiness.md#fixed-window-actuator-feedback-trajectory--22-november-2026)
drives an independent quantized actuator with the actual Core controller output.
Fresh fitted observations distinguish measured phase from the earlier delivery
estimate. Both signs and the no-effect neighbor pass the focused GNU optimized
test. A detached receipt substitution fails the independent phase assertion.
This closes the selected simulated trajectory. Production admission and the
remaining controller and native qualifications retain their separate exits.

The [adaptive actuator feedback trajectory](../../tasks/s1.3-source-selection-readiness.md#adaptive-actuator-feedback-and-ambiguous-delivery--22-november-2026)
drives the actual controller with a nonzero baseline and independently
quantized delivery. Fresh fits replace drifted phase accounting. The known
second delivery and permanent acknowledgement-loss branch pass on both signs
in the focused GNU optimized run. Reporting lost acknowledgement as proven
no effect fails the selected control. The native actuator and production
mapping retain their existing prerequisites.

**Published qualified source child — 17 November 2026, `238b9ae`:**
[Managed logical-source provenance](../../tasks/engine-transport-pilot.md#managed-logical-source-provenance--implementation-contract--17-november-2026)
continues S2.1/W11-W01 from signed `72b4ae5`. The mapping supplier contract is
settled; a genuine finite-error/invalidation issuer is still absent. Preserve
that hold and implement the ready actual source-identity prerequisite instead:
retain the real managed catalogue source through final facts publication and
independently check it at series/address-round receiving owners. Unmanaged
laboratory facts have no managed identity. Source identity supplies no clock or
configuration revision, mapping, authentication, independent vote or eligibility.
Its [development results](../../tasks/engine-transport-pilot.md#managed-source-provenance--development-results--17-november-2026)
now pass three focused controls and all13 development lanes on `744f6ea2…`:
257 default/491 EP1 cases in each ordinary/optimized mode,83 doctests per graph,
GNU/MSVC check/Clippy and GNU rustdoc. Original compiler/lint failures remain
recorded. Current reader/source/helper/roster admission now passes812 physical
inputs,175 Python controls and strict policy, with independent no-weakening
review against `72b4ae5`. Fresh timely sampler controls pass under their separate
bounded admission clock; the old late result gains no credit. Five actual external
compiler controls now pass: four intended private-construction/mutation/default/
conversion refusals and one executed legal consumer. Fresh257-case instrumented
execution passes all five90% line gates (95.37–100%); the complete catalogue has750
variants. All four changed-owner95% gates pass independent adjudication with zero
unresolved survivors/timeouts. Unchanged session reuse is explicit. The selected
GNU source checkpoint is qualified; publication review is separate. Keep public
campaigns closed. Parent Core/Engine, native and production exits remain open.

Remote `428bf9a` and its production-event-logger/service/notification refinements are adopted without
changing the605-input Rust/configuration candidate. W11-W08 keeps its staged
logging owner and future delivery exits; it does not reschedule this Core/Engine
checkpoint. Metric preparation uses the separately bounded, reviewed v2 child;
the earlier unarmed preparation clock and incomplete disposition remain recorded.

**Current bounded product child:** the [installed numeric-source configuration
contract](../../tasks/engine-transport-pilot.md#installed-numeric-source-configuration--implementation-contract--17-november-2026)
is frozen under S2.1/W11-W01, CHECK-6/11/21/27. Source implementation adds explicit
authority-owned install/expected-snapshot replacement of a checked, complete
three-endpoint laboratory definition. Actual managed producers capture its revision;
final guarded effects and original receiving owners enforce that relationship.
Parallel sessions and reordered/subset address rounds share it. Replacement
preserves committed history, charged work and all KoD records/floors. Source,
configuration and restriction revisions remain distinct. These new bytes have
no inherited `744f6ea2…` metric pass. The first development
attempt stopped before compilation at the post-snapshot disk floor, with zero
lanes executed and clean observer closure. Reclaim obsolete artifacts before retry;
retain the original clock and failure. Public metric campaigns stay closed.
Named-source/trust/calendar and genuine association/key-generation integration,
mapping/calibration/invalidation and positive production Core admission remain
separate prerequisites; this laboratory definition replaces none of them.

**Development closeout:** the integrated606-input product `23c91549…` now passes
all13 lanes:267 default/501 EP1 cases in each ordinary/optimized mode,89 doctests
per graph, GNU/MSVC compiler/Clippy checks and GNU rustdoc. The ten focused
controls also passed on their earlier pre-lint candidate. Actual current full
selections include all ten. Original disk, import and lint failures remain
recorded. A separately reviewed900-second cumulative extension kept the original
clock, thresholds and resource guards; the original3600-second allowance remains
incomplete. The extension's full attempt4 passed with joined observer/custody.
The existing source-policy role now admits the complete47-helper closure,
267/501/89 raw identities and actual producer/budget lineage:179 reader controls,
real819-input physical admission and bootstrap strict policy pass. A demonstrated
current-source legacy-format downgrade was repaired through behavioral RED and
GREEN; exact clock arithmetic remains strict and the original closeout metadata
is retained alongside its coherent derived record. Current external compiler
checks pass all five cases. All 267 instrumented tests ran and the five line
gates passed (95.31% to 100%). Independent review reconciled all 797 generated
descriptors. [All five cohorts completed](../../tasks/engine-transport-pilot.md#current-configuration-mutation--session-gate-passed).
Session and address round passed. Source policy, Library and Series retain their
raw failures. Independent review identified six supported equivalence candidates
and three source-policy test gaps. The [setup receiver regression](../../tasks/engine-transport-pilot.md#setup-receiver-regression--18-november-2026)
caught the three survivors and the previously caught guard variant. The
[final selected GNU checkpoint](../../tasks/engine-transport-pilot.md#installed-configuration--final-selected-gnu-checkpoint-18-november-2026)
on `0910c474…` passes all 13 development lanes, current reader admission,
five 90% line gates and five 95% mutation gates. The mutation reconciliation
uses 419 retained causal witnesses and four current fault executions, with
368 compiler-unviable variants and six equivalents. Keep original raw failure
receipts and closed public campaign admission. The
[source-owned KE Preview development checkpoint](../../tasks/engine-transport-pilot.md#source-owned-ke-preview--development-checkpoint--18-november-2026)
now passes its 14 selected GNU/MSVC compiler, lint and host test lanes, including
the 64-history issuer model and actual worker lifecycle checks. The independent
[W11-W01 cutoff correction](../../tasks/engine-transport-pilot.md#unmanaged-send-cutoff--w11-w01-boundary-verification)
withholds the real unmanaged send when the completed software bracket reaches
its deadline. The earlier lower T1 and late return facts remain historical.
The combined source passes all 14 selected lanes with 270 default and 517 EP1
cases per mode. The next [protected-send and Preview boundary checkpoint](../../tasks/engine-transport-pilot.md#protected-send-capture-and-preview-boundary-qualification--18-november-2026)
preserves that source behavior and rejects a diagnosed reversed protected-send
bracket before the adapter. Current EP1 re-admission binds 519 ordinary cases
and 90 doctests. Thirteen GNU line gates and the selected Preview-target
mutation gate pass for that source. The
[one-guard protected send checkpoint](../../tasks/engine-transport-pilot.md#protected-send-under-one-control-guard--18-november-2026)
now shares the original Control guard across cookie archive and actual send.
All 14 development lanes and 13 GNU line gates pass on the newer candidate.
Reconcile current per-file mutation owners against the 680-descriptor
catalogue and prepare the explicit source issuer and current endpoint lease.
Platform timestamp suppliers and native/production gates remain open.
The [expanded Core and Engine verification checkpoint](../../tasks/engine-transport-pilot.md#core-properties-and-engine-guard-sensitivity--18-november-2026)
also retains exact adaptive/Step properties, a scripted guard sensitivity
control and 373 reader cases. The
[retired protected reply child](../../tasks/engine-transport-pilot.md#retired-protected-reply-cookie-commit--18-november-2026)
now retains replacement custody through runtime/socket retirement and checks
the original receipt and current authority before publishing the pool.
Continue selected-owner mutation work and the explicit managed source issuer
and endpoint lease. Keep the platform/native and production boundaries.

The [exact-eight ledger controls](../../tasks/engine-transport-pilot.md#exact-eight-cookie-boundary-controls--18-november-2026) drive the two capacity
bounds identified by the first complete 183-variant cohort. Re-execute
the selected ledger campaign under its exact current candidate. The
[selected GNU ledger checkpoint](../../tasks/engine-transport-pilot.md#selected-gnu-ledger-mutation-qualification--18-november-2026) now catches all four
exact-eight variants. Exact admission of the other ten as equivalent
passes the 95% selected ledger gate while retaining both raw failures.
The [managed protected endpoint lease](../../tasks/engine-transport-pilot.md#managed-protected-endpoint-lease--development-and-line-checkpoint--18-november-2026)
now passes the combined development lane and selected GNU line checkpoint.
The issued revision and exact negotiated endpoint bound the send and the
retired cookie commit, including Stop and independent epoch changes.
The [Known Step interval control](../../tasks/s1.3-source-selection-readiness.md#known-step-noninteger-active-interval-control--18-november-2026)
exercises exact rounding through the same checked Core owner.
The [GNU association campaign](../../tasks/engine-transport-pilot.md#selected-gnu-association-mutation--18-november-2026)
passes its selected gate on the managed-lease predecessor. The
[pending-request ownership successor](../../tasks/engine-transport-pilot.md#protected-pending-request-ownership--18-november-2026)
binds the actual sender to the outstanding reply and passes Engine development,
fresh line gates and scripted Windows verification. Continue current mutation
owners and the [retired first-request successor](../../tasks/engine-transport-pilot.md#same-association-authenticated-successor--18-november-2026).
The scripted request-level commit earns prior-authentication evidence
and carries one original allowance. The [retired DENY decision](../../tasks/engine-transport-pilot.md#retired-protected-deny-decision--18-november-2026)
charges each receive, preserves ordinary reply handling and commits exact
source and endpoint restrictions under the original Control. The
[joined worker fixture](../../tasks/engine-transport-pilot.md#joined-protected-deny-and-datagram-observation--18-november-2026)
preserves the historical decision through later Stop, normal join and
abnormal retirement. The [datagram active-target assessment](../../tasks/engine-transport-pilot.md#datagram-active-target-mutation-review--18-november-2026) passed on that exact predecessor. The [checked application span](../../tasks/engine-transport-pilot.md#checked-application-capture-span--18-november-2026)
now retains the original local placement and age provenance in the
measurement path, with focused and full development checks. The [plain reply cutoff]
(../../tasks/engine-transport-pilot.md#plain-reply-final-processing-cutoff--w11-w01) now uses the original
deadline at the final pilot and series decision, with captured expiry and
receive accounting regressions. The
[combined Core and Engine development checkpoint](../../tasks/engine-transport-pilot.md#combined-core-and-engine-development--18-november-2026)
adds the protected RATE and pre-cookie eligibility controls, passes the
19 configured development lanes, and re-admits the closed KE roster.
The [current GNU line and inventory checkpoint](../../tasks/engine-transport-pilot.md#protected-rate-and-send-eligibility-line-coverage--18-november-2026)
passes all 13 line gates at 91.01% or higher and lists 749 mutation descriptors.
The [four-worker datagram readback](../../tasks/engine-transport-pilot.md#four-worker-protected-datagram-mutation-review--18-november-2026)
passes its 21/21 active-target scope on the same product. The failed 21/23
GNU score and earlier stopped runs remain recorded.
The [plain capture chronology child](../../tasks/engine-transport-pilot.md#plain-pre-send-capture-chronology--w11-w01)
passes full development and closed KE re-admission on its new candidate.
The [same product's source-policy metrics](../../tasks/engine-transport-pilot.md#capture-order-source-policy-metrics--18-november-2026)
bind 856 generated descriptors and all 276 default GNU test identities.
All five line gates pass at 95.54% or higher. Both public mutation
campaigns stay closed. Current KE metrics, independent source-policy
mutation qualification and Windows runtime qualification remain open.
Genuine TLS/CNG/UDP, date, scale, trust and quality suppliers retain their gates.

The [original receive bracket cutoff](../../tasks/engine-transport-pilot.md#original-receive-brackets-and-final-cutoff--w11-w01)
now covers plain reply decisions and guarded retired protected controls. Both
causal failures and their healthy controls were observed. Integrated
`27026b88` passed 19 development lanes and 1,853 named executions. Its
[fresh GNU metrics](../../tasks/engine-transport-pilot.md#original-receive-bracket-gnu-metrics--18-november-2026)
pass all five source-policy and 13 KE line gates. The catalogues retain
857 and 749 generated descriptors, respectively. The [current datagram
mutation](../../tasks/engine-transport-pilot.md#original-receive-bracket-datagram-mutation--18-november-2026)
passes at 21/21 on the active target after fresh MSVC compile refusals for the
two Windows-only replacements. The raw GNU failure at 21/23 remains recorded.
The [Library trial](../../tasks/engine-transport-pilot.md#original-receive-bracket-library-mutation-interruption--18-november-2026)
passed its 367-case baseline, then stopped after six variant timeouts under
reclaim pressure. It retains the partial results and the consumed budget.
Other per-file mutation outcomes and native qualification remain open.
Preserve the exact historical results and both closed campaigns.

The [managed KoD receive chronology](../../tasks/engine-transport-pilot.md#managed-kod-receive-chronology--18-november-2026)
now prevents a reversed original bracket from changing plain managed policy.
The private protected successor also refuses a reversed or future trailing
reading before policy publication. The exact integrated `703fb8c4` product
passed 19 development lanes and 1,861 named executions. Fresh GNU metrics
execute 279 default and 554 EP1 cases, clear all 18 line-coverage gates, and
bind 862 default and 749 KE descriptors. Current per-file mutation and Windows
runtime qualification are open. Earlier metric outcomes retain their own
candidate and scope.

The [protected receive debit](../../tasks/engine-transport-pilot.md#protected-known-receive-debit--focused-continuation)
charges a current, consumed datagram rejected for capture order through the
original Pending budget. Final credit retires the request and coalesces
recovery at the original cutoff. Candidate `43abe808` passed all 19 combined
development lanes and 1,863 named executions. Both closed roles admitted its
actual source and receipts. Fresh metrics and Windows runtime qualification
have their own exits.

The [historical receive-to-commit age diagnostic](../../tasks/engine-transport-pilot.md#historical-receive-to-commit-age-diagnostic--focused-continuation)
on `f3c9a305` passed focused writer and CLI controls. The unavailable measurement
can carry the interval between the original ordered receive bracket and
commit. All 19 combined Core and Engine development lanes passed with
1,867 named executions. Both closed roles admitted the actual source, helpers
and receipts. Fresh metrics and Windows runtime qualification remain open.

The [ordinary protected receive bracket](../../tasks/engine-transport-pilot.md#ordinary-protected-receive-bracket--w11-w01)
now retains both original readings through the charged, authenticated receipt
decision. Expired or unordered captures cannot publish a receipt or install
replacement cookies. The exact `e8ef1377` product passed the focused controls
and all 19 combined lanes with 1,869 named executions. Both role bindings
remain closed. Fresh GNU coverage passed all 18 selected line gates, and
the inventories contain 871 default and 759 KE descriptors. The per-file
95% mutation and Windows runtime gates remain open.

The [application capture placement diagnostic](../../tasks/engine-transport-pilot.md#application-capture-placement-diagnostics--w11-w01)
records bounded elapsed placement in both plaintext measurement branches
when all original capture readings through commit are ordered. It preserves
the separate receive-to-commit age and the existing measurement decision.
The exact `978691a8` product passed the focused controls and all 19 combined
lanes with 1,869 named executions. Both role bindings remain closed.
The [plain Windows writer tests](../../tasks/engine-transport-pilot.md#plain-capture-placement-windows-writer-tests--w11-w01)
passed both bounded loopback cases after exact 254-name discovery on the
observed ordinary-user host. The [actual native observe witness](../../tasks/engine-transport-pilot.md#actual-observe-cli-capture-bracket-witness--w11-w01-19-november-2026)
ran the current staged release image with two controlled IPv4 loopback peers
in an owned Windows guest. Both measured peer spans fit the matching Engine
bounds on the shared QPC clock. Both reports remained ineligible with no
mapping. External calibration, production admission, complete native
qualification and current coverage and mutation gates remain open.

The [source-scale declaration](../../tasks/engine-transport-pilot.md#source-scale-declaration-on-the-installed-revision)
binds explicit scale provenance to the actual laboratory configuration
revision. The actual protected reply owner refused publication after a
scale-only replacement. All 19 combined development lanes
passed on `5fc32aac…` with 1,909 named executions. Both readers admitted
the current development evidence with campaigns closed, and all 458
combined reader and dependency-graph controls passed. The affected
per-file metrics remain open. Trusted date,
calibrated mapping and production eligibility still require actual
suppliers.

The [managed authenticated LI report](../../tasks/engine-transport-pilot.md#original-authenticated-leap-indicator-in-the-managed-report)
retains the original peer claim beside the committed source configuration
even when measurement is unavailable. On `8a5ca1e8…`, the forced-zero
control failed the LI=1 assertion and all six restored EP1 cases passed.
GNU and MSVC-target Clippy and the selected Rustdoc lanes passed. Current
profile rebinding, metrics, native exchange and end-to-end leap admission
remain separate.

The [Windows adjustment observation](../../tasks/engine-transport-pilot.md#windows-adjustment-mode-observation-around-acquisition)
reaches the actual bounded observe invocation and retains both raw reads
around acquisition. Candidate `bfc89aa8…` passed seven focused lanes and
separate native default and opt-in loopback cases on build 26100. The
native read reported equal words and mode with mapping unavailable.
Its [combined development checkpoint](../../tasks/engine-transport-pilot.md#combined-adjustment-development-checks)
passed all 19 lanes and 1,925 named executions. Current role rebinding,
metrics, physical uncertainty, date and mapping admission remain open.
The [offline TLS checkpoint](../../tasks/s0.1-crypto-feasibility.md#offline-guest-startup-and-temporary-trust-interruption)
retains the observed untrusted refusal and independently verified store
and scratch cleanup after the confirmation deadline. The [five-case native
fixture](../../tasks/s0.1-crypto-feasibility.md#five-case-offline-windows-ke-and-protected-udp-checkpoint)
passed the three verifier refusals, healthy KE, and healthy protected UDP
on its pinned Windows images after correcting the collector's process wait.
Guest trust restoration was verified. Production measurement admission,
SAC-enabled operation and release qualification stay open.

The [ordinary TLS clock provider](../../tasks/engine-transport-pilot.md#checked-ordinary-tls-certificate-time-provider)
now refuses pre-Unix-epoch readings through the configured Rustls callback.
MSVC Clippy, exact links and the Windows callback/projector controls passed
on `6a11abbe…`. The unchecked conversion control reproduced the panic.
The [certificate-bearing Windows pair](../../tasks/engine-transport-pilot.md#certificate-bearing-windows-clock-refusals-and-shutdown-attribution)
then observed `Handshake/LocalClock` and `Handshake/Certificate(Issuer)`
through the real Engine transport. It exposed a duplicate shutdown error
from Rustls's cached failure. Both native cases pass on the repaired
`b4c3ddff…` product with their original causes and no duplicate shutdown
error. Current metrics and genuine date/mapping suppliers remain open.

The [transport-fault Windows adjudication](../../tasks/engine-transport-pilot.md#transport-fault-windows-mutation-adjudication)
ran the complete 39-descriptor registered selection on that same product.
All 19 runnable variants failed causal assertions, 20 were compiler-unviable,
and the restored 18-case baseline passed. The Windows viable score is
19/19 with zero survivors or timeouts. Current Windows line coverage,
ungenerated behavior, canonical role admission and production/native
qualification remain open.

The [Engine receive-effect chronology checkpoint](../../tasks/engine-transport-pilot.md#engine-receive-chronology-at-policy-commit-and-recovery-boundaries)
binds managed plain KoD effects to the reserved send, protected cookie
publication to the accepted receipt, and count-refusal recovery to the full
original receive bracket. Candidate `555a6a07` passed six focused cases
and all 19 combined lanes with 1,875 named executions. Both closed roles
admitted the physical results. The [current GNU metrics](../../tasks/engine-transport-pilot.md#engine-receive-chronology--gnu-metrics-and-retirement-mutation)
pass all 18 selected 90% line gates and the retirement file's 95% mutation
gate at 45/45 viable catches, with eight compiler refusals. The current
inventory has 875 default and 765 EP1 descriptors. The [datagram and scripted
Windows checkpoint](../../tasks/engine-transport-pilot.md#engine-receive-chronology--datagram-mutation-and-scripted-windows-ep1)
closes the datagram file's active-target gate at 21/21 viable catches. It
retains the raw 91.30% GNU result and two exact MSVC compiler refusals.
Native Windows discovery matched 537 names and all 279 scripted KE cases
passed. The [Windows default checkpoint](../../tasks/engine-transport-pilot.md#engine-receive-chronology--scripted-windows-default)
matched 254 names and passed all twelve exact cases, including the plain
KoD chronology control. Live providers, remaining per-file mutation checks
and genuine Engine-to-Core acquisition remain open.

The [automatic-resume checkpoint](../../tasks/engine-transport-pilot.md#automatic-resume-invalidation-in-the-windows-observe-cli)
connects a Windows notification to the actual observe invocation's
control watch through a separate native platform leaf. The Windows-target
Clippy and release link pass. All three existing unsafe-code prohibitions
remain in force. This advances the invalidation side of W11-W02 and S2.1.
The [Windows resume smoke](../../tasks/engine-transport-pilot.md#windows-resume-registration-and-close-smoke)
confirms native registration and explicit close on its tested source. The
[suspend continuation](../../tasks/engine-transport-pilot.md#suspend-and-automatic-resume-invalidation)
routes a delivered pre-suspend event through the same one-shot callback and
retains automatic resume. The focused checks and Windows CLI cross-link pass.
Physical event delivery and calibrated mapping remain open.

W11-W02 also owns the native leaf's separate 90% executable-line and
95%-per-critical-file mutation exits. The [portable slot checkpoint](../../tasks/windows11-integration.md#w11-w02-portable-resume-slot-metrics--19-november-2026)
passes its GNU line gate and catches the only viable generated slot variant.
The [Windows continuation](../../tasks/windows11-integration.md#w11-w02-windows-callback-and-subscription-observations--19-november-2026)
passes the real registration, close and repeated-attempt smoke and all six
native leaf tests in both ordinary and instrumented builds. The
[implicit Drop continuation](../../tasks/windows11-integration.md#w11-w02-implicit-drop-and-viable-mutation-results--19-november-2026)
caught both viable Windows adapter variants on its predecessor. The
[current typed failure and instrumented close checkpoint](../../tasks/windows11-integration.md#w11-w02-instrumented-close-and-typed-failure-handling--19-november-2026)
passes the two Windows line gates at 115/126 and 78/79. It observes actual
registration, close and implicit Drop plus forced Rust-side failure status
handling. Its fresh Windows adapter mutation inventory records two viable
catches and eight compiler refusals. Physical delivery and actual native
fault observation remain with W11-W02. The one-attempt-per-process
constraint remains with W11-W05/S3.1.
The [integrated leaf readback](../../tasks/windows11-integration.md#w11-w02-scoped-metrics-on-the-integrated-source)
carries forward the two selected line and mutation results after matching
their source, test, toolchain and dependency inputs.

The [integrated development and closed KE re-admission](../../tasks/engine-transport-pilot.md#integrated-development-and-closed-ke-re-admission)
passes 19 development lanes and the exact KE reader controls. Its
GNU inventory contains 765 descriptors across 13 owners, including 217 for
the ledger. The [current ledger checkpoint](../../tasks/engine-transport-pilot.md#current-protected-ledger-line-coverage-and-chronology-retry)
passes the GNU line gate at 96.62%. The first 36-descriptor partition caught
the three targeted prior survivors and retains two test timeouts and one raw
survivor with scoped equivalence review. The ledger owner must resolve the
timeouts and account for the other 181 descriptors under the existing 95%
per-file gate. The [timeout diagnosis and remaining selection](../../tasks/engine-transport-pilot.md#ledger-timeout-localization-and-remaining-selection)
locate the unexpected Cargo rebuilds and prepare the exact five remaining
groups. The [Windows KE CLI power observer](../../tasks/engine-transport-pilot.md#windows-ke-cli-power-observer)
binds suspend/resume notification to the original invocation's Stop. Four
focused GNU cases and both target Clippy checks pass. The [integrated
checkpoint](../../tasks/engine-transport-pilot.md#windows-ke-cli-integrated-re-admission)
passes all nine affected lanes and current closed KE re-admission. GNU ran
565 cases per ordinary and optimized mode and 90 doctests. On staged tree
`d405c8c3` at `ed62028`, the [post-pull KE verification](../../tasks/engine-transport-pilot.md#post-pull-ke-windows-execution-and-ledger-metrics)
records 775 listed descriptors and exact parity for all 217 ledger variants.
All 284 scripted Windows KE cases passed, with exact discovery and confirmed
job cleanup. The current GNU ledger line gate passes at 96.62%. The next
37-descriptor ledger group completed its 655-case baseline and records 14
behavioral catches and 23 compiler refusals, with zero survivors or timeouts.
The ledger still needs the four other groups and chronology adjudication
for its whole-file gate. Physical power delivery, live provider and the
genuine mapping supplier remain open.

The [managed Protected report checkpoint](../../tasks/engine-transport-pilot.md#managed-protected-report-preserves-the-joined-numerical-result)
preserves the exact joined result or refusal through the existing Windows
report. The production caller's absent profile still produces `Unavailable`.
Five focused cases and all nine affected integrated lanes passed on
`d5c97eb7…`, with 567 ordinary and optimized cases per mode, 90 doctests
and current closed KE re-admission. The exact staged native run passed all
286 scripted KE cases and confirmed cleanup. Current enumeration lists 775
variants, including all 217 exact ledger identities and 25 datagram
descriptors requiring current comparison. The affected owner metrics
remain open, with both public campaigns closed.

The [ledger coverage and return checkpoint](../../tasks/engine-transport-pilot.md#managed-protected-ledger-coverage-and-cookie-return-defenses)
passes all 13 selected GNU line gates on `d5c97eb7…`. Group 03 caught
31 of 31 viable variants. Group 04 retains two survivors, 20 catches and
15 compiler refusals. The corrected test-only candidate `f5aea33a…`
passes all nine affected development lanes and exact closed-role admission.
Its fresh listing matched all 775 earlier descriptors and rendered diffs.
Both retained mutant changes trigger the intended capacity assertions in
focused controls. The budgeted two-descriptor generated follow-up, other
ledger groups and chronology timeouts remain open.

The [controlled KE fixture continuation](../../tasks/s0.1-crypto-feasibility.md#current-ordinary-host-parser-and-standalone-fixture-preparation)
records four passing host parser checks and an unresolved guest inventory.
The exact standalone vendor is available. The private lock replay needs
current bookends and an admitted quota before fresh standalone graph
admission. Real TLS exporter, store and handoff evidence remain open
alongside calibrated Engine-to-Core admission.

The exact [two-descriptor generated continuation](../../tasks/engine-transport-pilot.md#cookie-return-generated-continuation-and-cargo-timing-diagnosis)
selected both intended changes. Its unmodified baseline rebuilt Cargo
dependencies and timed out before either variant. The historical
Build-to-Test witness reached the chronology error without the rebuild.
Both original chronology timeouts and the latest baseline timeout remain
open. Current evidence retains the cumulative allowances and an exact
closeout reader for incomplete baselines. The
[retired reply acceptance-time witnesses](../../tasks/engine-transport-pilot.md#retired-reply-acceptance-time-witnesses--19-november-2026)
caught both isolated ledger comparison faults at the actual commit decision
and live pool assertion. This focused evidence carries zero generated credit.
The chronology allowance has 11 whole seconds remaining.

The Windows [managed Protected power observation](../../tasks/engine-transport-pilot.md#managed-protected-power-observation-at-the-submission-boundary)
shares the real worker reservation and original Stop handle with the
observed KE path. Stop before commit refuses publication and late Stop
retains joined history. On product `3633aa2d…`, the configured GNU coverage
lane ran 568 cases and passed all 13 line gates. The ordinary-user Windows
cohort matched 546 discovered names and passed 284 flat and three fixed
nested cases, with 14 confirmed teardown observations. Physical power
delivery and production provider/transport qualification remain open.
The [completed worker mutation selection](../../tasks/engine-transport-pilot.md#managed-protected-power-checkpoint-coverage-and-windows-execution)
caught 12 of 14 viable variants (85.714%). The 95% gate remains open.
Two Windows-only variants survived on GNU and each reached its expected
MSVC compiler refusal. Their GNU outcomes retain zero additional credit.

The [managed KE currentness child](../../tasks/engine-transport-pilot.md#issued-source-currentness-through-ke-transport)
checks the issued source definition at TCP connect and TLS adapter
boundaries. An obsolete definition blocks the next operation and prevents
a stale success from being returned. The original deadlines and first
failure stay intact. The guard spans no blocking operation.
On `e7671174…`, all 13 GNU line gates passed. The
[transport-fault run](../../tasks/engine-transport-pilot.md#current-transport-metrics-and-reached-sensitivity-gaps)
left 22 misses and two timeouts. Three targeted successor controls now
detect their exact GNU-active member faults. The whole-file 95% gate
remains open.

The [managed Protected successor](../../tasks/engine-transport-pilot.md#managed-protected-successor-through-real-loopback)
exercises both UDP legs in the Linux test fixture. Actual join preserves
the authenticated DENY or the stale-source refusal and the original
debits. The integrated closed role passes nine development lanes
with 576 cases per EP1 mode, 90 doctests and 199 reader controls.
The [Windows successor checkpoint](../../tasks/engine-transport-pilot.md#managed-protected-successor-over-windows-loopback)
passed both native cases on build 26100. It covers the actual two-leg IPv4
UDP path, joined DENY and stale-source refusal with scripted establishment.
The [native TLS/CNG successor](../../tasks/engine-transport-pilot.md#managed-protected-successor-with-native-tls-and-cng)
passes a bounded offline Windows case with both legs under one KE, one
replacement-cookie transfer, joined DENY and verified guest trust cleanup.
This covers the exact test-only journey. Production source selection,
installed-service trust, calibrated mapping and current metrics remain open.
The [initial authenticated restriction](../../tasks/engine-transport-pilot.md#apply-an-authenticated-restriction-to-the-initial-managed-request)
now uses the actual bounded invocation's retired first request. Dedicated
first-leg RATE, DENY, RSTR and stale-definition controls pass with the
existing successor neighbors in both GNU test modes. The denial cases
observe exact post-send floors and distinguish the direct records from
unrelated policy. Native qualification and current metrics remain open.
The [Windows facade continuation](../../tasks/engine-transport-pilot.md#accept-a-first-request-terminal-restriction-in-the-windows-facade)
now accepts the joined first-request restriction with the original endpoint,
configuration and one-send evidence. The regression and exact Windows-target
link passed. The [first-request peer](../../tasks/engine-transport-pilot.md#prepare-the-authenticated-first-request-deny-peer)
now checks one protected request, one DENY reply and the original exit
observation. Its portable socket controls passed. The
[certificate-free pair preflight](../../tasks/engine-transport-pilot.md#first-request-deny-pair-certificate-free-windows-preflight)
accepted the exact linked peer and facade, joined controller syntax,
CPU admission and offline share guards. The
[first-request controller rebind](../../tasks/engine-transport-pilot.md#rebind-the-first-request-deny-controller-to-the-retained-pair)
binds the controller to the retained association-aware pair. The exact
rendered bytes passed the held-file parser in the same offline guest. The
[authenticated first-request exchange](../../tasks/engine-transport-pilot.md#observe-one-authenticated-first-request-deny-in-the-offline-guest)
then passed with one send, exact source and shared endpoint refusal and
zero extra datagrams. Both children and all captures retired, and the
physical trust inventory returned to baseline. This closes the selected
laboratory case on the retained pair. Current-file metrics and production
acquisition qualification remain open.
The [review follow-up](../../tasks/engine-transport-pilot.md#follow-up-to-the-0498765-implementation-review)
retains the certificate-bearing Windows refusals, raw adjustment reporting
through acquisition and cleanup failures, and joined leap/scale history.
The exact GNU and Sandbox cases and eight targeted fault controls passed
within their scopes. The [current Engine baseline](../../tasks/engine-transport-pilot.md#current-engine-development-baseline-and-closed-role-admission)
passes all 19 lanes and rebinds both closed roles to the 619-input candidate.
The selected GNU KE coverage lane passes all 14 line gates. The refreshed
889-descriptor catalogue requires exact mutation reconciliation. Renew
default-graph metrics and continue the bounded per-file work under their
existing owners and admission requirements.
The [managed TLS cleanup repair](../../tasks/engine-transport-pilot.md#managed-tls-cleanup-preserves-separate-failures)
distinguishes the original transport latch from an independently observed
shutdown failure. Its native stale-revision case reproduced the duplicate
on the predecessor and passed on the repaired image. A failure originating
during the certificate-bearing close drain remains a separate case.
The [source-scale guard](../../tasks/engine-transport-pilot.md#original-source-scale-constrains-experimental-arithmetic)
uses the configuration originally sealed for each exchange. The managed
plain and joined protected controls pass, retaining packet and history
facts when a smeared declaration refuses the unsmeared experiment.
Current per-file qualification and production mapping remain open.
The [current Engine metrics checkpoint](../../tasks/engine-transport-pilot.md#tls-and-source-scale-closed-role-and-gnu-metrics)
binds the TLS and source-scale repairs to the exact 620-input product from
`d1ec8a8`. Both closed readers pass all 211 controls. GNU instrumentation
passes all five default and 14 EP1 line gates on 288 and 585 cases.
Enumeration lists 880 default and 889 EP1 descriptors. The 217 ledger
descriptors match the prior complete inventory. Current mutation outcomes
still require per-file reconciliation, and `measurement.rs` and
`transport.rs` retain their separate gates. The healthy protected public
facade case links for MSVC. Its Sandbox preflight stopped below the
Windows memory floor before native execution or trust changes.
The [protected elapsed-placement checkpoint](../../tasks/engine-transport-pilot.md#protected-elapsed-placement-and-focused-wsl-qualification)
retains the original application send/receive bracket bounds in the joined
protected report. Its 620-input product `8f98bdae…` passes all 19 WSL
development lanes with 1,945 named executions. Both closed role readers
admit the exact candidate, with 212 focused controls passed. The same product
links for MSVC in WSL. Its [healthy Sandbox exchange](../../tasks/engine-transport-pilot.md#managed-protected-public-probe-in-the-offline-sandbox--20-november-2026)
passes actual TLS/KE, one authenticated protected UDP reply, joined collection
and verified temporary trust restoration on the exact fixture.
The [current affected-file metrics](../../tasks/engine-transport-pilot.md#elapsed-placement-metrics-on-the-staged-source)
pass all three 90% line gates. The datagram active-target result catches
26/26 viable mutants and preserves the separate incomplete GNU result.
The [managed report active-target result](../../tasks/engine-transport-pilot.md#managed-report-active-target-mutation-result--20-november-2026)
catches 49/49 viable mutants on the same placement product. Measurement's
whole-file mutation gate remains open. The [managed Preview observer repair](../../tasks/engine-transport-pilot.md#managed-preview-power-observation--20-november-2026)
now connects the original Windows Preview invocation to the shared power and
worker lifecycle. Its focused WSL checks pass on working product `d0a05f35…`.
All 588 GNU EP1 cases pass in each of ordinary and optimized modes. The first
optimized build stop retains its incomplete result alongside the scoped retry.
The [selected GNU line readback](../../tasks/engine-transport-pilot.md#preview-power-line-and-generation-readback--20-november-2026)
passes both affected 90% files and enumerates 221 descriptors. Current role
admission, per-file mutation and the separately identified final-guard controls
remain open.
The [protected pending retirement child](../../tasks/engine-transport-pilot.md#protected-receive-retirement-on-pending-policy-changes--20-november-2026)
uses the original request's source and endpoint watches to retire quiet stale
work. Its first isolated behavior run passes seven exact cases after three
reached predecessor failures. The final formatted `f9309a2b…` candidate passes
eight exact cases, including the separately reproduced timer/latched-Stop
ordering issue, and GNU/MSVC-target Clippy. A seeded cleanup omission fails the
new Preview projection assertion. The changes are integrated in the working
tree. The affected selection passes 288 default ordinary cases, 594 EP1 cases
in each ordinary and optimized mode, and 91 EP1 doctests.
The [protected receive debit after Control withdrawal](../../tasks/engine-transport-pilot.md#protected-receive-debit-after-control-withdrawal--20-november-2026)
now charges known and unknown extents to the original Pending request when a
read consumed a datagram before Stop or expiry. The Control refusal blocks
packet staging and preserves the original terminal reason. Four predecessor
cases reproduced the accounting error. The integrated `acc427ae2…` product
passes 11 focused EP1 cases and GNU/MSVC-target Clippy. The integrated
GNU selection passes 600 cases per EP1 build mode and 91 EP1 doctests.
The full combined WSL producer passed 19 lanes and 1,973 named executions.
Both closed roles admit that exact receipt and all 212 reader controls
passed. The [current GNU coverage and catalogue](../../tasks/engine-transport-pilot.md#current-protected-receive-coverage-and-mutation-catalogue--20-november-2026)
passed all 19 registered file-line gates and the separate EP1 source-policy
observation. The current 71-descriptor datagram cohort passed the 95%
generated gate at 26/26 viable after the exact MSVC-target compiler refusal.
The original GNU exit 2 and 26/27 raw result remain recorded. Continue
the remaining critical-file cohorts and the affected Windows runtime checks.
The [current Windows link](../../tasks/engine-transport-pilot.md#current-protected-receive-windows-link-and-sandbox-admission)
emitted and checked the exact Engine test EXE and PDB in WSL. The offline
Sandbox's measured interactive token has Administrator enabled. Ordinary-user
execution of the prepared certificate-free roster still needs a qualified
launch path and actual completion evidence.
The [current ledger accounting partition](../../tasks/engine-transport-pilot.md#current-ledger-receive-accounting-mutation-partition)
records ten behavioral catches, one compiler refusal and two Test timeouts
across 13 variants. Both timed variants fail through isolated exact unit
witnesses with healthy and restored controls. The raw timeouts and the
226-descriptor whole-file gate remain open.
The [final-known-frame regression](../../tasks/engine-transport-pilot.md#final-known-frame-after-control-withdrawal)
now exercises Stop, expiry and their combined precedence at the last receive
credit. All 11 selected cases and GNU/MSVC-target Clippy passed on test-only
`0eb50c7f…`. The isolated retirement omission left the request Pending in all
three new cases. The healthy final-frame case passed and all four passed after
restoration. The working tree contains the tested change. The [affected EP1
development run](../../tasks/engine-transport-pilot.md#final-frame-affected-ep1-development)
passes isolation, 603 ordinary and 603 optimized cases, and 91 doctests on
the same candidate. The [managed loopback fixture](../../tasks/engine-transport-pilot.md#managed-loopback-deadline-for-ledger-mutation)
now bounds both Engine legs with one four-second window. The two previously
timed-out ledger variants fail at that deadline through the real loopback
consumer. Both healthy cases and restored controls pass on `0495021f…`.
The [combined checkpoint](../../tasks/engine-transport-pilot.md#combined-final-frame-and-loopback-checkpoint)
passes all 19 lanes and 1,979 named executions on `a0df3abd…` after
extracting the checked fixture deadline setup to satisfy MSVC Clippy.
Both closed roles now readmit the exact physical receipt, with 212
reader controls and strict workspace policy passed. The [current ledger observation](../../tasks/engine-transport-pilot.md#current-ledger-line-gate-and-17-variant-generated-partition)
passes the 90% line gate at 96.62% and matches all 226 descriptors.
The current selected run catches all four viable variants out of 17,
including both earlier accounting timeouts. Thirteen compiler refusals
were verified in raw diagnostics. Continue the exact disposition and
execution work for the whole-file 95% gate. The original timeout
records remain part of the evidence.
The [historical ledger replay](../../tasks/engine-transport-pilot.md#historical-ledger-replay-and-current-guard-review)
adds five complete current catches. Three further tests were interrupted by
the native overall deadline, and the attempt retains its incomplete status.
Recovery preserved raw outcomes and retired the owned backing. Historical
reuse and seven reviewed equivalence proposals require their exact admission
before the complete 95% gate can close. A reviewed cumulative 250-second
amendment then completed all three interrupted variants with their intended
Capacity, Endpoint and Ticket failures. The earlier outcomes remain recorded.
The [stale-debit regression](../../tasks/engine-transport-pilot.md#stale-receive-debit-and-actual-pending-successor)
is integrated on `3609043e…` after healthy, exact fault and restored controls,
GNU/MSVC Clippy, 604 ordinary and optimized EP1 cases, and 91 doctests.
The [combined source checkpoint](../../tasks/engine-transport-pilot.md#stale-debit-combined-source-checkpoint)
now passes all 19 lanes and 1,981 named executions. Both closed roles admit
the exact new receipt after 212 fresh reader controls and strict workspace
validation. The new graph delta and historical lineage have independent
review. The [current continuation](../../tasks/engine-transport-pilot.md#current-native-selection-and-final-ledger-controls--20-november-2026)
now meets the ledger's selected GNU 95% generated-mutation criterion through
the independently reviewed 226-row union: 145 catches, 74 compiler-invalid
dispositions and seven equivalents. This combines retained causal witnesses
with three fresh executions; no fresh whole-file campaign or native score
is claimed. The line gate is qualified unchanged-source reuse. Continue the
other critical-file and production exits from these bindings.
The [earlier certificate-free Windows image](../../tasks/engine-transport-pilot.md#current-certificate-free-msvc-link-and-dispatch-preflight)
retains its `a0df3abd…` cross-link and 20-case preparation scope. Current
continuation repairs the exact scripted/manual native partition, passes 87
portable controls and all 17 four-image MSVC build checks. The source-derived
581-name roster retains all 20 preceding selected cases inside 313 ordinary
scripted KE cases. Three nested cases remain separately mandatory and five
manual fixtures remain explicit. The first ordinary-user main-Windows attempt
matched all 581 names and retained 192 successes before its inherited cohort
deadline. The reviewed paired child/event timer repair then passed 93 portable
controls, all 17 rebuild steps, all 313 ordinary and three nested Windows
cases, with complete supervision and job/stream/event cleanup. The first
timeout remains incomplete; five manual fixtures and full-native qualification
stay separate. This closes the bounded scripted checkpoint.

The next product source child is the reviewed
[explicit non-test protected invocation](../../tasks/engine-transport-pilot.md#next-bounded-non-test-protected-invocation--20-november-2026):
freeze the checked API/result/parser boundary, then implement maximum two
protected operations through the actual Native producer and joined external
consumer under one original KE/deadline/budget. Keep the current one-shot API,
correlated-only versus authenticated control distinction, delayed NTSN handling,
and honest recovery-unavailable result under the one-KE cap. No shipped polling
policy, recurring recovery, provider adoption or measurement eligibility follows.
The [successor restriction dependency](../../tasks/engine-transport-pilot.md#successor-restriction-admission-and-focused-verification--20-november-2026)
now distinguishes correlated and authenticated controls through the existing
scripted receiver and its retired policy transaction. Focused GNU execution
and GNU/MSVC Clippy passed. The [separate NTSN receive path](../../tasks/engine-transport-pilot.md#successor-ntsn-receive-and-retirement--20-november-2026)
now preserves pending work and the first observation through adapter retirement.
Its 578 ordinary cases, 16 focused optimized cases and both target Clippy lanes
passed. The [first-receipt worker checkpoint](../../tasks/engine-transport-pilot.md#first-protected-receipt-through-worker-join--20-november-2026)
now retains first history through physical join beside success, refusal or
unwind in the controlled receiver. The joined cases and 20 focused optimized
checks passed. The [explicit Windows protected successor](../../tasks/engine-transport-pilot.md#explicit-windows-protected-successor-and-joined-report--20-november-2026)
now connects the separate one-KE Native plan and retains the first receipt,
the admitted NTSN and actual work through physical join. Its GNU ordinary
and focused optimized controls and both target Clippy lanes passed. The
external facade cross-linked against the normal Engine libraries. The
[owned native DENY pair](../../tasks/engine-transport-pilot.md#successor-peer-through-joined-client-exit--20-november-2026)
passed with real KE and two protected exchanges. The
[native ordinary and NTSN successor cases](../../tasks/engine-transport-pilot.md#ordinary-and-ntsn-successor-peer-controls--20-november-2026)
also passed with the same Engine inputs. Each peer observed no extra
datagram through the joined client exit, and the fixture stores returned
to baseline. The [current successor line observation](../../tasks/engine-transport-pilot.md#current-successor-line-observation--20-november-2026)
passed all nine selected GNU EP1 line gates after adding joined report
and refusal controls. The [fresh response inventory](../../tasks/engine-transport-pilot.md#current-protected-response-mutation-inventory--20-november-2026)
contains 77 descriptors. The [full GNU response campaign and header controls](../../tasks/engine-transport-pilot.md#complete-gnu-response-campaign-and-control-header-tests--20-november-2026)
passed its 705-case baseline and caught 45 of 47 viable variants. Both
unresolved survivors exposed missing version and mode refusal assertions.
The test-only revision rejected both exact variants in focused replay.
Its [revised GNU EP1 response gates](../../tasks/engine-transport-pilot.md#revised-gnu-ep1-response-line-and-mutation-gates--20-november-2026)
passed at 47/47 viable variants and 232/237 executable lines. A separate
[authenticated-control plaintext check](../../tasks/engine-transport-pilot.md#authenticated-successor-control-plaintext-check--20-november-2026)
passed five selected GNU EP1 cases and both target Clippy lanes. It
exercises empty authenticated DENY, a valid tag with a refused inner
field, and wrong-key refusal through the response parser. Continue the
remaining protected receive qualification and production supplier and
lifecycle exits.
The [joined application-bounds child](../../tasks/engine-transport-pilot.md#joined-protected-application-bounds--20-november-2026)
retains each original elapsed interval through normal or abnormal
completion. Its final seven focused cases, 91 doctests and both target Clippy
lanes passed; all 615 instrumented cases cleared both changed-owner
line gates. The first 154-row managed mutation attempt retained one
LI=0 projection survivor and 34 unfinished descriptors at its time cap.
The LI=1/2 refinement catches the exact original fault, and the
constructor-transfer control catches an added nanosecond through genuine
join. The completed 154-row reconciliation retains 67 generated catches,
84 compiler refusals and three raw timeouts; its conservative 67/70
(95.71%) includes all three in the denominator. Each timeout also has an
exact reached causal witness. The original native runs remain incomplete;
independent review accepts the separately scoped Managed active-target gate.
The datagram run completed all 120 descriptors and its full baseline.
Its 33 native catches, 84 compiler refusals across the selected targets,
and three exact causal witnesses retain distinct evidence classes.
Independent review accepts the separate datagram active-target gate at
36/36 viable, with zero raw kill credit for the causal witnesses. The
two-owner historical-bounds checkpoint is complete within that scope.
Preserve the original raw GNU failure and Windows collector parser failure.
Continue with the original local wall readings and monotonic brackets
through the genuine joined receiver, before any mapping-issuer claim.
That [source child](../../tasks/engine-transport-pilot.md#original-application-readings-through-joined-projection--in-development)
passed format, both target Clippy lanes, nine ordinary/optimized cases and
91 doctests at `d334d20a…`, including the genuine unequal-wall managed case.
The `413288ff…` continuation retains original authenticated peer T2/T3
alongside those local captures. Format, both target Clippy lanes, ten ordinary
and ten optimized controls, and 91 doctests passed. A genuine joined-consumer
swap control catches reversed T2/T3 with healthy/restored and zero neighbors.
After repairing the private wrapper's listing-limit and raw-export retention
errors, all 615 instrumented cases passed; direct LLVM review accepts both
current file line gates at 937/970 and 405/424. Fresh inventories contain
121 datagram and 156 managed variants. All 20 configured external-facade
MSVC/v3 cross-build checks also passed, with physical scratch retired and no
Windows execution claim. Both current per-file mutation gates now pass through
an independently reviewed complete 277-row union: managed 70/70 viable and
datagram 36/36, with 171 compiler refusals earning zero kills. Seventeen
variants and each exact 706-case baseline were freshly executed; 260 historical
observations were reused only after compiler/caller/oracle-context review.
All six prior timeout faults were caught in those fresh subsets. Original raw
GNU failures and the Windows collector failure remain recorded. A fresh-context
judge accepts this bounded current two-owner checkpoint, not a new full
277-variant or native campaign. The earlier metrics retain their original
`16dc06b6…` scope. Positive numerical output still needs the genuine suppliers
below. Further historical-field wrappers do not supply that missing authority.
The production measurement and Core admission boundary still needs an issuer
with finite calibration bounds and effective invalidation, plus independent
date and scale context. The
[W11-W01 reference trial](../../tasks/windows11-integration.md#w11-w01-application-timing-reference-trial--20-november-2026)
specifies the positive and refusal observations. It awaits an admitted
independent reference and fixed uncertainty budgets.
That reference gates the native trial and positive qualification.
Continue source work on the actual local-clock supplier while preserving
the distinction between local wall coordinates and independently trusted
peer date/era evidence.
The [broker adjustment continuation](../../tasks/windows11-integration.md#withdraw-the-broker-observation-when-raw-adjustment-changes)
withdraws the current observation when either raw adjustment word or its
mode differs across successive captures. The
[failed-getter guard](../../tasks/windows11-integration.md#withdraw-the-sampled-broker-revision-on-a-failed-getter--23-november-2026)
withdraws the previously observed raw revision when a required read fails.
The [broker invocation fence](../../tasks/windows11-integration.md#withdraw-the-broker-revision-at-terminal-invocation-failure--11-december-2026)
also withdraws the installed revision when the lifecycle owner fails before
its next sampling poll or Stop. A connection-only cutoff leaves it current.
The [paired Engine timing guard](../../tasks/engine-transport-pilot.md#check-the-original-clock-readings-between-the-protected-jobs--11-december-2026)
also refuses observed adjustment changes between two otherwise stable joined
jobs. The original receipts and spent work remain available.
The [original job QPC containment](../../tasks/engine-transport-pilot.md#require-original-windows-job-qpc-containment--11-december-2026)
checks each packet span against its own job's opening and closing Windows
brackets. The [FILETIME follow-up](../../tasks/engine-transport-pilot.md#check-original-job-filetime-containment-at-joined-receiving--11-december-2026)
also checks the original wall values at both edges. Typed refusal withholds
the affected span and retains the original receipt and send history.
GNU joined and MSVC-target checks passed. The
[timing facade's FILETIME witness](../../tasks/engine-transport-pilot.md#preserve-typed-filetime-refusals-through-the-timing-facade--11-december-2026)
now reports the original receipt or pair refusal on stderr before timing
output. Portable writer and guarded Windows-target build checks passed.
Native refusal-to-output and qualified full-span mapping remain open.
The [managed joined peer-timestamp check](../../tasks/engine-transport-pilot.md#refuse-unspecified-peer-timestamps-at-the-managed-join--11-december-2026)
refuses an unspecified receive or transmit timestamp before ordinary time
admission. It retains the original authenticated history and checked
timing observations. Both GNU and Windows-target profiles passed their
configured development checks.
The [joined protected receipt](../../tasks/engine-transport-pilot.md#retain-authenticated-peer-quality-claims-on-joined-receipts--23-november-2026)
retains the original peer quality claims. The [conditional quality calculation](../../tasks/engine-transport-pilot.md#compute-declared-nominal-quality-on-joined-protected-receipts--25-november-2026)
uses those claims with the same receipt's conditional measurement.
The physical reference and full-exchange validity still gate positive
Engine-to-Core admission.
The earlier four generated fixture replay outcomes retain their own
candidate; the current selected GNU ledger disposition is recorded above.
The [guarded terminal timing](../../tasks/engine-transport-pilot.md#managed-protected-guarded-terminal-timing)
now reaches the joined managed Protected report alongside the original
packet-admission age. Nine renewed EP1 lanes and 199 reader controls
passed. The [current GNU coverage and managed report selection](../../tasks/engine-transport-pilot.md#guarded-terminal-timing-gnu-coverage-and-managed-report-selection)
covers the previous Engine product. The original 13 line gates passed
and the first managed-report instrumented run failed at 94/201.
The [shared managed report projection](../../tasks/engine-transport-pilot.md#managed-preview-and-protected-report-consumers)
now exercises actual joined Preview, refusal, cleanup and collection
results. The renewed GNU managed-file gate passes at 193/213.
The [complete current KE catalogue](../../tasks/engine-transport-pilot.md#current-complete-ke-mutation-catalogue)
lists 879 descriptors across 14 owners, including the same 83
managed descriptors. The [current Managed Preview checkpoint](../../tasks/engine-transport-pilot.md#current-managed-preview-selected-file-qualification)
passes all nine EP1 development lanes, 194/213 executable lines
and the selected-file 95% mutation gate. Independent adjudication
accounts for 44 retained behavioral catches, four focused current
witnesses, 33 GNU compiler refusals and two active MSVC compiler
refusals. The original GNU timeout and raw result remain incomplete.
The [current KE worker checkpoint](../../tasks/engine-transport-pilot.md#current-ke-worker-selected-file-qualification)
passed 271/285 executable lines and the selected-file active-target
95% mutation gate. The full GNU campaign retains its original timeout.
The [current datagram checkpoint](../../tasks/engine-transport-pilot.md#current-protected-datagram-selected-file-qualification)
passed 714/739 executable lines and the selected-file active-target
mutation gate at 26/26 viable. Both exact zero-delay faults failed in
the full GNU run. The original GNU exit 2 remains incomplete due to a
Windows-only descriptor that received a separate current MSVC compiler
refusal. Continue the current ledger partition and genuine supplier
work under their existing gates. The [current ledger checkpoint](../../tasks/engine-transport-pilot.md#current-ledger-gnu-coverage-and-group-05-raw-outcomes)
passes the current 1,115/1,153 line gate. Group 05 preserves its raw
17 catches, eight compiler refusals, seven survivors and five timeouts.
Focused exact receiver controls now witness all five timed variants;
seven independently reviewed equivalence candidates await admission.
The [last ledger partition and receiver witnesses](../../tasks/engine-transport-pilot.md#final-ledger-partition-and-current-receiver-witnesses)
record current group 06 at 21 catches, eight compiler refusals and four
timeouts, with all four exact receiver witnesses subsequently observed.
The [current chronology replay](../../tasks/engine-transport-pilot.md#current-chronology-reversal-witnesses)
reaches both intended reversed-bracket failures. The [generated
cookie-return pair](../../tasks/engine-transport-pilot.md#current-generated-cookie-return-pair)
passes on the current baseline with two behavioral catches. The full
217-descriptor ledger gate still needs caller/diagnostic reconciliation,
thirteen changed-context chronology counterparts and exact equivalence
admission. Historical failures and cumulative allowances stay recorded.
The [current four-row compiler readback](../../tasks/engine-transport-pilot.md#four-retained-ledger-compiler-refusals-reconciled)
reconciles four retained structural refusals with the integrated source.
The current GNU KE enumeration passed using an isolated work volume that
met the 7 GiB startup floor. Durable evidence stayed above its separate
4 GiB reserve. The ledger's current descriptor reconciliation remains open.
The [managed Windows EOF case](../../tasks/engine-transport-pilot.md#managed-protected-stale-revision-and-windows-loopback-eof)
now passes from stale source rejection through the current loopback
ClientHello, EOF and actual Job cleanup. Healthy TLS, live UDP,
calibrated mapping and invalidation retain their own gates.
The prior product also passed the bounded
[Windows handshake EOF observation](../../tasks/engine-transport-pilot.md#real-windows-ke-facade-loopback-handshake-refusal)
through the real facade. Healthy native TLS, live protected UDP,
fresh per-owner mutation and production Core admission remain open.

Both [strict standalone KE target policies](../../tasks/s0.1-crypto-feasibility.md#strict-standalone-ke-dependency-policy)
passed on private lock `68401c62…` after admitting the exact Syn duplicate
already scoped in the Engine graph. All 114 registry identities match.
The [standalone peer and client quality check](../../tasks/s0.1-crypto-feasibility.md#standalone-peer-and-client-quality-before-artifact-cross-link)
passed 12 actual lanes and 30 test executions after a narrow peer
ownership and lint repair. The [current healthy KE inputs](../../tasks/s0.1-crypto-feasibility.md#current-healthy-ke-inputs-and-fixed-windows-cross-links)
repair the four-byte fixture refusal and pass the renewed quality lanes.
Both fixed Windows EXE/PDB pairs passed cross-link and artifact readback.
The collector binds their exact images and current output. The
[current synthetic PKI](../../tasks/s0.1-crypto-feasibility.md#current-synthetic-offline-ke-pki-preparation)
passed offline signatures, strict name and chain, missing-CRL refusal
and key binding. The exact guest profile and healthy provider/TLS/UDP
gates follow.

The [canonical standalone integration](../../tasks/s0.1-crypto-feasibility.md#canonical-standalone-build-integration--19-november-2026)
now includes the admitted local native package and Engine edge in the committed
standalone lock, plus the two reviewed target policies. The stale lock's actual
frozen refusal and repaired GNU/MSVC graph, check and release builds passed.
All 199 Engine reader regressions pass and the unchanged product identity is
admitted. Native TLS, measurement suppliers and the separate native-leaf
qualification retain their open exits.

The [combined protected-peer and root graph checkpoint](../../tasks/s0.1-crypto-feasibility.md#combined-protected-peer-and-root-graph-admission--19-november-2026)
adds the opt-in protected loopback peer, integrates its standalone AES-SIV
edge, and verifies the complete default and EP1 root graphs against the
unchanged root lock. The graph validator admits the exact native lifecycle
integration test. Both standalone target policies and release links pass.
The root Engine EP1 ordinary, optimized and doctest lanes passed on
all 615 bound inputs. The five-case native collector passed its parser check
before the later [offline execution and restoration checkpoint](../../tasks/s0.1-crypto-feasibility.md#five-case-offline-windows-ke-and-protected-udp-checkpoint).
The [offline guest preflight](../../tasks/s0.1-crypto-feasibility.md#offline-guest-admission-preflight--19-november-2026)
pins all nine inputs and the offline launch profile. The initial prepared
guest had a default network route. The successful run used the replacement
offline guest with the x64 Visual C++ v14 runtime and effective isolation.

**Published preceding product child — 17 November 2026:**
[Managed restriction visibility](../../tasks/engine-transport-pilot.md#consumer-boundary-reinforcement--17-november-2026)
is implemented and development-verified on `861987c9…`. Source handles and managed
sessions expose actual separate source/endpoint restrictions and bounded,
payload-free diagnostics, without changing policy or granting permission.
Nine focused cases and the complete254/488/78 default/EP1 development selections
pass, including strengthened managed-session error/endpoint and elapsed-floor
assertions. The actual current reader and 170 controls pass; all five fresh 90%
line gates and the 731-descriptor catalogue are admitted. The195-source-policy
and47-session cohorts now pass unchanged95% gates with independent classification:
142 catches,100 genuine compiler-unviable variants and no survivors/timeouts.
The other three owners reuse their original resolved gates through the exact
489-descriptor source/caller/span bridge; no current all-five E0 gate is claimed.
Preserve all old failures and scores, closed public campaigns,
native/production prerequisites and the post-V1 formal deferral. This child
was published as `72b4ae5` after `305a855`. Its successor is the managed
provenance and installed configuration work above. Genuine date, scale, trust
and quality suppliers remain necessary for production Engine-to-Core admission.
The separate KE and native gates remain open.

**Active Engine continuation — 17 November 2026:**
[Selected-reply rejection accounting](../../tasks/engine-transport-pilot.md#selected-reply-rejection-accounting--17-november-2026)
passes development on `4703646b…` (605 product inputs): all twelve configured
lanes, 245 default/479 EP1 cases in each ordinary/optimized mode, 75 doctests per
graph, format and GNU/MSVC checks/Clippy. Six intended counter REDs and four
healthy neighbors establish the causal repair. The final Stop/invalidation and
managed-policy refusal branches charge the selected reply once without changing
deadlines, spent work, primary failure or historical completion. The later public
session zero-counter assertion was corrected through independent contract review;
all other reuse/retirement and no-extra-effect assertions remain.
The preceding B83 address-round checkpoint retains its development, fault controls
and partial cohort results. Its failed library observer stop and all earlier
failures remain recorded; historical scores do not qualify this changed candidate.
The [current five-owner results](../../tasks/engine-transport-pilot.md#selected-reply-accounting--current-five-owner-results--17-november-2026)
now execute on the freshly admitted 605-source/179-helper candidate, complete
245-case/75-doctest rosters and 704-variant inventory. All five unchanged 90%
line and 95% generated-mutation gates pass: 382 meaningful catches, 317 real
compiler-unviable variants and five reviewed equivalents; no timeout or unexpected
survivor. Independent integrated review accepts this bounded GNU checkpoint.
Main stays closed with empty
inventories. The source/roster/equivalence rebind passes 350 helper controls.
The [bounded default Windows child](../../tasks/engine-transport-pilot.md#current-default-windows-guardlifecycle-exit--17-november-2026)
also passes: 66 portable runner controls, 17 build checks, 219-name discovery
and eleven exact cases across 18 supervision observations. Its verified
three-file amendment is adopted. The original 120-second cleanup criterion
remains failed; exact staging cleanup completes under the recorded 360-second
same-clock continuation, with raw evidence retained and duplicate builds removed.
H02's [two-owner preparation](../../tasks/s1.3-source-selection-readiness.md#principalcombination-h02-preparation-and-discovery--17-november-2026)
now completes its [selected GNU fixture qualification](../../tasks/s1.3-source-selection-readiness.md#h02-final-selected-qualification--17-november-2026)
on `a35b710d…`: 362 helper controls, 612 ordinary cases/112 doctests and 612
instrumented cases pass. Principal line coverage is706/758 (93.1398%); combination
lifecycle is787/824 (95.5097%). All459 variants reconcile as285 catches,173
compiler refusals and one independently reviewed equivalent. Separate report-only
adjudication passes both unchanged95% per-file gates; original empty-E/native2
execution and failed wrapper remain incomplete and retained. No equivalent or
compiler refusal contributes kill credit. Four healthy/four runtime-fault
observations cover the raw-Garde sensitivity gap. Source-local reuse of eleven
compiler controls remains bounded; branch and broader Core exits stay open.
The [selected KE Request checkpoint](../../tasks/engine-transport-pilot.md#request-final-selected-gnu-qualification--17-november-2026)
now passes on605-input `a35b710d…`:479 instrumented cases,48/50 executable lines
(96%), and all6 variants as3 catches/3 compiler-unviable/zero survivors or timeouts.
The viable generated score is3/3 (100%), E0; compiler refusals add no kills.
The actual baseline is479 ordinary cases/75 doctests, including60 compile-only
examples. Public campaigns remain closed, all633 identities bound; historical
scores/E9 retain their original scopes. The first resource failure and late
coordinator closeout remain recorded; neither is rewritten as passing.
Next reconcile remaining KE owners against retained evidence. Fault's unchanged
27-descriptor cohort retains18 Windows-only survivors; a GNU repeat cannot close
that native gate. H02's debug0 permission does not extend to KE.
The main facade still supplies no numerical declaration; genuine
W11-W01 mapping issuance and date/scale/trust/quality suppliers remain prerequisites
for positive production Engine-to-Core admission. No substitute fixture grants it.
Preserve §6.5, original cutoffs/floors/custody, cumulative costs and separate
production/Core, native, hosted, release and formal-deferral exits. The runtime
correction is signed and published as `dc7938a`; the later qualification bindings
and records are signed and published as `305a855`. The complete publication
candidate passes428 Python cases, strict policy and secret checks. Two required
hosted checks were still expected when GitHub accepted that push through the
existing account bypass; publication establishes no hosted pass.
**Retained C2 qualification — 16 November 2026:**
[The KoD audit corrections](../../tasks/engine-transport-pilot.md#kod-audit-corrections--selected-qualification-complete--16-november-2026) complete the selected
five-owner GNU fixture checkpoint on product `0c7f5a6d…`: five executable-line
coverage gates exceed 90%; all five generated-mutation gates exceed 95%.
The complete 637-descriptor union contains 340 meaningful catches, 292 genuine
compiler-unviable variants, five independently justified equivalents, no Cargo
mutation timeouts and no unresolved survivors. Equivalents contribute no kills. Current
development retains 233 default/467 EP1 cases per build mode, 73 doctests per
graph and 347 tooling cases. The guarded terminal snapshot and complete EP1
roster repairs remain intact. Every failed child attempt stays recorded;
a mixed mutant's nested cleanup uncertainty earns no credit or acknowledgement.
This completes this bounded qualification phase, not Core/Engine production or
native integration. Continue the existing Engine-to-Core supplier and optional
KE qualification queue; re-admit changed inputs before its dependent campaigns.
Main campaigns remain closed with empty inventories. Preserve separate native,
branch, hosted, service/clock/package/release exits, unrelated holds and the
post-V1 formal deferral. Publication remains stage-only.

**Ordinary workflow resumed — 14 November 2026:** David subsequently instructs
“No need, just carry on work in our ordinary fashion”. Resume ordinary bounded
Core/Engine implementation and required verification through configured runners;
the temporary test/mutation hold in the preceding handoff is superseded. Preserve
all unrelated execution/ownership holds, stage-only publication and historical
failures. Start with the changed reader/trait/strict-policy controls, then prepare
the next Engine source/helper/roster/inventory admission. No old ledger resets,
hash-only admission or historical-score transfer.

The [focused hardening verification](../../tasks/engine-transport-pilot.md#focused-hardening-verification--14-november-2026)
passes 197 Python cases, all twelve selected pure-role compiler lanes and eight
rational doctests, closing the reader-fixture P2 within that scope. Its wrapper
failure remains recorded; same-source data-only completion adds no rerun or
mutation credit. The subsequent Engine admission and GNU line gates pass below;
these focused results do not replace the remaining per-file mutation gates.

**Preceding execution hold — 14 November 2026:** David's unified handoff carries
forward “Do not run tests and mutations checks - they are already green”. No
tests, mutation checks, compiler-control drivers or native scripted runners run
while this hold stands. The older execution instructions below describe future
work, not permission to execute it. Source-only continuation addresses
[AUDIT-BINDING-01 and the selected H11/H12 controls](../../tasks/engine-transport-pilot.md#unified-handoff-source-only-continuation--14-november-2026).
The expanded 133-case Python run's one failure and three errors remain
incomplete; its separate passing 11-case selection does not replace that result.
Keep the next Engine metric admission and campaigns held. Stage this bounded
source checkpoint without committing or pushing; retain all other holds.

**Additional owner handoff — 14 November 2026:** the bounded
[H01–H09 reconciliation](../../tasks/engine-transport-pilot.md#additional-contract-and-integration-handoff--14-november-2026)
retains the source and hosted dispositions.
H01/H04/H05 have source implementations. H02 equality, H03 production visibility,
H06 tray observation and H09 explicit EP1 CI changes have a preceding focused
source exit on `1cbddfb3`,
including actual structural/private-production compiler controls, GNU/MSVC
checks and independent review. H02's principal/combination metrics remain with
their separate owners. H07's broad ledger rewrite is deferred for lack of a
current demonstrated maintenance hazard. H08 has a proven local-only Actions
policy incompatibility and a reviewed pending [owner trust decision](../nevrotick-owner-decisions.md#64-hosted-actions-trust-policy--14-november-2026);
hold only its settings transition and dependent hosted acceptance, continuing
independent local work. Keep H08/H09 hosted acceptance open and continue the
bounded Engine product child below after staging. This source child supplies no old-score
transfer, native execution, new issuer, graph change or commit authorization.

**Main Windows test authorization — 14 November 2026:** David now permits
Core/Engine tests on his main Windows instance. Continue the existing
[Core qualification child](../../tasks/s1.3-source-selection-readiness.md#core-qualification-continuation-and-main-host-test-scope--14-november-2026)
and S2.2/EP3 ordinary-user scripted Engine tests through the configured runner.
Refresh the stale native test roster against the current source before execution.
This lifts the earlier native stop only for bounded tests: host clock, services,
registry, security/trust changes and elevation remain outside this scope. Other
fuzz/storage/UI holds, H08's pending Actions decision and post-V1 formal deferral
remain. Stage the completed checkpoint; do not commit or push.

**Completed selected Core checkpoint — 14 November 2026:** the
[V6 final qualification](../../tasks/s1.3-source-selection-readiness.md#v6-final-qualification--seven-selected-owners)
passes its seven-owner GNU fixture perimeter on 603-input product `7701e3b3`,
private policy `5e127c28`. All 720 baseline cases (608 ordinary/112 doctests),
seven 90% line gates, 3 legal/32 negative compiler controls, 21 validation
specimens and seven 95% per-file mutation gates pass. The 1,243 variants are
819 caught, 408 compiler-unviable and 16 exact reviewed equivalents, with zero
owner timeouts or unresolved survivors; equivalence adds no kill credit.

The first union's 90-second timeout remains incomplete. Its one reviewed
completion on the same frozen source passes in 156.470110368 seconds, peak
322,715,648 bytes. The unchanged ledger totals 9505.109141993/10,800 seconds,
including failures and both union attempts; no earlier receipt is adopted.
Ten outer workers/zero extra tokens and existing quality/resource limits remain.
Main's campaign flag stays false. V4/V5 retain their original scopes; branch
evidence, complete Core/P1 acceptance and production admission remain open.

**Current Engine child:** [truthful numerical CLI projection](../../tasks/engine-transport-pilot.md#numerical-cli-projection--development-checks-complete-14-november-2026)
is implemented on `05b1a35c`. Its 415 ordinary/415 optimized cases, 69 doctests,
GNU/MSVC Clippy, Windows-target check and all 43 compiler controls pass within
the recorded amended aggregate budget. Original history/custody survives output
failure; all rows retain prototype scope and no eligibility/freshness claim.
The facade still supplies no numerical declaration (`None`).

**Current Engine admission and line gates:** the
[current KE checkpoint](../../tasks/engine-transport-pilot.md#current-ke-line-gates-and-reviewed-catalogue--14-november-2026)
on 603-input product `0b7be101` passes 135 Engine Python cases, 415 ordinary/
415 optimized cases, 69 doctests, 43 history/projection plus six provider
compiler controls, both-target checks and all twelve 90% GNU file-line gates.
All 633 mutation descriptors reconcile with independently reviewed source,
diffs and canonical inventories. Their prospective policy bindings transfer
no score; campaigns remain false and equivalences empty. Both first-attempt
environment failures remain incomplete. The original admission ledger totals
872.278191260/3,600 seconds, including preparation and terminal cleanup.

The [current scripted Windows exit](../../tasks/engine-transport-pilot.md#current-scripted-windows-ke-exit--14-november-2026)
also passes: all 17 build/inspection steps, 14 actual supervisor observations,
393 independently predicted library names and 236 executed KE cases (233 flat
plus three exact nested). Cleanup is confirmed for every observation; the
separate ledger totals 254.184109996/1,200 seconds including terminal cleanup.
Full native provider/transport/product qualification remains separate.

**Current GNU scheduling correction:** the
[zero-token child](../../tasks/engine-transport-pilot.md#ke-jobserver-resource-child--14-november-2026)
now enforces six outer workers with zero extra shared tokens; the later reviewed
scratch-profile/early-disk guards pass all 309 affected helper tests after
retained RED, with unchanged foreign profiles and closed campaigns. No current
mutation has executed. Source/scratch inspection rejects
the proposed six-worker/768 MiB live-output combination: each independent target
is about 301–363 MB. Owner-requested retirement of obsolete audits and compiled
outputs recovers 3.59 GiB, leaving about 9.5 GiB available; current V6/KE evidence
and its actual dependencies remain intact.

The one-use 35-variant association resource canary is now **incomplete**: its
monitoring cycle exceeded the two-second sample bound during preparation,
before compiler/mutation execution. Five scans completed without a recorded
race; the evidence does not isolate which operation consumed the interval.
The failed unit exited and its cgroup is absent. Child pre-finalization limit
counters were zero; final external kernel counters were unavailable. No
resource-fit, concurrency or mutation pass follows. The disposable source copy
is deleted; raw failure and observer records remain.

The [observer source correction](../../tasks/engine-transport-pilot.md#observer-reporting-preparation--14-november-2026)
now passes 23 source-local controls after retained RED and independent review.
It preserves the strict bound and first failure; the corrected recipe remains
inert. These controls do not execute a live observer, Session or any mutant.

The subsequent [runtime setup preparation](../../tasks/engine-transport-pilot.md#runtime-setup-preparation-closeout--14-november-2026)
reaches its work cutoff before launch: four selected controls, zero executed.
The controller preflight refuses, with two source-ownership/finalization issues
still open. Conservative accounting closes at 1,502.492/1,500 seconds; preserve
the overrun and incomplete result, rather than resetting the allowance.

At that setup closeout the two source issues and all runtime checks remained
open; the later four-case result below records the changed disposition.
Do not automatically retry or expand the mutation cohort.
The seven-GiB disk/three-GiB output and 4.5-GiB RAM/six-GiB startup profile remain
source-admitted only. Every quality threshold remains; 633 descriptors exceed
one 512-variant selection. Further execution needs a concrete changed approach
and reconciled cumulative budget, not a new name for the expired attempt.

The later [four-case setup result](../../tasks/engine-transport-pilot.md#four-case-runtime-setup-result--14-november-2026)
supersedes that source-only setup disposition: the two controller defects are
repaired and all four tiny Linux cases execute with their expected outcomes
under a separately reviewed, cumulatively accounted 180-second allocation.
The four cases finish before its work cutoff; first staging records 241/180
seconds after closeout overhead, so budget qualification remains incomplete.
Cleanup is confirmed. Hook-time counters do not prove main-workload cgroup
continuity. The subsequent [persistent-supervisor result](../../tasks/engine-transport-pilot.md#persistent-cgroup-workload-custody--15-november-2026)
now retains one cgroup instance through three actual child runs/reaping and
recovers the threaded observer's cumulative PID peak 3. This qualifies only
those child-workload counter intervals, with later absence observed separately.
The later [actual admission bookends](../../tasks/engine-transport-pilot.md#actual-admission-bookends--15-november-2026)
now pass Session construction/check/finish with zero configured commands,
matching source/tool identities and timely live sampling. The subsequent
35-descriptor resource cohort uses the counted supervisor with a fresh lease
and cumulative accounting. The actual
[V9 cohort](../../tasks/engine-transport-pilot.md#association-resource-cohort-stop--15-november-2026)
then enumerates all 35 and passes 415 ordinary/69 doctest baseline identities,
but stops at its 4.5-GiB memory ceiling without OOM. One variant is unviable,
six builds interrupted and 28 unstarted; no mutation score/resource pass follows.
Six managed compilers/one per Cargo are actually observed. Stopped scratch is
deleted, recovering 1,050,390,528 bytes; raw partial evidence remains.

**Next review the proposed 6-GiB/7.5-GiB-startup envelope and corrected reporting
before any fresh lease.** It keeps all quality thresholds and strict event
stops. Current recorded RAM is below the proposed floor; the larger envelope
is unadmitted and has no fit evidence. The original spent canary and public
campaign closure remain, with no automatic retry.
The [V10 source preparation](../../tasks/engine-transport-pilot.md#v10-source-preparation-and-resource-hold--15-november-2026)
now passes nine small reporting/retention controls and independent source review.
Actual observed RAM is about 4.8 GiB, so heavy work remains held awaiting
resource availability; no lease or runtime qualification follows.
Its source-preparation closeout records 470/300 seconds; retain that overrun
separately from the nine passing light controls.
David's later [15 November restart](../../tasks/engine-transport-pilot.md#v10-restart-and-execution-admission--15-november-2026)
now resolves that separate prerequisite. Fresh RAM/disk meet the proposed
startup floors. Review and admit the byte-identical V10 recipe for one full
35-descriptor six-worker/six-GiB association cohort before launch; retain the
closed public policy, prior failures, original thresholds and cumulative costs.
The 1,800-second whole-phase allowance is conservatively anchored before
preparation and adds to 5,115.491616520 seconds previously charged. No mutation
or fit result follows from restart/admission alone.
The subsequent [V10 result](../../tasks/engine-transport-pilot.md#v10-complete-raw-cohort-and-monitor-stop--15-november-2026)
finishes all 35 variants (28 caught/seven unviable, no misses/timeouts) and all
484 baseline cases. Its strict monitor guard trips at 2.177575426 seconds;
successful final tool/vendor admission is unestablished. The counted child
peaks at 5,029,515,264 bytes with zero limit events, but no qualified score or
overall resource pass follows. Raw results remain; disposable copies are
deleted. Next fix the measured observer-cycle traversal/contention while
preserving the two-second guard before any freshly admitted further campaign;
do not automatically repeat or promote the raw ratio. Keep cumulative costs
and all other owners/holds intact.
The [V11 scan preparation](../../tasks/engine-transport-pilot.md#v11-descriptor-relative-scan-preparation--15-november-2026)
changes only allocation traversal, retaining the strict guard and accounting.
Fourteen controls pass after a retained descriptor-reuse RED; seven paired warm
fixture observations favor the new scanner (72.201 → 44.566 ms median).
The inert actual-worker binding is reviewed separately. The subsequent
[V11 actual attempt](../../tasks/engine-transport-pilot.md#v11-early-admission-stop-and-contention-diagnosis--15-november-2026)
stops during early admission: a 2.885526858-second scan violates the unchanged
two-second guard before any tests or mutants execute. Its raw failure remains;
disposable private copies are retired. A four-case actual tool-admission probe
(12/2/2/12 threads, identical 3,975-entry checks) supports admission concurrency
as a contributor to scan delay, not a guaranteed cure. The
[two-thread inventory repair](../../tasks/engine-transport-pilot.md#inventory-concurrency-repair-and-current-role-readmission--15-november-2026)
now passes 22 focused admission/custody and 13 KE reader/role controls, plus
actual 3,975-entry stable-core tool admission. Its two current helper/test pins
are re-admitted; product bytes, roster, descriptors and thresholds are unchanged.
Initial V12 preparation finds only 6.73 GiB available RAM against the reviewed
7.5-GiB startup floor; no execution lease or workload launches. After RAM cleanup
David separately resumes heavy qualification. The fresh
[V13 association exit](../../tasks/engine-transport-pilot.md#v13-association-gate-and-bounded-resource-exit--15-november-2026)
passes its complete 35-descriptor selection: 28 caught/seven unviable, no
survivors/timeouts/exclusions, beside 415 ordinary/69 doctest baseline passes.
Final Session/cgroup/source custody and the unchanged two-second observer gate
pass; independent review accepts this file's 100% viable mutation gate and this
bounded resource cohort. Whole-profile/host/native qualification stays false.
Disposable copies are deleted. Next admit bounded remaining GNU selections:
11 files/598 descriptors remain, beyond one 512-descriptor aggregate selection;
preserve each invocation's shared 1,200-second deadline and cumulative costs.
Existing 12-file line evidence retains its exact source scope. Four additional
critical owners, Windows/provider arms and generation gaps remain open.
The [V14 ledger preparation](../../tasks/engine-transport-pilot.md#v14-ledger-preparation-and-observer-forwarding-repair--15-november-2026)
corrects an inherited association-only observer completion label before launch.
Its 18 targeted controls pass; independent source review accepts the inert
166-descriptor ledger recipe. V14 runs no campaign and retains its preparation
charge. Next admit the first actual ledger run with fresh whole-phase resources/
custody and the unchanged shared deadline; no old execution allowance is reset.
The [V15 raw completion](../../tasks/engine-transport-pilot.md#v15-ledger-raw-completion-and-open-equivalence-admission--15-november-2026)
runs all 166: 112 caught/45 unviable/nine missed. Its frozen E[] correctly fails
the ledger gate. The [V16 current-source admission](../../tasks/engine-transport-pilot.md#v16-current-ledger-equivalence-admission--15-november-2026)
separately admits nine exact reviewed equivalents and reconciles the original
outcomes through real readers: adjusted 112/112, 100%, with zero added kills.
All 134 affected Python controls pass; final independent integrated review is
recorded with the selected gate. Preserve V15's failed receipts, native exit 2
and 1810/1800-second allocation overrun. Ten GNU cohorts/432 descriptors remain
unexecuted at V16. The [V17 process cohort](../../tasks/engine-transport-pilot.md#v17-process-selected-qualification--15-november-2026)
then completes all three descriptors: one meaningful kill, two compiler-unviable,
zero exclusions/misses/timeouts, 1/1 viable = 100%. Actual 415 ordinary/69
doctest baseline, 617-input Session, full custody/resource/cleanup checks and
independent review pass. The [V18 handoff cohort](../../tasks/engine-transport-pilot.md#v18-handoff-selected-qualification--15-november-2026)
then completes nine descriptors: seven meaningful kills/two compiler-unviable,
zero exclusions/misses/timeouts, 7/7 viable = 100%, with actual baseline,
custody, resource, cleanup and independent review passing. Eight GNU owners/420
descriptors remain at V18. The [V19 orchestration run](../../tasks/engine-transport-pilot.md#v19-orchestration-raw-completion-and-windows-target-gap--15-november-2026)
then completes all 99: 40 caught/55 compiler-unviable/four missed, no timeout or
exclusion. Raw 40/44 = 90.90909% correctly fails the strict gate; the four misses
are Windows-only wrappers omitted by GNU. Preserve the failed native exit 2 and
all receipts; no exclusion, score transfer or automatic repeat is justified.
Prepare admitted Windows-target consumer/fault evidence without lifting provider
holds. The [V20 baseline source child](../../tasks/engine-transport-pilot.md#v20-production-facade-refusal-source-preparation--15-november-2026)
implements the fixed normal-production consumer/two refusal modes and passes
44 Python controls. Actual build/native observations and exact four fault
overlays remain open; no V19 survivor is closed.

The [V21/V22 actual producer](../../tasks/engine-transport-pilot.md#v21v22-real-facade-build-and-manifest-alias-repair--15-november-2026)
compiles the normal Windows library, then exposes a legitimate vendor crate-name
override rejected by the new reader. Manifest-derived attribution repairs it;
45 controls and all 145 retained actual artifacts pass. The overall build and
Windows observations remain incomplete; refused late retries and all prior
preparation charges remain recorded. No V19 survivor or score is changed.

The [V23 facade cross-build](../../tasks/engine-transport-pilot.md#v23-facade-cross-build-accepted-windows-ram-hold--15-november-2026)
passes 20 real steps and exact artifact/source/tool bookends after a minimal
consumer borrow repair. Windows preflight then refuses at 991,996 KiB RAM,
below 2 GiB, before any test process. Heavy work is stopped pending David's
explicit memory/restart response; retain the 44-MB active export bundle for
native-only readmission instead of rebuilding. All native/mutation gaps stay open.
The [V24 source-only preparation](../../tasks/engine-transport-pilot.md#v24-exact-windows-fault-preparation--15-november-2026)
freezes exact isolated overlays for the four retained Windows descriptors while
that hold stands. Its 53 Python controls, isolation boundary and actual
four-overlay preparation CLI pass; source/manifest controls supply no Windows fault
classification or mutation credit. Changed helper bytes require the preserved
V23 frozen runner/source for native-only reuse, or a newly admitted build;
current receipt admission must stay exact.
The [V25 build-consumer source child](../../tasks/engine-transport-pilot.md#v25-isolated-overlay-build-source-integration--15-november-2026)
now admits fresh preparation and a matching ordinary healthy build before one
isolated overlay, records failure-path input custody separately from artifacts
not reached, and bars fault metadata from ordinary native admission. Its 61
Python controls, fresh preparation and actual four reader selections pass;
no compiler/native execution or classification follows. A future actual healthy
build under the final helper bytes remains required before fault compilation.
Seven GNU cohorts/321 descriptors remain unexecuted. After explicit restart,
continue existing complete cohorts without restarting completed owners. Whole-profile
and native/production gaps remain open.
Do not automatically repeat the cohort; V10/V11 remain incomplete and no raw
ratio becomes qualified through diagnosis or a source repair.
Keep public campaigns closed outside exact private admission, preserve production/
provider/hosted and unrelated holds, and add no new supplier or production Core
edge. Stage the completed checkpoint; do not commit or push.

Independent product preparation also records the [current KoD send-owner
cut](../../tasks/engine-transport-pilot.md#current-kod-send-owner-cut--14-november-2026).
It locates the real post-readiness send seam and unresolved lifecycle choices;
it does not reopen the completed upstream survey, choose production polling
defaults or admit an isolated classifier as integration. The concrete
[NV-DEC-001 §6.5](../nevrotick-owner-decisions.md#65-kod-source-lifecycle--15-november-2026)
is now **accepted as amended on 15 November** for bounded same-process
integration: capped RATE probes; separate logical-source and canonical remote
IP/UDP-port/IPv6-zone endpoint records; shared exact-endpoint allowance without
transitive propagation; exactly targeted current-revision re-enable preserving
other restrictions and admitted floors; all applicable NTS KoD UID checks;
unhandled codes preserve healthy pending work and spent budgets. Reuse the
existing Engine receive/send owners and freeze their enforcing representation
before implementation. The [same-process issuer/final-effect contract](../../tasks/engine-transport-pilot.md#same-process-issuer-and-final-effect-contract--15-november-2026)
now identifies the private process-retained root, fixed source catalogue,
mandatory managed bindings, atomic direct A/E transitions, current-revision
re-enable and correlation epochs, and actual post-readiness sender custody.
It separates contention notifications from future-floor waits and preserves
definite/uncertain sender accounting. The following
[source-only implementation](../../tasks/engine-transport-pilot.md#same-process-kod-laboratory-owner--source-only-implementation-15-november-2026)
now reaches the existing session/series/slot send and receive consumers. It has
26 behavioral cases and four compiler examples. David explicitly resumes heavy
work; [development checks now pass](../../tasks/engine-transport-pilot.md#kod-development-checks-complete--15-november-2026)
on 605-input candidate `c97bbe55…`: default 207/207 and EP1 441/441 ordinary/
optimized cases, 73 doctests per graph, GNU/MSVC compiler and Clippy. All 26 KoD
cases execute, including the actual public contention/release/query path.
Rustdoc accepts three expected refusals and a legal neighbor, without exposed
diagnostic-cause text. Old 603-input qualification remains historical.
The complete five-owner role is now registered/admitted through the existing
machinery. Its [first inventory/line result](../../tasks/engine-transport-pilot.md#kod-inventory-and-first-line-result--15-november-2026)
has 333 passing tooling cases, fresh 207/73 baseline and 627 reviewed descriptors;
the 90% line gate fails source policy at 722/807 (89.47%), while four adapters pass.
The [diagnostic/privacy child](../../tasks/engine-transport-pilot.md#diagnosticprivacy-child-and-five-line-gates-pass--15-november-2026)
now passes fresh development on `a14f44bc…` (208 default/442 EP1 per build mode,
73 doctests per graph, 27 KoD cases), full tooling/baseline/listing and all five
90% line gates. Source policy measures 754/807 (93.43%); the 89.47% first failure
remains. The [64-hint/fixed-sensitivity child](../../tasks/engine-transport-pilot.md#setup-budget-and-fixed-sensitivity-verified--15-november-2026)
then passes current development (209 default/443 EP1 per build mode, 73 doctests,
28 KoD cases), 334 tooling cases, fresh baseline/listing and all five line gates.
Four exact copied faults have behavioral failures, healthy neighbors and verified
restoration; none adds a generated kill or exclusion. The [first generated
source-policy cohort](../../tasks/engine-transport-pilot.md#first-generated-source-policy-cohort--gate-failed-15-november-2026)
completes 133 variants: 61 caught, 41 compiler-unviable, 31 surviving, no timeouts;
61/92 = 66.30% fails the unchanged 95% gate. Next repair the focused receiving,
selection, final-guard and lifecycle test gaps before fresh changed-candidate
admission. Four other per-owner cohorts remain unrun. No survivor equivalence is
accepted. The 627 union exceeds the 512 campaign cap; main stays closed.
Actual mutex-poison refusal remains an
explicit full-failure-path gap; retain NTS/protected-path, other critical owners
and native exits. No old score or branch qualification is transferred.
No shipped poll intervals, persistence or production/
native qualification are selected. The KoD decision itself grants no heavy-work
restart; David's later separate restart is governed by the V10 admission above.
Cross-restart continuity, production suppliers and other holds remain separate.

The [six survivor controls](../../tasks/engine-transport-pilot.md#six-survivor-controls--development-verified-15-november-2026)
now pass source development on `9114ef7f…`: 215 default/449 EP1 cases in each
ordinary/optimized build, 73 doctests per profile and all 34 KoD cases, with
GNU/MSVC checks/Clippy. Real mutex poisoning through public preparation and the
selected full/empty/oversized re-enable, genuine receiving-identity and one-sided
epoch boundaries have actual scoped evidence. The only product delta is the
private test file. No new coverage/mutation score or native result is adopted.
Next complete live-contention/final-send/final-commit controls, then re-admit the
final source/helper/roster/inventories under the same per-owner gates. Main stays
closed at its older binding; do not transfer V6's failed score or V5 line scores
to this new candidate. KoD native selection needs a bounded extension of the
existing KE-only runner before its namespace can actually execute on Windows.

The subsequent [live/final-commit child](../../tasks/engine-transport-pilot.md#live-and-final-commit-controls--development-verified-15-november-2026)
passes all twelve current development lanes on `c633a643…`: 219 default/453 EP1
ordinary and optimized cases, 73 doctests per profile, all 38 KoD cases and
GNU/MSVC checks/Clippy. Exactly four test groups are added; production code,
helpers and graph remain unchanged. Their actual live/final-leaf refusal and
healthy-neighbor observations retain the documented clock/replay sensitivity
limits. Next rebind the stable source/helper/219-case roster/development receipt,
run fresh configured controls, baseline, all-five enumeration and coverage, then
review actual typed inventories before a bounded private mutation cohort. Keep
90%/95%, empty equivalences, original budgets and main's closed state; the failed
V6 score and earlier line gates keep their exact historical candidates.

The [owner-audited runtime/reader repairs](../../tasks/engine-transport-pilot.md#audit-repairs--verified-closeout-16-november-2026)
now pass source development on `db58083c…`: 225 default/459 EP1 cases in both
build modes, 73 doctests per profile and all 336 Python controls. The guarded
terminal snapshot now reaches receiving custody; real public-session Stop reuse
and invalidation retirement remain distinct, and later Stop cannot rewrite an
earlier committed result. EP1 development admission now checks complete actual
rosters in both modes. Current source/helper/reference bindings are coherent and
the real reference is admitted, with main generated campaigns still closed and
90%/95% unchanged. Continue fresh baseline/coverage/all-five enumeration before
reviewed private mutation; none of those metrics or native/release gates is
closed by the source repair. Preserve every earlier failed/incomplete result.

That [fresh preparation](../../tasks/engine-transport-pilot.md#repaired-candidate-metrics--verified-preparation-16-november-2026)
now passes all five unchanged 90% line gates, the complete 225-case ordinary and
73-doctest baseline, and complete enumeration/review of 629 current descriptors.
Next select separately bounded named owner mutation cohorts; every owner fits
the 512 cap, while the union does not. Preserve 95% per file, main's closed
state, generation gaps and the historical V6 failure. No current mutation,
branch, native or production qualification follows from this preparation.

The [V12 clock/waiter boundary repair](../../tasks/engine-transport-pilot.md#clock-and-waiter-boundary-repair-v12--verified-development-16-november-2026)
now passes development on `aa0a550f…`: 231 default/465 EP1 cases per build
mode, 73 doctests per graph, 336 Python controls, five production-parent
compiler controls and four targeted causal RED/healthy/restored checks.
The interrupted V11 attempts stay recorded; the phase remains active under
David's instruction to repair failures and continue until success. Fresh
all-five coverage/catalogues and per-file 95% mutation gates are next;
no old score transfers to these changed bytes. Campaigns stay closed in main,
with unchanged 90%/95% thresholds and separate native/production/release holds.

The implemented [adaptive correction](../../tasks/s1.3-source-selection-readiness.md#adaptive-phase-correction--implementation-contract-13-november-2026)
and [matched finite-step mechanism](../../tasks/s1.3-source-selection-readiness.md#matched-step-source-implementation-and-focused-checks--13-november-2026)
share the actual reference/issue/settlement owner, explicit numerical profiles,
original permission budgets and take-once recovery. The
[current Phase/Step checkpoint](../../tasks/s1.3-source-selection-readiness.md#current-phasestep-seven-owner-qualification--18-november-2026)
passes the selected GNU baseline, seven line gates, contracts, seven mutation
cohorts and their raw union. Historical V6 results retain their original candidate.
The 512-per-file/2,048-total listing caps remain in force. Native delivery,
production mapping and positive Engine-to-Core admission remain open.
Historical source checks and Rust-upgrade results retain their task scopes.

The [main-host Engine child](../../tasks/engine-transport-pilot.md#nested-worker-native-custody-child--14-november-2026)
records 17 build/inspection steps, 14 supervisor observations and 235 scripted
KE cases on historical 603-input product `1cbddfb3`. Engine/native-critical bytes
matched Core V6, but the later CLI Engine delta requires its fresh native
checkpoint. This is no whole-product V5 or V6 native pass. Full native KE, real
TLS/CNG/UDP, services, H08/H09 hosted acceptance and release remain open.

Production Engine→Core admission still needs actual authorized configuration,
trust, date/scale, mapping and calibrated-quality suppliers. The facade still
supplies `None`; do not mint a positive supplier from an experimental declaration
or duplicate existing acquisition sessions. Keep H02 metrics and all unrelated
native/fuzz/storage/UI holds and the post-V1 formal deferral separate.
The [joined Roughtime enclosure](../../tasks/time-assurance-integration.md#join-the-complete-signed-recovery-enclosure-to-the-current-engine--11-december-2026)
binds the existing signed recovery evidence to a read-only local clock
observation.
The [Windows recovery bracket](../../tasks/time-assurance-integration.md#retain-windows-clock-state-around-the-roughtime-sample--11-december-2026)
now retains the opening and closing leap-presentation and adjustment reads
with their original query outcomes. Actual Windows capture, qualified scale
and continuity remain prerequisites for a materiality decision.

**Preceding receiver source checkpoint — 13 November 2026:** the implemented
[conditional numerical receiver's qualification](../../tasks/engine-transport-pilot.md#receiver-qualification-continuation--13-november-2026)
on recorded Rust 1.100 candidate `82a19ffa`. Its bounded Engine check passes
410 ordinary/410 optimized tests (229 KE each), 34 compiler controls, 69 doctests,
format and GNU/MSVC Clippy. Synthetic controls close the stated capture-forwarding
gap without generated-kill or native credit. This does not rerun the entire
restored-concurrency workspace matrix described below.
Before any remaining
coverage/mutation/generation campaign, re-admit the complete changed source,
helper/test roster, inventory and dossier under its existing owner; old 607/E9
metrics do not transfer. Retain the forwarding controls and required
per-owner gates. The actual facade caller still supplies `None`; this creates
no Core-positive issuer. The [current receiver continuation](../../tasks/engine-transport-pilot.md#receiver-qualification-continuation--13-november-2026)
records the actual source results before fresh metric admission. Persistent
acquisition sessions and their reference/coherence children already exist; reuse
their historical contracts and current source rather than creating another session.
Continue David's Core/Engine-only focus. Public execution stays one-shot and
never-send by default; native/fuzz/storage/UI holds and post-V1 formal deferral
remain, including the separate healthy native KE exit.

**Retained build checkpoint and owner-requested publication — 13 November 2026:**
the [bounded-worker checkpoint](../../tasks/build-optimization.md#rust-1100-qualification-continuation--13-november-2026)
records passing dependency, portable and Windows cross-build/export rows with
their exact source/worker scopes and independent receipt/resource/custody review.
David subsequently requests [restoring the previous worker limits, committing
and pushing](../../tasks/build-optimization.md#owner-requested-worker-restoration-and-publication--13-november-2026).
Current construction/policy checks accompany publication; the full
restored-concurrency Rust matrix is not rerun. Retain the earlier outcomes and
first failures without promoting them to execution of the restored candidate.
Native Windows, metric and release gates, product priority and execution holds
remain unchanged.

The checkpoints below explain completed prerequisites and remaining gates. Their
results apply to their recorded candidates; older next-step instructions do not
supersede the current action above.

**Temporary Core/Engine focus — 10 November 2026:** David selected only these
workstreams. The existing Engine
[fixed-snapshot address-round child](../../tasks/engine-transport-pilot.md#fixed-snapshot-address-round-child--10-november-2026)
implemented a bounded real-transport owner across 1–3 controlled alternatives,
preserving the qualified same-endpoint series and Core's held production
receiving boundary.
Its [selected v9 host gates](../../tasks/engine-transport-pilot.md#selected-address-round-host-gates--10-november-2026)
passed 173 ordinary/173 optimized tests and all 67 generated variants within
that historical scope. The [direct-handler continuation](../../tasks/engine-transport-pilot.md#address-round-direct-handler-continuation--10-november-2026)
adds five actual receiving/cleanup/budget/I/O groups. Repaired ordinary-v11 passes
178 ordinary/178 optimized tests, 69 doctests and both-target static checks;
coverage-v5 passes 373/393 driver and 51/51 cursor lines. Fresh mutation-v4 passes
all 67 variants: 33 semantic catches, 34 source/compiler-unviable, no survivor,
timeout or exclusion. Independent raw review joins the exact repaired candidate;
the narrow fixture/decoder repairs pass 147 Python controls. The first expanded
v3 mutation receipts stay incomplete and unchanged. The
[extended two-owner exit](../../tasks/engine-transport-pilot.md#direct-handler-selected-host-gates--10-november-2026)
retains generation and mid-effect lock-lifetime limits; no native or production
acquisition pass follows.

The [address-round report repair](../../tasks/engine-transport-pilot.md#address-round-decision-retained-through-timer-cleanup--22-november-2026)
retains the saved round decision alongside any timer cleanup failure. The
selected fault reproduced the lost `Reply`. The repaired result passed the
selected GNU ordinary and optimized cases, four managed consumers, seven
doctests and both-target Engine Clippy. The Windows-target check also reaches
the pending SCM adapter's documented error contracts. The address-round metric
policy still holds its historical binding. Fresh per-file coverage and
mutation require exact re-admission. Native and production acquisition gates
remain separate.

The [initial ordered membership gate](../../tasks/engine-transport-pilot.md#initial-ordered-membership-gate)
adds an explicit laboratory source-policy selection to the real address round.
The selection preserves the administrative definition and its KoD records.
The [protected KE controls](../../tasks/engine-transport-pilot.md#protected-ke-membership-at-issuance-and-effects)
exercise refusal at issuance, guarded send and joined reply publication
with the original revision and endpoint intact.
The [joined laboratory refresh](../../tasks/engine-transport-pilot.md#joined-laboratory-refresh-and-precredited-successor)
consumes one joined answer after original round exhaustion and can use one
already-budgeted successor under the original cutoff. Current GNU UDP and
lifecycle controls and Windows-target lint passed. The
[W11-W03 Windows address query producer](../../tasks/windows11-integration.md#w11-w03-bounded-windows-address-query-producer)
feeds the [joined Engine address round](../../tasks/engine-transport-pilot.md#windows-system-dns-through-the-joined-address-round)
through a retained native worker. The
[cancellation path](../../tasks/engine-transport-pilot.md#request-cancellation-from-the-retired-windows-dns-worker)
makes one best-effort request on retirement and retains actual completion
custody. The [inline local IPv4 case](../../tasks/engine-transport-pilot.md#admit-the-observed-inline-local-ipv4-result--22-november-2026)
now copies the exact observed Windows loopback result through the adapter.
Continue ordinary Answer, pending and retired completion, callback/cancellation
overlap and routing under the same DNS and source-policy owners. Keep production admission and changed-file coverage
and mutation open.

The reviewed Core
[frequency-request/achieved-baseline operation](../../tasks/s1.3-source-selection-readiness.md#technical-freeze-candidate--actual-coordinate-conversion-and-base-feedback)
now extends the actual chart, frequency, settlement and exclusive phase owners,
with explicit coordinate/clock conversion and matched actual feedback. Its earlier
[ordinary host exit](../../tasks/s1.3-source-selection-readiness.md#frequency-feedback-source-integration--10-november-2026)
passed 545 ordinary/545 optimized tests, 103 doctests and compiler/Clippy/rustdoc.
Current ordinary-v11 passes 557 ordinary/557 optimized tests and 103 doctests;
the actual baseline/selected-coverage rosters are 660/335. Complete initial
discovery contains 1,145 variants across five byte-identical production owners.
Source controls now cover the 34 identified test gaps, alongside nine exact
source-reviewed equivalences; no original product defect was found in those
paths. Final selected contracts and all five executable-line gates pass. All
1,145 variants reconcile as 701 caught, 435 compiler-unviable and nine zero-credit
reviewed equivalents, with no timeouts or unresolved survivors; the exact
five-owner union passes. These selected Linux fixture gates are complete. Follow the
[current completion ledger](../../TOOLING.md#baseline-feedback-final-qualification)
and [frozen task routing](../../tasks/s1.3-source-selection-readiness.md#baseline-feedback-qualification-completion-routing--10-november-2026)
for exact receipts, admission joins, generation limits and remaining gaps.
This selected checkpoint completes neither P1 nor native or release qualification.
The subsequent [S2.2 association/request contract](../../tasks/engine-transport-pilot.md#next-source-contract-one-nts-association-and-one-outstanding-request)
prepared currentness ownership, the experimental provider/AEAD/runtime graph and
finite budgets for the Engine children below. The
[11 November receiver-first continuation](../../tasks/engine-transport-pilot.md#receiver-first-integration-continuation--11-november-2026)
records the actual missing owners and protected-datagram adapter. David accepted
both cookie-policy A choices: fresh wire cookies with explicit never-invoked
return, and zero-cookie rejection preserving healthy Pending state. Apply those
exact transitions at their dependent paths. The
[EP2 source contract](../../tasks/engine-transport-pilot.md#ep2--protected-request-custody-and-s2c-source-contract--11-november-2026)
now owns the bounded cookie/request ledger and authenticated response consumer;
its current qualification record, rather than the source card alone, controls
the next executable action. The selected EP2 two-owner qualification is complete
within its recorded original-context Linux component scope. The subsequent
[EP3 private protected-datagram source integration](../../tasks/engine-transport-pilot.md#ep3--private-protected-datagram-source-integration--11-november-2026)
has a [WSL source exit](../../tasks/engine-transport-pilot.md#ep3-wsl-source-exit--11-november-2026)
that connects the genuine KE owner to one explicitly selected nonblocking operation,
retaining actual clock captures and the complete authenticated header. Its
285/285/69 checks and nine line gates pass; the complete 343-descriptor accounting
retains four open mutation-file gates and the separate native/critical scope.
The eight current ledger classifications are newly source-bound manual reviews,
not inherited EP2 credit or formal proofs. Production receiving/issuer integration
and a qualified repeated-work client remain open; component receipts establish
no Core eligibility.
The [ordinary-user Windows scripted-component exit](../../tasks/engine-transport-pilot.md#ep3-windows-scripted-component-exit)
records 18 host controls, all 17 build/inspection steps and eight native
observations, including all 106 selected KE cases on the actual 260-test Windows
library roster. Handle-bound process identities, bounded console helpers and
actual cleanup replace the earlier incorrect lifetime-count assumption. Real
TLS/CNG/UDP, production issuers/Core admission and native mutation gates remain open.
The [typed-failure child](../../tasks/engine-transport-pilot.md#typed-tls-failure-projection--implementation-in-progress)
now retains closed TLS/setup causes at the actual I/O projection, with its own
scoped ordinary/coverage evidence and open native-only mutation gates. The
[EP4 receiving-owner checkpoint](../../tasks/engine-transport-pilot.md#ep4-receiving-owner-interface-freeze--source-preparation-only)
connects the actual one-shot decision owner to a retired opaque completion and
checks the actual association and charged-attempt ordinal before final commit.
Its current baseline passes 296 ordinary/296 optimized tests, 69 doctests and
both-target static checks; fresh discovery lists 378 variants. The guard-control
continuation now passes 301 ordinary/301 optimized tests, 69 doctests and all
nine selected line gates. Its complete 378-variant accounting has independent
raw review: five file gates pass; entrypoint/fault/datagram native-inactive
survivors and the process owner's absent viable generation retain four open
gates. Source accounting is complete within that GNU fixture scope, with no
whole-Engine or P1 pass. The subsequent connected recovery-owner contract was frozen
and implemented in candidate `b8741e48`: one immutable Config/provider scope,
original cutoff, irreversible work/observation caps and a terminal first
establishment success. Public execution remains one-shot. Its full baseline
passes 323 ordinary, 323 optimized and 69 doctests, with both-target checks;
all ten selected GNU line gates pass, including recovery at 407/421 lines.
The complete reviewed inventory contains 461 variants. Recovery accounts for
all eighty variants (55 caught, 21 unviable, four Windows-only survivors); its
93.2203% gate remains open. Composition accounts for all 82 variants with four
Windows-only survivors. All ten bounded selected-owner cohorts now account for
461 variants: 263 caught, 156 unviable and 42 missed, with no timeout. Five file
gates pass; 34 native-inactive misses and the process generator remain open.
Eight ledger equivalents now have fresh descriptor/source/dossier bindings;
only matching current missed outcomes can receive their zero-kill exclusion.
Native Windows execution is paused
after the RAM preflight refusal;
no dependent native or Core-positive claim follows.

The [cancellation prerequisite](../../tasks/engine-transport-pilot.md#cancellation-prerequisite--12-november-2026)
has genuine behavioral RED and 52 focused GREEN cases on `48d7c039`; that focused
checkpoint alone supplies no full baseline/metrics. The subsequent independently
reviewed [exhausted-context source child](../../tasks/engine-transport-pilot.md#exhausted-context-continuation--source-contract-freeze-12-november-2026):
one bounded replacement before any protected success, shorter checked private
context lifetime inside the original outer cutoff, and retained predecessor
cookie/UID history. Published predecessor `a0ad73a` (Rust `0aa75da8`) passes its separate full
baseline: 348 ordinary, 348 optimized and 69 doctests, format and both-target
static checks. All eleven GNU 90% file-line gates pass; recovery is 522/545.
The complete 561-variant catalogue is independently reviewed. Fresh bounded
recovery (106) and ledger (166) cohorts account for 186 caught, 72 unviable and
14 missed variants, with no timeouts. Recovery retains five unresolved misses
and its failed gate. The ledger's nine exact reviewed equivalents add zero kills:
raw 112/121 (92.56%), native exit 2 and nine survivors remain recorded separately
from adjusted 112/112 (100%). Other selected owners retain their earlier
source-bound outcomes; no fresh whole-561 or parent qualification is claimed.
Publication remains inside charged receive admission, and only consuming actual
retirement/projection produces predecessor history. Two genuine cutoff controls
catch the retained operator variants; all 33 recovery controls pass before/after.
The source task retains actual receipts, interface-elimination controls and the
historical candidates without transferring their whole-candidate results.
Preserve the 512-variant/1200-second cohort cap, ten workers and unchanged 90/95
thresholds. Native Windows execution remains paused.

The selected private same-invocation failure table, aggregate work/window and
checked scheduling/backoff owner are authored; they do not qualify a public
repeated-work client. The private invocation stop boundary retains predecessor Rust
`008583ad`: its fresh WSL baseline passes 368 ordinary, 368 optimized and 69
doctests, format and both-target static checks. All 190 KE cases execute,
including original-handle/successor and entropy callback controls plus three
direct recovery-helper cases. Current coverage passes all eleven GNU 90% line
gates; enumeration lists 575 variants. Exact fault replays and the complete
114-variant recovery cohort catch all three former GNU gaps, with 79 caught,
31 compiler-unviable and four Windows-only misses. Raw 95.18% leaves its custom
gate incomplete. Independent classification is complete. Fresh ledger accounting
retains raw 112/121/native exit 2 and separately adopts exactly nine reviewed
equivalents for adjusted 112/112, adding zero kills. Finish remaining native
guards before accepting this source checkpoint. The seven
prior `261fa73d` cohorts finish accounting for 495 variants with 28 misses;
three owners pass and the original failed outcomes retain their historical
scopes. The selected eight-worker fallback follows the
interrupted ten-worker attempt; only exact predecessor E9 adoption permits its adjustment,
with no inherited exclusions. David authorized WSL cleanup, old-evidence retirement and continued work;
16.61 GB of obsolete artifacts/bundles are deleted without compression. Windows stays
held, with no repeated blanket WSL resumption approval required.
Stop acknowledgement closes
admission; actual whole-call
completion remains `run` return after Invocation/provider/config retirement.
The separately reviewed bounded WSL whole-invocation worker is now implemented in
[the existing Engine task](../../tasks/engine-transport-pilot.md#whole-invocation-worker-implementation-and-sensitivity-checkpoint).
It retains the actual original Control/StopHandle, Config, permanent claim,
provider, capacity, actual join and one typed result. Predecessor `2c14e665` passes
383 ordinary/383 optimized/69 doctest cases, GNU/MSVC static checks and all twelve
GNU 90% line gates. The new job owner covers 191/208 lines (91.83%) after actual
constructor, contention, poison, write-once and retained-collector tests; no
production lines are excluded and its denominator stays 208. Earlier failed
coverage and fixture captures remain historical. Reconcile the fresh
603-descriptor enumeration against every guard and generation gap, then execute
only independently reviewed single-owner cohorts. The repeated 25-job cohort
finishes 12 caught, 11 unviable and two Windows-only misses: raw 85.71% remains
failed, with E[] and execution closed. Independent review validates that catalogue but identifies a caller-context
contract gap in the synchronous facade. The bounded
[facade correction](../../tasks/engine-transport-pilot.md#synchronous-facade-caller-contract--12-november-2026)
is authored on `d88de086`: 386 ordinary/386 optimized/69 doctest cases, GNU/MSVC
static checks and three named sensitivity controls pass; all 208 KE cases execute.
All twelve GNU 90% line gates pass and fresh discovery lists 604 variants. The
rebound role retains E[]. The complete 92-entry NTS-KE control-file cohort records
38 caught, 49 unviable, five Windows-only misses and no timeouts. Independent
causal classification is complete; raw 88.37% leaves its gate open. Execution is
closed; review each next single-owner cohort before admission. `ke_core` is that KE module, not the `time-core`
crate. The existing genuine-completion-to-observation/history receiver now has a
[reviewed conditional numerical child](../../tasks/engine-transport-pilot.md#protected-completion-to-conditional-numerics--bounded-receiving-contract)
for source preparation after current portable accounting. It preserves normal
actual-join custody and original packet-observation age; numerical refusal keeps
history. Production-positive branches remain held on actual supplier/native
prerequisites, with current mutation/generation gates open. No native or parent qualification follows
from these host results. Keep the expanded role (45 bound inputs) closed between
explicitly admitted cohorts; predecessor
ledger dispositions transfer no current-candidate credit. Add no service source,
shared graph change, production retry/default or Core-positive issuer. This child
does not finish the incomplete stop checkpoint or lift native/generation gates;
those run only when separately admitted. The task records the canonical-versus-
coordinator sequencing reconciliation and exact receipts.
The subsequent 25-entry job cohort is also fully classified: 12 caught,
11 unviable and two Windows-only misses, raw 85.71%, with execution closed.
Before further campaigns, complete the existing
[provider-constructor card](../../tasks/engine-transport-pilot.md#provider-scope-linearity-and-native-origin--bounded-correction).
Its current `1b22ba32` correction has observed behavioral RED/GREEN, 211 KE passes,
GNU/MSVC static passes and four intended ownership compiler rejections beside
legal neighbors. Fresh source review finds no remaining constructor bypass.
The narrow compiler regression entry point now passes its actual six-control
lane and 264 Python controls. Current source/helpers and actual 389/211 discovery
are rebound with execution closed. Its full baseline passes 389 ordinary,
389 optimized and 69 doctest cases plus GNU/MSVC static checks. Coverage
correctly refuses `job.rs` at 192/215 lines (89.30%) despite all 389 tests
passing; the other eleven file gates pass. The existing task's tests-only
actual-worker duplicate-record case is authored on `82c189a6`; its full baseline
passes 390 ordinary/390 optimized/69 doctest cases and GNU/MSVC static checks,
including all 212 KE cases. The next default-refusal case on `8ea89e2d` passes
within all 391 coverage tests (213 KE), but `job.rs` stays 193/215 (89.77%).
The existing task's bounded actual Builder-refusal stage is now authored on
`a729516e`: its real invalid request refuses with observed `WouldBlock`, and
actual-owner GREEN, healthy neighbors and the isolated reopened-slot fault pass
with exact restoration. This adds no generated kills or production-exhaustion
claim. Its full baseline passes in that exact source scope; initial coverage is
196/219 (89.50%). The bounded ownership cleanup on `9836e95f` preserves borrowed
self-join checking before handle extraction, then exhaustively transfers or
restores every owned phase. Current full baseline passes 392 ordinary/392
optimized/69 doctest cases and GNU/MSVC static checks. All twelve GNU file-line
gates pass; the worker is 201/221 (90.95%). Fresh discovery lists 604 descriptors.
The independently classified complete process cohort records one caught origin
fault, two unviable defaults and no survivors/timeouts/exclusions. Its generated
1/1 viable gate closes no missing constructor/atomic/generic/native obligations.
The complete job cohort is also independently classified: 10 caught, 11
unviable, two unresolved Windows-only misses, zero timeouts and E[]. Its 10/12
viable score (83.33%) remains below 95%; one fixture-sensitive catch adds no
product credit. Execution is closed and the exact catalogues remain bound.
Ten other cohorts and macro/generic/native generation gaps remain open. The
genuine protected-result ownership contract has since received fresh independent
review and its bounded source slice is authored. The successor retains a distinct
receipt-owned history through actual join, with no numerical/profile/Core issuer.
The coherent successor `964a9573` now passes 400 ordinary/400 optimized/69
doctest cases and GNU/MSVC static checks. Its twelve selected GNU 90% file-line
gates pass (worker 211/231); current discovery lists 607 descriptors. Independent
review now reconciles all 607 actual descriptors across twelve owners: raw
362 caught, 199 compiler-unviable and 46 missed, zero timeouts/exclusions. The
existing data-only APIs separately adopt exactly nine current ledger equivalents
on enforced checked-owner domains. Raw ledger 112/121, nine misses and exit 2
remain immutable; adjusted 112/112 adds zero kills. Seven selected generated GNU
gates pass. The remaining 37 misses are Windows-only across five owners; their
custom gates remain incomplete, including recovery despite raw 95.18%. The
existing task's per-owner table and exact current receipts control this scope;
no aggregate percentage establishes product completion or a native pass.

Fourteen ownership/privacy compiler controls and six provider regression controls
pass under independently reviewed source/custody. All 274 affected Python tests
pass on the final metadata; fourteen real-artifact negative controls challenge
exact role, custody and accounting, including partial E8 above 95%. The current
dossier/helper/policy bindings change only declared metadata; product source
candidate `964a9573` remains unchanged. Execution is closed with exact E9.
Three field/chart/count sensitivity faults are detected beside ten healthy
checks, adding zero generated kills; the worker's self-derived chart witness
keeps its stated limit. Constructor/generic/macro/unsafe, order/custody/transfer,
wiping and other generation alternatives stay open at their existing owners.
The resource controls distinguish reclaim from OOM. Observed six-worker cohorts
finish under unchanged configured limits, without OOM/PID-limit/observer failures,
with independent cleanup review and disposable build-tree deletion. Exact peaks,
command-boundary storage samples and the first process cohort's missing live
capacity observation remain explicit; no Native or release gate closes.
The exact source checkpoint is signed/pushed as `5dd75df`. Its reviewed
private conditional-numerics child is implemented on candidate `df493299`: all
409 ordinary tests, 69 doctests, 34 GNU/MSVC ownership/privacy compiler controls,
format and GNU/MSVC Clippy pass, with exact input custody and terminal resource
cleanup. The actual caller supplies `None`. The subsequent
[13 November Rust upgrade](../../tasks/build-optimization.md#rust-1100-implementation--13-november-2026)
selects and admits 1.100.0, preserving product Rust/lock/hardening bytes. Its
bounded Engine output has 409 ordinary and 409 optimized passes, 69 doctests and
34 compiler controls; the aggregate remains incomplete at its unchanged scratch
cap. Full portable UI, release/resource and native gates remain open. Use that
existing build owner to finish bounded compatibility/resource admission, then
complete source/helper/roster/role rebinding, retain the capture-forwarding
discriminator and complete 90% coverage/95% per-owner mutation qualification.
Earlier 607/E9 results remain historical; no metric
transfer or native qualification follows. Production-positive suppliers and the Core receiving transaction
retain their existing owners/holds; no eligibility, vote or clock authority is
invented. No earlier outcome transfers. The latest cleanup removes 1.12 GB of terminal
scratch, duplicate sources and superseded failed-run evidence without compression;
another 33.87 MB is retired after the new cohort reviews. A renewed cleanup
recovers about 0.62 GB more by deleting obsolete controls/proof scratch, four
generated snapshot worktrees, the unused warm cache and a duplicate source.
Unique staged source is preserved in 1.87 MB of plain patches, independently
matched and restored to exact mode/blob manifests before snapshot retirement.
External NevroTick data measures 2.59 GB and WSL available space 18.12 GB at the
latest sample. Current-required raw evidence, tools/vendors and other working
copies remain intact. The existing task retains exact receipts and replay limits.
Add no synthetic
completion, native credit or threshold exception. All parent gates remain.
The enforced boundary consumes claims and checks authoritative Native origin;
current production's prior single construction was not a demonstrated runtime failure.
Retain all native/parent gates and the separate later receiving-boundary owner.
This engineering contract needs no blanket OD-04
permission; unresolved production defaults, real mapping issuers, adaptive
horizon, step authority and complete S1.4/P1 retain their own gates.
Old raw audit/proof data was retired at David's request; current inputs/results
remain retained. The healthy Windows KE child retains its separate
pending exit. Park storage, UI, formal and optional tooling work; this routing
changes none of their contracts, qualification gates or execution holds.

**Retained predecessor checkpoints:** the dated records below preserve earlier
source/evidence scopes. Their then-next routes are historical; the 12 November
Core/Engine action above controls current work.

**Owner-requested security repair — 9 November 2026:** the
[five imported source findings](../../tasks/codeql-cloud-handoff.md#imported-full-repository-findings--9-november-2026)
now have source repairs and bounded host/facade regression evidence. The child repairs
AccessKit callback custody and setup/CI acquisition limits and authority;
the task's final `f2f0f52` checkpoint records hosted Rust product and repository
security passes, including actual quota-backed metadata-only acquisition and
the current-lock dependency row. Native USER32/UIA/PowerShell, affected critical-file
metrics and release qualification remain distinct and open where not executed.
Retain those gaps at the existing owners and return to the NTS preparation below.
It creates no formal, native, fuzz, storage or UI-deferral waiver.

**Completed N3 summary repair — 8 November 2026:** the affected critical-file
qualification is recorded in the existing
[final checkpoint repair](../../tasks/engine-transport-pilot.md#final-series-summary-checkpoint-repair--8-november-2026)
and the ordinary product queue below resumes. The code now separates
historical completion transfer from a current, serialized control/time summary
checkpoint. Deterministic external-control fixtures cover all four final-position
Before/After stop/invalidation cases. Final ordinary evidence passes 113 ordinary/
113 optimized tests, 50 doctests and both Windows-target compiler checks on its
recorded 421-input candidate. Final contracts, 589/618 executable-line coverage
and all 145 mutations pass the scoped gates: 89 caught, 54 unviable and two
reviewed equivalent misses, with no timeout or unresolved survivor. Equivalents
receive no kill credit; no fresh library mutation, native Windows, service,
production admission or release pass follows.

**Service source checkpoint — 9 November 2026:** shared `windows-platform`
lifecycle, SCM projection and privilege validation, plus two fixed-role laboratory
SCM hosts, are implemented. Reuse this foundation for bounded integration
preparation under the existing
[W11-W05/S3.1 handoff](../../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026);
do not scaffold replacement services. Retained host/static checks cover the
recorded source candidate, not completed production services. The current
[privilege continuation](../../tasks/windows11-integration.md#portable-service-privilege-checkpoint-final-qualification--9-november-2026)
now passes ordinary checks and all six selected platform/caller 90%/95% gates.
Reuse its exact evidence and the existing adapter/worker lifecycle and diagnostics
owners. Final accounts/provisioning, Windows artifacts and actual native
lifecycle/security evidence still gate installed integration. This parallel source
checkpoint did not schedule service work during the then-current Core/Engine-only
focus. The 20 November coordinator selection above now admits only its named
source child; separately admitted guest jobs retain W11 §4.19 prerequisites. NTP/NTS
algorithms, clock discipline and complete package delivery retain their own owners.

**Controlling owner amendment — 6 November 2026:**
[OD-10 §14.1](../nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers **all formal-proof work until after the first released software version
(V1)**, including solver campaigns, verifier extensions, proof source preparation
and metadata-consumer repairs. Missing formal proofs do not block first-version
product implementation, phase acceptance or release. David reported that the
proof continuation had consumed more than a day without identifying a new
product mathematical defect; this is his scoped rationale, not evidence that
the product is defect-free. Retain the task summaries and exact historical scopes.
David's later cleanup instructions authorize retiring old raw proof/audit inputs;
deleted replay data cannot establish fresh qualification. Resume that backlog
through ordinary bounded planning after V1. No additional approval prerequisite
is introduced.

**Completed predecessor:** [pure-leap final qualification](../../tasks/s1.4-leap-policy.md#pure-leap-final-qualification--6-november-2026)
closes the selected Linux-host history/coverage/rule and atomic-replacement scope
under pure LP-C01/02/03, CHECK-7/25/26 and CHECK-15/23's pure replacement subset.
Its task records the current input maps, qualified receipt reuse, admission-code
delta, four passing mutation cohorts and current offline generator checks. This
completes neither full S1.4 nor P1.

**LP-C08 calendar prerequisite — 21 November 2026.** The
[uncovered UTC month-boundary query](../../tasks/s1.4-leap-policy.md#uncovered-utc-month-boundary--21-november-2026)
now supplies a checked guard candidate from the complete date window. GNU
development and endpoint sensitivity checks passed. All three changed files
passed the 90% executable-line and 95% per-file mutation gates. The supervised
replay caught all 109 viable variants out of 143 generated, with no survivors or
timeouts. Independent readback verified the exact candidate and delivered
evidence. The Core guard consumer remains open until the required finite
envelope, mapping and invalidation facts are admitted.

**Completed bounded child:** the existing
[three-owner S2.1 measurement qualification](../../tasks/engine-transport-pilot.md#three-owner-measurement-qualification--6-november-2026)
passes 47 ordinary host tests, 12 doctests, current per-file coverage and the
complete 312-variant mutation campaign. Two exact independently reviewed
coherence-equality survivors retain their native counts and receive no kill
credit. Earlier dependency/constructor/cross-build receipts retain their source;
these checks establish no full-S2.1 or native qualification.
**Completed bounded numerical child:** the current
[S1.2 whole-window variance divisors](../../tasks/s1.2-regression-readiness.md#source-quality-window-divisors--6-november-2026)
from the pinned Chrony rule passes34 ordinary/34 optimized cases, six owned
doctests,98.214% line coverage and the complete60-variant mutation gate. One exact
equivalent survivor receives no kill credit; no unresolved survivor remains.
The task retains failed attempts and the merged370-input candidate. This child
supplies the pure reweighting operation; it selects no physical uncertainty model
and authorizes no history insertion. Continue the existing contract below.

**Completed exact-nominal child:** the existing
[current refinement](../../tasks/engine-transport-pilot.md#admission-contract-refinement--6-november-2026)
fixes midpoint/residual and source-quality population semantics. Its
[exact nominal representation child](../../tasks/engine-transport-pilot.md#exact-nominal-representation-activation)
passed53 ordinary/53 optimized tests,22 doctests, both-target graph/type
checks, per-file coverage and the complete338-variant mutation gate on its
recorded source.
Its [terminal record](../../tasks/engine-transport-pilot.md#exact-nominal-terminal-qualification--6-november-2026)
retains raw outcomes and two exact equality exclusions without kill credit.

**Completed two-owner child — 7 November 2026:** the
[exact rational-seconds/measurement checkpoint](../../tasks/s1.2-regression-readiness.md#exact-rational-seconds-final-qualification--two-selected-owners)
qualifies the shared once-rounded representation and real nominal adapters on
the374-input `cb2925bb...` map. Converter coverage is240/243 lines and its103
variants are70 caught,28 unviable and five independently justified equivalent
misses; measurement coverage is352/355 lines and its99 variants are70 caught,
26 unviable and three independently justified equivalent misses. Both have zero
timeouts or unresolved survivors and adjusted viable scores70/70; equivalences
receive no kill credit. Raw `cargo-mutants` exit2 and all counts remain retained.
The first engine-v1 attempt remains incomplete because `Cargo.toml` changed its
minimum from1.99.1 to1.99 during execution. Restoring1.99.1 recovered the qualified
converter's exact inputs; engine-v2 then passed fresh custody and qualification.
These are selected Linux conversion/measurement gates, not the full engine
manifest, bridge, production history, native Windows, P1 or release qualification.
The existing
[source-readiness dependency refresh](../../tasks/s0.1-source-readiness.md#owner-requested-dependency-refresh--6-november-2026)
retains its completed graph/source-grant, fresh advisory, ordinary and cross-check
scopes; the numeric receipts above bind that refreshed graph.

**Completed bounded bridge — 7 November 2026:** the
[common-run reference bridge's final record](../../tasks/engine-transport-pilot.md#common-run-reference-bridge--final-qualification-and-next-action)
closes the selected GNU-hosted exit on376-input `46513296...`: ordinaryv6 passes
134 ordinary/135 optimized tests,64 doctests, compiler/Clippy/rustdoc, CLI export
and unchanged bookends. Library coverage is861/895 lines and211 variants are
95 caught,114 unviable and two exact equivalent misses, with no timeouts;
raw95/97 and adjusted95/95 remain distinct. Relative coverage is179/182 and
58 variants are36 caught/22 unviable, with no misses/timeouts. Equivalences receive
no kill credit. The task preserves failed attempts, bounded process-supervision
controls and173 post-repair Python controls. Across the latest pull, reviewed
unchanged compiled inputs, locked features, vendor and tool bytes support scoped
reuse of these receipts, not a fresh whole-candidate execution pass. Current201
Python controls and strict workspace checks pass; fresh two-package Windows-target
compiler/Clippy checks pass with unchanged bookends, without linking or native
Windows qualification. Carry the Windows-conditional commit-order repair with
its missing native evidence. The genuine run origin, separate request identities,
half-nanosecond references and exact self-minus-anchor differences establish an
experimental cross-source view, not a same-source history or fit.

The [N1b conditioned-window final exit](../../tasks/engine-transport-pilot.md#n1b-final-qualification--two-selected-core-owners)
now qualifies its two selected Core owners on380-input `7a7d1b7b...`:363
ordinary/363 optimized tests,61 doctests, compiler/Clippy/rustdoc, two-target
checks, actual validation controls and96.528%/98.214% executable-line coverage.
Complete270-variant accounting retains137 caught,128 compiler/lint-unviable and
five exact reviewed equivalents, with no timeout or unresolved survivor. Manual
equivalents get no kill credit; raw native2/2 and the earlier ten-worker disk
cancellation remain retained. The source-bound post-run adjudication and
independent final audit supply the bounded exit, not a new raw native-zero pass.

The [N2a final two-owner exit](../../tasks/engine-transport-pilot.md#n2a-final-qualification--two-selected-core-owners)
now completes its pure Linux scope on385-input `2fc732f1...`:396 ordinary/396
optimized tests,88 doctests and both executable-line gates. All304 variants
reconcile as181 behavioral caught,121 compiler/lint-unviable and two reviewed
equivalents, without unresolved survivor or timeout; native2/0 remains visible.
Both new regressions kill their exact former survivors. Six actual producer
controls retain scoped historical reuse and no generated kill credit. The final
join and independent review retain earlier failed attempts and resource history.

The [N3a final two-owner exit](../../tasks/engine-transport-pilot.md#n3a-final-qualification--two-selected-engine-owners)
now qualifies its bounded controlled Linux scope on407-input `e71aab7...`:
91 ordinary/91 optimized tests,42 doctests, external contracts and both line gates.
Fresh library214 joins143 explicitly reviewed unchanged-series outcomes from
`25654289...`; this is357 accounted variants, not357 fresh executions. There are
188 meaningful catches,165 compiler-unviable cases and four reviewed equivalents,
with no unresolved survivor or timeout. Equivalents receive no kill credit.
Independent review closes the former fixture-only deadline catch through an
actual predeadline assertion; all prior failures and scoped control reuse remain.

**Completed Q1 — 8 November 2026:** the
[conditional-quality final exit](../../tasks/engine-transport-pilot.md#q1-final-qualification--conditional-source-quality)
qualifies its current 421-input Linux scope. Exact source-bound ordinary reuse
retains 113 ordinary/113 optimized tests and 50 doctests. Fresh contracts and
366/382 executable-line coverage pass. All 167 fresh mutations reconcile as
132 caught, 34 compiler-unviable and one reviewed equivalent, with no timeout or
unresolved survivor. Raw native exit 2 and the earlier incomplete campaign remain
visible; exclusions receive no kill credit. All 94 Python controls pass, and
final source/helper/vendor/tool custody is unchanged. This is conditional nominal
quality, not production calibration, admission, native Windows or a service pass.

**Completed persistent session owner — 8 November 2026:** the
[final qualification](../../tasks/engine-transport-pilot.md#persistent-session-final-qualification--8-november-2026)
passes its controlled Linux scope on 424-input `257dac83...`: 127 ordinary/
127 optimized tests, 59 doctests, external contracts, 123/123 executable lines
and all 23 mutations. Nine behavioral catches and fourteen compiler-unviable
cases leave no survivor, timeout or exclusion; unviables earn no kill credit.
All 108 Python controls and final custody pass. The owner establishes the genuine
pre-acquisition chart, exclusive preparation/execution, abandonment and terminal
retirement while preserving distinct run/request identities and per-call budgets.

**Completed report-owned reference view — 8 November 2026:** the
[final qualification](../../tasks/engine-transport-pilot.md#report-owned-reference-final-qualification--8-november-2026)
passes its bounded 424-input `e931838b...` Linux scope: 129 ordinary/129 optimized
tests, 63 doctests, twenty intended negative contracts, 186/186 executable lines
and all 34 mutations. Ten behavioral catches and twenty-four compiler-unviable
cases leave no survivor, timeout or exclusion; unviables earn no kill credit.
All 108 Python controls and final custody pass. Three explicitly unobserved
factory paths and generation gaps remain in the task; this is no whole-engine,
physical mapping, production admission or native Windows qualification.

The finite source-only actual capture/mapping provider contract is now settled
in the existing engine card under
[W11-W01 §4.26](../../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026)
and the existing receiving owner: actual identity/evidence issuer, validity/error
terms, checked invalidation and explicit unavailable outcomes remain mandatory.
No present producer supplies affirmative mapping assurance; adjacent readings,
QPC continuity and caller declarations cannot manufacture it. Production/native
implementation still needs real suppliers and its existing admission.

**Completed bounded continuation — 8 November:** the
[within-series observed-coherence veto](../../tasks/engine-transport-pilot.md#within-series-observed-coherence-veto--implementation-contract)
now has [final joined qualification](../../tasks/engine-transport-pilot.md#within-series-coherence--final-joined-qualification)
on 424-input `6d4cc156...`. Ordinary 143/143/64, external contracts and all three
90% executable-line/95% per-file mutation gates pass. The selected runs account
for 303 unique variants: 185 caught, 113 compiler-unviable and five reviewed
equivalent misses; six independent focused pairs supply zero credit to their
rejected main logs and are not added to the denominator. Original incomplete
commands and separate recovery budgets remain recorded. It uses only
one bounded run's genuine retained captures and original declared allowance;
inconsistency/checked failure retires future preparation after actual driver
cleanup without rewriting reports, measurements, ages or historical views.
No threshold is extended across separately requested series. Preserve the
source-derived Windows raw-helper cross-order repair and source-linked surrogate
as distinct from native Windows evidence. Keep actual mapping authority
unavailable, all production/Core-history and other execution holds intact. Core
already computes exact pairwise differences, so another engine comparison API
is not a prerequisite.

**Completed independent protocol child:** the existing
[complete inert NTS request formatter](../../tasks/engine-transport-pilot.md#next-independent-source-child-complete-inert-nts-request-formatting)
under S2.2 step 4 passes 119 ordinary/119 optimized tests, 86 doctests, actual
external consumers and all three affected security-line/mutation gates. The 108
generated variants reconcile as 79 caught and 29 compiler-unviable, with no
survivor/timeout/exclusion. Current source and generation limits, including the
ungenerated shape constructor and nonscore alternatives, remain explicit. Actual
AEAD, truthful negotiated shape, cookie/send/association ownership and complete
S2.2 integration remain later exits. W11-W01's actual supplier/native admission
remains open; it is not replaced by another conditional comparison helper.

**Completed bounded Core child:** the
[finite phase-plan two-owner qualification](../../tasks/s1.3-source-selection-readiness.md#finite-phase-plan-final-qualification--two-selected-owners)
passes on the 431-input f6d36910 candidate. It retains actual producer credit,
known modeled delivery, separate baseline/transient rates, remaining debt/error,
original deadlines and take-once residual/fresh-context transfers. Ordinary
455/455/92, coverage 98.2538%/94.5755% and the complete 376-variant campaign pass
within their declared scopes. Four exact reviewed misses remain raw misses and
receive no kill credit; external 1+7 consumers use the documented unchanged-API
source join. Original incomplete attempts remain retained. This completes the
finite mechanism, not oscillator learning, holdover or P1.

**Completed bounded Core child:** the
[frequency-prior four-owner exit](../../tasks/s1.3-source-selection-readiness.md#frequency-prior-final-qualification--four-selected-owners)
qualifies the accepted Revision 2 coupled fixture on 436-input `3c8ae8f1...`:
509 ordinary/509 optimized tests, 98 doctests, scoped 2+18 external contracts,
validation alternatives, 260 coverage identities and four complete mutation
cohorts. All 699 variants reconcile as 424 caught, 271 compiler-unviable and four
reviewed raw equivalent misses. Each per-file gate passes; no unresolved survivor
or timeout remains. A corrected read-only union separately pins its reader and
frozen native inputs; prior incomplete receipts remain unchanged. This closes
neither physical confidence, production admission nor S1.4/P1.

**Completed bounded source/host child:** the
[actual laboratory KE-to-request handoff](../../tasks/s0.1-crypto-feasibility.md#s22-actual-ke-to-request-laboratory-handoff--9-november-2026)
under the independently reviewed
[S2.2 one-association/request preparation](../../tasks/engine-transport-pilot.md#next-source-contract-one-nts-association-and-one-outstanding-request)
now has [final qualification](../../tasks/s0.1-crypto-feasibility.md#handoff-sourcehost-final-qualification--9-november-2026):
40 units plus two actual CLI cases in each of three profiles, both-target
compiler/lint checks, private rustdoc, and the two selected 90% line/95% mutation
gates. Generated and separately admitted manual fault instruments retain distinct
denominators; the generated request denominator remains empty. Nine external
consumers retain their exact unchanged-production-source scope. This closes the
selected source/host child, not the Windows producer or a production association.

**Retained Windows laboratory checkpoint — 10 November 2026:** the separately
authorized producer/receiver work under W11 §4.19 used David's then-prepared
Sandbox. Its healthy native exit remains pending under the resource stop; the
current WSL-only action is at the start of this section. Its [10 November checkpoint](../../tasks/s0.1-crypto-feasibility.md#ordinary-aes-native-checkpoint--10-november-2026)
passes baseline CPU admission and 19 ordinary AES tests in the changed SAC-off
guest. Preserve the historical Device Guard refusal and the separate held S134
artifact. The hosted SDK route retains its diagnosed preflight failure and is
parked while this guest supplies the next bounded environment. Complete exact
source/graph/artifact/job admission before the KE probes. The observable exit requires
actual Windows trust, exporter, closure, original-control handoff and cleanup
results, not another portable model or cross-build. Use the existing finite
one-heavy-job/one-inner-worker recipe and stop on resource preflight failure.
The later [11 November cookie decisions](../nevrotick-owner-decisions.md#61-s22-cookie-reissuance)
accepted fresh wire cookies with explicit never-invoked return and
[zero-cookie rejection preserving healthy Pending state](../nevrotick-owner-decisions.md#62-s22-zero-replacement-cookies).
Their accepted policy no longer awaits a decision; production provider, graph,
ordinary trust, runtime and native qualification retain their separate gates. Do not repeat completed Core
contract or qualification stages. The five-GiB full-row/mutation floor and all
isolation and metric requirements remain unchanged.
The [native KE refusal checkpoint](../../tasks/s0.1-crypto-feasibility.md#native-ke-refusal-checkpoint--10-november-2026)
now completes five admitted argument/connect/malformed-TLS/EOF cases in this
guest, with 18 outputs / 3,975 bytes and original primary/secondary errors
retained. A successful release/v3 link and later static readback are separate
from the original build run's retained five-GiB stop. Its then-next native action was
the [healthy loopback fixture](../../tasks/s0.1-crypto-feasibility.md#controlled-healthy-windows-ke-fixture--10-november-2026),
whose contract is reviewed and source is authored but uncompiled. Its read-only
preparation stopped before guest dispatch; 928 MB available physical host memory
does not meet the 2048 MB minimum. Hold compiler/native work until David resumes
after headroom is established; preserve WSL settings and the prepared guest.
The four-case controller and HOST memory parser now have their
[source checkpoint](../../tasks/s0.1-crypto-feasibility.md#source-only-continuation-under-the-resource-hold):
the parser passes 18 pure tests; controller parsing/execution, peer checks,
ordinary trust/revocation and native helper controls remain prerequisites before
setup/effects or execution. No healthy TLS,
KE/exporter, native cleanup, full mitigation or 26H2/Server qualification follows
from these refusal cases. Preserve the prepared guest, process-only
`RemoteSigned` scope, historical CPU/AES tooling-custody limitation and all
unrelated holds; the crypto task owns exact identities and results.
The completed strict-verifier source correction follows the reviewed
[strict laboratory certificate-verifier correction](../../tasks/s0.1-crypto-feasibility.md#s22-strict-laboratory-verifier-source-child--9-november-2026):
cached-chain refusal settings, initialized policy-call status and checked date
conversion in the existing Windows route. The subsequent
[real laboratory KE/exporter producer](../../tasks/s0.1-crypto-feasibility.md#s22-real-laboratory-keexporter-producer--source-contract-9-november-2026)
now has its source, exact Windows/host graph and advisory/licence policy checks.
Its current checkpoint passes 24 host unit tests and two actual CLI cases in
ordinary, verify-release and release profiles, plus both-target compiler/lint
checks. Earlier private Windows rustdoc and seven external compiler consumers
retain their unchanged production-source scopes. A demonstrated primary-error
precedence defect has behavioral RED/GREEN. Its tested standalone lock is
published locally; product dependencies are unchanged.
Four constructor controls and the bounded EOF detector supplement the complete
108-descriptor inventory. All 32 host-present descriptors reconcile as 14 caught
and 18 compiler-unviable, with no survivor or timeout; unviables receive no kill
credit, the empty generic-helper denominator has no score, and 76 Windows-only
descriptors remain unexecuted. Fresh host coverage includes the real CLI while
retaining the raw threshold failure for the additionally built legacy executable
and inline-test/absent-Windows limits. These results close no complete 90%/95%
or native gate.
That standalone checkpoint left provider/packet-AEAD, cookie and
production-generation preparation to its successors. The later Engine feature
now contains protected UDP and the accepted cookie transitions, as recorded
above. Genuine ordinary-store trust, real TLS/exporters, cleanup, target/native
qualification and complete critical-file gates remain held or unfinished before
product adoption. These source checkpoints select no shipping
trust policy and lift no Windows/native or other execution hold.
The completed independent laboratory sealing child is the existing AES witness's
[algorithm-15 request-sealing bridge](../../tasks/s0.1-crypto-feasibility.md#s22-laboratory-request-sealing--source-contract-9-november-2026),
with an independently reviewed two-stage contract and complete-packet oracle.
Its initial Linux checkpoint now passes both-target graph/policy checks, Clippy,
19 ordinary/19 release tests and eleven doctests on its recorded candidate.
Its four declared private source faults now reach the intended assertions, with
zero generated-mutant credit. Fresh coverage meets each selected 90% line gate
(36/36 executable lines in each file). The original seven-mutant strict
instrument remains recorded with seven compiler-unviable outcomes and no score.
The separately qualified mutation-only instrument permitted by hardening §9.4
now passes both selected-file 95% gates: two of two viable sealer mutations and
six of six viable staged-decoder mutations caught, with five type-unviable
variants and no survivor, timeout or exclusion. The
[accepted receipt and generation reconciliation](../../tasks/s0.1-crypto-feasibility.md#s22-qualified-mutation-instrument--9-november-2026)
retain actual flags, the compiled wipe-defect control and ungenerated guarantees.
Ordinary strict compiler/release policy stays unchanged. The subsequent
[actual KE-to-request handoff](../../tasks/s0.1-crypto-feasibility.md#s22-actual-ke-to-request-laboratory-handoff--9-november-2026)
now has producer/receiver source with a completed scoped
[source/host checkpoint](../../tasks/s0.1-crypto-feasibility.md#handoff-sourcehost-final-qualification--9-november-2026):
after successful TLS closure it seals the first exact cookie with C2S before
final commit and original CNG shutdown, then destroys secrets and reports counts
only. Its two selected per-file gates pass; hosted/native follow-up remains
subject to the current routing and holds, without repeating its contract freeze
or the old sealer campaign. A production association/currentness issuer,
provider and native qualification remain open; counts establish no authority.
At that earlier checkpoint, the parallel W11-W05/S0.2
[exact-role privilege-admission source child](../../tasks/windows11-integration.md#exact-role-observation-and-startup-source-contract--9-november-2026)
has completed contract review, actual-consumer RED→GREEN and the platform owner's
ordinary/coverage/mutation gates. Both roles now use the complete captured set
before worker preparation or Running. The separate standalone host/error/
diagnostics metric gates are also complete in the exact
[final privilege checkpoint](../../tasks/windows11-integration.md#portable-service-privilege-checkpoint-final-qualification--9-november-2026),
published as signed `6b9e3d1`; native qualification remains distinct.
Core/engine, shared manifests,
locks, schemas and verification policies remain coordinator-owned, and the cloud
agent's metadata MD-P1–MD-P3 assignment is retained. These earlier assignments
do not schedule parallel work during the current Core/Engine-only focus.
The finite child selects no shipping clock limits
or defaults. Ordinary NTS retains its priority; the later experimental Engine association
and accepted cookie transitions do not close S2.2's production provider/trust,
runtime, native or receiving-issuer gates. The parallel W11-W05/S3.1
cloud source child arrived as `c4f434c` under its existing task. Its imported source
is disjoint from the checked Core inputs. Recovered local service receipts are now
present under `artifacts/windows-services/recovery-20261107-v1`; the
[independent W11 revalidation](../../tasks/windows11-integration.md#ordered-continuation-in-the-existing-workstream)
recorded the narrower historical three-fact admission; the current addenda retain
the implemented exact-role extension, completed portable caller qualification and
remaining native qualification.
At that recovery checkpoint, its evidence matched the parser/native adapter but not the then-current
startup caller (408 matching/33 different source bindings), so its historical
metrics do not qualify the current service candidate. Retain the explicit source,
raw-evidence and native/product gaps before adopting metrics. All execution holds
remain. It owns no Core/engine
algorithm, shared manifest/lockfile or coordinator qualification policy.

**9 November Sandbox disposition:** the baseline CPU probe and three AES v3
witnesses cross-link successfully, but application-control policy refused the
probe's guest launch (exit 4551). CPU admission and all AES native tests remain
incomplete. [W11 §4.19](../../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
retains runtime metadata admission, the refusal and verified owned-guest disposal.
Preserve the block and qualify the authored laboratory KE-to-request handoff
through its admitted host/cross-target checks; no repeated native campaign,
protection change or host fallback follows.

The parallel portable service-diagnostics source arrived in `f9cc578`; its eight
service fixture/task paths leave the checked Core product inputs unchanged.
Source integration alone adopts no unreviewed service metrics or native pass.
David has now assigned the cloud agent completion of MD-P1–MD-P3 under W11-W10:
start from the repaired metadata source and existing qualification checkpoint,
freeze/re-admit its tools and complete inventory with **four workers**, preserve
all thresholds/isolation, and exercise/read back validate → generate → check.
It owns metadata qualification and demonstrated metadata repairs separately
from Core, and must deliver a portable raw-evidence bundle for independent
review. The coordinator retains shared manifest, lockfile, policy and schema
custody. This assignment supplies no new Core prerequisite or native/package
qualification and lifts no execution hold.

The earlier412-input103-test checkpoint retains only its historical scope.
Three completed source reviews settle private pre-acquisition chart/completion
association, per-completion accumulation with explicit0/1/2 insufficiency,
failure-atomic oldest-only fitted-row replacement at64, and the final exclusive
revision/context/quality/original-age publication guard. These engineering
choices do not create missing production suppliers. Q1 closes the specific
calculation dependency through actual `TransportFacts` plus mandatory explicit
checked assumptions and the already specified source-derived formula. Its result
remains conditional nominal quality, with no default assumptions or physical
calibration claim. Rust history integration, production admission and an
Engine-to-Core Cargo edge remain held. Operation-local borrowed fit evaluation
remains selected; copied declarations and retained report lifetime cannot supply
actual private producer association or retrospective source authority.

The qualified acquisition retains its original scope:
It selects three planned sequential attempts to one controlled loopback
peer, an actual shared origin and consume-once terminal delivery. Numerical
refusal must not restore a consumed request. Retain original capture/age and
distinct request/source identities, bounded resources and explicit unavailable
production admission; no engine-to-Core graph edge or fabricated quality input
follows. Retain N1/N2's original-row associations, exact anchors, conversion
bounds, dyadic scales and whole-window divisors for their later real receiver.
The actual production receiver remains open; existing history remains fixture-only.
Keep genuine date/scale provenance, signed raw RTT versus adjusted delay/root/
capture uncertainty, justified whole-window divisors and current publication
guards explicit.
Production history insertion remains held until the complete contract and its
prerequisites are settled. Preserve the 90% executable-line and 95% per-file
viable-mutation gates, existing budgets, nonempty denominators and independent
alternatives for ungenerated behavior. Historical scores cannot be transferred.
Owner: engine/domain/QA; requirements: REQ-8/BND-1 and applicable
CHECK-6/7/8/11/14/25/27. Environment: admitted Linux with controlled peers;
`authentication=none eligible=0`, no estimator vote or clock effect. Independent
truth includes exact dyadic cases, actual captured-clock reconstruction and the
shared diagnostic writer checked against the same real-UDP report, including
coherent-substitution faults. Full leap/scale admission, DNS/KoD scheduling,
statistical uncertainty/divisors, NTS and native Windows evidence remain later
owners. This is bounded acquisition/receiver work; it does not activate production history or a
new runtime framework/formal campaign.

Mandatory garde-backed/private construction, checked arithmetic, independent
unit/property/boundary tests, 90% security-primitive coverage, 95% per-critical-file
mutation, source/graph/security/native/package/release gates remain required.
David reaffirmed scoped owned-Sandbox native work on 9 November; apply
[W11 §4.19](../../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
for current controller/session/resource and exact guest-job admission. Live-host
configuration/security/service/clock/trust changes and the blocked S134 artifact
remain outside that authorization. Separate AES fuzz, optional-storage and UI-M0
D1–D3 holds remain unchanged. OD-05's complete hardened MSIX and David's release authority
remain unchanged. The finite phase-plan and conditional frequency-prior children have selected
GNU exits; continue the reviewed S2.2 source preparation above. Full S1.4/P1 remains open. Formal
obligations remain post-V1.

### Retained proof history — superseded scheduling

The dated proof record below preserves actual results, failures and source
limits. Its old proof-first, next-action and proof-blocker wording is historical
and is superseded for pre-V1 routing by the amendment above.

**UI direction amendment — 5 November 2026:** Slint is the accepted default under
[OD-13](../nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit).
The [existing UI-M0 handoff](../../tasks/ui-m0.md#slint-migration-handoff--5-november-2026)
owns pending product graph/licence admission and adapter migration. It supplies
no new implementation priority, native authorization or qualification pass;
the current product continuation above remains the executable task.

**Mandatory mathematical proofs — 5 November 2026.**
[OD-10](../nevrotick-owner-decisions.md#14-od-10--mandatory-mathematical-proofs)
requires machine-checked product mathematical proofs under
[architecture §20.1.1](../windows-time-architecture.md#2011-mandatory-mathematical-proofs--5-november-2026)
and [hardening §9.6.1](../windows-time-development-hardening.md#961-mandatory-product-mathematical-proof-gate--5-november-2026).
The existing [S1.1c proof chain](../../tasks/s1.1-time-domain.md#mandatory-proof-continuation-and-remote-integration--5-november-2026)
now records scoped rounding/valid-window era and named domain/helper
qualifications, with their controls, restored passes, exact bindings and explicit
trusted components. These results do not complete P1 mathematics.
The [leap task](../../tasks/s1.4-leap-policy.md#rust-contract-audit-follow-up--5-november-2026)
also records a qualified full-typed-domain coverage-prefix proof, with three
compiled boundary defects and restored health. Its checked-value assumptions,
trusted view correspondence and omitted constructors/ledger scan remain explicit.
Next complete the actual public `EraWindow::new`/Garde constructor proof after its
qualified [Cargo/model preparation](../../tasks/s1.1-time-domain.md#public-constructor-model-inspection--5-november-2026):
the full raw-input success/error/retention obligations, all safety/unwinding and
sanity checks, source defects and restored healthy proof must qualify together.
Use the existing task's finite campaign budget and remaining-proof inventory;
frontend/IR success and historical incomplete attempts supply no constructor
theorem. The first attempt stopped before the solver on a reproducible Kani
padded-union model-type defect. Follow the
[existing repair checkpoint](../../tasks/s1.1-time-domain.md#public-constructor-proof-checkpoint--5-november-2026)
for an isolated, separately qualified verifier candidate; do not repeat the
unchanged campaign or disable model/safety/sanity checks. The coordinator
reconciles the integrated candidate after remote sync.
The isolated compiler repair has now passed its 46 binding tests and eight
bounded verifier controls, including the intended assertion failure and restored
healthy pass. Its private LLVM layout repair lets constructor compilation reach
CBMC, but the full-domain and constant-rejection 120-second attempts timed out
without returned checks. These tool results establish no constructor theorem.
The [coordinator checkpoint](../../tasks/s1.1-time-domain.md#public-constructor-proof-checkpoint--5-november-2026)
now ends at source preparation: follow-on target-refinement and property-ID
driver patches are held unbuilt, unexecuted and unadopted. No further Kani
engineering, driver build or constructor solver campaign follows automatically. The raw
constructor proof remains mandatory and open; dependent acceptance stays held.
Continue independent product-proof obligations within the existing inventory
using admitted tools. Revisit a Kani extension only through a separate finite,
reviewable benefit/qualification decision.

The first completed independent Core leaf is the
[Core endpoint-finish checkpoint](../../tasks/s1.3-source-selection-readiness.md#independent-endpoint-finish-proof-checkpoint--5-november-2026):
the actual integer-only outward-rounding helper over its complete raw domain,
using the existing admitted verifier unchanged. Its five-job healthy/defect/restored
campaign qualified only that helper's full raw domain. The
[Fraction constructor checkpoint](../../tasks/s1.3-source-selection-readiness.md#fraction-constructor-proof-checkpoint--5-november-2026)
has also qualified `Fraction::new` over every raw `(u64, u32)` input, with complete
admission/rejection, exact retention, zero canonicalization and its own three
compiled defects/restored proof. Endpoint reuse across the additive shared-runner
changes has a separate reviewed irrelevance argument. The
[comparison checkpoint](../../tasks/s1.3-source-selection-readiness.md#comparison-final-qualification--5-november-2026)
has also qualified exact rational order, required success and lossless alignment
over every checked fraction pair, with twelve assertions, twenty covers and its
three compiled defects/restored proof. The same task's
[arithmetic checkpoint](../../tasks/s1.3-source-selection-readiness.md#arithmetic-terminal-checkpoint--complement-qualified-addition-open)
qualified complement's complete five-job group. Addition's first healthy proof
timed out at 60 seconds with zero checks, stopping the ten-job cohort at job 6;
addition and row 3 remain incomplete. No retry, wider limit or stubbing followed.
**Conditional Verus trial — 5 November 2026:** David asked to use Verus if it
offers a justified benefit and to document that work. The actual addition timeout
met the earlier assessment's reconsideration trigger. The
[bounded Core readiness trial](../../tasks/s1.3-source-selection-readiness.md#verus-addition-pilot--5-november-2026)
now ended **DEFER** after its three preparation commands: the pinned Verus release
rejects required `u64::checked_shl` before SMT. An earlier ghost-assertion type
error was repaired within the same cap and remains retained as a harness failure.
No product proof or Verus adoption followed. Do not restart this exhausted
candidate, add project assumptions, narrow the domain or rewrite executable
arithmetic to suit it. Reconsider only when the actual APIs are supported through
a separate finite checkpoint. No tool/CI or global phase gate is added.
Completed Kani proofs remain reusable and held extensions are not reopened.
The independent
[scaled-value split proof](../../tasks/s1.3-source-selection-readiness.md#split-terminal-qualification--5-november-2026)
then qualified its complete five-job full-raw-domain campaign with unchanged
Kani/CBMC/Cadical, including three intended semantic defects and restored health.
The same task's [representation terminal checkpoint](../../tasks/s1.3-source-selection-readiness.md#representation-terminal-qualification--6-november-2026)
then qualified both exact raw leaves on 6 November: `signed_whole` over every
bool sign, u64 whole and arbitrary u64/u32 fraction field pair, and `from_bits` over every
raw u64 bit pattern with exact admission, sign, Q33 decomposition and errors.
All ten expected job outcomes passed, including each leaf's three semantic
defects and restored healthy proof. These leaves do not close Garde/caller
admission, fraction addition, `EndpointParts` construction, complete enclosure
or Core/P1; retain the remaining proof inventory in the existing Core task.

**Addition contract-mode terminal result, 6 November 2026:** full-domain fraction
addition remains open. The separately bounded Kani verified-callee-contract
[pilot ended DEFER](../../tasks/s1.3-source-selection-readiness.md#addition-contract-mode-terminal-assessment--6-november-2026)
at its first primitive checker: Kani exited 1 after CBMC exited 134 with an
internal `symbol_expr_type_matches_symbol_table` invariant failure in
`apply_closure`. The one attempted command returned an empty checks list; zero
callee certificates and zero product proof jobs followed. This is a verifier
compatibility failure, not a demonstrated addition defect or a mathematical
proof. No retry, source/tool change or contract-mode adoption follows.

**Ordinary partition terminal result, 6 November 2026:** the
[sixteen-job candidate ended partial DEFER](../../tasks/s1.3-source-selection-readiness.md#ordinary-addition-partition-terminal-assessment--6-november-2026).
The union proof and healthy cases 0–2 completed **631 checks and 22 covers**.
Job 5, healthy case 3, timed out at **60,018 ms**, exporting no checks.
Later leaves, all three semantic defects and all restored proofs did not run.
These four results remain bounded healthy evidence; the absent defect/restored
group and remaining domains leave full addition unqualified. No retry or
repartitioning follows this card.

**Full-addition compute-budget terminal result, 6 November 2026:** the
[dedicated Z3 compute checkpoint ended DEFER](../../tasks/s1.3-source-selection-readiness.md#full-addition-compute-budget-terminal-assessment--6-november-2026).
Its first healthy full-domain proof timed out at **300,011 ms**, exporting no
checks; no mutant or restored job ran. The exact original model, source and
custody remained intact. This follows the separate ordinary Z3 comparison's
60,012 ms timeout, not a reopened card. Neither timeout establishes an arithmetic
defect or a completed theorem. Full addition, dependent enclosure work and Core/P1
remain open.

**Manual composition terminal result, 6 November 2026:** the
[closed eighteen-command card remains DEFER](../../tasks/s1.3-source-selection-readiness.md#manual-composition-terminal-assessment--6-november-2026).
Fourteen commands ran. Jobs 1–13 completed their required outcomes with **1,415
raw checks**: 1,315 Success, 69 satisfied covers, nine intended failures and 22
Unreachable. They include three fresh actual-callee Post/actual-return seed
proofs and nine compiled controls. Job 14's actual full-domain addition proof
timed out in CBMC at **60,016 ms**, exporting zero checks; jobs 15–18 did not run.

A separate global custody failure remains preserved: an external audit import
added four Python bytecode files and a `__pycache__` directory to the frozen
source island during job 14. All 45 bound source inputs in the checkout and
frozen copy, fourteen job input trees and three callee certificate receipt seals
remained unchanged. No cleanup or retry follows. The earlier narrow premises
remain useful partial evidence; they establish neither full composition
adoption nor permission to reuse certificates, full addition or Core/P1.

**Fraction query-split terminal result, 6 November 2026:** the
[fixed twenty-command card remains DEFER/incomplete](../../tasks/s1.3-source-selection-readiness.md#fraction-query-split-terminal-assessment--6-november-2026).
Fourteen commands ran. Jobs 1–13 qualified **1,415 raw checks**: 1,315 Success,
69 satisfied covers, nine intended failures and 22 Unreachable. Job 14's
universal addition proof timed out at **60,018 ms**, exporting zero checks.
Jobs 15–20 never ran; neither the direct-witness lane nor either restoration
is qualified. Final custody, permissions and tool bookends passed across all
49 source inputs, fourteen input trees and three fresh certificates, with no
bytecode drift. The 67 focused code checks passed; the old eighteen-command
kit and ordinary defaults remain unchanged. The prefix remains partial evidence,
not full addition, tool adoption or Core/P1 completion.

The encoding/log comparison is diagnostic only: old/new symbolic steps were
33,009/25,030, VCCs 2,714/664, remaining VCCs 238/170, completed SAT calls 33/9
and summed SAT time 44.63/2.81486242 seconds. The last reported solver stage before
timeout was `Running propositional reduction`; these counts identify no completed
property or counterexample and do not establish proof completion.

The existing task's
[source-only Verus bridge preparation](../../tasks/s1.3-source-selection-readiness.md#fraction-verus-bridge-source-preparation--6-november-2026)
retains the six executable predicates with reversible contract annotations and
explicit full-domain mathematical specifications. The
[pure-bridge card](../../tasks/s1.3-source-selection-readiness.md#fraction-verus-bridge-terminal-assessment--6-november-2026)
is now terminal DEFER: one healthy command found seven private-`open` annotation
errors before SMT; zero jobs qualified and controls/restoration did not run.
The subsequent source-only revision removes exactly seven modifiers, preserving
all bodies/types; fourteen source checks pass. The fresh
[private-spec v2 card](../../tasks/s1.3-source-selection-readiness.md#private-spec-verus-bridge-v2-terminal-assessment--6-november-2026)
reached Z3 without VIR errors but closed DEFER: five predicate equalities failed;
constructor Post and three Clone bodies report modular success, with constructor
Post still conditional on failed helper equalities. Zero jobs qualified and
controls/restoration did not run. The subsequent
[bit-length dependency campaign](../../tasks/s1.3-source-selection-readiness.md#bit-length-dependency-terminal-assessment--6-november-2026)
completed all five jobs: full-raw-domain lemma and two predicate equalities,
three distinct contract defects and restored health. Its62 focused Python checks
pass;22 source files, exact executable erasure and final source/input/receipt/tool
bookends are bound. The subsequent
[constructor-Post campaign](../../tasks/s1.3-source-selection-readiness.md#constructor-post-terminal-assessment--6-november-2026)
completed all five jobs: three full-raw predicate equalities and the lemma,
three isolated Post defects and restored health, with93 focused Python checks
and24 current source files. It quantifies independently over every typed Result,
not only checked/constructor-produced values, and does not prove `Fraction::new`.
The fresh [complement v2 campaign](../../tasks/s1.3-source-selection-readiness.md#complement-v2-terminal-qualification--6-november-2026)
completed seven jobs: four full-raw predicate equalities, three arithmetic lemmas,
five intended contract failures and restored health. All143 selected Python checks
pass;30 current source files and11 executed Python sources are bound through the
captured-source guard. V1 remains closed after opaque-power preprocessing failed
before SMT; the causal correction changes only ghost constant reasoning.
The subsequent [rational-order qualification](../../tasks/s1.3-source-selection-readiness.md#rational-order-terminal-qualification--6-november-2026)
passed nineteen jobs: five full-raw predicate equalities/seven total lemmas,
seventeen intended defect failures and byte-identical restored health. All161
selected Python checks pass;33 source files/11 executed-Python records and final
guards bind the candidate. Every raw pair and exact two-span erasure remain.
The [actual-comparison source gate](../../tasks/s1.3-source-selection-readiness.md#next-source-feasibility--actual-comparison-and-native-models)
confirms missing pinned checked-shift support; direct comparison and native
Ordering equality/comparison Post/caller import stay held. Do not repeat that
unsupported campaign. The independent [RequestTiming actual-source proof](../../tasks/s1.1-exchange-association.md#request-timing-terminal-qualification--6-november-2026)
passed five full raw-pair/three-defect/restored jobs and158 selected Python checks,
with34 bound inputs/nine executed-Python records and actual clock callees.
The subsequent [actual append_depth qualification](../../tasks/s1.3-source-selection-readiness.md#selection-append-depth-terminal-qualification--6-november-2026)
passed six full raw-state/four-defect/restored jobs,671 checks and208 Python
checks, binding34 inputs/nine executed-Python records. Exact length/maximum/
selected-slot and full success/rejection frame hold over unrestricted64-bit
scratch state. Caller prefix/depth/topology and whole majority remain open.
The subsequent [actual lifecycle ordinal qualification](../../tasks/s1.3-source-selection-readiness.md#lifecycle-ordinal-terminal-qualification--6-november-2026)
passed five full raw-u64/three-defect/restored jobs,263 checks and248 Python
checks. Its complete23-enum closure,38 inputs/nine executed-Python records,
exact restoration and final guards bind the actual successor/exhaustion theorem.
The subsequent [actual source-counter qualification](../../tasks/s1.3-source-selection-readiness.md#lifecycle-source-counter-terminal-qualification--6-november-2026)
passed five full raw2^80/three-defect/restored jobs,145 properties and291 Python
checks;32 inputs/nine executed-Python records bind the exact predicate/real
constants and From/min calls. The [complete constructor source checkpoint](../../tasks/s1.3-source-selection-readiness.md#source-state-constructor-source-checkpoint--6-november-2026)
now prepares seven actual spans/23,483 bytes/23 enums, genuine Garde/callback/
constructor harnesses and six eight-file Cargo projects;14 selected vendor
packages/639 files are authenticated against policy maps. Its51 source checks
and independent review prove no constructor theorem. Zero compiler/proof commands;
source-specific admission/target/allocator/drop/unwinding and a reviewed finite
card remain prerequisites. Preserve known compiler/model holds and closed Era
attempts. Prior timing/selection/ordinal frozen mathematics
remains, with current four-role compatibility as separate evidence. Transactional
lifecycle and all fraction model/import holds and P1 gates remain open.
The [constructor return-trigger card](../../tasks/s1.3-source-selection-readiness.md#constructor-execution-gap-and-return-trigger)
retains the shared model-validation barrier and supplies no reason to repeat a
frontend-only run. Continue the independent [supporter-label source assignment](../../tasks/s1.3-source-selection-readiness.md#next-independent-core-source-assignment--supporter-labels):
full raw16-option-label array/count, exact sorted multiset/tail/error/frame and
actual sort callee. Source preparation is ready; loop/oracle/unwinding review
and a new finite execution card remain required. Generic32-value/i64/Ord sorting
and whole selection stay open; no ordinary flags or existing holds change.
Reuse unchanged scoped evidence for remaining arithmetic/representation contracts.
The complete six-equality bridge
and native Ordering correspondence/import remain open. Do not repeat closed
attempts, import an unqualified product callee or weaken the full-raw domains.
Pinned Verus may later verify the actual caller with separately Kani-proved
callees, but its existing
`--no-cheating` gate rejects `external_body` and `assume_specification`; an exact
cross-verifier source/machine-semantics bridge is required. No flag change,
adoption, new run, automatic retry or budget extension follows. Both complete
healthy/restored lanes, all eleven mathematical assertions, all23 original
concrete witnesses and original defects remain mandatory. Existing owner-
decision/tool-adoption rules, every execution hold and the separate public
era-constructor/held-verifier gaps remain. The overall P0–P7 objective remains
active; no wider phase closes.

Carry a per-algorithm remaining-proof inventory into the existing domain,
exchange, Core and [leap task](../../tasks/s1.4-leap-policy.md#rust-contract-audit-follow-up--5-november-2026)
before dependent mathematical acceptance, under CHECK-7/8/25 and correction
CHECK-10 where applicable. Cover the full admitted domain, success/error
completeness, machine/rounding semantics, invariants and promised work/termination
bounds. Existing fixture/coverage/mutation passes remain scoped historical
evidence; the rounding/era proofs do not close all P1 mathematics. Proof-tool
selection remains conditional, while deferring a tool leaves its required
property open. Continue independent authorized work without claiming the affected
phase complete. Runtime, behavioral, native and release gates, all execution
holds, and optional enhanced release provenance retain their separate status.

**Parallel ready Slint source lane:** [OD-13](../nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
authorizes complete replacement; the existing
[S0.5 source card](../../tasks/s0.5-ui-comparison.md#first-ready-source-card-and-retained-boundaries)
owns the source/lifecycle map, selected Windows backend/features and concrete
licence/distribution analysis before pinned graph admission. It can progress
alongside this proof-first Core continuation, with one graph/schema integration
owner and disjoint writable scopes. Preserve all execution holds; source
readiness grants no Windows run or completed Slint/P5 qualification.

**Prepared S2.1 source work:** the [engine integration card](../../tasks/engine-transport-pilot.md#s21-preparation--real-transport-to-an-admitted-time-measurement--5-november-2026)
records the runtime-to-measurement gap, existing fixture consumer and independent
controls. [W11-W01 §4.26](../../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026)
is partial source preparation. Continue its finite capture/mapping contract and
dependent uncertainty/Core admission when their owners reach the slice; this
adds no prerequisite to or replacement for the proof-first continuation above.

**Prepared S2.2 source work:** the [ordinary composition card](../../tasks/engine-transport-pilot.md#ordinary-full-nts-composition--s22-preparation-5-november-2026)
and [W11 §4.30](../../tasks/windows11-integration.md#430-ordinary-s22-windows-qualification--5-november-2026)
route later fresh-KE/protected-UDP/Core integration. Exact graph/trust admission,
finite contracts, the local zero-cookie decision and actual implementation/
qualification remain open. The inert formatter child has its scoped exit;
section 7 now routes reviewed S2.2 association/request preparation after the selected frequency-prior exit. Continue to
use these same owners for later dependent integration. This routing lifts no
provider/trust, native, fuzz, storage or UI hold and resumes no formal work.

The same task's [address-family card](../../tasks/engine-transport-pilot.md#address-family-admission-and-bounded-acquisition-progress--5-november-2026)
is prepared documentation for later S2.1/S2.2 scheduling and platform work. Its
contract/profile freeze and native controls enter at that dependent integration;
neither it nor the [Windows routing note](../../tasks/windows11-integration.md#427-address-family-admission-routing--5-november-2026)
changes the next executable task above.

**Execution holds and later Sandbox scope.** The [Defender incident record](../../tasks/s0.1-crypto-feasibility.md#defender-alert--windows-execution-stopped)
retains the blocked S134 stager/artifact. David's later [owner-ready Sandbox
disposition and actual readiness result](../../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
supersede the blanket stop for scoped owned-Sandbox management and separately
admitted guest work. The inert readiness smoke passed and its owned guest was
stopped; no product CHECK or effective protection profile was qualified. Keep
explicit guest identity, principal, resource bounds and experiment prerequisites.
No blocked artifact retry, host elevation/security/service/clock change or general
host Windows execution follows. The separately held AES fuzz runner must not be
retried through another invocation or agent. [Storage experiments](#84-protected-optional-storage-design-and-qualification)
remain paused independently. Independent admitted portable work continues.

**Retained S157 checkpoint:** the
[S157 selected three-owner result](../../tasks/s1.3-source-selection-readiness.md#s157-selected-three-owner-linux-fixture-checkpoint--complete)
qualifies retained original-source principal receiving through genuine chart
batches on its frozen 142-input candidate. All 22 portable rows passed, with
Core 258 ordinary/23 doctests/258 optimized executions. V3 passed 68 external
contract commands, per-file 90% executable-line and 95% mutation gates, three
actual 281-test baselines and the strict 295-variant cohort union. The principal
floor miss/native exit 2 remains separate from its exact reviewed E and adjusted
score; unviable builds and constructor/Garde controls are not kills. Mechanism
reuse retains its original compiled-input identity. Only these three selected
inert owners within the nineteen-owner manifest are closed, not the full manifest,
S1.2/S1.3/P1 or Windows/product/release qualification. Original incomplete receipts
and all spent attempts remain retained in the task.

The [S155 predecessor](../../tasks/s1.2-regression-readiness.md#s155-selected-linux-fixture-checkpoint--complete)
retains its 139-input same-chart-batch result and historical eighteen-owner scope.

The [S154c predecessor](../../tasks/s1.2-regression-readiness.md#s154c-isolated-mechanism-controls-and-cleanup--complete)
and earlier S1.3 results retain their own candidates and evidence limits. Reuse
unchanged qualified owners; do not repeat their campaigns or transfer their scores
to newly changed bytes. The task owns raw evidence and cleanup history.

**Compiler-policy checkpoint complete:** the owner's
[four-lint cohort](../../tasks/s1.2-regression-readiness.md#s156-four-lint-compiler-cohort--complete)
adopts `let_underscore_drop`, `unused_macro_rules`, `unused_lifetimes` and Clippy
`string_slice` on a separately admitted139-input candidate. It passed48 strict/
pure-API enforcement fixture lanes,37 policy/38 admission Python controls and all
22 portable workspace rows. The combined healthy control and four intended
rejections passed; original RED and zero-lane manifest-preflight receipts remain
retained. Only the required root-manifest identity was refreshed; dependencies,
grants, profiles, toolchain and target flags are unchanged. `panic_in_result_fn`
remains deferred. This changes no CPU baseline or historical Core mutation score;
refresh later dependent numerical-analysis bindings for the new candidate.

**S158 bounded checkpoint complete:** the
[final chart-aware combination qualification](../../tasks/s1.3-source-selection-readiness.md#s158-final-qualification--nine-selected-owners)
binds 152 product inputs (`5f0a23c1…`). All 22 portable lanes passed, with Core
282 ordinary/24 doctests/282 optimized tests; strict typing/contracts, nine-file
coverage, all nine mutation cohorts, exact receipt union and 13 four-carrier
validation-mechanism observers passed. The mutation census is 881 generated,
494 caught, 23 exact equivalences, 364 unviable and zero timeouts. This qualifies
the selected nine of 23 critical owners within the inert host scope. Earlier
failed/incomplete attempts and full resource charges remain in the task.

**First pure S1.4 consumer qualified within its selected scope:** the
[reference-input readiness checkpoint](../../tasks/s1.3-source-selection-readiness.md#s14a-final-qualification--one-selected-owner)
binds 154 inputs (`c4b6df22…`). All 22 portable lanes passed, with Core 286
ordinary/27 doctests/286 optimized tests. External contracts, strict Python
controls/typing, 96/96 executable-line coverage, mutation and exact singleton
union passed. All three viable variants were caught; ten of the 13 generated
variants were unviable, with no missed/timed-out/equivalent/error outcomes.
The four independent Garde mechanism observers also passed their prescribed
outcomes. This qualifies one selected owner of the 24-file critical manifest,
not the whole Core. The independently reviewed
[same-reference composition](../../tasks/s1.3-source-selection-readiness.md#s14b-final-qualification--three-selected-owners)
passed all 22 portable V6 lanes on 156 inputs (`6f5471fe…`), including the
later three-unit cancellation controls: Core 290 ordinary/
27 doctests/290 optimized tests, including four new mathematical/consumer
journeys. Coefficient bounds reach actual projections and complete descriptor
comparisons. Its selected V3 external contracts, per-file coverage, all three
mutation cohorts and exact 251-variant receipt union passed. The raw roundoff
miss/native exit 2 remains separate from its one reviewed equivalence; both
equality faults are now caught by the strengthened bound assertion. All seven
actual validation-mechanism controls passed their 14 required command outcomes.
This closes three selected owners of the 24-file manifest, with no full S1.4/P1
or Windows/product claim. The independently reviewed
[modeled achieved-phase receiver](../../tasks/s1.3-source-selection-readiness.md#s14c-final-qualification--one-selected-owner)
passed all 22 portable authoring lanes: Core 295 ordinary / 30 doctests /
295 optimized, including the genuine retained-history consumer. Its 2,765-field
census funded completed external contracts, 184/185 executable-line coverage,
singleton mutation and exact union. All 11 viable variants were caught; 16 were
unviable, with zero survivors/timeouts and E empty. Four actual validation
controls passed eight commands, and the supplemental public caller passed two
commands covering all rejection priorities plus a same-owner valid neighbor.
The final actual-inventory Python suite passed 314 tests, exit 0. First failures,
partial failed-test counters and all source-work charges remain in the task.
This qualifies one selected owner of 24, with no instrumented branch, full P1 or
Windows/product claim. Preserve pre-admission rejection and post-admission
invalidation. The active-time delivered-rate contract is now frozen in the
[current Core task](../../tasks/s1.3-source-selection-readiness.md#modeled-settled-active-time-delivery--implementation-contract).
Its [final selected checkpoint](../../tasks/s1.3-source-selection-readiness.md#settled-rate-final-qualification--four-selected-owners)
now records completed portable, contracts, coverage, four mutation cohorts and
exact union on the V8 candidate. All 136 viable variants were caught; 151 were
unviable, with no survivors, timeouts or E entries. Retain its source/recipe
bindings and original-producer mechanism controls; do not restart the contract
freeze or promote this selected scope to the full 24-owner manifest or P1. Preserve separate
clock domains, actual delivered portions, duplicate/unknown outcomes,
interval-to-chart meaning and outward arithmetic bounds. Do not send rounded
integrated phase through the exact-scalar zero-input-error constructor. Broker
effects, ongoing native rate behavior and controller equations remain later work.
The existing reference-input owner already binds a complete mathematical chart
instance and admits genuinely emitted Ready evidence through an owner-borrowed token.
Keep genuinely emitted observation
evidence and source identity separate from the explicitly modeled current
mapping. Confirmed no-effect feedback preserves coordinates; changed or unknown
effects invalidate old inputs without manufacturing a mapping or new observation.
The broker owns operation identities, authority reservations, actual effects and
durable settlement. Quantitative achieved-effect composition and active-time
slew delivery precede their dependent controller/holdover/leap equations.
Carry the same actual adaptive report, common-reference descriptor, observation
identity/ages and separate arithmetic bound through geometry and consumers.
Repeated evaluation creates no fresh observation credit; auxiliary rows or an
unrelated fit cannot become fitted anchors, and fitted-intercept SD cannot be
paired with a raw-anchor center. Preserve independently configured minimum
agreement, no single-peer fallback and failure atomicity. Stateful generation
continuity and actual achieved-correction admission need their own contracts;
a mathematical chart grants no acknowledgement or clock authority. The
[pure-leap entry table](../../tasks/s1.4-leap-policy.md#11-entry-conditions-after-the-current-core-checkpoint)
distinguishes completed S157/S158 predecessors, scoped S1.4a–c evidence,
the completed selected rate-delivery checkpoint and the leap child's finite
date/data/import freeze. The later [pure contract preparation](../../tasks/s1.4-leap-policy.md#14-pure-knowledge-contract-preparation--4-november-2026)
records current selected bounds and pinned inputs. Its subsequent
[implementation continuation](../../tasks/s1.4-leap-policy.md#15-pure-implementation-authoring--5-november-2026)
now has real checked history/interpretation, deterministic offline generation
and an initial 22-lane portable pass. New-owner external contracts, coverage and
mutation qualification remain in progress. Calendar construction does not
consume broker acknowledgements or production freshness/defaults, whereas
dependent controller/guard equations retain their actual numerical and runtime
prerequisites. This clarification does not move the current Core queue.

At each bounded checkpoint:

1. Recheck live HEAD/index/working bytes, active owners, task addenda and exact
   source/graph admission; the task may advance while this plan is being read.
2. Establish independent valid/rejected neighbors and reached bypass/transition
   controls, then implement the smallest ready owner under section 3's contracts.
3. Qualify the candidate with its selected format/compiler/Clippy, ordinary/
   optimized, contract and applicable 90% line/95% mutation/mechanism evidence.
   Preserve first failures, finite reservations and actual discovery/execution.
4. Update the existing task's short status, candidate, result/gaps and next action.
   Full P1, native Windows and product/release qualification remain separate.

**Other ready or phase-triggered source work:**

| Owner / existing workstream | Disposition and next action |
| --- | --- |
| UI/dependency/licence, [current S0.5 goal](../../tasks/s0.5-ui-comparison.md#active-goal--finish-the-complete-slint-gui) and [GUI handoff](../../tasks/slint-gui-handoff.md) | Reconcile the implemented v0.4 fixture GUI and original GUI GPL3 graph against the combined candidate. The later [HTML updater checkpoint](../../tasks/slint-gui-handoff.md#html-updater-prototype--25-november-2026) still needs browser review. Reuse the [implemented Rust/Slint simulation](../../tasks/slint-gui-handoff.md#implement-the-one-consent-about-simulation--26-november-2026). Retain exact branch receipts, main's pilots/reaffirmation and the planned P3/P5/P6 hardening handoff; native/backend/critical-text approval and release gaps remain. No additional toolkit selection or legacy Win32 instrumentation prerequisite; live P5 and D1–D3 retain their triggers. Serialize shared graph/schema changes; native/fuzz/storage holds remain. |
| Domain/core → P2 → S0.4/P4, [S1.4 leap policy](../../tasks/s1.4-leap-policy.md) | Pure checked knowledge/interpretation and offline generation have completed their recorded final host qualification; preserve those receipts and route the current product continuation through section 7. Its [entry table and finite contract](../../tasks/s1.4-leap-policy.md#11-entry-conditions-after-the-current-core-checkpoint) preserve completed predecessor scopes. Route protocol admission and native mapping/recovery to their later owners; do not require all production S1.3/Windows work for static calendar construction. No execution hold is lifted. |
| Build/CPU/hardening, [section 8.1](#81-x64-baseline-and-runtime-optimization-workstream) | The Windows target and exact checker select the required x86-64-v3 floor under the 6 November owner clarification. Apply the [28 November closure queue](../../tasks/build-optimization.md#exploit-hardening-closure--28-november-2026) to actual target/native/prebuilt/generated inputs and per-artifact gates; common flags do not qualify every module. Prepare lower-baseline-compatible launch admission and role-specific source work with W11-W05/W11-W10 and the GUI owner. Native CPU/OS/VM, runtime enforcement and final signed-artifact evidence remain open. Coordinate shared inputs with the lint/Core owner and preserve historical receipts. |
| Storage, [ST-W01–ST-W07 queue](#imported-hardening-work-queue) | The [10 November ST-W01 card](../../tasks/windows-protected-storage.md#7-st-w01-documentary-card--10-november-2026) completes the bounded documentary handoff with one proposed row, outcomes, ownership, eight planned traces and exact engineering blockers. No executable construction, ST-W02 admission or native pass follows. Other contracts apply before dependent adapters; implementation admission and the storage pause retain their separate gates. |
| Acquisition/platform, [W11-W01–W11-W10](#85-windows-11-integration-research-and-qualification) | W11-W01 has a settled finite supplier/receiver contract and [partial implementation preparation](../../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026). Prepare the actual capture/mapping issuer and justified physical profile, resolve selected SDK/backend questions, and apply [TQ-01–10](../../tasks/windows11-integration.md#timestamp-qualification-matrix--18-november-2026) at the reached owner. Optional packet/hardware timing remains conditional; reuse completed research without a broad survey or native probe. |
| Catalogue/source/release, [existing catalogue task §8](../../tasks/server-catalogue-and-statistics.md#8-offline-publisher-collector--4-november-2026) | The five-role documentation integration is complete; the later owner-authorized continuation adds a bounded offline Python input stage for R candidates and revalidated semantic diff under `tools/`. Its exact host-fixture/review evidence is separate from product/native qualification. Next prepare explicit operator evidence/approval binding and the relevant C schema, preset/policy and compatibility contracts. OPEN-CAT-02/R-04/OD-03 retains membership and automatic-replacement scope. This adds no prerequisite to Core, format benchmark or public-server probe. [OD-04 §6.7](../nevrotick-owner-decisions.md#67-sqlite-advisory-statistics--29-november-2026) selects SQLite for separate advisory Q qualification. The historical no-raw Q0 pilot retains its original limits; the 2 December §6.7.5 extension adds the selected recent-observation and final-window requirements. Freeze a workload-derived complete-family B_Q with automatic bounded cleanup, reserved finalization/recovery capacity and quota-refusal evidence before production writing. Applicable audit findings remain open and Q-J is historical/reference material. |
| Package/lifecycle, [Windows task §4.17](../../tasks/windows11-integration.md#417-primary-coordinator-adoption-of-the-selected-msix-profile--3-november-2026) | Earlier selected complete-MSIX/source-profile adoption is recorded. Supported provisioning and independent-removal recovery remain unresolved under W11-W05/W11-W10. |
| Package/lifecycle, [later handoff §4.18](../../tasks/windows11-integration.md#418-local-routing-of-provisioning-research-and-sandbox-guidance--3-november-2026) | The primary coordinator now records reconciliation of the later provisioning/removal and Sandbox findings at the completed S155 checkpoint. W11-W05/W11-W10 retain the next source/design action; no activation/recovery alternative or execution permission is selected. |
| Package/lifecycle, [current refinements §§4.24–4.25](../../tasks/windows11-integration.md#425-independent-removal-with-outstanding-recovery--5-november-2026) | [OD-05 §7.11](../nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026) selects one joint feasibility profile and [Sandbox proof §4.44](../../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026). Verify W32Time stopped/disabled before normal product-service startup, with recovery armed first. Actual provisioner rights and fresh independent activation with recovery pending remain open; the exact production composition is unselected. Current Core order and scoped native admission remain. |

Keep these assignments in their existing task chain. The current Core work
consumes no Windows service/storage/package adapter, so those source-only cards
add no prerequisite to its continuation. Apply the imported W11/ST-W contracts
before related adapters even if optional-cache integration comes later.

**Held continuations:** after the applicable stop is explicitly lifted and the
selected experiment's own admission, bounds and restoration are ready, the
[crypto task](../../tasks/s0.1-crypto-feasibility.md#native-memory-admission-refresh--2-november-2026)
owns CNG memory/lifetime work, and the
[engine task](../../tasks/engine-transport-pilot.md#s40-mandatory-completion-owners-and-current-native-baseline)
owns native completion/heap/resource qualification. Resolve the complete debugger/
mechanism requirements before another CNG profiled run; retain both symbol stops
and restoration receipts. Historical native observations and host S42/S43 gates
qualify neither current native teardown nor full NTS operation.

The [protocol task](../../tasks/s0.1-protocol-comparison.md) owns the already
implemented inert KE framing/negotiation/exporter/envelope/plaintext kernels;
the [standalone AES-SIV checkpoint](../../tasks/s0.1-crypto-feasibility.md#staged-aes-siv-contracts-and-mutation-checkpoint--2-november-2026)
retains its authenticate-then-frame evidence. Reuse qualified kernels at the
actual future consumer. Parsing or standalone crypto success grants no association,
cookie, sample or clock authority; provider/trust/graph and complete S2.2 gates
remain open. The [QF dispositions](#83-wip-code-quality-feedback-and-bounded-follow-up)
below govern any remaining maintenance work without reopening closed experiments.

## 8. Performance, limits and qualification environments

Use [architecture §17](../windows-time-architecture.md#17-resource-and-performance-targets)
and [§17.1](../windows-time-architecture.md#171-bounded-async-and-native-work).
The following are **unmeasured initial targets**, to freeze or explicitly revise
with evidence, not achieved performance or authority to loosen limits.

Apply these measurements to each claimed client/Server profile in the existing
[platform matrix](../../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026).
Attach matching physical timing/power and CHECK-21 hardware evidence where
required; client results cannot fill Server cells. Availability, suitability and
actual results remain separate. The durations below retain their existing phase
gates and authorize no immediate campaign.

| Measurement | Initial target and required context |
| --- | --- |
| Service memory | Engine + broker ≤32 MiB steady-state private bytes; p95 one-second samples over a one-hour admitted-profile run after warm-up; qualify the proposed five-group cohort and retain the four-source control; peaks separately. |
| UI memory/lifecycle | Visible UI ≤48 MiB; separate optional tray budget; default closed UI has no process. |
| Idle service CPU/wakeups | ≤0.1% of one logical CPU averaged ten minutes; ≤4 timer wakeups/second in the canonical idle tracking condition; retain burst data. |
| UI latency | Local-action p95 <100 ms; cold usable window <500 ms on named hardware; network/UAC separate. |
| Storage/package | Aggregate 10 MiB rotating diagnostic budget; initial ≤20 MiB compressed complete MSIX, without hidden runtime downloads; this remains an unmeasured target. |
| Long run | One-hour baseline and 72-hour reconnect/fault soak; no unexplained retained handle/thread/allocation growth before teardown. |

Retain the canonical hard configured cap of 16 logical sources, 64 history samples
per source and separate maximum-two helpers. OD-23 sets default `q = 3` with
Advanced integer range `1..15`, `W >= 2`, `q <= W` and the working-population majority;
default three can pass counts with three unanimous groups. Its recommended five-group
target does not settle OD-03's shipped preset or resource qualification.
Freeze protocol/IPC/string/cookie/queue/file/error
limits from their canonical contracts before exposing inputs; test exact accepted
neighbors and one-over-limit rejection plus aggregate pressure.

P0 starts with at most two submitted native jobs, including waiting jobs, no
separate backlog and at most one acquisition job per endpoint. Each actual job
owns its permit until completion. The proposed KE profile is 128 KiB overall,
acceptance of at least 65,536 bytes, 20-second connection/handshake budget and
at most two concurrent exchanges, subject to protocol/interoperability and native
completion qualification. A timeout cannot preempt a synchronous Windows verifier
callback. Qualify the complete exchange off the responsive engine loop; engine-only
Tokio does not mandate `tokio-rustls` or runtime dependencies in other components.

The [current Tokio usage review](../../tasks/engine-transport-pilot.md#current-tokio-usage-review--10-november-2026)
found no demonstrated correctness defect in the bounded UDP prototype. Carry
pending admission/completion, driver/pool progress and strict-publication work
through its existing S2.2 and Windows lifecycle owners; unused Tokio facilities
alone justify no feature expansion or scheduler tuning. V1 blocking isolation,
actual-completion custody and responsive control remain required, while broader
multithreading retains [MT-0's post-V1 activation](post-v1-multithreading.md).
This routing does not change the next task in §7 or lift an execution hold.

The [5 December allocator-contention qualification item](../../tasks/engine-transport-pilot.md#allocator-contention-qualification--5-december-2026)
adds allocation/free ownership and CPU-versus-wait attribution to the same
CHECK-21 receive/control and resource observations. Preserve the inspected
current-thread configuration and existing native-job admission until a concrete
measurement or integration need justifies a change. The Windows workload owns
the result; a Linux allocator comparison is no product performance evidence.
[MT-W05/MT-T13](post-v1-multithreading.md#6-acceptance-and-comparison-matrix)
carry the corresponding post-V1 comparison without changing its activation,
the current task order, qualification budgets or execution holds.

Name hardware/VM, Windows build, token, power profile, Defender/protections,
toolchain/SDK, target/features, fixtures, seeds/load, warm-up, sampling, duration,
stop conditions and cleanup. Profile useful valid and hostile/recovery workloads.
Keep AppVerifier/PageHeap corruption checks separate from uninstrumented resource
measurements; neither alone proves leak freedom. Pure host tests, Windows
cross-builds, native execution, package lifecycle and final artifact trust are
separate evidence layers.

The [ntp_usg comparison](../supporting-reviews/ntp-usg-reuse-assessment.md#useful-patterns-and-their-limits)
supplies a stage-plus-pipeline benchmark pattern for the existing
[build/performance owner](../../tasks/build-optimization.md). At a concrete
optimization question, measure the reached NevroTick stages and full useful
operation, including normal/disagreement/stale/rejection and admitted-limit
neighbors, allocation count/bytes and time as relevant. Keep the 16-source bound,
independent numerical answers, final protections and exact target/features;
do not copy the donor's 20-source workload as valid product input. This selects
no benchmark framework, campaign, performance claim or new qualification gate.

### 8.1 x64 baseline and runtime optimization workstream

**Required owner direction:** [OD-07](../nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization)
requires `x86-64-v3` as the Windows x64 minimum and runtime-selected
higher-feature optimization. Read [the research](../supporting-reviews/x86-runtime-optimization.md)
and [hardening §6.7](../windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch).
Following David's 6 November 2026 clarification, the target-specific flags and
exact checker select v3. The former generic floor is historical; its receipts do
not qualify new artifacts. The configuration change leaves lower-baseline-compatible
launch admission, native CPU/OS/VM qualification and measured speed unresolved.
V3 already includes AVX2: do not create a redundant AVX2 tier just to populate a
three-level framework. Runtime AVX-512 paths use their exact additional features;
AES/PCLMUL/VAES remain independently qualified provider capabilities.

The existing [build-optimization task](../../tasks/build-optimization.md) owns
candidate identity, admission, observations and remaining work. Use
[CPU dispatch implementation](../../.agents/skills/implementation/implement-cpu-dispatch/SKILL.md),
[optimize-rust-performance] and [qa-performance-resources] when carrying out the
changed guarantee. Scope stages to the available implementation and fixtures;
no new product crate, runtime or generic dispatch framework is required.

**Conditional SIMD memory wrapper — 15 December 2026:** consider
[`safe_unaligned_simd`](../supporting-reviews/x86-runtime-optimization.md#conditional-candidate-safe_unaligned_simd--15-december-2026)
when profiling and emitted-code evidence justify a concrete handwritten SIMD
kernel with full-width memory operations. Prefer existing safe/compiler-vectorized
code where adequate. The [build task](../../tasks/build-optimization.md#conditional-simd-memory-wrapper-candidate--15-december-2026)
owns the conditional evaluation and exact graph/native/numerical evidence;
no dependency or extra phase is selected.

**SIMD arithmetic and dispatch (18 December 2026).** Profile the optimized
v3 caller first. For repeated conditioned fits, compare scalar reuse of
checked reciprocals within one selection. If independent arithmetic remains
costly, evaluate [`fearless_simd`](../supporting-reviews/x86-runtime-optimization.md#when-to-evaluate-fearless_simd)
before writing custom dispatch. Keep chronological sums, intermediate checks
and first-error order intact. The [build task](../../tasks/build-optimization.md#evaluate-reciprocal-reuse-and-simd-arithmetic)
owns the comparison under the existing hotspot and native stages. Both SIMD
crates remain conditional. Section 7 priorities and holds are unchanged.

**Exploit-hardening closure — 28 November 2026:** the
[existing build queue](../../tasks/build-optimization.md#exploit-hardening-closure--28-november-2026)
applies [architecture §15.4](../windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission)
and [complete artifact/process coverage](../windows-time-development-hardening.md#642-complete-artifact-and-process-coverage)
to each reached build and delivery boundary. Inventory the eight current
workspace crates, actual executable/feature dependency closures, standalone and
generated programs, native and prebuilt dependencies, managed tooling and
resource-only artifacts against the dated `a95da288` source baseline; refresh
that inventory when the candidate changes. Host build scripts/proc macros and
upstream/OS modules need their own applicable treatment. The finite task rows
own the manifest, native compiler/CRT obligations, appropriate PE gates and final
candidate evidence. Missing enforcement evidence remains open work under OD-05;
an exclusion needs a supported platform, toolchain or necessary-feature reason.
Do not mark every mitigation applicable or every dependency covered merely from
a Cargo flag. Prepare source changes at their reached owners; Windows execution
and final signed-package qualification retain separate prerequisites and holds.

| Stage / owner | Next action and observable exit | Existing acceptance mapping |
| --- | --- | --- |
| Baseline configuration and artifact qualification / build owner | Maintain the required v3 Windows target entry with the entire mitigation vector. Keep exact checker/control expectations, affected policy/input bindings and skills guidance synchronized; reject generic/v2 replacement of the product floor, global v4, `native` and ambient flag replacement. Preserve historical results and obtain candidate-specific checks of actual package/feature/target/native/prebuilt inputs, portable and optimized arithmetic, Windows compiler/Clippy/link artifacts and useful failure propagation. Configuration is selected; native and final-artifact qualification remain separate exits. | CHECK-19/20/25/26; P1 S1.5 and Windows artifact rows |
| Compatibility / platform and package owners | Declare CPU/OS/VM rows; implement a lower-baseline-compatible prerequisite check before starting any v3 payload. Qualify v3 CPU plus OS vector-state availability, below-v3 refusal and masked guest features. Keep one complete MSIX and existing helper privilege/lifecycle constraints; coordinate its final delivery with P6. No unsupported-machine or v3 shipping claim before actual observations. | CHECK-19/20/26; S0.6 and P6 package compatibility |
| Hotspot and kernel / affected algorithm or crypto owner | Profile a representative admitted workload and predeclare useful-work metrics, finite bounds, guard metrics and a decision rule. Inspect emitted code before adding an optimized function. Prefer an admitted provider's existing crypto dispatch. Prepare meaningful AVX-512 candidates only where data justify them, while preserving a tested v3 implementation. This stage is required evaluation work; an unused probe is no delivered optimization. | CHECK-7/17/21/25/26 as applicable; P1 numerical work or P2 real NTS workloads |
| Dispatch safety and parity / implementation and independent QA owners | Declare each function's exact enabled features and safety preconditions. Challenge missing individual features and OS support, v3 fallback, forced baseline, and supported optimized paths. Synthetic inventories test selection only; executing a forced optimized path still requires real detected support. Preserve pure-core unsafe prohibitions, FP operation/intermediate-check order, exact integer results and failure atomicity. Reject changed rounding/underflow behavior without a separate algorithm decision. | CHECK-19/25/26 and affected contract/security scope |
| Native adoption / performance and release owners | Compare baseline and each supported optimized path on named native Windows hardware/VMs with normal protections. Observe useful latency/CPU, wakeups/power where measurable, startup, memory and binary size; retain raw results and discarded candidates. Ship a specialization only when its predeclared benefit and all correctness/resource guards pass. Reconcile final payload CPU requirements and existing baseline/soak/package gates. | CHECK-19/20/21/25/26; P2 resource evaluation and P6/P7 final artifacts |

Keep the v3 baseline prerequisite on the delivery path and execute meaningful
hotspot evaluation before closing the affected performance scope. Independent
pure S1.3 development may continue while build/native prerequisites are prepared.
Missing hardware, provider admission or representative workloads leave their
named stage incomplete; do not count unsupported execution, source-only feature
lists or repeated compile success as optimization evidence. A non-beneficial
specialization stays disabled with its evidence and revisit trigger; it does not
justify a performance claim or silently removing the required workstream.

### 8.2 Contract-review workstream and interface gates

The owner-selected [H10–H16 follow-up](../../tasks/engine-transport-pilot.md#explicit-contract-prevention-follow-up--14-november-2026)
adds targeted outcome/trait/compiler controls, two indirect-clock restrictions
and accepted-baseline review to the existing implementation methods; see
[hardening §3.4.1](../windows-time-development-hardening.md#341-explicit-contracts-against-mistaken-assumptions--14-november-2026).
Reconcile its applicable rows at the next relevant owner edit. Conditional
suppression automation, retry-observation and regression-leaf changes do not
displace §7's current Core/Engine child or reopen completed H01–H09 source work.
The documentation update executes no product check and changes no native,
hosted-policy, publication or release authorization.

The [30 October critical assessment](../supporting-reviews/architecture-contract-review.md)
and [canonical acceptance refinements](../windows-time-architecture.md#2021-contract-review-acceptance-refinements)
extend this existing plan. They do not restart P0–P7, qualify the product or block
independent current S1.3 fixture work. Close the relevant contracts before freezing
or enabling the dependent production interfaces:

| Existing stage/owner | Contract and exit |
| --- | --- |
| S0.2/P3, platform/security | Choose and demonstrate object-owner isolation through runtime creation/replacement, not DACL allow-list inspection alone; CHECK-1/15. |
| S0.4/P4, broker/storage | Freeze durable reservation/outcome protocol, explicit unknowns, mode/value transitions, slew settlement and boot/Fast Startup epochs. Fault each persistence/effect/acknowledgement seam; CHECK-10/11/12/15. |
| S0.7/P2, protocol/security | R-05 implements and qualifies §7.4's accepted ordinary 48h/24h/60s/30s lifetime/local trust policy, issuer/input coverage, native bounds and actual consumers before ordinary runtime use. S2.3 protected restoration is selected for V1; its concrete construction, original-age/current-trust and native qualification remain open. TLS resumption/cumulative resumed lineage stays a separate choice; CHECK-8/9/15. |
| S0.7/P1/P2/P4, core/security | R-02 freezes uncertainty/floor provenance and narrow supersession; bind [OD-23](../nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)'s default/configured `q`, `W >= 2`, `q <= W` and working-population majority. Complete remaining production freshness/fault qualification and the S0.5/D2 policy-Apply handoff. Distinguish retained prediction from fresh routine or exceptional agreement; CHECK-7/8/9/14/15/25. Existing pure selection fixtures remain bounded evidence. |
| S0.6/P6, installer/release | Qualify durable maintenance startup inhibition against queued SCM recovery; wrong-clock/offline signing, key policy and project-specific admission through repair/removal/restoration; CHECK-9/13/18/23. |
| P1/P7, tooling/QA | Reconcile per-critical-file functions/guards with generated and automatically absent mutants and alternative evidence. Keep the 95% gate and scoped historical receipts; CHECK-19/25. |

OPEN-5/6/8/11/14 retain unresolved policy ownership. Prepare NV-DEC-001 cards when
evidence makes a dependent material choice concrete; this assessment accepts no
new TTL, source count, correction allowance, trust exception or reset privilege.
Freeze the relevant docs, configuration and source at one commit plus identified
dirty bytes for handoff. Archived design copies and older review snapshots retain
their historical status; the current maintained authorities control.

#### Architectural closure workstream — 26 November 2026

The [architecture §22.1 inventory](../windows-time-architecture.md#221-architectural-closure-coverage--26-november-2026)
and [backlog intake](../../tasks/development-backlog.md#architectural-closure-intake--26-november-2026)
cover the eight assessed closure areas and the current temporal integration
dependency. Reuse their canonical contracts and existing owners. This work
turns remaining decisions into concrete handoffs. The
[29 November quorum decision](../nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
settles default `q = 3`, Advanced configurability and `W >= 2`, `q <= W`; the
[remaining production profile and consumer work](../windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026)
stays open. No Windows mechanism, TUF implementation, signer or additional service
is selected by this workstream.

| Preparation order and existing owners | Deliverable and readiness boundary |
| --- | --- |
| Current S2.1/S2.2/W11-W01/Core | The bounded original-receipt receiving child passed its source checkpoint. Follow [current §7 routing](#current-v1-continuation) for the clock revision/withdrawal supplier and Core history consumer. W11-W01 holds physical-reference qualification pending changed evidence or an owner decision. A controlled-profile observation can proceed independently of the shipped default preset when its prerequisites are met. |
| Parallel S0.2/S0.3/S0.6, W11-W04/W05/W10 | Prepare supported pre-start isolation/admission and independently invocable recovery through the [Windows closure inventory](../../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026). Distinguish evidence already retained from rights, invocation, current authorization and final-profile gaps. Native execution still needs its scoped admission. |
| Before dependent P1/P2/P4 behavior, R-02/R-04/R-05 and S0.4/S0.7 | Bind configured `q` (default three), current working NTS-group population `W`, `W >= 2`, `q <= W` and majority to actual Core/Engine consumers; join [Advanced settings](../../tasks/slint-gui-handoff.md#advanced-nts-quorum-handoff--29-november-2026) through S0.5/D2 before live policy Apply. Complete remaining source/freshness/fault qualification and accepted ordinary NTS lifetime/local trust enforcement. Date/era/floor and correction/holdover/epoch decisions remain separate; W11 §4.31 owns correction. S2.3 protected restoration is selected for V1; its construction, original-age/current-trust enforcement and native qualification remain open, while TLS resumption remains a separate choice. Preserve observation age, current revisions, expiry and distinct uncertainty claims; source loss changes status, never saved `q`. |
| Before each mandatory production writer/reuse path, S3.3 and original state owners | [OD-04 §6.6](../nevrotick-owner-decisions.md#66-bounded-mandatory-state-and-broker-ledger-proof--29-november-2026) accepts bounded per-owner state; prepare the [first broker-ledger proof](../../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026) with a simulated effect when S3.3 is due. Freeze [§12.1.4's physical lifetime](../windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery), actual schemas/commits/readers/caps/lawful retirement and bounded recovery. Join mandatory Engine restrictions and distinct updater trust/installed/floor classes through their writers. ST-W03 supplies object evidence; native qualification and optional-cache work retain their separate scope. |
| Before P5/P6 live Apply, maintenance/time/security with W11-W05/W10 | Complete separate UTC-producer, exact client/publisher/process graph, protected-state and supported Windows invocation/profile exits. Trust/time/storage and surviving deployment/recovery must both pass. Preserve one exact-target user intent and actual current admission. |
| At dependent integration and P6/P7, platform/performance/UI/release | Populate exact supported OS/CPU/protection/caller/registration/update-owner rows and aggregate work/storage/lease/stop allocations. Later selected signing/custody/renewal/offline/absence procedures and useful corrective delivery need actual candidate/operational evidence. |

For each row, the execution owner retains the explicit open question, concrete
artifact, enforcing consumer, prerequisite, useful allowed neighbor, applicable
malformed/unauthorized/stale/exhausted/unknown controls, finite observation and
restoration budget, and exact result/remaining gap. The detailed tasks own these
cases; do not duplicate their entire matrices here. Current decision, source,
implementation and native/delivered evidence statuses remain separate.

At the corresponding phase handoff, review every applicable inventory row and
its indirect consumers. An unresolved later choice blocks only its dependent
claim. No formal proof, optional future DNS/proxy/Khronos subsystem or unrelated
campaign is added to V1. No coverage amendment lifts current execution holds or
substitutes a documentation pass for a product exit.

### 8.3 WIP code-quality feedback and bounded follow-up

**Current disposition — 3 November 2026:** the original assessment and recipes
below retain their 1 November candidate; this table controls remaining work.

| Finding | Recorded result / remaining owner |
| --- | --- |
| QF-01 | Implemented by [S27 terminal outcomes](../../tasks/engine-transport-pilot.md#s27-terminal-outcomes-and-cargo-discovered-cli-consumers); later [S42/S43 host gates](../../tasks/engine-transport-pilot.md#s43-complete-current-engine-mutation-checkpoint) retain their exact candidates. Preserve the private outcome/payload coupling; native completion, memory/resources and production acquisition remain open. |
| QF-02 | Open at the next owned accounting-recipe/counter-family change. Typed observation/status work is separate from converting authored positional recipes and limits into named records. Preserve exact completion and independent literal expectations; do not interrupt the current Core milestone or repeat unaffected campaigns. |
| QF-03 | Completed for the [recorded bounded GNU relational-fuzz lane](../../tasks/s0.1-protocol-comparison.md#qf-03-variable-offer-fuzz-checkpoint). Preserve the request/response relationship and independent raw-byte oracle; the historical pass is not new integrated NTS/native qualification. |

The following assessment and its independent-review receipt are historical;
completed QF-01/QF-03 recipes are not instructions to repeat their implementation.

**Assessment date:** 1 November 2026. Reviewed the supplied code-quality feedback
against `b14d4e628f7d2ea5b909bf736a7bf5f908ea4e4b` and the existing dirty S26
engine/test-task delta. That delta adds processing/control tests without changing
production function bodies; its task still records execution as pending.
Recheck current bytes and active ownership before implementation. This is a
planning amendment; no fix, product test or new qualification pass is claimed.

The feedback's three proposals are useful maintenance/testing improvements;
source review established no new reachable product defect. Its approximately
80/100 score is an uncalibrated reviewer opinion, not a project metric or
readiness result. The positive observations about staged lifecycle commit,
private borrowed wire types and owned timer cleanup match the inspected code;
they establish neither complete product correctness nor native AFD completion.
Missing production features remain WIP under their existing stages.

Keep these local finding IDs in the existing task evidence chain. They supplement
the canonical CHECK requirements and do not restart P0–P7.

#### QF-01 — couple terminal engine outcomes to their payloads

**Disposition:** valid maintainability risk; no inconsistent reachable transition
was found. **Owner/record:** engine implementer in the existing
[transport task](../../tasks/engine-transport-pilot.md). **Timing:** finish the
current S26 processing/deadline/control checkpoint, then perform this bounded
cleanup before adding production states/TLS, preferably before the final engine
coverage/mutation candidate is frozen. CHECK-6/21/25/27 apply within this scope.

[`LiveSlot` and `SlotReport`](../../crates/nevrotick-engine/src/lib.rs) separately
store terminal status and optional payloads. Replace that relationship with a
private terminal-outcome enum: an ordinary header carries its stratum/facts,
a control carries its code, and I/O distinguishes a captured error from an
anomalous send length. Do not assume every I/O outcome has an OS error code:
the existing short-send path deliberately has none. Retain genuinely independent
send/rejection history; `sent` can differ before/after a confirmed send, and a
previous rejection can legitimately precede a valid result. Preserve current
public getters, CLI projection, one-way transitions and terminal history. A broad
typestate or public API rewrite is not required.

**Exit:** matching payloads are enforced by construction; real consumers retain
healthy/control/I/O and pre/post-send outcomes, current processing/control
rejection, completed-neighbor preservation and timer/error cleanup behavior.
Reuse existing cases and add only missing discriminators. Ensure the selected
runner actually executes library units as well as runtime-boundary integration
cases; the current portable engine row selects `runtime_boundary` explicitly.
Refresh affected admission, run configured format/compiler/Clippy, ordinary/
optimized and consumer checks, then affected native regressions and the declared
critical-file gates. Earlier Windows observations keep their original identities;
host tests cannot establish native completion, retention or soak.

#### QF-02 — name accounting recipes without weakening completion

**Disposition:** valid mechanical maintenance cost, not faulty accounting.
**Owner/record:** verification maintainer in the existing
[S1.3 task](../../tasks/s1.3-source-selection-readiness.md). **Timing:** at the next
recipe/counter-family change; unrelated engine/NTS work need not wait.
CHECK-19/25 apply.

The [Python recipes](../../scripts/core-combination-accounting.py) contain long
positional vectors, but runtime transport already has named fields; Rust already
has a closed operation enum and named limits. First replace authored recipes and
limits with typed named records using explicit keyword fields and no defaults
that conceal omissions. Preserve current field names/order, literal counts,
bounds, emitted bytes and complete/partial/missing classifications. In particular,
373 versus 374 getter calls must still distinguish exact recipe completion,
even below the 6720 ceiling. Completion and assertion success remain separate.

Keep independently authored numerical expectations and literal transport rows in
tests; do not derive them from production recipes. Add field/order conformance
controls across Rust emission and Python reception. Consolidate mechanical field
metadata only where it removes actual duplication; introduce no cross-language
generator or format migration as a prerequisite. If the wire format eventually
changes, version it explicitly and retain historical readers/receipts.

**Exit:** focused accounting, lifecycle-transport, native-receipt and affected
cohort/core-verifier controls preserve legacy healthy inputs, the 373/374 case,
missing/extra/reordered/duplicate fields, invalid numeric types/ranges, overflow,
unknown cases, prefixes and over-ceiling rejection. Run the admitted Python
typing checks and actual Rust emitters when changed. Qualify changed receiver
bytes in a new receipt; preserve earlier receipts. Re-admit changed inputs and
reuse unaffected evidence explicitly instead of automatically repeating the
747-variant historical campaign.

#### QF-03 — vary the offer used by response-negotiation fuzzing

**Disposition:** valid relational-fuzz gap, not a demonstrated negotiation bug.
**Owner/record:** wire/protocol tester in the existing
[S0.1 negotiation task](../../tasks/s0.1-protocol-comparison.md#pending-ntpv4-negotiation-implementation--1-november-2026).
**Timing:** before broadening negotiation/TLS integration. CHECK-6/9/25 apply.

The [target](../../policy/ntp-wire-fuzz-target.rs) already fuzzes arbitrary request
bytes. Response negotiation, however, always uses the literal offer `[15,16]`;
the response oracle hardcodes those IDs too. Existing integration tests already
cover variable/full-width identifiers, ordering, duplicate offered IDs and
unoffered selection. Extend coverage of the relationship without changing that
accepted protocol policy or claiming crypto-provider support.

Add a bounded input adapter that supplies actual request/response slices, retaining
the existing raw-message checks. Independently traverse request bytes to determine
the offered identifiers; expected membership must not use the production offer
accessor or negotiator. Include the same response accepted for one offer and
rejected for another, non-first/full-width/zero selections, overlapping/disjoint
offers, reordered/duplicate IDs, malformed duplicate records, unknown critical
records, refusals and missing cookies. Preserve request immutability and pending
output checks. A deterministic membership/context fault needs an intended witness;
label harness-observation controls separately from actual product mutations.

**Exit:** literal pair seeds verify slicing/forwarding and independent healthy/
rejected neighbors. Update target hash, seed expectations and runner controls
together; run focused wire-runner controls and its configured fuzz lane. Preserve
the existing aggregate 131,073-byte input cap, 256-run/time/RSS/allocation limits;
retain per-message boundary coverage in the raw path. Fuzz still exercises all
four owners regardless of `--subject`. Bind source/corpus/binaries and retain
earlier results. Harness-only changes need no automatic replay of unaffected
product coverage/mutation campaigns; changed product owners require their gates.

**Current next action:** follow section 7's current Core/Engine continuation. The
verification maintainer takes QF-02 at its next affected recipe checkpoint;
QF-01/QF-03 are retained results, not open implementation assignments. Qualify
future invalidating changes in new receipts while preserving prior evidence,
held trust/provider choices, resource bounds and release requirements.

**Independent review:** `/root/quality_plan_review`, fresh context
(`fork_turns: none`), completed read-only with no material findings;
**ready for the S26 → QF-01 handoff**. It inspected the supplied feedback,
affected source/tests/runners/policies, task checkpoints and canonical guidance.
The reviewed amendment, before this receipt, had SHA-256
`db9679b6dce12b973c81eeb161388fcddc41e46634a6644f5180e3734ae31866`.
Its comprehension record is retained verbatim:

> The amendment converts three review suggestions into bounded follow-ups: couple terminal engine outcomes to their payloads, replace positional accounting recipes with named records, and fuzz response negotiation against changing requests. It schedules these within existing tasks and preserves the current S26 checkpoint.

> The current code contains a two-peer loopback engine with one-way slot transitions, borrowed pending NTS-KE types, atomic fixture-core updates, and strict accounting receipts. These provide narrower guarantees than production acquisition or native completion; the plan retains those limits.

This review ran no product tests and requalified no historical receipt. Plan
validation checked all 86 local links/anchors and whitespace; existing engine
work and the index were preserved.

### 8.4 Protected optional-storage design and qualification

**Owner request, 2 November 2026:** record the reviewed VBS/TPM/fallback design
in architecture and plan, inspect upstream implementations, then reconcile this
execution roadmap with **NV-STORAGE-PLAN-001 revision 1.3**. The
[canonical contract](../windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback)
owns state/protection/authority; the [focused plan](windows-protected-storage.md)
owns storage-stage evidence, ST-T01–ST-T18 and retained A/HR review dispositions.
The completed [upstream source inventory](windows-protected-storage-upstream-lessons.md)
records MPSS, Tailscale, Chromium, VbsEnclaveTooling, Smallstep and
go-attestation mechanisms, exact source revisions, adaptation limits and planned
checks. Source inventory is complete for its bounded question; the construction/
provider/build/account/profile freeze is open. This amendment supplies no
implementation, dependency admission or native-experiment authorization.
The storage experiment pause remains in effect. Current NTS acquisition, pure
core and engine work retain section 7's priorities; P0–P7, held TLS/CNG gates,
future DNS ordering and UI-M0/D2 boundaries are unchanged.

**Owner follow-up, 3 November 2026:** incorporate the deeper research in
documentation, this plan and executable agent assignments. The
[second source inventory](windows-protected-storage-upstream-lessons-2.md)
adds directory authority, indeterminate commit/recovery semantics, durability
models and event monitoring, per-call CNG contracts, behavioral mitigation
checks, completion ownership and memory/output privacy. ST-W05 applies
[architecture §15.4](../windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission)
to RedirectionGuard. Attestation and hardware rollback remain conditional
investigations. The [protected-storage task](../../tasks/windows-protected-storage.md)
owns ST-W01–ST-W07 assignments, prerequisites and future candidate evidence;
these work-item labels introduce no acceptance catalogue.

**10 November ST-W01 documentary exit:** the
[existing storage task's card](../../tasks/windows-protected-storage.md#7-st-w01-documentary-card--10-november-2026)
is reviewed and complete for its bounded documentary purpose. It supplies one
proposed NTS-only VBS row, exact outcome/owner distinctions and eight planned
traces, while retaining precise encoding/binding/actual-key/account/durability
blockers. It also resolves the apparent missing-name binding obstacle through
the existing documented REQUIRE alias; no new dependency is implied. The
engineering construction freeze remains open, ST-W02 is not admitted, and native
storage remains paused. Section 7's NTS priority and resource hold are unchanged.

**24 November custom-enclave planning:** the [supporting plan](windows-vbs-enclave.md)
and [dated storage-task card](../../tasks/windows-protected-storage.md#8-custom-enclave-planning--24-november-2026)
open one source-only NTS request/association boundary and feasibility stage.
ST-W01 coordinates actual secret ingress, independent operation-policy authority,
finite ABI/outcomes, exact runtime/build/signing rows and paired cases. ST-T11/12/13
and related existing cases retain acceptance ownership. C1, ST-W02 admission,
native/storage holds, section 7's implementation order and the accepted post-V1
sequence are unchanged. Later Engine/S2.2, P3, P5/D2 and P6/P7 joins are conditional;
this planning request selects no new V1 prerequisite or production protection claim.

The preferred candidate is qualified VBS wrapping/signing roots, then separately
qualified TPM roots for **fresh optional state** only where previously authorized
policy permits, then explicit `NoPersistentCache`. No automatic DPAPI, ordinary
software-key or plaintext persistence fallback is selected. The proposed default
`PreferVbsAllowTpm + ContinueWithoutRestore` remains unaccepted. Root protection
does not isolate every live secret or establish rollback-resistant storage.

#### Imported hardening work queue

**28 November exploit-hardening closure:** the
[build closure](../../tasks/build-optimization.md#exploit-hardening-closure--28-november-2026),
[W11-W05/W11-W10 closure](../../tasks/windows11-integration.md#exploit-hardening-closure--28-november-2026)
and [GUI closure](../../tasks/slint-gui-handoff.md#exploit-hardening-closure--28-november-2026)
extend the existing artifact, runtime and package owners to all eligible modules
and activation routes. Import the applicable row before its dependent change;
its source-readiness, native/signing prerequisites and stop/re-entry conditions
remain distinct. Existing CHECK/ST-T owners, current Core ordering, accepted
deferrals and execution holds remain. Sanitizer checkpoint cadence does not
postpone mandatory hardening implementation or erase final V1 evidence gaps.

**26 November timestamp contract refinements:** apply the
[W11-W01 disposition](../../tasks/windows11-integration.md#microsoft-learn-timestamp-refinements--26-november-2026)
and existing TQ cases before a selected packet adapter. Adapter-mode precedence
and activation/readback, provider-compatible extension resolution, ancillary-only
truncation and valid equal-endpoint NIC cross captures refine the existing owner;
they do not reopen the settled supplier contract or displace section 7's reference/
mapping continuation. Native/physical evidence and existing holds remain separate.

**26 November Windows security review intake:** the [existing W11 record](../../tasks/windows11-integration.md#441-windows-security-review-intake--26-november-2026)
and [storage §6.5 intake](../../tasks/windows-protected-storage.md#windows-security-review-intake--26-november-2026)
route the 24 November source assessment into the existing service-network,
diagnostic, storage, mitigation and package qualification triggers. Import the
applicable paired cases before dependent adapters; source review is no native
or installed-product pass. [WINSEC-0](../../ROADMAP.md#winsec-0--post-v1-windows-security-compatibility-and-evidence)
retains its reported post-V1 enterprise-pinning deferral and ARC-1 provenance
limit, with other technologies conditional. Existing OPEN-8/R-05 V1 duties,
section 7's order and all holds remain; no TRUST-C01 prerequisite or new rank
is added.

**25 November adopted updater:** [OD-05 §7.10](../nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
and [W11 §4.40](../../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
route source-only contracts/GUI into S0.5/P5 and trust/storage/package/lifecycle
work into W11-W10/W11-W05 with ST-W03, time/security and release owners. Import
their ready/open/held dispositions before dependent P5/P6/P7 work. Both trust/time/
storage and surviving Windows recovery exits precede live Apply. Current §7 order,
UI-M0/D2 re-entry, exact dependency/signing admission and execution holds remain;
this planning integration grants no runtime, key or hosting operation.
S0.5 retains the [open HTML browser review](../../tasks/slint-gui-handoff.md#remaining-html-browser-review).
P5 should reuse the [implemented Slint preview](../../tasks/slint-gui-handoff.md#implement-the-one-consent-about-simulation--26-november-2026).
Its callbacks simulate Check, Yes and Later. Live trust, deployment and
recovery still require independent qualification.

**9 November service privileges:** consume
[architecture §4.1.1](../windows-time-architecture.md#411-service-privilege-profiles)
and [W11 §4.38](../../tasks/windows11-integration.md#438-service-privilege-profile-handoff--9-november-2026)
before dependent S0.2/S0.3/P3/P4/P6 work. W11-W05 owns full per-role token
observation/admission and scoped broker clock privilege; W11-W10 owns supported
pre-start provisioning and servicing. The complete portable representation and
both-role comparison are implemented. The [9 November results](../../tasks/windows11-integration.md#portable-service-privilege-checkpoint-final-qualification--9-november-2026)
for ordinary tests, line coverage and mutation apply only to their named
inputs. The [later privilege checks](../../tasks/windows11-integration.md#configured-service-privilege-observations-before-activation--13-december-2026)
cover the source changes. [Service analysis](../../policy/service-analysis.json)
selects diagnostics only and has no current binding. W11-W05/W10 must
admit the current platform, SCM and privilege subjects and inventories
before claiming 90% executable-line coverage for security primitives
or 95% mutation per critical file. Reviewed native guest jobs follow the owned-Sandbox authorization in W11
§4.19; no live-host mutation or installed-service pass follows. Continue §7.

**8 November OS-integration research:** use the
[bounded source/CVE handoff](../supporting-reviews/windows-os-integration-risk-research.md)
and its [W11 §4.37 integration record](../../tasks/windows11-integration.md#437-os-integration-vulnerability-research--8-november-2026)
before dependent work. R-05/CRYPTO-04 records the distinct Windows chain/revocation
cache-only controls and timeout scope; ST-W03 and W11-W05/08/10 include elevated
failure-side writes in existing filesystem/diagnostic cases. Source preparation
can continue under its current assignment; production integration and native
qualification retain their existing prerequisites/holds. CVE analogues and
inactive metadata-only advisory matches add neither a confirmed product finding
nor a new Core prerequisite, release gate or replacement work queue.

**Local adoption, 3 November 2026:** remote commit `a6c2401` is integrated with
current dirty/staged development work. The
[primary coordinator disposition](../../tasks/windows-protected-storage.md#66-primary-development-coordinator-disposition--3-november-2026)
already records ST-W01–ST-W07 owners, statuses and next actions. Refresh the
applicable disposition in that existing task before dependent implementation;
do not repeat initial adoption or the completed source survey. Preserve the
current Core candidate and execution holds; do not start seven parallel campaigns
or repeat the completed source inventories. These are work-item dispositions,
not additional acceptance IDs or evidence that another running agent has read them.

| Assignment / owner | Current disposition and implementation trigger |
| --- | --- |
| [ST-W01](../../tasks/windows-protected-storage.md#st-w01-prepare-one-construction-and-failure-contract) — storage lead/platform/security | The [10 November documentary card](../../tasks/windows-protected-storage.md#7-st-w01-documentary-card--10-november-2026) is complete; close its named engineering blockers before construction or ST-W02 admission. The [24 November supporting enclave card](../../tasks/windows-protected-storage.md#83-source-only-next-card-and-verification-scope) is a separate source-only continuation. Preserve section 7's current priority, conditional adoption and the storage pause. |
| [ST-W02](../../tasks/windows-protected-storage.md#st-w02-enforce-operation-outcomes-and-model-durability) — storage/model QA | Planned portable slice after relevant ST-W01 contracts and implementation admission. Separate operation outcome from owner usability; model issued/live/durable/acknowledged state and failure during recovery. |
| [ST-W03](../../tasks/windows-protected-storage.md#st-w03-constrain-directory-authority-before-destructive-effects) — Windows/filesystem/lifecycle | Apply before P3/S3.3 or P6 file adapters: admit directory authority and actual opened objects before destructive effects; bind replacement and handle release to the owner. Native proof remains held. |
| [ST-W04](../../tasks/windows-protected-storage.md#st-w04-qualify-each-cng-call-and-its-crypto-result) — crypto/platform | Apply when freezing the construction and before selected CNG adapters: per-call no-UI/refusal contracts, bounded returned-property decoding, exact parameters/lengths and independent crypto expectations. Actual provider qualification remains held. |
| [ST-W05](../../tasks/windows-protected-storage.md#st-w05-qualify-mitigation-startup-and-actual-behavior) — process-hardening/platform | Apply before P3/P6 startup/profile integration: release-enforced phase order, status-preserving queries, distinct ACG behaviors and cold/lazy provider paths. Evaluate RedirectionGuard on each supported OS for the file-owning service and lifecycle helper separately. Enforce it where supported and compatible or document the concrete limitation or reproduced required-feature conflict, its evidence and owner. David owns any weaker supported release exception. |
| [ST-W06](../../tasks/windows-protected-storage.md#st-w06-keep-ipc-ownership-and-native-completion-explicit) — IPC/native-lifecycle | Apply before related P3 IPC/storage completion work: distinguish close request, publication revocation and actual drained completion; preserve native resource custody through reconciliation and privacy barriers. |
| [ST-W07](../../tasks/windows-protected-storage.md#st-w07-verify-sensitive-memory-lifetime-and-actual-output-privacy) — secrets/diagnostics/privacy | Apply before the relevant sensitive-memory/output path and future DNS persistence: checked allocation/locking/use/wipe lifetime and synthetic-secret exclusion from actual permitted artifacts. UI and DNS re-entry gates remain. |

ST-W03–ST-W07 apply to their named shared Windows boundaries even before optional
cache integration. Their source/model work and future native observations remain
separate. Optional hardware epochs, attestation, chunking and database choices
stay in the task's conditional reserve until their named trigger is reached.

The [Windows 11 family](#85-windows-11-integration-research-and-qualification)
uses the same checkpoint/adoption procedure and its own task record. Preserve
the ST-W assignments above; do not relabel them as W11 items or open a competing
plan. Source-only readiness in either family changes no global work priority.

#### Next bounded design handoff

Storage/security/platform owners use the existing focused plan as the evidence
chain; do not repeat its source inventory or open another report tree. The next
permitted action is to freeze one row, or record the exact unresolved field and
owner. [ST-W01](../../tasks/windows-protected-storage.md#st-w01-prepare-one-construction-and-failure-contract)
names this source-only assignment; the task owns its operation-outcome table,
ownership/reconciliation map and subsequent evidence. The handoff must specify:

1. **Construction and platform:** both wrapping and signing operations, algorithm/
   padding/hash/encoding, exact signed bytes and committed-envelope digest,
   independent verification identity, AEAD/DEK/RNG/nonce limits, provider and
   Windows/SDK/CPU/VM builds, final account and required process profile. Separate
   generated/imported origin, create-time claims and each actual root's reopen
   evidence. Unsupported or unproven properties remain explicit blockers.
2. **Lifecycle and admission:** descriptor/finalization order, consumed installation
   witness, catalogue/root/data/privacy/sequence identities, explicit no-root state,
   finite API/phase error classification, canonical decoder budgets, native handle/
   job custody, durable commit/restart boundaries and attributable cleanup.
   Preserve one active, one prepared and at most one retired root set; failed
   cleanup consumes its slot. Routine saves do not rotate roots or require elevation.
3. **Policy and tests:** the [six policy pairs](windows-protected-storage.md#3-complete-policy-product-and-truthful-state)
   at startup, restart and live loss, including rejection of
   `PersistenceDisabled + SuspendSensitiveOwner`; independent accepted/rejected
   neighbors, source owner, environment, budgets, forbidden effects and restoration.
   Prepare NV-DEC-001 cards only for consequential unresolved defaults/strict policy,
   alternative construction/trust boundaries or stronger live-secret isolation.

This is readiness for a later authorized implementation/experiment, not permission
to perform it. Native qualification additionally requires the pause to be lifted,
the selected row to be ready and an owned bounded Windows fixture. A pure/model
result or cross-build cannot close that gate. Independent current work continues.

#### Phase dependencies and observable exits

Use the focused plan's [threat/control map](windows-protected-storage.md#7-focused-threat-scenarios-and-acceptance-mapping)
for the exact ST-T-to-CHECK mapping. These rows add execution routing, not new
requirements or completed acceptance:

Apply [ST-W03–ST-W07](../../tasks/windows-protected-storage.md#3-later-implementation-and-qualification-work)
within the applicable native/P3/P6 owners for directory authority, individual CNG
operations, mitigation behavior, actual completion and sensitive-memory/output
privacy. ST-W05 still owes effective RedirectionGuard observations or
concrete exclusions. Native work remains held.

| Existing stage / owner | Prerequisites and bounded work | Observable exit and evidence boundary |
| --- | --- | --- |
| Source-qualified design freeze — storage/security/platform | Completed inventory and canonical contracts; produce the handoff above and unresolved decision cards. | One exact construction/provider/account/profile row with independent control expectations, or a precise blocker. No implied library/default/native admission. |
| Portable contracts/model; storage/QA | After the relevant contract is ready and the slice is authorized, implement [ST-W02](../../tasks/windows-protected-storage.md#st-w02-enforce-operation-outcomes-and-model-durability): separate live/durable/acknowledged state, requested/successful/failed barriers, indeterminate outcomes and poisoned owners; challenge recovery and late publication | ST-T05/06/07/10/15/16/18 with their existing CHECK/DNS-C mapping; no execution claimed by this plan and no model-to-native promotion |
| Held native-root qualification — platform/security | Pause explicitly lifted, frozen ready row, admitted tools/graph and disposable Windows fixture with dummy namespaces/final tokens. | Actual create/use/reopen/retire and both-root mode evidence; second-service denial beside valid access, no-login SCM operation and intact required mitigation profile. VBS-off/return, TPM/account/key loss, wrong-date/offline, collisions, disk-full and bounded cleanup observed. ST-T01/02/03/12/13/16/18; native provider evidence only. |
| S2.3/S2.4 association restoration — NTS/security | Qualified selected roots/construction and existing NTS/OPEN-8 gates; apply current association, age, source, trust and policy rules after exact-envelope admission. | Compatible restart beside inaccessible/stale/substituted/unauthorized state; no restored outstanding exchange, weak fallback, floor erasure or new clock authority. ST-T02/05/08/09/18; CHECK-6/8/9/15/17/25/26/27. Fixture restoration does not establish installed-service durability. |
| S3.3 persistence/lifecycle — platform/service/security | Qualified root operations plus final service/key/file owners and real authorized handlers; use a simulated clock backend. | Consume provisioning once; distinguish empty/no-root from unexplained loss; commit exact envelope/sequence/digest, reject older valid same-epoch snapshots, and reconcile every prepare/flush/commit/retire interruption. Late completions cannot publish; exhausted cleanup slots stop new transitions. ST-T03–07/10/16/17; CHECK-1/2/3/14/15/17/25/27 and applicable continuity checks. Mandatory broker state remains separate. |
| P5/D2 status — UI/service/security | Existing D2 re-entry, authenticated current service snapshots and qualified state transitions. | Per-store actual mode/evidence/readiness/freshness; first authenticated connection reports an already-active fallback/recovery/blocked condition, including after headless boot. Notice acknowledgement changes no policy; stale state cannot appear protected. ST-T01/14; CHECK-14/17/22/25. No UI-M0 expansion. |
| Future DNS-4 storage — DNS/privacy/platform | DNS phase prerequisites and independently admitted keys/owner/catalogue/privacy generation. | Ordinary DNS works beside learning failure; forget/pause/exclusion/persistence-off invalidates retained readers, delayed writes and inaccessible/retired blobs before acknowledgement; VBS return cannot revive forgotten history. ST-T14/15/16/17; DNS-C11–15/17. Current Windows work is not reordered. |
| P6/P7 package and release — build/release/platform | Adopted supported route, final payload/provider/import/profile/account row and preceding applicable evidence. | Installed boot/upgrade/repair/removal and required protections pass with healthy/denied controls; reconcile all applicable ST-T cases, unresolved decisions and evidence invalidation. CHECK-13/16/18/20/21/23/26 plus affected stage gates. Native-root success is not installed-package or release qualification. |

An end-to-end persistent-restoration claim needs both S2.3/S2.4 semantic evidence
and S3.3 durability/ownership evidence; preparing the earlier fixture does not
close the later stage. Ordinary NTS acquisition need not wait for optional-storage
research. A selected strict policy must instead honor its defined suspension;
an explicit empty initialized store avoids requiring saved secrets before fresh KE.

Classify corruption, denial and missing expected keys as recovery, never capability
downgrade. Authorized capability fallback creates distinct fresh state without a
weaker second wrap; mandatory state loss or required process-protection failure
retains its independent refusal rules. Record source/model, cross-build, native,
installed-service and package observations separately. Requalify affected evidence
after provider, key-origin, algorithm, serialization, account, Windows-build,
mitigation or package changes. Recording this design accepts no residual risk and
completes no memory-encryption, ASVS, performance or native qualification.

Use the task's [conditional reserves](../../tasks/windows-protected-storage.md#4-conditional-reserves-and-re-entry-triggers)
only when their named question becomes relevant. A hardware revocation epoch
does not prove exact latest-snapshot freshness or close same-epoch/offline/VM
rollback. No NV-counter integration, remote attestation, stream format, database,
dependency, extra privileged service or mitigation exception is selected here.

**Independent reconciliation, 2 November 2026:**
`/root/storage_execution_plan_review`, fresh context (`fork_turns: none`),
completed read-only review of this amendment against the focused storage plan,
upstream handoff, architecture §12.1.2, NV-DEC-001 and the current Windows incident
record. Verdict: **ready for the bounded documentary design freeze**, with no
material findings. Reviewed candidate SHA-256, before adding this receipt:
`6dd6f72eda6d1a85c746a4430a0f60ebd2b3f3875597c9e031e9beaec3fbc053`.
Its comprehension record is retained verbatim:

> The revision turns the protected-storage design into phase-specific work: a bounded documentary freeze first, held native-root qualification next, then NTS restoration, service persistence, D2 status, future DNS storage and package qualification. It identifies owners, prerequisites and observable exits while retaining the focused storage plan as the acceptance authority.

> The current system has fixture/core/protocol and bounded engine implementations; protected storage remains a proposed construction without native or package qualification. The storage default is unaccepted, TLS/provider gates remain open, UI-M0 excludes persistence, DNS retains its future ordering, and the current Windows execution stop overrides the older native-first instructions.

This review executed no product or native tests and establishes no implementation,
default approval, residual-risk acceptance or release qualification.

### 8.5 Windows 11 integration research and qualification

**Exploit-hardening closure — 28 November 2026:** use the
[W11-W05/W11-W10 task rows](../../tasks/windows11-integration.md#exploit-hardening-closure--28-november-2026)
with [the build queue](../../tasks/build-optimization.md#exploit-hardening-closure--28-november-2026)
and [GUI handoff](../../tasks/slint-gui-handoff.md#exploit-hardening-closure--28-november-2026).
Assign each required mitigation to its real image, process-creation, startup,
service or package owner. Record exact feature/module closure, supported OS and
hardware, configured policy, readback and independent useful/refused behavior;
source support, an image flag and observed runtime enforcement are different
evidence. SCM, package/UAC activation and application-created children require
their actual policy-setting and lifecycle routes. Native observations remain held
where previously held; profile/manifest and implementation preparation can
proceed at their existing owner triggers. Final signing, resource-only DLL
handoff and complete direct-MSIX qualification stay with W11-W10/P6/P7. The
existing maximum-compatible-hardening requirement is retained, with documented
compatibility exclusions and unresolved research clearly separated from passes.

**Windows security review intake — 26 November 2026:** consume the
[W11 §4.41 dispositions](../../tasks/windows11-integration.md#441-windows-security-review-intake--26-november-2026)
and linked storage intake at their existing consumer triggers, as routed through
the [imported queue](#imported-hardening-work-queue). Required V1 qualification
refinements and conditional post-V1 WINSEC-0 evaluations retain separate scopes.

**TUF-authenticated updater — 25 November 2026:** [W11 §4.40](../../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
implements the planning handoff for accepted OD-05 §7.10: metadata-only Check,
one Update now/Later decision, then automatic download/verification/installation
for the current consented target. Use the existing helper, durable machine trust
and whole-package Windows lifecycle; no clock-broker updater verbs or new resident
privileged service. Source fixtures, trust/time feasibility, inert Windows servicing,
live integration and exact release qualification have separate exits. Both
feasibility branches must pass before live Apply; all existing holds remain.

**Desktop delivery hardening — 25 November 2026:** the
[GUI handoff](../../tasks/slint-gui-handoff.md#desktop-delivery-hardening--25-november-2026)
routes the focused GUI/tray/notification/diagnostic review into existing owners:
bounded native tray recovery, explicit toast mirroring and owned-history
lifecycle, future diagnostic Copy exclusions, and precise native ETW status plus
conditional concurrent-session failure evidence. W11-W08/W09, S0.5 and S5.3/ST-W07
retain their implementation and acceptance work. Current source protections and
test-only native evidence are not installed production qualification. Section 7's
order, UI-M0/D2 boundaries and all execution holds remain. The 3 December
emergency amendment narrows the rich-toast deferral only for required emergency
reporting; this earlier source receipt does not qualify that production path.

**Service/IPC qualification — 25 November 2026:** the
[W11-W05 continuation](../../tasks/windows11-integration.md#service-and-ipc-qualification--25-november-2026)
credits implemented laboratory privilege admission and retains the production
receiving/installed-peer gap. Before dependent S3.1/S3.2 work, apply the refined
[pipe-rights evidence](../windows-time-development-hardening.md#effective-pipe-client-rights)
and existing first-exposure/provisioning gates. Close the positive installed
management journey before functional exposure; the real app/status join remains
P3/S-2 with D2 restored. Reuse exact-candidate fixture evidence without promoting
it to installed qualification. Section 7's order and all existing holds remain.

**Timestamp qualification — 18 and 26 November 2026:**
[W11-W01 TQ-01–10](../../tasks/windows11-integration.md#timestamp-qualification-matrix--18-november-2026)
refine the existing S2.1/P2 capture/mapping work and conditional packet adapters.
The finite supplier/receiver contract is settled; actual capability/calibration/
invalidation issuers, physical bounds and native evidence remain open. Required
V1 provenance/fallback stays on the ordinary path. Evaluate software timestamps
before optional NIC adoption; apply selected-path cases before shipping that
path, with actual Client/Server/NIC evidence. No hardware requirement, new CHECK
IDs, product-queue reorder or execution grant follows from this refinement.
The [26 November disposition](../../tasks/windows11-integration.md#microsoft-learn-timestamp-refinements--26-november-2026)
adds explicit hardware/software precedence and activation/readback, Winsock
provider identity, ancillary-only `WSAEMSGSIZE`, selected SDK ABI and equal nonzero
NIC cross-capture endpoints. These are source-backed implementation/acceptance
requirements for the selected path, not implemented adapters or native passes.

**Production event logger planning — 17 November 2026:**
[W11-W08's staged continuation](../../tasks/windows11-integration.md#43511-production-event-logger-plan--17-november-2026)
connects the existing fixture/console diagnostics to the shared catalogue,
per-process routes, actual native/local sinks, diagnostic health and S5.3
view/export. Architecture §12.3 owns the requested five importance bands,
technical levels and independent required routing; hardening §9.8/AC-16 own
their observations. Portable preparation, native delivery and production UI
remain distinct. The active Core/Engine queue and all execution holds remain.

**Service privilege profiles, 9 November 2026:** the
[canonical sets](../windows-time-architecture.md#411-service-privilege-profiles),
[API rationale](windows11-integration.md#service-privilege-source-review--9-november-2026)
and [implementation handoff](../../tasks/windows11-integration.md#438-service-privilege-profile-handoff--9-november-2026)
replace open-ended runtime privilege selection with explicit role policy.
Reuse the completed portable/standalone caller checks on their recorded candidates;
complete production receiving integration and installed native qualification.
Preserve identification-only IPC,
same-account object isolation and bounded clock privilege cleanup. Full installed
token/provider/package compatibility remains unqualified under existing CHECK
owners; no new service, helper authority, dependency or execution permission.

**Service metadata, 7 November 2026:** the [canonical refinement](windows-package-metadata.md#12-service-and-diagnostics-metadata-refinement--7-november-2026)
and its single conditional field catalogue enrich existing W11-W10/P6,
W11-W05 and W11-W08 assignments. Documentation/skill preparation is complete;
the product field register, authoritative pending inputs, admitted generation and
actual artifact/installed/delivered readback remain open at their existing stages.
Carry applicable fields before related service/package/diagnostic implementation.
The next executable task, CHECK identities, optional PerfLib/provenance status and
all execution holds remain unchanged.

**Additional service practices, 7 November 2026:** the
[reviewed follow-up](windows11-integration-follow-up.md#additional-service-practices--7-november-2026)
and [W11-W05 task rows](../../tasks/windows11-integration.md#w11-w05-observe-effective-scm-maintenance-and-process-policy)
route startup inputs, effective unattended errors, mutex crash/thread semantics,
ambient path evidence and conditional dependency waits to S0.2/S0.3/P3/P4/P6.
[implement-windows-service] is the dedicated entry point; W11-W08/ST-W07 retain
collector/privacy cases and SEC-A02 actual temporary-file custody. Source
preparation is ready at those existing stages; native qualification remains held.
The next executable Core/N3 task in §7 and all other holds are unchanged.

**Two-family scope, 5 November 2026:** [OD-14](../nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope)
and [W11 §4.32](../../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026)
route Windows 11 26H2 x64 and Server 2025 x64 Desktop Experience through existing
S0.4/S0.7, W11-W02/04/05/10 and P4/P6/P7 owners; UI retains S0.5/P5.
Resolve applicability/OS/CPU admission and Server delivery before the dependent
candidate claim, then establish suitable available fixtures and row-specific
evidence. OPEN-2 remains open; section 7 and all execution dispositions remain.

**Clock limits, 5 November 2026:** [W11 §4.31](../../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
prepares the field/provenance/measurement/admission matrix for existing
W11-W02/04/05 and S0.4/S0.7/P4 owners. Pair legitimate drift, recovery and holdover
with refusal/failure controls; distinguish measured distributions from conditional
bounds. Production values and OPEN-5/7/13 remain open. Section 7 and every native,
fuzz and storage hold retain priority and scope.

**Owner request, 3 November 2026:** integrate the completed Microsoft Windows 11
investigation into maintained documentation, architecture, this plan and agent
tasks. The [detailed research](windows11-integration.md) retains primary sources,
API/build/capability limits, proposed controls and the completed source/fit review
against `a6c2401b9a8166515293653f14f637e5543c689e`, tree
`7d0558ab295a7859e0d7d9e5b1180bea0fe30443`. The
[agent task](../../tasks/windows11-integration.md) owns W11-W01–W11-W10, their
prerequisites and subsequent candidate-specific evidence. These are local work
labels, not new CHECK, DNS-C, ST-T or release gates.

The owner's second documentation request adds the
[Microsoft Learn MCP follow-up](windows11-integration-follow-up.md), retaining
specific native transitions, source contradictions and conditional candidates.
Its research compared `f163c193b0bb4167ec5c39e16b1db1b581509750`; documentation
integration starts from `45ff247d84e5e43bd13f54de1c84aa13ce2e6efd`, preserving the
intervening implementation, import queue and current stops. The
[same task record](../../tasks/windows11-integration.md#44-microsoft-learn-second-pass-integration--3-november-2026)
owns this reconciliation and the new candidate's review/validation separately
from the earlier source and publication receipts.

The [existing MSIX plan](windows-msix-store.md) retains the research based on `070927855ed99e1a0683d9f291d3462d33343118` and the historical 3 November Store direction. [OD-05 §7.9](../nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026) supersedes that direction with direct distribution of one complete MSIX and rejects Store publication. The [same W11 task](../../tasks/windows11-integration.md) keeps W11-W10/W11-W05 ownership of package integrity, sealed executable content, direct-artifact image admission, supported provisioning and recovery. OD-05 §7.10 and architecture §19.8 now adopt the TUF updater and one-consent flow; exact client/signing/trust/hosting/time/state/native mechanisms remain unqualified. Continue source/package preparation and the current Core checkpoint without Store preapproval, submission, certification or a refusal-triggered fallback. No actual direct-release qualification is asserted.

**Release operations, 4 November 2026:** the [release policy](../release-policy.md)
and [W11 task §4.21](../../tasks/windows11-integration.md#421-release-operations-integration--4-november-2026)
route source-based support/backport preparation, direct-download containment, publishing-
authority recovery and compatible corrective releases to the same owners.
W11-W10's document is prepared; support terms need David's decision and actual
account/direct-publication/native rehearsals remain open at P6/P7. W11-W05 retains P0/P4/P6
mandatory-state, maintenance and restoration qualification. A written runbook
does not close OPEN-3/11/12/14 or choose a provisioning mechanism. Preserve
section 7's current Core priority and the later scoped Sandbox disposition, blocked
stager/artifact, separate fuzz hold, storage pause and UI-M0 deferrals.

The later accepted [OD-05 §7.5 decision](../nevrotick-owner-decisions.md#75-optional-enhanced-build-provenance--4-november-2026)
keeps [enhanced source-to-delivered-artifact proof](release-provenance.md) optional. GitHub/
Sigstore attestations, independent reproducible builds and a public proof bundle
are not release blockers or extra P6/P7 prerequisites. Required source/artifact
custody, SBOM/licence, integrity, installed identity and lifecycle evidence retain
their existing scope.

The [latest provisioning/removal research](windows-msix-store.md#74-service-provisioning-and-independent-removal-research)
and [task §4.18 handoff](../../tasks/windows11-integration.md#418-local-routing-of-provisioning-research-and-sandbox-guidance--3-november-2026)
refine those same owners. The earlier source manifest/per-role activation profile
is prepared; real payloads, identity, SDK/OS rows and effective enforcement remain
unqualified. W11-W05 must resolve supported pre-exposure provisioning and
independent-removal recovery before dependent implementation. Ordinary-utility
custom actions remain blocked absent an applicable Microsoft exception; disabled-
service enablement, temporary bootstrap, restricted-child and surviving recovery-
task alternatives remain unselected. Source preparation does not adopt a topology.

Once Windows execution is explicitly permitted and the experiment's own gates
are ready, the removal branch starts with the bounded inert-journal removal
pair with the service running versus already stopped/crashed and the same durable
obligation pending at removal. Require actual independent activation and keep
clean STOP/successor controls distinct. Only a credible recovery result justifies
the larger Reset/update/reboot/multiuser matrix. This branch precedes takeover
and can proceed independently of the handle-only access observation. The
separate provisioning discriminator uses initially disabled services, refused
premature starts, interrupted configuration, fresh effective-token evidence and
one update/repair; an external administrative harness is not the production
provisioning owner. Keep existing W11-W05/W11-W10 CHECK ownership. Sandbox
availability changes none of these holds or product recovery obligations.

**Pre-start provisioning refinement, 5 November 2026:**
[MSIX plan §7.5](windows-msix-store.md#75-pre-start-provisioning-authority-and-admission--5-november-2026)
and [task §4.24](../../tasks/windows11-integration.md#424-pre-start-service-provisioning-refinement--5-november-2026)
put a handle-only actual-object-rights probe before that provisioning setter
sequence. Supported no-UI invocation and servicing reentry remain independent
unresolved prerequisites. Later controlled SCM management start allows fresh
process verification before normal work; creation-time protection must already
hold. The source synthesis selects none of the three candidates, closes no
OPEN-3/12/14 gate and grants no native execution. The separate removal pair,
current Core order, scoped Sandbox disposition and all other holds remain.

**Independent-removal refinement, 5 November 2026:**
[MSIX plan §7.6](windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026)
and [task §4.25](../../tasks/windows11-integration.md#425-independent-removal-with-outstanding-recovery--5-november-2026)
refine that same held pair and the four lifetimes required by architecture §11.2.
Native package retention plus an independent task is an unselected composition,
with activation, authority, successor/version and retirement gaps. Source findings
close no OPEN-3/12/14 gate, lower no hardening floor and admit no experiment;
§7.5 provisioning, Core order and current dispositions remain separate.

**Status:** research recorded; the
[original task receipt](../../tasks/windows11-integration.md#41-integration-review-and-documentation-validation-receipt)
retains its reviewed candidate, with later adoption/integration evidence recorded
in that task. Earlier checks do not qualify the second-pass edits.
Implementation, native Windows and selected-package qualification are unexecuted by
this amendment. [W11-W01's partial source card](../../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026)
now links the existing engine's first measurement and later Core admission exits.
The acquisition owner continues the remaining capture/mapping and selected
SDK/backend questions. This does not displace section 7's product queue or
require a broad API survey before that work continues.

**Coordinator adoption after pull:** the
[primary disposition](../../tasks/windows11-integration.md#412-primary-development-coordinator-disposition--3-november-2026),
[selected-MSIX adoption](../../tasks/windows11-integration.md#417-primary-coordinator-adoption-of-the-selected-msix-profile--3-november-2026)
and [provisioning follow-up](../../tasks/windows11-integration.md#418-local-routing-of-provisioning-research-and-sandbox-guidance--3-november-2026)
already record W11-W01–W11-W10 routing. Refresh the applicable scope, owner,
ready/held/deferred disposition and next action in that task before dependent
integration; do not request another initial adoption. W11-W01's
supplier/receiver contract is settled; actual supplier/profile implementation and
native qualification remain open at its named owner. W11-W02–W11-W08 stay
planned at their named phases and prerequisites, with actual Windows execution
held; W11-W07 additionally needs an evidenced eligible hash workload. W11-W09 is
deferred until its existing UI re-entry gates; W11-W10's MSIX preparation is now
selected, while its other reserves retain their conditional triggers. Apply
the mapped contracts before related timestamp, clock, DNS, service, maintenance
or resource integration; optional hardware/APIs/providers/profiles are not made
mandatory by this queue. No acknowledgement by a separately running agent or
execution of these assignments is claimed by publishing the routing.
The second Learn pass adds cases to these existing owners; see its
[assignment map](windows11-integration-follow-up.md#7-existing-owners-and-next-work)
and the separate ST-W storage record above. SDK/binding discrepancies and
conditional candidates remain open until their own evidence gates are met.

| Existing stage / owner | Bounded assignment and observable exit | Existing acceptance ownership |
| --- | --- | --- |
| Settled supplier contract → S2.1/P2; engine/platform | W11-W01: implement the actual capture/mapping supplier under [TQ-01–10](../../tasks/windows11-integration.md#timestamp-qualification-matrix--18-november-2026). Selected packet paths additionally need per-direction supported/active/observed capability and activation readback, actual interface and Winsock provider attribution, NIC→QPC→UTC validity/error composition including valid equal-endpoint captures, bounded TX retirement, ancillary-only truncation/ABI and transition controls. Software comparison precedes conditional hardware work; preserve useful qualified application fallback without assuming automatic miniport fallback. | CHECK-6/11/21/27; CHECK-7/25 for affected numerical/construction invariants; CHECK-8 for source identity/quorum, CHECK-14 for truthful status and CHECK-24 for independent evidence review; no source-to-native promotion |
| S0.4/P4; platform/clock | W11-W02: qualify timer/deadline semantics, actual I/O waits and unattended resume, Modern Standby quiescence, delivered correction and residual cleanup. A sleep-excluding clock or relative wait does not prove broker execution or elapsed freshness. Process leap presentation remains separate from leap ownership. | CHECK-10/11/12/21/25/27; DNS-C05/11 for affected consumers |
| DNS-0/1/3; DNS/platform/lifecycle | W11-W03: freeze native field/ownership contracts, exclusive loopback readiness, bounded reconciliation and namespace/application coverage. Add immediate/pending resolver ownership, NRPT precedence, local-discovery field preservation and the separate OS-cache privacy/Forget boundary. DHCP origin remains unproven by an effective list; private-name failure cannot become public DoQ. | DNS-C01/02/03/11/17; DNS-C14/15 only for affected privacy/Forget claims; applicable CHECK-13/25/27 |
| P0/P3/P6; platform/security/lifecycle | W11-W04/05: evaluate WSH before custom WFP, with selected COM apartment/security/teardown ownership; observe effective service settings, process-handle restrictions and package/SCM maintenance admission. Compare service-state lifetime and SCM subscriptions under existing lifecycle gates. Restart Manager and declarative MSI ACL mechanics remain reference for a later MSI choice, not assumed MSIX hooks. Optional placement cannot silently absorb mandatory records; storage replacement recovery remains ST-W02/03. | CHECK-1/9/12/13/15/16/23/27, with CHECK-9 limited to delegated certificate retrieval; applicable ST-T03/10/12/17 and DNS-C14/17 |
| DNS-4 shadow → DNS-5 refresh; DNS/resources | W11-W06: bounded power/cost/memory observations influence only eligible optional work. Compare global/interface IP Helper hints with destination-aware COM cost for the actual need; hints prove neither route nor authority. Unknown-cost, differing-interface and stop/callback cases preserve fixed caps and required work. EcoQoS needs suitable thread placement and measured benefit. | DNS-C05/08/11/12/18; new hint cases primarily DNS-C11/12/18, DNS-C08 only if model behavior changes; applicable CHECK-21/27 |
| DNS-2; DNSSEC/crypto/performance | W11-W07: evaluate CNG SIMD hash batches only for an evidenced workload, with independent result parity and latency/cost comparisons. Provider handles and multicore scheduling retain separate ownership; no implicit graph selection or storage-root qualification. | DNS-C04/12/16; applicable CHECK-20/21/25/26/27 |
| Affected native phase; diagnostics/QA | W11-W08: correlate bounded redacted WPR/WPA events and record loss. Separate local diagnostic authorization/expiry from aggregate ETW controller interest, provider/session/file access and retained data; test two controllers and each selected dump collector. Admit one exact low-resource profile with healthy/fault controls before use. PerfLib V2 remains optional. | CHECK-1/17/21/27, with CHECK-1 limited to diagnostic access; applicable ST-T14/16 and DNS-C12/14 |
| P5 after existing D2/D3 triggers; UI/accessibility | [W11-W09](../../tasks/windows11-integration.md#w11-w09-add-truthful-native-notifications-at-the-deferred-ui-stage): bind the W11-W08 catalogue to real incidents and a reporting/native disposition for every emergency severity under [§12.3.6](../windows-time-architecture.md#1236-emergency-reporting-and-user-notification). Qualify required logs, persistent current GUI state, bounded eligibility/deduplication and safe activation; portable, UIA and native presentation evidence remain separate. Required emergency notices are planned here; unrelated richer notifications remain deferred. Review any new deployment/dependency need before selection. | CHECK-14/17/21/22/25/27 at reached scopes; CHECK-23/26 for deployment/graph; applicable ST-T01/14; UI-M0 D1/D2/D3 remain Deferred |
| S0.6/P6 packaging/security; other reserves conditional | W11-W10: prepare one complete direct MSIX under OD-05 §7.9 and the existing plan; record per-role integrity/mitigation, provisioning and recovery, then qualify local mechanics and actual directly distributed artifacts. OD-05 §7.10 adopts the TUF updater/one-consent design; exact client/signing/trust/hosting/time/state/native qualification remains open, and source preparation continues. Requalify Store-dependent image admission; Store submission/certification is excluded. Native work remains within its existing scope. Job Objects/triggers, LPAC/isolation, identity/WinGet or W32Time-provider changes retain separate need/compatibility gates; [custom-enclave source planning](windows-vbs-enclave.md#7-one-next-stage-and-phased-integration) now has an owned card, with product adoption/build/native/signing still conditional. Strict CET/EHCONT is evaluated within the per-role profile. VBS claim extensions remain prerelease, side-channel fields need a threat/role, UDP batching a bottleneck and VM Generation ID a privilege-compatible design. PPL remains excluded for an ordinary utility. | Existing architecture/storage/package owners; CHECK-1/2/5/12/13/15/16/18/20/23/24/26/27 and §19.4. No new acceptance IDs or signature-based security waiver |

Preserve DoQ-only upstream and leaf/intermediate pinning, the least-privilege
service boundary, one complete MSIX and the independent mandatory-state owner. Native DNS
policies are coexistence inputs, not permission to add DoH/DoT/DNSCrypt/plaintext
fallback or enable ZTDNS. Hardware timing, CNG batching, PerfLib, EcoQoS and
notification packages remain optional mechanisms; a required product property
still needs evidence even when its suggested mechanism is not selected.

The current Windows execution stop, separate fuzz no-retry hold and storage
experiment pause remain. No dependency/tool install,
service/key/clock/policy mutation or release qualification follows from this
integration. Later execution uses the applicable existing authorization and
gates, with source/model, real Windows and final installed-path evidence kept
distinct. Preserve UI-M0's fixture-only scope and existing D1/D2/D3 restoration
triggers; source research does not activate deferred work.


### 8.6 Handoff after the Windows plan

The [product roadmap](../../ROADMAP.md#1-direction-and-authority) owns later
platform and DNS scope. Complete this Windows P0–P7 plan and actually release V1;
then [OD-16 §20.4](../nevrotick-owner-decisions.md#204-nts-pool-srv-first--29-november-2026)
places [NTS-SRV-0](../../ROADMAP.md#nts-srv-0--nts-pool-discovery-after-v1)
first, with NTS-SRV-C01 owned by the [existing engine transport task](../../tasks/engine-transport-pilot.md#post-v1-nts-pool-discovery--nts-srv-0).
This NTS discovery extension is unrelated to mandatory pre-V1 Roughtime RGT-C01 and adds no
V1 blocker or current execution priority. [MATH-0](../../ROADMAP.md#math-0--post-v1-mathematical-estimation-experiments)
follows second, after NTS-SRV-C01. Existing Core/Engine tasks retain its experiment evidence; MATH-C01 records
evaluation/disposition without requiring production adoption.
[OD-20, 14 November](../nevrotick-owner-decisions.md#24-od-20--supplementary-certificate-distrust-after-v1)
places [TRUST-0](../../ROADMAP.md#trust-0--post-v1-certificate-distrust-and-revocation)
third, after MATH-C01. [NV-TRUST-001](post-v1-certificate-distrust.md) and the
[existing crypto task](../../tasks/s0.1-crypto-feasibility.md#post-v1-certificate-distrust--trust-0-14-november-2026)
own the finite OneCRL/CRLite integration, update/coverage/root-policy contract
and TRUST-C01 evidence/disposition; the engine task retains association consumers.
No feed implementation or native campaign starts before actual V1 release,
NTS-SRV-C01 and MATH-C01, and no new V1 feed-integration gate is added. Existing OPEN-8/R-05
certificate, revocation, bootstrap and lifecycle requirements remain in P0–P7.
After TRUST-C01,
[MT-0](../../ROADMAP.md#mt-0--post-v1-multithreading-and-concurrent-acquisition)
follows. [NV-MT-001](post-v1-multithreading.md) and the existing engine task own its
bounded multithreading/acquisition work and MT-C01. Existing V1 correctness,
blocking-work isolation and lifecycle gates remain in P0–P7; current holds remain.
After MT-C01, continue with
[CLK-0](../../ROADMAP.md#clk-0--restrict-local-clock-changing-permissions) under
[OD-21](../nevrotick-owner-decisions.md#25-od-21--restricted-local-clock-changing-permissions).
[NV-CLK-001](windows-clock-permissions.md) owns the bounded reassessment,
optional permission-restriction design and implementation/qualification plan;
existing W11-W05/W11-W10 retain service, broker, lifecycle and package evidence.
Record CLK-C01's assessed implementation/qualification and explicit
evidence-supported disposition. Blocked or inconclusive work stays incomplete;
planning cannot supply an implemented pass or silently skip the feature.
Mandatory V1 isolation and provisioning, current holds and hardware boundaries remain.
After CLK-C01, continue with [PQC-0](../../ROADMAP.md#pqc-0--post-v1-cryptography-migration)
under [OD-24 §28.1](../nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026). Record PQC-C01 only for the implemented and qualified scoped hybrid NTS-KE profile;
blocked or deferred work stays open. After PQC-C01, continue with
[KHR-0](../../ROADMAP.md#khr-0--evaluate-independent-time-cross-checking).
Record its KHR-C01 evidence and `ADOPT_LIMITED`, `DEFER` or `REJECT` disposition
before [GEO-0](../../ROADMAP.md#geo-0--evaluate-geography-assisted-source-ordering),
the owner-requested geography-assisted acquisition experiment. GEO-C01 evaluation
and disposition then precede AND-0; neither experiment requires adoption.
If Khronos is adopted, qualify its bounded implementation before Android work
begins. GeoIP implementation is separately scoped if selected and is not an Android
prerequisite. The [existing catalogue task](../../tasks/server-catalogue-and-statistics.md#deferred-geoip-experiment--after-khronos)
owns GEO-C01. Neither the reserve calculation nor its source diversity grants clock authority.

Android's local SNTP bridge and device/ADB/lifecycle qualification remain in that
roadmap. The [future DNS workstream](system-dns-cache-design.md#12-staged-delivery-and-next-action)
retains system-wide Windows DNS, DoQ-only upstream transport, normal TLS validation
plus leaf/intermediate pinning, DNSSEC and bounded optional caching under its
DNS-C owners. DoQ does not become an Android-feasibility prerequisite, and no
ordering between those later workstreams is invented here. These handoffs add
no current P0–P7 blocker or permission for Windows/device execution.

**Scheduled post-V1 PQC work — 5 December 2026:**
[OD-24](../nevrotick-owner-decisions.md#28-od-24--post-v1-post-quantum-cryptography)
and [PQC-0](../../ROADMAP.md#pqc-0--post-v1-cryptography-migration) add a post-V1
cryptographic migration plan; OD-24 §28.1 assigns it between CLK-C01 and KHR-0.
The scoped PQC-C01 exit precedes KHR-0; any deliberate reordering or deferral requires
explicit owner approval under OD-04. This changes no §7 task or V1 gate.
[NV-PQC-001](post-v1-pqc.md) starts with the released source/crypto inventory
and one bounded provider/interoperability feasibility question, then maps
implementation, strict trust, negotiated policy, retained-state consumers and
native/resource qualification to existing owners. The
[crypto coordinator](../../tasks/s0.1-crypto-feasibility.md#post-v1-pqc--pqc-0-5-december-2026)
retains scoped evidence and PQC-C01: feasible, blocked or deferred research is
not an implemented hybrid capability. David's passive time-traffic risk
assessment does not accept live authentication or long-lived signing/key risks;
all execution holds remain.

The [Roughtime/NTS/Khronos/Ananke coordination plan](time-assurance-integration.md)
and [shared task](../../tasks/time-assurance-integration.md) retain separate V1
and post-V1 assignments. [OD-02's 27 November clarification](../nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
moves RGT-0/RGT-C01 into this plan's P2/P7; it is no longer a future-only handoff.
Khronos/Ananke reserve work, continuous watchdog evaluation and CHR-0 remain
post-V1 under their own prerequisites. Completing RGT-C01 before V1 does not
activate Chrony replacement. A later combined automatic-reserve claim still
requires the applicable KHR implementation and TA-C17–TA-C22 evidence; the V1
Roughtime-only path discloses an absent reserve. Record the selected TA-W
assignments and ready/held/deferred status in that existing task. This routing
neither grants Roughtime clock authority nor lifts section 7's source, physical
qualification or scoped native gates.

The [deferred-clock plan](post-v1-deferred-clock.md), requested on 1 December,
is evaluated at the same KHR checkpoint: independent retained UTC, qualified
elapsed-time propagation and widening uncertainty, explicit refresh, and separate
recurring-witness/inhibition decisions. Record scoped dispositions in the shared
TA task without adding a serial roadmap stage. It does not replace the selected
initial-date reserve or activate a new V1 observer/anchor/veto obligation.

**Exceptional-recovery handoff, 29 November 2026:**
[NV-TA-001 revision 1.10 §6.1](time-assurance-integration.md#61-exceptional-recovery-and-the-configured-synchronization-period)
and [TA §4.3](../../tasks/time-assurance-integration.md#43-exceptional-recovery-acceptance-refinements--29-november-2026)
add the accepted bounded re-verification/narrow exceptional-correction gate and
shared GUI synchronization-period policy. Existing TA-W02/04/06/07/08, policy,
P4 broker and S0.5/D2 owners carry its actual consumer and native evidence.
The amendment creates no five-minute default, general watchdog, new source vote,
correction budget or changed next executable task; numerical/holdover/epoch
choices and every current hold remain open at their existing owner.

**Early Khronos/Ananke lessons, 29 November 2026:**
[NV-TA-001 revision 1.11 §6.2](time-assurance-integration.md#62-khronos-and-ananke-lessons-before-full-implementation--29-november-2026)
and [TA §4.4](../../tasks/time-assurance-integration.md#44-early-khronosananke-lessons--29-november-2026)
refine existing V1 source-independence, population, interval/continuity and finite
recovery cases. Import these at the same TA/catalogue/Core engineering owners;
section 7's next executable task is unchanged. Randomized recovery selection
requires its separate bounded evaluation and R-04/OPEN-CAT-02 disposition before
dependent work; it adds no immediate campaign or V1 gate. Full reserve/watchdog
work retains its post-V1 placement and does not inherit qualification from V1.

**Decision-review amendments, 29 November 2026:**
[NV-TA-001 revision 1.12 §6.3](time-assurance-integration.md#63-review-amendments-and-quorum-principle--29-november-2026)
and [TA §4.5](../../tasks/time-assurance-integration.md#45-decision-review-amendments--29-november-2026)
refine the same existing Core/TA/catalogue/GUI receiving owners. Before dependent
production admission, freeze the fault-qualified complete interval and scoped
conflict-resolution transition with positive recovery, preserved state/authority
and outage controls. Roster count feasibility is separate from provider approval
and useful time bounds; no six-group preset or new fault budget is selected.
Section 7's current source continuation and all holds remain unchanged.

**Item-4 Windows feasibility continuation, 29 November 2026:**
[NV-TA-001 revision 1.14 §9.6](time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
and [TA §4.7](../../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026)
select qualified Roughtime → existing broker coarse correction → ordinary strict
NTS → refinement. Prepare the complete coarse-evidence/effect/new-generation
contract with the existing R-02/R-05, TA-W02/04/07/08 and broker owners, including
truthful approximate-only NTS failure. The stronger isolated-PKI research is a
separate alternative. §7's receiving/source-storage priority, historical point
fixtures, spent budgets and dependent native holds remain. Exact profiles and
production recovery remain open.

The [27 November implementation-source review](time-assurance-integration.md#82-implementation-source-review--27-november-2026)
feeds TA-W02/03's exact profile, mandatory-root-key and dependency decisions.
Its bounded portable child produces admitted bootstrap evidence or an explicit
refusal at the actual consumer before selected Engine/broker/NTS/native
integration. Reuse the existing task's cases and source identities, including
the RFC example erratum; no public-server probe or reference-clock hardware is
needed for that portable child. Exact graph admission precedes dependent code
execution. The [revision 1.9 RFC client contract](time-assurance-integration.md#84-rfc-10049-client-contract-and-acceptance-mapping--27-november-2026)
now maps the wire/crypto rules, authenticated retry resets, three-traversal chain,
all-pairs causal test, conservative current-time interval and reconstructible
proof/reporting disposition to existing TA-W/TA-C owners. TA-W02 still instantiates
checked types, concrete caps/rate assumptions, aggregation and independent fixture
provenance; documentary mapping does not close that engineering exit. This
preparation changes neither section 7's next task nor any current implementation,
metric, native or release gate.

### 8.7 Catalogue preparation and release data

The [binary catalogue refinement](server-catalogue-binary-format.md),
[DATA inventory and comparison card](server-catalogue-and-statistics-draft.md),
[storage tables](server-catalogue-storage-tables.md) and
[existing task](../../tasks/server-catalogue-and-statistics.md) share one
catalogue/statistics workstream. The owner prefers binary release data for
hundreds of NTP/pool, NTS and Roughtime records, with Roughtime public keys in the
first schema and Python publisher tooling under existing `tools/`. The
[offline R input contract](../../tools/server-catalogue/README.md) now implements
three local adapters, unapproved candidates and revalidated semantic diff;
[task §8](../../tasks/server-catalogue-and-statistics.md#8-offline-publisher-collector--4-november-2026)
records exact host-fixture checks and their limits. Constrained CBOR and generated
immutable tables remain C candidates; its format, schema/caps, signature strategy,
approved roster and runtime graph are unresolved. R's JSON is publisher evidence,
not the selected C encoding or a client dependency.

Ordinary catalogue preparation keeps its own source exit; placing Roughtime key
fields alone does not qualify the V1 RGT-0 runtime or activate post-V1 CHR-0.
Keep source admission
and OD-03, release trust and W11/ST-W lifecycle, and TA-W runtime key/bootstrap
qualification with their existing owners. Catalogue cardinality grants no extra
active sources, sockets or histories. The requested five-role documentation
review and integration are complete; the existing task preserves raw reports,
dispositions and checked candidate identities. The later R-only continuation
freezes its own versioned local-input/diff contract and finite host-fixture route;
it introduces no fetch/probe, approval, signing or release-catalogue generator.
Next define explicit operator-evidence and approval binding, then the relevant
C schema/fixture and compatibility contracts. OPEN-CAT-02/R-04/OD-03 also
owns reviewed preset membership versus catalogue, configured and active sets,
including whether automatic replacement is in scope; no default or traversal
permission is selected. The task routes retained C/E composition, withdrawal,
cold-start, usable-group, resource, history and recovery scenarios to their
existing owners before dependent work. Any later measurement or implementation
needs its concrete contract, candidate and existing admission.
The separate no-raw preparation card prepares qualification of owner-selected
SQLite Q0 under its historical 10,000,000-byte complete-family fixture ceiling,
including bounded cleanup controls.
Capacity, cleanup/replay and refusal controls stay inside the existing finite
preparation; Q-J is historical/reference material and applicable recorded findings
remain open. The [Q schema candidate](statistics-sqlite-schema.md) supplies
concrete table/column/key, per-metric compatibility, bounded query, commit/cleanup
and migration planning. [Task §12](../../tasks/server-catalogue-and-statistics.md#12-sqlite-schema-preparation--29-november-2026)
routes the physical DDL, independent fixture and admission prerequisites.
The [partial Q-S01 host checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s01-partial-fixture-host-checkpoint--30-november-2026)
adds a six-table synthetic RTT fixture with checked write/read projections and
original-time terminal envelopes. Its six original controls retain their scope.
The [owned SQL-family child](../../tasks/server-catalogue-and-statistics.md#q-s01-absence-family-sql-fixture-child--30-november-2026)
now wires atomic summary/absence writes and bounded same-transaction readback;
seven admitted controls passed after a discriminating replay of the repaired
both-context redefinition. These are development results for that subset; the full schema, useful multi-value
moments, writer/cycle/receipt integration and quota/native qualification remain
open. No production consumer/runtime adoption or age/scoring policy follows.
The [6 December V1 physical-schema checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s01q-s06-v1-physical-schema-source-checkpoint--6-december-2026)
adds a separate 14-table `STRICT` source candidate, closed-code registry and
six passing in-memory controls. It selects no numeric `B_Q`, durability profile,
late cutoff or production writer; the source and workload worksheet route the
next bounded file-backed admission under Q-S01/Q-S06.
The [single-row fixture](../../tasks/server-catalogue-and-statistics.md#q-s01-single-recent-observation-row-fixture--6-december-2026)
adds typed write/read, direct parent binding and rollback checks for one recent
observation in memory. Thirteen focused controls passed. The terminal batch
owner now has a [checked in-memory connection and shared row operations](../../tasks/server-catalogue-and-statistics.md#q-p03-v1-sqlite-connection-and-row-transaction-checkpoint--6-december-2026).
The [bounded terminal fixture](../../tasks/server-catalogue-and-statistics.md#q-s04q-s09-v1-terminal-batch-fixture--6-december-2026)
then composes those operations with one synthetic producer's successful and
timed-out attempts, summary, coverage, receipt and frontier. All 39 focused
V1-candidate controls passed. The [multi-RTT follow-up](../../tasks/server-catalogue-and-statistics.md#q-s03q-s04-v1-preliminary-rtt-moments--6-december-2026)
adds preliminary moments for the same bounded open cohort. The [window seal](../../tasks/server-catalogue-and-statistics.md#q-s03q-s04-v1-retained-population-window-seal--6-december-2026)
derives exact median endpoints and moments from original retained rows in one
distinct fixture transaction. It preserves the producer frontier and receipts.
The [committed RTT reader](../../tasks/server-catalogue-and-statistics.md#q-s03q-s04q-p03-v1-committed-rtt-readback--6-december-2026)
returns one checked preliminary or sealed view. It verifies the retained
observations and their context before publication. All 55 fixture controls
passed. The real synchronization-round producer, product cutoff and
retirement, file-backed operation and native gates remain open.
The [accepted protection direction](../nevrotick-owner-decisions.md#673-statistics-protection--29-november-2026)
and [task §13](../../tasks/server-catalogue-and-statistics.md#13-statistics-protection-preparation--29-november-2026)
add complete-family owner/access isolation, strict SQLite/typed admission,
advisory-only consumption and bounded recovery controls. The bounded SQLCipher
feasibility result permits profile preparation, not dependency adoption or an
executable/native pass. Q0's existing oracle/budget and storage holds remain.
The [30 November cadence correction](../nevrotick-owner-decisions.md#674-statistics-follow-synchronization-cycles--30-november-2026)
and [task §14](../../tasks/server-catalogue-and-statistics.md#14-cycle-driven-statistics-preparation--30-november-2026)
add Q-S09: update statistics during each actual synchronization cycle and submit
one bounded changed-record batch at completion, including unsuccessful/manual/
recovery rounds, under the existing effective GUI policy. No independent
five-minute timer, full-store dump or new durability profile is selected. The
fixed two-commit Q0 fixture remains adapter evidence, not production cadence.
The [independent review closeout](../../tasks/server-catalogue-and-statistics.md#15-independent-statistics-review-closeout--30-november-2026)
adds the Q-S05/Q-S09 controls for original-cohort health ordering, event-driven
late-assessment publication without another round, and serialized blocking
execution with actual-completion custody. These refine the same DDL/producer/
query freeze; they introduce no new worker campaign, database or runtime profile.
The [recent-event fixture](../../tasks/server-catalogue-and-statistics.md#q-s05-recent-diagnostic-events--30-november-2026)
checks recording-order pages over bounded terminal events. Coverage-gap and
separately scheduled late-assessment consumers retain their own exits.
The [Q-S05 RTT follow-up](../../tasks/server-catalogue-and-statistics.md#q-s05-last-known-usable-rtt--7-december-2026)
adds the exact last known usable RTT alongside newest-cohort health in one
checked fixture snapshot. Its 87 portable checks leave production ingestion,
qualified age and cross-segment comparisons open.
The [schema 1.5 Q-S04 prefix fixture](../../tasks/server-catalogue-and-statistics.md#q-s04-bounded-skipped-sequence-prefix--30-november-2026)
now records one explicit skipped-sequence prefix with a genuine terminal batch.
Its receipt and frontier include lost and real inputs, while the cohort and
provider population count only real facts. The host-only 81-case capsule and
independent readback passed. Wider coverage and late-assessment consumers,
file-backed recovery, native protection and production integration remain with
their existing owners.
The [pruned-prefix follow-up](../../tasks/server-catalogue-and-statistics.md#pruned-prefix-receipt-follow-up--30-november-2026)
directly checks the prefix-bearing first commit after its receipt is pruned.
The changed 15-input host-only capsule passed 82 cases; its original result
remains attributed to the earlier source bytes. The same production and
durability gates remain open.
The [schema 1.6 loss-only follow-up](../../tasks/server-catalogue-and-statistics.md#q-s04-loss-only-interval-preparation--30-november-2026)
adds a distinct in-memory skipped-interval commit without a provider cohort.
Its frozen 15-input WSL capsule passed 89 cases, including pruned-receipt,
producer-handoff, rollback and uncertain-commit controls. The fixed Q0 adapter,
file-backed recovery, production and native gates remain open.
Section 7's Core priority and scoped holds remain controlling.

## 9. Verification commands, phase records and stop rules

Select development checks and qualification checkpoints through
[bounded feasibility and qualification](#bounded-feasibility-and-qualification--26-november-2026).
Use [TOOLING.md](../../TOOLING.md#starting-implementation) and
[configured verification](../../.agents/skills/testing/references/configured-tooling.md).
The admitted workspace uses the following entry points after its selected
inputs have been admitted:

```sh
python3 -B scripts/verify.py --lane portable
python3 -B scripts/verify.py --lane dependencies --advisory-receipt /path/to/current-receipt.json
python3 -B scripts/verify.py --lane windows --output-dir /path/to/new-build-output
```

Paths above are placeholders for owned actual inputs/outputs, not literal ready
commands. The current verifier/policy explicitly admits UI-M0, the pure
`ntp-wire` header/framing and checked `time-domain` arithmetic owners, fixture
`ntp-exchange`, pure `time-core` and the bounded `nevrotick-engine` loopback
observer. Engine host admission does not qualify authenticated acquisition,
Windows native completion or services. The Windows lane is a Linux cross-build,
not Windows execution; actual native runs remain subject to section 7's stop.
Further workspace expansion requires reviewed
graph/policy/runner support and discriminating gate
controls before execution. Do not weaken or bypass the verifier to make new crates
pass. Inspect test discovery and keep portable format/compiler/Clippy/rustdoc,
library/integration and separate doctest evidence distinct. Native Windows tests
and future component-specific commands must be supplied by their implementation
cards; do not invent commands for nonexistent crates.

Preserve **90% executable-line coverage for security-primitive modules** and
**95% mutation score for each critical source file**, with reviewed scope and
denominators. Repository averages, empty selections, unviable mutants, caught
errors or exit zero with no relevant tests cannot pass. Use bounded tools for
named obligations, not every available tool on every file. Documentation-only
work needs link/canonical consistency and applicable manifest checks, not a
fabricated product test run.

Every phase/slice closeout records:

```text
Phase/slice and bounded claim:
Candidate: HEAD + relevant dirty bytes/config/lockfile/fixture hashes:
Owners, changed files and actual producer -> state -> consumer/effect:
Canonical requirements and independent expected results:
Function/module contracts, enforcement and invalidation/bypass coverage:
Skills read/applied, conditional choices and reasons:
Commands/versions/targets/features; native token/OS/fixture where required:
Selected/executed/passed/failed/skipped cases; first failure and rerun reason:
Actual outputs/forbidden-effect observations; raw evidence paths/hashes:
Resource/clock/lab cleanup and verified restoration:
Independent review, findings and resolution/invalidation evidence:
Verdict: qualified within stated scope / not ready / incomplete:
Open decisions, deferred owner/trigger and next permitted task:
```

| Unresolved gate | Dependent action to keep disabled | Useful work that continues |
| --- | --- | --- |
| OPEN-1, CHECK-20/26 | Integration/execution/distribution of unadmitted TLS/native/build graph | Source review, independent vectors and admitted pure slices. |
| OPEN-3/4, CHECK-1/2/27 | Production privileged service/IPC effects | Portable domain/state and controlled transport preparation. |
| OPEN-5/6/7/8 | Unqualified date/era/recovery/correction, helper/default-profile or trust policy | Ordinary controlled acquisition under admitted strict policy and bounded simulation. |
| OD-03/R-04 | Shipped Pool/NTS defaults without vendor/operator qualification | Explicit controlled profiles; no silent trust downgrade. |
| OPEN-2/8/13 | Unsupported Windows/native-stop/performance claim | Qualified supported rows and bounded experiments; keep unavailable rows incomplete. |
| OPEN-10 and D1–D3 | Premature production UI/accessibility/preview claim | Existing restricted UI-M0 and unrelated engine work. |
| OPEN-9/11/14 | Unsupported compliance, signing, installer or public-release claim | Independent component work and already permitted laboratory experiments. |

Use the canonical [open-decision register](../windows-time-architecture.md#22-open-decisions-and-release-blockers)
for the complete choices and owners. Do not make up a permissive default, change
an oracle, suppress a finding, relax native protections or rewrite a requirement
to obtain a pass. Bring David only a concrete unresolved decision with evidence,
options, recommendation and dependent action; silence is not approval.

## 10. Plan review and execution status

This plan reorganizes the existing P0–P7/feature-slice roadmap. It retains all
canonical technical, licence, privilege, UI deferral and release obligations.
David's additions make explicit-contract implementation and phase-specific skill
reading/testing mandatory. No architecture policy is superseded.

The original planning receipts below retain their 29 October baseline and skill
counts; they are not a current whole-document or product qualification result.
The 3 November reconciliation updates execution routing without changing any
canonical requirement, accepted decision, evidence threshold or execution hold.

| Record | Status |
| --- | --- |
| Source and canonical-doc inspection | Completed against the baseline above; current UI source distinguished from planned production components. |
| Skill-pack reading and phase mapping | All 58 repository `SKILL.md` leaves read: coordinator covered 4 planning, 5 implementation and 1 environment; bounded reviewers covered 37 testing, 7 security and 4 upstream leaves. Section 5 separates mandatory phase reading from triggered use. |
| Independent plan review | Completed by fresh reviewer `independent_plan_review` with conversation inheritance disabled, including a delegated skill-map check. No material findings; ready only for section 7's bounded next task. |
| Document checks | Local links/Markdown anchors and all 58 skill references resolve; phase/canonical mapping reviewed; whitespace checks pass. No root `docs/SHA256SUMS.txt` exists, so no root bundle-integrity claim is made. |
| Product implementation/tests | Not executed by this planning task. P0–P7 remain open; UI-M0 retains its separate existing record and gaps. |
| Subsequent S0.1/R-01 investigation, 29 October 2026 | [Source readiness and S1.1 card](../../tasks/s0.1-source-readiness.md), with the Chrony ledger, independent protocol/crypto comparisons and literal vectors. Source/contract investigation; no product implementation, graph admission, native qualification or phase exit. |
| Active whole-plan implementation goal, 29 October 2026 | David authorized implementation of the full plan. [S1.1a](../../tasks/s1.1-header.md), [S1.1b](../../tasks/s1.1-framing.md) and [S1.1c](../../tasks/s1.1-time-domain.md) are qualified within their declared pure/header/framing/numerical scopes. The [fresh-reviewed S1.1d card](../../tasks/s1.1-exchange-association.md) now owns fixture association and its separate graph/runner admission. Existing owner-decision, dependency/native qualification and public-release approval gates remain. |
| Protected-storage research and assignments, 3 November 2026 | The [second source inventory](windows-protected-storage-upstream-lessons-2.md) and [task record](../../tasks/windows-protected-storage.md) connect reviewed mechanisms to ST-T01–ST-T18 and the existing phase owners. This records research and future work; construction/default/provider decisions, implementation and native evidence remain open. The task owns the integration review and later candidate-specific receipts. |

Append phase readiness and task/evidence links here as development proceeds;
preserve this plan as the roadmap and each existing task as its candidate record.

### Independent review record

The original 29 October review inspected the substantive draft with SHA-256
`48c917813da4fa9e9f334a31fee79c361405ecf6eff9dbb955c2854eb8b83913`
and documentation guide SHA-256
`1f92e3885dd133536bd7d2cab76a9e1d466a2f7df9368715bea607e89d2f21f1`.
Final editorial changes add navigation, analytic-coordinate/locale clarification
and this completed evidence record; they do not change phase authority.

Attributed comprehension, preserved from `independent_plan_review`:

> **Independent reviewer comprehension — proposed change:** The plan organizes existing P0–P7 requirements into executable development stages, prioritizing bounded NTP/NTS acquisition and independent numerical verification. It requires pinned upstream evaluation, explicit enforced function/module contracts, phase-specific skill reading, and evidence-based acceptance after each phase.

> **Independent reviewer comprehension — actual system:** The checkout contains one fixture-only native UI crate with checked transient preview editing and retained portable/native observations. Production core, networking, services, IPC and packaging remain planned. UI-M0’s full native-memory instrumentation remains incomplete; D1–D3 remain deferred until their specified integration or preview triggers.

The reviewer inspected the full plan/guide, repository instructions, review skill
and handoff procedure, testing contract, owner decisions, relevant architecture
sections 6–8/16.5/17–22, feature sections 8–9, research R-01, current UI-M0
addenda, actual manifests/source excerpts and relevant implementation/testing
guidance. Its separate skill check inspected actual contract, dependency, crypto,
contract-testing and qualification bodies. Review completed read-only: no product
tests, dependency installation or native qualification. Verdict: **ready for
S0.1/R-01 and S1.1 preparation under the subsequent task instruction**; later
graph, policy, Windows, UI, package and release gates remain open. Revalidate the
affected review conclusions if their source, contract, skill or phase scope changes.

#### Emergency handling review — 3 December 2026

The owner's emergency logging and GUI/native-reporting instruction was integrated
into 13 Markdown files, including [the implementation plan](emergency-handling.md),
canonical architecture/owner decisions and existing task routing. The fresh-context
read-only reviewer `emergency_docs_judge` inspected the actual candidate on baseline
`d5afe9a9b7159534201c8f741d3d0e43955ce213`. It independently reproduced the SHA-256
`74427810251323634998a5ff868ea1bbb3f6d9643b10b1d0731d64107a24bf04`
of sorted `{path, sha256}` records serialized as compact JSON with sorted keys.
That identity covers the substantive candidate before this review receipt.

Attributed comprehension, preserved from `emergency_docs_judge`:

> The proposed change makes emergency reporting an explicit product obligation: each recognized emergency gets a bounded required log attempt, a truthful current GUI incident, and an explicit native-notification route or disposition. Six bounded work packets join reporting to journal reconciliation, active-rate cleanup, component and W32Time recovery, protected NTS restoration, and optional-storage/resource failures. The work remains assigned to existing owners and stages.

> The inspected source currently provides a portable one-shot clock reservation/replay owner, portable service lifecycle and diagnostic-routing primitives, and a Windows notification path restricted to explicit samples. `PreparedTestNotice` rejects non-test contexts, while the journal fences unresolved reservations and does not implement active slew or uncertainty clearance. Production incident integration, surviving recovery, installed notification delivery, and native power-loss qualification remain open; the latest S3.3 metric-reader preparation and existing execution holds remain in force.

**Completed review; no actionable findings within the 13-file change.** Verdict:
ready for the documentation/planning commit. The reviewer read the complete diff
and new plan, repository/review/testing instructions, relevant unchanged clock,
state, diagnostics, UI and recovery contracts, current §7/S3.3 continuation,
ER-C01–05 and W11 §4.44, and actual journal/service/diagnostics/sample-notification
source. The two primary Windows references were also checked. Source, policy,
useful recovery, delivery limits and retained execution gates were assessed;
historical raw CI evidence and the entire codebase were not re-audited.

The coordinator's static check resolved all 66 added local document/source links
and heading targets; `git diff --check` was clean, also independently reproduced
by the reviewer. This receipt changes no product contract. No product test,
native action, fault injection or release qualification was performed. Neither
review completion nor publication closes an implementation/recovery case or lifts
an execution hold. Recheck affected conclusions when their inputs change.

#### Exploit-hardening documentation reconciliation — 28 November 2026

David requested documentation and task updates following the all-module
exploit-hardening source review. Three bounded authors updated the canonical
architecture/hardening, distribution/signing and existing task surfaces; the
coordinator reconciled this plan and the documentation guide. The nine-file
candidate is based on `a95da288d07cb4fc1bf0ff925ec7f453eaa2d70b`, with reviewed
tree `ebcd496fcb6044e51c1146204823b527114aefbc` and staged-diff SHA-256
`2e05f2317681cf7321d580373a430975484bec4eb522f2e7ebe32bf0bb0eed32`.
This review receipt is the subsequent accounting-only addition.

Fresh reviewer `hardening_docs_independent_review`, with conversation inheritance
disabled, completed the requested read-only review of all nine changed-file
diffs, governing instructions/decisions, relevant manifests/startup/build/PE/
resource/package source and current Microsoft Learn contracts. It confirmed the
candidate tree, diff hash, matching working/index bytes and whitespace result.
Its attributed comprehension is preserved:

> The proposed change turns the existing maximum-compatible-hardening requirement into a concrete documentation and task handoff across build, Windows, GUI, signing, and package owners. It distinguishes executable roles, image kinds, feature graphs, activation routes, and supported platform classes; corrects several current-source descriptions; and adds bounded B/W/G work items with prerequisites, independent acceptance, and re-entry conditions. The change preserves current product routing and execution holds and makes no new implementation, native-enforcement, signing, or release claim.

> The inspected source has eight workspace members with different executable dependency closures: the UI, Observe diagnostic, and separate laboratory services do not share one complete runtime composition. UI and laboratory service startup already enforce specific image-loading and strict-handle controls, while Observe and the CNG/TLS entries lack an equivalent sequence. The repository also has a common executable PE reader, a narrower allocation-observer reader, and a separate unsigned resource-only DLL profile. Complete production role composition, a comprehensive machine-readable runtime mitigation record, final signing continuity, and installed enforcement remain open.

**Raw stage verdict:** "READY for documentation publication only."
**Material findings:** none; no correction required for the reviewed stage.
This was a scoped documentation/source review, not an exhaustive review of all
repository or third-party code, binary artifacts or historical raw native receipts.
No product build/test, native execution, signing or package operation was run.

The reconciliation retains OD-05's strongest supported compatible protections,
OD-07's v3 floor, complete direct MSIX and supported individual-file signatures,
deferred signer selection, current Core routing, UI-M0 re-entry and all scoped
execution holds. It adds the complete role/artifact/feature/activation coverage
and twelve local B/W/G closure items under existing CHECK/WIN/phase owners;
it creates no global acceptance IDs. Existing narrow startup implementations,
the unimplemented complete runtime schema, resource-DLL signing continuity and
base-versus-ArtworkLab Trusted Launch status are now distinguished explicitly.
Historical receipts retain their candidate and environment boundaries.

Coordinator checks on the frozen Git tree resolved all 89 added local links,
including 49 Markdown fragments, and found no duplicate source identifiers in
the affected hardening/signing/MSIX catalogs. Working bytes matched the nine
staged Markdown blobs and staged whitespace checks passed. There is no root
`docs/SHA256SUMS.txt`; no root bundle-integrity claim follows. The receipt-only
delta receives separate staged inspection before publication. Reopen affected
review conclusions when source, requirements, toolchain, role/feature graph,
activation or platform support changes; implementation and final installed
qualification remain owned work.

#### Dependency and guard review — 23 November 2026

`plan-code-change`, `plan-architecture`, `plan-threat-model` and
`qa-test-planning` reconciled the P0–P7 sequencing and consumer guards on
`c3f6eef` with its four existing documentation deltas. The independent
acquisition, Windows service/clock and delivery reviewers completed
read-only checks in fresh context. The fresh combined reviewer
`ordered_plan_final_review` rechecked authority, current source, retained
timing and unsigned package identities, and the revised handoffs through
P7. Its verdict was **ready for documentation resumption order** after
aligning P2 acceptance, putting D2 before live status and making failed
identity reversion fatal as soon as impersonation is reached.

The core sequence keeps authenticated transport, physical measurement
admission and subsequent clock authority separate. Installed service work
has distinct rights, provisioning, recovery and delivered-profile exits.
OD-05 §7.9 and OD-10 §14.1 resolve the stale Store and proof-first entries.
The selected order and open inputs are in [§7](#resume-in-dependency-order--23-november-2026).
This review supplies planning evidence. All execution holds, accepted
deferrals, exact-candidate gates and release approval remain in force.

### Windows component reuse integration — 5 November 2026

David requested integration of the completed Windows-rs source/API review into
the maintained documents, development plan, backlog and existing tasks. Baseline:
`e82f3f6b352fde88beceece4d3084862d8778338`. The 34 locally materialised source
files were matched to their GitHub blob identities before editing; this work used
a pinned GitHub snapshot rather than a native Windows checkout.

The documentation delta preserves Win32, the engine-only Tokio arrangement,
Mullvad/Microsoft service-wrapper dispositions, TLS/provider gates, storage
policy, all execution holds and current Core priority. It adds the conditional
reuse map, release-versus-main distinctions, concrete VBS symbol-coverage work
and existing-stage UI/registry triggers. No Cargo/source/skill/CI change, native
experiment or dependency admission is part of this request.

The earlier source review completed its three bounded Windows-services,
network/storage and upstream-library passes. A fresh documentation reviewer
`reuse_docs_review` was requested with `fork_turns: none` for the integrated
12-file candidate. **Status: not run**; the tool returned
`Agent errored: Codex ran out of room in the model's context window.`
It supplied no comprehension or findings, so no independent documentation pass
is claimed. The coordinator's own diff/source/decision reconciliation is separate
evidence; later selected dependencies and native slices retain their review gates.

Documentation checks cover the final changed-path inventory, added relative
links/heading anchors and S132–S136 source identities, plus whitespace diagnostics.
The baseline has no `docs/SHA256SUMS.txt`; no maintained-bundle checksum pass is
claimed. Archived design manifests and their covered files are unchanged. Commit
publication must preserve unrelated remote paths and compare the final changed
Git blob identities before moving the branch with an expected-head lease.

### Documentation reconciliation — 3 November 2026

Reviewed the maintained architecture/feature/hardening and owner/research docs,
all focused plans/supporting reviews, root guides/roadmap/security/tooling,
UI/design/brand references and existing task records. Archived copies remain
historical; current canonical contracts and accepted decisions govern. The
predecessor is `4d8539b` plus the staged/unstaged S155 updates captured during this
review. A concurrent S155 completion was reconciled before preparing the revision.
The subsequent primary-coordinator acknowledgement in Windows task §4.18 was
also reconciled before handoff; it changes routing status, not implementation or
execution authority.

Three bounded source-group reviews completed with inherited conversation context:
`/root/docs_architecture_alignment`, `/root/docs_windows_alignment` and
`/root/docs_quality_ui_alignment`. No missing major phase or requirement family
was established. Corrections cover current-task routing, completed QF dispositions,
KoD source-review reuse, all six admitted owners, later MSIX blockers, conditional
Sandbox guidance and the post-P7 roadmap handoff. Canonical IDs, accepted choices,
90%/95% thresholds, UI deferrals and execution holds are retained.

Fresh reviewer `/root/development_plan_fresh_review` (`fork_turns: none`) completed
read-only review against current source/task owners. Verdict: **ready for
documentary routing**, with no material findings. Reviewed substantive draft
SHA-256, before this receipt: `bf416bd6089a905f061f5c96743316c91d300aa3ba5ac4a176340f09dd72efc7`.
Its comprehension record is preserved verbatim:

> The proposal brings the execution plan forward to the completed S155 checkpoint, replaces accumulated receipt detail with links to its task owners, and names the next compiler-policy and numerical integration work. It also records completed QF maintenance, the selected MSIX preparation path and later roadmap handoffs while preserving existing holds.

> The repository currently contains six workspace members with fixture protocol/numerical implementations and a bounded unauthenticated loopback engine. S155 connects genuine chart-bound intervals to the existing majority selector; it does not complete P1, production acquisition or clock authority. MSIX provisioning/recovery, native lifecycle qualification and production integrations remain unfinished.

This was a documentation/source/task consistency review: no product tests, raw
campaign requalification, Windows execution, tool/dependency installation or
publication was performed. The revision changes only this plan and preserves
existing staging. Plan links/anchors and changed whitespace resolve; the existing
design manifests retain their 63/63 and 9/9 matching entries. No root
`docs/SHA256SUMS.txt` exists, so no root bundle-integrity claim follows.

The wider Markdown scan retains six pre-existing missing relative links in two
archived design copies. Public README/SECURITY summaries also omit the bounded
loopback observer; the documentation maintainer should reconcile that scope at
the next public-summary update without claiming production acquisition. These
outside-plan editorial gaps remain recorded, not new Core or release-policy gates.

**4 November status of that public-summary observation:** README and SECURITY
now both describe the bounded unauthenticated loopback observer and its
ineligibility for clock control. That omission is resolved. The separate
archived-design link issue remains recorded; this status correction does not
claim its repair. The [reconciliation below](#public-project-status-reconciliation--4-november-2026)
addresses the remaining current-versus-historical wording.

<!-- Full skill paths are centralized here to keep the phase map readable. -->

### Task decomposition reconciliation — 4 November 2026

A bounded source review of `dcda544` plus the captured dirty plan and 30 task
Markdown records found uncovered future parent assignments, stale current/next
summaries and already-recorded adoption still requested as new work. The
[task map](../../tasks/README.md) now routes all P0–P7, 33 canonical substages and
S-0–S-6; the [grouped backlog](../../tasks/development-backlog.md) supplies deferred
parents without moving current receipts or duplicating the W11-W10 package task.
QF-02 is acknowledged in its assigned Core task, storage records the selected
MSIX supersession, and P6 explicitly carries complete-payload provenance/SBOM.

Three bounded read-only mapping reviews completed for P0/P1, P2–P7 and imported
workstreams. `review_task_map_integration`, delegated with `fork_turns: none`,
then completed fresh read-only review of all nine changed/new Markdown files.
Its verdict was **READY for documentary integration**, with no material mapping,
ownership or acceptance finding. Its comprehension paragraphs were:

> The change gives every canonical development stage a discoverable task owner while keeping the development plan in control of ordering and acceptance. Existing active and historical records remain in place; one grouped backlog supplies missing future parents. Those parents describe prerequisites and independently observable exits without presenting themselves as executable experiments or completed work.

The following 4 November comprehension is historical: the workspace now has seven
members and the service foundation described in [§7](#7-next-executable-task-for-a-development-agent).

> The current workspace manifest contains six members. Its task records describe bounded protocol/numerical fixtures, a restricted native UI prototype and an unauthenticated loopback engine pilot. The selected settled-rate checkpoint passed its four-owner gates; earlier receipts retain their original candidates, and production acquisition, services, clock integration, complete packaging and release qualification remain open. UI-M0 deferrals and the separate Windows, fuzz and optional-storage holds remain applicable.

The new cards remain deferred; detailed child admission, actual testing skills,
phase acceptance and execution holds remain required. This reconciliation
qualifies no implementation, native environment or release. Source/edit hashes,
review scope and link/custody checks are retained locally under
`/tmp/nevrotick-task-map-review-xxrfvam2/`; it is not a product evidence receipt.

### Public project-status reconciliation — 4 November 2026

This closes the remaining current-versus-historical documentation issue in
§2.3 of the owner's original audit. The inspected predecessor is
[`889d534`](https://github.com/DavidOsipov/NevroTick/commit/889d534252d145e05f9442d6bbf66272d8e9f65f).
Its workspace manifest, component manifests/source and existing task records
support the [current implementation summary](../windows-time-architecture.md#1-current-state-capsule):
six bounded components, including the unauthenticated loopback observer and
pure Core/protocol work beyond the original fixture headers/regression stage.
The engine, estimator and UI do not form a production synchronization pipeline.

README and SECURITY already described the observer at this predecessor; that
part of the original audit required no new implementation or SECURITY edit.
Architecture and hardening no longer deny the existing workspace/lockfile.
The old architecture capsule, dependency-refresh state and P0/S1.1 handoff are
explicitly historical; present execution continues through [section 7](#7-next-executable-task-for-a-development-agent).
README, AGENTS, TOOLING and the documentation guide route readers to current
component ownership and candidate-specific evidence. Current settled active-time
delivery qualification remains incomplete; earlier selected results retain
their exact candidates.

The original review quotations, task receipts, ASVS dispositions, canonical IDs,
diagrams and archived design copies retain their evidence scope. This amendment
changes no source, dependency, runtime policy, execution permission, Core order,
UI-M0 deferral, support commitment or release gate. Optional enhanced provenance
retains the accepted OD-05 §7.5 disposition.

Two complementary source/history reviewers rechecked the seven-file Markdown
diff and found no material factual error or scope regression. Both retained
prior context; this was a bounded continued review, not a fresh full-plan or
product qualification. Documentation checks passed for 1,021 local links and
anchors, changed whitespace and balanced fences. The original architecture
capsule/handoff, review receipts, canonical definition IDs and five Mermaid
blocks were preserved; every original line of this plan remains in order.
The 585 materialized baseline files matched the inspected upstream Git blobs.
No product build, test campaign or native execution was needed or performed for
this documentation-only change.

[dependency-updates]: ../../.agents/skills/environment/dependency-updates/SKILL.md
[evolve-data-contracts]: ../../.agents/skills/implementation/evolve-data-contracts/SKILL.md
[implement-native-ui]: ../../.agents/skills/implementation/implement-native-ui/SKILL.md
[implement-cpu-dispatch]: ../../.agents/skills/implementation/implement-cpu-dispatch/SKILL.md
[implement-rust]: ../../.agents/skills/implementation/implement-rust/SKILL.md
[implement-slint]: ../../.agents/skills/implementation/implement-slint/SKILL.md
[maintain-windows-metadata]: ../../.agents/skills/implementation/maintain-windows-metadata/SKILL.md
[manage-windows-sandbox]: ../../.agents/skills/environment/manage-windows-sandbox/SKILL.md
[wsl-cleanup]: ../../.agents/skills/environment/wsl-cleanup/SKILL.md
[implement-rust-contracts]: ../../.agents/skills/implementation/implement-rust-contracts/SKILL.md
[implement-windows-service]: ../../.agents/skills/implementation/implement-windows-service/SKILL.md
[optimize-rust-performance]: ../../.agents/skills/implementation/optimize-rust-performance/SKILL.md
[plan-architecture]: ../../.agents/skills/planning/plan-architecture/SKILL.md
[plan-code-change]: ../../.agents/skills/planning/plan-code-change/SKILL.md
[plan-independent-review]: ../../.agents/skills/planning/plan-independent-review/SKILL.md
[plan-threat-model]: ../../.agents/skills/planning/plan-threat-model/SKILL.md
[qa-accessibility]: ../../.agents/skills/testing/qa-accessibility/SKILL.md
[qa-adversarial-inputs]: ../../.agents/skills/testing/qa-adversarial-inputs/SKILL.md
[qa-black-box-acceptance]: ../../.agents/skills/testing/qa-black-box-acceptance/SKILL.md
[qa-boundary-edge-cases]: ../../.agents/skills/testing/qa-boundary-edge-cases/SKILL.md
[qa-component-tests]: ../../.agents/skills/testing/qa-component-tests/SKILL.md
[qa-context-checkpoint]: ../../.agents/skills/testing/qa-context-checkpoint/SKILL.md
[qa-contract-tests]: ../../.agents/skills/testing/qa-contract-tests/SKILL.md
[qa-coverage-gap-analysis]: ../../.agents/skills/testing/qa-coverage-gap-analysis/SKILL.md
[qa-data-flow-analysis]: ../../.agents/skills/testing/qa-data-flow-analysis/SKILL.md
[qa-e2e-tests]: ../../.agents/skills/testing/qa-e2e-tests/SKILL.md
[qa-environment-preflight]: ../../.agents/skills/testing/qa-environment-preflight/SKILL.md
[qa-failure-triage]: ../../.agents/skills/testing/qa-failure-triage/SKILL.md
[qa-fault-recovery]: ../../.agents/skills/testing/qa-fault-recovery/SKILL.md
[qa-final-qualification]: ../../.agents/skills/testing/qa-final-qualification/SKILL.md
[qa-golden-fixture-parity]: ../../.agents/skills/testing/qa-golden-fixture-parity/SKILL.md
[qa-i18n-localization]: ../../.agents/skills/testing/qa-i18n-localization/SKILL.md
[qa-independent-review]: ../../.agents/skills/testing/qa-independent-review/SKILL.md
[qa-integration-tests]: ../../.agents/skills/testing/qa-integration-tests/SKILL.md
[qa-model-based-testing]: ../../.agents/skills/testing/qa-model-based-testing/SKILL.md
[qa-mutation-testing]: ../../.agents/skills/testing/qa-mutation-testing/SKILL.md
[qa-negative-paths]: ../../.agents/skills/testing/qa-negative-paths/SKILL.md
[qa-package-artifacts]: ../../.agents/skills/testing/qa-package-artifacts/SKILL.md
[qa-performance-resources]: ../../.agents/skills/testing/qa-performance-resources/SKILL.md
[qa-positive-paths]: ../../.agents/skills/testing/qa-positive-paths/SKILL.md
[qa-pre-commit]: ../../.agents/skills/testing/qa-pre-commit/SKILL.md
[qa-property-based-testing]: ../../.agents/skills/testing/qa-property-based-testing/SKILL.md
[qa-regression-selection]: ../../.agents/skills/testing/qa-regression-selection/SKILL.md
[qa-sanitizer-qualification]: ../../.agents/skills/testing/qa-sanitizer-qualification/SKILL.md
[qa-security-boundaries]: ../../.agents/skills/testing/qa-security-boundaries/SKILL.md
[qa-state-concurrency-lifecycle]: ../../.agents/skills/testing/qa-state-concurrency-lifecycle/SKILL.md
[qa-static-checks]: ../../.agents/skills/testing/qa-static-checks/SKILL.md
[qa-structured-fuzzing]: ../../.agents/skills/testing/qa-structured-fuzzing/SKILL.md
[qa-subagent-dispatch]: ../../.agents/skills/testing/qa-subagent-dispatch/SKILL.md
[qa-system-stabilization]: ../../.agents/skills/testing/qa-system-stabilization/SKILL.md
[qa-test-orchestrator]: ../../.agents/skills/testing/qa-test-orchestrator/SKILL.md
[qa-test-planning]: ../../.agents/skills/testing/qa-test-planning/SKILL.md
[qa-unit-tests]: ../../.agents/skills/testing/qa-unit-tests/SKILL.md
[qa-visual-dpi]: ../../.agents/skills/testing/qa-visual-dpi/SKILL.md
[rust-borrow-semantics]: ../../.agents/skills/upstream/rust-borrow-semantics/SKILL.md
[rust-compiler-errors]: ../../.agents/skills/upstream/rust-compiler-errors/SKILL.md
[rust-send-sync]: ../../.agents/skills/upstream/rust-send-sync/SKILL.md
[security-build-deployment]: ../../.agents/skills/security/security-build-deployment/SKILL.md
[security-crypto-secrets]: ../../.agents/skills/security/security-crypto-secrets/SKILL.md
[security-local-ipc]: ../../.agents/skills/security/security-local-ipc/SKILL.md
[security-native-ui]: ../../.agents/skills/security/security-native-ui/SKILL.md
[security-privacy-logging]: ../../.agents/skills/security/security-privacy-logging/SKILL.md
[security-protocol-inputs]: ../../.agents/skills/security/security-protocol-inputs/SKILL.md
[security-windows-privileges]: ../../.agents/skills/security/security-windows-privileges/SKILL.md
[winapp-ui-automation]: ../../.agents/skills/upstream/winapp-ui-automation/SKILL.md
