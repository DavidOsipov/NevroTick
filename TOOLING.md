# Rust development environment

**Current owner instruction — 6 November 2026:** [OD-10 §14.1](docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
defers all formal-proof work until after the first released software version
(V1). Do not run the Kani/Verus proof recipes or continue proof source, admission,
metadata-consumer or verifier work before then. Their descriptions below retain
historical candidate evidence, not current V1 gates or execution authority.
The supporter-label v1 attempt ended in a60,118ms verification timeout with zero
checks; its exported-unwind-field expectation is known unfinished tooling.
Keep that correction post-V1. Continue the ordinary product queue in
[development plan §7](docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent)
with its current prerequisites and Rust/test/coverage/mutation/security/native/
package controls. Pure-leap qualification is a completed bounded predecessor;
all existing execution holds remain.

**UI toolkit decision, 5 November 2026:**
[OD-13](docs/nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects Slint with the measured winit/software and Fluent-style starting
configuration. The checked-in Windows entrypoint now selects Slint; current
verification consumes its admitted schema-3 graph. The [GUI handoff](tasks/slint-gui-handoff.md)
and [S0.5 task](tasks/s0.5-ui-comparison.md#active-goal--finish-the-complete-slint-gui)
own current source, graph/licence admission, generated-code/lint boundaries and
candidate-specific checks. The [UI-M0 task](tasks/ui-m0.md) retains the original
Win32 evidence. Portable checks and retained Windows-target receipts do not
establish current native/backend qualification; this correction grants no new
execution authority.

Prepared on 28 October 2026 for the initial NevroTick development stage.
The workspace and Linux CI select Rust **1.101.0**. [C424](tasks/build-optimization.md#c424-update-the-admitted-compiler-and-product-dependencies--28-december-2026)
records the 28 December WSL installation, compiler checks and remaining
qualification. Keep [Rust 1.100.0](tasks/build-optimization.md#rust-1100-implementation--13-november-2026)
for rollback and historical evidence. The recorded Windows installation
remains **1.99.1** and requires separate admission. The pinned Rustup
versions are **1.29.3** on WSL and **1.29.2** on Windows.

The initial setup used temporary, dependency-free fixtures outside the checkout.
On 29 October, the separate UI-M0 implementation added a minimal real Cargo
workspace, one `nevrotick-ui` crate and a locked dependency graph. Use
[Starting implementation](#starting-implementation) for its shared verification
command and [the task record](tasks/ui-m0.md) for current results. Historical
bootstrap controls below do not establish application behavior or a shipping profile.
The subsequent [S1.1a task](tasks/s1.1-header.md) adds the dependency-free
`ntp-wire` header/framing owner and explicit package verification. Its source,
behavior and analysis evidence remain separate from UI and native qualification.
The subsequent [S1.1c task](tasks/s1.1-time-domain.md) adds the checked
`time-domain` arithmetic owner and admits three-member verification without
expanding the existing sixteen-package external dependency cohort.
The additional analysis tools below were installed separately on 29 October;
their compiler experiments do not change the repository's shipping Rust pin.

Those dated bootstrap and first-crate records are historical. The current
[workspace manifest](Cargo.toml) and [lockfile](Cargo.lock) cover eight members,
including the narrow `windows-platform-native` adapter owner;
the [implementation summary](docs/windows-time-architecture.md#1-current-state-capsule)
routes each member to its task evidence. Use the
[development plan's current task](docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent)
for execution order and applicable holds. Later source changes require the
candidate-specific evidence described in those tasks, not automatic reuse of
the original bootstrap results.

## Installed toolchain and tools

[rust-toolchain.toml](rust-toolchain.toml) selects the compiler, minimal profile,
Clippy, rustfmt, rust-analyzer, rust-src, LLVM tools, and the
`x86_64-pc-windows-msvc` standard library. It governs this checkout without
changing other projects' default compiler. The workspace uses edition 2024
and sets `rust-version = "1.101.0"`. Independent workspaces retain their
own declared floors. A lower declaration alone supplies no compatibility
evidence.

| Tool | Installed stable version | Initial scope |
| --- | --- | --- |
| Rust / Cargo | 1.101.0 (WSL), last recorded native Windows 1.99.1 | Host compilation and Windows MSVC cross-target |
| rustup | WSL1.29.3; Windows1.29.2 | Separately pinned toolchain managers |
| cargo-nextest | 0.9.150 | Optional test runner; doctests remain separate |
| cargo-deny | 0.20.2 | Frozen UI-M0 dependency rows and separate bootstrap controls |
| cargo-audit | 0.22.2 | Optional complementary scan; shares RustSec data |
| cargo-mutants | 27.1.0 | Later critical-file mutation checks |
| cargo-llvm-cov | 0.9.1 | Later measured coverage with matching LLVM tools |
| xwin | 0.10.0 | Compact x64 Microsoft CRT/SDK acquisition for WSL cross-builds |
| cargo-cyclonedx | 0.5.9 | Release-tool lane; CycloneDX 1.5 JSON Rust dependency inventories |

[policy/tool-manifest.json](policy/tool-manifest.json) records upstream archive
URLs/digests, installed binary identities, scopes and pending qualifications.
Tool availability and a version smoke do not qualify its eventual graph,
coverage, mutation or advisory gate. The strict configurations below have
isolated controls. The first UI-M0 graph has separate admission evidence;
production graphs and security coverage/mutation denominators remain pending.
The original tool setup selected no application dependencies or signing authority.

## Repeatable WSL setup and checks

Run from the checkout root with the existing Rustup and Python 3.11+:

```sh
python3 -B scripts/setup-unix.py --json /tmp/nevrotick-tool-install.json
python3 -B scripts/check-environment.py
python3 -B scripts/check-environment.py --smoke --json /tmp/nevrotick-environment.json
python3 -B scripts/check-strict.py --fixtures --json /tmp/nevrotick-strict.json
python3 -B scripts/check-strict.py --pure-api-fixtures --json /tmp/nevrotick-pure-api.json
python3 -X dev -Werror -B -m unittest discover -s scripts/tests -v
```

The installer uses the reviewed pins rather than floating versions, verifies
prebuilt archive digests before execution, builds no third-party code, and
retains replaced executables outside the checkout. A partial failure records
completed tools and the backup directory. Updating the pins means checking
current stable upstream metadata and rerunning the affected admission controls.

The read-only checker rejects unexpected toolchain, rustflags, wrapper,
linker/profile and ancestor/home Cargo-configuration overrides. It prints names
rather than ambient secret values. A missing capability or guard failure is
incomplete, never a successful skip.

The smoke lane requires working bubblewrap and prlimit. It mounts only public OS
files, the pinned compiler and owned scratch; inherited environment, home,
checkout and privileged sockets are absent, and the network namespace is
isolated. Synthetic filesystem/environment/network canaries execute before
Cargo. There is no host-execution fallback.

The fixed fixture passes formatting, Clippy, **2 unit tests**, **1 doctest**, an
MSVC target compile check, deliberate unsafe-declaration rejection and a restored
healthy control. Jobs, output and wall time are bounded. Resource limits are
per-process/namespace, **not cumulative cgroup quotas**; this lane admits the
fixed trusted fixture, not arbitrary dependency build scripts.

## Codex subagent operation

Use the [development delegation workflow](.agents/skills/planning/references/testable-slices.md#development-delegation)
across the development lifecycle. Inspect the actual client/tool
schema, available agent capacity, context mode, working directory and permitted
effects before dispatch. Follow exposed status/result controls; a launched or
timed-out worker supplies no completed evidence. Use a sequential fallback if
delegation is unavailable. Do not infer current capabilities from historical
setup, another Codex surface or an API example.

Verify [writer isolation](docs/windows-time-development-hardening.md#33-agent-workstation-and-sandbox-rules)
explicitly; a spawned child may share the checkout and host resources. For required
independent review, select the supported fresh-context mode and follow
[review completion accounting](.agents/skills/planning/references/review-and-handoff.md#freeze-review-inputs-and-account-for-completion).
Instructions do not replace effective sandbox permissions or authorize new effects.

Agent slots are distinct from the Cargo/compiler/test workers below. Keep each
admitted lane's settings and bound aggregate resource use across agents and their
subprocesses; fewer agents may be needed for a heavy lane. This guidance changes
no model, global configuration, feature flag or worker limit. Current official
sources and adaptation limits are in the
[planning source register](.agents/skills/planning/SOURCES.md#codex-development-delegation--19-november-2026).

### Codex skill checkpoint hooks

The [project hooks](.codex/hooks.json) restore the workflow pointer on resume
or compaction and pass it to fresh subagents. They emit fixed reminders.
Review both project entries with `/hooks` and trust the checked definitions to
enable them. [Codex hook trust](https://learn.chatgpt.com/docs/hooks#review-and-trust-hooks)

Use [development §5](docs/plans/development-plan.md#checkpoint-skill-application)
to select skills and record their actions and evidence in the existing task.
The hooks restore that route. Configured checks and task evidence establish
what actually ran.

Codex CLI 0.175.0 listed both entries pending trust. WSL controls ran both
fixed-output commands. The phase map resolves all 68 repository skill leaves.

## Development CPU budget

David requested **12 parallel workers** on 30 October 2026. The repository
[Cargo configuration](.cargo/config.toml) sets twelve build jobs and twelve
libtest threads; [nextest](.config/nextest.toml) separately admits twelve test
workers. Twelve is the general budget, with explicitly admitted lower per-lane
limits: [the product verifier](scripts/verify.py) uses six build jobs for portable
UI, wire, domain and Core tests. Default Engine builds use twelve; the explicit
KE Engine override retains six. Analysis policies separately bound build,
coverage and mutation concurrency. Test execution is distinct from test-binary
compilation. Independent inventory hashing uses two workers: bounded probes linked
twelve-thread admission to longer concurrent observer scans, while two threads
preserved the complete checks and reduced admission wall time. This
lower lane limit does not change mutation concurrency or guarantee observer
freshness; see the [diagnosis](tasks/engine-transport-pilot.md#v11-early-admission-stop-and-contention-diagnosis--15-november-2026).

Seven Engine series tests check socket release by binding the same UDP
endpoints after a quiet interval. A concurrent test could acquire a freed
port during that interval. Each of those tests reserves all workers in
its [nextest invocation](https://nexte.st/docs/configuration/threads-required/).
Keep the seven exact names in the [runner configuration](.config/nextest.toml)
and [strict reader](scripts/check-strict.py) aligned with the callers of
`common_report_checks` in the [series suite](crates/nevrotick-engine/tests/series.rs).
The [product verifier](scripts/verify.py) requires all seven names under
`nevrotick-engine::series` in both discovery and successful JUnit execution.
This applies to ordinary and optimized runs for both the default and KE profiles.
The same four profile and optimization combinations require the eight
library cases in `ENGINE_UDP_TIMING_CASES`. They cover both pre-send
cutoffs, raw receive expiry, guarded processing, contended publication
and the immediate and serial final deadlines. The serial driver case
requires the latest Control observation to survive two policy lock
releases on one reply. The independent test
roster substitutes each identity and both send checks together while
preserving the count in discovery and JUnit.

For event-resource publication run
`python3 -I -X dev -Werror -B .github/security/check_event_tests.py`.
The [hosted selector](.github/security/check_event_tests.py) requires
both named link scratch cleanup cases. It compares discovery, starts
and successes by qualified name. Each discovered test must pass once.
Missing, skipped, duplicated or substituted cases and early suite
exits fail the job.

The serialization rule leaves other invocations and external processes independent.
An occupied port still fails the run. The new parent diagnostic identifies
the stage without printing child output.

actionlint and
Gitleaks receive `GOMAXPROCS=12`, which budgets
Go execution rather than their external subprocesses. Tools without a supported
parallel scheduler remain unchanged.

For memory-constrained host work, keep Serena project activation on demand.
The local `--project-from-cwd` startup flag eagerly starts a Rust analyzer for
each client; removing it keeps MCP tools available and defers the project/LSP
until explicit activation. This host choice changes no product verification
profile, worker budget or compiler setting.

The original mutation budget was twelve outer workers and jobserver tokens;
later Core/Engine recipes used ten of each, intending one inner Cargo job.
The [14 November actual trial](tasks/s1.3-source-selection-readiness.md#seven-owner-mutation-admission--14-november-2026)
proved that bound ineffective: inherited shared tokens supplement each Cargo's
implicit slot, and `CARGO_BUILD_JOBS=1` does not constrain that external jobserver.
Ten workers plus ten shared tokens reached 20 compiler processes and the owned
memory cap. Do not infer actual inner concurrency from that environment value
or add explicit `-j1` under the same inherited jobserver.

The current GNU/Linux-only phase/Step recipe admits strict outer profiles 10/8/6
with **zero additional jobserver tokens**, retaining each Cargo's implicit slot
and one libtest thread. Its checked default remains ten workers with campaign
admission false; the prepared private fallback selects eight. Source review and
Python controls alone do not establish actual concurrency or memory fit. David
has now authorized resumption. The bounded mechanism passes with eight compiler
processes and one per Cargo under zero extra tokens; the complete 29-variant
trial also finishes without OOM. Its causal reader still needs the source-bound
repairs recorded in the Core task before cohort qualification. Other historical
recipes/receipts retain their original scopes and token settings; reconcile their
effective concurrency before future execution, rather than transferring the
phase/Step correction or the old one-inner-job claim.
The later [GNU KE scheduling correction](tasks/engine-transport-pilot.md#ke-jobserver-resource-child--14-november-2026)
also requires its exact six-worker role with zero extra tokens. Its later
309-helper-test profile adopts seven GiB startup disk/three GiB total owned
output after independent review; Phase/Step and Address limits remain unchanged.
The initial one-use resource canary stopped before compiler/mutation execution:
its observer exceeded the two-second complete-sample bound during preparation.
The 4.5 GiB memory ceiling/six GiB startup floor is not a measured campaign pass.
Preserve that incomplete attempt; no automatic retry or wider campaign is
admitted. Public campaigns remain closed. The later V9 attempt selects all
35 variants and observes six
compilers/one per Cargo and passes its full baseline, then hits the owned 4.5-GiB
memory ceiling without OOM. Its partial results supply no score/resource pass;
the proposed 6-GiB ceiling requires a fresh 7.5-GiB startup available-RAM floor and a new
reviewed lease. The later [V13 exit](tasks/engine-transport-pilot.md#v13-association-gate-and-bounded-resource-exit--15-november-2026)
passes that one complete 35-descriptor association cohort after reviewed scanner/
inventory-concurrency repairs and RAM cleanup. Peak counted memory is
5,724,635,136 bytes, with zero limit events; final custody and the unchanged
two-second observer guard pass. Independent review accepts the selected file's
mutation gate; other owners require their own bounded admission and the whole
profile stays incomplete. No future timing guarantee or automatic wider lease
follows. Historical native receipts retain their executed helper
identities. The engine analysis build
budget remains six. The phase/Step inner process/time limits and quality
thresholds remain unchanged. The explicitly authorized outer memory ceilings
were 3 GiB for the original trial, 4 GiB for the eight-worker retry and 5 GiB
for the final ten-worker candidate; each receipt retains its actual limit.
Sequential
fixture edits, shared output ownership, native Windows operations, deterministic
resource observations, fuzz campaign ownership and Loom's modeled thread count
keep their existing ordering/bounds. Release codegen units, numerical semantics,
security checks and product-command memory/CPU/wall-time envelopes are unchanged. These are worker
budgets per operation, not CPU affinity, an aggregate machine quota or a promise
of twelve busy cores; admitted dependency graphs may expose less parallel work.
Run one owner per shared build/output directory.

The local CodeQL profile, CLI configuration, extractor and JVM processor hint
also request twelve threads. Reconnect the CodeQL MCP after this change so a new
process receives the updated environment. The local profile retains its
existing RAM estimates and request/CPU limits still apply independently.
See the [Cargo jobs documentation](https://doc.rust-lang.org/cargo/reference/config.html#buildjobs),
[nextest scheduling](https://nexte.st/docs/configuration/threads-required/),
[CodeQL thread option](https://docs.github.com/en/code-security/reference/code-scanning/codeql/codeql-cli-manual/query-run)
and [Go scheduler setting](https://pkg.go.dev/runtime#hdr-Environment_Variables).

Validation on 30 October: the old two-worker nextest configuration failed a
twelve-party test barrier; nextest and libtest both reached it with the new
budget. The integrated portable row passed formatting, compilation, Clippy and
rustdoc, 118 ordinary tests, 51 doctests and 91 optimized test executions.
All 311 selected tooling controls, five workflow-acquisition controls and the
strict-policy fixtures passed. Evidence is retained under
`~/.local/share/nevrotick/cpu12-20261030-axla64fh/`. The Windows-mounted vendor path
stalled before execution; that owned attempt was interrupted, then the same
sixteen admitted archives/source maps were verified from existing cached bytes
into Linux storage for the successful row. The default local storage pointer was
not changed. Native Windows, fresh CodeQL execution and full coverage/mutation/
fuzz campaigns were not rerun; no acceleration measurement is claimed.

That validation also exposed inherited stale time-domain equivalence and fuzz
policy references. Independent review checked the unchanged six exact source/
proof bindings, identical sixteen-package registry records and unchanged
standalone fuzz graph before refreshing their candidate/input references.
`equivalence-rebind.json` in the evidence directory records the carry-forward;
historical campaign outcomes remain historical and were not rewritten.

## Strict development policy

Configured on 29 October 2026 using Context7 (Clippy and cargo-deny), pinned
tool help/schemas and primary upstream documentation. The policies use supported
stable rules. Broad Clippy `restriction`/`nursery` groups are deliberately excluded
because their rules can conflict or remain experimental; selected restrictions
follow the development-hardening guide.

**Four-rule cohort, 3 November 2026:** the workspace and canonical fragment now
deny `let_underscore_drop`, `unused_macro_rules`, `unused_lifetimes` and Clippy
`string_slice`, inherited by all six members. Pinned-tool enforcement passed42
strict and6 pure-API fixture lanes, including a combined healthy control and four
intended rejections. Policy/admission Python controls passed37/38 tests. The
new139-input candidate passed22 portable rows:476 ordinary tests,127 doctests
and368 optimized tests. Packages, features, grants, lockfile, profiles, toolchain
and target flags remain unchanged; only the required root-manifest identity was
refreshed in dependency admission. `panic_in_result_fn` stays deferred. See the
[exact Core checkpoint](tasks/s1.2-regression-readiness.md#s156-four-lint-compiler-cohort--complete)
for before/after controls, identities and retained failures. These are static and
portable observations; Windows execution remains held.

| File | Enforced intent and current scope |
| --- | --- |
| [policy/rust-workspace.toml](policy/rust-workspace.toml) | Compiler warnings, unsafe boundaries, discarded results, unknown/stale lints/cfgs and missing public documentation fail. Clippy `all`/`pedantic` plus selected panic, conversion, unsafe, leak and exception rules fail. `missing_docs_in_private_items` also requires private-item documentation. Permanent local `allow` attributes, multiple unsafe operations per block and discarded `Result::ok()` values fail. Stable rustdoc rules fail. Optimized arithmetic remains checked; `verify-release` adds debug assertions. |
| [rustfmt.toml](rustfmt.toml), [clippy.toml](clippy.toml) | Explicit 2024 formatting and private API checks; no blanket test exemptions for unwrap/expect/panic/debug output. |
| [time-domain](crates/time-domain/clippy.toml), [ntp-exchange](crates/ntp-exchange/clippy.toml), [time-core](crates/time-core/clippy.toml) role policies | Preserve all five common Clippy settings and reject selected ambient clock/configuration, filesystem, socket, process/thread, printing and build-environment APIs. The existing `all = deny` activates these style lints. Root/adapter policy retains its separate scope. |
| [deny.toml](deny.toml) | Retained strict bootstrap policy, including held crypto providers; its GPL-2.0-only/no-build-script baseline remains unchanged. The UI-M0 verifier adds only the reviewed graph's grants to an owned snapshot; direct `cargo deny` against this baseline does not admit the product graph. |
| [.config/nextest.toml](.config/nextest.toml) | Twelve test workers, zero retries, fatal timeouts/leaks, bounded total duration and JUnit accounting including skips. The trusted checker rejects unknown settings because nextest itself only warns. |
| [.cargo/audit.toml](.cargo/audit.toml) | No ignored advisory IDs or severity cutoff; warnings fail. Acquisition is separate from analysis and requires an admitted database/index snapshot. |
| [.cargo/mutants.toml](.cargo/mutants.toml) | Frozen Cargo inputs, bounded timeout multipliers, no copied VCS/target, lint capping disabled. Enumeration/configuration controls and application campaigns have separate evidence; completed per-file results and remaining gates belong to their exact task candidates. |
| [policy/verification-manifest.toml](policy/verification-manifest.toml) | Retains 90% executable-line coverage per security module and 95% mutation per critical file. The current manifest owns the security-module, critical-file and target/feature inventory across the workspace and named standalone fixture owners. An inventory entry is not a qualification result; exact candidate results belong to their task records, and UI-M0 retains its restricted acceptance scope. |

The Rust Cargo fragment is tested in owned temporary workspaces and is now
adopted by the UI-M0 workspace. Keep `[lints] workspace = true` in **every**
first-party member, including any future build-script/proc-macro crates. Pure
domain/protocol/numerical crates additionally use `#![forbid(unsafe_code)]`.
Windows adapters use narrowly scoped, reasoned exceptions with documented safety
contracts. Stale expectations fail. Release `panic = "unwind"` is a qualification
baseline; each component's shipping fault policy still needs its documented
decision and FFI checks.

**Contract adoption, 29 October:** [DEC-18 and section 6](docs/windows-time-architecture.md#6-domain-types-and-state-authority)
now require shared garde validation inside private checked construction, plus
explicit input/output, failure/effect and lifecycle contracts for every function
and module. [The agent enforcement guide](.agents/skills/implementation/implement-rust-contracts/references/contract-enforcement.md)
defines rule ownership, bypass restrictions and required behavioral evidence.
Garde 0.23.0 with defaults disabled and `derive` only is now part of the admitted
UI-M0 graph. Public/private documentation lints enforce presence, not the
correctness of those contracts. The following receipts concern the earlier
independent bootstrap controls, not the UI-M0 application checks.
The private-helper control passed with the old policy, failed under the new rule,
and retained a passing documented neighbor. All 37 strict-policy fixture lanes
and 24 policy tests passed; receipts are under
`~/.local/share/nevrotick/garde-enforcement-evidence/`.

`scripts/check-strict.py` admits hashes before executing tools, validates policy
invariants, freezes fixture configuration bytes and rejects stale results after
concurrent policy changes. `--fixtures` checks healthy cases and intended failures
for formatting, compiler/Clippy/rustdoc rules, unsafe exceptions, arithmetic
profiles and nextest. The unittest command also exercises actual cargo-deny,
audit, nextest and mutation enumeration with local fixtures in the cleared-env,
network-isolated sandbox. Neither command builds application code.

The Rust workflow runs the same 59 strict and pure API fixture lanes after
acquiring its pinned compiler and nextest. The explicit runner invocation
supplies both `--fixture-toolchain-dir` and `--fixture-nextest` with
`--fixtures`. It uses product binary admission, records the runner's system
helper hashes, and runs the environment smoke controls before the fixture
lanes. Its last admission checks that the tools and Cargo context still match.
The ordinary local invocation retains its exact bootstrap helper hashes and
full extension inventory.

### Local GNU linker pin refresh — 28 November 2026

The local Ubuntu Noble security update replaced `x86_64-linux-gnu-ld.bfd`
when Binutils moved from `2.42-4ubuntu2.10` to `2.42-4ubuntu2.11`.
[Ubuntu Security Notice 9214-1](https://ubuntu.com/security/notices/USN-9214-1)
identifies the patched Noble version. The old exact bootstrap pin refused the
replacement. The refreshed pin identifies
the installed executable at the same canonical path. Its bytes match the
member of the exact Binutils package named by Ubuntu’s signed Noble security
index. The unchanged version banner is `GNU ld (GNU Binutils for Ubuntu) 2.42`.

The isolated DEV-01 smoke passed the boundary, format, Clippy, two unit-test,
doctest and Windows-target compile controls. It also observed the deliberate
unsafe rejection and restored positive control. The remaining four bootstrap
helper executable hashes matched their existing pins. In a separate isolated
C fixture, the exact GNU BFD executable linked a valid ELF and refused an
unresolved symbol without emitting an artifact. Product dependency
reports and analysis receipts that include the previous manifest or linker
identity retain their original scope. Rebind current dependent runs before
crediting this host. The Windows-target compile check supplies no native pass.

| Private evidence under `~/.local/share/nevrotick/gnu-ld-refresh.iySMyPNg/` | SHA-256 |
| --- | --- |
| `signed-index-package.json` | `1ec1dc476d3a98d19ed0c2656e3383fd6de0d63fbadeae9310a684f70c9bffb4` |
| `binutils.deb` | `693b6f0278e4627105579535c3ecb6d2594d7b89c25cd2946d499c575a319acb` |
| `archive-linker.sha256` | `d772b69f714871a2b6f41dbe5534e4598dcb2beaaf1ec1cea5902a129bcea562` |
| `prior-pin-environment.json` | `96abf05bcc60721625b97bdab3dcf653ebecc70757b4205dba112222bd263827` |
| `current-pin-environment.json` | `d67692d9774a9509d025e196a884eb788caa5c53ed0c74e1818187d617e4160e` |
| `bfd-link-controls.json` | `07af2c23f304fd6a3e79ecd62f9b8fc8bcbc72189c8357514c84b47e70ab1d49` |

The standalone sanitizer policy was refreshed separately. Its GNU BFD pin
and 15 runtime-library pins match the installed members of exact packages
verified against Ubuntu's signed Noble security index. The configured ASan
hash-only admission passed all 211 pins. Three focused checker controls passed,
and no detector fixtures ran. The private evidence directory
`~/.local/share/nevrotick/sanitizer-runtime-refresh.IzOgWQSb/` contains the
`verified-packages.json` receipt (SHA-256
`5057eb17ff4aefa6aab001e19219dfdd8794cfdc20c4f5d1d0a73a56ebc3993f`)
and the `admission.json` receipt (SHA-256
`45f7655ac043a560949870459f7000502752f7cfa0c8be9ff5aa4db40577764b`).

### Local WSL compiler driver refresh — 13 December 2026

The [13 December admission](tasks/engine-transport-pilot.md#p2-receiving-prerequisites-after-protected-publication--13-december-2026)
checked Ubuntu Noble's `gcc-13-x86-64-linux-gnu` package
`13.3.0-6ubuntu2~24.04.2` against the signed security index and
compared its driver with the installed executable. Only the version
and SHA-256 of the `cc` bootstrap helper changed in the tool manifest.
Its path, the other helpers and the execution limits are unchanged.
Check the separate sanitizer policy before that lane. Existing
sanitizer and historical campaign receipts retain their original pins.

### Local WSL bootstrap helper refresh — 3 December 2026

The owner authorized isolated portable WSL checks with WSL-only scratch; native
Windows work remains in the prepared Sandbox. The first environment admission
refused the changed `prlimit` hash before any fixture ran. The installed
`prlimit` and Python ELFs exactly match members of Ubuntu Noble packages
`util-linux 2.39.3-9ubuntu6.7` and `python3.12-minimal 3.12.3-1ubuntu0.18`.
Their complete package hashes match both retained updates/security indexes;
the indexes match signed InRelease records verified against the existing Ubuntu
archive keyring. Only the two bootstrap helper SHA-256 fields changed. Paths,
version requirements, other tool pins and execution limits remain unchanged.

The subsequent configured `check-environment.py --smoke` passed boundary,
format, Clippy, two unit tests, one doctest, Windows-target compilation, intended
unsafe-code rejection and restored healthy control. This admits the fixed
bootstrap fixture, with per-process resource limits; it is neither an aggregate
cgroup quota nor application/native Windows qualification.

The same existing namespace/process owners then ran 59 selected current journal
receiver and Linux custody controls against a complete read-only source snapshot.
The result includes real file-lock exclusion and bounded Python child retirement;
compiler/analyzer workloads and resource-floor collaborators in those controls
remain substituted. Those controls executed no Rust product or metric campaign.
[The build task](tasks/build-optimization.md#isolated-wsl-readiness-and-journal-checkpoint--3-december-2026)
retains exact candidate, command, result and provenance identities, including
the initial incomplete Rust rows. Its
[final source reconciliation](tasks/build-optimization.md#final-source-checkpoint-reconciliation--3-december-2026)
records completed default/explicit-KE portable and Windows cross checks, the
four-CPU/private-scratch environment, causal repairs and precise evidence reuse.
Native Windows execution, current advisory freshness and metric/release gates
remain separate. Earlier whole-manifest or campaign bindings remain historical
and require their own current admission; this refresh does not repin them.

### UI preview source report

`python3 -B scripts/check-strict.py --preview-contract` checks the private
`PreviewInput` declaration, its direct Garde derive and its field rules. It
reports `allow_unvalidated` and inner overrides of selected outcome-handling
diagnostics in the four UI source files, including overrides nested in
`cfg_attr`. The scanner recognizes the selected diagnostic names, the
groups that contain them and their still-effective deprecated spellings on
Rust 1.100. CR-03 reports token changes to `SourcePreview::parse`, the
selected-slot commit body and the rest of the model surface. CR-01 reports
changed contracts and implementation at ten named seams, including the
checked source-draft baseline, Add and Edit. The report
includes source hashes, the occurrence and its reviewed and observed token
digests. It exits nonzero on open findings, stale expectations or incomplete
selection. The Rust workflow runs this report and its focused Python controls
alongside the existing strict-policy suites before product commands.

Use the report and the actual old/new source diff to review each occurrence.
Fix weakened checks or update the selected baseline with the reviewed contract
change and discriminating controls. For a supported false positive, copy the
rule, occurrence, context, binding and owner from the report. Name the actual
related symbol from the finding's `review_with` entries. Place a CR-01 comment
immediately before the selected declaration's docs or attributes. Place a
CR-03 body comment on the first line after the opening brace of
`SourcePreview::parse` or `PreviewModel::update_selected`.

```text
// preview-contract-expect <rule> <occurrence> <context> <binding> | rationale=<what preserves the guarantee> | owner=<qualified symbol> | consumer=<reviewed related symbol> | evidence=<reviewed source or control> | recheck=<invalidation condition>
```

The report retains the finding and rationale after closure. Declaration,
Garde and inner lint policy findings and model-surface changes require
resolution through the owning code or its reviewed baseline. The
binding covers the selected model and consumer tokens in the relevant chain.
Review unselected callers including `SourceDrafts::fixture` and
`RecoveryPreview::parse` directly when the change affects their guarantees.
Changes to imports, aliases, generated bodies or actual build cfg also
require review when they affect the rationale. The
bounded scanner compares source tokens and docs. Unsupported literal syntax
or missing selections are incomplete. Actual validation, refusal propagation
and commit behavior require Rust controls, including the relevant generated
Slint path.

The regular portable `nevrotick-ui` Nextest lane includes
[`slint_calendar.rs`](crates/nevrotick-ui/tests/slint_calendar.rs). These
integration tests call the patched Slint Core through its generated-code
exports and cover civil-date calculation, inputs and formats.

**Pure-role API enforcement, 31 October 2026:** the three package-local Clippy
policies participate in strict admission and product source snapshots. Clippy
uses the closest configuration rather than merging parent settings; the checker
therefore requires the complete common settings and exact role lists, and rejects
alternate or nested configuration files. Ambient `CLIPPY_CONF_DIR` remains
rejected. `--pure-api-fixtures` selects six dependency-free native Clippy
commands: a healthy workspace, identical capabilities accepted in an adapter,
and intended method/type/macro rejection in each pure role, including aliased
clock/environment/file functions and a clock function-reference bypass control.
`--fixtures` includes these controls alongside
the existing 37 lanes. The focused command admits only the tools it uses.

The observed baseline accepted ambient clocks in all three pure roles; the new
controls reject them. All 43 policy lanes and 107 focused Python tests passed.
Current `time-domain`/`ntp-exchange` library Clippy also passed. At adoption, full
workspace Clippy remained incomplete on the in-progress combination prerequisite's
unused square-root helper and documentation markup. Subsequent kernel work added
the real square-root consumers, corrected the markup and passed the full portable
row, including workspace Clippy: 284 ordinary tests, 56 doctests and 257 optimized
tests. The new numerical owner's per-file qualification remains pending.
Receipts and source scope are recorded in
[the S1.3 task](tasks/s1.3-source-selection-readiness.md#external-proposal-assessment-31-october-2026).
These named bans do not prove complete effect freedom through wrappers,
dependencies or native APIs. Fixture accounting retains its deliberate
`stderr().write_all` observer. No new analyzer or dependency was installed.

**Bounded Python verification typing, 31 October 2026:**
`scripts/check-python-typing.py` checks seven selected helpers: combination and
cohort accounting, chart accounting/contracts, and chart-combination
accounting/contracts, and settled-rate accounting, plus an independent consumer. The checker normalizes
their hyphenated filenames into private read-only input copies and checks
their actual exported functions against maintained Protocol interfaces.
It does not type-check the complete dynamic orchestration script. Runtime log,
JSON, exact-integer, range, identity and completeness checks remain required.

The local checker is Python 3.12.3 with mypy 2.4.1 and a closed six-wheel graph in
`policy/python-typing.json`. The isolated environment is under
`~/.local/share/nevrotick/python-typing-20261031/venv`; no system package or Cargo
dependency was added. The entry point requires an external admission receipt
binding every installed file, selected source byte and policy byte. It rejects
stale bindings, ambient checker configuration, unchecked imports/typing escapes
and writable source aliases; it installs or rewrites nothing.

For a change to a selected helper, run the admitted healthy typing check:

```sh
python3 -B scripts/check-python-typing.py \
  --checker-python /home/david_osipov/.local/share/nevrotick/python-typing-20261031/venv/bin/python \
  --admission /path/to/current-external-admission.json
```

For checker/configuration/interface changes, also select `--fixtures`: one
healthy consumer and nineteen intended static rejections cover wrong fields/value
types, reservation/observation confusion, partial/complete confusion, unhandled
statuses and an incompatible actual implementation. Lifecycle-specific controls
also reject reserved attempts as observations and partial records as complete.
The S158 extension includes chart-combination recipe and callback types,
reservation/outcome separation, incomplete-status handling and actual signature
compatibility for both new helpers. Its configured check passed seven files and
all fifteen negative controls on that earlier candidate. The settled-rate
extension selects eight checked files and adds four controls for the new helper's
field types, reservation/outcome separation, incomplete-status handling and
actual signature. Its current executed result belongs to the existing Core task;
configuration alone does not establish a typing pass.
Use `--json` with a fresh
external result path to retain the receipt. Refresh admission only after reviewing
the changed inputs; source hashes are not a substitute for those checks. A
complete counter transport establishes neither successful assertions nor product
qualification. Current execution evidence belongs to the existing S1.3 task.

`python3 -B scripts/check-strict.py --workspace` checks **manifest adoption only**;
it can now inspect the actual UI-M0 workspace. It does not prove the intended
package/target inventory, feature matrix, native behavior or release readiness.
Extend the reviewed security/critical-file inventory as production owners arrive
and apply the corresponding gates. CLI evidence paths must resolve outside
the checkout; they cannot overwrite checked policy files.

Dependency controls cover local license/ban/build-script graphs and synthetic
source metadata. The audit control detects a synthetic vulnerable package in a
local committed database and accepts its patched neighbor. These controls do
not establish real registry/Git acquisition, yank checks or freshness. A successful
scan and `stale = false` are insufficient freshness evidence: require a verified
RustSec/index refresh receipt no older than 24 hours. Keep network refresh separate
from frozen, credential-free analysis. `cargo-audit` shares RustSec data with
`cargo-deny`; it is complementary evidence, not an independent advisory source.

For applicable coverage/mutation work, use the recorded package/feature/target
rows and native host where required. Coverage has no native configuration
file: the selected invocation must pass `--frozen --failure-mode any --json
--output-path <external-report> --fail-under-file-lines 90` to `cargo llvm-cov`.
Reconcile its files and executable-line denominators with the reviewed security
modules; the CLI file threshold alone does not implement module accounting.
Mutation campaigns also require explicit `--baseline run`, `--jobs`, `--timeout`
and `--build-timeout` budgets and complete per-file outcome accounting. Strict-lint
build failures are unviable mutants, not caught behavioral mutations. Missing
reports, empty selections, tool failures and incomplete feature rows remain
incomplete. These coverage/mutation application gates cannot be qualified yet.

## Repository security automation

GitHub default setup, the [custom Rust checks](tools/codeql-correctness/README.md)
and the four deferred CodeQL jobs have separate evidence. On 11 December,
the [GitHub-managed run](https://github.com/DavidOsipov/NevroTick/actions/runs/48823559403)
used security-extended. The [correctness workflow](.github/workflows/rust-correctness.yml)
uses a pinned Rust-only bundle with a source projection and paired controls.
It reports through Actions without changing GitHub code scanning settings.

[The security workflow](.github/workflows/security.yml) enforces workflow analysis
and redacted secret scanning. Its four prepared CodeQL jobs stay deferred and
do not download, extract or analyze anything. The workflow runs on pull
requests, merge-queue candidates, main pushes, a daily schedule and manual
dispatch. Each analysis uses an ephemeral GitHub-hosted runner, read-only
repository access and checkout without persisted credentials. No job receives
signing/deployment credentials, OIDC, a self-hosted runner, a release cache or
code-scanning write permission. The always-running final gate requires inventory,
workflow-policy and secret-scan success for this candidate. It independently
requires the explicit CodeQL deferral marker and skipped, output-free CodeQL
jobs; deferral is never reported as successful SAST.

| Tool / configuration | Strict behavior |
| --- | --- |
| [CodeQL configuration](.github/codeql-config.yml) and [pins](.github/security/tool-pins.json) | Prepared, deferred lanes for Actions, Python, JavaScript and Rust. Retained settings pin the bundle/actions and select `security-extended` plus `security-and-quality` without query exclusions. Source presence does not override deferral. Re-enabling requires a reviewed workflow and independent gate-policy change. |
| [Rust preparation](.github/security/prepare_rust.py) and [admission](.github/security/check_rust_policy.py) | The new product workflow uses the private pinned-toolchain preparation; the four deferred jobs remain inactive. The separate Rust correctness workflow reuses these preparation and admission scripts. Product admission and isolated execution use `scripts/verify.py`. Rust extraction can execute build scripts/proc macros even with `build-mode: none`; retained CodeQL preparation is not an ordinary local setup command. |
| [SARIF gate](.github/security/check_sarif.py) | Retained report-policy controls reject all findings, including suppressed/baseline findings, plus missing/malformed/oversized reports, failed invocations and empty source/line evidence. Its helper tests do not supply a CodeQL execution or application SAST result. |
| [Workflow checker](.github/security/check_workflows.py) and [pins](.github/security/workflow-tool-pins.json) | actionlint 1.7.12, ShellCheck 0.11.0 with optional checks, and zizmor 1.30.1 in pedantic offline mode. All reported severities fail; ignores and user configuration are disabled. Acquisition verifies archive and executable SHA-256 and copies only a bounded regular archive member. |
| [Gitleaks checker](.github/security/check_secrets.py) and [configuration](.gitleaks.toml) | Pinned executable, redaction, default detection rules, full retained-history and working-tree scans. No finding baseline or inline suppression bypass. Independently reviewed exceptions constrain the generic rule to exact paths and complete public ASVS/UI/OpenPGP prose, source-identity assignments and one public wire-test constant. The historical watchdog builder exception requires the complete actor source tuple at that path with the exact SHA-256 recomputed from Git blob `5f8dbd85`. The retained service-recovery assignment accepts only five literal identities; two complete Git preimages are recomputed, three retain historical manifest provenance. Controls require real tokens on the same or adjacent lines to remain blocking, reject unrelated paths/keys and unknown source identities. The Engine evidence exception requires five complete public source-hash assignments in three exact snapshot JSON paths, recomputed from Git candidate `64339813`; its fifteen path/assignment controls preserve those same refusals. |

Run the local configuration/control checks with:

```sh
python3 -X dev -Werror -B -m unittest discover -s .github/security -v
python3 -B .github/security/check_workflows.py
```

The workflow checker downloads verified binaries into owned temporary storage;
it does not install shared tools. For offline rechecks use `--tools-dir` with
the already acquired binaries; every reused executable is hashed again. Its
actual healthy and violation controls exercise workflow syntax, ShellCheck and
template injection before checking repository workflows. Secret-scan acquisition
and its exact invocation live in the workflow; the checker accepts only the
pinned executable digest and challenges synthetic-secret detection first.

The new [Rust workflow](.github/workflows/rust.yml) uses the same shared verifier:
it provisions bubblewrap and loads Ubuntu's packaged `bwrap-userns-restrict`
AppArmor profile on its temporary Linux runner, then exercises namespace setup
before acquisition. This preserves the runner's global AppArmor restrictions and
the verifier's isolated network and dropped capabilities. It acquires pinned tools
and reviewed vendor bytes, refreshes public advisory/index
metadata separately, checks both frozen dependency target rows, then runs the
portable product row. Windows linking and native UI observations remain separate.
The [hosted Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/40861569865)
and [security run](https://github.com/DavidOsipov/NevroTick/actions/runs/40861569914)
passed for signed commit `905c0e296f7e93fa3031f1e15e23752ea67d86e4` on 29 October.
Only after that observation was the actual Rust check added to main's ruleset.

GitHub ruleset reads on 29 October confirmed the alignment with CodeQL deferral.
[Main protection (26069359)](https://github.com/DavidOsipov/NevroTick/rules/26069359)
still protects all branches against deletion and force pushes and requires linear
history and signed commits; its deferred CodeQL requirement was removed.
[Main required checks (26110199)](https://github.com/DavidOsipov/NevroTick/rules/26110199)
requires `Security gate` and `UI-M0 portable model` on `refs/heads/main`, both bound
to GitHub Actions integration 15368 with strict status checks. Creation is exempt,
and both rulesets retain the same existing bypass actors. The update was read back
and verified. These settings do not prevent an authorized bypass; the direct
publication used the existing owner bypass while each new commit awaited checks.

Local analyzer/control results do not establish application CodeQL extraction,
complete Rust/Windows cfg coverage or hosted secret push protection.
Offline zizmor skips online metadata audits, and actionlint's
optional Python helper is disabled; the deferred jobs supply no Python analysis. A native
PowerShell-specific analyzer and native Windows/package mitigation observations
remain pending. Do not treat configuration alone as those qualifications.

## Local CodeQL development MCP

The [CodeQL development MCP server](https://github.com/advanced-security/codeql-development-mcp-server/tree/b0fae2809de0a5ff4fb984677354b7015b6ad57f)
**2.27.3**, CodeQL CLI **2.27.3**, Rust library **0.2.24** and Node **24.21.0**
are installed separately from the product. [The local policy](policy/codeql-mcp.json)
pins their identities and complete payload inventories. The downloaded CLI/server
retain their GitHub CodeQL Terms and notices. The Rust pack includes its exact
transitive libraries; runtime pack downloads are disabled. The local installation
does not enable hosted CodeQL or change its CI deferral.

[Project Codex configuration](.codex/config.toml) registers `codeql_dev` through
[the guarded launcher](scripts/codeql-mcp.py). Restart Codex to load it into a new
session, then inspect the exposed tool schemas. No global Codex configuration,
shared PATH or default Rust toolchain is changed. The host installation/work
paths live in `~/.local/share/nevrotick/codeql-installation.json`. Inside the
server, the private Linux work directory is `/work`; use `/work/queries` for
queries, `/work/results` for outputs and `/work/packs/rust-tools` as the explicit
builtin query-pack path. Large immutable payloads live on the recorded Windows
volume; their permissions are not a POSIX privacy boundary. Full file inventories
are checked before each launch, and payloads, compiler, checkout, configuration
and query libraries are mounted read-only inside the namespace.

The stdio-only server has no network access or host home/credentials. Its
[protocol supervisor](scripts/codeql-mcp-supervisor.py) independently enforces
20 allowed query, result, source and LSP operations. Database extraction uses the
separate launcher command below; MCP database creation, pack installation, custom
execution scripts, annotation/audit mutation and baseline acceptance are excluded.
All `additionalArgs` overrides and `learn: true` are refused. Compilation warnings
fail. Output paths must be under `/work/results`; startup admission rejects
existing output symlink/hardlink aliases. CLI positional inputs cannot smuggle
options, and per-call resource settings cannot exceed the admitted profile.
Environment flags alone are insufficient: upstream currently registers annotation
tools even with `ENABLE_ANNOTATION_TOOLS=false`; the allowlist supplies enforcement.

Protocol input is limited before upstream schema validation: 1 MiB/frame,
32 nesting levels, 256 entries/collection and 4096 nodes/request. Per connection,
output is bounded to 64 MiB protocol plus 1 MiB stderr. Each request has a
300-second wall deadline; startup allows 600 seconds. Timeout/disconnect kills
the private PID namespace. Per-process limits include 1800 CPU seconds, 8 GiB
address space, 256 MiB/file, 4096 file descriptors and 128 tasks. Twelve threads
and a 4096 MB RAM estimate are requested; CodeQL selects its own JVM heap settings
within that profile. These are **not an aggregate RAM
quota**. Exhausted budgets require investigation/reconnection, not removal of
limits or a passing-result claim. Query/test inputs remain writable where the
upstream tools place compilation and test artifacts. Startup alias inspection
does not freeze them against native code executed later: retain authored input/
expectation hashes outside the runtime workspace and compare before/after each
analysis. A changed query, fixture or baseline invalidates its evidence.

Cargo compilation inside the CodeQL sandbox uses **one job**, separately from
the twelve CodeQL analyzer threads. The 6 November 2026 extraction of the
227-source product projection stalled after Rust compilers failed to create
threads with `EAGAIN` (`Resource temporarily unavailable`); the extractor and
Cargo then remained idle with failed compiler children. Serializing inner Cargo
compilation reduces contention under the existing 128-task limit. It preserves
the 300-second request deadline, 600-second extraction
deadline, 8 GiB address-space limit and offline execution. Launcher unit controls
qualify command construction; the failed attempt and this correction establish
no successful product extraction, data-flow result or native qualification.
The subsequent one-job attempt completed extraction, then TRAP import failed
with CodeQL's explicit out-of-memory diagnostic and exit 99 under the prior
1024 MB estimate. The finite 4096 MB profile addresses that observed import gap;
the [existing UI handoff](tasks/slint-gui-handoff.md#codeql-observations-and-limits)
owns failed-attempt context and the subsequent execution receipt. With 4096 MB,
resumed import passed its memory phase, then relation merging failed with
`FileSystemException: Too many open files` under the prior 256-descriptor limit.
CodeQL now selects a finite 4096-descriptor budget; other runtime callers retain
256 unless explicitly selecting that reviewed value. Its finite CPU budget is
1800 seconds to accommodate the bounded twelve-thread workspace analysis;
request and extraction/finalization wall deadlines remain 300 and 600 seconds.
Pins, allowed tools, isolation, RAM, address-space and task limits remain intact.

The [cloud audit handoff](tasks/codeql-cloud-handoff.md) records the completed
local extraction/inventory/endpoint checks, the disk-exhausted flow attempt and
portable query bundle. Local analysis is stopped at the owner's request;
resource-profile qualification is separate from product data-flow results.

The later [15 November cloud checkpoint](tasks/codeql-cloud-handoff.md#cloud-refresh-and-completed-scan--15-november-2026)
completed four configurations and scoped global-flow queries on `bb90f0c`, using
the separately authorized CLI 2.27.4 / Rust library 0.2.25 profile. Those results
retain their exact source/model scope; they do not requalify the local 2.27.3 /
0.2.24 profile, erase its earlier failures or qualify a changed candidate.

The registry precheck returned [grade F and unverified identity](https://policylayer.com/tools/codeql-development)
(last scan 24 October), recommending restrictions on `audit_clear_repo` and
`annotation_delete`; both are excluded. Independent dependency inspection found
bundled Zod **3.25.76** affected by the high-severity
[GHSA-mrhx-c7xc-m3w5](https://github.com/advisories/GHSA-mrhx-c7xc-m3w5) resource
exhaustion advisory. It remains **unfixed upstream in this installed bundle**.
Bounded input and isolated execution reduce exposure; they do not make the
installation vulnerability-free. Reassess the pinned bundle when upstream ships
a compatible fix; do not silently replace its Zod major version.

```sh
python3 -B scripts/codeql-mcp.py --check
# Only after a real Cargo manifest/lockfile and its inputs have been admitted:
python3 -B scripts/codeql-mcp.py --create-database /absolute/source --name reviewed-slice
# Resume only a retained unfinished database for that same admitted source:
python3 -B scripts/codeql-mcp.py --finalize-database /absolute/source --name reviewed-slice
```

Extraction accepts this checkout or owned external fixtures, creates a new
database, and seals source inputs. Rust extraction can run build scripts and
proc macros even with `--build-mode=none`. Missing offline dependencies or
unsupported target/features remain incomplete. UI-M0 now has a real workspace;
the historical fixture receipt below does not qualify its CodeQL extraction or
queries. Do not create extra workspaces for a tool check. Use
[the data-flow skill](.agents/skills/testing/qa-data-flow-analysis/SKILL.md) and
[its query/evidence reference](.agents/skills/testing/references/codeql-data-flow.md)
for explicit source/sink models, positive/negative controls, database freshness
and native/FFI coverage limits.

Finalization accepts an existing owned, canonical database with no symlinks,
hardlinks or special files. Its bounded generated metadata must identify the
same source prefix, unfinished Rust/none extraction, CLI 2.27.3 and admitted
extractor paths. The source is sealed and checked before/after the 600-second
command; extraction is not repeated. Retain the original source identity and
one owner for the writable database. Successful import alone qualifies no query.

Qualification on 29 October used an owned std-only Rust fixture outside this
checkout: five expected functions were extracted; the interprocedural taint
query found one expected unsafe path through `relay` and excluded the constant
clean control. Actual MCP initialization, the exact 20-tool inventory, query
compilation/execution and BQRS decoding passed. The decoded results matched the
independent CLI run; SARIF contained the expected expanded call path. Five
forbidden-call controls passed, and query/fixture hashes remained unchanged.
The private receipts are `~/.local/share/nevrotick/codeql-install-evidence/`
(`mcp-qualification.json`, transcript and helper checks), with CLI extraction
receipts under the recorded work directory's `evidence/`. Forty launcher/
supervisor tests, 25 skill-checker tests and the 57-skill pack check passed.
The extractor's toolchain-detection warning remains recorded; these controls
qualify the local fixture workflow, not product coverage or native Windows.
The server's advertised `query_compile.database` parameter is incompatible with
this CLI: compile with `query` only and provide the database to execution.

The 29 October Rust refresh checked official stable tool releases and the planned
crate candidates in architecture sections 18.5–18.8. Installed Rust 1.99.1 and the
existing Cargo analysis-tool pins remain current; the selected runtime versions
also remain current. The [architecture dependency refresh](docs/windows-time-architecture.md#186-runtime-dependency-register)
updates held AWS-LC/Schannel references and preserves their provider/license/API
gates. That maintenance pass preceded the first application lockfile; the later
UI-M0 graph was admitted separately and does not lift the held provider decisions.

## Additional Rust analysis tools

[The analysis policy](policy/analysis-tools.json) and the private installation
record `~/.local/share/nevrotick/analysis-installation.json` identify the separate
analysis payloads. Use [the guarded checker](scripts/check-analysis.py), which
admits their bytes before execution; do not substitute floating nightly installs
or change the global PATH/default toolchain.

[OD-10](docs/nevrotick-owner-decisions.md#14-od-10--mandatory-mathematical-proofs)
requires actual-source mathematical proofs under
[architecture §20.1.1](docs/windows-time-architecture.md#2011-mandatory-mathematical-proofs--5-november-2026).
Follow the [proof workflow](.agents/skills/testing/references/formal-verification.md);
the [rounding/era driver](tools/formal/README.md) is the first bounded campaign,
not a workspace-wide proof gate. Tool admission or its bootstrap controls alone
cannot close the per-algorithm obligations. Missing proofs remain open in the
existing source-owner task before dependent acceptance.

**Verus candidate, 5 November 2026:** the
[bounded Core addition pilot](tasks/s1.3-source-selection-readiness.md#verus-addition-pilot--5-november-2026)
was justified after Kani's recorded zero-check timeout. The private official
release `0.2026.11.02.8bf68ee` was acquired and admitted for bounded readiness
using existing Rust 1.99.1 and bundled Z3 4.16.0. **Candidate DEFER:** its final
compatibility command rejected the required `u64::checked_shl` call before SMT.
Exactly three preparation commands ran; no product proof ran or adoption followed.
The source guards and controls are in `tools/formal/verus_pilot*.py`; payload,
licences and raw receipts remain in the private directory named by the Core task.
The redundant archive was deleted. No global rustup/PATH/SDK or analysis-policy
change occurred. The frozen command used an offline namespace, read-only SDK,
one verifier thread, a real SMT timeout and `--no-cheating`. Do not restart the
exhausted trial or add an assumed specification/runtime rewrite. Reconsider only
after supported actual APIs and a separate finite checkpoint. Existing Kani
entrypoints and scoped evidence remain in force.

The separate [6 November Kani contract-mode pilot](tasks/s1.3-source-selection-readiness.md#addition-contract-mode-terminal-assessment--6-november-2026)
also ended **DEFER** at its first primitive checker: bundled CBMC aborted on a
closure-symbol type inconsistency, with zero checks, product proof commands or
callee certificates. The dedicated source consumer is unadopted; ordinary Kani
flags and the SDK are unchanged. Keep this candidate terminal and do not retry or
patch the tool under its closed card. Full-domain addition remains open.

**Latest Core proof checkpoint, 6 November 2026:** [actual lifecycle source-counter qualification](tasks/s1.3-source-selection-readiness.md#lifecycle-source-counter-terminal-qualification--6-november-2026) passed five full raw2^80/three-defect/restored jobs,145 properties and291 Python checks. The fixed `verify_lifecycle_source_fields.py` attempt is closed; preserve its root without rerunning. Four immutable captured-wrapper-selected records retain each cohort's original root/clock/jobs/reserve. Current/frozen32 inputs and nine actual Python modules bind the actual constants/predicate/From/min theorem. Role-specific cleanup removed five targets and retained about4.35MiB including directories. Earlier ordinal/rational/append-depth evidence remains preserved. Later [constructor source preparation](tasks/s1.3-source-selection-readiness.md#source-state-constructor-source-checkpoint--6-november-2026) adds only a source-only projector/harness/tests: six genuine Garde-backed Cargo projects,14 authenticated vendor packages,51 source checks and independent review. It adds no fifth role or compiler/proof command; source-specific admission/target/allocator/drop/unwinding/constructor proof remain open. Transactional lifecycle, caller prefix/depth/topology/whole-selection, fraction models/bridge/import/addition and Core/P1 remain open. No SDK, profile or Windows hold changed.

**Independent RequestTiming proof:** [five ordinary Kani jobs](tasks/s1.1-exchange-association.md#request-timing-terminal-qualification--6-november-2026) passed full raw-pair admission, three semantic defects and restored health. Its158-check/34-input/nine-executed-Python frozen candidate remains intact; later shared runner/registry/test changes have separate291-check compatibility evidence, not a native rerun. The fixed `verify_request_timing.py` attempt is closed. All four dedicated cohorts use captured current Python with frozen data; other generic defaults/receipts gain no retroactive guarantee. The retained timing root is about4.25MiB. Ordinary Kani0.68/Cadical/kani-proof flags/two tool roots remain; no toolchain modification or certificate import.

| Tool | Installed pin | Qualification and intended use |
| --- | --- | --- |
| cargo-fuzz / libfuzzer-sys | 0.13.2 / 0.4.13 | One-off GNU-target ASan controls observed: 256 healthy runs and the intended signed-byte defect. Product targets still need accepted seeds, independent invariants and target/sanitizer qualification. |
| Miri | nightly-2026-10-28 | One-off controls observed across four seeds each: healthy execution and use-after-free rejection. Product core tests remain unqualified; this is not Win32/FFI execution. |
| Loom | 0.7.2 | Isolated library payload, not a Cargo executable. One-off healthy atomic-update control and lost-update counterexample observed. Product models still need instrumented primitives and bounded state space. |
| Kani | 0.68.0 | Source-bound rounding/valid-window era and named domain/helper proofs have scoped qualified checkpoints in the [current task](tasks/s1.1-time-domain.md). Public Garde-constructor proofs and remaining leap/Core obligations are open; tool controls alone establish no product proof. |
| Lockbud | a1b5303cdbb1d4d0ad886359cc71418570e7c5fd | One-off healthy/DoubleLock controls observed using experimental nightly-2026-02-07 / Rust 1.95. This older analysis compiler does not change the [selected shipping toolchain](rust-toolchain.toml); admit each real source/feature row before relying on diagnostics. |
| cargo-vet | 0.10.3 | One-off controls observed: std-only healthy exit 0; unreviewed Loom graph exit 255 with missing reviews and no audits/exemptions. Application audit-policy acceptance and real dependency reviews remain pending. |

The reusable guarded checker also exercised the healthy and defect controls:
an all-tool replay completed the first five lanes, then a separate cargo-vet
replay passed after correcting its store-lock setup. Their private receipts
retain the earlier setup failure as well as the successful observations. These
bounded controls do not establish application qualification.

Run only the selected tool's hash admission or bounded controls:

```sh
python3 -B scripts/check-analysis.py --tool miri
python3 -B scripts/check-analysis.py --tool fuzz --fixtures
python3 -B scripts/check-analysis.py --tool loom --fixtures
python3 -B scripts/check-analysis.py --tool kani --fixtures
python3 -B scripts/check-analysis.py --tool lockbud --fixtures
python3 -B scripts/check-analysis.py --tool vet --fixtures
```

`--tool all` selects all six installed analysis lanes. Without `--fixtures` the
checker performs hash admission only, with no version/smoke command execution.
Fixture success
qualifies only that declared control; no product Cargo workspace is created.
Select relevant tools when their guarantee changes rather than running every
analyzer for every edit. Prototype dependencies remain outside this task.

The fuzz build profile explicitly selects `--target x86_64-unknown-linux-gnu`.
The admitted prebuilt cargo-fuzz executable is built for musl and otherwise
defaults to its musl target; do not infer the intended sanitizer target from the
host or executable name. The Miri lane uses its exact admitted prebuilt sysroot.

Large payloads and complete per-file inventories under the installation's
`evidence/` directory live on an explicitly recorded `/mnt/c/...` volume because
WSL root storage is constrained. Repository analysis policy pins the inventory
SHA-256 values; the checker verifies those inventories and payload identities.
Drvfs mode `0777` does not establish filesystem privacy. Only the private
installation pointer and execution receipts reside on Linux with `0600`
permissions; actual analysis work uses owned Linux directories with `0700`
permissions. Admitted source and dependency inputs are mounted read-only with
the public OS paths.
[The runtime](scripts/analysis-runtime.py) uses a cleared environment, separate
network/PID namespaces, no credentials, private work/temp paths and bounded
wall/CPU/process/file/output limits; it has no host-execution fallback. Ordinary
analysis has a virtual-address-space cap. ASan/libFuzzer mode deliberately omits
that cap for ASan's large virtual reservation, retaining fixed finite runs,
length, timeout, RSS and allocation flags. These are not a hard aggregate RAM or
cgroup quota. Per-file limits also do not establish a total disk quota.

Cargo-vet uses the selected frozen graph with `--locked --frozen
--no-all-features --no-minimize-exemptions --no-registry-suggestions`. Missing
audits remain blocking; procurement or a real review is a separate trust
decision. Never add fake audits/imports/exemptions or widen features to silence
the tool. Even a locked check opens and rewrites its store, so the fixture lane
uses a fresh writable store copy for each case and rejects changes to its full
file inventory or bytes. For real graphs, work in an owned isolated copy and
check the store before and after execution. Before adopting any application
lane, its owner must qualify the real
harness, source/lockfile, target/features, reachable healthy/defect controls and
reported limitations; native Windows and complete-package evidence remain
separate obligations.

### Google Anneal (experimental)

[Anneal](https://github.com/google/anneal) is an alpha Rust verifier that checks
developer-written Lean 4 proofs against compiler-generated MIR and a stated
specification. The [optional post-V1 trial](ROADMAP.md#9-google-anneal-experiment-after-v1)
is a proposal only. Anneal is outside the required toolchain and CI checks.

The [Verus pilot](tasks/s1.3-source-selection-readiness.md#verus-terminal-compatibility-result--5-november-2026)
stopped at `u64::checked_shl`. Anneal's [experimental Profile v2](https://github.com/google/anneal/blob/b9511142006cef4de50512abab9799cb631d9991/docs/alpha.md#experimental-mir-profile-v2-borrowed-slices-and-raw-pointers)
lists that operation. Compatibility with the actual `time-core` code and
its dependencies remains unverified. Review the scope and assumptions in any
verification receipt. Results for `x86_64-unknown-linux-gnu` cannot qualify
the Windows build.

### Machine-local generated-testing environments — 16 November 2026

The local discovery record is
`~/.local/share/nevrotick/continuation-20261116-tools-v1/tool-readiness-pointer.json`;
its sibling README and two hash-bound readiness records retain installation and
control evidence. The isolated Python 3.12.3 environment has Hypothesis 6.170.15
and sortedcontainers 2.4.0, without pytest or CLI extras. A separate, nonshipped
Rust 1.100.0 control package has Proptest 1.12.0, proptest-state-machine 0.9.0 and
the age-eligible Shuttle 0.9.9 cohort. Its copied executable is
`rust-frameworks/work/bin/framework-controls`; derived compilation output was
deleted after actual copied-binary controls passed. Source, vendor, lock and
receipts remain external.

Use these tools through the existing credentialless, offline namespace pattern
with private output, read-only admitted inputs, finite resources and a fresh
task-owned selection. Retained installation scripts have expired budgets and
are not general launchers. Python evidence includes actual-reader synthetic
fixture controls; Rust evidence covers framework mechanics, faults and replays.
Neither establishes product graph adoption, complete concurrency/weak-memory
coverage, native Windows, formal or release qualification.

The standalone Rust controls are new Apache-2.0 code. Proptest offers MIT OR
Apache-2.0; selected Shuttle is Apache-2.0-only. Core/Engine remains GPL-2.0-only:
linked adoption needs its own graph and licence/composition admission. Hypothesis
is MPL-2.0 and sortedcontainers Apache-2.0; retain their notices and the existing
per-task framework-selection guidance.

On this workstation the user systemd manager's default PATH omits Cargo's bin
directory. Owned metric units explicitly select
`PATH=/home/david_osipov/.cargo/bin:/usr/bin:/bin`; the normal manifest/hash and
isolated version admission still apply. The metric preparation's recorded PATH
probes show the original lookup failure and both pinned extensions resolving
after this launch-only change. No global shell or tool policy was changed.

## Standalone sanitizer detector controls

The separate [sanitizer checker](tools/sanitizers/check.py) and
[payload policy](tools/sanitizers/policy.json) configure bounded GNU/Linux
detector controls. The four Rust profiles use an isolated
[`nightly-2026-10-30` bundle](https://static.rust-lang.org/dist/2026-10-30/channel-rust-nightly.toml),
the newest published nightly checked on 31 October, with LLVM **23.1.4**.
Native C++ UBSan uses Clang **22.1.8**. Rust linking follows an explicit
GCC13/BFD route. The private, mode-0600 pointer is
`~/.local/share/nevrotick/sanitizer-installation.json`.

The five selections are `asan`, `lsan`, `tsan`, `msan` and native C++ `ubsan`.
They are separate from `check-analysis.py`'s six existing analysis selections;
Miri continues to use that existing checker and sysroot.

```sh
python3 -B tools/sanitizers/check.py --tool asan
python3 -B tools/sanitizers/check.py --tool all --fixtures --output-dir /new/private/Linux/output
python3 -B tools/sanitizers/test_check.py -v
```

The first command admits hashes only. Fixture execution requires a new external
Linux directory and emits `verification.json`, retaining native commands, options,
outputs, artifact hashes and setup/detector failures. Select the useful tool;
`all` is not a required per-change campaign. No arbitrary flags, source programs,
inherited environment or unsandboxed fallback are accepted.

Rust ASan/LSan use standalone `no_std` fixtures. TSan/MSan additionally use
matching instrumented `core` and `compiler_builtins`, rebuilt separately from the
pinned Rust sources with Cargo `-Zbuild-std=core,compiler_builtins` and its complete
vendored dependency set. Their split `.rlib`/`.rmeta` files and corresponding
runtime archives are pinned in separate sysroots. These controls qualify neither
an instrumented Rust `std` nor an application/native-dependency graph. C++ UBSan
uses its own Clang runtime; no mixed Rust/C++ runtime compatibility is inferred.

The checker retains offline namespaces, read-only payloads/fixtures, fresh owned
outputs, bounded capture and owned-process cleanup. Only the fixed detector
executables receive the standalone shadow-address-space exception; CPU, wall,
process, file and output limits remain. This is separate from the existing
libFuzzer resource profile. Qualified detector evidence requires the actual
expected diagnosis and source site plus a successful healthy neighbor; a panic
or generic crash is insufficient.

The compiler refresh advances Rust to commit
`92b5b8c87c61b20adc9001b41baf587634a74734`. Both the previous October 28 and
current October 30 bundles use LLVM/compiler-rt revision
[`f738f3b0ed65c01edcb44a504a77edc12a82c319`](https://github.com/rust-lang/llvm-project/blob/f738f3b0ed65c01edcb44a504a77edc12a82c319/cmake/Modules/LLVMVersion.cmake).
All four ASan/LSan/TSan/MSan runtime archives are byte-identical across the
refresh; this supplies no newer sanitizer runtime fixes. The TSan/MSan
instrumented libraries were rebuilt with the new compiler and its sources.

Verified distribution archives, source/vendor checks, offline build receipts,
runtime comparisons and activation evidence are retained under
`~/.local/share/nevrotick/sanitizer-update-20261031-4g1800_z/`.
The isolated compiler and separate `sysroots/` are installed under
`/mnt/c/Users/perso/AppData/Local/NevroTick/sanitizer-update-20261031-4g1800_z/`.
The previous `sanitizer-setup-20261031-2cgkw00x/` retains its initial controls,
linker/ABI setup failures and old sysroots for rollback.
The shipping compiler/profile, product graph and original analysis installation
retain their independent admission. Windows AppVerifier/PageHeap and future
Android HWASan need their own native evidence; GNU controls cannot supply it.

**Refresh qualification, 31 October 2026:** `controls-v1/verification.json` in
the update evidence directory records all
five healthy controls returning 0 and all five seeded faults returning 86 with
the required detector diagnosis and fixture source site. Ten compilations
succeeded; all 203 payload records and runner/source bytes passed final custody.
The inventory includes the compiler's resolved native dependencies and ELF loader.
The checker has 13 passing Python controls for admission, classification and
supervision. No ABI-mismatch bypass was used. A byte-identical external checker
and fixture copy qualified the candidate before activation; actual repository
admission then passed. The policy and private pointer switch sequentially;
the mixed new-policy/old-pointer control rejected admission. Original copies
remain available for rollback. Existing Miri/fuzz campaigns keep their separately
pinned compiler and evidence chain.

**Rust 1.100.0 instrumented standard-library targets — 28 November 2026.**
The [OD-22 checkpoint](docs/nevrotick-owner-decisions.md#26-od-22--sanitizer-qualification-cadence)
uses the repository's [sanitizer qualification skill](.agents/skills/testing/qa-sanitizer-qualification/SKILL.md).
The local tool preparation installed `x86_64-unknown-linux-gnuasan`,
`x86_64-unknown-linux-gnumsan` and `x86_64-unknown-linux-gnutsan` in a separate
Rustup store on C:. Its path is recorded in `install-path` under
`~/.local/share/nevrotick/sanitizer-targets-1.100.0.5fy2sv/`. The downloaded
channel manifest matched the existing Rust 1.100.0 manifest. Readback hashed
54 installed files per target including `std` and the selected runtime.
The installed compiler matched the existing compiler digest, and its isolated
metadata-only `std` control compiled on each target. The configured five-family
detector bundle separately passed hash-only admission with 211 pinned files.

`target-payloads.json` has SHA-256
`2f43f40e3c6ff2bd58fabaf41671932161365a5f535ee738d8e0e94bd829a088`.
`smoke-metadata.sha256` has SHA-256
`e146e78cee22954d3085f52b6b9083239f696f17211b207e400b2ee133e954dd`.
`configured-detectors.json` has SHA-256
`8c9c90e20e49a58b8d30dd0f44be6a1f9dc2c664ffff01bebdd767c3c62ad3cf`.
These results establish installed inputs and compiler readability. Detector
operation on these targets, instrumented product graphs and Windows execution
retain their applicable qualification owners. The production toolchain and
the configured standalone detector pointer retain their existing selections.

## Release SBOM tooling

`cargo-cyclonedx` **0.5.9** is installed in the ordinary user's Cargo bin directory
in Linux/WSL. Its separate `release_tools` entry in
[the tool manifest](policy/tool-manifest.json) pins the official prebuilt archive,
executable SHA-256, version command and Apache-2.0 tool license. The retained tool
license grants no new runtime dependency permission. Existing compiler/analyzer
binaries are unchanged; ordinary lint checks do not require the release tool.

Reinstall only this tool, without changing the toolchain or other analyzers:

```sh
python3 -B scripts/setup-unix.py --sbom-only --json /tmp/nevrotick-sbom-install.json
```

[The SBOM policy](policy/sbom.toml) selects CycloneDX **1.5 JSON**, the supported
Windows x64 target, all transitive dependencies, retained build dependencies and
strict license-expression parsing. [The generator wrapper](scripts/generate-sbom.py)
uses the actual build's feature selection. It runs frozen Cargo metadata and the
generator in an offline, credential-free, resource-bounded sandbox, with an
immutable lockfile and a private source snapshot. Its Cargo cache or explicitly
admitted vendor mounts are read-only and exclude credentials. The vendor route
admits only reviewed legacy Cargo slash-form license declarations as named
licenses; it does not convert them to validated SPDX expressions. Reports and
input/output hash receipts go to a **new external directory**, leaving user
manifests, lockfiles and source intact.

For an admitted build/feature row and the generator's required offline cache:

```sh
python3 -B scripts/generate-sbom.py --output-dir /tmp/nevrotick-rust-sbom
```

Pass `--no-default-features` and repeat `--features <actual-feature>` when those
match the build being inventoried. An owned, reviewed offline vendor tree can be
selected with `--vendor-dir <absolute-canonical-path>`. No universal all-features
selection is used. The wrapper admits each original producer report against
frozen Cargo metadata, then derives selected packages and direct dependencies
from a bounded combined `cargo tree`. A second tree under the same target and
features uses `--edges normal,no-proc-macro` to identify runtime reachability
before host and target occurrences of a package are merged. Selected reports
contain exactly the selected package identities and direct edges from the
original report. A dependency reachable through a normal runtime path has
CycloneDX `scope: required`; a selected build-only or proc-macro subtree has
`scope: excluded`. Both tree outputs and their hashes are retained. Original
producer bytes and warnings remain separately identified as diagnostic
provenance. The original report's broader scope is not copied into the selected
report.
These graph and reference checks are not full CycloneDX JSON-schema validation
or proof of the exact linked binary graph.

Every actual workspace member must emit exactly one inventory with its expected
Cargo identity. Missing, duplicate or foreign roots fail. Reports are bounded to
16 MiB each, 64 MiB separately for the raw and selected report sets, and 128
workspace-member reports. Each captured Cargo tree is bounded to 1 MiB. The
source snapshot is limited to 256 MiB. Oversized or linked reports refuse before
publication.

Upstream [issue 871](https://github.com/CycloneDX/cyclonedx-rust-cargo/issues/871)
is reproduced by a target-conditional feature fixture: Cargo metadata and the
generator can over-include another target's dependency. The wrapper retains the
unaltered producer report, projects only the independently selected tree graph,
and refuses an ambiguous or unrepresentable relation without publishing output.
The selected inventory is narrower than the producer report; neither one alone
qualifies the actual compiled units or final package. Other project feature rows
still require qualification against their actual graph.

**Every published version must attach its prepared SBOM assets alongside the
complete package's release evidence and final checksums.** Before the protected publisher runs, the
release owner must reconcile this Rust inventory with native objects/libraries,
generated source, resources, build-tool provenance and the actual package payload;
validate the final CycloneDX/SPDX document; and bind the exact version, source
candidate and **final package/payload hashes**. For the selected direct MSIX route,
retain built, signed, published and installed identities separately and reconcile
any changed bytes before claiming final CHECK-18/23/26 qualification. A Cargo inventory alone cannot
satisfy CHECK-26 or that complete-product requirement. Prepare the SBOM before
publication; do not generate a lockfile-only inventory after publishing a version.

The eventual source/evidence-release publisher prepares a draft release and
verifies its complete attachment set before publication. Direct package
delivery uses the [selected MSIX workflow](docs/plans/windows-msix-store.md#7-bounded-continuation-and-existing-acceptance-owners),
which separates local mechanics, later signing/trust resolution, David's
release approval and final distributed-artifact qualification. OD-05 §7.9 rejects
Store publication; hosting is not selected by this workflow. If David later
chooses the retained MSI route, its existing signed-MSI upload procedure remains
separate. This is a handoff contract, not a new publication job or authorization
to upload now. The current Cargo graph does not supply a complete package or
release workflow; full payload reconciliation and publication remain pending.

The [release policy](docs/release-policy.md) owns the candidate approval/status
record and subsequent withdrawal or publishing-authority incident. Bind SBOM
and artifact evidence to that record while keeping support terms proposed until
approved. This tooling receipt supplies no operational recovery rehearsal or
installed-device remediation evidence.

## Native Windows memory diagnostics

The **Windows SDK 10.0.28000.2957** Application Verifier and Debugging Tools
components are installed on the development Windows host. The signed Microsoft
installer selected only `OptionId.AvrfExternal` and
`OptionId.WindowsDesktopDebuggers`; installation returned 0 without a restart.
The latter supplies **GFlags/PageHeap and CDB**. These are development tools,
separate from the LLVM+xwin application build route and runtime dependencies.

[Development hardening section 9.5](docs/windows-time-development-hardening.md#95-fuzzing-and-native-memory-diagnostics)
defines when to select these checks and separate retention measurements. Use
[the shared agent workflow](.agents/skills/testing/references/windows-memory.md)
for candidate ownership, evidence and restoration; the commands below configure
owned manual runs, not an automatic application CI gate.

[The native memory policy](policy/windows-memory.json) pins installer provenance,
the x64 executables and selected supporting DLLs by hash, version and Microsoft
signer. The component identifiers were checked in the signed installer's embedded
manifest. Microsoft's SDK terms apply; this setup grants no redistribution rights.
For acquisition, installation and read-only admission in native Windows PowerShell:

```powershell
# Ordinary shell: download and verify the installer without executing it.
.\scripts\setup-windows-memory.ps1 -DownloadOnly
# Elevated shell: install only the two selected components; never auto-restart.
.\scripts\setup-windows-memory.ps1
# Ordinary shell: configure CDB for the account that will run the tests.
.\scripts\setup-windows-memory.ps1 -ConfigureOnly
# Ordinary shell: verify installed files, versions and Microsoft signatures.
.\scripts\windows-memory.ps1 -Action Preflight
```

Do not change persistent execution policy to run these scripts. An administrator
account with Restricted defaults can use `powershell -NoProfile -ExecutionPolicy
RemoteSigned -File ...` for only that reviewed process. If RemoteSigned
rejects the WSL UNC checkout, use a reviewed, byte-identical local Windows copy of
the scripts and policy. An admission failure is not permission to relax pins.
The setup retains its installer/log in a new access-restricted Windows directory;
it changes neither PATH nor active per-image diagnostics. Keep logs on failure.
[The debugger startup configuration](policy/windows-debugger.xml) disables the
extension gallery, local/user gallery repositories, automatic NuGet updates,
credential-provider installation, network symbol paths and automatic settings
saving. It uses the installed engine's Version 2 schema and is installed at
`%LOCALAPPDATA%\DBG\config.xml` for the ordinary-user test account. Fresh-process
observation established that this SDK ignores the executable-directory location
described in older documentation. Preflight admits the current user's file by
hash. Elevated Enable/Disable configures only the owned image and never launches
CDB, so it does not require the administrator account's debugger preferences.
An existing different configuration is preserved for explicit reconciliation;
only an exact previously admitted task-owned version can be atomically replaced,
with its old bytes retained in a backup.
These settings are not a network sandbox for arbitrary debuggee/extension code.

For a reviewed test executable, the guarded profile enables **Application Verifier
Basics plus full PageHeap**. Configuration requires elevation and persists until
removed. The helper admits only local AMD64 images with a unique
`NevroTick-<12–64 lowercase hex>.exe` basename. It rejects existing settings or
running processes with that name and keeps recovery receipts under protected
`C:\ProgramData\NevroTickWindowsMemory` custody. Use exclusive per-image
configuration ownership; this is a cooperative development guard, not protection
against another administrator changing the machine concurrently.

```powershell
# Elevated configuration shell; the helper never launches the candidate.
.\scripts\windows-memory.ps1 -Action Enable -ImagePath 'C:\owned-fixture\NevroTick-0123456789abcdef.exe'
# Run the candidate under the admitted CDB in a separate ordinary-user shell.
# Always stop the owned process and restore the profile, including after failure.
.\scripts\windows-memory.ps1 -Action Disable -ImagePath 'C:\owned-fixture\NevroTick-0123456789abcdef.exe'
```

The paths above are examples, not shipped application binaries. Do not rename an
application silently if its filename affects behavior. Keep the policy unchanged
until cleanup; settings changed outside the recorded transaction need explicit
reconciliation. Disable remains possible if the candidate file was removed.
Keep debugger logs, actual process exit/stop evidence, `!avrf` provider state,
image hashes and the final absence of per-image settings. Empty XML output or
CDB exit 0 alone does not establish success. The helper configures profiles;
it does not launch or supervise CDB/the candidate. The workload owner must bound
execution duration, memory/output and process cleanup; the helper's configuration
command timeout and post-collection output check are not live workload limits.
Do not debug untrusted code with an elevated token.

Use a fresh owned output directory and reviewed debugger command file. The
qualified CDB options are `-noshell -nosqm -noinh -netsyms:no -sins -y
<owned-local-symbol-directory> -G -cf <command-file> -logo <fresh-log>` followed
by the executable and its arguments. This build's help misspells the accepted
`-netsyms:no` switch; the singular form and a separate `no` argument fail before
the fixture. Capture access violations, verifier breakpoints and invalid-handle
exceptions explicitly, rather than letting unattended debugger input end the run.
Windows component symbols may remain unavailable with network symbols disabled;
retain that stack-resolution limit. Run unattended elevated configuration with
hidden windows and redirected output so console selection cannot pause cleanup.

Full PageHeap's default guard targets overruns; an independent backwards profile
would be needed for underrun coverage and is not enabled by this helper. The
GFlags `/leaks` option disables full PageHeap, so do not combine it with this
profile. AppVerifier's Leak layer reports at module unload; `!avrf -leak` lists
outstanding resources, which may still be legitimately owned. Neither facility
replaces repeated lifecycle tests, allocation/handle accounting and the planned
resource soak. Custom allocators can escape Windows heap instrumentation.
Measure ordinary resource budgets separately from instrumentation overhead.

Read the [agent workflow](.agents/skills/testing/references/windows-memory.md)
before selecting native tests. The UI-M0 workspace exists; its reached native
paths need their own observations and are not qualified by these tool controls.
UI-M0 remains fixture-only. Native control
evidence is retained outside the checkout under
`%LOCALAPPDATA%\NevroTick\windows-memory-20261029`. The bootstrap controls use a
fixed dependency-free Rust executable, native Windows build 10.0.26300 and an
ordinary-user debugger; installation/configuration uses the separate elevated
account. They do not qualify release Windows versions, application code, all
allocators, the Leak layer or sustained resource retention.

The final native replay (`round-7/classification.json`) passed: the healthy
heap/event lifecycle completed, the deliberate one-byte heap overrun stopped
with `0xc0000005`, and the double-close control stopped with `0xc0000008`.
All three ran unelevated with full PageHeap `0x3` and verifier flags `0x81643027`.
Fresh CDB startup and settings output confirmed the disabled extension/download
preferences. No control timed out; both IFEO registry views were absent after
cleanup. CDB returned 0 even for caught faults, so classification used the
actual exception/stack and standalone control markers, not that exit code.
The configuration helper's **36 native controls** also passed, including real
ACL/exclusive-lock behavior and rejection of unexpected configuration changes.
Earlier setup/harness failures and their corrections remain in the same external
evidence directory; they were not counted as successful native controls.

For removal, disable and verify every owned image while the tools are still
installed, then use Windows SDK maintenance to remove the selected diagnostic
components. Remove the current user's debugger config only when its bytes match
the owned policy; preserve other settings and the retained receipts. Portable
Rust checks remain available but cannot replace the removed native observations.

Primary references: [SDK downloads](https://learn.microsoft.com/en-us/windows/apps/windows-sdk/downloads),
[Application Verifier](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/application-verifier),
[GFlags commands](https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/gflags-commands),
[AppVerifier FAQ](https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/application-verifier-faqs).

## sandbox-mcp and Windows Sandbox labs

As observed on 6 December 2026, the optional
[sandbox-mcp v1.2.0 release](https://github.com/shanselman/sandbox-mcp/releases/tag/v1.2.0)
is installed on this workstation from its Windows x64 archive (SHA-256
`e0fb22207acf904bc1d8fb8da7c990f73554dbb9465c7e87a53c988eed2adecb`);
the MCP initialization reported 27 tools. The
[B1 provisioning checkpoint](tasks/build-optimization.md#offline-vc-v14-sandbox-provisioning-trial--6-december-2026)
records its source identity, the separate native VC++ trial and their limits.
Codex has a per-user `sandbox-mcp` stdio registration. Windows launchers are
under `%LOCALAPPDATA%\NevroTick\bin\` as `sandbox-mcp-nevrotick.cmd` and
`sbx-nevrotick.cmd`. They set `SANDBOX_MCP_HOME` to
`%LOCALAPPDATA%\NevroTick\SandboxMcpState` and restrict
`SANDBOX_MCP_ALLOWED_ROOTS` to the dedicated `SandboxMcpInput` directory and
the state cache's `cache\redistributables` directory. The second root is needed
for the tool's verified installer cache to pass its own copy-in check. Confirm
the local registration with `codex mcp get sandbox-mcp`; an already-running
Codex client may need a restart before the new MCP tools appear. This
workstation setup is not an application or release dependency. After a Windows
reinstall, verify the installation, launcher paths and MCP registration again.

Before spending a guest launch, check every copy-in source against the
active launcher's roots, including prerequisite files. The native
`SandboxTemplates` input sits outside these roots. For the offline VC++
lab, verify the [installer and script](tools/windows-sandbox/vcredist-v14-lab/README.md)
in an owned directory under `SandboxMcpInput`, then check the guest copies
before execution. Keep the allowlist unchanged. The
[split-reply trial](tasks/windows11-integration.md#original-split-reply-through-windows-io-retirement--13-december-2026)
records the refusal and disposal. The [successful guest run](tasks/windows11-integration.md#split-reply-after-corrected-guest-input-admission--13-december-2026)
used separate setup and product directories and verified the original
files again before removing them. Check the guest process policy
separately from the policy on the installer script invocation.

Read-only local availability checks from a Windows Command Prompt:

```cmd
"%LOCALAPPDATA%\NevroTick\bin\sbx-nevrotick.cmd" version
"%LOCALAPPDATA%\NevroTick\bin\sbx-nevrotick.cmd" doctor --json
"%LOCALAPPDATA%\NevroTick\bin\sbx-nevrotick.cmd" status --json
```

Use the [Sandbox management skill](.agents/skills/environment/manage-windows-sandbox/SKILL.md)
and current task/hold before choosing the MCP, its `sbx` CLI or native `wsb`.
`sbx deps <host-app.exe|folder>` is a static **host** dependency inventory; it
does not run the app or prove guest runtime availability. The default `sbx run`
installs no dependency. For a selected, owned app run, explicit
`--provision vcredist:x64` (or another reviewed supported component) asks the
tool to acquire, verify and install that prerequisite in the guest. `sbx
provision <host-app> --provision vcredist:x64` operates only on its already
started guest; it does not create or adopt one. `--provision auto` uses static
diagnosis and can refuse unsupported requests;
select an exact reviewed component for this pinned VC++ lab. The report retains
installer source/signature, actual guest exit, runtime readback and
`PROVISIONED`/`cleanMachine: false` provenance. A cached file is reverified;
mutable download aliases still need a recorded exact digest. Guest optional
components and dynamic dependencies need their own checks. The tool's default
guest networking is enabled; selecting its offline startup can change guest
Smart App Control state. Observe effective policy, not just requested settings.

For a fresh guest that needs VC++ before any app is selected, the separate
[offline `.wsb` source profile](tools/windows-sandbox/vcredist-v14-lab/README.md)
runs a pinned installer check through `LogonCommand`.
Its source template uses an `INPUT_HOST_PATH` placeholder. Render a full,
checked C: host path, verify the input directory's exact two-file roster and
installer/script hashes, reject links, ambiguous expansion syntax and covering
mounts, and record the rendered XML hash before launch. Do not put
`%LOCALAPPDATA%` or another variable in `HostFolder`: expansion by the Windows
consumer can select a different directory from the one checked. The profile
maps only that input read-only and writes its status inside the guest. The
tested machine-specific rendering and native result are recorded in the B1
checkpoint. A different rendering or later installer is a new candidate. Each
fresh Sandbox starts without prior runtime installations; this profile and
MCP provisioning both create **provisioned** lab guests, not clean-machine
package evidence. `LogonCommand` can begin before `wsb start` returns its
Sandbox ID. This profile is therefore restricted to disposable prerequisite
setup; it does not satisfy B1's pre-effect ID custody. Freeze its source and
configuration before launch, capture the returned ID immediately, and treat
startup without an attributable ID as incomplete.

Before an explicitly dispatched guest effect, record the exact owned Sandbox
ID, actor, candidate bytes, host headroom and selected time/output bounds. The
MCP cannot attach to
an existing unowned guest; do not use force-stop or recreate an owner-prepared
session to make a tool work. With native `wsb`, pass the explicit ID and
`ExistingLogin` or `System` as appropriate; `ExistingLogin` does not establish
an ordinary-user primary token, and `System` is only for a bounded privileged
setup step. Verify host dispatch and guest `ExitCode`
separately from registry/DLL, mapped-object, network and product observations.
Product/native qualification needs an independently bounded writable host
output method. For a disposable provisioning receipt, bound the export command,
check the exact roster and retire the guest promptly; such a share supplies no
B1 output-cap credit. Close the owned guest after collecting receipts
and confirm the final inventory. The [W11 handoff](tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
and [B1 capacity method](tasks/build-optimization.md#b1-c-only-capacity-method-correction-and-owner-inventory--6-december-2026)
retain their native actor, whole-guest write and host-output holds. A VC++
prerequisite pass lifts none of them.

## Windows development route

The selected route is **LLVM + xwin in WSL**, retaining the documented MSVC ABI.
Visual Studio workloads remain absent. The original cross-build preparation did
not install a system SDK; the separate diagnostic components described below
were installed on 29 October 2026 without changing the build route.
The selected Rust 1.101.0 linker is bundled rust-lld, matching LLVM **23.1.8**.
Earlier linker receipts retain their historical scope. Microsoft CRT/SDK
library acquisition remains subject to Microsoft's terms independently of
xwin's own licence. The compact route's exact inputs and checks are recorded in
the tool manifest.

The selected stable catalog supplies SDK selector **10.0.28000** and CRT selector
**14.51** (CRT payload **14.51.36254**). Selectors and exact catalog/payload
identities are separate; the manifest and setup receipt retain both.

Acquire the reviewed libraries into an explicit cache on the Windows drive when
that setup is needed:

```sh
python3 -B scripts/setup-xwin.py --cache-dir '/mnt/c/Users/<Windows-user>/AppData/Local/NevroTick/xwin-cache' --accept-license
```

The setup prints the library location and retains acquisition evidence outside
the checkout. The wrapper adds only the three admitted library paths and
preserves the compiler's link arguments, including the target hardening flags.
It does not change the global Cargo configuration or default target. For UI-M0,
use the shared `windows` row below, which additionally admits the complete library
inventory and builds inside the isolated product environment.

Setup prunes verified payload copies and matching unpack intermediates by
default; `--keep-cache` retains them for offline reacquisition. The installed
SDK/CRT headers and libraries occupy about **636 MiB**; the complete cache,
including provenance and the qualification fixtures, about **717 MiB**. The
cache is on the Windows drive. This cross-build acquisition used no Visual
Studio or system SDK installer; native diagnostic installation is separate.

The fixed std-only fixture has passed both direct Rust linking and the actual
Cargo `--config` entry point inside an isolated, credential-free namespace. The
Cargo-built PE is AMD64/PE32+, contains the expected ASLR/DEP/CFG header flags
and instrumented CFG function table, and ran on Windows without elevation,
printing `NevroTick MSVC smoke: 42`. Its SHA-256 matched before and after native
execution. These are emitted-image and execution observations, not a claim that
all Windows runtime mitigation policies or application behavior are qualified.

Microsoft's channel metadata declares an incorrect package-catalog checksum,
also documented in [xwin's pinned source](https://github.com/Jake-Shadle/xwin/blob/0.10.0/src/manifest.rs#L377-L385).
The reviewed policy records the declaration **and** the repeatedly observed raw
catalog digest. Setup requires both pins to match and verifies individual
Microsoft payloads against that exact catalog. This is a content pin acquired
from the authenticated upstream source, not a claim that the incorrect
publisher-declared catalog checksum verified. Any changed bytes require review.

The explicit `setup-xwin.py --hosted-runner` profile preserves that WSL default.
Its cache argument instead names a private canonical `RUNNER_TEMP` child with a
dedicated quota-backed payload mount; a new receipt below that payload is
mandatory. Tool, locator, provenance and temporary files stay profile-owned.
Public invocations always use the existing supervised dispatcher. The private
worker checks actual UID, limits, read-only root and PID containment before
acquisition, and cannot itself finalize a qualified receipt.

The manual [hosted acquisition experiment](.github/workflows/xwin-hosted.yml)
runs only this repository's exact `main` candidate with read-only contents
permission. It exercises tiny byte/inode exhaustion controls, acquires under the
experimental 2-GiB/65,536-inode ceiling, independently reads back actual libraries
and input identities, and cleans up the owned mounts. It uploads no SDK, builds
no binary and runs no Windows payload. The
[W11 §4.19 evidence chain](tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026)
owns source checks, actual execution results and remaining builder/native work.
Source/offline passes do not qualify the acquisition ceiling or native Windows.

The [10 November native KE checkpoint](tasks/s0.1-crypto-feasibility.md#native-ke-refusal-checkpoint--10-november-2026)
retains a successful release/v3 Cargo link inside an otherwise incomplete build
run (unchanged five-GiB pre-command floor), followed by separately frozen static
readback of its exact exported EXE/PDB without compilation. Five subsequent
guest refusal cases pass with 18 raw files / 3,975 bytes; no healthy trust/KE/
exporter, native cleanup, complete mitigation or release-OS result follows.
The two transitive tooling inputs omitted from older CPU/AES freezes are now
required before the KE build; those older custody limits and receipts remain.
For the reviewed guest scripts, use only the explicit process-scoped
`RemoteSigned` procedure in the [Sandbox operations reference](.agents/skills/environment/manage-windows-sandbox/references/operations.md#guest-powershell-script-policy).
Preserve Group Policy refusals and the prepared guest; no host or persistent
execution-policy change or `Bypass` is selected.

The guest-only [refusal peer](tools/windows-sandbox/nts-ke-malformed-peer.ps1)
and [actual-function controls](tools/windows-sandbox/test-nts-ke-peer-contract.ps1)
now contain the later v2 partial-launch custody repair. The v1 refusal cases and
three controls passed only on their historical source pins; current v2 script
parsing and all seven controls remain unexecuted, as recorded in the
[source-only custody checkpoint](tasks/s0.1-crypto-feasibility.md#partial-process-launch-custody--source-only-repair-10-november-2026).
The new [physical-store helper](tools/windows-sandbox/nts-ke-store.cs),
its [read-only preparation controls](tools/windows-sandbox/test-nts-ke-store-contract.ps1)
and the separate `nevrotick-nts-ke-peer` target were source-only at the
[10 November healthy fixture checkpoint](tasks/s0.1-crypto-feasibility.md#source-preparation-and-resource-stop--10-november-2026).
Insufficient host memory stopped that preparation before guest dispatch.
The [later Engine task](tasks/engine-transport-pilot.md) records selected peer
links and certificate-free guest checks on their own source pins; those
historical observations do not qualify the current product or installed role.
Temporary root/CRL installation retains its separate admission and cleanup.
The guest-only [healthy controller](tools/windows-sandbox/nts-ke-healthy-peer.ps1)
keeps four fixed cases and unresolved-child recovery. The optional C582
`-ProtectedSingle` profile also needs the exact `-FacadeSha256` and both
peer endpoints. [C589](tasks/time-assurance-integration.md#c589-reacquire-protected-measurements-when-the-next-schedule-becomes-due--2-january-2027)
covers PowerShell parsing and [inert controls](tools/windows-sandbox/test-nts-ke-healthy-contract.ps1).
Guest execution and trust changes remain held. The pure
[HOST memory parser](tools/windows-sandbox/host_memory.py) has 18 passing focused
controls and no query/admission side effects. Bind it into the next preflight's
input closure; caller provenance, actual exit, bounded decode, currentness and
the selected floor still apply. Neither source checkpoint authorizes resume.

Native Windows Rust can be prepared without modifying persistent PATH:

```powershell
powershell -NoProfile -File .\scripts\setup-windows.ps1
```

PowerShell RemoteSigned can reject unsigned scripts on the WSL UNC share.
Use a reviewed Windows-local copy whose SHA-256 matches the repository file;
no machine execution-policy change or automatic elevation is needed. The Rust
executables reside in the current user's `.cargo\bin`; use explicit paths or
add that directory to the current shell only. The setup has been replayed on
Windows 11 Pro x64, build 26300.9711.

Cross-linking and running a small Windows fixture qualify only that declared
lane. They do not establish service privileges, IPC, clock behavior, native UIA/
Narrator, MSI lifecycle, production crypto compatibility or release readiness.
Those experiments still need the architecture's owned disposable Windows lab.

## Application optimization settings

The workspace's release candidate uses `opt-level = 3`, `lto = "thin"` and
`codegen-units = 1`; `verify-release` inherits those settings and enables debug
assertions. Overflow checks, unwind qualification policy, limited debug symbols,
no stripping and Windows CFG/ASLR/DEP flags remain required. Development builds
retain Cargo's incremental defaults. These settings favor runtime optimization
opportunities at higher compile/link cost; no speedup has been measured.

The Windows target configuration and its exact checker now select
`target-cpu=x86-64-v3`, as required by
[OD-07](docs/nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization)
and David's 6 November 2026 clarification. The
[execution plan](docs/plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream)
owns remaining artifact qualification, lower-baseline-compatible launch admission
and runtime-selected optimizations. Historical generic-x64 receipts remain
evidence only for their original inputs; the configuration change does not
establish native CPU/OS/VM compatibility or measured speed.
Preserve all mitigations and use exact-feature functions for optional AVX-512
work, rather than global v4 or `native` compilation. AVX2 is already part of the
required v3 baseline. This does not
rebuild the supplied standard library for another CPU. The policy checker still
rejects unreviewed CPU/profile overrides, including ambient PGO flags that would
replace the complete mitigation vector. See [hardening §6.7](docs/windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch)
for compatibility, numerical and measured-benefit gates.

The guarded `scripts/verify.py --lane windows` row retains compiler/Clippy checks
and links the UI with `--release`, exporting the executable and its matching PDB
with profile and digest identity. The direct Windows allocation observer mirrors
the optimized profiles. These paths require fresh receipts after this change;
older debug/native receipts do not qualify the new release artifact.

See [hardening section 6.5](docs/windows-time-development-hardening.md#65-windows-x64-optimization-policy-and-evidence-limits)
and the [build optimization task](tasks/build-optimization.md) for compiler-selfbuild
issue scope, conditional native PGO, BOLT/PE limits, checks and remaining evidence.
Use the admitted commands below rather than ambient `RUSTFLAGS` or a host-build
fallback. A configured profile, cross-link or fixture pass establishes no native
performance, complete mitigation, installation or release result.

The selected Rust 1.101.0 compiler embeds LLVM 23.1.8. Its optimized pass pipeline
and rustc-managed MSVC linker defaults remain selected; no extra raw LLVM flags,
forced inlining/unrolling/SIMD widths or relaxed floating-point assumptions are
adopted. [Hardening section 6.6](docs/windows-time-development-hardening.md#66-llvm-settings-for-this-workload)
records the source-backed choices. Recheck the actual bundled backend after a
toolchain update instead of installing an unrelated LLVM or copying Clang options
into `RUSTFLAGS`. Diagnostics and comparison profiles require their own admitted
scope; a compiler accepting an option establishes no performance benefit.

## Offline Engine checkpoint

Use the [checkpoint runner](scripts/verify-engine-checkpoint.py) for the
[C560 host setup](tasks/engine-transport-pilot.md#stabilize-the-offline-engine-verification-path--1-january-2027).
The old combined allowance is exhausted. Never create a live grant from
an earlier approval or use another directory to restart a spent campaign.

With a funded offline fixture, run
`/usr/bin/prlimit --fsize=268435456 -- /usr/bin/python3.12 -IB scripts/verify-engine-checkpoint.py preflight --offline-dir /absolute/private/fixture`.
Use `status` with the same directory for readback. The operator supplies
an external mode-0700 directory with two mode-0600 files.

* `inputs.json` has exactly `snapshot` (the absolute C233 `vendor.tar.zst`
  path) and `crates` (eight absolute paths). The shared acquisition reader
  matches archives by reviewed digest. Keep the original compiler and
  service lock owners. Preflight restores, checks and removes one private
  tree, probes isolation and lists seven reader groups without running tests.
* `budget` is one newline-terminated ASCII line
  `NV1 <units> <repairs> <total-seconds> <candidate-sha256-or-dash>`.
  A dash allows only preparation. Reserve 120 s per preflight and 750 s
  for the readers and ordinary GNU checks together. A failure consumes
  its reservation. Re-entry costs one repair and a fresh preflight.
  Preserve every reservation and output. A failed attempt binds its
  redacted `failure` diagnostic and each original output by name and digest.
  Status and re-entry verify both. A bare legacy `failed`, missing evidence,
  interrupted write or unresolved retirement requires reconciliation.

On WSL, `/usr/bin/python3.12 -IB scripts/supervise-engine-checkpoint.py probe`
exercises both service confirmations and retirement with an inert child.
It uses no grant. Keep its private observations. It runs no product checks.

For one newly authorized pair use the [supervisor](scripts/supervise-engine-checkpoint.py)
with `run` in place of `probe`. Only the operator supplies
`~/.local/share/nevrotick/engine-ke-checkpoint` with the above inputs and
`NV1 2 0 870 <approved-candidate-sha256>`. The 970 s envelope includes
the 120 s preflight, 750 s checks and 100 s for setup and cleanup. The
monotonic deadline starts before reservation. The supervisor reserves
40 s for termination and readback and refuses a late result, including
one delayed by the final ledger check or write.
The [unit owner](scripts/engine-checkpoint-unit.sh) limits the service to
890 s within that envelope. It checks the original invocation, PID, cgroup
and effective limits before each action. Require both verified receipts,
terminal `complete`, client success and retirement.

The sibling `engine-ke-checkpoint-supervisor` directory consumes the one
start before repository imports. Preserve it even if empty. A failed
start is spent even when the worker's `status` shows unused reservations.
The lower-level CLI cannot see the supervisor charge. Never restart via
that CLI or delete the record. Count edits and failures before entry
separately. Keep both directories under operator control. Same-account
replacement or manual bypass is outside this guard.

On an authorized `run`, the worker executes the seven Python groups on
the frozen source before dispatching Cargo. The readers get a read-only
build directory and a temporary home without Cargo overrides. Each of the
617 discovered cases must start, pass and finish once. A skip, unexpected result or
missing case stops the run. The receipt covers `reader-list.json` and
each of `reader-1.json` through `reader-7.json` alongside the GNU logs.
Keep MSVC, client, native and release checks separate.

## Local push guard

The optional Linux [pre-push hook](tools/git-guards/pre-push) is inactive
until the operator integrates it with existing hooks. For a regular checkout
with a real `.git` directory, the operator's mode-0600 `.git/nevrotick-push-once`
contains `NV1 <remote-name> <sha256-of-exact-remote-location>` and the exact
[Git update line](https://git-scm.com/docs/githooks#_pre_push), each ending in LF.
It permits a single branch update with full SHA-1 object IDs and consumes
the match before returning success, even if the transfer later fails.
It does not grant authority to stage, sign, commit or release. Keep server
protections in place. [Local hooks can be skipped](https://git-scm.com/docs/git-push).

## Starting implementation

The prepared adaptive-history ownership controls have a separate development
entry point. It executes one legal prepare/drop/reissue/commit consumer, five
specific compiler refusals and the forwarded `unused_must_use` control through
the existing admitted stable-core Session:

```sh
python3 -B scripts/verify-prepared-history-development.py --vendor-dir /absolute/admitted/vendor --output-dir /fresh/private/Linux/output
```

For [conditioned history](tasks/engine-transport-pilot.md#c32-conditioned-compiler-and-session-cutoff-controls--13-december-2026)
add `--conditioned` and use a separate fresh output. This selection
executes a legal warmup append through a generic forwarding function.
A second caller must fail at the discarded forwarder result with
`unused_must_use`, the type `PreparedConditionedAppend` and its
specific handling note. Check the two named controls and the four
commands. The forwarded lint is separate from E-code refusals.
The [shared reader](scripts/portable-analysis.py) requires the exact
terminal type identifier in the quoted compiler message. A qualified
path or a single lifetime such as `<'_>` can accompany that name.
An added prefix or suffix on the identifier, an enclosing result type
or a different final path component fails attribution. The specimen
and its frozen inputs establish which declaration the caller uses.
Keep the exact wrapper call, primary span, lint and handling note
checks. Run the [reader controls](scripts/tests/test_prepared_history_development.py)
and both real compiler selections when changing this grammar.

The [AUD20 historical reader controls](tasks/windows11-integration.md#integrated-metadata-reconciliation-and-aud20--13-december-2026)
use the local Git object `5dcc465b534399ccdc4c9be58e3579a1df62c636`
as data for the retired 370-input window-variance role. In a shallow
checkout without this object the fixture fails setup. It never fetches
the revision or runs its code. The phase-plan fixture verifies the
captured legacy Cargo manifest against its existing policy.
Run both from the repository root with
`python3 -X dev -Werror -B -m unittest -v scripts.tests.test_window_variance_analysis scripts.tests.test_phase_plan_analysis`.
The current grouped readers and campaign requirements remain separate.

Use a fresh allowed Linux output with at least the Session's existing two-GiB
free-space reserve. The fixed lane uses one build job, a single 300-second
deadline and no mutants. Require the frontend exit result together with its
`development.json`; partial evidence is not success. This entry leaves historical
compiler registries and campaign admission unchanged. The
[AUD15 checkpoint](tasks/engine-transport-pilot.md#aud15-current-accounting-and-regression-contracts--12-december-2026)
records actual execution and remaining prerequisites.

The separate [full-history integration case](tasks/engine-transport-pilot.md#full-history-at-the-retained-span-limit--13-december-2026)
uses 64 legacy appends and four explicit preparations. Keep the
drop, reissue, exact-span commit and one-nanosecond overrun together.
For the 11 adaptive profiles require 426 public observations, 556
preparation attempts and 20 histories. A prior 66-attempt row for
the extended case is partial. The 68-attempt row alone establishes
neither the fitted result nor the test outcome. Retain the actual
test identities and outcomes in both GNU profiles. Keep Nextest output
separate from the complete counter streams required for metrics.

For the [adaptive source reservation](tasks/engine-transport-pilot.md#charge-preparation-and-report-inspection--13-december-2026),
count six logical 64-slot handoffs per Core attempt, including
the prepared token return and the consuming commit. Reserve the
full path even on drop or refusal. The 556 public and 25 private
attempts require 223,104 slots. Keep raw private candidates separate.
These counts do not measure physical memory traffic.

The current package also reserves 288 potential standard-error
calls from adaptive snapshots in addition to the six calls in the
original seven tests. A partial profile cannot lower either bound.
Only the separate named test outcomes establish their execution.
External legal consumers retain their own producer and Geometry
charges without the integration suite's inspection costs.

The shared [service lifecycle owner](crates/windows-platform/src/service.rs)
has its source/test/evidence chain in the
[W11-W05/S3.1 handoff](tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026).
Check the [service analysis policy](policy/service-analysis.json) before
selecting a metric job. Its current schema 7 selects diagnostics only
and has no admitted binding. The [pre-start privilege work](tasks/windows11-integration.md#configured-service-privilege-observations-before-activation--13-december-2026)
needs a separately reviewed lifecycle, SCM and privilege binding.
The [standard-user transcript controls](tasks/windows11-integration.md#original-standard-user-service-types-at-pre-start--13-december-2026)
use different status types for Engine and Broker. Check the exact
two rendered rows against matching original status samples and
reject crossed values even if both denials are correct. Keep an
older reader with its historical transcripts. For an installed run,
admit the rebuilt observer and updated reader together.
The main-repository frontend uses the selected policy after admission.

```sh
python3 -B scripts/run-service-analysis.py --lane enumerate --label new-service-enumeration --vendor-dir /absolute/admitted-vendor
python3 -B scripts/run-service-analysis.py --lane coverage --label new-service-coverage --vendor-dir /absolute/admitted-vendor
python3 -B scripts/run-service-analysis.py --lane mutation --label new-service-mutation --vendor-dir /absolute/admitted-vendor
```

The separate journal compiler role uses the same frontend and protected
COMMON.Session, with fixed policy `policy/service-journal-contracts.json`:
`--role journal-contracts --lane contracts`. It accepts only an original remaining
absolute monotonic deadline of at most 300 seconds. A concrete legal consumer
must compile and run before the registered privacy, capability and must-use refusals.
`compiler_cause` remains E-code-only; the separate type-lint receiver admits only
`unused_must_use` at the exact owned bare-wrapper call. Raw diagnostics, source
pins and complete export remain required; generic compile failure is insufficient.
[C401–C407](tasks/development-backlog.md#c401-to-c407-recover-delivered-rate-and-settle-the-original-request--28-december-2026)
cover the step and rate forms. Use `--role journal-metrics --lane coverage`
or `--lane enumerate` with the same metrics role for a separately bound
line measurement or descriptor list. A listing grants no campaign admission.
The original eleven-refusal run and subsequent expansions keep their own
candidate, specimens and environment.
Canonical command replay requires the retained original execution directories;
an archive alone does not establish their current availability. Follow the
[compiler-contract checkpoint](tasks/development-backlog.md#journal-authentic-compiler-contract-checkpoint--4-december-2026)
for the causal source repair and next admission conditions. The hosted fixture
environment retains its separate prerequisites; do not manufacture an installed
pointer or substitute that fixture runner.
The journal metric role's historical 391/398-line, 99-descriptor result recorded
72 assertion-backed kills, 26 compiler-unviable variants and one reviewed
equivalent, with no unresolved survivors. It applies to its original bound
candidate. See the [journal recovery guide](docs/clock-journal-recovery.md#remaining-work-and-operational-meaning)
for the later historical results and the remaining current metric and native
requirements. Retain the omitted-function and Garde/guard reconciliation in the
owning task.
This role grants no metric, fuzz, native or formal admission.
The frontend uses one absolute deadline for producer dispatch, archive copying,
final source readback, bookends and verdict publication. It kills and reaps the
producer process group at its timeout. Bounded archive steps check elapsed time
through verdict publication, while a blocking filesystem operation can delay
failure cleanup. Expiry preserves raw or partial evidence and an incomplete
receipt. Direct producer invocation checks time per child and after final custody.

Each label must be fresh. Primary raw logs/reports, profiles and coverage binaries
are retained under `artifacts/windows-services/recovery-20261107-v1/`; preserve
them during cleanup. Derived execution copies/caches remain in the persistent
external service cache under the existing producer isolation rules. Author source
and unfinished work in the main repository, never solely in temporary storage.
Actual ordinary tests and doctests, complete product identity and protected helper
bytes must be bound first; changed inputs require fresh evidence and a reviewed
rebind. The 7 November binding is historical, not admission for a changed checkout.
The historical schema 5 covers `service.rs`, `scm.rs` and `privilege_observation.rs`. Review all
three complete descriptor inventories and function/guard/macro generation gaps,
then bind exact counts/hashes before mutation; empty inventories admit no campaign.
The frontend's control tests establish no executed product metric gate.
The stable-only service role
retains full admitted stable-tool/vendor/source custody, 90% executable lines,
95% per-file viable mutation and finite six-build/four-mutation-worker limits.
The current schema-8 GNU/Linux journal profile selects four outer workers,
zero additional shared jobserver tokens and one inner Cargo job/test thread
per worker, retaining the 512-task limit and worker-owned targets. The current
command receivers enforce this token count and exact role. Separate physical
compiler-concurrency and aggregate resource observations remain required before
campaign admission. Historical service and diagnostic profiles retain their
original token settings and limits. Compiler-unviable
variants receive no kill credit. Raw metrics never establish independent source
qualification: required Garde/guard omission controls, generation reconciliation
and independent review remain explicit in the task. These portable commands do
not execute Windows, register/start services, qualify provisioning or lift holds.

Keep the complete [service binding](tasks/windows11-integration.md#service-changes-at-the-next-affected-checkpoint)
and Git index checks in force. For the fixed service roles or a held Windows
fixture test selector, reuse the current `qualification.py` graph and `privilege-checkpoint` receipts with
`scripts/cross-link-service-fixture.py`. When a fixture test changes, derive
the expected roster from the reviewed identity changes before execution.
Check both profiles with the actual source prerequisite reader, including
an omission and an unrelated replacement of the same count.
`libtest-link` emits the MSVC test
PE/PDB in WSL. `link` emits the two inert service roles. When the checkout has
its 4 GiB reserve but lacks additional compiler space, supply
`--scratch-root /absolute/private/work-parent`. Use a fresh owned
`mktemp -d /mnt/wsl/nevrotick-service-cross.XXXXXXXX` child on WSL. The
relocated run enforces the 4 GiB reserve on both filesystems and a 1 GiB
available-memory floor throughout its sandboxed commands. The shared writer
lock, the raw receipt and the checked exports remain in their existing
locations. Use a fresh label and retire the owned compiler scratch after
artifact readback.

For the [baseline-first service fixture](tasks/windows11-integration.md#bind-the-laboratory-service-entries-to-the-baseline-gate),
add `--baseline-entry` to the same two-role `link` command. The guarded
lane admits the selected Clang 18.1.3 code-generation inputs and links
the separately compiled x86-64 entry with both original v3 role bodies.
Its export includes the entry object and both linker maps alongside the
two matching PE/PDB pairs. Use the guarded receipt when staging that
fixture. Static entry evidence and direct native, cold-refusal and
installed activation evidence have separate exits.


The [top-level metadata pipeline](metadata/README.md) owns the single editable
[product record](metadata/product.toml) and portable generation/readback tools.
Use the [metadata plan's stages](docs/plans/windows-package-metadata.md#13-metadata-pipeline-implementation--7-november-2026)
and W11-W10/P6; source generation does not establish linked, installed or released
metadata. Python 3.11+ standard-library tools add no Cargo/dependency execution:

```sh
python3 -I -B metadata/pipeline/__main__.py validate --root .
python3 -I -X dev -Werror -B -m unittest discover -s metadata/tests -v
```

Generate/check use a separately owned external output directory as described in
the pipeline README. Their fixed output receipt and read-only check bind the
actual source/generator bytes. Current source facts and pending future values
stay distinct; release-mode validation rejects unresolved required identities.
The required `workflow-policy` job runs source validation and focused tests.
These checks do not claim a sandbox for malicious Cargo dependencies, sign or
install anything, or waive the existing native/package and release gates.


The current HTML design reference is [v0.4](docs/nevrotick-design-v0.4/README.md).
Its local build and model tests use `node build.cjs` and
`node --test tests/*.test.cjs` from that bundle, without npm dependencies.
These HTML checks are separate from the Rust/native verifier below; the historical
v0.2 React tooling is not needed to build or inspect v0.4.

Start with [docs/README.md](docs/README.md) and the selected task. UI work uses
architecture §16.5 and [the UI-M0 task record](tasks/ui-m0.md); pure wire work
uses [S1.1a](tasks/s1.1-header.md) and [S1.1b](tasks/s1.1-framing.md);
checked numerical/domain work uses [S1.1c](tasks/s1.1-time-domain.md).
The minimal [workspace](Cargo.toml)
contains [nevrotick-ui](crates/nevrotick-ui/Cargo.toml): a portable,
checked preview model and a Windows-only native adapter. Its fixture data and
edits are in memory only. There is no live network/DNS, production IPC,
persistence, service, elevation or clock effect. D1 display/theme, D2 production
state and D3 full accessibility remain deferred at the canonical re-entry gates.
The second member, [ntp-wire](crates/ntp-wire/Cargo.toml), owns inert exactly
48-byte fixed-header representation and the bounded no-legacy-MAC framing
implementation. It has no external dependencies. Candidate-specific framing
results belong to S1.1b. The third member,
[time-domain](crates/time-domain/Cargo.toml), owns explicit checked coordinates,
numeric era windows/resolution, exact offset/signed RTT and checked rounding,
plus distinct elapsed-clock units. Its sole external dependency is the existing
minimal garde declaration. Numeric arithmetic grants no accepted-exchange,
source/authentication, date-truth or correction authority; those owners and NTS
remain future work. Its qualified bounded candidate and evidence limits belong
to S1.1c. The fourth member,
[ntp-exchange](crates/ntp-exchange/Cargo.toml), joins the two pure owners for the
[S1.1d single-slot fixture task](tasks/s1.1-exchange-association.md). Its local-only
graph and extended runner have separate admission; checked inputs and rejecting
transition stubs are the initial test baseline. Candidate-specific behavioral
results belong to that task.

The sixth member, [nevrotick-engine](crates/nevrotick-engine/Cargo.toml), owns the
[bounded engine transport pilot](tasks/engine-transport-pilot.md) and its
`nevrotick-observe` CLI. It requires two explicit loopback peers and an explicit
timeout. This experiment has no production profile, eligible samples,
authentication, clock effects or UI integration. The current admitted runtime
graph remains Engine-only. [OD-05 §7.13](docs/nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026)
permits qualification of the separate on-demand updater roles.

The current Slint fixture integration uses schema 3 in the dependency
policy. The local Slint Core 1.18.1 derivative uses `time 0.3.55` for
desktop calendar operations. The product runner selects NevroTick's
`time-core@0.0.0` explicitly where the registry `time-core@0.1.9`
shares the package name. Use the GUI and build records for exact graph
identities, the calendar compatibility evidence and the remaining
advisory and native gates.
[Dependency policy](policy/ui-m0-dependencies.json)
[GUI handoff](tasks/slint-gui-handoff.md)
[Calendar qualification](tasks/build-optimization.md#replace-chrono-in-the-selected-slint-desktop-graph)

**Historical pre-Slint schema2 graph:** the exact [lockfile](Cargo.lock),
manifest/feature identities, selected grants and source-file maps were recorded
in the dependency policy. That schema2 baseline distinguishes
twenty-three packages selected across the two targets from two metadata-only
resolution sources (`r-efi` and `wasi`). All twenty-five are needed for offline
lock resolution; those two gain no runtime, build-script or selected-license
admission. Frozen metadata checks require the exact twenty-one Linux and
twenty-two Windows packages and their feature sets before per-target cargo-deny.
All original sixteen package/grant/file-map records are retained. Garde still
uses only `derive`; the Windows binding feature union now also includes Tokio's
reviewed networking bindings. Runtime and native qualification remain separate.
On 29 October, `dependency-check-6.json` recorded successful frozen advisory,
license, source and build-script checks for Linux and Windows. The receipt lives
under `%LOCALAPPDATA%\NevroTick\ui-m0`; this proves that graph at its recorded
snapshot, not future advisory freshness or native UI behavior. Current application
results and unresolved observations belong in the task record.

The pure wire owners' additional evidence uses
[verify-wire-analysis.py](scripts/verify-wire-analysis.py) and
[its scoped policy](policy/ntp-wire-analysis.json), after the ordinary graph and
portable rows. Select `--lane contracts`, `coverage` or `mutation`,
and `--subject header`, `datagram`, `nts_ke`, `nts_negotiation`, `nts_packet`,
`nts_plaintext`, `nts_request` or `all` (default)
for coverage/mutation scope,
with `--output-dir /new/private/Linux/output` and, when selecting another copy,
`--vendor-dir /admitted/vendor`. The output path must be new. These are owned
isolated analyses with explicit source/tool/graph inventories, not host Cargo
fallbacks or installation commands. The repository's existing analysis installation
and matching payload inventories are required.

The coverage row reports each selected security file's executable-line denominator
from one actual package run. Mutation reconciles separate complete nonempty
per-file enumerations and treats build failures as unviable; the selected campaign
shares the fixed total mutant/time budgets. External consumer checks require a
compiling legal caller and exact privacy/borrow error causes. Contracts cover all
seven registered owners; `--subject` does not narrow that lane. The formatter's
new external consumer executes an independent complete byte literal; older legal
specimens retain their compile-only scope. New negative probes require their exact
source-bound JSON compiler cause. The loader also pins its actual
`analysis-controls.py` import. Candidate-specific older results belong to the
[protocol task](tasks/s0.1-protocol-comparison.md#inert-nts-plaintext-framing);
the [inert formatter child](tasks/engine-transport-pilot.md#next-independent-source-child-complete-inert-nts-request-formatting)
owns its current results and the changed header/datagram helpers' qualification.

For the [Roughtime decoder](tasks/time-assurance-integration.md#33-ta-w03-decoder-coverage-and-inventory-admission),
select `--subject roughtime` with `--lane coverage` or `--lane enumerate` and
an explicit private output path. Its [one-file policy](policy/roughtime-wire-analysis.json)
uses the stable tool payload. Coverage runs the dedicated integration binary
and checks the decoder's exact file. Enumeration lists its descriptors for
review and runs no baseline or mutant. The legacy `all` selector retains its
seven owners, and Roughtime mutation campaign admission remains open work.

`--lane fuzz` and `--lane all` now fail closed for every subject: the separately
admitted fuzz target covers the original six owners, without the new formatter.
Adding the analysis subject supplies no fuzz admission or permission to lift the
existing fuzz hold. Retain that target and all its hashes until its own authorized
extension. Its six-owner scope includes request-bound
negotiation, outer authenticator framing and inner plaintext framing. Contracts and the separate fuzz target exercise their complete declared scope;
`--subject` narrows coverage/mutation only. An independently written byte-state
model supplies request acceptance and fixed-offer response acceptance/projection
expectations. Rejection classes/precedence and refusal contexts without algorithm
15 remain direct-test evidence. The
`ntp-wire-ke-framing` sanitizer profile permits 131,073-byte inputs (one above the
parser ceiling) with fixed 256 runs, two-second input timeout, 512 MiB RSS,
256 MiB allocation and 30-second total limits. Its explicit caller/profile routing
rejects foreign, duplicate, missing and extra flags. Legacy/Core/history profiles
retain their separate limits. Four distinct retained executables provide the
healthy run and datagram, raw KE and negotiation count sensitivity controls; those
assertions do not themselves qualify an ASan detector.

The [wire-only Roughtime fuzz experiment](tasks/time-assurance-integration.md#324-ta-w03-hostile-wire-and-keyed-verifier-coverage)
uses `policy/roughtime-wire-fuzz-target.rs` with the stable test oracle in
`crates/ntp-wire/tests/roughtime/hostile.rs`. Its retained launcher stages a
separate offline graph and corpus. The configured legacy wire selectors still
enforce their existing subject admission. The experiment receipt records the
exact toolchain, seeds, 256 callbacks and a separate observation control.

The [Engine Roughtime line checkpoint](tasks/time-assurance-integration.md#326-ta-w030406-exact-engine-roughtime-line-coverage)
uses `scripts/verify-engine-analysis.py --profile roughtime --lane coverage
--tool-admission-profile stable-core` with the selected `--vendor-dir` and a
fresh private Linux `--output-dir`. Its policy binds the GNU feature, exact
binary case rosters and twelve registered files. The command and result reader
each enforce 90% executable-line coverage per file.

The [Engine Roughtime mutation inventory](tasks/time-assurance-integration.md#327-ta-w030406-engine-roughtime-mutation-inventory)
uses the same entry point with `--profile roughtime --lane enumerate
--tool-admission-profile stable-core`, a selected `--vendor-dir` and a fresh
private `--output-dir`. The inventory policy binds the checked product map and
exact listing command for each file. It exports raw descriptors and their
digests. Its `inventory_reservations` field lists the whole file owners
in each planned reservation, their full descriptor digest and their
count against the existing per-reservation cap. The aggregate listing
still reports when it exceeds the single-campaign cap. Campaign
admission, viability and scoring remain separate.

The GNU-host harness separately admits its locked source/features and native
LLVM-exception notice and uses archive-verified vendor metadata. This test-only
graph is not production NTS/TLS or distribution admission. New profile/target
qualification passed for the frozen 108-input raw-framing candidate, with 256
healthy callbacks and both intended semantic-oracle controls. The
[bounded raw-framing checkpoint](tasks/s0.1-protocol-comparison.md#bounded-raw-framing-host-checkpoint)
records its exact receipts and separate Windows cross-build result; neither
establishes semantic/TLS integration or native Windows execution.
Historical successes, first failures and incomplete rows remain in
[S1.1a's candidate record](tasks/s1.1-header.md) and
[S1.1b's execution record](tasks/s1.1-framing.md); source/CLI presence is no pass.

The later [pending NTPv4 negotiation checkpoint](tasks/s0.1-protocol-comparison.md#pending-ntpv4-negotiation-implementation--1-november-2026)
records the frozen 110-input host gates and extended four-owner fuzz result:
256 healthy runs and all three intended count sensitivity failures, with four
distinct retained binaries. These checks admit pending negotiation data only;
TLS, provider support, complete endpoint policy and usable-association publication
remain separate qualifications.

The [time-domain](policy/time-domain-analysis.json) and
[Engine](policy/engine-analysis.json) policies have separate `external_contracts`
entries for ordinary host compiler checks. They share one product path and byte
digest. Set `vendor` to the admitted vendor directory and `out` to a private,
canonical Linux directory outside the checkout. Both child paths must be new.

```sh
python3 -IB scripts/verify-engine-analysis.py --profile legacy --subject library \
  --lane contracts --tool-admission-profile stable-core --vendor-dir "$vendor" --output-dir "$out/engine"
python3 -IB scripts/verify-time-domain-analysis.py --subject all \
  --lane contracts --tool-admission-profile stable-core --vendor-dir "$vendor" --output-dir "$out/domain"
```

Run the roles serially. Each has 300 seconds from initial policy admission
through final source and tool checks. Use an external stop for a whole-process
limit including report I/O. Require exit zero, the exact product identity,
`contracts_qualification_passed: true` and successful final custody in each
`verification.json`. Broader `qualification_passed` stays false. The copied
checkout must include strict role sources, dependency-resolution manifests
and the service fixture lock even when mutation equivalences are empty.
Recheck both policies and their shared binding after product changes.
See the [compiler checkpoint](tasks/engine-transport-pilot.md#current-engine-and-time-domain-compiler-admission--13-december-2026).

Domain coverage and mutation have separate owner selections. Historical
fuzzing covers the five numeric owners only. Its test-only graph independently
admits Garde's closure and libFuzzer without adding shipping dependencies.
Keep those source bindings and execution holds separate from compiler checks.

The new shared rational-seconds conversion has its own additive domain role:
`--subject rational_seconds --lane enumerate`, followed by reviewed descriptor
binding and `--lane all --tool-admission-profile full` for sequential coverage
and mutation in one admitted session. Its
[separate policy](policy/rational-seconds-analysis.json) binds the current product
and protected inputs; the old166-input domain/fuzz policy retains its historical
scope. Use a fresh external Linux output and the complete admitted vendor. The
[S1.2 child](tasks/s1.2-regression-readiness.md#exact-rational-seconds-normalization--6-november-2026)
records actual results and remaining gates; installing or enumerating the role
does not supply qualification or production history admission.

The standalone `--subject window_variance` command and its
[policy](policy/window-variance-analysis.json) refer to the earlier
370-input product. For the current variance-divisor code, use
`--subject conditioned_window` under the grouped checks below.
The [S1.2 task](tasks/s1.2-regression-readiness.md#source-quality-window-divisors--6-november-2026)
owns actual results and exact equivalence review. This pure numeric owner adds no
production history, source eligibility or physical uncertainty qualification.

### Grouped conditioned Core checks

Use `scripts/verify-core-analysis.py` with the full tool admission
profile, an admitted frozen vendor and a new external Linux output for
each invocation. Choose the subject by the files whose line and mutation
results are required.

| Subject | Files measured independently |
| --- | --- |
| [`conditioned_window`](policy/conditioned-window-analysis.json) | Window preparation and variance divisors |
| [`conditioned_fit`](policy/conditioned-fit-analysis.json) | Fit, arithmetic, exclusive history, conditioned combination and reference admission |

The [Core manifest](crates/time-core/Cargo.toml) declares one integration
target. Coverage uses `--lib --test integration`. Both subjects check all
751 ordinary identities. The [C452 baseline](tasks/engine-transport-pilot.md#c452-preserve-the-configured-limits-after-a-correction--29-december-2026)
adds 155 doctests, including the legal and compile-fail history examples. The five [paired publication cases](tasks/engine-transport-pilot.md#c69-contributor-checks-at-paired-publication--15-december-2026)
cover one valid update, double use, overlapping path change, escaping
timing records and a forwarded preparation ignored by the caller.
Check the actual diagnostic and primary expression for refused uses.
Compare the exact doc names across grouped baselines and the complete
ordinary discovery against the executed cases. A nonempty passing
doctest total alone cannot establish the five identities.
On source or helper changes reconcile the complete product, target layout,
exact grouped names, private controls, doctest owners and protected inputs.
Check discovery and execution independently before renewing a roster.

Run `--lane baseline` and `--lane coverage` for their respective results.
A true `qualification_passed` applies only to the selected lane. Check its
subject and `selected_lane` before citing any result.
Use `--lane enumerate` to list every selected owner and review the full
descriptor inventories before admitting `--lane mutation` or `--lane all`.
Empty inventories withhold both campaign paths. Keep six build jobs, eight
mutation workers with one inner job, the five GiB mutation entry floor,
the 512-variant combined campaign cap and existing time limits. An
oversized listing requires a reviewed execution method. Do not truncate
a file or infer qualification from enumeration. Each owner still needs
90% executable-line coverage and 95% viable mutations caught, with
independent accounting of uncovered scope.

For both grouped GNU roles the listing and prospective campaign must
use `--jobs 8 --jobserver true --jobserver-tasks 0`. Each worker gets
one implicit Cargo slot. Additional shared tokens can exceed that bound
even with `CARGO_BUILD_JOBS=1`. Check for integer zero in the policy,
one inner build job for mutation commands and one test thread throughout.
An omitted or Boolean token count fails admission. Keep the historical
standalone variance role separate.

Verify the exact package, ordered owners, policy, lane and command at
dispatch. Inspect the actual environment and both command paths on a
change to the host, helpers, scheduler or toolchain. The [C67 private
run](tasks/s1.2-regression-readiness.md#c67-window-and-variance-campaign-admission--15-december-2026)
retains its original five unresolved misses. [C70](tasks/s1.2-regression-readiness.md#c70-grouped-core-scheduling--15-december-2026) checks
the repository schedule and current inventories. Both repository campaigns
remain closed. Reconcile every reviewed count and digest against the full
current listing before any campaign. A command check alone supplies no
observed campaign concurrency or mutation result.

The [C77 execution](tasks/s1.2-regression-readiness.md#c77-current-window-and-variance-review--15-december-2026)
on `91378fce` used a separate private policy for the two window
owners. Its 328 outcomes include 153 unviable builds, 170 catches
and five missed variants. Reconcile the [individual case reviews](tasks/conditioned-window-c77-equivalences.md)
with each exact descriptor, source, rendered change and native
miss. Preserve both raw and adjusted denominators. No excluded
case adds a catch. Keep this evidence separate from repository
admission, the historical C67 run and the fit group.

The [N1b result](tasks/engine-transport-pilot.md#n1b-final-qualification--two-selected-core-owners)
and [N2a result](tasks/engine-transport-pilot.md#n2a-final-qualification--two-selected-core-owners)
retain their original scopes. The policies at `d7b86979` preserve the
five window and two fit equivalence decisions. None transfers to the
grouped candidate. See [C29](tasks/engine-transport-pilot.md#c29-audit-corrections--13-december-2026)
for the original listings and [C65](tasks/s1.2-regression-readiness.md#c65-current-conditioned-core-line-and-mutation-inventories--15-december-2026)
for the baseline, line counts and enumeration on `1ea58f14`.
The C70 baseline, line and listing results include the
[C68 path inputs](tasks/engine-transport-pilot.md#c68-original-quality-and-path-history--15-december-2026)
and C69 publication inputs on `467d8c32`.
[C71](tasks/engine-transport-pilot.md#c71-bounded-path-delay-and-recovery--15-december-2026)
changes the history owner and the assertions in two mandatory tests.
Use its `a794d193` product inputs and `03b82d45` baseline when
checking these changes. Its three fit owners list 268, 171 and
284 descriptors. The [C78 capacity review](tasks/s1.2-regression-readiness.md#c78-fit-capacity-review--15-december-2026)
confirmed that the current fit reader refuses every partial selection
and all 723 together. Listing capacity is 512 per file and 1,024 total.
Keep campaigns closed. A new method needs complete source and outcome
reconciliation, measured capacity, independent review and one shared
1,200-second mutation budget. Preserve every earlier attempt on its
original inputs. The [C83 rebuild measurements](tasks/s1.2-regression-readiness.md#c83-fit-rebuild-feasibility--15-december-2026)
record the observed cost on eight GNU workers. Reassess capacity
only for a changed method or resources.

### Updating repeated candidate hashes

At the next required rebind like [C211](tasks/windows11-integration.md#c211-bind-the-changed-current-source-and-fixture-roster--21-december-2026),
derive repeated current values from the same reviewed input set. Restrict
mechanical edits to the selected fields and their declared dependents.
Check the exact diff and require a repeat to produce no further changes.
Preserve independent expectations, historical bindings, role-specific
inputs, thresholds, exclusions and campaign permissions.

Use the existing readers to recompute identities from the actual bytes.
Check matching inputs and refusal of a missing, stale or mixed binding.
A generated value cannot approve itself or transfer a result. Keep the
existing procedure where independence or complete scope is uncertain.

### Engine analysis profiles and historical receipts

For a new `ke_association` policy, include `ke_catalogue`, `ke_history`,
`ke_source_history` and `ke_mapping` in the 19 GNU owners. Check each
file separately. The five additional registered owners keep their own
platform requirements. The [retained policy](policy/engine-ke-association-analysis.json)
uses its historical 15-owner roster. [C378](tasks/s1.2-regression-readiness.md#c378-register-catalogue-and-history-decisions--27-december-2026)
records how the verifier distinguishes these inputs.
[C387](tasks/s1.2-regression-readiness.md#c387-bind-engine-ke-launches-to-the-catalogue-roster--27-december-2026)
binds the catalogue roster to all ten launches, including the empty
executable, and the annotated doctest identities. Retain both Cargo
profiles with their original executable paths and test summaries.
[C412](tasks/engine-transport-pilot.md#c410-to-c412-observe-the-next-permitted-send-after-renewal--28-december-2026)
reconciles the polling cases, launcher identities and shifted doctests.
A current campaign requires its own reviewed policy, inventory and
execution evidence.

The historical qualified [N3a series checkpoint](tasks/engine-transport-pilot.md#n3a-final-qualification--two-selected-engine-owners)
uses `verify-engine-analysis.py --profile series --subject all`, with the separate
[series policy](policy/series-analysis.json). It selects exactly the library and
series owners, freezes91 ordinary/42 doctest/133 baseline identities and23 N3
controls, and preserves fourteen external probes plus nine N3 doctest examples. Use
`--lane contracts`, `coverage` or `enumerate` with full admission, the admitted
vendor and a fresh external output. Review/bind both complete actual descriptor
inventories before `mutation` or `all`; empty inventories refuse those lanes.
The role retains90% executable-line/95% viable-mutation gates per file, six build
jobs, eight outer/one inner mutation jobs,512 processes, existing finite budgets
and a five-GiB free-space preflight. Keep the two validator-omission controls and
ungenerated-function map separate from generated scores. Legacy engine policies,
inventories and exclusions remain historical. A passing lane supplies only its
declared host evidence. The final selected Linux exit joins fresh library214
with143 explicitly reviewed unchanged-series outcomes; it does not claim357
fresh executions. Production history, NTS, Windows and release qualification
remain separate gates.

The current [series-summary repair](tasks/engine-transport-pilot.md#final-series-summary-checkpoint-repair--8-november-2026)
uses that series profile with 113 ordinary/50 doctest/163 baseline identities and
two additional deterministic final-checkpoint controls. Its fresh mutation scope
is the series file only; it claims no new library mutation result. Current
metadata rebinding preserves the original frozen execution receipts.

Q1 conditional quality uses the same [engine verifier](scripts/verify-engine-analysis.py)
with `--profile quality --subject quality --lane all`, an explicit admitted
`--vendor-dir`, `--tool-admission-profile full` and a fresh external `--output-dir`.
The [quality policy](policy/quality-analysis.json) selects only `quality.rs`,
binds the current ordinary receipt and complete 163-identity baseline, and allows
only the exact independently reviewed zero-sign exclusion. Its caught-cause
reader requires complete consistent libtest blocks and rejects native aborts.
The five-GiB preflight, finite budgets, six build jobs, eight outer/one inner
mutation jobs and 90%/95% per-file gates remain. The
[Q1 final record](tasks/engine-transport-pilot.md#q1-final-qualification--conditional-source-quality)
owns actual contracts, coverage, all 167 fresh outcomes and unchanged custody;
neither conditional assumptions nor this role supplies production calibration,
history admission, a Core dependency or native Windows qualification.

The historical report-owned reference checkpoint used the session profile for
`session.rs`, with 129 ordinary tests, 63 doctests and 34 variants. The role
distinguishes the exact intentional unwind control from discriminating assertions;
that control alone receives no kill credit. The 90%/95% gates and finite resource
budgets remain. The
[reference-view final record](tasks/engine-transport-pilot.md#report-owned-reference-final-qualification--8-november-2026)
owns its twenty intended negative contracts, 186/186 executable-line coverage,
ten behavioral catches, twenty-four compiler-unviable cases and unchanged custody.
Its recorded factory/generation limits remain; the legal getter function only
typechecks, while successful getters execute in the real public fixture.
These are bounded Linux results; no new whole-engine score or native Windows
qualification follows.

The current [session/coherence checkpoint](tasks/engine-transport-pilot.md#within-series-coherence--final-joined-qualification)
uses `verify-engine-analysis.py --profile session --subject all --lane all`, with
full tool admission, the explicit admitted vendor and a fresh external output.
The [session policy](policy/session-analysis.json) now selects `session.rs`,
`series.rs` and `measurement.rs`, binds ordinary-v10's 143 ordinary/64 doctest
identities and all 303 descriptors, and protects 37 helper/proof inputs. It admits
only no exclusions or the complete exact five-case current equivalence cohort,
with the existing source/candidate/descriptor/reviewed-proof guards. No common
scoring rule or threshold changed. Six listed rejected Series cases can earn
credit only through their independently clean focused controls; their original
mixed logs remain uncredited. Full-suite admission still rejects filtered logs.

The final qualification explicitly joins retained 190 main variants and a
separately completed 113-variant measurement node, plus six focused pairs. The
original incomplete commands and separate recovery budgets remain visible;
there is no passing whole-303 command or original continuous-wall claim. Current
source/native-execution identity and per-file gates were reconciled without
inheriting historical scores. Any subsequent source/helper change needs its
appropriate fresh admission or an explicit unaffected-state argument. The
subsequent [S1.4 finite phase-plan two-owner exit](tasks/s1.3-source-selection-readiness.md#finite-phase-plan-final-qualification--two-selected-owners)
now passes its own Linux fixture gates: 455 ordinary/455 optimized tests,
92 doctests, independently justified unchanged-API external 1+7 reuse, 199
coverage cases and all 376 mutation variants. Lifecycle and numerical line
coverage are 98.2538% and 94.5755%; each file passes its 95% viable-mutation gate.
Four exact reviewed equivalent misses earn no kill credit. The ten-worker
campaign's private mutation profile changes only debug information to zero;
optimization, debug assertions, overflow checks, lint rules and shipping profiles
remain unchanged. Original attempts and external-refresh ENOMEM remain retained.
The [frequency-prior four-owner exit](tasks/s1.3-source-selection-readiness.md#frequency-prior-final-qualification--four-selected-owners)
now passes its selected GNU fixture gates on 436-input `3c8ae8f1...`: 509 ordinary/
509 optimized tests, 98 doctests and 260 coverage tests. All four line gates and
699 generated variants reconcile: 424 caught, 271 compiler-unviable, four exact
reviewed equivalent misses, no timeout or unresolved survivor. Equivalents earn
no kills. External 2+18 and validation alternatives retain explicit source-scoped
joins. The final read-only union pins corrected envelope-reader code separately
from frozen native inputs; its original failed invocation remains incomplete.
The task owns exact results, generation limits and publication metadata joins.
Neither a complete controller nor Windows/native/product qualification follows.

**Address-round selected host checkpoint, 10 November 2026:** the same engine
verifier adds `--profile address_round --subject all`, with `--lane coverage`,
`--lane enumerate` or `--lane mutation`, full tool admission, the explicit admitted
vendor and a fresh external output. `policy/address-round-analysis.json` binds
the historical selected ordinary receipt, exact host test identities and protected inputs;
mutation execution requires both reviewed complete descriptor inventories. The
[existing task's selected exit](tasks/engine-transport-pilot.md#selected-address-round-host-gates--10-november-2026)
records the historical v9 exit. The
[expanded direct-handler exit](tasks/engine-transport-pilot.md#direct-handler-selected-host-gates--10-november-2026)
now binds ordinary-v11: 178 ordinary/178 optimized tests, 69 doctests, 373/393 and
51/51 executable lines, and all 67 variants: 33 semantic catches, 34
source/compiler-unviable, no survivor, timeout or exclusion. Coverage-v5 and
mutation-v4 pass separately. The exact R47 cutoff section earns zero credit and
requires its separate actual-writable semantic cause; native/resource/cleanup
failures remain fatal. The original v3 campaigns remain incomplete. All 147
Python controls pass; no whole-engine or native pass follows. The role keeps one
worker/test thread, 5/4-GiB free-space
reserves and a 768-MiB aggregate owned-output bound checked before/after commands.
These samples are not a continuous quota or peak measurement. Constructor/Garde
and lifecycle generation limits, actual handler alternatives and remaining
native/product evidence stay explicit in that task.

**Historical admission is closed after the Core continuation:** the retained
address-round policy deliberately keeps its exact earlier candidate and helper
bindings. Current shared analysis/manifest and Core inputs have changed, so its
admission rejects this later tree before execution. The recorded two-owner
results remain historical; the commands above require a newly reviewed complete
binding before another run. Do not repin old receipts or interpret unchanged
Engine source as a new whole-candidate pass.

Its additive `verify-core-analysis.py --subject frequency_prior` role uses
`policy/frequency-prior-analysis.json` and `--tool-admission-profile stable-core`.
The separate `baseline`, `enumerate`, `contracts`, `coverage` and `mutation`
lanes retain current source/helper/tool/vendor custody. Pending policy bindings
start no session. Enumeration lists all four owners without qualification credit;
mutation requires all four reviewed inventories before any selected campaign.
Use `--cohort-id frequency_state`, `frequency_numeric`, `phase_plan` or
`rate_delivery` for a complete owner, then `--lane cohort-union` with all four
`--cohort-receipt` paths. Each campaign retains the 512-variant cap and the final
join rechecks raw outcomes and full baseline identities; no favorable partial
cohort replaces the union. Per-file 90% coverage/95% mutation, ten outer/one inner
mutation workers and the five-GiB floor remain. External contracts select two
legal consumers and eighteen intended compiler refusals, including the unchanged
finite-phase set. These configured entry points supply no unexecuted pass.

The current [baseline-feedback checkpoint](tasks/s1.3-source-selection-readiness.md#frequency-feedback-source-integration--10-november-2026)
uses the additive `--subject baseline_feedback` selection in that same
verifier with `policy/baseline-feedback-analysis.json`. It retains the four owners
above and adds `chart`; the historical four-owner role and receipts stay separate.
Its actual ordinary roster is 545 tests plus 103 doctests; selected coverage uses
323 library/frequency/phase/rate/chart tests. Freeze the complete current helper
closure before admission, run `baseline` then complete `enumerate`, and bind all
five actual inventories before contracts/coverage and whole-owner mutation.
The external registry adds five intended checked-map/completion/borrow refusals
to the existing controls, retaining two legal consumers and 23 negative cases.
Keep the existing per-file gates, ten mutation workers and finite resource bounds;
five complete `--cohort-receipt` paths are required for its final `cohort-union`.
Preparation and ordinary GREEN establish no unexecuted selected-gate pass.

The additive [H02 preparation role](tasks/s1.3-source-selection-readiness.md#principalcombination-h02-preparation-and-discovery--17-november-2026)
uses `verify-core-analysis.py --subject principal_combination`,
`policy/principal-combination-analysis.json` and `--tool-admission-profile stable-core`.
Its explicit `inventory`, `baseline`, `enumerate` and `coverage` lanes reuse the
configured isolated Session and exact source/tool/vendor admission. Initial
discovery alone accepts the explicitly empty pair of test rosters; all later
lanes require the complete measured ordinary/doctest identities. Current
preparation passes724 baseline and612 coverage cases, both90% per-file line
gates, and complete228/231-variant listings. Main keeps both admission flags
false; `contracts`, `all` and `cohort-union` stay closed. The private `mutation`
branch additionally requires actual current baseline/coverage/enumeration and
source-local compiler evidence, rechecked at the campaign effect. Its strictly
admitted debug0 change appends only private dev/test debug-information settings
through the existing sealed vendor-only configuration; it changes no assertions,
overflow checks, Rust flags, ordinary/coverage or shipping profile. No other
role, including KE, inherits that permission.
The [completed H02 checkpoint](tasks/s1.3-source-selection-readiness.md#h02-final-selected-qualification--17-november-2026)
records all459 variants and separate source-bound report-only adjudication of
one exact equivalent. Original empty-E/native2 failure remains retained; E has
zero kill credit. Both adjusted95% gates pass within that GNU fixture scope.
The six-worker/zero-extra-token policy and512-per-file/1,024-listing bounds remain;
fresh source/role admission is required before another campaign.

The pure fixture core uses [verify-core-analysis.py](scripts/verify-core-analysis.py)
and [time-core-analysis.json](policy/time-core-analysis.json). Its recorded
six-owner checkpoint covers regression, residuals, normalization, history, runs
and selection. The [S1.3 record](tasks/s1.3-source-selection-readiness.md) binds
501 exact generated variants and the three separately reviewed
[selection equivalences](tasks/s1.3-selection-equivalences.md); actual missed
outcomes are required before adjustment. The
[S1.2 concurrency record](tasks/s1.2-regression-readiness.md#user-requested-mutation-concurrency-trials-30-october-2026)
records the qualified ten-worker regression pilot and failed lower-limit trials.
That historical Core profile selected ten outer workers, isolated mutant targets,
an intended inner Cargo/test slot and a fixed 512-task sandbox limit. Apply the
current jobserver correction above before repeating it; retain its actual receipts.
Other invocations retain 128; this changes no shipping compiler flags, NTS job
limit or quality threshold. Core coverage explicitly uses
`-- --test-threads=1` to keep libtest progress from interrupting strict counter
records; the current Core analysis policy selects six compile jobs separately
from its one-thread coverage and ten-worker mutation limits. Other wrappers
retain their declared policy. The 180 checkpoint profile/accounting controls
passed. The S1.3 record preserves the original failures, native 501-variant
execution and read-only reconciliation, serialized coverage and history-only
ASan-enabled semantic fuzz controls. The 4,096 healthy callbacks and intended
published-report assertion establish bounded input delivery and semantic failure
propagation. No matching address/lifetime detector control or real leak control
was located for this profile; ASan detection and leak freedom remain unqualified.
Its 31 October host-fixture checkpoint also records the configured
workspace and optimized checks. Follow the exact candidate and scope in those
receipts; neither tool admission nor these pure
fixtures establish production, native Windows or release qualification.

**Current engine analysis — 7 November 2026:** the existing wrapper selects
`--subject library`, `cli`, `measurement`, `relative` or `all`. `--lane enumerate`
lists only the selected owners and supplies no campaign pass. Collect and bind
the complete reviewed inventories required for all four policy owners, then use
`--lane all` for sequential coverage and mutation
on one full-profile source/tool snapshot; `--subject all` selects all four files.
Explicit vendor and fresh external Linux output remain required; failed coverage
or final custody prevents qualification. Each changed critical owner retains its
own90% line/95% viable-mutation gate; no favorable aggregate replaces it.

The [bridge final qualification record](tasks/engine-transport-pilot.md#common-run-reference-bridge--final-qualification-and-next-action)
closes the selected library/relative exit on376-input `46513296...`: ordinaryv6
passes compiler/Clippy,134 ordinary/135 optimized tests,64 doctests, rustdoc,
CLI export and unchanged bookends. Library coverage is861/895 lines;211 variants
are95 caught,114 unviable and two exact equivalent misses, zero timeouts
(raw95/97, adjusted95/95). Relative coverage is179/182;58 variants are36 caught
and22 unviable, with no misses/timeouts. Equivalences receive no kill credit.
These GNU-hosted observations are reused after reviewing unchanged compiled
inputs, locked features, vendor and tool bytes across the latest pull; they are
not a newly executed whole-candidate pass. Fresh two-package Windows-target
compiler/Clippy checks pass with unchanged bookends; no link or native Windows
qualification follows. Next use the existing production-normalization/conditioning
contract, with its actual receiver still fixture-only.
The [two selected numerical owners](tasks/s1.2-regression-readiness.md#exact-rational-seconds-final-qualification--two-selected-owners)
qualified their prior `cb2925bb...` scope on7 November; their scores do not transfer
to other owners. Historical policies/receipts and the inert168-input
constructor role retain their original scopes. No threshold, worker/process
budget or native gate changes.

**EP3 WSL source exit, 11 November 2026:** the private protected-datagram adapter
is integrated under the [existing Engine task](tasks/engine-transport-pilot.md#ep3-wsl-source-exit--11-november-2026).
Current candidate `c5a663d4…` passes 285 ordinary/285 optimized tests, 69 doctests,
both-target static checks and all nine selected executable-line gates. Complete
discovery contains 343 descriptors. Current exact inventories are admitted with
ten mutation workers; eight freshly reviewed ledger classifications receive
zero kill credit and must match actual current raw survivors. Association,
handoff, request, ledger and response have scoped file gates; association uses
explicit source-file-specific reuse. Core, process, fault and datagram file
gates remain open for native-inactive or unviable-generation limits. Preserve
all native/full-critical-scope obligations and original incomplete raw receipts.
The following EP2 counts and signed historical review retain their earlier scope.

**Typed TLS failure continuation:** the [existing Engine task](tasks/engine-transport-pilot.md#typed-tls-failure-projection--implementation-in-progress)
records its exact historical 288-test/110-KE baseline, 69 doctests and nine passing
GNU line gates. Fresh discovery contains 368 production variants after excluding
only test-helper generation through equivalent test-module cfg attributes.
The changed Core/fault campaigns account for all 105 variants at ten workers;
their 23 Windows-only survivors keep both 95% file gates open, with zero
exclusion credit. Current Windows classifier tests have not executed: native
preflight stopped below the 2 GiB host-RAM floor. Earlier native receipts retain
their earlier source scope. No retry, Core eligibility or provider adoption follows.

**EP4 receiving-owner continuation, 12 November 2026:** the
[same task](tasks/engine-transport-pilot.md#ep4-receiving-owner-interface-freeze--source-preparation-only)
records preceding candidate `bdc34dd4fd64fd4f084065098eb82f279d27145ea5afe1f18ebcebb0f161b591`:
296 ordinary/296 optimized tests (118 KE), 69 doctests, both-target static checks
and all nine selected GNU line gates pass. Fresh discovery contains 378
production variants; exact inventory and eight conditional E records have been
independently reviewed and rebound. Current ledger mutation passes: 95 caught,
42 compiler-unviable and eight zero-kill-credit reviewed equivalents across all
145 variants, with no timeout or unresolved survivor. Datagram's 36 variants
account as 12 caught/16 unviable/eight native-inactive survivors; the entrypoint's
80 account as 37 caught/38 unviable/five native-inactive survivors. Their 95%
file gates and broader native/critical scope remain open. The first ledger
campaign exposed a genuine private-helper
test gap; its expanded regression has exact isolated-mutant RED and unmodified
GREEN. No ninth equivalence was added. A direct nested-runtime wrapper control
remains the next bounded source follow-up. The new completion/owner guard and
retirement controls confer no
Core eligibility, repeated-work permission or native Windows qualification.

The completed guard-control checkpoint is
`4ee5d703f5f94f1905945ab3f105bb2dfd0d15fa10202f17a965b20980ed6ffa`.
Only the datagram test file changes: five new controls retain all prior cases.
Development discovery finds 301 ordinary/123 KE tests; all 29 datagram tests and
both-target Clippy pass. The final helper-bound baseline passes 301 ordinary,
301 optimized and 69 doctests with both-target static checks. The complete
selected campaign accounts for all 378 variants: 207 caught, 132 unviable,
39 survivors and no timeout. Eight survivors are exact ledger equivalents;
31 are native-inactive paths. Five file gates pass; entrypoint/fault/datagram
remain below 95% and process is unscored with no viable generated fault.
Overall qualification remains false. Use the existing separate baseline and enumeration, then combined
`--lane all --subject all` coverage/mutation after exact inventory review;
`all` does not include the compiler/Clippy/optimized baseline. Preserve budgets,
thresholds and the open native/critical scope.
The reviewed collector retains a complete all-compiler-unviable file as an
unscored failed row only under explicit deferred mode, collects later owners,
then rejects the aggregate. Null scores grant no percentage or qualification.
KE binds the shared regression source in its exact 38-input helper/test set;
148 shared and 96 wrapper controls pass. Other invalid evidence remains an
immediate stop.
Both independent raw reviews validate the final source/tool/reference bookends
and all descriptor/failure/roster joins. The task owns exact counts and current
generation/native gaps; this completion of selected accounting lifts no hold.

The connected recovery candidate `b8741e48` advances beyond that checkpoint:
586 product inputs, forty closed source/helper pins and 323 ordinary Engine
tests, including 145 KE cases. Separate full baseline passes 323 ordinary,
323 optimized and 69 doctests with both-target checks. All ten selected GNU
owners pass the unchanged 90% file-line gate; the fresh catalogue has 461
variants. Review the complete catalogue before admitting mutation. Use existing
single `--subject` cohorts when needed to retain the 512 aggregate and
1200-second campaign caps, ten workers and unchanged timeouts/thresholds.
The same eight ledger E entries now have fresh descriptor/caller/proof bindings;
only matching current missed outcomes may be excluded, with no kill credit.
The final helper-bound baseline captures 599 inputs; earlier E0 coverage and
non-ledger outcomes retain their original metadata scope and require explicit
reconciliation. Public execution stays one-shot, and native/product gates remain
open. Complete current selected accounting is 461 variants: 263 caught,
156 unviable and 42 missed, with no timeout. Eight exact ledger E receive no
kill credit; 34 native-inactive misses and the process generation gap retain
open gates. The existing Engine task owns the actual qualification results
and metadata-scope reconciliation; this is no whole-Engine qualification.

**Published cutoff-control source checkpoint, 12 November 2026:** candidate
`0aa75da8` passes its separate 348 ordinary/348 optimized/69-doctest baseline and
all eleven GNU 90% file-line gates (recovery 522/545). The complete 561 typed
variants and diffs are reviewed; the test-only checked-control seam generates no
variant. Existing constructor/Garde/process/native generation gaps remain open.
Fresh recovery 106 = 74 caught + 27 unviable + five missed remains failed. Fresh
ledger 166 = 112 caught + 45 unviable + nine missed has nine exact independently
reviewed equivalents: raw 92.56% and native exit 2 remain recorded; existing
accounting gives adjusted 112/112 with zero added kills. This is a data-only
post-execution disposition, not a rerun or changed raw result. Other owner outcomes
retain their original source scopes. Use exact single-subject cohorts, ten
workers, the 512-mutant/90-second build/60-second test/1200-second cohort limits
and unchanged 95% gate; all 561 still exceed one cohort's cap. The Engine task owns
raw receipt/adopted-metadata identities, remaining critical/native gates and the
subsequent invocation-level stop/completion source child. No parent pass follows.

**Predecessor invocation-stop source, 12 November 2026:** Rust `008583ad` passes
its fresh seven-command WSL baseline: 368 ordinary, 368 optimized and 69 doctests,
format and GNU/MSVC static checks. Development executes all 190 KE cases,
including actual successor/preparation stop and direct recovery-helper controls.
The verifier retires only
validated closed GNU debug before release and release before docs under the
unchanged cap; Windows metadata and raw results remain. Fresh coverage passes
all eleven GNU 90% file-line gates. Enumeration lists 575 variants, including
114 for the changed recovery owner. Exact fault replays and complete recovery
accounting catch all three former GNU gaps: 79 caught, 31 compiler-unviable and
four Windows-only misses. Independent causal classification is complete;
raw 95.18% leaves the custom gate and native qualification incomplete. The earlier seven
`261fa73d` cohorts account for 495 variants with 28 misses;
their exact generated results and eleven-file coverage retain historical scope.
Fresh current ledger accounting retains raw 112/121/native exit 2 and separately
adopts the exact nine reviewed equivalents for adjusted 112/112, with zero added
kills and explicit proof/helper/policy custody. Eight workers and unchanged
90/95 gates remain selected, with only that exact predecessor E9 disposition; campaign
admission is closed after the completed cohort. The earlier
ten-worker interrupted attempt remains incomplete. David authorized WSL cleanup
and continuation: 16.61 GB of closed caches and obsolete evidence are deleted,
with current inputs protected. Windows/native, whole-worker and parent
qualification remain separate. Existing Engine task owns exact receipts/scopes.

**Current whole-invocation worker, 12 November 2026:** the private ordinary-thread
owner retains actual join custody. Predecessor `2c14e665` passes format, GNU/MSVC
Clippy and 383 ordinary/383 optimized/69 doctest cases, including all 205 KE
cases. All twelve GNU 90% file-line gates pass; job.rs covers 191/208 lines
(91.83%) after real constructor/contention/poison/fact tests, with unchanged
production denominator. The Engine task owns the prior failed captures and
fixture repairs. The expanded role registers twelve GNU owners, sixteen total
critical files and 45 source/helper pins. Fresh enumeration lists 603 variants,
including 25 job variants. The repeated job cohort accounts for 12 caught,
11 compiler-unviable and two Windows-only misses: raw 85.71% remains failed.
Independent review selected the bounded caller-context facade correction before
Core execution. Current `d88de086` passes 386 ordinary/386 optimized/69 doctest
cases and GNU/MSVC static checks; all 208 KE cases execute. Three isolated faults
reach their named assertions and healthy controls pass before/after. The role is rebound to its
593 files and 45 pins with E[]. All twelve GNU 90% line gates pass; the fresh
604-variant inventory is rebound. Independent review admits only the complete
92-entry `ke_core` cohort (the NTS-KE control module, not `time-core` integration).
It records 38 caught, 49 unviable, five Windows-only misses and no timeouts;
independent causal accounting is complete. Raw 88.37% leaves the gate open and
execution is closed. Review before further single-owner admission.
The current job cohort separately records 12 caught, 11 unviable and two
Windows-only misses. Before more campaigns, the existing task's bounded provider
constructor card now records observed RED/GREEN on `1b22ba32`, all 211 KE cases,
GNU/MSVC static passes and four intended E0382 ownership rejections with legal
neighbors. Fresh source review finds no remaining constructor bypass. Its
configured compiler lane and full baseline pass in that exact scope. Coverage
refuses `job.rs` at 89.30%; the existing task adds a tests-only actual-worker
duplicate-record case on `82c189a6`, with its full baseline passing. Current
`8ea89e2d` adds the default-refusal case: 391 actual coverage tests (213 KE)
pass, but `job.rs` remains 193/215 (89.77%). Current `a729516e` adds the
GNU-only actual Builder-refusal selector and case after its bounded capability
observation. Focused healthy/refusal/causal-fault controls pass with exact
restoration; all 115 affected Python controls pass. Its expected 392/214 roster
and current source/helpers are rebound with campaigns closed. The subsequent
collector ownership cleanup on `9836e95f` passes full 392 ordinary/392 optimized/
69 doctest baseline and GNU/MSVC static checks. All twelve GNU 90% file-line
gates pass, with worker 201/221 (90.95%); fresh discovery lists 604 descriptors.
The complete three-entry process cohort has independently reviewed outcomes:
one caught, two unviable, no survivors/timeouts/exclusions. The complete job
cohort records 10 caught, 11 unviable, two unresolved Windows-only misses and no
timeouts/exclusions: 10/12 viable (83.33%), below 95%. Its one fixture-sensitive
catch adds no product credit. Campaigns are closed, E[] and all twelve catalogue
identities retained. Their mechanical binding admits no other cohort; ten
cohorts, macro/generic/native and broader gates remain open.
The subsequent owning protected-history slice on `964a9573` passes the current
400 ordinary/400 optimized/69 doctest baseline, GNU/MSVC static checks and all
twelve GNU 90% file-line gates (worker 211/231). Current 607-descriptor discovery
is independently reviewed and mechanically bound with execution closed and E[].
The 14 history ownership/privacy compiler controls now pass under the exact
`--profile ke_association --lane contracts --subject ke_job
--tool-admission-profile stable-core` selection. The six existing `ke_process`
controls also pass in the current regression run. The independently reviewed
KE-only operational fallback now requires six mutation workers; all 274 affected
Python tests pass. Series worker policy, inner Cargo one, ordinary build six,
all time/storage/quality limits and catalogue identities remain unchanged.
Both selections preserve strict intended diagnostics and source custody.
Retain constructor/generic/field-transfer/ordering and Windows gaps; no current
whole-set mutation or broader/native gate is passed. The first current process
cohort separately classifies one caught fault and two build-only unviable cases,
passing its generated GNU 1/1 viable gate. The fresh six-worker 92-entry KE-control
cohort is fully classified: 38 caught, 49 unviable, five Windows-only GNU misses,
zero timeouts/exclusions. Raw 88.37% leaves its 95% gate incomplete. The next
29-entry association cohort passes its generated GNU gate with 27 caught,
two compiler-unviable and no misses/timeouts/exclusions, 27/27 viable. Its
constructor/preview-order/latch and other generation gaps remain open. The next
handoff/request cohorts pass their generated GNU gates at 7/7 and 3/3 viable,
with two/three unviable and no survivors/timeouts/exclusions. Ordering, field/key
transfer, closure/generic and wiping alternatives remain open. The 27-entry fault
cohort is fully classified: two caught, seven unviable, 18 Windows-only GNU
misses, zero timeouts/exclusions; raw 10% remains below 95%. Six cohorts and
native/parent gates remain; no predecessor outcomes transfer.
The corrected host observer treats max-counter reclaim activity as informational,
keeping OOM, PID-limit, ownership/observation loss and cleanup failures fatal.
Four current controls pass; one full trial completes in 442.89 seconds under
the unchanged three-GiB/512-MiB/512-task envelope, with confirmed cleanup.
This resource result supplies no mutation/native pass. Execution is closed at
role `fc095160…adc32`; all time/storage limits, thresholds and E[] stay unchanged.
No native job is adopted by this source card; broader gates remain open.

**Provider claim compiler contracts, 13 November 2026:** the same verifier now
adopts the exact `--profile ke_association --lane contracts --subject ke_process
--tool-admission-profile stable-core` selection. Supply the admitted Root
`--vendor-dir` and a fresh external Linux `--output-dir`. Only the fixed
`ke_process` and `ke_job` contract subjects and stable role are admitted; others
refuse before Session creation. This lane keeps original
source immutable and seals one private package copy per specimen; it restores
that copy exactly before final custody checks. One shared 300-second budget
covers six metadata commands: GNU component/MSVC Native constructors, each with
legal once-use and E0382 overlap/after-drop rejection. No Windows executable is
linked or run. The Cargo adapter checks exact package/target/primary-span causes
through the unchanged rustc matcher, validating only the known noncausal explain
tail separately.

The configured lane passes all six controls on `1b22ba32`, with 115 Engine and
149 shared-tooling Python controls passing. Its scoped
`provider_claim_contracts_passed` is true; all broader qualification flags remain
false. The existing task owns exact receipt, source identity and the subsequent
full baseline/coverage/mutation continuation. Source-only move rejection does
not establish actual Native origin, CNG shutdown or service completion; the
separate behavioral and native owners retain those obligations.
The later protected-history checkpoint adds the separate fourteen-command
`ke_job` lane: legal GNU/MSVC moves/borrows and intended Copy, Clone,
double-consumption and private-field refusals on the actual completion/history
types. Current receipts pass all fourteen history and all six provider controls;
only each lane's selected scoped flag becomes true after restoration and final
bookends. The failed first raw-construction probe is retained as incomplete:
two unnecessary `Arc` qualifications accompanied E0451. Correcting the probe
to use the existing import preserves the strict matcher. No product Rust change
or native execution follows. The three separate behavioral sensitivity controls
also pass in thirteen selected commands (ten healthy, three intended assertion
failures), adding zero generated kills. Their independent chart oracle is at
the replacement component; retain the worker-witness limitation. Exact receipts
and scope belong to the existing task.
Complete affected mutation gates on these bytes; inherit no predecessor
E9 disposition or native/parent pass. The latest cleanup retires old raw replay
bundles/vendor caches and superseded compilation/profile targets; current inputs,
results and actual Git worktrees remain protected in the existing task record.
Reuse source-bound current baseline/coverage/catalogue evidence while its
relevant identities remain unchanged; after source changes use the commands
below with fresh external output. Review complete generation before admitting
a bounded single-owner mutation cohort. Eight mutation workers and all existing 90/95,
time and storage limits remain. Windows-target checks execute no native tests.

**Managed laboratory KoD analysis — 15 November 2026:** the Engine verifier's
fixed `--profile source_policy` role selects exactly `source_policy.rs`, `lib.rs`,
`session.rs`, `series.rs` and `address_round.rs` on the default feature graph.
It reuses the existing stable-core Product sandbox, Session custody, coverage,
enumeration and mutation accounting. It is separate from the historical KE role
and supplies no protected/NTS, native or production qualification.

After current candidate/helper/manifest/roster admission, select `--lane baseline`,
`enumerate` or `coverage`, `--subject all`, `--tool-admission-profile stable-core`,
an explicit admitted `--vendor-dir` and a fresh external `--output-dir`:

```sh
python3 -B scripts/verify-engine-analysis.py --profile source_policy --lane baseline --subject all --tool-admission-profile stable-core --vendor-dir /absolute/admitted-vendor --output-dir /absolute/new-kod-baseline
```

The role preserves 90% executable lines and 95% per-file viable mutation. Its
current six mutation workers use zero extra shared jobserver tokens, one inner
slot per worker, and unchanged finite time/process/storage controls. Listing
admits at most 512 descriptors per owner/2560 total; a campaign still admits at
most 512, so a larger union needs separately bounded owner cohorts. The policy
starts closed with no equivalence exclusions; no mutation starts until all five
complete inventories and generation gaps receive independent review. Baseline
and current line results, if executed, retain their own identities and scope.
The [existing Engine task](tasks/engine-transport-pilot.md#five-owner-kod-qualification-admission--15-november-2026)
owns actual disposition, first failures, cumulative budget and remaining exits.

**Observed resource distinction — 17 November 2026:** this role's retained
resource reader accepts at most4 GiB of sampled cgroup memory, including charged
file cache. A6 GiB outer `MemoryMax` alone does not establish that condition. The
[provenance checkpoint](tasks/engine-transport-pilot.md#provenance-qualification--four-current-owners-and-one-reused-owner--17-november-2026)
retains a complete but unqualified series attempt whose six samples exceeded
4 GiB. Its source-identical, fully charged retry added `MemoryHigh=3G`, keeping
the same6 GiB hard maximum,512 MiB swap, six workers, timeouts and4 GiB reader
criterion. All retry samples passed; the peak was3.00 GiB. The soft threshold
was exercised; it is not a hard3 GiB guarantee or proof that cache caused the
earlier peak. Preserve actual sampler admission, failed attempts and original
clocks rather than substituting the outer limit or automatically copying a lease.

**Historical KE Request admission, 17 November 2026:** the existing
`--profile ke_association` reader now requires479 complete ordinary identities,
including234 KE cases;75 doctests retain their separate roster. The
[admission record](tasks/engine-transport-pilot.md#ke-request-profile-admission-complete--17-november-2026)
binds605-input `a35b710d…`, all48 role inputs and633 reviewed descriptor identities,
with a fresh exact Request6 source listing. Main campaigns remain false and E
empty. Use the maintained subject-specific coverage/mutation lanes under a
separate admitted lease; no H02 debug0 setting or historical metric transfers.
The owned launcher must expose the installed hash-pinned analysis extensions in
its explicit PATH; installed bytes alone do not establish process discovery.
Strict resource sampling, original failures and cumulative costs remain recorded.
The [selected Request metric exit](tasks/engine-transport-pilot.md#request-final-selected-gnu-qualification--17-november-2026)
now records96% line coverage and3/3 viable generated variants caught (6 total,
3 compiler-unviable, E0), with a complete479+75 baseline. The first observer
freshness failure is retained. The admitted keeper recipe isolates bulk tool
admission/execution/analysis in a same-cgroup child and accepts only bounded compact
results after actual reaping; strict2-second observation and all resource caps
remain. This changes no product runtime, shipping profile or native authority.
The unchanged Fault owner still has18 Windows-inactive GNU survivors; do not
repeat that GNU mutation cohort without a concrete changed hypothesis or turn
the inactive code into equivalences. Existing native owners retain that exit.

**Current GNU KE development binding — 18 November 2026.** The
[plain reply cutoff checkpoint](tasks/engine-transport-pilot.md#plain-reply-final-processing-cutoff--w11-w01)
binds `7e62ffe4…`, 540 EP1 cases per mode and 90 doctests.
Its exact source passed development and the configured reader controls.
The campaign remains closed.

**Preceding capture-span development binding — 18 November 2026.** The
[capture-span checkpoint](tasks/engine-transport-pilot.md#checked-application-capture-span--18-november-2026)
binds `242754b8…`, the same 538 EP1 cases and 90 doctests. The
current source passed development and the separate measurement line
observation. Historical native and mutation receipts keep their product
identities. The current campaign stays closed.

**Preceding joined DENY role — 18 November 2026.** The
[joined DENY checkpoint](tasks/engine-transport-pilot.md#joined-protected-deny-and-datagram-observation--18-november-2026)
binds `70ae31df…`, 54 role inputs, 538 GNU EP1 cases and 90 doctests.
All 376 readers and 13 line gates pass. Enumeration is complete, campaigns
remain closed and the same product completed 267 scripted Windows cases.

**Preceding retired DENY role — 18 November 2026.** The
[retired DENY checkpoint](tasks/engine-transport-pilot.md#retired-protected-deny-decision--18-november-2026)
binds `9ffd1276…`, 54 role inputs, 535 GNU EP1 cases and 90 doctests.
The role requires the five mixed-receive and exact-effect cases. All 376
readers and 13 line gates pass, and enumeration contains 746
descriptors. Campaigns remain closed. The same product completed 264
scripted Windows cases.

**Preceding same-association role — 18 November 2026.** The
[same-association successor](tasks/engine-transport-pilot.md#same-association-authenticated-successor--18-november-2026)
binds `76025b08…`, 54 role inputs, 530 GNU EP1 ordinary cases,
and 90 doctests. The closed role requires the two new exact successor
cases and the earlier managed controls. All 376 readers and 13 line
gates pass. Complete enumeration contains 735 descriptors.
The current campaign remains closed. All 259 selected scripted Windows
cases passed on the same product.

**Preceding pending-request role — 18 November 2026.** The
[pending ownership checkpoint](tasks/engine-transport-pilot.md#protected-pending-request-ownership--18-november-2026)
binds `e0da4ede…`, 54 role input digests, 528 EP1 ordinary cases,
90 doctests and all eight managed protected case identities.
All 376 reader checks and 13 selected GNU line gates pass. The current
catalogue contains 730 descriptors. Main campaigns and equivalences
remain closed pending descriptor-specific qualification. All 256 selected
scripted Windows KE cases passed on this same product.

**Preceding managed protected role — 18 November 2026.** The
[managed protected checkpoint](tasks/engine-transport-pilot.md#managed-protected-endpoint-lease--development-and-line-checkpoint--18-november-2026)
binds `d07d01b8…`, 54 role inputs, all 528 EP1 ordinary and 90
Rustdoc identities, including eight managed protected cases. The actual
376-reader selection and 13 selected GNU line gates pass. The catalogue
contains 722 descriptors. Main campaigns and equivalences
remain closed pending current descriptor-specific qualification. The
[scripted Windows child](tasks/engine-transport-pilot.md#scripted-windows-ke-child--18-november-2026)
records 66 runner controls, an exact 17-step MSVC build and
256 scripted Windows KE cases. Genuine provider qualification remains open.

**Preceding selected GNU ledger role — 18 November 2026.** The
[selected GNU ledger checkpoint](tasks/engine-transport-pilot.md#selected-gnu-ledger-mutation-qualification--18-november-2026) binds `fc7e4dea…`,
54 protected role inputs, 520 EP1 ordinary and 90 doctest identities.
The 376-reader selection and 13 GNU line gates pass. The current
692-descriptor catalogue includes the completed selected ledger run.
The current exact ledger exclusion set retains the raw native exit and
only adjusts the denominator. Public mutation admission stays closed.

**Historical EP1/EP2 initial source analysis, 11 November 2026:** the same
[Engine verifier](scripts/verify-engine-analysis.py) has the exact
`--profile ke_association` [role](policy/engine-ke-association-analysis.json).
Select `--lane baseline`, `coverage` or `enumerate`, `--subject all`,
`--tool-admission-profile stable-core`, the admitted Root vendor and a fresh
external Linux `--output-dir`. The actual Engine package and
`ke-association-prototype` feature use the Root lock; the UI is not compiled.
Baseline checks format, Windows-target source compatibility, 261 entered GNU
cases (83 KE), full GNU Clippy, 261 optimized cases, 69 doctests and Windows
Clippy, with warnings denied. Windows checks neither link nor execute a product.
Coverage selects eight GNU owners at the unchanged 90% per-file line gate.
All twelve critical owners remain registered; the four other owners, native
paths and complete product qualification retain their separate open gates.

Complete current discovery contains 283 descriptors, including 124 for the
request ledger and 44 for the response reader. Reviewed source-bound inventories
are required before `--lane mutation --subject ke_ledger` or another exact
subject; mutation uses ten workers and the unchanged 95% adjusted threshold.
[Eight manual equivalence records](tasks/engine-ke-association-equivalences.md)
are tied to the complete candidate, exact source, typed descriptors and
independent caller-domain reviews. They receive zero kill credit; raw counts,
raw scores, exclusions and adjusted scores remain distinct. Current outcomes
must still contain each exact missed variant before adjustment. Source, graph,
constructor or integration changes invalidate these bindings. These are ordinary
source reviews, not formal solver work or a native qualification.

The `fixtures` preparation lane runs the existing maintained AES witness under
its actual excluded manifest and sealed Root-vendor subset. Its one entered
generator emits 33 bounded public valid-tag fixtures; the lane grants no Engine,
TLS/exporter, coverage or mutation credit. Its closed-campaign prerequisite is
intentional. The [existing Engine task](tasks/engine-transport-pilot.md#ep2--protected-request-custody-and-s2c-source-contract--11-november-2026)
owns exact results, retained initial failures, scope and next action. New external
privacy specimens remain source preparation in their existing Tool route.

**Historical engine analysis admission, 1 November 2026:**
[verify-engine-analysis.py](scripts/verify-engine-analysis.py) and
[engine-analysis.json](policy/engine-analysis.json) select the engine library and
CLI critical files through the existing **full** tool-admission profile. Use
`--lane enumerate`, `coverage` or `mutation`, `--subject library`, `cli` or `all`,
an explicit admitted `--vendor-dir` and a fresh external Linux `--output-dir`.
Enumeration retains complete descriptors and reports `enumerated`, with
qualification/campaign admission false. Mutation requires reviewed exact inventory
bindings; these are initially empty. The 90% executable-line and 95% per-file
mutation gates remain unchanged. The controller's 24 Python controls pass,
including a demonstrated snapshot-drift RED/GREEN; these are not actual engine
coverage or mutation results. The current [engine task](tasks/engine-transport-pilot.md#s29-engine-analysis-admission-and-cargo-test-layout)
records the isolated API-test layout, Cargo baseline and remaining resource/native
gates. A serial Cargo observation does not establish ten-worker readiness.

The next fixture projection owner and its tests are now source-authored in the
main checkout. That earlier checkpoint's product census is 86 inputs. Its exact 557-variant
inventory is admitted through a complete seven-file cohort plan; the whole union
remains subject to the cumulative reservation and receipt reconciliation. The
configured portable row, seven-file line coverage, all seven mutation cohorts,
consumer contracts and bounded history semantic fuzz passed within the declared
86-input host-fixture checkpoint in S1.3. The repaired merger separately bounds
native receipts to eight MiB while keeping admission cards/plans at 512 KiB.

**1 November lifecycle receipt refinement:** the expanded native report exceeded
that earlier limit. Native core receipts now have a 64 MiB UTF-8 byte cap and a
lossless compact final writer; admission cards and plans retain 512 KiB. Both
roles reject duplicate keys, truncation, symlinks and nonfinite values, including
finite-looking exponent overflow such as `1e999`. Five direct reader/writer
controls pass. A retained 16,393,749-byte failed-campaign report round-trips to
11,315,999 compact bytes with all values and its failed gate preserved; this
executes no native command and changes no raw receipt. The 64 MiB cap covers the
current admitted schema/cohorts and must be reassessed if their shape grows.

The ordinary and optimized portable `time-core` nextest rows compile with six
build jobs after a retained twelve-job linker thread-resource failure. The
current workspace compiler/Clippy/rustdoc rows also use six jobs after the
3 December cold-output resource controls. Other per-owner settings and twelve
runtime test workers are unchanged.
The focused verifier regression passes 75 controls. This changes no shipping
compiler flags, target baseline or toolchain. Mutation profiles retain their
admitted 512-task envelope and must account for both implicit Cargo slots and
additional jobserver tokens through the current correction above.

**Stable-core admission, 1 November:** the current time-core policy explicitly
selects `tool_admission_profile = "stable-core"`. Its native contracts, coverage
and mutation commands therefore require `--tool-admission-profile stable-core`.
Full admission remains the API/CLI default for other consumers. The current S151
inventory card explicitly pins `stable-core` and its listing command also requires
`--tool-admission-profile stable-core`. This exception admits only the canonical
one-owner residuals discovery role, with zero native test invocations and no
campaign. The card/profile, exact subjects and noncampaign fields must match
before a Session starts; the unchanged command guard permits only `--list --json`.
Stable compiler/vendor/source checks, separately sealed cargo-mutants bytes and
final readmission remain required; unused nightly/optional payloads are neither
mounted nor claimed verified by this profile. Metadata-only cohort union uses
its default flag and verifies native receipts' profile against the plan-bound
policy. This changes no compiler flags, tool versions or shared installation.

**Dedicated Kani admission, 5 November:**
`check-analysis.admit_kani_proof()` preserves the complete existing Kani payload
and private compiler inventory, shipping executable/bootstrap checks and pointer
bookends, while returning exactly two readonly Kani roots. Generic admission
choices remain `full`/`stable-core`; generic Cargo/analysis consumers cannot select
this role. The formal runner's explicit `kani-proof` option must use those roots
and the unchanged Kani flags and resource/source controls. Seventy-five focused
Python/runtime tests, including actual Linux namespace visibility and tampering
controls, passed. Native coordinate healthy/three-defect/restored commands and
final admission also passed, with the actual namespace mounts checked. Mean
selected admission was 9.36 seconds over five commands, versus 37.30 seconds for
the preceding full-admission coordinate proof; this is a sequential observation,
not a general benchmark. Exact receipts and remaining math are in the
[current proof checkpoint](tasks/s1.1-time-domain.md#exchange-solver-limit-and-admission-checkpoint--5-november-2026).
No whole-store fallback or shared installation change follows from this profile.

The separate `admit_era_constructor_codegen()` API reuses that complete inventory
and exact two-root mount closure for the closed `era-constructor-codegen-v1`
consumer. Its fixed Cargo-mode `--only-codegen` profile is preparation for the
actual public EraWindow/Garde constructor, not proof execution or generic Cargo
admission. It requires its separately authenticated selected vendor view,
immutable offline project/lock/configuration and ordinary runtime custody. The
proof API's flags and generic `full`/`stable-core` choices remain unchanged.
All 51 admission helper controls passed after this additive API; source/module
comparison confirmed every pre-existing admission definition unchanged. Track
actual compiler execution and generated-code inspection in the
[existing constructor checkpoint](tasks/s1.1-time-domain.md#remote-s21-handoff-and-public-constructor-preflight--5-november-2026).

`admit_era_constructor_model_inspection()` is another closed consumer over the
same complete Kani inventory and two readonly tool roots. Only its fixed bundled
`goto-instrument --dump-c` command, authenticated qualified model copy and
separate ordinary runtime custody are admitted; it grants no generic tool/flag,
Cargo or solver surface. All 53 admission helper controls passed. The
[model-inspection checkpoint](tasks/s1.1-time-domain.md#public-constructor-model-inspection--5-november-2026)
owns actual extraction and subsequent loop/unwind/proof evidence.

`admit_era_constructor_proof()` reuses the same complete inventory for the closed
five-job actual-constructor consumer. Its reviewed Cargo profile retains model
validation, safety checks and sanity, with a provisional unwind of 32. All 55
admission helper controls passed. The first actual healthy job stopped during
GOTO model validation, before any solver result, because padded union member
types disagree with their declared storage types. Do not rerun that candidate
unchanged or infer a constructor proof from codegen or the readable model.
The [constructor proof checkpoint](tasks/s1.1-time-domain.md#public-constructor-proof-checkpoint--5-november-2026)
owns the retained failure, two bounded diagnostic reserves and any separately
admitted verifier repair. The separate private candidate now has the matching
`rustc-dev` component and rebuilt compiler: all 46 binding tests and eight
bounded MEMBER controls qualified, including the intended false-assertion
failure and restored health. That historical 7,130-entry inventory changed only
the compiler. The current private 7,131-entry inventory also contains one exact
copy of its existing LLVM library in the target `rustlib` directory, required by
the nested Cargo/rustc loader. The installed library is 207,996,272 bytes,
SHA-256 `559bc1644a9b1124bf62bf11cb022c8c385cb53dc940893a8a87b44241f9a77d`;
the extension and original entries qualified separately. Constructor compilation
now reaches CBMC; its latest fixed 120-second attempt timed out without returning
checks. The public constructor proof remains incomplete; follow its existing
checkpoint's source-only hold. The follow-on target-refinement and raw-property-ID
driver patches are unbuilt and unadopted; no new driver is installed. The reusable
[compiler repair source kit](tools/formal/kani-padded-union/README.md) belongs in
Git; generated toolchains and campaign outputs remain external. Shared tool installation and shipping
Rust/LLVM policy are unchanged. Runtime admission checks the effective tools and frozen build
provenance without reopening unused compiler-build source/vendors.

The [later full-admission metadata optimization](tasks/s0.1-protocol-comparison.md#full-tool-admission-metadata-optimization--1-november-2026)
keeps those scopes and mounts intact. Inventory names schedule terminal checks;
the existing twelve-worker pool verifies actual types/sizes, symlink identity and
containment, and descriptor-read hashes. Exact membership still precedes hashing.
Two unprofiled sample pairs reduced mean full admission from 58.58 to 40.22 seconds
with identical complete results. The Linux stable inventory was slightly slower;
this is no claim about every profile or total development speed. All 152 selected
admission/caller/runtime controls passed. Historical execution receipts retain
their original checker identity.

The narrower profile hashes the complete pinned stable inventory, validates all
four inventory descriptions, and retains private installation-pointer, policy,
compiler-entrypoint and bootstrap-helper checks. Its five readonly stable scopes
replace the broad analysis-store mount; selected extension tools, vendor inputs,
source/configuration and per-command sealed-tree checks remain. Nightly compiler
or extra-tool-island requests are rejected. Sixteen new controls and 270 affected
regression tests pass, including actual private namespace observations that an
omitted executable is inaccessible and produces no effect. No compiler flag,
toolchain, Rust source, dependency or shipping policy changes in this refinement.

The paired current-candidate coverage sample executes the same 177 tests with
identical six-owner coverage and counter objects: full admission takes 127.94 s
overall/120.98 s in admission, versus 15.40 s overall/8.32 s in admission under
stable-core. This is one sequential profiled pair, not a general development-speed
measurement. Both profiles verify the selected inventory; unused stores are not
mounted in stable-core. Actual selected-profile contracts also pass all 27 native
commands. Source, scope, raw receipts and the comparison's limitations are in the
[current S1.3 checkpoint](tasks/s1.3-source-selection-readiness.md#stable-core-admission-and-current-campaign).
Its 163 controls and retained-native receiving-function check passed; historical
native reports keep their original tool identity and are not a fresh CLI campaign.
The new projection/cohort readers and existing wrapper
and portable controls passed 155 selected controls; 19 selector/runtime controls
also passed. First failures, causal repairs and incomplete portable attempts are
retained in the same S1.3 task. These control results qualify no product behavior.

The subsequent exact-enclosure bridge has a separately qualified 89-input
Linux host-fixture checkpoint in S1.3: portable checks, all eight line gates,
688 native mutation variants at ten workers with zero timeouts, actual CLI
union, ten legal/106 rejected consumers and 4096 bounded history callbacks with
the intended semantic-fault control. The 172 selected wrapper/accounting controls
passed. Four new exact equivalents have independent full-domain proofs; the
quarter-fraction assertion gap was causally repaired, preserving the first failed
campaign and its complete continuation reservation. E counts remain separate
from kills and unviable builds from tests.

That checkpoint used explicit supplemental full-closure checks for the omitted
nonmutation helper; they establish before/after custody under the frozen owner,
not an immutable helper snapshot. The subsequent persistent input-list repair
passed a three-lane boundary RED and 173-control GREEN; the stale aggregate-512
description is corrected too. Old native receipts retain their actual tool revision.
An independent input-copy pilot passed source admission. Subsequent projected-batch
snapshots executed eleven focused native cases while main's accounting advanced;
the main candidate then passed the configured portable row: 254 ordinary tests,
56 doctests and 227 optimized executions. Its genuine assertion RED, first harness
lint failures and independent recipe reconciliation remain in the same task.
The supplementary public validation-result probe also passed with a genuine
healthy control and an isolated callback failure. Multiple prepared source
copies require distinct Cargo target directories and actual compile-origin /
executed-binary observations: the first probe reused a pristine cached binary
and remains incomplete in the task record. The exact 92-input projected-batch
candidate now has a qualified Linux fixture checkpoint: all nine line gates,
717 native variants at ten workers (411 K, 7 M, 299 U, 0 T; E = 7 as a subset of M), nine
138-case baselines, actual CLI union, ten legal/120 rejected consumers and
bounded history semantic fuzz. Current wrapper/helper controls passed 193 cases;
the first diagnostic-expectation failure and explicit continuation remain retained.
History-only semantic
fuzz provides no address/lifetime-detector or leak qualification. Full S1.3/P1,
production, native Windows and release gates remain open.

The main checkout now also contains the bounded stateful
[principal/hysteresis fixture](tasks/s1.3-source-selection-readiness.md#next-principalhysteresis-fixture-31-october-2026).
Its actual constructor RED and first unchanged producer-to-principal GREEN are
retained separately from the 92-input checkpoint. The formatted 96-input candidate
has fourteen principal cases, including genuine private-receiver controls, and
passed the complete portable workspace row: 268 ordinary tests, 56 doctests and
241 optimized executions. Current 96-input coverage passed 147 core tests with
92.56% principal and 95.25% arithmetic line coverage; scoped contracts passed.
Both selected mutation cohorts and the actual CLI union passed all 327 generated
variants at ten workers, with one exact reviewed equivalent disposition. The
[checkpoint record](tasks/s1.3-source-selection-readiness.md#principal-receiver-checkpoint-31-october-2026)
retains both failed campaigns and the one exact reviewed floor equivalence.
Ordinary development uses the configured stable sandbox and the complete used
stable-toolchain inventory; unused optional analyzer stores need no full
admission for that row. The analysis wrapper now checks the unchanged 2 GiB
space floor before expensive admission and again before creating its output;
176 wrapper regression tests pass. Analysis honors six admitted Cargo build
jobs while retaining ten mutation workers with one nested job; other default
callers retain twelve. The existing runner owns the selected checkpoint. Preserve the old nine-owner qualification and its
scope; no current ten-owner qualification is implied.

The current principal campaign also has a qualified private RAM view of the
unchanged analysis payloads at their original logical paths. Complete admission
took 13.68/13.33 seconds through that view versus a retained 63.54-second original
store sample; these limited samples establish no whole-day speed estimate.
The [task record](tasks/s1.3-source-selection-readiness.md#execution-efficiency-correction-during-principal-development)
retains setup costs/failures, exact inventories and the successful corruption,
identity, nested-isolation and owned-write controls. Reuse the four read-only
child binds only inside the private outer namespace, with fresh `/dev` and an
explicit read-only backing-alias bind; keep all existing inner sandbox and
per-command admission checks. The tmpfs view is volatile, uses about 3.7 GB RAM,
and changes no installation pointer or shared configuration.

The [Sandbox CPU/OS probe](tools/windows-sandbox/cpu-os-v3-admission.rs) is a
std-only laboratory diagnostic under W11 §4.19 and build CHECK-19/20/26. Its
reviewed direct-build recipe must pin the source as an extra input and reuse the
admitted compiler, Windows std/SDK, isolation, release profile and workspace lint
flags. Derive its vector from exact `MSVC_FLAGS`, replacing only
`target-cpu=x86-64-v3` with `target-cpu=x86-64` for this prerequisite image.
Run format, Windows-target Clippy, applicable rustdoc and cross-link/PE/import
checks before staging the executable. Require its exact accepted stdout and
guest exit 0 before executing v3 witness images. Embedded finite controls are
not Rust test-discovery counts. This probe supplies no production startup,
installer or effective mitigation qualification; the build task owns those gaps.
All product and AES witness images retain the selected v3 flags.

The bounded [Engine native test runner](scripts/verify-engine-native.py)
has separate `--lane build` and `--lane native` invocations. Build requires the
same explicit admitted vendor, toolchain, xwin acquisition/inventory and fresh
external output arguments as the observer below. It also requires `--test-roster`
with an independently reviewed, bounded JSON prediction bound to the complete
current product, runner/helper hashes, MSVC target and explicit KE feature. The
full sorted library/KE lists, selected KE list and exact code-owned held cases
are frozen with the build; native discovery cannot supply its own expected list.
The ordinary KE lane verifies the single `ke-association-prototype` feature,
the complete product MSVC flags and successful build bookends before staging.
It excludes exactly fifteen `manual_native_tests` and three separately executed
nested cases. Manual cases require their own peer, trust or process controller.
The [power observer](tasks/engine-transport-pilot.md#c461-keep-one-windows-power-observer-for-the-fresh-request--29-december-2026)
requires an isolated ordinary-user process. Report all manual cases as
unexecuted in this lane. Future ignored cases require explicit review.

The separate [C465 observer](tasks/engine-transport-pilot.md#c465-preflight-the-ordinary-user-observer--30-december-2026)
uses `HistoryWatchInput` and `native_supervisor(watch=...)`. An independent
controller must enroll the user and retain all eight original process
results for `validate_history_watch`. The ordinary lane cannot substitute
for this controller.
Discover the complete library exactly and require every selected scripted
case to pass with zero ignored results.
The explicit `--default-cohort` on both lanes selects a separate closed
guard/lifecycle child with empty Engine features (`--no-default-features`). Its
strict independent roster uses `selected_default_tests` instead of KE fields,
contains the complete Windows library names and must select all thirteen exact
code-owned cases, including Windows power-notification registration and close.
The KE and facade selections stay separate. Each default
case executes once with its exact name and all other library cases filtered.
The twenty current observations retain the four-process bound and the
job, stream, handle and event cleanup requirements. The
[19 November resume registration and close exit](tasks/engine-transport-pilot.md#windows-resume-registration-and-close-smoke)
records all thirteen passes after exact 255-name Windows discovery. The
[18 November default exit](tasks/engine-transport-pilot.md#engine-receive-chronology--scripted-windows-default)
records all twelve passes, including the plain KoD receive chronology case,
after exact 254-name Windows discovery. The
[17 November default exit](tasks/engine-transport-pilot.md#current-default-windows-guardlifecycle-exit--17-november-2026)
records 66 portable controls, 17 build checks, actual 219-name discovery and
eleven passed native cases on its exact candidate/host, with the original cleanup
window failure and bounded continuation preserved. It grants no whole-library,
healthy provider/transport, Core-production or release qualification.
The separate `--placement-cohort` on both lanes selects the two fixed plain
application-placement writer cases with empty Engine features. The independent
roster identifies every MSVC library test and the exact pair in
`selected_placement_tests`. Native discovery must match that roster before
each writer case can report one exact success with all other cases filtered.
The same four images, flat process cap, and native cleanup checks apply.
The [placement writer exit](tasks/engine-transport-pilot.md#plain-capture-placement-windows-writer-tests--w11-w01)
records 254 discovered names and both writer successes on the observed host.
The separate CLI integration journey retains its own execution scope.

The KE cohort links the Engine KE
library tests with unchanged v3 flags, plus three baseline-x64 test diagnostics
with the release profile. The native lane requires that build's
`--build-receipt`, a fresh `--native-dir` below the current workspace's Windows
`C:\Users\perso\AppData\Local\NevroTick`, and a fresh Linux `--output-dir`.
It qualifies gate/exit/timeout custody controls, then CPU/OS admission, actual
test discovery and the serial scripted KE cohort. Its ordinary-user supervisor
uses `-File`, locks both images and makes no registry/protection/service/clock
changes. Existing flat modes allow at most four active/lifetime processes;
the six fixed nested test/control modes have a closed six-process ceiling for
exactly three authored processes and at most three System32 console helpers.
Neither limit nor child arguments can be supplied by the request. Bounded process
notifications and handle-bound full-path identities distinguish authored images
from System32 console hosts; missing or unknown identities remain incomplete.
The child PID marker is joined to kernel identity rather than trusted alone.
The flat KE selection excludes three process-global claim tests; three fixed
exact-test modes now execute them separately with their actual descendants.
`scripted_ke_roster_complete` requires every selected case and each of those
three exact observations. `full_native_ke_qualification` stays false.
The fixed KE child/event-reader deadlines are 60,000/75,000 milliseconds;
other modes retain 30,000/45,000. The receiver requires exact integer observations
bound to the selected mode. Requests cannot supply a deadline. The outer
PowerShell invocation remains bounded to 90 seconds, with unchanged process,
event-count, output and cleanup guards. These are verification-workload limits;
they change no acquisition deadline or polling policy.

The deadline observations are a coordinated internal diagnostic-contract update.
Current build/native admission binds the exact product and helper hashes, so an
older helper generation is not migrated or retagged as current evidence. Its
original receipts remain historical. This changes no persisted product or IPC
format and grants no compatibility waiver to those owners.

The opt-in `--facade-consumer` flag on both lanes instead selects the
[V20 production-facade baseline](tasks/engine-transport-pilot.md#v20-production-facade-refusal-source-preparation--15-november-2026).
It attributes normal Windows Engine/Tokio libraries from Cargo JSON and links
the fixed `engine-facade-consumer.rs` with product v3 flags. The four-image
bundle replaces libtest with that consumer; its two modes admit only missing
arguments and entered-runtime refusal before provider effects. No independent
test roster is claimed for these fixed cases. Exact diagnostics, exit 2/1,
empty stdout and the same process/token/CPU/cleanup controls are required.
Only `facade_refusal_cases_complete` can complete; scripted/full-native flags
remain false. The later [V23 cross-build](tasks/engine-transport-pilot.md#v23-facade-cross-build-accepted-windows-ram-hold--15-november-2026)
passes its actual 20 build steps; Windows preflight refuses below the RAM floor,
before any test process. Native evidence and four fault classifications remain
open. It supplies no mutation score or provider permission. Default libtest behavior and its roster
remain required; changed helper hashes require fresh admission before reuse.
The [V22 producer correction](tasks/engine-transport-pilot.md#v21v22-real-facade-build-and-manifest-alias-repair--15-november-2026)
requires the admitted physical vendor when reading normal artifacts: a crate
name comes from its exact manifest, including overrides such as
`rustls-webpki` → `webpki`. Its 45 controls and retained real Cargo metadata
pass; V23 subsequently completes consumer lint/link/PE, while native observations
remain open.
The [V24 source-only child](tasks/engine-transport-pilot.md#v24-exact-windows-fault-preparation--15-november-2026)
implements the closed `prepare-facade-faults` lane for four exact retained Windows
faults. It requires `--raw-outcomes` pointing to V19's original outcomes beside
its four raw diffs and a fresh external `--output-dir`. No vendor/toolchain,
compiler or Windows invocation belongs to preparation. Product source stays
unchanged; output is explicitly prepared, not executed. All 53 Python controls,
the isolation boundary and the actual four-overlay CLI preparation pass within
that scope. A future consumer must admit the successful verification receipt,
matching manifest/helper identities and all custody flags; the manifest alone
is insufficient. No build/native overlay consumer or classification is claimed.
V19's failed gate and the native/resource holds remain unchanged.
Changing this runner or its tests changes the extra-input identity: retain
V23's frozen 617-input runner/source for exact native-only reuse, or re-admit
a matching build. Never bypass the current runner's exact receipt check.
The [V25 overlay-build source child](tasks/engine-transport-pilot.md#v25-isolated-overlay-build-source-integration--15-november-2026)
adds `--facade-fault FIXED_ID --prepared-faults PREPARATION_VERIFICATION
--healthy-build-receipt HEALTHY_VERIFICATION` only with `--lane build
--facade-consumer` and the existing explicit build inputs. It admits the current
preparation receipt/all four source-diff pairs and an ordinary current healthy
build's environment, custody facts and four physical PE/PDB pairs. Old helper
receipts are not current prerequisites. One fault changes only the copied
module after controls; base and variant identities remain separate. Final
input checks run on command failure; artifacts not reached stay not reached,
and secondary custody errors cannot replace the primary failure. Successful
fault builds use `fault-build-completed`. The ordinary native lane explicitly
rejects fault/variant metadata, including a wrongly relabelled `passed` record.
The source/Python selection passes 61 controls, fresh preparation and four real
reader selections. Actual build/native execution, viability classification and
mutation credit remain open under the resource hold; this source addition
does not authorize execution or lower any gate.
The [historical nested-worker exit](tasks/engine-transport-pilot.md#nested-worker-native-custody-child--14-november-2026)
passes 32 host admission controls, all 17 build/inspection steps and 14 native
supervisor observations. All 392 library names match the frozen independent
roster; 232 flat KE cases plus the three exact tests pass. Each nested run
actually uses five processes and confirms zero active processes after cleanup.
The [earlier scripted-component exit](tasks/engine-transport-pilot.md#ep3-windows-scripted-component-exit)
retains its older source/count scope. The current
[KE admission checkpoint](tasks/engine-transport-pilot.md#current-ke-line-gates-and-reviewed-catalogue--14-november-2026)
has a [current scripted Windows exit](tasks/engine-transport-pilot.md#current-scripted-windows-ke-exit--14-november-2026):
17 build/inspection steps and 14 supervisor observations pass, with actual
discovery of the independently predicted 393-library roster and execution of
236 KE cases (233 flat plus the same three exact nested cases). All observations
confirm cleanup; the earlier native pass retains its historical scope.
Owned Linux qualification units use `UMask=0077` and explicitly include the
admitted Cargo-bin directory in PATH. Otherwise private-cache retirement or
installed-extension discovery can fail before the intended qualification;
preserve those guards and check these prerequisites before costly admission.
This is Windows debug/scripted component evidence; actual TLS/CNG,
UDP transport, Core receiving, effective runtime mitigations and mutation gates
retain their separate qualification requirements.

The separate [time-domain allocation observer](scripts/verify-time-domain-windows-allocation.py)
has two explicit lanes. Build with `--lane build --profile release`, the admitted
`--vendor-dir`, `--toolchain-dir`, `--xwin-config`, `--xwin-inventory` and a new
private Linux `--output-dir`. This retains the guarded MSVC library build,
observer format/Clippy/link results, immutable emitted dependencies and exact
artifact/source/runtime inputs. Then select `--lane native --build-receipt
/path/to/build/verification.json --native-dir /mnt/c/Users/USER/AppData/Local/NevroTick/NEW
--output-dir /new/private/Linux/native-receipt`. Both destinations must be new;
the native lane rejects stale build/source/helper bindings.

This test-only Windows workload checks ordinary supervisor/child tokens before
releasing its exact startup gate, and records 25 samples covering 22,282 era-window
constructor calls with allocation controls. It observes requested payload and
retention before process teardown, separately requiring stream/process release
and an empty owned job. It does not alter AppVerifier/PageHeap/registry settings
or establish native heap overhead, RSS, universal allocation counts, absence of
leaks, clock behavior or release qualification. Actual failures and completed
measurements belong to [S1.1c](tasks/s1.1-time-domain.md).

Use [scripts/verify.py](scripts/verify.py) from the checkout root. With the external
inputs configured, the default command is the portable row:

```sh
python3 -B scripts/verify.py
```

| Row | Work and evidence limit |
| --- | --- |
| `--lane portable` (default) | Format, all-target compiler/Clippy and library rustdoc for the eight admitted members; explicit observe CLI build, separate per-package library/integration tests and nonempty doctests, plus configured optimized owner tests with actual discriminating cases. Missing, empty, skipped or wrong-package selections fail; package and aggregate counts are retained. |
| `--lane dependencies --advisory-receipt /path/to/current-receipt.json` | Frozen Linux and Windows metadata/feature checks followed by target-specific cargo-deny, using a separately acquired RustSec/index snapshot bound to the lockfile and at most 24 hours old. |
| `--lane windows --llvm-rc /usr/lib/llvm-22/bin/llvm-rc --output-dir /path/to/new-build-output` | Windows-target compiler/Clippy, separate release links for the UI fixture and Observe diagnostic, and inspection of the direct-MSIX source inputs used for both links. Exports both executables and their matching PDBs to new external output. Native execution remains separate. |

### Windows metadata and resource verification

The Windows release links select the admitted LLVM 22.1.8 `llvm-rc` and its
matching sibling `lib/libLLVM.so.22.1`. Use the regular installation layout
or its executable symlink. The runner checks both files and the Rust-bundled
reader and LLVM library against exact pins. Before generation the isolated
[expectation reader](scripts/windows_versioninfo_expectation.py) resolves
the frozen source fields and computes counts and a digest of the complete
payload inventory. The [Windows build](scripts/verify.py) requires one
acknowledged generation and a matching read-only check. Each command must
exit successfully and deliver the complete canonical stdout line within
1,024 bytes. Diagnostics cannot supply report bytes. Both role compilers
check their own RC and the same generation receipt before and after use.

On a missing acknowledgement or a failed first check, inspect the
`windows_metadata` fields `publication`, `first_check` and `readback`.
Exit 3 from generation means publication is uncertain. Exit 4 means
publication succeeded but report delivery failed. When a tree may exist,
the verifier attempts one read-only reconciliation against the frozen
inputs, stops the build and reports a private `recovery_id`. Keep
`/tmp/<recovery_id>/generation/tree` for the build owner. Verify custody
and the original inputs before further inspection. Never regenerate into
that directory or use recovery to authorize the failed build. Request a
private `--json` receipt as well. A failed final console write can
prevent the verifier from displaying the recovery ID.
The [caller tests](scripts/tests/test_verify.py) exercise both compiler
boundaries with controlled tools. Run them with
`python3 -X dev -Werror -B -m unittest -v scripts.tests.test_verify.WindowsMetadataRecoveryTests`.

For the final Windows linker and library checks, run
`python3 -X dev -Werror -B -m unittest -v scripts.tests.test_verify.WindowsLibraryAdmissionTests.test_configured_windows_link_refuses_linker_drift_before_export`.
The [C102 control](tasks/windows11-integration.md#c102-windows-build-tools-between-admission-and-export--16-december-2026)
uses inert inputs and observes export dispatch after two modeled
links. For the [schema-3 resource tools](tasks/windows11-integration.md#c104-configured-sid-types-and-resource-tool-checks--16-december-2026)
run `python3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_verify.py -v`.
Require `WindowsUiToolAdmissionTests.test_schema3_resource_tools_before_export`
to exercise both roles. The controlled commands use inert files.
Verify the actual linked images and resources separately.

The resource compiler uses UTF-8 code page 65001 with preprocessing disabled.
Each link receives only its own read-only resource. The UI build script
uses its existing digest input. The Observe release row passes the digest
in the resource filename to the final executable's `cargo rustc` invocation.
On a reused target, require the selected command to succeed before
inspecting or copying the executable. The [Observe comparison](tasks/windows11-integration.md#c95-observe-version-selection-and-the-consumed-file--15-december-2026)
found the previous executable still present after a missing-input link
failure. For a claim about reuse of an intermediate library, capture
the actual artifact paths and identities during the build. A matching
final image establishes only the observed image comparison.
The bounded PE reader checks the emitted machine, subsystem, relocation,
CFG, ASLR, DEP, strict CET, dependent-load and section declarations of both
images. The pinned LLVM reader independently checks their VERSIONINFO fields.
The Windows receipt also binds their direct and delay import module names to
the same image hashes and checked binary descriptor counts. These are static
declarations. Package dependency resolution and native loader checks are separate.
The runner also executes `inspect-msix` on the checked tree and binds its
source-only result to the exact generation used for both version resources.
These checks run even when `--output-dir` is omitted. Export checks each
inspected image hash and matches its CodeView basename, GUID and age against
the selected PDB before writing either pair. The reader accepts the emitted
MSF 7 format with 4 KiB pages and a VC70 Info header. The receipt records the
source, compiler, resource, image and symbol identities. It labels the UI as
`ui/fixture` and Observe as `observer/experiment` under the existing
`artifact.engine` key. The assembly receipt keeps all four product roles
unadmitted.
Runtime mitigations, package, signing and installation retain their own gates.
[Pinned LLVM RC options](https://github.com/llvm/llvm-project/blob/llvmorg-22.1.8/llvm/tools/llvm-rc/Opts.td#L34-L39)

For the [UI build script comparison](tasks/windows11-integration.md#c75-ui-resource-selection-and-tracked-file-on-a-warm-target--15-december-2026),
keep the configured Cargo command, tool inputs, entry object, target
directory and original read-only resource mount fixed. Keep the map
and executable in place between calls. Compare the cold image with
an unchanged warm call. Remove just `NEVROTICK_UI_VERSIONINFO_SHA256`,
require a new manifest-only image and a refusal by the resource
reader, then restore the selector and compare both resource payloads
with the cold image. Separately advance the private resource's file
time with the selector and bytes unchanged. Check that the build
script ran and the linker wrote a new map and executable. A selected
but missing resource must stop the build before image admission.
Never read the previous image as the output of a failed command.

Observe each script execution independently of the link. On the
admitted Cargo layout, locate the UI unit under the target's
`release/build/nevrotick-ui/<unit>/` directory. Capture `run/stdout`,
`run/invoked.timestamp`, the run fingerprint and the modification
time and digest of `out/app.rs`. Require one matching unit for the
selected target. Check the selection value, tracked resource path
and link directive against the requested operation. A log warning
or a fast warm build cannot establish which commands ran.

Add `--ui-baseline-entry` to the Windows artifact export to check OD-07 at
the Slint fixture's PE entry. The runner executes the host selector controls,
compiles the freestanding entry with the pinned Clang 18 inputs and mounts
the digest-named object read-only for the exact UI release link. The
`ui_preentry` receipt binds the UI PE and link map to the entry object and
records the original CRT symbol and pre-entry loader declarations. The atomic
export retains `nevrotick-ui-entry.map` beside `verification.json` and binds it
to the exported UI image. Inspect
the linked transfer and qualify imported DLL initialization and Windows
activation separately.

The x64 MSVC UI link embeds application manifest resource ID 1 with
`asInvoker` and `uiAccess=false`. The Windows lane reads it from the linked
PE beside VERSIONINFO and records its SHA-256 under
`ui_versioninfo.execution_manifest`. It checks directory and payload bounds,
disjointness and exact execution declarations. The same generation's checked
`packagedClassicApp` and `mediumIL` UI authoring must name this executable and
its two visual assets. The Application ID stays unresolved. Observe keeps
its separate VERSIONINFO and import checks. This is static image evidence
for the UI role.

For the schema-3 Windows lane with an explicit `--output-dir`, add
`--msix-branding-dir /absolute/path/to/Assets`. The input directory supplies
either the three pinned base PNGs or all 51 files in the pinned selection.
The larger selection adds 200% and 400% scale variants for each base role
and 14 target sizes across each of the three app-list icon families.
The verifier checks the exact roster, size and SHA-256 before the build
and rechecks the full snapshot before export. It publishes exact bytes
under `msix-inputs/Assets`. The `msix_assembly_inputs.base_artwork` receipt
identifies the scope, role, dimensions, size and hash of every exported file.
Package identity, production executables, PRI resolution, native display
and installed qualification retain their existing requirements.

Use `--export-msix-authoring` with the same schema-3 Windows lane and an
explicit `--output-dir` to retain the inspected package, service and event
authoring inputs and their upstream generation receipt under `msix-authoring/`.
The verifier confirms each output's size and SHA-256 in
`msix_assembly_inputs.authoring_export`. Selecting both authoring and branding
also emits `authoring/msix-properties.xml` there. The verifier checks the
original XML bytes against the checked product source, the selected package
logo, package integrity `on` and Trusted Launch `true`. Export and handoff
inspection also compare the JSON display name, publisher label, description,
Windows target and CPU floor with the product record from the same generation.
The JSON must identify partial MSIX authoring inputs. Regenerate earlier
Properties fragments for this profile. Keep this private directory outside
the package payload and supply the required assembly and role inputs before packing.

Before building the Windows row, the verifier runs the reviewed offline leap
generator against `crates/time-domain/src/leap/generated.rs` in its read-only
source snapshot. The private `msix_assembly_inputs.calendar_source` record
retains the generated format revision and the hashes of that Rust file, the
generator, provenance, raw list and licence. These are build-source facts.

To read back a completed handoff, pass the owner-private export directory
and a receipt digest obtained independently from the original Windows build:

```sh
python3 -I -B scripts/verify.py --inspect-msix-handoff /path/to/export \
  --handoff-receipt-sha256 EXPECTED_SHA256
```

Use a build that selected both `--export-msix-authoring` and
`--msix-branding-dir`. A byte-exact relocated export may be read in place. The
report binds both PE/PDB pairs, checked authoring and artwork to the receipt
and classifies the output without publishing a payload. Keep
`assembly_ready=false` and the role dispositions in downstream decisions.

Require acknowledged metadata publication and successful first check
and readback. Retain the original `ui-metadata-generate` and
`ui-metadata-check` commands in that order, each exactly once with
integer exit zero and explicit null failure, before either role compiles.
Keep private mounts and raw reports out of these command records.
A reconciliation attempt disqualifies this handoff even if it succeeds.

The process runner must observe EOF and reap the child before the
wall deadline. Reaching the cutoff during cleanup also fails the lane.
After EOF, use a bounded child wait with the same deadline and resource
guards. Retain any confirmed child exit alongside a selector, read or
cleanup failure.
On generation exits 3 and 4 preserve the original publication outcome
and reconcile the existing tree without compiling. A read failure on
exit zero also stops the build.

Check the generation prediction before generation and the applicable
role prediction between the first metadata check and that role's
compilation. Require one exact command per prediction, integer exit
zero and explicit null failure. These rows have no separate dispatch
vector. Check generation, checking and all prediction commands for
duplicates across the complete receipt, including other lane names.
Both role compilations may share their command. The reader verifies
recorded execution order and outcome. The original build compares
the predictions with the generated inventory and linked resources.

When releasing the held handoff or staging directory fails alongside
an earlier refusal, report the original failure and the bounded cleanup
diagnosis. Attempt each directory release once.

Keep a single entry for each of `rc/ui.rc` and `rc/observe.rc` in the
generation inventory. Each role's `rc_sha256` must equal its own entry.
Retain the original receipt pin independently. Internal agreement alone
cannot establish the origin of consistently substituted evidence.

Guarded staging matches each claimed RC hash to the ordinary handoff.
The standalone archive has no generation inventory and can check only
the RC hash format. Preserve the independently pinned ordinary export
for source reconciliation, including for map-only receipts.

For a guarded UI and service pair, require the full schema 3 product
path set for both the default and KE profiles. The selected checkout
supplies the roster. The independently pinned exports supply the
digests. Match every shared digest before admitting service images.
The service may add private paths. Require each UI checker inventory
to match the configured checker names and corresponding source
digests. Only the guarded UI may supply the two entry sources omitted
by an older ordinary export. Use a matching reader for older rosters.

For each UI and Observe version resource, retain all five tool records
with their configured SHA-256 digests. The reader treats each absolute
host path as a provenance label of 2–4096 characters without NUL. It
does not reopen these paths. A four-record receipt predates this check
and remains historical. For [C107](tasks/windows11-integration.md#c107-windows-resource-selection-at-the-relocated-handoff--16-december-2026)
retain one successful compilation with `/no-preprocess /C 65001`,
one release link and one readback of the selected role, in order.
Each command must match its recorded dispatch suffix after `--`,
with integer exit zero and an explicit null failure. The compiler
must bind its role's output directory once, without a second
mount over the file. The link must select that directory's
`version.res` read-only. Match the UI digest selector or Observe
digest-specific link argument and the selected dependency profile.
Check operation identity across every lane before matching exact command
and dispatch. Normalize executable labels lexically from the producer's
fixed `/work/fixture` directory in both recorded vectors. The Windows
producer's direct Cargo build/rustc links are
assigned to the one selected binary, including changed options and
alternate binary-selector spellings. Resource compilation shares
arguments across roles. Distinguish the `compiled-ui` and
`compiled-observe` source directories for the two outputs. Reject
relabeled or option-varied repetitions, including a sibling compiler
reusing the same role's directory. Require the matching release link and
selected-image readback exactly once. Retain the original unrelated
import inspection and baseline control compile. Refuse a version
readback naming multiple selected images, including repeated operands,
and require each supplied sibling readback dispatch to match that
sibling's exact declared command even in a single-role reader.
For guarded UI, require the original baseline entry compile before
the resource steps. Match its exact arguments, writable
`compiled-ui-entry` directory mapped to `/baseline-build` and
fixed `entry.obj` output to the link's read-only object source.
Require the retained guarded entry map for complete handoff inspection.
Map-only historical exports still require their actual declared map; an
external map belongs to the separate explicitly pinned reader.
Keep these recorded paths inert on the inspection host.

For historical C49 readback alone, recognize `--message-format=json`
and `--quiet` together before the Cargo separator on both guarded
default-profile links. Require both complete command vectors in
order even on a UI-only read. Check dispatch and success for each
selected role. Configured UI-only records need no second command.
The comparison covers recorded selections. It cannot reconstruct
the complete sandbox or attest to the bytes read by a native process.
Rebuild with the admitted tools if the recorded inputs no longer match.

For a current calendar record, inspect against the matching source checkout.
Readback checks the recorded generator command and result, source hashes and
format revision. A historical handoff without this evidence returns
`calendar_source: null`.

The Windows lane publishes a fresh `--output-dir` as one directory with both
PE/PDB pairs, selected MSIX inputs and `verification.json`. Use a local Linux
filesystem with no-replace rename and directory flush support. The parent
must be owned by the invoking user or root. Shared writes require the sticky
bit. A failure before rename leaves an unused final name available for retry.
A `publication-uncertain` result means rename completed but the final path
or directory flush could not be confirmed. Inspect that output before retrying.

Use a resolvable `--json` destination outside both the artifact output and
selected artwork directories. A failure to admit those paths is reported
on stderr. The Windows row writes its own `verification.json` inside the
artifact output.

For [EP1](tasks/engine-transport-pilot.md#ep1--actual-ke-producer-into-engine-ownership),
add `--profile engine-ke-association` to the selected dependency, portable or
Windows row. It requires the exact separately reviewed feature graph and keeps
the default graph unchanged. The feature is applied only to workspace/Engine
selections; other package checks retain their default scope. Ordinary and
optimized Engine reports must include the selected private KE-owner controls.
For `ManagedProtected`, require the original authentication test at
[association publication](tasks/engine-transport-pilot.md#require-tls-completion-before-managed-protected-publication--13-december-2026)
and the [archive and send boundary cases](tasks/engine-transport-pilot.md#c31-ordered-sender-and-joined-regressions--13-december-2026).
Check publication ≤ archive ≤ leading capture on each leg and require
the successor archive at or after the first commit. A simultaneous change
to discovery and JUnit that preserves the count must still fail if
either stage loses its required identity.
For the six-row Windows timing export and each job of the paired
observer, require the same ordered full TLS bracket on both receipts.
It must end by each leading pre-send capture. The first commit must
precede or equal the successor's leading capture. Adding each common
age to its original receive time must give the same processing instant
at or after the terminal commit. Missing ages, overflow and disorder
prevent timing output. Preserve the original FILETIME diagnosis and
the separate ordinary summary. Job two's bracket must start at or
after job one's joined read.

Run the [portable timing writer](scripts/verify-timing-writer.py) with
the admitted `--toolchain-dir` and a fresh external Linux `--output-dir`
outside `/mnt`. It exercises the shared timing check and exact row output
with fixed observations. The writer preserves sequential reuse of a
client port. The reference trial needs distinct client ports to match
its independent packet capture. Windows receipt extraction and the
actual two-job handoff still need native evidence.
These checks do not execute the standalone probe's CLI journey, a healthy
Windows TLS exchange or native cleanup. Those retain their separate task gates.
Use an explicit matching `--vendor-dir`; a historical local pointer is not
admission for this expanded lockfile. Current results belong to the existing task.

Workspace compiler, Clippy and rustdoc use six Cargo jobs after the
[3 December WSL resource diagnosis](tasks/build-optimization.md#final-rust-verification-after-wsl-cleanup--3-december-2026).
Host Engine builds and default Windows release builds retain twelve Cargo jobs. UI, wire, time-domain and Core tests keep their original six build
jobs; default Engine tests use twelve. The explicit KE workspace/Engine profile
keeps six jobs. Test execution uses twelve workers and mutation scheduling keeps
ten workers. Windows allocation library builds use twelve jobs. Historical
lower-worker Rust 1.100 passes retain their recorded
scope; they do not qualify another candidate or scheduling context. The
[build qualification task](tasks/build-optimization.md#qualification-retry--13-november-2026)
retains the observed worker failures and actual execution receipts.

The two exact Windows release-link commands use a finite 300 CPU seconds.
The UI release row alone allows 8 GiB of virtual address space and 600 seconds
of wall time. The Windows Engine link keeps 4 GiB and 300 seconds. The exact
portable Engine `engine-ke-association` release archive build has a 240 CPU-second
compiler limit. That exact portable EP1 archive build alone allows 8 GiB of
virtual address space after the 1 December hosted
`libtest` archive allocation refusal under 4 GiB. Its six build jobs, 128-task
limit, 240 CPU seconds and shared 300-second wall budget remain fixed. Other
portable commands retain 4 GiB. Nextest lists the original extraction and runs
against its metadata at 90 CPU seconds per command. The build, listing and replay share one
300-second wall deadline. For selected mandatory cases, the verifier matches
the binary and case identities from discovery against fresh successful JUnit.
In both ordinary and optimized runs, the Engine unit binary must run
`relative::tests::oscillator_phase_belongs_to_the_exchange_midpoint`
and `quality::tests::conditional_peer_distance_preserves_exchange`.
The Engine integration binary `nevrotick-engine::quality` must run
`actual_series_quality_retains_signed_intervals_source_and_original_age`
under the default and KE profiles. The [three loopback completions](tasks/engine-transport-pilot.md#direct-quality-results-on-each-original-loopback-observation--13-december-2026)
use plain NTP in both builds. Check the signed phase from both local
wall readings and the two literal peer times. Check age from the trailing
receive reading to processing. Double the reference including its half
bit and compare with the sum of the two leading offsets from the series
origin. A same-named unit cannot replace the integration result.
The Core integration binary must run
`conditioned_fit::midpoint_rate_excludes_receipt_time_bias`
and `conditioned_fit::conditional_peer_distance_uses_current_precision`.
The [shared oscillator example](tasks/engine-transport-pilot.md#common-midpoint-and-rate-controls--13-december-2026)
checks the same three exact phases in separate packages. It distinguishes
the exchange midpoint from receipt time even when both series are linear.
The [weighting controls](tasks/engine-transport-pilot.md#peer-distance-and-current-weighting-precision--13-december-2026)
use a nonlinear series. Require peer distance from the original
exchange and current precision from the window. The third divisor is
64. The historical precision control gives 16 and the root distance
control gives 256. Ordinary runs check independent vectors in each
binary. The separate instrumented transfer is development evidence only.
The same Core case extends a half-nanosecond series while retaining
the original fit. The fourth row changes the median and the third
row's divisor from 64 to 121/16. Require both independent rate
enclosures and preserve the earlier fit on refusal.

Both Core lanes also require the following integration tests in discovery
and successful JUnit execution.

- `conditioned_fit::conditioned_residual_scale_uses_original_suffix`
  distinguishes the retained population from a new fit over trimmed rows.
- `conditioned_fit::conditioned_residual_scale_refuses_positive_zero_loss`
  separates failure during lifting from failure during division and admits
  nonzero subnormal neighbors.
- `conditioned_fit::conditioned_standard_errors_use_original_geometry`
  checks the rate and phase statistics against separate targets for
  the retained and newly prepared charts.
- `conditioned_fit::conditioned_standard_errors_preserve_scale_on_refusal`
  checks that a refused pair leaves the residual scale and fit available.
- `conditioned_fit::conditioned_runs_use_computed_signs` checks the
  rounded residual signs and the order of subtraction and multiplication.
- `conditioned_fit::conditioned_runs_keep_parent_window` checks the
  decision window, original weights, fitted count and strict threshold.
- `conditioned_fit::conditioned_selection_stops_at_first_pass`
  distinguishes the extended decision window from the fitted rows
  and checks the terminal statistics against independent values.
- `conditioned_fit::conditioned_selection_distinguishes_minimum`
  separates a strict pass at the floor from a fallback.
- `conditioned_fit::conditioned_selection_preserves_failure`
  requires the original start and cause, including a late refusal.

For the [exclusive append](tasks/engine-transport-pilot.md#exclusive-conditioned-history-append--13-december-2026),
require these identities in both discovery and JUnit in the ordinary
and optimized Core profiles.

- `conditioned_fit::conditioned_append_replaces_full_population`
  checks the original victim key, cancellation and replacement statistics.
- `conditioned_fit::conditioned_append_preserves_late_failure`
  requires the late arithmetic cause and a successful retry.
- `conditioned_fit::conditioned_append_prunes_after_commit`
  checks the complete input before publication and survivors after it.
- `conditioned_fit::conditioned_append_evicts_auxiliary_before_current`
  rejects reuse of the auxiliary victim's key before eviction and
  checks six full-history reports through the first fitted-row eviction.
- `conditioned_fit::conditioned_append_refuses_crossed_inputs`
  checks context, order, precision and quality during warmup.

Keep the compiler checks for exclusive access, consumed preparations
and ignored wrapper results.

For [projection of a committed fit](tasks/engine-transport-pilot.md#c40-common-evaluation-of-a-committed-conditioned-history--13-december-2026),
require four more identities in both discovery and JUnit in each
ordinary and optimized Core run.

- `conditioned_fit::conditioned_projection_keeps_exact_anchor`
  checks the exact phase numerator and observations half a nanosecond
  on each side of the horizon.
- `conditioned_fit::conditioned_projection_encloses_hidden_rate`
  checks equality at the inclusive limit, a rounded zero slope and
  the elapsed conversion bound.
- `conditioned_fit::conditioned_projection_orders_rounding`
  discriminates the separate multiplication and addition.
- `conditioned_fit::conditioned_projection_guards_committed_state`
  checks the original context, warmup, cancellation and replacement.

For [projected uncertainty](tasks/engine-transport-pilot.md#c41-fitted-phase-uncertainty-at-the-requested-instant--13-december-2026),
these cases also check the fitted mean standard error at the anchor
and later, including a zero correction with positive error. Use
`conditioned_fit::conditioned_append_prunes_after_commit` to
distinguish the original weighted geometry from a refitted suffix.
Reversing the sign of the weighted mean in the point subtraction
must fail all five cases.

Check the legal consumer and the three rejected Rust examples
against the actual compiler. Also try assigning to the private
`phase_error` field. Require E0616 on each private field,
E0308 on the active-awake argument and E0502 on attempted replacement
while the view is still used. A successful rustdoc count alone cannot
identify the diagnostic or its cause.

For [conditioned agreement](tasks/engine-transport-pilot.md#c42-contribution-lifetime-at-selection--13-december-2026),
require all four integration identities in ordinary and optimized
discovery and JUnit on the default and KE graphs. Also require them
in the grouped coverage and baseline inventories.

- `conditioned_fit::conditioned_receipts_survive_pruning` checks
  the full timing population after pruning, key reuse and eviction.
- `conditioned_fit::conditioned_receipts_preserve_failed_append`
  checks chronology, expiration, rollback and the complete anchor.
  Require the [path change cases](tasks/engine-transport-pilot.md#c68-original-quality-and-path-history--15-december-2026)
  in this identity. A refused change preserves the prior fit. A valid
  change retires it immediately and preserves the configured minimum.
  Check the midpoint half a nanosecond early and at the change instant.
- `conditioned_fit::conditioned_agreement_uses_raw_anchor` checks
  the signed lattice endpoints, skew at two ages, the common interval,
  and the unchanged quorum after a middle contributor expires.
- `conditioned_fit::conditioned_agreement_keeps_population` checks
  dissent, ambiguity, crossed charts, duplicate labels and capacity.

The same [agreement cases](tasks/engine-transport-pilot.md#c43-original-exchanges-at-comparison--13-december-2026)
check the inward intersection separately. The raw anchor case
replays the exact three-row C30 series as one source. At 609164 ns
the oldest original cutoff still holds. One nanosecond later that
source expires even though the numerical projection remains usable.
Keep the one-tick radius and both comparison peers explicitly
synthetic. The population case distinguishes a true contact from
a fractional gap with the same outer witness. Taking only the
first quorum of supporters or using the lower center at the left
endpoint must each fail the population case.

In separate isolated copies, checking only the latest cutoff must
fail the first three cases. Adding the fitted intercept to the raw
center must fail the third. Compare exact failing identities with
the healthy selection. Both checks are directed development controls.

For [retained observations](tasks/engine-transport-pilot.md#retained-observations-in-conditioned-history--13-december-2026),
require all three history cases in discovery and JUnit on both profiles.

- `conditioned_fit::conditioned_history_retains_decision_rows`
  varies the earlier distance and checks the current fit and decision.
- `conditioned_fit::conditioned_history_truncates_decision_window`
  distinguishes the last eligible early sign from its two neighbors.
- `conditioned_fit::conditioned_history_rejects_crossed_inputs`
  checks joint membership and the combined position of an arithmetic refusal.

Retain the warmup and pruning sequence, raw prefix and coordinate
validation, and the 32 plus 32 observation limit. Run the conditioned
window and fit analysis reader controls together. Keep separate
current coverage and mutation obligations on both source owners.

For [conditioned selection](tasks/engine-transport-pilot.md#select-a-suffix-of-the-original-conditioned-observations--13-december-2026),
retain the 64-row search, direct Garde range controls and an external
consumer. Verify private construction, original suffix custody,
borrow lifetime, missing default and a forwarded unused selection.
Keep a diagnostic failure separate from a valid minimum fallback.

For the [residual run report](tasks/engine-transport-pilot.md#residual-runs-on-one-original-conditioned-fit--13-december-2026),
check the external consumer, construction privacy, reassignment,
borrow lifetime, absence of a default and forwarded unused result.
Keep the independent critical table and signed-zero cases in the
shared run helper checks.

The [coefficient checks](tasks/engine-transport-pilot.md#coefficient-standard-errors-on-the-original-conditioned-suffix--13-december-2026)
also require a legal external consumer and attributed failures for
private construction, lifetime, unit substitution and missing defaults.
Check ignored outcomes through an unannotated forwarder for each of
the fit, scale, pair and two component types.

The [Core checkpoint](tasks/engine-transport-pilot.md#same-fit-conditioned-residual-scale--13-december-2026)
compares the grouped execution identities with Phase/Step inventories.
Those lists include unrelated tests when the full package runs. Their
presence does not qualify the historical conditioned-fit metric role.

Both portable Engine KE selections require the protected send and receive
chronology cases in the unit binary. For paired jobs, keep the terminal
commit boundary and all five receiving-time controls. Reject a second
origin one tick before the greatest read. Test equality, the next tick,
a reversed reading and a read at the first job's cutoff. The shared
cutoff still applies to the next job. The four mandatory
[joined read cases](tasks/engine-transport-pilot.md#original-receipt-age-at-delayed-quality-consumption--13-december-2026)
compare each conditional age with the difference between the scripted
read and the original trailing receive capture. The expiry case checks
both a rewind from the exact cutoff and a terminal read one nanosecond
past it after a timely first read. The forward case also checks an
inclusive two-second age limit from packet acceptance and
refusal one nanosecond later. Preserve the refused leg's elapsed time
and its original packet history. The [controlled pair check](tasks/engine-transport-pilot.md#preserve-exact-observations-through-delayed-history-work--13-december-2026)
also measures both originals at the second read of one job. At
two seconds from the first acceptance it succeeds. One nanosecond
later it refuses the older row even though both individual checks
passed. A reversed or expired read leaves no pair observation.
The mandatory forward case also runs with no measurement profile.
Check both [historical ages](tasks/engine-transport-pilot.md#p2-receiving-and-service-custody-continuation--13-december-2026)
against the difference from each original trailing capture to its
own processing read. Require unavailable quality on both legs of
that job. Keep the separate acceptance-relative limit unchanged.

For [series closure](tasks/engine-transport-pilot.md#c35-series-lifetime-and-protected-sender-observations--13-december-2026)
exercise the no-start origin, a stopped first terminal, the third
completed terminal and an unreported registration one nanosecond
before, at and after the boundary. Check session reissue through
the actual owner. Use `checked_done_elapsed_ns()` for ordered time.
The older getter retains a diagnostic value even on reversal.
The worker checks the collection and final reading independently
of timer failures. For the two mandatory protected sender cases
use the actual datagram mode, distinct publication and capture
times, and the ledger's saved archive instant. A different managed
port must leave the request prepared and policy credit unchanged.

For the [terminal join](tasks/engine-transport-pilot.md#both-original-receive-ages-at-the-terminal-join--13-december-2026),
subtract both original trailing captures from the second guarded read.
Advancing only that read must increase the first age by the same amount.
Check a missing first observation with a valid second one and the reverse.
Neither supplies both ages.

For [C73](tasks/engine-transport-pilot.md#c73-original-observation-through-managed-acquisition--15-december-2026), keep the
first receipt's own admission distinct from combining both histories.
With two distinct commits, take the first processing read one nanosecond
before the second commit, exactly at it and one nanosecond later. Take
the second read two nanoseconds after that commit. Preserve both
individual ages in all three cases. Only the first case must withhold
the common ages and refuse the controlled joint handoff. Repeat at
each job position. Keep all four individual results and the original
work. Reconstruct each available endpoint from the original receive
capture. Verify the actual directed substitutions after any required
assertion moves, including the socket identity observer.

In [C74](tasks/engine-transport-pilot.md#c74-managed-measurement-declaration-review--15-december-2026)
use the mandatory KE case
`managed_joined_quality_keeps_each_leg_on_its_own_era`
through both submissions. On one shared source definition,
select a full profile and a narrow profile, then independently
omit each job's declaration. The worker must see neither input.
Check each original peer stamp and quality field even on refusal.
The two peer intervals are identical. Comparing only their
differences cannot distinguish the legs. Keep the Q1 delay ceiling
at 8193 / 8388608 s for the equality check and require distinct
adjusted and precision delay refusals. With no declaration an
ordinary receipt must return Unavailable. Keep the existing
single-job control, normal Windows absence and admission guards.

For [C85](tasks/engine-transport-pilot.md#c85-original-association-through-three-protected-observations--15-december-2026)
require all five `history_series_` cases in the KE profile under
`nts_ke_experiment::recovery::receiving_tests`. Reconcile each full
name in ordinary and optimized discovery and execution. Direct
checkout and fresh entry must refuse after the initial setup fails.
The original two-operation plan must refuse promotion. Test the
third archive one nanosecond before the second guarded commit,
at equality and one nanosecond later, with both readings after
packet acceptance. Only the early archive must refuse. A control,
Stop or still-enabled source epoch change must earn no further send.

Three immediate replies each spend write readiness, read readiness
and a read. Expect 55 driver credits left and 29 checkouts, 29
datagrams and 130,652 bytes remaining. Split 27 spurious reads
between the first and second operations. Each costs another read
and readiness wait. One old packet on the third operation leaves
exactly one read for the matching reply. A second old packet spends
it. Keep both earlier histories. These fixed public vectors and
scripted adapters exercise controlled receipt handling only.

For [C108](tasks/engine-transport-pilot.md#c108-managed-protected-restriction-after-retirement--16-december-2026)
require `nts_ke_experiment::datagram::tests::managed_retired_control_requires_ordered_stage_and_decision`
in ordinary and optimized KE discovery and execution. Exercise
an initial authenticated RSTR and a successor DENY. Keep the
charged receive tail, guarded stage and retired decision distinct.
Test each equality, a decision one tick early or late and a
tail later than staging. At the original deadline require expiry.
Check the source and exact endpoint independently, along with
Pending, history and remaining work. Use each original guarded
reading once. A later clock read cannot repair a reversed interval.

For [C86](tasks/engine-transport-pilot.md#c86-worker-custody-of-three-protected-observations--15-december-2026)
retain the seven original `history_worker_` cases under
`nts_ke_experiment::datagram::tests::recovery_tests::worker_tests`
in ordinary and optimized KE discovery and execution. Choose the
private three-operation plan before spawning. After physical join,
check the original receipts in order and consume them once. The
pre-send cookie totals must be 36, 32 and 24 bytes. Require one
association and three exchange identities. The leading capture
of each successor must be at or after the preceding commit.

An 84-byte correlated middle NAK must survive either an ordinary
third reply or a failed read. For the former expect three submitted
sends, 54 driver credits left, 29 checkouts, 28 datagrams and
130,568 bytes left. For an unwind on entry to the third adapter,
distinguish the last observed ledger from an absent terminal result.
Keep both earlier receipts across abnormal retirement. For an
otherwise successful run, reissue identical mapping evidence on
the last visit or reverse the last reading by one nanosecond. Require
refusal at that visit without changing either prior observation.
Reject projection into a two-operation report even when establishment
failed. These controls confer no live mapping or publication rights.

For [C101](tasks/engine-transport-pilot.md#c101-third-protected-operation-and-original-history--16-december-2026)
keep the original seven identities. Give the third operation the
request that matches both the sealed ordinary response and the
sealed DENY. Use the other ordinary exchange in the middle.
In `history_worker_keeps_middle_nak`, charge two correlated NAKs
on the last request, then one on each continuation in a separate
trial. Check the first mark against the actual adapter captures
and the transferred result. Both histories must publish three rows.
In `history_worker_retains_partial_results`, follow the two terminal
NAKs with DENY. Require ordinal three, two original receipts,
a disabled policy, the shared endpoint effect and no publication.
Expect 53 driver credits, 29 attempts and 27 datagrams left.
The byte balances are 130,484 for ordinary and 130,500 for DENY.

For `history_worker_never_projects_a_pair`, bind compatible modeled
captures to the outer receipts. Leave the middle one unbound. Verify
that the outer extents compose, all three decisions retain their
original readings and the triple yields no pair span. Keep the
positive touching case in
`managed_joined_receiving_distinguishes_native_wall_order`.
Neither these modeled captures nor the NAK marks supply authority.

For [C87](tasks/engine-transport-pilot.md#c87-joint-decision-for-the-original-three-receipts--15-december-2026)
retain the C86 cases and require the four additional worker identities
in ordinary and optimized KE discovery and execution. Run with host
wall time inside the explicit era-zero date model. The scripted
monotonic readings remain local to one invocation.

- `history_worker_checks_oldest_at_terminal` compares the oldest
  acceptance plus one second with the next nanosecond. Keep both
  later observations fresh and the original job window open.
- `history_worker_requires_complete_ordered_reads` checks an early
  initial reading, reversed middle and original job expiry. Retain
  the greatest actual reading even at expiry.
- `history_worker_requires_observed_power` checks three individually
  accepted receipts without the power gate. Withhold joint use.
- `history_worker_keeps_original_declaration` changes the bound
  before submission. Only the middle conditional calculation fits
  the narrow profile. The wide one permits all three. Compare the
  actual protected measurements with the fixed packet fields.
  The original three messages have zero advertised root terms.
  In the separate C99 control, decode the middle reply's root
  delay and dispersion as unsigned 16.16 values. The delay has
  its high bit set and the dispersion is nonzero. Require distinct
  peer and root distances and compare the published peer value
  at conversion.

For the isolated age substitution use the member's original read
in the mapping comparison while retaining the common timing record.
Only the first case above should fail at the late boundary. Retain
the 19 healthy neighbors named in C87 and the original cutoff.
Keep all diagnostic output private. Conditional success has no
production time or publication authority.

For [C90](tasks/engine-transport-pilot.md#c90-recheck-the-prepared-three-measurements-before-publication--15-december-2026)
keep all eleven earlier cases and require two more in ordinary and
optimized KE selection. Run the actual joined receiver with a
single-use pending batch. Observe the original power, Stop, policy
and mapping gates again after preparing the measurements. Check
publication before retiring the original power binding.

- `history_worker_rechecks_receive_and_acceptance` separates
  the trailing receive and acceptance deadlines. For each clock
  origin check its inclusive one-second limit and refuse the next
  nanosecond with the other limit open. Refuse reversal and the
  exact job deadline. Separately bind the job first and the mapping
  first. Require zero time remaining on the last eligible nanosecond
  and refusal at the exclusive end. In separate copies substitute
  acceptance only when the receive allowance has expired, omit
  the exclusive last-tick adjustment or change only the published
  middle distance by one binary64 step. Require each fault to
  fail its intended assertion alone in the 22-case Engine selection.
- `history_worker_rechecks_prepared_authority` withdraws or
  reissues the same mapping, substitutes a distinct issuer also
  numbered one, delivers a resume, stops the scope, changes the
  source epoch or advances the assumed weighting precision by one
  representable value. Refuse all seven publications. Keep the
  original decisions, delays, ledger and driver work in every case.
  Also run a second eligible batch against the first batch's occupied
  destination. Check the refusal and preserve the original allocation
  witnesses, measurements, timestamps and remaining lifetimes.

In [C105](tasks/engine-transport-pilot.md#c105-controlled-protected-observation-custody--16-december-2026),
use that same mandatory authority case for two earlier refusals.
Swap the first two calculations, then in a separate invocation
repeat the middle calculation in the last position. Require
`ForeignReceipt` at preparation, an empty slot, no closing sample
and no publication. The observer records a preparation refusal
and returns success from `stage` so retirement can finish. A lock
failure, occupied pending slot or failed refusal recording returns
`Failure::Control`. Read the refusal separately after retirement.
The empty slot causes an early return before the closing sample.
Preserve the three original receipts, visits, retirement and work.
The healthy control checks the actual
allocation of each receipt, the signed phase, peer distance and
root distance after publication. Use exact integer and binary64
comparisons without printing measurements.

In disposable KE builds stop the preparation comparison after
two positions. The duplicate last row must fail that case alone
among the 23 selected cases. Separately read the private phase
field directly from the sibling worker test. Require E0616 at
that read, with the normal accessor compiling. These directed
controls carry no generated mutation credit.

In [C113](tasks/engine-transport-pilot.md#c113-original-protected-measurements-through-last-use--16-december-2026),
use the same case to substitute the first measurement only in
the middle position. Check the exact refusal after retirement
and count calls inside the fourth observation. A refused
preparation must leave the count at zero. After a successful
preparation, restate the same checked date and residual bounds.
Require one observation and one publication. Independently
remove the declaration, raise only its lower date bound or
reduce only the residual allowance by one nanosecond. Require
`Declaration` before the observation and an empty destination.
Check the count after retirement in all cases. On separate copies
ignore only the second allocation comparison, then compare the
original declaration with itself in place of the current one.
Require the middle substitution and narrowed date respectively
to fail the authority case with the other 22 cases healthy.

In [C129](tasks/engine-transport-pilot.md#c129-original-quality-inputs-at-guarded-publication--16-december-2026),
keep the collector's quality assumptions independent of each
calculation. Use the checked original inputs for the local
quantum, transmit and receive allowances, signed frequency
endpoints and all three limits. The historical quantum and
current weighting precision have separate checks.

In `history_worker_keeps_original_declaration`, shift the middle
interval from `[-1/64, 1/64]` to `[0, 1/32]`. Repeat with all
three calculations shifted, leaving the collector unchanged.
Each leg must still produce its expected distances and a
frequency half-width of `1/64`. Also remove the original
collector declaration alone. Require `Quality` at preparation,
no proposal, no closing sample and no write in all three cases.

In `history_worker_rechecks_prepared_authority`, reconstruct
identical inputs and require one sample and publication.
Repeat with a negative zero lower bound. Change just that sign
to positive, change each original input separately by one
binary64 step, translate the whole interval or remove the
declaration. Require `Quality` before the closing sample and
no write. Withdraw the mapping together with a translation
and require `MappingWithdrawn` first. Inspect the original
receipts, policy, retirement and charges on refusal.

On two disposable copies omit only the preparation or the
publication quality check. Among the same 23 focused KE cases,
require the first test alone to detect an unexpected proposal
and the second alone to detect acceptance of the sign change,
respectively. Neither the distances nor the 672-byte export
establish the original inputs after Engine releases its guards.

For the [C91 observations](tasks/engine-transport-pilot.md#c91-original-inputs-at-the-conditioned-history-boundary--15-december-2026)
and [C94 precision retry](tasks/engine-transport-pilot.md#c94-precision-and-reweighting-at-a-prepared-retry--15-december-2026),
continue the [C88 comparison](tasks/engine-transport-pilot.md#c88-same-association-measurements-at-conditioned-history--15-december-2026)
in private Linux copies of the same current product, toolchain and
vendor. Apply the C87 source profile and clock assumptions.
Keep the default Core and KE Engine builds separate. For a Core-only
replay, reuse original Engine files only after verifying the successful
producer run, exact source and tool inputs, case selection and digests
for that profile. Keep the earlier observations and their original
224-byte target files unchanged. No new Cargo dependency is needed.

1. Load [protected_series.py](tools/chrony-comparison/protected_series.py)
   with Python 3.12 and bytecode writes disabled. Apply its
   `instrument` function to the text of the disposable copy of
   `nts_ke_experiment/recovery/worker_tests.rs`. Put
   [protected_series.rs](tools/chrony-comparison/protected_series.rs)
   beside that copy. Require all thirteen worker cases including
   the C90 closing decisions. Use one test thread and fresh private
   /work. Refuse an already instrumented worker. Each trace row
   travels with the calculation through the closing decision.
   For a separately planned delayed trial select
   `instrument_delayed_middle` in place of `instrument` before
   dispatch. In Healthy and AgeLimit it keeps the middle write
   ready and schedules read readiness four milliseconds after
   script setup. Preserve any earlier unpaced result separately.
   For [C130](tasks/engine-transport-pilot.md#c130-audit-follow-up-and-signed-development-checkpoint--16-december-2026)
   use `instrument_advertised_middle` on a fresh worker instead.
   Keep the delayed AgeLimit trial intact. Select Advertised for
   ReceiveLimit only, with the original signed middle quality reply.
   Bind that selection before reading the records. For this trial
   only, pass `advertised=True` on the receive side to each Python
   reader and apply `advertised_replay` once to the disposable
   `series_history.rs`. Record both original and effective hashes.
2. Require every selected case to pass before reading
   `/work/series.observations` (AgeLimit with Equal) and
   `/work/receive.observations` (Healthy or the declared
   Advertised trial with ReceiveLimit). Each file is written once after publication and cleanup. Require
   two distinct regular 672-byte files with one link each. Pin
   each SHA-256. The three original 208-byte rows carry the
   published phase, peer distance and root distance. Check delay,
   dispersion and distance at byte offsets 160/168/176 and
   184/192/200 separately. For the advertised middle row, add
   unsigned Q16 `0xcafe4321` and `0xa0b09080` to peer delay and
   dispersion respectively before computing half the total delay
   plus total dispersion. Require distinct distances, peer weighting
   and root projection inputs. Reject a distance swap and a complete
   triple swap both with new record pins and in the Core reader.
   Keep diagnostics free of raw observations. In
   [C109](tasks/engine-transport-pilot.md#c109-guarded-measurement-consumption--16-december-2026)
   the published measurement also supplies the serial, leading
   send, leading receive, midpoint and trailing receive. Read those
   fields only after publication. The supplemental trace supplies
   the association comparison, acceptance, commit, processing times,
   ages, wall difference and other quality terms. Six little-endian u64
   nanosecond coordinates follow them in order of publication,
   job end, mapping end and the three inclusive cutoffs.
   In the delayed trial, first apply `check_delayed_middle` to each
   file with the same bytes, digest and acceptance flag as below.
   Require the middle send-to-receive span to exceed both adjacent
   spans by at least one millisecond and its peer distance to be
   strictly smallest. Use the measured observations even when the
   schedule fails to give that separation. Record incomplete and
   stop on missing separation or weight contrast.
   Pass the bytes and retained digest to `expected` with
   `acceptance=True` and `acceptance=False` respectively.
   It checks the original limits, then computes seven rational
   brackets at publication for each of two precisions. Pin each
   224-byte result as `series.targets` or `receive.targets`.
   Use the same arguments, including the selected advertised terms,
   for `reweighted`. Pin the additional
   112-byte result as `series.reweighted` or `receive.reweighted`.
   The fixed 2^-24 second test precision must change a retained
   weight and the incoming weight. An input without that contrast
   leaves this check incomplete. Keep the input and outcome.
   Check all digests before and after use. Keep records, diagnostics
   and binaries private. Even the phase can disclose a date.
3. In the disposable checkout, copy all six files and
   [series_history.rs](tools/chrony-comparison/series_history.rs)
   into `crates/time-core/tests/`. Append
   `#[path = "series_history.rs"] mod series_history;` to
   `crates/time-core/tests/conditioned_fit.rs`, the module selected by
   [integration.rs](crates/time-core/tests/integration.rs).
   Run its four `conditioned_fit::series_history`
   cases and the existing `conditioned_append_refuses_crossed_inputs`,
   `conditioned_agreement_uses_raw_anchor` and
   `conditioned_receipts_preserve_failed_append` controls.
4. Reconcile ordinary and optimized discovery and JUnit separately.
   Each profile needs its own actual Engine output. Preserve the
   52 record controls per series. Also change each of the six
   footer words independently and reverse the expected series
   choice. Require 59 refusals per series on each reader. Retain
   both C88 directed trials for joint receive age and late Core commit.
   Keep the one-bit precision change in `reconcile_and_retry`.
   In `reweight_and_retry`, check the two warmup rows after refusal.
   Require a fresh fit on retry. All five fit enclosures and both
   projected enclosures must contain the corresponding new brackets
   and exclude the original brackets, including after duplicate refusal.
   At the [C99 handoff](tasks/engine-transport-pilot.md#c99-original-clock-evidence-at-the-guarded-receiver--15-december-2026),
   compare each signed phase directly with bytes 112 through 127
   of its original record. Check the decoded row, pending inputs,
   both history views, refused and retried states and newest
   projection anchor. Keep these comparisons redacted. In a
   disposable copy, add 1,000,000,000 numerator units after
   decoding every row, one Q33 tick. Require all four replay
   cases to fail on absolute phase and all three neighbors to pass.
   For C109 also compare the ordinal with its record position,
   all six declared context labels with one and the peer bits with
   bytes 176 through 183. Derive the expected reference in half
   nanoseconds by adding the two leading readings in bytes 16
   through 31. Check the midpoint in bytes 32 through 39 separately.
   At projection subtract the sum of the two readings from twice
   the closing time. Keep the crossed association reaching Core's
   context refusal. In two copies, swap keys one and two only at
   construction, then separately increment every decoded midpoint
   after checking the record. Require four key failures in the
   first copy and four reference failures in the second, with all
   three neighbors passing both times. In a separate disposable
   Engine copy publish ordinal one for every row. Require the six
   publication cases to detect the changed serial and all seventeen
   selected neighbors to pass. Keep measurements out of diagnostics.
   After a late commit, require restart refusal at contributor
   two’s inclusive cutoff and success one nanosecond later.
   A one-nanosecond extension of that stored cutoff on refusal
   must fail the inclusive_and_expired case alone.
   C113 compares a committed third row at the same restart
   instant. Require refusal there and at the third cutoff.
   Check both row views, precision, counts, selection and fit
   bits on each refusal. One nanosecond after the third cutoff
   require an empty history under the same chart and minimum.
   Preparing the old third row must now fail with `Chronology`.
   In the C113 disposable build shorten only the third stored
   cutoff to the second at commit. Require the premature restart
   assertion in `inclusive_and_expired` alone and six passing
   neighbors. Keep this check incomplete. C113 also triggered
   the separate raw anchor assertion. [C130](tasks/engine-transport-pilot.md#c130-audit-follow-up-and-signed-development-checkpoint--16-december-2026)
   traced both failures to a write shared by every three-row commit.
   An isolated control must leave that neighbor's original inputs intact.
   For the C94 directed trial give only `derive_divisors` the old
   1/2048 second precision on the new trial in a disposable copy.
   Leave declared and stored precision intact. Require a missed
   rational target in that case alone and six passing neighbors.
   Require an era-zero wall and the checked negative Q33 shift before
   predicting the raw enclosure refusal. The experiment uses the
   original receiver's conditional results. It supplies no live
   mapping, continuous withdrawal or production history authority.

The [canonical controlled C249 consumer](crates/nevrotick-engine/src/nts_ke_experiment/receiving/fixture/guarded_core.rs)
uses the normal optional Core dependency under the existing KE feature. The
configured ordinary and optimized KE rows require the three new
`history_worker_commits_guarded_core_history`,
`history_worker_guarded_core_rechecks_receipt_ages` and
`history_worker_guarded_core_rechecks_authority` identities. Exercise the
checked-in source directly. In the C249 outside-guard trial, separate owned
Cargo targets distinguish the fault and restored healthy executable identities.

**C132 and C139 reproduction.** Keep this recipe for the recorded
experiments and required comparison controls. For new integration use the
[shared Rust path](tasks/engine-transport-pilot.md#shared-engine-to-core-publication).
Do not extend source rewriting to connect the ordinary receiver to Core.

The [C132 experiment](tasks/engine-transport-pilot.md#c132-keep-original-gates-through-core-history-commit--20-december-2026)
uses a separate disposable EP1 source tree. Admit the original product, tools, vendor, target and
actual dependency metadata/tree first. Bind the full original
inventory. Use the functions in
[guarded_core.py](tools/chrony-comparison/guarded_core.py) exactly once
on their respective copies.

| Function | Input |
| --- | --- |
| fixture | Engine nts_ke_experiment/receiving/fixture.rs |
| receiving | Engine nts_ke_experiment/receiving.rs |
| worker | Engine nts_ke_experiment/recovery/worker_tests.rs |
| core | time-core src/conditioned_fit/history.rs |
| manifest | nevrotick-engine/Cargo.toml |
| lockfile | Cargo.lock |

Copy [guarded_core.rs](tools/chrony-comparison/guarded_core.rs) as
the added child `nts_ke_experiment/receiving/guarded_core.rs`.
Keep the canonical tree unchanged. Format the changed disposable
Rust sources and inventory the entire effective directory,
including the new child. Run actual offline Cargo metadata on
the original and extended graph in the same mount chart. Use
the helper's `metadata` comparison and require the additional
development-only Core dependency tree section. The existing normal
Engine tree and separate Core tree must still match their admitted
roles. Preserve both source maps, exact invocations and original
graph evidence. No production Cargo policy is widened.

Use the configured isolated EP1 ordinary and optimized Engine
test commands with a fresh target and the exact four C132 test
identities in the task record. Require the full discovery roster
and the selected completed results in both profiles, with the
applicable Clippy check. The independent Core observer reads
actual stored contributors and the committed report, including
the real fit and the expected raw enclosure refusal at the
admitted time. The disposable power Resume is delivered after
the real third append has been prepared. For the directed
outside-guard variant, have the original gate return the batch
before invoking the effect. Require the original receipt-history
control to fail at the post-commit gate observation and the
independent pair case to succeed. Keep the negative variant
outside the canonical graph. These controlled results supply
neither a production mapping nor native cross-process authority.

The C139 follow-up adds the exact quality-declaration and newest-root
projection cases to the four C132 direct selections. The distinct
authenticated newest observation supplies both a nonzero advertised root
contribution and a representable raw projection on mapping revision seven.
Retain the displaced raw-refusal and middle-advertised cases. Check the
actual retained and projected contexts and the independently expected
enclosure endpoints. A disposable substitution of the newest peer terms at
the real raw projection must fail the new case while the pair neighbor
passes. The original and extended Cargo metadata reader also has a focused
contract check, `python3 -X dev -Werror -B -m unittest -v scripts.tests.test_guarded_core_metadata`.

For the [C84 quorum comparison](tasks/s1.3-source-selection-readiness.md#c84-automatic-correction-after-loss-of-quorum--15-december-2026)
with the [C100 controls](tasks/s1.3-source-selection-readiness.md#c100-fresh-surviving-peer-and-unequal-phase-weights--16-december-2026),
copy [quorum_cycle.rs](tools/chrony-comparison/quorum_cycle.rs)
into the isolated time-core tests directory. Append the following
declaration to that copy of automatic_correction.rs.

```rust
/// Isolated controlled observation, C84.
#[cfg(target_os = "linux")]
#[path = "quorum_cycle.rs"]
mod quorum_cycle;
```

Select the original three cases under `automatic_correction::quorum_cycle`,
both `fresh_survivor_cannot_lower_saved_quorum` and
`unequal_distances_drive_physical_intent_and_residual` in that module
and the two existing cases in `automatic_correction` named
`no_effect_retry_preserves_selected_reference_window_and_original_deadlines`
and `known_residual_uses_remaining_intent_and_original_reference_deadlines`.
Use the portable default time-core integration target, ordinary and
release profiles, one test thread and the frozen dependencies.
Compare discovered and executed identities and the filtered remainder.
Keep C84's original loss fault with its source. For C100, run the
two specified substitutions individually in disposable copies.
Require only the fresh-survivor case to fail on a reduced saved
minimum and only the unequal-distance case to fail on substituted
phase deviations. Check each actual branch and all six neighbors.
Preserve the unmodified public controller and original test roster
in the product.

For the offline [C79 comparison](tasks/engine-transport-pilot.md#c79-controlled-protected-measurements-at-the-history-boundary--15-december-2026),
use only private Linux test copies. Include
[protected_quality.rs](tools/chrony-comparison/protected_quality.rs)
as a child of the KE recovery worker tests. Keep all four original
admission decisions. Only the conditional calculations at positions
1, 2 and 4 reach the private record. Require separate KE owners for
the two jobs. Keep the exact phase private even without a date field.
After checking the digest and the record contract in C79, place
`protected.observations` beside
[protected_history.rs](tools/chrony-comparison/protected_history.rs)
as a child of the existing conditioned_fit integration tests.
Use the two original reports with one shared processing endpoint per
run. Current precision and the lifetime are experimental inputs.
The two tools are outside both product graphs. Do not check in
the records, binaries or diagnostics.

For [two joined jobs](tasks/engine-transport-pilot.md#four-original-protected-ages-at-the-second-terminal-processing-read--13-december-2026),
use the second job's terminal read for all four receive ages.
Check the original trailing captures against a separately scripted
second endpoint. Require equal and later second starts, plus refusals
for a reversed or expired read, an incomplete job and observed power
delivery. Deliver resume after receiving releases its lock and before
each job detaches, one job at a time. Both jobs must keep their
individual ages while the combined result stays absent. Both KE profiles require the healthy provider reuse,
late power and idle resume cases. The paired Windows witness requires
the first job's endpoint by the next pre-send, both endpoints before
cutoff and all four additions to reconstruct that same second endpoint.
Use the facade build for that consumer. The portable timing writer
exercises the shared per-job check and the single-job output path.
Both profiles require the mapping reissue, bundled midnight and
joined calendar withdrawal cases. In the [reissue case](tasks/engine-transport-pilot.md#original-mapping-reissue-between-joined-receipts--13-december-2026),
withdraw and reissue identical mapping values before either decision
and again in a separate job between decisions. In the latter case
retain the first result and delay. The terminal leg must report
`MappingWithdrawn` without a delay. Neither old job can supply a
pair. Require one paired observation on each fresh acquisition. The
optimized profile additionally requires the startup discriminator in
the prepare_entered binary. Compare the independent plan with discovery
and execution by binary and test name. The archive replay fixture
includes one extra discovered case to check that replay preserves the
whole listing. An equal number of substitutes cannot replace a required
case. For product tests the pinned Nextest report must
identify each binary once, match case and suite identities, and declare
exact test counts and zero errors, failures and skips per suite and overall.
The passing shape assumes the configured zero retries and no stored success
output. Recheck the [reader](scripts/verify.py) and its
[controls](scripts/tests/test_engine_ke_dependency_profile.py) when changing
the runner or report format.
Other product commands keep 90 CPU seconds, 4 GiB and 300 seconds. The 128-task
inner limit, isolation and complete hardening remain in force. Receipts record
each selected profile and the effective shared wall allocation.

#### Distinguish CI checks from qualification

The Rust workflow opens its portable job with a run and candidate summary.
A green run covers the jobs and cases that ran. Mutation, line coverage
and native behavior each require their own evidence on the same inputs.
A missing summary, skipped job or partial campaign supplies no acceptance.
Keep the 90% security-primitive executable-line gate and the 95% mutation
gate per critical source file. Never aggregate away a failing file.

Require a concrete history for changes to correction or receipt state.
Derive its expected bounds and effects independently of the implementation.
Include a healthy boundary, a nearby refusal, the state left by that refusal,
interruption, retry, recovery and the first lawful replacement after expiry.
Both Core rows require the [overlap and retry history](crates/time-core/tests/automatic_correction.rs)
in the integration binary. In both default and KE builds, ordinary and
optimized discovery and JUnit must retain the [series](crates/nevrotick-engine/tests/private/series.rs)
and [address-round](crates/nevrotick-engine/tests/private/address_round.rs)
attempt timing cases in the Engine unit binary. The [roster controls](scripts/tests/test_engine_ke_dependency_profile.py)
replace each identity in both reports while preserving the count.
Engine KE requires actual observers of timing,
generation, socket identity, receiver ownership and suspend state.
The [site and attribution checks](scripts/tests/test_engine_semantic_controls.py)
run in portable CI. Include them before committing changes anywhere
in a source file that contains a pinned assertion. Resolve each panic
location in the actual staged build from the exact assertion, owning
function and any distinguishing preceding line. Require a unique
match within the reviewed rustfmt layout and a file of at most
1 MiB. The suspend control checks the assertion after `drop(active)`.
An unrelated insertion moves the diagnostic. A stale coordinate or
a second matching statement with the same context must refuse.

```sh
python3 -X dev -Werror -B -m unittest -v scripts.tests.test_engine_semantic_controls
```

Run the [isolated substitutions](scripts/verify_engine_semantics.py)
when changing these sites or observers, using the admitted toolchain,
Nextest and vendor paths and a fresh absolute output outside the checkout
on the private Linux filesystem.

```sh
python3 -X dev -Werror -B scripts/verify_engine_semantics.py \
    --toolchain-dir "$toolchain" --nextest "$nextest" \
    --vendor-dir "$vendor" --output-dir "$evidence/semantic"
```

Keep stdout, exit status and all six XML reports. Each returned child
has a separate status record before the runner checks its report.
An absent or invalid report leaves that case incomplete even when its
exit code matches the expected fault. The runner checks available space
on the staging filesystem against the remaining logical copy size,
including configuration and substitution growth. It samples free space
again during the copy and execution. Concurrent writers and filesystem
allocation overhead can still consume that headroom.

One unchanged build
must pass all six selected cases. Each subsequent build changes one site
in a fresh copy. Its designated assertion must fail at the reviewed Rust
location with the expected diagnosis and all five neighbors must pass.
Review any change to the owner, selected context or statement before updating the matcher.
For the send-return substitution check both raw instants, their 3 ns
separation and the unexpected first read at the original assertion.
The runner allows 120 seconds per build and 480 seconds total, with a
5 GiB free-space floor. These checks do not enter the generated mutation
denominator. Full campaigns retain their existing admission and review.

Rows run with a read-only source snapshot, cleared environment, isolated network
and owned output inside bubblewrap. The verifier admits pinned tools and source
bytes, checks sandbox boundaries, records effective checker/configuration hashes
and rejects input drift. Resource/time/output bounds remain distinct from hard
cumulative quotas. There is no host-execution fallback and no automatic download.
`--json /path/to/new-receipt.json` retains the selected row's output. The nextest
store is redirected only in the owned snapshot so reports stay in writable output;
test policy and the repository configuration remain unchanged.
For a later GNU runtime observation, give the portable lane a new `--output-dir`.
It retains the actual `nevrotick-observe` image before temporary build disposal,
with its exact hash/profile/target in `engine_artifact`; it verifies copied bytes
and owner execution permission. A compiler/test pass alone supplies no CLI journey
or native Windows observation.

### Registry dependency cooldown — selected 13 November 2026

[OD-19](docs/nevrotick-owner-decisions.md#23-od-19--14-day-registry-dependency-cooldown)
requires routine registry selection to use **14 days / deny** on admitted Cargo
1.101.0. `.cargo/config.toml` and the shared exact context guard reject weaker,
additional, inherited or ancestral policy. CI explicitly removes its compiler
manager's inherited `RUSTUP_TOOLCHAIN` before direct guarded entrypoints; other
unreviewed overrides remain visible and rejected.

The existing schema-3 policy's `cooldown_admission` binds the exact accepted
pre-policy lock without claiming retrospective age. Any new/imported/manual/bot
registry graph must pass baseline reproduction, full lock/edge comparison,
publication-time checks for the entire direct/transitive delta and the usual
source/feature/licence review before archive/vendor or frozen execution admission.
`prepare-product.py` enforces that graph decision before fetching and publishing
archives. `verify.py` enforces it before product execution. Neither locked builds
nor vendor checksums establish fresh age eligibility.

For an already-authorized update, leave this accepted checkout untouched and use
an owned private candidate containing its real manifests/source, exact config and
proposed changes, omitting Git/build outputs. Provision a separate private empty
filesystem of at most 512 MiB/16,384 inodes, as for metadata acquisition. The
structured metadata-only resolver accepts no free-form Cargo/configuration argv:

```sh
python3 -B scripts/dependency_cooldown.py \
  --candidate-root "$NV_CANDIDATE" --baseline-lock "$NV_ACCEPTED_LOCK" \
  --proposed-lock "$NV_IMPORTED_LOCK" \
  --operation precise --package "$NV_PACKAGE" --version "$NV_VERSION" \
  --toolchain-dir "$NV_TOOLCHAIN" --quota-root "$NV_QUOTA" \
  --output-dir "$NV_NEW_RESOLUTION"
```

Omit `--proposed-lock` for an ordinary scoped update. A manifest/feature/target/patch
change uses `--operation workspace`; a separately owned first resolution uses
`--scope standalone --operation initial` with no existing/baseline lock. Standalone
results cannot supply root-product approval. Git/custom-registry transitions need
their existing separate source/age admission; they receive no silent exemption.
The fixed `--scope cng-lifecycle` selects the nested
`tools/crypto-cng-lifecycle/Cargo.toml` and lock from the complete containing
candidate. The local Core-edge transition uses `--operation workspace`, its
exact predecessor `--baseline-lock` and reviewed `--proposed-lock`, without
`--package`, `--version` or `--exception`. The resolver requires the resolved
root manifest context, exact standalone inputs and zero registry delta. Review
actual nested lock bytes, retain the original scope's source and metadata
receipts, and update the standalone input owner. Fresh target/feature checks
remain due on the exact successor; this route grants no native qualification.

The fixed `--scope nts-ke-peer` selects `tools/crypto-cng-lifecycle/Cargo.toml`
and its nested lock from the **entire repository candidate**. Retain the exact
accepted peer lock with the local Core edge, manifest and deny policy in that
snapshot. The reviewed C220 resolution, re-admitted on this baseline, requires `--operation precise --package pin-project-lite@0.2.17 --version 0.2.19`,
its accepted nested `--baseline-lock` and exact `--proposed-lock`, with ordinary
14-day policy. The resolver verifies the actual generated lock bytes, complete
graph, singleton registry delta and explicitly unyanked selected sparse record.
Peer receipt validation requires the fixed baseline identity, delivered lock
and actual Cargo configuration bytes. The actual C263 metadata-only resolution
reproduced the approved singleton delta; the standalone input owner now pins the
successor. The earlier precise operation remains fixed to its historical
Core-edge predecessor for receipt reconstruction. The exact successor vendor
was restored in C263, the two advisory/dependency rows passed in C266, and
C267 passed both Clippy targets and both 31-case GNU profiles. Static artifact
and native qualification remain due. This fixed scope accepts no exception
and supplies no approval for either product or service fixture graphs.
The resolver exports a new generated lock and small resolution decision, never
writes the accepted checkout/policy/vendor and executes no package code.
Review the full delta and retained publication records. The accepted policy/code
pin and its small code-owned baseline checkpoint are updated together after the
existing graph review. This checkpoint carries graph/admission hashes and earlier
exception references, not another package inventory or audit database.

An urgent precise update additionally needs an individually accepted OD-04
receipt via `--exception "$NV_DECISION"`. The initial exception map is empty;
an arbitrary JSON claim of owner approval cannot grant it. An admitted exception
covers the entire resulting delta and injects `allow` into that one child only.
Fresh normal invocations remain 14/deny; unchanged previously approved locked
versions retain their earlier decision. Missing publication evidence for a new
registry version remains unadmitted absent such an exact exception.

`refresh-product-advisories.py` still runs only locked metadata refresh and RustSec
acquisition: identical lock, no crate source download, quota and source/context
bookends. Its receipt binds the actual cwd/config and is **not** cooldown approval.
Age protection does not cover git/path/vendor sources or `cargo install`, and
Cargo itself permits missing `pubtime` and already-locked versions. The graph
admission boundary records these limits. Use `test_dependency_cooldown.py` for
real isolated sparse-registry selection/refusal/override controls and the existing
focused graph/publication/refresh tests for their respective boundaries. Results,
frontend execution limits and product/native gaps belong to the
[existing build task](tasks/build-optimization.md#accepted-14-day-dependency-cooldown--13-november-2026).

For first setup, select new external destinations and run acquisition separately:

```sh
python3 -B scripts/prepare-product.py --vendor-dir /path/to/new-vendor --configure --scratch-root /path/to/build-scratch
python3 -B scripts/refresh-product-advisories.py --acquisition-root /path/to/private-quota-mount --cargo-home /path/to/new-metadata --receipt /path/to/new-metadata-receipt.json
python3 -B scripts/verify.py --lane dependencies --advisory-receipt /path/to/new-metadata-receipt.json
python3 -B scripts/verify.py
```

Advisory acquisition now requires a caller-provisioned, empty, private dedicated
filesystem with total capacity at most 512 MiB and 16,384 inodes. The script
checks actual capacity before starting its writer; it never mounts or elevates.
CI owns its temporary quota mount and cleanup. Metadata bodies, namespaces,
receipts and exported copies have separate finite admission limits; a timeout
alone is not a storage quota. Existing snapshots remain usable only after bounded
content, lockfile and freshness checks. No fresh fetch or native qualification is
implied by a helper test.

The acquisition sequence is pinned `cargo update --workspace --locked`, then
`cargo-deny --locked fetch db`. Cargo refreshes registry metadata while preserving
the exact lockfile; cargo-deny's `fetch index` also fetches dependency sources and
must not be used here. Each stage checks the lock and bounded inventory, refusing
crate source/archive payloads. The receipt records both actual commands and uses
the earliest acquisition start for freshness. The controlled sparse-registry test
`scripts/tests/test_advisory_cargo_refresh.py` runs after compiler preparation in
CI; it compares actual metadata-only acquisition against an archive-fetch control
without compiling packages or contacting a public registry.

[`bounded_download.py`](scripts/bounded_download.py) owns streamed setup/CI byte
limits, HTTPS redirect-origin admission and digest-before-publication. The xwin
terms request uses the fixed policy URL/hash pair, and consumers recheck their
actual immutable bytes. The Windows PowerShell companion rejects redirects and
requires timeout-capable body streams; its changed behavior still needs native
qualification. These helpers perform no installation or security-policy change.

The actual AccessKit subclass's std-only facade controls have a separate entry:
`python3 -B scripts/verify-accesskit-subclass.py --toolchain-dir /path/to/pinned-toolchain --output-dir /path/to/new-external-result`.
It uses the existing admitted tools and isolated runner, checks discovered and
executed tests, and supplies no Linux AccessKit backend or native Windows result.
The [imported-findings record](tasks/codeql-cloud-handoff.md#imported-full-repository-findings--9-november-2026)
retains source results and remaining Windows/metric gates.

`prepare-product.py` verifies bounded archives and their reviewed extracted-file
maps against the complete current [schema-3 dependency policy](policy/ui-m0-dependencies.json)
and `Cargo.lock`, including inert metadata-only registry records, without executing
package code. At the 6 November refresh this is 534 registry identities:
253 selected records plus 281 metadata-only records. The two separately pinned
local derivatives retain their own source admission. `--configure` requires an absent private
`~/.local/share/nevrotick/ui-m0.json` pointer; it never replaces an existing one.
The verifier reads `vendor_dir` and `scratch_root` from that pointer, while explicit
`--vendor-dir` and `--scratch-root` select another admitted location. Put large build
outputs on the selected Windows drive when appropriate. A small owned Linux copy
of vendor/metadata inputs can avoid DrvFS per-file overhead; preserve and verify
the same file maps. Refresh metadata into new locations when needed and pass the
new receipt explicitly. Portable/Windows rows do not silently refresh or rerun the
dependency row; complete that admission before executing newly admitted graph code.
An old sixteen- or twenty-five-source vendor pointer cannot admit this graph;
even a complete older vendor must match the current identities and file maps.
Select an already admitted complete vendor explicitly with `--vendor-dir`; do
not overwrite shared host configuration or fetch during verification.

The root [deny.toml](deny.toml) deliberately retains the bootstrap GPL-2.0-only,
no-build-script and no-duplicate-exception baseline. The dependency row generates
its configuration solely inside the owned source snapshot. For schema 3,
`product_deny` in [the verifier](scripts/verify.py) derives exact per-crate licence
exceptions from the selected target's reviewed records, including the separate
GPL-3.0-only grant for `nevrotick-ui`; selected licence conjunctions remain
conjunctions. Build-script permissions and duplicate exceptions come from that
target's exact policy row. Reviewed archive-file bypasses retain their pinned
paths/checksums, and held-provider, advisory, source and remaining ban rules stay
in force. These are scoped package/target allowances, not global licence or
duplicate-version relaxations. Running direct `cargo deny` with the root
baseline will reject this product graph; use the shared dependency row.

The Windows row additionally needs `--xwin-config` and `--xwin-inventory`, or the
corresponding pointer values. Its full selected-library inventory is bound to the
acquisition receipt and checked before/after linking. The current installed-input
inventory does not reproduce archive-to-installed parity: the earlier verified
acquisition pruned its payload copies. Target CFG/ASLR/DEP flags are retained from
[.cargo/config.toml](.cargo/config.toml); inspect the emitted image before claiming
effective protections.

The configured host's reviewed inventory is
`%LOCALAPPDATA%\NevroTick\ui-m0\xwin-installed-inventory.json`, selected by its
private pointer. It covers all 529 files in the admitted x64 CRT, SDK UM and SDK
UCRT library directories. Neither `setup-xwin.py` nor `prepare-product.py`
generates this inventory. A fresh host must separately review its acquisition
receipt and installed library bytes, then record that inventory before the Windows
row can run; copying an unrelated host's inventory or merely hashing unreviewed
installed inputs does not establish their provenance. Portable verification does
not require the Windows inventory.

Current Slint native preparation and evidence follow
[S0.5](tasks/s0.5-ui-comparison.md) and the
[GUI handoff](tasks/slint-gui-handoff.md#not-implemented-or-not-qualified),
under their existing prerequisites and execution holds. The retained
`ui-m0-windows.ps1` helper expects historical Win32 child-control IDs and classes;
it is not a Slint observation harness and must not be used to qualify the current
Slint executable.

**Historical Win32 UI-M0 recipe:** when reproducing that original candidate
under its own authorized observation scope, use the ordinary Windows account
with exclusive desktop interaction. Copy [ui-m0-windows.ps1](scripts/ui-m0-windows.ps1) to a local Windows
path and verify its SHA-256 matches the repository file; also match the executable
to the cross-build receipt. This avoids a RemoteSigned rejection of a WSL UNC
script without changing execution policy. With those local paths:

```powershell
powershell -NoProfile -File 'C:\owned\ui-m0-windows.ps1' -ImagePath 'C:\owned\nevrotick-ui.exe' -OutputDirectory 'C:\owned\new-ui-m0-observations'
```

`ImagePath` must identify the owned historical Win32 executable, bound to its
original cross-build receipt; `OutputDirectory` must be new. The helper observes
those controls and window lifecycle and records bounded resource
samples. Its existence or a cross-build is not a passed native run, accessibility
qualification, sustained leak/soak result, P0 completion or release evidence.
Keep TLS/provider, production-license, service/clock laboratory and signing holds.

## Code-navigation tools

Serena's project configuration selects Rust; use initial_instructions and the
returned Serena session before activation. SocratiCode uses the absolute checkout,
current indexing status and the registered document contexts. Probe supplies
Rust search/extraction without a persistent index. Context-mode processes large
output; Context7 and primary upstream sources resolve API questions. Root
[AGENTS.md](AGENTS.md) describes when to choose each tool. Existing connection
history is not a fresh runtime qualification. UI-M0 now supplies Rust source for
navigation; confirm current indexing before relying on its application graph.

On this workstation, `.serena/project.local.yml` disables language-server startup
with `language_servers: []` while the coordinator owns Cargo execution. The shared
project configuration still selects Rust. The installed adapter otherwise enables
automatic Cargo/build-script/check work; its project-specific initialization
overrides currently require a trust setting that is not enabled. The empty local
language list avoids changing global trust. This source-backed local setting has
not been exercised by another activation; use Probe without LSP or direct reads
until language-server startup is deliberately admitted. Changing configuration
does not stop an already-running server.


The workstation restriction above governs activation; apply the following
procedures only within the currently admitted scope.

### Serena: exact Rust symbols and safe symbol edits

Once Rust source exists: definitions, implementations, references, diagnostics,
symbol-aware edits. Call `initial_instructions` first, then `activate_project`:
`project` = absolute checkout; `session` = returned **Serena session ID**, not
MCP/client ID. Use symbol overview, definition/body, referencing-symbol queries
as needed. Retrieve body before replacement; inspect affected callers.
`.serena/project.yml` selects Rust; restart Serena connection after project
configuration changes. Empty application symbol graph before source expected.

### SocratiCode: discover owners and retrieve architectural context

Semantic search for unclear owner/terminology; relationship queries for cross-file
impact. Pass absolute `projectPath`; check `codebase_status`, wait for completed
indexing before semantic code search. List `codebase_context`, then
`codebase_context_search` with actual `artifactName` from
[.socraticodecontextartifacts.json](.socraticodecontextartifacts.json).
Read canonical file directly if unregistered/unindexed. Respect configured watcher
mode; `codebase_update` for necessary immediate catch-up. Confirm consequential
results in current files/callers; index locates evidence.

### Probe: fast source search without persistent indexing

Use `search_code` for Rust keywords, identifiers, syntax-aware discovery; then
`extract_code` for complete definitions with absolute project/file paths.
Enable `allowTests: true` for test extraction; default excludes tests. Keep
gitignore filtering enabled to exclude generated Cargo output. Documentation/
configuration literals: Probe `grep` or `rg`.

### Context-mode: large reads, output processing and retrieval

Bulk docs/logs/diffs/build/test output: `ctx_execute`, `ctx_execute_file` or
`ctx_batch_execute`. Process data; return relevant sections/counts/observations,
not complete-file dumps. Use absolute paths; non-shell execution may start in
sandbox directory despite `cwd`. Label indexed sources specifically; scope
`ctx_search` with `source`. Confirm current bytes before relying on retained
excerpts. Check summaries preserve exit codes, selected/executed counts, first
failures, raw-evidence locations. Use code tools for symbol analysis.

### Context7: library and API documentation

Current crate/library/SDK APIs, configuration, migration: `resolve_library_id`
first, then `query_docs` with returned ID. Skip resolution only for user-supplied
exact `/org/project[/version]` ID. Match requested/pinned version when available;
reconcile examples with actual Cargo feature graph/platform. Focus queries;
respect current call limits. Never send credentials/private code/sensitive data.
Missing coverage/version evidence: use official docs/pinned upstream source;
state remaining gap.

## Fixture semantic-state guidance

The standalone `tools/state-guidance/` lane uses LibAFL/bolts 0.16.1 and the
admitted Rust 1.99.1 GNU toolchain. It adds no shipping workspace member or
product dependency. The pure versioned action driver calls the real
`ntp-exchange` association and checks a separately authored scalar model.
A reviewed wrapper instruments only the three selected pure product crates.

Both crates have defaults disabled in the
[engine manifest](tools/state-guidance/engine/Cargo.toml). Selected `libafl`
features are `derive` and `serdeany_autoreg`; selected `libafl_bolts` features
remain `std`, `derive` and `serdeany_autoreg`. Optional `libafl/std` was removed
after the original graph's audit reported unmaintained `bincode 2.0.1`
(`RUSTSEC-2025-0141`). The warning receipt remains historical; the change used
no upstream patch or ignored advisory. The current [lockfile](tools/state-guidance/engine/Cargo.lock)
contains 130 packages, with 101 in the selected GNU host graph. A fresh private
RustSec advisory-only audit reported zero vulnerabilities and zero warnings
for this exact lock. Yank status was outside that audit's scope; this is no
registry/index or full security/release qualification. The supervisor requires
the pinned passing exact-lock advisory receipt as part of admission.

```sh
python3 -B tools/state-guidance/run.py
python3 -B tools/state-guidance/run.py --controls --output-dir /absolute/existing-parent/new-controls
python3 -B tools/state-guidance/run.py --compare --output-dir /absolute/existing-parent/new-comparison
```

These are offline guarded commands. Fresh output must be outside the checkout
and installation; the parent must already exist. The private schema-1 pointer
`~/.local/share/nevrotick/state-guidance-installation.json` locates the installed
payload. The checkout's `tools/state-guidance/policy.json` pins its manifest, source,
recipe, native dependencies and qualifying controls. Changed bindings fail closed;
comparison requires controls for the exact candidate. Reading a skill does not
install, rebuild or repin tools. The installer retained exact lock/vendor/source
and compiler provenance in its private installation evidence directory.

The default corpus includes pending-request creation, completion, socket
rejection/recovery and stale-cancellation sequences. Its `arm` action creates a
pending request; it does not refer to ARM processors. The corpus-only follow-up
kept the x86-64 build fixed and requalified the changed seed recipe and controls.

The engine also provides an explicitly selected effects oracle and a lifecycle
mutation operator. Legacy calls keep baseline mutations and strict comparison.
The effects lane checks observable state/completion effects before continuing a
returned-error difference, and retains the first diagnostic input separately
from the coverage corpus. The lifecycle operator remains optional: the bounded
four-fault experiment improved cancellation sensitivity but regressed context
invalidation search. Its common training corpus excludes the default
stale-cancellation input, which already triggers one of the new private variants.
See the [fault-suite results](tasks/s1.1-deterministic-harness.md#bounded-fault-suite-and-mutation-follow-up-1-november-2026)
and [experimental admission procedure](.agents/skills/testing/qa-state-guided-fuzzing/references/backend-workflow.md#compare-fault-classes-oracle-objectives-and-mutations).

The completed bounded pilot, mixed results and later corpus experiment are recorded in the
[S1.1e follow-up](tasks/s1.1-deterministic-harness.md#semantic-feedback-follow-up-31-october-2026).
Use [state-guided fuzzing](.agents/skills/testing/qa-state-guided-fuzzing/SKILL.md)
for consumer/feedback selection and the corresponding skill reference for limits.
This lane qualifies fixture forwarding, oracle/feedback sensitivity and finite
search observations. It supplies no NTS, sanitizer, native Windows, performance
budget or release result. Existing cargo-fuzz, Miri, Loom, Kani and native
verification workflows retain their separate purposes.


### Baseline-feedback final qualification

**Completed 11 November 2026 — selected GNU-host fixture checkpoint only.**
The [frozen Core task input](tasks/s1.3-source-selection-readiness.md#baseline-feedback-qualification-completion-routing--10-november-2026)
owns REQ-8/10/11/14/15, CHECK-7/8/10/11/14/25 and AC-19. Actual achieved-baseline
feedback is integrated with the existing chart, frequency, settlement and exclusive
phase owners. The selected contracts, executable-line coverage, five whole-owner
mutation campaigns and exact mutation union pass on one frozen admission.

Product identity: `965ff48ba5da91e58aac12d45469601548ddd8720fcf1257ba156cdf8ac1ce36`
(443 inputs). Final policy:
`0b1c8e17d66b877fcabf7d199226afd5d053ebec8ad9ea2c2921cf83a265518b`.
All eight final receipts join the same 473 captured source identities, 59 protected
pins and admitted tools. Stable Rust 1.99.1 and ten isolated mutation workers retain
the existing 90% executable-line/95% adjusted mutation gates and 90-second build,
60-second test and 1,200-second campaign budgets.

Ordinary-v11 passes 557 ordinary/557 optimized tests, 103 doctests and all eight
selected lanes. Its receipt is
`9b36d6f18c6639e5843c7dbde84b3f6c8d8052b4abee4e96a594eb67effc8873`;
reuse is limited to unchanged product/configuration/tool identities, not its older
helper admission. Every final mutation campaign independently executes the exact
660-case baseline. Fresh coverage executes its exact 335-case roster. Fresh external
contracts verify 23 intended compile-time refusals and two actual legal executions;
the issue/settle legal helper remains compile-only, while ordinary integration tests
supply actual trajectories.

| Owner | Covered executable lines | Generated | Caught | Compiler-unviable | Equivalent misses | Adjusted score |
| --- | --- | --- | --- | --- | --- | --- |
| State | 597/613 (97.39%) | 194 | 95 | 93 | 6 | 100% |
| Numeric | 1175/1263 (93.03%) | 277 | 201 | 74 | 2 | 100% |
| Phase | 1604/1709 (93.86%) | 484 | 313 | 170 | 1 | 100% |
| Rate delivery | 330/332 (99.40%) | 50 | 23 | 27 | 0 | 100% |
| Chart | 594/618 (96.12%) | 140 | 69 | 71 | 0 | 100% |

All 1,145 variants reconcile as 701 caught, 435 compiler-unviable and nine actual
reviewed equivalent misses. There are zero timeouts or unresolved survivors.
Equivalents receive **zero kill credit**. State's raw 95/101 score (94.05940594%) and
native exit 2 remain recorded; only its six exact independently reviewed source
equivalences yield the adjusted 95/95 score. Numeric and phase likewise retain
native exit 2 and their two/one equivalent misses. The
[source arguments](tasks/phase-plan-analysis-equivalences.md) are bounded human
semantic reviews, not machine-checked product proofs.

Independent raw review joins every descriptor, diff, actual compiler/assertion
cause, complete baseline and retained configuration/tool identity. Exactly the
34 formerly missed non-equivalent variants become catches: two state, eight
numeric and 24 phase. The final reader passes 246 controls. The faithful intended
candidate additionally passes 512 Python tests, 66-skill validation and all three
workflow checks with healthy/rejection controls. Final publication binds the
complete materialized Git tree and its redacted history/source scan, including
these narrative updates.

The generated inventory excludes 18 `new` constructors and Garde derive/callback
wiring. Named direct-validation, geometry, exact-ratio, lifecycle, public-constructor
and external-contract alternatives execute in their recorded scopes; see the
[captured generation mapping](tasks/s1.3-source-selection-readiness.md#frequency-feedback-source-integration--10-november-2026).
Generated scores establish sensitivity only to generated faults. Branch/MCDC,
all-function and arbitrary-wiring-fault coverage are not established.

Receipts are uncompressed `verification.json` files under
`/home/david_osipov/.local/share/nevrotick/phase-plan-20261108-v1/<name>/`:

| Receipt directory | SHA-256 |
| --- | --- |
| `base-feedback-contracts-v4` | `a585f1f789f8d0e4440c8e12ed745f2d826aace8c7ffa1dd89549fbf0e7f0e7e` |
| `base-feedback-coverage-v4` | `df7606681b7d5808fbadade205e384e275a8e2e57aeefe4dc1eeebc9ae98be66` |
| `base-feedback-mutation-state-v2` | `c57b377c91afe88b3359293424fe17056abd28d1ffbcfd5d3ae425721cd15c66` |
| `base-feedback-mutation-numeric-v2` | `607b96cfe13b4e9822015b6ce30119972050ffe6e355b243c279958634941944` |
| `base-feedback-mutation-phase-v3` | `6506a93638179054f17579bcb596461da8294e0161024b1be8118675ec4a50ee` |
| `base-feedback-mutation-rate-v5` | `dd979d5786b5e43d31b4fe84782014cf984ec237edbab912e370777fa81b5466` |
| `base-feedback-mutation-chart-v3` | `a7c50de2f4bad5123a97ca47feeca48d64961a004f2bcc2176fc2530e1e2fbea` |
| `base-feedback-union-v1` | `586d6eec10f8a015d5078b5d6ffd863a007e83342c2d59200b1d6c155cb1f698` |

Original incomplete diagnostic receipts remain unchanged; repaired historical
reads were never relabelled as fresh passes. Superseded v3 contract/coverage build
targets were deleted after their replacements passed, preserving source, raw
receipts and current mutation-union artifacts. No evidence archive was created.

This closes the selected Linux fixture checkpoint, not S1.4/P1, production sample
eligibility, an integrated production controller, native Windows/TLS/trust/service/
clock authority, package or release qualification. The Engine address-round source
retains its separately recorded unchanged-source evidence; its older admission
remains closed against the later Core/helper tree.

The association/request preparation route at this checkpoint is historical.
The [13 November source checkpoint](tasks/engine-transport-pilot.md#complete-current-inventory-and-data-only-adoption--13-november-2026)
was signed and pushed as `5dd75df`. The preceding Engine work implemented the
[conditional numerical receiver](tasks/engine-transport-pilot.md#conditional-numerical-receiver--source-development-13-november-2026),
whose actual caller supplies `None`. The [Rust 1.100 receiver continuation](tasks/engine-transport-pilot.md#receiver-qualification-continuation--13-november-2026)
passes 410 ordinary/410 optimized tests (229 KE each), 34 ownership/privacy
compiler controls, 69 doctests, format and GNU/MSVC Clippy on the 595-input
candidate `82a19ffa`. Its synthetic forwarding faults are detected with zero
generated-mutation credit; native behavior is unqualified. Current Core/Engine
product work follows the [adaptive phase-correction child](tasks/s1.3-source-selection-readiness.md#adaptive-phase-correction--implementation-contract-13-november-2026)
inside the existing `FixturePhasePlanOwner`, with focused changed-code checks.
Future KE metric campaigns require complete fresh source/helper, test-roster
and reviewed-inventory admission before 90% coverage/95% mutation qualification.
Keep campaigns closed until that
admission; the 607/E9 results remain historical `964a9573` evidence. Public execution
stays one-shot and never-send by default; no source/host exit closes native or
product gates.
David accepted both cookie-policy A choices under NV-DEC-001: fresh wire cookies
with explicit never-invoked return, and zero-cookie rejection preserving healthy
Pending state. Their bounded EP2/EP3 source transitions exist; do not reopen the
choices or repeat their source preparation. Production issuers and qualification
remain separate obligations. Native,
fuzz and storage holds remain; UI/storage/optional tooling stay parked and formal
execution remains post-V1.
