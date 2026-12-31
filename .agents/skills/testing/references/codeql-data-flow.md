# Rust data-flow analysis with the local CodeQL MCP

Formal/Kani proof work, pending proof admission/metadata repairs: deferred
until after V1 under [OD-10 §14.1](../../../../docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026).
Tool capabilities below create no pre-V1 proof execution or acceptance gate.

Use for concrete source-to-sink questions across Rust functions,
validation, state or trust boundaries. [TOOLING.md](../../../../TOOLING.md) owns
installation and qualification status; [the local policy](../../../../policy/codeql-mcp.json)
owns pins, allowed tools, limits and retained advisories. The four SAST jobs in
[security.yml](../../../../.github/workflows/security.yml) remain deferred.
Read the GitHub-managed run separately. The
[Rust correctness workflow](../../../../tools/codeql-correctness/README.md)
checks named source roles and general Rust patterns. Its
source projection cannot qualify the full application flow questions below.

For functional questions, start with [method and case selection](codeql-functional-correctness.md).
Follow the [current cloud handoff](../../../../tasks/codeql-cloud-handoff.md)
for product analysis. Its local stop remains in force. The local commands
below describe the installed profile and grant no permission to resume it.

This reference describes pinned local profile. Separate
[15 November cloud scan](../../../../tasks/codeql-cloud-handoff.md#cloud-refresh-and-completed-scan--15-november-2026)
completed on `bb90f0c` with CLI 2.27.4 / Rust library 0.2.25; the local profile
retains CLI 2.27.3 / 0.2.24. Neither profile transfers qualification to the other
or supplies fresh evidence for changed candidates.

Long-chain or logical review: use [source-backed flow audits](flow-audit.md) for
independent root/effect inventory, data/control/state slices, change-based reuse
and integration challenges. CodeQL supplies scoped path evidence; AI review and
alert counts prove no complete bug detection. Inspect actual modeled input
kinds and reached source locations; built-in sources may cover mostly fixtures,
examples or inactive code. Enabling all models does not invent runtime ingress.
Declare expected propagation or forbidden effect. Taint reaching parser,
authenticated field or staging object alone proves no defect; identify property,
consumed representation and violated requirement.

## Prepare the evidence

Plan [first-run retention](#preserve-the-first-run) before launching a
temporary runner. Keep the selected product observations in the same task.

1. Identify the input, event or intermediate value, expected propagation,
   relevant decisions, observable result and affected owners. Distinguish value flow,
   taint flow, control-flow reachability and authorization: different questions.
   Keep applicable architecture REQ/BND/THR/CHECK identities.
2. Record checkout/source identity, manifest/lockfile, target, features, cfgs,
   macro/build-script inputs and tool/query/model versions. Record project-declared,
   extractor-requested and effective compiler identities separately; project
   version or wrapper setting alone proves no effective compiler. Inspect extraction
   logs and unresolved code. Retain hashes of authored queries, fixtures and
   expected results outside the runtime work directory; compare them after each
   run. Upstream compilation/test artifacts share writable workspace;
   launcher admission alone does not freeze inputs during session.
   Rust extraction can execute Cargo build scripts and
   proc macros even with `--build-mode=none`; use the isolated offline launcher.
3. Admit the environment with `python3 -B scripts/codeql-mcp.py --check`. For an
   actual Cargo tree, create a new database using
   `python3 -B scripts/codeql-mcp.py --create-database /absolute/source --name NAME`.
   Sources must be this checkout or its owned external fixtures. No product
   workspace creation merely for analysis. Missing cached dependencies,
   unsupported targets or unresolved extraction remain incomplete.
4. Inspect `codeql_resolve_database`, compare archived source using
   `read_database_source`, and query a nonempty inventory of the exact
   source/functions/call targets needed. Archived text alone proves no usable
   semantic extraction. Rebuild after relevant source/configuration changes;
   never silently reuse stale database.

Configured server: `codeql_dev`. Discover current exposed schema after
restarting Codex; do not invent calls when session has not loaded server.
The private host workspace is recorded in
`~/.local/share/nevrotick/codeql-installation.json`; it appears as `/work` inside
the server. Use host paths for file edits and `/work/...` paths in MCP arguments.
Keep query packs in `/work/queries`, outputs/logs below `/work/results`, and use
the admitted offline tool pack `/work/packs/rust-tools` explicitly for built-ins.

### Before a dependent query

For a functional investigation, compare the prerequisite inventory **before**
creating, queuing or compiling a dependent job. Apply the same check on resume
and on direct invocation. Keep independent questions separate. An empty
inventory blocks its dependents even when every command exits zero. A
deliberately empty control or a final result with no matches is a different
observation.

1. Select the required roles, owners and calls independently from source.
   Freeze their full identities, including file, location, role and resolved
   target where relevant. Include competing inputs. Use distinct columns
   for distinct identities. A line or total alone cannot identify a call.
2. Use the admitted launcher and its existing output limits. Capture the
   original [command results and tables](#preserve-the-first-run). Require
   complete decoding and exact matching rows in any order. Missing, extra,
   duplicate or substituted identities block dispatch. Keep the original
   mismatch before correcting a mistaken expectation.
3. On mismatch, identify the earliest missing prerequisite. Check the
   declaration and name locations, file, body and configuration before
   assuming a missing transfer. Keep the affected trace open. Continue
   independent behavioral checks within budget.
4. If cancellation or cleanup leaves command ownership unresolved, stop
   **all** analyzer work in that environment, including diagnostics. Retain
   the original failure and cleanup result separately. Resume only after
   the owner confirms retirement or supplies a separately admitted clean
   environment. Preserve the old unresolved status in either case.

For a custom Python runner with one small, fully decoded `#select` table of
named string and integer columns, use the [dispatch helper](../qa-data-flow-analysis/scripts/inventory_gate.py).
Use the existing private attempt directory and these inputs.

- Before execution, record `inventory.columns` (ordered names) and
  `inventory.tuples` (complete expected rows) in `expectations.json`.
  In `inputs.json` bind `source`, `database`, `queries` and `expectations.json`
  to their digests. Cover extraction configuration, packs, shared model,
  both queries and runner. Hash the original expectation bytes with SHA-256.
- Save `query.result.json`, `info.result.json` and `decode.result.json` with
  native `exit_code` and `custody_pending`, plus the final `run-result.json`
  with `custody_pending`. Preserve failures.
- On successful query completion, hash the original `query.bqrs` before
  inspection or decoding. Record its lowercase SHA-256 as `bqrs_sha256`
  in `query.result.json`. Keep this receipt, the nonempty private file,
  `info.json` and `decode.json` together under one owner through dispatch.
  Verify the retained bytes against that receipt. A digest computed only
  at dispatch cannot establish which bytes the query produced.
- Recompute the same input map from live inputs at dispatch. Check the
  owner's current retirement status, including prior unresolved commands.
  Pass the unstarted operation as a callback. Only the callback may create
  the dependent job. A missing file or exception leaves the step blocked.

```python
from runpy import run_path

gate = ROOT / ".agents/skills/testing/qa-data-flow-analysis/scripts/inventory_gate.py"
dispatch = run_path(str(gate))["run_after_inventory"]
result = dispatch(attempt, expectations, current_inputs=hash_current_inputs,
                  custody_pending=owner_has_pending_commands, launch=run_dependent)
```

Other formats, including entity columns, need an equivalent check preserving
the relevant identity fields. Never drop columns to force a match. Before
reuse verify the original attempt hashes and source binding. Exercise the
[local controls](../qa-data-flow-analysis/scripts/test_inventory_gate.py) and
check the actual runner calls its dependent once on a match and zero times
on refusal. The helper runs no commands of its own.

### Rust extraction scope

For each requested outcome, compare the actual build or projection with
the configuration its caller needs. Check module inclusion, body and call
resolution, and the relevant branch or macro expansion against extraction
logs and query results. Distinguish archived text, resolved code, modeled
steps and missing semantics. Record affected modules and locations. For a
broad review, group diagnostics by cause and count distinct affected files
against the stated source set. File counts cannot measure path coverage.

For example, if a Tokio selection macro failed to expand, identify which
completion or cancellation decision is missing. Preserve evidence for
resolved neighboring calculations. Use source review or a focused event
history for that decision and keep its CodeQL coverage gap explicit.

Rust supports `none` extraction; no Rust `autobuild`/`manual` recipes copied from
other languages. Inspect pinned extractor defaults:

| Setting | Pinned behavior and implication |
| --- | --- |
| `cargo_target` | Host architecture by default; a WSL extraction is not automatically a Windows configuration. |
| `cargo_features` | All features by default; an explicit list replaces that selection, including `default` explicitly when needed. Do not treat all-feature extraction as a production build. |
| `cargo_cfg_overrides` | Can add/remove cfgs; `test` starts enabled and can be removed with `-test`. Separate test-only reachability from production paths. |
| `extract_dependencies_as_source` | Dependency signatures by default, rather than their complete bodies. Inspect models or admit body extraction for a path crossing those implementations. |

These upstream extractor options are **not exposed launcher flags**.
Its [current CLI](../../../../scripts/codeql-mcp.py) accepts `--check`,
`--create-database`, `--finalize-database` and `--name`.
Finalization resumes a retained unfinished database for the same admitted source
under [TOOLING's finalization controls](../../../../TOOLING.md#local-codeql-development-mcp).
Current execution holds apply. These options forward no explicit
target/feature/cfg overrides. Inspect effective logs and database contents, record
scope; required unextracted configuration stays incomplete. Missing matrix entry
needs separately reviewed launcher/configuration change; never bypass launcher or
silently change product Cargo configuration to obtain it. Even admitted Windows-target
database supplies source evidence, not Windows execution.

The [pinned extractor definition](https://github.com/github/codeql/blob/a1575b98a8cc19bcfa7bb6cb41be688cb3dae65c/rust/codeql-extractor.yml)
and [cfg implementation](https://github.com/github/codeql/blob/a1575b98a8cc19bcfa7bb6cb41be688cb3dae65c/rust/extractor/src/config.rs)
control these details. Recheck after an admitted tool update.

The cloud CLI 2.27.4 [toolchain implementation](https://github.com/github/codeql/blob/codeql-cli/v2.27.4/rust/extractor/src/toolchain.rs)
requests Rust 1.99.0 for stable projects; its
[configuration](https://github.com/github/codeql/blob/codeql-cli/v2.27.4/rust/extractor/src/config.rs)
uses `--ignore-rust-version`. Verify effective compiler and wrapper behavior
against current project requirement. Extraction-scope question alone proves no
invalid historical scan. Missing runtime evidence stays unknown; no compiler
installation or admission bypass.

## Trace and challenge the flow

- Use `search_ql_code`, LSP definitions/references/diagnostics and the pinned
  `codeql/rust-all` sources to confirm current Rust query APIs. `PrintAST`,
  `PrintCFG` and call-graph queries through `codeql_query_run` help locate code;
  their diagrams do not establish a taint path.
- Start with local value flow for a single callable. For derived influence
  or paths across functions, check the resolved Rust pack against the
  [query recipe](codeql-rust-query.md) for exact imports, pinned Rust node/call
  APIs, selector inventories, path output and bounded missing-flow diagnostics.
- Write a small `DataFlow::Global` or `TaintTracking::Global` configuration with
  explicit sources, sinks and any required additional steps. Model a barrier
  only when the actual checked value/branch blocks that particular flow.
  Deserialization, a type name, an error-returning function or a logging wrapper
  is not automatically a sanitizer. Preserve bounded Serde admission, private
  fallible construction and current authorization/generation/effect guards.
- Compile with `codeql_query_compile` (warnings fail), passing `query` only.
  The installed server advertises a `database` option for this tool, but CLI
  2.27.3 rejects it; provide the database to execution instead. Then use
  `codeql_query_run` against the identified database and inspect actual BQRS
  rows/path endpoints with `codeql_bqrs_info` and `codeql_bqrs_decode`. Reconcile
  selected result sets, row counts and decoded pages; truncated output is partial
  evidence. Path queries need their flow module's `PathGraph` and path-node
  columns, not just a source/sink pair table. Use `codeql_bqrs_interpret` with
  matching query metadata for SARIF `codeFlows`; graph formats apply to graph
  queries. Record path-display limits separately from alert counts. Compilation or
  zero results alone cannot substantiate an absence-of-flow claim.
- Use independently specified reachable unsafe and clean fixtures. Verify the
  expected positive path survives helper calls and the clean control is absent;
  challenge a proposed guard with a bypass case. Use `codeql_test_run` for owned
  query tests when appropriate, with authored expected results. The supervisor
  blocks learning/accepting baselines and arbitrary CLI argument overrides.
  Qualify a new query/model against a deliberately broken selector or barrier:
  losing the required unsafe path must fail the expected-result comparison.
  Add checked-result/raw-input, ignored-result, bypass and same-name collision
  controls when those mechanisms are modeled. Do not invent a universal
  sanitizer to make the clean control disappear.
- Confirm each reported path in current source/callers. For missing paths,
  distinguish genuinely blocked flow from omitted files, unsupported syntax,
  macros, cfg branches, absent models or query mistakes. For a field reached
  through a smart pointer, check [Rust type resolution](codeql-rust-query.md#check-smart-pointer-resolution).
  Check the actual effect and reachability before reporting a defect.

Missing external API edge or AI-proposed source, sink, summary or guard:
use [Rust domain models](codeql-rust-domain-models.md). Preserve raw alerts and
query outputs before AI filtering. Reuse independent reviewer to challenge
claims and dismissals; record exact bytes/fields, guards, branches, current
callers, unresolved assumptions. Unsupported dismissal cannot become a
sanitizer, neutral model, suppression or changed oracle. Separate expected flow,
model/extraction gap, concrete defect lead, source-confirmed defect and behavioral
reproduction in existing ledger. Unresolved reachability or requirement
assumptions preclude source-confirmed status.

Useful NevroTick flows include IPC bytes → DTO → domain constructor → current
authorization → broker effect; NTP/NTS bytes → parser → selection/correction;
and secrets → formatting → logs/exports. Cross-process IPC, Windows tokens,
native FFI and actual clock effects need separate contracts/models and native
observations. A Rust query does not automatically bridge those boundaries.
Apply UI-M0's current deferrals before selecting UI/service integration flows.

Traits, dynamic calls and macro expansions are not universally unsupported;
inspect the specific resolved targets and expanded code. Mark unresolved calls,
failed expansions, missing generated code or unmodeled native behavior as gaps.
Caller/callee tools such as Serena or SocratiCode can locate the owners, but their
call graphs do not substitute for the requested data-flow analysis.

## Preserve the first run

Use the task's existing evidence area outside disposable build directories.
Before launch, check the output location and storage limit. Have the runner
save the applicable outputs on success and failure before temporary cleanup.
Keep originals separate from summaries, corrections and retries.

- Bind the candidate, projection, configuration, extraction diagnostics,
  tool versions, commands, query and model sources, runner, independent
  expectations and comparisons to their hashes or exact versioned inputs.
- Keep original logs and exits, BQRS, metadata, full decodes and any
  generated SARIF. For behavioral runs keep discovery, filters, output,
  exact executed identities and original JUnit XML when produced.
- Verify the retained files against a relative checksum manifest before
  cleanup. For handoff, resolve report links and replay inputs from a fresh
  location. Map original absolute paths without rewriting the originals.
  Check that every file needed to recompute a reported fingerprint is
  present or identified by an external commit and path. Document required
  tools and replay commands relative to the evidence root. Exclude
  credentials, private runtime data and caches from exports. Record any
  omissions and the checks they prevent.

Capture a custom calculation or comparison from its first invocation too.
Save the original inputs, expected and observed values, command, exit and
bounded stdout and stderr (including any traceback) before retrying.
For an in-process comparison, keep its structured mismatch and enclosing
run status. Distinguish a successful query from a failed comparison.
Justify any corrected expectation independently, preserve both versions
and compare against the same raw result when available. Distinguish a
corrected run from a replay of the original failure. A written diagnosis
cannot recover missing process output.

For a custom focused nextest runner, use the
[retention helper](../qa-data-flow-analysis/scripts/nextest_evidence.py)
or verify equivalent behavior. Keep discovery and setup separate. Give each
attempt an unused path under a private evidence root outside the temporary
tree. The helper creates the directory and saves `result.json` and up to
4 MiB of original `junit.xml`. Include the helper in the runner's input hashes.
Pass the loaded [verification module](../../../../scripts/verify.py) and the raw,
bounded execution callback for the test row only.

```python
from runpy import run_path

helper = ROOT / ".agents/skills/testing/qa-data-flow-analysis/scripts/nextest_evidence.py"
run_with_junit = run_path(str(helper))["run_with_junit"]
xml = run_with_junit(verify, row, work, evidence / "attempt-01",
                     lambda: verify.ENV.run(invocation, **options))
check_budget()
check_staged_inputs()
observe(xml)  # Reconcile exact selected cases, outcomes and totals.
```

Clear the previous report before launch. Save the original result and any
fresh XML before checking exit status, post-run checks, parsing or teardown.
Preserve the primary command failure if capture also fails. Missing or invalid
required evidence leaves the run incomplete. Keep partial bytes for diagnosis.
On a raised exception there may be no result object. Retain the outer failure
log and perform required cleanup on every exit. Review private outputs before export.

Exercise [the host controls](../qa-data-flow-analysis/scripts/test_nextest_evidence.py)
when changing this path. Verify that a child emitting failed XML and returning
nonzero leaves the original bytes and exit after cleanup. Check success, a stale
report with no replacement and a retry that would overwrite a prior attempt.

If evidence was lost, retain the surviving receipt and name the gap.
Compare the report UUID to the single nextest run ID in that command's
original output with `junit_run_id` before crediting cases. Require distinct
identities across replay executions. Compare inputs and executed cases.
Count repeated cases once for distinct coverage. A later XML file or an
earlier digest cannot recover the missing original.

## Check reported test observations

Use this step when a functional review credits behavior to a focused
nextest run. Keep source inspection, arithmetic oracles, analyzer paths,
failed attempts and open questions separate. A source-only review needs no
test run or empty observation file.

1. Before drafting the conclusion, have the evidence reviewer work from
   original inputs, discovery, execution and test bodies. For each proposed
   observation identify the exact case, consumer, value and assertion that
   would fail under the competing explanation. Follow helpers, loop rows,
   guards and early exits. Check that success requires reaching the assertion
   for that case. If conditional execution is ambiguous, require a direct
   witness or leave the branch open. Match the full module and binary,
   test attribute and active configuration to the named Rust function.
   JUnit records test outcomes only.
2. Record one fact per case and assertion in the existing task evidence.
   Use separate IDs for different schedules or owners. Comparing an input field
   before and after the call checks that field on the input. A returned
   value needs its own observation. Identify the actual owner of a slot and distinguish a
   prepared draft from an already committed destination. Combining two
   histories requires a case that exercised both conditions together.
3. Before drafting, have the reviewer record the exact JSON file SHA-256
   separately in the existing review receipt. Use that digest for both
   commands. Never derive a replacement digest from a revised draft. For retained
   focused Engine runs use [check_claims.py](../qa-data-flow-analysis/scripts/check_claims.py).
   It reads the original attempt layout from the
   [cloud handoff](../../../../tasks/codeql-cloud-handoff.md#engine-functional-review-at-9066f0f6).
   Work from a verified local snapshot. Keep the checker and its repository
   imports in the trusted checkout, separate from the supplied evidence.

Example of one row in the reviewer's JSON export (illustrative fixture).
Paths start at the evidence or candidate root. Use a full binary and test
name, the original JUnit UUID and the dependency profile. Lines are one-based.
`entry` names the test declaration, `case` the distinguishing input or
schedule, and `via` the ordered helper call sites from the test to the
assertion. Use `[]` for a direct assertion. Copy the whole assertion through
`);`, stripping each line and joining with one space.

```json
{
  "age-input": {
    "run": "validation/default-run-01",
    "uuid": "43d191ee-214e-458a-8adb-a1a236643879",
    "profile": "default",
    "binary": "example",
    "test": "tests::keeps_age",
    "entry": "src/tests.rs:5",
    "case": "src/tests.rs:6",
    "via": ["src/tests.rs:8"],
    "assertion": "src/helpers.rs:13",
    "expression": "assert_eq!(input.age(), original);",
    "fact": "After the accepted update the input retains its original age."
  }
}
```

Run from the trusted repository root. Set `SHA` to the independently verified
full product commit, `SOURCE` to its tested snapshot, `EVIDENCE` to the
parent of the listed run paths and `ROWS` to the frozen JSON file. Read
`REVIEW_SHA256` from the independent receipt. Set `REPORT` to the final Markdown path.

```sh
checker=.agents/skills/testing/qa-data-flow-analysis/scripts/check_claims.py
python3 -I -B "$checker" --candidate "$SHA" --source "$SOURCE" \
  --evidence "$EVIDENCE" --observations "$ROWS" --review-sha256 "$REVIEW_SHA256" --render
# Insert that entire block once. Check the finished Markdown before export.
python3 -I -B "$checker" --candidate "$SHA" --source "$SOURCE" \
  --evidence "$EVIDENCE" --observations "$ROWS" --review-sha256 "$REVIEW_SHA256" --report "$REPORT"
```

The helper matches the original discovery (`01-result.json`), selection
(`command.json`), `inputs.json`, both execution records (`02-result.json`
and `execution/result.json`), original JUnit and `summary.json`.
It checks cited source hashes, simple rustfmt function names and call sites,
literal `assert!`, `assert_eq!` or `assert_ne!` expressions up to 40 lines,
and the exact reviewed block. The checker cannot resolve Rust dispatch or
interpret natural language. Use manual review for complex macros, nested
statements or ambiguous names. The reviewer must check which object the expression reads,
whether the case ran and whether the wording follows. Keep all automated observations
in the block. Elsewhere cite IDs and check the summary, tables and final
message for stronger or unmarked claims.

Retain the reviewed rows, report and checker result together. On disagreement
preserve the first failure and withhold the affected credit. Correct the report
or independently review changed evidence before regenerating. For an unsupported
runner or source form, document the equivalent manual checks and their limits.
Never label them an automated pass. Independently supported conclusions stand.
When editing the checker, run the [focused controls](../qa-data-flow-analysis/scripts/test_check_claims.py)
and replay a reviewed block with one changed statement.

## Finish and retain limits

Report the database/source/target identity, query/model version, extracted
denominator, executed controls, actual paths, confirmed guards and unresolved
coverage. Pair the result with focused behavioral tests; select Miri, fuzzing,
Loom, Kani, Lockbud or cargo-vet through
[configured tooling](configured-tooling.md) when their distinct guarantee matters.

Use compact record in existing task, proportional to question:
attach query-specific identities, controls, counts and result paths to the
[existing flow-ledger item](flow-audit.md#record-results-in-the-existing-ledger).
Reuse shared identity, trace and frontier fields; table adds no second mandatory
ledger. Retain all applicable query evidence.

| Field | Record |
| --- | --- |
| Question/expectation | Requirement ID, source, sink, forbidden effect and valid neighboring case. |
| Trace | Producer/location → representation or stored field → checked result/branch → actual consumer; guard owner and changing context at each relevant hop. |
| Identity/scope | Dirty candidate inputs; database/source archive; CLI, Rust library and model hashes; declared/requested/effective compiler; target/features/cfg/dependency-body coverage. |
| Analyzer controls | Expected and actual endpoint pairs, absences, deliberately broken controls, model contribution, path limits and raw result links. |
| Product observation | Consumer and condition, [selected test and assertion](../qa-regression-selection/SKILL.md), observed value or transition, original or replay evidence. |
| Verdict | State what source inspection, resolved or modeled paths and execution each establish. Mark untested requested outcomes explicitly. |
| Gaps/next action | Missing configurations, models, bounded-path truncation, unresolved external/native seams and their owner. |

Single rendered path is no exhaustive inventory. Multiple routes may collapse to
one alert; bounded partial-flow trace is no complete source-to-sink result.
No path under stated model is narrower than no defect.

The server has an explicit tool allowlist, bounded protocol and an offline OS
sandbox. Its bundled Zod advisory remains recorded; these restrictions do not
make dependencies vulnerability-free. The launcher enforces process limits and
terminates timed-out work; RAM hints are not an aggregate memory quota. Keep
timeouts, unavailable checks and extraction warnings visible. Do not bypass the
launcher, enable hidden tools, fetch packages or accept test baselines to turn a
failed or incomplete analysis into a pass.
