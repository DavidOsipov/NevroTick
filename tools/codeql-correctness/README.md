# NevroTick Rust correctness checks

[The workflow](../../.github/workflows/rust-correctness.yml) runs the Rust CLI
against a fresh source projection on pull requests, merge groups, main pushes
and manual dispatch. Read the job log for the query counts. A changed role
produces a file, line, column, expected value and observed value. Review a
missing site as lost coverage, including after an intentional refactor.

GitHub's default setup runs separately. The four SAST jobs in
[security.yml](../../.github/workflows/security.yml) stay deferred. The job
has read-only access and writes no SARIF or database to GitHub. Its controls
do not change the [frozen audit bundle](../codeql-audit/README.md).

## What the queries observe

| Workspace member | Consumer and failure example | Sites |
| --- | --- | ---: |
| time-domain | Four timestamp differences, offset and delay signs, returned numerators, Q33/Q32 scales, signed rounding and residuals | 20 |
| time-core | Closed witness bounds, intersection reductions, window median, spread, weighted regression, residuals, coefficient order, physical units, forecasts and chart weights | 74 |
| ntp-wire | Big-endian decoding and the ordered byte positions of header words, four timestamps and their component halves | 10 |
| ntp-exchange | T1/T4 roles and receive/transmit seconds, fractions and era windows linked through local bindings to T2/T3 | 4 |
| nevrotick-engine | Clock conversions, elapsed times, send and peer getters, commit age, midpoints, observation units, quality formulas, schedule boundaries, interval rounding, correction ages and history-worker arithmetic | 192 |
| nevrotick-ui | Current versus stale or unknown status, the conjunction and negation in the availability test, label versus host | 6 |
| windows-platform | Pending timeout units, wait hint and checkpoint projection | 4 |
| windows-platform-native | QPC endpoint order including equality, endpoint getters and FILETIME high/low assembly | 5 |

[ReturnedNumerators](queries/ReturnedNumerators.ql) checks local value flow
and traces each returned field through immutable local reads to the checked
calculation. A conditional that substitutes zero for a negative offset fails
even if the other branch returns the correct value. The check expects a final
`Ok` and permits explicit early `Err` returns. Other explicit returns require
review. Arithmetic operands resolve through immutable aliases to their checked
designated declarations. [ExchangeArithmetic](queries/ExchangeArithmetic.ql)
uses parameter positions for the four raw timestamp roles. Each parameter
and every local copy in the chain must be immutable. A mutable parameter
requires review even if no reassignment occurs.
The first simple declaration owns each named role; later shadows must preserve
that exact initializer through immutable copies. Checked transformations require
review. Capture
output slots resolve to the original checked bounds; interval reductions use
the positions in the previous-intersection tuple pattern. Same-named shadows
cannot stand in for those values. [TimestampOrder](queries/TimestampOrder.ql) checks the raw receive and
transmit values and the unfolded T2 and T3 arguments. A mutable local at
either step requires review, even if no reassignment occurs. The named checks
match specific Rust expressions within a file and function. Most select the
canonical function path. History-worker tests and the address-round modules
use the exact file, function name and expression structure because canonical
paths can be absent or differ between module roots. Harmless
rewrites can require review, including equivalent formulas.

[NominalScales](queries/NominalScales.ql) checks the denominators returned by
`NominalPhaseNs` and `NominalRoundTripNs` and the divisors passed with
`self.numerator` to `nominal_seconds`. A nanosecond contains 2³³ phase ticks
or 2³² round-trip ticks. The seconds divisor must include another factor of
one billion. Swapping these divisors doubles the phase and halves the round
trip. Decimal digit separators do not affect the comparison.

[ReferenceMidpoint](queries/ReferenceMidpoint.ql) checks the width subtraction,
the whole nanoseconds and the remainder used to construct a midpoint. Both
parts must use the same checked width, including through immutable copies.
For endpoints of 10 and 11 ns, the midpoint is 10½ ns. The fourth check
looks for the conversion back to 21 half-nanosecond ticks by doubling the
widened whole part and adding the half bit. A separate control changes only
the width used for the remainder. Both queries inspect specific expressions
and leave alternate return paths and helper internals to other checks.

