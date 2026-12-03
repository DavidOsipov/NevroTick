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

The next emergency-specific source preparation is ER-W01's catalogue/incident/
disposition contract in existing owners, followed by each reached consumer's
bounded implementation. Unavailable native provisioner/invoker capability blocks
its dependent takeover/live-apply claim; record the precise gap and next
discriminating observation. Stop a feasibility pass at its admitted budget or
unsupported required operation; reenter only with changed evidence or method.

Preserve the latest [S3.3 continuation](../../tasks/development-backlog.md#pr41-follow-up-verification-checkpoint--3-december-2026):
exact journal parent/worker accounting in the existing fixture metric reader
precedes journal subject/campaign selection. This plan neither reorders that
child or Core/Engine work nor lifts Windows, fuzz, storage or UI holds. Formal
work retains the post-V1 deferral. No numeric profile or dependency is selected.

For each ER-W item, the original task records contract/source status, reached
producer and consumers, reused evidence, actual environment/cut points, useful
and refused results, reporting/delivery outcome, remaining gaps and next action.
Keep planning complete, source implemented, portable observed, native observed
and release qualified as separate fields. Refusal-only fixtures cannot close
useful recovery; rendered mockups cannot close production incident delivery.
