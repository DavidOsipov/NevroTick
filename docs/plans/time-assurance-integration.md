# Roughtime, NTS and Khronos/Ananke coordination

**2 December 2026 owner amendment — operative V1 scope.** Prefer independently usable restored or fresh strict NTS. Separately permitted bounded Roughtime assessment may establish material error; proof of error is not acquisition precondition. NTSN, TLS error or timeout alone proves no clock error. Coarse effect only with material error established, complete independent qualified evidence, no usable strict NTS recovery and current broker predicates. Fresh strict NTS after acknowledged correction; approximate with precision pending if unavailable. No bypass or ordinary Roughtime votes. OD-23 is amended: W>=2 and A>=max(q,floor(W/2)+1) over full admitted pre-disagreement fresh operator groups; Apply W>=2 and q<=W under existing guards. Default unanimous 3/3 can pass counts. No auto-reduction, removal of dissenters, single-source ordinary fallback or authority bypass. RGT-C01 and TA/broker ownership and all holds remain.

See [owner decisions](../../docs/nevrotick-owner-decisions.md), [architecture](../../docs/windows-time-architecture.md) and [bounded V1 campaign](../../tasks/server-catalogue-and-statistics.md#v1-source-selection-storage-and-lifecycle-qualification--2-december-2026). Earlier dated receipts remain historical; no implementation, execution or hold release implied.

**Document:** NV-TA-001, revision 1.15<br>
**Evidence reviewed:** 3 November 2026, Asia/Tbilisi<br>
**Implementation-source review:** 27 November 2026, Asia/Tbilisi; §8.2<br>
**RFC client-contract reconciliation:** 27 November 2026, Asia/Tbilisi; §§8.3–8.4<br>
**Scope amended:** 29 November 2026; exceptional recovery and shared GUI synchronization period, §6.1<br>
**Project baseline:** [9c6b5ef39b134c844a850deb9126823d668babe7](https://github.com/DavidOsipov/NevroTick/tree/9c6b5ef39b134c844a850deb9126823d668babe7)<br>
**Revision 1.10 predecessor:** [bc794b6f20bb0f6902546c710682ac3a907df518](https://github.com/DavidOsipov/NevroTick/tree/bc794b6f20bb0f6902546c710682ac3a907df518); revision 1.9 contracts and receipts retain their stated scope.<br>
**Revision 1.11 predecessor:** [b8333aeca51d9f124f14ab48dcff0263c7a77aac](https://github.com/DavidOsipov/NevroTick/tree/b8333aeca51d9f124f14ab48dcff0263c7a77aac); 29 November 2026, Khronos/Ananke lessons for existing V1 recovery, §6.2. No additional owner policy or runtime is adopted.<br>
**Revision 1.12 predecessor:** [3ccf80a16507c11f94a7ffb2b7f6b1449cbab063](https://github.com/DavidOsipov/NevroTick/tree/3ccf80a16507c11f94a7ffb2b7f6b1449cbab063); 29 November 2026, requested independent-review amendments and quorum principle, §6.3. The reviewed revision 1.11 was published in `d63f1f0`; the revision 1.12 review baseline was `31fe308`. The intervening tooling and evidence-documentation amendments change none of these contracts.<br>
**Status:** owner-selected V1 bootstrap and bounded exceptional recovery; post-V1 reserve research remains separate. New recovery/cadence consumer enforcement, providers and native qualification are open.<br>
**Revision 1.13 predecessor:** [99109806db38caa48f0ce05a567110368c8fca7f](https://github.com/DavidOsipov/NevroTick/tree/99109806db38caa48f0ce05a567110368c8fca7f); 29 November 2026, planning-audit item 4: Windows wrong-date feasibility profile and qualification matrix, §§9.1–9.5. Candidate preparation, not a shipping trust-policy decision.<br>
**Execution and evidence owner:** [shared task](../../tasks/time-assurance-integration.md).

**Revision 1.14 predecessor:** [1a983ad4aa469ddfd62b4e9c7ebbfbd9f6b822a5](https://github.com/DavidOsipov/NevroTick/tree/1a983ad4aa469ddfd62b4e9c7ebbfbd9f6b822a5); 29 November 2026, owner-selected brokered Roughtime coarse correction followed by ordinary strict NTS, §9.6. §§9.1–9.5 retain the preceding source research and isolated-profile alternative, not a universal V1 prerequisite.

**Revision 1.15 predecessor:** [eb138a8f](https://github.com/DavidOsipov/NevroTick/tree/eb138a8f0e2f020ed5749121f5512a57c7b05f37); 1 December 2026, owner-accepted bounded correlated-source V1 scope, §6.4, and the separate [post-V1 deferred-clock plan](post-v1-deferred-clock.md). Existing implementation and qualification statuses remain.

## 1. Scope, authority and delivery order

David requested that the Roughtime research be recorded and its interaction with
Khronos/Ananke designed. The accepted direction includes V1 Roughtime-assisted
recovery from a severely wrong initial date. Independent replacement of
Chrony-derived implementations remains post-V1 and requires RGT-C01. This document
proposes how the time mechanisms cooperate. It does not turn every brainstorm
alternative into an owner decision.

**Selected V1 coarse recovery, 29 November 2026:**
[OD-02 §4.7](../nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
adopts qualified Roughtime → existing broker coarse correction → ordinary strict
NTS → normal refinement. The first correction must be justified even if NTS
remains unavailable. §9.6 owns this route's bounded-error/ordinary-PKI assurance,
coarse-only failure state and existing-owner continuation. Healthy NTS retains
precedence; exact profiles and production/native qualification remain open.

**Accepted item-3 refinement, 29 November 2026:**
[OD-02 §4.6](../nevrotick-owner-decisions.md#46-exceptional-recovery-and-shared-synchronization-period--29-november-2026)
selects bounded event-triggered re-verification and the narrow exceptional-effect
conflict gate in §6.1. Subsequent recovery rounds use the same reconciled effective
GUI synchronization-period policy as ordinary checks. This replaces the discussed
five-minute retry proposal; no independent recovery-period setting is adopted.
It leaves ordinary NTS, OD-23, in-round protocol timing, correction authority,
continuous-watchdog deferral and the post-V1 reserve order intact.

**Later owner refinement, 3 November 2026:** use Roughtime as the preferred
initial date source, then NTS; invoke Khronos/Ananke with an NTP population only
when Roughtime is unavailable or cannot provide a usable date for NTS. This
revision replaces the earlier proposed periodic-watchdog role with a conditional
bootstrap reserve. Continuous post-bootstrap monitoring remains a deferred
alternative. The original interpretation required a bounded provisional date
followed by full NTS recovery before a clock change. §9.6 supersedes that order
for the selected Roughtime route; plain-helper and future unauthenticated-reserve
routes retain their separate provisional-date/NTS gates.

The [architecture](../windows-time-architecture.md), [OD-02](../nevrotick-owner-decisions.md#4-od-02--distinguish-authenticated-recovery-from-ordinary-correction)
and [R-02/R-05](../nevrotick-research-handoff.md) retain their authority. Relevant
contracts are REQ-3/8/10/12, DEC-2/6/7/8/12, OPEN-8 and the CHECK mappings in the
task. Local TA-W/TA-C identifiers do not replace those requirements.

**Leap-policy integration, 4 November 2026:** [architecture §10.5](../windows-time-architecture.md#105-leap-seconds-and-time-scales)
and [NV-LP-001](leap-second-policy.md) add the selected date/scale/guard contract;
the [S1.4 task](../../tasks/s1.4-leap-policy.md) owns its implementation before
dependent integration. Reviewed compiled leap history, future coverage and the
continuous-UTC rule effective **20 May 2027** remain separate from a bootstrap
date. The rule is evaluated against all admitted true-date/era hypotheses, not
the local clock. This amendment qualifies no new source, native mapping or
clock-write envelope; earlier research/review receipts retain their own scope.

**Current post-V1 scheduling, amended 29 November 2026:**
[OD-16 §20.4](../nevrotick-owner-decisions.md#204-nts-pool-srv-first--29-november-2026)
places [NTS-SRV-0](../../ROADMAP.md#nts-srv-0--nts-pool-discovery-after-v1)
first after actual V1 release. The [existing engine transport task](../../tasks/engine-transport-pilot.md#post-v1-nts-pool-discovery--nts-srv-0)
owns NTS pool discovery via DNS SRV and NTS-SRV-C01, unrelated to mandatory pre-V1
RGT-C01. [MATH-0](../../ROADMAP.md#math-0--post-v1-mathematical-estimation-experiments)
follows second; [OD-20](../nevrotick-owner-decisions.md#24-od-20--supplementary-certificate-distrust-after-v1)
places [TRUST-0](post-v1-certificate-distrust.md) third, followed by
[MT-0](post-v1-multithreading.md), CLK-0, [PQC-0](post-v1-pqc.md) and then Khronos
under OD-21 and [OD-24 §28.1](../nevrotick-owner-decisions.md#281-pqc-placement-before-khronos--5-december-2026).
MATH-C01 requires experiment evaluation/disposition, not production
adoption. This changes delivery order only; the dated protocol research and review
receipts retain their original scope.

**Current V1 scope, 27 November 2026:**
[OD-02](../nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
selects NTPv4/NTS and Roughtime, with no PPS/GNSS/refclock product inputs.
RGT-0 is finite implementation and qualification work under existing P2/P7 owners,
with RGT-C01 required before V1. This supersedes earlier later-only Roughtime
scheduling and the immediate RGT-0 → CHR-0 timing; it does not advance CHR-0 or
Khronos/Ananke into V1. Protocol, provider/key, interval and Windows-verifier
gates remain open. Unavailable physical-reference equipment does not block
independent protocol work or supply a qualification pass.

**Post-V1 clock-permissions amendment, 27 November 2026:**
[OD-21](../nevrotick-owner-decisions.md#25-od-21--restricted-local-clock-changing-permissions)
places [CLK-0/CLK-C01](windows-clock-permissions.md) after MT-C01 and originally immediately
before Khronos; OD-24 §28.1 now inserts PQC-0 between CLK-C01 and KHR-0. CLK-C01 records assessed implementation/qualification and an
explicit disposition; research or blocked work supplies no implemented pass.
This optional host-wide restriction adds no V1 bootstrap or isolation prerequisite
and changes no protocol trust or broker clock authority.

Keep the delivery obligations distinct:

- **RGT-0 → RGT-C01 within P2/P7 → V1 released.**
  [RGT-0](../../ROADMAP.md#rgt-0--roughtime-bootstrap-for-a-badly-wrong-clock)
  retains its implementation and actual Windows-recovery exit.
- **V1 released → NTS-SRV-C01 → MATH-C01 disposition → TRUST-C01 → MT-C01 → CLK-C01 → PQC-C01 → KHR-C01 disposition → GEO-C01 disposition → Android.**
  [KHR-0](../../ROADMAP.md#khr-0--evaluate-independent-time-cross-checking) and the later
  [GEO-0 experiment](../../ROADMAP.md#geo-0--evaluate-geography-assisted-source-ordering)
  retain `ADOPT_LIMITED`, `DEFER` or `REJECT` outcomes. The existing catalogue task
  owns GEO-C01; geography cannot alter a qualified reserve population or sampler.
- **CHR-0 after V1 and RGT-C01.** Its placement against other post-V1 work remains
  open; RGT-C01 alone does not start the replacement stage.

The reserve adds no V1 delivery prerequisite. KHR-0 evaluates its selected
baseline in its post-V1 phase after PQC-C01, unless the owner explicitly changes the order under OD-04. RGT-0 must remain testable while Khronos is deferred
or rejected. A later joint profile needs the applicable integration evidence;
neither stage inherits the other's completion.
Claiming the combined automatic-reserve profile requires qualification of its
reserve branch. V1 discloses the absent reserve. In the strict/Roughtime-only
profile, with no separately enabled and admissible plain-helper route, insufficient
Roughtime evidence blocks the coarse effect or independently usable cached/strict
NTS continues. After an authorized coarse effect, NTS failure leaves §9.6's
explicit approximate-only state; it does not imply rollback or complete recovery.
[Architecture §8.1](../windows-time-architecture.md#81-recovery-order) retains
the existing explicitly enabled helper policy and all subsequent NTS/broker gates.
Roughtime failure neither enables those helpers nor clears signed conflict.
The current Core work and [execution gates](development-plan.md#7-next-executable-task-for-a-development-agent),
including the admitted Sandbox scope and remaining holds, continue to govern.

## 2. Roles and the primary-source basis

| Mechanism | Proposed NevroTick role | Limit of that role |
| --- | --- | --- |
| NTS acquisition and primary estimator | Fresh authenticated observations for ordinary estimation and the existing recovery/correction policy | Authentication, source agreement, accuracy and permission to change the clock remain separate |
| Roughtime | V1 admitted coarse UTC interval for a broker-authorized correction before NTS under §9.6; bounded event-triggered cross-check under §6.1 | No independent clock writer, NTS vote, fine-precision claim or continuous watchdog dependency; first-effect authority requires the qualified coarse profile |
| Khronos-inspired recovery | Post-V1 conditional date candidate when the preferred branch cannot supply usable evidence | Unauthenticated Pool input remains provisional; cold-start guarantees need their own population, fault, era and sampling analysis |
| Ananke-inspired admission | Post-V1 candidate policy for constructing and maintaining the reserve population; §6.2 also applies its lessons to existing V1 provenance obligations | A pool policy, not another measurement protocol or independent vote; generic Pool answers are not an audited Ananke roster |
| Existing engine policy and clock broker | Admit evidence, prepare eligible proposals, then enforce current authorization and actual-effect accounting | Agreement never expands privilege, replenishes budgets or bypasses the broker |

**Roughtime source facts.** Experimental RFC 10049 uses configured long-term
keys and request-bound signed time intervals; §6 covers NTS certificate-time
bootstrap. §§8–9 require multiple independent operators and address chained
measurements, delay and trust-list maintenance. A valid signature does not prove
correct UTC; an old compromised delegated key remains a concern. [S1]

**Khronos source facts.** Informational RFC 9523 describes randomized sampling,
filtering, bounded resampling and a pool-wide panic calculation. It includes an
initial update and depends on population, attacker, honest-clock and drift
assumptions. §6 addresses corrections during a sampling round. Its original
clock-takeover behavior is not adopted here. [S3]

**Ananke source facts.** The NDSS 2021 paper proposes cautious admission of
audited stratum-1 references and a slower Chronos watchdog alongside ordinary
synchronization. Self-reported stratum and convenient network labels do not
establish the intended independence. The paper does not supply NevroTick with a
qualified production pool. [S4]

The RFC's steady-state watchdog guarantees do not establish the security of a
one-shot cold bootstrap. Its threat model excludes an attacker who can influence
all server communications. Such an attacker can suppress Roughtime and fabricate
consistent unauthenticated Pool replies; more destination addresses alone do not
remove that common-path exposure. [S3] This motivates the separate provisional
date and downstream NTS gates, not a promise that the reserve equals Roughtime.

The following integration rules are engineering proposals grounded in these
sources and the existing project contracts. Published attack-time estimates or
probability bounds are not transferred to NevroTick, multiplied together or
reused after changing the pool, sampler, retries, trust or panic behavior.

## 3. One policy owner and one clock writer

Keep network collection and pure calculations in their existing unprivileged
engine/core owners. Reuse the engine's recovery/correction policy; do not create
a competing service, generic command interface or independent phase/frequency
controller. Suggested evidence types below are planned contracts, not existing
Rust APIs.

```mermaid
flowchart TD
    A["Post-V1 Ananke pool admission"] --> K["Post-V1 Khronos reserve date"]
    R["Preferred Roughtime acquisition"] --> S["Bootstrap branch and evidence policy"]
    S -->|"qualified coarse proposal"| B["Privileged clock broker"]
    B -->|"coarse restoration acknowledged"| N["Strict NTS and fresh agreement"]
    S -->|"eligible reserve trigger"| K
    K -->|"provisional date only"| N
    N --> P["Engine recovery and correction policy"]
    P -->|"eligible refinement"| B
    B -->|"actual effect and new generation"| P
```

Only the broker writes Windows time, for both an independently admitted coarse
correction and later refinement. NTS failure after the first acknowledged effect
retains the justified coarse state; §9.6 governs subsequent attempts. Khronos
takeover/panic and an upstream clock-setting client cannot bypass that graph.
The selected future reserve supplies only a provisional TLS date;
it cannot enter an NTS quorum or acquire a clock controller of its own.

The Windows kernel remains the sole executor of explicit leap events. None of
these mechanisms schedules an extra event or synthesizes a ±1-second broker
request. The leap guard and subsequent fresh-quorum residual correction use the
same engine/broker ownership and actual-outcome rules as ordinary recovery.

**Selected post-V1 reserve role:** conditional bootstrap reserve. Healthy NTS
tracking does not periodically activate Khronos under this profile. A later
continuous observer or correction inhibitor would be a separately selected and
qualified extension. The reserve is intended to activate automatically within
its declared recovery envelope, not to prompt during each ordinary outage.
Until that extension is specified and qualified, the current strict-default and
explicitly enabled plain-helper baseline remains controlling.

## 4. Runtime activation without a bootstrap cycle

Leap-policy ambiguity limits the authority of a dependent time observation or
correction; it does not stop independent bootstrap acquisition, NTS transport or
authenticated complete-release admission. Do not require an already
discipline-eligible sample to obtain the independent date evidence needed for
that admission. Unadmitted/provisional responses retain their limited consumers
and cannot become a leap vote, ordinary quorum or clock authority. A complete
qualified Roughtime result may support only §9.6's separately admitted broker
proposal. Unknown
future calendar coverage alone does not activate the reserve or stop qualified
NTS tracking outside the applicable guard.

1. Reuse eligible cached associations or an adequate trusted time basis for
   strict NTS. Preserve key/trust-age limits. A healthy restart need not depend
   on Roughtime availability; an untrusted wall-clock value alone is not such a
   basis. Fresh protected observations establish observation freshness.
2. For cold date bootstrap, try Roughtime first using the reviewed initial
   key/endpoint catalogue and its multi-operator measurement procedure. Apply
   finite deadlines and available qualified transports, including TCP where
   advertised, with §8.4.2's exponential retry and authenticated-reset rules;
   one malformed reply is not a failure of the whole mechanism.
3. If that branch yields the complete evidence required by §9.6, admit a coarse
   proposal through the existing policy and broker. Account for the actual effect
   and rebase/invalidate old mappings before NTS work. If it cannot, classify the
   reason under section 6. Without a
   separately enabled, policy-admissible plain-helper route, V1 reports blocked
   cold bootstrap or retains independently usable cached/strict NTS. An already
   enabled helper route retains architecture §8.1’s complete gates; timeout or
   route change cannot clear signed conflict. After post-V1 reserve qualification,
   an eligible failure may invoke bounded
   Khronos/Ananke recovery. Its output is a provisional date hypothesis with
   lower assurance, not a clock correction.
4. After acknowledged coarse restoration, perform fresh full NTS authentication
   with the restored Windows clock and ordinary strict trust/revocation policy.
   Preserve the residual uncertainty and Roughtime ancestry. The isolated plain
   helper/reserve retains candidate-time validation before its first effect.
   Fresh protected observations, supported date/era/scale, configured NTS agreement
   and receiving quality remain mandatory for refinement; neither route lowers them.
5. Submit only an eligible refinement to the same broker and account for the
   actual acknowledged effect. NTS success can enter normal tracking; unavailable
   NTS after a justified coarse effect retains approximate-only state, its age
   and consumed authority. No automatic rollback or repeated coarse stepping.

This is NevroTick's proposed activation rule. It is not a claim that Khronos
cannot initialize time: its RFC has an initial/panic path. Neither that fact nor
pool curation supplies the signed date/era basis and Windows verification evidence
required for this project's century-scale recovery.

Do not require a steady-state watchdog verdict before Roughtime can bootstrap
NTS. Bind reserve rounds to a defined comparison epoch and absolute-date/era
interpretation before using their offsets. Earlier observations are not
automatically promoted into that epoch. An untriggered reserve is not an agreeing
monitor. Authentication, agreement, evidence age, interval width and the actual
bootstrap route remain separate in diagnostics and production UI work.

**No date search until TLS accepts.** A certificate-time error may mean a wrong
date or an expired/misconfigured server. Try the other admitted NTS authorities,
retain the failure category and require an independently derived candidate.
Never choose a certificate-valid date solely because it makes that certificate
pass. Separate TLS verification/session state across hypotheses and perform the
required fresh full verification; resumed sessions cannot silently stand in for
new certificate-time evidence.

**Residual reserve risk.** Forged Pool time alone does not forge NTS credentials.
However, a forced old-date candidate together with a stolen expired NTS key may
pass candidate-time verification and return matching signed/authenticated time.
Checking that returned time against the same certificate period does not break
that circularity. Retain authenticated saved bounds, independent configured NTS
support and effective revocation requirements; define what the selected profile
can claim when those constraints are absent. This is a combined-design threat
case, not proof that every fallback can be safely completed. [S2, S3]

## 5. Evidence contracts and dependency accounting

The engine's planned receiving boundary must accept checked, immutable evidence
with these conceptual fields. Exact types and limits are frozen in TA-W02 before
implementation; documentation alone does not enforce the contract.

| Evidence group | Required meaning and consumer rule |
| --- | --- |
| Origin and trust | Mechanism, protocol version, authentication class, peer/key identity, certificate-time basis and bootstrap ancestry; parser success is not authentication |
| Independent support | Operator groups, known upstream-clock/hosting dependencies and original observation IDs; unknown independence stays unknown |
| Selection provenance | Catalogue/pool version, selected/responding/admitted/independently supported sets, admission reasons and RNG/round identity |
| Time context | Complete admitted UTC/era hypotheses, precisely defined interval/uncertainty, qualified monotonic observation and evaluation instants, aging/fault assumptions and valid lifetime; defined protocol scale and unsmeared-UTC provenance for the NTP source population |
| Leap context | Admitted release dataset/effective-rule revisions, historical and future coverage, scale segment, possible-event identity, guard phase and possible exchange span; raw LI remains an authenticated or unauthenticated source claim with its own admission result |
| Current applicability | Boot/clock/mapping epoch, policy and key generations, applied-correction context, eligible consumers and explicit limitations; distinguish bootstrap-usable evidence from discipline eligibility and preserve the minimum post-guard acquisition instant |
| Verdict | `agrees`, `contradicts`, `insufficient evidence` or `stale`, with a bounded reason; disabled/not-yet-initialized monitors remain visibly unassessed |

Compare evidence at one qualified evaluation instant and clock frame. Do not
compare an old Windows-relative offset with a new absolute interval as if they
were simultaneous. A step, unsuitable suspend/resume transition, reboot, restored
snapshot, uncertain acknowledgement or changed key/policy generation requires
invalidation or a qualified explicit transformation. Freshness must not come from
the wall clock being repaired. A newly evaluated predictor cannot refresh the
age of its underlying measurements.

### 5.1 Prevent manufactured corroboration

Do not implement a generic "two of NTS, Roughtime and Khronos agree" rule.

- One operator or clock appearing under different protocols does not become
  multiple independent supporting groups. Two consumers of one observation do
  not create two observations.
- When a Roughtime interval supplied the restored clock or TLS validation date, record that
  dependency in the resulting NTS association/evidence. Later validation does not
  erase the original bootstrap history.
- Do not admit or retain watchdog sources because they agree with the primary
  estimate they are meant to check. Filtering or repeated resampling until they
  agree with Roughtime changes the selection model and needs its own analysis.
- Date/era rejection may be necessary, but its basis and resulting population
  must be recorded. It cannot silently preserve the original random-sampling
  guarantee after removing inconvenient responses.

**Controlled counterexample to retain:** an incorrect initial interval conditions
NTS certificate-time admission; a watchdog population is then filtered using the
same interval. Three matching outputs can share one faulty premise. The fixture
must expose that ancestry instead of producing three independent credits.

### 5.2 Preserve useful uncertainty

Roughtime is a coarse constraint, not a fine-precision referee. Freeze what
`agrees` means for intervals of different widths; overlap alone may be too weak
to provide useful corroboration. A broad interval containing every candidate
should report insufficient discrimination, not improved precision.

Apply architecture §7.2.2's separate agreement, feasible-time enclosure and
consumer-authority contracts. Preserve all time hypotheses permitted by the
admitted faulty-group model, or a conservative enclosure of them. Do not promote
a maximum-overlap component or the controlled all-group intersection into a
fault-tolerant physical date bound. This is a receiving security obligation
before dependent TLS/exceptional-effect use, not merely an accuracy label.

Do not claim whole-interval certificate validity from a convenient midpoint.
For example, a 1–3 January interval spans both sides of a certificate's 2 January
start date. Define the complete interval-admission rule, units, supported calendar
range and conversion bounds before handing a point to an isolated verifier API.
The selected direct route in §9.6 retains the full interval for coarse-error and
effect admission, then uses ordinary strict PKI at the restored clock; it makes
no automatic whole-interval certificate/status claim. Retain
network-delay and elapsed-time uncertainty; no unqualified symmetric-delay or
perfect-monotonic-clock assumption. Section 8.4.3 separates the raw signed
causal test from projection to the current evaluation instant and supplies
independent delay/aging counterexamples.

Apply the same whole-interval rule to leap history and the effective UTC regime.
An interval straddling 20 May 2027 may proceed when every admitted hypothesis
still yields the same event-free segment and admissible target. If any hypothesis
crosses a possible event or changes interpretation, withhold the dependent
sample's clock authority while bounded independent acquisition continues. Fresh
evidence and qualified monotonic passage can resolve the ambiguity; choosing a
convenient midpoint, era or host-clock regime cannot. The supported true-date
interval is separate from how far Windows is wrong. An unknown TAI−UTC conversion
does not globally disable same-segment NTP UTC tracking.

## 6. Coordination and failure decisions

Here, **qualified NTS** means the complete current identity, admission, freshness,
agreement and policy requirements, not merely an authenticated packet.
This table specifies V1 Roughtime routing and the separately deferred post-V1
reserve guards. It does not replace existing tracking policy with a continuous
watchdog.

| Situation | Required distinction | Proposed result |
| --- | --- | --- |
| Qualified NTS; reserve not triggered or disabled | Not assessed is not agreement | Existing NTS/broker policy continues; no periodic Khronos work or invented protection claim |
| Qualified NTS; Roughtime unavailable, insufficient or stale | Absence is not contradiction | Continue the existing tracking policy; no new mandatory Roughtime dependency or authentication downgrade |
| NTP population has admitted unsmeared-UTC provenance; all eligible peers send LI=0 | Announcement silence is not unknown scale or proof of no event | Ordinary acquisition/tracking remains available under local leap knowledge and every existing source/clock gate; no nonzero-LI quorum is required |
| Future leap coverage unknown; current exchange is outside all applicable ambiguity guards | Historical validity, future coverage and present observation quality are separate | Continue ordinary Tracking with the coverage qualifier; in a leap-capable regime protect every possible month-end and require fresh post-guard quorum. No perpetual Holdover or dynamic LI-vote calendar |
| A supported date/era hypothesis crosses a possible event or changes interpretation | Acquisition evidence may remain useful without discipline authority | Withhold the dependent observation/correction; continue bounded independent bootstrap and NTS transport. No convenient-date selection, quorum reduction or clock write from provisional data |
| LI=1/2 demonstrably contradicts covered local knowledge or continuous UTC | Conflict belongs to that observation, not every configured identity | Reject it from discipline and diagnose; healthy peers retain their votes and fresh consistent observations can re-enter. One peer cannot extend a guard, rewrite history or schedule a leap |
| Fresh comparable evidence agrees | Compatibility is conditional on provenance and uncertainty | Record the bounded corroboration; no new vote, tighter precision claim or expanded correction budget |
| Plain reserve contradicts qualified NTS | Provisional evidence has weaker authentication | Bounded diagnosis; no plain replacement clock or unlimited veto |
| Fresh Roughtime and NTS contradict | No generic majority across mechanisms; a useful independent contradiction is distinct from an unavailable optional check | Preserve conflict and reject an inconsistent Roughtime-dependent bootstrap candidate. The accepted §6.1 gate withholds the proposed exceptional correction on a qualified independent material contradiction; consumer/clearance qualification remains open. Ordinary independently healthy NTS retains its existing policy |
| Cold bootstrap; no usable Roughtime result within budget | No replies, too few independent operators, unsupported wire/transport or rejected intervals are different causes | No coarse effect. Without a separately enabled and admissible plain-helper route, V1 exposes blocked recovery or retains independently usable cached/strict NTS. Explicit helpers cannot clear signed conflict. Only a qualified post-V1 profile invokes the reserve; those unauthenticated routes retain all NTS gates before effects |
| Invalid Roughtime packet/signature | Could be corruption, interference or protocol grease, not proof of a lying authenticated server | Reject the reply and continue within budget; exhaustion follows the unavailable-evidence outcome above. No new trust or malfeasance accusation from signature failure alone |
| NTS certificate-time failure with the Roughtime-derived candidate | Date incompatibility is a hypothesis, not proof Roughtime is wrong | Try other admitted NTS authorities; bounded alternate-date reserve diagnosis requires the separately qualified post-V1 conflict policy |
| Authorized Roughtime coarse correction; NTS name, chain, explicit revocation, required revocation evidence or agreement fails | The first effect has its own basis; precise synchronization is still unavailable | Reject the affected NTS path; retain the justified approximate clock, aged uncertainty and accounting while trying admitted authorities within policy. No automatic rollback, date search, relaxed checks or false NTS Tracking |
| NTS transport fails | A different date cannot unblock a network path | Bounded endpoint/transport recovery; no false Roughtime-error classification |
| Signed Roughtime conflict persists while reserve suggests another date | Lower-trust agreement cannot erase stronger contradictory evidence | Preserve conflict across branch changes and timeouts; only the qualified resolution rule can admit a final NTS candidate |
| NTS becomes unavailable while the other checks agree | Auxiliary agreement is not renewed NTS evidence | Existing bounded holdover/recovery rules apply; do not refresh NTS observation or full-authentication age |
| Clock, boot, catalogue, pool or policy changes during a round | Old evidence may be incomparable | Invalidate or perform only the qualified rebase; late replies cannot authorize the new generation |
| External evidence conflicts with an intact future saved floor | Integrity does not prove semantic correctness | Preserve records and consumed authority; use only R-02's approved supersession/refusal procedure |
| Khronos is deferred/rejected or no admissible reserve roster exists | The requested reserve is not available in this configuration | Roughtime/NTS qualification remains independently possible; expose the missing reserve. Existing explicitly enabled, admissible helpers retain their policy; otherwise cold recovery stays blocked or independently usable cached/strict NTS continues |

A timeout after a recorded contradiction does not resolve it. Declare how a
conflict is cleared by new comparable evidence or an authorized decision. Keep
transport failure, invalid unauthenticated traffic and contradictory signed
evidence distinct; they do not identify the same cause or justify the same server
removal. Retain the bounded reconstructible transcript under the existing
[DATA-18 owner](server-catalogue-and-statistics-draft.md#data-18--sparse-evidence-and-unresolved-security-conflicts)
and §8.4.4; ordinary diagnostics carry redacted summaries, not packet dumps.
Local proof generation, user alert, bounded remeasurement and export implement
the selected reporting disposition; automatic external upload is not selected.

### 6.1 Exceptional recovery and the configured synchronization period

**Accepted design amendment, 29 November 2026; implementation/qualification open.**
[Architecture §8.6](../windows-time-architecture.md#86-exceptional-recovery-and-synchronization-period-scheduling--29-november-2026)
is canonical. Reuse the existing P2/P4/P5/P7 owners and TA-C cases, without changing
the current executable development task or the retained native/provider holds.

After an admitted unexplained anomaly, check continuity, ownership and pending
effects; acquire fresh NTS observations and a bounded Roughtime cross-check when
useful. The greater-than-one-second trigger remains a candidate requiring its
uncertainty/window/hysteresis and active-repair controls. Roughtime does not
promise to resolve every such error; the trigger alone grants no coarse step.
Only §9.6's independently admitted recovery can authorize that effect. Compare complete
UTC intervals at a common qualified instant/scale; retain aging, delay assumptions,
operator/key/trust overlap and bootstrap ancestry. Keep §7.2's aggregate bounds,
OD-23's unchanged NTS quorum and the explicitly enabled plain-helper policy.

A **qualified independent material contradiction** withholds the proposed
exceptional correction. TA-W02 must freeze sufficient useful separation,
independence/fault assumptions, freshness and the exact clearance policy before
TA-W04/07/08 qualify the receiving consumer and broker boundary. Inconsistent
bootstrap ancestry is still rejected; dependent observations cannot manufacture
independent corroboration. Timeout, a new round, a route change or plain agreement
cannot erase signed conflict. Missing, stale, invalid or too-broad optional
evidence does not create this gate, and healthy independent ordinary NTS acquires
no continuous Roughtime dependency or general veto. Keep verification success
separate from current correction permission and cumulative accounting.

| Existing owner | Required implementation/qualification refinement |
| --- | --- |
| TA-W02/04; Engine policy/scheduler | Use the reconciled effective **Time check interval** policy for subsequent recovery rounds. Automatic uses its effective scheduler period; Custom uses the admitted value. Freeze the shared monotonic cadence anchor and effective-period update/activation semantics; do not create a second scheduler or recovery default. |
| TA-W06/08; acquisition/actual I/O | Retain §8.4.2's per-peer backoff, authenticated reset, original measurement deadlines and ordering, alongside NTS/NTP restrictions and aggregate limits. The outer GUI period does not shorten these or re-enable an excluded source. Eligible alternative peers retain their own current admission. |
| Existing policy/mandatory-state owner with TA-W04 | Draft/proven not-committed refusals preserve policy; committed/applying/indeterminate results reconcile under architecture §12.2 before affected scheduling. Period changes, UI reconnect, service restart and wake do not reset restrictions or create overlapping/catch-up work. Unknown elapsed-time mappings remain explicitly unresolved. |
| TA-W04/08 and S0.5/D2 | Retry now is a bounded eligible request. One-off postponement and explicit pause/resume preserve the recurring period and authority; network return/retry cannot silently end them. Mute reminders is separate. Evidence aging, holdover expiry, cleanup, settlement and accounting continue. Publish actual eligibility and its limiting reason, or unknown/remedy-required state. |
| TA-W07/08; OPEN-8/diagnostics | Distinguish unavailable sources, uncertainty, authenticated contradiction, certificate failure, coarse-date-only evidence and local discontinuity. Record actual verifier/trust and shared dependencies. Network symptoms, root presence or unfamiliar issuers do not alone prove interception; no trust-store/pinning change or certificate bypass follows. |

The [GUI handoff](../../tasks/slint-gui-handoff.md#recovery-cadence-and-diagnostics-handoff--29-november-2026)
owns status, authorized controls and notification coalescing. Existing numerical
step/slew/cumulative limits, holdover expiry, boot/epoch recovery, exact conflict
clearance and native evidence remain open under their named owners. No earlier
illustrative correction/holdover constants are adopted here. Cases in the
[task's §4.3](../../tasks/time-assurance-integration.md#43-exceptional-recovery-acceptance-refinements--29-november-2026)
must reach actual consumers before this amendment earns a production claim.

### 6.2 Khronos and Ananke lessons before full implementation — 29 November 2026

**Requested follow-up to audit item 3; research and engineering handoff.** This
revision examines useful ideas before full Khronos/Ananke implementation. It
reinforces existing V1 contracts and identifies one bounded selection candidate;
it does not accept new numerical limits, replace OD-23 or advance KHR-0.

#### Source findings and transfer limits

- **Khronos:** RFC 9523 §§3.1–3.2 uses a diverse population, secure random
  selection, consistency filtering and finite resampling. §4.1 treats server
  load as a design constraint; §6 requires accounting for intervening clock
  adjustments. Its watchdog can take over clock discipline, which NevroTick
  has not adopted. §5.1 excludes control of all relevant communication paths.
  The population, selection distribution, fault assumptions and parameters are
  part of the argument, not optional details. [S3]
- **Ananke:** the NDSS 2021 paper §VI-C–F proposes a cautiously admitted,
  manually audited and diverse stratum-1 population for a slower Chronos
  watchdog alongside ordinary synchronization. Shared upstream dependencies
  motivate the design; a self-declared stratum or collection of distinct IPs
  does not establish independence. This is a population/admission proposal,
  not a new wire protocol or a qualified public roster supplied to NevroTick.
  [S4]
- **Continuity:** the original Chronos paper §III-B/Table I explicitly models
  elapsed local-clock drift and treats initialization separately. For NevroTick,
  the engineering implication is to use only a still-qualified prior estimate
  and elapsed-time mapping; the disputed Windows wall clock is not a trusted
  anchor. [S24; architecture §7.2.1]
- **Authentication:** NTS does not prevent asymmetric delay without packet
  modification. Multiple destinations help only under stated path/fault
  assumptions; certificate interception is not required for this limitation.
  Failed NTS cannot silently authorize unprotected NTP. [S2 §§8.6–8.7]

These source findings support the following dispositions. They do not transfer
published probabilities, expected attack times or sample/threshold constants to
NevroTick's smaller configured population or its GUI-controlled recovery cadence.

#### Apply through existing V1 owners

The rows refine already-required behavior; they are not additional algorithms
or completed implementation evidence.

| Lesson and existing contract | Concrete V1 continuation / independent observation | Owner |
| --- | --- | --- |
| Audited independence — §5.1, §7.1 and architecture §7.2.2 | Preserve stable operator/source identity, known upstream/reference, hosting/path and trust dependencies, evidence provenance/review date and explicit unknowns in the existing catalogue review. NTP/NTS/Roughtime, IPv4/IPv6, keys and aliases cannot multiply one group's support. Operator votes and broader shared-failure assumptions remain distinct; country, ASN or stratum alone proves neither. | Catalogue R/DATA-01/24, OPEN-CAT-02; TA-W02/06, TA-C01/02/17 |
| Honest selection populations — §5 and OD-23 | Retain configured/eligible, selected, responding and admitted identities with the round and policy revision. Freeze working `W` before cross-group disagreement filtering; do not remove dissenters to make a majority. A timeout does not renew an old model, erase recorded selection or lower saved `q`; genuine expiry requires a new evaluation. | Core/Engine; TA-W02/04/08, TA-C03/04/08 |
| Common time frame and aging — §5.2 and architecture §7.2.1 | Compare whole intervals at a qualified common instant, carrying original observation age and acknowledged clock effects. A still-valid prior may check continuity with its declared drift allowance; invalid continuity becomes unavailable, not a zero-width anchor. No drift/holdover extension merely to fit disputed replies. | Core/platform/broker; TA-W02/04/07, TA-C04/05/07/15 |
| Finite recovery — §6.1 and §7.2 | Keep one aggregate attempt budget and actual I/O custody. Exhaustion yields insufficient evidence, retains unresolved conflicts and ends the attempt. The next round uses the reconciled GUI synchronization period with peer backoff and postponement; no all-roster burst or retry-until-agreement. | Engine/policy; TA-W04/06/08, TA-C08/13/14/21 |
| Separate evidence from effects — architecture §8.6 | Coarse Roughtime supports justified interval decisions, §9.6's independently admitted broker correction and the qualified exceptional contradiction gate. Plain evidence adds no NTS votes or replacement clock authority. Refine complete UTC uncertainty rather than voting independently on calendar fields; do not intersect every unqualified interval or average conflicting clusters into a fabricated answer. | Core/NTS/broker; TA-W02/04/07, TA-C01/07/09/12/13 |

This strengthens the implementer's evidence obligations without asserting a
new confidence percentage. User-visible agreement describes the admitted source
groups, freshness and uncertainty under the actual model. It does not certify
statistical independence or identify an attacker.

#### Candidate for bounded recovery-source selection

**Recommendation for evaluation, not selected behavior:** compare the current
authorized recovery traversal with secure randomized ordering/subsets of already
enabled, role-eligible independent groups. This can test whether recovery avoids
repeatedly relying on the same subset without disturbing ordinary successful-path
reuse. Sampling cannot depend on whether a reply agrees with the estimate being
checked. A biased/diversity-weighted distribution is not RFC 9523's model.

Name the actual baseline first: the controlled Roughtime selector in
[`selection.rs`](../../crates/nevrotick-engine/src/roughtime/round/selection.rs)
already randomizes feasible trios/orderings under the task's §3.21 scope. State
whether the proposed difference concerns ordinary NTS traversal, production
Roughtime population admission or another authorized population. More randomness
is not a success criterion; no existing controlled receipt proves a production
benefit.

Before any dependent implementation, TA-W02/04/06 and R-04/OPEN-CAT-02 must make
the eligible population, distribution, original deadlines, finite request/round
budget, exhaustion behavior and qualified-result selection concrete. Retain
OD-23's evaluation population/quorum and RFC 10049's selected-set/sequential-chain
rules. Production randomness would need an admitted secure RNG, explicit failure
behavior and reproducible injected draws for controlled tests; a fresh draw may
legitimately repeat a set. Compare useful recovery, inconclusive/conflicting
cases, resource cost and ordinary-path non-regression before recommending adoption.

Changing active identities or contacting unselected catalogue entries remains
the separate automatic-replacement choice in
[OPEN-CAT-02](../server-catalogue-open-questions.md#22-open-cat-02--source-approval-presets-and-acquisition).
Research, catalogue order and newly discovered entries grant no acquisition
authority. This candidate adds no V1 release gate or immediate experiment; the
existing engineering/decision stage records adopt, defer or reject with reasons.

#### Keep deferred

KHR-0 retains large-pool formation/refresh, full trimming/resampling/panic logic,
reserve qualification and its conditional security claims. Continuous watchdog
operation and takeover remain separately deferred alternatives. Do not copy
whole-pool querying, one-third trimming or paper example thresholds into OD-23's
small NTS quorum. None solves a common compromised path or supplies a safe
cold-start claim without its required assumptions. V1 Roughtime → NTS recovery,
the current executable task and the post-V1 order are unchanged.

The [existing task refinements](../../tasks/time-assurance-integration.md#44-early-khronosananke-lessons--29-november-2026)
map these lessons to existing acceptance IDs and keep the candidate separate from
required V1 enforcement. R-02/item 3 still owns unresolved correction, holdover,
epoch and clearance decisions; this research does not close them.

### 6.3 Review amendments and quorum principle — 29 November 2026

**Owner-requested documentary implementation of the completed decision review.**
OD-02 §4.6 and OD-23 record the direction; architecture §§7.2.2/8.6 are canonical.
The four-agent review distinguished a sound research handoff from unresolved
production guarantees. This revision makes those obligations and useful exits
concrete without claiming their implementation or choosing numerical defaults.

| Review issue / existing owner | Required next-stage contract |
| --- | --- |
| J-01; TA-W02/04/08, DATA-18, broker | Separate historical authenticated evidence, current scoped inhibition and qualified resolution. Freeze the resolving evidence/authority, applicability and generations, any mandatory-state minimum and missing/uncertain-commit behavior. Preserve history and consumed authority; demonstrate useful recovery after the permitted transition as well as refusal before it. A timeout, proof loss or merely healthy later round is not clearance. |
| J-03; TA-W02/04/07, R-02/R-04, Core/NTS | Qualify a complete physical enclosure under the declared group-fault model before dependent certificate-time/exceptional-effect use. Architecture §7.2.2's feasible-time set is the conservative reference contract; all components or a conservative hull survive. Freeze exact endpoint, scale, age, width and estimate-relative error semantics. Ordinary quorum and signed-conflict rules remain separate. |
| J-02; R-04/OPEN-CAT-02, TA-W02/04/06/08 | Qualify roster capacity against faulty responses, faulty silence and additional outages. The `q=3,F=1,O=1` example needs five groups for count feasibility under the amended gates; it admits no preset and guarantees no useful unique interval. Preserve saved quorum and the 16-source limit. |
| J-04/J-05; TA-W02/04/06/08, S0.5/D2 | Identify the existing randomized-selector/traversal baseline before any optional comparison. Exercise authorized cadence-only, pause/resume and source-maintenance controls with `W=0`/unknown beside a correctly refused quorum/source Apply; no new acquisition authority or policy guess follows. |

The current controlled Roughtime intersection assumes its participating group
intervals are correct enclosures. It has no `f>0` aggregation qualification;
static quorum arithmetic does not establish current source evidence. Preserve
their historical results and require the new independent expectations to reach
the actual production consumer, including coarse-effect admission and the
selected route's certificate-time decision. §9.6 distinguishes bounded-error
restoration plus ordinary PKI from a separately required whole-interval TLS proof.

The [task's §4.5](../../tasks/time-assurance-integration.md#45-decision-review-amendments--29-november-2026)
uses existing TA-C/CHECK owners. Numerical fault/width/materiality/clearance
profiles, provider approval, native evidence and all existing holds remain open.
The current development continuation and full post-V1 reserve order are unchanged.

### 6.4 Correlated-source V1 scope — 1 December 2026

[OD-23 §27.1](../nevrotick-owner-decisions.md#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026)
accepts the six-report review's narrow V1 direction. Complete the existing
shipping default/reserve admission and composition work; preserve strict trust,
ordinary quorum, complete physical enclosure and brokered exceptional recovery.
Keep operator votes separate from overlapping reference/site/upstream risks,
their primary/fallback roles, evidence/review dates and explicit unknowns.

The existing `U_f` containment argument allows correlated faults if its budget
covers every invalid retained observation. One common event can consume several
group faults; serial acquisition and cached/projected observations expand the
relevant temporal scope. Agreement does not justify a chosen `f`, and lack of
such qualification leaves the dependent enclosure claim unavailable. Generalized
runtime `U_H` inference is a deferred refinement, not a new V1 prerequisite.

Use a curated composition and complementary reserve order as the simple
preparation baseline. OPEN-CAT-02/OD-03 retains exact membership and activation;
only fresh permitted admission supplies a vote. Preserve pre-disagreement `W`,
saved `q`, applicable conflicts, original deadlines and consumed work across
replacement. Selected diversity is not necessarily responding diversity.
Five groups remains a recommendation pending qualification; no numeric quota,
new count default or stronger common-fault guarantee follows.

The [deferred-clock plan](post-v1-deferred-clock.md) specifies the future
independent UTC anchor, qualified elapsed-time propagation, uncertainty growth,
refresh and comparison, with recurring acquisition and ordinary inhibition as
separate decisions. Evaluate it beside Khronos/Ananke at KHR-0; preserve the
existing post-V1 order and conditional initial-date reserve. No new continuous
observer, ordinary veto or durable detector ledger enters V1. Existing recovery
evidence, mappings, conflict controls and broker accounting still apply.

The [catalogue task](../../tasks/server-catalogue-and-statistics.md#bounded-v1-default-and-reserve-composition--1-december-2026)
owns one bounded shipping admission/scenario table. [Task §4.8](../../tasks/time-assurance-integration.md#48-correlated-source-review-integration--1-december-2026)
routes meaningful cases to current consumers. Usefulness, uncertainty coverage,
churn and resource cost accompany failure controls. This is accepted planning,
not implemented selection or provider/native qualification, and does not move
the current Core/Engine source continuation.

## 7. Catalogues, keys and aggregate resource limits

### 7.1 Admission and independence

Ananke-inspired review belongs to catalogue admission and maintenance: document
operator responsibility, known clock dependencies, admission/removal evidence,
configuration provenance and change history. A curated label or self-reported
stratum does not establish those facts. No usable public Ananke population is
selected by this document. A random answer from `pool.ntp.org` is not an
Ananke-admitted source. Qualify pool-poisoning and common-path assumptions, the
initial roster and bounded refresh before cold-start use; constructing a large
roster on demand must not become an unbounded startup DNS/probe burst.

Redistributed Pool defaults must use the project's assigned vendor zone under
the Pool's vendor guidance. None is claimed allocated here; OD-03 retains that
delivery prerequisite. A vendor zone controls deployment use, not authentication
or source independence. [S16]

Keep Roughtime root-key maintenance distinct from watchdog-pool admission and
NTS CA policy, while recording overlap across them. Distribute an authenticated
initial catalogue without first requiring time-dependent HTTPS/DoQ. Review key
rotation/removal, stale lists, signed-list rollback and offline recovery. A valid
signature proves origin, not currentness. Do not learn replacement root keys from
unauthenticated DNS responses or treat MSIX signing as source-time correctness.

**Catalogue refinement, 4 November 2026:** the
[binary catalogue design](server-catalogue-binary-format.md) and
[existing catalogue task](../../tasks/server-catalogue-and-statistics.md) now
require Roughtime public-key algorithm/bytes, exact protocol profile,
source/endpoint scope and provenance in the first catalogue schema. Schema
preparation and a future publisher-side collector do not qualify RGT-0 or admit
the documented keys as a shipped roster. RGT-0 now belongs to V1 under the
27 November scope amendment. Ordinary NTP/NTS catalogue work may
proceed independently; this plan retains runtime verification, rotation,
conflict, bootstrap and source-minimum authority.

Resolve the endpoint/DNS bootstrap cycle explicitly. Candidate addresses or a
separately permitted resolution path still need destination admission before
network access. Future DNSSEC/DoQ consumers may use qualified time through their
own contracts; this work neither adopts an updater nor silently relaxes the
DoQ-only upstream policy of the future DNS service.

### 7.2 One aggregate budget

Preserve KHR-0's 16-source active limit and the architecture's resource bounds.
A larger candidate catalogue is not permission for hundreds of active histories.
Account jointly for ordinary acquisition, Roughtime and watchdog work: sockets,
DNS, NTS-KE/native verification jobs, timers, bytes, signature work, retained
evidence, retries and expanded rounds. Do not exempt auxiliary work by moving it
to another task or runtime.

Primary acquisition and stop/cleanup must not be starved by optional checks.
Budget exhaustion yields insufficient evidence; it does not silently lower the
source minimum. Do not implement an unbounded all-pool panic burst or retry until
agreement. Cancellation retains permits until the underlying job actually ends,
as required by CHECK-27. Protocol-mandated sequential work must remain sequential;
parallelizing it merely to reduce latency needs protocol review.

Start with deterministic fixtures and finite per-round/aggregate budgets. Any
later interoperability query is bounded and separately admitted. Public servers
are not stress, fault-injection or adversarial-test targets.

## 8. Roughtime implementation and ecosystem research

The initial observations and §8.1 census retain their 3 November evidence scope.
[Section 8.2](#82-implementation-source-review--27-november-2026) records the
27 November implementation-source disposition. Neither review admits a
dependency or qualifies a live service; recheck the selected source and graph
when TA-W03/TA-W06 starts.

| Candidate | Inspected evidence | Consequence |
| --- | --- | --- |
| Roughenough, `04ca59bf321b46b650574aa9e67900f1a9c216a5` | Workspace version 2.3.0, `Apache-2.0 OR MIT`; RFC v1 support and a separate client library. README lists Unix-like systems. [S6] | Evaluate bounded protocol/validation reuse under §8.2; the full client remains unadmitted. Windows, selected features and the complete dependency/native/licence graph remain unqualified |
| Roughenough validator | `ResponseValidator::new` accepts `Option<PublicKey>`; without a root key it checks response self-consistency rather than the full root-key trust chain. [S6] | NevroTick's production constructor must require the admitted root-key identity. Successful generic validation cannot create authenticated evidence by itself |

The optional root-key API is a documented capability, not a vulnerability claim.
SIDN identifies Tanner's implementation, so operator diversity may still share
implementation failure modes. Neither a permissive manifest nor a clean Rust
build clears the whole product's rights or Windows behavior. Preserve current
Chrony obligations and the separate CHR-0 direction.

Pin exact wire versions, timestamp units, signature contexts and framing in
fixtures. Do not infer compatibility from a project name or adapt a generic
timestamp parser across generations without explicit conversion contracts.
No new cryptographic primitive, standalone clock-setting CLI or production
server dependency is selected here.

### 8.1 Public server inventory — 3 November 2026

This census retains its dated endpoint/operator scope. The later
[4 November public-key inventory](server-catalogue-binary-format.md#52-initial-public-key-evidence-inventory--4-november-2026)
records key bytes for the pinned ecosystem's 13 Ed25519 rows. It is a narrower
documentary check, not a replacement census, an approved roster or new live
availability evidence.

The broader source census found **14 documented candidate hostnames, grouped
into about 10 nominal operators**. This is a lower-bound inventory of published
candidates, not a worldwide total, a live-health result or 14 compatible servers.
No time-server queries were performed.

Tanner Ryan's catalogue at `09ffa30abfb8c9ea22b81858edf393f6c5a7ddef`
(30 October 2026), blob `cd9eb5043fd7ff77845333ffe97b8318303ff94e`, contains
14 records: two Ed25519 entries with integer `version: 1`, eleven with only the
ambiguous `IETF-Roughtime` label, and one experimental ML-DSA-44 mode of the same
Tanner host. That yields 13 hostnames/ordinary Ed25519 keys and nine nominal
operator groups. Adding int08h's maintainer-documented endpoint gives the totals
above. Neither alternate transport/port, address family, anycast site nor that
PQ mode adds an independent operator. [S6, S10]

| Nominal operator/group | Published candidate endpoints | Current documentary evidence; deployment still unverified |
| --- | --- | --- |
| Tanner Ryan | `time.txryan.com:5319` | Explicit RFC 10049, UDP/TCP; `:2002` compatibility endpoint. No uptime/accuracy guarantee. [S8] |
| SIDN Labs / TimeNL | `rough.time.nl:5319` | Explicit RFC 10049, UDP/TCP; experimental. Uses Tanner's server implementation. [S7] |
| int08h | `roughtime.int08h.com:5319` | Maintainer README's RFC-v1 client endpoint; UDP server. A third candidate, with weaker deployment evidence than the two operator service pages. [S6] |
| Cloudflare | `roughtime.cloudflare.com:2003` | UDP anycast, beta; published implementation advertises drafts 08/11. Current RFC-v1 service support is not established. [S9] |
| roughtime.se / STUPI-hosted | `roughtime.se:2002` | Operator advertises draft-19 and direct atomic-clock references. [S12] |
| Netnod | `sth1.roughtime.netnod.se:2002`, `sth2.roughtime.netnod.se:2002` | Two catalogue hosts under one nominal operator; `IETF-Roughtime` alone establishes no exact current wire version. [S10] |
| teax.dev | `time.teax.dev:2002` | Catalogue version unresolved; operator page source says upstream time is Cloudflare NTP over NTS. Do not count it as independent upstream corroboration of Cloudflare. [S10, S15] |
| Sturdy Statistics | `roughtime.sturdystatistics.com:2002` | Operator advertises draft revision 15 / `0x8000000c`, UDP. [S13] |
| Inutile | `fr.ntp.inutile.pro:2002`, `es.ntp.inutile.pro:2002`, `uk.ntp.inutile.pro:2002`, `us.ntp.inutile.pro:2002` | Four catalogue hosts/keys under one nominal operator; exact current wire support unresolved. [S10] |
| Alastyr | `roughtime.alastyr.com:2002` | Operator advertises draft-19 / `0x8000000c`, UDP. [S14] |

For a strict RFC 10049 client, the evidence supports **two explicit operator
advertisements plus a third maintainer-documented candidate**. It does not prove
that the other eleven hostnames are incompatible; their RFC-v1 compatibility is
unestablished. Tanner and SIDN also share an implementation, so operator count
alone overstates diversity of software failure modes.

**Targeted compatibility option:** the pinned Roughenough README documents a
client mode offering RFC-v1 together with draft `0x8000000c`, and a draft-only
mode, using different signature contexts. Assess that existing bounded adapter
option in TA-W03/06 before assuming every older endpoint requires a new parser.
This may expand the usable roster, but still needs exact server interoperability,
unit/context/chain checks and a reviewed multi-version measurement policy.
Draft support is not RFC-v1 service support; no compatibility mode is adopted by
this census. [S6]

Cloudflare's ecosystem record places Chainpoint, Google Sandbox and Mixmin in an
inactive section with observations dated 1 July 2024. Its older `:2002` endpoint
was deprecated. Do not inflate the useful census with these historical entries,
laboratory falsetickers or duplicate protocol modes. The ecosystem maintainers
do not claim a definitive global list. [S9, S11]

**Availability consequence:** the selected RFC measurement needs at least three
operational independently run servers. If only three admitted groups are usable,
one loss can prevent that branch from completing. Catalogue size cannot yield an
outage probability without longitudinal, network-specific observations; DNS,
port filtering, software and upstream failures can be correlated. Prefer
qualified UDP/TCP alternatives before invoking the reserve, but TCP on 5319
does not guarantee passage through a restrictive network. Never silently reduce
the source minimum or add draft parsers merely to improve the count. [S1, S7, S8]

### 8.2 Implementation-source review — 27 November 2026

This source review used NevroTick at
[`3e3536d808789dabb1b6577b069140ca13ad6e31`](https://github.com/DavidOsipov/NevroTick/tree/3e3536d808789dabb1b6577b069140ca13ad6e31).
It refines TA-W02/TA-W03's implementation basis without replacing the historical
baseline or census. No package code, builds, dependency resolution, public
time-server probes or Windows tests were run. The findings establish source fit,
not an exploitable CVE, release qualification or dependency adoption.

#### 8.2.1 Published roughtime 0.2.1 disposition

**Do not adopt `roughtime` 0.2.1 or its verifier/client unchanged.** The inspected
published representation declares 0BSD and VCS revision
`b37ce906f0d679e5bc29d2f6f913f4b94747112f`; its registry publication is
24 August 2026. The working docs.rs source route displayed 0.2.1 throughout;
independent archive/checksum and VCS parity were not established. Access to its
declared upstream repository returned 404, leaving maintenance continuity
unresolved rather than proving abandonment. [S17]

| Boundary | Source finding and disposition |
| --- | --- |
| Wire profile | Unframed 1024-byte request with a 64-byte nonce and padding, without `VER` or `TYPE`; verifier uses microseconds, legacy `RoughTime` contexts including delegation `--`, and a nonce-derived Merkle leaf with 32-byte truncated SHA-512 hashes. RFC 10049 uses ROUGHTIM framing, a 32-byte nonce, its version/type schema, seconds, final contexts and the full framed request in the leaf. This requires a coherent profile replacement, not a nonce-length patch. Compatibility with a particular legacy service was not proved. [S1, S17] |
| Crypto graph | `aws-lc-rs` is mandatory; disabling default DNSCrypt does not replace it. `ed25519-dalek` is only a test dependency. The package's 0BSD grant does not clear the existing AWS-LC/native graph hold in [architecture §18.7.1](../windows-time-architecture.md#1871-license-gate-and-finite-provider-choice). [S17] |
| Evidence and aggregation | The client accepts one success, returns a median with spread as a warning, and loses per-source signed evidence and monotonic exchange bounds. Its even-count midpoint averaging with the maximum input radius does not preserve the contributing intervals. It supplies no admitted operator-independence policy. [S17] |
| Lifecycle and bounds | One task per supplied entry, reused retry nonce, no received-endpoint check, and plain join handles whose drop detaches tasks require separate aggregate-work, freshness and cancellation ownership. A fixed receive buffer does not bound every public parser/verifier entry point. These observations are source-review limits, not reproduced attacks. [S17, S23] |

The source floor is a fixed lower date, not persisted authenticated freshness.
Neither that floor nor synthetic/loopback fixtures establishes current-RFC
interoperability. Keep this crate as comparison material; NevroTick must retain
the evidence the generic client discards. [S17]

#### 8.2.2 Recommended implementation basis

**Use RFC 10049 as authority, selected Roughenough protocol/validation source as
the primary Rust reuse candidate, separately admitted cryptography, and
NevroTick Engine orchestration.** This recommendation selects no Cargo package,
feature graph, copied source or production root list. [S1, S6, S18]

The pinned Roughenough commit remained upstream HEAD on this review date and
declares workspace 2.3.0. Published client/protocol versions remain **2.2.0**,
with registry publication on **12 October 2026**; those are distinct candidates.
The protocol crate's normal dependencies are `thiserror` and `pastey`. Client,
common and merkle instead require AWS-LC, so disabling client defaults cannot
clear the graph hold. Reporting and server test fixtures are optional: do not
attribute the complete server/cloud graph to a client-only selection. The MIT
option applies to Roughenough's own code, not automatically to its dependencies.
[S18, S19]

The client library forbids unsafe code and uses standard UDP APIs; Unix
`clock_settime` is confined to the CLI. A Windows library route is therefore
plausible from source, but upstream's Unix-oriented documentation and Ubuntu CI
do not qualify it. Use no standalone clock-setting CLI. The supplied transport
is UDP-only; NevroTick owns bounded UDP/TCP handling, monotonic send/receive
capture, total RTT/deadlines, cancellation and actual completion. [S18]

The optional-root validator remains a diagnostic capability, not a vulnerability
claim. Production construction must require an admitted root-key identity and
bind the exact request/response bytes. Preserve offered-version, delegation,
Merkle and signature checks plus the separate `VERS` membership check. The
Engine policy must enforce independent operator groups, the complete RFC §8.2
chained measurement with its repeated server order, causal consistency and
interval admission; the generic sequence API does not establish those obligations
merely by returning measurements. Section 8.4.2 now fixes the documentary
three-traversal schedule; TA-W02 still owns its checked representation,
resource limits and enforcing consumers.
[S6, S18]

`ed25519-dalek` **3.0.0** is a possible primitive backend, not an
admitted dependency. Its BSD-3-Clause package and **6 July 2026** registry
publication support further review; exact archive/source parity, features,
complete graph/licences/advisories, verification semantics and Windows behavior
remain open. The current CNG integration supplies no admitted Ed25519 verifier;
that is a finding about the checked-in provider, not a claim that every Windows
crypto API lacks Ed25519. Do not implement a replacement primitive locally.
[S20, S22]

The direct published versions above exceed
[OD-19's 14-day minimum](../nevrotick-owner-decisions.md#23-od-19--14-day-registry-dependency-cooldown)
on the review date. Every newly selected transitive, build and proc-macro version
still needs the ordinary whole-delta age and source review; a git revision or imported lock
is no substitute. The strongest counterargument to narrow reuse is maintenance
and semantic drift from a partial fork. Keep the selection small, preserve
provenance and upstream changes, and qualify the adapted verifier independently.
Full-client reuse can be reconsidered only after its dependent gates are met.

#### 8.2.3 Fixture provenance and remaining qualification

**RFC Appendix B is not an unquestioned positive strict-v1 fixture.** Technical
erratum **9238**, reported 27 October, concerns example signatures retaining
draft contexts. The RFC Editor still listed it as **Reported** on 27 November.
An independent offline check found that both signatures in each original
exchange fail the final RFC contexts. Both signatures in each proposed exchange
verify with the final contexts, as do the request commitments and both nonce
links. The third signed interval ends 86,394 seconds before either of the first
two begins. The [TA-W02/03 fixture checkpoint](../../tasks/time-assurance-integration.md#321-ta-w06-select-one-retry-ready-independent-roughtime-round)
uses the original exchanges for wrong-context rejection and the proposal for
authenticated disagreement. Independent signed loopback peers provide healthy
agreement. Retain the final RFC contexts. [S21]

TA-W02/TA-W03 must freeze framing, units, signature contexts, full-request Merkle
binding and bounded decoding before TA-W06 interoperability. Include unknown
tags, malformed lengths, version/context confusion, missing/wrong roots, delayed
or replayed responses, incomplete chains, signed contradictions and healthy
controls. Evidence must survive through the actual NTS date-basis consumer;
neither a median nor successful parsing is authenticated interval admission.
The [shared task](../../tasks/time-assurance-integration.md) owns finite portable,
controlled-peer and native exits.

All existing routing and limits remain: V1 Roughtime bootstrap, post-V1 reserve,
independently usable strict/cached NTS priority, the explicitly enabled helper
policy, leap/era policy, one broker clock writer, OPEN-8, CHECK-26/27 and the
scoped native/CI execution holds. This research neither advances the current
Core queue nor admits network experiments, resets budgets or enables clock writes.

### 8.3 RFC audit disposition — 27 November 2026

The client-contract audit compared revision 1.8 at
[`2583f8b80c106bad410466bafd5cf4416ca60eab`](https://github.com/DavidOsipov/NevroTick/tree/2583f8b80c106bad410466bafd5cf4416ca60eab)
with the supplied RFC 10049 text (SHA-256
`4932fb066c9681860b81aeacbe1a263729339e553c14056243ec721feae14fc4`).
Three independent specialists examined wire/cryptography, measurement/math and
integration; a fresh-context judge reconciled the findings against the sources.
The result supported the architecture and initiation of TA-W02, not completion
of that engineering freeze or correctness of a future implementation. [S1]

Revision 1.9 records the RFC semantics and independent expected results below.
It closes the documentary retry mapping **RFC-W01** (also reported as RFC-I01)
and refines existing DATA-18 proof/reporting ownership under **RFC-M01** (also
RFC-I02). RFC-W02–W06 and RFC-M02–M04 elaborate already pending contract work;
they are not eight observed runtime bugs. The existing catalogue already states
the SRV hash and v1 time widths, and DATA-18 already owns retained conflict
evidence. Those owners are refined rather than replaced.

TA-W02 remains open for checked types/private construction, numerical and resource
constants, source-fault/aggregation policy, complete lifetime/restart rules and
independent fixture provenance. Each dependent slice must freeze its applicable
contract before implementation. Crypto graph admission, controlled interoperability,
admitted server/key availability, OPEN-8 and RGT-C01 remain separate unfinished
work; unavailable later prerequisites block only dependent actions. The
[existing task](../../tasks/time-assurance-integration.md) carries the finding
dispositions, review and check results. No new dependency, runtime, automatic
report sender, public-peer probe or Windows experiment follows from this revision.

### 8.4 RFC 10049 client contract and acceptance mapping — 27 November 2026

This is the shared documentary baseline for TA-W02/03/04/06/08. RFC definitions
and uppercase MUST/SHOULD requirements retain their strength; the explicitly
identified NevroTick choices below are product policy. RFC 10049 is Experimental.
A conforming signed response, a complete causally consistent measurement and an
interval admitted for NTS are three different results. The
[task's acceptance cases](../../tasks/time-assurance-integration.md#4-independent-acceptance-cases)
must observe the real parser, scheduler and evidence consumers with independent
healthy and rejected controls; this table records expectations, not executed
tests. [S1, §§4–8]

#### 8.4.1 Packet, signature and Merkle contract

| Boundary / audit identity | RFC rule and selected profile | Independent accepted/refused result and owner |
| --- | --- | --- |
| Map representation — RFC-W02; §§4.1–4.2 | Integers are little-endian. Tags contain 1–4 uppercase ASCII letters followed by zero padding to four bytes and sort by numeric uint32 value. Require `N >= 1`, checked `8*N` header size, `N-1` explicit offsets plus implicit zero, nondecreasing four-byte-aligned offsets within the containing values section, and sorted unique tags at every defined nested map. Equal offsets and zero-length values are allowed. | Accept the smallest well-formed map and an allowed empty value; reject zero/overflowing counts, truncated headers, descending/unaligned/out-of-range offsets and duplicate/unsorted tags before allocation or expensive work. `VER` is `0x00524556`, `NONC` is `0x434e4f4e`; lexical sorting is not the oracle. TA-W02/03; TA-C06/17/19. |
| Unknown tags — RFC-W02; §7 | Accept and ignore well-formed undefined tags semantically, including in SREP; retain their original bytes inside signed values. The offset-alignment rule is not a general requirement that every final value or message length be divisible by four. Apply finite packet/tag/depth/work caps before slicing, allocating or verifying. | A correctly signed unknown SREP field succeeds; changing its bytes without resigning fails. Malformed framing or missing mandatory fields still fails. Do not reject all extensions, parse an opaque field recursively, or silently discard its signed bytes. TA-W02/03; TA-C06/17/19. |
| Framing and transport — RFC-W03; §§5, 5.1 | Packet = eight ASCII bytes `ROUGHTIM`, uint32 little-endian **message** length, then that exact message. UDP carries the whole packet in one datagram; TCP uses bounded stream framing across split/coalesced reads. Version 1 uses the same framing on both. Qualified TCP should be attempted after unanswered UDP when advertised and within the aggregate budget. | Wrong magic, truncated/oversized declaration, incomplete datagram or unexplained UDP trailing bytes fails; the next framed TCP packet is not trailing garbage. Bound actual retained bytes and datagram truncation. No TCP pipelining is required for the selected serial measurement. Close an idle completed connection and handle stream format/synchronization/timeouts with bounded cleanup. TA-W02/03/06; TA-C06/14/17/19. |
| Generated request — RFC-W03; §§5.1–5.1.5 | `VER`: 1–32 compatible ascending, nonrepeated uint32 versions; the selected initial profile offers only `1`. `NONC`: exactly 32 random-looking bytes, generated under §8.4.2. `TYPE`: uint32 zero. NevroTick emits recommended `SRV = first32(SHA-512(0xff \|\| admitted_root_key32))`. `ZZZZ`, when used, contains only zero bytes. Default UDP message size is at least 1024 bytes, yielding at least 1036 framed bytes. | Check emitted bytes against independent vectors, not the production serializer. Reject invalid generated shapes. SRV identifies the expected root and never replaces signature verification. A documented smaller-message path-MTU exception is an RFC SHOULD disposition with possible server refusal, not an automatically malformed packet; none is silently enabled by timeout. 1024 is not a universal receive-buffer maximum. TA-W02/03/06; TA-C06/17/19. |
| Response schema — RFC-W03; §§5.2–5.2.7 | Root contains `SIG/NONC/TYPE/PATH/SREP/CERT/INDX`. SREP contains `VER/RADI/MIDP/VERS/ROOT`; CERT contains `SIG/DELE`; DELE contains `PUBK/MINT/MAXT`. `TYPE` is uint32 one and NONC equals the actual request nonce. SREP `VER` is one uint32 matching the packet profile. `VERS` is ascending, at most 32 uint32 values, and contains the selected VER. | Each missing/duplicate mandatory tag or wrong width fails. Response VER is in SREP; do not require a second top-level VER. NevroTick additionally requires offered/supported version membership; RFC's offered-version language is SHOULD, not an unconditional client MUST. Request VER has an explicit no-duplicate rule; do not invent identical normative wording for VERS. No unauthenticated error packet can change trust or downgrade policy. TA-W02/03; TA-C06/17/19. |
| Signatures — RFC-W04; §§5.2.1, 5.2.6, 5.4 | Both 64-byte Ed25519 signatures must verify: configured admitted 32-byte long-term root over DELE, then delegated 32-byte PUBK over SREP. Use plain Ed25519 on the exact prefix-plus-original-value concatenations below, including the terminal NUL. Do not reserialize, omit extensions, substitute Ed25519ctx/ph or use legacy `RoughTime`/`--` prefixes. | Independent final-v1 positive vector; separate bad-root, bad-delegated-key, missing-NUL, wrong-case/context and each-signature negative. Altering an original signed byte fails; outer NONC/TYPE and proof metadata still need their own checks. Appendix B provenance remains subject to §8.2.3. TA-W02/03; TA-C06/19. |
| Request commitment — RFC-W05; §§5.3–5.3.1 | `H(x) = first32(SHA-512(x))`, not SHA-512/256. Leaf = `H(0x00 \|\| original_complete_framed_request)`; parent = `H(0x01 \|\| left32 \|\| right32)`. Include the header, length, all tags, unknown fields and padding exactly as transmitted. PATH has 0–32 hashes of 32 bytes; ROOT is 32 bytes; INDX is uint32. Consume index bits least-significant first and reject any nonzero unused bits. | Empty PATH with INDX=0 and ROOT=leaf succeeds; the same packet with INDX=1 fails. Exercise both child orientations, malformed/33-hash paths and depth 32 without shifting a uint32 by 32. Changed framing/padding with the same nonce fails. A depth-32 controlled response needs a sufficiently large request to respect server amplification limits. TA-W02/03; TA-C06/17/19. |
| Time and delegation — RFC-W06; §§4.1.4, 5.2.5–5.2.6, 5.4 | MIDP/MINT/MAXT are uint64 Unix seconds; RADI is nonzero uint32 seconds. Validate `MINT <= MIDP <= MAXT` inclusively, independently of the unreliable host date. The signed processing interval is open `(MIDP-RADI, MIDP+RADI)`; a documented conservative closed enclosure may support checked consumers. Use wider checked arithmetic for endpoints. | `MINT=MIDP=MAXT` with RADI>0 passes that delegation check. RADI=1/2 healthy controls remain possible; ≥3 is a server SHOULD when leap information is absent, not a universal client threshold. Reject zero radius, reversed/violated delegation, wraparound or unsupported conversion. Whole-radius containment inside the delegation period would be a separate stronger product rule, not RFC validity. TA-W02/03/04; TA-C06/07/09. |

```text
delegation_message = b"Roughtime v1 delegation signature\x00" || raw_DELE_value
response_message   = b"Roughtime v1 response signature\x00"   || raw_SREP_value
```

RFC wire range, NevroTick's supported calendar, leap/era interpretation and
Windows-verifier range remain separate. A wire-valid value can be refused by a
documented consumer limit without being called an invalid signature. Port 5319
is registered for UDP/TCP; an explicitly admitted alternate port is not itself
a wire-version violation. Server-list JSON is optional; the binary catalogue's
existing root/profile and trust-update owners remain controlling. Server-only
key-generation, amplification and NTP-serving rules apply to controlled fixtures
where relevant, not a new production server deliverable. [S1, §§8.3, 9, 11]

#### 8.4.2 Acquisition retries and the complete measurement

**Outer recovery scheduling, 29 November 2026:** §6.1 reuses the GUI-configured
effective synchronization period between recovery rounds. It does not replace
the following per-peer acquisition floor/reset rules, sequential measurement
schedule, in-round wait/deadline or finite work budgets. Changing that period,
Retry now, postponement/resumption, restart or network return cannot reset them.

**RFC-W01 — retry behavior.** RFC §5 requires exponential backoff for UDP
requests and TCP connection establishment and prohibits resetting the retry
interval before a properly signed response. NevroTick selects the recommended
profile: after `n >= 1` failures, wait at least
`min(1.5^(n-1), 86400)` seconds before retrying (initial 1 second, cap 24 hours).
Use checked/saturating delay computation, qualified monotonic deadlines and
only nonnegative additional jitter; no early retry due to rounding or jitter.
The per-round deadline may terminate work before the next eligible attempt;
it never shortens this wait. The exact recommended constants are selected
product values, while exponential growth and authenticated reset are RFC MUSTs.

The Engine owns a bounded retry record for the admitted logical peer/root
binding, shared by its endpoint aliases and UDP/TCP attempts. A round, route,
transport or policy-generation change cannot manufacture a fresh retry budget.
NevroTick's stronger reset event is a fully validated, request-correlated,
current-generation response from that admitted root; a TCP connect, some bytes,
malformed packet, invalid signature, stale response or discarded chain does not
reset it. Updating interval state after a valid peer response does not clear an
existing signed conflict. TA-W02 freezes storage/restart and binding-retirement
details before the network slice; missing state cannot silently become an
authenticated-success event. TA-W06/08 observe actual sends/connects and job
completion under TA-C14/19, including waits 1, 1.5, 2.25 and 3.375 seconds,
invalid-traffic nonreset and progress of independent healthy work.

**RFC-M02 — selected v1 sequence.** Randomly select `N >= 3` admitted operational
servers from separately operated groups, within the existing active-source and
aggregate-work limits. Let their chosen order be `S`. Query serially in the
fixed order **`S || S || S`**, three total traversals and `3*N` accepted responses.
This is the conservative literal interpretation of RFC §8.2's initial sequence
followed by two repetitions. The source wording also admits an informal
two-total-traversal reading; no author-confirmed clarification is claimed.
The explicit three-traversal profile avoids silently inheriting a library's
default. A future count change requires a documented interpretation and updated
independent sequence expectations; it is not a retry-time availability fallback.

The first NONC is a fresh random 32-byte value. Every subsequent query, including
the first query of a repeated traversal, uses:

```text
NONC_i = first32(SHA-512(original_framed_response_(i-1) || rand_i))
```

Every `rand_i` is a different random 32-byte value from the admitted OS randomness
owner. Retain the original framed response and linking value. RNG failure refuses
the affected measurement; no counter, timestamp or weak fallback creates a nonce.
Do not parallelize the chain, reshuffle between traversals, splice completed
fragments or count aliases, keys, transports or repeat visits as new operators.
Every accepted response must satisfy §8.4.1, request correlation, current
generations, the configured maximum RTT and the total measurement budget.

Within one outstanding chain position, a retransmission retains the exact request
bytes and original first-send time; it neither advances the chain nor refreshes
age. Only its first admitted reply advances the sequence. Invalid/duplicate/late
traffic cannot fill another position. An expired position or cancelled/invalidated
round yields incomplete evidence, not a successful shorter measurement. Any new
round starts a new first nonce and complete selection/schedule within the same
aggregate and retry-state limits; preserve prior conflict and evidence. This is
the selected bounded retry/partial-round policy, not an extra RFC wire field.
TA-W02/06/08 freeze concrete caps and transition types; TA-C01/06/08/17/19 retain
complete-order, chain-boundary, RNG-failure, replay and incomplete-round controls.

#### 8.4.3 Causal consistency and current-time intervals

**RFC-M03 — exact proof predicate.** For every earlier/later accepted response
pair `i < j`, apply RFC §8.2 to the original signed values using checked wider
endpoint arithmetic:

```text
MIDP_i - RADI_i <= MIDP_j + RADI_j
```

All pairs are required; a prefix maximum of earlier lower bounds is an equivalent
bounded implementation, not a requirement for quadratic allocation. Equality
passes. Neither adjacent-only comparisons, increasing centers nor common raw
interval overlap implements this test. Keep these raw bounds separate from
delay-enlarged/evaluation-time intervals; enlarging a later bound first can hide
a signed causal contradiction. A failed pair proves at least one signed time is
wrong when the chain and signatures validate, not which operator was at fault.

Independent controls for TA-W02/04 and TA-C06/07/13/21:

| Ordered `(MIDP,RADI)` input | Expected result |
| --- | --- |
| `(20,1), (15,10), (10,1)` | Adjacent comparisons pass, but the first/third pair fails (`19 > 11`); preserve the signed contradiction. |
| `(11,1), (9,1)` | The specified equality boundary passes (`10 <= 10`); do not substitute a strict comparison. |
| `(100,1), (110,1)` | Disjoint chronological intervals can pass; overlap is not the causal predicate. |

**RFC-M04 — processing, receipt and evaluation frames.** A signed interval
describes the server's processing instant. Capture original monotonic send
`m_s`, receipt `m_r` and evaluation `m_e`, along with capture/conversion error,
clock/boot/mapping generations, scale segment, RTT and absolute lifetime. A
signature or unpredictable nonce does not remove asymmetric network delay.
Unknown suspend/restore continuity or changed generations requires refusal or a
separately justified transformation; late crypto completion never renews age.

The consumer must have an independently justified conservative enclosure. For
example, given a truthful signed interval with `L = MIDP-RADI`, `U = MIDP+RADI`,
`m_e >= m_r >= m_s`, a compatible UTC scale segment, and the explicit rate model
`1-phi <= dm/dUTC <= 1+phi` with `0 <= phi < 1`, a sufficient enclosure before
capture error and outward rounding is:

```text
[ L + (m_e-m_r)/(1+phi), U + (m_e-m_s)/(1-phi) ]
```

At receipt this retains `[L, U + RTT/(1-phi)]`. Enlarge for qualified timestamp
and conversion errors, and round lower bounds down and upper bounds up. This is
a conditional derivation, not an RFC-mandated estimator or a selected production
drift constant. TA-W02/04 must instantiate an equivalent or more conservative
model and its supported dates/rates/errors before the dependent consumer. Retain
the source-fault and aggregation assumptions: several consistent signatures do
not independently prove UTC, and median-plus-maximum-radius is not a generally
valid enclosure of the contributing intervals.

The controlled consumer currently intersects all visits within each declared
group and then all three group intervals, preserving exact positive-width open
geometry before outward conversion. This does not implement fault-tolerant
aggregation. TA-W02/04 must instantiate and qualify architecture §7.2.2's
conservative feasible-time contract before a dependent production date consumer
relies on such tolerance. Bind the full original cohort, justified fault budget,
all hypotheses and receiving predicate. Never widen/round projected intervals
to erase a raw signed causal contradiction; its retained restriction has the
separate §6.3/architecture §8.6 resolution owner.

RFC §6's aged-interval notation must not freeze the measurement center while
only widening it. With `t0=1000`, `delta=0`, `sigma=1`, `phi=0` and 60 elapsed
seconds, the enclosure must advance from `(999,1001)` to `(1059,1061)`. Interpret
`t` as the advancing evaluation reading or explicitly advance the original center;
this is a documented interpretation hazard, not a verified erratum. If elapsed
`d` is measured by the rate-bounded monotonic clock, its UTC duration lies between
`d/(1+phi)` and `d/(1-phi)`; a `d +/- d*phi` approximation needs its own conservative
justification. RFC delta is client-minus-reference; NevroTick's positive offset
means the client is behind, so the signs differ. TA-C04/05/07/09/14/22 exercise
zero-drift advancement, asymmetric delay, stale frames, outward rounding and
profile-specific certificate-boundary handling at the actual NTS consumer:
§9.6's ordinary strict PKI with retained residual uncertainty, or §9.2's stronger
whole-interval predicate only when that isolated profile is separately selected.

#### 8.4.4 Reconstructible conflict evidence and reporting

**RFC-M01.** DATA-18 remains the bounded evidence owner. For an RFC §8.4.1 proof,
retain responses in their original chain order and these exact fields:

| Report field | Required content |
| --- | --- |
| `publicKey` | Expected admitted long-term Ed25519 root for that response. |
| `request` | Exact transmitted packet, including `ROUGHTIM`, length, all fields and padding. |
| `response` | Exact received packet, including its complete framing and unknown fields. |
| `rand` | The 32-byte linking random value for every entry after the first; it may be omitted for the first entry. |

The export format is an object with ordered `responses`; each field is a
base64-encoded string. A later independent verifier must reconstruct the nonce
links, request commitments, both signatures, delegation and causal contradiction
from those bytes. Reencoded maps, retained signatures alone or receive-order logs
cannot substitute. Preserve the chain needed between conflicting entries, not
just the endpoints. Missing/altered linking values or packets yields an explicit
incomplete/invalid-proof result; bounded-storage exhaustion never fabricates a
complete proof or silently clears conflict. TA-W02/04/08 and DATA-18 freeze
concrete caps, custody and mandatory-state persistence/clearance under OPEN-DATA-05;
this does not select indefinite raw-packet retention or a new quarantine store.

RFC §§8.1–8.2 recommend a reporting means and, where technically possible,
generation of proof, user alert and another measurement. NevroTick's selected
disposition is bounded local proof generation, a truthful user alert, a bounded
new measurement under §8.4.2, and user-controlled export from the dedicated
evidence owner. A later successful measurement does not itself clear retained
conflict. Ordinary logs contain only approved summaries/identifiers; packet proof
material uses its separate bounded custody/export path.

RFC §8.4.2's recommendation to send is conditional on an associated reporting
endpoint and technical feasibility. The existing no-default-upload privacy policy
is an explicit disposition of that SHOULD, not a claim that the RFC prohibits
sending. No automatic report sender is selected. If one is later adopted, bind
the recipient to the admitted list/policy and user authorization, use HTTPS POST
with `application/roughtime-malfeasance+json`, and require exponential reporting
backoff with finite work/disclosure budgets (RFC recommended initial 10 seconds,
factor 1.5, cap 24 hours). A conditional sender gate does not block pure protocol
or interval implementation.

Invalid signatures and other protocol errors **must never** produce malfeasance
submissions. Grease, timeout, a product-policy refusal or NTS/Roughtime disagreement
is not by itself the RFC's signed causal proof. TA-C06/13/19/21 require an
independently reconstructed contradictory transcript beside a consistent healthy
chain and missing-`rand`/altered-packet/invalid-signature controls; report generation
or export cannot designate a particular server as the liar without further evidence.

## 9. Windows gate and explicit decision alternatives

Microsoft documents that a supplied `CertGetCertificateChain` validation time
does not move all trust/revocation checks; a CRL itself must be valid at current
system time. [S5] Therefore a correct Roughtime result does not close OPEN-8 or
qualify the current platform-verifier candidate.

The selected RGT-0 route in §9.6 first qualifies a Roughtime-derived broker
correction, then performs ordinary strict NTS against restored Windows time.
The earlier isolated candidate is retained in §§9.1–9.5 as a separately chosen
alternative. TA-W07 must exercise the selected full path under the actual service
identity, trust stores, revocation/offline/retrieval policy and supported range.
A real Windows
experiment needs its admitted disposable environment, independent observer,
bounded effects and restoration; a cross-build is insufficient.

Resolve the applicable V1 verifier/key choices before their dependent RGT work;
reserve choices remain post-V1. These alternatives are not automatic fallback:

| Open choice | Evidence needed before dependent implementation |
| --- | --- |
| Windows-aware isolated verifier versus a separately specified bootstrap trust path | Retained alternative for an explicitly selected deployment/profile, not a universal V1 gate. Requires actual chain/revocation, enterprise trust, cancellation and supported-date evidence; no hidden weakening after failure |
| Brokered coarse correction from Roughtime | Selected by OD-02 §4.7 and §9.6 below. Source/fault/error and effect admission, ordinary strict Windows PKI and running-application qualification remain; the current controlled implementation is not authorized to write clocks |
| Exact automatic-reserve envelope and conflict clearance | Bounded causes, deadlines, provisional-date limits, downgrade/expired-key threat cases and truthful assurance when stronger anchors are absent; the owner has selected the future priority, not those constants |
| Any later continuous observer or correction-inhibiting watchdog | Separately selected purpose, fault/availability model and qualified behavior; not part of the selected reserve-only role |
| Reserve population and Pool deployment | Admitted operator/clock diversity, initial roster, vendor zone, exact sampler and cold-start/era evidence; ordinary NTS-only tracking remains intact |
| Catalogue roots, key update/rollback policy and exceptional quorum | Concrete operators, compromised-key cases, semantic-floor conflicts and approved recovery remedies |

The owner-selected coarse correction stands on its own evidence even if NTS is
unavailable. It is not a temporary transaction: reversing a clock step cannot
undo every action another application performed while that date was visible.

### 9.1 Current baseline and scope — 29 November 2026

**Retained revision 1.13 source baseline and isolated-profile alternative.**
Complete Windows recovery remains unqualified. The optional isolated route is
Roughtime interval → isolated TLS → fresh protected NTS → fresh candidate-time
validation → broker. It is superseded as the default V1 route by §9.6's accepted
coarse correction first. Ordinary strict or policy-eligible cached NTS retains
precedence. Source findings below select no root set, revocation exception,
production date range or provider graph.

The actual workspace uses an owned laboratory derivative of
`rustls-platform-verifier` 0.7.1: separate chain/revocation cache-only controls,
chain-excluding-root revocation, zero SSL-policy ignore flags, unknown-revocation
refusal and checked FILETIME conversion. Its normal-date input range ends at
2100-01-01; its defensive 2,000-ms retrieval parameter is not a native-job
deadline. The null/default chain engine still uses current-user context. These
facts differ from the retained upstream soft-failure/overflow findings in
architecture §18.7.2. Neither description establishes a shipping profile. [S29]

The Engine currently uses local wall time; fixture-supplied time is test-only.
Its full-handshake provenance lacks the production complete interval,
accepted-chain evidence and trust-policy generation. Controlled Roughtime
`ControlledDate` explicitly grants no certificate-time or clock-effect authority.
Historical ordinary Windows KE/protected-UDP successes retain their synthetic
trust, host and eligibility scope; they do not qualify wrong-date recovery. [S29]

Keep four coordinates separate: initial Windows date/error; supported true-date
and era hypotheses; checked verifier representation; later broker target and
allowance. The laboratory 1970–2100 range selects no product envelope. True 2026
with Windows in 1926 or 2126 differs from authenticating a true date in those
years. Out-of-range local input must refuse without panic, wrap or clamping; that
refusal neither grants nor suppresses a separately admitted bootstrap route.
Both century-error directions remain qualification cases, not automatic-step limits.

### 9.2 Complete-interval verification at the actual connection

For a separately selected isolated profile, TA-W02/04/07 and R-05 freeze the
following whole-interval receiving contract. The direct profile in §9.6 retains
complete source/effect uncertainty but uses ordinary strict PKI; this stronger
native predicate is not a universal V1 prerequisite:

| Evidence / owner | Required binding and receiving condition |
| --- | --- |
| Complete feasible time set — Core/evidence policy | Preserve every admitted component or conservative hull under architecture §7.2.2, original sources/fault assumptions, scale/era, endpoint rules, reference instant, expiry and qualified elapsed-time mapping. Advance/widen to use. A certificate cannot clip the set or select a preferred date. |
| Verification profile — R-05/platform | Exact source/features, OS/build, service principal/profile loading, chain engine/effective stores, root/enterprise/distrust rules, revocation scope, offline/retrieval policy and current generation. A null engine is not automatically a machine or current-service engine. |
| Actual accepted path — Windows adapter/TLS owner | Bind the leaf and selected issuer path, intended name/usage, algorithm/signature/constraint checks and chain/policy outcomes to the actual connection. Chain construction or API `TRUE` alone is not SSL-policy acceptance. |
| Complete time predicate — adapter/receiver | For the first candidate, require one actual accepted path whose leaf/intermediate validity covers the complete set. Apply root/CTL/distrust policy separately: a trust anchor is not necessarily a path certificate. Required revocation/currentness and signer authorization also hold across the set. |
| Revocation support — adapter/R-05 | Bind actual signed status evidence, issuer/coverage, base/delta CRLs or OCSP signer chain and time/currentness basis, or an independently qualified equivalent provider contract. Download recency, a signature or a freshness-age field alone is insufficient. Unsupported provenance/time basis remains unavailable. |
| Full handshake and observations — NTS owner | Carry interval/profile/path evidence through the completed TLS 1.3 handshake, KE identity/ALPN/exporter association and fresh protected receipts. A different connection, point probe or matching DNS name cannot substitute. Preserve original authentication age, monotonic bracket, deadlines and bootstrap ancestry. |
| Final revalidation and effect — NTS/Core/broker | Fresh isolated full validation at the authenticated candidate must satisfy current complete-interval and policy guards. Legitimate renewed certificates/alternate paths may differ between handshakes if each has its own valid proof and original observations retain their basis. Independently recheck mapping, agreement, ownership and spent authority before effects. |

**Endpoint calls are not the full verifier contract.** For a set `[0,10]`, the
lower call may select path A valid on `[0,4]`, and the upper call path B valid on
`[6,10]`. Both succeed while time `5` has no valid path. The first candidate
requires its actual bound path to cover the set. A more permissive partitioned
proof needs a separately qualified contract. Endpoint inequalities can suffice
for fixed certificate-validity fields, not arbitrary Windows chain/cache/status
behavior. One path covering `[0,10]` is the useful neighbor. This counterexample
is project reasoning, not an RFC algorithm or native result. [S28]

Bootstrap sessions remain isolated with resumption disabled initially. Changes
in evidence, policy or trust require reconciliation/revalidation. Cancellation
withdraws publication authority; actual native work retains inputs, handles and
resource charges through retirement. Ordinary association reuse keeps R-05's
separate age/current-trust policy; certificate expiry alone is not association expiry.

### 9.3 Windows API feasibility lead and limits

For a separately selected isolated profile, the feasibility lead is a narrow
Windows-aware adapter at the existing TLS/provider boundary. It remains a
research candidate; §9.6's direct route removes the gross host/candidate-time
mismatch instead. Retain CNG-first/Schannel-second graph policy and all ordinary
Windows PKI admission gates.

| Mechanism | Established fact / remaining limit |
| --- | --- |
| `CertGetCertificateChain(pTime)` | Supplies certificate-validation time, but does not move every root/CTL/revocation decision. Root trust uses current store state; the CRL itself must satisfy the documented current-time behavior. Chain and revocation cache-only flags have separate scope. [S5] |
| `CertVerifyCertificateChainPolicy` | The API and its policy status must succeed. It does not itself perform revocation checking; intended server identity/usage and required checks remain mandatory. [S27] |
| `CertVerifyRevocation` / `CERT_REVOCATION_PARA` | `pftTimeToUse` requests revocation time; `pftCurrentTime` supplies freshness-check time. A handler unable to determine status at the requested time may use current/time-independent evaluation. Parameter presence establishes no complete alternate-clock guarantee. [S25, S26] |
| Status and CRL output | Error/index/reason and optional freshness age do not identify every clock/object used. Per-context base/delta CRL information is a concrete provenance lead; the inspected contract supplies no universal accepted-OCSP receipt. Unsupported object families remain explicit. [S25, S26] |

Do not suppress integrated Windows errors and repair them with an optional
second check. A split chain/revocation composition requires a mandatory,
independently reviewed equivalent acceptance contract at the actual TLS consumer.
First establish which evidence the adapter can expose and enforce; a Boolean
result or an assumed clock cannot close that question.

Preserve root/enterprise/distrust behavior and its currentness limits. A private
chain-engine namespace is not clock virtualization; exclusive roots change the
trust route. Direct/delegated fetches, allowed protocols/destinations/redirects
and actual native-job lifetime retain OPEN-8's restrictions. This plan grants no
online retrieval or global root-updater change.

### 9.4 Supported and refused recovery matrix

**Retained isolated-profile qualification outcomes, not current support claims
or the selected direct route's acceptance matrix.** Useful neighbors and
refusals both matter. [TA §4.6](../../tasks/time-assurance-integration.md#46-windows-wrong-date-profile--29-november-2026)
keeps these cases; §9.6 and TA §4.7 govern direct coarse recovery. Shared identity,
source, state and native-lifecycle controls remain applicable to both routes.

| Case | Required result / recovery direction |
| --- | --- |
| Healthy ordinary strict NTS or policy-eligible cached association | Use its own age/current-trust guards; no new Roughtime prerequisite. |
| Wrong host date in either direction; complete independent true-date set and required trust/status evidence | Demonstrate isolated validation, protected NTS agreement and fresh revalidation without an initial clock write. The broker separately admits or refuses the later proposal. |
| Fixed wrong host date; object valid across candidate set but invalid at host time | Demonstrate a useful candidate pass under all other gates or declare this case unsupported. Windows refusal is a limitation, not successful recovery qualification. |
| Object valid at host time but stale/not-yet-valid or revoked for a required part of the candidate set | Refuse. Pair with the preceding row to distinguish hidden host-time fallback, including applicable object families, host-before/host-after and identified warm/cold caches. |
| Midpoint-only validity, intermediate expiry, separated hypotheses or endpoint paths with an uncovered middle | Refuse favorable-point acceptance. Obtain independent new date evidence or a separately qualified path; never narrow time using certificate convenience. |
| Wrong name, bad signature/usage/algorithm, untrusted/distrusted root or revoked leaf/intermediate | Preserve rejection; try only other already admitted authorities within budget. No date search, extra-root import or fallback trust change to force acceptance. |
| Missing/stale status, prohibited retrieval, unsupported provenance/time basis or unavailable native work | Retain unavailable/unsupported status. Obtain required evidence through an admitted route and retry within current cadence/budgets, or show the unresolved requirement. Laboratory refusal selects no universal production offline policy. |
| Actual service stores differ from interactive fixture; trust/policy changes during work | Qualify actual context and invalidate stale results. An interactive-user pass or old store view cannot qualify the new context. |
| Incomplete, stale, broad, ambiguous or conflicted Roughtime evidence | Refuse dependent use; retain provenance/conflict and independently permitted acquisition. Controlled intersection or proof deletion supplies no production enclosure/clearance. |
| Correct evidence contradicts an intact future floor | Use the qualified OPEN-6 supersession route or report the authorized remedy required. Preserve the prior record and spent authority; no silent deletion/reset. |
| Timeout, suspend/restart, changed generation or late native completion | Withdraw stale publication eligibility; preserve actual-work custody, original ages and mandatory-state reconciliation. Retry cannot renew authority. |
| TLS/NTS succeeds but mapping, scale, quorum or broker requirements fail | Keep truthful acquisition evidence and withhold the effect. Roughtime does not repair `MappingUnavailable`, manufacture a vote or authorize correction. |

Diagnostics follow observable evidence. The current generic Windows certificate-
time error does not distinguish every before/after-validity cause;
`RevocationUnavailable` alone cannot identify missing versus stale data or a
particular responder. Preserve that category and useful remedy without inventing
compromise, interception or object-specific attribution. [S29]

### 9.5 Finite continuation and decision boundary

**Retained isolated-profile preparation, only if separately selected:**
TA-W02/04/07 and R-05 freeze §9.2's record and mandatory consumer for one
controlled successor, including exact refused/unknown
outputs and independent healthy/bypass controls. Determine whether the selected
APIs can expose accepted-path and status-object/time provenance. Keep that result
distinct from compiling a helper, point-time acceptance or native full recovery.
Development §7 retains its existing receiving/source-storage priority; this
profile starts no new campaign.

Reuse the crypto-task OPEN-8 fixture, ten point rows and collector, retaining
original identities and dated admission windows. TA §§3.49–3.53 preserve the
exhausted cross-link attempt and current 834-input overlay
`f56ca5e8b481cfd834381ee63ea0666bc2f3ed388495a13342905d7783718104`.
No current PE/PDB, cold Windows observation or whole-interval receiving result
is claimed. A small tmpfs canary proves no full-build memory fit. Native reentry
needs changed material execution inputs, an admitted successor budget/placement,
exact graph/tools/source/artifacts, owned disposable guest, independent
observation and verified restoration. No retry or hold lift follows here.

Stop the slice after a bound source contract and its discriminating observations
establish a supported subset, or a concrete inability to expose/enforce required
evidence is recorded. State remaining cases; universal refusal is not useful
recovery. Re-enter only with changed adapter/API evidence or an explicitly chosen
alternative. Unavailable native admission blocks its dependent claim, not the
independent source preparation.

OPEN-8 still owns shipping service/stores, revocation scope, unknown/offline
disposition, retrieval/currentness and any separate bootstrap trust path.
OPEN-6 retains floor supersession; R-02 true-date/era and correction envelopes;
R-05 association lifetimes. If the Windows-aware candidate cannot meet policy,
compare a separately specified bootstrap trust/update/revocation path with
explicit refusal. A weaker rule or changed trust authority still requires
OD-04's concrete owner decision; §9.6 already selects the separate coarse
correction route. Schannel alone supplies no
alternate-clock guarantee. Supplemental OneCRL/CRLite, enterprise pinning and
full Khronos/Ananke retain their separate deferrals; TUF freshness and Windows
package/helper trust retain their distinct owners.

### 9.6 Selected V1 coarse recovery — 29 November 2026

**Accepted by David under OD-02 §4.7.** This is the default V1 design for an
admitted materially wrong/unreliable clock with no independently usable strict
or eligible cached NTS recovery. It replaces the universal isolated-verifier
prerequisite with **qualified Roughtime → brokered coarse Windows correction →
ordinary strict NTS → normal refinement**. It does not extend coarse authority
to every runtime anomaly or service start.

#### 9.6.1 Evidence and effect contract

TA-W02/04/07/08 and R-02/R-05 reuse the existing Engine/Core, broker, mandatory
state and Windows owners; no second clock writer or parallel recovery campaign.

| Boundary | Mandatory receiving condition |
| --- | --- |
| Roughtime admission | Approved key/profile/identity and independently admitted groups; explicit faulty-group/common-dependency model; complete feasible UTC set or conservative enclosure. Preserve original measurements, radius/delay/monotonic uncertainty, scale/era, age, policy/key generations and conflict provenance. A successful controlled intersection supplies no production fault-qualified enclosure. |
| Coarse proposal | Freeze supported true-date hypotheses, maximum useful residual uncertainty and elapsed/actuation error, target selection and allowed forward/backward effects. Check the complete set at the actual write, including leap interpretation and protected floor/supersession. A chosen timestamp cannot make an overwide, stale or ambiguous set acceptable. These are engineering/profile exits, not new constants. |
| Broker and acknowledgement | Current ownership and policy, serialized one-use authority, cumulative accounting and original deadline still apply. Only acknowledged actual restoration enters the coarse-success state. Proven no-effect refusal, applying/indeterminate outcome and applied effect remain distinct; a crash/retry cannot infer rollback, refill authority or duplicate the step. |
| New clock generation | Preserve original evidence ages and absolute UTC meaning. Invalidate or explicitly rebase old UTC-relative offsets, pending observations and qualified mappings after the actual effect. Roughtime does not fabricate production physical mapping or make current `MappingUnavailable` receipts eligible. |
| NTS authentication and refinement | Use fresh full authentication at restored Windows time under the selected ordinary strict service/store/name/chain/revocation policy. Bind that basis and the coarse-restoration provenance to the actual association and protected receipts. Required NTS source agreement, current trust/age, scale/mapping/quality and broker gates remain independent. |
| Precision/assurance publication | Approximate restoration, NTS authentication, fresh agreement, qualified quality and acknowledged applied refinement are separate facts. Report only the stage actually reached. NTS failure cannot erase the first effect's basis; later success cannot retrospectively authorize it. |

**PKI assurance:** the direct route selects ordinary strict platform verification
after qualified bounded-error restoration. It preserves the complete source
enclosure and its residual-error budget; it does not promise every native
certificate, root/CTL or status predicate over every point of that enclosure.
TA-W02/07 and R-05 must freeze residual-uncertainty admission and known
certificate/status-boundary handling for the selected profile. In particular,
setting the interval midpoint does not prove the stronger §9.2 contract.

Do not silently ignore name, signature, usage, chain, distrust or required
revocation errors, add roots, change offline policy or search dates until a
certificate passes. Shipping service/stores, retrieval/currentness and unknown
revocation disposition remain OPEN-8 work. The restored clock addresses the
host/candidate-time mismatch; missing trust material and unavailable services
still have their ordinary outcomes. The isolated whole-interval profile in
§§9.1–9.5 needs a separate selection/qualification and is not an automatic
fallback or a second mandatory V1 implementation.

#### 9.6.2 Useful and refused outcomes

| Reached state | Required behavior |
| --- | --- |
| Independently healthy strict or eligible cached NTS | Continue its own policy; no new Roughtime dependency or coarse-step entitlement. |
| Insufficient/stale/conflicted/overwide Roughtime evidence, or broker refusal before effect | No coarse correction. Preserve useful independent acquisition and any separately enabled plain-helper route under its existing limits. |
| Acknowledged justified coarse correction; NTS still unavailable or refused | Retain approximate time, original provenance, aged uncertainty and spent authority; show precise synchronization pending and the actual cause/next eligible attempt. Retry using the shared GUI period plus per-peer/aggregate restrictions. |
| Coarse assurance expires or becomes unknown | Report that loss of assurance; do not claim NTS freshness, invent holdover accuracy, reset authority or automatically restore the old date. Apply the qualified reacquisition/refusal policy. |
| Fresh NTS evidence agrees under the applicable source/quality policy | Refine through the normal controller/broker. A second abrupt step is not required by this sequence; ordinary correction policy decides. |
| Material authenticated contradiction after the first effect | Retain the prior effect and evidence; withhold further dependent exceptional effects until qualified resolution. No alternating steps, evidence deletion or assumed rollback. Independently healthy ordinary NTS keeps its separately authorized route. |
| Ambiguous effect, restart, suspend or loss of ownership | Reconcile actual outcome and mandatory state before new proposals. Startup is not proof of an unused budget or absent running applications. |

The initial coarse effect must be acceptable even if NTS never succeeds.
Whole-machine applications can observe it; changing the date back cannot undo
their actions. The qualified recovery envelope must include this exposure.
Deployments forbidding an early effect require a separately selected isolated or
maintenance-controlled route and an honest unsupported outcome outside it.

#### 9.6.3 Finite next implementation handoff

Freeze one source slice under TA-W02/04/07/08: evidence admission → coarse proposal
→ existing broker result → new generation → NTS attempt/outcome. Define immutable
records, current guards, typed refusal/indeterminate outcomes and independent
healthy/refused controls from [TA §4.7](../../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026).
Source-only work proves neither actual clock effects nor production PKI.

Reuse R-02's date/effect/floor work, R-05/OPEN-8 ordinary trust qualification,
W11/P4 broker/ownership/restoration and S0.5/D2 status/cadence owners. The current
development §7 receiving/source-storage priority remains; this amendment supplies
their selected recovery contract rather than replacing their current slice.
Keep the task's §3 historical implementation receipts, existing point fixtures
and all spent-budget/native admission restrictions at their original identities.
The old optional isolated experiment's missing image/cold-guest/full-interval
result is not a blanket prerequisite for independent direct-route preparation;
it remains a hold on claims and executions that depend on that experiment.
Any new native slice needs its own existing-owner admission, exact artifacts,
finite budget, owned disposable guest, independent observation and restoration.

RGT-C01 requires both useful bounded coarse recovery followed by qualified NTS
refinement and honest coarse-only/refused/indeterminate outcomes under the
selected envelope. Neither a signed Roughtime packet nor a normal-date TLS
handshake closes that exit. Current controlled code gains no production clock
authority from this document. RFC 10049 §6 and RFC 8915 §8.5 support the bootstrap
basis; neither selects NevroTick's effect policy or requires isolated PKI. [S1, S2]

## 10. Qualification and next action

The [task](../../tasks/time-assurance-integration.md) owns TA-W01–TA-W09,
TA-C01–TA-C22, valid/hostile controls, candidate identity and actual results. It
separates portable policy/protocol models, controlled interoperability, native
Windows evidence and the two roadmap exits. No planned case is marked passed.

The [reviewed TA-W02 contract](../../tasks/time-assurance-integration.md#31-v1-roughtime-admission-contract--27-november-2026)
defines the boundary for the [implemented TA-W03 inert response decoder](../../tasks/time-assurance-integration.md#32-ta-w03-inert-response-decoder).
The inert decoder passed its focused development checks and GNU line coverage.
Mutation qualification remains open. The exact CHECK-26 graph passed
ordinary cooldown resolution and configured GNU/MSVC dependency checks.
The mandatory-root verifier, ordered loopback round, common-instant interval
admission, [controlled whole-date interpretation](../../tasks/time-assurance-integration.md#38-ta-w04-controlled-whole-date-interpretation),
[cross-round conflict retention](../../tasks/time-assurance-integration.md#39-ta-w04-retain-signed-conflict-across-controlled-rounds),
[invocation withdrawal](../../tasks/time-assurance-integration.md#310-ta-w04-guard-the-controlled-recovery-invocation),
and the [controlled TCP counterpart](../../tasks/time-assurance-integration.md#311-ta-w06-controlled-tcp-counterpart)
passed their selected GNU and MSVC development checks. Live issuers,
date-basis admission, per-file qualification and native Windows execution
remain open.

The [controlled three-traversal round](../../tasks/time-assurance-integration.md#312-rfc-m02-controlled-three-traversal-measurement)
passed the fixed three-operator loopback checks, including incomplete-round
refusal and original chain custody. The [controlled randomized selector](../../tasks/time-assurance-integration.md#321-ta-w06-select-one-retry-ready-independent-roughtime-round)
selects a feasible independent trio once and preserves the exact order and retry
bindings through all three traversals and controlled fallback. The prior two-pass
receipts retain their original scope. Production integration still needs admitted
live operators and native and provider qualification.

The [controlled retry binding](../../tasks/time-assurance-integration.md#314-rfc-w01-controlled-tcp-connect-and-shared-retry-floor)
shares the original floor across actual UDP send and TCP connect and resets at
current signed single-exchange publication. The [controlled ordered round](../../tasks/time-assurance-integration.md#315-rfc-w01-controlled-complete-chain-retry-reset)
retains debt on provisional UDP legs and resets only on complete-date admission.
The [bound recovery invocation](../../tasks/time-assurance-integration.md#316-rfc-w01-bound-recovery-and-retained-conflict)
uses the same states across both rounds and gives retained conflict priority
over a later otherwise usable date. The [controlled UDP-to-TCP fallback](../../tasks/time-assurance-integration.md#317-rfc-w01-controlled-udp-to-tcp-fallback-and-fresh-chain)
starts a fresh chain when a UDP read finds the socket empty after the response
wait, and changes only the unanswered peer's route. The [controlled scheduler wait](../../tasks/time-assurance-integration.md#318-rfc-w01-schedule-controlled-fallback-at-the-original-retry-floor)
rechecks the same cutoff and floor after timer or parent withdrawal. The
[controlled TCP worker](../../tasks/time-assurance-integration.md#319-ta-w06-scheduled-tcp-connect-with-shared-worker-custody)
retains the original retry binding through actual join and guarded stream
adoption. The [transport-qualified retry binding](../../tasks/time-assurance-integration.md#320-ta-w06-bind-retry-admission-to-the-selected-transport)
checks each selected numeric endpoint with its transport and supports the same
port for UDP and TCP. Production integration still needs live catalogue-owned identity,
qualified Windows retirement and restart continuity.

Carry §9.6's selected coarse-recovery contract and §6.1's recovery/cadence amendment through TA-W02/04/06/07/08 and
the existing GUI/policy/broker owners. Freeze shared scheduling/currentness and
the narrow contradiction clearance contract, then run §4.3's healthy/refused
cases at their actual consumers. Documentary adoption supplies no new runtime,
correction or native pass.

Continue instantiating §8.4's documented RFC baseline in TA-W02's checked
Roughtime/NTS types, limits, aggregation and independent fixtures at the existing
P2 entry. Review each engineering exit before dependent implementation.
RGT-C01 is required by P7 before V1. Current product ordering stays with
development-plan §7 and does not retry the blocked physical-reference trial.
Reserve-only TA work remains post-V1. KHR-C01
can close with a documented deferral/rejection, then hand off to GEO-0 before
Android; GEO-C01 does not require GeoIP implementation. RGT-C01 still requires
functioning qualified bootstrap, including truthful refusal. Khronos is not a
hidden prerequisite; CHR-0 requires RGT-C01 but remains post-V1.

## 11. Primary sources

- **S1:** [RFC 10049, Roughtime](https://www.rfc-editor.org/rfc/rfc10049.html), October 2026, Experimental; §§4–9, 11. The 27 November client-contract audit used the supplied text fingerprint recorded in §8.3; §8.4 distinguishes normative rules, product choices and unresolved engineering qualification.
- **S2:** [RFC 8915, Network Time Security](https://www.rfc-editor.org/rfc/rfc8915.html), especially §§8.3, 8.5–8.7. The project's existing NTS contracts remain controlling.
- **S3:** [RFC 9523, Khronos](https://www.rfc-editor.org/rfc/rfc9523.html), Informational; §§3–6, rechecked for §6.2 on 29 November 2026.
- **S4:** Perry, Rozen-Schiff and Schapira, [A Devil of a Time: How Vulnerable is NTP to Malicious Timeservers?](https://www.ndss-symposium.org/wp-content/uploads/ndss2021_1A-2_24302_paper.pdf), NDSS 2021, §VI-B–F, pp. 11–15.
- **S5:** Microsoft Learn, [CertGetCertificateChain](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain), `pTime` and revocation behavior; checked through Microsoft Learn MCP during the preceding Roughtime research.
- **S6:** Roughenough at `04ca59bf321b46b650574aa9e67900f1a9c216a5`: [README](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/README.md), [workspace manifest](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/Cargo.toml), [validator](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-client/src/validation.rs), [wire versions](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-protocol/src/protocol_ver.rs).
- **S7:** SIDN Labs, [TimeNL service information](https://nts.time.nl/).
- **S8:** Tanner Ryan, [public time service information](https://time.txryan.com/).
- **S9:** Cloudflare [usage and beta notice](https://developers.cloudflare.com/time-services/roughtime/usage/), and [source README](https://github.com/cloudflare/roughtime/blob/75645289794cfbd71a08f0e7ecf9bc4f3f87d133/README.md) at `75645289794cfbd71a08f0e7ecf9bc4f3f87d133`.
- **S10:** Tanner Ryan [server catalogue](https://github.com/tannerryan/roughtime/blob/09ffa30abfb8c9ea22b81858edf393f6c5a7ddef/ecosystem.json), pinned 30 October 2026 revision; counts recomputed from its actual JSON.
- **S11:** Cloudflare [ecosystem history/inactive entries](https://github.com/cloudflare/roughtime/blob/75645289794cfbd71a08f0e7ecf9bc4f3f87d133/ecosystem.md).
- **S12:** [roughtime.se operator information](https://roughtime.se/).
- **S13:** [Sturdy Statistics operator information](https://roughtime.sturdystatistics.com/).
- **S14:** [Alastyr operator information](https://ntp.alastyr.com/en/roughtime.html).
- **S15:** teaishealthy's [source for the teax.dev service page](https://gist.github.com/teaishealthy/b214d95f6fc0a001278478dc9c37e806).
- **S16:** NTP Pool [vendor requirements](https://www.ntppool.org/vendors.html); use of assigned vendor zones, traffic and DNS behavior.
- **S17:** Published [`roughtime` 0.2.1 source](https://docs.rs/crate/roughtime/0.2.1/source/), including [`Cargo.toml.orig`](https://docs.rs/crate/roughtime/0.2.1/source/Cargo.toml.orig), [VCS record](https://docs.rs/crate/roughtime/0.2.1/source/.cargo_vcs_info.json), [`request.rs`](https://docs.rs/crate/roughtime/0.2.1/source/src/request.rs), [`verify.rs`](https://docs.rs/crate/roughtime/0.2.1/source/src/verify.rs), [`client.rs`](https://docs.rs/crate/roughtime/0.2.1/source/src/client.rs), [`wire.rs`](https://docs.rs/crate/roughtime/0.2.1/source/src/wire.rs) and [`floor.rs`](https://docs.rs/crate/roughtime/0.2.1/source/src/floor.rs). Source-route limitations and VCS identity are recorded in §8.2.1; registry [blob `aa59fbefe9cb87af2d1db1a71fc90043b794d52b`](https://api.github.com/repos/rust-lang/crates.io-index/git/blobs/aa59fbefe9cb87af2d1db1a71fc90043b794d52b) records publication `2026-08-24T07:40:29Z` and checksum `9b7ef4a4bf763598f5c3deb1e72d37277ccade20e70d17f6a1e7d9707d94f412`. No archive checksum was independently recomputed.
- **S18:** Roughenough source at S6: [protocol manifest](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-protocol/Cargo.toml), [client manifest](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-client/Cargo.toml), [crypto boundary](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-common/src/crypto.rs), [Merkle manifest](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-merkle/Cargo.toml), [client library](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-client/src/lib.rs), [transport](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-client/src/transport.rs), [client exchange](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-client/src/client.rs), [measurement sequence](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/crates/roughenough-client/src/sequence.rs), [MIT grant](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/LICENSE-MIT) and [CI](https://github.com/int08h/roughenough/blob/04ca59bf321b46b650574aa9e67900f1a9c216a5/.github/workflows/rust.yml).
- **S19:** Roughenough [published 2.2.0 release](https://github.com/int08h/roughenough/releases/tag/2.2.0) and [protocol 2.2.0 package](https://docs.rs/crate/roughenough-protocol/2.2.0). Registry entries for [client, blob `c505e22eeffaf0102e3ea09470134d806659eb05`](https://api.github.com/repos/rust-lang/crates.io-index/git/blobs/c505e22eeffaf0102e3ea09470134d806659eb05) and [protocol, blob `aa419e863b703b86eaf7e8c94bcdb5a25617cf30`](https://api.github.com/repos/rust-lang/crates.io-index/git/blobs/aa419e863b703b86eaf7e8c94bcdb5a25617cf30), checked 27 November, record `2026-10-12T02:03:22Z` and `2026-10-12T02:03:10Z` respectively, with no 2.3.0 entry. These publication records do not establish a resolved graph or archive parity.
- **S20:** [`ed25519-dalek` 3.0.0 package](https://docs.rs/crate/ed25519-dalek/3.0.0) and [published manifest](https://docs.rs/crate/ed25519-dalek/3.0.0/source/Cargo.toml); registry [blob `19810c3a54c9c5bb24d2ae646c323a5935a034eb`](https://api.github.com/repos/rust-lang/crates.io-index/git/blobs/19810c3a54c9c5bb24d2ae646c323a5935a034eb) records publication `2026-07-06T16:23:09Z`, not yanked, checksum `6ebaa1a2bf1290ab3bfe5a7b771d050ebffab2711c19a81691c683a5144a25de`. Candidate evidence only; archive/source and complete graph review pending.
- **S21:** RFC 10049 erratum 9238, [RFC Editor status and correction text](https://errata.rfc-editor.org/search/?rfc_number=10049), [report, 27 October 2026](https://mailarchive.ietf.org/arch/msg/ntp/6Flv19F-d52veYryjOxM_iy9MJ8/) and [coauthor response, 9 November](https://mailarchive.ietf.org/arch/msg/ntp/QxQI3jhZds_af4uiBTz2YZRNRE8/).
- **S22:** NevroTick's checked-in [CNG verification mapping](https://github.com/DavidOsipov/NevroTick/blob/3e3536d808789dabb1b6577b069140ca13ad6e31/tools/crypto-cng-lifecycle/vendor/rustls-cng-crypto/src/verify.rs) and [provider signer](https://github.com/DavidOsipov/NevroTick/blob/3e3536d808789dabb1b6577b069140ca13ad6e31/tools/crypto-cng-lifecycle/vendor/rustls-cng-crypto/src/signer/ec.rs); the mapping comments Ed25519 out and the checked-in provider supplies no admitted Roughtime verifier. Architecture §18.7.1 remains the graph/licence authority.
- **S23:** Tokio 1.54.1 [`JoinHandle` contract](https://docs.rs/tokio/1.54.1/tokio/task/struct.JoinHandle.html): dropping a handle detaches its task. This documents the lifecycle obligation; it is not execution or graph qualification for `roughtime` 0.2.1.
- **S24:** Deutsch, Rozen Schiff, Dolev and Schapira, [Preventing (Network) Time Travel with Chronos](https://www.ndss-symposium.org/wp-content/uploads/2018/02/ndss2018_02A-2_Deutsch_paper.pdf), NDSS 2018, §III-B/Table I and §IV-A–B; checked 29 November 2026. Original drift/initialization model and conditional analysis, not NevroTick qualification.
- **S25:** Microsoft Learn, [CERT_REVOCATION_PARA](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cert_revocation_para), checked 29 November 2026 through Microsoft Learn MCP; requested time, freshness time, handler fallback and per-context CRL evidence.
- **S26:** Microsoft Learn, [CertVerifyRevocation](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certverifyrevocation), [CERT_REVOCATION_STATUS](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cert_revocation_status) and [CERT_REVOCATION_CRL_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cert_revocation_crl_info), checked 29 November 2026; outcomes, handler, cache/timeout and object-provenance limits.
- **S27:** Microsoft Learn, [CertVerifyCertificateChainPolicy](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certverifycertificatechainpolicy), checked 29 November 2026; separate API/policy results and revocation scope. S5 was rechecked for this continuation.
- **S28:** [RFC 5280](https://www.rfc-editor.org/rfc/rfc5280.html), §§4.1.2.5, 6.1.1 and 6.1.3: certificate validity, trust-anchor input and path validation. The §9.2 counterexample is project reasoning, not an RFC whole-interval algorithm.
- **S29:** NevroTick at [99109806db38caa48f0ce05a567110368c8fca7f](https://github.com/DavidOsipov/NevroTick/tree/99109806db38caa48f0ce05a567110368c8fca7f): [laboratory Windows verifier](../../tools/crypto-cng-lifecycle/vendor/rustls-platform-verifier/src/verification/windows.rs), [Engine TLS transport](../../crates/nevrotick-engine/src/nts_ke_experiment/transport.rs), [handshake profile](../../crates/nevrotick-engine/src/nts_ke_experiment/profile.rs), [controlled Roughtime interval](../../crates/nevrotick-engine/src/roughtime/interval.rs) and historical crypto/TA receipts; static source scope for this continuation.
