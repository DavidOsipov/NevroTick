# Cloud continuation: Rust data-flow audit

## Current status and next route — 26 November 2026

The [15 November cloud scan](#cloud-refresh-and-completed-scan--15-november-2026)
completed on `bb90f0c`; its results retain that exact candidate and extraction
scope. Read the [later supplied-audit reconciliation](#supplied-enginecore-taint-audit--local-reconciliation--17-november-2026)
before reusing reported findings. The rejection-counter lead is already repaired;
changed consumer inputs require fresh admission. Current product order remains
in [development §7](../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent).

For a separately admitted data-flow question, use the
[current-source pilot order](#current-source-pilot-order) with independent
source-derived selectors and controls. These conditional pilots remain
unexecuted and do not change product priority. The original prompt, twelve-selector
expectations and cloud sequence below are historical initial-handoff material.
**Do not resume local analysis.** The four SAST jobs in the security workflow
remain deferred. See the [Rust correctness checks](../tools/codeql-correctness/README.md)
for the separate CI job and its limited evidence. This routing
grants no execution authority or general SAST/native/release pass; existing
holds remain.

For Engine functional work, read the [3574f3a7 continuation](#engine-functional-review-at-3574f3a7)
and apply the [inventory check](../.agents/skills/testing/references/codeql-data-flow.md#before-a-dependent-query)
before dispatch. The affected second-pass environment has no confirmed cleanup.

**Historical initial owner request:** move the reviewed work into the active local `main` checkout and
hand unfinished CodeQL analysis to a cloud AI. **Do not resume local analysis.**
This continues the existing [GUI audit/evidence record](slint-gui-handoff.md#rust-data-flow-audit-and-text-range-lock-repair--6-november-2026),
not a new product implementation plan.

**CHECK mapping clarification:** use the
[canonical acceptance catalog](../docs/windows-time-architecture.md#202-acceptance-catalog).
Generic source/SAST references to CHECK-22/25 in dated entries below used an
incorrect label: applicable tooling controls belong to CHECK-19, domain invariants
to CHECK-25, and independent exact-candidate review to CHECK-24. CHECK-22 concerns
accessibility. This corrects routing only; historical candidates, raw results and
execution dispositions remain unchanged and supply no accessibility pass.

## First message to the cloud AI

**Historical initial prompt:** retained verbatim for provenance. Use the
[current status and next route](#current-status-and-next-route--26-november-2026)
before planning further analysis.

> Continue the Rust data-flow audit in this repository using
> `.agents/skills/testing/qa-data-flow-analysis/SKILL.md`. Read this handoff,
> `AGENTS.md`, `docs/README.md` and the testing contract first. Preserve other
> workers' changes. The AccessKit deadlock repair is already committed; the local
> CodeQL runner, portable queries and evidence summary are in this checkout.
> Qualify an isolated cloud environment with adequate measured resources, freeze
> the exact candidate, then complete the selected data-flow questions and their
> independent controls. Investigate unexpected paths in actual callers, reproduce
> credible defects behaviorally and fix only validated issues. Report incomplete
> stages honestly; inventories and empty results are not security clearance.
> Keep formal proof work, Windows execution, fuzzing and storage holds intact.

## Candidate and code already handled

- Signed commit **`bd1f7c4a44e4a8dcf31fa6ca650b3a0cea1dd83e`** is on local
  `main`. It repairs inherited AccessKit same-range comparisons that could acquire
  one read lock twice while a writer waits. Both native comparison consumers use
  the same alias-aware helper; distinct operands retain simultaneous guards.
- Its regression distinguishes the old two-read sequence from the repair;
  eleven portable ingress tests, strict Clippy and the UI text gate passed.
  Native Windows COM/concurrent-mutation qualification remains open. See the
  existing audit record for the exact scope and Python check counts.
- The subsequent runner changes select one Cargo compilation job, a 4096 MB
  CodeQL RAM hint, 1800 CPU seconds and 4096 descriptors. The shared runtime's
  default remains 256 descriptors. They retain twelve analyzer threads,
  8 GiB per-process address space, 128 tasks, 300-second MCP requests,
  600-second extraction/finalization, offline execution, immutable tool/library
  pins, the tool allowlist and source/alias guards. A bounded finalization command
  reuses retained extraction after an import failure; it does not rerun Cargo.
- **56 focused Python controls passed** for the runner/resource/argument changes.
  These tests qualify those controls, not product data-flow or native behavior.
  The proposed 6144 MB/auxiliary-JVM adjustment was interrupted before adoption;
  it is **not** the checked-in or qualified profile.
- Another AI owns unfinished rational-seconds/engine changes in the active local
  working tree. They were excluded from the frozen analysis. Preserve them;
  inspect current Git state and manifests before choosing the cloud candidate.
  Existing local dirty work is not automatically present in a remote clone.

## What local CodeQL actually established

The local CLI was **2.27.3**, `codeql/rust-all` **0.2.24**, Rust **1.99.1**.
The library source pin is
`a1575b98a8cc19bcfa7bb6cb41be688cb3dae65c`.

The frozen **`bd1f7c4` product projection** retained 343 exact Git files, including
227 Rust sources, all six workspace crates, both local derivatives and their
build/resource inputs. It omitted unrelated tool/formal/design workspaces;
no Cargo selection was changed. Its source-manifest SHA-256 is
`d30a884b739a9a6d829f0b4814119cc2dfc22334322b349dd5107161141149a6`.

| Stage | Actual result |
| --- | --- |
| Extraction and finalization | Passed after runner corrections; successful import took about 90 seconds and peaked at about 3.2 GiB RSS. |
| Function inventory | 16,699 result rows; complete decoding to a file succeeded. Includes tests and generated declarations, not 16,699 independently reviewed functions. |
| Source/sink selectors | All **12** rows exactly matched independently prepared expectations. |
| `LocalFlow.ql` | Compiled, but evaluation failed with **ENOSPC** in derived query cache. No admitted flow result. |
| `GlobalFlow.ql`, `GlobalPaths.ql` | Not run after the failed prerequisite. |
| Broken-selector controls | Prepared and reviewed; not run on this candidate. |

Host/implicit-all-features/test-cfg extraction is not Windows qualification. Windows-only
modules, archived native modules and some macro expansions were unavailable,
including a Tokio `select` expansion. Inventory membership alone does not prove
all call targets or generated/native effects were modeled.

A separate hosted scan of predecessor `2685981` used CodeQL 2.27.4 and returned
16 detections. Source review found test fixtures or nonce buffers fully overwritten
before use; no actionable vulnerability was established from those detections.
That is separate evidence, not a successful local product flow scan. The AccessKit
finding came from independent source/concurrency review, not a CodeQL alert.

## Portable material and independent expectations

Use [the query bundle](../tools/codeql-audit/README.md). It includes exact authored
queries, pinned dependency closure, [expected rows](../tools/codeql-audit/queries/expected.json)
and a [compact evidence summary](../tools/codeql-audit/evidence-summary.json).
No local database, library binaries or vendor directory are bundled.

For the original candidate:

- `Selectors.ql`: exactly twelve endpoint rows.
- `LocalFlow.ql`: exactly `ui_raw` and `engine_bytes`; `ui_field` and
  `engine_slot` absent.
- `GlobalFlow.ql`: exactly `replace_raw`, across
  `UiDrafts::replace → RawText::parse → to_owned` receiver; `replace_field` absent.
- `GlobalPaths.ql`: inspect the same global endpoint pair and reconcile the path
  with the table result. This is the same question, not another guarantee.
- Broken queries: empty results; comparing them against the healthy expectations
  must fail. Contradictory selectors may be optimized away, so this establishes
  selector/oracle sensitivity, not execution of a faulty program or complete
  qualification of the data-flow engine.

No custom sanitizer or additional flow step was invented. Validation is not a
barrier for expected value propagation. Field/slot negatives concern value flow,
not control dependence or authorization. Tooling/documentation-only commits may
retain the same product inputs: verify byte/configuration equality before reusing
these facts. If relevant inputs change, derive new endpoint facts from source
before execution; never learn expectations from an observed empty result.

## Cloud execution sequence and finite exit

**Historical initial sequence:** its twelve-selector pilot belongs to the
original candidate. Further analysis follows the
[current status and next route](#current-status-and-next-route--26-november-2026)
and requires fresh source, controls and environment admission.

1. Inspect the actual cloud environment and applicable environment skill. The
   local launcher assumes a separately installed WSL tool store and installation
   records; its absolute paths do **not** exist automatically in the cloud.
   Qualify equivalent isolation/admission with the pinned tools before executing
   Rust extraction: `--build-mode=none` can still run build scripts/proc macros.
   Keep credentials/network outside the execution boundary, source immutable,
   dependencies/features/licences admitted and outputs privately owned.
2. Freeze one candidate and its manifests, lockfile, query/model bytes, target,
   features/cfgs and expected controls. Keep custody hashes outside writable
   analyzer output. Rebuild rather than silently reuse a stale database. A prefix
   match or pre/post finalization snapshot does not establish historical database
   freshness; bind any reused extraction to its original protected source receipt.
3. Preflight RAM and scratch storage. Local failure modes were compiler-thread
   exhaustion, importer heap exhaustion, descriptor exhaustion, stdout buffering,
   then query-cache disk exhaustion. These were tool/environment failures, not
   product counterexamples. Reuse the corrected compilation and descriptor
   settings rather than replaying the failed bootstrap configuration.
4. Run the twelve selectors first, then local/global flow and discriminating
   controls, one query at a time. Retain exit codes, BQRS metadata, complete decoded
   rows, query hashes, paths and exclusions. Write large decoding output to a file
   or paginate; the full inventory exceeded the tool's stdout buffer.
5. For a credible unexpected path, inspect the actual producer, checked result,
   state/guard ordering and consumer. Challenge a competing explanation. Require
   an independent behavioral RED, healthy neighbor and smallest causal GREEN
   repair. Resume broader packet-admission, catalog/publication, state and output
   questions through the existing data-flow skill after this pilot works.
6. Stop at completed selected questions or a documented bounded environmental
   failure. Do not substitute helper checks, repeated setup loops, source-only
   inventories or a favorable count for the requested product result. Record
   remaining work in the existing audit chain, and report the exact candidate.

The 4096 MB hint yielded only a **1800 MB query-worker heap** locally, below the
pinned CLI's 2 GiB stage-cache threshold. Logs showed cache churn; derived cache
reached about **4.3 GiB** and temporary demand exhausted free space. A larger cloud
RAM hint/worker heap is a **proposal requiring environment qualification**, not a
previous pass. Keep auxiliary JVMs distinct from the analysis worker, verify
actual heap/RSS and retain finite wall/CPU/process/file budgets. Any cloud-specific
profile change needs its corresponding policy/guard controls.

`--max-disk-cache=1024` is a possible cache-trimming setting, **not a hard quota**:
essential live pages can exceed it. `--min-disk-free` is ignored when an explicit
maximum is set. Monitor actual free space and retain a stop reserve; do not wait
for ENOSPC again. The [official query-run options](https://docs.github.com/en/code-security/reference/code-scanning/codeql/codeql-cli-manual/query-run)
and [cache cleanup modes](https://docs.github.com/en/code-security/reference/code-scanning/codeql/codeql-cli-manual/database-cleanup)
explain these controls.

## Local checkpoint and preservation

All local analysis jobs were stopped. The failed derived cache was removed after
verifying all 958 imported extensional-relation files stayed unchanged. The copied
vendor cohort was verified after use and removed; original vendor files were
untouched and temporary Cargo configuration was restored. No unrelated cleanup,
Windows product run, formal job, fuzz campaign or alert dismissal follows from
this handoff.

Raw local evidence remains under
`/home/david_osipov/.local/share/nevrotick/codeql-work/results/product-bd1f7c4/`;
the completed database is under `codeql-work/databases/product-bd1f7c4-serial`.
These are local references, not cloud inputs. Rebuild in the cloud unless David
separately transfers and you re-admit them. The portable summary preserves the
key results; do not copy stale caches or require a multi-gigabyte upload merely
to continue.

OD-10's post-V1 formal deferral and all existing Windows/fuzz/storage/UI/package
holds remain. This audit grants no production sample eligibility, clock authority,
Windows enforcement, complete security certification or release approval.


## Local text-inventory and analyzer-output repairs — 7 November 2026

David supplied two additional tooling findings and authorized continuing the
issue-repair workflow. The quoted `/workspace` handoff at line981 is not present
in this checkout: its tracked predecessor has175 lines. Its quoted four-open count is
not adopted as a current local status. This checkpoint independently checks the
two named paths. The preceding AccessKit source repair and BH-TOOL-01 have their
own current records; native qualification and the other existing holds remain.
No new CodeQL scan, Rust/analyzer campaign, formal or Windows execution occurred.

Owners: GUI localization/source inventory under OD-15 and the source-preparation
subset of CHECK-22/25; verification admission and independent evidence under
CHECK-24/25. Pinned Linux/WSL Python3.12 is the required environment. Independent
expectations are rejection of missing/unowned live text and controlled incomplete
reporting for invalid/linked/over-budget output, with hashes of the same admitted
bytes. CHECK-20/26 source/graph obligations and every native/product gate remain.

**Slint inventory — confirmed and repaired.** `_nodes` only examined200 characters
before an opening brace. Longer whitespace made a live native control typeless,
losing its text-binding custody. An actual full509-ID source snapshot first
passed healthy; three injected, long-spaced Text variants (missing/unowned/literal
text) also passed incorrectly, producing the intended RED. The retained83-test
run has25 failed subcases, not25 separate product defects. The repair scans the
immediate header tokens backwards under existing source/node/depth/edge limits,
retains named-instance identity and shares that header with literal-false parsing.
It does not rescan the whole preceding source or become a general Slint compiler.

All85 focused text-coverage tests pass, covering long spaces/comments/newlines,
named gaps around `:=`, inheritance/instances, exact literal-false versus dynamic
conditions, long type tokens and inert comments/strings. Source bookends match.
The real `check-ui-text.py --root` entry also passes509 active/509 used IDs,
zero errors, with unchanged semantic fingerprint
`34c97f8a74a9559ae998f55389bedd9f92bb3f878e72df84d090372053a69e80`.
This is source-inventory evidence, not independent translation approval, rendering
or native accessibility qualification. Parser SHA256:
`7e08b0c7f9b881b5e72198a9e4e89562b9d463227d78f944d960fd528f4e48b8`.

**Analyzer outputs — confirmed and repaired.** The real shared analysis-lane
entry accepted linked coverage/outcomes reports after sandbox execution. The
original124-test RED retained exactly two intended linked-file failures and a
healthy coverage/mutation neighbor; no resource-exhaustion experiment ran.
Generated-file reads now traverse directories through no-follow descriptors,
accept only one owned regular inode, bound bytes before reading and recheck
file/directory attachment and metadata. JSON is strict UTF-8, duplicate/nonfinite
rejecting and bounded before decoding:64MiB JSON,16MiB logs, depth64 and4million
structural markers. These are admission ceilings, not measured host RSS/time
limits. Paths are capped at4096 UTF-8 bytes/64 components, with raw strings bounded
before Path construction/opening. Healthy coverage above1MiB remains accepted;
inspected retained coverage reaches4.44MiB, so a1MiB blanket limit was rejected.

The shared lane, dedicated rational/window coverage, Core per-outcome/accounting
and engine/domain/window baseline paths all use this boundary. All three Core
log-hash branches and dedicated baseline hashes derive from the same retained
bytes, without a second path read. Coverage/mutation thresholds, native exits,
required test/doctest counts, descriptors/equivalences and operation reservations
remain enforced. Policy/inventory decoders and deferred formal readers were not
changed. Shared helper SHA256:
`d4693f94f665fffd62a9afd526921a134443f97aa9b835665cfa20fcfafff3b8`.

The final shared suite passes136 tests. A further causal path-budget RED and its
correction are retained. Controller RED showed a healthy baseline alongside the
unwanted second hash read; repaired engine controls pass52 tests including that
case, dedicated baseline controls pass2, and focused Core output/accounting
controls pass4. The first controller integration exposed a missing hashlib import
and remains failed; the import was corrected and the affected cases rerun.
Together with the Slint suite, the final selected sets contain279 distinct passing
Python tests; filtered repetitions receive no additional count. Strict workspace
policy and changed-line whitespace checks pass. Four genuine retained coverage/
outcome reports also pass the new reader; this is compatibility replay, not new
Rust execution or a fresh mutation/coverage score.

**Limits and retained failures.** The broad19-test rational/window suites are not
green: historical374/370-input admissions reject the current377-input tree before
many cases reach their targets. One newly changed rational object-error wording
expectation was separately corrected to the same specific semantic rejection and
rechecked in the passing dedicated tests. All other initial binding failures stay
recorded; no historical recipe or score was rewritten. An overbroad Core suite
was interrupted as incomplete using exact argv/cwd/stdout/PID-start ownership;
the four changed-consumer controls then ran to completion. Independent reviewer
`tooling_findings_review` (initial `fork_turns="none"`) inspected source, causal
logs and final routing, finding no remaining material defect in this bounded
repair. The reviewer ran no jobs and its agreement adds no executions.

Evidence root:
`/home/david_osipov/.local/share/nevrotick/dependency-refresh-20261106-v1/bughunt-text-and-reports-v1/`.
It retains all RED/GREEN/partial logs, process-interruption custody, actual CLI
result and report replay. `policy-binding.json` binds current377-input candidate
`23667e60971adc5d3bc1da4e4dfdcba58d8fc4cb6f400ad103ad192979b36f5d`;
older native receipts retain their original helpers/candidates. Existing staged
work remains separate. No staging, commit or push was performed by this work.
Resume the ordinary product queue; no Windows, fuzz, storage, UI, package or
post-V1 formal disposition is lifted.

Final guard refinement removes generated-path `resolve()` calls before bounded
admission; leaf no-follow checks retain explicit errors and the shared reader
enforces every ancestor. Policy/receipt readers keep their original behavior.
The fresh final baseline controls pass4 cases and final Core controls pass all
four in separate owned processes; the engine suite again passes52. The actual
resolve/hash spies execute their originals if reached, so they are not substitute
oracles. `closeout.json` is the final identity/result record; the earlier
`final-source.json` predates this last guard refinement. Its source values remain
preserved as an intermediate snapshot. The tracked predecessor's175 lines were
verified with Git; the initial custody note's166-line estimate was inaccurate.

The continuation rechecked both repaired production helper hashes against these
retained identities and reran the focused suites with the pinned Python3.12:
all85 text-inventory and136 shared-analysis tests pass (221 distinct tests).
This is a fresh Python regression check, with no resource-exhaustion experiment,
Rust/analyzer campaign or Windows execution. No staging, commit or push follows.

Two further read-only reviews confirmed the current parser/helper hashes above
and found no remaining bypass in these selected paths. The hostile Slint cases
call the real `checker.check` consumer used by the CLI; the retained public CLI
execution is its healthy control. Shared reader/test bytes still match the repair
receipt. Later Core/Engine additions have separate candidates: the old controller
results do not qualify those complete current scripts. After the N3 role update,
all65 selected Engine/series admission controls pass in
`dependency-refresh-20261106-v1/n3-series-python-controls-v2.log`. This adds current
Python admission evidence, with no new native, resource-exhaustion or whole-product
claim. The quoted remote four-open count remains unreconciled locally.

## Retired local extraction data — 7 November 2026

Under David's unused-evidence cleanup instruction, the obsolete
`codeql-work/databases/product-bd1f7c4-serial/db-rust` extraction relations were
removed. The surrounding metadata and existing `src.zip`, diagnostics, logs,
source receipt and all query results remain. This historical directory is no
longer a queryable database without rebuilding; the cloud rebuild direction
above remains current. The source receipt binds343 committed files to
`bd1f7c4a44e4a8dcf31fa6ca650b3a0cea1dd83e` and retains SHA256
`d30a884b739a9a6d829f0b4814119cc2dfc22334322b349dd5107161141149a6`.

Fresh MCP metadata lists only the separate October29 `/work/database` fixture;
it, installed tools and running services were preserved. No matching readable
process argv/cwd/fd/map or explicit mount used the retired product directory;
three inaccessible process scopes remain a limitation of that sampled check.
All410 protected files and the Git index were unchanged across deletion. Actual net recovery
is574398464 bytes; available5628305408 bytes was observed after deletion, before
later build work. No new archive, compression, unregister or process stop occurred.
Receipt `dependency-refresh-20261106-v1/codeql-derived-index-cleanup-v1.json`
SHA256: `273510a445b4f87cdf9ea3e19a46dc48032bb45bc0ceed678896e0745e1d435d`.

## Imported full-repository findings — 9 November 2026

David supplied five findings observed at `6b947c5`; this repair starts from clean
`fb57533ac0094e6f376ae314ea9a08ad641e86d4`. CSV input SHA256:
`8365609c47be9d944fbf7dc3755fbc3c5194684914affa3e7b29d390d12fbfa3`.
These are imported source findings, not a newly executed CodeQL scan. Coordinator
owns integration, shared policy/workflows and compiler execution; complementary
workers own the AccessKit, download and advisory boundaries. Formal work remains
post-V1; the current Sandbox application-control block, S134, fuzz, storage and
UI deferrals remain in force.

| Imported occurrence suffix | Confirmed mechanism and source repair | Independent expected result |
| --- | --- | --- |
| `16baccac32171bfb1c7b3f4b` | AccessKit's callback used an externally mutable HWND property as a Rust pointer. Owner-thread registrations replace it; callback-held `Rc` retains state across reentrant Drop. | Replacing one window's property with another live owner's address cannot select the other owner. Normal focus and teardown still work. |
| `63e6b7c74fb0e4d99ebdd8c0` | Numeric `WM_NCDESTROY` suppressed teardown. Removal now checks the actual registration, native owner thread and chain head; later subclasses retain state-free forwarding. | A forged message never authorizes freeing a still-addressable callback target. Drop, replacement generations, later chains and failures preserve safe custody. |
| `2182802f85a15ac68451c386` | Setup/CI accepted unbounded response bodies before hashing. Python/PowerShell helpers stream within explicit limits, preserve digest/TLS checks and publish only after acceptance. | Missing/false length headers and oversize bodies cannot exceed the admitted body extent; failure preserves the previous destination and stops downstream extraction. |
| `8a42e166996c147529486ce4` | Fresh advisory/index acquisition had no aggregate filesystem quota; inventory/receipt consumption was unbounded. Require a dedicated quota filesystem, bounded writer supervision and shared finite namespace/body/receipt/export custody. | Unbounded/nonprivate roots and excessive files, bytes, depth, linked/special or changing data refuse before acceptance; partial work cannot emit a valid receipt. |
| `e8021239cf1bda9895a4782d` | Mutable terms HTML selected an unrestricted request URL. Xwin now requests only the reviewed policy-owned DOCX URL paired with its unchanged digest. | Hostile HTML cannot cause a new request authority; the pinned document remains usable. |

The AccessKit threats require an allowed peer at equal/lower target integrity;
Microsoft documents cross-process property changes under
[SetPropW's UIPI rule](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setpropw).
The safe old-source controls demonstrate wrong-owner selection and skipped
teardown without dereferencing a freed object. They do not demonstrate a native
peer-process exploit or privilege escalation. The repair adds only the existing
Windows dependency's `Win32_System_Threading` feature and a checked owner-thread
query; registry versions, lockfile and shipping roles remain unchanged. Exact
derivative bytes and the expanded Windows feature row are re-admitted separately.

Download controls use tiny synthetic responses, including the real setup entry
point and its actual consumer. Review additionally reproduced a cache replacement
between acquisition and consumer reopening; the immutable returned bytes now
receive the expected hash check. Another review rejected the new PowerShell
helper's assumption that Framework `ReadAsync` cancellation interrupts a pending
body read. It now requires synchronous read-timeout support and checks elapsed
time before/after reads. This is not a measured strict wall-time/native-completion
guarantee; timeout-incapable streams fail closed. No Windows/PowerShell execution,
installation, elevation, protection relaxation or host fallback occurred.

CI archives retain their existing hashes, three-attempt limits and outer
deadlines. Explicit body caps are 32 MiB for nextest, cargo-deny and Gitleaks,
and 1 GiB for CodeQL's retained preparation. Official release metadata reports
12,155,366 / 4,936,832 / 8,230,402 / 695,275,440 bytes respectively. This changes
no CodeQL execution deferral. Xwin uses separate code-owned archive/catalog/terms
ceilings; no mutable HTML expands its authority.

Advisory acquisition requires total filesystem capacity ≤512 MiB and ≤16,384
inodes, not merely sampled free space. The bounded consumer admits ≤64 MiB per
file, ≤512 MiB in aggregate, depth16, paths1024 UTF-8 bytes and an 8-MiB receipt.
The retained 1,550-file healthy snapshot remains within those bounds and matches
its receipt, but belongs to a different standalone laboratory lockfile. It is
not a current-main dependency admission pass. The caller owns the quota mount;
CI prepares it and preserves a
primary acquisition failure if cleanup also fails. Actual new quota-backed
cargo-deny acquisition and inode/byte exhaustion have not been executed locally.

Evidence is under the existing local maintenance root
`/home/david_osipov/.local/share/nevrotick/security-findings-20261109-v1/`.
The bounded actual-module facade runs on Linux with inert Win32/accesskit APIs;
it does not compile a Linux AccessKit backend. Its maintained entry point is
`scripts/verify-accesskit-subclass.py`, also wired into CI. The baseline projection
executes only three safe controls; the unsafe old reentrant-lifetime cases are
never run. Original controller/accounting failures remain recorded separately
from intended behavioral RED. Native USER32/UIPI/UIA, actual HWND-generation and
subclass-chain behavior, Application Verifier/PageHeap, resource retirement and
the applicable critical-file coverage/mutation gates remain unqualified. A source
repair and host facade pass do not close those Windows/release obligations.
The restoration-failure control catches a Drop panic outside FFI; a restoration
failure reached through `WM_NCDESTROY` can still abort at the extern boundary.
General nested activation-state access also retains the pre-existing `RefCell`
panic limitation. The reentrant Drop repair establishes neither of those broader
reentrancy guarantees; retain them in the existing native/lifecycle review scope.

**Integrated source result:** all five supplied mechanisms have causal repairs.
The unchanged baseline projection passes the healthy control and fails both
targeted AccessKit assertions; the repaired actual-module facade passes all
13 discovered cases, including reentrant Drop, later-chain forwarding,
constructor/restoration failures and detached update refusal. No ignored or
filtered cases enter that count. Selected Python regression suites pass334
distinct tests after correcting one stale fixture's exact file inventory; its
original four errors remain in the receipt. The configured actionlint/ShellCheck/
offline pedantic zizmor checks pass both workflows and their healthy/rejection
controls. Both actual frozen Cargo metadata/tree target rows pass all20 commands;
they establish the reviewed Windows feature delta, not compilation or advisory
analysis. A controller initially selected the wrong tree-scope argument and then
overselected an unmounted advisory executable; those setup failures remain
separate from the successful graph commands. The current-lock fresh dependency
row and actual Windows-target build/native/metric gates remain unfinished;
no missing prerequisite was bypassed to execute package code.

**Hosted invocation correction:** signed source checkpoint `8fce18b` passed
Repository security. Its first hosted Rust run
[42634859040](https://github.com/DavidOsipov/NevroTick/actions/runs/42634859040)
stopped before the new facade compiler, vendor acquisition or advisory writer:
the existing compiler setup exports `RUSTUP_TOOLCHAIN=1.99.1`, and the new direct
runner deliberately rejects inherited compiler overrides. This was an
integration error, not a Rust assertion or advisory-quota failure. The workflow
now removes only that manager selector for this one command, while retaining
the explicit pinned toolchain path, binary/version checks and rejection of other
overrides. An actual-shell regression was RED with the inherited selector and
GREEN after the change; a separate real invocation in that same inherited
environment passes all13 cases. No global environment rule or hold changed.

**Hosted quota correction:** the next Rust run
[42636485830](https://github.com/DavidOsipov/NevroTick/actions/runs/42636485830),
on signed `8abc57e`, passed the actual13-case facade, vendor acquisition and
bounded nextest/cargo-deny downloads. The dedicated quota mount admitted
successfully. Acquisition then stopped with `ENOSPC` while unpacking a dependency
source: cargo-deny's `fetch index` invokes `cargo fetch`, so the intended metadata
operation also downloaded crate sources. The log does not distinguish byte from
inode exhaustion. The frozen dependency and portable product rows did not run.
This was an acquisition-scope error; the storage limit remains unchanged.

The repaired sequence uses pinned `cargo update --workspace --locked`, then
`cargo-deny --locked fetch db`. Cargo's
[workspace update rule](https://doc.rust-lang.org/cargo/commands/cargo-update.html)
preserves locked non-workspace dependencies; `--locked` refuses a required lock
change. Each stage additionally checks the exact lock hash and bounded metadata
inventory, refusing source/archive payloads. Both actual commands and timestamps
enter the receipt; freshness starts at the earlier stage. A real pinned-Cargo
control inside the configured isolated network namespace passed: a local sparse
registry first exposed1.0, then1.1; a fresh metadata-only home preserved the exact
1.0 lock and requested zero archives, while a separate fresh `cargo fetch --locked`
home requested exactly the checksum-bound1.0 archive. No package/build-script
compilation or public registry request occurred. The server terminated and all
three commands exited0. Its maintained test runs after CI compiler preparation.
The refreshed acquisition controls pass34 tests (two targeted RED failures before
repair, with27 healthy controls); current-lock hosted acquisition and subsequent
dependency/product rows still require the next changed-candidate run.

**Hosted final source checkpoint:** signed `f2f0f52` passed
[Rust product checks, run42640100725](https://github.com/DavidOsipov/NevroTick/actions/runs/42640100725)
and [Repository security, run42640100758](https://github.com/DavidOsipov/NevroTick/actions/runs/42640100758).
The new real-Cargo control,13-case facade, actual quota-backed metadata-only
acquisition and current-lock dependency row all passed. The complete configured
portable format/compiler/Clippy/rustdoc, package tests/doctests and selected
optimized rows then passed. This resolves both hosted integration failures
above without increasing acquisition limits or weakening isolation. Raw output
and final observation remain under `metadata-only-repair-v1` in the same local
evidence root. No native Windows, new critical-file metric or release pass follows.

## Cloud refresh and completed scan — 15 November 2026

David requested fresh CodeQL analysis in parallel with his WSL Core/Engine work.
Cloud `main` was fast-forwarded to
`bb90f0c5eee4e356fe1391f38d241b7c47a48e3e`. Ten pre-existing changed files were
preserved in stash `1c8488d18c9d7f3a0bc2092cf9151cc6ed8b17ec` and an independent
byte/patch backup; they were not reapplied. Unpublished WSL work is excluded.
This checkpoint changes documentation only, preserving coordinator ownership of
Core/Engine, manifests, lockfiles, verification policies and hosted workflows.

This continues CHECK-22/25 source/security analysis and CHECK-24/25 evidence
custody. The fresh immutable product projection has 608 files, including 294
indexed workspace Rust files. Its manifest SHA256 is
`c81b5a465873df14ea4646ba0fbcd40dfcbccf44627e2cfd98256b209c10ef15`.
All four fresh databases archive those 294 Rust inputs byte-exactly. Root-only
Cargo discovery excludes independent lab/fuzz/formal workspaces; path dependencies
remain available to Cargo, with dependency bodies not selected for extraction.

The external owner-authorized tool profile uses CodeQL **2.27.4**, bundled
`rust-all` **0.2.25** / `rust-queries` **0.1.46**, Rust **1.100.0**, and all **585**
locked registry packages. It selects four analyzer threads, one Cargo compilation
job and a 28,672-MiB RAM hint, with a 30-GiB aggregate RSS stop and 4-GiB free-space
reserve. Offline namespaces keep source/tools/vendor read-only and host network,
credentials and services inaccessible. Boundary, low-space, RSS and allocated-work
stop controls passed. No shared tool policy was changed.

### Exact source results

Every row below completed extraction, sealing, both builtin suites, complete BQRS
info/decoding, its independent 15-check flow oracle and one interpreted UI value
path. Both faulty queries are empty and fail comparison to the unchanged healthy
oracle as intended; no source/sink selection was silently dropped to obtain a pass.

| Actual configuration | Endpoint rows | Local positives | Native positives | Security-extended alerts | Security-and-quality alerts |
| --- | ---: | ---: | ---: | ---: | ---: |
| GNU host, default, `-test` | 16 | 3 | 0 | 0 | 16 unused-variable |
| GNU host, default + KE, test retained | 28 | 6 | 0 | 27 crypto-value | 27 crypto-value |
| MSVC Windows, default, `-test` | 16 | 3 | 0 | 0 | 16 unused-variable |
| MSVC Windows, default + KE, `-test` | 28 (24 + 4 native) | 5 | 1 | 0 | 16 unused-variable |

All rows have exactly one global UI value pair, one localization taint pair and
one interpreted UI path, with their forbidden pairs absent. Windows KE includes
the required packet-argument flow into the resolved `try_send_to` call inside
`send_guarded`. These are value/taint facts, not authorization or scheduling proofs.
The suites contain 39 and 41 queries respectively, sharing 39; they are not 80
independent checks per row. Windows target selection uses the real MSVC target,
not a fake host cfg. Compiler metadata confirms Windows/MSVC and v3 probe variants;
its mixed probe cache proves no per-dependency or runtime-hardening qualification.

Separate `--threat-model=all --rerun` security-and-quality runs completed on host
default and Windows KE production. Both return the same 38 alert fingerprints:
16 unused-variable, 21 path-injection and one command-line-injection. Host source
activation changes from 1 active / 27 disabled to **28 / 0**, and generic non-summary
taint reach from **0 to 370** nodes. Windows KE all-model metrics are **29 / 0**
and **366** reached nodes. These are modeled graph counts, not first-party coverage
percentages. All native final exits are zero with successful before/after custody.

### Critical alert dispositions

- The 16 unused-variable notes are the same fixture cohort across the three
  production-cfg rows: actual uses occur inside unavailable assertion/Tokio
  macros. No unused production value or justified source fix was established.
- All 27 crypto-value detections are in `ntp-wire/tests/nts_client_request.rs`:
  24 flag integer nonce **lengths** because a helper parameter is named `nonce`;
  three flag intentional byte fixtures passed to a copy-only formatter. No AEAD
  operation, production key or secret is established in these paths. Actual
  entropy/key callers were reviewed separately; no literal production nonce/key
  lead was established. No generic AES-SIV nonce-safety exception was used.
- The 22 additional all-model security detections are real harness taint flows:
  temporary-directory values into fixed capture-file operations, plus
  `current_exe` into a direct self-respawn with literal arguments. Independent
  reviews found no unauthorized deletion or executable selection under the
  configured env-clear/private-temp/0700-work/executable-custody premises.
  Exclusive directory creation and `create_new` precede fixed-leaf cleanup after
  child reap. Later opens are not generally dirfd/no-follow operations and images
  are not open-handle sealed; hostile same-UID replacement and unsupported raw
  ambient runs are not declared safe. No application fix or suppression follows.

Repeated fingerprints across suites/configurations are not separate defects.
No actionable production security vulnerability was validated by these alerts.

### Scope limits and remaining source lead

The fully decoded host builtin source inventory has 28 entries: 23 fixture/test
locations, three UI examples, the observe diagnostic binary and one historical,
undeclared transport file. Its sole remote-source entry is `connect_timeout` in
`nts_ke_experiment/transport.rs:399`, a file logged semantically unavailable for
this configuration. Source kinds are 8 environment, 5 commandargs, 13 file,
1 stdin and 1 remote. The query's `(DEFAULT)` marker means active under the
**current** all-model configuration. This explains why the initial builtin remote
model cannot establish broad runtime ingress coverage. Pure UI/parser parameters
and unmodeled I/O still require explicit source questions or independently
qualified domain models; the successful custom queries use actual input seams.

The default host's 6,199 notifications are diagnostics/metrics, not 6,199 errors.
Of 5,807 unresolved macro records, 5,806 belong to 79 wholly inactive files. The
persistent active gap is Engine `next_wake`'s reverse Tokio expansion at
`lib.rs:1432`. KE/test adds two warnings on one Windows-gated test assertion.
Windows default/KE have 74/60 wholly inactive files respectively. Signature-only
path/dependency implementations, unretained generated Slint/OUT_DIR output,
native effects and the independent Windows service fixture remain coverage gaps.
No whole-crypto, whole-program, Windows runtime or release clearance follows.

Independent source review identified a **not behaviorally reproduced** terminal
checkpoint race in `series.rs`: final Stop/Stale retirement may accompany an
older quiet snapshot. `SeriesReceiver::receive` then rejects and discards the
actual terminal record as `InternalState/Failure`, potentially retiring a session
that a clean stop would preserve. Final send/commit guards fail closed; no
authorization bypass is established. The Engine owner should force control delivery
between the two reads, preserve the healthy and post-completion neighbors, and
propagate the snapshot used by the actual terminal decision. Relaxing the
receiver invariant or indiscriminately rereading after commit is not a repair.
This analysis does not modify Engine or substitute for its 90%/95% gates.

### Tool qualification and retained evidence

Default and extra/test tool probes pass 34 and 38 checks respectively, with five
and seven actual function bodies. Each retains six relay edges, four endpoints,
one unsafe taint pair, the clean negative and a 13-step interpreted path through
both actual macro/generated helpers. Exact expansion ancestry and the concrete
`<core::str as alloc::borrow::ToOwned>::to_owned` target are checked against pinned
APIs and archived source; no additional summaries or universal flow steps were
invented. Earlier failed metadata/canonical-name/type-encoding oracle versions
remain preserved. Standalone generated probe OUT_DIR bytes were not archived.

All four rows' 41 raw builtin result files were copied independently before
reruns or cache cleanup: 164 BQRS files retained. Removing only two completed
rows' generated cache directories reclaimed about 3.58 GiB; imported core/source
and retained results were rechecked unchanged. Controller/query preparation
failures remain recorded; successful runs do not rewrite their status.

Machine-local evidence is under
`/workspace/.nevrotick-cloud/codeql-refresh-20261115-v1/`:
`scan-summary.json`, `source-manifest.json`, `admission.json`, `qualified.json`,
`cores/`, per-command receipts/custody, complete `work/results/`,
`prior-builtin-results/`, the four `extraction-review/*coverage.md` records,
`scope-review/*triage.md`, and `scope-review/current-analysis.md` for the race.
The source inventory uses the pinned builtin `TaintSources.ql` through supported
`database run-queries`; `query run` does not accept its threat-model option.

Next: qualify the race with the existing Engine owner; add narrow validated
runtime-ingress models where needed; rebuild after the WSL changes are published.
Preserve post-V1 formal deferral and all Windows execution, fuzz, storage, UI,
package and release holds. This source scan creates no native pass or fresh
coverage/mutation score.

## Local Engine reconciliation — 16 November 2026

David requests critical assessment of the completed scan report. The source
checkpoint above explicitly selects clean `bb90f0c5` and excludes unpublished
WSL work. Later remote guidance commits through `f06d57b0` change no product or
verification-helper bytes. Its terminal-snapshot race is the same defect already
reproduced and repaired by the existing Engine owner, not a second finding.

The actual final read now supplies the snapshot returned from `attempt_send`
and reply publication through `run_request` into `SeriesReceiver::receive`.
The receiving invariant stays strict; later Stop does not replace a historical
successful checkpoint. Four deterministic Stop/invalidation RED cases, their
healthy/postcommit neighbors and real public-session reuse/retirement controls
pass. The [Engine audit repair](engine-transport-pilot.md#audit-repairs--verified-closeout-16-november-2026)
and [V12 continuation](engine-transport-pilot.md#clock-and-waiter-boundary-repair-v12--verified-development-16-november-2026)
own the original repair and earlier evidence. The later
[selected five-owner checkpoint](engine-transport-pilot.md#kod-audit-corrections--selected-qualification-complete--16-november-2026)
qualifies product `0c7f5a6d…` within its GNU default fixture scope: five 90% line
and 95% mutation gates, 637 reconciled variants and zero unresolved survivors or
Cargo mutation timeouts. Development retains 233 default/467 EP1 cases per mode, 73 doctests
per graph and 347 tooling cases. One nested cleanup uncertainty remains explicit
and receives no kill credit. Remote `e86f63a8` and its three additional reader
controls were adopted; the final fetch still matches that HEAD.
These local changes remain unpublished; the old databases qualify no repaired bytes.

Source inspection confirms the nonce helper's `nonce: usize` is a length and
its byte fixtures feed a copy-only packet formatter. The inspected process
harnesses use exclusive temporary-directory/capture creation, fixed leaves and
closed child arguments; self-respawn clears its environment. The CLI child's
inherited environment still depends on the configured outer admission. These
facts support the report's bounded dispositions; they establish no safe hostile
same-UID replacement, arbitrary ambient invocation or whole-crypto clearance.
No application repair or warning suppression is justified by those alert labels.

The cloud root `/workspace/.nevrotick-cloud/codeql-refresh-20261115-v1/` is not
available in this WSL checkout. Its 164 BQRS files, alert counts, complete
fingerprints, extraction diagnostics and query-control results have not been
independently reopened here; they retain the reporting agent's evidence scope.
The 608-file CodeQL projection and 605-input Engine product map are distinct
inventories, not interchangeable candidate counts. Missing macro expansion,
generated bodies, dependency implementations and narrow builtin remote-source
coverage remain analysis limitations, not proof of safe ingress or a demonstrated
runtime bug. Use CHECK-19 for source/tooling analysis, CHECK-25 for domain
invariants and CHECK-24 for independent exact-candidate review, following the
[canonical acceptance catalog](../docs/windows-time-architecture.md#202-acceptance-catalog).
After the repaired source is published, refresh exact-source analysis and select
narrow runtime-ingress questions/models with independent endpoints and refusal
controls. Do not rerun
the 30-GiB cloud profile in the smaller WSL envelope or invent model edges merely
to obtain a path. No new dependency, security exception, native pass or lifted
formal/fuzz/storage/UI/package/release hold follows.

## Incremental flow-audit skills — 15 November 2026 (UTC)

David requested a more efficient long-chain audit method, updated skills,
Caveman compression and publication to remote `main`. Before this update,
`main` fast-forwarded to `45b0ba8a28a74b5ff47eede89b47825deb94ae3f`, retaining
its new generated-history, Hypothesis/Proptest and Shuttle instructions. The
completed scan above remains bound to `bb90f0c`, not this documentation baseline.
The ten-file prior-work stash and byte backups remain untouched.

Updated the existing
[data-flow](../.agents/skills/testing/qa-data-flow-analysis/SKILL.md),
[lifecycle](../.agents/skills/testing/qa-state-concurrency-lifecycle/SKILL.md)
and [independent-review](../.agents/skills/testing/qa-independent-review/SKILL.md)
leaves, with one conditional
[shared flow-audit reference](../.agents/skills/testing/references/flow-audit.md).
Existing routers, data-flow discovery metadata and CodeQL reference now route
to that method; no new skill, checker, application framework or dependency was
added. Continue this task's CHECK-22/25 analysis and CHECK-24/25 evidence custody.

The method inventories actual inputs and effects independently of analyzer
models, then reviews bounded connected data/control/state slices with explicit
invariants, complete relevant bodies, caller/callee contracts and an open frontier.
An integration challenger checks the composed guarantee. Reuse requires matching
relevant source, caller wiring, callee contracts, configuration and evidence;
changed dependencies invalidate affected transitive chains. New callers need
fresh composition even when callee bytes match. Unrelated edits need no wholesale
rescan. This is a way to avoid redundant work, not a measured speedup or complete
logical-bug detector. CodeQL remains qualified supporting evidence.

The three leaves and new reference were first expanded to the intended full
instructions, then compressed in place using the requested Caveman skill.
Byte-verified originals and expanded candidates remain outside the autoloaded
skill tree. Final totals are **26,721 to 22,231 UTF-8 bytes** and **3,196 to 2,346
whitespace-delimited words**, compared with those expanded candidates, not with
the previous repository or a tokenizer. No agent-cost or reliability uplift was
measured. Frontmatter, headings/order, fenced/inline code, link destinations,
list/table structure and numeric tokens passed local protected-syntax checks.
The skill provider could not supply Caveman's bundled `scripts/validate.py`;
that script was not run. The replacement uses Python's standard library and
does not substitute syntax equality for semantic review.

Independent original-to-expanded and expanded-to-compressed review retained the
existing safeguards and upstream additions. Compression v1 lost three explicit
qualifications: faulty/clean endpoint expectations, real selected-Tokio execution,
and genuine emitted consumer fixtures. All three were restored in v2; focused
review found no remaining semantic blocker. Prior bytes and failed judgments are
retained. Current package validation passes **66 skills**. An earlier metadata
check rejected an overlong UI short description; it was shortened without
changing the checker or its acceptance criteria.

One fresh-context, read-only source exercise used three standalone Rust files
and a separately prepared private grader. The worker received raw requirements
and source, without the expected diagnosis, and delegated its complementary
change-impact assessment. Coordinator grading accepted all seven semantic
outcomes and four independent deltas: checked-object/time divergence, both public
caller routes, a useful accepted neighbor, exact local error restoration, and
selective reuse/invalidation for unrelated, guard, callee and caller changes.
The initial exercise used compression v1; a separate same-worker v2 impact check
found the three wording restorations outside its exercised mechanisms, with no
affected conclusion. That follow-up is not another independent trial. Inputs and
grader hashes remain unchanged. No accidental answer exposure was reported;
shared filesystem access is not an isolation boundary. This development exercise
demonstrates only its source-review case, not statistical generalization.

No product, Cargo, compiler, CodeQL, native, formal, fuzz, storage or UI job was
run for the skill update. The source-only exercise establishes no executed
behavior or remote-delivery guarantee. Existing 90%/95% coverage/mutation gates,
ownership boundaries, post-V1 formal deferral and all execution/release holds
remain unchanged. The earlier source lead still belongs to the Engine owner.

Machine-local records are under
`/workspace/.nevrotick-cloud/flow-audit-skills-20261116-v1/`: `originals/`,
`expanded/`, both compression-validation records, both semantic reviews,
`exercise-input-identities.json`, and `evaluation/` with raw inputs, private
grader, worker result, coordinator grading and v2 impact check. Final staged-tree
verification and publication identities belong to the same evidence root.
Commit/push to remote `main` is explicitly authorized by this request; no prior
stash restoration or Core/Engine implementation is included.

## AI-assisted taint-model guidance — 17 November 2026

David requested judged CodeQL research applied to existing skills, Caveman
compression, commit and push to remote `main`. Instruction-only baseline:
`2dfe4a734bd8d3ee925f166a2be3097cdb497c97`.
CHECK-19 owns tool/query evidence, CHECK-25 domain invariants and CHECK-24
independent exact-candidate review. No analyzer upgrade, new framework, model
execution, product repair or resumed local analysis.

The [data-flow skill](../.agents/skills/testing/qa-data-flow-analysis/SKILL.md)
now routes to [Rust domain models](../.agents/skills/testing/references/codeql-rust-domain-models.md).
Existing query/environment references distinguish actual query consumption,
property-specific guards, expected propagation, AI triage evidence and declared,
requested and effective compilers. Preserve the local CLI 2.27.3 / Rust library
0.2.24 and separately authorized cloud CLI 2.27.4 / 0.2.25 profiles. Local analysis
stopped; hosted CI deferred. Guidance grants no execution authority or changed
candidate qualification.

### Current-source pilot order

Rebind source-backed questions to next admitted candidate before execution.
Current engine path: experimental, feature gated; native socket code also requires
selected Windows configuration. Parser parameter can bound a narrower question
when upstream extraction unavailable; establishes no complete network path.

1. **Expected UDP payload propagation.** Trace buffer written by
   `Backend::receive` through `socket.try_recv_from(buffer)`, its accepted slice,
   `AssociationOwner::receive_reply`, `stage_current_reply` and
   `response::stage_reply`. Start in
   [datagram source](../crates/nevrotick-engine/src/nts_ke_experiment/datagram.rs)
   and the [association ledger](../crates/nevrotick-engine/src/nts_ke_experiment/association/ledger.rs).
   Select post-call buffer bytes, not returned length/address/status or unrelated
   prior contents. Independently specify endpoint pairs, success versus
   WouldBlock/error/consumed-unknown extent, and a relevant wrapper/reference
   control. Inspect existing models first; no redundant summary. Success proves
   expected propagation, no vulnerability. Stop after selected path and controls or
   isolated missing extraction/model edge within budget.
2. **One admitted-representation property.** Trace
   [response staging](../crates/nevrotick-engine/src/nts_ke_experiment/response.rs)
   through `DirectionalKeys::open_response`, callback `stage_cookies`,
   `StagedReply::into_parts` and ledger `stage_replacement` toward actual
   receiving transaction. Choose one requirement: authenticated representation
   consumed or cookie count/size bounded before allocation/copy. Trace callback
   output separately from captured raw input. Challenge ignored errors, wrong
   checked value, reachable alternate construction and post-check mutation with
   independently validated faulty/healthy pair. Taint reaching staged
   timestamps/cookies expected; authentication is no universal sanitizer.
   Source/control/arithmetic evidence must establish violation. Preserve
   current-control/cancellation/lifecycle obligations separately; stop at chosen
   property or exact unresolved callback/guard/model frontier.
3. **Secret bytes to an actual output sink.** Inventory reached formatting,
   logging and export consumers before selecting
   [key material](../crates/nevrotick-engine/src/nts_ke_experiment/request.rs)
   in `DirectionalKeys::{c2s_key,s2c_key}`, cookies or decrypted plaintext.
   Distinguish bytes from public lengths/status; `Zeroizing` does not prevent
   copies; ciphertext dependence on key alone proves no key disclosure.
   Use a secret-byte positive, public/constant neighbor, relevant wrapper and
   actual redaction control. No reached sink: retain frontier and choose
   another bounded question; do not invent product APIs. A reusable defect-seeded
   detector also needs an independently verified repair and held-out wiring case.

Keep volatile symbols here; reusable modeling rules in reference.
Future broker/clock IPC architecture is no implemented production path. No
expansion to every socket API, configuration or feature without concrete remaining
question. Reuse existing ledger and independent reviewer;
one writer owns each database/query output. Preserve raw results before AI
classification and challenge dismissals as well as claimed defects.

The portable `tools/codeql-audit/` queries and original endpoint expectations
remain historical: inspect current source, derive independent selectors before
reuse. The 15 November scan remains bound to `bb90f0c`; qualifies no repaired
source. Terminal-snapshot race already reconciled above: never report again as
new finding. Current skill changes execute no
CodeQL, Rust compiler, native, formal, fuzz, storage or UI jobs; proposed pilots
remain unexecuted. Existing coverage/mutation requirements and execution/release
holds remain unchanged.

### Instruction validation

Package checker: 66 skills pass; 40 scoped local file/anchor links and Git
whitespace checks pass. Independent judge accepted five-file change after one
model-kind clarification: `value` and `taint` apply to summaries. Caveman's bundled
validator passes four instruction files and this new task section: no errors or
warnings. Expanded originals retained out of tree. Four instruction files total
47,644 to 45,503 UTF-8 bytes; 5,613 to 5,143 whitespace-delimited words. Comparison:
expanded intended content versus compression, not prior repository or model tokens.

One fresh-context, read-only exercise received synthetic requirement, Rust source
and proposed model/triage packet only; separate prewritten grader. Coordinator
accepts all ten semantic criteria: 65-byte wrong-value validation counterexample
and valid neighbor; expected bounded propagation; public length versus secret
bytes; synchronous post-call buffer versus count; canonical target and actual
sink-kind consumption; unsupported barriers, neutral models and provenance;
independent endpoint controls; conditional model contribution; compiler
uncertainty; source confirmation versus execution. No accidental grader exposure
reported. Exercise changed no files, ran no Rust or CodeQL jobs. Demonstrates
this source-review case only; no measured old/new improvement, general detection
rate or product qualification.

## Supplied Engine/Core taint audit — local reconciliation — 17 November 2026

The owner supplied a completed cloud-audit handoff based on `4bf9a6f`, reporting
608 unchanged extraction inputs from `2dfe4a7`,10 taint/8 value endpoint pairs
and3 optional-model UDP paths. These are attributed static-analysis results.
The named cloud artifacts and unpublished300-line task addition are not present
in this checkout; their listed hashes alone do not permit independent result
verification. Preserve the supplied originals and their failed/interrupted
attempts. No fresh CodeQL execution or whole-system/native clearance follows.

Its known rejection-counter lead is already fixed by the later `dc7938a`,
retained in current published `305a855`. The
[Engine reconciliation](engine-transport-pilot.md#cloud-taint-handoff--current-source-reconciliation--17-november-2026)
links the actual six causal REDs, ten-case GREEN, current source/callers and
separate five-owner qualification. Do not reapply or reopen that historical lead
without a new counterexample. Current `lib.rs`, `series.rs` and `source_policy.rs`
differ from the extraction baseline; affected consumer evidence needs fresh
admission before reuse.

The report correctly retains unknown effective extractor compiler, partial
macro/callback/representation propagation, unqualified secret-byte paths and
model-OFF disk failures. Expected influence is not a vulnerability; zero paths
are not sanitization, and a logical empty-set consequence is not an executed
OFF path result. Engine has no `ntp-exchange`/`time-core` dependency, so this
supplies no integrated network-to-Core-to-clock path. The source-only review
changes no query/model, product code, tool pin, policy threshold or execution
hold. Continue the existing Core/Engine queue and named analysis frontiers.

## Hosted default-setup Rust readback — 7 December 2026

The separate [main Rust CodeQL job](https://github.com/DavidOsipov/NevroTick/actions/runs/47709019021/job/146270095183)
completed at `e4cd3a97` with CodeQL 2.27.6 and `build-mode: none`. Its
static extractor reported **629 Rust files without error and 63 with errors**.
The matching PR job at the same Git tree reported the same counts and warning
tuples. In the hosted log, 51 of those 63 files are outside the loaded Cargo
manifest (principally formal, policy and lab inputs), 11 have macro-expansion
failures, and four Verus files have Rust parser warnings. Three Verus files
overlap the 51 manifest-warning files; one parser-only file completes the
log-derived set of 63. The 11 include an active Engine `tokio::select!` call.
Another 67 inactive-module messages are
informational and separate from the 63. These are log-derived file counts, not
a downloaded database-level extraction inventory. A successful job does not
establish complete Rust source or Windows-configuration coverage.

The [same analysis](https://github.com/DavidOsipov/NevroTick/security/code-scanning?query=tool%3ACodeQL)
published 113 SARIF results: 54 path-injection, 49 hard-coded-cryptographic-value,
six command-line-injection and four cleartext-logging. A bounded path and source
triage located 50 results in workspace tests, 56 in lab tools, six in vendored
code and one in first-party non-test source. The latter, open
[alert 245](https://github.com/DavidOsipov/NevroTick/security/code-scanning/245),
points to a zero-initialized 32-byte Roughtime hash buffer; `truncated_hash`
fully overwrites it with SHA-512 output before returning, while the request
constructor obtains fresh randomness through `getrandom::fill` before forming
the chained nonce. This source path does not demonstrate a fixed production
nonce. The alert remains open for its exact-source disposition; sampled lab
flows and path distribution do not prove every ingress or alert harmless.

This GitHub default-setup run is separate from NevroTick's deferred pinned
CodeQL workflow. No local CodeQL execution, dismissal, product rewrite or gate
change followed this readback. A future analysis that relies on the active
`tokio::select!` path needs an extractor-qualified observation or a targeted
source-derived control. Native, package and release evidence remain separate.

## Hosted extraction follow-up at e41bd89 — 8 December 2026

The [separate hosted Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/47828691124/job/146661562174)
at `e41bd890e877600e7ab79712491a3c219ce051c6` reported 694 scanned Rust files,
631 extracted without errors and 63 with errors. Readback found 332 path-qualified
diagnostic lines across 63 distinct Rust paths.

| Path group | Distinct paths |
| --- | ---: |
| `tools/formal` | 35 |
| Other `tools` | 9 |
| `policy` | 8 |
| `third-party` | 6 |
| `crates/nevrotick-engine` | 4 |
| `.agents` | 1 |

The four Engine paths have macro-expansion diagnostics. They are the active
`tokio::select!` in `src/lib.rs`, inline recovery controls in
`src/nts_ke_experiment/recovery/receiving_cases.rs` and `worker_tests.rs`, and
`tests/private/processing_guards.rs`. The counts come from the job log.
The precise extracted representation of each affected flow still needs
qualified extractor evidence. The readback retains the existing analysis hold.

The private diagnostic index is
`audit8-annotations-cutoff-gzz6nhlv/hosted-codeql-readback.json` with SHA-256
`6738f54dbee34b3ff599ab12e46a4bc74de26c9fa6d4ca5e3c873d18035e23e8`.

## Hosted extraction follow-up at e7cfab1 — 10 December 2026

The [separate hosted Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/48520041079/job/149060111684)
completed and uploaded results. At `e7cfab1c416436fc24f0c4e85abcaf6a2b6b2425` it
scanned 694 Rust files, with 631 extracted without errors and 63 with errors.
The log again has 332 path-qualified diagnostics across 63 paths. The same
eight macro diagnostics occur in the same four Engine files as at `e41bd89`.
Line numbers differ. Complete Rust extraction still requires evidence for
these affected paths, including the active Engine selector.

The private log and diagnostic readback are retained under
`resume-pr47-20261210.xUHU9wtG/roughtime-publication-20261210.dTt72t5S/`.
The log SHA-256 is
`8248d4a987fa9a1c8550cd04730727033e3cf90b2f3bc07f417c124d550e7132`.
The diagnostic readback SHA-256 is
`ac8adea48de3fd4f1c070d65d7d37045de28d9ec41ed4bcd73b99e3caa92b6d0`.

Direct comparison with the `e41bd89` job log found the same 332 warnings across
63 paths, including repeated warnings. For both logs the SHA-256 is
`2ad5f740e9210476384f662f0af61ad9ae4d49712865c8bfe2fb9ba40fdd66a1`
for the compact UTF-8 JSON array of sorted `[path, message]` pairs after removing
terminal color escapes and omitting line and column numbers. Paths are relative
to the repository root.

GitHub's database listing reports a Rust database for the exact commit
`e7cfab1c416436fc24f0c4e85abcaf6a2b6b2425` at 593,134,692 bytes, updated
`2026-12-10T10:23:50Z`. The readback verified metadata only.
[GitHub database API](https://docs.github.com/en/rest/code-scanning/code-scanning#list-codeql-databases-for-a-repository)

For a separately admitted cloud check, use that exact database to confirm the
ready `recv_from` result flows through `selected_read` into the `Wake::Read`
arm of `handle_wake` in both branch orders. Check `Wake::Deadline` as a
distinct neighboring outcome. Record the source locations that support each
observed step and the first missing step in any incomplete path.
[Candidate selector](https://github.com/DavidOsipov/NevroTick/blob/e7cfab1c416436fc24f0c4e85abcaf6a2b6b2425/crates/nevrotick-engine/src/lib.rs#L1693-L1735)

## Hosted extraction follow-up at af6a55a — 11 December 2026

The [separate hosted Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/48655108433/job/149540657746)
completed successfully. Its log identifies
`af6a55a937f4e85de89af2b69556194adc8a3f45` and reports 696 Rust files
scanned, 633 extracted without errors and 63 with errors. Independent
readback compared repository-relative paths and diagnostic messages with
the `e7cfab1` log, omitting positions and preserving repeated messages.
All 332 diagnostic records across 63 paths match. Complete extraction and
the existing selector-flow evidence remain open.

The hosted extractor log identifies a failed expansion of Tokio's `select!`
at `crates/nevrotick-engine/src/lib.rs:1953` on that commit. It also reports
files outside its loaded manifest and syntax diagnostics in formal sources.
The job summary does not map all 63 files to those diagnostic classes. The
selector-flow follow-up must verify the selected branches and edges in the
extracted database before relying on its results for that Engine path.

## Hosted extraction follow-up at ed85e28 — 11 December 2026

The [completed Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/48733612412/job/149808571204)
reports 698 Rust files scanned, 635 extracted without errors and 63 with
errors. Comparing the path and text of the actual extractor diagnostics
with `af6a55a` preserves all 332 previous records across the same 63 paths.
The two additional records are expansion failures for `panic_2021` in
the Engine's `receiving_cases.rs` and `worker_tests.rs`. The Engine `select!`
expansion failure also persists. Complete extraction and database-level
selector-flow readback remain open.

## Rust correctness checks — 12 December 2026

Scope on `64a5aaa` (CHECK-19/25). David requested custom CI logic checks.
Keep GitHub default setup, the four deferred repository SAST jobs, the
frozen flow pack and the stop on local audit work separate. The independent
[hosted Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/48823559403/job/150118623195)
used security-extended and reported 637 clean extractions and 63 with errors
out of 700. The Engine select macro remains an extraction gap.

| Stage | Owner and trigger | Action and evidence | Next condition |
| --- | --- | --- | --- |
| Scope | plan-code-change, qa-static-checks | Read-only reviews mapped eight members and checked both CI routes. | Coordinator owns one isolated source check. No product or release gate changes. |
| Verification | qa-data-flow-analysis, qa-static-checks | Check selected consumers including elapsed bounds and timestamp order, against valid and deliberately crossed values. Require exact selection and rejection. | Cloud CLI, bounded execution per run. Treat missing or unexpected rows as incomplete. |
| Handoff | qa-context-checkpoint, qa-pre-commit | Check candidate, skill links, workflow controls and actual query outputs. | Keep hosted and native observations separate. |

**Cloud source result.** The pinned Rust-only CLI 2.27.3 and rust-all 0.2.24
ran the [14 queries](../tools/codeql-correctness/queries) over the source
projection. Checked Rust 1.100.0 binaries, workspace adoption and archive
equality for 240 member files plus 44 control and auxiliary files. The final
projection includes Windows, test and both Engine feature settings. The
extractor reported 40 failed macro expansions in 12 files (Tokio, Slint and
Windows string macros) and a toolchain auto-detection warning. The projection
supplies rust-src explicitly. No native, generated UI or Cargo feature build
credit follows.

The 163 decoded rows reconciled to BQRS counts. All 52 product sites and
52 healthy controls matched their contracts. All 52 faulty controls differed
as required. The two general queries reported just three duration and four
getter control hits. Coverage includes local flow through aliases into both
returned exchange numerators. An earlier overlapping development run exited
137 and supplies no pass. The final database and query run completed.
Use one invocation per CI job.

Six runner tests and the skill inventory passed. Workflow tests ran 119 cases
with the separately opt-in Windows failure qualification skipped. Seven
workflows passed the configured offline workflow checks. The bounded archive
download and digest were exercised. The cloud environment needed a separate
Rust installation step after the hosted preparation script lost DNS access.
The GitHub-hosted job remains a separate check on the published candidate.

**Hosted readback and follow-up.** The [initial PR 48 job](https://github.com/DavidOsipov/NevroTick/actions/runs/48942163037/job/150529461168)
passed on merge candidate `986b640` with Rust 1.100.0, all 284 archived inputs
and the same 163 rows. A separate cloud check seeded one source change in
each of eight disposable member copies. The runner rejected exactly nine
roles, including both slots for a single T2/T3 swap. The PR leaves the product
files unchanged.

The follow-up makes the verified bundle the job's working directory and
binds Python to a fixed CLI command. The workflow writes its own summary.
The first hosted result predates this runner adjustment. Review the new
candidate's job separately.

### PR 48 review follow-up — 12 December 2026

The [hosted check](https://github.com/DavidOsipov/NevroTick/actions/runs/48942757794/job/150531409006)
passed after the runner change at `6557d45`. The
[inline finding](https://github.com/DavidOsipov/NevroTick/pull/48#discussion_r4897403718)
and [additional timestamp question](https://github.com/DavidOsipov/NevroTick/pull/48#pullrequestreview-6311508211)
concern CHECK-19 and CHECK-25. The static and data-flow checks own this
source-only repair. Retain immutable copies and early errors, reject alternate
numerators and reassigned timestamps, then rerun the paired controls and
review the hosted job. The product and deferred audit scopes are unchanged.

**Reproduction and repair.** On disposable copies of `6557d45` the old
runner passed all 52 sites despite a conditional offset replacement and a
receive timestamp reassigned from transmit. A focused Rust 1.100.0 test of
the arithmetic modules confirmed that inputs `(0, 0, 0, 1)` changed the
numerator from `-1` to `0`. Zero and positive neighbors agreed. On the same
CodeQL database, the repaired queries rejected exactly `return-offset` and
`exchange-t2` at the two consumers. The new checks require immutable reads
and retain local flow and the original crossed-value controls.

**Verification.** Nine runner tests passed. A fresh projection preserved all
240 product files. The regression copies add four faults and eight unaffected
sites. Require 175 decoded rows from 14 queries including the original 163
rows by role. Keep the macro expansion limits above and check the hosted
result on the new candidate. The isolated arithmetic test supplies no full
workspace or Windows build evidence.

### C151 Rust correctness runner retirement after hosted timeout — 20 December 2026

CHECK-19/25/26/27. The exact signed development commit
[`c2e36859`](https://github.com/DavidOsipov/NevroTick/commit/c2e368593d85bd024cc1a71c3d3d7fba7ce9bee0)
failed the [custom Rust correctness job](https://github.com/DavidOsipov/NevroTick/actions/runs/50644793749/job/156272823016)
at the real query execution boundary. Thirteen of fourteen query
evaluations had reported completion. At the existing 900-second query
deadline, Python raised `subprocess.TimeoutExpired`. A CodeQL disk-cache
write error and subsequent `TemporaryDirectory` removal failure were
also logged. No result validation or 14-query acceptance follows from
this run. The initial timeout is confirmed; a product logic failure,
root cause of query cost and actual disk capacity are unestablished.
Preserve the original raw job log and exact candidate.

Independent, no-overlap implementation/QA slice while C150 retains
its frozen service source. Apply plan-code-change, qa-failure-triage,
qa-state-concurrency-lifecycle, qa-fault-recovery, qa-contract-tests,
qa-static-checks, qa-test-planning, qa-regression-selection,
qa-environment-preflight, qa-subagent-dispatch and independent review.
The actual process-owning correctness runner must preserve the first
command failure and retain process/scratch custody until bounded
retirement is confirmed. Exercise the healthy local command, nonzero
child outcome and a real local timed-out command with an owned descendant
and scratch output, through the same process/cleanup boundary. Observe
retirement before harness cleanup, and preserve a primary failure and
explicit incomplete state if cleanup cannot be confirmed. No query,
expected role, source projection, tool, resource or 600/900-second
deadline change; keep the four deferred repository SAST jobs and
existing host/service/package holds intact. Do not run local CodeQL or
start a second hosted attempt on an unchanged failed method. The separate
hosted cost diagnosis compares prior and current actual logs and source
projection. Coordinator owns integration and current source re-admission.
Bound the private implementation and focused checks to 240 command
seconds, separate review/integration 90, through 16:06 UTC; one causal
repair of focused failures within the same envelope. Full current
hosted correctness remains due after the verified fix is published.

**Paired hosted cost observation.** The exact previous completed
[c6231d06 correctness job](https://github.com/DavidOsipov/NevroTick/actions/runs/50590974427)
and the failed c2e36859 job each verified 312 archived source/control
files. The workflow, query pack, oracles, Rust tool preparation and
correctness runner bytes did not change across these commits. Five
projected Engine Rust files changed by 221 added and 59 removed lines.
The earlier job completed all fourteen evaluations and original semantic
controls. Its last `ExchangeArithmetic` evaluation reported 11m46s;
approximately 895 seconds elapsed from archive verification to that
completion, close to the 900-second command limit. The failed job began
evaluation about 212 seconds after archive verification versus 189
seconds in the successful job. The thirteenth result completed at 9m09s
of evaluation versus 8m33s previously. The current timeout therefore
left less evaluation time than the prior successful last-query duration.
This supports a tight and variable timing budget. It establishes no
specific source-induced query cost or disk-capacity root cause. Preserve
all fourteen queries, all projected sources and the existing deadline.
The separate proven process-retirement failure can be repaired without
changing those criteria; the next actual hosted execution must still
meet them.

**Focused local correction and review status.** The isolated worker
reproduced the actual query-timeout descendant fault through the existing
runner: 20/21 baseline methods passed, and the intended method observed
the child-owned writer still live at timeout. Its first repair passed
23/23. Fresh independent review found missing waitable-leader admission,
unconfirmed interrupted retirement and terminal deadline observation
coverage. The bounded coordinator correction requires the default
SIGCHLD disposition, non-consuming waitability immediately before the
only group signal, an observed terminal result within the original
deadline and explicit retention on interrupted retirement. Four additional
controls cover ignored disposition, lost leader with zero group signals,
interrupted retirement preserving the timeout and scratch, and terminal
observation at the cutoff. All 27 configured Python methods passed in
0.850 seconds on the revised isolated source. Original baseline, first
repair and revised test output remain in durable custody. Revised exact
binary/full-index patch SHA-256
`c2635d90e9767e67967b7f413bbbaeb94208504d6cfde1e1ccdae271046ae091`.
Only the two assigned runner/test files changed. The affected independent
recheck returned after 16:06 UTC and inspected the corrected source but
did not finish its exact-identity readback within the assigned cutoff.
The coordinator matched its ordinary diff digest `706ee6b5…` to the
same isolated tree and matched the saved full-index patch byte-for-byte,
then integrated these exact tested files locally. The independent
recheck gate remains incomplete. The existing runner documentation
now records the owned Linux group scope, single wait owner, deadline
and unresolved scratch behavior. Hard external cancellation, an
interruption before process ownership is established and escaping
descendant sessions are outside the demonstrated recovery scope.
No query, control/fixture, projection, tool or resource limit changed.
The next publication requires current independent staged review and the
actual complete hosted correctness execution. No hosted rerun, stage,
commit or push was performed in this packet.

### C154 Integrated correctness-runner custody before process identity return — 20 December 2026

The C151 tested patch is now integrated in the working checkout. Its
late affected review explicitly identified the interrupted-construction
boundary. The current runner enters its retirement `finally` only
after `Popen` returns. An exception before the process identity is
returned can therefore reach `main`'s scratch removal despite unresolved
launch ownership. A secondary capture-stream close error can similarly
replace an explicit `RetirementUnconfirmed` outcome before the actual
scratch owner receives it. Preserve the C151 original deadline and
incomplete independent recheck; this new integrated candidate exercises
these separate ownership boundaries.

Apply plan-code-change, qa-contract-tests, qa-state-concurrency-lifecycle,
qa-fault-recovery, qa-failure-triage, qa-regression-selection,
qa-independent-review and qa-context-checkpoint. Use the actual local
`run_command` and `main` with independently selected launch interruption
and capture close failure. Require zero guessed group signals, retained
original scratch, preserved primary exception and secondary cleanup
diagnostic, plus existing real timeout/healthy/nonzero neighbors. No
query, deadline, tool, feature, projection or product graph change. One
focused correction and actual configured Python regression suite, then
fresh independent integrated review within 180 command seconds through
16:24:30 UTC. No local/hosted CodeQL campaign or external effect. The
original failed hosted correctness gate remains open until the exact
published candidate runs all fourteen queries.

**Integrated C154 result.** Both focused fault controls failed against
the integrated C151 source at the intended exception/ownership assertions.
Actual baseline returned KeyboardInterrupt directly on the ambiguous
launcher and OSError on the failing capture close, rather than the
required explicit unresolved-retirement outcome. The correction keeps
the process identity optional until returned, records uncertainty on
launch failure without signalling a guessed group, and releases the
capture separately while preserving any existing outcome. All 29 actual
configured Python methods passed in 0.897 seconds, including the prior
real timeout/descendant, healthy and nonzero controls. Exact integrated
two-file full-index/binary patch SHA-256
`f6e8b911f5d6461d2bec1c3a11fcbe7caf6fd9904490e4b05facc83e6d1e0be3`.
Fresh independent integrated review matched this precise patch and
all actual RED/GREEN receipts, inspected sole-group signaling, the
non-consuming leader custody check, terminal deadline, both launch and
capture-close outcomes and actual scratch consumer. It accepted the
scoped runner correction before the C154 deadline. C151's prior late
gate remains recorded. Same-group descendants and the single Linux
wait owner remain the demonstrated scope; hard external termination,
escaped sessions or repeated asynchronous interruption remain outside
it. No local CodeQL execution, workflow rerun, staging or push occurred.
The original hosted timeout and complete current query evaluation still
need exact-candidate execution; no 14-query or timing success is claimed
by the local lifecycle controls.

### C176 Current audit follow-up: scratch ownership and verifier controls — 21 December 2026

CHECK-19/24/25/26. The independent review of `a1787be7` through
`c05229ac` accepts the repaired Windows receipt controls and current
qualification records. It reports C154-RETIRE at two interruption
boundaries in the Linux correctness runner, C131-HARNESS-G2 in the
descriptor-test setup and C167-QA1 in the current journal-policy test.
The owner asks to continue the existing V1 work and is unavailable for
interactive commit signing. This is a local source/verification packet.
The preceding accepted source, native and package evidence keeps its
original identity and scope.

Apply plan-code-change, qa-contract-tests, qa-state-concurrency-lifecycle,
qa-fault-recovery, qa-failure-triage, qa-regression-selection, harness
qualification, the source-visible Python typing guidance, independent
review, subagent dispatch and context continuity. Resolve C154-RETIRE at
the actual scratch owner with an invocation-local state that records
possible command ownership before launch and confirms retirement only
after the actual group observation. Exercise the real `main` path with
one interrupted retirement handoff and one interruption following failed
retirement. Both must preserve the initial failure, available retirement
diagnostic and original scratch. Healthy and ordinary settled timeout
paths release scratch. Preserve the lost-launch, ignored-SIGCHLD,
nonzero exit, deadline and actual descendant controls, and promptly own
test fallback cleanup. Correct the README to the original group scope and
the affected explicit callback/local types. Query identities, limits,
projection, tool inputs and all existing hosted acceptance criteria stand.

Delegate two independent test-only slices in isolated source trees:
C131-HARNESS-G2 repairs partial acquisition and independently observes
actual test-owned endpoints after each failed setup identity read, with
healthy descriptor reuse. C167-QA1 checks the actual unmodified closed
journal policy and its existing independent historical positive, with
both affected journal-policy test-source pins updated. Each worker owns
only its assigned files and private outputs. The coordinator owns the
runner, combined source/binding reconciliation, all public task updates,
and fresh independent integrated review. Preserve first failures and
confirmed cleanup with bounded local fixtures. Use one 120-command-second
budget per independent slice, 180 command seconds for the runner and
120 for combined readback/review, with one focused correction within
each original allocation. No generated mutation, local CodeQL campaign,
Windows dispatch, production effect or release action is part of this
packet. The changed test-only service/journal role inputs require exact
candidate-specific readmission before awarding dependent new qualification.

**C176 actual local controls and integration.** Both new scratch-owner
controls reproduced the intended original failure on the signed baseline:
29 neighboring methods passed and the two interruption cases removed
their private scratch. The correction makes the possible in-flight command
state an explicit value shared by `main`, the database create/query lanes
and every BQRS read. It marks possible custody before launch and releases
it only after original-group retirement. Interrupted failure reporting
retains the original timeout, available retirement outcome and scratch.
The real descendant fixture's fallback now covers unexpected exit and
interrupted first PID read, before its directory is removed. Both controls
reached the real fallback observation.

The first integrated 33-method runner execution passed the assertions
and emitted an unclosed-capture ResourceWarning following the failed
retirement observation. Independent review identified that remaining
resource discrepancy. The added real capture-stream observation failed
on that exact case before fallback and the before-retirement neighbor
passed. The final nested cleanup protects capture release during the
failure observation and preserves existing primary/secondary diagnostics.
All 33 configured runner methods passed again with zero skipped cases
and no ResourceWarning, ignored exception or unraisable result. This
includes ordinary successful and timed-out `main` retirement, interrupted
launch, both single-interruption controls and the owned real descendant.
The fixture observation remains Linux process-group scope. The README
and affected test bindings/callbacks now match that scope.

The disjoint mapped-host and journal workers returned exact reviewed
patches. Their owning details are in the [Windows fixture record](windows11-integration.md#c176-mapped-fixture-setup-ownership--21-december-2026)
and the [journal continuation](development-backlog.md#emergency-handling-follow-through--3-december-2026).
On the combined candidate the 40 mapped and 95 journal Python methods
passed, alongside the final runner's 33 methods. All 168 are distinct
actual selected methods, with no skips. The three lane groups had effective
CPU sets 0–1, 2–3 and 4–5, respectively, 200% CPU quota, one GiB memory,
zero swap and 64 task limits. Their source inputs were read-only and
temporary files and network access isolated. A first entry observation
found that the systemd CPU set alone was ineffective. The final wrapper
explicitly sets affinity and every counted unit reports its expected
effective CPUs and terminal result. All original local test units retired.

The complete final seven-path code and contract patch SHA-256 is
`67561ec177d980610dae7b1e38121ece8336f98419a35f9cfe53cbafe849eb1b`.
The earlier freeze `252b2d06…` remains associated with the original
capture-warning observation. Current product and UI input maps are
identical to C170. The current service and journal policy captures changed
only at their test-only inputs and the corresponding journal policy pins.
The configured current source readers admit the product and all five
selected role maps, while campaign admission refuses the closed journal
policy. The first coordinator count conflated the 29 compiler policy
inputs with the 30-entry frontend map including the policy itself.
Reconciliation of both actual previous/current maps and bytes passed
without repeating source admission. The raw execution and candidate
identity receipts remain in the private coordinator record. Current
hosted correctness on the eventual signed source and the separate native,
coverage/mutation and production gates remain open.

Fresh independent integrated review reproduced the final complete patch
and all seven file hashes, rehashed the five actual source maps against
the exact base and current bytes, and inspected the original and revised
failure/healthy results with the actual consumers. It identified the
capture-close issue in the first freeze, then accepted its targeted
correction and the unchanged mapped/journal evidence. The read-only
review completed within its assigned deadline. The original main index
matches its entry inventory. The bounded local correction and independent
review are complete, with current source and role evidence retained for
the next staged-candidate checks. Signing and current hosted execution
await the owner's availability. The existing production and release
prerequisites remain open.

The final coordinator readback matched 168 unique executed identities,
the final patch and unchanged entry index. The documentation check
resolved 7,436 local links and anchors with zero missing or ambiguous
targets. Both privately created disposable worker clones matched their
retained exact patches, original indexes and owned path inventories.
They were retired after the worker/terminal reconciliation, reclaiming
249,024,512 temporary-filesystem bytes. Original raw logs and private
patches remain in the 96-file durable coordinator manifest SHA-256
`39fe158d90b6a6f7ef66891a5032dafc224e2941adcb1c4fbdae122ddbaa76c6`.
The C176 local checkpoint is ready for the separately authorized
staged-candidate review and available signer.

### C240 Preserve the first command failure through retirement and capture release — 21 December 2026

The audit's C151-RETIRE, C176-DIAG and C176-FIXTURE controls
reproduced a live owned child after interruption before retirement,
a later capture observation replacing the original failure, and
a fallback returning without a valid PID/liveness observation.
The independent isolated repair retires the original group before
diagnostic observation, retains the original command failure
through capture close, and requires the fallback's actual identity
and positive liveness observation. An unresolved original group
still retains scratch. The final worker and integrated host suites
each passed 34 methods, zero skips; preserve the original failures
and actual controlled child retirement. Fresh independent integrated
review accepted the exact changed sources and scope. No CodeQL
evaluator, Windows, native or product qualification ran.

### Engine exploratory correctness evidence preserved at 64339813

The [candidate-bound investigation bundle](../tools/codeql-audit/engine-64339813/README.md)
preserves the completed exploration and continuation for
`64339813387ae7d52816ba06100612142d1b786e`. Source review traced numerical
provenance, conditional publication, state transitions and lifecycle consistency;
independent reviewers challenged credible leads. No validated product defect was
found in the reviewed slices. Product source remains unchanged by this preservation.

The executed CodeQL projection contains the Engine, ntp-wire and time-domain
libraries with two local dependency edges, Linux configuration, and no test or
optional-feature cfg. CLI 2.27.3 and Rust library 0.2.24 bind this source-only
evidence; third-party bodies, macro expansion and native behavior remain outside
its scope. The original model-free influence query returned zero rows despite
two required positive expectations. That failed expectation and the failed
unbound-model compilation remain retained. The narrowly justified model produced
exact control counts `6/3/3/0/3`; the path query produced two observations with
four displayed routes, bounded to two routes per observation. These are scoped
influence results and establish no numerical equality, sign, rounding, current
authority or exhaustive execution paths.

The three historical default-feature Linux selections passed 8 numerical/completion,
10 lifecycle and 12 policy/cadence tests: 30 distinct identities. Their original
JUnit XML, complete discovery output and test stdout were deleted with temporary
runner directories; retained receipts preserve their identities, counts and
hashes. A separately labeled export replay passed those same 30 identities and
retains its actual raw discovery, output, JUnit and execution identity. It is a
new execution, not recovery of the missing originals or 60 distinct tests. The
bundle documents its manifests, controls, failures, reproduction prerequisites
and exclusions. Its results remain bound to the historical tested inputs and
do not qualify the publication commit's product behavior. Existing product,
native, coverage/mutation, hosted and release gates and execution holds remain
with their owners. Evidence preservation changes no product priority or backlog
routing.

For future attempts use the [current behavioral replay](../tools/codeql-audit/REPLAY.md).
It writes each new command result and available JUnit report outside staging
before checking the command status or parsing the XML. Keep the original
failure log alongside each attempt. The archived command and its checksums
remain historical.

**C490 · 30 December 2026 · replay evidence only.** The live driver
retained the command result and fresh XML on nonzero exit and malformed
XML. Interruptions preserve available partial bytes. Independent review
led to checks of every skipped identity and of the saved bytes before
cleanup and publication. Fourteen driver tests covered one healthy run
and 19 controlled failures. Nine helper tests passed. Readback of the
unchanged 163-entry archive reconciled 356 discovered tests per group
and 8, 10 and 12 selections. Private handoffs `7891d31e…` and `24271bb3…`
retain the first failures and the reviewed controls. No new Engine or
query execution is claimed here.

Preserving the exact JSON receipts produced fifteen generic-secret findings:
five public source SHA-256 assignments repeated in three snapshot records.
Each preimage was independently recomputed from `64339813`. The secret policy
now matches only those five complete field/hash lines at those exact paths;
the pinned scanner entry point recomputes the preimages and challenges all
fifteen assignments with real synthetic tokens on the same/adjacent lines,
unrelated paths, changed source fields and unknown digests. No credential
baseline, arbitrary-hex disposition or rule/path-wide suppression was added.

Publication preparation passed the snapshot's read-only manifest/tuple/JUnit
verifier and exact arithmetic oracle. A healthy Git projection was materialized;
existing-output, rehashed wrong-result and duplicate-JUnit controls refused as
specified. The pinned Gitleaks controls, full retained-history scan and working
tree scan passed after the exact public-source disposition. These checks concern
evidence preservation and its scanner policy, not fresh Engine or native
qualification. Hosted exact-head checks retain their separate status.


### Engine correctness results at c4babfb0

The [compact non-executing receipt](../tools/codeql-audit/engine-c4babfb0/README.md)
preserves selected original results from both exploratory passes on
`c4babfb02ca140ab36b892661747582ce87b7293`. Four original JUnit reports and
exact disjoint selections reconcile 43 passing identities: 28 default-feature
and fifteen controlled `ke-association-prototype` Linux cases. Source-triplet
rollback, retained catalogue-prefix progress, withdrawal/shortage precedence,
confirmed movement rounding and resolver completion have direct consumer
observations. These are historical results; publication on a later main base supplies no
renewed product qualification. Original guidance was also `c4babfb0`; the
publication review incorporated the later `aa6dfc63` guidance. Equal A/B
deadlines in the committed-before-activation case do not independently prove
their field origin. All four retained behavioral runs passed, so their saved
XML establishes no failure-path retention guarantee for the original runners.

**ENGINE-QL-01 is confirmed for the recorded tool/database combination.** The
pinned Rust library recognizes the old Rc/Arc canonical paths, while the Rust
1.101 source projection resolves `alloc::rcs::rc::Rc` and
`alloc::rcs::arc::Arc`. The actual classifier control marks both unrecognized
and the unchanged Box type recognized. Primary-source bindings and complete
raw/decoded tables support that concrete missing builtin field-lookup route.
The original cadence query still finds only two of five required dependencies.
No pack repair, added flow model or restored-five-pair pass was performed.
The initial 33-row inventory assertion remains failed; independent source
review reconciles the actual 39 rows without altering the twelve quality
influence pairs. Earlier compilation failures remain retained.

The complete owner-delivered export preserves 352 original files, all authored
queries/models/oracles/runners, full decodes, current original JUnit and the
separately labeled older SARIF/model supplement. Its identity is recorded in
the compact receipt; the ZIP itself remains external. All original evidence
was unchanged and the export verified after fresh extraction. New export-only
artifact controls add no product test identities. This publication adds only
documentation and inert recorded data, with no product, active query/runner,
secret policy or tool-pin change. CHECK-19/24/25 and existing §7 priority,
formal/native/coverage/mutation/hosted/package/release prerequisites retain their
owners. A future admitted tooling correction must challenge exact current
pointer identities before using empty Rc/Arc flow results as evidence, then
rerun the original cadence expectation on a freshly bound graph.

### Engine cutoff and history evidence at 7a6a69cf

The [compact historical receipt](../tools/codeql-audit/engine-7a6a69cf/README.md)
preserves selected original results from two passes on
`7a6a69cfcd6741d81cd9e87657c49f249c8586a3`, with guidance at that same revision.
It retains three original JUnit reports and exact disjoint selections totalling
28 passing identities: eighteen default-feature and ten controlled KE-prototype
Linux cases. Cutoff provenance has eight endpoints, four local pairs and two
global pairs; broken selectors omit exactly the expected request roles and fail
the unchanged oracles. Two global paths preserve the actual call-argument and
callee-parameter identities. All variants answer one forwarding question;
missing macro, direct-caller, dependency and native routes remain outside it.

Direct consumer observations cover distinct request/global expiry, Stop before
versus after commit, original age and scored replacement, and atomic delay
proposal rollback. The rollback case warms five donors; a rejected suffix must
not leak its accepted prefix into the next proposal. Success-return revision
checks and original-error preservation are distinct observations. No product
defect was validated. Mapping/error composition remains the existing W11-W01
supplier obligation; this receipt creates no repair or new backlog item.

The complete owner-delivered ZIP preserves 125 original files unchanged; its
identity is recorded in the receipt, while the 23 MB archive stays external.
The first optional-case discovery refusal, display-only endpoint run and its
later BQRS replay, failed/corrected SARIF interpretation and original runner
failure-path retention limits remain explicit. This publication adds inert
historical data and documentation only. The later publication base and updated
QA guidance do not re-admit these runs. CHECK-19/24/25, current section 7 priority
and the existing formal/native/coverage/mutation/hosted/package/release gates
retain their original scope and owners.


### Engine functional correctness evidence at 595ac2ef

The [compact non-executing receipt](../tools/codeql-audit/engine-595ac2ef/README.md)
preserves selected results from two passes on
`595ac2ef2ebe4d37368941ed8e4b0ea566f02970`, using guidance at that same revision.
Five disjoint default/KE-prototype controlled Linux selections passed 50 exact
identities. Source review and consumer observations examined numerical provenance,
conditional quality decisions, session/policy transitions, history/catalogue
currentness and simulated correction handoff. No new product defect was
validated in those slices.

Eight CodeQL runs addressed four bounded local questions with broken-selector
controls. Local argument matches, result-method receivers, resolved interval
fields and an AST failure-veto shape establish no decoded cross-call transfer;
the requested static trace across helpers remains partial. No SARIF was produced.
The original session output-oracle mismatch and its independently justified
short-label/if-line correction remain separate. The numerical harness's first
failed script and account survive without its original raw process output.
The mixed profiled/unprofiled capture-refusal case observes classification;
it does not attempt the next operation under that same paired condition.

Roughtime lifecycle remained source-reviewed. General portable profile admission
refused before tests. The separately configured fixed 110-case GNU lane lacked
its required installation/toolchain/cargo-llvm-cov; its behavioral stage stays
incomplete. The complete 25 MB owner-delivered export preserves all 179 originals
unchanged and portable verification/reproduction support. Its exact identity is
recorded in the receipt; the ZIP remains external.

Publication on the later guidance base `3574f3a7` adds historical data and
narrowly scoped documentation only. It changes no product, active query/model,
runner, scanner policy or acceptance criterion. CHECK-19/24/25, current section 7
routing and existing supplier/native/coverage/mutation/hosted/package/release
prerequisites retain their owners.

### Engine functional review at 3574f3a7

The 30 December 2026 review used `engine-evidence-combined-3574f3a7.zip`
(SHA-256 `5000ff1f2492f5706e5007c5f1b783fbbf6a3bfaa5fbeec52dc42c9d87919b38`).
The external bundle binds both passes to
`3574f3a7776327258eab486e1f1529fe77c3c83e`. Its 883 product inputs match
the prior snapshot. The four checked-in Linux selections passed 41 distinct
tests, nine also present in the earlier 50. One additional isolated test
checked epoch invalidation after repeated contention. It is outside the
checked-in count. No native or release qualification follows.

- Pass 1 records two decoded transfers inside Engine. The final policy
  reading reaches the reply helper and the local interval reaches the
  dispersion helper. The capture-refusal pair tests classification with and
  without a profile. A different case prepares another operation without
  executing it.
- Pass 2 recorded zero of 18 expected inventory rows. All four function
  selectors were empty despite the files being present. The exact cause
  remains unknown. The runner started the dependent query too early and
  interrupted compilation. Command retirement stayed unconfirmed. No
  Engine-to-Core transfer or alternate unmeasured path was established.
- Roughtime application checks stopped at the missing installation record.
  Replayed arithmetic confirms only the independent expectations.

An offline exercise adapted the original expectations and input binding
to the [dispatch helper](../.agents/skills/testing/qa-data-flow-analysis/scripts/inventory_gate.py).
The archived empty table blocked the callback. A synthetic 18-row match
allowed one call and a substituted target blocked it. This exercised no
live analyzer or process cleanup.

For the next admitted investigation, the runner owner must first establish
command cleanup and exercise cancellation under the supported launcher.
Then verify function identities against the effective extraction before
retrying the inventory. Keep the dependent job unstarted until all required
rows match. Preserve the original failed attempt. This changes no execution
hold, CI query, acceptance threshold or product priority.

### Engine functional review at 9066f0f6

The two passes on 30 December 2026 used
`9066f0f68a06b3d213f63395ec0c3af233e5513b`. The external archive
`Engine-evidence-9066f0f6-both-passes.zip` has SHA-256
`6681741484faa8ea73cd262cf5c0359a6a0a8445da79b10792d25929b35996b0`.
Its 883 product inputs match that revision. The Linux runs account for 14
and 10 default-profile passes and eight KE prototype passes. Of these 32
distinct tests, 17 were absent from the executed checked-in sets at
`595ac2ef` and `3574f3a7`. This comparison measures test identities only.

The retained query records include 19 BQRS outputs and two compile failures.
Offline replay of the six inventory decisions agreed with four launches
and two stops. The first retry stopped on an expectation schema error.
The measurement inventory resolved 18 of 22 roles. Its full dependent
field query stayed unstarted. The narrower object transfer does not resolve
the missing fields. Engine-to-Core static transfer, Roughtime behavior
and Windows execution remain open. These records cannot settle retirement
of the interrupted command from the earlier environment.

Use these corrections when continuing the two reports. Preserve the originals.

| Case | Supported observation | Outstanding distinction |
| --- | --- | --- |
| E906-REF | The [selected test](../crates/nevrotick-engine/tests/private/relative.rs) exercised seven successful differences. | The separate reversed-reading and run-identity tests were filtered. |
| E906-QUAL | The [precedence test](../crates/nevrotick-engine/src/quality/tests.rs) rereads the original input age after acceptance. | Check the returned age directly. |
| Occupied publication | The [worker test](../crates/nevrotick-engine/src/nts_ke_experiment/recovery/worker_tests.rs) retains the first Engine publication. | The [slot check](../crates/nevrotick-engine/src/nts_ke_experiment/receiving/fixture/guarded_core.rs) precedes the second draft's third row. This leaves replacement of a committed Core history open. |
| Contention | The [serial case](../crates/nevrotick-engine/tests/private/source_policy.rs) uses DENY across two releases. The [address round](../crates/nevrotick-engine/tests/private/address_round.rs) checks RATE under separate free, release and cutoff schedules. | [C509](engine-transport-pilot.md#c509-observe-rate-across-two-policy-releases--31-december-2026) observes RATE after two releases on the later working tree, including the next send at equality. |

For the [report check](../.agents/skills/testing/references/codeql-data-flow.md#check-reported-test-observations),
use `candidate/` as source and the extracted bundle root as evidence. The
runs are `originals/validation/default-run-01` and
`originals/continuation-01/validation/{default,ke}-run-01`. Each preserves
`inputs.json`, `command.json`, `01-result.json` for discovery, `02-result.json`,
`execution/{result.json,junit.xml}` and `summary.json`. A retrospective
review must identify its own guidance revision and keep its checked
observations separate from the original reports. No product gate, hold or
execution priority changes.

On 31 December, an offline check matched five narrowed observations to
the three original runs. Edited statements, a filtered refusal and a
substituted assertion failed the comparison. In one separate exercise
an agent matched the raw RTT sign and denominator and left signed zero
open. The final checker revalidated that report against the reviewer's
saved digest and rejected a changed denominator. This exercised report
verification only. Rust and CodeQL were not rerun.


#### Compact receipt publication

The [compact inert receipt](../tools/codeql-audit/engine-9066f0f6/README.md)
now preserves selected exact raw files, query/model transcripts, the test and
attempt identity indexes, original-copy mappings and checksums. Its export
record links the complete owner-delivered Drive archive. Original reports,
failed attempts and evidence remain unchanged. Use the corrections above for
behavioral interpretation; this preservation adds no new focused-test behavior
credit or current-main qualification.

Publication preparation began at `9066f0f6` and was integrated onto
`2c49051d57df17f0c97576f883e5fe4d1c322181` after main advanced. The original
product and investigation guidance remain `9066f0f6`. `plan-code-change` and
`qa-context-checkpoint` keep this existing owner and its next actions;
`qa-pre-commit` applies exact-copy/transcript/identity readback, independent
preservation review, complete candidate byte/mode comparison, link/manifest
checks and the configured pinned full-history/tree secret scan. These checks
verify the receipt, not the unobserved behavioral distinctions above. Existing
CHECK-19/24/25, product priorities and execution holds remain unchanged.

### C519 Reconcile query receipts and replay identities — 31 December 2026

**P2 · CHECK-19/24/25 · §5 QA contracts, failure triage and independent
review.** The [inventory gate](../.agents/skills/testing/qa-data-flow-analysis/scripts/inventory_gate.py) now verifies
`query.bqrs` after the last input and retirement checks. A custom runner
must record `bqrs_sha256` in the original query result before inspection
and keep custody through dispatch. The [live replay](../tools/codeql-audit/replay-behavior.py)
and claim reader require one nextest ID matching the JUnit UUID.
Each live selection gets a distinct identity.

| Input | Before | Final |
| --- | --- | --- |
| Missing or substituted inventory bytes | One launch each | Zero each. Complete evidence starts one job. |
| Crossed IDs with identical rows and outcomes | Three executions and a pass | Stops at two. Both originals and checksums survive. No receipt. |

Independent review caught a quoted diagnostic that still passed.
The new case reproduced it before the shared reader began requiring
one complete header. Seven identity faults now stop the next dispatch.
The three `64339813` export pairs matched and all six crossed pairs
failed. A private copy of the `9066f0f6` three-row retry used its manifest
to model the new field. Historical attempts keep their original scope.

**Readback.** On `9a8d71a2` plus C518, QA patch `6495b0cf59d7…`,
37 flow, 15 replay and 25 skill tests passed along with the 68-skill
checker and offline archive verifier. Independent review matched 24
command records. The first delayed-write mock returned a function.
The corrected control actually replaced the file and reached launch
on the old helper. The first archive probe assumed the wrong manifest
depth. Retain both first stops. The driver waited for each child.
UTC starts and monotonic durations imply up to 415 ms of apparent
overlap across receipts. No cross-clock timing claim follows.

Private `c519-admission.xb79dcun` index `6d6927cb53e2…` binds
the controls and inputs. The local analyzer hold, extraction limits
and remaining Engine transfer questions stay open.
