# Emergency handling and reporting implementation plan

**Date:** 3 December 2026. **Status:** accepted reporting direction; implementation
and qualification work remain with the existing owners. This plan records the
owner's request to make every emergency visible in logs and the GUI and/or native
Windows notifications. It does not report executed emergency tests.

**Canonical contract:** [architecture §12.3.6](../windows-time-architecture.md#1236-emergency-reporting-and-user-notification).
Use the architecture for authority, state, diagnostics and lifecycle semantics;
this plan supplies bounded implementation assignments and their acceptance joins.

## 1. Scope, authority and current evidence

The preparation baseline was clean `d5afe9a9b7159534201c8f741d3d0e43955ce213`.
The preceding five-role review was a source-based thought exercise, not a power
cut, process test or Windows observation. Its material conclusion was to complete
existing defenses, including useful recovery, rather than add another subsystem.

Reuse [ER-C01–05](../../tasks/server-catalogue-and-statistics.md#compound-emergency-and-recovery-cases--2-december-2026),
the existing CHECK/TA/ST/DATA/Q-S obligations and their task receipts. ER-W01–06
below are local work references, not new canonical requirements, serial phases
or a separate campaign. V1 remains NTP/NTS with Roughtime bootstrap, strict trust
and current authority; no weaker fallback, driver or resident recovery daemon.

The reporting amendment covers every recognized emergency incident. Earlier
Critical/High examples do not exclude lower-band emergencies from recording,
current GUI visibility or a native-notice disposition. Importance still controls
appropriate interruptiveness and coalescing; technical log level is separate.
Expected ordinary operation is not reclassified as an emergency merely to notify.

Local native emergency notices are planned work under existing P5/W11-W09.
The broad rich-toast deferral cannot erase this requested route. Advanced/rich
presentation and update-notification features remain deferred; the existing
UI-M0 D1–D3 re-entry conditions and Windows/native execution holds remain intact.

| Inspected owner | Current source/evidence boundary | Remaining completion |
| --- | --- | --- |
| [Portable clock journal](../../crates/windows-platform/src/clock_journal.rs) and [behavior guide](../clock-journal-recovery.md) | One-shot reservation/outcome/replay owner; conservative charged unknowns. File/process adapter is test-only. Retained Linux checkpoints have their recorded scope. | Production authority/storage, useful reconciliation, lawful retirement/migration and native durability; no active-slew implementation follows. |
| [Service lifecycle](../../crates/windows-platform/src/service.rs) and [diagnostics](../../crates/windows-platform/src/diagnostics.rs) | Bounded portable lifetime/status and diagnostic-routing primitives; laboratory callers do not establish production hosting or durable delivery. | Actual service, startup-failure observer, current incident/status and native sink composition. |
| [Notification preparation](../../crates/nevrotick-ui/src/notifications_ui/native_delivery.rs) and [Windows port](../../crates/nevrotick-ui/src/native_notifications_windows.rs) | Explicit sample-test path; `PreparedTestNotice` refuses a real incident without its live owner. API acceptance is not observed display. | Real secured producer-to-incident-to-GUI/native delivery, observer coordination, installed activation and accessibility evidence. |
| [W32Time/recovery task](../../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026) | Selected direction and proof plan, with scoped laboratory/package preparation. | Supported provisioner and surviving invoker, compatible code/data/authority, no-login recovery and actual restoration. |
| S2.3, TA/RGT-C01 and DATA/Q-S | Accepted restoration, bootstrap and optional-store contracts with separately scoped fixtures. | Joined production restoration, finite recovery, native protection and consumer observations. |

No architecture text, fixture result or this plan upgrades an open production,
native, power-loss, package or release row to passed.

## 2. Shared reporting flow and invariants

The actual decision owner produces a checked emergency fact. W11-W08 owns its
catalogue and bounded required log routing; the current service/lifecycle owner
owns authoritative state. The existing unelevated UI/tray observer reconciles
that state into persistent GUI incidents and W11-W09 native-notice requests.
The Broker alone retains clock authority; the helper retains narrow lifecycle
authority. Neither a diagnostic event nor a notification grants either authority.

Before wiring a producer, freeze its event ID/version, observed outcome, honest
technical level and importance, incident identity/scope, relevant current
generation, permitted fields and recovery/remedy meaning. Use existing typed
descriptors, mandatory construction and current-state guards. Preserve explicit
unavailable values; remote text, dependency severity or translated wording cannot
manufacture classification, currentness or an authorized operation.

Every emergency row has all three reporting dispositions:

1. **Required log:** a bounded structured attempt independent of optional
   diagnostic verbosity, with observed occurrence, material update and recovery
   or authorized disposition. Keep cause, action, result and uncertainty distinct.
2. **Current GUI:** retain an unresolved incident/status until authoritative
   recovery or disposition. Show what failed, known effect, uncertainty and the
   permitted next step. Acknowledgement, hiding a banner or native dismissal
   does not resolve the underlying incident.
3. **Native notice:** route through the existing eligible unelevated observer
   when available and permitted. Record attempted, refused, suppressed,
   unavailable or uncertain delivery separately. Every incident receives this
   disposition; lower importance is not a silent eligibility exclusion.

Use one underlying incident identity with current scope/generation. Deduplicate
repetition and bound reminders, queued work, instance/session coordination and
retained history. Do not invent continuity after evidence loss. An uncertain
native submission cannot be repeated solely because visibility is unknown.
First occurrence, material change and recovery are incident transitions;
submission, OS acceptance, display, dismissal and click are delivery transitions.

User notification mute and Windows/organization suppression affect presentation,
not required logging, current GUI visibility or recovery/cleanup. No permission
bypass is allowed. A closed window with a live eligible tray observer can use
that observer; when all per-user observers are absent, immediate notice is not
promised. The next observer reconciles current/retained state and bounded pending
presentation instead of replaying every historical event. No UI-before-login
promise or new observer service follows.

Power loss, process death, unavailable Windows channels or full storage can
prevent immediate emission. The first surviving or restarted qualified owner
records what it actually observes, including incomplete prior shutdown, lost
observation or unknown outcome. It must not invent an exact outage cause or a
last-gasp record. The next GUI shows the retained or reconstructed incident and
any missing-history uncertainty; an offline interval alone is not proof of a
power failure or attack.

W11-W08 freezes bounded loss/fallback/counter behavior for unavailable sinks.
Use only admitted sinks and safe fields; repeated reporting failure must not
recursively fill logs, block necessary cleanup or trigger a restart storm.
Active-state reconstruction and bounded diagnostic retention have explicit
owners and compatibility rules. Diagnostic history is not mandatory authority
state, a replacement clock journal or a new unbounded incident database.

Native text must be safe on a lock screen: stable public-safe summaries, no
secrets, raw payloads, raw error chains or sensitive paths. Clicking a notice
opens a fixed current Status/Diagnostics context after currentness checks.
It performs no Apply, Retry, Start, Stop, repair or clock write. Stale notices
show the current resolved/superseded state; old cleanup cannot remove a
successor's current notice. Existing localization/accessibility owners remain.

### 2.1 Shared reporting contract intake — 4 December 2026

This source-backed intake fixes the common observation/reporting obligations
before emitter integration. Production descriptors, an authoritative incident/
currentness supplier and complete finite allocations remain prerequisites.
The row labels below are existing work references, with no runtime event-ID or
wire-version allocation.

The [diagnostics owner](../../crates/windows-platform/src/diagnostics.rs) has ten
required laboratory service events in portable representation version 2. Its
Engine/Broker roles, event/cause ranges and Info/Info or Error/High classifications
retain their meanings. Each required/optional memory route has at most 16 pending
and 16 recent 128-byte records. Admission allows four credits per event ID per
checked one-second window, ten first-ID reservations and 22 shared repeat credits;
it charges before enqueue, records bounded loss and never refunds refused work.
A rate-clock fault stops refill. `Router::finish` seals once and pumps at most
16 entries per route. These bounds establish no durable/native delivery or
product incident population, restart retention, reminder or coordination budget.

Before connecting a producer, its decision/reporting owners select the stable
descriptor/version, actual component/instance, safe typed cause and observed
outcome, code-owned level/importance, incident scope/generation, currentness and
invalidation, permitted public-safe fields, required-record disposition, GUI
condition/remedy, native eligibility/disposition and recovery evidence.
Unavailable metadata stays explicit. Passive decoded claims, remote severity
and diagnostic text cannot select active meanings.

| Existing row and decision owner | Actual fact and required reporting join | Useful/refused neighboring observation |
| --- | --- | --- |
| ER-W01 / W11-W08, lifecycle/status, IPC/UI, W11-W09 and ST-W07 | One checked scope joins occurrence, material update and authoritative recovery/disposition. Required recording, current GUI state and native delivery have separate outcomes; preserve first cause and observation/history loss. | Healthy expected operation creates no emergency. Direct/transformed/stale/foreign input cannot choose severity, currency or recovery; acknowledgement/dismissal changes no incident authority. |
| ER-W02 / S3.3, Broker, mandatory state and ST-W03 | The [journal owner](../../crates/windows-platform/src/clock_journal.rs) supplies typed results **and** `JournalStatus::fence`. `recover` can return `Ok` with a fence; `Execution::Replayed` describes historical settlement, not current clock state. | Healthy durable completion/exact replay neither invents failure nor repeats an effect. Fenced recovery refuses fresh effects; exact terminal replay remains available. Uncertain reservation precedes any effect; uncertain effect cannot claim no effect; uncertain outcome cannot claim durable acknowledgement. Reporting never clears a fence or refunds charge. |
| ER-W03 / S3.3, S4 and Windows clock/runtime | Report actual owned active-rate cleanup/readback/settlement or explicit residual uncertainty. The current one-shot journal implements no active slew or native cleanup. Necessary cleanup retains current-owner rules despite sink/UI failure. | Qualified useful cleanup versus crash, hang, suspend or repeated interruption. Cancellation, SCM delay and powered-off duration cannot prove delivered correction or release custody. |
| ER-W04 / W11-W05/W10, lifecycle/helper, package/security and W11-W08 | A qualified surviving lifecycle observer supplies established startup/load/compatibility refusal and known W32Time/recovery state. Failed normal IPC means unavailable observation; a fixture-local startup record supplies no independent production observer. | Healthy compatible start/handover versus missing/incompatible required content or failed helper/successor. Useful recovery needs neither failed-service IPC, GUI/login nor notice acknowledgement, including after a second cut. |
| ER-W05 / S2.3, Engine/ST, CRYPTO-04/OPEN-8, TA/RGT-C01 and Broker | Separate optional snapshot refusal, absent network/evidence, required strict-authentication failure, qualified coarse recovery and justified approximate time/precision pending. The actual decision owner classifies the emergency; an isolated fault with healthy alternatives is not automatically one. | Useful restored/fresh strict NTS versus stale age/cookies/grants or unusable trust. TLS-date error, NTSN and timeout alone authorize no correction; later NTS failure neither repeats a coarse step nor weakens quorum/trust. |
| ER-W06 / DATA/Q-S, runtime/scheduler, storage and W11-W08 | Report material local storage/resource/retry degradation, ambiguous commit/seal/retirement and explicit population/data gaps independently of acquisition health. Recording loss has its own bounded disposition; optional Q gains no clock authority. | Valid acquisition continues beside Q saturation or uncertain commit. No double count, invented remote failure, renewed retry burst, reset deadline or lost mandatory obligation. |
| Startup before normal snapshot / surviving lifecycle and W11-W08 | An admitted surviving owner reports the failure actually observed. Without that observation, report unavailability/uncertainty without impersonating the failed process. | Established refusal versus healthy startup and missing/stale observation; no invented crash, damage, attack, exact power-loss cause or synthetic Running state. |
| Required sink failure / W11-W08 and ST-W07 | Separate queue admission, consumer attempt/result, retained-history loss and native delivery. Use bounded counters/first cause and admitted fallback sinks. Reporting failure cannot recursively enqueue itself. | Useful required record with optional verbosity Off beside full/unavailable/rejecting sink; no cleanup blockage, unsafe path write, false delivery count or reporting/restart storm. |
| Observer loss or native refusal/uncertainty / W11-W09, IPC/UI and lifecycle | Keep unresolved GUI state or explicit stale/unavailable observation. Separate known mute/Windows refusal, absent observer, never-attempted preparation failure, OS acceptance and uncertain submission. Next observer performs bounded current-state reconciliation. | Live tray/closed window versus no observer; allowed versus blocked/unknown setting; fresh recovery versus historical success. Consume an actual native attempt before invocation. Unknown visibility grants no replay; old activation/cleanup cannot affect a successor or invoke service/clock work. |

The [current UI status](../../crates/nevrotick-ui/src/status_ui.rs) receives
`FixtureStatusPort`. `Observation::Current/Stale/Unknown` has no production
issuer/expiry mechanism; `StatusReport` checks consistency, not authenticity.
`FixtureNotice` IDs and the
[sample delivery-session](../../crates/nevrotick-ui/src/notifications_ui/native_delivery.rs)
nonce supply no persistent incident generation. `PreparedTestNotice` must keep
refusing real incidents with `LiveIncidentOwnerRequired`. The
[Windows sample adapter](../../crates/nevrotick-ui/src/native_notifications_windows.rs)
owns one retained toast, queued activation and pending wake. Checked notice text
retains its 128/512/64 UTF-16 limits. These transport bounds select no product
incident count, action lifetime, reminder or catch-up allowance.

**Admission frontier:** W11-W08/decision owners still owe product descriptors,
positive component/instance/generation issuers, safe fields and sink/retention
allocations. The secured status owner owes incident identity/currentness,
invalidation, reconstruction/compatibility and surviving startup observation.
W11-W09/IPC/UI owe user/session/package admission, cross-instance coordination,
finite presentation/catch-up budgets and owned history retirement. Laboratory
roles, sample IDs, the broker-available flag, queue sizes and logs supply none
of that authority. Preserve unknown/stale state until its actual issuer exists.
Join a real producer through this contract before claiming live reporting.

The intake has a 20-minute source/reconciliation allowance, two read-only
300-second specialist allocations and a 180-second independent review. It edits
this plan and the existing backlog only, preserving staged publication, Core
order, native/fuzz/storage holds and metric gates. No test, build, Windows,
account, sink or policy mutation belongs to this source intake.

### 2.2 ER-W01 producer and disposition map — 7 December 2026

The following map fixes the *semantic join* required of each existing owner. It
does not allocate a product event or grant a new reporting or recovery authority.
For **each emergency family**, the stable product event ID/version, code-owned technical level
and operational importance, exact component/instance and incident-generation
issuer, public-field schema, recording route/retention/loss budget, and native
eligibility/coalescing policy are **OPEN**. W11-W08 and the named decision owner
must select and check those values before connecting an emitter. The laboratory
diagnostics representation version 2, fixture notice IDs and transport limits
above are not product allocations. A required record below means a bounded
attempt when a qualified owner can observe the fact, including when optional
verbosity is Off; it does not promise a record during power or process loss.
The final row is a delivery disposition of an already recognized incident, not
another incident or emergency solely because a notice was muted, refused,
suppressed or had no observer. A separately observed material reporting failure
may enter the diagnostic-sink or startup/loss family only through that family's
decision owner and checked predicate.

| Emergency family or existing-incident disposition; decision producer | Event/version; incident scope and generation | Candidate safe meaning and required record | Current GUI; native disposition | Evidence required to update or resolve |
| --- | --- | --- | --- | --- |
| ER-W02 mandatory journal uncertainty or fence — S3.3/Broker mandatory-state owner; the [portable journal](../../crates/windows-platform/src/clock_journal.rs) supplies typed status, not a production incident issuer | **OPEN**; operation/mandatory-state owner and generation **OPEN** | Typed reservation/outcome uncertainty and `JournalStatus::fence`, with operation correlation only after a bounded public-safe field is selected; record observed occurrence and material fence change without raw command, payload or path | Show current unresolved authority/effect and permitted next action; native eligibility and delivery disposition **OPEN** under W11-W09 | Durable reconciliation and current authority at the actual owner; `recover(Ok)` or `Execution::Replayed` alone does not clear a fence or prove current clock state |
| ER-W03 active-rate interruption, live stalled Broker or uncertain cleanup — S3.3/S4 Broker and independent lifecycle/Windows clock observer; no production active-slew owner exists yet | **OPEN**; active operation/clock-owner generation **OPEN** | Known owned cleanup/readback/settlement result, externally observed stall or explicit residual uncertainty; record surviving observation without inventing delivered correction or elapsed active time | Show correction/ownership state, observed stall or unavailable observation; native eligibility and delivery disposition **OPEN** | Actual native cancellation, completion and readback under current owner, or a qualified stalled-owner recovery/blocked disposition; SCM delay, cancellation request or sink success alone is insufficient |
| ER-W04 required component, independent recovery invoker or W32Time handover/restoration failure — W11-W05/W10 lifecycle/helper and package decision owner | **OPEN**; required component/service/invoker instance and handover generation **OPEN** | Established startup/load/compatibility refusal, observed surviving-invoker unavailability and known prior-state/restoration status; record through a qualified surviving owner, not failed-service IPC; omit sensitive paths and raw OS errors | Show failed/unavailable component or invoker and known restoration state; native eligibility and delivery disposition **OPEN** | Qualified compatible start or independent invocation and authorized prior-state restoration with observed completion, including after repeated interruption; otherwise an explicit blocked/remedy state |
| ER-W05 unavailable trusted time or failed qualified recovery — S2.3 Engine/ST, CRYPTO-04/OPEN-8, TA/RGT-C01 and Broker decision owners | **OPEN**; source/trust/clock epoch and incident generation **OPEN** | Typed missing/stale/failed strict-authentication or qualified coarse-step outcome and precision uncertainty; record material loss of trusted time without cookies, certificate material or peer payload | Show strict time unavailable or precision pending and a truthful remedy; native eligibility and delivery disposition **OPEN** | Fresh qualified evidence, required source agreement and strict NTS, plus actual Broker acknowledgement where correction occurred; an isolated failed source with healthy alternatives need not become an emergency |
| ER-W06 material Q, optional-storage, resource or retry degradation — DATA/Q-S writer, Engine scheduler or storage decision owner | **OPEN**; affected producer/history/commit generation **OPEN** | Typed local gap, bounded loss or uncertain commit/seal/retirement status; record local degradation without fabricating provider failures or exposing stored rows | Show incomplete local history separately from still-valid acquisition; native eligibility and delivery disposition **OPEN** | Admitted readback, gap/retry reconciliation and lawful retirement by the owning store; continued acquisition alone does not repair retained Q history |
| Failed startup or lost current observation — surviving lifecycle/status owner and W11-W08; no failed component may self-certify its absence | **OPEN**; observed component/observer instance and generation **OPEN** | Record only the established startup refusal, unexpected termination, missing history or lost observation; an IPC disconnect does not identify damage, attack or exact power-loss cause | Show stale/unknown or failed state, never synthetic Running; native eligibility and delivery disposition **OPEN** | A new authenticated current snapshot or qualified surviving-owner reconstruction; reconnect alone supplies no recovery fact |
| Required diagnostic sink failure — W11-W08 diagnostic owner with ST-W07 privacy owner | **OPEN**; affected sink/route and incident generation **OPEN** | Bounded first cause, attempted/admitted/delivered distinction and loss count on an admitted fallback, if one remains; no recursive failure event or sensitive path | Preserve underlying current incident and disclose known reporting loss where relevant; native eligibility and delivery disposition **OPEN** | Observed sink restoration and retained-history accounting; necessary clock/service cleanup must not wait for it |
| Cross-cutting native delivery/observer disposition for an existing incident — W11-W09 per-user UI/tray owner with secured status/IPC owner | Reuse the underlying incident identity; observer/session generation **OPEN**; no new emergency allocation for routine delivery outcomes | Separate never attempted, attempted, OS accepted, refused, suppressed and uncertain submission from incident outcome; account for only established delivery facts within the selected bounds | Current GUI reconciles on the next admitted observer; native route/disposition **OPEN**, with no visibility or read receipt inferred from OS acceptance | Authoritative incident recovery or explicit current disposition; muting, dismissal, activation and old-notice cleanup cannot resolve it or affect a successor |

Each selected emergency row must also distinguish occurrence, material update and
recovery/disposition, and retain an explicit unknown or unavailable observation.
W11-W08 joins the checked descriptor to required diagnostics and the secured
current-state issuer; W11-W09 joins that state to a separately observed native
attempt. Until those issuers, finite allocations and positive consumer controls
exist, this map is **source preparation only**. It closes no ER-W01 product or
native exit and does not reorder development §7.

### 2.3 Rehearse recovery before connecting the Windows adapter

For ER-W01–04, adapt the separation in
[Rustyfiles' shell recovery model](https://github.com/gelenmedya/rustyfiles/blob/81aad73861cab034bd60a7909320a1687907e183/crates/rf-shellguard/src/machine.rs#L1-L28)
and its [clock discontinuity tests](https://github.com/gelenmedya/rustyfiles/blob/81aad73861cab034bd60a7909320a1687907e183/crates/rf-shellguard/src/machine_tests.rs#L709-L772).
Keep the decision at the existing owner. Given prior state, a typed observation
and the owner's time evidence, compute the next state and any permitted action
without doing I/O. Feed the executor's actual result back as a separate event.
An action request cannot clear an incident. The executor rechecks current
authority and time immediately before acting.

Exercise the same bounded sequence with a timely reply, a late reply from a
replaced instance and no reply. Move wall time both ways independently of
elapsed time and include suspend/resume. Check the decision, actual effect
count, remaining budget and current GUI state separately. A stale completion
cannot settle a successor's work. A restart cannot grant a fresh allowance.
Use barriers and controlled clocks in fixtures. Production time stays with
the owner.

For a stalled or lost component, the surviving observer distinguishes
loss of contact from confirmed exit. Test a late completion after cancellation
and a confirmed exit followed by authorized recovery. Keep capacity and
ownership until completion or qualified recovery. Reuse the existing
service, Broker and lifecycle roles without adding a watchdog process.

## 3. Work packets in existing owners

These priorities are dependency gates for the affected capability, not a change
to [development §7](development-plan.md#7-next-executable-task-for-a-development-agent).
Relative complexity expresses integration scope, not a delivery-time estimate.

### ER-W01 — Freeze and join the universal reporting contract

**Owners:** W11-W08, W11-W09/P5, actual decision owners, IPC/UI and ST-W07;
CHECK-12/14/17/21/22/25/27. **Status:** existing primitives/sample transport;
real incident chain incomplete. **Complexity:** medium across existing consumers.

First freeze one shared event-to-incident/disposition table for every ER-W row,
including lower-band emergencies, startup failure and unknown observation.
Define finite bounds, retention/reconstruction, currentness, observer coordination
and per-sink/native delivery states before implementation. Reuse existing
diagnostics and secured snapshots; introduce no parallel authority or event bus.
The startup-failure observer must work without assuming the failed service can
publish a normal snapshot. Disconnection alone supplies unavailable observation.

**Exit:** a reached producer emits the correct required record and current GUI
incident, with an inspectable native disposition, beside a healthy/recovered
neighbor. Direct callers and transformed/stale inputs cannot bypass validation,
severity, scope or generation. Native presentation remains a separate exit.
Preserve [W11-W09's source boundary](../../tasks/windows11-integration.md#w11-w09-add-truthful-native-notifications-at-the-deferred-ui-stage).

### ER-W02 — Complete useful mandatory journal recovery

**Owners:** S3.3/Broker, mandatory-state/lifecycle and ST-W03; ER-C01,
CHECK-9/10/12/13/15/25/27. **Status:** one-shot owner implemented; production
reconciliation/retirement/storage remain open. **Complexity:** medium to high.

Complete [§12.1.4](../windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery)
at the existing state owner: current custody/authority, durable transitions,
finite capacity and permitted history retirement. The current trailing-reservation
fence is deliberate; do not clear it through a reset, wall-clock inference or
missing acknowledgement. Unknown effects remain charged.

The [4 December source child](../../tasks/development-backlog.md#same-owner-known-outcome-persistence-retry--4-december-2026)
now provides a bounded same-owner persistence retry after conclusive outcome
`NoWrite`. Selected source/compiler/metric gates pass after the recorded
guard-specific correction. It repeats no effect, refunds no charge and recreates
no knowledge after restart. General unknown-effect reconciliation, retirement,
production authority/storage and native acceptance remain open.

The [unattempted reservation child](../../tasks/development-backlog.md#same-owner-unattempted-reservation-readback--11-december-2026)
covers an earlier cutpoint. A live owner can settle a proven unattempted operation
after fresh readback and synchronization of the exact reservation on its original
locked storage. The charge survives and later work still needs current authority.
An unresolved reservation found at restart grants no comparable proof.

The [known outcome confirmation](../../tasks/development-backlog.md#same-owner-uncertain-outcome-confirmation--11-december-2026)
covers a returned uncertain outcome append after a known result. Readback of the
exact existing record and a fresh barrier on the held file can confirm
historical settlement. The owner uses the original charge and slot, with no
additional append or actuator call. Unknown effects remain fenced.

Use [the paired restart cases](../../tasks/development-backlog.md#compare-journal-outcomes-after-restart)
to carry that distinction through required recording and the next admitted
GUI connection. [Rustyfiles' interrupted copy test](https://github.com/gelenmedya/rustyfiles/blob/81aad73861cab034bd60a7909320a1687907e183/crates/rf-win/src/fastcopy.rs#L1525-L1574)
checks the recovered contents after losing progress records. The transferable
lesson is to inspect the real result. A relative clock correction cannot be
resumed like a file copy.

**Exit:** recoverable storage/authority restoration permits useful reconciliation
and a subsequent allowed operation; exact replay never repeats a relative effect.
Repeated interruption, saturation and old identities preserve obligations.
Irrecoverable mandatory authority yields a reported blocked state and specified
authorized remedy, not permissive defaults. Join each outcome to ER-W01.

### ER-W03 — Active-rate crash, hang and power-transition recovery

**Owners:** S3.3/S4, W11 clock/runtime owners; ER-C01, CHECK-10/11/12/15/27.
**Status:** accepted actuator/recovery contract; current one-shot journal does
not implement active slew. **Complexity:** high native integration.

Implement [§10.4](../windows-time-architecture.md#104-crash-semantics-and-residual-error)
with current-owner checks, mode/value readback, native-completion custody,
delivered active-time accounting and durable settlement. Distinguish refusing
new authority from necessary handling of an already-reserved active correction.
Storage failure cannot silently erase that obligation; a hang cannot release
native resources before actual completion.

**Exit:** healthy owned cleanup and useful recovery beside broker/engine death,
stalled work, repeated restart and mandatory I/O failure. A successor or ambiguous
owner receives no blind global reset. Observe trajectory and cleanup before
external restoration. Report residual-rate/cleanup uncertainty; SCM delay is not
an actuator lease and powered-off time is not delivered slew exposure.

### ER-W04 — W32Time, component startup and package repair

**Owners:** W11-W05/W11-W10, lifecycle/helper, package/security and W11-W08;
ER-C05, CHECK-1/2/5/12/13/15/16/18/23/27. **Status:** accepted joint feasibility
direction; complete product/invoker qualification open. **Complexity:** high.

Complete the existing [handover and surviving-recovery profile](../../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026).
Before takeover, admit required files/dependencies, versions, effective protections
and compatible recovery; preserve the actual prior W32Time state. Required
component/load/compatibility refusal blocks normal admission without weaker retry.
Qualify code, mandatory data, authority and actual independent invocation together.

**Exit:** failed helper/successor startup after verified Disabled/Stopped W32Time
recovers without normal services/IPC, GUI or login, including a second cut.
Exercise missing/damaged required content, incompatible state and queued restart
during maintenance. Repair preserves configuration, consumed authority and
uncertainty. Respect later GPO/admin/successor ownership; retain recovery until
durable settlement. Reporting alone neither authorizes nor establishes recovery;
separately requested lifecycle actions retain their existing helper/approval path.

### ER-W05 — Cold start and protected NTS recovery

**Owners:** S2.3/Engine/ST/CRYPTO-04/OPEN-8, TA/RGT-C01 and Broker; ER-C02/03,
CHECK-8/9/11/14/15/25/27. **Status:** selected contracts; joined production
restoration/authority evidence open. **Complexity:** medium to high.

Preserve original association age, strict current trust/context, fresh request
identity and crash-safe cookie-use accounting. No old grant/pending request or
possibly consumed cookie becomes reusable. Unknown original age requires
permitted fresh strict establishment. Keep mandatory restrictions separate from
optional cache loss and shared scheduler hints.

**Exit:** independently admitted network/discovery return gives eligible strict
NTS progress or the separately qualified Roughtime route. Timeout, TLS date error
or NTSN alone proves no material clock error. Coarse effects require complete
evidence and current authority. Later NTS failure retains justified approximate
time with aged uncertainty/precision pending, without repeated coarse steps,
weaker trust or reduced quorum. Each branch has its accurate reporting disposition.

### ER-W06 — Optional Q, resource and retry failures

**Owners:** DATA/Q-S, Engine runtime/scheduler, storage and W11-W08; ER-C04,
Q-P02/04/05, Q-S04/08/09, CHECK-14/15/21/27. **Status:** scoped fixtures and
contracts; joined production/native behavior open. **Complexity:** medium.

Complete-family Q accounting includes retained failures and recovery overlap.
Use the existing serialized blocking owner, bounded queue/work and actual native
completion; optional-store failure preserves independently valid acquisition and
mandatory obligations. Process-fatal failure instead uses existing service recovery.
Complete [production retry continuity](../../tasks/engine-transport-pilot.md#production-retry-continuity-closure--26-november-2026)
without another scheduler, cadence or invented interval.

**Exit:** saturation, ambiguous commit and interrupted seal/retirement preserve
batch/population identities, explicit gaps and useful supported recovery. Local
telemetry loss does not fabricate remote-provider failure. Transient failures
have a finite policy-eligible reprobe; persistent restrictions need their reviewed
remedy. Restart cannot renew bursts or restore process-local deadlines. Reporting
loss/degradation remains visible without unbounded copying, reset or retry loops.

## 4. Joined qualification and completion

Before execution, each owner freezes exact candidate/profile, producer and
consumer, cut points, independent expected facts, finite total cases/time/retries/
resources, cleanup and restoration responsibility in its existing task. Reuse
valid evidence by scope; add missing combinations rather than a Cartesian campaign.
All rows below are planned controls, not current results.

| Control and environment | Independent required observation |
| --- | --- |
| Healthy operation and authoritative recovery; portable then reached consumer | No invented emergency; occurrence/update/recovery preserve one incident's meaning. Recovery clears current failure only on evidence, separately from notice retirement. |
| Each emergency band with optional verbosity lowered; portable routing | Required log attempt and persistent current GUI remain; native disposition exists for every incident, including below Critical/High. Level and importance remain distinct. |
| Window closed, eligible tray alive; admitted Windows user/session | Actual native request/presentation and current-status navigation work through that observer; no elevated or service-hosted UI. |
| All observers absent, then next launch; installed lifecycle | No immediate-notice claim. Reconcile retained/current incident and uncertainty with bounded catch-up; no repeated old-event flood or false resolution. |
| User mute, denied notifications, OS DND/organization suppression | Accurate native suppressed/refused/unavailable disposition; logs/current GUI and cleanup unaffected. No permission or suppression bypass. |
| Full/unavailable log sink and secondary reporting failure | Bounded admitted fallback/loss counters, no recursive log storm or unsafe path write, necessary cleanup continues; later reporting distinguishes observed loss from invented past records. |
| Unexpected service failure before normal snapshot, repeat restart | Qualified external/restart observer reports observed unavailability/failure and unknown cause honestly; no synthetic synchronized state, renewed allowance or notification storm. |
| Active correction plus mandatory I/O failure and second interruption | ER-C01's charged uncertainty/current ownership and useful recovery, with actual effect and reporting observed before fixture cleanup. |
| Failed helper/successor, component refusal and queued maintenance restart | ER-C05's independent invocation and single current controller; prior W32Time state restored only when still authorized; explicit blocked/remedy status otherwise. |
| Cold wrong RTC/network return and old cookie checkpoint | ER-C02/03's strict useful recovery and refusal neighbors; reporting separates network absence, evidence shortage, mandatory blockage and precision pending. |
| Q saturation/interrupted handoff with healthy sources | ER-C04's independent ledger, explicit local gaps and continued admitted acquisition; diagnostics do not invent provider dishonesty. |
| Stale notice after recovery or observer replacement | Click shows current state only. Old callbacks/removal preserve successor/unrelated notices; dismissal cannot hide a live GUI incident or authorize an effect. |

Portable checks establish source transitions only. File-backed process interruption
does not prove hardware power-loss durability; cross-builds/API acceptance do not
prove actual Windows notification display, no-login recovery or installed identity.
Native clock/service faults require the existing owned disposable environment and
external restoration. Qualify actual accessibility and owned resource cleanup at
the existing P5/native gates. Keep security, metric and release requirements intact.

Primary Windows references, reviewed 3 December 2026:
[notification blocking state](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.setting)
and [notification UX and history guidance](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance).
These document platform controls and presentation behavior; they do not prove
NevroTick's adapter, installed activation or actual user-visible delivery.

## 5. Next action and handoff

The §2.2 ER-W01 map now fixes the existing families' semantic producer,
reporting and recovery joins. The next emergency-specific source preparation is
selection of checked product descriptors, actual instance/generation issuers and
finite recording/observer allocations by W11-W08 and each decision owner, followed
by each reached consumer's bounded implementation. Unavailable native
provisioner/invoker capability blocks
its dependent takeover/live-apply claim; record the precise gap and next
discriminating observation. Stop a feasibility pass at its admitted budget or
unsupported required operation; reenter only with changed evidence or method.

Follow the [S3.3 candidate admission record](../../tasks/development-backlog.md#same-owner-uncertain-outcome-confirmation--11-december-2026)
and [closed journal metric policy](../../policy/service-journal-analysis.json).
Parent/worker accounting already exists. Recheck compiler and metric admission
for the actual candidate. Keep the 114-descriptor campaign with its original
candidate. Development §7, Windows, fuzz, storage and UI holds
and the post-V1 formal deferral remain in force.

For each ER-W item, the original task records contract/source status, reached
producer and consumers, reused evidence, actual environment/cut points, useful
and refused results, reporting/delivery outcome, remaining gaps and next action.
Keep planning complete, source implemented, portable observed, native observed
and release qualified as separate fields. Refusal-only fixtures cannot close
useful recovery; rendered mockups cannot close production incident delivery.
