# NevroTick development and acceptance plan

Start with [current work](../../tasks/README.md#current-work), [§7](#current-v1-continuation)
and the relevant [§5 requirements](#5-required-skill-reading-and-use-by-phase).
Use [§6](#6-phase-implementation-and-acceptance-gates) for phase exits.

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
| P1 model → S2.1 transport, numerical/engine owners | A permanent admissible route-delay increase plus spikes reaches bounded relearning/reacquisition; a route exceeding fixed limits stays diagnosed unavailable. [C426](../../tasks/engine-transport-pilot.md#c426-screen-adjusted-peer-delay-before-history-publication--28-december-2026) covers the controlled receiver. [C427](../../tasks/engine-transport-pilot.md#c427-keep-a-delay-refusal-through-catalogue-renewal--28-december-2026) covers controlled renewal. Check same-path policy continuity across expiry under §7. Qualify association port isolation/lifecycle under §7.3. No threshold relaxation or copied quantile default. CHECK-6/7/11/27. |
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

Keep one compact record in the **existing task**. Refer to unchanged
requirements and evidence by stable ID or link. Update the active summary
in place. Preserve material decisions, superseded scope, first failures,
raw evidence locations and the reasons for any changed conclusion.
Use one entry for a coherent change, with this format:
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
| Routine commit comparison | [Incremental review](../../AGENTS.md#review-commits) of changed guarantees, affected findings and applicable contracts. Report the exact scope. |
| Requested or required independent audit of a commit, range or PR | [qa-independent-commit-audit](../../.agents/skills/testing/qa-independent-commit-audit/SKILL.md). Freeze the reviewed candidate and reconcile specialist and judge evidence. |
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

Start with one observable product outcome. For a named task, follow that
request and its prerequisites. For an open development session, use the first
ready step below. The [task map](../../tasks/README.md#current-work) links
each step to its evidence. Read just the relevant owner section and any
superseding decision before acting.

**P2 first · S2.1/S2.2 with S1.2/S1.4 and W11-W01.** The product exit
remains one eligible authenticated exchange updating real Core history and
freshness exactly once, without a clock write. [C248–C250](../../tasks/engine-transport-pilot.md#c250-persistent-source-admission-at-the-ordinary-joined-boundary--22-december-2026)
completed the controlled connection on checked-in Engine and Core source,
using the catalogue's persistent source owner. [C287–C300](../../tasks/engine-transport-pilot.md#c300-integrated-pair-history-ordering-and-partial-correction-regression--22-december-2026)
cover reissue, duplicate refusal, processing order and worker retirement.
[C350–C353](../../tasks/engine-transport-pilot.md#c353-collect-a-whole-protected-catalogue-under-one-acquisition-owner--26-december-2026)
collect a fitted three-reply association per position on one worker and
laboratory clock. Each association starts a fresh history.
[C354–C362](../../tasks/engine-transport-pilot.md#c362-keep-every-original-mapping-through-the-joined-decision--27-december-2026)
count the first position per declared group, retain dissent and combine
compatible supporters around an initial principal. The joined decision
requires current policy, power, original mappings and lifetimes, including
for nonvoters. Combination also checks aged distance at projection and
closing. Declarations alone cannot establish operator independence.

[C363](../../tasks/engine-transport-pilot.md#c363-repeat-a-protected-catalogue-under-one-worker-and-cutoff--27-december-2026)
collects two explicit passes on one worker with one observer and cutoff.
The first decision stays historical. Each pass supplies its own histories.

[C364](../../tasks/engine-transport-pilot.md#c364-bound-the-offsets-supported-by-the-whole-catalogue--27-december-2026)
keeps the extreme offsets supported by all but the declared number of
faulty groups, including dissent. Gaps remain inside the reported range.
[C366](../../tasks/engine-transport-pilot.md#c366-bound-displacement-from-the-combined-phase--27-december-2026)
bounds displacement from the actual combined phase on the same guarded
pass. This conditional bound is distinct from statistical spread and UTC.
[C367–C371](../../tasks/engine-transport-pilot.md#c371-learn-drift-from-earned-catalogue-updates--27-december-2026)
carry scores, pending observations and drift through ordered replacements.
Prediction preserves age and grants no fresh agreement or clock authority.
[C373–C374](../../tasks/engine-transport-pilot.md#c374-explain-the-original-grouped-quorum-decision--27-december-2026)
retain witness identities, generations and the earliest input deadline.
Each returned grouped pass explains its quorum decision.
[C376–C380](../../tasks/engine-transport-pilot.md#c380-verify-a-missing-peer-timestamp-before-grouping--27-december-2026)
keep each original position through a single comparison. Prior expiry
and an authenticated missing timestamp have distinct evidence under
[§7.2.2](../windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026).
[C381](../../tasks/engine-transport-pilot.md#c381-reacquire-an-unmeasured-group-under-one-owner--27-december-2026)
repeats independent acquisition under one owner, counting a returning
group only on fresh evidence. It preserves the original quorum, cutoff
and first decision. A late loss cannot yield a smaller majority.
[C382](../../tasks/engine-transport-pilot.md#c382-pair-the-three-reply-peer-and-catalogue-client--27-december-2026)
links the controlled peer and Windows catalogue client separately.
Keep the C278 prerequisites before guest execution.
[C383](../../tasks/engine-transport-pilot.md#c383-refresh-support-after-each-ordered-replacement--27-december-2026)
recomputes support after each ordered replacement, including a returning
group.
[C384](../../tasks/engine-transport-pilot.md#c384-retain-the-prediction-at-the-checked-close--27-december-2026)
retains the prediction at projection and at the checked close.
[C385](../../tasks/engine-transport-pilot.md#c385-compare-support-with-the-preceding-forecast--27-december-2026)
compares support at the same instant as the prior forecast before learning.
[C389](../../tasks/engine-transport-pilot.md#c389-distinguish-renewed-support-from-retained-votes--27-december-2026)
distinguishes current supporters with renewed series from those still using
earlier observations. A discrepancy alone grants no correction authority.
[C390](../../tasks/engine-transport-pilot.md#c390-preserve-scores-when-a-retained-operator-expires--27-december-2026)
preserves scores when a measured position expires before projection.
[C391](../../tasks/engine-transport-pilot.md#c391-score-a-measured-return-after-an-initial-absence--27-december-2026)
keeps an initially unmeasured position without credit until a fresh
measured series arrives. [C392](../../tasks/engine-transport-pilot.md#c392-keep-the-first-missing-timestamp-decision--28-december-2026)
keeps the local reason for a missing timestamp refusal even when the
catalogue later fails.

[C393–C397](../../tasks/engine-transport-pilot.md#c393-to-c396-close-a-checked-reference-under-the-original-guards--28-december-2026)
distinguish unknown eligibility from insufficient working groups and
keep the close as the floor for renewal.
[C398–C400](../../tasks/engine-transport-pilot.md#c398-to-c400-use-one-terminal-reference-for-a-finite-phase-request--28-december-2026)
carry one newly earned reference through a simulated phase request
and settlement. The Engine consumer is test-only. No second issue or
live correction follows.

[C401–C407](../../tasks/development-backlog.md#c401-to-c407-recover-delivered-rate-and-settle-the-original-request--28-december-2026)
settle simulated rate delivery after a lost reply while the original Core
owner survives. Reopening a known result preserves the charge and uses
active time. Missing settlement prevents reuse.

[C410–C412](../../tasks/engine-transport-pilot.md#c410-to-c412-observe-the-next-permitted-send-after-renewal--28-december-2026)
defer one poll after stable support. Interruption, changed endpoints or
disjoint support keep the original schedule. The real sender still checks
both floors and charges the attempt.

[C413–C416](../../tasks/engine-transport-pilot.md#c413-to-c416-retire-the-original-clock-after-terminal-delivery--28-december-2026)
block reuse of the original clock after a simulated movement, unresolved
delivery or retirement. Confirmed no effect preserves eligible history
without restoring issuance.

[C417–C419](../../tasks/engine-transport-pilot.md#c417-to-c419-keep-the-learned-estimate-after-known-delivery--28-december-2026)
retain a historical prediction after simulated delivery. Actual movement
includes the baseline rate. The finite debt accounts for that rate
separately. The prediction keeps the original evidence age and cannot
authorize another correction.

[C422–C423](../../tasks/engine-transport-pilot.md#c423-reacquire-operator-support-after-confirmed-movement--28-december-2026)
bind the prediction to the learned model and close. After a confirmed
simulated movement the same catalogue can collect fresh receipts on a
separately issued clock. The old clock stays retired.

[C425](../../tasks/engine-transport-pilot.md#c425-compare-the-first-fresh-support-with-the-settled-prediction--28-december-2026)
compares first fresh support with the settled prediction before learning
on [C424’s Rust 1.101.0 baseline](../../tasks/build-optimization.md#c424-update-the-admitted-compiler-and-product-dependencies--28-december-2026).
The result preserves age and grants no authority.

[C426](../../tasks/engine-transport-pilot.md#c426-screen-adjusted-peer-delay-before-history-publication--28-december-2026)
screens adjusted peer delay before publishing a fit on an explicitly
declared path. Relative rejection preserves spent work and the earlier fit.

[C427](../../tasks/engine-transport-pilot.md#c427-keep-a-delay-refusal-through-catalogue-renewal--28-december-2026)
carries a refused path-delay renewal to the grouped decision.
The earlier fit stays historical. Fresh acquisition can restore support.

[C428](../../tasks/engine-transport-pilot.md#c428-check-an-authenticated-absence-after-expiry--28-december-2026)
and [upstream C428](../../tasks/engine-transport-pilot.md#c428-check-full-expiry-before-a-missing-timestamp)
preserve history on a fresh authenticated absence after full expiry.
A measured group supplies the projection chart. Withdrawal still vetoes a shortage.

[C429](../../tasks/engine-transport-pilot.md#c429-retain-the-configured-delay-rule-on-restart--28-december-2026)
preserves the delay rule through expiry and chart replacement and uses
the first send of the entire acquisition. CI requires the eight settlement cases.

[C430–C439](../../tasks/engine-transport-pilot.md#c439-keep-the-ordinary-poll-after-a-settled-forecast-gap--29-december-2026)
retain actual movement and charges after controlled settlement, through
fresh support and observer shutdown. An expired or contradictory
settled prediction prevents postponing the next poll.
[C431](../../tasks/engine-transport-pilot.md#c431-check-retained-pilot-timing-before-publication--29-december-2026)
checks pilot timing through runtime teardown.

[C440–C447](../../tasks/engine-transport-pilot.md#c447-bind-the-reserved-successor-to-the-original-guarded-handoff--29-december-2026) keep one worker
through two simulated movements, carry both into the new Core rows and
require the original guarded handoff for each reserved successor.
Poll deferral requires uninterrupted support through replacement and at
the proposed poll.

[C448](../../tasks/engine-transport-pilot.md#c448-read-the-grouped-decision-in-the-windows-laboratory-client--29-december-2026) connects the
Windows laboratory client to the grouped decision for two positions
of one operator. Preserve the collection-only mode and C278 holds.

[C449–C451](../../tasks/engine-transport-pilot.md#c449c451-restore-a-vote-only-on-fresh-measurement--29-december-2026)
distinguish a missing mapping at the client and admit a measured
operator again after full expiry. The original paid work remains.

[C452](../../tasks/engine-transport-pilot.md#c452-preserve-the-configured-limits-after-a-correction--29-december-2026) binds the configured quorum and
distance ceiling across a correction. The original movement stands.

[C453](../../tasks/engine-transport-pilot.md#c453-keep-the-ordinary-poll-after-a-change-in-limits--29-december-2026)
and [C454](../../tasks/engine-transport-pilot.md#c454-keep-the-ordinary-poll-when-the-path-changes--29-december-2026)
keep ordinary spacing across limit or path changes.
[C455](../../tasks/engine-transport-pilot.md#c455-settle-after-a-measured-return-at-the-default-quorum--29-december-2026) follows a measured return through
guarded no-effect settlement at the default quorum.

[C456](../../tasks/engine-transport-pilot.md#c456-pair-two-catalogue-passes-on-the-same-laboratory-endpoints--29-december-2026) statically pairs the two-pass client and
peers. Windows execution requires the C278 controls.

[C459](../../tasks/engine-transport-pilot.md#c459-keep-the-original-observer-across-an-explicit-fresh-request--29-december-2026)
keeps one controlled power observer across an explicit fresh request after
a post-correction gap. [C460](../../tasks/engine-transport-pilot.md#c460-limit-clock-transfer-and-retain-the-first-scored-measurement--29-december-2026)
keeps both handoff reads in the original clock domain and checks all
evidence that influenced the successor's scores.

[C461](../../tasks/engine-transport-pilot.md#c461-keep-one-windows-power-observer-for-the-fresh-request--29-december-2026)
cross-links the Windows observer for the fresh request.
[C506](../../tasks/engine-transport-pilot.md#c506-check-chronology-before-a-missing-mapping--30-december-2026)
checks the last joined processing time before a mapping refusal.
[C508](../../tasks/engine-transport-pilot.md#c508-complete-the-ordinary-engine-roster--30-december-2026)
completes ordinary GNU KE execution on those inputs. The optimized profile stays open.
[C512](../../tasks/engine-transport-pilot.md#c512-distinguish-missing-mappings-after-an-earlier-fit--31-december-2026)
retains earlier fits when a current request lacks every mapping.
[C518](../../tasks/engine-transport-pilot.md#c518-age-of-the-observations-behind-operator-agreement--31-december-2026)
reports the oldest supporting receipt’s age at the guarded close.
[C521](../../tasks/engine-transport-pilot.md#c521-bind-the-original-mapping-before-reserving-the-worker--31-december-2026)
moves the invocation’s original lease to the joined receiver before
reservation. A newer revision cannot authorize an earlier job.
[C524](../../tasks/engine-transport-pilot.md#c524-keep-the-original-protected-job-deadline-through-observer-registration--31-december-2026)
checks the original handshake deadline after registration and any
opening read, before managed worker submission.
[C525](../../tasks/engine-transport-pilot.md#c525-preserve-the-source-request-plan-through-core-publication--31-december-2026)
keeps a refused request plan out of Core history.
[C526](../../tasks/engine-transport-pilot.md#c526-apply-the-selected-source-history-before-worker-dispatch--31-december-2026)
checks each job’s start against that source’s last processing read.
[C527](../../tasks/engine-transport-pilot.md#c527-bind-each-catalogue-sources-original-mapping-before-dispatch--31-december-2026)
carries each catalogue position’s original mapping to the receiver before reservation.
[C528](../../tasks/engine-transport-pilot.md#c528-original-mapping-for-each-member-of-a-protected-pair--31-december-2026)
admits each paired terminal under its own original mapping in controlled acquisition.
[C529](../../tasks/engine-transport-pilot.md#c529-check-capture-order-before-the-second-core-publication--31-december-2026)
checks original capture order across the pair before the second Core write.
[C530](../../tasks/engine-transport-pilot.md#c530-check-catalogue-capture-order-at-core-handoff--31-december-2026)
checks adjacent catalogue jobs and the first member of a renewed pass before
either a Core proposal or a checked absence.
[C531](../../tasks/engine-transport-pilot.md#c531-catalogue-handoff-on-the-lint-repaired-inputs--31-december-2026)
passed the repaired ordinary GNU host checkpoint.
[C532](../../tasks/engine-transport-pilot.md#c532-check-the-job-clock-readings-before-core-handoff--31-december-2026)
requires ordered job readings as well as packet order ahead of Core.
[C533](../../tasks/engine-transport-pilot.md#c533-use-one-owner-for-the-windows-history-test-clock--31-december-2026)
passed the Windows target build and lint checks for the series handoff
and the ordinary GNU run.
[C534](../../tasks/engine-transport-pilot.md#c534-recheck-joined-clock-refusal-and-registration-expiry--31-december-2026)
checks the original deadline again after one-shot registration.
[C535](../../tasks/engine-transport-pilot.md#c535-keep-the-observed-adjustment-through-core-admission--31-december-2026)
refuses contradictory adjustment settings before the next Core row or checked
absence. The corrected worker passed static MSVC checks. [C540](../../tasks/engine-transport-pilot.md#c540-reconcile-the-ordinary-engine-roster-on-the-integrated-core-handoff--31-december-2026)
reconciled the ordinary GNU run on the C538 service inputs.
Windows discovery and mapping remain open.
[C537](../../tasks/engine-transport-pilot.md#c537-require-an-ordered-unmapped-catalogue-before-comparison-or-repeat--31-december-2026)
requires an ordered unmapped pass before a repeat or a missing-mapping
operator diagnosis. [C538](../../tasks/engine-transport-pilot.md#c538-check-the-last-job-before-the-windows-client-reports-receipt-order--31-december-2026)
checks the final job before the Windows client reports ordered receipts.
[C542](../../tasks/engine-transport-pilot.md#c542-check-joined-processing-order-before-a-second-collection--31-december-2026)
stops a second collection when processing precedes the terminal commit,
even when each receipt lacks a mapping.
[C544](../../tasks/engine-transport-pilot.md#c544-carry-joined-read-order-through-the-next-core-write--31-december-2026)
carries a joined processing reversal through the next measured write and
checked gap. [C545](../../tasks/engine-transport-pilot.md#c545-reconcile-the-unentered-c544-engine-profiles--1-january-2027)
matched 897 GNU cases by target and passed x64 MSVC static checks.
[C551](../../tasks/engine-transport-pilot.md#c551-carry-the-original-exchange-deadline-into-core--1-january-2027)
refuses publication at the original 60 s cutoff with a longer caller window.
[C553](../../tasks/engine-transport-pilot.md#c553-require-the-original-exchange-boundary-in-ke-evidence--1-january-2027)
requires that library case on both KE profiles.
[C555](../../tasks/engine-transport-pilot.md#c555-admit-the-required-engine-exchange-boundary-across-targets--1-january-2027)
matched all 898 ordinary GNU cases across ten targets and passed static
x64 MSVC checks. [C556](../../tasks/engine-transport-pilot.md#c556-let-an-earlier-supporter-limit-the-principals-next-send--1-january-2027) and
[C559](../../tasks/engine-transport-pilot.md#c559-bound-the-outgoing-vote-at-the-replacement-close--1-january-2027) check outgoing support at replacement and
renewed inputs at the proposed send. [C557](../../tasks/engine-transport-pilot.md#c557-check-the-clock-before-reusing-path-delays--1-january-2027) checks clock continuity
before Engine reuses delay samples from an earlier acquisition. The x64 MSVC
static checks passed. Retain C489’s optimized stop.
[C554](../../tasks/engine-transport-pilot.md#c554-check-both-guarded-processing-reads-before-timing-export--1-january-2027)
refuses contradictory receipt reads before timing export in the portable
writer. The MSVC build completed. Its result reader stopped on split names.
Keep the joined verdict separate from the native capture order.
Require native readback on the admitted client and matching peer.
[C463–C465](../../tasks/engine-transport-pilot.md#c465-preflight-the-ordinary-user-observer--30-december-2026) demonstrated an ordinary user with an
inert process and checked the isolated Engine controller separately.

**Next · P2 S2.1/S2.2 with S1.2–S1.4, CHECK-6/7/8/9/11/14/19/21/24/25/27.**
[C471–C472](../../tasks/engine-transport-pilot.md#c471-and-c472-stop-before-the-first-ordinary-user-case--30-december-2026) passed host admission.
The first permit failed before discovery. [C473](../../tasks/engine-transport-pilot.md#c473-refuse-a-permit-after-observer-exit-in-a-local-replay--30-december-2026)
refuses a retired controller in WSL. [C474](../../tasks/engine-transport-pilot.md#c474-keep-one-grant-when-monitoring-fails-on-the-next-request--30-december-2026)
keeps the original grant through simulated monitoring loss.
[C476](../../tasks/engine-transport-pilot.md#c476-keep-the-original-request-until-the-permit-is-used--30-december-2026)
shows why a live caller alone cannot establish that the original request
still exists. [C479](../../tasks/engine-transport-pilot.md#c479-reconcile-the-original-observers-effect-after-publication-loss--30-december-2026)
joins the local requester and writer. A visible marker can produce an
effect before the writer records success. Require both accounts to agree
after retirement. [C483](../../tasks/engine-transport-pilot.md#c483-match-the-saved-grant-to-the-retired-requester--30-december-2026)
checks the saved grant and the reader assigned to each query in WSL.
[C484](../../tasks/engine-transport-pilot.md#c484-keep-the-original-command-replies-through-reconciliation--30-december-2026)
checks saved replies against the writer’s bytes.
[C485](../../tasks/engine-transport-pilot.md#c485-refuse-a-plausible-reply-when-its-original-command-fails--30-december-2026)
refuses a failed local command despite matching output. Require each original
guest exit and cleanup before Windows dispatch. [C488](../../tasks/engine-transport-pilot.md#c488-windows-permit-admission--30-december-2026)
requires fresh capacity and reviewed cleanup.
[C511](../../tasks/engine-transport-pilot.md#c511-match-both-decisions-to-the-original-monitoring-interval--31-december-2026)
refuses late host decisions offline. Native timing review remains due.
[C513](../../tasks/engine-transport-pilot.md#c513-keep-custody-across-a-lost-guest-reply--31-december-2026)
keeps unconfirmed guest requests open after a local client exit.
[C520](../../tasks/engine-transport-pilot.md#c520-check-original-helper-retirement-before-publication--31-december-2026)
requires the original inspection and helper exits before a local grant.
[C536](../../tasks/engine-transport-pilot.md#c536-retain-the-original-session-probe-before-inspection--31-december-2026)
stopped at fixture import. [C539](../../tasks/engine-transport-pilot.md#c539-check-the-original-login-and-a-lost-second-inspection--31-december-2026)
restored all four inputs. Its old-controller assertion used the wrong
dispatch instant. [C541](../../tasks/engine-transport-pilot.md#c541-distinguish-the-first-inspection-reservation-from-dispatch--31-december-2026)
separates reservation from dispatch in a source-only correction.
[C543](../../tasks/engine-transport-pilot.md#c543-retain-both-transfer-records-after-a-lost-second-inspection--31-december-2026)
checks the retained request and single grant marker at refusal in source.
[C546](../../tasks/engine-transport-pilot.md#c546-observe-the-original-helper-before-the-first-windows-inspection--1-january-2027)
observed the live helper before cleanup. Its check omitted the outstanding
stop call. [C547](../../tasks/engine-transport-pilot.md#c547-check-disposal-against-the-correct-outstanding-calls--1-january-2027)
distinguishes refusal before dispatch from an outstanding login in source.
[C550](../../tasks/engine-transport-pilot.md#c550-observe-retirement-after-an-expired-reservation--1-january-2027)
retired the cleanup clients in WSL while keeping the expired login pending.
Losing the second reply blocked Count. With confirmed exits, the reader
watched one marker for over 35 s and the controller reached Count.
[C552](../../tasks/engine-transport-pilot.md#c552-observe-the-first-guest-request-before-dispatch--1-january-2027)
requires custody from the initial login probe through original helper
retirement, including on reply loss. Admit that witness before dispatch.
On re-entry demonstrate one fresh permit
over the read-only mapping and refusal on monitoring loss with an inert
guest actor. Require reviewed role, lifetime and cleanup evidence.
Keep the exact C464 inputs. Re-admit the revised controller, a new actor,
at least 6,144 MiB available, 7 GiB spare commit and every C465 check.
Require native discovery, one registration across the gap, the original
cutoff, one close after ten jobs and refusal of a second registration.
No actual suspend, clock change or automatic retry. Preserve C278 for
the separate client and peer.

Use [bounded experiments](../windows-time-architecture.md#experiments-and-product-decisions)
for Windows questions that can change the design. Keep alternative estimator
research under [post-V1 MATH-0](../../ROADMAP.md#math-0--post-v1-mathematical-estimation-experiments).

Positive production admission requires both independent re-entry conditions.

1. The [physical reference](../../tasks/windows11-integration.md#reference-feasibility-disposition--26-november-2026)
   remains held pending changed reference, access, calibration or method evidence,
   or David's accepted alternative. Obtain qualified full-span mapping, continuous
   authority, current strict NTS trust, independent date, era, scale and quality.
2. The [original Broker withdrawal test](../../tasks/engine-transport-pilot.md#feasibility-of-an-original-broker-withdrawal-event--11-december-2026)
   requires supported provisioning, intended tokens and rights and an independent
   observer. Break the original channel before Core publication with the Broker
   alive, its event clear and no close acknowledgment. Require unchanged history
   and freshness. The transport decision and native qualification remain open.

Retain the actual provider/worker, source-policy, power, receipt and mapping
owners from acquisition through the real Core commit. Never manufacture a
mapping or grant. Rejection preserves earlier rows, age, debit and retirement.

While these dependencies remain held, continue the first genuinely ready
independent step in the [task map](../../tasks/README.md#current-work) and
[dependency order](#resume-in-dependency-order--23-november-2026).
The private P3 status patch passed the selected native fixture checks and is
integrated in [C293](../../tasks/windows11-integration.md#c293-re-admit-the-native-private-status-consumer--22-december-2026).
[C294](../../tasks/windows11-integration.md#c294-observe-the-combined-scm-record-in-the-current-native-fixture--22-december-2026) passed the native fixed-reference SCM comparison.
[C301-R1](../../tasks/windows11-integration.md#c301-close-the-three-outstanding-native-private-status-trace-controls--22-december-2026) passed the three remaining original native trace cases after fresh host admission. Installed authority checks remain held.
The [portable journal checkpoint](../../tasks/development-backlog.md#c401-to-c407-recover-delivered-rate-and-settle-the-original-request--28-december-2026)
records compiler and line evidence on its own inputs.
[C466–C467](../../tasks/development-backlog.md#c466-and-c467-settle-a-second-rate-under-the-original-broker-observation--30-december-2026) settle a simulated residual across file
reopens. A withdrawn Broker revision prevents further use even after a
known movement. [C475](../../tasks/development-backlog.md#c475-recover-the-second-rate-result-under-the-original-lock--30-december-2026)
allows the original journal owner to recover a known result without
another simulated movement. A failed readback barrier still requires a
validated reopen. [C477](../../tasks/development-backlog.md#c477-keep-the-charge-when-a-rate-reservation-never-reaches-the-clock--30-december-2026)
keeps the charge for an unattempted request. Only a separately funded
successor may move the simulated clock.
[C478](../../tasks/development-backlog.md#c478-settle-the-third-rate-result-after-an-unattempted-reservation--30-december-2026)
settles that delivery in Core after the journal reopens.
[C482](../../tasks/development-backlog.md#c482-recover-the-third-rate-after-a-lost-reply--30-december-2026)
also settles a lost reply when the outcome survived. A reservation alone
blocks the sequence. [C487](../../tasks/development-backlog.md#c487-settle-a-lost-reply-before-releasing-the-journal-lock--30-december-2026)
settles a confirmed outcome under the original lock. A withdrawn revision
keeps historical movement in Core and prevents a new command.
[C496 and C507](../../tasks/development-backlog.md#c496-and-c507-settle-the-final-three-seconds-after-recovery--30-december-2026)
return a fourth simulated rate result to the issuing Core owner. Exact
funding can finish the correction. Revocation preserves the charge and
an unfunded proposal stays pending.
The [C342](../../tasks/development-backlog.md#c342-re-enter-the-complete-current-journal-mutation-campaign--23-december-2026)
campaign remains incomplete. Require reliable sampling during compilation,
sufficient capacity and fresh admission before a new campaign.
Windows matching artifacts and portable PRI preparation have
scoped evidence; native MakePRI and complete installed/package evidence remain
held. [C292](../../tasks/windows11-integration.md#c292-re-enter-the-native-relay-fixture-through-sandbox-mcp--22-december-2026)
closed the scoped native LIFE-1 relay fixture. Recheck the separately admitted
native product routes at their own re-entry conditions. For metadata
qualification, [C321](../../tasks/windows11-integration.md#c321-repair-metadata-publication-and-qualification-boundaries--23-december-2026)
repairs receipt-inclusive publication and mutation accounting/selection.
[C322](../../tasks/windows11-integration.md#c322-establish-the-new-metadata-ordinary-baseline-and-inventory--23-december-2026)
passes the 318-test baseline and 9,357-descriptor inventory.
[C323](../../tasks/windows11-integration.md#c323-measure-the-repaired-metadata-candidate--23-december-2026)
admitted that physical context and all five security line gates.
[C324](../../tasks/windows11-integration.md#c324-re-admit-the-current-field-register-mutation-cohort--23-december-2026)
passed the field-register mutation gate on that candidate. [C325](../../tasks/windows11-integration.md#c325-begin-the-current-unicode-table-mutation-cohort--23-december-2026)
and [C326](../../tasks/windows11-integration.md#c326-complete-the-remaining-unicode-table-cohort--23-december-2026)
detect all 3,468 table variants on the measured candidate. [C327](../../tasks/windows11-integration.md#c327-continue-the-current-text-policy-non-table-mutations--23-december-2026)
and [C328](../../tasks/windows11-integration.md#c328-continue-the-high-duration-ascii-guard-mutation-cohort--23-december-2026)
retain the non-table outcomes, two unresolved timeouts and repair witnesses.
[C329](../../tasks/windows11-integration.md#c329-strengthen-the-metadata-text-policy-consumer-controls--23-december-2026)
groups the consumer and selection corrections.
[C330](../../tasks/windows11-integration.md#c330-re-admit-the-focused-text-policy-baseline--23-december-2026)
passed the 319-case baseline. [C331](../../tasks/windows11-integration.md#c331-measure-the-focused-text-policy-candidate--23-december-2026)
retains incomplete physical measurement and the fixture-mode correction.
[C337](../../tasks/windows11-integration.md#c337-recover-current-metadata-physical-context-with-corrected-modes--23-december-2026)
verified that baseline's corrected physical context and all five security line gates.
[C335](../../tasks/windows11-integration.md#c335-replay-the-current-specialized-ascii-guard-cohort--23-december-2026)
completed the 26 affected guards with no unresolved outcomes in that cohort.
[C338](../../tasks/windows11-integration.md#c338-re-admit-current-field-and-unicode-table-mutations--23-december-2026)
passed the field gate and detected all 3,468 Unicode table variants on that candidate.
[C339](../../tasks/windows11-integration.md#c339-replay-the-remaining-low-duration-text-policy-cohort--23-december-2026)
completed 67 shorter text-policy descriptors with one retained timeout.
[C340](../../tasks/windows11-integration.md#c340-continue-the-remaining-high-duration-text-policy-descriptors--23-december-2026)
completed the 52 longer selections, leaving all text descriptors recorded
with four unresolved and 31 survivors. [C341](../../tasks/windows11-integration.md#c341-group-current-text-policy-discrimination-and-unresolved-outcomes--23-december-2026)
records the exact type-contract witnesses and directed bounded input cases.
[C345](../../tasks/development-backlog.md#c345-reject-metadata-text-impersonation-before-dispatch--23-december-2026)
strengthens the existing type checks.
[C377](../../tasks/windows11-integration.md#c377-bind-metadata-detections-to-actual-tests-and-inputs--27-december-2026)
requires behavioral evidence, exact baseline bindings and independent
survivor review. [C386](../../tasks/windows11-integration.md#c386-separate-fixture-selection-from-mutation-detections--27-december-2026)
separates fixture failures from detections. Re-admit affected tests
and helpers before reusing results.
[C372](../../tasks/windows11-integration.md#c372-check-cpu-attribution-on-the-current-wsl-host--27-december-2026)
leaves resource attribution open. Group the maintained controls and
remaining dispositions before a new freeze. All four other metadata critical-file gates remain due.
Preserve existing per-file gates and original evidence.
[C288](../../tasks/development-backlog.md#c288-complete-the-default-tough-client-regression-and-lint-scope--22-december-2026)
passed the isolated default-feature upstream tests and strict lint. David's
[OD-05 §7.13](../nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026)
opens the bounded two-role updater runtime qualification.
[C348](../../tasks/development-backlog.md#c348-reverify-an-offline-update-handoff--26-december-2026)
checks the offline preview-to-maintenance handoff.
[C349](../../tasks/development-backlog.md#c349-refuse-damaged-updater-history-on-restart--26-december-2026)
rejects damaged timestamp and snapshot history during restart.
[C355](../../tasks/development-backlog.md#c355-retain-an-authenticated-timestamp-advance--26-december-2026)
retains a newer signed timestamp across snapshot failure. The frozen
lock passes source and advisory checks. Licence and build-script rules still
refuse product linkage. Retain
[OD-05 §7.14](../nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026).
[C365/C368](../../tasks/development-backlog.md#c365-and-c368-check-the-isolated-publisher-before-use--27-december-2026)
stopped the separate publisher before compilation.
[C375](../../tasks/development-backlog.md#c375-read-an-independent-signed-tuf-sample--27-december-2026)
reads an independent signed sample.
[C388](../../tasks/development-backlog.md#c388-reproduce-the-c375-input-digest--27-december-2026)
binds its exact file inventory.
[C469–C470](../../tasks/development-backlog.md#c469-and-c470-carry-a-delegated-target-through-an-offline-handoff--30-december-2026)
consume a live reference example’s signed output and preserve the delegated
directory through cold transfer.
[C492](../../tasks/development-backlog.md#c492-inspect-a-delegated-file-before-transfer--30-december-2026)
checks the delegated description before requesting the file.
[C494](../../tasks/development-backlog.md#c494-bind-transfer-to-the-previewed-file--30-december-2026)
requires the same name, length and digest on the new reader before transfer.
Require the intended publisher and exact
MSIX layout, both role graphs and their admission before linkage.
Maintenance time, protected history and native effects keep their own
entry conditions.

Each task owner records its current candidate, exact retained results, holds,
next action and outstanding gates. Rebind only affected current evidence
under the existing [coordination rules](#qualification-coordination-and-evidence-reuse--30-november-2026).
Preserve the [imported hardening assignments](#imported-hardening-work-queue),
Windows, fuzz and optional-storage holds, UI-M0 boundary, and post-V1 formal
deferral. Preparation does not lift execution or release holds.

### Planning effort and reporting progress

For a typical development iteration, start with this **illustrative effort
split**. Adjust it to the risks and the next required checkpoint. The shares
are planning aids, never token measurements, quotas or additional gates.

| Work | Starting share |
| --- | ---: |
| Product implementation and integration | 55% |
| Functional and contract tests | 20% |
| Security and qualification | 15% |
| Documentation and planning | 5% |
| Independent review | 5% |

Fund every required check even when that changes the split. Fix an issue now
if it affects the current outcome, invalidates evidence being used or is due
at this checkpoint. For other improvements, record the finding once with its
owner and trigger. Reopen it when the relevant inputs change or its gate
comes due. Keep first failures visible. Run focused controls while editing,
then the [required checks for the frozen scope](#qualification-coordination-and-evidence-reuse--30-november-2026).
Do not postpone prerequisites or substitute a focused pass for phase acceptance.

Report **what the real consumer can do now**, **what has been verified and
on which candidate**, and **what still blocks release** separately. A change
in one can matter while the other two stand still. An unchanged estimate
means the score has not been revised. A phase exit needs all its gates.

For a new estimate, use the [existing weights and V1 scope](#v1-progress-estimate--28-november-2026)
and reassess each affected phase against the prior dated baseline. Give
partial credit for demonstrable integration or qualification within a phase,
explain changes and uncertainty, and count each contribution once. File
volume, token spend and test counts alone earn no points. Without that
assessment cite the [last dated estimate](#v1-progress-check--11-december-2026)
as historical. Do not infer a zero change in engineering progress.

**Maintenance.** Edit this section only when priorities, a prerequisite or
the next observable exit changes. Keep detailed outcomes with their owner.
The [earlier continuation](development-history-2026-12-21.md#continuation-records)
retains the dated sequence and evidence, including superseded next steps.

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

When an actual rebind exposes repeated manual edits or unrelated invalidation,
use the [existing qualification owners](../../tasks/README.md#verification-follow-up).
Prove the affected inputs at both producer and consumer before changing a
recipe. Keep the current rules until the replacement has passed its own
controls. Keep optional tooling work off the P2 critical path.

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
| **First admitted sample — S2.1/S2.2 with S1.2/S1.4** | Join ordinary authenticated KE/UDP and original receipt custody with the qualified mapping, date/scale and quality/reference-time inputs. Use the [shared publication path](../../tasks/engine-transport-pilot.md#shared-engine-to-core-publication) once admitted. Finish reached Core and Engine gates on the combined candidate. | A current exchange enters checked history once. Unmapped, stale, foreign, duplicate, crossing-span and excessive-error exchanges leave history and freshness unchanged. Insufficient agreement stays below Tracking and no clock write occurs. Direct address progress, KoD and exceptional-recovery gates retain their own exits. |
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

The [earlier checkpoints](development-history-2026-12-21.md#earlier-checkpoints)
retain previous candidate results and unresolved obligations. Use the
[current work table](../../tasks/README.md#current-work) for more recent evidence
and the next condition for each owner. Historical counts in the dependency
table identify those earlier candidates only.

### Retained proof history — superseded scheduling

[OD-10](../nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers formal work until after V1. The [original proof history and dated handoffs](development-history-2026-12-21.md#retained-proof-history--superseded-scheduling)
remain available for provenance. All applicable nonformal checks still apply.

### Checkpoint actions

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
