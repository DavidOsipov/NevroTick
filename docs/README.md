# NevroTick — documentation guide

**2 December 2026 owner amendment — operative V1 scope.** OD-23 is amended: W>=2 and A>=max(q,floor(W/2)+1) over full admitted pre-disagreement fresh operator groups; Apply W>=2 and q<=W under existing guards. Default unanimous 3/3 can pass counts. No auto-reduction, removal of dissenters, single-source ordinary fallback or authority bypass. V1 Q uses compact typed recent observations (sliding 48h target), compatible existing short cohorts/preliminary views and fixed disjoint 48h final summaries with exact retained-population median, compatible moments and coverage. Terminal-cycle bounded transaction, late cutoff, stable identities, seal/required durability before normal retirement. No median-of-medians or double count of raw and sealed data. Former 10 MB product target superseded by workload-derived hard complete-family B_Q; 100 MB candidate within 50–200 MB evaluation. Historical Q0 limits and receipts unchanged. Charge all Q-owned files including simultaneous journals/staging/retired/held objects and recovery reserve; explicit gaps and independent valid live acquisition. V1 selective protected NTS restoration uses existing S2.3; S2.2 controlled memory-only profile unchanged. Preserve original 48h lifetime, 23–24h renewal, max 60s grant, 30s reassessment. Re-admit inactive exact committed purpose-specific authenticated encrypted snapshots only with proven original age, current strict trust/source/algorithm/destination/custody/cookie checks and fresh requests. No old grants/pending requests, unknown age fresh strict KE, RTC not age proof. Freeze cookie-use accounting, key/provider permissions, publication/recovery and budgets. No plaintext/DPAPI or weaker trust fallback; no implied complete rollback resistance. Prefer independently usable restored or fresh strict NTS. Separately permitted bounded Roughtime assessment may establish material error; proof of error is not acquisition precondition. NTSN, TLS error or timeout alone proves no clock error. Coarse effect only with material error established, complete independent qualified evidence, no usable strict NTS recovery and current broker predicates. Fresh strict NTS after acknowledged correction; approximate with precision pending if unavailable. No bypass or ordinary Roughtime votes. Use existing task owners and bounded V1 campaign; no new serial phase. [Deferred quality/history](../docs/plans/post-v1-source-quality-history.md) has no V1 gate.