### Core regression and units

The 74 Core sites span ten files. [RegressionSeconds](queries/RegressionSeconds.ql)
checks the two time conversions and the phase conversion in `regression/`.
Time uses 10⁹ nanoseconds per second and phase uses 2³³ ticks per second.
[RegressionPrimitives](queries/RegressionPrimitives.ql) follows arithmetic
steps to their operation in the same file's Rust match arms. A changed
operation can alter the result even if the caller still passes the right
values. The checks cover distance growth, phase residuals, squared error,
weighting, accumulation and the scale for a two-parameter fit. With five
samples the residual scale uses three degrees of freedom.

[ForecastBounds](queries/ForecastBounds.ql) checks the phase and growth
enclosures, radius and both returned endpoints in `combination/conditioned.rs`.
Subtracting a phase interval uses its upper endpoint for the lower result
and its lower endpoint for the upper result. For example, subtracting
[2, 5] from [10, 20] and allowing a radius of 1 gives [4, 19].
[ChartWeights](queries/ChartWeights.ql) follows the two sums and their
weight totals to the chart means in `combination/chart/reduction.rs`.
Phase uses reciprocal distance. Rate uses reciprocal variance, so doubling
the rate standard deviation gives one quarter of the weight.

[ProjectionHalfTicks](queries/ProjectionHalfTicks.ql) checks ten expressions in
`conditioned_fit/history.rs`. Whole nanoseconds must be widened and doubled
before subtracting the newest half-tick anchor. An anchor at 10½ ns and a
sample at 12 ns give three half ticks. A sample exactly at the projection
horizon remains eligible. The checks cover the sign and denominator selected
for conversion to seconds, the origins of both projections, the first
measured midpoint and the bounds on an appended row. The denominator check
verifies the constant selected at the call site without evaluating its definition.

[RegressionArithmetic](queries/RegressionArithmetic.ql) checks 11 operations in
the nonconstant fit. The covariance term must multiply the weighted time
difference by the phase difference. Reusing the time difference computes a
square instead. The fit divides covariance by the centered time sum of squares,
subtracts the mean-time shift from mean phase and divides the scaled rate by
the time span. The query follows immutable copies of intermediate results.
The `fit-shadow` control negates the scaled rate under the same name. Both
consumers must report the substitution. The `fit-reset` control keeps the correct
addition and adds a direct assignment that discards the accumulated result.

[RegressionResults](queries/RegressionResults.ql) checks the mean and covariance
arguments to `line_from_response` and follows both coefficient arguments of the returned
`FixtureLine` through `Coefficient::new` to their original calculations.
This catches a swap even when both calculations are correct. For example,
points at −2, −1 and 0 seconds with phases −1/8, 1/8 and 3/8 seconds lie on
a line with phase 3/8 seconds at zero and rate 1/4 seconds per second.

[ConditionedUnits](queries/ConditionedUnits.ql) starts at the three returned
physical fields. For phase exponent `p` and time exponent `t`, the phase,
rate and weighted sum of squared errors use exponents `p`, `p - t` and `2 * p`.
The `lift-swap` control reverses the coefficient tuple bindings while leaving
the lift calls unchanged. The phase and rate checks must both detect the swap.
The squared-error check still expects the residual sum and its original scale.

These checks compare selected operations and their inputs. They do not
execute floating-point calculations, check every possible exit or establish
the numerical accuracy of the fits.

### Shared rounding and window arithmetic

[RoundingArithmetic](queries/RoundingArithmetic.ql) checks the shared
`time-domain` conversion to integer nanoseconds. The Euclidean quotient
rounds down even for negative values. A remainder of half the denominator
increments an odd quotient and leaves an even one unchanged. The residual
is the scaled input minus the reconstructed value. The result and its
residual have opposite rounding errors.

[WindowArithmetic](queries/WindowArithmetic.ql) checks the shared `time-core`
window calculation. It distinguishes an odd window's middle value from
the sum and subsequent halving of an even window's two middle values.
It also checks the 0.7 coefficient, the spread calculation, the excess
above the threshold, and the final squared divisor. These checks complement
[WindowVariance](queries/WindowVariance.ql), which checks the spread floor
and the pairing of divisors with the original observations.

