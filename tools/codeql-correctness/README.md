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
| time-domain | Four timestamp differences, offset and delay signs, Q33/Q32 rounding scales, local flow into both returned numerators | 10 |
| time-core | Closed witness bounds, intersection reductions, spread floor, divisor order, weighted regression, coefficient order and physical units | 22 |
| ntp-wire | Big-endian decoding and the ordered byte positions of header words, four timestamps and their component halves | 10 |
| ntp-exchange | T1/T4 roles and receive/transmit seconds, fractions and era windows linked through local bindings to T2/T3 | 4 |
| nevrotick-engine | Elapsed bounds, transport getters, commit age, half-nanosecond midpoints, signed relative times and peer versus root distance | 30 |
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
match specific Rust expressions within a file and canonical function. Harmless
rewrites can require review, including equivalent formulas.

### Core regression and units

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

### Engine arithmetic

Three queries check 22 expressions in the experimental measurement and quality calculations.

- [ReferenceMidpoint](queries/ReferenceMidpoint.ql) checks the two midpoint parts
  passed to `publish_reference` and their encoding in `reference_ticks`. For bounds
  of 10 and 15 ns, the result is 12 whole nanoseconds plus one half, or 25 ticks.
- [RelativeDifference](queries/RelativeDifference.ql) follows the row and anchor
  parameters to the comparison and the three sign and magnitude cases that feed
  `convert_seconds`. Equality uses positive zero. It resolves the actual integer
  divisor through immutable copies. The reference uses 2,000,000,000 ticks per
  second and the phase uses 2³² times as many.
- [QualityDistance](queries/QualityDistance.ql) checks seven operations in
  `compute_quality` and follows both distance values into the returned
  `ComputedQuality`. Peer distance uses half the adjusted delay plus peer
  dispersion. Root distance also includes the advertised terms. With the
  [dyadic test inputs](../../crates/nevrotick-engine/src/quality/tests.rs#L213-L279),
  the two distances are 19/512 and 53/512 seconds. Swapping the dispersions
  gives 21/512 and 51/512 seconds.

Each equality fault introduces a nonzero tick because the
[seconds converter](../../crates/time-domain/src/rational_seconds.rs#L532-L540)
normalizes either sign of zero. Three extra fixtures change a divisor by one tick, read both references from the
anchor, or shadow the peer distance with the root distance. Every other row in
each fixture must keep its original meaning. The queries check the selected
expressions and local bindings. They do not evaluate the numerical routines,
the conversion implementation or the full set of callers.

### General checks

Two additional queries look beyond the named sites across member source trees.

- [DurationUnits](queries/DurationUnits.ql) follows unscaled counts through
  immutable bindings, casts and selected conversions. Explicit arithmetic
  stops this check. Renamed imports can be missed, and lookalike APIs can match.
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

The pinned [Rust-only bundle](https://github.com/github/codeql-action/releases/tag/codeql-bundle-v2.27.3)
provides CLI 2.27.3 and rust-all 0.2.24. The workflow verifies the digest,
uses two threads and a 5,000 MB RAM hint, and bounds the job to 45 minutes.
Database creation and query execution retain their 600- and 900-second
limits. These commands and the BQRS readers use owned Linux process groups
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
faulty meanings for all 91 sites. The query's expected column must equal the
healthy literal, and its observed column must equal the literal for that variant.
An unrelated diagnostic or synchronized expectation change fails. Two files also have regression variants with four
additional faults and eight unchanged neighboring sites. The runner requires
distinct diagnostics for the original crossed values and the new conditional
or mutable cases. Separate control roots challenge final and intermediate
immutable shadows (including checked transformations), capture alias swapping and
shadowing, interval tuple swapping and lost UI negation. Reassigning T2 from T3
must flag both `T2 - T1` and `T3 - T2`. Reading an immutable copy of T2 must
preserve both differences. Every unchanged neighboring site still requires its healthy
literal. The general checks have their own exact expected findings.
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
   The fixtures exercise CodeQL extraction and need
   no product build.
2. Add a query in [queries](queries) or extend the matching query. Return six
   columns in order, giving the site ID, relative file, line, column, expected
   role and observed role. Keep the input scope and result checker in sync.
3. Run `python3 -X dev -Werror -B -m unittest discover -s tools/codeql-correctness -v`.
   Run the full CLI job in the admitted cloud environment and check every
   control. Investigate changed semantics before updating an expected value.
   Preserve the [audit handoff](../../tasks/codeql-cloud-handoff.md) for separate
   source-to-sink questions.
