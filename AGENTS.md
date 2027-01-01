# NevroTick agent guide

## Approach: the skeptical expert

Verify consequential claims against current source and evidence. Test competing
explanations. Distinguish facts, inference and uncertainty. Use numerical
confidence only with an explicit method.

## Start each task

1. Run `git rev-parse --show-toplevel`. Inspect HEAD, the index, dirty and
   untracked inputs, nested `AGENTS.md`, [manifests](Cargo.toml) and callers. Preserve concurrent work.
2. Start with [current work](tasks/README.md#current-work) and the
   [next product outcome](docs/plans/development-plan.md#current-v1-continuation).
   Use the [documentation guide](docs/README.md#plans-acceptance-and-execution-evidence)
   to find the affected workstream, owner and acceptance IDs. Search long records
   by heading or ID and check later corrections. After a pull or doc change,
   reconcile the affected §7 and [imported queue](docs/plans/development-plan.md#imported-hardening-work-queue)
   entries. Archived summaries are for resolving specific questions.
3. Apply [§5](docs/plans/development-plan.md#5-required-skill-reading-and-use-by-phase)
   for the stage, phase and changed guarantee. Read each required `SKILL.md`
   and triggered reference in full. Reuse unchanged guidance in the same task.
   Apply the [testing contract](.agents/skills/testing/CONTRACT.md) before checks.
4. Choose the next capability a real consumer can use or the specific
   requirement preventing it. Group related boundary, refusal and recovery
   cases with the healthy path. Before editing, name the observable exit,
   independent expectations, owner, due gates and total work and repair limits in
   [one checkpoint](docs/plans/development-plan.md#checkpoint-skill-application).
   A small edit may use a short chat entry.
5. At stage change, handoff or resume, follow [checkpoint guidance](.agents/skills/testing/qa-context-checkpoint/SKILL.md).
   After compaction, reload that entry. Recheck the candidate, remaining budget,
   live work, cleanup and open gates.
   If blocked, name the missing prerequisite and what would change it. Continue
   a ready product step without reopening an unchanged failed preflight.

Delegate [independent work](.agents/skills/planning/references/testable-slices.md#development-delegation)
when useful. Keep tightly coupled edits with one owner. Give each worker
the shared candidate, applicable contracts, disjoint assignment and evidence
locations. The coordinator reconciles
interfaces and checks the integrated result. Apply [bounded feasibility](.agents/skills/planning/plan-code-change/SKILL.md)
to uncertain prerequisites.

## Review commits

- For a routine “analyze new commits” request, compare the verified previous
  review head to a freshly resolved branch tip. If the base is unknown or
  diverged, establish and disclose the range before drawing conclusions.
  Trace changed guarantees through real callers. Check applicable repository
  requirements, impacted earlier findings, targeted controls and exact-head CI.
  Report the range, capability change, new or resolved findings, limits and
  next checkpoint. If nothing changed, report relevant CI or evidence changes.
- Use the [full independent audit](.agents/skills/testing/qa-independent-commit-audit/SKILL.md)
  when explicitly requested or required by the work. Preserve its independent
  specialists and judge. Escalate a material unresolved cross-component issue
  to the appropriate independent review. A routine comparison cannot satisfy
  a required independent, phase, final or release review.
- Keep prior findings open unless evidence closes them. Revisit unchanged
  issues when new evidence, affected callers or the due checkpoint warrant
  it, or when asked. Avoid repeating a full report or unrelated campaigns.
  Commit reviews are read-only unless changes are authorized.

## Read the right authority

[Owner decisions](docs/nevrotick-owner-decisions.md) govern their accepted
scope. The [architecture](docs/windows-time-architecture.md) owns technical
contracts, [features](docs/windows-time-features.md) own journeys, and
[development §7](docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent)
owns current execution order. Task receipts own evidence. Preserve REQ, BND,
DEC, THR, CHECK and acceptance IDs. Route unresolved material choices through
[NV-DEC-001](docs/nevrotick-owner-decisions.md#6-od-04--decisions-when-evidence-makes-them-concrete).

- **Formal work.** [OD-10](docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
  defers compiler/solver proof jobs, extensions and pending proof-admission or
  metadata-consumer repairs until after V1. Retain exact historical proof
  scope and [post-V1 obligations](tasks/development-backlog.md#product-guarantees-still-open).
  Use the [proof-purpose rule](docs/nevrotick-owner-decisions.md#142-proof-purpose-and-completion--6-november-2026)
  for formal planning. Continue required nonformal verification, including
  90% security-primitive line coverage and 95% critical-file mutation.
- **Windows and feasibility.** [OD-14](docs/nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope)
  targets Windows 11 26H2 x64 and Server 2025 x64 Desktop Experience.
  Keep the exact Windows, fuzz and optional-storage holds in
  [§7 dependency order](docs/plans/development-plan.md#resume-in-dependency-order--23-november-2026).
  W11-W01 physical timing is held. Resume on changed reference or method
  evidence or an owner decision. Follow current §7 for the clock-revision
  supplier and Core admission. Apply W11 and ST-W assignments before affected
  adapters. The storage pause permits its scoped design work.
- **Hardening.** OD-07 requires `x86-64-v3` for Windows and exact target
  admission. Apply the strongest compatible supported per-role protections.
  Check [§15.4](docs/windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission)
  and [hardening §6.2–6.4](docs/windows-time-development-hardening.md#62-target-specific-windows-compilerlinker-settings).
  Record concrete compatibility exclusions. David owns any weaker release
  exception. Verify effective native state before awarding runtime credit.
- **Delivery.** [OD-05](docs/nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
  selects one complete direct MSIX and [TUF](docs/windows-time-update-assessment.md).
  Package and supported shipped files require verified signatures. Signing
  and trust remain deferred while source and package preparation continue.
  MSI requires a later owner decision. Preserve [release authority](docs/release-policy.md)
  and [signing custody](docs/windows-time-signing-guide.md). Require supported
  installed behavior and actual current admission before release.

## Simplify as you deliver

- Give each state one authoritative writer and each transition one
  implementation within its trust boundary. Prefer existing owners, concrete
  types and direct calls. Add an abstraction only for a current requirement
  or a specific error it prevents. Keep complexity that protects a required
  guarantee or earns a demonstrated benefit at the consumer.
- When a Windows design decision depends on missing evidence, use a
  [bounded experiment](docs/windows-time-architecture.md#experiments-and-product-decisions)
  within existing permissions and holds. Name the decision its result can
  change. Keep the experiment isolated until the evidence supports integration.
  Chrony is a behavioral reference, never a code-size target.
- Exercise the same decision and effect in tests. Control inputs at the edge
  and check results independently. Avoid parallel fixture logic and source
  rewriting to connect components. Keep deliberate fault injection isolated.
- Consolidate duplication in the path being changed. Preserve privilege
  separation, fresh checks at each effect, explicit contracts and all gates.
  Skip speculative frameworks, unrelated rewrites and separate cleanup campaigns.
- Scope verification by actual dependencies under the [reuse rules](.agents/skills/testing/CONTRACT.md#execution-efficiency).
  Reuse the admitted runner and vary its inputs. Keep exact provenance and
  required fresh checks. Change a binding only through its reviewed recipe.
  Unknown impact blocks reuse.

## Architectural constraints

- Keep the unelevated Slint UI, nonprivileged network Engine, narrow clock
  Broker and elevated lifecycle helper separate. Use [role-specific Windows
  adapters and portable IPC](docs/windows-time-architecture.md#34-shared-windows-adapters-and-diagnostics).
  Bound native work and hold permits until actual completion or recovery.
- Treat every product and programmatic input as potentially malicious, including
  authenticated, local, admin, signed, generated or previously accepted input.
  Bound NTP/NTS parsing and raw JSON/CBOR. In fixed JSON IPC, config and
  persisted records, require strict bounded Serde DTOs, private fallible Garde
  construction and current owner guards at effect. Reject `serde_json::Value`
  normalization, second runtime schema engines and `garde(allow_unvalidated)`.
  Review ownership of each skipped field.
- Every handwritten function/module/helper needs explicit input, output,
  failure, effect and lifecycle obligations. Use
  [source-visible types](docs/windows-time-architecture.md#source-visible-types-and-assumptions--18-november-2026),
  checked conversions, private checked representations and mandatory
  guards. Enforce invariants in release builds. Revalidate changed
  representation, context or authority. Test
  malformed and well-formed stale/unauthorized cases at the actual consumer,
  with healthy neighbors, bounded redacted rejection and zero protected effects.
- Use distinct time units, UTC, monotonic and active-awake clocks. Positive
  offset means Windows is behind. Estimator history uses acknowledged applied
  corrections. Enforce current authority, age, generations, cumulative budgets,
  power invalidation and W32Time ownership/restoration.
- [OD-02](docs/nevrotick-owner-decisions.md#v1-protocol-and-hardware-scope--27-november-2026)
  limits V1 inputs to network NTP/NTS and Roughtime bootstrap, with no
  user-owned timing-hardware prerequisite.
  Use NTS-only ordinary tracking and amended
  [OD-23 quorum](docs/nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy).
  Keep plain NTP explicit and labelled, hints TLS-only, and Roughtime effects
  under the [qualified broker recovery contract](docs/nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026).
  `Sync now` requests a bounded fresh check. Preserve the configured operator
  population, age and correction limits, and current broker authority.
- Keep unsafe code in narrow reviewed Windows adapters. Redact secrets and
  separate UI authentication, agreement, freshness, readiness and applied
  effects. Preserve original licence and exact feature/dependency provenance.
  Keep `Cargo.lock` versionable and exclude `target/` from Git/search indexes.

## Current UI milestone

[OD-13](docs/nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects Slint. GUI GPL-3.0-only and Chrony Core/Engine GPL-2.0-only are settled.
Start with the [GUI handoff](tasks/slint-gui-handoff.md), [S0.5](tasks/s0.5-ui-comparison.md)
and [UI-M0](tasks/ui-m0.md#acceptance-and-checks). Apply
[architecture §16.5](docs/windows-time-architecture.md#165-restricted-first-ui-milestone-ui-m0).
UI-M0 is unelevated and fixture-only. D1 theme/contrast/text/DPI, D2 production
backend handling and D3 full keyboard/Narrator/UIA remain deferred at their
existing triggers. Keep basic keyboard/editing, meaningful and sample labels,
disabled protected actions and scoped native window checks.

Use [design v0.4](docs/nevrotick-design-v0.4/README.md), the
[AVIF brand kit](docs/NevroTick-AVIF-kit-v1/README.md) and its
[manifest](docs/NevroTick-AVIF-kit-v1/manifest.json). Follow
[OD-15 localization](docs/nevrotick-owner-decisions.md#19-od-15--externalized-ui-translations-and-binary-catalogs)
and the [catalog design](docs/plans/ui-localization.md).
Validate JSON → CBOR → typed Rust → Slint/tray/notification/accessibility,
with code-owned contracts, literal sinks and whole critical-group English
fallback. UI-M0 permits no live network, DNS, production IPC, persistence,
services, elevation or clock effects. Qualify Slint with its own evidence.

## Choose skills by the changed guarantee

Apply the [repository skill index](.agents/skills/README.md), the
[phase map](docs/plans/development-plan.md#5-required-skill-reading-and-use-by-phase)
and the [testing contract](.agents/skills/testing/CONTRACT.md).

| Work | Start with |
| --- | --- |
| Scope, ownership and next slice | [plan-code-change](.agents/skills/planning/plan-code-change/SKILL.md) |
| Rust logic or checked contracts | [implement-rust](.agents/skills/implementation/implement-rust/SKILL.md), [implement-rust-contracts](.agents/skills/implementation/implement-rust-contracts/SKILL.md) |
| Wire/persisted compatibility | [evolve-data-contracts](.agents/skills/implementation/evolve-data-contracts/SKILL.md) |
| Native UI and Slint | [implement-native-ui](.agents/skills/implementation/implement-native-ui/SKILL.md), [implement-slint](.agents/skills/implementation/implement-slint/SKILL.md) |
| Services and Windows metadata | [implement-windows-service](.agents/skills/implementation/implement-windows-service/SKILL.md), [maintain-windows-metadata](.agents/skills/implementation/maintain-windows-metadata/SKILL.md) |
| Dependencies or Sandbox | [dependency-updates](.agents/skills/environment/dependency-updates/SKILL.md), [manage-windows-sandbox](.agents/skills/environment/manage-windows-sandbox/SKILL.md) |
| Security boundaries | [Security skill index](.agents/skills/security/README.md) |
| Test selection, triage and acceptance | [Testing skill index](.agents/skills/testing/README.md) |

## Tool selection

Resolve the checkout and pass its absolute path to project-aware tools. Use
[TOOLING.md](TOOLING.md#code-navigation-tools) for Serena, SocratiCode, Probe,
Context-mode and Context7. Use `rg` for text/files and Git for exact trees.
Use primary technical sources. Verify current tool connection/identity and
inspect actual manifests, build inputs and targets before execution. Use scoped
fallbacks and report limits. Tool installation, shared config edits and
scaffolding require a task need and authorization.

## Work, verify and finish

1. Trace producer → state → real consumer/effect. Reproduce the issue with
   a discriminating control where practical. Keep first failures and healthy
   controls. Setup failure and zero tests leave the claimed behavior open.
2. Run [focused controls](TOOLING.md#starting-implementation) while editing.
   Integrate related changes and cases, format, freeze and run shared checks
   once per required checkpoint. Before each repair or launch, check the
   [remaining allowance](.agents/skills/testing/CONTRACT.md#execution-efficiency).
   Stop the affected work when it cannot fit. A new checkpoint name, worker
   or session grants no additional attempts.
3. At each milestone say **what newly works**, **which requirement closed
   or remains open and why**, and **what V1 deliverable comes next**.
   If behavior is unchanged, identify the evidence gained or blocker found.
   Link to commands, candidate, results and holds in the owning task. Keep
   source, host, cross-build, native, package and release evidence distinct.
4. Clock effects, service replacement and MSI faults require owned disposable
   Windows fixtures and restoration. Routine tests use controlled peers.
   Preserve live work, index and receipts. Check authorization separately for
   editing, staging, committing, signing and pushing. A push grant covers one
   specified remote and branch update. See [publication controls](TOOLING.md#local-push-guard).

For skill changes run `python3 -B .agents/skills/scripts/check_skills.py`.
For checker/covered-contract changes run
`python3 -B .agents/skills/scripts/test_check_skills.py -v`. Keep imported
hashes/notices. Validate doc links and update covered `docs/SHA256SUMS.txt`
when present. Keep `AGENTS.md` below 32,768 UTF-8 bytes.