### Engine coverage

The 192 Engine sites span 18 source files. Each site has a healthy example
and a specific faulty example. For instance, one example changes the FILETIME
remainder multiplier from 100 to 1,000. A single tick past the Unix epoch
then contributes 1,000 ns instead of 100 ns.

| File under `crates/nevrotick-engine/src` | Sites | Expressions checked |
| --- | ---: | --- |
| `address_round/cadence.rs` | 5 | [Cadence](queries/CadenceSchedule.ql) permits repeated readings, includes the due instant and excludes the cutoff |
| `address_round/progress.rs` | 7 | [Request window](queries/AttemptWindow.ql) uses the lesser of time remaining and request timeout, and reports whether the round shortened it |
| `roughtime/interval.rs` | 18 | [Open intervals](queries/OpenIntervals.ql) check intersection, hull and nanosecond rounding. [Endpoint conversion](queries/EndpointTicks.ql) checks the scales, epoch, fractional ticks and both window arguments |
| `clock_capture.rs` | 9 | [FILETIME](queries/FiletimeConversion.ql) epoch, frequency, magnitude, whole seconds, remainder, nanoseconds, direction and both epoch operations |
| `measurement.rs` | 21 | [Elapsed bounds](queries/CaptureSpan.ql), [nominal scales](queries/NominalScales.ql), [epoch and sign](queries/WallSigns.ql), [wall time](queries/WallCoordinates.ql) and [fractional corrections](queries/IntervalScales.ql) |
| `relative.rs` | 15 | [Duration units](queries/IntervalScales.ql), [reference midpoint](queries/ReferenceMidpoint.ql) and [signed relative differences](queries/RelativeDifference.ql) |
| `lib.rs` | 5 | [Send and peer getters and commit age](queries/TransportFacts.ql) |
| `quality.rs` | 64 | [Interval scales](queries/IntervalScales.ql), [quality arithmetic](queries/QualityArithmetic.ql), [peer and root distances](queries/QualityDistance.ql), [return values and getters](queries/QualityOutputs.ql) |
| `series.rs` | 3 | [Completion time](queries/EngineTimings.ql) measured from the execution origin and reported in nanoseconds |
| `session.rs` | 3 | [Acquisition midpoint](queries/EngineTimings.ql) uses the session origin and the monotonic send and read endpoints |
| `bin/nevrotick-observe.rs` | 2 | [Observation settings](queries/ObservationUnits.ql) use milliseconds and preserve the order of the profile arguments |
| `bin/nevrotick_observe/adjustment_observation.rs` | 3 | [Observation offsets](queries/ObservationUnits.ql) use the same start and return three ordered values in nanoseconds |
| `nts_ke_experiment/managed_preview/catalogue.rs` | 9 | [Correction timing](queries/CatalogueTimes.ql) checks publication bounds, receipt and movement ages, and translation from the closing sample |

Two intervals (1, 3) and (3, 5) have no common point. Their hull is (1, 5).
The conversion to inclusive Q32 coordinates takes the floor from the lower
endpoint and the ceiling from the upper endpoint. The query traces these
tuple positions through immutable copies into `EraWindow::new`.

The other 28 Engine checks cover numerical expectations in test helpers
under `nts_ke_experiment/recovery/history_worker/`. An error in the expected
value can make a test agree with an incorrect implementation.

| Test helper | Sites | Expressions checked |
| --- | ---: | --- |
| `absence/expiry.rs` | 4 | [Expiry](queries/HistoryEdges.ql) at the boundary and one nanosecond on each side |
| `delay/continuity.rs` | 4 | [Restart](queries/HistoryEdges.ql) before, at and after the opener expires |
| `forecast.rs` | 2 | [Emission](queries/PollAndEmission.ql) age from the received sample to the closing coordinate |
| `poll.rs` | 6 | [Polling](queries/PollAndEmission.ql) combines elapsed time with the input cutoff or chart end in nanoseconds |
| `phase/cycle.rs` | 12 | [Synthetic clock](queries/CycleGrid.ql) rounding, spacing and sign, plus [phase projection](queries/CycleProjection.ql) midpoint correction, Q33 scale, coefficient positions and returned values |

