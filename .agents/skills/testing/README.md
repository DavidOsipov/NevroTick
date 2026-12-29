# NevroTick testing skills

Read [CONTRACT.md](CONTRACT.md): shared scope/evidence/closeout rules. Choose only claim-proving leaves. Understood local work needs no orchestrator/full-system campaign. [SOURCES.md](SOURCES.md) retains all 36 donor mappings/current primary-source research; [LOCAL.json](../LOCAL.json) separately registers original workflows, including the data-flow skill. These are maintenance provenance, not mandatory runtime reading.

For a routine request to analyze new commits, follow the [incremental review](../../../AGENTS.md#review-commits).
An explicit independent audit or a mandatory independent review keeps its
own procedures and evidence requirements.

## Plan, coordinate and close

| Skill | Use |
| --- | --- |
| [qa-test-orchestrator](qa-test-orchestrator/SKILL.md) | Coordinate a substantial NevroTick verification task across Rust, protocol, Windows, UI and package evidence without imposing a full suite on local work. |
| [qa-test-planning](qa-test-planning/SKILL.md) | Design a bounded, requirement-grounded test plan for a NevroTick behavior or change before choosing fixtures, environments and tools. |
| [qa-environment-preflight](qa-environment-preflight/SKILL.md) | Establish tool, Cargo, target, Windows-machine and fixture readiness for selected NevroTick checks before substantial execution. |
| [qa-coverage-gap-analysis](qa-coverage-gap-analysis/SKILL.md) | Survey NevroTick behavior independently of existing tests to prioritize unassessed requirements and evidence gaps in a broad audit. |
| [qa-regression-selection](qa-regression-selection/SKILL.md) | Choose the smallest justified NevroTick regression set while accounting for indirect consumers, targets, features and recovery paths. |
| [qa-failure-triage](qa-failure-triage/SKILL.md) | Classify a NevroTick failed check causally before changing production behavior, assertions, fixtures or environment. |
| [qa-system-stabilization](qa-system-stabilization/SKILL.md) | Resolve NevroTick multi-stage or uncertain-coupling failures through finite obligation mapping, causal repair and integrated acceptance. |
| [qa-independent-review](qa-independent-review/SKILL.md) | Independently review NevroTick verification claims, tests and candidate changes against requirements and actual evidence. |
| [qa-independent-commit-audit](qa-independent-commit-audit/SKILL.md) | Use four independent specialists and a separate fresh judge. Reviewer 3 assesses each commit against code standards, contracts, all triggered skills and QA groups. Reviewer 4 assesses overengineering and delivery alignment. |
| [qa-subagent-dispatch](qa-subagent-dispatch/SKILL.md) | Dispatch independent NevroTick test/review tasks with clear boundary ownership, evidence identity and bounded shared resource use. |
| [qa-context-checkpoint](qa-context-checkpoint/SKILL.md) | Checkpoint or resume substantial NevroTick verification with current scope, evidence, owners, live effects and consumed budgets intact. |
| [qa-black-box-acceptance](qa-black-box-acceptance/SKILL.md) | Independently assess a frozen NevroTick candidate against known input and output facts after system stabilization or when input-to-output acceptance is requested. |
| [qa-final-qualification](qa-final-qualification/SKILL.md) | Assess final NevroTick verification evidence against a declared scope and exact candidate without promoting plans, skips or host checks into release passes. |
| [qa-pre-commit](qa-pre-commit/SKILL.md) | Review or prepare NevroTick staged content with preserved user staging and verification tied to the complete intended Git candidate. |
| [qa-skill-evaluations](qa-skill-evaluations/SKILL.md) | Evaluate new or materially revised skills, or demonstrated agent failures, using isolated tasks and independent outcome checks; wording-only edits need no campaign. |

## Choose a behavior/evidence layer

| Skill | Use |
| --- | --- |
| [qa-unit-tests](qa-unit-tests/SKILL.md) | Write or review focused Rust unit tests for NevroTick numerical, domain and state logic using independent expectations and controlled effects. |
| [qa-component-tests](qa-component-tests/SKILL.md) | Verify a bounded NevroTick component such as a controller, IPC client or native view with explicit collaborator and platform limits. |
| [qa-contract-tests](qa-contract-tests/SKILL.md) | Verify function and module preconditions, postconditions, mandatory validation, strict wire admission and consumer compatibility through actual callers. |
| [qa-integration-tests](qa-integration-tests/SKILL.md) | Verify NevroTick behavior across real Rust modules, processes, protocol peers or persistence adapters at an explicitly chosen integration boundary. |
| [qa-e2e-tests](qa-e2e-tests/SKILL.md) | Test a NevroTick user or service journey through built executable entry points and actual observable Windows results. |
| [qa-positive-paths](qa-positive-paths/SKILL.md) | Choose positive controls and expected successful NevroTick paths that prevent rejection-only or disabled-effect implementations from appearing correct. |
| [qa-negative-paths](qa-negative-paths/SKILL.md) | Test NevroTick invalid inputs, unavailable collaborators and denied operations for correct error, atomicity and forbidden-effect behavior. |
| [qa-boundary-edge-cases](qa-boundary-edge-cases/SKILL.md) | Build explicit just-below, exact and just-above NevroTick boundary cases for time, resources, representation and lifecycle rules. |
| [qa-adversarial-inputs](qa-adversarial-inputs/SKILL.md) | Design bounded hostile NevroTick input cases that challenge the actual UI, protocol, IPC, persistence and resource admission path. |
| [qa-security-boundaries](qa-security-boundaries/SKILL.md) | Test NevroTick trust boundaries using real caller identity, current guards and observable protected effects. |
| [qa-state-concurrency-lifecycle](qa-state-concurrency-lifecycle/SKILL.md) | Verify asynchronous state, cancellation and resource ownership; select conditional Shuttle/Loom exploration for a specific scheduling gap. |
| [qa-fault-recovery](qa-fault-recovery/SKILL.md) | Test NevroTick controlled failures for bounded recovery, preserved authority, durable state and honest status. |

## Choose a focused technique or product surface

| Skill | Use |
| --- | --- |
| [qa-property-based-testing](qa-property-based-testing/SKILL.md) | Test Rust invariants and Python admission readers with independent generated properties, bounded shrinking and concrete replay. |
| [qa-model-based-testing](qa-model-based-testing/SKILL.md) | Test controller, authority and recovery histories against an independent transition model, with conditional proptest-state-machine generation. |
| [qa-structured-fuzzing](qa-structured-fuzzing/SKILL.md) | Run or design a bounded NevroTick fuzz target for structured IPC/configuration, NTP/NTS parsing or numeric conversion with useful seeds and explicit oracles. |
| [qa-state-guided-fuzzing](qa-state-guided-fuzzing/SKILL.md) | Compare real coverage with bounded semantic-state feedback through one actual-target driver and an independent transition oracle. |
| [qa-sanitizer-qualification](qa-sanitizer-qualification/SKILL.md) | Qualify the applicable sanitizer matrix at module completion and before V1; assess conditional data-flow, real-time, tagging and control-flow mechanisms for a named property and target. |
| [qa-mutation-testing](qa-mutation-testing/SKILL.md) | Use a bounded NevroTick mutation campaign to assess behavioral assertions, preserving the architecture per-critical-file gate and honest outcome accounting. |
| [qa-golden-fixture-parity](qa-golden-fixture-parity/SKILL.md) | Compare NevroTick golden outputs or differential results from pinned references with independent semantic facts and a tested comparator. |
| [qa-static-checks](qa-static-checks/SKILL.md) | Select and validate static enforcement for Rust code and Python verification helpers, including Clippy, source policy and CodeQL on admitted inputs and targets. |
| [qa-data-flow-analysis](qa-data-flow-analysis/SKILL.md) | Investigate Rust data provenance, conditional results and lifecycle decisions across callers. Select focused CodeQL or targeted DFSan evidence where needed. |
| [qa-package-artifacts](qa-package-artifacts/SKILL.md) | Verify emitted NevroTick binaries, selected complete-package contents, metadata, provenance and build/signed/distributed MSIX consistency independently of source configuration. |
| [qa-accessibility](qa-accessibility/SKILL.md) | Assess NevroTick native control semantics, keyboard use, Narrator behavior and accessibility error/status communication. |
| [qa-visual-dpi](qa-visual-dpi/SKILL.md) | Test NevroTick visual usability across Windows DPI, text scaling, contrast, window sizing and multi-monitor changes. |
| [qa-i18n-localization](qa-i18n-localization/SKILL.md) | Test NevroTick message catalogs, units and native layout for adopted locales while preserving wire and security semantics. |
| [qa-performance-resources](qa-performance-resources/SKILL.md) | Measure NevroTick CPU, memory, wakeups, handles, queues and responsiveness under declared steady, hostile and recovery workloads. |

## Conditional shared references

- [Source-backed flow audits](references/flow-audit.md) for independent input/effect inventory, bounded data/control/state slices, dependency-based reuse, integration challenges and explicit audit frontiers.
- [Generated-testing selection](references/generated-testing-selection.md) for choosing deterministic cases, input properties, state-machine histories or scheduling tools; NevroTick examples, pilot construction, combined exploration and result classification. Read only the selected manual below.
- [Generated-testing setup](references/generated-testing-setup.md) when the selected library, interpreter, source cache or runner is missing: identify the gap, prepare the exact Rust graph or isolated Python environment, install approved artifacts and verify readiness under current task authority.
- [Shuttle concurrency](references/shuttle-concurrency.md) for scheduler choice, actual adapter integration, API examples, bounded execution, schedule replay, troubleshooting and real-Tokio counterparts. Current upstream research is not dependency admission.
- [Proptest state machines](references/proptest-state-machines.md) for ordinary properties versus histories, model/SUT traits, strategy and configuration examples, explicit invalid requests, execution, shrinking, persistence and concrete replay.
- [Hypothesis admission](references/hypothesis-admission.md) for Python input/stateful choices, physical-fixture examples, semantic faults with valid integrity, effective settings, execution, replay and troubleshooting. Use existing deterministic cases when the framework is unavailable.
- [Configured tool execution](references/configured-tooling.md) when selecting existing compiler/lint/test, dependency, workflow/security, coverage/mutation or SBOM entry points. Its additional-analysis section routes Miri, cargo-fuzz, Loom, Kani, Lockbud and cargo-vet by the changed guarantee; tool controls and product harnesses remain separate evidence.
- [Sanitizer selection and controls](references/sanitizers.md) under [qa-sanitizer-qualification](qa-sanitizer-qualification/SKILL.md) for shared evidence rules, five family manuals and conditional data-flow, real-time, memory-tagging and control-flow guides. Select required applicable lanes at module completion and before V1; retain Miri, native diagnostics and existing Windows deployment hardening as distinct evidence.
- [Explore functional correctness](references/codeql-functional-correctness.md) for numerical, branch and lifecycle questions, including an Engine example. Use [CodeQL execution guidance](references/codeql-data-flow.md) and the [Rust query recipe](references/codeql-rust-query.md) for extraction, paths and controls. See the [custom Rust checks](../../../tools/codeql-correctness/README.md) for CI regressions.
- [Numerical, NTP/NTS and strict contract truth](references/numerical-protocol.md) for analytic or byte-level oracles, domain construction and input-to-effect obligations.
- [Post-V1 mathematical proof workflow](references/formal-verification.md): formal work and pending proof metadata repairs are deferred until after the first release under [OD-10 §14.1](../../../docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026). Missing proofs are no V1 acceptance/release blocker; preserve historical scope, post-V1 obligations and every nonformal gate.
- [Harness qualification](references/harness-qualification.md) for actual-input binding, comparator sensitivity and failure propagation.
- [Mutation equivalence](references/mutation-equivalence.md) for a surviving mutant's boundary-specific domain and effect proof.
- [Campaign budgeting](references/campaign-budget.md) for aggregate work across profiles, repaired candidates, fault controls and retries.
- [Windows evidence](references/windows-evidence.md) for native tokens/IPC/clock/SCM, the selected complete MSIX lifecycle and conditional owner-selected MSI alternative, UIA/Narrator and DPI proof.
- [Windows memory diagnostics](references/windows-memory.md) for Application Verifier, GFlags/PageHeap and CDB on owned native executables. Select fault detection separately from repeated allocation, handle, GUI-object and task-retention measurements; include profile restoration in the run.
- [Performance measurement](../implementation/optimize-rust-performance/references/measurement.md) for representative profiler/benchmark selection and comparable before/after samples. Use [performance optimization](../implementation/optimize-rust-performance/SKILL.md) when the task also authorizes changing the measured bottleneck.
- [Rust techniques](references/rust-techniques.md) for Cargo/feature/MSRV selection, generated tests, modeled concurrency and optional tools.
- [Staged candidate](references/staged-candidate.md) for faithful full-index review when commit-candidate readiness is requested.

## Maintenance

Keep one shared-guidance copy/valid leaf-relative links. Use root skills router pack checker/metadata validation for structure/discovery claims. For material instruction changes, exercise representative requests/raw requirements; assess observed choice/evidence, including valid controls/unavailable capabilities. Structural checks prove no task-selection quality, native host discovery or application behavior. Do not copy website Node/Vitest wrappers or proposed PdfCraft xtask commands.

Use [skill evaluations](qa-skill-evaluations/SKILL.md) for the repeatable procedure
and its isolated Rust exercise. Keep grader expectations separate from task-agent
inputs and grade actual artifacts; distinguish a demonstrated exercise from a
measured improvement across comparable old/new instruction trials.