See [owner decisions](../docs/nevrotick-owner-decisions.md), [architecture](../docs/windows-time-architecture.md) and [bounded V1 campaign](../tasks/server-catalogue-and-statistics.md#v1-source-selection-storage-and-lifecycle-qualification--2-december-2026). Earlier dated receipts remain historical; no implementation, execution or hold release implied.

**Prepared for:** David Osipov  
**Initial snapshot date:** 29 October 2026; later amendments are dated below

**Canonical architecture:** RWTC-ARCH-001, revision 1.4

The earlier guide inventory recorded eleven principal Markdown documents, seven supporting independent reviews, a UI toolkit comparison report, an x64 runtime-optimization research report, a critical architecture-contract assessment, a state-guided fuzzing experiment report and a Verus assessment; use the routing below for maintained additions. The owner-decision/research addition is a scoped amendment, not a repeated full-product qualification. The feature plan translates the architecture into basic user capabilities, screens, defaults, acceptance cases and delivery slices. The architecture and development-hardening guide include 29 October 2026 amendments making upstream-code verification and stress testing explicit, adopting garde-backed construction plus explicit function/module contracts, and integrating installed native memory diagnostics into agent workflows. The release policy adds operational preparation with proposed support terms. Proposed behavior and planned checks are not implementation evidence.

## Plans, acceptance and execution evidence

**Chrony Core/Engine comparison — 14 December 2026:** the
[deviation register and measured model differences](supporting-reviews/chrony-core-engine-deviations.md)
preserve the resource and policy reasons for deliberate adaptations, useful
checked-coordinate/transactional work, unfinished anchor/integration work and
the corrected startup-uncertainty description. Its existing
[Core](../tasks/s1.2-regression-readiness.md#chrony-regression-follow-through--14-december-2026),
[selection](../tasks/s1.3-source-selection-readiness.md#chrony-selection-follow-through--14-december-2026),
[Engine](../tasks/engine-transport-pilot.md#chrony-engine-follow-through--14-december-2026)
and [Windows](../tasks/windows11-integration.md#chrony-startup-and-holdover-follow-through--14-december-2026)
owners retain concrete replay, measurement and completion exits. Current §7
priority, accepted quorum, physical holds and post-V1 MATH-0 remain. The isolated
comparisons establish neither current Rust replay nor better physical UTC accuracy.

For the [12 December source checkpoint](../tasks/engine-transport-pilot.md#signed-core-and-engine-source-checkpoint--12-december-2026),
read the [qualification limits](../TOOLING.md#distinguish-ci-checks-from-qualification)
alongside the [Windows service results](../tasks/windows11-integration.md#service-source-checkpoint-for-1a96b43).
The Rust workflow reports which gates still require independent evidence.
The [Core listing and coverage](../tasks/engine-transport-pilot.md#clock-map-ownership-and-engine-admission-review--12-december-2026)
and [Engine receiving handoff](../tasks/engine-transport-pilot.md#p2-r1-receiving-time-before-second-job-submission--13-december-2026)
use separate local source identities. Neither qualifies a release.
The [13 December follow-up](../tasks/engine-transport-pilot.md#p2-actual-consumer-and-release-prerequisites--13-december-2026)
records the joined quality calculation, Broker reply checks, and the
remaining requirements for admitting an observation to Core.
The [midpoint example](../tasks/engine-transport-pilot.md#common-midpoint-and-rate-controls--13-december-2026)
shows why receipt time can bias the estimated clock rate even when
all observations fit a straight line.

Start with the [current V1 continuation](plans/development-plan.md#current-v1-continuation).
It records the checked commit, the next Engine-to-Core admission dependency,
and the owners and re-entry conditions for work that can progress in parallel.
The [dated progress check](plans/development-plan.md#v1-progress-check--11-december-2026)
gives planning context. Use the linked task receipts and phase gates to decide
which claims are qualified for the current candidate.

**Post-V1 PQC plan — 5 December 2026:**
[OD-24](nevrotick-owner-decisions.md#28-od-24--post-v1-post-quantum-cryptography)
records David's low-impact assessment of passive recording/later decryption of
time traffic and the separately deferred [PQC-0](../ROADMAP.md#pqc-0--post-v1-cryptography-migration)
workstream. [NV-PQC-001](plans/post-v1-pqc.md) separates hybrid NTS-KE from
certificate authentication, packet AEAD, retained state and signing migration;
it owns the bounded implementation and acceptance plan. The
[crypto coordinator](../tasks/s0.1-crypto-feasibility.md#post-v1-pqc--pqc-0-5-december-2026)
retains execution evidence through the existing consumer owners. [OD-24 §28.1](nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026)
places PQC-0 after CLK-C01 and before KHR-0. No provider adoption, V1 PQC gate or runtime protection is claimed.

**Emergency handling and mandatory reporting — 3 December 2026:**
The [owner amendment](nevrotick-owner-decisions.md#emergency-reporting-amendment--3-december-2026)
and [architecture §12.3.6](windows-time-architecture.md#1236-emergency-reporting-and-user-notification)
require emergency logs and current GUI and/or local native Windows information.
The [implementation plan](plans/emergency-handling.md) maps six work packets to
existing owners: reporting, journal recovery, active-rate cleanup, component/
W32Time recovery, cold-start/NTS recovery and optional-storage/resource failure.
[Task routing](../tasks/development-backlog.md#emergency-handling-follow-through--3-december-2026)
joins the existing ER-C01–05 with startup, observer, sink and notification failure
cases. The new requirement narrows the unrelated rich-toast deferral; it adds no
resident observer or native execution permission. Source reasoning and planned
checks remain separate from implemented/observed recovery and notification delivery.

**Clock journal interruption behavior — 3 December 2026:**
The [implementation guide](clock-journal-recovery.md) describes the merged S3.3
reservation/outcome ordering, exact replay, charged uncertainty, bounded storage
and failure/restart behavior. It distinguishes the passed Linux source checkpoint
from open production, native power-loss, metric and scanner qualifications;
[the existing task](../tasks/development-backlog.md#merged-source-checkpoint--3-december-2026)
retains evidence and the next admitted work.

**Correlated-source V1 scope and deferred clock — 1 December 2026:**
[OD-23 §27.1](nevrotick-owner-decisions.md#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026)
accepts bounded default/reserve composition under existing quorum, enclosure
and recovery contracts. The [catalogue task](../tasks/server-catalogue-and-statistics.md#bounded-v1-default-and-reserve-composition--1-december-2026)
owns the shipping admission/scenario table; [TA §4.8](../tasks/time-assurance-integration.md#48-correlated-source-review-integration--1-december-2026)
owns the corresponding consumer cases. [NV-DCLK-001](plans/post-v1-deferred-clock.md)
preserves the detailed independent-anchor/observer design and optional inhibition
for the Khronos/Ananke checkpoint. No new ordinary watchdog, fault-count default,
provider admission or runtime/native qualification is implied.

**Strict Windows trust for V1 — 1 December 2026:**
[OD-04 §6.9](nevrotick-owner-decisions.md#69-strict-windows-native-certificate-trust-for-v1--1-december-2026)
and [architecture §18.7.2](windows-time-architecture.md#v1-windows-native-strict-trust--1-december-2026)
settle Windows-native chain/revocation evaluation with strict refusal on unusable
required status and acceptance of usable current cached evidence. The
[crypto matrix](../tasks/s0.1-crypto-feasibility.md#v1-strict-windows-trust-acceptance--1-december-2026),
[Engine consumers](../tasks/engine-transport-pilot.md#v1-strict-windows-trust-integration--1-december-2026)
and [W11 §4.30](../tasks/windows11-integration.md#430-ordinary-s22-windows-qualification--5-november-2026)
retain exact implementation/native qualification. Original authentication and
current status remain distinct under §6.8; OneCRL/CRLite stays post-V1 TRUST-0.

**Ordinary NTS lifetime/local trust — 1 December 2026:**
[OD-04 §6.8](nevrotick-owner-decisions.md#68-ordinary-nts-authentication-and-trust-lifetime--1-december-2026)
and [architecture §7.4](windows-time-architecture.md#74-nts-implementation-contract)
record the accepted 48-hour hard lifetime, renewal by 24 hours, 60-second local
trust grant and 30-second reassessment. The [crypto issuer](../tasks/s0.1-crypto-feasibility.md#ordinary-s22-lifetime-and-trust-issuer--1-december-2026)
and [Engine integration](../tasks/engine-transport-pilot.md#ordinary-s22-lifetime-integration--1-december-2026)
tasks retain production/native qualification. Selective protected NTS restoration is accepted for V1 through [OD-04 §6.8.1](nevrotick-owner-decisions.md#681-protected-selective-restoration--2-december-2026) and existing S2.3; construction/qualification and the separate TLS session resumption decision remain open;
current Core/Engine order, execution holds and GUI sync cadence remain.

**SQLite statistics, item 8 — 29 November 2026:**
[OD-04 §6.7](nevrotick-owner-decisions.md#67-sqlite-advisory-statistics--29-november-2026)
selects typed relational SQLite storage for advisory Q. The [existing task §3](../tasks/server-catalogue-and-statistics.md#3-next-bounded-preparation)
now prepares SQLite qualification with the retained independent oracle and finite
no-raw workload; Q-J is historical/reference material. [The size/cleanup follow-up](nevrotick-owner-decisions.md#671-statistics-size-and-automatic-cleanup--29-november-2026)
requires a workload-derived hard complete Q-file-family ceiling (former 10 MB target superseded) and
automatic bounded retirement of old eligible statistics. C representation, H defaults,
quality policy, remaining age/count/work limits, exact dependency/settings and
implementation/native qualification stay open. Mandatory JSON policy/journals and execution order remain.
The owner-requested [SQLite schema plan](plans/statistics-sqlite-schema.md) now
specifies the proposed tables, field meanings, keys/indexes, consumer queries,
commit/frontier, cleanup and migration contract. [Task §12](../tasks/server-catalogue-and-statistics.md#12-sqlite-schema-preparation--29-november-2026)
routes its DDL/fixture preparation and remaining qualification; the candidate is
not a shipped schema or a new production policy.

The [accepted protection follow-up](nevrotick-owner-decisions.md#673-statistics-protection--29-november-2026)
makes complete-family ownership/access isolation, strict SQLite/typed admission,
advisory-only use and bounded safe failure mandatory. [Task §13](../tasks/server-catalogue-and-statistics.md#13-statistics-protection-preparation--29-november-2026)
records the paired controls and bounded SQLCipher feasibility; crypto dependency,
key/profile selection and native qualification remain open.
The [ASVS scope follow-up](asvs-5.0.0-applicability.md#v500-124) reopens database-query
parameterization for planned SQLite, preserving the previous exclusion and all
unimplemented/unexecuted statuses.

**Statistics cadence — 30 November 2026:**
[OD-04 §6.7.4](nevrotick-owner-decisions.md#674-statistics-follow-synchronization-cycles--30-november-2026)
requires updates on each actual synchronization cycle under the effective GUI
policy, with bounded RAM aggregation and a changed-record SQLite batch on cycle
completion. [Schema §4.1](plans/statistics-sqlite-schema.md#41-cycle-driven-updates-and-persistence--30-november-2026)
and [task §14](../tasks/server-catalogue-and-statistics.md#14-cycle-driven-statistics-preparation--30-november-2026)
cover failed/manual/recovery rounds, idempotency, backpressure and verification.
No separate five-minute timer, full-store dump, new durability profile or
implemented behavior is implied.

The [independent statistics review closeout](../tasks/server-catalogue-and-statistics.md#15-independent-statistics-review-closeout--30-november-2026)
refines schema revision 0.4: late assessments have a bounded handoff even without
a later sync round; latest health uses original cohort order rather than mutation
order; SQLite execution is tied to the existing blocking/native-work owner.
Q-S05/Q-S09 carry the paired controls. This completes the documentary follow-up;
DDL/profile freeze, dependency admission and runtime/native qualification remain
open at the existing task and do not change the Core execution order.

**Tough patch, item 7 — 29 November 2026:**
[OD-05 §7.12](nevrotick-owner-decisions.md#712-tough-verification-time-patch--29-november-2026)
accepts the pinned Tough 0.24.0 caller-supplied verification-time patch.
The [pinned patch bundle](../tools/tough-clock-patch/README.md) carries provenance,
regression source and the selected 30 November isolated Rust results;
[assessment §12.5](windows-time-update-assessment.md#125-tough-source-patch--29-november-2026)
routes the remaining work. Strict lint, broader upstream regressions,
runtime/crypto graph admission, independent maintenance UTC and integrated
Windows qualification remain open.

**Mandatory state, item 6 — 29 November 2026:**
[OD-04 §6.6](nevrotick-owner-decisions.md#66-bounded-mandatory-state-and-broker-ledger-proof--29-november-2026)
accepts bounded mandatory state using the existing formats and owners.
[Architecture §12.1.4](windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery)
owns retention, capacity and recovery; the
[first S3.3 broker-ledger proof](../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026)
uses a simulated effect. Concrete profiles, implementation and native evidence
remain open; existing storage research and the current execution order apply.

**MSIX lifecycle, item 5 — 29 November 2026:**
[OD-05 §7.11](nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026)
accepts the joint provisioning/recovery feasibility direction and Windows Sandbox
proof. [Architecture §11.1](windows-time-architecture.md#111-transactional-takeover)
requires verified W32Time Stopped/Disabled before normal NevroTick service startup,
with isolation and independent recovery ready before handover. The
[MSIX plan §7.8](plans/windows-msix-store.md#78-owner-selected-sandbox-proof--29-november-2026)
and [W11 §4.44](../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026)
own the finite candidate and scoped guest cases. The actual production mechanism
and OPEN-3/12/14 remain open; no native pass or MSI switch follows.

**Windows wrong-date recovery, item 4 — 29 November 2026:**
[OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026),
[NV-TA-001 revision 1.14 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
and [TA §4.7](../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026)
select qualified Roughtime → existing broker coarse correction → ordinary strict
NTS → refinement. NTS failure retains justified approximate time with aged
uncertainty and precision pending. Complete source/effect evidence remains;
ordinary PKI after restoration makes no interval-wide native proof. The preceding
isolated-verifier research remains a separate alternative, not a universal V1
gate. Exact profiles and production/native qualification stay open.

**Decision-review amendments and quorum principle — 29 November 2026:**
[OD-02/OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
and [architecture §§7.2.2/8.6](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026)
separate current population, agreement, fault-qualified time enclosure and
consumer authority. [NV-TA-001 revision 1.12 §6.3](plans/time-assurance-integration.md#63-review-amendments-and-quorum-principle--29-november-2026)
and [TA §4.5](../tasks/time-assurance-integration.md#45-decision-review-amendments--29-november-2026)
require useful qualified conflict resolution, conservative complete time
hypotheses, explicit roster loss budgets and authorized outage controls.
The six-group count example selects no roster or fault budget. Production
consumers and exact profiles remain open; current execution order is unchanged.

**Early Khronos/Ananke lessons — 29 November 2026:**
[NV-TA-001 revision 1.11 §6.2](plans/time-assurance-integration.md#62-khronos-and-ananke-lessons-before-full-implementation--29-november-2026)
completes the requested item-3 research follow-up. Existing V1 obligations gain
concrete source-diversity, selection-accounting, continuity and finite-recovery
[TA acceptance refinements](../tasks/time-assurance-integration.md#44-early-khronosananke-lessons--29-november-2026).
Secure randomized recovery traversal remains a bounded candidate, with source
activation owned by OPEN-CAT-02/R-04. Full Khronos/Ananke remains post-V1; no new
numerical policy, runtime implementation or published security bound is adopted.

**Exceptional recovery — 29 November 2026:**
[OD-02 §4.6](nevrotick-owner-decisions.md#46-exceptional-recovery-and-shared-synchronization-period--29-november-2026)
accepts bounded automatic re-verification, complete time intervals, honest failure
diagnostics and a narrow qualified contradiction gate for exceptional correction.
[Architecture §8.6](windows-time-architecture.md#86-exceptional-recovery-and-synchronization-period-scheduling--29-november-2026)
and [NV-TA-001 revision 1.10](plans/time-assurance-integration.md#61-exceptional-recovery-and-the-configured-synchronization-period)
use the **same GUI-configured effective synchronization period** for recovery
rounds; no separate five-minute default. Protocol backoff and current policy
still determine actual eligibility. The [TA acceptance refinements](../tasks/time-assurance-integration.md#43-exceptional-recovery-acceptance-refinements--29-november-2026)
and [GUI handoff](../tasks/slint-gui-handoff.md#recovery-cadence-and-diagnostics-handoff--29-november-2026)
retain implementation, configuration reconciliation, pause versus mute and native
evidence. Item 3 is partially decided; numerical limits, holdover/epoch and
production qualification remain open. The HTML demo timers do not implement it.

**Production quorum — 29 November 2026:**
[OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
accepts default NTS quorum `q=3`, configurable in Advanced mode, with strict
`W >= 2`, `q <= W` working independent groups. Default three can pass with three unanimous groups.
[Architecture §7.2.2](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026)
owns grouping, retained configured quorum through loss, evidence expiry, witnesses versus
contributors and uncertainty meaning; [the source comparison](nevrotick-research-handoff.md#item-2-implementation-comparison--29-november-2026)
records the Chrony/ntpd-rs/NTPsec rationale. The five-group target, exact providers,
fault assumptions and numerical limits still need profile qualification. The
existing Core/Engine tasks own consumer enforcement. The
[v0.4 prototype](nevrotick-design-v0.4/README.md) shows draft, validation, Apply and
source-loss states; [GUI handoff](../tasks/slint-gui-handoff.md#advanced-nts-quorum-handoff--29-november-2026)
retains native integration. Items 2 and 3 remain partial; their remaining choices
and items 4–9 stay for joint discussion. No runtime or native qualification follows.

**Server discovery and joint TODOs — 28 November 2026:**
the [NTS/Roughtime collection](server-lists/2026-11-28/README.md) preserves the
complete supplied NTS directory, researched Roughtime endpoints/public keys,
immutable source snapshots, licenses and protocol limitations. The
[catalogue task](../tasks/server-catalogue-and-statistics.md) owns collection;
the [existing backlog](../tasks/development-backlog.md#joint-production-decisions--28-november-2026)
retains the other eight audit topics for joint discussion with David. OD-23 later
settles item 2's default/configurable quorum and strict working-count rule;
OD-02 §4.6 later settles item 3's recovery direction/shared cadence. Other choices
and the production server preset remain open.

**Exploit-hardening coverage — 28 November 2026:**
[Architecture §15.4](windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission)
and [hardening §6.4.2](windows-time-development-hardening.md#642-complete-artifact-and-process-coverage)
require a complete artifact, process, module and activation inventory, with
separate applicability, source implementation and observed enforcement records.
The dated source review on `a95da288` exposes remaining work; shared Cargo flags,
PE marks and laboratory readbacks do not qualify every shipping component.
The [build task](../tasks/build-optimization.md#exploit-hardening-closure--28-november-2026),
[W11-W05/W11-W10](../tasks/windows11-integration.md#exploit-hardening-closure--28-november-2026)
and [GUI handoff](../tasks/slint-gui-handoff.md#exploit-hardening-closure--28-november-2026)
own finite closure work, including native dependencies, startup policy,
generated/managed tools, resource-only DLL signing and the final complete MSIX.
[Development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
retains the current Core order; source preparation proceeds through existing
owners while Windows, fuzz, storage and signing holds keep their exact scopes.
OD-22's sanitizer checkpoint cadence does not defer required hardening design or
implementation until V1. No mitigation or release qualification follows from this
documentation update.

**Sanitizer checkpoints — 28 November 2026:**
[OD-22](nevrotick-owner-decisions.md#26-od-22--sanitizer-qualification-cadence)
places routine sanitizer qualification at coherent module completion and requires
the complete applicable matrix before V1 release. The
[sanitizer skill](../.agents/skills/testing/qa-sanitizer-qualification/SKILL.md)
coordinates five family manuals and conditional data-flow, real-time,
memory-tagging and control-flow guides. [Additional applicability](windows-time-development-hardening.md#954-additional-sanitizer-and-hardening-applicability)
keeps native and portable analysis scopes distinct and retains already-required
Windows CFG/CET with existing hardening owners. Existing module tasks and P7 own
the evidence. Detector fixtures are not product qualification; conditional
research creates no automatic campaign and execution holds retain their scope.

**V1 network scope and current routing — 27 November 2026:**
[OD-02](nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
includes NTP/NTS and Roughtime bootstrap in V1, with no PPS/GNSS/refclock product
input or user-owned timing-hardware prerequisite. [Development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
records the implemented receiving handoff, controlled Roughtime verification
and the ordered round. It also routes their remaining qualification. The [physical-reference
trial](../tasks/windows11-integration.md#reference-feasibility-disposition--26-november-2026)
remains blocked.
Do not repeat equipment questions without a changed input. RGT-C01 now joins V1
P2/P7; Khronos/Ananke, CHR-0 and other post-V1 work retain their separate placement.
Physical accuracy, positive production admission and all other unmet gates remain open.

**Roughtime implementation-source review — 27 November 2026:**
[NV-TA-001 §8.2](plans/time-assurance-integration.md#82-implementation-source-review--27-november-2026)
compares the published `roughtime` 0.2.1 client with pinned Roughenough source and
RFC 10049. It records the wire/evidence mismatches, the existing AWS-LC admission
hold, the recommended narrow reuse boundary and reported erratum 9238's fixture
implications. The [existing task](../tasks/time-assurance-integration.md) owns
TA-W02's contract freeze and the bounded portable consumer before Engine/NTS and
native integration. [Architecture §8.3](windows-time-architecture.md#83-trust-data-shown-to-users-and-diagnostics)
now distinguishes signed Roughtime date provenance from plain hints. No client,
crypto graph, provider roster or Windows recovery is qualified; current product
ordering and execution holds remain.

**Roughtime RFC contract reconciliation — 27 November 2026:**
[NV-TA-001 revision 1.9 §8.4](plans/time-assurance-integration.md#84-rfc-10049-client-contract-and-acceptance-mapping--27-november-2026)
now specifies the v1 packet/signature/Merkle rules, authenticated retry resets,
three total chained traversals, all-pairs causal check, conservative interval
propagation and reconstructible conflict evidence. The
[existing TA cases](../tasks/time-assurance-integration.md#4-independent-acceptance-cases)
map independent healthy and rejected controls; DATA-18 retains evidence custody.
The RFC semantic baseline is documented; TA-W02's checked types, resource/rate
limits, aggregation and independent fixtures remain engineering work. No test,
interoperability, crypto graph or Windows-recovery pass follows from the text.

**Restricted clock permissions plan — 27 November 2026:**
[OD-21](nevrotick-owner-decisions.md#25-od-21--restricted-local-clock-changing-permissions)
and [NV-CLK-001](plans/windows-clock-permissions.md) place CLK-0 after MT-C01,
with PQC-0 now between CLK-C01 and Khronos under OD-24 §28.1. The plan separates optional host-wide permission
restriction from mandatory V1 service isolation and records sources, limits,
implementation/qualification work and future reassessment. CLK-C01 requires an
explicit evidence-supported disposition; planning is not an implemented pass.
Current Core/P0–P7 work and execution holds retain their scope.

**Workflow clarification — 26 November 2026:**
[bounded feasibility and qualification](plans/development-plan.md#bounded-feasibility-and-qualification--26-november-2026)
makes external prerequisites finite tasks and qualifies coherent candidates at
their declared checkpoints. The W11-W01 reference task owns the blocked physical
qualification and resume condition; development §7 owns ready source work.
Required gates, evidence validity and execution holds remain.

**Architectural closure coverage — 26 November 2026:**
[architecture §22.1](windows-time-architecture.md#221-architectural-closure-coverage--26-november-2026)
maps the assessed gaps to canonical contracts and existing decision/implementation/
qualification owners. The [development workstream](plans/development-plan.md#architectural-closure-workstream--26-november-2026),
[backlog intake](../tasks/development-backlog.md#architectural-closure-intake--26-november-2026)
and [Windows execution inventory](../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026)
make prerequisites, concrete deliverables and useful/refused recovery observations
explicit. [Mandatory-state lifetime](windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery)
retains finite storage/replay/retirement decisions under the original writers.
Coverage is documentary; production choices and evidence remain open. The current
§7 source/held-qualification split, accepted scope and existing holds govern execution.

**TUF-authenticated updater — 25 November 2026:** [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
adopts the complete direct-MSIX updater. About checks metadata and offers
**Update now / Later**; Yes continues download, verification and installation for
the exact offered target, without separate routine Download/Install decisions.
[Architecture §19.8](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
owns protected admission; [W11 §4.40](../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
and the [GUI handoff](../tasks/slint-gui-handoff.md#manual-updater-contract-and-acceptance--25-november-2026)
own phased work. Both qualified trust/time/storage and surviving Windows recovery
precede live Apply. Exact client/keys/provider/native mechanisms remain open.
The [v0.4 HTML updater sample](nevrotick-design-v0.4/README.md) now demonstrates
the journey offline in memory; its
[GUI handoff checkpoint](../tasks/slint-gui-handoff.md#html-updater-prototype--25-november-2026)
records the executed checks and incomplete current browser verification.
The sample supplies no native updater, signing, hosting or installation.

**URL security update — 24 November 2026.**
The guarded update selects `url 2.5.9` and `form_urlencoded 1.2.3`
under the exact owner-approved cooldown exception. Both configured
dependency profiles passed on GNU and MSVC. The ordinary 14-day
rule remains in force.
[Owner decision](nevrotick-owner-decisions.md#url-dependency-cooldown-exception--24-november-2026)
[Verification](../tasks/build-optimization.md#clear-the-url-advisory-under-the-approved-cooldown-exception)

**Slint calendar dependency — 24 November 2026.**
The selected desktop graph replaces Chrono with `time 0.3.55` through
the pinned Slint Core 1.18.1 patch. The owner record explains the Jiff
comparison and compatibility choices. The build record carries the
calendar tests and graph evidence. Native Windows qualification remains
open. The URL security update above supersedes the calendar checkpoint's
separate advisory refusal.
[OD-13 calendar decision](nevrotick-owner-decisions.md#slint-calendar-dependency--24-november-2026)
[Build evidence](../tasks/build-optimization.md#replace-chrono-in-the-selected-slint-desktop-graph)

**Current implementation order — 23 November 2026:** use
[development §7](plans/development-plan.md#resume-in-dependency-order--23-november-2026)
for the next executable child, its independent prerequisites and the guarded
phase joins through P7. The [task map](../tasks/README.md) points to the owning
records and exact-candidate evidence. Dated reports retain their original scope.

**Direct MSIX distribution — 21 November 2026:** [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
rejects Microsoft Store publication because David rejects its broad publisher
indemnity requirements. One complete MSIX will be distributed directly. Signing
and certificate trust will be addressed later; permitted development and package
preparation continue. Store submission, refusal-first, Partner Center and
`msstore`-first directions below are historical and superseded. The
[delivery plan](plans/windows-msix-store.md), [signing guide](windows-time-signing-guide.md),
[release policy](release-policy.md) and [current W11 handoff](../tasks/windows11-integration.md#439-direct-msix-distribution-decision--21-november-2026)
retain direct-artifact/native qualification and the required security controls.
No signing, trust-provider, update-hosting or release qualification is claimed.

**NTPv5 and F323 research — 21 November 2026:** the
[source-pinned comparison](supporting-reviews/ntpv5-benefits-and-adoption.md)
compares NevroTick, ntpd-rs's experimental draft-09 implementation and the current
NTPv5 draft-10. It proposes a bounded Chrony F323 experiment over NTPv4 + NTS for
finer root-error metadata and remote frequency estimation, followed by a separate
version-specific NTPv5 evaluation if justified. The
[protocol task](../tasks/s0.1-protocol-comparison.md#ntpv5-and-f323-research-handoff--21-november-2026)
owns the evidence and conditional implementation handoff;
[development §4.7](plans/development-plan.md#47-ntpv5-and-f323-research-disposition)
preserves the current product continuation and accepted post-V1 order. These are
research proposals, not implemented support, measured accuracy or a new V1 gate.

**Timestamp qualification — 18 and 26 November 2026:** the
[W11-W01 matrix](../tasks/windows11-integration.md#timestamp-qualification-matrix--18-november-2026)
adds concrete clock/capability, RX/TX, NIC calibration, transition, fallback and
measured-benefit cases under existing CHECK owners. The
[Microsoft source refinement](plans/windows11-integration-follow-up.md#additional-packet-timestamp-checks--18-november-2026)
records generic-UDP flags, exclusive software/hardware modes, coalesced-TX limits
and SDK/source discrepancies. The finite supplier/receiver contract is settled;
actual suppliers, physical uncertainty and native qualification remain open.
Required V1 provenance stays separate from optional software/NIC adoption.
These are planned checks, not implementation, executed tests or a hardware requirement.
The [26 November refinement](../tasks/windows11-integration.md#microsoft-learn-timestamp-refinements--26-november-2026)
makes adapter-mode precedence/activation, Winsock provider identity, ancillary-only
truncation, selected SDK ABI and equal nonzero NIC cross-capture endpoints explicit
under the same owners. Application capture and the independent mapping continuation
retain their existing implementation and evidence scope.

**Production event logger plan — 17 November 2026:** the
[W11-W08 continuation](../tasks/windows11-integration.md#43511-production-event-logger-plan--17-november-2026)
turns the existing diagnostics contract into staged implementation work. Service
fixture events and Engine console records exist; production sinks and the GUI
event stream remain incomplete. The [canonical classification](windows-time-architecture.md#1232-levels-and-required-events)
adds planned Critical/High/Medium/Low/Info importance independently of technical
levels and required routing. The plan binds schema, writers, Windows delivery,
temporary collection and UI/export to their existing owners and checks. This is
planning evidence; current Core/Engine priority and execution holds remain.

**Joined protected DENY — 18 November 2026.** The
[Engine task](../tasks/engine-transport-pilot.md#joined-protected-deny-and-datagram-observation--18-november-2026)
records the sealed worker result, late Stop and abnormal retirement,
and the portable tests for native endpoint and error decisions.

**Retired protected DENY — 18 November 2026.** The
[Engine task](../tasks/engine-transport-pilot.md#retired-protected-deny-decision--18-november-2026)
records shared receive accounting, exact policy scope, ordinary reply
compatibility and the completed scripted checks. Joined worker custody
and current mutation qualification remain open.

**Same-association successor — 18 November 2026.** The
[integrated Engine and Core checkpoint](../tasks/engine-transport-pilot.md#same-association-authenticated-successor--18-november-2026)
records the private two-request allowance, the real local IPv4 bind and
the selected mixed-feedback histories. The worker control decision and
current cross-target mutation gate remain open.

**Protected pending request ownership — 18 November 2026.** The
[Engine checkpoint](../tasks/engine-transport-pilot.md#protected-pending-request-ownership--18-november-2026)
records actual backend identity transfer, receive charging, delayed cookie
publication and the selected GNU and scripted Windows checks. The
[association campaign](../tasks/engine-transport-pilot.md#selected-gnu-association-mutation--18-november-2026)
passes on its exact predecessor. Current mutation and production gates
remain open.

**Managed protected endpoint lease — 18 November 2026.** The
[Engine checkpoint](../tasks/engine-transport-pilot.md#managed-protected-endpoint-lease--development-and-line-checkpoint--18-november-2026)
records configured development and selected GNU line verification for
the issued source, negotiated endpoint, both send floors and final retired
reply guards. The [Core Known Step control](../tasks/s1.3-source-selection-readiness.md#known-step-noninteger-active-interval-control--18-november-2026)
checks rounding through actual settlement at a noninteger active span.
Current mutation and native/production gates remain open.

**Source-owned KE Preview — 18 November 2026.** The
[development checkpoint](../tasks/engine-transport-pilot.md#source-owned-ke-preview--development-checkpoint--18-november-2026)
binds the TLS target and allowed UDP endpoints to one issued configuration.
It preserves the committed revision through actual normal worker join and
keeps the managed Preview out of the protected sender. All 14 development
lanes passed, including 267 default and 514 EP1 cases in each test mode and the
64 generated issuer histories. The selected per-file metrics and native
TLS/CNG qualification remain open.

The [W11-W01 cutoff correction](../tasks/engine-transport-pilot.md#unmanaged-send-cutoff--w11-w01-boundary-verification)
preserves the original T1 while using the completed pre-send clock bracket for
unmanaged UDP admission. The real loopback regressions cover timely, exact and
late brackets. Combined Engine development checks passed in both profiles.

**Installed numeric-source configuration — development verified, 17 November 2026:**
the [current bounded Engine child](../tasks/engine-transport-pilot.md#installed-numeric-source-configuration--implementation-contract--17-november-2026)
adds explicit checked endpoint-set installation/replacement, final currentness
guards and sealed historical configuration in actual managed acquisition paths.
All13 development lanes pass on `23c91549…`:267 default/501 KE cases per
ordinary/optimized mode,89 doctests per graph, GNU/MSVC compiler/Clippy checks
and GNU rustdoc. All five external compiler checks and all five line coverage
gates pass. The 267-test instrumented run reached 95.31% to 100% line coverage.
The [final selected GNU checkpoint](../tasks/engine-transport-pilot.md#installed-configuration--final-selected-gnu-checkpoint-18-november-2026)
passes all 13 development lanes, five line gates and five per-file mutation
gates on `0910c474…`. Its 797-descriptor reconciliation includes 419 retained
causal witnesses, four current fault executions, 368 compiler-unviable variants
and six equivalents. Earlier failed raw campaigns remain recorded. Named-source,
trust, mapping and association suppliers retain their production prerequisites.
The current source-role adoption now passes179 reader controls, real819-input
physical evidence admission and bootstrap strict policy; campaigns stay closed.

**Published managed logical-source provenance — 17 November 2026, `238b9ae`:** the
[current Engine checkpoint](../tasks/engine-transport-pilot.md#managed-source-provenance--development-results--17-november-2026)
now retains the actual managed source through transport commit and independent
series/address-round reception. Same endpoints cannot substitute for source
identity; unmanaged facts remain explicitly distinct. Development passes257
default/491 KE cases per ordinary/optimized mode,83 doctests per graph and all13
development lanes, including compiler/Clippy/rustdoc checks. Reader admission passes175 Python controls
and812 physical inputs. Five actual external compiler controls and all five90%
line gates pass. All four changed-owner95% mutation gates pass independent
adjudication with zero unresolved survivors/timeouts. Session reuse retains its
historical scope. This completes the selected GNU source checkpoint.
Remote `428bf9a` logging/service/notification documentation is adopted; all605 runtime/configuration
inputs matched that published product's `744f6ea2…` evidence. Later configuration
changes above require their own affected checks. Identity grants neither
mapping, authentication, independent votes nor production sample eligibility.

**Managed restriction visibility — 17 November 2026:** the
[current Engine source child](../tasks/engine-transport-pilot.md#consumer-boundary-reinforcement--17-november-2026)
adds read-only source/endpoint policy observations through actual source handles
and managed acquisition sessions. It distinguishes retained refusals, unavailable
state, each own RATE interval/cap and captured wait; observation grants no send or
re-enable permission. Nine focused cases and all twelve development lanes pass
on `861987c9…`:254 default/488 EP1 cases per ordinary/optimized mode,78 doctests
per graph and GNU/MSVC compiler/Clippy checks. Real controlled-loopback and failing
sink cases execute. The same cases now also check managed-session errors,
nonzero endpoint binding and elapsed retained floors. All five 90% line gates
and 170 reader controls pass. Fresh source-policy/session mutation gates pass;
the other three owners reuse their original resolved qualification through the
exact source/caller bridge. This mixed-evidence GNU checkpoint supplies no new
all-five E0 campaign, native or release pass.

**Active Core/Engine work — 17 November 2026:**
[Selected-reply rejection accounting](../tasks/engine-transport-pilot.md#selected-reply-rejection-accounting--17-november-2026)
now passes all twelve development lanes on `4703646b…`: 245 default/479 EP1 cases
per ordinary/optimized mode, 75 doctests per graph, format and GNU/MSVC checks/
Clippy. Six causal counter regressions fail before the repair and pass afterward,
beside four healthy controls. Selected replies refused by final Stop/invalidation
or managed-policy failure retain their rejection charge; unsent and committed
neighbors retain their existing meaning. The public session counter assertion was
corrected from the documented contract, with other lifecycle observations preserved.
The [current five-owner results](../tasks/engine-transport-pilot.md#selected-reply-accounting--current-five-owner-results--17-november-2026)
pass all five 90% line and 95% generated-mutation gates: 704 variants reconcile
as 382 meaningful catches, 317 compiler-unviable and five reviewed equivalents,
with no timeout or unexpected survivor. Independent integrated review accepts
this bounded GNU checkpoint. The
preceding [address-round repair](../tasks/engine-transport-pilot.md#address-round-typed-error-controls-and-requalification--16-november-2026)
retains its B83 development, sensitivity and partial cohort results; none supplies
a new-candidate score. Failed attempts and resource stops remain recorded.
Main campaigns stay closed. The current source/roster/equivalence rebind passes
350 helper controls and current metric prerequisites. The default Windows
runner extension passes 66 portable controls and the
[current Windows child](../tasks/engine-transport-pilot.md#current-default-windows-guardlifecycle-exit--17-november-2026):
17 build checks, all 219 predicted discovery names and eleven actual selected
cases across 18 supervision observations. The original 120-second staging
cleanup window failed; exact owned cleanup completed under a recorded 360-second
continuation. Its verified three-file amendment is adopted in the main checkout.
H02's [two-owner preparation](../tasks/s1.3-source-selection-readiness.md#principalcombination-h02-preparation-and-discovery--17-november-2026)
now completes its [selected GNU fixture qualification](../tasks/s1.3-source-selection-readiness.md#h02-final-selected-qualification--17-november-2026)
on `a35b710d…`: 362 Python controls, 612 ordinary cases/112 doctests and 612
instrumented cases pass. Both files exceed90% line coverage. All459 variants
reconcile as285 catches,173 compiler refusals and one independently justified
equivalent; both adjusted95% mutation gates pass through separate report-only
adjudication. The original empty-E execution remains incomplete/native2; its raw
miss and failed wrapper are preserved, with zero E kill credit. Four healthy/four
fault controls establish actual raw-validation sensitivity. Main stays closed.
The [selected KE Request checkpoint](../tasks/engine-transport-pilot.md#request-final-selected-gnu-qualification--17-november-2026)
now passes on `a35b710d…`:479 instrumented cases,48/50 executable lines (96%),
and all six variants reconciled as3 catches/3 compiler-unviable/zero survivors
or timeouts. The viable generated-mutation score is100%, with no exclusions or
compiler kill credit; the baseline contains479 ordinary cases/75 doctests.
All633 descriptor identities remain bound with public campaigns closed and E
empty. Next reconcile remaining KE owners; Fault's18 Windows-only survivors
remain a separate native gate. H02's debug0 permission does not extend to KE.
Production/Core, native, hosted, release and post-V1 formal exits remain separate.
Updated skill tools remain in separate owned environments documented in TOOLING.md.
**Retained C2 KoD qualification — 16 November 2026:**
[The selected five-owner qualification](../tasks/engine-transport-pilot.md#kod-audit-corrections--selected-qualification-complete--16-november-2026)
now passes on product `0c7f5a6d…`: all five 90% line and 95% generated-mutation
gates; 637 variants reconcile as 340 meaningful catches, 292 compiler-unviable
and five reviewed equivalents, with no Cargo mutation timeouts or unresolved survivors.
Development retains 233 default/467 EP1 cases per mode, 73 doctests per graph,
GNU/MSVC checks and 347 tooling cases. The terminal-control race and EP1 reader
repairs are verified. Historical failures and one nested cleanup uncertainty
remain explicit; neither supplies kill credit. Main campaigns remain closed.
Production suppliers, optional KE metrics, native, hosted and release exits stay
separate. The dated records below retain their original candidates and scope.

**KoD owner decision — 15 November 2026:**
[NV-DEC-001 §6.5](nevrotick-owner-decisions.md#65-kod-source-lifecycle--15-november-2026)
now accepts the amended bounded same-process integration. Exact remote-endpoint
sharing replaces the proposed IP-only scope; logical-source restrictions persist
without transitive propagation. RATE continues capped probes, re-enable targets
exact current-revision records, and all applicable NTS KoD controls retain their
outstanding-UID requirement. The [Engine task](../tasks/engine-transport-pilot.md#current-kod-send-owner-cut--14-november-2026)
owns implementation and evidence. No shipped intervals, persistence mechanism or
product/native pass is selected. David's later separate restart permits reviewed
Core/Engine continuation; V10/V11 outcomes below retain their actual scope.
After RAM cleanup and David's explicit restart, the repaired admission passes
the [V13 association cohort](../tasks/engine-transport-pilot.md#v13-association-gate-and-bounded-resource-exit--15-november-2026).
Eleven GNU mutation owners remain; whole-profile/native exits stay open.
The [KoD issuer/send contract](../tasks/engine-transport-pilot.md#same-process-issuer-and-final-effect-contract--15-november-2026)
has a following [source-only laboratory implementation](../tasks/engine-transport-pilot.md#same-process-kod-laboratory-owner--source-only-implementation-15-november-2026)
through actual session/series/slot consumers. After David's explicit heavy-work
restart, [development checks pass](../tasks/engine-transport-pilot.md#kod-development-checks-complete--15-november-2026)
on 605-input candidate `c97bbe55…`: 207 default and 441 EP1 tests per ordinary/
optimized graph, 73 doctests per graph, GNU/MSVC compiler and Clippy. All 26 KoD
cases execute, including healthy public contention/release/actual queries.
Rustdoc accepts three compiler-refusal examples and one legal neighbor; raw
output does not independently expose the diagnostic causes. Old 603-input
receipts retain their historical scopes. Fresh five-owner 90%/95% qualification,
protected/NTS and production suppliers, and native evidence remain separate.

The [fresh KoD inventory/line result](../tasks/engine-transport-pilot.md#kod-inventory-and-first-line-result--15-november-2026)
records 333 passing tooling cases, a fresh 207-case/73-doctest baseline and 627
reviewed descriptors on registered candidate `b5b086eb…`. Coverage executes all
207 cases but fails the policy owner at 722/807 lines (89.47%); the other four
owners exceed 90%. Mutation remains closed. Next is bounded diagnostic/privacy
test work and fresh measurement, with thresholds and first failures preserved.

That [bounded diagnostic/privacy child now passes](../tasks/engine-transport-pilot.md#diagnosticprivacy-child-and-five-line-gates-pass--15-november-2026)
on candidate `a14f44bc…`: 208 default and 442 EP1 cases per build mode, 73 doctests
per graph and all 27 KoD cases. Fresh tooling/baseline/listing also pass; source
policy reaches 754/807 lines (93.43%), and all five owners exceed 90%. The first
89.47% failure remains historical. Mutation stays closed pending sensitivity/
generation review and bounded per-owner cohorts; branch/native/product exits
remain separate.

The [64-hint and fixed-sensitivity child](../tasks/engine-transport-pilot.md#setup-budget-and-fixed-sensitivity-verified--15-november-2026)
now passes on `a6a6f992…`: 209 default/443 EP1 cases per build mode, 73 doctests,
28 KoD cases, 334 tooling cases and all five line gates. Four exact copied-source
faults reach their intended assertions with healthy neighbors and restoration;
they earn no generated mutation credit. The [first raw source-policy cohort](../tasks/engine-transport-pilot.md#first-generated-source-policy-cohort--gate-failed-15-november-2026)
now completes all 133 variants: 61 caught, 41 compiler-unviable, 31 surviving,
zero timeouts. Its 66.30% viable score fails the unchanged 95% gate. Next repair
the focused refusal, correlation and lifecycle test gaps; four other owner
cohorts remain unrun. The 627 union stays above the 512 cap. Main stays closed;
at that candidate, actual mutex-poison evidence and broader qualification remain
open. The following child supplies the narrower public-preparation evidence.

The [six survivor controls](../tasks/engine-transport-pilot.md#six-survivor-controls--development-verified-15-november-2026)
now pass development on `9114ef7f…`: 215 default/449 EP1 cases in each build mode,
73 doctests per profile, all 34 KoD controls, GNU/MSVC checks and Clippy. Actual
mutex poisoning and the selected re-enable/receiving boundaries have scoped
behavioral evidence. Production source is unchanged. No generated kill or new
metric/native gate is credited; finish the live/final-commit controls before
fresh metric admission. The current native runner selects KE cases and cannot
supply a KoD native pass without a bounded extension.

The [live/final-commit controls](../tasks/engine-transport-pilot.md#live-and-final-commit-controls--development-verified-15-november-2026)
then pass all twelve development lanes on `c633a643…`: 219 default/453 EP1 cases
in both build modes, 73 doctests per profile and all 38 KoD cases. Four added
groups cover repeated live contention, a floor introduced after readiness and
final-leaf correlation/accounting refusal. Next re-admit current source, helper
pins, roster and inventories for fresh metrics. Main stays closed; no old score,
generated kill, native or production qualification is transferred.

The [owner-audited checkpoint/EP1 repairs](../tasks/engine-transport-pilot.md#audit-repairs--verified-closeout-16-november-2026)
now pass current development: 225 default/459 EP1 cases per build mode, 73
doctests per profile and all 336 Python controls. Actual final-guard snapshots
prevent clean cancellation becoming an internal transfer failure; real session
Stop reuse, invalidation retirement and postcommit history are covered. Both
EP1 modes require their complete admitted roster, including rejection of empty
or substituted logs. The real current reference and all 43 pins are admitted;
generated campaigns remain closed pending fresh coverage/inventory qualification.

Fresh [repaired-candidate metric preparation](../tasks/engine-transport-pilot.md#repaired-candidate-metrics--verified-preparation-16-november-2026)
now passes all five 90% line gates with 225 ordinary cases and 73 doctests.
All 629 current descriptors receive complete source/diff and generation-gap
review. Next admit separately bounded owner mutation cohorts at unchanged 95%;
current mutation qualification remains open and main remains closed.

The [V12 clock/waiter boundary repair](../tasks/engine-transport-pilot.md#clock-and-waiter-boundary-repair-v12--verified-development-16-november-2026)
now passes development on `aa0a550f…`: 231 default/465 EP1 cases per build
mode, 73 doctests per graph, 336 Python controls, five production-parent
compiler controls and four targeted causal RED/healthy/restored checks.
The interrupted V11 attempts stay recorded; the phase remains active under
David's instruction to repair failures and continue until success. Fresh
all-five coverage/catalogues and per-file 95% mutation gates are next;
no old score transfers to these changed bytes. Campaigns stay closed in main,
with unchanged 90%/95% thresholds and separate native/production/release holds.

**Current ordinary continuation — 14 November 2026:** David subsequently
requests returning to ordinary work. Resume bounded Core/Engine verification
through the configured workflow; preserve other holds and stage-only publication.
The focused result below supersedes the preceding source-only disposition;
broader historical scores retain their original scope.

The [focused hardening result](../tasks/engine-transport-pilot.md#focused-hardening-verification--14-november-2026)
now records 197 passing Python cases, twelve pure-role compiler lanes and eight
selected exact-rational doctests with their actual trait diagnostics. It closes
AUDIT-BINDING-01 within the reader-fixture scope. The first wrapper's filtered-
output reader failure remains incomplete; an independently reviewed same-source
data-only completion passes without workload reruns. The subsequent Engine
admission and twelve GNU line gates pass below; mutation, native, hosted and
release scopes stay separate.

**Preceding source-only continuation — 14 November 2026:** the
[unified handoff](../tasks/engine-transport-pilot.md#unified-handoff-source-only-continuation--14-november-2026)
holds tests, mutations, compiler-control drivers and native scripted runners.
Reader-fixture isolation and selected exact-rational/indirect-clock controls
are source corrections, not executed acceptance. Earlier results below retain
their original candidates; current source/configuration changes require later
admission and affected evidence. Keep Engine metrics and other holds explicit.

**Current Core/Engine checkpoint:** the
[V6 final qualification](../tasks/s1.3-source-selection-readiness.md#v6-final-qualification--seven-selected-owners)
completes its seven selected GNU fixture owners. Follow
[development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
for the next product child after staging.
Adaptive correction and matched finite steps share `FixturePhasePlanOwner`'s
actual reference, issue, settlement and take-once recovery paths, with explicit
numerical profiles and no production clock authority.

Product `7701e3b3` (603 inputs), executed private policy `5e127c28`, passes all
720 baseline cases (608 ordinary/112 doctests), seven 90% line gates,
3 legal/32 negative compiler controls, 21 validation specimens and all seven
95% per-file mutation gates. Its 1,243 variants reconcile as 819 caught,
408 compiler-unviable and 16 exact reviewed equivalents, with zero owner
timeouts or unresolved survivors; equivalents add no kills. The first union's
90-second timeout remains incomplete. The reviewed data-only completion passes
in 156.470 seconds; the original ledger totals 9505.109/10,800 seconds without
reset or earlier-receipt adoption. Main stays closed; branch coverage,
whole-Core/P1, native, hosted and release exits remain separate.

**Current Engine source child:** the [truthful numerical CLI result](../tasks/engine-transport-pilot.md#numerical-cli-projection--development-checks-complete-14-november-2026)
passes development checks on product `05b1a35c`: 415 ordinary/415 optimized
cases, 69 doctests, GNU/MSVC Clippy, Windows-target compilation and 43 actual
compiler controls (8 legal/35 intended refusals). Joined-only typed output
preserves original facts and explicitly denies eligibility/freshness claims;
the actual caller still supplies `None`.
The [current KE admission](../tasks/engine-transport-pilot.md#current-ke-line-gates-and-reviewed-catalogue--14-november-2026)
on 603-input product `0b7be101` passes 415 ordinary/415 optimized cases,
69 doctests, 49 compiler controls and all twelve 90% GNU file-line gates.
Its 633-descriptor catalogue is reviewed and prospectively bound; at that
checkpoint no mutation had executed and campaigns remained closed. Assess effective mutation concurrency
before the existing 95% per-file gates. The
[current main-Windows child](../tasks/engine-transport-pilot.md#current-scripted-windows-ke-exit--14-november-2026)
passes 17 build/inspection steps and 14 supervisor observations: exact discovery
of 393 library names and actual execution of all 236 scripted KE cases, with
confirmed cleanup. The other 157 library cases are listed, not executed there;
full native KE and healthy TLS/CNG/UDP remain open.
The subsequent [GNU KE scheduling correction](../tasks/engine-transport-pilot.md#ke-jobserver-resource-child--14-november-2026)
passes 309 helper tests and enforces six workers/zero extra shared tokens with
the reviewed scratch-profile guards. The bounded resource canary stopped during
preparation on its two-second observer bound, before compiler/mutation execution.
Its incomplete receipt and monitoring gap remain; no automatic retry follows.
Campaigns stay closed and these helper changes supply no new native execution or
mutation score.
The later [V9 attempt selecting all 35 variants](../tasks/engine-transport-pilot.md#association-resource-cohort-stop--15-november-2026)
passes all 415 ordinary/69 doctest baseline cases and observes six compilers,
but reaches the 4.5-GiB memory ceiling without OOM. Its 35 variants reconcile
as one unviable, six interrupted builds and 28 unstarted: no score or resource
pass. Stopped build copies are deleted; the next larger-memory profile remains
a proposal requiring fresh headroom and reviewed admission.
No hosted, Core-positive or release pass follows from these scoped results.
V5's incomplete receipt and earlier results retain their original scopes.
The later [V10 full raw association cohort](../tasks/engine-transport-pilot.md#v10-complete-raw-cohort-and-monitor-stop--15-november-2026)
finishes 28 caught/seven unviable variants with no misses/timeouts, beside
415 ordinary/69 doctest baseline passes. It remains incomplete: the strict
two-second monitor gate trips at 2.177575426 seconds and final tool/vendor
admission is unestablished. Peak owned memory is 5,029,515,264 bytes with no
limit events; no qualified score/resource pass follows. Raw evidence remains,
scratch is retired, and another campaign needs a changed reviewed approach.
The [V11 attempt and diagnostic](../tasks/engine-transport-pilot.md#v11-early-admission-stop-and-contention-diagnosis--15-november-2026)
stop before tests or mutants execute: an allocation scan violates the unchanged
two-second guard during early admission. Four isolated actual-admission probes
support lowering the inventory hashing pool from twelve threads to two while
retaining every file check. The [repair](../tasks/engine-transport-pilot.md#inventory-concurrency-repair-and-current-role-readmission--15-november-2026)
passes 35 focused Python controls and actual stable-core tool admission; two
current helper/test pins are re-admitted. The subsequent
[V13 exit](../tasks/engine-transport-pilot.md#v13-association-gate-and-bounded-resource-exit--15-november-2026)
completes all 35 variants (28 caught/seven unviable) with actual final custody and
maximum observer freshness age 1.375076063 seconds. Independent review accepts
the association file's 95% mutation gate and that bounded resource cohort.
Peak counted memory is 5,724,635,136 bytes with zero limit events. Whole-profile
qualification remains false; V10/V11 do not become passes.

The owner's [additional H01–H09 handoff](../tasks/engine-transport-pilot.md#additional-contract-and-integration-handoff--14-november-2026)
continues from that source. H01/H04/H05 are already addressed; H02 semantic
equality guards, H03 worker visibility, H06 combined tray termination and H09
explicit EP1 CI routing now pass their integrated focused source checks and
actual compiler controls on preceding candidate `1cbddfb3`. H02's principal/
combination metric owners remain separate from phase/Step qualification. H07
remains conditionally deferred. H08's pending owner decision in NV-DEC-001 §6.4
and H09's actual hosted acceptance remain open.

The [14 November main-host Engine continuation](../tasks/engine-transport-pilot.md#nested-worker-native-custody-child--14-november-2026)
records all 17 build/inspection steps, 14 supervisor observations and all 235
scripted KE cases on historical 603-input product `1cbddfb3`: 232 flat cases plus three
separately executed exact nested-worker tests. Actual discovery matches all 392
library identities, and every observation confirms completed cleanup. At the Core V6 checkpoint, Engine and native-critical bytes were unchanged;
the new CLI child changes Engine receiving/output source. These historical
native results retain their earlier bytes and do not qualify that delta; this is no whole-product V5 or V6 native pass.
Full native KE, real TLS/CNG/UDP, services and release remain open. These results
lift no unrelated hold and supply no production-positive acquisition issuer.

The [private conditional numerical receiver](../tasks/engine-transport-pilot.md#conditional-numerical-receiver--source-development-13-november-2026)
has a [Rust 1.100 continuation](../tasks/engine-transport-pilot.md#receiver-qualification-continuation--13-november-2026)
on candidate `82a19ffa`: 410 ordinary and 410 optimized tests, format and GNU/MSVC
Clippy pass with unchanged input bookends and verified resource cleanup. Its
actual caller supplies `None`, preserving numerical unavailability and original
history. All 34 GNU/MSVC ownership/privacy compiler controls and 69 doctests pass.
Synthetic capture-forwarding controls detect both whole-capture and UTC-only
substitution, with no generated-mutation or native credit. Future KE metric
campaigns require fresh source/helper/inventory admission and per-owner
90% coverage/95% mutation gates.
Earlier checkpoints and the 607/E9 results below retain their historical scopes.

The preceding [Engine receiving continuation](../tasks/engine-transport-pilot.md#protected-historical-result-through-actual-join--bounded-contract)
preserves a genuine protected reply through the actual invocation, worker join
and consume-once result. A sealed private history retains the original receipt,
full header, clock brackets, endpoints/socket identity and invocation chart.
Its historical post-admission pool counts stay distinct from initial KE counts
in the unchanged CLI. Preview carries no protected history; poison and later
panic cannot turn retained facts into a normal-retirement claim.

Candidate `964a9573` passes 400 ordinary and 400 optimized tests, including all
222 KE cases each, 69 doctests (56 compile-only), format and GNU/MSVC static
checks. All twelve selected GNU 90% file-line gates pass; `job.rs` measures
211/231 lines (91.34%). Branch evidence and native Windows execution remain
separate. The valid-tag zero-T2/T3 cases retain exact bits without weakening the
plain pilot's nonzero timestamp invariant or issuing a numerical sample.

All 607 mutation descriptors across twelve exact catalogues now have independent
actual-outcome review: raw 362 caught, 199 compiler-unviable and 46 missed, zero
timeouts/exclusions. The existing data-only APIs separately adopt exactly nine
source-reviewed ledger equivalents. Its raw 112/121 and exit 2 remain immutable;
adjusted 112/112 adds zero kills. Seven selected generated GNU gates pass. The
other 37 misses are Windows-only across five owners; their custom gates stay
incomplete, including recovery despite its raw 95.18%. There is no pooled score,
native pass or product-completion percentage. The existing task retains the
per-owner table, exact receipts and generation alternatives.

Fourteen ownership/privacy compiler controls pass on GNU/MSVC, alongside six
provider regression controls. All 274 affected Python tests pass on the final
metadata; fourteen real-artifact negative controls preserve exact-role,
source/proof custody and accounting rejection. The dossier explicitly separates
checked-owner invariants from arbitrary forged states and current identity from
historical candidates. Only registry/dossier/policy metadata changes during the
adoption; product Rust/Cargo/fixture bytes and candidate `964a9573` stay unchanged.
Execution is closed with exact E9; all thresholds and Native holds remain.

The fixed resource controls distinguish reclaim from OOM. Observed six-worker
cohorts finish under unchanged configured 3-GiB/512-MiB/512-task limits, with zero
OOM/PID-limit/observer failures and independently verified cleanup. Exact peaks,
command-boundary storage samples and the first process cohort's missing live
capacity observation retain their separate limits. Disposable build trees are
deleted. Three source-copy sensitivity faults are detected beside ten healthy
checks and add zero generated kills. Chart sensitivity uses the component's
pre-step oracle; the worker's self-derived chart witness remains an explicit
limit. Constructor, generic, field-transfer, atomic/order, wiping and Windows-
only gaps remain in the existing task; no broader qualification is claimed.

Production Core-positive acquisition still needs its real configuration/path/
trust, association, clock/mapping, date/scale and uncertainty suppliers. No
history insertion, estimator vote, fresh-synchronization or clock authority is
introduced. Public execution remains one-shot and never-send by default.
Provider/trust, complete worker/service, Core, package and release exits remain
open; formal, native, fuzz, storage and UI holds retain their existing owners.

WSL cleanup deletes obsolete evidence and unused compiler targets without
compression. The latest cycle removes 1.12 GB of terminal mutation scratch,
duplicate source copies and fourteen superseded failed-run/control bundles.
After the new cohort reviews, another 33.87 MB of superseded failed-trial data
is retired. The renewed cleanup deletes obsolete controls/proof scratch, four
generated snapshot worktrees, the unused warm build cache and an exact duplicate
source: about 0.62 GB more recovered. Unique authored snapshot changes survive
in 1.87 MB of plain source patches with verified exact restoration. External
NevroTick data now measures 2.59 GB, including installed tools/vendors and
protected working copies; WSL has 18.12 GB available at that sample.
Current-required source/results and coverage JSON remain.
Retired raw evidence cannot be replayed; its historical summary grants
no reuse credit. Exact custody and measured recovery stay in the existing task.
Historical cumulative deletion totals are not current retained size.

For the single editable product metadata source and build-time pipeline, start
with [metadata/](../metadata/README.md). Its [five-stage contract](plans/windows-package-metadata.md#13-metadata-pipeline-implementation--7-november-2026)
keeps generated source separate from actual component, native and release evidence.


Agents start with [AGENTS.md](../AGENTS.md), choose the existing task and relevant
rows below, then load the matching [repository skills](../.agents/skills/README.md).
Use the [testing contract](../.agents/skills/testing/CONTRACT.md) to select evidence.
The plan is distributed by responsibility; these links locate its owners without
creating another specification.

The [development execution plan](plans/development-plan.md) consolidates the
P0–P7 sequence, NTP/NTS priorities, upstream evaluation, explicit implementation
contracts, mandatory skill reading by phase and phase-end acceptance. Use it to
assign the next bounded development task; the canonical documents below continue
to own requirements, and task records own executed evidence.

The [9 November progress reconciliation](plans/development-plan.md#progress-reconciliation--9-november-2026)
maps completed Core/engine/service and laboratory crypto children to the still-open
P0–P7 product exits. The private KE-to-request handoff now has its
[bounded source/host qualification](../tasks/s0.1-crypto-feasibility.md#handoff-sourcehost-final-qualification--9-november-2026).
The [10 November prepared-Sandbox checkpoint](../tasks/s0.1-crypto-feasibility.md#ordinary-aes-native-checkpoint--10-november-2026)
adds CPU admission and 19 ordinary AES native passes in its SAC-off laboratory
profile. The [native KE refusal checkpoint](../tasks/s0.1-crypto-feasibility.md#native-ke-refusal-checkpoint--10-november-2026)
adds a retained release/v3 link, separate static readback and five actual guest
admission/connect/TLS-refusal cases. Healthy certificate trust, KE/exporters and
cleanup qualification remain open. The [healthy fixture's source/resource checkpoint](../tasks/s0.1-crypto-feasibility.md#source-preparation-and-resource-stop--10-november-2026)
records its reviewed contract and uncompiled source; compiler/native work stopped
before guest dispatch at 928 MB available host memory, below the 2048 MB minimum.
Preserve the guest and WSL settings until David resumes after establishing
headroom. Metadata qualification retains its separate owner and incomplete exit;
it is not the current Core/Engine action.
These fixture results do not establish an integrated
authenticated client, native clock synchronization or release readiness.

| Question | Source of truth |
| --- | --- |
| Where is protected NTS datagram integration now? | The [12 November source checkpoint](../tasks/engine-transport-pilot.md#materialized-cutoff-control-gnu-checkpoint--12-november-2026) records EP2–EP4 association, protected-datagram and receipt/history custody plus bounded same-invocation recovery. The accepted [cookie-return](nevrotick-owner-decisions.md#61-s22-cookie-reissuance) and [zero-cookie](nevrotick-owner-decisions.md#62-s22-zero-replacement-cookies) policies have bounded source transitions. Public execution remains one-shot and never-send by default. The earlier [Windows scripted-component exit](../tasks/engine-transport-pilot.md#ep3-windows-scripted-component-exit) records 106 scripted KE component tests on Windows, on its earlier source candidate only. Real TLS/CNG/UDP, remaining critical-owner gates, production issuers/Core history and release remain unqualified. The [13 November checkpoint](../tasks/engine-transport-pilot.md#complete-current-inventory-and-data-only-adoption--13-november-2026) records actual worker join and sealed historical-result custody; all 607 variants have scoped accounting. That checkpoint is published as `5dd75df`; the preceding [Rust 1.100 receiver continuation](../tasks/engine-transport-pilot.md#receiver-qualification-continuation--13-november-2026) on `82a19ffa` passes 410 ordinary/410 optimized tests, 34 ownership/privacy controls and 69 doctests, with the actual caller supplying `None`. The selected [V6 Core exit](../tasks/s1.3-source-selection-readiness.md#v6-final-qualification--seven-selected-owners) and [truthful CLI development checkpoint](../tasks/engine-transport-pilot.md#numerical-cli-projection--development-checks-complete-14-november-2026) retain their recorded scopes. Follow [development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent) for the current next child and prerequisites. The historical main-host scripted scope above changes no full native/provider gate. Future KE metric campaigns retain fresh source/helper/roster/inventory admission and their required gates. |
| What is the Rust/Cargo 1.100 migration status? | Rust 1.100.0 and the accepted 14-day dependency cooldown retain their [bounded-worker qualification checkpoint](../tasks/build-optimization.md#rust-1100-qualification-continuation--13-november-2026). David then requests [restoring the previous worker limits and publishing](../tasks/build-optimization.md#owner-requested-worker-restoration-and-publication--13-november-2026); the full restored-concurrency Rust matrix is not rerun. Current construction/policy checks and earlier executed rows keep their distinct candidate scopes. The [review](supporting-reviews/rust-1.100-upgrade-review.md#final-release-implementation-follow-up--13-november-2026) explains the upgrade. Native Windows, coverage/mutation/generation and release qualification retain their owners; old Engine metrics do not transfer. |
| What code exists now, and which results apply to it? | [Current implementation summary](windows-time-architecture.md#1-current-state-capsule), backed by the workspace manifests, lockfile, source and linked candidate-specific task evidence. Dated baseline and review records below remain historical. |
| Which OS integration assumptions have been challenged against CVEs and platform documentation? | [8 November OS-integration research](supporting-reviews/windows-os-integration-risk-research.md) maps actual/proposed APIs, primary CVE analogues, version/feature exclusions and paired checks. [W11 §4.37](../tasks/windows11-integration.md#437-os-integration-vulnerability-research--8-november-2026) routes the work; R-05 and ST-W03 retain the two explicit refinements. The [9 November integration map](supporting-reviews/windows-os-integration-risk-research.md#8-skill-and-document-integration--9-november-2026) locates canonical rules, skill entry points, shared QA and intentionally unchanged coverage. This is bounded research, not a new confirmed vulnerability, full audit or native pass. |
| Are the Windows services ready for integration? | [Current W11-W05/S3.1 handoff](../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026): portable lifecycle/SCM/privilege code and two laboratory SCM hosts are available for source integration preparation. Qualified product adoption, final identities/provisioning and native Windows validation remain open; the handoff names owners and observable exits. |
| Which privileges may each service retain? | [Architecture §4.1.1](windows-time-architecture.md#411-service-privilege-profiles) owns the exact engine/broker sets, complete token admission and scoped clock privilege. The [API rationale](plans/windows11-integration.md#service-privilege-source-review--9-november-2026), [paired checks](windows-time-development-hardening.md#service-privilege-profile-qualification) and [W11-W05/W11-W10 handoff](../tasks/windows11-integration.md#438-service-privilege-profile-handoff--9-november-2026) record the complete portable representation, both-role startup gate, current platform/caller qualification and unqualified native/installed behavior. |
| How is service management limited to NevroTick while preserving administrative recovery? | [Canonical route/admission policy](windows-time-architecture.md#421-service-management-admission-and-administrative-recovery), [Microsoft source review and hardening map](plans/windows11-integration.md#service-management-hardening--7-november-2026) and [W11-W05 assignment](../tasks/windows11-integration.md#w11-w05-observe-effective-scm-maintenance-and-process-policy). Separate SCM principal rights, protected application admission and current effect guards; MSIX peer/provisioning/recovery behavior remains unqualified. |
| How should agents create, manage, harden, log and optimize Windows services? | [implement-windows-service](../.agents/skills/implementation/implement-windows-service/SKILL.md) routes the maintained SCM/native guide, canonical service/diagnostic/resource contracts and W11-W05/W11-W08/W11-W10. The [7 November source refinement](plans/windows11-integration-follow-up.md#additional-service-practices--7-november-2026) adds argument-channel separation, effective unattended errors, mutex crash/thread semantics and conditional environment/startup cases. Source preparation supplies no native permission or service/package pass. |
| What should a development agent do next, and which skills must it read and use? | [Development execution plan](plans/development-plan.md): [whole-lifecycle skill owners](plans/development-plan.md#development-lifecycle-and-skill-ownership), P0–P7 skill map, acceptance gates, next executable task and [development delegation](plans/development-plan.md#development-delegation). [Codex operation](../TOOLING.md#codex-subagent-operation) distinguishes agent capacity, writer isolation and existing build/test budgets. |
| Which recommendations from the engineering article were admitted into our skills? | [Habr review and judge decisions](../.agents/plans/2026-10-30-skill-quality.md#habr-engineering-article-review--9-november-2026): all 35 review units, source qualifications, one Cargo package-identity clarification and no new skills. This is instruction coverage, not application qualification. |
| How will users acquire NevroTick through WinGet, and when is that work due? | [OD-17](nevrotick-owner-decisions.md#21-od-17--winget-capability-before-v1), [WGT-0](../ROADMAP.md#wgt-0--winget-distribution-capability-before-v1) and [the WinGet plan](plans/winget-distribution.md) require capability preparation/qualification before V1 under P6/P7 and [W11-W10](../tasks/windows11-integration.md#436-winget-distribution-before-v1--7-november-2026). Qualify a non-Store source/identity for the complete direct MSIX; distinguish WGT-C01 readiness from WGT-C02 live availability and catalog updates from customer upgrade execution. |
| What is the order after V1 is released? | [OD-16 §20.1](nevrotick-owner-decisions.md#201-mathematics-experiments-first--13-november-2026) is superseded in ordering by [OD-16 §20.4](nevrotick-owner-decisions.md#204-nts-pool-srv-first--29-november-2026): [NTS-SRV-0](../ROADMAP.md#nts-srv-0--nts-pool-discovery-after-v1) comes first after actual V1 release, followed by [MATH-0](../ROADMAP.md#math-0--post-v1-mathematical-estimation-experiments) second after NTS-SRV-C01. [OD-20](nevrotick-owner-decisions.md#24-od-20--supplementary-certificate-distrust-after-v1) places [TRUST-0, certificate distrust/revocation](plans/post-v1-certificate-distrust.md) third, after MATH-C01 and before [multithreading](plans/post-v1-multithreading.md). [OD-21](nevrotick-owner-decisions.md#25-od-21--restricted-local-clock-changing-permissions) then places [CLK-0/CLK-C01](plans/windows-clock-permissions.md) after MT-C01; [OD-24 §28.1](nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026) places [PQC-0/PQC-C01](plans/post-v1-pqc.md) next, then Khronos, GeoIP and Android. Existing tasks retain evidence; no V1 correctness duty is deferred or current hold lifted. |
| Where is optional restriction of Windows clock-changing permissions planned? | [NV-CLK-001](plans/windows-clock-permissions.md) and [CLK-0](../ROADMAP.md#clk-0--restrict-local-clock-changing-permissions): Microsoft sources, supported-profile limits, tokens/policy/provisioning, reversible lifecycle, native qualification and future reassessment. Existing W11-W05/W11-W10 own the consumers; CLK-C01 follows MT-C01 and immediately precedes PQC-0, then Khronos under OD-24 §28.1. This adds no V1 blocker or exclusive-control guarantee against an unrestricted administrator. |
| Where are OneCRL, CRLite and Windows distrust-policy differences planned? | [NV-TRUST-001](plans/post-v1-certificate-distrust.md) records dated primary evidence, actual accepted-chain enforcement, authenticated updates, coverage/freshness, wrong-clock recovery, association invalidation and separate root-policy scope. Both integrations are explicitly post-V1 under OD-20; the [crypto task](../tasks/s0.1-crypto-feasibility.md#post-v1-certificate-distrust--trust-0-14-november-2026) coordinates TRUST-C01 with engine/Windows/delivery owners. This creates no supplemental-feed V1 gate and no implementation or browser-policy-parity claim. |
| Which task owns each phase, integrated slice and deferred continuation? | [Task index](../tasks/README.md) maps existing implementation and evidence records; the [grouped deferred backlog](../tasks/development-backlog.md) supplies uncovered phase parents and activation criteria. The development plan still controls order and acceptance; task presence proves no readiness or completion. |
| What must formal proofs actually establish, and what is still unproved? | [OD-10 §14.2](nevrotick-owner-decisions.md#142-proof-purpose-and-completion--6-november-2026) and the [product-guarantee debt](../tasks/development-backlog.md#product-guarantees-still-open) define scope, missing composition and completion; the [agent workflow](../.agents/skills/testing/references/formal-verification.md) prevents helper/tooling counts from replacing useful guarantees. All formal execution remains post-V1 under §14.1. |
| Where are the personal project direction, future platforms and DNS plans recorded? | [Product roadmap](../ROADMAP.md): Android local SNTP bridge, ADB setup/restoration and feasibility gates; [system-wide Windows DNS/cache design](plans/system-dns-cache-design.md) for DoQ-only upstream resolution with leaf/intermediate pinning, DNSSEC acceleration/multicore work and bounded adaptive caching. The Windows execution plan continues to own current work, phase readiness and acceptance. |
| How should Roughtime work with NTS and Khronos/Ananke? | [Current OD-02 scope](nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026), [time-assurance design](plans/time-assurance-integration.md) and [shared task](../tasks/time-assurance-integration.md): RGT-C01 is V1 P2/P7 bootstrap-to-NTS work; KHR-C01 remains a separate post-V1 reserve exit. Preserve dated census/provenance, bounded interval/key policy, failure/epoch/resource rules and Windows gates. Roughtime-only qualification does not require Khronos or a PPS product input. |
| What data should the default-source catalogue and source-quality history retain, and where might it live? | [Server catalogue and statistics draft](plans/server-catalogue-and-statistics-draft.md): data inventory, authority and provenance, selected SQLite advisory Q with bounded RAM and conditional detailed history, catalogue verification, database protection and optional NTS pinning. [Storage and format tables](plans/server-catalogue-storage-tables.md) provide the companion data/location/encoding/rationale/capacity/security matrices. Q requires workload-derived hard complete-family `B_Q` and automatic bounded cleanup (former 10 MB production target superseded; 100 MB candidate only). V1 compact recent observations and disjoint final summaries use the selected 48h windows; concrete schema/build/settings, late cutoff, loss/durability model, C/H representations/defaults, remaining limits, cryptographic providers and runtime implementation remain open or unqualified as stated there; the later shipped-catalogue direction and separate publisher input stage are recorded below. |
| How should a compact release catalogue include hundreds of sources, Roughtime keys and future collection tooling? | [Binary catalogue refinement](plans/server-catalogue-binary-format.md): prefer binary delivery, with constrained CBOR and generated immutable tables as candidates; require Roughtime key/profile material in the first schema; the [offline publisher collector](../tools/server-catalogue/README.md) implements bounded local candidates and semantic diff. The [existing catalogue task §8](../tasks/server-catalogue-and-statistics.md#8-offline-publisher-collector--4-november-2026) owns its exact verification evidence and remaining build/admission work. Catalogue size does not enlarge the active-source set, settle OD-03 or implement RGT-0; selected SQLite Q qualification retains its separate scope; Q-J is historical/reference material. |
| Which catalogue decisions remain open, including expected DNSSEC protection? | [Catalogue open-question register](server-catalogue-open-questions.md) consolidates OPEN-CAT-01–03 and the proposed per-source DNSSEC continuity rule. It preserves Roughtime-first bootstrap, existing DNS validation owners and the current Core queue; no new preset, encoding, validator or release blocker is selected. |
| Where are the origins and qualification scenarios for borrowed DNS mechanisms? | [DNS upstream lessons and adaptation plan](plans/dns-upstream-lessons.md): pinned Unbound, AdGuard Home/dnsproxy, Pi-hole FTL and dnscrypt-proxy sources; eighteen lessons, including the [DNSSEC/cache follow-up](plans/dns-upstream-lessons.md#dns-r11-reuse-verification-results-bound-to-exact-content-and-proof-scope), with observed mechanisms, proposed adaptations and existing DNS-C owners; the [Security-kit follow-up](plans/dns-upstream-lessons.md#security-kit-follow-up-cache-contracts-and-regression-cases) adds TS cache contracts and source-derived regression cases under the same owners. |
| Where are protected key storage, VBS fallback and their evidence gates owned? | [Architecture §12.1.2](windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback), [protected-storage plan](plans/windows-protected-storage.md), [development workstream](plans/development-plan.md#84-protected-optional-storage-design-and-qualification) and [provider qualification](windows-time-development-hardening.md#641-protected-storage-provider-qualification). |
| What would a custom application VBS enclave protect, and what comes next? | [24 November boundary/feasibility plan](plans/windows-vbs-enclave.md): proposed NTS association/request/reply custody, actual host secret-ingress gap, configuration-authority limits, explicit outcomes, paired cases and separate runtime/build/signing gates. The [existing storage task](../tasks/windows-protected-storage.md#8-custom-enclave-planning--24-november-2026) owns one ready source-only card; product adoption, implementation and native qualification remain unresolved. C1 and current development order are unchanged. |
| Where are source examples and adaptation limits for protected Windows storage? | [First upstream review](plans/windows-protected-storage-upstream-lessons.md) and [second upstream review](plans/windows-protected-storage-upstream-lessons-2.md): pinned implementation/test sources, adaptation limits and future checks. The second adds directory authority, indeterminate commits, crash/protocol models, per-call CNG contracts, behavioral mitigation checks, RedirectionGuard and conditional rollback research. |
| What should an agent do with the protected-storage research? | [Protected-storage agent task](../tasks/windows-protected-storage.md): bounded work items, prerequisites, owners, independent expectations, healthy/defect controls and candidate-specific evidence, mapped to the existing storage plan. The native experiment pause and current development priority remain unchanged. |
| Which Microsoft Windows 11 mechanisms should be evaluated, and where does their work belong? | [Windows 11 integration research](plans/windows11-integration.md), [Microsoft Learn follow-up](plans/windows11-integration-follow-up.md), [phase workstream](plans/development-plan.md#85-windows-11-integration-research-and-qualification) and [agent task](../tasks/windows11-integration.md): packet timestamps, sleep/timer behavior, DNS/WSH integration, service/MSI/COM lifetimes, resource signals, CNG, diagnostics and future UI. The follow-up adds exact completion, metadata, permission, tracing and partial-replacement cases plus source discrepancies. Existing CHECK/DNS-C/ST-T owners and conditional triggers apply; no native pass or automatic API/dependency adoption. |
| Which Windows work can reuse Microsoft components, and what remains product-owned? | [Architecture reuse register](windows-time-architecture.md#1862-windows-component-reuse-and-binding-coverage), [development-plan handoff](plans/development-plan.md#44-apply-windows-component-reuse) and [grouped backlog](../tasks/development-backlog.md#windows-component-reuse-at-existing-stage-entry). [W11 task §4.29](../tasks/windows11-integration.md#429-windows-component-reuse-routing--5-november-2026), [storage §6.7](../tasks/windows-protected-storage.md#67-windows-binding-coverage-and-reuse--5-november-2026) and [UI handoff](../tasks/ui-m0.md#windows-component-reuse-handoff--5-november-2026) own the exact API/version map, VBS-symbol gap and conditional wrappers/toolkits. Published packages and upstream main differ; this review selects no dependency or toolkit and lifts no execution hold. |
| How are production clock-correction limits prepared? | [W11 §4.31](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026) maps fields, provenance, proposed measurements and admission controls to S0.4/S0.7/P4 and W11-W02/04/05. Actual combined-rate accounting, late durable settlement, holdover assumptions and conditional recovery exposure refine OPEN-5/7/13; production values, decisions and native evidence remain open. Current product work follows development §7; formal work follows OD-10 §14.1's post-V1 deferral. All execution holds remain. |
| Which Windows configurations are intended, and what evidence is missing? | [OD-14](nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope) and [W11 §4.32](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026): Windows 11 26H2 x64 and Server 2025 x64 Desktop Experience, two first fixtures and shared controls. Exact profiles, actual availability, Server delivery and candidate-specific results remain open under existing owners; no stable support or native pass is declared. |
| Which product capabilities and user journeys are intended? | [Feature specifications, F-01–F-10](windows-time-features.md#2-feature-specifications) and [essential journeys](windows-time-features.md#6-essential-user-journeys). |
| Is SOCKS5 part of first Windows delivery? | No. [OD-11](nevrotick-owner-decisions.md#15-od-11--socks5-scope-and-deferral) and [SOCKS-0](../ROADMAP.md#socks-0--optional-socks5-time-acquisition) defer proxy support beyond P0–P7. Direct interface/family and successful-path reuse stay in current work. The [limited future profile](windows-time-architecture.md#limited-socks5-profile--deferred) uses loopback/no-auth/local-DNS; the [existing engine task](../tasks/engine-transport-pilot.md#socks5-feasibility-and-deferral--5-november-2026) owns implementation/check preparation. |
| How is the selected complete MSIX hardened for direct distribution with services? | [MSIX plan](plans/windows-msix-store.md), [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026), [architecture §19.4](windows-time-architecture.md#194-future-complete-msix-gate), [signing guide](windows-time-signing-guide.md) and [current W11-W10 task](../tasks/windows11-integration.md#439-direct-msix-distribution-decision--21-november-2026): content integrity, sealed executable paths, signer-compatible per-role protections, supported service provisioning and recovery. Continue local preparation while signing is deferred; final direct-artifact/native qualification remains open. |
| How do we maintain extensive, correct Windows product/package metadata for either MSIX or a later MSI route? | [Windows metadata contract](plans/windows-package-metadata.md): per-binary VERSIONINFO, direct MSIX identity/resources, conditional MSI fields, shared value sources and independent readback through verified windows-rs APIs. Store projections are legacy consumers to reconcile. Its [service/diagnostics refinement](plans/windows-package-metadata.md#12-service-and-diagnostics-metadata-refinement--7-november-2026) owns applicability of the single [bounded field catalogue](supporting-reviews/windows-service-metadata-catalogue.md). Use [maintain-windows-metadata](../.agents/skills/implementation/maintain-windows-metadata/SKILL.md) for field authority, storage, generation and artifact comparison. OD-05 §7.6/§7.9 and W11-W10/P6 retain ownership and qualification. |
| Which stable releases are supported, and how are unsafe releases or compromised publication authority handled? | [Release policy](release-policy.md): current no-stable status, proposed first-stable support/backport baseline, exact candidate promotion, direct-channel containment, compatible corrective releases and incident recovery. [Existing W11 task §4.21](../tasks/windows11-integration.md#421-release-operations-integration--4-november-2026), as amended by §4.39, owns remaining decisions/rehearsals; no support commitment or native/account pass follows from the document. |
| Can a direct release carry independently checkable evidence of its source and build? | [Enhanced build provenance](plans/release-provenance.md) records the possible attestation, reproducible-build and delivered-payload chain and its limits. [OD-05 §7.5](nevrotick-owner-decisions.md#75-optional-enhanced-build-provenance--4-november-2026) keeps this assurance optional; §7.9 removes Store processing from the selected route. Existing artifact custody, SBOM/licence, integrity and installed-product checks remain required. |
| What owns the behavior, authority and state? | [Component architecture](windows-time-architecture.md#3-component-architecture-and-authority), the task-relevant technical sections and [accepted owner decisions](nevrotick-owner-decisions.md). |
| How are leap seconds, silent-LI servers and Windows event ownership handled? | [Architecture §10.5](windows-time-architecture.md#105-leap-seconds-and-time-scales) owns the selected contract; [NV-LP-001](plans/leap-second-policy.md) records primary evidence, local knowledge, source/guard/Windows behavior; [S1.4's task](../tasks/s1.4-leap-policy.md) owns implementation cases and remaining native gates. |
| What exactly admits the first pure leap-knowledge child? | [S1.4 entry and finite-input tables](../tasks/s1.4-leap-policy.md#11-entry-conditions-after-the-current-core-checkpoint) retain its prerequisites and finite bounds. The [selected pure checkpoint](../tasks/s1.4-leap-policy.md#pure-leap-final-qualification--6-november-2026) now qualifies history/coverage/rule construction, interpretation and atomic replacement, with exact receipt reconciliation. Full acquisition and native integration remain separate. |
| Which phase is ready, and what must it prove? | [Architecture §21](windows-time-architecture.md#21-delivery-phases-and-readiness-gates): P0–P7, including the bounded S0.1–S0.7 experiments. |
| What integrated slice should the task deliver? | [Feature plan §9](windows-time-features.md#9-delivery-slices-for-agentic-development): UI-M0 and S-0–S-6, with prerequisites, owners and exit evidence. |
| What must a user-visible product scenario demonstrate? | [Feature plan §8](windows-time-features.md#8-acceptance-scenarios-and-evidence): AC-01–AC-26, mapped to technical checks; AC-23–26 cover the adopted updater. |
| What technical/security result is required? | [Architecture §20.2](windows-time-architecture.md#202-acceptance-catalog): CHECK-1–CHECK-27, independent expected results, protected effects, valid controls and stage/owner. |
| How should hardening reviews and test-completeness follow-ups be interpreted? | [Independent review](../.agents/skills/testing/qa-independent-review/SKILL.md) distinguishes source, attributed results, inspected raw evidence and reruns. The [18 November reconciliation](../.agents/plans/2026-10-30-skill-quality.md#hardening-review-reconciliation--18-november-2026) retains current product owners. [Shared-verifier case identities](../tasks/build-optimization.md#shared-verifier-case-identity-follow-up--18-november-2026) remain planned for the next substantive verifier edit; existing package/sentinel and stronger Engine roster checks retain their scope. |
| What is in scope for the current UI prototype? | [Architecture §16.5](windows-time-architecture.md#165-restricted-first-ui-milestone-ui-m0): M0-01–M0-08 and D1–D3 deferrals/re-entry gates; [UI-M0 task](../tasks/ui-m0.md) for implementation ownership and evidence. |
| Which UI toolkit should the next agent use? | [OD-13](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit) selects Slint and incorporates the accepted local migration/licence scope. The [GUI handoff](../tasks/slint-gui-handoff.md) and [S0.5](../tasks/s0.5-ui-comparison.md) own implemented fixture behavior, GPL-3.0-only original GUI, branch evidence and remaining native/backend/text-approval/hardening work. Win32 and comparison receipts retain their exact historical scope; merged-candidate checks are separate. |
| How should translators add UI languages and how are binary catalogs delivered? | [UI localization](plans/ui-localization.md), under [OD-15](nevrotick-owner-decisions.md#19-od-15--externalized-ui-translations-and-binary-catalogs): editable JSON → validated CBOR → shared typed Rust presentation catalog. All raw catalogs remain untrusted; the 6 November threat amendment covers independent contracts, isolated conversion, bounded admission and critical-meaning review/fallback. Slint, tray/notifications and accessible names share one policy; source work belongs to S0.5, actual adopted-locale/native evidence to P5. |
| Which unresolved decisions or investigations gate dependent work? | [Open decisions](windows-time-architecture.md#22-open-decisions-and-release-blockers), [owner-decision procedure](nevrotick-owner-decisions.md) and [research assignments](nevrotick-research-handoff.md). |
| How are checks run, and where are results kept? | [TOOLING.md](../TOOLING.md#starting-implementation) and [configured tool execution](../.agents/skills/testing/references/configured-tooling.md); the existing task record owns candidate-specific results and gaps. |
| How can agents catch scheduling, state-history and admission-reader defects? | [Tool-selection guide](../.agents/skills/testing/references/generated-testing-selection.md) compares methods and routes [lifecycle](../.agents/skills/testing/qa-state-concurrency-lifecycle/SKILL.md), [model](../.agents/skills/testing/qa-model-based-testing/SKILL.md) and [property](../.agents/skills/testing/qa-property-based-testing/SKILL.md) testing. Detailed Shuttle, Proptest and Hypothesis manuals cover integration, API examples, execution, replay and diagnosis. Tool admission, product harnesses and qualification remain separate work. |
| How do agents prepare and manage a disposable Windows Sandbox from Windows or WSL? | [manage-windows-sandbox](../.agents/skills/environment/manage-windows-sandbox/SKILL.md): concise procedure with detailed operations, security/configuration, resource, winapp, evidence and troubleshooting references. [Windows task §4.16](../tasks/windows11-integration.md#416-windows-sandbox-management-skill--3-november-2026) records the skill delivery; current execution holds and product CHECK owners remain. |

Keep the identifiers distinct: S-0 is a delivery slice; S0.1–S0.7 are P0
experiments. UI-M0's M0 checks do not complete the AC/CHECK catalogs or P0/P5.
Select only the criteria applicable to the authorized task and retain deferred
requirements with their owners and restoration triggers.

The [8 November service handoff](../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026)
records portable lifecycle/SCM/privilege owners and two laboratory executable
compositions with native adapter source. The [9 November privilege checkpoint](../tasks/windows11-integration.md#portable-service-privilege-checkpoint-final-qualification--9-november-2026)
passes the selected platform/caller ordinary and 90%/95% gates in Linux fixtures.
Reuse them for integration preparation;
qualified production adoption, installed identities and native Windows service
qualification remain incomplete.

The [UI-M0 task](../tasks/ui-m0.md#remaining-evidence-and-next-work) retains the
Win32 prototype and its incomplete full native-memory instrumentation. The
[current Slint handoff](../tasks/slint-gui-handoff.md) and S0.5 own the successor
fixture GUI and its separate portable/capture evidence. Neither old Win32 passes
nor branch-only checks establish merged-candidate or native qualification.
A task receipt records execution; a catalog specifies expectations.

## Current baseline and amendments

**Historical Slint source checkpoint — 6 November 2026:** the
[GUI handoff](../tasks/slint-gui-handoff.md) records the implemented v0.4 fixture
GUI, strict text-contract2 producer/loaders, separate GPL-3.0-only original GUI
grant and PR10 merge `3ff7e91`. Its
[hosted reconciliation](../tasks/slint-gui-handoff.md#hosted-merge-reconciliation--6-november-2026)
records final-head/merge portable, Security gate and secret-scan passes; at that
readback, the PR aggregate CodeQL/GitGuardian checks were failed and external
dispositions open. This record does not re-query those external checks.
Local source controls on the later numerical checkpoint `5dcc465` pass 509/509
text IDs and 53 selected controls; its hosted/rendered/native results are not qualified.
GUI42/43/44 retain historical scopes, with private raw evidence absent locally.
Backend/native qualification, independent critical-text approval, GUI security
coverage/critical-file mutation and P3/P5/P6 hardening remain open; retain the two
recorded polish follow-ups, D1–D3 and all execution holds.

**Controlling owner amendment — 6 November 2026:** [OD-10 §14.1](nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers all formal-proof work until after the first released software version
(V1). Proofs are not V1 implementation, phase-acceptance or release prerequisites.
Preserve the historical checkpoints below without extending their scope or
resuming their jobs, source preparation, metadata repairs or verifier work.
The [selected pure-leap checkpoint](../tasks/s1.4-leap-policy.md#pure-leap-final-qualification--6-november-2026)
is complete, including four current mutation cohorts and qualified receipt
reconciliation. [S2.1's controlled measurement source checkpoint](../tasks/engine-transport-pilot.md#first-controlled-measurement-source-checkpoint--6-november-2026)
now passes focused host tests, public-contract probes, dependency checks and
Windows cross-builds on its recorded source. The subsequent
[three-owner measurement qualification](../tasks/engine-transport-pilot.md#three-owner-measurement-qualification--6-november-2026)
completed host tests, coverage and mutation gates on its recorded source.
The later [two-owner rational-seconds/measurement checkpoint](../tasks/s1.2-regression-readiness.md#exact-rational-seconds-final-qualification--two-selected-owners)
completed on 7 November:240/243 and352/355 covered lines, with103 and99 generated
variants respectively. Five converter and three measurement misses have exact
independently reviewed equivalence dispositions, no kill credit and no unresolved
survivor; both adjusted viable scores are70/70. Engine-v1 remains incomplete
because its manifest minimum changed during execution; the valid engine-v2
receipt follows restoration of1.99.1. These results retain their exact Linux
conversion/measurement scope. The [common-run reference bridge's final record](../tasks/engine-transport-pilot.md#common-run-reference-bridge--final-qualification-and-next-action)
now closes its bounded GNU-hosted exit on the recorded `46513296...` snapshot:
134 ordinary/135 optimized tests,64 doctests and both library/relative per-file
coverage/mutation gates. Two exact library equivalences receive no kill credit;
no unresolved survivor or timeout remains. Reuse across the latest pull follows
review of unchanged compiled inputs, locked features, vendor and tools; it is no
new whole-candidate execution pass. Fresh two-package Windows-target compiler/
Clippy checks supply no native Windows evidence. The pure
[N1b conditioned-window child](../tasks/engine-transport-pilot.md#n1b-final-qualification--two-selected-core-owners)
now completes its selected two-owner Linux exit: ordinary/optimized/doctest,
two-target, validation, coverage and reviewed mutation gates. Its record retains
the interrupted ten-worker run, eight-worker fallback, exact manual equivalents
and post-run adjudication. The
[N2a final two-owner exit](../tasks/engine-transport-pilot.md#n2a-final-qualification--two-selected-core-owners)
now completes its pure Linux scope on385-input `2fc732f1...`:396 ordinary/396
optimized tests,88 doctests, both executable-line gates and304 accounted variants
(181 behavioral caught,121 compiler/lint-unviable, two reviewed equivalents).
Raw native2/0, scoped reuse of six producer controls and both regression kills
remain explicit. The
[N3a final qualification](../tasks/engine-transport-pilot.md#n3a-final-qualification--two-selected-engine-owners)
completes its two-owner controlled Linux scope on407-input `e71aab7...`:91 Engine
tests,91 optimized tests,42 doctests, external contracts and both line gates.
The357 accounted variants comprise214 fresh library outcomes and143 explicitly
reused receiver outcomes, with four reviewed equivalents, no unresolved survivor
or timeout and no equivalent kill credit. Independent cause/function review
retains the earlier failed attempts and scoped validator controls. The next
[receiving transaction reconciliation](../tasks/engine-transport-pilot.md#receiving-transaction-reconciliation--7-november-2026)
settles its four ownership/transaction choices. Q1's producer-bound conditional
quality [final qualification](../tasks/engine-transport-pilot.md#q1-final-qualification--conditional-source-quality)
passes its selected Linux gates on the 421-input `e8f6ead3...` candidate:
113 ordinary/113 optimized tests and 50 doctests through exact-source reuse;
fresh contracts, 366/382 executable-line coverage and 167 mutations. Counts are
132 caught, 34 compiler-unviable and one reviewed equivalent, without timeout or
unresolved survivor; exclusions receive no kill credit. All 94 Python controls
and final custody pass. The earlier incomplete Q1 campaign remains retained.
The [persistent session owner](../tasks/engine-transport-pilot.md#persistent-session-final-qualification--8-november-2026)
now passes its bounded 424-input Linux scope: 127 ordinary/127 optimized tests,
59 doctests, external contracts, 123/123 executable lines and all 23 mutations
(nine behavioral catches, fourteen compiler-unviable, no survivor/timeout/
exclusion). Unviables earn no kill credit; all 108 Python controls and custody
pass. The reviewed
[report-owned session-reference view](../tasks/engine-transport-pilot.md#report-owned-session-reference--finite-api-contract-8-november-2026)
now has [final bounded Linux qualification](../tasks/engine-transport-pilot.md#report-owned-reference-final-qualification--8-november-2026)
on 424-input `e931838b...`: 129 ordinary/129 optimized tests, 63 doctests, twenty
intended negative contracts, 186/186 executable lines and 34 mutations (ten
behavioral catches, twenty-four compiler-unviable, no survivor/timeout/exclusion).
All 108 Python controls and custody pass; unviables earn no kill credit. The task
retains three missing factory observations and generation limits. The later
[session/coherence checkpoint](../tasks/engine-transport-pilot.md#within-series-coherence--final-joined-qualification)
qualifies its three selected Linux owners on `6d4cc156...`: 143 ordinary/143
optimized tests, 64 doctests, external contracts and per-file coverage/mutation
gates. Its 303 unique variants reconcile as 185 caught, 113 compiler-unviable
and five reviewed equivalent misses; exclusions add no kills. Separate native
runs and six focused controls are explicitly joined; original failures remain.
The [inert NTS request formatter](../tasks/engine-transport-pilot.md#next-independent-source-child-complete-inert-nts-request-formatting)
now passes its bounded Linux ordinary/contracts/coverage/mutation gates: 119
ordinary/119 optimized tests, 86 doctests, 100% line coverage for each of three
affected owners and 108 variants (79 caught, 29 unviable, no survivor/timeout).
This closes only the inert S2.2 child. The subsequent
[finite phase-plan two-owner exit](../tasks/s1.3-source-selection-readiness.md#finite-phase-plan-final-qualification--two-selected-owners)
qualifies its bounded Linux fixture scope: 455 ordinary/455 optimized tests,
92 doctests, scoped external contracts and both per-file coverage/mutation gates.
All 376 variants reconcile; four exact reviewed equivalents receive no kill
credit. The [frequency-prior four-owner exit](../tasks/s1.3-source-selection-readiness.md#frequency-prior-final-qualification--four-selected-owners)
now passes 509 ordinary/509 optimized tests, 98 doctests, scoped contracts and
all four line/mutation gates. Its 699 variants comprise 424 caught, 271 unviable
and four reviewed equivalent misses without kill credit; the task separates
frozen native inputs from corrected read-only union verification. Its former
association/request preparation route and the
[12 November source checkpoint](../tasks/engine-transport-pilot.md#materialized-cutoff-control-gnu-checkpoint--12-november-2026)
retain their recorded scopes. Follow the
[current V1 continuation](plans/development-plan.md#current-v1-continuation)
for Core/Engine work. Full S1.4/P1, production controller policy and engine
integration remain open. The actual
capture/mapping supplier contract is settled as source
preparation under
[W11-W01 §4.26](../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026),
while actual supplier/native admission remains open.
Actual production
suppliers remain required before
history integration or an Engine-to-Core edge; Windows-target compiler checks
establish no native Windows or service qualification.
Production history insertion remains open.
The existing history receiver remains fixture-only;
physical/date/source/policy admission, NTS, native Windows and full P1/product
acceptance remain open.
Runtime validation, independent behavioral tests, coverage/mutation, security,
native/package and release gates remain; all existing execution holds remain.

**Latest Core proof checkpoint, 6 November 2026:** [actual lifecycle source-counter invariant](../tasks/s1.3-source-selection-readiness.md#lifecycle-source-counter-terminal-qualification--6-november-2026) passed five full raw2^80/three-defect/restored Kani jobs:145 properties and exact restoration. All291 selected Python checks pass;32 inputs/nine actually executed Python sources and final guards bind the candidate. Earlier ordinal/append-depth/rational proofs remain preserved. The later [complete constructor source checkpoint](../tasks/s1.3-source-selection-readiness.md#source-state-constructor-source-checkpoint--6-november-2026) prepares genuine Garde-backed source/harness/Cargo and authenticates14 selected vendor packages, with51 source checks and independent review. It has zero compiler/proof commands and is not execution-ready; source-specific admission/target/allocator/drop/unwinding and constructor proof remain open. Transactional lifecycle, prefix/depth/topology/whole-selection, fraction-model/bridge/caller/addition and Core/P1 remain open; all execution holds are unchanged.

**Independent P1 proof, 6 November 2026:** [RequestTiming constructor/getters](../tasks/s1.1-exchange-association.md#request-timing-terminal-qualification--6-november-2026) passed five ordinary Kani jobs over every raw endpoint pair, three semantic defects and restored health. Its158-check/34-input/nine-executed-Python candidate remains preserved; later shared-runner changes have separate291-check compatibility evidence, with no native rerun claimed. Actual clock callees are compiled, with no certificate imported. This arithmetic proof grants no native-clock, lifecycle or P1 authority.

The [supporter-label work](../tasks/s1.3-source-selection-readiness.md#next-independent-core-source-assignment--supporter-labels) and [constructor execution gap](../tasks/s1.3-source-selection-readiness.md#constructor-execution-gap-and-return-trigger) are retained post-V1 backlog. Neither supplies a current product priority, retry or private-patch adoption. The supporter-label healthy attempt timed out with zero checks; its new report consumer also needs a post-V1 correction. No supporter-label theorem or restored qualification was obtained.


**Core verifier checkpoint, 6 November 2026:** the [Kani contract-mode pilot](../tasks/s1.3-source-selection-readiness.md#addition-contract-mode-terminal-assessment--6-november-2026) ended DEFER at a primitive CBMC internal error, with zero product proofs or callee certificates. Completed ordinary proofs retain their scopes; full-domain addition and Core/P1 remain open.

**Mandatory mathematical proofs, 5 November 2026:**
[OD-10](nevrotick-owner-decisions.md#14-od-10--mandatory-mathematical-proofs)
requires machine-checked product mathematical proofs under
[architecture §20.1.1](windows-time-architecture.md#2011-mandatory-mathematical-proofs--5-november-2026)
and [hardening §9.6.1](windows-time-development-hardening.md#961-mandatory-product-mathematical-proof-gate--5-november-2026).
The [next-task record](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
owns the current sequence and remaining domain/Core proof inventory. The existing
[S1.1c proof chain](../tasks/s1.1-time-domain.md#mandatory-proof-continuation-and-remote-integration--5-november-2026)
retains its scoped results and open public-constructor obligation.
This supersedes earlier optional-proof wording; actual-source proofs of the
remaining domain, leap, exchange and Core mathematics are still required.
Historical bounded checks do not establish the stronger gate. Tool selection,
Windows/native qualification and OD-05's optional enhanced release provenance
retain their separate status.

**Verus readiness result, 5 November 2026:** David's conditional request and the
named full-domain addition gap justified the
[bounded Core pilot](../tasks/s1.3-source-selection-readiness.md#verus-addition-pilot--5-november-2026),
routed through the [development plan](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
and [P1 backlog](../tasks/development-backlog.md#p1-core-completion). The pinned
payload's isolated version/loader check passed, but the final preparation command
rejected the unchanged `u64::checked_shl` API before SMT execution. The readiness
result is **DEFER**: three preparation commands used, zero product-proof commands
and no adoption. Reconsider only after official support for the same actual call
graph and a separate finite card; no assumed project specifications or runtime
rewrite closes the gap. Completed Kani proofs remain reusable; addition and all
other mandatory open obligations and execution holds retain their scopes.

The [proof workflow](../.agents/skills/testing/references/formal-verification.md)
and shared [testing contract](../.agents/skills/testing/CONTRACT.md#product-specific-evidence)
carry this requirement through planning, Rust/contract implementation and final
qualification. Missing or invalidated proof evidence keeps dependent mathematical
acceptance incomplete; choosing a different tool does not waive the obligation.

**Ordinary S2.2 preparation, 5 November 2026:** the [engine composition card](../tasks/engine-transport-pilot.md#ordinary-full-nts-composition--s22-preparation-5-november-2026)
connects fresh normal-date KE, complete association publication, protected UDP and
the actual numerical consumer through planned paired exits. Protocol, crypto and
[W11 §4.30](../tasks/windows11-integration.md#430-ordinary-s22-windows-qualification--5-november-2026)
retain their existing semantics/trust/native owners. This is source preparation;
provider/profile admission, finite contracts and execution remain open. The current
queue stays in [development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent).

**S2.1 preparation, 5 November 2026:** the existing [engine integration card](../tasks/engine-transport-pilot.md#s21-preparation--real-transport-to-an-admitted-time-measurement--5-november-2026)
consolidates three research lanes and their analysis into the real acquisition
producer/consumer handoff. It distinguishes the existing exchange-to-Core fixture
chain, the first experimental real-UDP measurement and later justified
uncertainty/Core admission. [W11-W01 §4.26](../tasks/windows11-integration.md#426-s21-timestamp-provenance-preparation--5-november-2026)
remains partial source preparation. Development §7 controls the continuation;
no implementation, proof, native result, new gate or execution permission is
established by this addition.

**Independent MSIX removal, 5 November 2026:** the
[recovery continuation](plans/windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026)
and [W11 task §4.25](../tasks/windows11-integration.md#425-independent-removal-with-outstanding-recovery--5-november-2026)
refine the held inert test pair to begin with recovery pending at removal and
observe fresh independent activation in the already-stopped/crashed case. Native
package retention plus an independent task
remains unselected; retained bytes do not establish usable recovery. Supported
activation, authority, version handoff and retirement remain unresolved. This
source refinement preserves the separate provisioning gap, selected complete
MSIX, Core priority, scoped Sandbox/native restrictions, fuzz/storage holds,
UI-M0 deferrals and optional enhanced provenance.

**Pre-start MSIX provisioning, 5 November 2026:** the
[focused continuation](plans/windows-msix-store.md#75-pre-start-provisioning-authority-and-admission--5-november-2026)
and [W11 task §4.24](../tasks/windows11-integration.md#424-pre-start-service-provisioning-refinement--5-november-2026)
separate actual service-object rights from supported no-UI invocation/reentry.
The first future provisioning probe only inspects state and opens/closes required
handles; later controlled management start precedes fresh-process admission and
normal work, with creation-time object protection already required. The complete
MSIX remains selected and the three provisioning candidates remain unselected.
No supported production bridge or native result is established. The independent
removal pair, Core priority, scoped Sandbox disposition, blocked artifacts,
fuzz/storage holds, UI-M0 deferrals and optional enhanced provenance remain.

**Public status, 4 November 2026:** the [current implementation summary](windows-time-architecture.md#1-current-state-capsule)
now distinguishes the six-member bounded workspace from the original
documentation-only architecture review and later UI-only milestone. README and
SECURITY already included the unauthenticated loopback observer; the remaining
workspace, Core/protocol inventory and next-action wording is reconciled in the
[existing plan record](plans/development-plan.md#public-project-status-reconciliation--4-november-2026).
This changes documentation status, with no new product qualification or gate.

**Optional provenance, later on 4 November 2026:** David asked to retain the
[source-to-Store research](plans/release-provenance.md) without making its
additional proof a release blocker. This is an accepted instruction in
[OD-05 §7.5](nevrotick-owner-decisions.md#75-optional-enhanced-build-provenance--4-november-2026),
distinct from the still-proposed stable-support commitment below. Attestations,
independent bit-for-bit rebuilds and a public proof bundle remain optional;
required custody, SBOM/licence, package integrity and installed/native lifecycle
checks keep their existing owners. No reproducible release is claimed.

**Core checkpoint, 4 November 2026:** [modeled settled active-time delivery](../tasks/s1.3-source-selection-readiness.md#settled-rate-final-qualification--four-selected-owners)
completed its selected four-owner Linux fixture gates on the sealed V8 candidate:
contracts, coverage, four mutation cohorts and exact union passed. All 136 viable
variants were caught; 151 were unviable, with no survivors/timeouts/equivalences.
This is neither the full 24-owner manifest nor P1/Windows/product qualification.
The active bounded continuation is the existing leap task's pure implementation
qualification, with explicit date-scope inputs and frozen ingestion limits.
Original failures, exact candidates, scoped holds and UI-M0 deferrals remain.

**Release operations, 4 November 2026:** the [release policy](release-policy.md)
consolidates supported-version records, backport decisions, bad-release
containment, state-preserving correction and recovery of publishing authority.
Its latest-qualified-stable baseline is **proposed**, pending David's first-stable
decision; no supported stable release or fixed response/remediation deadline
exists. Store listing changes do not repair already updated devices, and
authentic same-product publication through compromised authority has no proven
independent on-device rejection gate. The [W11 continuation](../tasks/windows11-integration.md#421-release-operations-integration--4-november-2026)
keeps actual rehearsals, account readiness, native recovery and final-artifact
evidence open under existing owners. The current Core priority, scoped Sandbox
permission, blocked artifacts, fuzz/storage holds and UI-M0 deferrals remain.

**Leap policy, 4 November 2026:** [OD-09](nevrotick-owner-decisions.md#13-od-09--leap-policy-and-silent-servers)
records the requested multi-agent GitHub MCP/Windows Learn MCP research and
document integration. The selected design carries immutable reviewed history
and effective UTC rules, accepts silent LI=0 sources with admitted unsmeared
provenance, retains useful tracking when future coverage is unknown, and leaves
explicit leap execution to Windows. Bounded event guards lead to fresh-quorum
measured-residual recovery without synthetic seconds. [NV-LP-001](plans/leap-second-policy.md)
and its task distinguish this decision from absent implementation and OPEN-7
native evidence; the current Core checkpoint in the development plan, execution
holds and UI-M0 remain intact.
Affected maintained plans/skills are reconciled; archived source copies and
historical qualification receipts retain their original scope.

**Binary catalogue refinement, 4 November 2026:** the owner requested a small,
secure native Windows utility with a release catalogue for hundreds of NTP/pool,
NTS and Roughtime records, binary shipment preferred over JSON, Roughtime public
keys represented from the first schema, and Python publisher tooling under
`tools/`. Its [first offline input stage](../tools/server-catalogue/README.md) now
collects hash-bound local NTS/NTP/Roughtime snapshots and compares revalidated
candidates. It emits unapproved R evidence; approval and C generation remain
future work. The [task receipt](../tasks/server-catalogue-and-statistics.md#8-offline-publisher-collector--4-november-2026)
separates host-fixture results from product/native qualification. The [focused draft](plans/server-catalogue-binary-format.md) records
that direction and its open format, trust, compatibility and resource questions.
It selects no measured winner, provider roster, runtime dependency or new update
mechanism. The current Core priority and scoped execution holds remain.

**Roughtime coordination research, 3 November 2026:** the owner requested a
recorded design for Roughtime's cooperation with Khronos/Ananke. The
[focused plan](plans/time-assurance-integration.md) and [future task](../tasks/time-assurance-integration.md)
separate authenticated bootstrap, primary NTS, a candidate watchdog and pool
admission. They retain one broker, conditional provenance, comparison epochs,
bounded conflict behavior and OPEN-8. The roadmap's current Windows/Khronos/Android
order and later RGT-0 → CHR-0 sequence remain. The research selects no production
providers, library, extra quorum, preliminary clock write or watchdog veto;
implementation and native evidence remain future work in that dated receipt.
The [27 November OD-02 scope](nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026) supersedes its later-only scheduling: RGT-C01 is V1 P2/P7; reserve and replacement remain post-V1.

**Later bootstrap-priority refinement, 3 November 2026:** the owner selected
Roughtime first for the initial date, then NTS, with Khronos/Ananke only as a
conditional reserve. NV-TA-001 revision 1.1 supersedes the earlier continuous
watchdog proposal for this profile and specifies a provisional-date reserve
followed by the same full NTS/broker gates. It distinguishes date-specific
failures from other TLS/network failures and retains signed conflicts. Its
source census found 14 candidate hostnames/about 10 nominal operator groups,
but only two explicit RFC-v1 operator advertisements plus a third documented
candidate; no live availability was measured. Current implementation/defaults
remain until the scoped extension is qualified; source minima, Windows gates
and current work/execution boundaries remain.

**Windows execution stopped, 2 November 2026:** the owner reported a Defender
detection during attempted CNG fixture staging and is keeping it blocked. All
Windows execution and retries are suspended under the
[incident record](../tasks/s0.1-crypto-feasibility.md#defender-alert--windows-execution-stopped).
The later [owner-ready Sandbox disposition and readiness result](../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
permit scoped owned-Sandbox management and separately admitted guest work. The
owner explicitly reaffirmed Windows Sandbox use on 9 November; the coordinator
corrected the overly broad carry-forward of the execution stop. Follow the
current task's owned-session, candidate and job admission before guest effects.
The
blocked S134 stager/artifact remains blocked; this supersedes the blanket stop
only within that recorded Sandbox scope. The [next-task plan](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
routes ordinary NTS work and the selected parallel service source child. The standalone
AES-SIV checkpoint remains evidence for its recorded candidate; the separately
held fuzz runner must not be retried through another invocation or agent.
Neither a confirmed false positive nor host compromise is established.

**Historical owner selection, 3 November 2026; Store direction superseded by OD-05 §7.9:** David selected one
complete MSIX and will try Store publication with its services, reconsidering
delivery if refused. The [OD-05 amendment](nevrotick-owner-decisions.md#71-accepted-choices)
and [hardening plan](plans/windows-msix-store.md) supersede the earlier MSI-first
decision. W11-W10/W11-W05 now prepare that target without Store preapproval;
MSI remains a retained alternative, not an automatic fallback or predecessor.
The [current task](../tasks/windows11-integration.md#48-owner-selected-hardened-msix--3-november-2026)
separates source/design, local candidate qualification, David's controlled Store
attempt and actual delivered-artifact verification before broad release. Explicit
package integrity, immutable executable content and per-process mitigations are
requirements, not active protections. Core priority, Windows/fuzz holds, storage
pause and UI-M0 deferrals remain; service topology and recovery must still be
supported and qualified.

**Earlier MSIX and Store research, 3 November 2026:** the
[focused assessment](plans/windows-msix-store.md) records free Store MSIX signing,
current free developer-onboarding flows, common catalog trust, native Win32
packaging, web installation and controlled distribution. It distinguishes those
benefits from restricted service/elevation approval, the selected virtual-account
broker's manifest mismatch and unresolved recovery-before-removal provisioning.
The [task refinement](../tasks/windows11-integration.md#46-msix-and-microsoft-store-refinement--3-november-2026)
reused W11-W10, W11-W05 and existing CHECK owners. At that checkpoint MSIX was
conditional and MSI remained selected; the later OD-05 decision above supersedes
that delivery choice. Source review established no account/provider approval,
installation result or independently trusted extracted executable.

**Microsoft Learn MCP follow-up, 3 November 2026:** the
[second source pass](plans/windows11-integration-follow-up.md) records callback
invalidation and ancillary-data boundaries, conditional native socket retirement,
COM initialization/teardown, service-managed state lifetime, declarative MSI ACLs,
SCM observers, ETW authorization/delivery, partial file replacement and DNS/cost
hints. It preserves contradictory Microsoft overview/ABI descriptions as explicit
SDK/binding evidence gaps. VBS claim extensions, side-channel fields, UDP batching
and VM-generation signals remain conditional reserves. The existing W11/ST-W
tasks carry the applicable cases into their phase owners; no parallel plan or
acceptance catalog is created. The integration uses the later `45ff247` baseline
and retains its portable Core continuation, broad Windows execution stop,
separate fuzz no-retry hold and earlier adoption/review receipts. Source research
and this documentation amendment establish no implementation or native result.

After the pull, the coordinator reconciles the refined W11 and ST-W cases at the
[next task checkpoint](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
and records their dispositions in the existing tasks before dependent work.
The two source-only cards are not recorded as executed by this handoff.

**Microsoft Windows 11 integration research, 3 November 2026:** the
[source review](plans/windows11-integration.md) records primary Microsoft evidence,
project-specific adaptations, compatibility limits and distinguishing checks.
The [agent assignments](../tasks/windows11-integration.md) and
[development workstream](plans/development-plan.md#85-windows-11-integration-research-and-qualification)
place them within existing phases. Canonical refinements cover actual packet/
interface provenance, Modern Standby execution limits, configured versus effective
service protection, Restart Manager admission, DNS ownership and native resource
signals. WSH, packet timestamp adapters, CNG batching, PerfLib and new fault
profiles remain candidates pending their stated evidence. LPAC and full enclaves
remain conditional; PPL is not an ordinary utility-service route. This original
research checkpoint left the complete MSI selected; the later OD-05 amendment
above selects MSIX preparation. Current work, DoQ-only upstream, storage pause
and UI-M0/D1–D3 deferrals remain. Documentation integration establishes no
implemented feature, measured speedup or Windows pass.

The coordinator adopts W11-W01–W11-W10 through
[development §8.5](plans/development-plan.md#85-windows-11-integration-research-and-qualification)
and records their current dispositions in the existing Windows 11 task. This
shares the checkpoint procedure used for the imported storage queue; it does not
change the current Core priority or activate held Windows/fuzz execution.

**Protected-storage second upstream review, 3 November 2026:** the
[new source supplement](plans/windows-protected-storage-upstream-lessons-2.md)
retains the completed second search and critical review. The
[agent task](../tasks/windows-protected-storage.md) turns the findings into bounded
source/contract preparation, future portable implementation and separately held
Windows qualification. Canonical clarifications distinguish operation outcome
from owner usability, validate opened objects before destructive effects, retain
native custody through recovery, and qualify individual CNG/mitigation operations.
RedirectionGuard remains a candidate; attestation, hardware revocation epochs,
chunked snapshots and database adoption remain conditional. The original ST-T,
CHECK and DNS-C owners, construction freeze, rollback residuals, experiment pause
and UI-M0/D2 boundaries remain. No implementation or native pass is claimed.

On continuation, use the [imported hardening work queue](plans/development-plan.md#imported-hardening-work-queue)
to adopt ST-W01–ST-W07 into the existing task chain. It distinguishes the ready
source-only assignment from later implementation and held native observations.

**Protected optional storage, 2 November 2026:** the [architecture amendment](windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback)
records the reviewed CNG VBS/TPM/fresh-state/no-cache direction requested by the
owner. The [focused plan](plans/windows-protected-storage.md) preserves the
18-scenario threat model, independent A1–A5/HR-10 corrections, actual-key evidence,
signed exact snapshots, class-specific recovery, per-role mitigation and future
D2 notification gates. It supersedes the earlier DPAPI-first optional NTS/DNS
candidate, not Windows DPAPI itself. Exact algorithms/defaults/native results
remain open; storage experiments are paused. Current fixtures, UI-M0 and phase
priority remain unchanged. The subsequent [upstream implementation review](plans/windows-protected-storage-upstream-lessons.md)
records actual-key lookup/isolation candidates, ACL-preserving file replacement,
secret serialization barriers, cancellation/completion tests and conditional
enclave patterns. Source inventory is complete; exact design freeze and native
qualification remain open.

**System-wide DNS direction, 2 November 2026:** [OD-08](nevrotick-owner-decisions.md#12-od-08--system-wide-windows-dns-and-dnssec)
records the owner's intended Windows DNS service for the whole computer and its
applications, plus DNSSEC using hardware acceleration and multiple CPU cores.
The [detailed design](plans/system-dns-cache-design.md) distinguishes local DNS
ingress from pinned DoQ upstream transport and proposes protected demand
statistics, temperature classes, a bounded refresh scheduler and measurable
adoption criteria. Its DNS-C01–DNS-C18 cases are future evidence requirements;
no service, application coverage, benchmark or native qualification is claimed.
Current Windows work and the roadmap's KHR-0 ordering remain unchanged.
The [source-attributed supplement](plans/dns-upstream-lessons.md), revision 1.2,
records eighteen reuse lessons. Its DNSSEC/cache follow-up adds exact-content
validation reuse, chain/delegation evidence, shared prerequisites, active-material
custody, individual response construction, failure caching, optional SIEVE/sharding
and time/trust transitions. The main DNS plan, revision 1.4, distinguishes
chain-material expiry from already validated answers and qualifies recursive
key-prefetch applicability. This is future guidance with concrete ownership,
resource, routing and privacy scenarios, not imported code or executed acceptance.
The additional [Security-kit assessment](plans/dns-upstream-lessons.md#security-kit-follow-up-cache-contracts-and-regression-cases)
refines demand/inspection APIs, immutable publication, retained-memory/work budgets
and private events. It retains two source-derived capacity/async counterexamples
and concrete stronger test scenarios; no reproduction, benchmark or DNS-C pass
is claimed.

**Engine workspace integration, 1 November 2026:** the bounded loopback engine is
now the sixth main workspace member. Its
[current checkpoint](../tasks/engine-transport-pilot.md#main-workspace-checkpoint)
records actual GNU portable tests/doctests/optimized cases, both frozen dependency
rows, real controlled-loopback CLI execution and Windows cross-linking. The
[native checkpoint](../tasks/engine-transport-pilot.md#native-windows-cli-checkpoint)
adds eight actual ordinary-user Windows CLI cases while retaining an earlier
observer timing failure. Four additional
[public-API cases](../tasks/engine-transport-pilot.md#native-live-process-port-release-checkpoint)
observe port reuse while their Windows children remain alive. The
[S42 coverage](../tasks/engine-transport-pilot.md#s42-current-critical-file-coverage)
and [S43 mutation checkpoint](../tasks/engine-transport-pilot.md#s43-complete-current-engine-mutation-checkpoint)
pass for the recorded S40 candidate; those receipts do not qualify later
candidates. Native completion/heap/resource and production acquisition gates
remain open. This does not complete P1/P2 or introduce clock effects.

**Pure NTS-KE preparation, 2 November 2026:** bounded request encoding and
caller-buffer incremental framing now have
[recorded qualification checkpoints](../tasks/s0.1-protocol-comparison.md#incremental-framing-final-qualification):
host checks and tests, direct contracts, per-file line/mutation gates, bounded
instrumented fuzzing and Windows-target compilation. The
[inert NTS authenticator envelope checkpoint](../tasks/s0.1-protocol-comparison.md#inert-nts-authenticator-envelope--2-november-2026)
adds complete outer framing before original-input AAD/nonce/ciphertext views,
with per-file host gates and seven independent source-fault controls. These
inert owners provide no live TLS, authentication, endpoint authority or complete
NTS operation. The
development plan retains the native crypto/trust and complete-execution gates.
The [inner plaintext framing checkpoint](../tasks/s0.1-protocol-comparison.md#inert-nts-plaintext-framing)
adds complete bounded framing and immutable original-input views, with focused,
contract, line-coverage, mutation, fuzz and Windows-target compiler evidence.
It performs no decryption or authentication.

**Verus assessment, 1 November 2026:** the
[research report](supporting-reviews/verus-assessment.md) recommends deferring
integration until a bounded actual-code comparison demonstrates additional value.
A valuable contract and a justified benefit hypothesis can trigger that pilot;
prior Kani failure is not required. The report retains candidate properties, the
Kani alternative, proof/trust boundaries and failure triage. No application proof
was executed or new tool/CI gate adopted **by that assessment**; the
[S1.1c task](../tasks/s1.1-time-domain.md#verus-proposal-assessment--1-november-2026)
owns its history. The report's dated 5 November addenda and
[current Core pilot](../tasks/s1.3-source-selection-readiness.md#verus-addition-pilot--5-november-2026)
record the triggered evaluation and actual readiness **DEFER** after the pinned
candidate rejected `checked_shl`. No SMT or product proof ran; broader adoption
remains deferred.

**State-guided fuzzing experiment, 1 November 2026:** the
[completed experiment report](supporting-reviews/state-guided-fuzzing-experiment.md)
records four private defect variants, strict/effects oracles and a bounded
mutation comparison. Lifecycle mutation helped cancellation search but slowed
context-invalidation search; retain strict/baseline defaults and keep the new
operator optional. The experiment is closed; the existing product plan continues.
Detailed execution evidence remains in the [S1.1e task](../tasks/s1.1-deterministic-harness.md#bounded-fault-suite-and-mutation-follow-up-1-november-2026).

**Architecture contract assessment, 30 October 2026:** the [critical review](supporting-reviews/architecture-contract-review.md) distinguishes valid specification gaps from existing controls and stale external snapshots. [Canonical acceptance refinements](windows-time-architecture.md#2021-contract-review-acceptance-refinements), [hardening §9.10](windows-time-development-hardening.md#910-contract-review-qualification-matrix) and [the execution workstream](plans/development-plan.md#82-contract-review-workstream-and-interface-gates) cover ownership, durable correction, adjustment modes, trust lifetimes, fresh agreement and lifecycle/tooling evidence. Unresolved numerical and trust-policy decisions remain held; no native qualification is claimed.

**Current UI toolkit decision, 5 November 2026:**
[OD-13](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects **Slint as the default**, starting with the measured winit/software
renderer and Fluent-style widgets. The
[Slint comparison result](../tasks/s0.5-ui-comparison.md#slint-software-renderer-live-host-result--5-november-2026)
records 7.730 MiB visible private memory and no detected CPU-time increment in
short idle trials; it is not full qualification. The integrated [Slint GUI handoff](../tasks/slint-gui-handoff.md)
records later fixture implementation, bounded graph admission and the original
GUI GPL-3.0-only grant; backend/native and critical-text approval remain open.
The earlier [Win32/egui report](supporting-reviews/ui-toolkit-comparison.md)
preserves the 30 October decision and measurements, superseded as a default by
OD-13. The checked-in Windows GUI now selects Slint; Win32 receipts and the resource targets remain historical reference.

David reaffirmed Slint after the subsequent iced comparison. The consolidated
[Slint/iced assessment](supporting-reviews/slint-iced-assessment-2026-11-05.md)
retains the reported resource results, pinned source review, unresolved findings,
dated community/development census and decision rationale. It records no clear
runtime-resource winner and routes its remaining source findings through the existing UI-M0/S0.5 chain.

**Protocol follow-up, 30 October 2026:** [NTP client behavior](windows-time-architecture.md#73-ntp-client-behavior) makes KoD support explicit through pinned Chrony/independent-codebase analysis and reuse. The [existing protocol task](../tasks/s0.1-protocol-comparison.md#kod-reuse-and-rfc-8915-alignment-follow-up) records RFC 8915 alignment and remaining implementation checks; [TLS policy](windows-time-architecture.md#1871-license-gate-and-finite-provider-choice) prioritizes AES-GCM while retaining provider/CPU qualification. These are P2 requirements, not implemented NTS/KoD support or measured AES speedup.

**Upstream code is not presumed bug-free or vulnerability-free.** Chrony and other reused projects, libraries and tools require independent verification of the behavior NevroTick relies on. See [architecture section 20.1](windows-time-architecture.md#201-independent-numerical-truth) and [the test and stress matrix](windows-time-development-hardening.md#97-verification-of-upstream-code-and-stress-testing).

**Upstream testing tools, 30 October 2026:** the [clknetsim/chrony-fuzz reference](../.agents/skills/testing/references/chrony-upstream-tools.md)
adds pinned scenario/seed reuse to the existing plan and skills. clknetsim supplies
reference trajectories through an explicit seam; chrony-fuzz supplies testcase
ideas from an AFL++ harness that deliberately simplifies protocol/crypto checks.
Neither is a native Windows harness or an independent authentication oracle.
The [protocol task follow-up](../tasks/s0.1-protocol-comparison.md#upstream-simulation-and-fuzz-tool-follow-up)
records source-only inspection and the next bounded qualification work.

**Chrony/NTPsec mechanism assessment, 30 October 2026:** the
[critical source assessment](../tasks/s0.1-protocol-comparison.md#chrony-and-ntpsec-mechanism-assessment)
supports targeted refinements for estimate lifecycle, bounded scheduling, route
relearning, atomic NTS publication/send enforcement and restoration validity.
The [existing workstream map](plans/development-plan.md#41-apply-the-chrony-and-ntpsec-mechanism-assessment)
keeps current S1.3 qualification before dependent controller integration. Chrony
remains the numerical reference; NTPsec supplements protocol comparison alongside
ntpd-rs. No upstream constants, additional controller or implementation pass follows
from this review; the relevant implementation/security/testing skills carry the checks.

**Development baseline, 30 October 2026:** The [Cargo workspace](../Cargo.toml) contains the fixture-only `nevrotick-ui`, dependency-free `ntp-wire`, checked numerical `time-domain`, single-slot `ntp-exchange` and pure fixture-regression `time-core` owners. [The tooling record](../TOOLING.md#starting-implementation) describes the verification entry points; [UI-M0](../tasks/ui-m0.md), [S1.1a fixed headers](../tasks/s1.1-header.md), [S1.1b framing](../tasks/s1.1-framing.md), [S1.1c arithmetic](../tasks/s1.1-time-domain.md), [S1.1d exchange association](../tasks/s1.1-exchange-association.md) and [S1.2 regression](../tasks/s1.2-regression-readiness.md) own candidate-specific results and gaps. The five-member graph retains the sixteen external package records from the UI-M0 cohort; it admits no production networking or TLS. The [planned runtime dependency refresh](windows-time-architecture.md#186-runtime-dependency-register) still leaves held AWS-LC/Schannel providers and the production graph unresolved.

**Native memory diagnostics, 29 October 2026:** Application Verifier, GFlags/PageHeap and CDB are installed and configured; healthy, heap-overrun and invalid-handle bootstrap controls passed. [Development hardening section 9.5](windows-time-development-hardening.md#95-fuzzing-and-native-memory-diagnostics) defines when agents must select corruption checks and separate retention measurements; [the shared skill workflow](../.agents/skills/testing/references/windows-memory.md) provides execution and cleanup rules. These are tool controls, not application leak/soak or supported-product qualification. Native runs remain owned manual checks until a separate CI lane is qualified.

**Performance guidance:** [Architecture section 17](windows-time-architecture.md#17-resource-and-performance-targets) owns the proposed budgets. Use [performance optimization](../.agents/skills/implementation/optimize-rust-performance/SKILL.md) to locate and improve a measured bottleneck, paired with [resource QA](../.agents/skills/testing/qa-performance-resources/SKILL.md) for comparable measurements and acceptance. This workflow preserves correctness/security and does not claim measured product performance before implementation.

**Application build optimization:** Release settings now explicitly select optimization level 3, ThinLTO and one codegen unit while retaining correctness checks, symbols and Windows protections. [Hardening section 6.5](windows-time-development-hardening.md#65-windows-x64-optimization-policy-and-evidence-limits) records the compiler-selfbuild Windows issue, CPU compatibility, PGO and BOLT limits; [the task record](../tasks/build-optimization.md) owns actual checks. These optimization settings alone establish no measured speedup or native CPU compatibility.

The [LLVM settings matrix](windows-time-development-hardening.md#66-llvm-settings-for-this-workload) selects the bundled backend's optimized pipeline, ordinary floating-point behavior and rustc-managed Windows linker defaults. Its experiment controls preserve exact numerical outputs, latency, resource and power observations; raw LLVM option recipes are not adopted defaults.

**Required CPU optimization, 30 October 2026; baseline configured 6 November:** [OD-07](nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization) requires an `x86-64-v3` minimum. Following David's clarification, the Windows target flags and exact checker now select v3. The [research report](supporting-reviews/x86-runtime-optimization.md), [hardening §6.7](windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch) and [required execution workstream](plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream) retain lower-baseline-compatible launch admission, native CPU/OS/VM qualification and measured runtime-selected specializations as remaining work. Historical generic-x64 receipts keep their original scope. V3 already includes AVX2; optional AVX-512 and independent AES/provider capabilities still need exact feature/OS checks, numerical parity and useful-work evidence. Configuring the required floor does not establish a native pass or measured speedup.

**Contract adoption, 29 October 2026:** [DEC-18 and section 6](windows-time-architecture.md#61-validation-architecture-and-enforcement-order) select garde for mandatory shared DTO/settings validation inside private fallible construction. [Every function/module contract](windows-time-architecture.md#631-contracts-for-every-function-and-module) must establish preconditions, checked outputs, failure/effect behavior and current-state obligations through types and the relevant checks. The [agent enforcement rules](windows-time-development-hardening.md#34-mandatory-contracts-for-agent-written-code) preserve one rule owner and prohibit construction bypasses. The UI-M0 model now implements checked preview construction using the admitted garde graph; its behavioral evidence remains distinct from the original design adoption and from future production contracts.

**Windows mitigation refinement, 29 October 2026:** [architecture section 15.4](windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission) defines process roles, activation limits, startup failure handling and the mitigation manifest; [hardening section 6.4](windows-time-development-hardening.md#64-per-process-mitigation-qualification) supplies the native qualification matrix. Existing CFG/ASLR/DEP configuration and bootstrap evidence are distinguished from pending application enforcement. Read these before adding process policies or treating every mitigation as a runtime switch.

**Diagnostics and shared Windows adapters, 29 October 2026:** [architecture section 3.4](windows-time-architecture.md#34-shared-windows-adapters-and-diagnostics) distinguishes reusable OS adapters, portable IPC contracts and per-process composition. [Section 12.3](windows-time-architecture.md#123-logging-and-support) owns logger structure, INFO defaults, authorized bounded DEBUG sessions, required events, redaction and resource/failure rules; [hardening section 9.8](windows-time-development-hardening.md#98-diagnostics-and-shared-adapter-verification) supplies the acceptance matrix. Those amendments remain component contracts; the fixture-only UI-M0 implementation does not implement the production diagnostics or shared service/IPC adapters.

**IPC external comparison, 29 October 2026:** [architecture section 5.4](windows-time-architecture.md#54-native-ipc-implementation-and-qualification) records refinements from Microsoft guidance and pinned Tokio/Mio, Kestrel and OpenVPN source: caller-token association/reversion, effective rights, continuous pipe ownership and cancellation/completion. [Hardening section 9.9](windows-time-development-hardening.md#99-ipc-identity-framing-and-native-lifetime-verification) maps them to existing native acceptance checks. The transport, runtime, dependency and UI-M0 decisions remain; external comparison is not implementation evidence.

**Current UI milestone:** [UI-M0, architecture §16.5](windows-time-architecture.md#165-restricted-first-ui-milestone-ui-m0), is a restricted native fixture-only prototype. The checked-in fixture GUI uses Slint under OD-13; current source/evidence and remaining backend/native/text-approval work are in the GUI handoff and S0.5. Win32 remains a historical reference. D1 display/theme, D2 production service/policy-state and D3 full keyboard/Narrator/UIA work are explicitly **Deferred**, not prerequisites for UI-M0. Restore them at their specified integration/preview gates. Other workstreams and eventual product/release requirements remain unchanged; completing UI-M0 does not complete P0 toolkit qualification.

**Latest owner instructions:** [nevrotick-owner-decisions.md](nevrotick-owner-decisions.md) records accepted reuse/recovery/release choices and unresolved default-profile policy. [nevrotick-research-handoff.md](nevrotick-research-handoff.md) assigns the remaining investigations, including the supplied NTS directory and proposed operator candidates. Read these before interpreting older unconditional signing language in retained historical reviews.

**Engine runtime clarification, 29 October 2026:** [architecture section 18.6.1](windows-time-architecture.md#1861-engine-runtime-decision-and-alternatives) records the rationale, component boundaries and reconsideration criteria for the existing minimal current-thread Tokio prototype. Section 18.7.1 keeps a bounded synchronous NTS-KE worker available alongside the held async transport candidate. Runtime choice establishes no measured resource, security or timing result; existing dependency and Windows qualification gates apply.

**Deterministic fixture work, 30 October 2026:** [S1.1e](../tasks/s1.1-deterministic-harness.md) records its qualified private driver/oracle candidate; its reviewed test delta is in the shared checkout. [S1.2](../tasks/s1.2-regression-readiness.md) records the qualified private coefficient, residual, normalization and atomic-history candidates, their independent expectations and actual test, per-file analysis, fuzz and cross-build evidence. The reviewed core and current build-policy merge are now in the shared checkout. The exact integrated staging candidate passed 191 ordinary tests, 53 doctests and 164 optimized tests, Linux and Windows dependency checks, and a Windows cross-build. Native Windows behavior, production integration and full S1.2/P1 remain incomplete.

## Agent workstream routing

Use the [current continuation](plans/development-plan.md#current-v1-continuation),
[task map](../tasks/README.md) and [workspace roster](../Cargo.toml). The
[source owner map](plans/development-plan.md#1-purpose-authority-and-current-state)
distinguishes shipped candidates, fixtures and planned components. Use the
affected routes below at stage entry.

- **Core, Engine and time.** Follow [S1.3](../tasks/s1.3-source-selection-readiness.md),
  [Engine receiving](../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026),
  and [S1.4 leap policy](../tasks/s1.4-leap-policy.md). Qualify actual clock
  mapping, withdrawal, trust, scale and once-only Core admission. Scope the
  engine-only current-thread runtime and TLS provider graph through
  [architecture §18.6.1](windows-time-architecture.md#1861-engine-runtime-decision-and-alternatives)
  and [§18.7.1](windows-time-architecture.md#1871-license-gate-and-finite-provider-choice).
  Use [OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
  for working-population agreement and [OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
  for brokered recovery.
- **Windows adapters and IPC.** Reuse [role-owned adapters](windows-time-architecture.md#34-shared-windows-adapters-and-diagnostics)
  and the [IPC contracts](windows-time-architecture.md#54-native-ipc-implementation-and-qualification).
  The [Rust service and IPC comparisons](supporting-reviews/windows-rust-ipc-upstream-lessons.md)
  map pipe loss, service shutdown, GUI reconnect and status snapshots to
  pinned examples and the existing task owners.
  The [Windows service security and IPC guide](supporting-reviews/windows-service-security-and-ipc.md)
  maps installed privileges, recovery without a GUI, per-request authorization,
  reply loss and mixed versions to Rust, C++ and C# source and tests.
  Use the [W11 task](../tasks/windows11-integration.md), its
  [second-pass assignments](../tasks/windows11-integration.md#44-microsoft-learn-second-pass-integration--3-november-2026)
  and the [two-family matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026).
  Reconcile SDK declarations with generated bindings. Qualify effective caller
  identity, endpoint ownership, fatal reversion and original native completion
  under [hardening §9.9](windows-time-development-hardening.md#99-ipc-identity-framing-and-native-lifetime-verification).
  W11-W01 resumes on changed reference or method evidence, or an owner decision.
- **Protected storage.** Use [architecture §12.1.2](windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback),
  the [storage task](../tasks/windows-protected-storage.md) and the
  [imported queue](plans/development-plan.md#imported-hardening-work-queue).
  ST-W01 documentation is complete and its engineering freeze is open.
  ST-W02 is unadmitted. Apply ST-W03–ST-W07 before related filesystem, CNG,
  mitigation, IPC-completion, sensitive-memory or diagnostic adapters.
  Retain the storage pause, actual completion, mandatory-state ownership
  and the candidate gates for RedirectionGuard and hardware rollback epochs.
- **UI.** Use [architecture §16.5](windows-time-architecture.md#165-restricted-first-ui-milestone-ui-m0),
  the [Slint handoff](../tasks/slint-gui-handoff.md) and
  [S0.5 addenda](../tasks/s0.5-ui-comparison.md). Follow the
  [design and brand references](#ui-design-and-brand-references) for v0.4.
  Apply the [localization design](plans/ui-localization.md) to actual
  catalog, Rust and toolkit consumers. Check the
  [archived React dependency findings](../tasks/ui-m0.md#publication-and-hosted-qualification)
  before executing the historical viewer.
- **Windows hardening and delivery.** Apply
  [hardening §6.2–6.4](windows-time-development-hardening.md#62-target-specific-windows-compilerlinker-settings)
  and the [build task](../tasks/build-optimization.md#required-v3-and-maximum-compatible-hardening--6-november-2026)
  to exact process roles and emitted bytes. W11-W10 owns complete direct MSIX
  and TUF delivery. Preserve [all-file signing](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory),
  [native trust checks](windows-time-signing-guide.md#61-direct-msix-trust-and-publication-boundaries),
  and [release authority](release-policy.md). Use the
  [updater plan](windows-time-update-assessment.md) for the single Update now
  decision and qualified client, time and recovery prerequisites.
- **Diagnostics.** Follow [architecture §12.3](windows-time-architecture.md#123-logging-and-support)
  and [hardening §9.8](windows-time-development-hardening.md#98-diagnostics-and-shared-adapter-verification).
  Use typed fields, per-process sinks, required-event routing and authorized
  expiring DEBUG sessions. Derive current UI and clock-journal state from
  their actual owners.

## Reading guide

| Order | Document | Scope and status |
| --- | --- | --- |
| A | [nevrotick-owner-decisions.md](nevrotick-owner-decisions.md) | Owner instructions of 29 October; accepted choices, recommendations and unresolved policy distinguished. |
| B | [nevrotick-research-handoff.md](nevrotick-research-handoff.md) | Bounded future research, NTS operator candidates, evidence requirements and owner decision cards. |
| C | [release-policy.md](release-policy.md) | Current support status and proposed stable-maintenance model; exact-candidate promotion, withdrawal, corrective recovery and publishing-authority incidents. Required operational rehearsals and product qualification remain open. |
| 1 | [windows-time-features.md](windows-time-features.md) | V1 product feature plan: ten capabilities, main journeys, authority, recovery, AC-01–AC-26 acceptance scenarios and staged delivery. |
| 2 | [windows-time-architecture.md](windows-time-architecture.md) | Canonical creation specification, revision 1.4: technical contracts, threat model, NTP/NTS, Windows authority and release gates. |
| 3 | [windows-time-diagrams.md](windows-time-diagrams.md) | Editable Mermaid architecture views aligned with revision 1.4. |
| 4 | [windows-time-development-hardening.md](windows-time-development-hardening.md) | Strict Rust/Windows agentic development policy, CI, auditors, tool qualification and evidence requirements. See the current tooling record for adopted bootstrap checks; application/native/release qualification remains pending. |
| 5 | [asvs-5.0.0-applicability.md](asvs-5.0.0-applicability.md) | All 345 ASVS 5.0.0 requirements mapped to proposed applicability/verification; not completed compliance. |
| 6 | [windows-time-signing-guide.md](windows-time-signing-guide.md) | Selected direct MSIX trust/workflow and retained MSI alternatives; signing resolution is deferred and final artifact qualification remains open. |
| 7 | [windows-time-update-assessment.md](windows-time-update-assessment.md) | Historical TUF research plus §12's adopted direct-MSIX updater disposition; exact client/time/storage/signing/native qualification remains open. |
| 8 | [windows-time-review.md](windows-time-review.md) | Independent architecture review and revision 1.4 reconciliation. Its earlier reviewed-baseline label is intentional. |

Accepted owner decisions govern their stated scope; recommendations and open questions remain proposals. The architecture controls the corresponding technical/security contracts. The feature plan supplies proposed presentation and product scope; unresolved provider, numerical, Windows, licensing and signing decisions retain their gates. The selected target under OD-05 §7.9 is one complete hardened MSIX for direct distribution with services; Microsoft Store publication is rejected and signing resolution is deferred while preparation continues. [OD-05 §7.7](nevrotick-owner-decisions.md#77-sign-every-supported-shipped-artifact--8-november-2026) requires the signed package and every supported individual artifact signature, including nonbinary files; use [architecture §19.7](windows-time-architecture.md#197-signatures-for-the-complete-shipped-inventory) and [signing guide §4.1](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory). MSI delivery remains a later owner choice; the unsigned-MSI/OpenPGP exception is superseded. None of these routes is qualified by documentation. Historical reviews/receipts retain their original candidate scope.

## UI design and brand references

David selected design v0.4 as the current HTML reference on 5 November 2026.
Use it for screen composition and interaction flows, and the AVIF kit for brand
artwork and variants. Design v0.2 remains historical with its original scene IDs.

| Reference | Start here |
| --- | --- |
| Design guidance | [Current design v0.4](nevrotick-design-v0.4/README.md), [usage and scenes](nevrotick-design-v0.4/README-RU.md), [tray/exit update](nevrotick-design-v0.4/review/tray/REPORT-RU.md), [status/notification audit](nevrotick-design-v0.4/review/status-notifications/REPORT-RU.md). |
| Visual and interaction examples | [Interactive HTML preview](nevrotick-design-v0.4/NevroTick-UI-v0.4.html), [editable sources](nevrotick-design-v0.4/src/), [tests](nevrotick-design-v0.4/tests/). |
| Historical design | [Design v0.2](nevrotick-design-v0.2/README.md), [retained UI specification](nevrotick-design-v0.2/docs/02-ui-spec.md) and [old screen/scene catalogue](nevrotick-design-v0.2/screens/README.md). |
| Brand assets | [AVIF kit README](NevroTick-AVIF-kit-v1/README.md) and [asset manifest](NevroTick-AVIF-kit-v1/manifest.json), including transparent, light/dark and size variants. |
| Asset rights and provenance | [Brand notice](NevroTick-AVIF-kit-v1/BRAND-LICENSE.txt) and the kit's per-image metadata; keep these separate from the application source-code licence. |

Apply the references within the current UI-M0 scope and D1–D3 deferrals. HTML
validators, dependencies and mock outcomes do not define the Rust/Slint
implementation selected under OD-13. Imported Win32 descriptions reflect the
pre-migration baseline. Simulated service, ownership, notification and updater flows in v0.4 do
not implement or qualify native behavior. The live canonical architecture and accepted owner
decisions retain precedence over archived copies in the design bundle.

## Supporting reviews and comparison

These preserve first-pass findings and correction checks, not competing specifications or claims of runtime qualification.

- [tuf-protocol-review.md](supporting-reviews/tuf-protocol-review.md): protocol, time assurance and recovery.
- [tuf-dependency-review.md](supporting-reviews/tuf-dependency-review.md): Rust clients, crypto graphs and evidence limits.
- [tuf-windows-review.md](supporting-reviews/tuf-windows-review.md): authority, staging, MSI handoff and lifecycle.
- [signing-guide-review.md](supporting-reviews/signing-guide-review.md): provider onboarding and signing-guide corrections.
- [development-compiler-review.md](supporting-reviews/development-compiler-review.md): compiler/lint/profile and Windows mitigation review.
- [development-evidence-review.md](supporting-reviews/development-evidence-review.md): CI trust, isolation, mutation contract and correction verification.
- [basic-features-review.md](supporting-reviews/basic-features-review.md): integrated product feature, UX, authority and acceptance review.
- [ui-toolkit-comparison.md](supporting-reviews/ui-toolkit-comparison.md): historical Win32/egui measurements and decision, now superseded by OD-13's Slint default; subsequent GPUI, Reactor and Slint evidence stays in the S0.5 task.
- [slint-iced-assessment-2026-11-05.md](supporting-reviews/slint-iced-assessment-2026-11-05.md): consolidated resource, source-quality, accessibility, verification and community/development assessment; David's reaffirmation of Slint, exact source pins, evidence limits and existing migration follow-through.
- [x86-runtime-optimization.md](supporting-reviews/x86-runtime-optimization.md): v3 baseline and ahead-of-time runtime dispatch, precise feature/OS gates, numerical constraints, compatibility and benchmark qualification; implementation follows OD-07 and the existing build task.
- [architecture-contract-review.md](supporting-reviews/architecture-contract-review.md): critical disposition of the external assessment, primary-source basis, contract amendments and remaining decision/native-evidence gates.
- [state-guided-fuzzing-experiment.md](supporting-reviews/state-guided-fuzzing-experiment.md): completed four-defect mutation/oracle comparison, retained defaults, per-class results, reusable lessons and frozen evidence references.
- [verus-assessment.md](supporting-reviews/verus-assessment.md): historical source assessment and dated bounded Core pilot, retained Kani evidence, same-contract comparison, proof/trust boundaries and conditional adoption criteria.
- [hifitime-lessons.md](supporting-reviews/hifitime-lessons.md): critically checked proof-specification, harness-reachability, conversion-anchor and leap-data lessons; current proof-status corrections and bounded adoption through existing domain/leap owners, without a new numerical dependency.
- [ntp-usg-reuse-assessment.md](supporting-reviews/ntp-usg-reuse-assessment.md): pinned comparison of protected exchanges, cookie/control lifecycles, numerical consumers, clock feedback, benchmarks and feature-specific CI; concrete cases routed to existing S0.1/S1.3/S1.4/S2.2/P4 owners, with file-grant and dependency limits. Selects no donor code, controller or new dependency.
- [chrony-ntpsec-noncore-research.md](supporting-reviews/chrony-ntpsec-noncore-research.md): Langer/TPKI and wider non-core literature, evidence limits, pre-V1 actual-consumer regressions and early acceptance-case preparation under OD-18/LIT-0. The [development handoff](plans/development-plan.md#46-apply-the-chronyntpsec-non-core-literature) routes existing W11, engine, catalogue and time-assurance owners; longer implementations retain explicit prerequisites and current roadmap order.
- [tychron-fulltext-assessment.md](supporting-reviews/tychron-fulltext-assessment.md): complete Tychron chapter assessment, exact offset/asymmetry limitation, qualified Chrony/NTPsec results, population and plot checks, and concrete MATH-W04/W05 comparison cases. It resolves the earlier full-text gap while keeping model implementation and adoption conditional under the existing post-V1 experiment.
- [ntpv5-benefits-and-adoption.md](supporting-reviews/ntpv5-benefits-and-adoption.md): dated NevroTick/ntpd-rs/draft comparison, F323 experiment proposal, authenticated metadata ownership, version-specific compatibility and independent benefit measurements. Exact source pins and draft identity bound the findings; existing protocol, Engine, Core and Windows owners retain implementation and qualification.

Some records retain workspace paths, initial hashes and source identifiers for provenance. Read correction addenda alongside the first-pass findings. Main documents control current requirements; the tooling record identifies completed tool controls separately from pending application, native-product and signing qualification.

## Format and integrity

All documents are UTF-8 Markdown. Mermaid remains editable fenced source. Keep the extracted directory together for relative document links.

An exported bundle may supply `SHA256SUMS.txt` for byte-integrity comparison; this checkout currently has no root documentation manifest, so it establishes no bundle-integrity result. The design subdirectories maintain their own separate manifests. Checksums do not authenticate a publisher or replace a digital signature.

Older PDF/CSV exports, intermediate candidates, helper scripts, credentials and executable tools are excluded. No application build, Windows installation, clock change, scanner execution, signing request or conformance test was performed to create the feature-plan addition.

