# Chrony and NevroTick Core/Engine: deviations and completion work

**Reviewed 14 December 2026 (Asia/Tbilisi).** This completes the documentation
handoff requested in “Compare Model Efficiency”. It preserves verified reasons
for deviations, useful implementation ideas, unresolved choices and the work
needed to justify or repair them.

**Inspected source:** NevroTick
[`e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b`](https://github.com/DavidOsipov/NevroTick/tree/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b)
and the accepted Chrony **4.9** baseline
[`8df4f1263e206585e6c4e61352d042c2dd12916a`](https://github.com/mlichvar/chrony/tree/8df4f1263e206585e6c4e61352d042c2dd12916a).
This is a pinned comparison, not a claim about every later Chrony version.

## Conclusion and evidence limits

NevroTick contains worthwhile checked-coordinate, ownership and transactional
history work. Several departures are deliberate adaptations to its resource,
Windows and authority contracts. Other departures remain unfinished policy or
integration. **The evidence does not establish that NevroTick synchronizes a
physical clock more accurately, more reliably or more efficiently than Chrony.**

Two controlled comparisons execute selected original Chrony C routines against
independent mathematical models of NevroTick's rules. Both reproduced during
this review. They establish specific behavioral differences. They do not execute
the current Rust path, a complete daemon, a network measurement or a Windows
clock. Source inspection and dated task receipts have their own narrower scopes.

The [owner decisions](../nevrotick-owner-decisions.md),
[architecture](../windows-time-architecture.md),
[current development continuation](../plans/development-plan.md#current-v1-continuation)
and existing tasks retain authority. The rows below are review identifiers, not
new serial phases or authorization to change product policy. Historical proof,
coverage, mutation and native receipts remain tied to their original inputs.

## Deviation register

| ID | Verified difference or unfinished boundary | Reason and present disposition | Existing execution owner |
| --- | --- | --- | --- |
| CHR-D01 | Exact Q33 phase, exact midpoint/duration boundaries, checked conversions and arithmetic enclosures surround floating fitting. | A deliberate representation/contract adaptation. Preserve the sign and unit boundaries; measure accepted-domain coverage and cost before claiming numerical or performance superiority. | [S1.2](../../tasks/s1.2-regression-readiness.md#chrony-regression-follow-through--14-december-2026), CHECK-7/25. |
| CHR-D02 | Invalid append preserves committed history; exclusive preparation stages the decision before consuming publication. Chrony resets its statistics on nonincreasing sample time. | S1.2 explicitly rejected importing that destructive raw-input side effect. Preserve failure atomicity and require the real receiver's final continuity guard. This is a scoped engineering guarantee. | [S1.2](../../tasks/s1.2-regression-readiness.md#chrony-regression-follow-through--14-december-2026) and [Engine](../../tasks/engine-transport-pilot.md#chrony-engine-follow-through--14-december-2026). |
| CHR-D03 | Chrony retains up to 64 fitted observations plus earlier runs-only observations; NevroTick bounds the combined store at 64. The strict runs threshold itself is shared. | The smaller store follows the existing resource contract. The controlled trace changes the chosen fit, so the cap is not an established accuracy optimization. Preserve it pending a bounded, evidence-backed comparison and contract review. | [S1.2](../../tasks/s1.2-regression-readiness.md#chrony-regression-follow-through--14-december-2026), REQ-8/14 and CHECK-7/20/25. |
| CHR-D04 | Current conditioned agreement projects the newest raw observation using the fitted rate. Chrony selects a retained raw observation by its aged root distance. | The original fixture slice explicitly excluded automatic best-anchor selection. This is unfinished policy/caller work, not evidence that the newest anchor is optimal. Keep the fitted tracking estimate distinct. | [S1.3](../../tasks/s1.3-source-selection-readiness.md#chrony-selection-follow-through--14-december-2026), CHECK-7/8/14/25. |
| CHR-D05 | NevroTick refuses disconnected maximum-agreement regions and requires a common witness; Chrony's sweep can span tied components before candidate membership checks. | Amended OD-23 explicitly preserves NevroTick's rule. Keep it and quantify its availability/holdover cost. Refusal alone proves neither physical UTC correctness nor that Chrony's alternative is defective. | [S1.3](../../tasks/s1.3-source-selection-readiness.md#chrony-selection-follow-through--14-december-2026), amended OD-23. |
| CHR-D06 | NevroTick quality takes explicit declared prior-frequency/capture limits. Its Windows startup uncertainty remains unqualified. | Correct the earlier description of Chrony: zero frequency estimate is accompanied by nonzero 2,000 ppm uncertainty. Neither copying that number nor accepting a numeric declaration supplies Windows evidence. | [Engine](../../tasks/engine-transport-pilot.md#chrony-engine-follow-through--14-december-2026) and [W11](../../tasks/windows11-integration.md#chrony-startup-and-holdover-follow-through--14-december-2026), CHECK-7/11/14. |
| CHR-D07 | NevroTick already adapts distance-derived variance divisors. Equivalent automatic asymmetry and the complete reference delay/filter treatment are not established by the inspected path. | Complete the required V1 delay/outlier, physical-quality, bias and actual-consumer contracts. Alternative estimator/filter experiments beyond that baseline remain with MATH-0 after actual V1 release. Omission is not an improvement claim. | [Engine](../../tasks/engine-transport-pilot.md#chrony-engine-follow-through--14-december-2026), S1.2/S1.3, OD-18 and MATH-W01/W04/W05. |
| CHR-D08 | Finite phase, frequency-prior, achieved-baseline and settlement children exist, but the complete production acquisition/selection/controller/polling loop remains open. Ordinary receiving still reaches `MappingUnavailable` after earlier checks succeed. | Preserve the implemented children's exact receipts and complete their real consumers. Fixture progress cannot establish a functioning production clock loop or end-to-end parity. | [Current §7](../plans/development-plan.md#current-v1-continuation): S2.1/S2.2, S1.2/S1.4, W11-W01/W02 and existing P4/S4 owners. |

## Useful design work to retain

### Checked coordinates and explicit uncertainty

The [conditioned projection contract](../../tasks/s1.2-regression-readiness.md#project-a-committed-fit-to-a-common-instant--13-december-2026)
retains exact midpoint and phase coordinates, forms small elapsed differences
before floating conversion, and keeps positive phase meaning Windows is behind.
Its [fitted-mean error](../../tasks/s1.2-regression-readiness.md#fitted-phase-uncertainty-at-a-common-instant--13-december-2026)
and arithmetic enclosure are distinct from network delay, physical clock aging
and a justified UTC-error envelope. That separation prevents one quantity from
silently authorizing claims that belong to another consumer.

This is a concrete contract benefit, not evidence of smaller physical error.
Narrow arithmetic admission can also reduce availability. Future comparisons
must count valid-input refusals, bound width, work and storage as well as the
error of accepted outputs. Sign conversion remains essential: Chrony's source
statistics use positive-local-fast, unlike NevroTick's public positive-behind
phase; see its [storage convention and accumulation](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L150-L164).

### Transactional history and real consumer authority

[`PreparedConditionedAppend`](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/time-core/src/conditioned_fit/history.rs#L525-L635)
holds exclusive history ownership, exposes the staged inputs for checking and
consumes itself on commit. Numerical refusal preserves old rows and reports.
The [earlier caller findings](../../tasks/s1.2-regression-readiness.md#caller-findings-that-constrain-the-next-slice)
specifically reject copying Chrony's
[reset on nonincreasing time](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L291-L309)
into raw-input admission.

Preserve that design. It gives the receiving owner a place to recheck current
clock revision, source/trust/date/scale/quality, original receipt age and
withdrawal immediately before publication. The numerical type does not supply
those production facts. Similarly, acknowledged correction feedback and
distinct monotonic/active-awake coordinates are useful Windows adaptations;
their live native composition still needs its existing qualification.

## Controlled comparison 1: retained decision history

Chrony's [runs test](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/regress.c#L157-L320)
and NevroTick's
[conditioned runs test](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/time-core/src/conditioned_fit.rs#L1988-L2055)
use the same strict-sign rule over the shared supported range: an adjacency
involving zero begins a new run, and acceptance requires `runs > critical`.
Do not describe this as a changed threshold or a `>=` versus `>` difference.

The difference is retention. The [original S1.2 contract](../../tasks/s1.2-regression-readiness.md#caller-contract-to-finish-before-source-activation)
deliberately uses `m + n <= 64` for auxiliary and fitted observations. Chrony's
[history manager](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L270-L309)
can preserve additional rows for testing the fitted line. The reason is a
documented resource bound; no measurement established that this bound is the
best accuracy/resource tradeoff.

The [complete 66-observation input](chrony-comparison-2026-12-14/history-66.csv)
uses one-second spacing and equal weights. Its phase unit is `2^-20` seconds.
Start with `+1, -1`; for the next 64 multipliers use `+1` at zero-based indices
divisible by five and `-1` elsewhere. The minimum is six, maximum fitted count
64, and asymmetry correction is absent. The same original
`RGR_FindBestRegression` routine is called under both retention policies;
independent exact-fraction arithmetic checks the selected length and slope
through warmup.

| At observation 66 | Earlier decision rows | First runs/critical value | Selected fitted rows | Fitted rate, ns/s |
| --- | ---: | --- | ---: | ---: |
| Chrony retention | 2 | 28 > 27: pass | 64 | -1.7029898507254464 |
| NevroTick retention modeled | 0 | 26 = 26: fail | 30 | -5.09192071051168 |

Both preserve the largest available fit through observation 65. The modeled
64-slot policy eventually passes with 25 runs over a 60-row decision window,
whose critical value is 24. The approximately **3.389 ns/s** rate difference
establishes non-equivalence; it does not identify the better estimate of UTC.

**Required next observation:** use the actual conditioned Rust history with
valid original contexts, unique keys, exact increasing midpoints and quality
inputs yielding equal divisors. One phase unit is 8,192 Q33 ticks, or
`8,192 * 10^9` in the corrected phase numerator. Record all warmup transitions,
the capacity edge, returned indices/rate and any real admission refusal. The
30-row outcome remains a prediction until that Rust path executes. Any proposed
additional retention must preserve a reviewed finite bound and publication
atomicity; this review does not widen the product's store.

## Controlled comparison 2: disconnected agreement

Chrony's [source comment and endpoint sweep](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sources.c#L1207-L1349)
explain how tied maximum-depth regions can produce an enclosing interval.
Candidate membership subsequently checks containment in either direction.
NevroTick's [selector](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/time-core/src/selection.rs#L797-L817)
requires a unique maximum component and common witness.

For distinct source labels reporting `[0,10], [0,10], [1,2], [4,5]`, two
separate triples agree. Chrony's envelope spans `[1,5]`, admitting all four
under its containment rule at this stage. NevroTick refuses the ambiguous
maximum. Under current `q=3, W=4`, the population/count requirement is three;
having two qualifying regions still does not establish a unique common choice.

The finite experiment enumerates every multiset of three, four or five
nonzero-width closed intervals with integer endpoints from zero through six.
Each label is distinct; identical intervals are allowed. Earlier source
eligibility is assumed, with no special trust/prefer/require options. The
Chrony side uses original comparator, sweep and membership sections with
`minsources=3`; the model applies majority, `q=3` and unique maximum support.
Those minimum settings act at different stages. Integer points and half-steps
exhaust the interval support cells for this domain.

| Interval-stage result | Cases |
| --- | ---: |
| Both accept with the same supporter membership | 49,690 |
| Chrony accepts and modeled NevroTick refuses | 11,538 |
| Modeled NevroTick accepts and Chrony refuses | 0 |
| Neither accepts | 4,299 |
| Total | 65,527 |

Of the differences, 11,454 have disconnected maximum regions meeting quorum;
84 have depth below three but enough Chrony candidates. The artificial grid
overrepresents ties and supplies no real-network refusal probability. Neither
subsequent combination, actual Rust selection, inner-Q33 enclosure nor clock
authority is exercised.

[Amended OD-23](../nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
explicitly retains the NevroTick policy. Test its genuine usefulness/refusal
and reacquisition behavior, including holdover duration and stale-source
changes. Preserve full pre-disagreement population, saved quorum and dissenters.
Do not change policy merely to reproduce Chrony's acceptance count.

## Anchor choice remains unfinished

Chrony [chooses the held sample](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L373-L402)
with the lowest root dispersion plus elapsed skew plus half root delay. Its
[selection projection](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L648-L687)
uses that **raw sample** and the fitted rate. It does not simply use the fitted
intercept as the selection center.

The current NevroTick fixture
[chooses the newest raw sample](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/time-core/src/conditioned_fit/history.rs#L1218-L1247)
and [forms its interval](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/time-core/src/conditioned_fit/history.rs#L1317-L1339)
at the requested time. The [original slice](../../tasks/s1.3-source-selection-readiness.md#next-bounded-slice-fixture-anchor-projection)
deliberately established same-history ownership and projection before automatic
anchor selection. This explains the implementation boundary, not its optimality.

Compare newest and minimum-aged-distance anchors under a latest-sample latency
spike, an old low-delay sample, persistent route change, expiration and chart
revision. Keep the fitted mean/error as a separate tracking output. An older
small-radius sample can be inapplicable after a path/context change; a good
least-squares mean alone is not a physical selection interval. Complete the
existing V1 contract before deciding on adoption or a bounded repair.

## Corrected startup uncertainty and path-bias scope

Chrony defines `WORST_CASE_FREQ_BOUND` as `2000 / 10^6` seconds/second and
[initializes](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L236-L247)
its frequency estimate to zero but frequency standard deviation/skew to that
nonzero bound. Its [frequency-range query](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L627-L641)
therefore starts at approximately **±2,000 ppm**. In its
[packet-quality calculation](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/ntp_core.c#L2190-L2199),
that half-width contributes 200 microseconds over a 100-millisecond local
interval. This is an uncertainty-growth illustration, not a measured Windows
bound or an assertion of ordinary one-sample startup selection. Normal Chrony
selection requires successful regression; its explicit tiny-`maxsamples`
fast-update mode is a separate exception.

The earlier “startup zero-skew” wording in the Engine quality comment, task
and port ledger was misleading and is corrected with this handoff. NevroTick
must still justify its own initial frequency, capture, mapping and aging terms
and their real consumers. Missing evidence cannot silently become zero. Keep
unknown/expired/withdrawn evidence distinct from a healthy bounded prior.

NevroTick's [conditioned window](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/time-core/src/conditioned_window.rs#L840-L863)
already calls `WindowVarianceDivisors::derive` on the current peer distances;
the weighting work must not be described as absent. Chrony's
[asymmetry and weighting code](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sourcestats.c#L422-L562)
and [4.9 configuration manual](https://chrony-project.org/doc/4.9/chrony.conf.html)
provide the reference behavior, including optional delay filters. Authentication
does not remove one-way path bias. Existing V1 checks must cover asymmetric
delay, shared bias, latency spikes and old history across path changes with
independent truth and healthy controls. They must not infer physical accuracy
from a small overlap, stable residuals or claimed server dispersion alone.

New lower-envelope, QR/compensated, Kalman/noise and alternative asymmetry/filter
comparisons beyond the retained V1 contract remain with
[MATH-0](../../ROADMAP.md#math-0--post-v1-mathematical-estimation-experiments)
and [OD-16 §20.1](../nevrotick-owner-decisions.md#201-mathematics-experiments-first--13-november-2026).
Current ordering places NTS-SRV-C01 before MATH-C01 after actual V1 release.
This deferral does not postpone required V1 quality, correctness or safety cases.

## Completion and measurement plan

The actionable checklists live with [S1.2](../../tasks/s1.2-regression-readiness.md#chrony-regression-follow-through--14-december-2026),
[S1.3](../../tasks/s1.3-source-selection-readiness.md#chrony-selection-follow-through--14-december-2026),
[Engine](../../tasks/engine-transport-pilot.md#chrony-engine-follow-through--14-december-2026)
and [Windows](../../tasks/windows11-integration.md#chrony-startup-and-holdover-follow-through--14-december-2026).
They refine existing work and preserve §7's production admission priority.
Each next slice freezes one hypothesis, candidate, independent healthy/refused
controls and finite case/work budget before execution. A blocked prerequisite
leaves that outcome open; do not turn it into a passing fixture claim.

For algorithm-only replay, hold input timestamps, source/operator population,
trust, weights, minimums, correction feedback and all unrelated policies
constant. State sign and unit transformations. For closed-loop daemon/Windows
runs, use the same independent oscillator/network scenario and seeds while
allowing observations and acknowledged feedback to change causally with the
controller. Use independent true phase/rate trajectories
and report phase/rate error, settling/reacquisition time, unexpected corrections,
refusals/holdover, valid-input coverage, CPU/work and peak retained resources.
Count censored and failed cases; report admitted assumptions and uncertainty.
Do not copy upstream constants or select the winner from aggregate accuracy
alone if it violates current authority or resource contracts.

Complete the current production receipt-to-Core join and actual
controller/next-send consumers before claiming end-to-end equivalence or
superiority. The inspected
[ordinary receiving branch](https://github.com/DavidOsipov/NevroTick/blob/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates/nevrotick-engine/src/nts_ke_experiment/receiving.rs#L519-L529)
still returns `MappingUnavailable`. The existing finite controller children
remain valuable implemented work; neither their absence from a full loop nor
this comparison erases their scoped receipts.

## Retained evidence and handoff

The [results JSON](chrony-comparison-2026-12-14/results.json) and
[history CSV](chrony-comparison-2026-12-14/history-66.csv) preserve the original
comparison inputs and output. JSON bytes match the original; the repository CSV
normalizes CRLF to LF, with every parsed field and all 66 observations unchanged.
The original owner-facing archive is
`NevroTick-Chrony-4.9-Comparison.zip`, SHA-256
`913c597ed01e10f84ccb8b2b6ebdc757f0a0c06ab33a5f5fae945a5494a11d69`;
it also contains the isolated-C/exact-fraction reproduction script and its
scope README. That script checks exact upstream file hashes and performs no
dependency downloads or network/clock actions.

On 14 December the unmodified archived script was rerun with the pinned
Chrony sources, Python **3.12.16** and GCC **14.2.0**, with floating-point
contraction disabled. Native exit was zero and parsed output exactly matched
the retained JSON. The upstream assertion emitted the documented signedness
warning. Reproduced JSON SHA-256:
`9587468b545fe5394233b8818d896e3f5b9eaa3598236eb3b2fe707e32f5171c`.
The task recipes above supply the required actual-Rust continuation; no Rust
replay or physical accuracy benchmark was performed here.

The coordinator used `plan-code-change` and `qa-context-checkpoint`, with
independent source/evidence and task/authority reviews. Documentation closeout
checks cover changed links, source pins, JSON/CSV consistency, the narrow ledger
correction, preserved historical records and unchanged executable Rust text.
The `quality.rs` documentation correction changes bound source bytes: old
qualification remains historical, and the relevant configured admission is
required before claiming current metrics. No owner policy, functional Rust,
runtime defaults, native hold or release gate changes in this handoff.
