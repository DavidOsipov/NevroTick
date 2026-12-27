# Portable metadata qualification

The full mutation campaign remains incomplete. Start with the [current task
map](../../tasks/README.md#current-work) and its metadata qualification row.
The owning Windows task records the current candidate, coverage, ordinary
baseline, generated outcomes and next admission condition. Earlier execution
and tool custody records remain bound to their original inputs in the
[assignment and historical checkpoint](CHECKPOINT.md) and the
[Windows task](../../tasks/windows11-integration.md#w11-w10-re-enter-conditional-mechanisms-only-for-a-concrete-need).

This directory qualifies the Python source pipeline at MD-P1–MD-P3. The
[existing metadata plan](../../docs/plans/windows-package-metadata.md#13-metadata-pipeline-implementation--7-november-2026)
and [W11-W10 task](../../tasks/windows11-integration.md#w11-w10-re-enter-conditional-mechanisms-only-for-a-concrete-need)
own the requirements, candidate and actual results. Generated source, compiled
resources, native installation and release qualification are separate stages.

[manifest.json](manifest.json) declares all eight source identities, five
security modules and six critical files, with a separate two-file
signed-resource test-support role. Each security module needs at least
90% executable-line coverage. Each critical file needs at least 95% adjusted
viable mutation score. Branches are reported separately. Package markers have
no executable denominator; the field registry and Unicode table retain their
independent integrity and semantic controls. Tool generation limits and
uncovered functions/data must be reconciled explicitly.

Use CPython 3.12 on the qualified Linux/POSIX host. The three tool environments
are external to the checkout; qualification never installs into the system or
the runtime product. The lock files record exact distribution hashes. Reuse
admitted tools when their identities still match. An installed version string
alone is not tool admission.

1. Run strict typing against the admitted mypy 2.4.1 store. `typing.py` checks
   all eight production modules and a legal consumer, then requires five
   intended negative diagnostics. It reuses the selected installed-tool custody
   receipt and binds the current source/configuration separately:

   ```sh
   python3 -I -B metadata/qualification/typing.py \
     --checker-python /absolute/admitted-mypy-venv/bin/python \
     --tool-admission /absolute/prior-tool-admission.json \
     --output /absolute/fresh-typing-evidence
   ```

2. Measure the actual suite and its isolated CLI subprocesses with the admitted
   coverage.py 7.17.2 environment. Keep changed copied producer modules out of
   the healthy source denominator. Preserve raw per-process data, source/PID
   observations, test identities, branches and per-test reachability:

   ```sh
   python3 -I -B metadata/qualification/coverage.py \
     --python /absolute/admitted-coverage-venv/bin/python \
     --wheel /absolute/pinned-coverage-wheel.whl \
     --output /absolute/fresh-coverage-evidence
   ```

   `--controls-only` exercises child-process and changed-source admission; it
   does not qualify code coverage. The negative
   `--controls-only --missing-subprocess-control` invocation must fail.

3. Run Cosmic Ray 8.7.0 in disposable copies. Use the exact source-bound context
   map from step 2. The driver retains the complete default operator inventory,
   passing baseline, every generated variant, selected tests, raw logs and
   outcome. Unmeasured scope uses the complete suite. It never mutates the live
   checkout:

   ```sh
   /absolute/admitted-cosmic-ray-venv/bin/python -I -B \
     metadata/qualification/mutation.py \
     --python /absolute/admitted-cosmic-ray-venv/bin/python \
     --contexts /absolute/coverage-evidence/test-line-contexts.json \
     --context-binding /absolute/coverage-evidence/context-binding.json \
     --output /absolute/fresh-mutation-evidence \
     --workers 4 --timeout 180
   ```

   The collector preserves its original input-only binding and emits a separate
   completed context binding for a complete ordinary observation. Keep the
   exact context map, adjacent test-result report and completed binding together.
   A relocated or independently reconciled historical receipt must retain the
   exact original measurement identities. Input-only historical bindings require
   independent map and outcome re-admission before further context-selected work.
   Nested Python test packages and helpers belong to the ordinary frozen source
   inventory. The measurement and complete mutation baseline must discover the
   same tests.

   Keep `mutation_accounting.py` beside the driver. It checks the planned
   selection against the baseline, execution order, exit and failing test.
   Fixture failures earn no credit. Construct source challenges with
   [fixture_edits](../tests/fixture_edits.py). An unavailable selector
   raises `FixtureUnavailable` before the product can be tested. Only a
   matching worker, helper, failure and test phase permit retrying the
   remaining selected tests within the original deadline. A behavioral
   error needs a live test-body traceback ending in that worker’s
   pipeline code and a matching report.
   A CLI assertion quoting an import failure needs independent startup review
   of the same role in both executions.

   Keep `baseline-binding.json` with the exact `candidate.json` and passing
   `baseline.json` it binds. The candidate records the accounting digest and
   worker Python path and digest. `--baseline-from` refuses mixed or unbound
   records. A passing baseline alone grants no mutation credit.

   For the reviewed `_forbidden` fast guards, select the independent ASCII/C1
   consumer test only for the admitted operator and target positions. Other
   positions, operators or source shapes use the measured selection. The
   focused test distinguishes the guard's Boolean behavior. Resource and
   diagnostic differences still require review, including former timeouts.

   `--enumerate-only`, `--baseline-only`, `--limit` and `--ids` produce narrower
   evidence. None establishes the full per-file gate. Syntax/import failures,
   setup errors, skips and timeouts remain distinct from behavioral kills.
   Inconsistent runner reports and exits, missing or unknown outcome statuses
   and unresolved work block the full gate. A fixture-anchor refusal followed
   only by healthy remaining tests is unresolved, including legacy flagged
   records, unless an actual later detection establishes the mutant kill.
   Each file reports `score_threshold_met` and `unreviewed_survivors`.
   Every survivor needs independent review even at 95%. An equivalent
   exclusion requires a domain, output, error and effect argument bound to
   the same source, mutant and observed result.

Freeze sources, tests, inputs, tools, configuration and qualification helpers
before the final checkpoint. Preserve first failures and actual consumption.
After any repair, reconcile which prior results remain applicable and rerun
the affected evidence. Independently validate, generate and read back the
actual product source. No formal, Cargo, Windows, service, clock, signing or
Store operation is authorized by these commands.
