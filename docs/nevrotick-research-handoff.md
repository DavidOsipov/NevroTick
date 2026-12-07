# NevroTick — research handoff for the next AI

**Document:** NV-RESEARCH-001, revision 1.5<br>
**Prepared:** 29 October 2026, Asia/Tbilisi  
**Owner:** David Osipov  
**Input:** [Owner decisions NV-DEC-001](nevrotick-owner-decisions.md), [architecture](windows-time-architecture.md), [feature plan](windows-time-features.md), [signing guide](windows-time-signing-guide.md)  
**Repository integration base:** `DavidOsipov/NevroTick@77ad8c416db32d5edfdc9e6a538d76637eaf44f0`. This maintained assignment accompanies the integrated owner-decision record; retrieve the current checkout and relevant updates before acting.

**Quorum amendment — 2 December 2026:** [OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy) accepts default q=3, Advanced whole-number setting 1..15, W>=2 and A>=max(q,floor(W/2)+1) over the complete fresh admitted pre-disagreement working operator-group population. Apply requires W>=2 and q<=W plus existing guards. Three unanimous working groups may qualify; no hidden dissent removal or automatic reduction. [Item-2 comparison](#item-2-implementation-comparison--29-november-2026) and [architecture profile](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026) retain provider, numerical, fault-model and actual-consumer qualification as open work. Earlier dated research retains its scope.

**30 October 2026 trust-lifecycle amendment:** R-02/R-04/R-05 require explicit authentication ages, semantic time-floor recovery and vote/freshness rules before the dependent production interfaces are frozen. That amendment adopted no key lifetime, stronger quorum, floor-reset privilege or new source preset; amended OD-23 later settled the default/configurable quorum and working-count and majority rule, amended 2 December 2026. Source review and controlled-case specifications below establish no implemented NTS or Windows behavior.

**21 November 2026 delivery amendment:** [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
selects complete hardened MSIX for direct distribution and rejects Store publication.
The [focused plan](plans/windows-msix-store.md) and existing W11-W10/W11-W05 task
own that work; signing/trust resolution is deferred while preparation continues.
Technical qualification and the eventual direct signer remain open; existing execution
holds and Core priority remain.

**25 November 2026 updater amendment:** [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
adopts the TUF-authenticated complete-MSIX updater with one target-bound
**Update now** decision. [Architecture §19.8](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
and [W11 §4.40](../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
own its contract and phased work. Exact client, signing, trust/time/storage and
surviving Windows deployment/recovery qualification remain open.

**4 November 2026 leap-policy amendment:** [architecture §10.5](windows-time-architecture.md#105-leap-seconds-and-time-scales)
and [NV-LP-001](plans/leap-second-policy.md) select reviewed compiled leap history,
separate future coverage and the continuous-UTC rule effective **20 May 2027**,
distributed in the authenticated complete release. Correct unsmeared sources
remain usable even if all send LI=0. Unknown future coverage alone does not block
ordinary tracking outside bounded ambiguity guards. The [S1.4 task](../tasks/s1.4-leap-policy.md)
owns the pure contract; R-02/R-04/R-08 carry its date, provider and native evidence
requirements into their existing assignments. The kernel alone executes explicit
events; no source vote, global leap-setting change or synthetic ±1-second broker
request is adopted. Source/design selection is separate from implementation,
native qualification and the existing execution holds.

**5 November 2026 UI amendment:** [OD-13](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects complete Slint replacement against v0.4, with winit/software and
Fluent-style widgets as the measured starting configuration. The current Windows
entry selects that toolkit; the old Win32 adapter remains unexported historical
source. The [current GUI handoff](../tasks/slint-gui-handoff.md) owns fixture source
and portable evidence. OD-13's 6 November amendment selects separately
GPL-3.0-only original GUI composition while preserving GPL-2.0-only Core/engine.
R-01 retains rights/shared-code/exact graph and distribution review; R-08/UI-M0
retain generated-code, Windows/accessibility, resource and package qualification.
No current execution hold or UI-M0 deferral is lifted.

**5 November 2026 clock-limit preparation:** [W11 §4.31](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
consolidates pinned upstream, Microsoft and protocol/model evidence for
OPEN-5/7/13 under S0.4/S0.7/P4 and W11-W02/04/05. Its field matrix separates
policy tolerance, native capability, model assumptions and enforced authority.
Measurements, production values and decisions remain open; current Core proof
priority, native/S134 stop, separate fuzz hold, optional-storage pause and
limited Sandbox scope remain.

**5 November 2026 platform amendment:** [OD-14](nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope)
supersedes the generic Windows-11-x64-first wording below with Windows 11 26H2
x64 and Server 2025 x64 Desktop Experience. R-08 uses the existing
[two-family matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026)
for exact profiles, admission/delivery, fixture availability and native evidence;
OPEN-2 and all current execution/acceptance gates remain open.

**Controlling proof amendment, 6 November 2026:**
[OD-10 §14.1](nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers formal proof work until after the first released version (V1). Earlier
proof-priority language below is retained as dated context; follow the
[current development queue](plans/development-plan.md#7-next-executable-task-for-a-development-agent).
Missing proofs do not block V1 implementation, acceptance or release. This
amendment resumes no proof compiler/solver job or verifier/metadata repair and
lifts no Windows, fuzz or storage hold; ordinary runtime, behavioral, coverage/
mutation, security, native, package and release gates remain.

**8 November 2026 OS-integration research:** the
[source/API and CVE review](supporting-reviews/windows-os-integration-risk-research.md)
maps implemented experiments separately from planned production boundaries.
It substantiates no new exploitable project vulnerability. R-05 below explicitly
separates Windows chain/revocation cache-only settings and timeout scope;
[ST-W03](../tasks/windows-protected-storage.md#st-w03-constrain-directory-authority-before-destructive-effects)
adds privileged failure-side writes to its existing directory-authority cases.
[W11 §4.37](../tasks/windows11-integration.md#437-os-integration-vulnerability-research--8-november-2026)
owns integration and the judge's review. Other findings reinforce current
contracts and their still-open native evidence; no new survey or release gate
is introduced.

## 1. Assignment and limits

Investigate the unresolved questions below and produce concrete options with evidence. This assignment is research and planning. It does not authorize provider contact, accepting terms, submitting vendor/signing applications, spending money, generating release credentials, public releases or changes to the user's Windows clock/services/trust stores.

Retrieve the current project instructions and relevant source before starting; detect changes from the baseline. Apply the project's planning, relevant security, testing-contract and independent-review skills. Latest owner instructions take precedence over older proposed policy. Preserve UI-M0 deferrals and existing numerical/protocol/security boundaries.

Use primary operator, RFC, Microsoft, upstream-source and licence evidence. Pin upstream source revisions, distinguish compiled defaults from sample/distribution configuration, and retain contradictions. Use Context7 when it provides the relevant current API documentation, but qualify the actual selected version/features/target.

Return findings in Markdown. Each conclusion must say whether it is an observed fact, engineering inference, recommendation, owner decision required, provider approval required, or unexecuted test. Research on a source file is not a successful runtime experiment.

## 2. Priority and dependencies

| Task | Existing gates | Deliverable | Blocks only |
| --- | --- | --- | --- |
| R-01 — derivation and exact licence graph | OPEN-1/13; CHECK-20/26 | Source/port ledger, permitted dependency graph, unresolved grant questions | Dependent source/dependency adoption and distribution |
| R-02 — authenticated large-error recovery | OPEN-5/6/8; CHECK-7/8/9/10/12 | Era/trust model, exceptional correction policy options, independent test plan | Wider automatic clock authority |
| R-03 — plain-NTP correction limits | OPEN-5/9; CHECK-3/6/7/10/12 | Proposed numerical envelope with attack and usability evidence | Plain-profile automatic actuation policy |
| R-04 — source preset and provider use | DEC-5/7/8; OPEN-6/8 | Bounded shipping default/reserve assessment; Pool role and vendor requirements | Shipped default preset and associated claims |
| R-05 — Windows certificate/time behavior | OPEN-1/8; CHECK-9/26/27 | Exact provider/trust/revocation/egress qualification design and evidence | NTS implementation paths relying on those guarantees |
| R-06 — release profiles and signing eligibility | OPEN-11/12/14; CHECK-16/18/20/23/26 | Production signing for every supported shipped format, actual directly distributed MSIX/package catalogue and inner-signature preservation, capability and installed-trust evidence; MSI delivery remains a later owner choice | Dependent release claims, not independent source/design preparation; the unsigned-MSI/OpenPGP exception is superseded |
| R-07 — concrete owner exceptions | OPEN-5/8/9 and affected clauses | Decision cards with compensating controls and bounded residual risk | Affected behavior or assurance claim |
| R-08 — remaining native feasibility | OPEN-2/3/4/7/10/12/13/14 | Measured/verified options at the relevant phase | Dependent native integrations and release claims |

These tasks do not reopen the
[OD-13 Slint replacement decision](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit),
two-service authority split,
ordinary-user UI, time-only v1 or Windows 11 x64 first. The selected delivery target
is now one complete hardened MSIX; its supported service provisioning and recovery
remain to be qualified, with no separate MSI service prerequisite. Retained MSI
profiles are alternatives for a later owner decision. The old Win32 adapter and
observations remain historical baseline evidence; current Slint fixture source
and portable evidence are recorded in the GUI handoff. Exact version/features/
backend, rights/graph/distribution and native behavior retain their own gates. Toolkit
selection neither removes required Windows OS adapters nor lifts execution holds.

## 3. R-01 — source reuse and licence compatibility

David intends to take selected upstream code, test it, and modify it where needed. Do not label this clean-room merely because the implementation language changes or many lines are rewritten.

Start with Chrony **4.9 / `8df4f1263e206585e6c4e61352d042c2dd12916a`**. Inspect every imported file's grant and dependencies, not just the repository's generic COPYING text. Preserve source provenance, attribution, corresponding-source/build obligations and intentional deviation records. Source headers support the existing GPL-2.0-only constraint for Chrony-derived code; OD-13's accepted GPL-3.0-only grant applies to the original GUI and does not relicense Core/engine or upstream inputs. Use the [GUI source/grant inventory](../crates/nevrotick-ui/LICENSING.md) alongside the Core port ledger; actual shared-code rights and complete distribution remain review obligations.

Produce a table of actual proposed Rust/native/build dependencies, exact versions and features, selected alternative licence grants, embedded third-party code and compatibility evidence. Revisit the existing held crypto-provider graphs rather than assuming a crate's top-level licence settles its contents. Changes after bugs or optimization retain their derivation record.

Escalate a concrete rights conflict or material behavioral deviation to David. Do not repeat the accepted separate GUI/Core licence choice; escalate only a concrete unresolved rights/graph issue with the source and grants involved. Do not remove notices to satisfy an installer or signing-provider requirement.

**NTPv5/F323 comparison, 21 November 2026:** the
[maintained assessment](supporting-reviews/ntpv5-benefits-and-adoption.md) records
the exact experimental ntpd-rs revision, its draft mismatch, the current IETF
work in progress and Chrony 4.9's F323 mechanism. It supplements the retained
stable ntpd-rs comparator; it admits no new dependency, donor code, controller or
protocol default. R-01 retains source/rights review if later reuse is selected.
R-02/R-05 retain independent date/trust admission; an advertised era or scale
cannot supply it. R-08/W11-W01 retain timestamp provenance and native benefit
evidence. The
[S0.1 handoff](../tasks/s0.1-protocol-comparison.md#ntpv5-and-f323-research-handoff--21-november-2026)
coordinates these conditional cases with the existing Engine/Core owners.
Recording the recommendations schedules no experiment and changes no current
product task, accepted roadmap order or execution hold.

## 4. R-02 — century-scale authenticated recovery

Use [the clock-limit handoff](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
for supported target-date/era versus local-error fields, one-use step authority,
durable unknown outcomes and qualified actual feedback. Amended OD-23 owns the
default/configurable quorum; additional exceptional requirements, floor
supersession and the production correction envelope retain their own gates.

**V1 Roughtime and post-V1 reserve — 27 November 2026, amended 29 November:**
[OD-02](nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
places RGT-C01 in V1 P2/P7; Khronos/Ananke remains post-V1. The selected
[coarse-recovery amendment](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
now uses qualified Roughtime → existing brokered coarse Windows correction →
ordinary strict NTS → normal refinement. Healthy strict and eligible cached NTS
remain first; this route is for a materially wrong/unreliable clock with no
independently usable NTS. Qualified Roughtime can justify the first effect even
when subsequent NTS is unavailable. It supplies no NTS vote or engine privilege.

R-02 retains complete UTC enclosure, group-fault/dependence, age/uncertainty,
provenance, era/leap and saved-floor obligations; current target, ownership and
correction-accounting guards still belong to the broker. The all-three fixture
intersection is not qualified as a conservative production enclosure for
`f > 0`. [NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
and [TA §4.7](../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026)
own the changed consumer controls. Continuing NTS outage retains the justified
approximate time with aged uncertainty and precision pending; retry at the
effective GUI period without automatic rollback, repeated coarse jumps or a
restart budget reset. The effect invalidates/rebases dependent mappings and
pending work. Later NTS success retains the bootstrap/effect provenance.

Signed conflict, refusal and explicitly enabled helper controls remain. The
dated provider census is source evidence, not live availability or an admitted
roster. Qualify useful coarse restoration and honest unavailable outcomes without
the deferred reserve; forced-reserve/Pool manipulation cases activate only with
post-V1 reserve admission.

The [27 November implementation-source review](plans/time-assurance-integration.md#82-implementation-source-review--27-november-2026)
recommends selected Roughenough protocol/validation reuse with a separately
admitted crypto backend and NevroTick-owned acquisition. The inspected
`roughtime` 0.2.1 client is unsuitable unchanged; complete Roughenough inclusion
also reaches the existing AWS-LC graph hold. TA-W02/03 retain exact profile,
interval, source and graph admission, including independent fixtures accounting
for reported RFC erratum 9238. Catalogue imports, UI text and the laboratory TLS
time-provider seam are preparation, not an implemented bootstrap route. This
source handoff closes neither R-02 nor OPEN-8 and does not reorder current work.

The [RFC 10049 reconciliation, revision 1.9 §8.4](plans/time-assurance-integration.md#84-rfc-10049-client-contract-and-acceptance-mapping--27-november-2026)
supplies the documentary v1 byte/validation contract, authenticated retry resets,
three-traversal chain and exact all-pairs causal predicate. Its interval controls
separate signed processing time from receipt/evaluation time; DATA-18 retains
the original framed transcript and linking randomness needed for independent
proof reconstruction. RFC requirements, stronger product policy and the two
documented interpretation hazards remain explicit. TA-W02 still freezes checked
types, resource/rate limits, aggregation and independent fixtures before the
dependent implementation. No RFC, native or RGT-C01 qualification is claimed.

**Accepted item-3 refinement — 29 November 2026:**
[OD-02 §4.6](nevrotick-owner-decisions.md#46-exceptional-recovery-and-shared-synchronization-period--29-november-2026)
and [architecture §8.6](windows-time-architecture.md#86-exceptional-recovery-and-synchronization-period-scheduling--29-november-2026)
accept bounded exceptional re-verification, complete UTC intervals and the narrow
qualified contradiction gate. Recovery rounds use the same reconciled effective
GUI synchronization period; no separate five-minute default is selected.
[NV-TA-001 revision 1.10](plans/time-assurance-integration.md#61-exceptional-recovery-and-the-configured-synchronization-period)
and the existing TA/GUI/broker owners retain consumer and native qualification.
R-02 still owns exact anomaly/materiality/clearance rules, automatic correction
envelopes and floor/epoch recovery; W11/P4 retain numerical and holdover limits.
The amendment preserves OD-23, in-round timing, server restrictions, correction
accounting, ordinary independent NTS and the separate post-V1 reserve order.

**Early Khronos/Ananke research — 29 November 2026:**
[NV-TA-001 revision 1.11 §6.2](plans/time-assurance-integration.md#62-khronos-and-ananke-lessons-before-full-implementation--29-november-2026)
separates source findings, existing V1 duties, a proposed recovery-sampling
comparison and deferred full algorithms. The [existing TA cases](../tasks/time-assurance-integration.md#44-early-khronosananke-lessons--29-november-2026)
receive concrete independence, selection, continuity and bounded-work controls.
R-04/OPEN-CAT-02 still owns active-source changes; R-02's numerical/holdover/epoch
choices remain open. No assumed probability guarantee or new policy follows.

**Decision-review continuation — 29 November 2026:**
[NV-TA-001 revision 1.12 §6.3](plans/time-assurance-integration.md#63-review-amendments-and-quorum-principle--29-november-2026)
and [TA §4.5](../tasks/time-assurance-integration.md#45-decision-review-amendments--29-november-2026)
make R-02's next consumer obligations explicit. Freeze a conservative physical
enclosure under the admitted group-fault model before dependent TLS/exceptional
effects; a narrow agreement component or an accuracy disclaimer is insufficient.
Separate conflict history, scoped inhibition and qualified resolution, with a
useful recovery transition that preserves provenance and spent authority.
DATA-18/OPEN-DATA-05 retains exact restart, missing-state and uncertain-commit
choices; the current controlled intersection and conflict latch do not qualify
those production contracts.

### Required research result

Design a bounded recovery path that can correct a very wrong local date when authenticated evidence is sufficient. Separate the supported **true date** from the initial **Windows date error**. Investigate both forward and backward 100-year errors, without assuming both directions or all runtime circumstances have already been approved for automatic steps.

Specify:

- Source and trust of the era anchor; supported interval; behavior with no saved state, old binaries, clock rollback and invalid protected state.
- Full-width internal time representation, exact units, interval conversion and checked arithmetic. No implicit narrowing to signed 32-bit Unix time or ambiguous modulo timestamp differences.
- Qualified Roughtime enclosure at the existing broker's coarse-effect boundary, bounded-error restoration and ordinary strict NTS afterward; retain cached-association, fresh request/replay and bootstrap provenance controls. Whole-interval isolated certificate validation belongs to its separately chosen alternative or the retained helper path.
- Operator/endpoint deduplication, uncertainty/interval agreement and production majority/minimum-source semantics under amended OD-23: default `q=3`, Advanced configuration and `W >= 2`, `q <= W` fresh independent working NTS groups with full-population strict majority. Qualify any additional exceptional-recovery requirements separately; quorum supplies no correction authority.
- Separate acquisition-time and unexpected running-system recovery; approved target interval/directions, one-use authority, cumulative budgets, restart/reboot policy and ambiguous-acknowledgment reconciliation.
- Observable failure behavior and recovery remedies when certificates, era, quorum or broker authority cannot be established.

Study [RFC 5905](https://www.rfc-editor.org/rfc/rfc5905.html#section-6), [RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html#section-8), and the selected Chrony [configure](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/configure) / [util.c](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/util.c) era mapping. Do not derive the era solely from the broken OS clock. Do not claim a lower-bound date, NTS label, fresh handshake or multiple aliases alone proves UTC.

### Leap-aware date admission

Carry the admitted release dataset/effective-rule
revision, complete true-date/era hypotheses, source-scale provenance and compatible
segment into recovery. A host date wrong by a century cannot select the regime
or establish calendar freshness. An interval straddling the rule's effective date
can proceed only when all admitted hypotheses yield the same event-free
interpretation and admissible target. A hypothesis crossing a possible event
withholds the dependent sample's clock authority, not independent bootstrap
acquisition or NTS transport. Do not make discipline eligibility a prerequisite
for obtaining the date evidence needed to decide that eligibility.

Qualify useful ordinary Tracking with an unknown-future qualifier outside the
calendar-derived guard. In a leap-capable regime, unknown coverage protects every
possible month-end, not just June and December; covered continuous UTC needs no
recurring legacy guard. Post-guard observations must be fresh, initiated after the
guard and wholly within one compatible segment, with unchanged quorum/broker
limits. Historical TAI−UTC knowledge, future scheduling and fresh NTP UTC evidence
are distinct; a missing current conversion does not by itself prohibit tracking.

### Floor construction and supersession

Identify the exact uncertainty quantity, fault/delay assumptions, model version and supporting source evidence used to derive a saved floor. A regression standard error, confidence interval, root distance and conservative bound are not interchangeable. An authenticated, intact record can still contain a floor ahead of true UTC after previously accepted bad evidence; strict decoding and corruption recovery do not address that case.

R-02 must propose a narrowly authorized supersession procedure, its independent evidence and refusal behavior. Retain the old record and provenance, identify dependent models/associations to invalidate, and preserve broker correction budgets, consumed step authority and installer ownership. Until the procedure is approved and qualified, contradictions block the dependent automatic recovery; deleting all security state is not an accepted remedy. Bring material authority choices through NV-DEC-001 rather than inferring approval from this requirement.

### Votes, prediction and fresh agreement

R-02/R-04 must implement and qualify the versioned [production profile](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026) around amended OD-23: default configurable `q=3`, `W >= 2`, `q <= W`, and at least `max(q, floor(W / 2) + 1)` agreeing witnesses from `W` fresh admissible independent groups counted before disagreement filtering. Qualify operator grouping, timeout/rejection effects, accepted-observation age and uncertainty growth, with separate routine/exceptional consumers. At default three, four working groups with three agreeing can qualify; three working beside two unavailable may qualify if all three agree and all other gates pass. Insufficient A or W<3 at default q refuses fresh agreement while retaining saved q. Include lower/higher custom settings, Apply/use-time changes, unknown availability, duplicates, a 2–2 split and one fresh source plus predictors. The recommended five-group cohort and one-incorrect-group qualification baseline require explicit assumptions; lower custom settings do not inherit an unqualified default fault-tolerance claim. Shared-path errors and successful selection during faults are not automatically covered.

[Chrony's FAQ §3.7](https://chrony-project.org/faq.html#_an_unreachable_source_is_selected) explains that an unreachable predictor may remain selected for hours. Its usefulness for prediction is not fresh independent corroboration or exceptional-correction authority. KE completion, cookie replacement, NAK and reachability changes must not refresh the last accepted time-observation timestamp. Preserve useful history without claiming renewed agreement.

### Item-2 implementation comparison — 29 November 2026

David accepted default quorum three after this source comparison, then amended
it to be configurable in Advanced mode with the then-selected strict `q < W` working-group gate. The 2 December amendment removes that spare-group requirement;
[OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
records authority and [architecture §7.2.2](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026)
owns the contract. This review read released source; no upstream/client execution,
public-server queries or Windows performance/accuracy qualification occurred.

| Inspected release and immutable source | Material finding | NevroTick disposition |
| --- | --- | --- |
| Chrony 4.9, `8df4f1263e206585e6c4e61352d042c2dd12916a`: [configuration](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/conf.c), [selection](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sources.c), [receive path](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/ntp_core.c) | Default `minsources=1`; eligibility precedes majority; old unreachable models can remain eligible. Survivor count can span disconnected maximum regions. Reachability can update before useful sample accumulation. | Retain regression/controller work; preserve NevroTick's stricter unique-component/common-witness rule and explicit fresh-vote deadline. Witness count and final contributor count remain distinct. |
| ntpd-rs 1.9.0, `46ec9bb4d5b6cb24f814f5543d85b9138afb4cba`: [minimum](https://github.com/pendulum-project/ntpd-rs/blob/46ec9bb4d5b6cb24f814f5543d85b9138afb4cba/ntp-proto/src/config.rs), [selection](https://github.com/pendulum-project/ntpd-rs/blob/46ec9bb4d5b6cb24f814f5543d85b9138afb4cba/ntp-proto/src/algorithm/kalman/select.rs), [combination](https://github.com/pendulum-project/ntpd-rs/blob/46ec9bb4d5b6cb24f814f5543d85b9138afb4cba/ntp-proto/src/algorithm/kalman/combiner.rs) | Default minimum three plus strict majority of admitted intervals. Voting uses filtered statistical uncertainty and local delay; server root dispersion enters later combination. | Use an explicit minimum; preserve uncertainty meanings rather than importing the full Kalman controller or calling its voting radius a conservative UTC envelope. |
| NTPsec 1.2.6, `6e198f2a75c4296e10c637b512a776238635c011`: [filter/selection](https://github.com/ntpsec/ntpsec/blob/6e198f2a75c4296e10c637b512a776238635c011/ntpd/ntp_proto.c), [constants](https://github.com/ntpsec/ntpsec/blob/6e198f2a75c4296e10c637b512a776238635c011/include/ntp.h) | Default `minsane=1`; `minclock=3` is a clustering setting. Dispersion aging and epoch guards are separate from reachability. | Specify authorization quorum separately from clustering/weights; preserve original observation epochs and uncertainty aging. |

The five-group target is an engineering tradeoff, not an RFC requirement.
[RFC 8633 §3.2–3.3](https://www.rfc-editor.org/rfc/rfc8633.html#section-3.2)
recommends at least four independent diverse sources and names common failures.
[RFC 8915 §8.6](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.6)
explains why authenticated packets do not remove asymmetric-delay error.
[Chrony's tracking documentation](https://chrony-project.org/doc/4.9/chronyc.html#tracking)
includes remaining system-clock correction in its conditional error calculation.
Neither operator count, tight overlap nor low model variance alone supplies a
physical UTC-error bound. Numerical age/ppm/error limits need the existing
bounded qualification, without introducing a V1 estimator-replacement or proof
campaign. Exact provider admission remains R-04/OPEN-CAT-02.

### R-02 decision and consumer closure — 26 November 2026

**Disposition:** the required research and controls above remain open production
contracts under OPEN-5/6/8. S0.7's product/security/Core coordinator prepares the
next needed decision through [NV-DEC-001](nevrotick-owner-decisions.md#6-od-04--decisions-when-evidence-makes-them-concrete)
and records implementation and qualification separately at the existing consumer.
The [architectural closure inventory](windows-time-architecture.md#221-architectural-closure-coverage--26-november-2026)
routes these obligations. Amended OD-23 subsequently accepts default quorum three,
Advanced configuration and the 2 December amended `W >= 2`, `q <= W` plus complete majority; remaining profile choices, date intervals and recovery privileges retain
their own decision and qualification gates.

| Existing owner and dependent behavior | Next bounded deliverable | Useful/refused controls and completion evidence |
| --- | --- | --- |
| R-02/R-04, OPEN-5/6; S0.7 → Core/Engine production voting and freshness | Bind amended OD-23's default/configurable `q=3`, `W >= 2`, `q <= W`, full working-population majority and §7.2.2's versioned profile to configuration, final sample admission, selection and published agreement/quality. Complete provider/fault/group-evidence qualification and age/uncertainty parameters; preserve routine/exceptional authority separation. | Default three can qualify with four working and three agreeing; three working beside two unavailable may qualify with three agreeing. Pair equality q=W with current eligible unanimous positive controls; q>W, W<2, insufficient witnesses, stale Apply/consumer evidence, aliases, 2–2/3–3 splits and one fresh source plus predictors cannot bypass the saved policy. Complete only when consumers preserve `q`, the pre-disagreement `W`, original age/deadline and uncertainty meaning under CHECK-7/8/14/25. The [current Engine/Core handoff](../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026) retains its separate first-sample exit. |
| R-02/R-05, OPEN-5/6/8; S0.7 → S2.3 authenticated date/era recovery | Implement the selected [NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026) profile: complete fault-qualified Roughtime enclosure and provenance → current broker guards/one coarse effect → ordinary strict NTS → normal refinement. Bind supported date/era/leap interpretation, target/error envelope, floor, ownership, persistent accounting and mapping invalidation; retain separate helper and isolated-PKI contracts. | A supported materially wrong-clock case reaches one justified coarse effect before strict NTS, beside healthy independent NTS, invalid/stale evidence, ambiguous era, unsupported date, denied authority and lost acknowledgement. Continuing NTS outage keeps justified approximate time, ages uncertainty and retries at the effective GUI period without rollback/repeated jump/restart reset; genuine later NTS agreement permits normal refinement. CHECK-7/8/9/10/12/15 and TA §4.7 remain unexecuted production controls. |
| R-02, OPEN-6; security and mandatory-state/S3.3 → persisted-floor recovery | Specify the floor's uncertainty/model/source provenance and a narrowly authorized supersession transition: current writer/revision, independent replacement evidence, preserved old record, commit/recovery outcomes and dependent model/association invalidation. Apply [mandatory-state lifetime and bounded recovery](windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery) to its schema, finite retained evidence and interrupted transitions. | Correct independent sources beside an intact future floor reach only the approved supersession or explicit refusal/remedy. Forged, stale, unauthorized, missing and interrupted state cannot gain authority. Exact-candidate checks must show preserved provenance, consumed correction budgets, step authority and installation ownership across restart; supersession itself performs no clock write. CHECK-9/15; optional cache deletion or future TA-C10 cannot replace this ordinary P2 exit. |

Each row needs a recorded decision status, enforcing producer/consumer, candidate
and remaining evidence in its existing task. A research result or accepted field
definition alone does not complete the consumer. Correction defaults/ceilings,
cumulative accounting, holdover and boot epochs continue through
[W11 §4.31](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
and S4.1–S4.5; reuse that field matrix and ordered handoff. The
[current development order](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
retains the source/receiving continuation and the separate HELD/BLOCKED physical
reference gap. This amendment restarts no equipment inquiry or native budget.
Controlled-profile measurement and unrelated Core/service/package preparation
need not wait for a shipped preset or recovery choice they do not consume.

### Required controlled cases

| Case family | Expected property |
| --- | --- |
| Local date ±100 years; true date inside/outside supported interval; 2036 rollover; era boundaries | Correct independent interpretation when supported; explicit rejection when ambiguous or out of range |
| Full date interval spans a leap event or the 20 May 2027 rule boundary; valid event-free hypotheses as control | No convenient midpoint/host-date regime; ambiguous samples have no clock authority while independent acquisition continues. Identical admissible interpretations across the rule boundary proceed without an artificial clock impulse |
| Unknown future leap coverage, expired source metadata and all-LI=0 unsmeared sources; covered history and fresh same-segment observations | Historical knowledge survives metadata expiry; useful Tracking continues outside bounded possible-month-end guards with honest coverage status and fresh post-guard quorum |
| A demonstrably false LI=1/2 claim beside healthy peers; later consistent observation | Exclude the contradictory observation, preserve healthy votes and fresh re-entry; no dynamic leap schedule, indefinite guard renewal or lowered minimum |
| No trusted floor, stale build, corrupted state, restored old snapshot | No permissive default or unearned date trust |
| Intact future floor from previously accepted bad evidence; correct independent sources return | Execute only the approved supersession/refusal path; retain provenance and consumed broker authority |
| Qualified Roughtime and materially wrong/unreliable time without usable NTS; strict NTS succeeds or remains unavailable afterward | One current broker-authorized coarse effect can precede NTS. A later NTS failure preserves justified approximate time with aged uncertainty and precision pending; retries create no rollback or repeated step. Genuine NTS agreement later supports normal refinement |
| Healthy strict/eligible cached NTS beside unavailable Roughtime; invalid/stale/fault-narrowed enclosure beside a valid coarse candidate | Healthy independent NTS is preserved. Only the qualified full enclosure can support the coarse proposal; a narrow all-three intersection with `f > 0` is insufficient. Denied ownership, an unresolved floor or an ambiguous prior effect still blocks new clock effects |
| One malicious NTS source, duplicate operator aliases, contradictory intervals, loss of quorum | No duplicate votes, no silent minimum reduction, no unauthenticated substitute |
| Historical predictors remain usable while fresh corroboration is lost | Selection, reported agreement and exceptional correction follow their distinct frozen eligibility rules |
| One/two bad helpers, disagreement, timeout, replay, no NTS completion | Hints cannot change Windows time or enter ordinary selection |
| Expired/not-yet-valid or revoked certificates; compromised old key made valid at the hinted date | Normal identity/signature policy retained; residual bootstrap attack represented honestly |
| Repeated small shifts, frequency abuse, sleep/resume, service crashes, acknowledgment loss | Real effects consume persistent authority; no repeated step or cleanup that changes a successor's clock policy |
| Large runtime changes with representative time-sensitive applications | Measured consequences and a reasoned proposal for additional approval boundaries |

Begin with deterministic simulation and controlled protocol fixtures. Windows execution requires an owned disposable VM, bounded experiment, independent observer and tested restoration. Public time services are not stress-test targets.

## 5. R-03 — conservative plain-NTP policy

The [5 November preparation matrix](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
adds actual combined-rate accounting, including stable compensation, holdover
assumptions and conditional recovery exposure. Compare useful drift/recovery with
malicious repeated movement; upstream constants remain evidence, not adopted limits.

Compare NevroTick's intended behavior with the [Chrony 4.9 manual](https://chrony-project.org/doc/4.9/chrony.conf.html), [FAQ](https://chrony-project.org/faq.html), [NTPsec manual](https://docs.ntpsec.org/latest/ntpd.html) and [pinned NTPsec loop filter](https://github.com/ntpsec/ntpsec/blob/61eaa902b90e374698c1b4e380b0f27ed6632c65/ntpd/ntp_loopfilter.c). Do not translate a sample `makestep` directive into a maximum security bound.

Starting evidence: NTPsec's ordinary panic threshold is 1,000 seconds, separate from its 128 ms step threshold and startup exception. Chrony exposes different slew, step and maximum-change controls. Investigate smaller automatic bounds and a 1,000-second comparison case before considering the user's tentative 12-hour ceiling. The user's “or smaller” leaves the final value open.

Record an upstream discrepancy: rendered NTPsec configuration documentation reports 900 seconds for default stepout, while the inspected loop-filter snapshot defines `CLOCK_MINSTEP` as 300 seconds. Preserve the pin and reconcile the actual version/configuration; neither value is a NevroTick requirement. Also examine `-g` state-machine consumption rather than assuming it is a persistent Windows Service approval counter.

Deliver bounds for magnitude, rate, direction, age/uncertainty, cumulative absolute phase movement, exceptional count, boot/session recovery and holdover. Evaluate shared-path attackers controlling multiple plain replies. Show both malicious cases and a legitimate offline/RTC-drift case. A rate cap alone may permit cumulative corruption; a bound that rejects everything fails the legitimate-control requirement.

Ask David only after presenting measured options and their practical recovery differences. The resulting profile must remain visibly unauthenticated.

## 6. R-04 — default servers and the supplied NTS list

### Inspected discovery source

**Current collection — 28 November 2026:** the [dated NTS/Roughtime inventory](server-lists/2026-11-28/README.md)
captures all 113 NTS rows at `97a5116fc1a31c309b5d2bb79bab38863f3f8f09`,
plus pinned Roughtime lists and published keys/profile annotations. David's
direction is to collect servers now and retain the
[other eight audit topics for joint discussion](../tasks/development-backlog.md#joint-production-decisions--28-november-2026).
This does not adopt a default preset or close OPEN-CAT-02.

David supplied **[jauderho/nts-servers](https://github.com/jauderho/nts-servers)**. The earlier inspected snapshot was **`90269c99d9c247a1a42659521c20dfa1e430202f`**, committed 26 October 2026; its evidence is retained here:

- [README at the inspected revision](https://github.com/jauderho/nts-servers/blob/90269c99d9c247a1a42659521c20dfa1e430202f/README.md).
- [nts-sources.yml at the inspected revision](https://github.com/jauderho/nts-servers/blob/90269c99d9c247a1a42659521c20dfa1e430202f/nts-sources.yml).

The directory explicitly disclaims endorsement. We inspected its data; no bundled scripts were run and no connectivity or load test was performed. Do not make runtime configuration depend on automatic fetching of this mutable third-party repository. Do not copy its broad mixing statement into the protocol contract: NevroTick's isolated helper role and selection policy have their own specification.

### Proposed shortlist — qualification pending

| Operator | Candidate identity | Evidence already found | Remaining gate |
| --- | --- | --- | --- |
| Cloudflare | `time.cloudflare.com` | Operator documents NTS at this hostname and explicitly says its time service does not smear leap seconds | Review incorporated use terms for distribution/load; anycast association changes, negotiated targets, actual trust/AEAD compatibility and regional reachability |
| Netnod | `nts.netnod.se` | Operator offers free NTS worldwide at this identity | Qualify current leap policy, permitted default-client load/polling and anycast behavior |
| PTB | `ptbtime1.ptb.de` | PTB documents free NTS without registration on its public time servers | Qualify selected endpoint, leap behavior, traffic policy and distributed-default suitability |
| SIDN Labs / TimeNL | `ntppool1.time.nl` for research | Operator recommends this production family; main service documentation states no leap smearing | Vendor/default use needs prior arrangement and an assigned name where required; no invented NevroTick name may ship |

These represent four candidate operators. They do not establish independent reference chains, implementations, routes, certificate authorities or failure modes. Additional addresses from one provider are availability alternatives, not extra independent votes.

Primary operator sources:

- Cloudflare: [NTS](https://developers.cloudflare.com/time-services/nts/), [NTP/leap policy](https://developers.cloudflare.com/time-services/ntp/), [terms entry point](https://developers.cloudflare.com/time-services/tos/).
- Netnod: [NTS service](https://www.netnod.se/nts/network-time-security), [free time services](https://www.netnod.se/free-time-services), [source-diversity guidance](https://www.netnod.se/blog/best-practices-connecting-ntp-servers). The guidance article is historical advice, not a current endpoint qualification certificate.
- PTB: [public NTP/NTS service](https://www.ptb.de/cms/ptb/fachabteilungen/abt9/gruppe-95/ref-952/zeitsynchronisation-von-rechnern-mit-hilfe-des-network-time-protocol-ntp.html), [technical background](https://www.ptb.de/cms/ptb/fachabteilungen/abt9/gruppe-95/ref-952/zeitsynchronisation-technische-hinweise.html). Do not infer current software versions from historical text.
- TimeNL: [production and experimental NTS endpoints](https://nts.time.nl/), [service, vendor and leap policies](https://time.nl/index_en.html).

Do not select Ubuntu's distro-only endpoints for NevroTick merely because they appear in the list. TimeNL's `nts1.time.nl` is experimental, and its main FAQ describes `any.time.nl` as an experimental anycast testbed; prefer the provider's production family when researching a shipped preset.

### Pool and default-profile resolution

The NTP Pool preference is recorded, but Pool service is plain NTP and a shipped default needs an allocated vendor zone. See [authentication](https://news.ntppool.org/docs/authentication/) and [vendor policy](https://www.ntppool.org/vendors.html). The recommendation is NTS for normal operation and Pool for the deliberate plain profile/helper role. If David wants Pool-only as the primary default instead, present that explicit DEC-5 change and consequences. Do not infer it from the provider name or treat the supplied NTS list as approval of the four-host shortlist.

Produce one admission record per selected provider: official identity and ports, operator/reference dependencies, geographic suitability, permission/terms and date, leap/smear policy and its operator/configuration provenance, separately recorded announcement behavior, DNS/delegated endpoint rules, normal/burst/KoD limits, TLS/AEAD/Windows-verifier behavior, observation environment and open conditions. V1 requires admitted unsmeared-UTC provenance; unknown or smeared scale is ineligible, but an unsmeared provider's absent/unknown announcement behavior is not a scale failure. NTS, LI=0 and agreement alone do not prove scale. Apply bounded backoff and provider restrictions. Do not freeze IP addresses or treat two rotating Pool results as assured independent operators.

### Bounded V1 composition review — 1 December 2026

[OD-23 §27.1](nevrotick-owner-decisions.md#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026)
selects a bounded review of the intended default and complementary reserve
population. Produce the [existing catalogue task's admission/scenario
table](../tasks/server-catalogue-and-statistics.md#bounded-v1-default-and-reserve-composition--1-december-2026)
with operational primary/fallback references, documented physical reference
sites, known overlapping dependencies, evidence/review dates and unknowns.
Administrative operator grouping still governs votes; shared-risk labels address
different fault assumptions. Country, ASN, stratum or agreement alone does not
establish reference independence. One incident affecting several groups consumes
that many faulty groups in a count model, including invalid evidence retained
across the acquisition window.

A curated set and reserve order is the simple V1 baseline; a new runtime graph,
generalized fault-family evaluator, continuous observer or game solver is not
required. Five qualified NTS groups remains the recommended target, with no
admitted membership or new numerical fault guarantee. Reserve promotion must
obey OPEN-CAT-02/OD-03 and acquire fresh evidence; old success statistics provide
no vote. Review the bounded shipping candidates rather than making all 113
discovery rows a new release audit. The [deferred-clock
plan](plans/post-v1-deferred-clock.md) retains later ordinary assurance work next
to Khronos/Ananke; it changes neither existing recovery duties nor current
source admission/qualification gates.

**Seven-candidate operator-document refresh — 7 December 2026:** the
[bounded catalogue task matrix](../tasks/server-catalogue-and-statistics.md#seven-candidate-operator-document-refresh--7-december-2026)
now records only the reference and site claims supported by reviewed operator
pages for the existing four ordinary candidates and three complements. TimeNL
identifies `ntppool1`'s Galileo/GPS primary, DCF77/rubidium secondary and
Arnhem site; Netnod documents separate NTS KE/timestamping roles without
identifying the selected generic backend; PTB describes GPS-independent
UTC(PTB) atomic time; Cloudflare's older account leaves its upstreams unnamed.
The task also retains NTP.br, Paris and MBIX limits and conditional PTB/TimeNL
and Cloudflare/MBIX shared-event arithmetic. This source refresh selects no
default, grants no provider admission and proves no physical resilience.
Resolve operator terms, active references/sites, leap/scale, selected trust,
membership/revision and reserve authority before the dependent preset claim.
No time-server probe or provider outreach ran.

### R-04 preset admission and consumer closure — 26 November 2026

**Roster-capacity refinement — amended 2 December 2026:** apply OD-23 and architecture §7.2.2's conditional bound `n >= max(max(q,2)+F+O, 2*F+O+1)` when qualifying the candidate preset. For q=3/F=1/O=1, five qualified groups satisfy counts both with a faulty responder (W=4/A=3) and with a silent faulty group (W=3/A=3), assuming compatible admitted honest evidence. Neither provider admission, fault-model selection nor useful UTC enclosure follows. Preserve the shortlist as discovery evidence. Freeze finite authorized default/reserve composition, permitted contact and separate membership transition, fair progressive exploration, useful lost-quorum acquisition, freshness/retirement and actual-work bounds, without using agreement with incumbents to select membership. R-04/OPEN-CAT-02 retains admission and automatic replacement decisions.

**Disposition:** OD-03's exact shipped role split and OPEN-CAT-02's preset binding
and replacement scope remain open. The source/default owner next prepares one
decision package using the provider records above and the
[R-02 population/freshness table](#r-02-decision-and-consumer-closure--26-november-2026).
Reuse the catalogue task's [OMI-R01 and OMI-R05 controls](../tasks/server-catalogue-and-statistics.md#72-retained-scenarios-under-existing-owners)
before the dependent preset/schema/source-policy freeze or shipped-profile claim.

| Existing owner and deliverable | Independent useful and refused behavior | Exit and consumer |
| --- | --- | --- |
| OD-03/R-04: propose the normal, deliberate plain and bootstrap roles, with provider permission/terms and any required Pool vendor allocation; retain explicit unresolved options for David. | A qualified profile uses its permitted providers with the correct authentication and scale labels. An unallocated vendor name, unqualified shortlist or helper cannot silently become the normal authenticated default. | Record the owner decision and qualified provider matrix before publishing a settled default. Profile support and controlled fixtures can proceed under their own existing authority. DEC-5/7/8 and OPEN-6/8 remain controlling. |
| OPEN-CAT-02/R-04: identify whether reviewed preset membership lives in catalogue C or separately authorized policy, its stable-identity/revision binding, and whether automatic replacement exists. | Reorder the same catalogue and add valid unselected entries: approved membership and ordinary traffic remain unchanged. On selected-operator loss, perform only explicitly authorized bounded replacement or report insufficient availability; preserve continuing provider/retry restrictions. | The actual catalogue/policy/acquisition consumers enforce the accepted binding and replacement scope. OMI-R01 and DATA-03/04/06/17/20 own the checks; catalogue size supplies no activation or traversal permission. |
| R-04 with OPEN-CAT-02 and applicable TA-W02/06: produce the usable-group matrix after operator/dependence, profile, roots, scale, use permission, transport/family and evidence filters. | Sufficient independently evidenced groups remain useful beside one fewer group represented by extra aliases, roots or transports. Cross-protocol overlap and bootstrap ancestry do not add votes. | OMI-R05 evidence joins the accepted R-02 profile at the real eligibility consumer before a usable/shipped-preset claim. Documentary keys, directory entries and dated service descriptions remain discovery evidence, with refresh/withdrawal routed through OPEN-CAT-03. |

Record exact provider evidence dates, accepted scope, enforcing consumer and
unqualified cells in the existing catalogue/source task. A completed admission
worksheet does not prove live interoperability or production source eligibility.
This card selects no default, new provider, replacement policy or public-server
probe. Development §7 separates the next source child from blocked physical-reference qualification.

## 7. R-05 — Windows trust with a wrong system date

**V1 trust direction settled — 1 December 2026:**
[OD-04 §6.9](nevrotick-owner-decisions.md#69-strict-windows-native-certificate-trust-for-v1--1-december-2026)
and [architecture §18.7.2](windows-time-architecture.md#v1-windows-native-strict-trust--1-december-2026)
select native Windows chain/revocation evaluation, leaf/intermediate revocation
with root trust/distrust retained, and strict refusal on unusable required status.
Current usable authenticated cached evidence may satisfy the same policy;
unknown/offline/stale evidence cannot be relabelled as non-revoked. The
[existing crypto continuation](../tasks/s0.1-crypto-feasibility.md#v1-strict-windows-trust-acceptance--1-december-2026)
owns exact service/evidence/freshness/native-work and consumer qualification.
OPEN-8/R-05 remains open for those results. This settles the policy direction,
not a production adapter, generic egress permission or remote publication bound.
OneCRL/CRLite remains post-V1 under the existing TRUST-0 plan.

**Selected item-4 continuation — 29 November 2026:**
[OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026),
[NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
and [TA §4.7](../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026)
select brokered Roughtime coarse restoration followed by ordinary strict Windows
PKI/NTS. Whole-interval isolated PKI from §§9.1–9.5 remains a separately chosen
alternative, not a universal V1 prerequisite. The direct profile must qualify
its bounded-error restoration and actual ordinary verifier/service context;
setting one clock point proves no interval-wide certificate or status validity.
It selects no softer revocation, alternate roots, date range or numeric effect
limits. Host error, supported true date, checked conversion and broker authority
remain distinct. The 1 December amendment above settles strict trust/offline
behavior; exact context/currentness enforcement and floor-supersession choices,
native fixture admission and complete qualification remain open.

TA-W07 retains OPEN-8 and its historical Windows evidence/budget under current
development §7. Historical point and interval fixtures are not qualification of
this newly selected path. Required identity, chain, revocation and status policy
still apply after coarse restoration; no date-search loop may erase another
trust/name/revocation failure. If NTS remains unavailable, retain justified
approximate time and report precision pending under R-02; do not undo or repeat
the coarse effect merely to obtain TLS success. Isolated alternatives retain
their fresh verification/session and whole-interval evidence requirements.

Qualify the exact Rust TLS provider, verifier, native dependencies and selected Windows service context. A provisional time argument does not establish that every Windows trust/revocation operation uses that time.

Document trust-store ownership, enterprise policy and explicit distrust, chain/hostname/EKU/algorithm checks, known-revoked versus unknown status, offline semantics, validity at candidate time, Windows API date range, resumption isolation and cached-association policy. Trace direct and delegated DNS/AIA/CRL/OCSP/network work, redirects and native cancellation/resource ownership. Preserve the existing conditional ASVS retrieval analysis.

**8 November retrieval refinement:** record the selected wrapper's actual
handling of `CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL` separately from
`CERT_CHAIN_REVOCATION_CHECK_CACHE_ONLY`; the first does not restrict revocation
retrieval. Record `dwUrlRetrievalTimeout` and whether
`CERT_CHAIN_REVOCATION_ACCUMULATIVE_TIMEOUT` applies to cumulative revocation URL
retrieval. Per-URL or cumulative revocation retrieval limits and an application
timeout do not prove an overall native-job bound. See the
[Microsoft API contract](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain)
and [research disposition](supporting-reviews/windows-os-integration-risk-research.md#43-certificate-time-retrieval-and-timeout-settings-are-not-one-switch).
Pair cold/missing/stale cache, wrong system date and prohibited/redirected
retrieval with a permitted chain and usable admitted cache/network path. Observe
direct and delegated traffic and preserve unknown/refused status accurately.
This refines OPEN-8/CRYPTO-04 and CHECK-8/9/26/27; it selects neither blanket
offline operation nor softer revocation policy. If the chosen wrapper cannot
express the required policy, its existing admission gap remains open.

### Supplementary certificate distrust after V1

**14 November owner deferral; scheduling amended 29 November:**
[OD-20](nevrotick-owner-decisions.md#24-od-20--supplementary-certificate-distrust-after-v1)
defers [TRUST-0 / NV-TRUST-001](plans/post-v1-certificate-distrust.md) until after
actual V1 release. Under [OD-16 §20.4](nevrotick-owner-decisions.md#204-nts-pool-srv-first--29-november-2026),
it is third, after NTS-SRV-C01 and MATH-C01 and before multithreading. Both OneCRL and CRLite are
planned; root removal/distrust-after policy is a separately identified gap.
Current V1 OPEN-8/CRYPTO-04 and CHECK-8/9/15/26/27 duties remain at their existing
gates. Do not pull supplemental-feed implementation or its native campaigns
forward into V1, or treat the deferral as permission to weaken those duties.

At future TRUST-W01, the [existing crypto coordinator](../tasks/s0.1-crypto-feasibility.md#post-v1-certificate-distrust--trust-0-14-november-2026)
must recheck the released verifier and upstream formats/authorities, distinguish
strict failure behavior from data freshness, freeze signed-data and wrong-clock
currentness rules, and identify the actual accepted-chain and association/send
consumers. Preserve fresh-data, unchanged-data, stale, uncovered, unenrolled and
revoked distinctions; define rollback/freeze detection and maximum reaction
delay without importing browser defaults. TRUST-C01 needs actual qualified
evidence or an explicit retained-gap disposition, not a written plan or an
assumption that Windows or Mozilla always updates first.

### Association and full-authentication lifetime

Track separately the latest accepted time observation, cookie receipt, C2S/S2C key establishment, original full certificate-authenticated handshake and applicable trust-policy revision. Packet/cookie renewal and resumed TLS cannot silently renew full-authentication age. [OD-04 §6.8, accepted 1 December 2026](nevrotick-owner-decisions.md#68-ordinary-nts-authentication-and-trust-lifetime--1-december-2026) selects the initial ordinary policy: 48-hour hard lifetime from the earlier original handshake bracket, full renewal targeted in 23–24 hours, a local trust grant of at most 60 seconds from assessment start and bounded/coalesced reassessment every 30 seconds. [Architecture §7.4](windows-time-architecture.md#74-nts-implementation-contract) owns the precise pause/retirement, replacement, consumer and initial S2.2 memory-only lifecycle contract; [OD-04 §6.8.1](nevrotick-owner-decisions.md#681-protected-selective-restoration--2-december-2026) separately selects protected V1 restoration through S2.3. Production issuer coverage, current-policy/evidence semantics, native work and actual runtime qualification remain open. Detection is not instantaneous merely because the policy has a revision; the local grant is not a remote revocation-publication/delivery guarantee.

[RFC 8915 §8.2](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.2) describes impersonation using a compromised cookie-encryption key, including an interception case not remedied solely by genuine-server rotation. [RFC 8446 §4.6.1](https://www.rfc-editor.org/rfc/rfc8446.html#section-4.6.1) recommends a cumulative lifetime bound for resumed key material. Conversely, [RFC 8915 §8.5](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.5) says original certificate expiry alone normally need not trigger KE; do not equate certificate `notAfter` with association expiry. Chrony 4.9's [manual](https://chrony-project.org/doc/4.9/chrony.conf.html#ntsrefresh) and [pinned default](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/conf.c#L286) give `ntsrefresh` as 2,419,200 seconds (four weeks). Record it in the port ledger as comparison evidence, not an adopted NevroTick constant.

CHECK-8/9/15 cases must keep protected UDP responses arriving while full reauthentication fails, policy changes or age becomes unknown. Verify the selected expiry/refusal behavior, genuine accepted-neighbor recovery, preserved observation timestamps and no plain-NTP downgrade. OPEN-8/R-05 owns implementation and qualification of the accepted ordinary policy; S2.3 selective protected association restoration is accepted for V1; freeze its actual construction, original-age/current-trust and cookie non-reuse evidence. TLS session resumption/cumulative resumed lineage remain a separate unselected choice and qualification gate.

Test wrong name, expired/future certificates, revoked intermediates, unavailable responders, untrusted roots and extreme date conversions with valid neighboring controls. Reconcile OPEN-8's previously pinned source lead against the actual selected version. If the necessary policy cannot be enforced, report the blocked path and alternatives rather than disabling checks. A residual-risk change requires an OD-04 decision card.

### R-05 ordinary and reused authentication closure — 26 November 2026

**Disposition:** OPEN-8/CRYPTO-04 remains open. Security/protocol/platform owners
use the [existing crypto lifetime card](../tasks/s0.1-crypto-feasibility.md#deferred-nts-authentication-lifetime--r-05)
and [ordinary S2.2 composition](../tasks/engine-transport-pilot.md#ordinary-full-nts-composition--s22-preparation-5-november-2026)
to implement and qualify the reached provider and the ordinary lifetime/local
trust policy accepted on 1 December under architecture §7.4. Ordinary runtime
use remains gated on actual issuer/consumer and native evidence. Selected V1
protected restoration is an additional S2.3 obligation; TLS session resumption
is a separate unselected choice.

| Existing dependent stage | Next bounded deliverable | Useful/refused controls and exit |
| --- | --- | --- |
| S2.2 ordinary association, OPEN-8 | Implement the accepted 48h/24h/60s/30s contract with distinct age/evidence origins, Engine-issued scoped authority and narrow Windows observation/cleanup ownership. Freeze actual profile/input coverage and native bounds; bind original authentication and current trust/source/algorithm decisions to the association and actual consumers. | Genuine current authenticated traffic remains usable. Failed replacement cannot extend age; a benign pause may recover on fresh qualified assessment without new TLS or resurrecting exchanges. Hard expiry, compromise and initial lifecycle discontinuities retire authority. Check late jobs, send/commit/delayed consumers and preserved observation history. CHECK-8/9/15/26/27 require actual provider/runtime evidence; the values alone do not close the gate. |
| S2.3 protected selective association restoration (accepted V1), OPEN-8 with security/mandatory-state owners | Implement OD-04 §6.8.1: exact committed authenticated encrypted purpose-specific checkpoint, original full-authentication age upper bound, current strict Windows trust/source/algorithm/destination/custody, and OD-04 §6.1 cookie non-reuse across crash cuts. Unknown original age requires fresh strict KE where permitted; RTC alone is not age proof. Full renewals forbid resumption; TLS session resumption/cumulative resumed lineage are a distinct unselected choice. | Compatible admitted restoration and genuine full reauthentication succeed beside unavailable/stale/substituted/revoked state, unknown original age and ambiguous cookie use; never resurrect possibly consumed cookies. New queries receive fresh UIDs; old trust grants, outstanding exchanges and extra correction authority are not restored. CHECK-8/9/15 and applicable storage checks close only on the implemented selected path; optional-secret-storage/native gates and independent mandatory obligations remain. |
| R-05/CRYPTO-04 verifier and native retrieval, OPEN-8 | Implement OD-04 §6.9's strict Windows profile with exact provider/graph/service context, checked dates, accepted-path evidence and finite freshness/retrieval/work bounds. Keep original authentication validity distinct from current revocation; unsupported or unknown required outcomes refuse at consumers. | Use the crypto strict-profile matrix: usable current cache beside unavailable/stale status, revoked leaf/intermediate, identity/usage/root failures, original leaf expiry versus later revocation, late jobs and prohibited direct/delegated retrieval. Observe actual validation, traffic and retirement; application timeout alone is insufficient. CHECK-8/9/15/21/26/27 remain open until the candidate qualifies. |

Keep three authorities separate in the completion record. R-02/R-05 qualify
NTS date/era/floor recovery and authentication. The
[TUF updater contract](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
owns independent update-freshness admission. The
[wrong-clock/offline activation matrix](windows-time-signing-guide.md#51-wrong-clock-and-offline-activation-matrix)
owns actual Windows package/helper/PKI behavior. Qualification or supersession
in one path does not approve another path's time, trust or effect. Supplementary
distrust remains post-V1 under OD-20; the current V1 duties and execution holds
are unchanged.

<a id="8-r-06--signing-eligibility-and-initial-openpgp-releases"></a>

## 8. R-06 — signing eligibility and complete artifact coverage

### Accepted owner policy to preserve

**Current direction:** prepare the complete hardened MSIX, including services, for
direct distribution under OD-05 §7.9. Follow [plan §7](plans/windows-msix-store.md#7-bounded-continuation-and-existing-acceptance-owners):
source/design and resource/package preparation continue while signing is deferred;
actual signed/distributed trust, compatible image policies and lifecycle evidence
precede broad release. Store publication is rejected. R-06
supplies package/publisher identity, approved-release/helper binding, exact
dependency/catalog inventory, wrong-clock/offline trust conditions and truthful
capability justification to the existing W11 task; do not create another survey.

The [release policy](release-policy.md) now supplies the source-based operational
draft for stable support, backports, withdrawal, compatible corrective releases
and compromised publication authority. Its support baseline remains proposed;
account readiness, real access/recovery rehearsals and installed-state/native
evidence remain open. Continue through
[W11 task §4.21](../tasks/windows11-integration.md#421-release-operations-integration--4-november-2026)
and OPEN-11/14 instead of repeating the release survey. This common operational
work applies to the selected direct route, including later package/inner-file signing
capability; it is not limited to a later MSI route.

**8 November owner amendment:** [OD-05 §7.7](nevrotick-owner-decisions.md#77-sign-every-supported-shipped-artifact--8-november-2026)
requires signatures on the package and every supported shipped artifact,
including nonbinary files. The unsigned-MSI/OpenPGP permission is superseded.
Use the [canonical format/inventory procedure](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory).
SignPath Foundation's publisher display remains acceptable; its eligibility may
matter for inner files on MSIX as well as a later selected MSI. Missing production
capability blocks release, not independent source preparation. **David Osipov**
approves releases; research supplies no submission/signing/publication authority.

The later [OD-05 §7.8](nevrotick-owner-decisions.md#78-signpath-and-interim-self-signed-msi--8-november-2026)
accepts interim self-signed MSI if MSI delivery is selected. Use
[signing guide §7.1](windows-time-signing-guide.md#71-interim-self-signed-msi-profile)
to resolve approved-key custody, controlled-verifier versus clean-machine trust,
the existing helper/loader admission dependencies and later signer migration.
Missing public CA trust alone is accepted for this named profile; missing
required signatures, invalid identity or another required-control incompatibility
is not waived. No consumer certificate import or new custom verifier is adopted.

### Research questions

1. How do the provider's current terms treat a Rust port of Chrony, third-party/native payloads, the first-release condition and proprietary NevroTick brand assets? The current [SignPath conditions](https://signpath.org/terms.html) are labelled Draft. Give supported interpretations and questions for later authorized clarification; do not assert approval or rejection or change the artwork licence.
2. Which actual shipped formats require individual signatures, which expected project/upstream issuer satisfies each row, and what supported production provider/tool profile can create and verify them? Include nested/stream PE, existing signable scripts/data and packages; keep unavailability distinct from true format non-applicability. Do not introduce new scripting or data envelopes to create signing work.
3. Does the actual directly distributed artifact preserve all required inner signatures and admitted component identities? Qualify package/catalog trust and embedded/per-format signatures independently, with missing, wrong-signer, modified and healthy controls. A generic trusted signature or catalogue count cannot answer this; requalify assumptions that previously required Store signing.
4. What minimum signing/submission custody, expiry/revocation, access-removal and rotation process can David operate for the actual signer roles? Preserve approved upstream signatures and qualify wrong-clock/offline verification. Prepare the process without generating/exposing keys or reusing a personal Git commit key.
5. How does inside-out signing bind approved source/build, final metadata, exact signed members, submitted/delivered package and protected installed paths to maintenance and anti-downgrade policy? If MSI is later selected, qualify its actual cabinet/stream/custom-action and lifecycle relationships under the same signature requirement.

Deliver the next bounded W11-W10/S6.4 CHECK-18/23/26 evidence card for the selected
route, with signature coverage, correct signer/bytes, tamper, missing/removed
signatures, stale/mismatched manifest, nested-payload substitution and valid
controls. Missing required signatures/provider capability remains release-blocking;
the historical OpenPGP-only profile cannot close it. Runtime DLL protections,
ACLs, native mitigations and licence obligations remain mandatory.

Primary references and their limits are maintained in the [signing guide](windows-time-signing-guide.md#9-sources-and-related-documents), including Microsoft per-format/Store guidance and SignPath's reference. Unsigned/test-signed laboratory artifacts do not qualify production signatures.

Do not add a second application package, bespoke privileged updater, provider
application, paid subscription or OS-protection bypass as a side effect of this
research. The accepted TUF-authenticated direct-MSIX updater follows
[architecture §19.8](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
and requires the selected complete lifecycle and surviving-recovery qualification.

## 9. R-07 and R-08 — exception decisions and remaining platform work

For OPEN-7/13, [W11 §4.31](../tasks/windows11-integration.md#431-clock-correction-limits-preparation--5-november-2026)
assigns precise-API conversion/quantization, active-delivery/power mapping and
actual stop/native-work/recovery evidence to existing owners. Retain censored
and failed recovery observations; measured maxima do not establish hard expiry.

For every relevant ASVS requirement, separate literal applicability, native adaptation, implementation, observation and unresolved exception. Bring David individual evidence-backed decisions about hardware-backed isolation, authentication/revocation semantics, in-use secrets, logging, delegated retrieval or plain-NTP assurance. No blanket L3 acceptance has been granted.

Continue the existing phase-specific investigations for account/token/DACL separation, race-safe IPC, real Windows rate/step/leap semantics, recovery after process death, exact supported builds, installer-tool terms, native resource budgets and complete MSIX feasibility. Propose a decision only when an actual tradeoff remains after authorized investigation. Keep full UI qualification deferred at the UI-M0 reentry triggers; completing a fixture prototype closes no later accessibility gate.

For OPEN-7, apply the selected [Windows leap contract](plans/leap-second-policy.md#6-windows-contract-and-limits)
through W11-W02/S0.4/P4. The open evidence now concerns supported-build process
presentation/conversions, actual kernel knowledge and event behavior, finite
guard/cancellation/recovery bounds and clock ownership. Do not reopen an extra
event scheduler or change global OS leap state to make a test pass. Observe
OS-handled, absent and unexpected events of both signs, including no extra
correction when the measured residual is zero, lost acknowledgements and fresh
reacquisition. Timer expiry or kernel event execution is not an acknowledged
broker effect. No reviewed API documentation or portable fixture closes this
native gate.

For native mitigations, follow [architecture section 15.4](windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission) and [hardening section 6.4](windows-time-development-hardening.md#64-per-process-mitigation-qualification). Resolve the actual SCM child-policy installation/readback/denial path, required startup failure and ownership-aware recovery, exact native-provider compatibility, and standalone-helper versus MSI DLL hosting. Strict CFG and CET strengthening remain separately qualified candidates. Do not replace the two-service topology, introduce a launcher or silently modify host policy to close an evidence gap.

## 10. Required output and completion criteria

Return:

1. A finding table mapping each research question to evidence, limitations, recommendation, affected gate and owner.
2. Source pins and current provider policies; disclose contradictory documentation and any unavailable runtime environment.
3. Proposed exact changes to the canonical docs, preserving existing identities and amendment history.
4. Concrete OD-04 decision cards only for choices that need David; report provider approval separately.
5. A bounded next implementation/experiment stage with independent valid/hostile expectations, environment, limits, cleanup and observable exit.

An independent reviewer should assess the changed proposal. Review agreement accepts no residual risk and proves no native test. Leave unavailable tests incomplete. Continue unaffected work while a dependent decision remains open.

**Success:** the next implementer knows the owner of every changed rule, the exact unresolved fact, the evidence required to resolve it, and the effect that must remain disabled until that gate passes. Do not declare the whole product ready merely because this research is complete.
