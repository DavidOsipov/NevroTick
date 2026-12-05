# Post-V1 deferred clock and correlated-source assurance

**Document:** NV-DCLK-001, revision 0.1<br>
**Date:** 1 December 2026, Asia/Tbilisi<br>
**Status:** owner-requested future design and evaluation plan; no implemented clock, admitted observer population or new V1 release gate.<br>
**Authority:** [OD-23 §27.1](../nevrotick-owner-decisions.md#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026).<br>
**Placement:** alongside [KHR-0, Khronos/Ananke](../../ROADMAP.md#khr-0--evaluate-independent-time-cross-checking), after actual V1 release, CLK-C01 and PQC-C01 under [OD-24 §28.1](../nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026).<br>
**Execution owner:** the existing [time-assurance task](../../tasks/time-assurance-integration.md), with R-02/R-04, catalogue, Core, Engine, Windows/broker and independent QA owners.<br>
**Predecessor:** the six-report correlated-time review of 1 December 2026, evaluated against [eb138a8f](https://github.com/DavidOsipov/NevroTick/tree/eb138a8f0e2f020ed5749121f5512a57c7b05f37). The review's bounded V1 scope and this deferred planning work were subsequently accepted by the owner.

## 1. Purpose and delivery boundary

Authenticated time services can agree on the wrong UTC because they share a
reference, upstream, site, implementation, fallback or client path. Different
operators and countries help describe a population; neither proves independence
from a particular failure. NTS authenticates an exchange without certifying the
remote clock's correctness. RFC 8633 considers reference and implementation
common causes. [S1, S2]

Here **deferred clock** means a proposed independently justified UTC anchor
advanced using qualified monotonic elapsed time, with uncertainty that grows
between external validations. It supplies a separate comparison reference;
the existing broker remains the only clock writer. Its purpose is to retain
information that ordinary repeated consensus could otherwise erase, particularly
during gradual shared bias. The anchor must not automatically follow the primary
estimate it is intended to check.

The owner accepted preserving this work for later evaluation. The concrete
anchor representation, observation policy, persistence and any ordinary
correction-inhibition authority remain proposals with explicit gates.

| Surface | V1 disposition | Deferred evaluation |
| --- | --- | --- |
| Shipping population | Bounded review of intended defaults and complementary reserves; preserve authenticated admission, operator votes and useful precision. | Stronger named joint-failure objectives and evidence maintenance. |
| Physical enclosure | Existing conditional `U_f` contract and honest uncertainty. | Structured `U_H` only if it provides useful, supportable improvement. |
| Roughtime | Existing qualified bootstrap and exceptional-recovery roles. | Recurring ordinary witness only if its precision and independence serve a named objective. |
| Retained time state | Existing required mappings, prediction, recovery evidence and broker accounting. | New long-lived ordinary anchor, refresh lifecycle and possible protected persistence. |
| Observation | Existing evidence/status consumers; small diagnostics may reuse already acquired, qualified evidence. | New recurring acquisitions, independent comparisons and a bounded detection claim. |
| Clock effects | Existing Core proposals and broker authority. | Separately decide whether a qualified comparison can inhibit ordinary correction and how useful recovery works. |
| Optimization | Small offline source-scenario comparison. | Runtime solver, graph inference or statistical detector only after demonstrated benefit. |

Preserve the accepted post-V1 sequence NTS-SRV → MATH → TRUST → MT → CLK →
KHR → GEO → Android. Evaluate this plan at the KHR checkpoint and record its
scoped disposition there; it is not another serial roadmap prerequisite. KHR's
selected conditional initial-date reserve and a continuous ordinary observer
remain different profiles. There is no requirement to implement every candidate.

## 2. Fault model before mechanism

Keep admission, agreement, estimation, physical enclosure and effect authority
separate under [architecture §7.2.2](../windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026).
For the original retained intervals at one qualified instant and scale:

```text
U_f = { t : at least N-f of the original N intervals contain t }
```

Truth belongs to this set if at most `f` retained intervals fail to contain it
and every remaining interval is a sound enclosure. This deterministic argument
requires no stochastic independence. One incident invalidating three operator
intervals consumes three units of the budget. Cover observations acquired and
retained together: one faulty source at each instant can corrupt several
observations during serial acquisition. [S3]

Count capacity remains a separate conditional calculation:

```text
n >= max(max(q,2) + F + O, 2F + O + 1)
```

Here `n` is qualified group capacity, `F` maximum faulty groups and `O` additional
unavailable nonfaulty groups; surviving good groups must supply fresh admissible
compatible evidence. The 2 December OD-23 amendment checks W>=2, saved q and full majority under faulty reply or silence, not accuracy, unique agreement or provider availability. Five is count-feasible for q=3/F=1/O=1, not an admitted roster. A stale reserve adds no present capacity. The deferred observer/anchor scope is unchanged; wider quality/history work is in the [separate deferred plan](post-v1-source-quality-history.md).

An optional structural refinement is:

```text
U_H = union over F in H of intersection of I_i for i outside F
```

At least one allowed fault set must contain all actually invalid retained
observations. Allowing operator failure **or** reference failure does not cover
their simultaneous union unless that union is included. Unknown ancestry may
overlap known dependencies; an isolated “unknown” bucket does not cover every
possibility. An all-sources-wrong hypothesis gives no finite absolute UTC bound
without an independent sound restriction. Generalized fail-prone systems motivate
the representation without qualifying this client's model. [S4]

Preserve every feasible component or a conservative hull with ambiguity visible.
An empty result means incompatible observations/assumptions, not a guilty
provider or replacement UTC. A sound set can move abruptly and is not
automatically a suitable discipline target. [S5]

## 3. Population and evidence needed by an anchor

Reuse the [catalogue owner](server-catalogue-binary-format.md) and the
[bounded V1 admission/scenario table](../../tasks/server-catalogue-and-statistics.md#bounded-v1-default-and-reserve-composition--1-december-2026).
Keep detailed source research publisher-side; ship bounded facts with identified
consumers. Administrative operator groups and overlapping reference, site,
implementation and path risks have different meanings.

For a proposed anchor/witness source, retain stable identity and protocol/profile,
permission, primary reference, relevant fallback, documented physical reference
site, known shared upstream/implementation, evidence URL/date, review age and
explicit unknowns. Record operational role: a local atomic oscillator may retain
a GNSS-established epoch, while fallback can introduce a shared upstream.
“Atomic,” “stratum 1,” hostname location and a second protocol are not complete
independence claims.

Declare what a source adds against each scenario: operator compromise, regional
reference disruption, shared firmware failure, fallback change, unavailable
complement or shared client-path bias. Keep selected, responding, admitted and
useful populations separate. Catalogue signatures authenticate publication,
not the assertions about reference ancestry.

Do not reserve a scarce complement exclusively for the observer when the primary
quorum needs it for useful availability. Sharing a source between roles is
possible but supplies no independent duplicate evidence. If primary and anchor
share the failed reference, their comparison may agree on an error. Missing or
stale ancestry limits the assurance claim without automatically excluding an
otherwise eligible ordinary NTS source. Unknown administrative ownership still
follows the existing grouping rules.

Ananke motivates cautious population admission and a slower companion check.
Its proposed population, parameters and guarantees are not an admitted NevroTick
service list. Khronos's population and selection assumptions also need their
own qualification. [S6, S7]

## 4. Candidate deferred-clock contract

### 4.1 Establish the anchor

Construct an anchor only from a qualified physical UTC interval and its complete
provenance. Retain anchor identity, supporting observations, source/fault
assumptions, reference UTC interval, corresponding monotonic capture/bracket,
scale/era, original acquisition time, clock/provider/boot and policy generations,
validity horizon and uncertainty-model revision. These are semantic requirements,
not a frozen serialization schema or newly existing type.

Distinguish independent external justification from an estimate derived from
the primary quorum. Repeated agreement with the primary validates neither one
independently. An initial anchor with unrecognized common bias retains that bias
during holdover.

### 4.2 Advance conservatively

Let the admitted anchor interval at its reference instant be `[L0,U0]`. If
qualified UTC elapsed time from that instant to evaluation lies in `[d_lo,d_hi]`:

```text
A(now) = [L0 + d_lo, U0 + d_hi]
```

Use checked domain arithmetic, compatible scale/era and outward rounding.
Elapsed-time bounds include applicable capture uncertainty, counter conversion,
rate error, lifecycle conditions and additional modeled error; count each
contribution once. An illustrative symmetric form is `d_lo = delta_m - E(delta_m)`
and `d_hi = delta_m + E(delta_m)`, with a qualified constant-rate model
`E = epsilon_capture + rho * delta_m`. No `rho`, age limit, refresh percentage
or hardware-independent Windows bound is selected.

Learned drift and historical agreement can improve estimation without
establishing a worst-case UTC envelope. Qualify frequency learning against
independent evidence, biased training and regime changes before narrowing a
safety-relevant bound. Holdover propagates existing information and uncertainty;
it creates no new UTC evidence.

### 4.3 Refresh without erasing the signal

A fresh ordinary quorum update may change the primary estimate. It must not
silently replace or recenter the anchor. Refresh requires a separately admitted
external-evidence transaction with original identity, age, population and fault
assumptions; compare old and new evidence before replacement. Preserve applicable
conflict and consumed work across refresh or membership changes.

New evidence can justify a narrower anchor only under its own full contract.
A missing, broad or contradictory refresh is not successful renewal. Repetition
of the same reference adds no independence or automatic precision. Reconciliation
using the primary estimate must account for that dependency and avoid a
self-validating loop.

### 4.4 Windows and lifecycle boundaries

Microsoft documents QPC as independent of UTC/wall-clock adjustment and counting
time in sleep states; `QueryUnbiasedInterruptTime` excludes sleep and hibernation.
Those semantics supply no universal UTC rate-error bound. [S8, S9]

| Event | Required distinction for a future admitted profile |
| --- | --- |
| Acknowledged Windows step/slew | Update the Windows-to-reference relation and effect accounting. A wall-clock step alone does not move an independently retained QPC-to-UTC anchor. Revalidate effect generations; reuse no stale broker grant. |
| Suspend/resume | Preserve current generation changes, exchange invalidation and mapping rebuild. Do not assume QPC itself jumps. Continued anchor use needs a separately qualified elapsed-time/lifecycle contract; otherwise invalidate it. |
| Reboot, VM restore, counter-provider discontinuity | Reject unsupported old continuity. Persistence alone proves neither elapsed time nor freshness. |
| Scale/leap-rule change | Reconcile through the existing scale/leap owner before comparison. |
| Source withdrawal, fallback or metadata revision | Reassess the claim's temporal scope and dependencies. Historical evidence is separate from permission for a new acquisition. |
| Crash, update, failed state commit | Preserve required conflict/effect obligations and reconcile uncertain outcomes. Optional history cannot restore current authority. |

A memory-only first experiment is the smallest candidate. Durable anchors need
a separate decision covering boot/restore/rollback, age continuity, protected
mandatory-state ownership where necessary and failure-atomic publication.
Advisory SQLite statistics cannot become the sole owner of an anchor, conflict
clearance or permission to change time.

## 5. Comparison, state and authority

Project evidence to the same qualified instant and scale. Keep the primary
estimate, statistical precision, physical enclosure, anchor interval and actual
Windows-clock error distinct.

| Result | Meaning and allowed claim |
| --- | --- |
| Compatible | Qualified sets overlap: consistency under assumptions, not correctness proof. |
| Contradictory | Qualified sets are disjoint after uncertainty/frame transformations. Preserve evidence; no automatic attribution or replacement clock follows. |
| Insufficient | Missing, broad, inadequately independent or unbounded evidence cannot support the named accuracy objective. |
| Stale/invalid | Age, generations or lifecycle no longer permits comparison. Report why and retain only separately valid product paths. |

RFC 10049 timestamps and nonzero radii use integer seconds. A coarse response
does not inherently establish 100 ms accuracy; acquisition and age add uncertainty.
A valid signed response also differs from a correct remote clock. [S10]

An advisory warning can coexist with an incorrect ordinary correction. Evaluate
detection and prevention separately. RFC 9523 includes consequential discipline
behavior; removing it does not retain the full protection claim. [S7]

Any future ordinary inhibition profile requires a separate owner decision and
complete receiving contract: evidence allowed to block each proposal; its scope,
currentness and uncertainty; comparison with the proposed actual effect;
false-conflict handling; useful holdover; authorized clearance; evidence-loss
recovery; and user-visible status. Existing exceptional-recovery conflict rules
remain. No unauthenticated diagnostic receives a permanent ordinary veto, and
observer timeout alone cannot clear applicable conflict. The broker remains
the single effect owner.

Accumulated correction is not accumulated absolute UTC error: legitimate
oscillator discipline can require substantial adjustments. Reuse actual broker
acknowledgements and existing ledgers where their semantics fit. A second
displacement counter cannot substitute for independent time evidence.

## 6. Scheduling and resource contract

Before new recurring observation, freeze permitted population, acquisition
trigger, maximum observation gap, completion deadline, retry/backoff, provider
load, freshness, priority, cancellation and aggregate work bounds. Define its
relationship to the GUI synchronization period. This plan adds no independent
five-minute timer or implicit operation to check all servers.

The useful anchor horizon follows from initial uncertainty and qualified growth
relative to the consumer's allowed width. Refresh must leave time for permitted
acquisition and failures; no universal 50% trigger follows. If useful evidence
expires, report insufficient/stale assurance and follow the selected profile's
existing availability/authority rules without manufacturing confidence.

A candidate detection bound `P + A + L` is conditional: `P` bounds the gap to a
suitable observation, `A` its successful acquisition and `L` evaluation/publication.
The fault must remain discriminable, a suitable independent source must complete,
uncertainty must remain useful and scheduler/lifecycle assumptions must hold.
Unreachable evidence or a fault outside the model has no promised finite detection
deadline. A configured timer alone proves none of these conditions.

Preserve current active-source/helper limits, original deadlines, provider
backoff, outstanding native work and consumed resources across replacement and
retry. A larger catalogue does not authorize more acquisition. Random sampling,
deterministic rotation and curated reserve order differ; qualify the selected
policy without importing another algorithm's probability guarantee.

## 7. Ownership and interfaces

| Existing owner | Deferred responsibility if selected |
| --- | --- |
| R-04 / catalogue | Scoped dependency evidence, permitted populations and review/change provenance. |
| Engine / TA acquisition | Authenticated observations, original deadlines, bounded work, role identity and complete response/admission outcomes. |
| Core / R-02 | Checked propagation/comparison, distinct uncertainty, non-circular refresh and useful/refused outputs. |
| Windows platform | Qualified elapsed-time/mapping observations, lifecycle generations and actual native outcomes. |
| Broker / policy | Current effects, acknowledgements, mandatory accounting and separately approved inhibition/clearance. |
| UI / logging / statistics | Factual age, uncertainty, comparison state and actual effect outcome; no trust or authority creation. |
| Independent QA | Independent truth, useful controls, failures, measured availability/cost and exact candidate/environment scope. |

Reuse explicit Core/Engine/broker contracts. A graph store, generic policy
language, remote metadata service or global event framework needs a concrete
consumer and measured benefit. Proposed interfaces are not existing code.

## 8. Optional theory and optimization

Start offline: compare accepted V1 composition, a useful additional complement,
a qualified anchor/witness, and inhibition only if its authority is separately
selected. Declare finite scenarios, fault/outage combinations, limitations and
work budget. Measure useful synchronization/recovery, wrong corrections,
uncertainty coverage, false conflicts, churn and provider/resource load.

Structured fault families can reduce conservative width when supported by
evidence. A runtime evaluator needs useful benefit under stale/unknown metadata,
overlapping failures and fallback, with bounded representation and work.
Offline use does not require runtime adoption.

Game theory may compare declared defensive choices and adversary capabilities;
it cannot discover hidden ancestry or justify arbitrary probabilities.
Stochastic covariance methods have their own input assumptions, and small
variance does not bound common bias. No runtime solver, Bayesian truth score or
ML detector is selected.

## 9. Bounded stages at the KHR checkpoint

| Stage | Required input and observable exit | Existing owner |
| --- | --- | --- |
| Objective/feasibility | Named ordinary failure, tolerated error, desired latency, useful availability and available complement. End with a finite candidate or explicit DEFER/REJECT reason and re-entry evidence. | KHR coordinator, R-02/R-04; owner for policy changes. |
| Offline comparison | Independently specified UTC/failures; baseline versus smallest candidate, useful outcomes, limitations and cost. No public traffic or Windows writes. | Core/TA, independent QA. |
| Memory-only anchor | Freeze units, fault/elapsed-time assumptions, refresh/lifecycle state and consumer controls. Challenge wrong anchors, gradual bias and expiry beside healthy drift. | Core/Engine/platform. |
| Optional recurring witness | Admit providers/roles and finite scheduling/load contract; establish actual response/freshness and truthful insufficient outcomes. | Engine/TA/catalogue. |
| Optional inhibition/persistence | Obtain the specific policy decision, complete state/effect/recovery contracts, then qualify consumers and Windows lifecycle. Advisory success grants no automatic promotion. | Broker/security/storage/Windows, independent QA. |

Record `ADOPT_LIMITED`, `DEFER` or `REJECT` for the anchor, recurring witness and
inhibition separately within the existing KHR-C01 record. Keep consumed work,
missing inputs and re-entry conditions. Blocked feasibility is incomplete, not
a silent pass; it does not reopen V1 or unrelated ready work. Adoption requires
actual implementation and qualification before the corresponding product claim.

## 10. Independent acceptance cases

Use existing TA-C/CHECK owners and tooling. These are planned expectations,
not test passes or a mandatory new V1 campaign.

| Case | Required distinction / useful neighboring control |
| --- | --- |
| Several authenticated operators share a biased reference | Count affected intervals/dependencies. A complement helps only under its qualified model; out-of-model bias may remain undetected. |
| Fault moves during serial acquisition | Budget retained invalid observations together; healthy observations remain usable. |
| Primary drifts gradually while agreeing tightly | Primary updates cannot recenter the anchor. Detect only while independent evidence/uncertainty discriminate; legitimate modeled drift is not an attack. |
| Anchor wrong at creation | No discrepancy is not correctness. Separately qualified later evidence may support recovery under the conflict contract. |
| Witness shares operator, upstream or fallback | No duplicated independence; genuinely complementary evidence keeps its useful role. |
| Broad Roughtime versus fine NTS discrepancy | Insufficient fine assurance, with any independently valid coarse-recovery role retained. |
| Failed, delayed or contradictory refresh | No renewed age, narrowed bound or erased conflict. Valid refresh preserves provenance and useful continuation. |
| Dissent followed by replacement/new round | Preserve original evaluation and applicable conflict. Fresh authorized membership can be evaluated without rewriting the old electorate. |
| Correction, suspend, restart or VM restore | Current acknowledgements/generations; refuse unsupported continuity and retain healthy qualified controls. |
| Old successful reserve has no fresh observation | No present vote/anchor renewal; fresh admission may later restore capacity. |
| Scarce complement needed by primary and observer | Avoid needless primary starvation; role sharing supplies no independent duplicate. |
| Empty/multi-component feasible UTC set | Preserve ambiguity; no convenient component becomes a physical bound or automatic target. |
| Warning versus approved inhibition | Observe whether the protected effect occurred; warning is not prevention. |
| All references or relevant client paths fail together | Expose loss of absolute assurance and selected availability behavior; no universal detection claim. |

## 11. Open decisions and immediate handoff

Resolve only choices needed for the bounded future candidate: named failure and
latency objective, admitted providers/dependencies, elapsed-time model/lifecycle
envelope, useful age, refresh policy, result authority and any measured benefit
from persistence. No numerical quota, universal fault budget, source count,
two-round conflict rule or automatic clearance is selected here.

V1's immediate composition artifact is the existing catalogue task's one
default/reserve admission/scenario table. The current Core/Engine source
continuation remains the development priority. Ordinary-anchor work resumes at
KHR or after a later explicit scope decision supported by changed evidence.
This document grants no live probe, host clock change, implementation pass or
release approval.

## 12. Primary references and transfer limits

- **S1:** [RFC 8633 §3.3](https://www.rfc-editor.org/rfc/rfc8633.html#section-3.3): reference and implementation common causes.
- **S2:** [RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html): NTS authentication and remaining security assumptions.
- **S3:** [Marzullo, Tolerating Failures of Continuous-Valued Sensors, 1990](https://ntrs.nasa.gov/api/citations/19900018719/downloads/19900018719.pdf): conditional intervals and acquisition-window fault scope.
- **S4:** [Malkhi and Reiter, Byzantine Quorum Systems, 1998](https://users.ece.cmu.edu/~reiter/papers/1998/DC.pdf): generalized fail-prone sets, without transferred client thresholds.
- **S5:** [Rushby, Formal Verification of Marzullo's Sensor Fusion Interval, 2002](https://www.csl.sri.com/~rushby/papers/sensors.pdf): soundness assumptions and stability. Formal execution stays deferred under OD-10.
- **S6:** [Perry, Rozen-Schiff and Schapira, A Devil of a Time, NDSS 2021, §VI](https://www.ndss-symposium.org/wp-content/uploads/ndss2021_1A-2_24302_paper.pdf): Ananke admission and slower comparison, not a qualified NevroTick roster.
- **S7:** [RFC 9523](https://www.rfc-editor.org/rfc/rfc9523.html): population, sampling and consequential discipline; an adapted reserve/advisory profile needs its own claim.
- **S8:** [Microsoft, Acquiring high-resolution time stamps](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps): QPC semantics, not a universal holdover bound.
- **S9:** [Microsoft, QueryUnbiasedInterruptTime](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryunbiasedinterrupttime): active-time semantics.
- **S10:** [RFC 10049](https://www.rfc-editor.org/rfc/rfc10049.html): seconds/radius and validity/correctness distinctions; existing TA profile gates remain.

Sources support these distinctions without admitting providers, selecting
constants, establishing failure probability or proving Windows/product behavior.