For example, a movement ending at 7 ns and acknowledged at 9 ns has a
movement age of 5 ns and a receipt age of 3 ns when published at 12 ns.
The catalogue checks inspect both orders and both origins. The synthetic
clock uses a 100 ns grid, or 10,000,000 ticks per second. Its controls
change the forward and inverse scales and swap the sign arms.

[RelativeDifference](queries/RelativeDifference.ql) follows row and anchor
parameters to the comparison, sign and magnitude cases in `convert_seconds`.
The reference uses 2,000,000,000 ticks per second and the phase uses 2³²
times as many. The equality examples introduce a nonzero tick because the
[seconds converter](../../crates/time-domain/src/rational_seconds.rs#L532-L540)
normalizes either sign of zero. Controls also change the divisor by one tick,
read both references from the anchor and reverse the sign of the half tick.

[QualityDistance](queries/QualityDistance.ql) follows both distance values
into `ComputedQuality`. Peer distance uses half the adjusted delay plus
peer dispersion. Root distance also includes the advertised terms. With the
[dyadic test inputs](../../crates/nevrotick-engine/src/quality/tests.rs#L213-L279),
the two distances are 19/512 and 53/512 seconds. Swapping the dispersions
gives 21/512 and 51/512 seconds. Separate examples change the half-delay
input and dispersion terms, or shadow peer distance with root distance.

The observation examples use the binary root and nested module path from the
source projection. The wall checks require both match arms. The negative
arm takes the magnitude of the pre-epoch duration and negates it once.
The nominal phase subtracts both local remainders. Round-trip time adds
the last remainder and subtracts the first.

The quality checks cover seven helper slots, thirteen computed fields, the
final candidate, extra explicit success returns, two published fields and
sixteen accessors. They follow immutable local copies and destructuring
positions for selected return values. They cannot establish the origin of
every operand, cover all implicit control flow or measure floating-point
error. Equivalent refactors can require review.

### General checks

Four additional queries look beyond the named sites across member source trees.

- [ComparedPair](queries/ComparedPair.ql) checks the two immediate sides
  of a conjunction or disjunction for repeated comparisons. It also flags
  incompatible requirements in a conjunction. For example, `a < b && b > a`
  repeats one comparison and `a < b && b < a` cannot hold under ordinary
  ordering. The query accounts for reversed operand order. It only compares
  direct reads of the same two distinct immutable variables. It skips calls,
  fields, mutable values, alias chains and deeper Boolean reasoning. Review
  custom comparison implementations in context.

- [RepeatedOperand](queries/RepeatedOperand.ql) flags direct reads of one
  immutable variable on both sides of subtraction, `checked_sub`,
  `saturating_sub`, `abs_diff`, `min`, `max` and the three `duration_since`
  variants. For example, `end.checked_duration_since(end)` can hide a
  missing start time. It uses variable identity and skips mutable locals,
  calls, fields and distinct aliases. Review intentional zero differences
  and custom methods with these names in context.

- [DurationUnits](queries/DurationUnits.ql) follows unscaled integer duration
  counts through immutable bindings, casts and `u64::try_from(...)?`. It checks
  constructors, addition, subtraction, comparisons, `min`, `max`, `abs_diff`
  and checked or saturating sums and differences. For example, comparing
  `a.as_millis()` with `b.as_nanos()` fails. Scaling the latter by dividing by
  1,000,000 ends the trace. The query does not validate the scaling factor.
  Renamed imports can be missed, and lookalike APIs can match.
- [GetterField](queries/GetterField.ql) checks a direct return of another
  resolved field when the getter's own name also identifies a field on the
  same struct. Review intentional aliases in context.

## Scope and controls

[The runner](check.py) copies each member's Rust files under `src` and checks
their bytes in the database archive. A temporary `rust-project.json` selects
Windows and test syntax plus both Engine feature flags. The old Win32 preview
and a portable UI test use an auxiliary root so that their source remains
visible without adding production callers. This source-only configuration
omits Cargo builds, third-party bodies, proc macros and generated Slint output.
The runner supplies the compiler sysroot and rust-src directly, with rustup
outside the extraction path. CLI toolchain auto-detection and macro warnings
remain visible. Archive presence alone establishes no semantic coverage.
Do not infer production reachability, a native Windows run, cross-crate flow,
correctness inside unexpanded macros or general program correctness.

[MemberProjection](queries/MemberProjection.ql) emits one inventory row for
every Engine and Core Rust file under `src`, including in-tree tests. The runner
requires both file sets, checks their exact paths and rejects duplicate rows.
The last two columns count
function bodies and calls spelled `as_secs`, `as_millis`, `as_micros` or
`as_nanos` with no arguments. These counts help explain what CodeQL saw.
They contribute no named sites or runtime line coverage.

The pinned [Rust-only bundle](https://github.com/github/codeql-action/releases/tag/codeql-bundle-v2.27.3)
provides CLI 2.27.3 and rust-all 0.2.24. The workflow verifies the digest,
uses two threads and a 5,000 MB RAM hint, and bounds the job to 45 minutes.
Database creation has a 600-second limit. Query compilation and execution
share a 1,200-second limit. These commands and the BQRS readers use owned Linux process groups
with one wait owner and the default waitable-child signal disposition.
The runner preserves the original command failure through bounded group
retirement and capture-stream cleanup. It retains scratch if the launcher
does not return process ownership or retirement cannot be confirmed.
An invocation records possible ownership before launch and releases scratch
only after confirming retirement. The observation covers descendants that
remain in the original process group. External hard termination and
descendants outside that group require separate evidence.
The runner checks BQRS counts against the full decoded tables. It requires
each named site exactly once in each of three separate source trees.
[Independent literal oracles](oracles.toml) specify the healthy and particular
faulty meanings for all 315 sites. The query's expected column must equal the
healthy literal, and its observed column must equal the literal for that variant.
An unrelated diagnostic or synchronized expectation change fails. Two files also have regression variants with four
additional faults and eight unchanged neighboring sites. The runner requires
distinct diagnostics for the original crossed values and the new conditional
or mutable cases. Separate control roots challenge final and intermediate
immutable shadows (including checked transformations), fit accumulation and coefficient
order, capture alias swapping and
shadowing, interval tuple swapping and lost UI negation. Reassigning T2 from T3
must flag both `T2 - T1` and `T3 - T2`. Reading an immutable copy of T2 must
preserve both differences. Every unchanged neighboring site still requires its healthy
literal. The general checks require three constructor mismatches, four
mixed-unit operations, nine repeated operands, six faulty comparison pairs and four swapped getters
in the examples only.
Setup errors, omitted rows, duplicate matches and extra findings fail the job.
Raw databases and BQRS files are temporary.

## Changing a check

1. Identify the consumer and independently specify the allowed and faulty
   values. Add its file and site ID to [fixtures.toml](fixtures.toml), and author
   both semantic literals in [oracles.toml](oracles.toml) from the consumer contract.
   Keep these expectations independent of query output and fixture rendering.
   Each `{{healthy=>faulty}}` substitution builds two independent syntax
   examples. Each optional `regression` replacement must apply exactly once to
   the healthy example. Register its expected observations in `REGRESSIONS`
   in [check.py](check.py). Optional `controls.VARIANT` edits use `CONTROLS` there
   and require a matching control root in [Roles](queries/Roles.qll).
   The runner writes `mod` declarations for nested library fixtures, including
   shared parents that have their own example. Keep binary module declarations
   explicit in the binary fixture. These examples exercise extraction without
   a product build.
2. Add a query in [queries](queries) or extend the matching query. Return six
   columns in order, giving the site ID, relative file, line, column, expected
   role and observed role. Keep the input scope and result checker in sync.
3. Run `python3 -X dev -Werror -B -m unittest discover -s tools/codeql-correctness -v`.
   Run the full CLI job in the admitted cloud environment and check every
   control. Investigate changed semantics before updating an expected value.
   Preserve the [audit handoff](../../tasks/codeql-cloud-handoff.md) for separate
   source-to-sink questions.
