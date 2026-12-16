# Slint GUI handoff for the next AI

**Emergency reporting — 3 December 2026:** the owner requires every detected
emergency to be logged and reported through current GUI status and/or permitted
local Windows notifications. The [emergency handoff](#emergency-reporting-and-component-failure-handoff--3-december-2026)
imports the [joined plan](../docs/plans/emergency-handling.md) into existing
S0.5/P5 and W11-W08/W09 owners. Planned native emergency alerts are explicit work;
unrelated rich/update-toast deferral remains. Current source is not an integrated
emergency presenter, and this requirement lifts no D1–D3/native hold or current
Core/Engine priority.

**2 December 2026 owner amendment — operative V1 scope.** Ordinary NTS requires `W >= 2` and `A >= max(q, floor(W/2)+1)` over the complete fresh admitted pre-disagreement operator population. Apply requires `W >= 2`, `q <= W` and existing independent guards. Default q=3 allows unanimous 3/3. Saved q never auto-decreases. Preserve current trust, unique interval agreement, physical enclosure, broker authority and no ordinary single-source fallback; do not remove dissenters. Actual Apply/live consumers are S0.5/D2 work. Include equality-positive, insufficient-W and stale-revision refusal cases.

See [OD-23](../docs/nevrotick-owner-decisions.md), [architecture](../docs/windows-time-architecture.md) and [bounded V1 campaign](server-catalogue-and-statistics.md#v1-source-selection-storage-and-lifecycle-qualification--2-december-2026). Earlier dated receipts remain historical; no execution, completed qualification or hold release is implied.

Prepared 6 November 2026. English working notes; keep product copy readable.
This is a continuation guide, not a second implementation plan. The
[S0.5 task](s0.5-ui-comparison.md) owns candidate history and evidence.
Remote review: [PR10](https://github.com/DavidOsipov/NevroTick/pull/10).

**Current scheduling — 13 December 2026.** Use
[development §7](../docs/plans/development-plan.md#current-v1-continuation)
for the S2.1/S2.2 clock revision, withdrawal and Core admission work.
Physical-reference qualification is [HELD/BLOCKED](windows11-integration.md#v1-reference-routing-and-documentation-reconciliation--27-november-2026),
with no recurring hardware inventory or procurement on resumption. Independent
GUI source work continues under its own prerequisites; live backend, D1–D3,
native and security/metric gates remain. [V1 NTP/NTS/Roughtime scope](../docs/nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
adds no GPS/PPS/refclock runtime or UI requirement.

**Advanced NTS quorum — 29 November 2026:** the
[new policy handoff](#advanced-nts-quorum-handoff--29-november-2026) records default
three, an Advanced editor and `W >= 2`, `q <= W` against current working NTS groups.
The HTML reference is an offline simulation; native Slint and production Apply
remain future S0.5/D2 work under the existing task order and holds.

**Recovery cadence — 29 November 2026:** the
[accepted recovery handoff](#recovery-cadence-and-diagnostics-handoff--29-november-2026)
uses the existing GUI synchronization-period policy for recovery rounds. There
is no separate five-minute retry default. This is a documentation/acceptance
update; HTML scheduler behavior, native Slint and production integration remain open.

**Brokered coarse recovery — 29 November 2026:** the
[current recovery presentation handoff](#brokered-coarse-recovery-handoff--29-november-2026)
imports the selected Roughtime → broker coarse correction → strict NTS flow.
Approximate-time restoration and precise NTS synchronization are distinct states;
existing HTML/Slint fixtures and their receipts do not implement this amendment.

**Exploit-hardening closure — 28 November 2026:** the [bounded desktop queue](#exploit-hardening-closure--28-november-2026)
imports the source audit at `a95da288d07cb4fc1bf0ff925ec7f453eaa2d70b`.
Current startup controls, complete role qualification and final installed
activation remain separate; historical receipts retain their exact scope.

The [9 November imported-findings repair](codeql-cloud-handoff.md#imported-full-repository-findings--9-november-2026)
adds process-owned AccessKit subclass custody and standalone actual-module facade
controls. Reuse that exact source/evidence chain; this memory-safety correction
does not activate D1–D3 or establish native USER32/UIPI/UIA, resource-retirement,
critical-file metric or release qualification.

## Read first

Read the current checkout's `AGENTS.md` and [documentation guide](../docs/README.md),
then [S0.5's active goal](s0.5-ui-comparison.md#active-goal--finish-the-complete-slint-gui),
[current text identity and approval routing](#current-text-identity-and-approval-routing--28-november-2026)
and the [current hardening handoff](#exploit-hardening-closure--28-november-2026).
The [native/text2 cohort](s0.5-ui-comparison.md#current-nativetext2-integration--gui30-and-later)
and [6 November hardening review](s0.5-ui-comparison.md#planned-hardening-gui-readiness-review--6-november-2026)
retain their historical evidence and the assignments reconciled there.
Consult the [v0.4 reference](../docs/nevrotick-design-v0.4/README.md),
[GUI source guide](../crates/nevrotick-ui/ui/README.md),
[input audit](../docs/nevrotick-gui-input-admission-audit.md),
[native residuals](../docs/nevrotick-gui-native-input-residuals.md) and
[text development guide](../docs/nevrotick-gui-text-development.md).
Historical checkpoints retain their original failures, scope and holds.

For the current calendar dependency, follow the OD-13 decision and the
build evidence. The desktop Slint Core derivative uses `time 0.3.55`.
Keep the default DatePicker grammar and bounded Gregorian representation
when updating the patch. Native Windows local-date checks still own
midnight, timezone changes and daylight-saving behavior.
[OD-13 calendar decision](../docs/nevrotick-owner-decisions.md#slint-calendar-dependency--24-november-2026)
[Build evidence](build-optimization.md#replace-chrono-in-the-selected-slint-desktop-graph)

## Service readiness and reconnection

**S0.5 / D2 — 16 December 2026.** At live-backend re-entry compare
[Firezone's greeting](../docs/supporting-reviews/windows-rust-ipc-upstream-lessons.md#firezone-and-gui-readiness)
and the [NymVPN reconnect loop](../docs/supporting-reviews/windows-rust-ipc-upstream-lessons.md#additional-comparisons).
Independently delay SCM startup, connection, the first authenticated current
snapshot and usable time evidence. Show only the state each observation
supports. A responsive service may still be waiting for synchronization.

Change state between snapshot and subscription, then restart the service
with the same numeric revision. Check that the view discards results from
the old instance, reconciles any gap and displays the current snapshot.
Pair a delayed response with a healthy reconnect. Closing the UI must leave
the services running. Preserve [bounded incident catch-up](#emergency-reporting-and-component-failure-handoff--3-december-2026).
These are future cases. UI-M0 remains fixture-only.

At D2 use the [PowerToys reset and ProtonVPN version cases](../docs/supporting-reviews/windows-service-security-and-ipc.md#status-across-reconnect-and-upgrade).
Pause a read, reconnect, deliver a burst and then release the old reply.
Check the actual displayed value, bounded refresh count and event gap.
Compare [a different approving administrator and two sessions of one user](../docs/supporting-reviews/windows-service-security-and-ipc.md#users-sessions-and-approval).
Keep preferences and operation results with the initiating session. Show
uncertainty until the Broker reconciles a lost protected reply. Never replay
the action from the GUI. These controls add no live behavior to UI-M0.

## Emergency reporting and component failure handoff — 3 December 2026

**Accepted owner requirement; implementation and native qualification open.**
[Architecture §12.3.6](../docs/windows-time-architecture.md#1236-emergency-reporting-and-user-notification)
owns the reporting contract; [the emergency plan](../docs/plans/emergency-handling.md)
maps ER-W01–06 to existing diagnostic, recovery and UI owners. Import
[ER-C01–05 with reporting](server-catalogue-and-statistics.md#emergency-reporting-and-recovery-follow-through--3-december-2026)
and [W11 §4.45](windows11-integration.md#445-emergency-component-recovery-and-reporting--3-december-2026)
when those actual consumers are reached. These local references do not add a
second incident authority, task queue, recovery scheduler or resident watcher.

Every detected emergency receives a bounded structured required event and a
current GUI incident/status projection, with a local native notification attempt
through an available permitted UI/tray observer or an explicit policy/availability
disposition. Cover emergencies below the old
Critical/High-only selection as well; freeze the emergency predicate and healthy
neighbors instead of turning every failed request into an alert. The service/
lifecycle owner supplies truth, generations, actual safety impact, recovery state
and the authorized remedy. A failed-to-start service cannot supply its normal
snapshot: use the qualified surviving observer and distinguish unknown/unavailable
observation from established startup refusal or damage. Do not infer a power cut,
malware or clock error from an absent response alone.

Present occurrence, material update and confirmed recovery as distinct states
under one bounded incident identity. Coalesce repetitions with bounded counts/
loss accounting; dismissal, mute and notice expiry do not resolve the condition.
Required recording bypasses optional verbosity and stays separate from native
eligibility. Record unavailable/suppressed, preparation failure, attempted,
accepted, failed and uncertain delivery accurately; OS acceptance proves no
visible/read notice. No recovery-success toast default is selected by this
requirement, but actual recovery must update current GUI state and required logs.

| Existing owner / reached work | Prerequisite and paired useful/refusal exit |
| --- | --- |
| S0.5/P5, W11-W08/W09; ER-W01 portable incident join | Freeze real typed producers/current snapshots, finite incident/queue/cardinality/rate bounds, user/session ownership and required-event/fallback semantics. Demonstrate each admitted emergency reaching current incident/status and a bounded delivery disposition beside expected acquisition, intentional stop and healthy alternatives. Sample-only constructors and HTML incidents remain narrower evidence. |
| GUI status and lifecycle observation; ER-W02/03/04 | Distinguish correction unknown, cleanup pending, service unavailable, component missing/incompatible/protection-blocked and independent recovery unavailable. Pair useful current recovery with live-but-stalled Broker, repeated interruption and successor ownership; presentation never invents completion or authorizes a cleanup/repair. Backend effect evidence remains with S3.3/S4/W11. |
| Engine/TA/Q consumer projections; ER-W05/06 | Show cold-network/trust/evidence refusal, precision pending, rejected restoration and local history gaps as their actual distinct states. Pair valid fresh acquisition and recovered history with lost/corrupt/full optional data; do not blame remote sources or clear mandatory restrictions because telemetry was lost. |
| W11-W09 selected native route | With admitted package/app identity, intended user/session and local-only privacy policy, pair useful GUI-closed/tray-running delivery with permission Off, Windows/organization suppression, Do Not Disturb, preparation/API failure and uncertain completion. Preserve current fixed navigation, owned cleanup, successor notices and actual callback completion. |
| UI/tray observation and reconnect | With all observers absent, promise no new immediate alert. On next admitted launch/reconnect, reconcile current status and the bounded retained incident/loss summary using original identity/age and explicit unknown intervals. Pair useful catch-up with stale/forged/resolved actions, repeated restart and already-attempted uncertain notices; no historical replay storm or false causal attribution. |
| Diagnostics/fallback and shutdown | Pair full/read-only/unavailable logger sinks and native delivery failure with healthy recording/presentation. Required-loss visibility is bounded and redacted; no recursive log storm, unbounded file, safety cleanup wait, mandatory-state reset or lost actual native-work custody is permitted. |

Before retained catch-up is implemented, its existing owner freezes the precise
summary/custody, retention bounds, privacy, interruption semantics and loss status;
no new mandatory store is implicitly selected. A log or toast is not clock or
recovery authority. Notice actions only open the current permitted review/status
route, rechecking user/session, incident generation and current facts; no direct
Apply/Retry/Start/Stop/repair or clock action. Keep lock-screen-safe text, local
mirroring policy and no last-observer guarantee while power is off or every
permitted presentation path is unavailable.

**Exit/evidence:** the owning finite slice observes real producer-to-current-GUI
state and required recording/fallback, then separately qualifies native submission,
display/activation, accessible interaction and owned retirement on the supported
profile. Preserve failed/unknown delivery and unresolved recovery. Source tests,
Windows-target compilation, sample toast and observer API returns supply no
integrated/native pass. Current UI-M0 D1–D3 and native/critical-copy/resource gates
remain; the broader rich-toast deferral cannot exclude this explicitly planned
emergency work. Continue the existing development order.

## Brokered coarse recovery handoff — 29 November 2026

**Accepted direction; new UI behavior remains to be implemented.**
[OD-02 §4.7](../docs/nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026),
[NV-TA-001 §9.6](../docs/plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
and [TA §4.7](time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026)
govern the actual service/broker flow; F-08 and AC-09/11/13/16/17 retain its UI
acceptance owners. Healthy strict and eligible cached NTS remain first. A
materially wrong/unreliable clock with no independently usable NTS may receive
one qualified Roughtime-based coarse correction through the existing broker,
then ordinary strict NTS and normal refinement. UI actions and the unprivileged
engine confer no clock authority.

Present the service-owned evidence and observed effect separately: qualified
coarse evidence available; correction pending/refused/unknown; confirmed
approximate time restored; and precise NTS synchronization pending or established
only under its normal admission rules. After a confirmed effect, suitable copy
is **Approximate time restored — precise synchronization pending**. Report the
complete uncertainty, evidence age, retained bootstrap provenance and current
next eligible NTS attempt. Do not label a broker proposal, lost acknowledgement,
successful TLS handshake or coarse correction as precise synchronization.

Continuing NTS outage does not undo a justified coarse effect. Age uncertainty
and withdraw unsupported current-accuracy claims as evidence expires, while
preserving the actual correction outcome. Retry follows the same reconciled
effective GUI period, protocol backoff and explicit pause/postpone rules below.
Retry, reopening the window and service restart cannot repeat the jump, reset
spent authority or revive stale evidence. Show unresolved floor, ownership,
mapping or prior-effect state honestly; the UI never chooses a point from a
Roughtime interval or masks an invalidated mapping.

| Planned S0.5/D2 case | Required consumer and presentation observation |
| --- | --- |
| Healthy strict/eligible cached NTS beside missing Roughtime | Preserve normal NTS operation; do not enter coarse recovery because its optional evidence is absent. |
| Qualified Roughtime, materially wrong clock, authorized coarse effect, then NTS success | Publish the confirmed coarse outcome first; later show precise synchronization only after normal NTS admission/refinement. Retain original coarse evidence/effect provenance. |
| Same justified coarse effect followed by unavailable or refused NTS | Keep approximate time and precision-pending status, aged uncertainty and actual next eligible attempt. No rollback, repeated step or false Tracking; strict certificate errors remain visible. |
| Refused/indeterminate broker outcome, sleep/restart, repeated retry or expired evidence | Reconcile the actual service/broker state before claiming restoration; retain spent budgets, mapping invalidation and distinct unknown outcomes. No new authority comes from the UI or a restart. |

Existing source, translated catalogs, HTML demonstrations, screenshot approvals
and native/portable receipts retain their exact historical scope. Their earlier
provisional-date-only or NTS-before-effect flow needs a separately admitted source
and critical-text update; this document does not retroactively qualify it.
Restore D2 before live status/commands, keep D1/D3 at their existing triggers,
and preserve development §7's source/receiving priority and all execution holds.

## Recovery cadence and diagnostics handoff — 29 November 2026

**Accepted product contract; implementation and qualification open.**
[Architecture §8.6](../docs/windows-time-architecture.md#86-exceptional-recovery-and-synchronization-period-scheduling--29-november-2026),
[time-assurance §6.1](../docs/plans/time-assurance-integration.md#61-exceptional-recovery-and-the-configured-synchronization-period)
and [feature §3.3.3](../docs/windows-time-features.md#333-recovery-cadence-and-controls--29-november-2026)
own the accepted recovery behavior. This handoff imports the UI seam into existing
S0.5/P5 and D2; it creates no parallel scheduler or current native admission.

**Settings → Time check interval** remains the single synchronization-period
control. Automatic uses the service scheduler's effective policy; Custom uses
the admitted whole-minute setting. Recovery rounds use that same effective
period. Do not add a separate recovery-period editor or fixed five-minute
fallback. Display a service-owned next eligible attempt and the limiting reason,
since endpoint backoff, KoD, exclusions and aggregate budgets can require later
attempts. A denied source is not automatically re-enabled at the next period.

The UI owns only its draft and presentation. Schedule from the service's actual
reconciled effective policy, not a last-confirmed value assumed still active
after a lost commit acknowledgement. Draft edits, cancellation and a proven
precommit refusal preserve the effective policy. An indeterminate commit or
activation outcome requires readback; keep saved/effective/unknown states
distinct, without blind Apply, guessed cadence or UI-owned rescheduling.

**Outage control, 29 November 2026:** under architecture §7.2.2, the current-`W`
quorum Apply gate must not become a guard on every Settings operation. With
`W=0` or unknown, an otherwise authorized cadence-only edit, pause/resume or
separately permitted source-maintenance request follows its own current revision
and activation rules. Preserve saved quorum, restrictions and unknown-policy
reconciliation; these controls grant no agreement, new source identity or clock
effect. Pair them with a quorum/combined-source Apply that refuses insufficient
or stale `W`. S0.5/D2 and TA-W04/08 own the actual receiver observations under
AC-07/16/17 and TA-C04/05/16; the HTML prototype supplies no execution evidence.

**Retry now** requests one bounded eligible assessment. **Postpone** is a one-off
deferral and **Pause recovery attempts** lasts until its selected resume condition;
both preserve the configured synchronization period and existing authorization
guards. Retry now, reconnect and wake respect explicit pauses and postponement;
resuming before the selected deadline/condition requires an explicit authorized
request. Coalesce repeated events and create no catch-up burst. **Mute reminders**
controls the user's notifications
only. None resets peer restrictions, fresh-evidence ages, holdover expiry,
correction budgets or pending-operation cleanup/settlement. Use qualified
monotonic/generation deadlines and current service snapshots; a wrong wall clock
or stale observer cannot produce a reassuring countdown.

Present complete time intervals with meaningful uncertainty and separate coarse
date evidence from precise NTS agreement. Roughtime/plain NTP supply no NTS votes;
default three, `W >= 2`, `q <= W` and the majority rule remain. A qualified independent
material contradiction can withhold the proposed exceptional correction under
the canonical policy. An unavailable/broad/stale optional check is a different
state and cannot itself veto independent healthy NTS. Do not offer calendar-field
voting, a trust bypass, or new correction authority through recovery controls.

Use observed-condition copy for insufficient authenticated sources, uncertain
measurements, authenticated disagreement, certificate-validation failure,
coarse-date-only recovery and local discontinuity. A certificate failure,
unfamiliar issuer, installed root or timeout alone does not support an
**Interception detected** label. Keep one incident with updated status/next
action; repeated failed rounds do not generate identical pop-ups.

| Planned case | Required future consumer/UI observation |
| --- | --- |
| Effective Automatic and Custom policies, followed by a failed recovery round | The same effective synchronization policy determines recovery cadence; no fixed five-minute fallback or second period setting. |
| Draft edit/cancel/proven precommit refusal versus an indeterminate commit/activation | The first group leaves policy unchanged; the latter reconciles actual saved/effective state. Stale UI data cannot schedule or blindly reapply a policy. |
| Per-peer backoff, RATE, DENY/RSTR or no currently eligible source | Show the actual next eligible attempt or the required remedy; manual retry and elapsed periods cannot clear restrictions. |
| Postpone, pause, explicit resume/end postponement, mute, network return, sleep/wake and repeated clicks | Separate recovery intent from notification preference. Retry/network return respect pauses and deferrals; early resumption requires an explicit authorized request. Preserve selected expiry/resume conditions, coalesce work and avoid catch-up bursts. |
| Wall-clock jump, stale snapshot or unknown elapsed-time mapping | Use qualified monotonic/generation evidence or show an unknown schedule; do not restart deadlines on navigation or render. |
| Qualified material Roughtime/NTS conflict beside unavailable, stale or broad optional evidence | Only the qualified conflict invokes the exceptional-correction gate; the neighboring cases preserve independent healthy NTS, quorum and provenance. |
| Valid repair still exceeds the candidate anomaly threshold | Do not repeatedly restart it; continue within its existing authority, while evidence ages and cleanup remains active. |
| Repeated source/certificate failures followed by a genuine state change | Coalesced observed-condition messages; no unsupported interception claim, false fresh synchronization or repeated identical notifications. |

The current offline v0.4 reference already exposes Automatic/Custom interval
editing and sample recovery/notification states. Its fixed demonstration timers
do not implement the accepted scheduler or new pause/postpone contract. This
documentation change executes no HTML, Slint, service, protocol, accessibility or
Windows qualification. The next admitted S0.5/D2 slice must trace policy/schedule
snapshots and authorized requests through the real receiving owner, preserve
typed localization/critical-copy approval, and verify the existing acceptance
owners with healthy/refused controls: AC-07 for cadence/configuration,
AC-09/10/11 for bootstrap and exceptional conflict, AC-12/13 for anomaly and
recovery, and AC-16/17 for diagnostics and controls. Existing Core/Engine priority
and D1–D3/native holds remain.

## Advanced NTS quorum handoff — 29 November 2026

### Equality amendment source and Sandbox checkpoint — 2 December 2026

The operative OD-23 amendment is now integrated in the offline model, views and
26-case quorum source roster: `W >= 2`, `q <= W`, with full-population majority,
current evidence/revision guards and saved-policy custody retained. A fresh
bounded independent source review completed; runtime results are recorded below.
This is the HTML simulation, not native Slint Apply or Engine/Core admission.

| Stage / required skills | Action, independent expectation and finite exit | Current evidence / status |
| --- | --- | --- |
| Source / `plan-code-change`, `implement-native-ui`, contract and boundary QA | One 18-minute source pass and eight-minute fresh source review; 3/3 and 2/2 equality accepted, 1/1 and default 2/3 refused, saved setting retained through loss, stale and changed-source Apply refused. | Five source/document files and generated HTML integrated; actual runtime evidence is recorded below. |
| Environment / `manage-windows-sandbox`, `qa-environment-preflight` | Reuse the owner-prepared guest, one coordinator, read-only exact inputs, private guest work and fresh output. Pinned Node 24.23.0 x64 and CPython 3.15.2 + lxml 6.2.1; actual tool smoke must precede project execution. | Official HTTPS package/checksum and extracted-member identities retained; signatures not independently verified. No npm, pip, global installation or Cargo graph change. Guest build 26100, PowerShell 5.1; readiness observed. |
| Execution / `qa-regression-selection`, `qa-positive-paths`, `qa-negative-paths`, `qa-integration-tests` | Five syntax checks, focused quorum roster, dependency-free build, all 20 ordinary Node test files, actual view serialization and assertion-enabled existing Python structural/CSP check. Node `--test-isolation=none --test-concurrency=1` keeps this inspected child-free source in one owned process. One bounded batch; first failure is retained before any causal repair. | Passed as recorded below. Per-child limits 20–120 seconds; direct-child kill/reap on timeout, exact input bookends, 1 MiB per log after completion, 256 MiB serialized-data limit. These are not continuous output quotas or aggregate Windows descendant qualification. |
| Closeout / `qa-independent-review`, `qa-pre-commit` | Inspect raw case names/results, generated bytes, final-script CSP and preserved AVIF bytes; refresh current 186-entry bundle manifest. | Raw/generated/manifest readback completed. Browser/Chromium, native Slint, accessibility, production policy/current population and 90%/95% obligations retain their own scopes and holds. |

The coordinator receipt is `receiving-checkpoint-20261202._01ww8z8`, with
`quorum-admission.json` and the frozen `quorum-inputs/pins.json` (SHA-256
`16cbf9fd1c132e82158ba53401995690cdbb73328a576a80f62f9fd305bfeab7`).
Tools and project execution are confined to the prepared Windows Sandbox;
host C: contains only the existing narrow staging shares. D: is unused.

**Completed batch:** host exit and parsed guest `ExitCode` were zero; independent
guest status is `passed`. Real tool smokes and all five syntax checks passed,
followed by **26/26 focused quorum tests**, build, **258/258 tests across all 20
ordinary files**, and the assertion-enabled structural/CSP check over **1,626
distinct named views**, zero errors. Root reconciled every TAP `ok` name and
count, with zero failures/skips/cancellations/todo. The focused 26 are included
in 258; these are two executions, not 284 unique cases. No failure/retry occurred.

Actual tool observations: Windows x64 Node 24.23.0; CPython 3.15.2 / MSC 1951
x64; lxml 6.2.1, libxml 2.11.9, libxslt 1.1.45; assertions enabled. The driver
cleared guest-process NODE_OPTIONS/NODE_PATH/NODE_V8_COVERAGE and used private
TEMP/TMP. All **12 direct children** exited zero and were reaped; input bookends
and scratch removal passed. Host dispatch took 20.983 seconds, separately from
individual test duration. All 28 output files, 41,703,287 bytes, were retained
and hash-checked before share cleanup. No browser or native Slint was executed.

Raw `quorum-output/`, `quorumcheck-dispatch.json`, admission/staging records and
`quorum-readback.json` remain in the same coordinator receipt; readback SHA-256:
`a4ab17be39a8d0aece17402e182c84b548a2f46f2149321ad738f33f74cc569f`.
Final driver SHA-256:
`7038fd84801afc5d15288326add43e90fcd1270051f7042864bf852d9367614f`;
the fresh driver review preceded only its narrow environment-custody addition.
Generated `index.html`: 21,321 bytes, SHA-256
`3ba00c39cd8c9aaff97ec1c377d13ee2fd080587aec486a153611ba1e83d2a9b`.
Standalone HTML: 940,101 bytes, SHA-256
`f4e3a09bd3736dc6ecdb62271ebdb1bedd8ad6d80305512ddb9d00ba76c03382`.
Root independently recomputed final inline-script CSP and original AVIF inclusion
from the exported bytes. Both HTML files are imported; current bundle manifest
is refreshed separately. Build `sourceCommit` remains a historical design-source
label, not this candidate identity. These observations close the selected
HTML checkpoint; they do not close the production qualifications. Browser,
native Slint/D1–D3, real operator population/currentness, Core/Engine authority,
90%/95%, complete package and release obligations retain their existing owners.

**Accepted product contract; native implementation and qualification open.**
[OD-23](../docs/nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
and [architecture §7.2.2](../docs/windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026)
own the rule. The [feature specification](../docs/windows-time-features.md#332-advanced-nts-agreement--29-november-2026)
places **Minimum agreeing NTS groups** in **Advanced settings**, default `q = 3`.
Admit only whole integers `1..15` under the current 16-source cap.

The current HTML mode label is **Advanced**, previously **Power user**. Existing
native source and historical receipts retain their own labels; native wording
and parity follow this handoff at its admitted integration stage.

`W` is the current fresh admissible authenticated independent operator-group
count among enabled ordinary NTS sources, before disagreement filtering. Aliases,
stale/authentication-failed/disabled sources, plain NTP and Roughtime add no groups.
Both Apply and operation require **`W >= 2`, `q <= W`**; effective agreeing membership is
`max(q, floor(W/2)+1)` with the existing interval/ambiguity rules. Default three
can pass count gates with three unanimous working groups.

The editor owns a draft only. Show the current working-group count and whether
its evidence is current, explain the configured minimum and ordinary two-group boundary and preserve invalid
drafts with a nearby error. Apply is unavailable for unknown/stale counts and
rechecks policy/evidence revisions and the proposed enabled NTS set at the
independent receiver. Newly added or enabled sources supply no working vote
without admitted evidence. Check again at the actual selection/authority
consumer. A later outage preserves saved `q` while status becomes waiting or
separately authorized holdover; no automatic clamp, reset or weaker profile.

Use the [v0.4 offline reference](../docs/nevrotick-design-v0.4/README.md) for its
sample interaction and separately recorded checks. Its simulated Apply grants
no persistence, live service, clock or native evidence. Native source/receiver
integration remains deferred to the existing D2 re-entry: live current snapshots
before status integration, and authorization/revision/result handling before
policy Apply. Reuse the shared checked domain constructor and existing typed
localization owner at that stage; no new runtime state owner is adopted here.

| Planned case | Required future native/consumer observation |
| --- | --- |
| Default `q = 3`, `W = 3` or `W = 4`, three agreeing groups | Current valid draft can be applied; compatible unambiguous evidence can pass selection. |
| `q > W`, `W < 2` or unknown/stale `W` | Apply and dependent new selection are unavailable for the specific cause; no fabricated working count. |
| Zero, negative, fractional, malformed or out-of-range input | Shared typed admission rejects it; the prior saved policy remains. Include `q = 15, W = 16` as the valid upper boundary. |
| Low configured `q` beside a larger population | Majority still controls; `q = 1, W = 4` requires three agreeing groups. |
| Duplicate aliases, disabled/plain/Roughtime or expired groups | No extra working count or votes; independently verify group identities. |
| Source loss, policy revision change or simultaneous disablement between edit and Apply | Receiver re-evaluates the proposed set and evidence; stale UI validation cannot authorize Apply. |
| Loss after a successful Apply, followed by recovery | Keep saved `q`, report waiting/authorized holdover, then reacquire under current count and agreement rules. |
| Cancel, Reset to default, denied/unknown Apply result and direct programmatic call | Draft/canonical/effective states remain distinct; Reset only edits the draft; the real receiver enforces identical constraints and current authority. |

These are planned AC-03/07 and CHECK-2/3/7/8/14/15/22/25 cases, not executed Slint,
Windows, accessibility or production qualification. Historical fixture receipts,
current Core/Engine scheduling and D1–D3/native holds retain their exact scope.

### HTML prototype implementation and verification

**29 November 2026; offline v0.4 scope only.** The prototype now exposes
**Advanced → Settings → NTS quorum**, with default three, strict working-count
validation, separate draft/last-confirmed policy, explicit Apply and default
reset, lower-setting consequences, current counts and Simple-mode summaries.
Source loss, disagreement, unavailable snapshots, pending/denied/stale/unknown
results and explicit policy readback have sample states. Status, source evidence,
tray and notifications share the same admitted working/witness groups. Source
list edits remain previews; quorum Apply does not commit them or invoke a service.

The final standalone `NevroTick-UI-v0.4.html` is **939,957 bytes**, SHA-256
`aecfbb422b4fcfeb08b154660e732ce57a1dc9b297a81c9912d8b05acb5220f0`.
Both HTML entries were rebuilt from `src/`; AVIF bytes and
`IMPORTED-SHA256SUMS.txt` are preserved. The current 186-file checksum manifest
passes. The prototype's [README](../docs/nevrotick-design-v0.4/README.md) and
[inspection route](../docs/nevrotick-design-v0.4/README-RU.md#кворум-nts-в-advanced)
own its local commands and sample controls.

- **Passed:** 254 Node tests, including 22 quorum cases; 1,626 rendered structural
  variants; JavaScript syntax, final-script CSP and standalone dependency checks.
- **Independent source/model review:** repaired draft loss after readback,
  oversized-input reuse, stale working/witness counters and false certainty after
  stale policy/readback. Boundary and neighboring valid cases retain the configured
  setting and truthful status; readback confirms an explicit current value/revision,
  not that a prior request caused it.
- **Unavailable:** live browser geometry, actual keyboard/focus and assistive
  technology checks. Local Chromium is a wrapper with its executable missing;
  cloud browser URL policy rejects the local file. No browser workaround,
  screenshot, Windows, Slint/UIA or production-consumer pass is claimed.

The future native/receiver cases above remain planned. These source and HTML
checks neither enable production Apply nor lift D1–D3 or native execution holds.

## About cancellation candidate — 27 November 2026

The fixture candidate adds distinct Cancel check and Cancel update actions and an
inline cancelled result. It retires the current timer before publication and
requires the current About page, generation and a pre-install phase. A fresh check
is available after cancellation. Installation refuses cancellation. Stale callback
and tick controls include a replacement check and an accepted replacement update.
This remains an in-memory sample; it performs no download or installation.

The candidate adds three update meanings (ordinals 610–612), raising the active
roster to 525 with a matching map ceiling. Schema 2, text contract 4, English
revision 4 and the four-million decoder work bound remain. Compact formatting in
seven argument-free catalog sections gives 3,998,450 calculated JSON work units;
actual Rust JSON/CBOR admission and the new callback controls remain unverified
until the selected UI compiler and test lane runs on this exact candidate.
The v2/v3 fixtures retain the earlier incompatible-version controls. Native UI,
critical-text approval and production updater qualification remain open.

For the revised, independently reviewed candidate, one integrated default-GNU
UI verification attempt starts at 2026-11-26 21:49 UTC and ends by 22:04 UTC.
It selects the admitted isolation, text and source controls, formatting,
compiler, Clippy, UI tests and doctests, including cancellation and the actual
JSON/CBOR consumers. Four build jobs use an owned Windows-volume scratch path;
the Linux disk and memory floors remain active. The earlier six-minute attempt
on the narrower candidate stopped before tests and is not reused as a pass for
this changed source. Native Windows and production updater gates remain open.

The integrated attempt passed its source controls, dependency inventory,
format, compiler, Clippy and Rustdoc, then stopped while building the UI
test binary: rustc/LLVM reported allocation failure and aborted before any
UI tests ran. The sandbox had a 4-GiB per-process address-space limit; host
available-memory observations stayed above 5.51 GB near the failure and do
not establish which allocation boundary caused it. The monitor did not stop
the run, and the owned processes retired. The incomplete receipt is
`%LOCALAPPDATA%/NevroTick/ui-cancel-final-2711.jN9aWjYj/receipt.json`,
SHA-256 `a9ee59f73264afa08157a5697ad6b86f50fdca3bd276f5cf84e57c254e7d3734`;
its 765-input inventory SHA-256 is
`620a8d64a5f06c2836db6e80318199a7cc066ebdb5a748ea6e7856fc1ae6cdac`.
The callback, Rust JSON/CBOR and doctest results remain unverified for this
candidate; the earlier candidate's completed lanes do not fill that gap.

**Feedback binding repair — 27 November 2026.** The hosted portable run on
signed `acbb85b` reached the actual Rust/Slint consumers. The editor test
read “Copy” for a rejected draft, and the status-replay test read “Automatic”
where it expected “No live connection.” Three new static catalogue slots
shifted all 29 typed feedback positions from 410–438 to 413–441. The
handwritten `AppWindow` bindings now use the generated positions with their
existing fixture fallbacks. A source regression compares the actual property,
index and fallback inventory to the generated map. It failed on the signed
baseline and passed with the correction.
[Hosted Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/45991157687)

The isolated repaired source passed 16 text codegen tests and 85 text coverage
tests. The configured coverage CLI reported 525/525 active IDs and zero errors.
The raw source logs are under
`~/.local/share/nevrotick/ui-feedback-2711.M7GT7tqM/`. The fixed `app.slint`
SHA-256 is `e22e9ef979497bf2a8074dd31c84bb06d48cdc85174ac055f44df3caa661a569`.
The two Rust regressions still require a fresh selected UI libtest build on
the repaired candidate. The existing Sandbox libtest is the P3 service
fixture, and the standard MSVC UI lane produces an application executable.
The hosted UI-M0 portable job is the established runtime route once the
repaired candidate is published. Native observations remain open.

The retained hosted log reports the two UI failures and has no per-case
results for cancellation or the Rust JSON/CBOR controls. It has no UI
doctest result or uploaded artifacts. The ordinary Rust checks remain open
for the repaired candidate.

**Selected Rustdoc recheck.** Use the signed `acbb85b` source plus the two
feedback-binding repair files. Run the established isolated GNU default
verifier's dependency/source controls, Rustdoc and actual UI doctests in a
single service window of up to nine minutes. Keep the stock per-process
address-space, CPU and output limits and use private scratch on the same
Windows volume. This checks the public Rust examples independently of the
libtest build. Cancellation, feedback replay and catalog admission in
the ordinary test binary still require the separate exact-candidate run.

The initial invocation stopped before any sandbox command because its old
vendor directory was absent. The maintained admission checked the exact
588-package baseline vendor at `/mnt/wsl/nevrotick-restart-vendor-2611.vwo8lv_q/vendor`
on reentry. All 19 selected lanes passed in 6 minutes 58.245 seconds, including
Rustdoc and all 17 UI doctests. Readback verified all 768 inputs and both live
repair files, the raw executed cases and scratch and service retirement.
The successor remote `fd62e2c` changes no bound input. The candidate's
canonical input-map SHA-256 is
`57727f3c1f32c2e02904d8c36f04f5d7682cb5ff17948482258b1f297719c791`.

| Retained in `~/.local/share/nevrotick/ui-feedback-doctests.jJsylvFk/` | SHA-256 |
| --- | --- |
| `receipt.json`, missing vendor, no execution | `4a81f9c1e3cfe74752f48ac2b00fdb54b8a7ce74b2648e9bc2703e1fe5552179` |
| `recheck.json`, passing selected lanes | `0660a8181a8bb3ffd63544303a7c371b43d69ac24c14ba9403e785c0cec2b301` |
| `recheck.log` | `b6dd166e79230807373320cb73ed78d49ade2fca63af427c0337e525842f03af` |

## Manual updater contract and acceptance — 25 November 2026

**Status: accepted product/design handoff; bounded Rust/Slint About preview implemented
on 26 November; production updater and native qualification remain open.**
Use the [implementation checkpoint](#implement-the-one-consent-about-simulation--26-november-2026)
for the delivered fixture and its exact evidence.
Use [OD-05 §7.10](../docs/nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026),
[architecture §19.8](../docs/windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater),
the [adopted update assessment](../docs/windows-time-update-assessment.md#12-adopted-direct-msix-updater--25-november-2026)
and [W11 §4.40](windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
for trust, signing, privileged storage/deployment and surviving recovery. This
section owns the UI seam and observable cases within existing S0.5/P5, not a
second updater plan. The [product journey](../docs/windows-time-features.md#manual-update-journey--25-november-2026)
and [critical-copy contract](../docs/plans/ui-localization.md#updater-consent-and-result-copy--25-november-2026)
describe the same one-consent behavior. Earlier proposal text with separate
Check, Download and Install decisions is superseded by David's correction.

### HTML updater prototype — 25 November 2026

David requested the accepted journey in the existing
[v0.4 HTML design reference](../docs/nevrotick-design-v0.4/README.md), starting
from `2454f115d9494b722d90e55b54e88d375fd39825`. This is a separate in-memory
presentation sample within the existing S0.5/P5 handoff. The native source
readback and planned UP-UI acceptance below retain their own scope.

About is shared by Simple, Power user and the existing tray destination.
**Check for updates** simulates checking, then presents the exact eligible
offer with **Update now / Later**. One acceptance closes the offer and
automatically progresses through **Downloading → Verifying → Installing**
to an inline result. There is no separate Download action or routine second
installation confirmation. Later, Escape or unaccepted-offer dismissal grants
no transfer intent. **Review update** reopens the retained offer; **Check again**
starts a fresh sample check. **Cancel check** and **Cancel update** are available
at their respective pre-install stages; installation offers no cancellation.
**Check installation status** reconciles an unknown result without another
installation. **Restart app** is shown only after a known Installed result when
the running version is older; it changes that in-memory running-version sample.
A required Windows restart remains a separate unfinished-maintenance state and
cannot be cleared by restarting the app. The versions
`1.0.0 → 1.1.0`, package facts, trust results and installed outcomes are explicitly
demonstration data. They establish no actual released or installed product.

The Russian reviewer control outside the application selects one of 14 next-sample
outcomes. The default available-update route has contrasting no-update,
offline/metadata/time/policy/management, package-verification refusal, UAC-denial,
unknown-installed-identity, Windows-restart, unknown-outcome and recovery cases.
The two unknown-outcome samples reconcile to a completed installation or confirmed
absence of installation. Target/terms invalidation has model controls, with no
separate reviewer control exposed. The
[reviewer guide](../docs/nevrotick-design-v0.4/README-RU.md#обновление-приложения-из-about)
describes their use. The sample makes no network request, transfers no package,
writes no updater file and invokes no Windows, service, UAC, signing, hashing
or installation operation. Its finite timers drive presentation only.

**Executed checks on the integrated HTML candidate:**

| Check | Observed result |
| --- | --- |
| `node build.cjs` | Pass; standalone HTML is 902673 bytes. |
| `node --check src/model.js`, `node --check src/views.js`, `node --check src/app.js` | All three syntax checks pass. |
| `node --test tests/*.test.cjs` | 232/232 pass: 207 existing tests, 17 updater model tests and eight updater view tests. |
| `tests/render-fixtures.cjs` and `tests/check_structure.py` | 1561 serialized HTML fixtures; zero structural errors, CSP hash matches the final bundled script, zero external standalone dependencies and original AVIF bytes preserved. |
| `sha256sum --check SHA256SUMS.txt` from the bundle directory | All 185 current entries match; the original imported receipt remains unchanged. |

The new updater view tests and structural fixtures cover both modes and all
14 selected outcomes. Source review checked focus transfer to status when
Check starts; actual browser focus placement remains unverified. The independent
review exercised the persisted-`pageshow` handler with controlled Node timers
and a stub DOM, not an actual browser history cache.

**Independent review:** `updater_proto_judge` began with a fresh context
(`fork_turns="none"`) and read the baseline and applicable contracts before the
implementation results. Its own bounded checks passed 28 journeys (14 outcomes
in each mode), 14 decline controls and 22 stale/cancel/renewed-consent controls.
Four cases executed the actual controller with controlled timers and a stub DOM:
automatic completion after one Yes, persisted-page resumption, cancellation
remaining stopped after restoration, and reset-guard pause/resume. These are
controller checks, not rendering or browser-focus evidence. The reviewer also
checked the 134 updater records within the 1561-record structural artifact and
independently bound the generated script/CSP to the final source and original
AVIF bytes. The 232-test full run and 185-entry manifest check above were
coordinator-executed, not additional independent runs.

The review found and verified two narrow corrections: **J-UP-01**, the delivered
HTML footer now identifies its Chromium evidence as historical and discloses
the current browser-verification gap; **J-UP-02**, reset disclosure now includes
updater progress/results and pending or unknown updater samples, without
claiming to reconcile a real installation. Cancelling reset preserved updater
state in the reviewer's Installing and Outcome unknown controls. The final
verdict found no unresolved material issue within the reviewed source, model,
controller, rendered-structure and offline-package scope. The reviewed standalone
SHA-256 is `a449b123fd3072c2c3a229590b6f27c0075c229011fd9923a4f032c16ee91a00`.

**Current browser verification is incomplete:** `/usr/bin/chromium`
points to a missing executable, the official pinned-browser download returned
HTTP 403, and the cloud browser could not reach the local preview before an
explicit URL-policy refusal. No successful browser/visual or native updater
qualification is claimed. The retained 5 November status/notification and tray reports
remain evidence only of their original candidates. They are not a current
updater pass. Documentation/handoff used `plan-code-change` and
`qa-context-checkpoint` to bind this scope to the existing source owners;
`qa-regression-selection` identified About, tray navigation, generated HTML/CSP
and shared dialog/layout consumers for the coordinator's checks.

No Rust/Slint updater, TUF client, signature verifier, protected staging,
surviving maintenance owner or native updater result is added by this HTML
change. UP-UI-01–12 and their actual effect/receiver/native gates below remain
planned. D1–D3, critical-text approval, current product priority and existing
execution holds retain their owners and re-entry conditions.

#### Remaining HTML browser review

**Owner/status:** the existing S0.5/P5 UI and accessibility/QA owners retain this
bounded, open prototype checkpoint. Start from the published HTML source in
[`da8d0e3`](https://github.com/DavidOsipov/NevroTick/commit/da8d0e3b52ecb0dd49dd0564bd81e360b4ff268d)
and the artifact identity above; bind any later changed candidate separately.
Resume when a permitted working browser environment is available. This is not
a new Core prerequisite, native D1–D3 re-entry or production UP-UI completion gate.

Use one bounded browser pass and record browser/version, candidate, entry point,
actual observations and any unavailable case. Inspect these behaviors:

1. Both standalone and multi-file entries, Simple/Power About and tray → About;
   one Update now reaches the sample result without another product confirmation.
2. Real keyboard/focus behavior: Check to status, initial Later focus, Tab/Escape,
   offer dismissal and focus restoration, plus reachable cancel/error/reconcile
   actions. An unaccepted offer starts no simulated download or installation
   progression.
3. All 14 result choices at a desktop width, with representative offer, progress,
   failure and unknown/restart states at a narrow width and enlarged text.
   Required facts/actions remain visible; inspect overflow, labels and status text.
4. Cancel during Check/Download/Verify, navigation and mode changes during work,
   retained-offer reopening, and cancel-versus-confirm reset during Installing
   and Outcome unknown. Late callbacks must not resume cancelled/reset work.
5. Actual persisted-page restoration where supported: current work resumes once,
   cancelled work stays stopped and stale results cannot replace a newer operation.
   A synthetic `pageshow` call alone does not close this browser observation.
6. Both unknown-result reconciliation outcomes, separate installed/running
   versions and the Windows-restart requirement. Observe browser errors and
   unexpected requests; the sample makes no updater network requests, package
   transfer or native effects. Local CSS/JS/AVIF loads in the multi-file preview
   are expected.

Keep unavailable browser observations open. A defect gets
a focused source repair and affected rerun; absent evidence does not justify
repeating unrelated suites or changing browser/host policy. Attach the bounded
result here, preserving the existing source/Node/structure receipt. Neither this
HTML pass nor its current gap qualifies or blocks unrelated native product work.

**Browser availability follow-up — 27 November 2026.** A cached Chromium
executable was found outside PATH at
`~/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome`, SHA-256
`377a9fc07b495c3b8d0ab8ec1fdfd153641759f9756fea34d8dfce4de82f5025`.
An installed Playwright alpha driver names browser revision 1247, so its
compatibility with this binary and both tool trees' admission remain open.
The current standalone SHA-256 matches the published value above; the bundle
manifest's 185 entries also match. Neither a cached executable nor these
source checks establish a working or permitted browser environment. The one
prototype browser pass remains unspent and no browser was launched in this
follow-up. An inert, separately bounded preflight must establish exact tool
identity, offline credential-free isolation and owned process cleanup before
the complete browser review; no package download or host profile is selected.
The inert readiness stage runs `04:13:39Z`–`04:28:39Z` on 27 November 2026,
including preparation, independent review, at most one causal correction and
one bounded blank-page browser attempt. It binds exact browser/driver/runtime
trees, forbids external networking and host credential/profile mounts, retains
first failure and retires its owned scope. Root and scratch must retain the
existing four-GiB filesystem floor and host memory the one-GiB floor; finite
CPU, memory, process, output and wall limits must be admitted before launch.
This preflight executes no prototype and does not consume or pass the separate
one-pass browser review. If its prerequisites or launch fail, stop with an
incomplete result; do not silently retry or relax the boundary.
Source inspection of the installed driver found that it disables Chromium's
back-forward cache by default. The later prototype pass must narrowly account
for that default and observe a genuine persisted back/forward restoration;
a synthetic event or ordinary launch is not that evidence. The first inert
launcher draft failed independent source review: its timeout/failure cleanup
did not establish retirement of all scope descendants, its final tool
bookend occurred only on success, and its namespace/network/identity checks
were not an admission handshake before loading the driver. No browser was
started and those gaps must be resolved before the one inert attempt.
The stage stopped **incomplete** after that review; no browser or prototype
test ran. Its private draft under
`~/.local/share/nevrotick/browser-inert-preflight-20261127-0414/` retains
`driver.cjs` SHA-256 `a6ca440bfc627af189feaaa137aa64cf77e57bb5274f024a564f19ae76972554`,
`supervise.py` SHA-256 `ae455264fc4624dc8bbb4471de685438bb4bf7ee121603544ab5f8c90a59383a`,
and the tool inventory SHA-256
`a2e192fd50102f522763043dec25ac35c17a0e6f31963da5e55019e7a32aa46a`.
The earlier isolated supervisor admits a different fixed Python suite and
resource profile; it cannot be reused as Node/Chromium admission. Re-entry
requires a separately reviewed pinned-process identity gate and exact-scope
watchdog, or an already admitted browser environment, plus fresh tool and
resource checks. Two inventoried library links also lead to unmounted
`/etc/alternatives`; whether Chromium needs those libraries is unknown and the
runtime closure must be checked without broadening host mounts by assumption.
The prototype's one browser pass remains unspent.

**Documentation routing follow-up — 25 November 2026:** based on
`a4a3bb043fdb09126d3659595d3ff8b20cdc8198`, the existing indexes, feature/update
assessment, S0.5/UI-M0/P5 queue and W11 task now distinguish delivered HTML,
open browser review and pending Rust/Slint work. `plan-code-change` preserved the
existing owners/order; `qa-regression-selection` selected documentation and
unchanged-artifact checks rather than rerunning code suites. The coordinator
verified 23 added local links/anchors, all 185 unchanged prototype-manifest
entries and preservation of the upstream W11 receipts before §4.40; no root
`docs/SHA256SUMS.txt` exists. Product/prototype source, skills and AGENTS remain
unchanged. Fresh-context `updater_doc_judge` established expectations before
scout conclusions, reviewed the ten-file delta and independently passed
`git diff --check`. JD-01/JD-02 were corrected: browser decline observes no
simulated progression, and local preview assets are distinguished from forbidden
updater traffic/effects. No unresolved material documentation finding remained;
no code, browser or native qualification was executed by that review.

### Current source and next boundary

**Current disposition — 26 November:** the [implemented About preview](#implement-the-one-consent-about-simulation--26-november-2026)
and its [Rust receiver](../crates/nevrotick-ui/src/slint_host/update_workflow.rs)
provide typed in-memory offer/progress state and Check/Yes/Later callbacks.
Reuse that bounded fixture; its recorded callback checks do not close the full
UP-UI-01–12 matrix. Broader production target/intent and worker/helper contracts,
trust/time/protected storage, live integration, native observations and independent
critical-text approval remain open under the existing phase/trigger owners.

**Historical predecessor readback:** the table and next-slice description below
retain the source state and proposed work at
`59838326655cd8272e0c3ced593e43c44d99d2b8`, before the Rust/Slint implementation.
They are not the current fixture queue; the HTML sample itself added none of
these Rust/Slint paths.

| Existing source | Historical fact and proposed work at that baseline |
| --- | --- |
| [`ui/about.slint`](../crates/nevrotick-ui/ui/about.slint), [`ui/app.slint`](../crates/nevrotick-ui/ui/app.slint) and [`ui/fixture-copy.slint`](../crates/nevrotick-ui/ui/fixture-copy.slint) | About exists in the shared Simple/Power shell and has a fixed repository action. Version status is development/fixture wording; GUI build and text-contract numbers are separate rows. No Check-for-updates callback, live installed-product/version query, updater offer or progress/result consumer exists in this surface. Extend it and the existing tray About destination. |
| [`src/slint_host.rs`](../crates/nevrotick-ui/src/slint_host.rs) and its workflow modules | Rust `BindingState`, `Rc<RefCell<…>>`, bounded models, weak window callbacks and one Slint event loop own fixture state/projections. Add a separately checked update-operation/intent projection at the admitted stage; generated widget values and `host_ready` cannot become updater authority. Existing source-editor “Update preview” callbacks are unrelated to software updates. |
| [`src/main.rs`](../crates/nevrotick-ui/src/main.rs) and [`Cargo.toml`](../crates/nevrotick-ui/Cargo.toml) | The Windows entry calls the Slint host; the UI package is `0.0.0` and described as fixture-only. The UI has no Tokio dependency. Neither the Cargo version nor a running GUI identifies the currently installed complete product. No updater client, privileged updater endpoint or package-apply implementation is supplied by this source review. |
| Existing catalog and [`native_notifications_windows.rs`](../crates/nevrotick-ui/src/native_notifications_windows.rs) | Typed catalog publication and sample notification lifecycle exist. `Package::Current()` guards notification identity; it does not supply an updater's actual installed-product/version reconciliation. The updater still needs code-owned messages, independent critical-content approval and current typed result producers. Sample toast/portable receipts supply no live updater or native delivery pass. |

At that predecessor, the next Rust/Slint source slice was a bounded in-memory operation model and
About fixture using that established ownership, with sample labels and disabled
live/protected effects. Freeze its typed states, exact-target intent, finite
work/text budgets, independent cases and message-contract changes first. Keep
one graph/schema owner. Do not insert a hidden live adapter, actual DNS/download,
UAC or package action into UI-M0. Preserve the normal development queue. The
earlier adoption-documentation stage changed no source or dependency; the later
HTML implementation above changes no Rust/Slint source or dependency.

### One consent, independently checked effects

1. **Check for updates** starts on-demand, ordinary-user metadata retrieval and
   bounded verification. It transfers zero MSIX package bytes, advances no
   machine trust history and grants no installation intent. Offer only a target
   eligible under the admitted preview trust/time/policy contract. Failure or
   uncertain time is a failed/blocked check, not “Up to date.” Initial scope is
   one stable channel and complete packages, without scheduled checking.
2. **Update to {version} now?** shows actual installed identity, exact offered
   version/channel, complete download size, bounded literal notes and material
   consequences. Explain known service interruption, app closure/restart, UAC/OS
   prompts, possible/known OS restart and current metered/roaming/management
   restrictions before **Yes, update now**. Unknown required eligibility is a
   block; unknown unavoidable consequences must be stated, not hidden by a
   reassuring default. **Not now**, Escape or dismissing the unaccepted offer
   authorizes no package transfer or install.
3. One **Yes** creates intent for that operation/target and disclosed terms. It
   automatically drives **Downloading → Verifying → Installing**, subject to
   every independent gate. Do not insert a separate Download button, a routine
   Install-now button or another pre-install confirmation. Mandatory UAC/Windows
   prompts remain possible. At offer time only metadata is verified; full-file
   hash/length, expected package/publisher identity and Windows signatures are
   verified after transfer and again at their trusted admission boundary.
4. The privileged lifecycle receiver independently consumes bounded raw input,
   revalidates current TUF/time/policy/installed state and exact protected package
   bytes, and serializes effects under architecture §19.8. A UI Boolean,
   serialized “verified” target or Yes is neither cryptographic proof nor
   receiver authorization. The GUI supplies no arbitrary path, URL, command,
   installer argument or new clock-broker verb. TUF and Windows MSIX verification
   are the selected trust layers; there is no automatic PGP key generation or
   extra detached-signature user workflow.
5. A different target or changed material consequences, stale/expired intent or
   invalid current authority ends the automatic sequence. Present the refreshed
   admissible offer and obtain a new Yes before a new attempt. Refreshing the
   same still-valid target/terms is not a reason for routine duplicate consent.
   Required policy denial cannot be bypassed by requesting another Yes.

Bind intent to the operation/observer generation, exact target version, channel,
package identity, digest and length, current installed identity, reviewed material
terms and the applicable trust/policy/time/maintenance revisions. Define expiry
and invalidation with the trusted owners before implementation. A changed
installed product in another user session invalidates the stale intent. UI
presentation generations also bind catalog revision and the selected view;
neither controls machine trust. The privileged check repeats current guards at
apply and never installs “whatever is latest” under an earlier Yes.

### Threads, results and actual completion

Keep callbacks short and all Slint components, `Rc` models and mutations on their
owning UI thread. On-demand work receives owned bounded data; network, parsing,
hashing, certificate verification and deployment do not run inside callbacks.
Use the existing reviewed weak-handle/event-loop delivery mechanism, checking
operation/observer generation and current intent again before publication. Bound
queued bytes/results and coalesce replaceable progress. A queued callback is not
an applied result. No new UI/helper Tokio runtime, nested executor or unsafe
`Send`/`Sync` workaround follows from adopting an updater library.

Cancel revokes future publication/effect admission. The native operation owner
keeps buffers, staging, handles, permits and charged resources until actual
completion or durable recovery; dropping a future or closing the window proves
no cancellation. Before maintenance effects, the owner must confirm cancellation
before promising an unchanged installation. During irreversible/committed work,
show truthful pending/unknown status and supported actions, never a misleading
Cancel guarantee. UI shutdown must not orphan maintenance or a late privileged
effect. The qualified surviving lifecycle owner, not an in-memory UI task, owns
reconciliation after UI/helper termination or reboot.

The closed presentation states are **Not checked, Checking, No eligible update,
Available, Downloading, Verifying, Installing, Restart required, Installed,
Failed, Cancelled before effects, Outcome unknown, Reconciling, Recovery required,
Managed externally** with bounded typed reasons. Preserve these distinctions:

- A failed check is not a successful no-update result. Last successful check,
  latest failed attempt and age quality are separate; a bad wall clock cannot
  produce a reassuring freshness label.
- Installed package identity, running GUI identity, pending restart, service
  readiness and completed maintenance are separate observations. OS request
  acceptance alone proves none of the later outcomes.
- A lost acknowledgement requires read-only reconciliation with the durable
  operation/actual package state before retry; never automatically repeat install,
  claim rollback, lower a security floor or refund clock authority. A definite
  pre-effect denial may state no installation; uncertainty may not.
- Closing/reopening the observer or reconnecting never replays a cached Yes.
  Late results may support the owning operation's reconciliation but cannot
  overwrite a newer offer, silently retry or recreate an expired intent.
- Managed-externally status needs admitted policy; merely finding WinGet is
  insufficient. No WinGet, release-page or App Installer fallback follows from
  a failed in-app verification.

Use in-window About/Diagnostics and the existing tray About navigation. No new
background watcher or rich update-toast release scope is admitted. If update
notifications are adopted later, their fixed action only opens current status
after session/generation checks; it cannot choose a target or grant consent.
Keep observer lifetime, OS permission, submission and actual display distinct.
Emit bounded typed, redacted progress/refusal/outcome events through the existing
logging owner; no raw metadata/notes/headers/tokens, arbitrary paths or remote
error strings. Logs do not supply authoritative UI state; log loss cannot change
a denial into acceptance.

### Planned acceptance and evidence routing

All cases below are **planned, not executed**. Pair each refusal with a useful
valid neighbor at the actual receiving boundary. Freeze finite scenario/work
budgets and candidate/graph identity before execution. Portable fixture checks
cover only their model and callbacks; privileged and Windows observations require
the admitted integration/lab and do not follow from a screenshot or cross-build.

| Case / requirement | Action and independently observable expected result | Owner / cheapest adequate layer and later gate |
| --- | --- | --- |
| UP-UI-01 — healthy one-consent journey; AC-23 | A qualified metadata result offers a complete target. Count one affirmative product decision; it drives real download, full verification and installation without a second routine prompt. Observe exact admitted bytes/identity and authoritative installed/maintenance result; account separately for UAC/OS prompts. | UI model/callback cases first; updater/helper/package integration and Windows lifecycle for effects. CHECK-3/13/14/18/22/23/27. |
| UP-UI-02 — decline/no prefetch; AC-23 | Observe Check, then Not now, Escape and unaccepted-offer close. Metadata reads may occur; package bytes, installer invocation and privileged effects remain zero. A fresh subsequent Check/Yes still works. | UI/transport admission counters and controlled retrieval seam; actual native/request observations at integration. CHECK-3/14/18/25. |
| UP-UI-03 — independent helper refusal; AC-24 | Bypass widgets and submit a forged UI “verified” flag with a hash/length mismatch, then invalid/wrong-publisher package signature. The actual privileged receiver refuses before maintenance; a valid same-policy neighbor succeeds. Do not count rejection by an unrelated earlier guard as signature evidence. | Security/helper owner; source contract controls followed by actual verifier/protected-stage/native caller tests. CHECK-3/16/18/23/25/26. |
| UP-UI-04 — stale selection and exact intent; AC-24 | Replace the offered target or relevant policy/time/installed identity after Yes, including another user's update. The old intent cannot install the new target or proceed stale. New material terms/target require a new offer/Yes; unchanged still-valid revalidation adds no routine prompt. | Deterministic UI/helper transition cases, then serialized multi-user Windows route. CHECK-3/14/18/23/27. |
| UP-UI-05 — cancellation and late delivery; AC-25 | Cancel/replace the operation, close its view and deliver older check/download/verification callbacks. No current view overwrite, re-enabled action or future apply occurs. Pending native work keeps charged resources until observed completion; the new operation remains useful. | UI/lifecycle owner; deterministic barriers and actual callback/resource completion at Windows gate. CHECK-14/21/25/27. |
| UP-UI-06 — UAC denial; AC-25 | Deny/cancel UAC before privileged dispatch. Show the confirmed denial, preserve installation and return keyboard focus; do not claim installation or auto-repeat elevation. A later deliberate current attempt succeeds. | UI/helper owner; native ordinary-user and alternate-admin scenarios, with keyboard/Narrator. CHECK-3/14/22/23. |
| UP-UI-07 — lost acknowledgement; AC-25 | Let deployment be accepted, lose the acknowledgement and reconnect/reopen. Show outcome unknown/reconciling, prevent automatic reinstallation and query durable/actual state. Resolve both completed and definite no-effect controls honestly; an old running GUI cannot overwrite new installed identity. | Helper/package owner with UI projection; fault-controlled Windows lifecycle. CHECK-12/13/14/18/23/27. |
| UP-UI-08 — surviving recovery; AC-15/25 | Terminate UI/helper, fail new-helper activation or reboot during maintenance. The qualified owner retains staging/trust history/recovery and establishes one coherent installed state or explicit recovery block, with current clock ownership and consumed authority preserved. Reopening UI observes that result. | W11-W05/W10 and P6, UI consumer; owned disposable Windows recovery scenarios. CHECK-5/12/13/18/23/27. |
| UP-UI-09 — unavailable eligibility/management; AC-26 | Offline retrieval, expired metadata, insufficient trusted time, unknown installed identity and admitted external policy yield their distinct failure/block/managed states; none says Up to date or falls back to another updater. Pair with a successful current no-eligible-update result. | Updater/time/policy and UI owners; deterministic inputs plus actual qualified provider/management path. CHECK-3/14/18/25/27. |
| UP-UI-10 — disclosed consequences; AC-23/26 | Before Yes, inspect exact size, service/app/OS consequences and metered/roaming/policy restrictions. Change a material condition after Yes; stop and refresh consent or report policy denial. No silent direct/proxy-policy escape, unexpected substituted target or hidden additional product confirmation. | UI/transport/lifecycle owners; model and controlled networking, then Windows consequence observations. CHECK-3/13/14/18/22/25/27. |
| UP-UI-11 — hostile notes and critical copy; AC-26 | Signed oversized/control/markup/link notes remain bounded literal data or reject with safe text; they cause no fetch/action. A missing/lying/mixed translated offer falls back to the entire approved English group or remains unavailable. Language change and stale prepared text cannot change accepted terms. Retain boundary-sized healthy notes and approved complete groups. | Catalog/security/UI owner; actual decode/formatter/Slint consumers, native sink budgets later. CHECK-14/17/21/22/25/26. |
| UP-UI-12 — accessible, private result flow; AC-17/26 | At D1/D3 re-entry, complete Check/Yes/decline/Cancel/UAC/refusal/unknown/recovery using keyboard and actual Narrator/UIA, with long text, contrast and scaling. Meaningful progress is rate-limited; required terms/actions stay reachable. Inspect bounded redacted diagnostics; any later notice only navigates to current status within observer/permission scope. | P5 UI/accessibility, W11-W08/W09, native supported profiles; no current rich-toast or accessibility pass. CHECK-14/17/21/22. |

### Bound the About fixture's text-contract transition

The independent source review at `a4a3bb043fdb` found 509 active
catalog meanings and a 512-entry map limit. The first complete sample
needs separate meanings for the check, check progress, offer terms,
affirmative action, decline, download, verification, installation and
an explicitly simulated result. Count typed version, channel and size
projections and any needed labels before freezing the roster. Reuse the
existing About destination and sample marker. Use one in-memory offer
and at most one active preview operation. Bind acceptance to the
currently published offer generation and its exact fixture target and
terms. Cover Later, dismissed and superseded offers, repeated or forged
activation and a useful fresh acceptance through the receiving callback.

Retain schema 2 and advance the semantic text contract for the new
required meanings. Preserve the existing ordinals and both historical
generation fixtures. Select the new map ceiling using the exact roster.
A source calculation found 3,790,306 charged JSON work units for the
current English bytes, against 4,000,000. The exact successor must pass
the original work budget or justify a reviewed bounded decoder change.
Exercise the new ceiling plus one, decoded duplicate keys, the old
contract's refusal and complete new JSON/CBOR publication. Adding
FixtureCopy slots shifts later aliases, so regenerate and check the
whole immutable projection. Independent exact-copy approval remains
open and the release ledger stays empty. See the [text workflow](../docs/nevrotick-gui-text-development.md).

This is planning and independent source review for UP-UI-01/02/04/11.
The fixture owner still has to freeze the exact messages and facts,
implement the accepted state and bind it to About. This checkpoint
executes no fixture, decoder, native or live-updater acceptance case.

#### Freeze the bounded About preview inputs — 26 November 2026

For the first checked one-consent path, append thirteen `ui.update` text
meanings at ordinals 597–609. Use `check`, `checking`, `offer`, `from`,
`target`, `channel`, `size`, `confirm`, `decline`, `download`, `verify`,
`install` and `complete` in that order. Retain the sample marker and use a
dedicated updater offer group for the offer, its fact labels and both
actions. The offer makes the preview effects, decline and Windows restart
consequence explicit. It discloses the fixed sample assumptions of an
unmetered connection, no roaming and no external management. The completion
message is “Update simulation complete.” Keep schema 2, advance the text
contract to 3 and retain all original ordinals and historical fixtures.

The Rust owner publishes installed sample version `1.0.0`, offered sample
version `1.1.0`, the stable channel and `12,582,912` package bytes from the
same typed offer consumed by acceptance. The declaration binds material
terms and the About visit to one generation. Check starts one simulation.
Not now, dismissal and leaving About close the unaccepted offer. A fresh
check creates a distinct offer. The receiving callback admits the active
About visit and current unconsumed offer once, then drives the three simulated
progress states and completion. A repeated, stale or direct call outside that
state fails without progress, and a late callback cannot recreate consent.
The preview owns one pending in-memory operation and no production port.

The schema-shaped draft includes each text entry's required empty `args`
map. At 522 active meanings it projects to 66,672 JSON bytes, 43,442 decoded
text bytes, 6,852 lexical tokens, 1,583 fields, 1,584 value nodes and
3,962,233 charged JSON work units. Its modeled canonical CBOR size is
47,222 bytes. The draft fits the original work, size, depth and Unicode
contract with a 522-entry map ceiling. The evidence is source-linked arithmetic
for a draft whose fingerprint is deliberately unadmitted. The exact copy and
record are in `~/.local/share/nevrotick/about-preview-roster-2611.84fvbqeu/`.
`reviewed-roster-budget.json` hashes to
`baabd112745671fb8eebf60a6c992196fc0df3a61d10b9905b02116a967610d3`.

The code-change and localization workflows separated the prepared schema
from admitted text and traced the current About receiver. Independent review
confirmed the append-only range, budget arithmetic and requirement to bind
typed fact rows to the same offer. At implementation, challenge 523 entries,
an unknown ID substituted into exactly 522 entries, decoded duplicates and
incompatible contract 2 and 4 candidates. Verify complete new JSON/CBOR
publication, regenerated source sinks and approval behavior for the adopted
locale. The critical production approval ledger stays empty.

#### Implement the one-consent About simulation — 26 November 2026

The About buttons and Escape route forward requests to the UI-thread owner.
Check issues a fresh generation in the current About visit. Yes receives that
generation and consumes the immutable offer, including its fixed material
terms. Not now, Escape, accepted navigation away and closing to tray retire
unconfirmed work. Accepted simulations continue through download,
verification and installation while another page is open. One Slint timer
belongs to the current check or progress arm. Generation and phase guards
reject stale callbacks. The fixture scope permits simulated effects only.
[Receiver](../crates/nevrotick-ui/src/slint_host/update_workflow.rs)

At that checkpoint the catalog admitted 522 messages at schema 2 and text
contract 3. The checker traced all 522 meanings to their renderers or reached feedback sinks.
The offer and both choices use the same critical group. The four displayed
package facts come from the same typed offer consumed by Yes. The v2 CBOR
fixture remains available for the incompatible-version refusal control.

The guarded default-profile GNU UI run passed formatting, all-target compiler
and Clippy checks, rustdoc, 220 ordinary tests and 17 doctests on the 761-input
source identity
`4e5847a769aa7d49f894a6f41cc9864d161da4bd01ca3aee1c27576d85a61755`.
All five new tests exercised the generated Slint callbacks. They covered
wrong-page requests, stale and repeated generations, decline, navigation
before and after consent, and the actual Slint timer dispatcher on the
software platform. The checks exercised complete JSON and CBOR admission,
exact bounds, incompatible catalogs and the release-facing approval refusal.
The configured source controls passed 85 text coverage, 15 code generation,
41 native-text source and 16 native-input source checks. The 17 original
design-reference updater tests also passed.

The GNU receipt `gnu-ui-documented.json` is under
`~/.local/share/nevrotick/about-preview-qualification-2611.xhFSU2ry/`.
Its SHA-256 is
`49b7722f01a02b2fd96598c5bfd8a5eee84f5552202e946db457c8aac784f4bf`.
The companion `msvc-ui-retry.json` records the MSVC all-targets source
checks and dependency and tool identities in the same directory.

Native Windows rendering, keyboard and accessibility observations and
independent production approval of critical text remain open. Live checking
and installation belong to [W11 §4.40](windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026).

### Readiness, skill application and retained gates

The documentation stage applied `plan-code-change` to reconcile the accepted
decision against current About/host/manifests; `implement-native-ui` and
`implement-slint` to preserve UI-thread/model/weak-callback ownership and UI-M0;
`security-native-ui` to separate intent from trusted effects and literal sinks;
`qa-test-planning` and `qa-state-concurrency-lifecycle` to define direct-receiver,
stale/late/unknown and real-completion controls; and `qa-i18n-localization` plus
`qa-accessibility` to route critical copy and native evidence. The concrete
outputs are the source map, behavior contract and UP-UI cases above. Reading or
writing these requirements proves no executed acceptance.

**Next owner/action:** S0.5/P5 retains the bounded fixture contract and affected
catalog messages within the [existing updater handoff](s0.5-ui-comparison.md#manual-updater-ui-handoff--25-november-2026),
following the normal queue. D2 freshness/currentness returns before live metadata
status and D2 policy/result/receiver rules before update commands. The live-apply
join needs both qualified trust/time/protected storage and a surviving native
deployment/recovery route, with signing/Windows trust prerequisites met. D1/D3
return before general-user preview/release or earlier claims under architecture §16.5.
Unresolved client/dependency, publisher/key operations, time, installed identity,
native route, recovery, critical-text approval, resources and release checks
remain open with their existing owners. Existing native, scoped fuzz and storage
holds remain. Native deployment and signing stay with their existing owners.

### Continue the About check outcomes — 28 November 2026

**Remote reconciliation:** at David's request, `main` fast-forwarded from
`a95da288` to `e89066ba05c459d78c555726aedb67aba9b736ed`. The source child below
was restored without conflicts. An independent check retained all 36 local
files: 33 byte-identical files and three documents matching an independently
reconstructed three-way merge. The index remained unchanged. Recovery stash
`326e3721cc7d4028b39729d4a544565a4377c828` is retained; its changes are already
restored and must not be applied again to this tree.

The imported G1–G3/B1/W1 queue does not put process-wide policy in the About
callbacks or catalog decoder. G1's remaining desktop-policy source work depends
on the exact role manifest and native entry owner; G2/G3 keep native, installed,
activation and signing prerequisites. The original startup checked image policy,
DLL search and strict handles; the [G1 source child](#g1-selected-startup-admission--28-november-2026)
adds dynamic-code prohibition and extension-point disable before backend selection.
`host_ready` remains fixture-binding readiness. The new documentation selects
no tool installation or native campaign. The 29 pinned source/helper/fixture
bytes underlying the source checkpoint below are unchanged by this pull;
broader candidate and qualification identities still require their own admission.

Development §7 permits independent P5 fixture source work while physical
reference/mapping and live service prerequisites remain open. The selected
next child is UP-UI-09 / AC-26: distinguish a completed check finding no eligible
update from offline, expired metadata, unavailable trusted time, unknown installed
identity and external management. This is a bounded source continuation, not
activation or completion of live P5.

The existing About receiver owns one closed sample scenario, snapshots it into
each fresh Check generation, and retains the sole Slint timer. A direct scenario
callback must reject unknown choices and changes during checks, offers or
consented progress. Each non-offer result has no package facts or consent path;
old ticks and decisions cannot overwrite a successor. A new check remains useful.
The selector and result copy stay explicitly sample data. No network, helper,
package, persistence, service or clock operation is introduced.

| Stage | Skills / requirement | Action and expected evidence | Status / remaining owner |
| --- | --- | --- | --- |
| Select next source child | `plan-code-change`; §7 P5, UP-UI-09 / AC-26 | Read current P2/P3/P5/P6 prerequisites and actual About source; independent readiness scouts distinguish held live work from this fixture | Source selection complete; no phase qualification claimed |
| Implement receiver and view | `implement-rust`, `implement-rust-contracts`, `implement-native-ui`, `implement-slint`, `security-native-ui`; closed DTO admission and same-generation publication | Extend actual generated callbacks, one timer and typed state; root owns shared catalog integration | Implemented and independently source-reviewed; callback execution remains incomplete |
| Extend literal copy | `evolve-data-contracts`, `qa-i18n-localization`; OD-15 | Append 14 stable meanings, preserve earlier IDs, schema 2 and all byte/work budgets; text contract 5 has exactly 539 active messages | Source controls passed; v2/v3/v4 refusal specimens retained; production critical-text approval ledger remains empty |
| Verify coherent child | Testing contract, `qa-state-concurrency-lifecycle`, focused contract/regression/static checks | Every outcome and healthy successor through real callbacks, invalid and busy selector refusal, stale tick/decision refusal, timer retirement; existing catalog boundary controls | At most one focused GNU development run and one configured GNU/MSVC checkpoint each, with three causal repair rounds total; record setup failures and actual consumed work |

**Source checkpoint.** Five new updater tests bring the authored updater set to
11 functions. They exercise all six check-only results, raw choice admission,
busy-operation immutability, stale callbacks, timer retirement, useful retry and
literal fixture copy. They are source controls awaiting Rust execution, not an
observed test roster. Changing an idle/terminal sample selection clears its
previous result; selecting the same condition preserves it.

The expanded English source would cost 4,223,028 work units with the prior
all-pairs decoded-key comparison. The JSON receiver now retains original field
order and uses a fixed sorted index, charging comparisons and index movement
before work and refusing decoded duplicates before their values. Two new Rust
controls cover unsorted input/escaped aliases and the reverse 539-entry boundary.
An independent inert-data calculation gives 621,691 units for the new English
source under the same 4,000,000 limit. That calculation is not Rust admission.
The index is 4,312 bytes per map on the selected 64-bit targets, within the
existing four-layer map-depth bound. All other byte/node/field/output limits
are unchanged. The canonical synthetic CBOR candidate is 48,674 bytes.

The first isolated Python source run passed 142 tests in 37.675 seconds. Fresh
review then found that integrating the generated aliases had removed the
engineering fallbacks. Integration restored all 399 existing fallback branches
and added the 14 new fixed meanings; no unapproved catalog was installed.
A new source regression checks the nine globals, and the authored Rust callback
control reads the six result strings through the same exported copy global.
The final isolated Python run passed 143 tests in 37.512 seconds. The public
text gate passed with 539 active/used IDs and no errors. The admitted Rust
1.100.0 formatter and whitespace checks passed. Independent review also removed
an unsupported inherited-window accessor from an unexecuted test assertion.

The source/log/patch receipt is
`~/.local/share/nevrotick/p5-about-outcomes-20261128.k_ots1tl/receipt.json`,
SHA-256 `c87fd15d5755d0d2dc08ff7f3aec28fc5d3aeb251f425553694aca105c1c5882`.
It pins 29 source/fixture/helper files and retains both Python runs, generated
identity, final text report and the independent calculation. No root
`docs/SHA256SUMS.txt` exists at this checkpoint.

**Initial execution prerequisite failed.** WSL root had 46,350,336 bytes free,
below the integrated recipe's retained 4-GiB reserve. D: scratch capacity does
not satisfy that separate reserve. A bounded read-only cache survey found no
safe two-directory retirement reaching the reserve; live browser consumers and
separately owned service evidence were preserved. No Rust compiler, Clippy,
ordinary test, doctest, native, fuzz, coverage, mutation or sanitizer job was
started for this child. The earlier UI test-build allocation abort under its
4-GiB per-process address limit also remains unresolved. After a material
resource/admission change, reuse the existing UI recipe with the exact current
updater names and fresh execution observations; its historical five/six-case
counts do not describe these 11 authored cases. No compiler window was opened
or reset here. Changed runtime inputs also invalidate reuse of the earlier
833-input receiving-basis preparation as a current-candidate recipe.

**Authorized WSL cleanup — 28 November.** The filesystem prerequisite is now
satisfied: available root space increased from 27,410,432 to 4,587,982,848 bytes
at the final retained measurement (net 4,560,572,416 bytes). The maintenance used
`wsl-cleanup`, removed three individually checked derived Cargo targets and an
uninstalled Rust documentation extraction, and requested native history
compression without deleting conversations. There were 184 observed rollout
conversions; three sampled contents round-tripped by hash and remained readable
through the native API. The two RPC acknowledgments do not establish completion
of the background maintenance pass.

Seven retained service coverage `raw/` trees were archived to
`D:\NevroTick-wsl-evidence-20261128-b7f558b90814`, with original reports and maps
left in place. Every archive was checked and actually restored to private ext4
storage with content/mode/timestamp comparison before removal of its original.
Independent readback checked all 9,275 archived files. Local restoration pointers
remain under `artifacts/windows-services/recovery-20261107-v1/`
`.cold-archives-20261128-b7f558b90814/`. Verify the recorded archive/manifest hashes,
restore the exact original path, compare all entries, and re-admit the restored
custody before replay; original inode identities are not recreated. The NTFS
archive directory has a checked owner/SYSTEM-only ACL; DrvFS's displayed POSIX
mode supplies no privacy claim.

The maintenance receipt is
`~/.local/share/nevrotick/wsl-cleanup-20261128-0w8qmvy4/receipt.json`, SHA-256
`8e9979d1ba80ce5ff7ea8651766e24b41229ad58094641d2541c9f1cd6b49a3d`.
Git work and installed tools/toolchains were preserved. Fifty process-inspection
permission gaps remain explicit. This closes the measured filesystem shortage;
the earlier compiler allocation failure still needs a causal, bounded resolution.
No Rust or native qualification follows from this host maintenance.

**Bounded GNU retry after cleanup.** One focused current-candidate UI run uses
the existing selected verifier recipe with `product-tests:nevrotick-ui` reduced
from four build jobs to one. Other selected build rows keep four jobs; the
4-GiB address-space, 90-second CPU and 300-second per-command wall limits remain.
The 15-minute total window, 4-GiB filesystem reserves and 1-GiB available-memory
floor are monitored. Owned compiler observations now include VmPeak, VmSize,
RSS, threads and actual process limits. Lower concurrency is a diagnostic
hypothesis, not an established cure for the earlier LLVM failure.

The frozen private recipe and plan are under
`~/.local/share/nevrotick/p5-outcomes-gnu-20261128-r_u5v919/`; recipe SHA-256
`d241dc063a8a0ba55db63ee3394fef1b17059caa12c64a7ad249354fdfbc422a`.
It requires exact equality with the eleven authored updater test names, plus
the normal nonempty ordinary-test and doctest validation. Fresh admission binds
current source/helpers and the explicitly selected retained vendor; historical
765/833-input maps supply no current pass. D: holds owned scratch under the
checked archive-directory ACL. Existing P5 repair/work budgets are not reset.

The focused GNU run ended at Clippy after passing isolation/source controls,
the selected dependency metadata/tree rows, formatting and compiler checks on its
834-input candidate. No ordinary UI test or doctest executed, so the one-job
test-build hypothesis remains unexercised. Clippy reported `similar_names` for
the test's `text`/`test` bindings and an unfulfilled
`match_like_matches_macro` expectation on `Phase::ready`. The causal repair
renames only the test's rendered-copy binding and removes the obsolete
expectation while preserving the exhaustive phase match. No lint was suppressed
or behavior changed. This consumes the third combined source-repair round after
the fallback and inherited-accessor corrections. The planned single configured
GNU checkpoint remains; another failure leaves its dependent checks incomplete.
Its frozen recipe/plan and fresh results are retained under
`~/.local/share/nevrotick/p5-outcomes-final-gnu-20261128-dcf0d1x9/`;
recipe SHA-256 `871a85af997593be93678feeffb20f879b9d33c5e212caa40f2f5555639bc2f0`.
The checkpoint retains the same limits and exact eleven-name observer, with an
outer 900-second admission-plus-execution watchdog. It is the already-planned
checkpoint, not a restart of the focused-run budget or the separate Engine
receiving-verification compiler window.

**Final GNU checkpoint result: incomplete.** The current 834-input source map
passed isolation, all selected UI source/text controls, graph metadata/tree
checks, formatting, compiler, Clippy and Rustdoc. The ordinary UI row then
reached its unchanged 300-second build limit and was terminated with exit -9.
No UI test or doctest executed. There was no LLVM allocation diagnostic in this
attempt; the timeout does not resolve the earlier allocation failure or prove
that one build job is sufficient. Source hashes still matched the checkout at
readback. Minimum observed root free space was 4,578,357,248 bytes, scratch free
142,149,595,136 bytes and host available memory 4,981,391,360 bytes. Sampled
compiler VmPeak reached 3,703,892 KiB (3.532 GiB); sampling does not observe every
allocation. The actual compiler limits retained 4-GiB AS and the other declared
CPU/task/file limits.

The final receipt is
`~/.local/share/nevrotick/p5-outcomes-final-gnu-20261128-dcf0d1x9/receipt.json`,
SHA-256 `e471b6dfe9a228176fe6300dc1981ab96689c06044103e1a2d0490b6afccff26`.
It binds the recipe, source map, patch, full verifier result, resource samples
and summary. The focused failure remains separately retained. Both GNU attempts
and all three source-repair rounds are consumed; automatic retries stop here.
Re-entry requires a separately bounded changed compilation/cache or resource
approach preserving admission, source/graph custody and security limits, followed
by actual ordinary-test/doctest execution. The selected MSVC checkpoint and
native/metric qualification remain incomplete; no runtime closure or phase
completion is claimed. Independent ready source work retains its existing §7
owners while this checkpoint stays open.

**Hosted failure and causal fixture repair — 28 November.** On exact commit
`78bbbda5ed1d48094d9aa90b273d148f396694c6`, the
[Rust product job](https://github.com/DavidOsipov/NevroTick/actions/runs/46158841444/job/141021378054)
passed admission and reached ordinary UI tests. Four cases returned `Approval`:
`fixed_independent_approval_fixture_and_unapproved_candidate_are_distinct`,
`compatibility_and_valid_syntax_cannot_self_approve_english`,
`one_generated_copy_commit_preserves_drafts_and_owned_dialogs`, and
`catalog_replay_restores_typed_status_shell_service_and_notification_feedback`.
This is new reached-test evidence; the exhausted local compilation checkpoint
above remains incomplete, with no automatic local build retry.

Independent inspection identified a stale test-only approval pin: current
English and its exact synthetic CBOR are revision/text-contract 5, but
`approvals.rs` still required revision 4. The causal repair advances that
synthetic pin, the snapshot expectation and the generated-copy expectation to
5. Binary malformed-version controls now use the invalid neighbors 4 and 6.
Historical v2/v3/v4 rejection fixtures and the empty production `REVIEWS` ledger
are retained. No new text, compatibility policy or production semantic grant
is introduced.

`implement-rust` / `implement-rust-contracts` own the minimal repair;
`qa-failure-triage` / `qa-regression-selection` retain the original failure and
the affected catalogue/Slint consumers. The finite local check uses the actual
approval module in an isolated Rust facade, paired original/current module
bytes, the fixed current fixture, wrong revision, changed bytes and release
refusal. Budget: two builds/two executions and one format check, 30 seconds per
command, 180 seconds total, one CPU, 1-GiB AS, 15-second CPU, 128 descriptors,
8-MiB output-file limit and the 4-GiB filesystem reserve. It cannot qualify
CBOR decoding, catalogue construction or Slint callbacks. A subsequent exact
published candidate still needs the configured hosted product run; no CI gate
or native/metric hold is waived.

**Local result:** the paired facade passed six observations, including the
original predicate's refusal of current fixed bytes and the repaired predicate's
acceptance, wrong-revision/changed-byte refusal and both release-ledger refusals.
The pinned Rust 1.100.0 formatter passed the three edited modules. The first
compiler invocation could not find sandbox `cc`; an explicit `/usr/bin/gcc`
linker resolved that harness prerequisite within the two-build budget. A separate
setup-only retry encountered its existing scratch directory before compilation.
Both failures are retained. These observations exercise the actual approval
module with a facade catalogue shape, not the full catalogue constructor or
Slint. Independent source review found no additional issue in the correction.
Receipt: `~/.local/share/nevrotick/catalog-approval-repair-20261128-kbshmq8r/receipt.json`,
SHA-256 `1732703f73d3d5fd85a245ff384c6fd68bf792c946a4dbf06d85f3c5bea76da3`.
The following publication's full hosted product result remains required.

**Hosted successor observation:** exact `fa1d7dcbce7991d2d495c1a1ddd7bfdf1fbdbeab`
[job 141029160066](https://github.com/DavidOsipov/NevroTick/actions/runs/46161354547/job/141029160066)
passed format/compiler/Clippy/Rustdoc and reached all 234 ordinary UI cases.
The retained failure tail identifies one failure in the catalogue publication
test at its later static row oracle: actual `OUTPUT_SLOT_COUNT` 456 versus
expected 442. The earlier approval refusal no longer masks this assertion.
The independent code-generation control already requires 427 static and 456
total rows; the fourteen newly added updater meanings explain the exact delta.
The correction retains the literal cardinality oracle at 456 and updates its
comment to 397 original static, 30 updater and 29 feedback rows. A bounded
search of UI Rust and text controls found no other stale 442 row-count oracle;
unrelated stable text ordinals and historical catalogues are retained.
The failed run and skipped downstream KE rows remain incomplete. This source
repair does not restart the exhausted local UI compilation checkpoint; current
hosted execution remains required.

**Exact-head hosted follow-up — 28 November 2026:**
`ef446b9f473afdf36d7ce0ea9bd2113b3011fd42`
[job 141036737138](https://github.com/DavidOsipov/NevroTick/actions/runs/46163770301/job/141036737138)
passed the ordinary portable product verification stage, including
`product-tests:nevrotick-ui` and `doctests:nevrotick-ui`. This supplies the
later hosted observation for the repaired UI source; the retained stage
summaries do not establish a new UI case count. The full Rust workflow failed
in its subsequent explicit portable KE profile: two structural Clippy lints
in `assert_joined_loopback_successor` prevented the Engine lib-test target
from compiling. [CI-EF-01](engine-transport-pilot.md#current-receiving-qualification-continuation--28-november-2026)
owns that pre-existing verification blocker separately. The earlier failed
runs remain historical evidence, and this hosted result does not restart
the exhausted local UI compilation checkpoint or qualify native GUI behavior.

D1/D3, native rendering/keyboard/accessibility/resources, release text approval,
and D2/currentness before live metadata or commands retain their existing
triggers. Sanitizer qualification follows OD-22 at module freeze; neither this
fixture child nor source checks supply a native or release pass. Existing
security-module coverage and critical-file mutation obligations stay open at
their configured owners; no gate or execution hold is waived.

## Branch and integration state

**Merged continuation — 6 November 2026:** PR10 merged as
`3ff7e91c18f4c478b81c016cdefe31538dcf8086`; its final head was
`5bc22f5a884067f4dbee82d1073d94bc80a2a6c4`. The later numerical checkpoint
`5dcc465b534399ccdc4c9be58e3579a1df62c636` changes no GUI product source.
The [hosted reconciliation](#hosted-merge-reconciliation--6-november-2026)
below records the two GUI commits separately from that later workspace candidate.

The following bullets retain the historical PR-preparation environment:

- Worktree: `/workspace/NevroTick-slint`; branch: `ui/slint-gui`. The PR head
  identifies committed source. Main worktree `/workspace/NevroTick` was kept clean;
  Core, protocol, time-domain and mathematical/proof source were not edited by
  this GUI implementation.
- GUI work started at `d0e6ca21c12eca0d55fee5e536d46672c0792a9f`.
  That earlier local commit brings the v0.4 HTML prototype, UI guidance and
  localization design; it was not present on remote `main` when preparing this PR.
- Remote `main` observed during handoff:
  `b808eb74fd82f91f207fc03b9c890441a73af4fb`. Common ancestor:
  `8a66af924c509e898a9bab9bb3282f11b24fba93`. Main has newer engine, policy,
  metadata, platform and documentation work. The PR now integrates that main snapshot through a conflict-resolution merge.
  The ordinary combined-candidate checks are recorded below; native and release
  qualification remain separate.
- Owner-decision collisions are resolved: published OD-11 SOCKS5, OD-12 GeoIP
  and OD-14 platform scope stay intact. OD-13 now retains both Slint selections
  and the accepted GUI licence/composition amendment; localization is OD-15.
  Maintained routes use those canonical identities; old receipts keep their scope.
- Remote main also defers formal proof execution until after V1 under its OD-10
  amendment. Preserve that newer decision when integrating; this branch's older
  mandatory-proof wording is historical and must not restore a V1 proof blocker.
  The GUI work ran no formal compiler/solver/proof jobs.

## Implemented and verified within fixture scope

| Area | Delivered behavior |
| --- | --- |
| Slint shell | Windows entry selects Slint/Winit/software/Fluent. Simple has Status, Settings, About; Power adds Sources, Statistics, Diagnostics. About describes the program, author, fixed GitHub repository and component libraries. Original branded PNG and separate notices retained. |
| About update preview | [26 November implementation](#implement-the-one-consent-about-simulation--26-november-2026): bounded in-memory one-consent sample with typed offer/copy, guarded Check/Yes/Later callbacks and simulated progress. No live metadata, package, helper or installation effects; full UP-UI and native qualification remain open. |
| Source workflow | Single checked source owner; add/edit/remove/undo, stable identities, search, details and change review. Protocol/default-port/manual-port provenance stays explicit. Edits are local previews; Apply remains unavailable. |
| Settings and recovery | Grouped synchronization/service/notifications/time-policy/personal preferences. Custom interval accepts positive whole minutes with bounded raw/numeric admission. Policy and Roughtime/helper recovery previews preserve drafts and distinguish NTS, plain NTP, observe-only, provisional date and clock authority. |
| Status and diagnostics | Closed typed presentation separates authentication, agreement, freshness, service liveness and clock effects. Historical observations cannot show current Tracking. Diagnostics and correction review show unavailable/sample facts and safe navigation. |
| Shell/tray/toast source | UI-only quit warning preserves service continuity. Opt-in native tray and six fixed menu rows, explicit sample test notification, bounded activation token, current-context guards and acknowledged cleanup source are implemented. OS acceptance does not imply a visible/read notification. Native behavior remains unqualified. |
| Hostile input | Seven raw fields retain at most 5248 content bytes; original field caps precede retained allocation. Receivers independently check private route/phase/modal/current raw snapshot. Fixed redacted rejection preserves accepted state. Native keyboard/IME guards and reviewed AccessKit conversion/range admission are integrated; earlier OS/toolkit allocation remains outside those bounds. |
| Localization | Strict original UTF-8 JSON, duplicate/unknown-field rejection, closed schema, canonical bounded CBOR, Unicode/emoji policy, typed placeholders, literal sinks and atomic catalog publication. Missing/blank/orphan consumer checks run before Cargo. Catalogs cannot choose actions, severity, permissions, routes or URIs. |
| Dependencies/tooling | One pinned graph and schema3 admission policy; Windows-only Winit/AccessKit/WinRT/Shell features, narrow Linux software test profile, reviewed local `spin_on` and AccessKit patches, guarded verifier/captures and negative checker controls. No new Core runtime or broad execution exception. |

### Current text identity and approval routing — 28 November 2026

**Source readback:** `eaffa0463f2f083c2e3141bb13c07b94e6e7e276`. The
[protected contract](../crates/nevrotick-ui/src/localization/contract.rs) and
[English catalog](../crates/nevrotick-ui/locales/en.json) select schema 2,
text contract 5, English catalog revision 5 and informational GUI build 2,
with 539 active messages and fingerprint
`973058fb8f1d923f20b06e66e0ba6406230af8575ea5b109cb94339de7e4547d`.
The [28 November About source checkpoint](#continue-the-about-check-outcomes--28-november-2026)
records the added updater meanings and their bounded evidence.
Re-read the code-owned contract, catalog and bootstrap bytes before preparing
a locale or critical-content approval bundle; this dated snapshot cannot qualify
changed inputs. Production `REVIEWS` remains empty. Compatibility, source checks
and historical bundles grant no semantic approval or native/product qualification.

**Parallel P5 exact-content preparation — 28 November 2026.** A separate worker
prepared `/tmp/nevrotick-p5-text-review-a9bji527/` from `8325506`, explicitly
unapproved, with all 539 messages, 481 critical members in ten groups, action and
placeholder/plural contracts, eight emergency strings and three engineering
notification strings. Its 66-payload manifest has SHA-256
`6bc4759e01bd490957704b86a0331f185a1b3d66255e2e04929c161dbe0b0867`.
The canonical English is 48,674 bytes, SHA-256
`053c09a3d9b2518e67ddd13bd556cee9adc7e93b2a4e980c547ff8a542f76e54`,
matching the current test-only fixture. The coordinator verified all payload
hashes/private-file custody and all 55 source snapshots against current files.
The worker's bounded inert-data encoder/decoder and membership readback are
source preparation, not execution of the application or its generator.

**Contract-6 review preparation — 3 December 2026.** The retained unapproved
`21599fb` successor below is intact: all 66 payload hashes and 55 source snapshots
match its historical manifest. Thirteen snapshots now differ, including seven
recovery meanings; it cannot approve current content. Prepare a distinct current
successor under the same exact-content workflow, without altering either old
bundle or production `REVIEWS`. Include all 539 active meanings, 481 critical
members in ten groups, 87 inactive identities, current action/argument/form
contracts and the unchanged eight emergency/three engineering strings. Add the
actual native notification producer/receiver and focused test source omitted
from the old 55-file context, giving 58 current source snapshots.

This is bounded **inert source/data preparation, 04:00–04:20 UTC**, with at most
eight minutes of artifact authoring and a four-minute independent readback. Use
only trusted standard-library data processing; import/execute no repository
module, generator, compiler, target/native code or historical preparation script.
No new maintained generator/runner or dependency is selected. Fixed source
allowlist, strict bounded UTF-8/duplicate-preserving JSON admission, bounded
CBOR readback against current English data, escaped literal review text, exact
source bookends and a complete payload manifest own this private artifact's
custody. Missing/malformed data or an exhausted allowance leaves preparation
incomplete; retain first outcomes and do not relabel old validation flags.

The exit is a human-readable **UNAPPROVED** whole-English/group/bootstrap review
packet bound to current working bytes, including a plain seven-meaning change
summary and the first-attempt notification context. Current canonical-reference
bytes come from the checked-in test-only CBOR; independent data agreement is not
execution of `prepare_unapproved_json`, a runtime artifact or a production grant.
Record those limits explicitly. Human review, later genuine technical admission,
actual sinks/native observations and release remain separate. No approval,
signing, publication, target execution or hold lift is selected by preparation.

#### Current unapproved contract-6 review packet — 3 December 2026

**Inert preparation complete; human and runtime gates open.** The first bounded
artifact build completed at **04:06:09 UTC**, without retry, within the original
eight-minute authoring and 04:00–04:20 total limits. A separate fresh-context
reviewer independently verified all **69 payloads plus manifest**, **58 current
source snapshots**, every one of the **539 active/481 critical** records, all
**87 inactive identities**, ten group memberships and eleven separate bootstrap
strings. Full Markdown records read back to the actual current metadata and
English values. All seven changed recovery meanings/revisions were compared
against the untouched predecessor, rather than inferred from matching counts.
The added source snapshots retain the first-attempt notification context.

The private current packet is
`~/.local/share/nevrotick/p5-text-review-contract6-20261203/`, **70 files and
3,486,158 bytes**. Its manifest SHA-256 is
`b777f25087704a315e5b2bc707718599de1e8b2fb8a0bb3c4be721678132d5a2`.
The independently read-back ZIP beside it is **458,138 bytes**, SHA-256
`9288aec54b8bf2147bd154ff26274b748a032c897269ddea24a14de8eedb99d2`;
its CRCs, exact file roster and all decompressed payload bytes match the packet.
The source basis is uncommitted working bytes over `d5afe9a9`, with exact hashes,
not a clean-main or signed-candidate claim. The packet and archive are explicitly
**UNAPPROVED**; production `REVIEWS`, historical packet and source bookends match.

The current 48,940-byte test-only CBOR reference independently decodes to the
complete English data; the derived fingerprint input matches the current
companion, contract and catalog. Fresh validation distinguishes these inert
data/declaration checks from application generation, Rust canonicality/runtime
artifact creation, compiler/tests, native feedback and semantic approval: none
of those latter checks ran. Literal-safe review text, private staging and complete
manifest checks grant no authority. Independent report SHA-256 is
`65748fd417c05f0f177b9b777b0a1e382140808b8d9288c000a8ccac8991af6f`,
retained with the private preparation/readback evidence. No project generator,
target code, Windows command, installation, signing or publication occurred.

Next: an independent human reviews the **whole current catalog and coherent
groups plus separate bootstrap wording**, recording approval or corrections
against these exact manifest/reference/source hashes. The seven-key summary is
navigation only. Later genuine technical and native/package admission remains
separate. The source-only preparation window is closed; no prior execution or
repair allowance is renewed and no approval ledger entry is created.

The next semantic action is independent human review of this exact whole catalog,
coherent critical groups and separate bootstrap wording, bound to manifest and
canonical hashes. AI preparation grants no semantic approval; preserve the empty
production ledger until genuine approval and later technical/native admission.

The pass also found a stale generated companion:
`src/localization/contract-fingerprint-input.bin` still represents contract 4,
whereas current `contract.rs` and catalog use the correctly derived contract-5
fingerprint above. Source/caller triage found no runtime semantic consumer of
that retained file; the generator emits its current companion and generator
tests inspect fresh output. This is an artifact inconsistency, not an established
runtime defect. The smallest follow-up is to regenerate that companion through
the existing reviewed generator; preserve historical JSON and v2/v3/v4 CBOR
fixtures. The source triage is `/tmp/nevrotick-p5-fingerprint-triage.md`, SHA-256
`c7a71248153f7750912ee673131d2ee90fc051e09b51f3202982e220ad0b21bd`.
No checkout repair or generator execution is claimed by this preparation.

**Generated companion refreshed — 28 November 2026.** The configured generator
and all 17 focused generator controls passed in an offline Bubblewrap run. The
initial wrapper refused a precreated empty log directory before dispatch. After
checking that the directory was empty, the retry completed in 3.21 seconds with
matching entry and closing snapshots of 30 source and 622 runtime files. The
raw `execution.json` and both command logs are retained under
`/tmp/nevrotick-p5-generator-prep-qcyaa59g/work/logs/`.

Independent readback verified all 15 outputs against the generated identity
record (SHA-256 `0af06387a7ee7ddecfeb737093754019ce28b7fe40da6d8b1f7c60ad3c00e71e`).
The checked-in companion is now the generated 172,832-byte file with SHA-256
`973058fb8f1d923f20b06e66e0ba6406230af8575ea5b109cb94339de7e4547d`, also
matching the review bundle's independent derivation. This updates one input
in the receiving verification source inventory. The English content remains
pending human semantic approval. Native UI qualification remains open.

**Service badge source continuation — 29 November 2026.** On the
`c91107846e7a5941cc1856f55d26e799457f6de4` checkout, the reviewed private
patch `d0ed3f15d1e295f57f0913130c236ea4dc5d9672a0899ecb1fa51da3e2344f2d`
was applied to `ui/settings.slint`. The resulting file hashes to
`7e72daeefdf8d22e2544f1ae5e27887c50c27637415e338016f1463f9c7f8b7f`.
Four read-only status facts and Diagnostics precede the divider; the
administrator badge, refusal messages and all eight disabled service-change
controls follow it. The panel's existing callbacks and other source lines are
unchanged. Source tracing confirmed that Diagnostics still reaches the shared
navigation guard and direct service commands still reach the disconnected
fixture port. `git diff --check` passed.

The configured text checker passed on these source bytes with 539 active and
used IDs, zero errors and unchanged fingerprint `973058fb8f1d923f20b06e66e0ba6406230af8575ea5b109cb94339de7e4547d`.
Its external result is `/tmp/nevrotick-p5-badge-integrated-4YM092/ui-text.json`
(SHA-256 `08bf78f39d1763c184d90793dd1be6b2f9bb83122e373d761be64398f536ff76`).
The exact-content review bundle remains **UNAPPROVED**; its historical manifest
is unchanged. The configured `verify.py::admit_product` source readback returns
838 inputs with canonical digest
`e17b948fca423dd8320e504faab61836a042dcb30a245d8fb291b7415fb81184`.
Replacing only this Settings entry with the original HEAD blob reproduces the
previous `ff59bd784952c73d7c370cd9a35b213d7232468e6817d1b94f48b2359f943fbe`
map. A new exact-content review manifest and successor evidence-consumer binding
are still required; the old private basis is historical.

The selected GNU host development run on 29 November used staged tree
`e669aa0985c1b8a8cbaad4da365641acd578328e` over HEAD
`93204c570fa5e568a7c832262a46a86bd14e36d0` with a byte-admitted offline
vendor set. The `cargo test -p nevrotick-ui --test shell_bindings --frozen
--offline --jobs 6 -- --test-threads=1` invocation used two explicit vendor
`--config` overrides recorded in the receipt. It compiled the generated Slint
adapter and passed its one discovered, executed fixture test; none failed or
was ignored. The independent raw-log review confirmed the Simple-mode Manage
Service route,
invalid-section refusal, no-submission service commands and neighboring
Power/Diagnostics navigation. The receipt is
`/home/david_osipov/.local/share/nevrotick/p5-shell-host-e669aa09-20261129/receipt.json`
(SHA-256 `406d4bf008e1f402b42da0664c0681d3a35e6aacda8dc0c6ecc78cd631665d4a`);
the retained directory contains 12 evidence files, and its 271 listed source
hashes matched before and after. The test binary was removed
after hash/size readback, so its recorded identity cannot be re-read
from the retained receipt. This development check closes the selected host
callback execution question. Simple/Power rendered placement and compact
scrolling, the configured 50-frame capture, native UI qualification and human
semantic text approval remain open. No service authority follows from it.

**Unapproved review successor — 29 November 2026.** A separate private bundle
for committed `21599fb6af86e97a2312690e7be6b7eca8f7d6c4` is retained at
`~/.local/share/nevrotick/p5-text-review-21599fb-20261129/`. Its manifest
SHA-256 is `1c2a7fdcef49e92d87be09b267da0b9363d57e42811ed45fa98defb41ccf8d2b`.
Independent readback matched all 66 payload hashes and all 55 source snapshots
to the committed blobs. Exactly the Settings view and refreshed fingerprint
companion changed from the historical bundle; canonical English bytes, the
human `REVIEWS` ledger and the old manifest remain unchanged. The successor
status is **UNAPPROVED**. Human semantic review, actual callbacks and rendered
placement retain their distinct gates.

**Historical candidate text identities — 27 November 2026:** schema 2,
text contract 4, English revision 4 and informational GUI build 2;
525 active messages, with fingerprint
`8636c6e87302c241efa7060644df0734491f1bc96cd36acc3a61771749bc0c69`.
These identities and their receipts apply only to that earlier candidate.
The [earlier text2 cohort](s0.5-ui-comparison.md#current-nativetext2-integration--gui30-and-later)
retains its historical 509 active IDs, 596 stable ordinals, 87 inactive identities,
426 immutable output rows and fingerprint
`34c97f8a74a9559ae998f55389bedd9f92bb3f878e72df84d090372053a69e80`.
Do not reuse retired ordinals or equate the GUI build number with compatibility.

GUI original code is GPL-3.0-only; inherited Core/workspace code remains
GPL-2.0-only. Preserve [GUI provenance/licensing](../crates/nevrotick-ui/LICENSING.md),
patch notices and separate brand/font/Unicode terms. The 9 November graph's 533 registry
identities include inert resolution entries; that historical number is not the current runtime
package count. Distribution obligations remain separate from private checks.

**Current source identity — 26 November 2026:** inspect
[`rust-toolchain.toml`](../rust-toolchain.toml), the
[`UI manifest`](../crates/nevrotick-ui/Cargo.toml), [`Cargo.lock`](../Cargo.lock)
and [`dependency policy`](../policy/ui-m0-dependencies.json) for the actual
candidate. The toolchain now selects Rust 1.100.0 and the UI still selects Slint
1.18.1. The 24 November calendar and URL changes in
[the build record](build-optimization.md#replace-chrono-in-the-selected-slint-desktop-graph)
supersede the graph identities below. Reconcile the exact current inputs and
their affected checks before replay; no historical GUI pass transfers by version
name alone.

**Historical graph identity — 9 November 2026:** Slint runtime/build pin:
1.18.1; Rust: 1.99.1. Recorded lock SHA256:
`fa9103e455e401c39f349c04b10a2d7058408d25210763321f56b7dad9c1afba`.
Recorded schema3 policy anchor:
`29f6a647b6038bdbbdc2bf407875a43af03257382821f13bda174e6147186b88`.
The 9 November readback matched that candidate's lock, policy lock binding and checker's
canonical JSON anchor. This was identity reconciliation, not a fresh GUI/native
qualification. The later [AccessKit callback/advisory repair](codeql-cloud-handoff.md#imported-full-repository-findings--9-november-2026)
records actual-module facade and final hosted portable/security passes at
`f2f0f52`; native USER32/UIA, resources and GUI critical-file metrics remain open.
The historical 7 November lock
`9f31370aaf3649527926acf48a927ce2b627d8de633d8f7a50b467cf2f07c24e`
and policy anchor
`c1735811cefab5f108906b44c40bb634a18bed3490a253e724bc429c4a6dc5cf`
retain their earlier scopes. That documentation/source reconciliation changed only the UI package
description and its bound manifest hash. It removed an unsupported unelevated-token
claim; versions, features, grants, package scopes, patches and the lock stayed fixed
within that historical amendment.
The prior anchor
`6cf46ae3b59889507f5e78942ea68cd68f0d9c7afe0169d4cd7f04caaa98488b`
identifies the [6 November dependency refresh](s0.1-source-readiness.md#refreshed-graph-and-current-evidence),
including seven transitive updates and the engine-scoped Tokio-macro Syn 3
closure. The policy anchor is the checker's canonical JSON digest, not the raw
file SHA256. A metadata amendment does not transfer historical execution receipts
to the changed candidate. Earlier lock `56833523c30ef64a3300fcc905d99039470fa1b88fc22ce295ada364bfd8a286`
and anchor `a3a008828e6d8c72b7441c29bafbc67f8aa22a4c9efddbb99e32bf705cfda3f6`
remain historical identities; their receipts are not transferred to the refresh.
That graph includes main's normal engine→time-domain edge and direct engine→garde
derive/defaults-off edge. Registry identities, features, grants, workspace and
non-engine package scopes retain their reviewed boundaries. The AccessKit
derivative pins include the range-lock repair below. The earlier GUI41–43
receipts retain the old graph and cannot qualify later candidates.

### Explain the first consumed test-notification attempt — 3 December 2026

The existing remaining-polish item below has a concrete source gap: the actual
native Show attempt spends the fixed session identity and disables the test
button, including an uncertain outcome. The first `Accepted`/`Indeterminate`
presentation omits the existing session-limit explanation; only a repeated
programmatic call reaches its coalesced version. The ordinary disabled button
cannot supply that explanation. The accepted/uncertain distinction and consumed
identity are already enforced by the native owner and must remain unchanged.

Select a **source-only 03:36–03:56 UTC, twenty-minute** child, including plan and
final review, at most eight minutes of authoring and one existing guest-format
batch within 180 seconds. No compiler/Slint test closure is currently admitted
in the prepared Sandbox; compilation, Clippy, RED/GREEN, actual Show/display,
native GUI and package qualification remain incomplete. Do not probe unchanged
missing tools, install a graph or execute target code in WSL/on D:. This new
presentation guarantee does not reopen journal/native integration allowances.

Reuse the real `Attempt` → checked `UiText::notification_test_feedback` →
`NotificationFeedback` sink. Every consumed attempt must retain its distinct
accepted/uncertain meaning and include existing message 505; `None` and
pre-Show refusal must not acquire consumed-state wording. Keep actual attempt
variants, root/page/modal guards, disabled-button and duplicate-input admission,
notice identity and native lifetime/cleanup. Clarify the private composition
selector as inclusion of the session-limit text, rather than claiming the first
attempt was coalesced. No new message/catalogue meaning, schema/revision,
approval, arbitrary string, dependency, domain constructor or native effect is
selected. Existing private checked text construction owns this closed projection;
no newly admitted raw structured input needs a new Garde path.

Author discriminating controls through the actual attempt/factory and admitted
test-only catalogue rendering, with independent full expected text for first
accepted/uncertain and repeated states plus `None`. Preserve existing factory
head-only combinations as valid private composition neighbors. Inspect final
output bounds and state immutability, use explicit new/materially changed local
types, then guest-format and independently review the frozen source. These are
authored controls until the genuine configured UI graph/compiler executes them;
source inspection and formatting cannot close their behavioral gate. Source
stays unstaged while that dependent checkpoint is incomplete. REQ-6/7,
CHECK-21/22/27 and existing S0.5/UI-M0 owners apply; D1/D2/D3 and all holds stay.

**Source result; behavioral qualification incomplete.** The three-file delta
was frozen at **03:42:18 UTC**, under three minutes of the eight-minute authoring
limit. First accepted/uncertain and repeated attempts now project the existing
session-limit sentence without changing actual attempt states. The selector is
named `include_session_limit`; the factory still permits its four closed legal
compositions. None, pre-Show refusal, root/page/modal/button and native
submission/activation/retirement paths are unchanged. No catalogue, contract,
fixture bytes, versions, approval or graph changed. Message ID **505** retains
catalogue ordinal **593**; there is no positional lookup.

One new control reaches actual `Attempt::text`, checked `UiText` composition and
the real test-only catalogue snapshot/render path. Its independent full literals
cover four consumed states plus None; existing coalescing and head-only factory
neighbors remain. All these Rust controls are **authored and unexecuted**.
Fresh independent source review found no material issue, including mandatory
existing construction, bounds and explicit types. No new raw structured input
or authority was introduced; adding an empty Garde wrapper would not validate
a new invariant. The existing catalogue/notice constructors retain their rules.

The admitted guest Rustfmt version, format and check each exited zero and were
reaped. The only output delta wraps one closure argument and adds its trailing
comma; the other two files are byte-identical to their reviewed inputs. The
reviewer confirmed this exact final-byte delta. Guest work took **2.641 seconds**,
and staging/readback/owned-transport retirement consumed **81.107 seconds** of
the one 180-second batch. Scratch and temporary C: transport files were removed;
the prepared guest was preserved. No compiler, Slint test, native Show or product
code ran. Final source SHA-256 values are
`656cc09430f8d1be02de0b2ab6b9098b20031d6e9491d75f0a69062aee0d41ec`
for the workflow,
`3aecabcf5ce5d6e8777eb30f69b1242714a827d77c710f4ff98389593c2ad204`
for presentation and
`33496adc2fa690f5163b91dd05ebb30a3a6ec584b6400ae0df98556a8f8d0e57`
for localization tests. Raw logs, exact diffs, source/tool pins and review are in
the existing `privatepacket/p5-first-attempt/`; `format-readback.json` SHA-256 is
`a69ac1a91e394838dfa48a9e13844086e3ab80358b6908e1b95fee8a2a64aa76`.
Genuine configured UI graph/compiler/Clippy, discovered execution, actual visible
feedback and existing native/resource/metric/package gates remain incomplete.
The source stays unstaged, without a commit, publication or hold lift.

**Later portable-route update — 3 December 2026.** The owner subsequently
permitted isolated WSL with WSL-only writable scratch. The
[build-task checkpoint](build-optimization.md#isolated-wsl-readiness-and-journal-checkpoint--3-december-2026)
records genuine environment/source-policy controls and reproduced dependency
sources. The initial space/linker failures remain recorded. The later
[final source checkpoint](build-optimization.md#final-source-checkpoint-reconciliation--3-december-2026)
completed both portable profiles and both Windows cross rows, with independently
read-back receipts and precise reuse after Windows-only lint and checker-type
repairs. Each portable profile executed 248 UI cases, including
`native_notification_feedback_keeps_closed_sticky_meanings` and
`consumed_attempt_feedback_renders_session_limit_without_changing_state`.
The earlier authored/unexecuted status above is historical. Configured
compiler/Clippy and these fixture-render controls now have execution evidence;
actual native Show, activation/retirement, resource, semantic approval and package
gates retain their own prerequisites. The three UI source files enter the separately curated publication candidate
below; the native adapter remains excluded until its selected behavioral checks
complete. These source checks lift no native or package hold.

## Not implemented or not qualified

1. **Production backend:** no secured production UI IPC, coherent live status,
   service/clock/protected Apply, Windows Time handover, real incident producer,
   sign-in registration, persistence or diagnostic collection/export. Current
   fixture ports cannot become production authority through an implementation
   swap; restore D2 contracts and independent receiver authorization first.
   Reporting for every admitted emergency class continues under the
   [W11-W09 incident handoff](windows11-integration.md#w11-w09-add-truthful-native-notifications-at-the-deferred-ui-stage),
   using the W11-W08 catalogue and the
   [3 December emergency refinement](#emergency-reporting-and-component-failure-handoff--3-december-2026).
   Preserve the sample-only boundary and D2/D3/native prerequisites. Unrelated
   rich/update-toast features remain deferred; that deferral does not remove
   required emergency notices. Completing the test notification does not complete
   the production continuation.
2. **Native Windows:** the retained 23 November
   [configured release-link checkpoint](#require-the-windows-desktop-image-load-policy-before-slint--23-november-2026)
   and [guarded startup/Close observation](#observe-guarded-slint-startup-and-caption-close--23-november-2026)
   record their exact admitted build inputs and elevated unpackaged Windows
   fixture. They do not qualify ordinary-user or installed activation.
   Those cases remain open, together with keyboard/IME cancellation,
   clipboard, COM/proxies, menu timing, tray/toast callbacks, UIA/Narrator, DPI,
   focus, shutdown and retained heap/handle/GDI/USER/task resources. Windows-target
   checking on Linux is not native qualification; the scoped native receipts do
   not close this wider matrix.
3. **Process/package hardening:** the desktop image-load guard has
   [cross-build and selected native policy evidence](#require-the-windows-desktop-image-load-policy-before-slint--23-november-2026).
   Full process-profile startup/readback, required-protection refusal, actual loader/activation
   paths and complete hardened direct MSIX qualification remain with their existing
   process/UI/package/release owners and applicable P0–P7 gates. OD-05's
   6 November clarification makes every applicable protection mandatory at the
   strongest supported compatible setting; unimplemented/untested is open work.
   The current Windows build selects v3 and the expanded hardening vector under
   [the existing build task](build-optimization.md#required-v3-and-maximum-compatible-hardening--6-november-2026).
   Do not copy headless Win32k/child restrictions into the GUI or add user-facing
   mitigation-disabling switches.
   `host_ready` means fixture binding readiness, not security readiness.
4. **Critical text approval:** production `REVIEWS` is deliberately empty. Exact
   critical English/catalog/bootstrap meaning needs independent human approval
   bound to content and contract. Test-only grants, signatures and parser success
   cannot approve production packs. Do not disable this gate to make an import work.
   The historical private bundle at
   `/tmp/nevrotick-localization-contract-v2/human-review-v1/` covers the former
   contract 2 roster of 509 active meanings, 87 inactive identities and eight
   separate bootstrap words. It is insufficient for approval of the
   [current text contract](#current-text-identity-and-approval-routing--28-november-2026),
   and its availability in the next cloud is not guaranteed. At the existing
   critical-content approval gate, prepare and verify a bundle against the
   [current protected contract](../crates/nevrotick-ui/src/localization/contract.rs),
   catalog and bootstrap bytes through the existing exact-content workflow,
   including the updater meanings. No current approval bundle or human approval
   is established by this handoff.
5. **Remaining polish/provenance:** the first-attempt session-limit explanation
   has passed its configured portable source checks above; native feedback
   qualification remains open. The current Service layout already places its administrator badge after
   read-only inspection with the changes block; no badge source repair is selected.
   PR #10 review reconciled
   Unicode `derivation.json` to the current `repertoire.rs` hash after independently
   rederiving all 81 hard ranges and checking retained source identities and the
   English positive set. No Rust policy bytes or historical generator claims
   changed; see the review receipt below.

The existing S134/general native, separate fuzz no-retry and storage experiment
holds remain. D1/D2/D3 retain canonical re-entry triggers. This PR does not certify
ASVS/accessibility, full GUI completion, native cutover or release readiness.
GUI security-module coverage, critical-file mutation and native resource/soak
qualification are not established by the ordinary test or source-control counts.

## Evidence and replay

### Hosted merge reconciliation — 6 November 2026

Live GitHub checks were read at **14:15:59 UTC**; no alert or incident was
dismissed. The connected job-step reads confirm successful dependency admission
and isolated actual-product verification in both portable jobs.

| Exact candidate | Observed hosted result |
| --- | --- |
| Final PR head `5bc22f5` | [Portable](https://github.com/DavidOsipov/NevroTick/actions/runs/42228676978/job/127928626695), [Security gate](https://github.com/DavidOsipov/NevroTick/actions/runs/42228676593/job/127928980992) and [secret scan](https://github.com/DavidOsipov/NevroTick/actions/runs/42228676593/job/127928624233) passed. Default Actions/Rust/C++/Python analyses passed. Aggregate CodeQL and GitGuardian failed. |
| Merge `3ff7e91` | [Portable](https://github.com/DavidOsipov/NevroTick/actions/runs/42230373102/job/127934412937), [Security gate](https://github.com/DavidOsipov/NevroTick/actions/runs/42230373254/job/127934786357) and [secret scan](https://github.com/DavidOsipov/NevroTick/actions/runs/42230373254/job/127934414509) passed. Default Actions/C++/Python analyses passed; Rust remained in progress at the observation. |

The failed [PR CodeQL aggregate](https://github.com/DavidOsipov/NevroTick/runs/127928935171)
contains 11 Python path annotations and a missing-Rust-configuration warning.
It completed before the successful final-head Rust analysis, so that warning
does not establish a Rust extraction failure; the aggregate remains failed.
Alerts [#105](https://github.com/DavidOsipov/NevroTick/security/code-scanning/105)
and [#106](https://github.com/DavidOsipov/NevroTick/security/code-scanning/106)
remain open on merged main. They flag `lstat`/`os.open` in `scripts/ui_source_io.py`
through the same developer-selected root and fixed generator paths previously
reviewed below; earlier #95/#96 instances are marked fixed after those reads moved
into the shared helper. No new unauthorized path access was demonstrated under
that local CLI contract. External disposition remains open.

The failed [GitGuardian check](https://github.com/DavidOsipov/NevroTick/runs/127928604764)
still reports [incident 39281800](https://dashboard.gitguardian.com/workspace/311486/incidents/39281800?occurrence=310809530),
the public fixture regex at `.gitleaks.toml:55`, matching the earlier assessment.
The incident remains triggered. These individual passes do not make overall CI
uniformly green or qualify native Windows, GUI coverage/mutation, critical text,
backend, package or release behavior.

### Local source continuation — 6 November 2026

After the signed/pushed numerical checkpoint `5dcc465`, the local read-only
text-source gate passed with 509 active/509 used IDs, zero errors, schema/text
contract/build 2 and the unchanged fingerprint above. The selected
`test_ui_text_native` and `test_native_input_source` controls passed 53/53 under
`-X dev -Werror` in 28.943 seconds, with zero errors or failures. Raw log:
`/tmp/nevrotick-merged-gui-source-controls-20261106-v1.log`.
These source controls ran no Rust product, rendered GUI or native Windows path.
Hosted checks for `5dcc465` are not yet qualified; earlier hosted results remain
bound to their recorded final-head/merge commits. The ordinary fixture source
does not close backend, exact-text approval, coverage/mutation or native gates.

### Historical cloud receipts

Historical canonical receipts under private cloud directory
`/workspace/.nevrotick-cloud/slint-uia-fork.2020wssl/`:

| Receipt | Observed result / SHA256 |
| --- | --- |
| `gui41-integrated.json` | Passed format/compiler/Clippy/rustdoc; 736 ordinary tests, 164 doctests, 447 optimized tests. GUI: 183 tests/17 doctests; 143 pre-Cargo controls, 509/509 text consumers, 50 captures. SHA256 `badd0f7ee0cba45fc009065e2add507985b0ba22b35714ad51b13d71091c5dcc`. |
| `windows-source7.json` | Linux-hosted Windows-target all-target type checking and Clippy passed; no SDK/CRT/link/run. SHA256 `27f1e89885a69171fa45d9e225ca50e21cc286dd5fae4e9b922444bf8b027732`. |
| `gui38-dependencies.json` | Both-target graph/scanner checks passed at their admitted advisory snapshot. SHA256 `db98db71574953fe5a09b16c9f55a4e133214d3b9937d3ef2d57a62e9cab4f8c`. Advisory freshness must be re-established for a new dependency check. |

**Historical PR preparation:** `gui42-pr-portable.json` passed the complete configured
portable/capture row, with the same 736/164/447 test totals, 183 GUI tests,
17 GUI doctests,143 controls and50 captures. Receipt SHA256:
`62a286f37888cc0e3df83b7cb7920c6863ad114946d4c5a2c3c1a0b7e796a77e`.
Compared with GUI41, its366-path source map changes only the updated UI README.
Root and an independent reviewer rehashed both sets of actual PPM originals;
all50 are byte-identical, preserving the existing visual-review lineage.

After that run, PR hygiene removed one trailing ASCII space from
`scripts/check_ui_text_coverage.py` and two redundant EOF newline bytes from
`scripts/ui_text_bindings.py`. Those are the only final source-map deltas;
restoring those bytes reproduces GUI42's exact hashes. The affected source
controls were then rerun with the canonical admission/sandbox and no Cargo
selection: `gui43-pr-source-controls.json`, SHA256
`0ae7c2158c3556c13ed62e50e029f953412600bd18ccd9d5f28d1a88b397038c`,
passed all143 controls and509/509 coverage. Its365 admitted sources matched that
recorded candidate; the optional SDK policy belongs to the full GUI42 row.
GUI43 is a Python-only diagnostic, not another product/native test run.

**Historical combined candidate, GUI44:** this ordinary source checkpoint incorporated
main `b808eb7`. `gui44-merge-portable.json`, SHA256
`e72e4ba6f3e15aac80c15a7d3118b3cecd59e4405456e8913cf85a02398b2d0b`,
passes all configured build/Clippy/rustdoc,759 ordinary tests,174 doctests,
470 optimized tests,143 source controls and50 captures. GUI remains183 tests/
17 doctests; main's engine now has47 ordinary/47 optimized tests and12 doctests.
All368 source entries (367 product plus SDK policy) matched its recorded candidate.
Its 50 actual capture files were byte-identical to the reviewed GUI42 lineage.

Both-target dependency/scanner row `gui44-merge-dependencies.json` passes under a
new lock-bound public advisory snapshot, SHA256
`1f2dbe65f19447bfa15927d26939efabb89bbc628fd7298eecacb91b8e21f7b5`.
The separately captured18 metadata/tree observations and independent review admit
only the named engine/domain closure. No registry grant, patch pin or non-engine
scope was expanded. Focused inert tooling controls pass223 cases; the skill
checker admits65 leaves and its25 tests pass. Private Python receipt
`/tmp/nevrotick-merge-observation-v1/python-targeted.json`, SHA256
`8a43b9a5bff80339e431dd6e5b21c34bd568fb849ac146e5e9b633af353ff038`.

An optional broader Core campaign-control run is **incomplete** (exit137), with
inherited checked-in-campaign failures before termination. Its unchanged policy
binds158 files; main already selects168 and has11 stale bound hashes. The merged
product selects367. This is not a new Core runtime defect or a current campaign
pass. Eight affected inert Core registry-projection checks and five domain
identity checks pass; do not rebind historical campaign/proof metadata or resume
deferred formal work merely to clear that broader run.

S0.5 records exact later deltas, failed attempts and independently viewed image
lineage. GUI41's 50 captures matched the reviewed GUI40 set; GUI37's full 50-frame
set and two emergency frames were viewed separately. These are software-rendered
fixtures, not Windows screenshots. Handoff preparation updates the previously
stale UI README; account for that documentation input when comparing source maps.

Raw receipts, images, review reports and the human-review bundle live outside
Git. The listed `/workspace/.nevrotick-cloud` directory and private `/tmp` review
bundle/targeted receipt are absent in the current local checkout environment.
Their input maps and image bytes were not revalidated here. Preserve them through
an approved artifact channel or reproduce the affected configured checks. Never
manufacture a missing receipt or claim a new
test/native pass from this summary.

Use [configured tooling](../TOOLING.md#starting-implementation), not bare Cargo.
In this cloud, after validating installed inputs, the portable replay is:

```sh
python3 -B scripts/verify.py --lane portable --capture-slint \
  --vendor-dir /workspace/.nevrotick-cloud/slint-uia-fork.2020wssl/vendor \
  --scratch-root /workspace/.nevrotick-cloud/scratch \
  --toolchain-dir /workspace/.nevrotick-cloud/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu \
  --nextest /workspace/.nevrotick-cloud/cargo/bin/cargo-nextest \
  --linux-sdk-dir /workspace/.nevrotick-cloud/fontconfig-native-sdk.astjd5d_/work/native \
  --output-dir /new/owned/external/artifacts \
  --json /new/owned/external/receipt.json
```

Paths are machine-specific, not installation instructions. The verifier checks
exact tools, graph, SDK and sources; it uses offline execution, cleared allowlisted
environment, read-only inputs, owned scratch and fixed resource/time bounds.
Keep acquisition separate, proxy/TLS intact, negative controls and actual test
counts visible. Missing prerequisites are incomplete evidence; do not relax pins,
limits, lints, graph roles or trust to obtain green output.

## Next work and dependencies

At the next applicable source/native checkpoints, carry the
[R4 build-diagnostic and tray-panic follow-ups](s0.5-ui-comparison.md#build-diagnostics-and-tray-panic-follow-ups--9-november-2026)
into their existing owners: optional cache-aware Slint warning denial, explicit
caught-payload fault policy, and narrow unwind assertions during a natural edit.
Their controls remain proposed; they add no current defect, release gate or
execution exception and do not displace the
[current development continuation](../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent).

### Exploit-hardening closure — 28 November 2026

**Snapshot and owners:** source review at
`a95da288d07cb4fc1bf0ff925ec7f453eaa2d70b`, under S0.5/UI-M0 and the existing
W11-W05/W11-W10/S6.1/S6.4/P6/P7 owners. Use
[architecture §15.4](../docs/windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission),
[hardening §6.4](../docs/windows-time-development-hardening.md#64-per-process-mitigation-qualification),
the [build closure](build-optimization.md#exploit-hardening-closure--28-november-2026)
and [Windows closure](windows11-integration.md#exploit-hardening-closure--28-november-2026)
as the shared contracts. This handoff adds local G labels, not new acceptance IDs
or a second mitigation manifest.

The current native UI startup requires image policy `0x7`, default DLL search
`0xA00`, permanent strict handles `0x3`, dynamic-code prohibition without
thread opt-out or remote downgrade, and disabled legacy extension points before
Winit/software backend selection. The [G1 card](#g1-selected-startup-admission--28-november-2026)
separates this implemented source from its current checks and historical evidence;
complete process-policy qualification remains open. `host_ready` still means
fixture-binding readiness.
The retained elevated, unpackaged run and 39 sampled module paths do not qualify
ordinary-user installed activation, all lazy/transient loads or mapped-image
identity. Failed identity observations remain failed. The two debugger pre-entry
snapshots likewise do not establish healthy final UI operation.

**Disposition:** independent source preparation remains ready under the current
GUI slice; native and installed/signing qualification remain held on their
existing prerequisites. [Development §7](../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent)
retains product priority. UI-M0 stays fixture-only: restore D2 before live status,
real policy or protected commands, and D1/D3 before general-user preview/release
or their earlier corresponding claims. The rows do not re-enter those deferrals
or lift Windows/fuzz/storage holds.

| Local work / existing owner | Prerequisites and concrete next action | Independent acceptance and finish / re-entry |
| --- | --- | --- |
| **G1 — complete the desktop role and readiness boundary**; S0.5/UI security with W11-W05/W11-W10, WIN-3/WIN-4 and CHECK-16/20/26/27 | Source-ready from the exact Slint/backend/features and build B1/W1 manifest. Add remaining applicable policy/activation/readback obligations to the actual native entry path, keeping required policy admission before backend/untrusted work and the GPL-3.0-only GUI boundary. Separate fixture readiness from future security readiness. Assess GUI-specific ACG, extension-point, Strict CFG/HSP, font, image and child/activation compatibility; keep necessary Win32k and approved OS activation. | Independently trace the real caller and healthy startup beside missing/failed/unknown required-state cases; failure must preserve the typed cause and bounded cleanup without starting protected work or silently weakening the profile. A support mask, successful setter or `host_ready` cannot supply missing effective-state evidence. Finish only the selected source contract; native compatibility stays open. Re-enter on graph/backend, entry-order, required feature or policy changes. |
| **G2 — qualify ordinary-user installed behavior and module lifetime**; existing native UI/resource QA with W11-W05/W11-W08, CHECK-16/21/22/23/26/27 at the reached gate | Source-ready case preparation follows G1 and the exact artifact profile; native execution is held until its admitted Windows candidate/environment and current UI stage permit it. Bind effective policy, ordinary token, installed image/package and module identities through cold startup, useful work, lazy loads, recovery and shutdown. Include reached CRT/std/OS, COM/WinRT/GDI, IME/font and UIA/provider paths. D1/D2/D3 cases wait for their existing re-entry triggers; current fixture controls keep their smaller scope. | Independent valid operations and harmless forbidden-load/policy controls must succeed or refuse for the intended reason under the actual profile. Record retained heap/handle/GDI/USER/task resources and original cleanup before observer teardown; debugger/Verifier runs retain separate diagnostic state. Paths alone cannot prove loaded bytes, and sampled lists cannot close transient coverage. Finish each admitted slice with its exact observations and residuals; final GUI qualification waits for applicable deferred cases and installed evidence. Re-enter on graph, provider, token, launch, OS or instrumentation changes. |
| **G3 — join desktop delivery and approved activation**; W11-W10/S6.4/P6/P7 with S0.5 and helper/updater owners, CHECK-16/18/20/23/26; CHECK-14/27 when D2 is reached | Source-ready with build B5/W4 and the existing [desktop delivery](#desktop-delivery-hardening--25-november-2026) and [updater contract](#manual-updater-contract-and-acceptance--25-november-2026). Reconcile the exact UI/generated/native/resource payload with final signatures, package/catalog and intended activation owners. Preserve [base ScmFixture versus ArtworkLab coverage](../docs/plans/windows-msix-store.md#artifact-and-activation-coverage--28-november-2026) and keep the optional unsigned event-resource DLL's [final signed-content handoff](../docs/windows-time-signing-guide.md#resource-only-dll-signing-handoff--28-november-2026) separate. Live helper/updater/backend work retains D2 and its trust/time/storage/recovery prerequisites. | At the existing admitted gates, independently verify ordinary-user packaged launch, required image policy, approved elevation/OS activation and healthy update/recovery against the exact installed candidate. Package trust, CIG signer class and application/helper authority are separate results; no child-policy exception follows merely from needing an updater. Finish source/payload reconciliation without a signing/native claim; final closure requires actual installed outcomes and all supported individual-file signatures. Re-enter on changed package, signer, payload, consent/activation or helper route. |

Record the selected row's finite cases/work budget in this handoff; stop at its
exit or concrete blocker and retry only after a relevant input or justified
method changes. Complete applicable sanitizer work at module completion and
before V1 under OD-22 through its existing owner. Detector/tool-input success
cannot close GUI instrumentation, healthy installed behavior or shipping-policy
qualification. No new diagnostic tool, renderer, signing provider, native
campaign or user-facing mitigation switch is selected by this amendment.

### G1 selected startup admission — 28 November 2026

At `ef446b9`, the selected next source child connects dynamic-code prohibition
and legacy extension-point disabling to the actual `create_native` path before
backend selection. This follows architecture §15.4 and the existing G1/W1 role
owner; complete creation-time, module, installed and native compatibility
qualification remains open. The code-owned selected UI profile joins existing
image `0x7`, DLL search `0xA00` and strict handles `0x3` with these two checks.
No external runtime policy file or complete-security-readiness claim is added.

Independent plan review corrected the initial whole-word dynamic-code proposal:
require `ProhibitDynamicCode=1` and both weakening fields zero, preserving an
inherited audit bit. Known mask is `0xF`, requested flags are
`1 | (initial & 8)`; inherited `1` and `9` need no setter. Tighten any other
recognized initial word once, then require the requested bits, no `0x6` weakening
bits and no reserved bits. Newly observed additional audit is permitted; losing
inherited audit refuses. Extension-point flags require `1`, with known mask `1`.
Reserved initial flags, native failures and insufficient readback refuse without
weaker retry or rollback of prior tightening. These are field contracts, not
observed OS enforcement. The Microsoft structure and setter contracts were read
through MS Learn MCP; IME/accessibility/provider compatibility is still unqualified.

`implement-native-ui`, `implement-slint`, `implement-rust-contracts` and
`security-native-ui` own the actual startup/typed-error chain. A private admission
transition runs the five checks and only then invokes the backend factory once;
the real Windows entry consumes it. Contract/positive/negative/boundary controls
cover inherited and tightened policies, audit retention, weakening/reserved
flags, each native failure, each sequencing refusal with zero backend calls,
healthy creation and unchanged backend failure. Original error causes survive
the real `HostError` projection. `host_ready` retains fixture meaning.

Budget from this record: 60 minutes total including source, focused component
checks and independent review; two causal repair rounds. One component cohort
and one final source/format checkpoint use the pinned compiler, bounded private
outputs, one CPU, 30-second command wall/15-second CPU and 1-GiB AS. First perform
one cache/resource preflight for a selected configured MSVC compiler/Clippy row;
if viable, retain its existing per-command and filesystem limits. Missing current
row admission leaves that check incomplete; no automatic tool installation or
local P5 GNU test-build retry is authorized. Hosted full UI execution and actual
Windows/native/final-package evidence retain their existing owners and gates.
The two new security owners enter the existing manifest; 90% line/95% per-file
mutation obligations remain open until their actual campaigns are admitted.

The single cache/resource preflight found retired prior UI targets, an available
pinned compiler/vendor/SDK, about 4.1 GiB root reserve and 7.5 GiB available RAM.
An initial assessment that an absent warm cache alone precluded the row was too
strong: roomy D scratch supports one cold configured UI MSVC compiler/Clippy
selection within a 900-second aggregate bound, jobs 4, unchanged per-command
limits, 4 GiB filesystem reserves and a 1 GiB memory floor. This consumes the
same G1 budget, adds no GNU UI build retry and grants no native evidence.

Development closeout before the owner's evidence cleanup: the actual startup
policy module passed 26 confined component controls, and its receiving source
checker passed 27 controls after repairing formatting-sensitive fixture anchors.
Independent source review found no remaining issue in this child. The configured
MSVC attempt remains **incomplete**: its original 900-second aggregate deadline
expired during the cold UI compiler row; compiler success and the following
Clippy row were not observed. Prerequisite repairs and temporary tool placement
did not reset that deadline. No renewed run is scheduled by this record.

David subsequently requested deletion of the retained evidence and unused
worktrees. The raw G1 logs, snapshots and transient targets are retired under that
authorization; the observations above are historical attribution, not reusable
raw qualification evidence. Source changes and source recovery remain preserved.
Actual Windows enforcement/compatibility, complete role admission and the
applicable coverage, mutation, native and package gates remain open.

#### Post-cleanup combined commit checkpoint

David requested continued development and a verified commit/push after cleanup.
The changed prerequisite is approximately 18.5 GiB available on Linux ext4,
compared with the original 4.1 GiB reserve; use Linux scratch for the combined
candidate instead of the retired D: target. Preserve the expired 900-second G1
attempt as incomplete. One additional combined checkpoint has a fixed
1,200-second execution budget, including admission and all selected commands;
the two allocations total 2,100 seconds, without resetting earlier consumption.
At most one causal repair/refreeze is allowed within the remaining allocation.

Freeze the complete proposed index through a private alternate index, preserving
the live index and all source work. Re-admit the configured source, tools, vendor
and feature graphs before selected UI MSVC all-target compiler/Clippy checks and
Engine KE all-target compiler/Clippy plus four original-authentication library
controls. Repeat the bounded startup component and receiving-source controls
because their raw receipts were retired. Keep the configured per-command limits,
4 GiB root/scratch reserve and 1 GiB available-memory floor. This selection adds
no full GNU UI test-build retry, Windows execution, release-link or metric claim.
Cleanup skill checks and source review cover their separate changed inputs.

#### Combined checkpoint results — 28 November 2026

The complete proposed source tree was materialized and checked from an alternate
index after fast-forwarding to `57dd279`. The first capture
`cb624800811228c43b1f9d44f450bc77f958cdf4` passed format, all 26 actual startup
component controls, 27 receiving-source controls, all 68 skill validations, both
full configured dependency projections, UI MSVC all-target compiler/Clippy and
KE GNU all-target compilation. KE Clippy then refused the new private fixture
expectation's by-value parameter (`needless_pass_by_value`). This first failure
is retained; it was not a runtime assertion failure.

The one permitted causal repair derives `Clone, Copy` for that immutable
expectation. It contains copied values and immutable borrows, with no resource
or authority transfer. Fresh source review accepted the repair. The repaired
capture `2e0ffaf59090dfa186ac530e11ef2c0260eb459d` passed format, both dependency
projections, explicit `engine-ke-association` all-target compiler/Clippy and all
four named original-authentication library cases, including the genuine
loopback first/terminal ancestry control. Each named invocation executed exactly
one test, with no failures or ignored cases. Complete source, vendor and tool
bookends passed for both captures. The UI/component/checker/skill results remain
bound to their unchanged inputs; only the KE fixture changed in the 838-input
product map. Final documentation reconciliation requires fresh source-map and
complete-index comparison before commit.

The successful continuation records **355.237 seconds cumulative** within the
same 1,200-second allocation, including the first failed attempt and its repair;
its elapsed value must not be added to the earlier 204.592-second observation.
The prior expired 900-second G1 allocation remains separately incomplete.
New raw rows and summaries are in
`/tmp/nevrotick-final-candidate-iqk0j101/{check-results,repair-results}/`.
The first summary's SHA-256 is
`760d150d7a03870933d96b7ca30f641255552e2b46dc941165a7904cb0e9a698`;
the successful continuation's is
`b6fddde23c8c78721408269fe150c4a712f3f42f3e6ad4a8285ef3a42ca127b9`.
These are selected development checks, not a full GNU UI rerun, linked Windows
artifact, native enforcement/compatibility, per-file coverage/mutation or release
qualification. The hosted successor was still required at this checkpoint;
the later review follow-up below records its exact-commit completion.

#### Review follow-up for 5411d8c — 28 November 2026

The supplied independent review established no new functional defect. Its two
P3 evidence gaps retain separate dispositions; neither requires changing the
startup policy or reopening the Engine fixture repair.

**QAG-01 — exercise the real host conversion.** The existing wrapper assertions
constructed `HostError` directly and did not call its `From<StartupAdmissionError>`
implementation. The new Windows-gated
`startup_image_policy::tests::host_conversion_preserves_every_original_admission_cause`
calls that actual conversion for all four admission families, with separate
dynamic-code and extension-point cases. Distinct original failure stages/codes
must reach the corresponding host variant unchanged. The test invokes no native
policy setter, backend or process observation. It is placed inside the existing
startup-policy test module so the DLL-error fixture can use its private fields
without adding a constructor or broadening production visibility.

Selected verification is one 600-second total format/Windows all-target
compiler/Clippy checkpoint, including causal repair. The first format check
refused two layout differences after successful source/tool/vendor admission
and sandbox control; closing bookends passed. Its 23.273429 seconds remain
charged. The formatting repair precedes a new frozen capture; native execution
of the Windows-only test, compatibility and current per-file metrics remain
separate evidence.

The repaired frozen input passed the configured format check, complete default
MSVC graph projection, UI Windows all-target compiler and all-target Clippy.
Source, vendor and tool bookends passed. The successful summary records
207.839479 seconds cumulative within the same 600-second allocation, including
the initial 23.273429-second refusal; do not add them together. Its raw rows are
under `/tmp/nevrotick-qag01-99a56fv7/repaired-results/`; `verification.json`
has SHA-256 `9d6cef40c1586137d3898f7485e701300fb4dcec108ce3eeea4ed6f8c6cbbf58`.
A separate read-only reviewer inspected the test, actual conversion, caller,
privacy and configuration and found no material source issue. This establishes
the added test's Windows compilation/lint result; the Windows-only test was
**not executed** and no process policy was changed.

**QAG-02 — link the completed skill exercises.** The review correctly identified
an omission in this checkpoint's documentation. A fresh read-only evidence
review recovered the historical exercise/grade returns and exact final guidance
binding; no new campaign was run. The retained compact summary is
`/tmp/nevrotick-cleanup-summary-20261128-zes5bu9_.json`, SHA-256
`0ca3b5df358238a2398a0ff4f305b7af80eae89b67b844f126fd5205655c5cc5`.
Its skill, reference and UI-metadata hashes match the committed files.

| Historical bounded exercise | Independent grading and limitations |
| --- | --- |
| Mixed evidence/vendor/tool boundaries and dirty worktree | Eight sandbox commands retired five authorized evidence boundaries and the selected dirty worktree after verified source recovery. All seven protected items and three grader fault controls passed. This worker initially read the preceding reference, observed the pruning amendment later and invoked no pruning; do not call it a complete final-byte pruning replay. |
| Configured C:/D: discovery and scoped stale registrations | Five sandbox commands removed the two configured receipt directories and only the authorized stale registration, preserving the other owner's registration. All seven protected items and two grader fault controls passed. The worker's retained full guidance read equals the final committed skill/reference byte-for-byte: 24,328 bytes, concatenated SHA-256 `ab673961524fbc84c7e2413afba72165ffba688c131d535ef2d1bb387eac96c7`. |

The exact final-guidance exercise is retained in session
`01a2232b-fe38-7322-a5ae-e4e76ca85e37`; its JSONL SHA-256 at readback was
`b78bc2ae6fae4cd8ec14fefc6c19cb49ead0d853237f9eefc033b83ced0c5126`.
Parent session `01a21446-cd73-7351-990b-ac89396f04c5` retains both worker returns,
the independent grader source and the two actual PASS returns, plus explicit
raw-directory retirement after preservation of the compact grades. Completed
fixture directories and standalone replay inputs were deliberately retired during
the authorized cleanup; these are retained historical observations, not freshly
replayed controls. The synthetic exercises establish neither native Windows
deletion behavior nor a measured general improvement. The 68-entry structural
skill validation remains a separate result.

**Hosted successor observed complete.** GitHub reports
[Rust product run 46173719256](https://github.com/DavidOsipov/NevroTick/actions/runs/46173719256)
successful on exact commit `5411d8c962f30d531ffe8a407fe0c952250b8e72`,
completed at 18:24:33 UTC on 28 November. Job `141067619022` reports success
for ordinary portable verification, the explicit KE dependency graph and the
explicit portable KE ownership checkpoint. This closes the hosted CI-EF-01
successor requirement for that commit, not a newer uncommitted candidate.
The run/job metadata are retained beside the focused follow-up receipt;
the API observations do not independently certify all raw hosted logs,
current receiving metrics or native Windows compatibility.

### Desktop delivery hardening — 25 November 2026

A focused source/plan review at `6701df99fc6a34e0aa21d6f0258d220decf9d2f0`
retains the existing process-mitigation/token gates and finds the following narrow
follow-ups. These are planned source/evidence refinements, not runtime changes,
observed exploits or native qualification. Existing section 7 priorities and
UI-M0/D1–D3 triggers remain. The basic-release rich-toast deferral retains its
unrelated rich/update scope; the [3 December emergency requirement](#emergency-reporting-and-component-failure-handoff--3-december-2026)
now owns planned emergency delivery without lifting those prerequisites.

| Reached owner / checkpoint | Bounded follow-up and exit |
| --- | --- |
| Next applicable tray-source checkpoint; S0.5, CHECK-21/27 | Apply the [TaskbarCreated recovery budget](../docs/nevrotick-gui-native-input-residuals.md#tray-recovery-admission--25-november-2026) before native registration work. Pair legitimate later Explorer recovery with repeated hints and stop/cleanup pressure; downstream wake coalescing alone is insufficient. |
| [Selected sample notification edit](#keep-the-windows-sample-toast-local) | Establish the [explicit mirroring policy](windows11-integration.md#w11-w09-add-truthful-native-notifications-at-the-deferred-ui-stage) before sample submission, preserving no-Show preparation failure and ordinary GUI usability. Carry existing H10's type-level CloseOutcome must-use follow-up through wrappers in the same natural boundary edit; no new history/cold-start adapter is implied. |
| Production incident/delivery join; W11-W09, P5/package owners | Freeze bounded observer coordination and selected activation entry; qualify exact owned history retirement separately from Hide/callback detachment. Late old-instance cleanup must preserve successor/unrelated notices. The 3 December emergency refinement applies through the existing D2/D3/native sequence; unrelated rich/update delivery remains deferred. |
| Windows logger and future diagnostic Copy; W11-W08/S5.3/ST-W07 | Retain [actual native status and conditional cross-session evidence](windows11-integration.md#native-delivery-refinements--25-november-2026). At the future Copy adapter, establish [history/cloud exclusions](../docs/windows-time-architecture.md#1234-privacy-sinks-and-resource-limits) before redacted text publication and report partial failures honestly. Current diagnostic actions remain unavailable. |

The existing dependency sequence continues below; this amendment starts no held
native, service, package or production-UI execution.

#### Keep the Windows sample toast local

W11-W09, H10 and CHECK-25/27. The engineering sample receiver sets
`NotificationMirroring::Disabled` on the newly created toast before installing
handlers or calling `Show`. Setter failure returns the existing preparation
outcome without submitting the toast or consuming its Show attempt. The setter
uses the existing `windows` 0.62.2 `UI_Notifications` binding. `CloseOutcome`
now carries the must-use warning through the existing stop and retry wrappers,
whose caller still distinguishes partial cleanup from completion.

The isolated text check passed with 539 active and used IDs. An initial broader
source control run ended with exit 137 under its finite limit. The six selected
toast source controls passed in 6.646 seconds. Pinned Rust 1.100.0 formatting
passed. Its metadata-only probe compiled explicit inspection of the source enum
through an unannotated forwarding function and refused a bare ignored result
under `unused_must_use`.

The source-only Windows check on the isolated `60f980e` toast candidate
validated the default MSVC dependency graph and passed `cargo check` and
`cargo clippy -- -D warnings` for `nevrotick-ui --lib` on
`x86_64-pc-windows-msvc`. It used the configured sandbox and offline vendor
input. All 14 command logs matched the receipt, the closing input checks
passed, and the owned scratch directory retired. The 128.977-second run and
its evidence are retained under
`~/.local/share/nevrotick/p5-toast-msvc-source-20261129.YldWCbLA/`.
The `receipt.json` SHA-256 is
`2fd3629797ec8b2ff970da19d50615944eb5c98d8f9f2226727145d5acf3a38b`.
The 840-input map digest is
`40c2bb539707254f8798026042f32ffcb1e3036d77f78b9e980f79097322bd6f`.

H10's focused MSVC-target compiler control inserted bare calls at the actual
`retry_stop` and `begin_stop` sites. Rust 1.100.0 rejected both with
`unused_must_use` for `CloseOutcome` and reported no other compiler error.
The unchanged caller passed in the source check above. Both raw logs and
the closing input checks matched the isolated receipt. The 104.371-second
control and its source delta are retained under
`~/.local/share/nevrotick/p5-h10-actual-stop-20261129.jxl9pk54/`.
The `receipt.json` SHA-256 is
`fec178f2dd88eee8a1151398f62288b3bb4fe79c65aa69d18e47b8d0bef3cc30`.

Linking, a matched setter success/refusal observation at the actual
submission boundary, and native cleanup and delivery evidence remain open
under the existing gates.

#### Bound tray recovery at the Windows worker

S0.5 and CHECK-21/27. The worker's one explicit initial registration
comes after creation of the window and icon. Later restart hints and
actual failed Modify operations can leave one pending recovery. A raw
control wake or a projection change while unregistered cannot create or
refill that intent. The existing 100 ms owner poll wakes the worker for
an unacknowledged projection or a due recovery. The original worker
resamples its own time and authority before submitting native work.

The provisional source policy allows two attempts in a fixed half-open
two-second window. A successful attempt preserves that window and budget.
The next attempt starts at least 500 ms after the preceding recovery
sequence returned, including across window boundaries. This bounds each
window to four positive registration calls. Each Add and SetVersion
checks the original cutoff and current Stop and loss. A call already
entered can return later. It acknowledges only while Stop and loss still
match. A later independent hint can open a fresh expired window. The
ordinary window remains reachable when registration is unavailable.

A newer hint during a publication retains one successor and invalidates
the older acknowledgement. Hints inside a popup defer native recovery to
its return. An update asks to dismiss a popup once. The actual Stop has
its own one-shot exit and still retains cleanup custody through join,
including Delete after a possibly effective earlier Add. Recovery uses
the existing native worker, window and UI poll.

The extracted portable check ran the exact recovery state and shared
registration sequence with the five new tests on Rust 1.100.0. Four
isolated variants each reached the intended failure after removing the
charge, spacing from actual completion, between-call check or final
acknowledgement check. The first harness link stopped before execution
because its working directory was read-only. The retry used owned
scratch and the process-local core limit. That receipt is
`state-check-final/result.json`, SHA-256
`65bb2100e71ffdf1fc5c794cca218fbe8823dfadda146662e1261d931773c868`.
The corrected test contracts and checked boundary arithmetic passed the
same baseline and four fault controls again. Evidence under
`~/.local/share/nevrotick/tray-recovery-2611.ryFoYvBI/state-check-lint/`
is bound by `result.json` SHA-256
`a94465949504ea765c8b86879feddd51e420df98ba51b9afd7279923ad70c3e7`.
The earlier configured Windows run passed the compiler and stopped at
Clippy on documentation, test time arithmetic, naming and the tray
pump's function length. Its `windows-current.json` SHA-256 is
`4d120d9006fba3d80d58666c4a83401e17d1995ba28a37373731b49eb2bb6d94`.
The repaired candidate passed all 35 configured MSVC lanes with 772
bound source inputs, including strict Clippy, both x64 release links
and the VERSIONINFO and static import readbacks. The retained UI image
SHA-256 is `bf4b30a76411f963b755eeef5bf52eb148aac8b8a09beef15837e5436576d9ed`.
`windows-checked.json` SHA-256 is
`aff1f70ce6f7571b339bcad78ca21ff5063a291ad04c4dfcbbbd30796e9083e1`.
The MSIX inspection retained `assembly-inputs-incomplete`.
The GNU run passed compilation, strict Clippy, all 214 ordinary UI
tests including the five tray controls, and all 17 UI doctests. The
independent roster readback matched the three tray source hashes in
both configured receipts. The optimized Engine cohort finished 312/313.
Its `public_managed_round_live_endpoint_refusal_preserves_history_and_later_source_use`
case produced `Exhausted` where the fixture expected `Control` at
[the first round assertion](../crates/nevrotick-engine/tests/private/source_policy.rs#L335).
The same case passed in the ordinary cohort. The GNU receipt remains incomplete
at 42 of 43 executed lanes. Its fail-fast exit left the final
`windows-platform-native` test and doctest rows unexecuted.
`portable-checked.json` SHA-256 is
`c91e937d28c4fd3059aeaf4d90005ae8cd36484339f28565e3c6826998297841`.
The first isolated launch stopped before test execution because nextest's
nested offline Cargo invocation lacked the vendor configuration. Its
`repeat-engine.json` SHA-256 is
`1998a3b3ff52680e9e6aa6996eda4449626dfea4fb72be2a7d09ff601b09f62d`.
The corrected launch used the configured private Cargo home and nextest
store and selected the exact case with one test thread. It passed five
times, with individual test times from 56 to 70 ms. The retained
`engine-isolated/repeat-engine.json` SHA-256 is
`7438d0549b537eb745fab79cf0f647f0aadfc1fe98b5b6a65968b40de55955eb`.
The original parallel cohort remains incomplete.

The [Engine contention diagnostic](engine-transport-pilot.md#diagnose-loss-of-a-selected-managed-reply-on-release--26-november-2026)
now owns the follow-up. The source review identified both a deadline path
and a policy-custody path consistent with the original output.

This scope leaves actual Explorer/display-change behavior, native
call counts, popup reentry and disable/Quit cleanup for Windows evidence.
The earlier elevated Slint startup and caption-Close observer does not
exercise the default-off tray. Start the native tray cohort with an admitted
ordinary-user token and an observer for enable, hide, restore and cleanup
on the original process before adding shell restarts and popup reentry.
Observe the tray worker and window retiring and measure GUI objects and
kernel handles before disposing of the guest. Application Verifier and
debugger coverage of the changed Shell/FFI paths remains pending.

1. Resume from the actual checkout and
   [current development §7](../docs/plans/development-plan.md#current-v1-continuation).
   Physical-reference qualification stays HELD/BLOCKED under the W11 changed-input
   re-entry rule; no device inventory or procurement is a GUI-source prerequisite.
   PR10 and the numerical checkpoint above
   retain their dated evidence; they are not the current checkout or next task.
   Preserve the canonical decision identities. Keep
   lock, manifest and graph policy changes with one owner; re-admit affected
   graphs before target execution.
2. Preserve the local text/native-source-control pass on `5dcc465`, then select
   the next configured product checkpoint against its frozen inputs.
   Reuse unchanged evidence only after matching all relevant inputs; historical
   GUI42/43/44 counts do not establish results for later workspace bytes. Retain
   the two named wording-polish follow-ups above for a separate text revision.
   At that localization checkpoint, consider the [R3-P-01/P-02 source experiments](s0.5-ui-comparison.md#localization-cost-experiments--9-november-2026)
   with their approval, invariant-failure and notification controls; they are
   unexecuted proposals and do not displace that current development continuation.
3. Complete the independent exact-text review; revalidate any wording changes and
   their native/action/accessibility consumers. The supplied review bundle is
   review material, not approval.
4. Resume the remaining native qualification with an exact admitted fixture GUI
   once its existing Windows holds/prerequisites are resolved. Reuse the recorded
   scoped observations only while their relevant inputs match. Exercise the
   remaining lifecycle/resource
   matrix; restore D1/D3 only at their triggers. Neither Linux captures nor
   Windows metadata checks replace those observations.
5. In parallel where prerequisites permit, prepare authenticated status/incident
   producers and narrow service/helper requests. Activate live adapters only at
   D2 using the existing hardening table. Preserve outcome-unknown, privacy,
   current-generation and actual-completion semantics; repeat affected native
   production journeys after integration. Final package, mitigation and release
   gates remain with their existing owners.

PR10 is merged. This continuation authorizes no deployment, Store submission or
OS/service changes; existing Windows/fuzz/storage holds and D1–D3 triggers remain.

## PR #10 detection review and corrections — 6 November 2026

Reviewed PR head `a3640f83b7f97f1062d2adb2fb72f4391699d031` against main
`b808eb74fd82f91f207fc03b9c890441a73af4fb`, including all 11 inline CodeQL
findings, the GitGuardian/Socket reports and failed hosted checks. Corrections
were prepared in the isolated `codex/pr10-audit` worktree. The concurrent staged
Core work in the main checkout was outside this task and was not modified.

Scope: ordinary source/tooling repair under OD-13/15 and CHECK-19/20/22/24/25/26;
explicit fixture/native/release limits remain. Expected results were bounded
file rejection before blocking, exact admitted archive acceptance without a
general limit increase, useful visible preview fixtures, and secret detection
outside exact independently checked public-data lines. No formal execution,
proof-consumer repair, Windows execution or fuzz campaign was selected.

### Reported detections

| Detection | Assessment and disposition |
| --- | --- |
| CodeQL #94, `check_structure.py:12` | The developer explicitly selects the local rendered-fixture file. This reference-only checker is not a server or privileged reader; no lower-trust filename is appended to a protected directory. No unauthorized path traversal was established. No scanner suppression or behavioral change. |
| CodeQL #95–98, generator input/root operations | The CLI selects the repository; the contract/template paths are fixed, symlinks are rejected and complete source identities are checked before code emission. No demonstrated path-injection exploit. A distinct regular-file replacement race was reproduced and repaired below. |
| CodeQL #99–104, generator output operations | The CLI selects an external output parent; the generator uses a new private directory, a closed basename set and exclusive no-follow creation. Cleanup targets its own new directory. No demonstrated path-injection exploit. No output-policy weakening or suppression. |
| GitGuardian incident 39281800 | The reported `.gitleaks.toml:55` line is an exact regex for a public unauthenticated u64 test fixture, identical to the reviewed main bytes. It is not a credential; no rotation or history rewrite is warranted. External incident state was not changed. |
| Gitleaks retained-history/working-tree failure | Both matches are public source digests: native-input Rust token content and FreeType `ftmodapi.h`. The first was recomputed from current Rust; the second exactly matches the public [FreeType VER-2-13-3 header](https://github.com/freetype/freetype/blob/VER-2-13-3/include/freetype/ftmodapi.h). Added rule/path/full-line exceptions with adjacent-secret, same-line-secret and wrong-path controls. Both local scans pass. |
| Socket reports | Hosted checks report no new dependency alerts. Scores and successful report generation are not independent licence/advisory qualification; exact graph and existing distribution gates remain. |
| Portable hosted job | Preparation rejects the newly selected `windows 0.62.2` source archive at the old 80 MiB expansion ceiling. Confirmed on the exact cached archive and corrected as below. The local repair is not a hosted build pass. |

These path-warning conclusions apply to current explicit local CLI use and fixed
source/output contracts. A future remotely driven or privileged caller needs a
new assessment. GitHub alert/incident dispositions were not silently changed;
the PR's historical red check results remain distinct from the local corrections.
The initial missing Rust CodeQL configuration warning cleared when its default
setup Rust analysis finished successfully; it reported no additional inline
finding in this review snapshot. Prepared custom CodeQL lanes remain deferred.

### Confirmed corrections

- **PR10-R1 — source-reading denial of service:** replacing a checked regular
  file with a FIFO blocked codegen, protected JSON reading, source coverage
  snapshotting and native-input source reading before their checks could reject
  it. Healthy regular-file controls pass; new regressions against the original
  sources fail by bounded child timeout. All four readers now share
  `ui_source_io.read_regular`: nonblocking/no-follow open, descriptor type and
  identity checks, bounded bytes and post-read custody checks. Existing root,
  count and aggregate guards remain. The helper enters the verifier source and
  GUI-tool licence inventories; semantic oracles remain separately owned.
- **PR10-R2 — fresh dependency preparation fails:** the exact `windows 0.62.2`
  archive has 114,755,072 tar bytes, 114,212,919 file bytes and 701 regular files.
  Its archive and file-map identities match policy. Admission now uses those
  measured limits only for that complete four-field identity. Default limits,
  aggregate limits, member/type/path checks and final source identity remain.
  The real cached archive changes from rejection to successful bounded parsing;
  synthetic controls reject altered identities and exceeded ceilings.
- **PR10-R3 — standalone source preview is stale:** its three rows did not reach
  `visible-sources`, and the migrated status projection was empty. The preview
  now binds visible/selected fixture state and existing status copy while keeping
  `host-ready: false`. Source review only; no new compiled/rendered preview pass.
- **PR10-R4 — current design instructions point at the wrong decision:** corrected
  the v0.4 AGENTS/README UI links from the former unpublished OD-11 to canonical
  OD-13. Updated only their current manifest entries; imported receipts remain.
- **PR10-R5 — current Unicode provenance hash is stale:** reconciled the Rust
  hash after independent checks of all six source identities, the 81 derived
  hard-denial intervals, the positive English set and its disjointness/assigned
  noncontrol properties. No Rust/table bytes or historical generator claims
  changed. This is data provenance, not resumed formal-proof work.

### Independent review and executed checks

All three workers used fresh contexts (`fork_turns: none`) and the named PR/base,
current contracts and explicit read/write ownership. Their results completed:

| Reviewer | Inspected scope and result |
| --- | --- |
| `pr10_rust_contract_review` | Portable Rust model/domain owners, handwritten localization/parsers/formatters/approval, catalog projection, all capture source and selected integration/binding controls. Independently matched 509 active specifications, 596 ordinals, 426 output slots and the exact 46,303-byte CBOR fixture. No new Rust defect confirmed. Subsequently reviewed the final correction delta and ran seven focused controls successfully. |
| `pr10_native_slint_review` | Active Windows tray/toast/input/lifecycle and host paths, modified AccessKit and complete spin_on repair, maintained Slint pages, HTML build/app and selected model/view/test flows. Found/fixed R3 and independently checked R5. Embedded HTML JavaScript/CSS and CSP hash agree. No further actionable defect confirmed. |
| `pr10_ci_triage` | Dependency/schema/graph admission, archive identity, patch custody, verifier command/results, CI and changed Core/domain projections. Reproduced/fixed R2, reproduced sibling R1 readers and identified the two secret-scan matches. No formal consumers were executed or repaired. |

Executed Linux Python checks: 14 generator, 78 text-coverage, 14 native-input,
26 acquisition, 118 verifier, 28 dependency-profile and eight SDK controls pass;
24 security-helper tests and 25 skill-checker tests pass. The skill inventory
admits 65 leaves. The real source gate covers 509/509 active text consumers with
zero errors; all 183 current design-manifest entries match. The pinned secret
scanner passes its healthy/fault/restored/disposition controls and both retained
history and working-tree scans. Both workflows pass actionlint, ShellCheck and
pedantic offline zizmor with two healthy and three rejection controls. The focused reviewer controls are corroboration,
not additional product coverage. Earlier failed original-source regressions are
retained as the causal basis, not counted as healthy passes.

Coverage limits: not every assertion, historical screenshot or unchanged vendored
upstream line was audited. The HTML protocol switch's handling of manually entered
default ports has no located explicit v0.4 preservation contract and was not
promoted to a confirmed defect. No Cargo/native/rendered product replay, current
full dependency/advisory lane, critical-text approval or package/release result
follows. Historical GUI44 execution receipts retain their original input maps;
new source/checker bytes require fresh admission at the next configured product
checkpoint. The archive and secret repairs do not themselves clear hosted checks.

### Final documentation and hosted-build follow-up

Corrected the eight production JSON seed/visitor `# Errors` comments that
described test-control preparation. They now identify actual decoding/type,
integer-range, text-policy, duplicate-key and shared resource-budget failures.
Independent source review confirmed that executable Rust is unchanged; the
509/509 text-source gate still passes with the same semantic fingerprint.

At `9606631`, hosted secret scanning and the security gate pass. The required
portable job then reaches compilation but cannot find `fontconfig.pc`. Its
ordinary host-native route already uses read-only OS mounts; it does not select
the optional, separately pinned Debian SDK. The workflow now installs Ubuntu's
authenticated `pkg-config`/`libfontconfig-dev` host prerequisites and checks
Fontconfig availability with a cleared environment. Product graph,
compiler and optional SDK pins remain. A fresh complete hosted portable result
was then required before merge; the later final-head and merge successes are
recorded above. This prerequisite repair supplied no Windows or packaged-product
qualification.

The workflow correction passes 24 security-helper tests, eight SDK controls and
the pinned actionlint/ShellCheck/pedantic offline zizmor checks over both
workflows, including two healthy and three rejection controls.

The first follow-up run installed Fontconfig successfully but the additional
partial-filesystem sandbox probe exited 139 before any product checks. Restored
the previously passing full read-only-root sandbox capability smoke check and
kept Fontconfig availability as a separate cleared-environment host preflight;
the ordinary verifier still owns its complete sandbox and product execution.
The setup failure remains a failed run, not evidence of product behavior.

## Rust data-flow audit and text-range lock repair — 6 November 2026

This bounded follow-up applies CHECK-19/20/24/25 and preserves CHECK-22's native
qualification boundary. It uses `qa-data-flow-analysis`, the CodeQL reference,
`qa-subagent-dispatch` and the concurrency/lifecycle skill. No formal, fuzz or
Windows product execution is authorized by this receipt.

**Custody and candidates.** Main was actively owned by another AI. The reviewed
snapshot is committed base `268598191a3a50a41bd51849daa9d0dfda2969b5` plus the
15 then-current uncommitted files, copied consistently into the isolated
`codeql-work/fixtures/rust-audit-20261106` worktree. Their SHA-256 identities are
in the external `codeql-work/results/rust-audit-20261106/candidate.json` receipt.
The repair is separately prepared on `codex/rust-dataflow-fix-20261106` in
`/home/david_osipov/NevroTick-rust-dataflow-fix`, based on that same committed
base. It does not include the other AI's dirty engine/policy work. The main
checkout/index was not edited, staged, committed, pulled or pushed by this audit.

### Reviewed flows and independent review

Three fresh-context workers performed complementary source reviews; all completed.
`rust_flow_protocol` covered wire/KE framing, request encoding, association receipt
and era/arithmetic/rounding. `rust_flow_engine_core` covered the real transport,
measurement/CLI outputs and Core history, principal/combination transaction,
readiness and modeled correction/rate receiving seams. `rust_flow_ui` covered
raw drafts, source submission, catalog publication, clipboard and native callback
consumers, then the selected AccessKit derivative. Their inspections were
read-only; they did not independently execute product tests or CodeQL.

- Packet bytes reach inert wire fields and checked numerical outputs. Association
  receipt refusal precedes pending-slot consumption. The engine has its own
  direct framing/measurement path: association guards are not barriers for it.
  The current engine has no runtime Core connection; observations remain
  unauthenticated and ineligible. No new defect was confirmed in these paths.
- Raw UI text reaches private bounded `RawText` construction only after field
  limits and character admission. Source edits check the current raw snapshot,
  route/modal/editor context and checked source construction. JSON/CBOR catalog
  admission is bounded/strict, with approval required before atomic publication.
  No new bypass was demonstrated in these paths. These source reviews do not
  close native clipboard, marshaling, receiving-service or production gates.
- A same-range COM comparison reaches the range's state lock twice, while range
  mutations can wait for that lock exclusively. This inherited dependency defect
  is corrected below. `rust_flow_protocol` independently reviewed the integrated
  repair and found no additional actionable defect, including in COM error
  ordering, distinct-state snapshot semantics, guard cleanup and regression scope.

### Confirmed inherited range-state deadlock

**7 November supersession:** this section records the earlier alias-only repair.
Its retained left-then-right contract for distinct owners is superseded by the
[distinct-range repair](#distinct-range-lock-order-repair--7-november-2026)
below. Historical tests and candidate identities retain their original scope.

In the retained `accesskit_windows` source, `Compare` could take two read guards
for the same state when both interfaces identify one range. `CompareEndpoints`
explicitly recognized that identity and still acquired the same lock twice. A
writer queued between those reads blocks the second read; the first read prevents
that writer completing. A waiting range mutation can also retain a tree read
guard, delaying later tree updates. The pinned Rust 1.99.1 source selects the same
writer-preferring futex lock for Linux and the selected ordinary Windows target.
This is the interleaving documented by [Rust's RwLock contract](https://doc.rust-lang.org/std/sync/struct.RwLock.html).
The pinned COM implementation advertises agility; apartment serialization is not
an established exclusion. No actual Windows deadlock was executed.

Both native consumers now use the same small `range_state::with_read_pair`
helper. Identical state owners provide one guard to both comparison operands;
distinct owners retain both guards throughout comparison and the previous
left-then-right order. Fallible implementation casting, context checks, invalid
endpoint errors and comparison of old weak endpoints remain at their original
owners. Acquisition failures skip comparison and release earlier guards. Native
callers preserve the existing poison-failure policy. No new COM or action
authority is supplied by the helper.

The exact helper is included by the existing GUI AccessKit ingress test. The
queued-writer regression uses real shared locks: it holds the first read, starts
a writer and observes reader exclusion with a bounded `try_read` probe. An
erroneous second acquisition returns a failure instead of hanging the runner.
An isolated helper variant retaining the original two-read sequence compiled and
passed its healthy comparison control, then failed this regression with two
acquisitions instead of one (exit 101). The repaired helper passes that same case.
This is behavioral evidence for the shared acquisition algorithm, not a native
COM reproduction or an execution of the complete original Windows methods.

Source/licence admission now accounts for the one new original GPL-3.0-only
helper and 27 derivative files. The original AccessKit revision, archive and
source-map identities, licences, package graph, features and Windows-only
normal dependency role remain fixed. The independent missing-helper rejection
and existing preserved-source/grant rejection controls remain active.

### CodeQL observations and limits

Local admission passed for CLI 2.27.3 and `codeql/rust-all` 0.2.24. A fresh
`/work/databases/rust-audit-20261106` database extracted the frozen dirty candidate.
The function inventory selected 2,983 functions in 95 source files across all six
product crates, including test/inactive-code scope rather than an exclusively
production denominator. A separate endpoint inventory returned 20 functions;
archived measurement, raw-draft and AccessKit text source bytes matched the frozen
files. The default extraction is the host/all-features/test-cfg configuration,
with dependency signatures, not a Windows or full dependency-body qualification.
Toolchain-discovery and macro-expansion warnings remain coverage gaps.

The existing interprocedural control query was re-executed on its owned fixture:
the positive input-to-sink route through `relay` produced one row and the constant
clean caller produced none. This qualifies that control, not product analysis.
The product global selector query exceeded its request budget and closed the MCP
transport. After reconnecting through the same guarded launcher, a narrower
same-callable selector diagnostic compiled but execution was killed (exit 137;
cause not established). It produced no admitted selector/path results. Further
local-flow work was interrupted after that failed prerequisite. A second offline
extraction with an independently admitted copy of the 534-package vendor cache
also hit the unchanged 600-second deadline and remains unusable. The temporary
CodeQL Cargo configuration was restored; tool budgets/policies were not weakened.
These incomplete stages establish neither absent flow nor absence of defects.

Separately, GitHub's current hosted analysis **2112729222** scans the exact
committed base `268598191a3a50a41bd51849daa9d0dfda2969b5`, with CodeQL **2.27.4**.
Its SARIF has **16 Rust results**, all critically inspected against six
byte-identical frozen/base files. The 15 dirty snapshot files are outside that
hosted candidate. The live API reports zero open Rust alerts, which describes
alert disposition and does not erase those results or establish a clean scan.
The connector lacks scanning-report reads, so the read-only GitHub API supplied
the analysis/SARIF; no alert disposition or suppression was changed.

| Hosted results | Current source-to-sink assessment |
| --- | --- |
| Two AES-SIV hard-coded keys | Public known-answer material inside unit/integration tests; the actual staged API takes its caller's key. No product graph edge to these separate tool workspaces. |
| CNG AEAD zero-initialized nonce | Test-only Wycheproof storage; all 12 bytes are overwritten from the case nonce before encryption/decryption. |
| CNG TLS 1.2 zero-initialized nonce | Both contiguous nonce spans are overwritten from the session IV and checked record nonce before `open`; TLS 1.2 is also disabled in the declared lifecycle cohort. No constant nonce reaches the reported sink. |
| Four state-guidance path results | All are inside `#[cfg(test)]`, from private temporary storage to an exclusively created fixed-name/PID witness and assertion reads. The configured runner enforces private temporary storage; they are not CLI input paths. |
| Eight engine runtime-boundary path results | Test-only private temporary capture directory; creation must succeed exclusively before ownership, stdout/stderr names are fixed, reads are bounded after child exit and cleanup deletes only those owned files/directory. No peer-provided path or authority crossing was demonstrated. |

No actionable vulnerability was confirmed from these 16 detections under their
current scopes. The independent source/lock review found the inherited range
comparison defect above; it was not a CodeQL-reported discovery. Hosted analysis,
local inventories, fixture controls, failed product flow queries and behavioral
repair evidence remain separate. Raw SARIF, comparisons, query hashes and BQRS
are retained in the external evidence directory. On 7 November, authorized WSL
cleanup retired six verbose evaluator/tuple/performance traces from the three
failed or interrupted `LocalSelectors`, `selectors` and `LocalFlow` jobs. Their
commands, timestamps, all 89 warning lines and failure context remain in
`dependency-refresh-20261106-v1/q1-space-preflight-v2/codeql-traces.json` under
the same external NevroTick evidence store, with deletion results in that
directory's `execution.json`. Unique source, queries, meaningful failure receipts,
successful result artifacts and hosted SARIF were preserved. Per-predicate and
performance replay detail was discarded; no failed job became a flow result or
qualification pass. Active CodeQL services and their caches were not changed.

### Executed verification and remaining work

The admitted pinned compiler ran the exact existing GUI ingress integration-test
source directly as a focused test binary in the configured read-only, offline
product sandbox. All 11 tests passed (three range-state and eight existing value
admission tests), with no ignored cases. The same source passed Clippy with every
current workspace Rust/Clippy deny rule. This focused direct compilation supplies
neither a full Cargo workspace pass nor Windows target/COM qualification.
Python controls passed: 14 AccessKit path-patch, 28 Slint dependency-profile and
118 product-verifier tests. Rust formatting, exact canonical policy admission,
all 27 derivative-file hashes and `git diff --check` passed. The UI text gate
also passed 509/509 active consumers with its unchanged semantic fingerprint.

Retained evidence is outside the skills pack under
`/home/david_osipov/.local/share/nevrotick/codeql-work/results/rust-audit-20261106/`:
`range-checks/report.json` records command/tool/source identities and the
RED/healthy/GREEN results; individual raw outputs remain beside it. The patch
notice records the helper's purpose, grants and native limitations.

The main AI should integrate only this bounded repair, reconcile the existing
`policy/ui-m0-dependencies.json` derivative hashes and the canonical policy anchor
with its concurrent engine graph edits, then run the affected integrated Cargo
and Windows cross-compilation rows. Native self-comparison/concurrent-mutation
and continued tree-update cases remain in CHECK-22's existing qualified Windows
lane. This audit lifts no Windows, fuzz, storage, GUI-integration or release hold.

### Commit integration — 6 November 2026

The owner requested committing this repair into main. Integration is based on
`cb223c57efb292f3038fc1fd84e1666dcd490a5a`, which already commits the separate nominal-engine
measurement work. Only the AccessKit derivative inventory/allowlist and the
canonical policy anchor are reconciled with that newer dependency policy; its
engine edges, packages, features, grants and manifest/lock identities are retained.
The initial audit receipts above retain their original candidates and limits.
Further local CodeQL analysis is a separate continuation, not a retrospective
pass for the failed product queries. No native Windows or formal execution resumes.

### Cloud continuation — 6 November 2026

The owner stopped local analysis because resources were low. The reviewed runner
corrections and portable queries are carried into active main; the other AI's
rational-seconds/engine work is preserved separately. The
[cloud handoff](codeql-cloud-handoff.md) is the next execution entry point.
Local product extraction/import and all twelve endpoint expectations passed;
the local data-flow evaluation ended with disk exhaustion, and global/negative
query execution remains incomplete. No completed-flow, native or release pass is
established by these setup results. Do not restart local analysis from this note.

## AccessKit password-disclosure applicability — 6 November 2026

The dependency refresh independently reviewed AccessKit
[PR841](https://github.com/AccessKit/accesskit/pull/841) and exact commit
[`d62a49614ffbb0d85ce2d34e0340df711eb86e46`](https://github.com/AccessKit/accesskit/commit/d62a49614ffbb0d85ce2d34e0340df711eb86e46),
included in upstream `accesskit_windows 0.35.2`/`accesskit_consumer 0.39.2`.
The substantive safeguards are in the consumer: mask unmasked password values
and text ranges, suppress word starts and normalize character metrics. The
Windows adapter change itself only replaces its password-role predicate.
Upstream still assigns the toolkit responsibility for supplying masked text;
its repeated-character heuristic is not a complete secrecy guarantee.

**Current disposition: no concrete affected NevroTick password path found.**
The selected Windows entrypoint runs the compiled Fluent Slint UI. Its seven
code-owned editable fields are source label, host, port, source search, custom
minutes and two helper identities
([field owner](../crates/nevrotick-ui/src/ui_drafts.rs)). All use
[GuardedLineEdit](../crates/nevrotick-ui/ui/guarded-line-edit.slint), which exposes
no input-type selector and leaves the stock `InputType` at its Text default.
Inspection of all 33 maintained `.slint` sources found no password-mode binding
or password/credential control. Input/catalog text cannot choose that code-owned
control type. The existing generated `app.rs` contains stock password-icon
branches, which does not establish an application password field; it was
inspected without rebuilding or claiming a fresh source-to-generated binding.

The Slint 1.18.1 AccessKit emitter source also overwrites a text input's value
with its display-derived text before layout lookup and derives text runs from
that displayed layout; `RenderString` masks text in password mode. This is
source evidence for toolkit-side masking, not native leakage qualification.
The older selected consumer 0.38.0 still writes supplied values/text runs without
the new defensive masking. Our local Windows adapter's value getter calls that
consumer, and its text-range `GetText` calls the consumer's range writer. The
existing local SetValue admission, interface-type and range-lock repairs address
different paths and must not be described as password-output protection.

Keep the present local 0.34.0 patch. Selected `accesskit_winit 0.33.2` requires
Windows `^0.34.0` and AccessKit `^0.24.1`; Slint 1.18.1's core also selects
AccessKit `^0.24`. Upstream Windows adapter 0.35.2 instead requires AccessKit 0.25.2,
consumer 0.39.2 and hashbrown 0.17. There is no newer 0.34.x release. Substituting
0.35.2 is an incompatible family/source migration, and that source still lacks
the independent NevroTick ingress/type/lock repairs. This review selects no bump
or backport and changes no licence grant: original GUI/added local helpers retain
GPL-3.0-only; upstream dual MIT/Apache material and additional notices retain
their existing separately selected terms.

**Trigger and owner:** before the GUI owner introduces a password/credential
control, reveal mode, or service-secret value/text-run producer, reconcile
toolkit and consumer masking at that actual producer under existing GUI security,
CHECK-22 and privacy owners. Independently challenge value, text-range and
changed-value/metrics outputs with secret and ordinary-text neighbors; do not
rely solely on a Password role or the upstream heuristic. Qualify the actual
selected Windows/renderer/UIA path when its existing execution gate permits.
The present source finding adds no UI-M0 blocker and lifts no D1–D3, Windows,
backend, package or release hold.

Exact upstream response and a compact source/hash review are retained under
`/home/david_osipov/.local/share/nevrotick/dependency-refresh-20261106-v1/direct-research/password-applicability/`.
This assessment ran no Cargo, native Windows, UIA, solver or product disclosure
test. Reassess after relevant control, toolkit, consumer, profile or secret-flow
changes; the current absence of a password producer is not a general dependency
security certification.


## BH-NATIVE-01 popup cleanup repair — 7 November 2026

David authorized analysis/repair of the supplied logic-bug handoff. Independent
source review confirmed the conditional failure-accounting path: `DestroyMenu`
returning zero became a drained ordinary failure, allowing later cleanup to be
acknowledged without that negative result. No actual leaked handle or native
failure was reproduced.

The actual destruction result now enters the private sticky bridge cleanup
acknowledgement before transient notification. Failed destruction returns the
existing cleanup error; a later successful call cannot clear uncertainty. The
popup entry rejects before another allocation. Existing worker completion,
`try_finish`, `cleanup_confirmed` and Slint `poll_stop` all retain that failure.
Ordinary creation/build/foreground errors remain distinct when destruction
succeeds. No destructive retry, new unsafe block or FFI argument change was added.
Two authored portable tests cover failure/drain/restoration/later-success and a
successful neighboring destruction. They have not executed.

Independent reviewer `bugfix_independent_review`, created with `fork_turns="none"`,
completed source review through the actual popup/worker/host stop chain and found
no material repair defect. A subsequent formatter-only signature change leaves
its behavioral conclusions unchanged. Current source hashes:

- `src/native_tray.rs`: `0ffc9a81df1f418400cead00448b94d517c0992b34e1e388c38e917fc42a8ea2`.
- `src/native_tray/windows.rs`: `14cd1bc3b46c4e7596a29b8344a4ddb7e38c13aef80f0db102a35ea837d8bbca`.

Evidence is retained under
`/home/david_osipov/.local/share/nevrotick/dependency-refresh-20261106-v1/`.
`bughunt-native-source-controls-v1.log` passes14 Python source-custody controls,
not Rust/native behavior. `bughunt-format-v1` retains its formatting-only failure;
`bughunt-format-v2/verification.json` passes admitted boundary controls and full
workspace formatting on377-input `44509d32073d69ea61a30ae4da9c0e838c8c02aa9102d8d90f4ec84d468ce482`,
with unchanged source/tool/vendor bookends. No compiler/test pass follows from
formatting. The working tree and existing staging remain separate; nothing was
staged, committed or pushed by these repairs.

**Still unqualified:** GUI compiler/Clippy/portable Rust tests lack the admitted
host SDK here: read-only preflight found no Fontconfig/Freetype pkg-config entries
or development headers; the retained private Debian13 SDK is not qualified for
this Ubuntu host. No direct-Cargo or altered-SDK fallback ran. Native Windows
execution remains held. When admitted, exercise the real popup-to-worker-to-host
stop chain with controlled failed destruction, healthy wake/subsequent cleanup,
blocked further popup allocation and failed final cleanup acknowledgement, plus
a successful-destruction neighbor. Observe actual USER resources separately.
This source repair lifts no UI/native/package/Windows hold.


## Distinct-range lock-order repair — 7 November 2026

David supplied the remaining-source audit on historical5ef9853 and requested
continuing the bug-fix workflow. Its private `/tmp` artifacts are absent here;
those reported experiments were not treated as current execution. A fresh
read-only reviewer and a separate repair owner inspected the actual unchanged
4427ab42... helper, active `Compare`/mutation paths, cloned same-context ranges,
pinned std futex backend and generated COM agility. Opposite comparisons could
retain different first read guards while queued writers exclude their second
reads. Context tree read guards do not supply serialization. This is distinct
from the earlier same-lock alias repair; no Windows hang was reproduced.

The helper now detects aliases first and uses one guard. Distinct live owners
are acquired by increasing address, with both guards retained through the single
comparison and values restored to original left/right callback order. Addresses
supply only a temporary lock order, never COM/persistent identity. Acquisition
failure skips comparison and releases earlier guards; callback unwind releases
both. Caller casts, same-context/endpoint checks, poison policy, dependency graph,
features, versions, licences and Windows-only role remain unchanged. No unsafe
code, cloning or snapshot replacement was introduced.

**Actual RED/GREEN:** the isolated Linux fixture uses the exact std-only helper
source, the re-admitted shipping1.99.1 compiler and existing verifier sandbox,
cleared environment, read-only inputs, bounded output/processes and60-second
outer command limits. RED retained the actual original production prefix and
added the independent tests: compilation succeeded, seven tests executed, five
passed and exactly the two new acquisition-order assertions failed at native101.
The raw wrapper retained `incomplete` because nocapture panic diagnostics broke
its row parser. Separate `red-v1-reviewed.json` adjudicates the complete raw
records without replacing that receipt or rerunning the tests. An independent
reviewer checked those exact failures and accepted behavioral RED. Assertions
following the first queued-writer failure were not executed in RED.

After repair, green-v3 passes all seven ordinary and seven optimized tests,
workspace-equivalent Rust/Clippy deny rules, formatting and both Windows-target
compiler/Clippy metadata checks with the full configured flag vector. No linking
or Windows execution occurred. Cases cover both operand orientations, physical
acquisition-rank poison, first/second acquisition failure, simultaneous real
protection, alias queued-writer behavior and callback unwind. The forced opposing
writer probes deliberately refuse their second nonblocking acquisitions and
verify common first-owner selection; they do not demonstrate successful blocking
COM comparisons under actual native contention. The healthy noncontended helper
controls preserve callback values/order. Source/tool/driver bookends are unchanged.
Green-v1 retains a formatter failure; green-v2 retains seven ordinary passes and
test-only Clippy failures, subsequently repaired with fallible setup and two
reasoned, narrowly scoped intentional-panic expectations. No failed attempt was
relabelled as a pass.

Evidence root:
`/home/david_osipov/.local/share/nevrotick/dependency-refresh-20261106-v1/bughunt-distinct-range-v1/`.
Final helper SHA256 is
`cb6bb3924d2e6bd99edf7269b2ab6ec59ac42bed9313579f1ba6108b5497b473`;
patch-notice SHA256 is
`907b63541dd48cb12b14e8c66d0780176c174e25d25fe230e093a5c629f03b7e`.
Fresh-context reviewer `accesskit_pair_independent` independently reviewed the
contracts, RED records and final repair/test changes; it ran no jobs or edits
and found no additional actionable defect. Actual native scheduling, compatibility,
full-GUI coverage/mutation, resources and teardown remain open CHECK-22/27 work.
The full Slint build remains subject to its SDK/native holds; this std-only
control establishes no full GUI, package or release qualification.

**Source admission integrated:** only the helper and patch notice changed within
the27-file local derivative. Original archive/revision/source-map/grant fields,
modified-file allowlist, registry identities, lock/manifests and selected
features/roles remain unchanged. The derivative map and code-owned policy pin
were rebound; canonical dependency-policy digest is
`cbce0fe93225659982120df573e98a1276155f2a9f5c11af7c02a8e45885cdb5`.
`source-adoption.json` retains the exact delta and377-input current map
`f6764d23bc6169c6d9d18be6ce4f83de3e4326342efa987294b7d98f9593cfdb`.
Python controls pass14 AccessKit-patch,28 Slint-profile,120 verifier and51 engine
consumer cases. Prior numeric/native receipts keep their executed candidates;
rebinding supplies no new Rust coverage/mutation score. No commit/push or native,
formal, fuzz, storage or runtime-policy waiver follows. Resume the existing
product queue and its pending N1 contract review after this bounded repair.


**Concurrent guidance integration:** HEAD advanced externally fromef3c0ab to
c8df999, changing six testing-skill guidance files. The coordinator read the
applicable testing-contract/index delta; meaningful-repair RED/GREEN and existing
qualification boundaries remain compatible with this work. All377 tested/adopted
product input hashes remain identical. The index was also updated externally;
its new staged state was preserved, not rolled back. This agent issued no stage,
commit or push. `closeout.json` records both HEAD/index identities and scoped reuse:
after helper execution only the unused Slint canonical-policy pin changed among
its Python helper inputs; the actual Rust helper/config/compiler/tool bytes stay
unchanged. Current source admission and consumer controls are separate fresh
checks. These are bounded source/host results, not a new full-product score.


## Text-inventory checker repair — 7 November 2026

The [current tooling follow-up](codeql-cloud-handoff.md#local-text-inventory-and-analyzer-output-repairs--7-november-2026)
records the long-spacing live-control omission, actual full509-ID RED/GREEN,
85 passing text-inventory tests and the real509/509 CLI result. Header parsing
now retains named/live control custody under existing source work limits. Source
checking grants no translated-consent approval, rendered/native/accessibility
pass or new UI scope. The current helper/candidate and retained failures are in
that same record; no additional implementation plan or execution waiver follows.

## AccessKit inclusive word-endpoint repair — 7 November 2026

Accepted the fourth remaining-code review's navigation finding after reproducing
it against the actual `accesskit_consumer` 0.38.0 public API. A valid 256-character
run admits its inclusive endpoint, but `backward_to_word_start` narrowed that
`usize` position to `u8`. The multiword endpoint returned 0 instead of 254.
This is a text-navigation correctness defect under CHECK-22, not demonstrated
memory corruption or a privilege crossing.

The [local consumer derivative](../third-party/accesskit_consumer/NEVROTICK-PATCH.md)
widens the word-start keys before binary search. Root Cargo patch routing and the
lockfile select that derivative. Exact-start previous-word semantics, ordinary
cross-run fallback and input limits remain. Original archive members, immutable
revision/checksum, original manifest and MIT/Apache notices are retained; the
eight new original Rust regression cases carry their separate GPL-3.0-only grant.

Evidence: `/tmp/nevrotick-review-fixes-20261107-z36bdzau/`. The initial fixture
compile error, E0716, is retained as setup failure, not behavioral RED. The corrected
REDv2 fixture compiled, then failed four intended assertions while four neighboring
controls passed. Unchanged test bytes pass after the causal search repair among
all 213 library tests in both ordinary and optimized Linux builds on Rust 1.99.1.
Doctests selected zero tests and supply no additional coverage. Cases include
endpoint 256/neighbor 255, exact word starts, document start, a single word,
word offset 255, UTF-16 surrogate pairs and a second run's actual origin.
The configured namespace boundary control passed; source/vendor mounts stayed
read-only, dependency archives matched their locked checksums, and no host
network, Windows UIA/COM/Narrator or Slint layout execution occurred.

The [dependency admission follow-up](s0.1-source-readiness.md#accesskit-consumer-local-source-admission--7-november-2026)
records the three-patch graph. Vendored packages are excluded from workspace-member
test selection: before changing/removing this consumer patch, run its named tests
in a separately admitted pure host scope with explicit consumer package selection,
ordinary and optimized builds. The existing full GUI command matrix is unchanged;
this repair adds no portable-row admission shortcut or zero-doctest waiver.
Native caller behavior remains with the existing admitted Windows/accessibility
owner. Historical GUI receipts do not qualify the modified combined candidate.

Independent fresh-context review, `review_two_dependency_repairs`, accepted the
scoped correction without finding an introduced defect:

> Independent read-only review found no introduced defect in the consumer correction. The non-narrowing search preserves previous-word semantics at exact starts and the existing cross-run fallback. Eight valid public-API cases retain independent literal expectations, including endpoint 256, neighboring positions, offset 255 and UTF-16 surrogate pairs. Raw REDv2 evidence records four behavioral failures with four healthy controls; unchanged regression bytes pass in the ordinary and optimized 213-test GREEN snapshots. Final source hashes match those snapshots; these results qualify portable consumer behavior only.

### Bound notification attempt hardening — 14 November 2026

Owner explicitly requests tightening the local notification admission/completion
API under the existing [three-interface coordinator child](engine-transport-pilot.md#owner-requested-api-relationship-hardening--14-november-2026).
A private affine guard must bind the actual session and immutable prepared notice;
preparation abandonment remains reusable, while every actual Show attempt stays
spent, including uncertain acceptance/unwind. Preserve existing native checks,
activation/privacy/cleanup and fixture-only behavior. This source child lifts no
UI-M0/D1–D3/native/backend/package hold and supplies no new display or production
notification capability. Portable tests and Windows-source compilation must be
reported separately from actual Windows execution; the implementation and checks
remain unqualified until their current source is executed/reviewed.

The integrated source child now passes all nine selected portable notification
tests and GNU all-target Clippy; Windows-target UI Clippy in WSL also compiles the
actual changed native caller. Private-owner compiler controls accept legal guard
use and reject removed unbound completion (E0599) and simultaneous session loans
(E0499). Preparation remains unspent, while accepted/indeterminate/unwinding Show
callbacks consume the exact bound notice once; another session stays independent.
See the coordinator's 603-input `902f133b` source, raw results, independent review
and preserved holds. No native Show, Windows cleanup, accessibility, release or
production-incident qualification is claimed; fresh applicable per-file metrics
remain with the existing GUI owner.

### Structural equality and combined tray finish — 14 November 2026

The owner's [additional handoff](engine-transport-pilot.md#additional-contract-and-integration-handoff--14-november-2026)
authorizes local H02/H06 contract work. RestoreToken keeps generation plus
Arc allocation identity, with exhaustive field decisions. NativeTray now returns
one latched observation: Pending, CleanupConfirmed retaining the existing worker
result, or CleanupUnconfirmed retaining that result/custody refusal and its cause.
The sole Slint Stop consumer handles this closed observation without a second
cleanup query. Operational Native failure with confirmed cleanup still permits
the existing cleanup barrier; panic/destructive failure never fabricates an ack.
Missing-worker refusal does not imply a join. The old generic latch's u8 fixture
is replaced by cases through the actual typed tray latch/classifier. Preserve
the notification barrier, finite wait, effect custody and all native/UI holds;
source compilation/portable cases supply no actual Windows cleanup pass.

Current `1cbddfb3` source passes GNU UI Clippy, Windows-target UI Clippy and all
13 selected portable tray tests. Actual RestoreToken field addition fails at both
comparison consumers and compiles after an explicit field decision. The current
terminal classifier preserves operation/cleanup distinctions and sticky outcomes;
its exact native producer and Slint consumer compile for Windows. No Windows
execution, AppVerifier/PageHeap, UIA, cleanup or release acceptance is inferred.

### Preview admission contract controls — 23 November 2026

CR-01 and CR-03 cover the selected preview seams under CHECK-25. The fixture
`UiSession::update_preview` propagates the typed model error before returning
a reset, and `PreviewModel::update_selected` publishes the selected row only
after `SourcePreview::parse` succeeds. The checked constructor bounds each
field before allocating a Garde report and copies the same validated borrowed
label and host into private owned fields. In the Slint path, Submit binds the
current raw draft to the current editor target, then calls `SourceDrafts::add`
or `edit`. Both use `DraftSource::parse` and check current identity uniqueness
before publishing an accepted change. The callback updates accepted projections
and editor ownership on success. Refusal retains the accepted rows and presents the
bounded error with the raw draft still available.

Under the Rust 1.100.0 GNU sandbox, the exact model and draft source copies
passed five preview tests, twelve draft tests, three doctests and Clippy with
the reviewed Garde 0.23.0 derive-only dependency closure. A legal external
consumer compiled and ran. Direct external construction received E0451 and
mutation received E0616. Separate ordinary same-crate sibling controls received
E0616 at the `SourcePreview` and `PreviewModel` private field writes, with a
compiling checked sibling. These scopes cover callers outside the model owner.
Descendant access and code within the defining module remain source-review
obligations.

Three runs called the actual constructor, fixture
update and source-draft Edit. The original refused `" bad"` with
`InvalidLabel` and admitted `"Sample"` and `"Sentinel"`. A Garde-only rule
sentinel additionally refused `"Sentinel"` at the same consumers. Omitting
the real validation call from that specimen compiled under denied warnings
and made both previously rejected labels reach the committed state. Rejection
preserved the accepted model and draft inventory. The focused generated Slint
callback test stages `" bad"` successfully as raw text and verifies that Submit
refuses it, preserves accepted rows and selection, and leaves the editor open
with the same raw draft.

The actual default GNU UI package passed package formatting, Clippy for its
tests and 25 tests across preview, source drafts, fixture presentation and
generated Slint bindings. The presentation suite includes seven tests with
the actual `UiSession::update_preview` failure and success paths. The guarded
run admitted the exact vendor inventory and selected GNU graph, then compiled
and exercised the generated Slint callback with Slint 1.18.1 on its public
software platform. An isolated run removed the leading-space rule from the
actual constructor's label validator. The same generated callback test ran
and failed its accepted-row equality assertion after publishing the bad label.
The supervisor restored the original bytes and rechecked the complete source,
tool and vendor identities. Windows-target and native UI behavior retain their
own evidence requirements.

The source control base is commit
`70586c24ba2ebad6d531db6be5e6fa669c72625d`, tree
`96ff3089ff1fc528278759894ec892838203bfd9`. The only product-package overlay
is the callback test, SHA-256
`3d092adc244bd975742d2995f8e04469be8e29d4641e943376400a788ab97970`.
The 651-input UI snapshot digest is
`f69e6d16abf1914f1840748a550f4684edfe7631c8f7c6039a37884d18f808db`.
The test and Clippy-generated `app.rs` copies both hash to
`d0d88a132e9e6405625dcea4dd22946ca745f9b7e40daf18516d66a80d15c038`.
The `slint-controls.json` receipt, including setup attempts retained alongside
it, is under `~/.local/share/nevrotick/preview-admission-20261123.GGlhxCrZ/`.
Its SHA-256 is
`f8f851731ba6700fa4147927fc1d87d9833da6a0b19ae4a056845eb2cf47a50f`.
Mechanism and sibling privacy receipts in the same directory hash to
`bc53c51277d01cd7e86c87b208d011ca667df9df79e1571725233bb20a27d5fe`
and `2887695bed2ff3525a0dae9ebbcf00afafc6fb7ac768ba149cf682ce128b065c`.

The follow-up source report includes `SourceDrafts::from_baseline`, which
retains the checked path from fixture startup and recovery. Independent
review traced both callers and confirmed the capacity, validation and
publication order. The [build record](build-optimization.md#bind-preview-exceptions-to-their-reviewed-seams)
retains the selected syntax controls and exact exception checks.

This checkpoint deferred H10 to the next native notification boundary edit.
See the [sample notification edit](#keep-the-windows-sample-toast-local) for
the type-level warning and remaining checks through the actual Windows wrappers.

### Private Apartment trait controls — H11, 23 November 2026

S0.5 and CHECK-25. `WindowsToastPort::open` obtains the private `Apartment`
on the UI thread. The port retains it as its last field so its own COM interfaces
drop before the guard's matching `RoUninitialize`. The trait controls apply to
[the actual Apartment definition](../crates/nevrotick-ui/src/native_notifications_windows.rs)
within that production module. This makes the affinity marker decisive even when
other fields of the containing port carry their own restrictions.

For replay, freeze the product inputs and use the
[product verifier](../scripts/verify.py) to admit tools, the vendor inventory
and the default Windows target graph. Select the `dependency-metadata-*` and
`dependency-tree-*` entries from `commands("windows", schema_version=3,
patched_packages=tuple(p["name"] for p in policy["patched_packages"]))`.
These commands use `cargo metadata --frozen --offline --format-version 1
--filter-platform x86_64-pc-windows-msvc` and the admitted workspace and
per-package `cargo tree` selectors. Apply the verifier's metadata, tree and
selected-graph validation before compiling. In its network-isolated sandbox,
preserve the target flags and check the actual Windows library with

```sh
cargo check -p nevrotick-ui --lib --target x86_64-pc-windows-msvc \
  --frozen --offline --jobs 3 --message-format=json
```

Begin by appending the healthy case at the end of the notification module in
the owned copy.

```rust
const _: fn() -> Result<(), NativeFailure> = || {
    let on_owner_thread: Apartment = Apartment::open()?;
    drop(on_owner_thread);
    Ok(())
};
```

Compile that copy first. Append each following block to a separate copy of the
healthy specimen.

```rust
const _: () = {
    /// Require exactly the selected capability from the actual Apartment.
    fn require_apartment_send<T: Send>() {}
    let _: fn() = require_apartment_send::<()>;
    let _: fn() = require_apartment_send::<Apartment>;
};
```

```rust
const _: () = {
    /// Require exactly the selected capability from the actual Apartment.
    fn require_apartment_sync<T: Sync>() {}
    let _: fn() = require_apartment_sync::<()>;
    let _: fn() = require_apartment_sync::<Apartment>;
};
```

Require E0277 at the `Apartment` bound in each copy, with `Rc<()>` named
in the trait obligation. Then replace `PhantomData<Rc<()>>` with
`PhantomData<()>` and remove the newly unused `rc::Rc` import within each
negative specimen. Each must compile under the same lint policy. Restore the
original bytes and verify the source, tool, target library and vendor identities
against their inputs. These are type checks of the owner and its compilation
configuration. Native COM calls and shutdown completion need native evidence.

The Rust 1.100.0 default MSVC cross-check on commit
`70586c24ba2ebad6d531db6be5e6fa669c72625d` and tree
`96ff3089ff1fc528278759894ec892838203bfd9` passed all five controls. The
legal case exited 0. Send and Sync each exited 101 with one E0277 at the
intended owner-local bound. Each marker-erasure case then exited 0. The
first Send erasure attempt failed on the unused `Rc` import, and the
replay removed the import without changing warning levels.

The 651-input product snapshot hashes to
`1ab2565c690fd38903b6c4c3dafbc19562178627397067da74e30fdd46ba5905`.
The actual notification module hashes to
`10f73a7addcbbd5b3145ec2650eae30f014bd0571c754e9d273cdf5e44196efe`.
The selected graph and 45-file MSVC target-library inventory hash to
`48c0ab19e6d1033aa91f84936f72427b324bdae1d8fe806f2ad6c5e5a156da9a`
and `30e5e4dfeea950fdaf44161aa53b3678a4b4b539e53df223326d06c9d8d4cddb`.
The runnable `check-apartment.py`, both attempts and the final
`h11-apartment.json` are in
`~/.local/share/nevrotick/apartment-h11-20261123.UkUUtURf/`.
From the checkout, pass the retained driver to `python3 -X dev -Werror -B`
with two new private directories as arguments, first for receipts and then
for scratch. The driver replays the frozen candidate above.
The final receipt SHA-256 is
`eafe9a6b0ee09733770ae67aec6ba490e64171882885b206c1e6f6f239a8b0a1`.

## Require the Windows desktop image-load policy before Slint — 23 November 2026

W11-W10, S0.6/P6, WIN-3/WIN-4 and CHECK-16/18/20/23/26. The actual
Windows `main` reaches the image-load guard through `run_native` and
`create_native` before native backend selection. It reads the current policy,
adds the three required enforcement bits when needed, and checks the effective
result. Already enforced settings require only a query. The guard preserves
inherited recognized bits and refuses a native error, unknown flags, or missing
effective settings. Refusal reaches the native entry point without initializing
Slint. The portable fixture constructor does not apply a process policy.

The Rust implementation, contracts, Windows-UI security and QA checks
reviewed the fixed policy and the actual startup caller. The private Windows
adapter keeps the existing GUI dependency graph and GPL-3.0-only boundary.
The Kernel32 declarations use the pinned binding/SDK ABI and fixed current
process and DWORD layout. The source controls distinguish omitted, deferred,
and ignored startup checks. All 15 source controls and seven portable guard
tests passed. The directed incomplete-mask control failed at the intended
missing-bit assertion while the healthy neighbor passed. It carries zero
generated mutation credit.

The exact source-linked x64-v3 fixture exercised one native setter and
readback in a fresh inert process in offline Windows Sandbox build 26100.
Its baseline lacked at least one required enforcement bit. The process
observed all three enforcement bits and its inherited flags after the call.
The child, both streams and the mapped input hashes were checked before
export and retirement. Receipt SHA-256
`32143bcfa1fcf91d44f4d1da181fcc1de98f3f5b43e922f80a28777484a61dd8`
is retained in `~/.local/share/nevrotick/ui-image-policy-native-fh7gxyj6/`.

The configured Windows `default` row on tree
`738d097b3eeaeb84d2de3f2db35e2e50eed03ef9` passed all 35 lanes, including
the pinned graph, MSVC compiler, all-target Clippy, release UI link and
MSIX inspection. Independent PE readback found the setter and getter in the
actual release UI imports. The build receipt SHA-256 is
`11a7754ad9e745f7e2d513eb033abba09c3e566240fd305ea433f1e38a79b452` under
`~/.local/share/nevrotick/ui-process-policy-windows-pzaj1r4j/`. The first
cross-build was cancelled before a receipt when the initial local lint check
reported missing contract sections. The final build used the remaining
allowance and retired its scratch. Independent source review checked the
startup, inherited/error paths, ABI and exact fault oracles.

The registered adapter retains its 90% executable-line and 95% critical-file
mutation obligations. Actual Slint startup/compatibility, effective behavior
for remote images and System32 search, early static loads, structured failure
delivery, and packaged activation remain open. The selected local Low-label
case is recorded below. The other process profiles, signing and release retain
their existing owners.

### Require permanent strict handles before Slint — 26 November 2026

W11-W10/S6.1, WIN-3/WIN-4 and CHECK-16/18/20/23/26. Architecture
§15.1/15.4 requires separate GUI strict-handle qualification. The existing
startup owner now has a bounded child to require both documented fields
before backend selection. Initial word `3` needs no setter. Initial
`0`, `1` or `2` requires one exact `3` request and a fresh exact readback;
unknown flags and native or incomplete-readback failures must retain the
first typed cause and return before Slint. No weaker retry is permitted.
The ordinary portable fixture remains free of process-policy effects.
The private GUI adapter and GPL-3.0-only graph remain the owners; importing
the GPL-2.0-only native-platform crate is not selected.

The stage starts at `2026-11-26T16:15:54Z` and ends no later than
`17:20:54Z`, with 65 minutes total: 20 for source/focused controls/review,
25 for the unchanged configured Windows build, 15 for native controls,
and five for final readback/cleanup. Every setup failure, repair and
partial run consumes that same allowance. Root owns Python enforcement,
integration and the original offline guest; a private-worktree worker
owns only Rust startup changes and a separate worker prepares the inert
native capsule. Fresh-context review assesses the contract and combined
candidate independently.

| Stage and skill owner | Requirement, action and observable evidence |
| --- | --- |
| Rust/contracts, native UI and native-UI security | Fixed current-process DWORD ABI, checked word `3`, bounded typed first-failure propagation through the real startup caller, source-visible types and unchanged dependency/licence boundary. |
| Static, contract, unit and boundary QA | Actual source consumer refuses missing/ignored/deferred/late startup calls beside the maintained caller. Ordered literal native-call controls cover recognized and reserved words and every failed stage. A weakened effective-state guard must fail its intended case. Source enforcement is not a runtime proof. |
| Configured build and regression QA | Format the completed source before freezing. Re-admit the current default Windows graph, run every configured guarded-UI row and retain the exact PE/PDB/object/map and receipts. Use the corrected `Assets` input and admitted vendor/tool custody. |
| Native, lifecycle and package QA | A fresh source-linked process calls the production guard and independently reads effective state. The exact guarded GUI opens its fixture window, is observed under permanent strict handles and exits through its original close owner. Retain original process identity, streams, native result and retirement; no host clock, services, trust, signing or COM10 effects. |
| Independent review and final qualification | Inspect source, real consumer and native/artifact outputs. Preserve failures and missing observations. Record reached scope and next action in this existing owner, not a separate plan. |

The selected exit is the source/build/native startup child, not full UI
qualification. The registered startup adapters still require their 90%
executable-line and 95% critical-file mutation gates at their existing
qualification owner. Actual invalid-handle fault behavior, debugger/
Verifier conditions, ordinary-user and installed activation, complete
mitigation compatibility and deferred D1–D3 retain their own exits.
No generated mutation score, full accessibility pass or release claim
follows from directed controls or one successful fixture close.

The integrated source and bounded observations reached their selected
exit. The actual startup caller propagates the typed strict-handle
refusal before backend selection. Six new literal controls cover the
recognized words, all thirty reserved positions, every native failure
and fixed diagnostic text. The complete source-linked policy suite
passed 15 portable tests. Its private bit-zero-only effective-state
guard failed exactly the incomplete-word case, with fourteen healthy
neighbors. This supplies no generated mutation percentage. The actual
source checker passed all eighteen controls after its new missing-guard
case first exposed the prior acceptance gap.

The first source-control dispatch had an isolated-import setup failure;
explicit unittest discovery then reached the intended source rejection.
The first full Windows build caught two unsafe calls in one block in
the independent test query. Separating the borrowed pseudohandle from
the query preserved its semantics and warning policy. The corrected
candidate passed all 38 configured guarded default-profile Windows
rows. Its 778 source hashes match Main, and the exact UI/PDB/entry
object/map remain in the export. The earlier receipts and source-linked
suite remain attributed to their earlier test-helper bytes.

Independent review required stricter native result consumers before
execution: exact field sets and integer/Boolean kinds, complete normal
retirement, known image flags and coherent elapsed bounds. The original
readers accepted fifty invalid specimens among 171 data controls. The
bound corrected readers passed all 171, including nine useful healthy
neighbors and exact returned flag pairs. The leaf admission also binds
the coordinator's observed producer exit zero and completed source/SDK
bookends; successful command rows from its finally receipt alone are
insufficient. These are evidence-consumer controls, not product test
executions or authenticated numeric-process identities.

The first native leaf observer stopped at its module import because
its invocation omitted the session execution policy used by the
existing GUI recipe. No product child or testcase started. Its primary
record and empty streams were preserved despite the initial host
reader's nonempty-output refusal. Exact cleanup observed no process
using the sole pinned image, held and hashed it, removed only the
original nonce directory and retired its transfers. The corrected
invocation uses the existing process-scoped `RemoteSigned` selection;
it changes no registry execution policy.
[PowerShell session parameter](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_exe?view=powershell-5.1#-executionpolicy-executionpolicy)

In the original offline build-26100 guest, the fresh source-linked
process 1568 independently observed `0 → 3`, passed its one exact
selected test and retired its process, both streams and private scratch.
The exact guarded UI
`99b4b122e12d444478735d4190bfd5dfbbd44f7ac53b24d4f63942ac175c12ae`
then opened the owned sample window as process 7892. It reported strict
handles `3`, image flags `7` and debugger absent. Startup took 360 ms;
normal Close, exit zero and complete collection took 518 ms. The
supported-v3 probe, original process/creation identity, source and input
bookends, EOF/reaping and empty transfer directories passed independent
raw review. Both launcher and child were elevated, elevation type `1`
and High integrity `12288`: this is the unpackaged elevated lab profile,
not ordinary-user qualification. Application Verifier state and actual
invalid-handle fault behavior were not established.

The Windows-only `HostError` cause test compiled in the all-target
checkpoint but was not executed. The meaningful must-use annotations
are present and compile; their actual ignored-wrapper diagnostic control
remains unverified. The 90%/95% file gates, ordinary-user/installed
activation and complete mitigation/accessibility/package qualification
remain open. This new UI is not present in the preceding unsigned lab
archive; retain that archive's original bytes and candidate scope.
Further assembly needs current common-source/role admission at its P6
checkpoint. David requested a safe PC-restart point: save source,
untracked files, artifacts and the temporary vendor before notifying him;
after reboot re-admit resources and the replacement guest before any
dependent native action.

The private producer worktree, both leaf-build copies and the empty
Windows build scratch were retired after byte-checked export. Main's
index was preserved, and the three new untracked Rust files are included
in the durable candidate patch. The temporary vendor was retained as
`vendor-before-restart.tar.gz`; restoring that cache still requires
private extraction and normal source admission. All owned build, native,
cleanup and archival jobs are terminal, and the original transfer
directories are empty. No further job is started before the requested
restart handoff.

**Post-restart reentry — 26 November 2026.** David confirmed the PC restart
and a newly started Sandbox. HOST inventory identified the sole new guest
`43ca91ed-2a92-4302-b75d-ac977584fe82` with unchanged `wsb` version
`0.8.114.0`; the previous guest's observations retain their original scope.
The retained vendor archive matched its recorded SHA-256 and was privately
extracted after rejecting linked, escaping, duplicate and unsupported entries.
Its extracted payload still needs the normal vendor-content admission. The
ten-minute reentry allowance, `17:27:47Z`–`17:37:47Z`, ended incomplete before
that admission and the new guest's effective configuration checks. No product
command or guest payload ran in this attempt. The original restoration and
closeout records are under
`~/.local/share/nevrotick/restart-reentry-2611.7xwmkxm5/`.
Keep that incomplete attempt; a dependent native child needs a separately
reviewed fitting approach and current environment admission. Independent
service source work continues.

The follow-up read-only vendor admission checked the restored payload against
the current dependency policy using the configured verifier. It accepted
29,510 files. Inventory SHA-256 is
`f1d5d9736121beee9ee3ad510fd641179c0f47a3453982936230fb90772dfa82`.
`restored-vendor-admission.json` in the same directory records the policy,
lockfile, verifier and extraction bindings. The current guest's reduced
offline profile was also observed for the separate
[service feasibility experiment](windows11-integration.md#privilege-assisted-service-ownership-candidate--pending-owner-disposition).
The UI actor, package, toolchain and resource admissions still apply to
the next UI run.

A later storage check moved only the generated Cargo target from the completed
`s21-terminal-fence-green-checkpoint-2611` run to an archive on the local Windows
volume. A full restore rehearsal matched all 2,576 entries, file hashes, modes,
timestamps and hardlink groups. WSL gained 729,903,104 available bytes and
passed the service runner's 4 GiB floor. The original receipt, source and
Git state were preserved. `cargo-target-relocation.json` in the same reentry
directory binds the archive location and hash to the completed restore check.

| Record under `~/.local/share/nevrotick/ui-strict-handles-2611.m_d46orh/` | SHA-256 |
| --- | --- |
| `windows-default-guarded-r2.json` | `3ae15bcef34cdf325fe09d9ca7ad3b2fd4c580704d69a8e3612d4e1b35c030a3` |
| `policy-leaf-current/receipt.json` | `deb49ce3d7a3d7198fbd22d6f6d740168cfddbf552dd89b148d6873657f40ff6` |
| `readback-green-r4/result.json` | `0aacbcc1495e8d2b6dcbb9a92f2c05b6719d29bb0f47f84f00da1fdf1d66185d` |
| `native-preparation/retire-failed-leaf-880f778b/execution.json` | `8e06851c371725ef62f96747daf0e62df0fb30aa3714921c82e0d0924aba51f0` |
| `native-preparation/bound-leaf-r4/results/verification.json` | `1513eb968ede74ca194ac9be8e5f7aaf107247504aeb8340332ab5b15489664b` |
| `native-preparation/bound-ui/native/receipt.json` | `99926413a143ca81bf6520c13c37dcc1afa43747ba72a66dd445d254ffa5882f` |
| `review/final-native-readback-review.md` | `1b73ce32a526da4b416ae16f29d172a9882a1e6ab49fd32d3d1714a79c6e5239` |
| `vendor-before-restart.tar.gz` | `2339af490d8fa1908af2d1bb64948c0d56609abcd81ff596d1790df1af4f3096` |

### Configure the default DLL search before Slint backend selection

W11-W10/S6.1, WIN-3/WIN-4 and CHECK-16/18/20. The actual Windows
`create_native()` applies the existing image policy first and then sets
the current process's default DLL search to Application Directory and
System32. The setter uses the existing pinned Windows binding.
Failure preserves the original Win32 code and returns before Slint
backend selection. The portable fixture constructor has no process
policy calls.
[Microsoft loader contract](https://learn.microsoft.com/windows/win32/api/libloaderapi/nf-libloaderapi-setdefaultdlldirectories)

The DLL search and UI-source controls exercise the fixed `0x0A00` mask,
successful setter, exact failure code, and omitted, ignored or late
startup calls. All 16 source controls and nine portable policy tests
passed. The exact startup module also linked as an x64-v3 MSVC policy
fixture. Fresh-context review checked the actual entry point and pinned
Windows binding.

| Record under `~/.local/share/nevrotick/s61-runtime-dll.8hEu7nr1/` | SHA-256 |
| --- | --- |
| `ui-runtime-dll-search.patch` | `e0e25cd5a70ed1532b3f60c1b36dca424e33953ebd83948990a3ac7e9402ff1b` |
| `source-tests.log` | `f25fd27cba8306d54ab9de8227c10d9192a7e2f19c4e069f3673281de6aba4a6` |
| `leaf/receipt.json` | `991ccda41cafc988cf14a16ee38cac138018d36fc1d4fb2bc22c5e9a399bda2a` |

The configured Windows release build passed all 35 lanes on the isolated
tree `cbc20ef868c432e0492820a178dc0f242632699e`. All 768 build source
pins matched Main after integration. Independent PE readback located
`SetDefaultDllDirectories` and the existing image-policy imports in
the actual Slint fixture. The linked image and PDB were rehashed against
the checked export. The build verification receipt is
`4a6cc97fbfbc282620deb9aef4c90d21818855f9ad4e146aec8ceb5310075d4d`
under `%LOCALAPPDATA%/NevroTick/ui-runtime-dll-policy.B8HBaWlH/`.

The exact release fixture opened its sample window and exited cleanly
after a Close request in the offline Windows build-26100 guest. The observer
matched the window to the launched process, observed exit zero and both stream
completions, and confirmed reaping and staged-file retirement.
The guest ran the elevated unpackaged profile. Ordinary-user
and installed activation retain their own checkpoints. The native
`receipt.json` SHA-256 is
`5589c8baeaa185bf23d011dbbd9cf2deb3486f0c212ae07a611ff8a00d4ea868`
under that directory's `native/`.

The default applies to later DLL searches without explicit loader flags.
Pre-entry imports, explicit loads, the installed dependency closure,
loaded-path observations and affected-file qualification retain their
own checks.

#### Observe the loaded modules at Slint window startup

W11-W10/S6.1, WIN-3/WIN-4 and CHECK-16/18. In the same owned offline
Windows build-26100 guest, the exact linked fixture opened its sample
window in the elevated unpackaged profile. The bounded observer recorded
39 module paths on the original live child after the window appeared and
before requesting Close. The child exited zero, both streams completed,
and the observer reaped it and retired the staged files. The snapshot
contained the staged executable, 37 direct System32 DLL paths, and one
Common Controls DLL in WinSxS. The original reader refused the WinSxS
row and retained the complete raw snapshot.

A separate read-only check in that guest observed the exact reported
`comctl32.dll` and its supplying manifest. It checked the path ancestors
and file attributes for reparse points, the bounded file hashes against
the host's exact component, and the manifest identity
`Microsoft.Windows.Common-Controls` amd64 `5.82.26100.8328`. The guest
exited zero and the observer retired its staged files. The independent
review compared the path with the direct Common Controls import in the
original executable. Windows can resolve DLLs through side-by-side
assemblies independently of ordinary search order.
[Activation contexts](https://learn.microsoft.com/windows/win32/sbscs/activation-contexts)

| Result under `~/.local/share/nevrotick/s61-loaded-images.RRGxJaQM/` | SHA-256 |
| --- | --- |
| `native-20261124T193759Z-ur634hby/receipt.json` | `8ebbc202b0d811ce6f2bebbd651b6b7167ed27f7c294cb9dc6ba7be74dc297d4` |
| `native-20261124T193759Z-ur634hby/modules.json` | `e795362b8b79ff1577993a6f734c7a06b0104a3c2c19fe93ffbcb7554bb8a3de` |
| `common-controls-readback/receipt-dk3u8frv/receipt.json` | `6e3f040e4bd9938d283f6c2f9730852ddc082a46d99bcac2b895f15a796637d0` |
| `common-controls-readback/receipt-dk3u8frv/component.json` | `1aa019d87333e0fd754b4395063726d04759b8d3eeb17f13960e9f2988df9f93` |

This establishes the sampled paths and corroborates that one Windows
component's separate file identity. The original reader's refusal remains
in its receipt. Mapped image byte identity, catalog authority, transient
or later loads, the causal search path of each dependency, and the ordinary
installed role retain their own qualification. Apply the
[updated Windows security profile cases](../docs/plans/windows11-integration-follow-up.md#windows-security-compilation--24-november-2026)
when qualifying the final service and package profile.

#### Gate the selected Slint fixture before its CRT

W11-W10/S6.1, OD-07 and CHECK-16/18/19/20/26. The Windows artifact
export can now select `--ui-baseline-entry`. A separate GPL-3.0-only C
entry checks the cumulative CPU features and XCR0 before calling the
existing `mainCRTStartup`. An unsupported CPU or OS state takes the
original process to `ExitProcess(50)` before the CRT call. The exact
UI link receives a digest-named read-only object. The Rust payload
keeps its x86-64-v3 build and GUI subsystem.

The CPU-dispatch and Slint skills informed the ABI and timing of the
handoff. Regression and artifact QA selected 25 hosted CPU controls,
including missing feature bits, absent register leaves and missing
extended state. Three temporary faults tested missing OSXSAVE, weakened
XCR0 checking and lost CRT status. Each reached its intended assertion.
All 192 verifier controls and 25 PE controls passed. The Windows build on
`a281ec3b` plus the retained overlay passed all 38 rows on Rust 1.100.0
with 772 bound inputs. An initial launcher invocation selected the wrong
working directory and stopped before verification. Its stderr is retained.

Independent readback reconciled the raw COFF object and LLD map with the
linked PE and matching PDB. The PE entry at RVA `0xe366b0` matches the
baseline object's 128-byte instruction sequence after three relocations.
Its guarded direct call reaches the original CRT at `0xe36d90`. The
other two calls resolve to the same `KERNEL32.dll!ExitProcess` IAT slot.
The PE retains a zero TLS callback slot and has no delay imports. It
declares 27 direct imports. The loader can initialize those dependencies
before the PE entry.

In the owned offline build-26100 guest, the independent CPU probe accepted
the platform and exited zero before UI dispatch. The original elevated,
unpackaged UI process opened its sample window with image-load policy
`0x07`, accepted normal Close, returned zero and completed both streams.
Both process observations and the input and output cleanup passed. This
qualifies the supported startup of this fixture. Cold refusal on an
independently masked platform, pre-entry DLL closure, ordinary-user and
packaged activation, and affected per-file metric gates remain open.

| Record under `%LOCALAPPDATA%/NevroTick/ui-baseline-entry.UYbr9My4/` | SHA-256 |
| --- | --- |
| `exports/verification.json` | `9f5e7a5bca65410ce9a5364adf46adda4b27a7e75f596e22f6579d8bab7fbe8c` |
| `exports/nevrotick-ui.exe` | `94ea9e41f996b2a523473d22a39a62f9233b70ade4d2b547ff4da8b1c170d337` |
| `evidence/linked-entry-readback.json` | `59a9d69ee46f23d09042117318afbc34c8ae8023b12a12e48346a4af338c74e5` |
| `native/receipt.json` | `4a3ec8a93492ad8c5c87af377f8283879d77be44037141e1c13d856b98f1f645` |

The private shelf includes the matching PDB, compiler object, compressed
link map and raw native observations. The link-map pin refers to the
decompressed bytes. The [combined ArtworkLab archive readback](windows11-integration.md#pack-and-verify-the-guarded-slint-and-service-combination)
binds this same guarded UI image to the unsigned carrier.

The maintained Windows export now retains the raw `nevrotick-ui-entry.map`
inside the atomic handoff. It checks the map digest against the recorded
link and binds the record to the exported UI image. A portable replay sent
the exact archived UI PE/PDB and map through the exporter and the ArtworkLab
stager after removing the original scratch. Maintained controls also refused
changed map or image bytes before publication and a crossed CRT declaration
during handoff readback. The historical native result applies to its original
link and runner.

##### Check debugger readiness for the pre-entry module observation

W11-W10/S6.1 and CHECK-16/18/26. The bounded next observation would
capture resolved module paths at the initial debugger breakpoint and
then check the original process and verified PE entry address before
the first entry instruction. The initial breakpoint precedes DLL
initialization in a debugger-launched process. A matching subsequent
stop could distinguish the modules present before the gate. Confirm
original process retirement in both cases and retain the earlier
ordinary native startup separately.
[Microsoft initial breakpoint documentation](https://learn.microsoft.com/windows-hardware/drivers/debugger/initial-breakpoint)

Read-only preflight on the owned offline build-26100 guest found the
current-user debugger configuration absent. The exact host SDK
`dbgeng.dll` also directly imports `DbgModel.dll`, which the current
tool inventory does not pin. Scope the companion admission and the
debugger/child lifetime owner before a run. The debugger and UI were
both unlaunched in this probe. The before/after guest observations and
configuration refusal are in `preentry-readiness.json` under
`~/.local/share/nevrotick/w11-timing-placement.Jc5XPQSG/`, SHA-256
`c2cd10f7cce052aadc6dd26b30a28fabb6f4f91779137c42da6e8a995a3eb63d`.

##### Observe both pre-entry module snapshots on the guarded Slint image

W11-W10/S6.1 and CHECK-16/18/26. Package-artifact and Sandbox QA bound
the observed image to the retained unsigned ArtworkLab archive and
the guarded Slint export. The exact `nevrotick-ui.exe` bytes in both
hash to `94ea9e41f996b2a523473d22a39a62f9233b70ade4d2b547ff4da8b1c170d337`.
The existing CDB and SDK library pins were reused. Host Authenticode
readback verified the same-version Microsoft-signed `DbgModel.dll` as
a scoped debugger input. The guest used the pinned offline debugger
configuration and a private command pipe bound to its original relay.

The owned offline Windows build-26100 guest stopped the same original
UI process at the initial debugger breakpoint and then at its linked
entry RVA `0xe366b0`, before the gate's first instruction. The latter
stop matched both the enabled breakpoint and the original image base
plus that RVA. Independent readback counted **28 images at each stop**,
including the UI and 27 DLLs. Every literal DLL named in the PE import
table was present. The paths and mapping ranges matched across the
two stops. The DLL rows identify 25 System32 paths, one WinSxS
Common Controls path and `ntdll.dll` by basename. API-set import
contracts do not appear as separate image paths.
[Initial breakpoint](https://learn.microsoft.com/windows-hardware/drivers/debugger/initial-breakpoint)
[Debugger module paths](https://learn.microsoft.com/windows-hardware/drivers/debuggercmds/lm--list-loaded-modules-)

The observer ended the debug session at the entry breakpoint with
`q`. The debugger and relay exited 0, the original target exited
`0xC0000354`, and both captured streams reached EOF. The observer
confirmed retirement without fallback termination and restored guest
configuration, scratch and transfer custody. The parser refused three
in-memory controls covering a missing entry table, wrong entry PID
and debugger command error. A fresh reviewer checked the original
archive, entry address and raw tables independently.

The first attempt captured the initial table before a UTF-8 preamble
corrupted the command. Two console-based remedies refused before
launch. The private pipe then reached the initial stop, but the
execute breakpoint was never observed. The next attempt verified
that a software breakpoint was enabled at the exact entry address.
Its reader refused the valid line because CDB included its prompt.
Both attempts requiring separate cleanup have removal receipts. The
successful retry used the same image and corrected prompt handling.

The two stops establish module presence on one debugger-launched,
unpackaged image. They leave mapped-byte identity, transient modules,
the CPU instructions executed by DLL initializers, cold refusal,
ordinary-user activation and signed installed roles open. The earlier
ordinary startup and Close observation remains separate.

| Record under `~/.local/share/nevrotick/s61-preentry-observation.HkG1hccv/` | SHA-256 |
| --- | --- |
| `dbgmodel-host-signature.json` | `6f94c1f367a7e951c4f1880620c400ff8e6a8f564b2b08d608da2be3236f056f` |
| `observed-06/inputs.json` | `97174494a78832f111714c16280c8555bc0b1b7ddb77b87aa89af060a8f19aff` |
| `observed-06/verification.json` | `80743ec585133412975a419f0766b8f8def49de1258703b557e705c31b83b42f` |
| `observed-06/cdb.stdout` | `e2f3e7f433dbefb860a8ac20ea8ae29a04ac258d60160880665cb5ec5bf3094d` |
| `observed-06/readback.json` | `ffb32f288d78198bccd5ff058039b496f93b87151e8a7044412e91922a2d4882` |

### Observe the Low-integrity image boundary — 23 November 2026

W11-W10, WIN-3/WIN-4 and CHECK-16/26. The security-boundary, integration and
Sandbox checks exercised the exact staged desktop policy adapter through
`LoadLibraryExW` in three fresh source-linked x64-v3 processes in the owned
offline Windows Sandbox (build 26100, `wsb` 0.8.114.0). Each process observed
initial policy `0x00` and applied the common `0x05` settings. The actual guard
added only bit `0x02` in the two guarded cases. Both positive cases verified the
loaded module path, executed the fixed canary export and released the module.

| Case | Effective policy | Native result |
| --- | --- | --- |
| Baseline Low | `0x05` | Loaded the exact local DLL and returned `0x4e564c42` |
| Guarded Low, same file | `0x07` | Null module handle and immediate Win32 `5` (`ERROR_ACCESS_DENIED`) |
| Guarded Medium, identical bytes | `0x07` | Loaded the intended local DLL and returned `0x4e564c42` |

Independent label readback confirmed explicit `S-1-16-4096` and
`S-1-16-8192` single-ACE labels with the same mask. The two DLLs had equal
bytes, owners and discretionary ACLs at both bookends. The same offline
guest launcher supplied the inherited context. Native child exits were
`0`, `10` (the observed failed loader call), and `0`. Guest scratch and
the mapped file contents were removed after completion and export.

The independent review matched native streams, selector outcomes, inputs,
PE imports and canary export. The exact staged tree was
`58203d2108abe3a933f38d7dacc2c0299b3e14fc`. The retained build, observer
sources and raw native receipt are under
`~/.local/share/nevrotick/ui-low-image-load-native-z1f3prz8/`. The receipt
SHA-256 is `5b10ff906d43b01dac4dcee2fb0191020f68c6b73aae41fbc5404db23d93dbde`.
This covers late local loading in the selected fixture. Individual complete
child tokens and a post-denial module list were outside its observations.
Normal Slint startup, remote images, System32 preference, early loader behavior,
per-file metrics and signed package activation retain their separate exits.

### Observe guarded Slint startup and caption Close — 23 November 2026

W11-W10, WIN-3/WIN-4 and CHECK-16/26. Preflight and package-artifact
checks used the current default x64 MSVC release link, with the admitted
v3 flags, vendor graph, SDK libraries and generated version resource.
The source tree `e440a58277c1b4e608441c29bac24b27cf99feda`
binds 664 inputs and preserves the verified pending Core and service
changes. The selected UI graph matches the earlier Windows admission.
Link and PE/PDB readback passed. The exact image hashes to
`1cc87bb6643e85aecab0ab97ba84a70baa0c49699ce9d37f973e3f89ba24ceba`.
Its matching PDB hashes to
`855858edafbafe50582e74a8828664ca1532c38a8d6583c654759b34d66ebef1`.

The Sandbox and Windows evidence workflows exercised the real fixture
entrypoint on offline build 26100 through `wsb` 0.8.114.0. The live
child displayed the visible `NevroTick — sample preview` window under
its original PID. The read-only process observation confirmed effective
image-load flags `0x07`. Caption Close reached exit 0 and EOF on both
streams without forced termination. The input and offline bookends
passed and the owned share files were retired. The guest launcher and
child both reported elevated tokens. This is unpackaged startup and
normal close in the elevated guest context. The non-elevated desktop
case, native lifecycle diagnostics, other loader cases, per-file gates
and installed MSIX activation remain open.

The current build and native receipts hash to
`97ba92160512dfe47df4fb0f35bcea6c18f7e6a17337beec211536c2b06b12b5`
and `a29c7ec47efc302abe66c3326ef9ed2317358ba941b73865f96eeb4f263fec3d`.
The exact inputs, raw observations and unshared binary archive pointer
are in `~/.local/share/nevrotick/slint-ordinary-startup-20261123.z6jp4ztp/`.
The retained image supports the next admitted desktop-token check
without another link while its source, tool and graph inputs match.

### Restore the Diagnostics overview on contextual entry — 30 November 2026

S0.5/S5.3 and F-09. The accepted contextual ShellRoute enters Power Diagnostics
at the current issue overview after the existing leave and navigation checks.
This route is shared by the Status remedy, tray Diagnostics and service
Diagnose. It preserves collection scope/duration and unrelated drafts. The
explicit Correction Review route and generic tab navigation keep their
existing subview choices.

The generated Status test opened Temporary Collection, selected scope
and duration, and returned from Status through its actual remedy. The old
code compiled and the selected test failed on subview 2 versus required 0.
The repaired test passed and retained the choices and editor state. Independent
review traced the shared route and the guarded Recovery leave decisions.
The sample Windows notification remains separate. Its native path does not
exercise the model's status-unavailable notification route.

Under `p5-status-diagnostics-20261130.TZO5bZb5/`, the WSL nextest result
files `red/status-bindings.json` and `green/status-bindings.json` hash to
`b76ba202c126240bf8a65c8e7e02f807a45adff1d1fdef4981447d792c203f5e` and
`9c757e26d74260a1e0149eeb1db0429057e49bffc8650eacab3bc7287b13e70b`.
The sandbox admitted both frozen products, the same vendor/tools and the same
effective nextest profile. Actual formatting and targeted Clippy passed on
the GREEN snapshot. Its 840 product input hashes match integrated source.
Native Windows, visual and full S5.3 qualification retain separate exits.

### Correct the fixture recovery sequence for brokered coarse time — 30 November 2026

P5/S0.5, OD-02 §4.7, OD-13/15 and CHECK-27. This source candidate corrects
seven active English meanings in the Status and Recovery fixture surfaces.
Signed Roughtime evidence alone grants no clock effect. If the retained or
strict NTS path fails on an incorrect date, a separately admitted and
authorized bounded broker correction can restore approximate time only after
its effect is confirmed. Ordinary strict NTS and fresh agreement remain
necessary for precise synchronization. The Recovery page now displays this
conditional order as steps 1–5. Its protected actions remain disabled and its
sample labels remain explicit; the copy asserts no observed coarse effect.

| Stage and applied skill | Requirement, action and evidence/status |
| --- | --- |
| P5 source: `implement-native-ui`, `implement-slint` localization reference | Updated the code-owned Status and Slint fallbacks, `en.json` and the source contract together. The seven revised active meanings each increment `meaning_revision` to 2 and have a new `meaning_context`; stable IDs, ordinals, groups and inactive historical meanings are unchanged. Text contract/catalog revision is 6, and source fingerprint is `dd5e5f6cb308eb480e834b4b2a494868c7f3a05bb343c08f0e495bd29af91c46`. Only corresponding generated fingerprint/version output and the current test-only canonical CBOR fixture changed. The production approval ledger stays empty; exact critical-content human approval is open. |
| P5 source QA: `qa-i18n-localization` and testing contract | Independent codegen controls preserve the v2 structural registry for unchanged rows, check all seven revised meanings and the actual five RecoveryPage bindings. A Status consumer test covers pending recovery during an NTS outage, refused/unknown result neighbors, stale evidence and healthy strict NTS. The Rust test is authored but unexecuted at this checkpoint. |
| Configured source checks | `python3 -X dev -Werror -B scripts/check-ui-text.py --root .` passed with 539 active and used IDs, schema 2, contract 6 and zero errors. The configured Python `unittest discover` rows for `test_ui_text_coverage.py`, `test_ui_text_codegen.py` and `test_ui_text_native.py` passed 85, 18 and 41 tests respectively. `cargo fmt --all -- --check` and `git diff --check` passed. Raw logs and SHA-256 source inventory for the 14 changed UI/test inputs are under `/tmp/nevrotick-p5-coarse-copy-EUe4JRgg/` (`inputs.sha256`). The source contract input itself hashes to `61d30e0dbe905ae4e8ece3120148b193ff3b36f54b6eaf1af3b53c2a811c32d6`. |

The changed inputs invalidate the former source identity and require the
configured UI text coverage/control/codegen/native-text rows and affected
portable Rust rows on the integrated candidate. No Cargo compiler/test or
combined verifier run was made for this source checkpoint. No native Windows,
live-service, clock-effect, packaged, accessibility or release claim follows.
The production broker/status observation model, exact human approval, and
UI-M0 D1–D3 re-entry triggers retain their existing owners and holds.

#### Portable follow-up for the brokered-copy source — 30 November 2026

The changed `status_ui` integration binary compiled and ran **8/8** tests with
`cargo test --locked -p nevrotick-ui --test status_ui`; its pending, refused,
stale and healthy-NTS controls passed. Focused host Clippy for
`nevrotick-ui --all-targets --frozen -- -D warnings` also passed. These are
development checks, not a complete portable gate. Raw logs are under
`/tmp/nevrotick-ui-coarse-20261130-dunUQqYa/` and
`/tmp/nevrotick-ui-clippy-20261130-Rm41EXtm/`.

The first configured `scripts/verify.py` launch refused before product work
because the shared pointer named the removed
`dependency-refresh-20261106-v1/proposed-vendor`. The second launch selected
the existing admitted `roughtime-provider-projections.UkzSjBh4/vendor`
explicitly without changing shared configuration. Its 840 bound source
inputs matched the worktree after execution. UI text, dependency, format and
compiler subrows passed. Clippy then failed when parallel Rust compiler and
linker children could not create work threads (`EAGAIN`) under the configured
12-job, 128-process sandbox profile. No later portable test or doctest row
ran. The complete portable result is **incomplete**. Its retained receipt is
`/tmp/nevrotick-portable-vendor-20261130-jP8b6cvI/verification.json`, SHA-256
`84753988753d74e277a5c292a7cdda62c86f6331d876af24a9d04ada5b6de3a2`.
Re-entry needs a reviewed resource-condition or runner repair and an exact-
candidate run. The original first failure remains in
`/tmp/nevrotick-portable-20261130-nQb9Zvsh/`.

#### Hosted catalog regression after the brokered-copy commit — 30 November 2026

The hosted [Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/46473861300)
for signed commit `9384818702fcb20f9ddacbe85d4f03eab99c83f7` reached
the portable Rust tests after its UI text, dependency, format, compiler,
Clippy, Engine build and rustdoc rows passed. Three UI tests then failed:
`exact_roster_fits_both_front_ends_and_one_extra_entry_rejects` retained the
previous canonical byte count 48,674 instead of the current 48,940;
`runtime_version_and_missing_text_failures_preserve_prior` treated the
current text contract version 6 as invalid; and
`one_generated_copy_commit_preserves_drafts_and_owned_dialogs` expected
projected catalog revision 5 instead of 6. This is an observed current test
failure, not a portable pass or a demonstrated production-catalog admission
defect. The CI job's product verification status is failed; subsequent package
and doctest rows were not reached.

The repair candidate keeps current revision 6 and its exact-byte approval,
uses unsupported versions 5 and 7 as negative neighbors, exercises direct
healthy replacement of the current canonical fixture, and updates the
readback byte/revision expectations. Two UI-local READMEs with historical
counts are corrected against the generated contract. The first hosted failure
remains attributed to `9384818`. On the repair candidate,
`CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true cargo test --locked --offline -j 2
-p nevrotick-ui` passed 247 ordinary tests and 17 doctests with no failed or
ignored cases. The `--lib` subset passed 122/122; `cargo fmt --package
nevrotick-ui -- --check` and `git diff --check` passed. The full package output
is `/tmp/nevrotick-ui-r6-repair-l0jY6b/package.raw`, SHA-256
`686e00b0392d0830c92bddd5eddabc2914b91198d8b1213ca9e01623b32be2f3`.
These are focused development results. The [new hosted Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/46477747842)
completed successfully on signed `bc0ae4adcf22456e6a9241e3c6846271c175511a`:
the actual portable product row and explicit KE ownership row both passed,
along with their dependency, compiler, source and tool admission steps. The
[repository security run](https://github.com/DavidOsipov/NevroTick/actions/runs/46477747923)
completed successfully with four optional repository CodeQL jobs skipped;
all five jobs in the [separate CodeQL run](https://github.com/DavidOsipov/NevroTick/actions/runs/46477747739)
completed successfully. The failed local 12-job sandbox attempt remains
incomplete; these hosted results do not qualify native Windows, final package
or later source candidates.

### Recovery active-order observer repair — 1 December 2026

QA-GAP-ORDER from the independent `d2f620d` audit identified a narrow weakness
in the Recovery source-order assertion. Its regular expression also matched
inactive comments. The shared test observer now applies the existing
`check_ui_text_coverage.inert_source` preprocessing before collecting active
`SecondaryText` step bindings. Literal controls require the healthy five-step
order, ignore line and block comments containing that order, and retain a
wrong active order even beside a commented expected sequence. The new control
first failed against the raw-source observer and passed after preprocessing.
This improves source-test sensitivity; native layout, accessibility and the
live broker/NTS receiving chain retain their own qualification obligations.

The current `test_ui_text_codegen.py` module passed **19/19** cases. The
separate `python3 -B scripts/check-ui-text.py --root .` gate passed with
**539 active / 539 used** IDs, schema 2, contract 6 and zero errors. These
portable results leave the semantic approval and native UI gates open.

### Expanded Recovery capture feasibility — 6 December 2026

The existing 50-frame software capture reaches the Recovery page only with
its local `path-expanded` property false. The contract-six five-step
Roughtime/broker/strict-NTS copy has a source-order control, but no
post-change rendered expanded-path observation. A bounded continuation would
drive the real `Show path` button through the software window, add one exact
expanded frame, update `capture.rs`, `verify.py` and its independent frame
inventory control together, then inspect the configured capture output. This
would remain portable presentation evidence, without claiming a broker effect,
human critical-copy approval or native UI behavior.

The read-only WSL preflight found the documented cloud Fontconfig SDK path
`/workspace/.nevrotick-cloud/fontconfig-native-sdk.astjd5d_/work/native`
absent. The current host `/usr/bin/pkgconf` SHA-256 is
`7e8152db1b0c7e49d47b4b82a70dc9997b557951c5d4d938b0e7f208ce9eb10b`,
while [the SDK policy](../policy/slint-linux-sdk.json) requires
`37fdaa317c00805da16bc9c4c8de2300ad1e34511c33bf5e5170bf52c0e3a48e`.
The current `libfontconfig.a` also differs from its policy pin. The
configured `--capture-slint` lane could not admit this environment; no
capture source was edited or executed. The earlier 4 GiB concern was a
misattribution from a different analysis lane: this capture verifier has no
4 GiB free-space preflight, and its separate bootstrap smoke check uses
512 MiB. Re-entry needs the exact reviewed SDK and matching host tools, or a
separately reviewed SDK/policy transition with its normal source, tool and
rendered-output checks. The current native, accessibility and release gates
stay open.

### UP-UI-07 unknown installation sample reconciliation — 7 December 2026

The About fixture now has two explicitly simulated lost-acknowledgement
outcomes. After its single accepted offer reaches Installing, each shows
Outcome unknown and disables another Check or Yes. **Check installation
status** starts one read-only sample reconciliation for the same generation:
one case confirms installation and the other confirms no effect. A definite
no-effect permits a fresh Check and separately accepted offer. After normal
completion or reconciliation confirms the fixed sample target, repeated Checks
start fresh generations and report **No update** without re-offering it. An
explicit different sample scenario resets that session-only confirmation; old
Yes callbacks remain inert. Navigation,
stale generations and duplicate callbacks cannot turn the unknown or
reconciling state into another install. The checked offer freezes its selected
sample result before consent; no package, helper or native installation is
invoked.

Seven new English meanings extend the test-only catalog to contract revision
7 with **546 active and 546 used IDs**. The existing 427 static projection
slots keep their order; seven fixture slots append before the typed-feedback
cohort. The production semantic-approval ledger remains empty. The focused
Python codegen/coverage/native controls passed **145/145**, and the source
gate passed with zero errors. Independent read-only review found one stale
revision-six Rust test assertion, which was corrected before the configured
Rust row. The first combined portable row stopped at an Engine test-helper
Clippy limit; the second stopped at a duplicate UI match arm. Both failures
remain in their own receipts. The r9 combined candidate passed the
[configured portable default row](build-optimization.md#q-s09-issued-history-and-up-ui-07-sample-combined-rust-checkpoint--7-december-2026)
**52/52** stages and explicit KE **53/53** stages, including the new UI
ordinary tests and corrected catalog publication test. Both Windows-target
static profiles passed **35/35** stages. These rows are source/portable and
cross-build evidence, not native or installed-product observations.

Independent pre-commit review then found that one post-Installed Check could
report No update while a second Check re-offered the same fixed target. The
r10 receiver now retains confirmed installation across repeated Checks after
both known completion and reconciled installation. Two new Rust controls
exercise repeated No update, stale Yes refusal, same-scenario preservation and
explicit distinct-scenario reset. The
[r10 configured checkpoint](build-optimization.md#q-s09-issued-history-and-up-ui-07-sample-combined-rust-checkpoint--7-december-2026)
passed portable default **52/52**, explicit KE **53/53** and both Windows-target
static profiles **35/35** stages; both current-source dependency/advisory
profiles passed **30/30** within their retained snapshot window. The r9 rows
above bind earlier source bytes. No native installed-state evidence follows.

This is a presentation/interaction fixture, not durable reconciliation or
actual installed-state evidence. UP-UI-07 still needs the helper/package owner
to query surviving authoritative state after a lost acknowledgement, retain
the exact accepted target and consumed intent, and establish both installed
and no-effect outcomes under Windows fault controls. Human critical-copy
approval, native accessibility and package/release qualification remain open.


#### Bind the guarded Slint entry to its compiler object — 8 December 2026

W11-W10/S6.1, OD-07 and CHECK-16/20/26. The [guarded build](../scripts/verify.py)
creates the compiler object outside the linker's writable directory. The
linker sees that object through its digest-named read-only bind. Before
export, the [PE reader](../scripts/windows_pe.py) holds the object, image
and map, verifies the expected object and image identities, and checks the
whole original COFF code contribution against the executable image bytes.
It checks the signed AMD64 REL32 transfers to the map-bound
`msvcrt:exe_main.obj` CRT entry and both calls to the same named
`KERNEL32.dll!ExitProcess` IAT slot. The supported unbound import form
requires separate lookup and address tables with bounded mapped extents.
Historical PE and map handoff readback retains its existing scope.
[Microsoft PE and COFF format](https://learn.microsoft.com/windows/win32/debug/pe-format)

The inert controls exercise a healthy link, differences outside relocation
fields, a wrong CRT public or call, two equally wrong ExitProcess calls,
malformed COFF extents and symbols, and mismatched, overlapping or
out-of-image import data. The actual build readback refuses a changed held
object and a repinned image with a changed fixed instruction. An independent
review checked the full image bounds, lookup-table separation, CRT map
ownership and removal of the original writable object path. A replay of
the retained November PE, COFF and PDB passed with comparison rows derived
from the matched PDB because the original map was unavailable. Those rows
corroborate the binary profile. The fresh build below supplies its own map.

CPython 3.12.3 passed 33 PE, 237 verifier and 92 artwork controls. The
first artwork run placed two controller receipt fixtures under `/mnt`,
where their existing contract refuses receipt output. The full artwork
rerun passed with a Linux-local temporary directory. Raw logs retain
both runs. The configured guarded Windows cross-build on tree `bdb26bbe0b8df0874fe5d25dc6efaf34e63750a7`
passed all 38 rows with 870 bound source inputs. It took 497.948 seconds
in the four-CPU WSL namespace and retired its private compiler scratch.
Export readback matched both PE/PDB pairs and the guarded image and map
hashes. The build receipt retains the checked object digest.

Private evidence is under
`~/.local/share/nevrotick/guarded-ui-linked-entry-20261208.zwrl6d5_/`.
The exact export is under
`/mnt/wsl/guarded-ui-linked-entry-20261208.q8a79k3e/exports/`.

| Receipt or artifact | SHA-256 |
| --- | --- |
| Final artifact readback | `077022dd46ec71a82bed77dd6bc05841cefe3c8959419cba0af60bfc8359297a` |
| Export receipt | `527d6e3cc34d0282c2e5e47c5484c25e3a5acf29b791b5af123186d125e2832d` |
| Slint PE | `6c46ae1dcdcf3904470ea86b0fc20ebb3b9c7abeed26609d714be46659c99e10` |
| Slint PDB | `fad223bd5fd04c7beb51baddae691c9140880107c11d527dfc3c71a2a415bb2e` |
| Original linker map | `75561f219bc4f327a804b0af13b317bf75c908e85fd4289b18497815b1e5d9cf` |
| Original compiler object observed during build | `23260ff2e9eb224cdbb3ba55569f95ff02b93e03dd89983769aba318cd1543c0` |

Native startup, loaded dependency custody, installed activation and
complete signed MSIX qualification remain with their existing owners.

#### Retain the original Slint compiler object in the private handoff — 8 December 2026

W11-W10/S6.1 and CHECK-16/20/26. A guarded Windows export with both
artwork and private authoring now retains `nevrotick-ui-entry.obj` beside
the original map and pinned receipt. The [handoff reader](../scripts/verify.py)
holds the private export and checks the linked entry and relocation targets
against the original object. The split [ArtworkLab stager](../tools/windows-service-fixture/msix/prepare_artwork_payload.py)
and [archive reader](../tools/windows-service-fixture/msix/check_artwork_package.py)
perform the same check on the exact UI bytes they consume when the receipt
declares the object. The object stays outside both package inventories.
Historical receipts that declare only a map retain their original scope.

The P6 Python controls covered 240 verifier cases, 33 PE cases, 39 artwork
stager cases and 16 archive cases. The first grouping used an incompatible
module discovery path. The corrected discovery run passed 239 verifier
cases and reached one inherited resource-limit refusal in the kernel probe.
That case passed separately with its configured limits. The stager and
archive controls distinguish the exact object from an absent or damaged one.
The stager also refuses the symlinked object and a repinned image with a
changed entry instruction. Independent review checked both consuming routes.

The guarded default Windows cross-build on tree `4e6a522d4fd48b4c60fa5f3b7a7620c5682b7b61`
passed 39 stages with 870 bound inputs. It used the
51 independently pinned artwork files and the private authoring selection.
After compiler scratch retirement, the relocated handoff reader matched
the original PE, map and compiler object. It refused a disposable export
copy with the object omitted. The actual ArtworkLab input readers selected
the same 51 artwork files and UI from the export while the object stayed
private. Total guarded build time was 510.826 seconds.
Native execution and package assembly retain their own gates.

| Retained identity | SHA-256 |
| --- | --- |
| Export verification receipt | `fabe6eb6964b5fc427e4df221b83c28493303d355a33957d07c824f578a7b31c` |
| Relocated handoff inspection | `bd670c84311e9cbf9c4488ffa3f271304742d658bdc469239f436c68d306b2cb` |
| Slint PE | `bc17b73352d5f1a4f1d0a12012f0edfd47ac87961411e1c8b64d0ae1694c43db` |
| Original linker map | `75a4b00ef8595e40c3ccb4ff1d7cb3ee68b8fee1f950c15799a6722673d44da4` |
| Original compiler object | `e8be8890a7917e5c73432833ad5d639b244fa3d80700d60a83fbffdb83cef6ea` |
| Independent artifact readback | `4405231c5f6d494d703cff23190ad8453832efc9d4cb859b9a5e51799de87d57` |
| Actual ArtworkLab UI input readback | `f8400349dff8c35a0a012459040f95f0c8eecf563a5cdfa67ca23c8302d13351` |

The private WSL packet is `nevrotick-p6-coff-integrated-20261208.tOh0WC6o/`. The maintained ArtworkLab
archive path still requires matching current service links and the
original native PRI pair with its independent readback. The existing
[standalone fixture proposal](build-optimization.md#ordinary-successor-to-the-adopted-fixture-lock--7-december-2026)
owns the dependency prerequisite for fresh role links. Package generation,
native activation, signing and release retain their existing gates.

#### Match the Rust SBOM to the guarded Slint build — 8 December 2026

W11-W10/S6.4 and CHECK-26. The existing offline
[SBOM wrapper](../scripts/generate-sbom.py) generated CycloneDX 1.5 reports
for the default `x86_64-pc-windows-msvc` graph on exact guarded build
tree `4e6a522d4fd48b4c60fa5f3b7a7620c5682b7b61`. The source receipt records
parent `bf78f2d` and 2,664 captured hashes. All 870 guarded build hashes,
the lock, the 29,772-file admitted vendor and the exact Slint PE match the
readback. The prior SBOM's different lock rules it out for this build.

All eight selected reports, eight raw producer reports and 16 tree captures
matched their recorded digests. Independent readback reconciled all 249
UI package identities, including the root, with the guarded link's Cargo
tree. The selected report contains 186 runtime-reachable and 62 build-only
dependencies. It records GPL-3.0-only for the UI and `serde_json 1.0.157`
as a direct runtime dependency. The separate raw report has 75 additional
identities outside the selected graph.

The first attempt stopped before Cargo during source capture. Optional
Python development mode added substantial allocation overhead to each
bounded file read. The documented `python3 -B` invocation passed with the
same source, vendor and wrapper, and retired its private generator scratch.

The retained packet is
`~/.local/share/nevrotick/p6-guarded-ui-sbom-20261208.lbWsvRXc/`.

| Retained record | SHA-256 |
| --- | --- |
| Inventory receipt | `aa759486cc701c35d5455e80730eb4543e84e8ac43477755d7934367a909676d` |
| Selected UI report | `26172482ec6e1335c69289bf5fd6ba65c1f92e5180ea5cde6b69fe99614c588d` |
| Inventory-to-build readback | `fae488f737ef44992bd6b7d7b171cae33bb574c54d8a5a778f578f88beb39731` |

This is the Rust graph inventory for the guarded UI fixture. Native
libraries, generated code and resources, final package payload, final
schema validation and built-to-installed identity still need separate
reconciliation.

#### Join the guarded UI and service inputs after PR #47 — 10 December 2026

W11-W10 / P6, CHECK-18 and CHECK-26. The configured default Windows MSVC
cross-build passed all 38 recorded lanes on staged tree
`7683cda08dca1af2f79bff167ebfe25a820f529b` in 441.308 seconds under the
network-isolated WSL owner. Both owners returned success and the scratch
directory was empty afterward. The maintained handoff reader checked all
63 export leaves, including both PE/PDB pairs, 51 artwork files, and the
UI's original linker map and compiler object. The actual ArtworkLab input
readers accepted that UI and both guarded service images with all 856 shared
source pins matching. An initial assertion in the external readback script
used linker stems for keys returned as `.exe` names. The corrected readback
passed against the same receipts and bytes.

Retained under `resume-pr47-20261210.xUHU9wtG/joined-guarded-ui-20261210/`:

| Receipt | SHA-256 |
| --- | --- |
| `run/guarded-cross-build.json` and `run/exports/verification.json` | `3d0c037c2ba5ea427dade41c286eafbcf3c21d298c7f7f470f93d12aae5ba294` |
| `run/guarded-inner-owner.json` | `27e1c9a6d0813643305297370a8533cab479abf446ed1e68dae0863786a45ae1` |
| `guarded-outer-owner.json` | `ba10db6685ecc94fa75ed66cdec5f827829d38706cba94696c19ff4b3f9801bf` |
| `joined-prerequisites.json` | `3c835876405ac83dd2cc882858773239daafa970251a8ad19e096d2c75904741` |

The original two-role link receipt under the staged checkout's P3 receipt
directory hashes to
`00c7357a9f2a055ef3e8f634d95940df14802640d7d9aae28b64bac398200474`.
The joined receipt retains `assembly_ready=false`. Resume the existing
[native PRI handoff](windows11-integration.md#hold-the-pri-controller-before-unproved-windows-descendants--30-november-2026)
after the native mapping and descendant evidence is admitted. Package
assembly, signing and installed behavior still require their own checks.

### Frozen ArtworkLab pack-input readback — 10 December 2026

The [combined archive reader](../tools/windows-service-fixture/msix/check_artwork_package.py)
now accepts the original pack-input inventory and its independently retained
digest in the [guarded MakeAppx preparation route](../tools/windows-service-fixture/README.md).
It compares all 56 payload digests with the independent 55-member map and
authored-manifest pin before it checks staged and archived bytes. The result
records the input-set digest only when the caller supplies the complete pair.

On Python 3.12.3 in isolated WSL, all 17 combined reader controls, 35 shared
reader controls and 39 ArtworkLab stager controls passed. The independent CLI
control preserves the original archive and source pins while re-pinning
well-formed inventories with a crossed UI or manifest digest. It also checks
the missing halves and changed inventory SHA-256. The guarded-role success
control passes the pack-input pair through the actual CLI. The preceding
reader refused the arguments because it did not yet accept this evidence.
Independent source review completed with no material findings.

The retained unsigned archives have separate historical byte readback.
Their source-side pack inventory was unavailable to that review. The new
controls establish static staged-payload and archive agreement. SDK byte
custody, actual MakeAppx execution, signing and installed qualification
remain with their existing owners.

Private evidence is under
`resume-pr47-20261210.xUHU9wtG/artwork-inventory-20261210.kEILTn1A/`.

| Log | SHA-256 |
| --- | --- |
| `red.log` | `ac59243ff6d0cb04fd17c62f789a47bbecd3fe037f466df0629885260a7220e3` |
| `test_check_artwork_package.log` | `af72d179c6a0d31552423270e05cf7f154fdce041fc14424ed08d72f822b1996` |
| `test_check_package.log` | `033bf62bd05d02e2ccc4ed4b241a8bceb2230b7c402490f19847493334ea8356` |
| `test_prepare_artwork_payload.log` | `9dc490f99e630ab227fcf878e545eb5f1efccd2dee78011dae194557e26f2403` |
