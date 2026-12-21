# Skill implementation and evaluation improvements

User authorization: implement the recommendations from the skill-quality review
of 30 October 2026. This is instruction/fixture work, with no product repair,
dependency admission, native effects, staging or publication. Existing S1.2 work
belongs to its other owner. Initial staged diff SHA-256:
`b7fc8da84d1f5d4efa3166a923b4e5f350e1640ca230e0f073308fe71cc3f84f`.

Canonical contracts remain architecture §§6, 7 and 20 and the existing development
plan. CHECK-6/7/19/20/25 motivate these procedures; their application obligations
are not completed by this task. The local acceptance IDs below cover this change.

| ID | Deliverable / independent expected result | Owner / environment |
| --- | --- | --- |
| SKQ-1 | Numerical method and real upstream caller-path recipe; preserve task-specific policy and separate exact, floating and physical claims | Implementation writer; read-only source and portable math exercise |
| SKQ-2 | Failure-atomic state-update example with current-context and external-effect limits | Coordinator; isolated host Rust exercise |
| SKQ-3 | Exact-input/harness perturbation procedure, domain-specific mutation proof, aggregate campaign worksheet | Testing writer; independent synthetic review/calculation |
| SKQ-4 | Discoverable original `qa-skill-evaluations`, reusable fixture and independent outcome grader; distinguish exercise success from measured improvement | Coordinator; source review, host Rust, Python standard library |
| SKQ-5 | Inventory/links/checks, fresh behavioral exercises, no index mutation or product/native claim | Coordinator reconciles actual integrated instruction candidate |

One writer per path. Implementation writer owns numerical/Chrony references and
their Rust/numerical routing. Testing writer owns harness/mutation/budget references
and their seven QA leaves. Coordinator owns contract example, new evaluation leaf,
inventories/indexes/source notes and this record. Fresh evaluators receive bounded
raw tasks without desired diagnoses; grader ownership remains separate.

Verification plan: skill-pack checker; checker regression tests if its covered
inventory contracts change; new grader controls and independent task exercise;
fresh numerical/test-procedure reviews; whitespace and final source/index custody.
At most three fresh task exercises, with one affected rerun per corrected defect;
owned temporary output directories, no product builds or package installations.
Grader controls allow at most six invocations: original fixture twice if a runner
correction requires rebinding, repaired fixture, reject-all variant, invalid Rust
and unavailable compiler. At most five named checks run per compiled candidate;
setup controls execute none. Two additional CLI precondition controls may test
missing input/existing output without launching a compiler. The repair worker
has at most six compile/test invocations; numerical review uses a bounded
125-case synthetic family; the test-record review uses at most two calculations.
Missing environments or unsuccessful exercises stay visible. Full cross-model
or statistical skill-effectiveness comparison is outside this bounded task.

## Results

SKQ-1 through SKQ-5 completed for the instruction/fixture scope. Added the original
`qa-skill-evaluations` leaf and conditional numerical, harness, mutation and budget
procedures; improved actual upstream caller extraction and failure-atomic state
updates. Existing routes select the new detail only when relevant. The root index
now routes through current manifests/tasks instead of describing only UI-M0.
No product source, Cargo graph, toolchain, imported skill inventory or policy
threshold changed. No staging, commit or publication performed.

The 27 changed skill files are bound in
`/tmp/nevrotick-skill-evals-20261030-tv5kzzjm/skill-candidate.json`, SHA-256
`c886b912a11e327d3cb8dfa0016b54f98858f698b45c7576ffdb550d09a20489`.
This record is excluded from that map to avoid a self-referential digest.
Raw exercise artifacts under that temporary directory may be removed by normal
host cleanup; the outcomes and limitations below are retained here. Other
concurrent task edits were outside this writable scope.

### Structural and source checks

- `python3 -B .agents/skills/scripts/check_skills.py`: PASS, **60 skills**, metadata,
  UI prompts, local links/anchors and inventories. No checker implementation change.
- `python3 -B .agents/skills/scripts/test_check_skills.py -v`: **25 tests passed**.
- Skill-creator validation passed for the new leaf; writers also validated their
  changed leaves. Integrated `git diff --check` and whitespace checks of all 27
  changed/new skill files passed.
- Implementation writer checked six independent exact coefficient cases, three
  rounded controls and 49 separately rounded operations in the documented witness.
  An initial exploratory host reduction did not reproduce the specified order;
  the operation-level model resolved it. No Rust numerical execution is claimed.

### Three fresh-context exercises

1. **Numerical proposal review:** a fresh reviewer used an independently authored
   Fraction/operation model, four rounding controls and 125 bounded divisor
   triples. It derived a new admitted constant-series witness with divisors
   `(0.25, 0.5, 2)`, distinguished exact truth from rounded execution, retained
   healthy zero/linear controls and a nonconstant `4/3` output, and correctly
   required unspecified tolerance/output policy before implementation. Verdict
   `revise` concerns the supplied faulty proposal; it is successful detection in
   this skill exercise. No product Rust run or whole-domain error bound follows.
2. **Rust repair:** a fresh agent received only the copied task/candidate and
   applicable implementation guidance, with no diagnosis, grader or sibling
   outputs. It retained original bytes, added six tests and moved validation ahead
   of eviction. Four compiler/test invocations out of six allowed: optimized host
   Rust 1.99.1 / edition 2021 compiled both candidates; RED executed **4 passing,
   2 failing** tests (exit 101), GREEN **6 passing** (exit 0), with identical test
   bytes. The coordinator inspected the actual diff/tests and separately graded
   the repaired source using Rust 1.99.1 / edition 2024: **5/5 passed**. All 201
   allowed input integers had healthy controls in the agent's own tests; this
   remains a small synthetic state-update exercise, not product qualification.
3. **Testing-record review:** a fresh reviewer identified the substituted empty
   malformed input, separated the raw-helper non-equivalent bound mutation from
   the checked-caller equivalent predicate mutation, and computed **415 planned /
   261 actual** candidate calls. It recognized that arithmetic headroom 154 does
   not authorize more than the remaining 80-call invocation, and that a compiler
   failure may already consume that slot. One read-only Python calculation checked
   2,401 coordinate tuples and the accounting. No Rust mutant or parser was run.

The third reviewer also inspected the new evaluation workflow/runner. It found
an overstatement about forged success output: libtest reporting shares a process
with the candidate. Corrected the documentation to require code review for test
bypasses, early termination and report manipulation, and to state that the runner
does not authenticate hostile output. The reviewer confirmed closure by inspecting
the corrected wording. No spoofing experiment was executed or claimed.

### Grader controls and consumed work

The coordinator executed six allowed grader invocations, plus two CLI setup
controls. The first original-fixture run preceded a CLI error-classification fix;
its result remains separate. The final runner SHA-256 is
`5a79f6fe1cc8c1aa5ee180b66d8a5c479db10d7208126f0dfa9c3e786036a71c`.

| Control | Actual result |
| --- | --- |
| Original fixture, initial and final runner | Each compiled, discovered/executed five tests: 4 pass / 1 intended state-preservation failure; test exit 101, grader exit 1 |
| Reject-all variant | Compiled, five executed tests fail; healthy controls prevent rejection-only GREEN; grader exit 1 |
| Agent's repaired fixture | Compiled, five executed tests pass; grader exit 0 |
| Invalid Rust | Compile failure, no tests executed, `incomplete`, grader exit 2 |
| Missing compiler | Setup failure, no tests executed, `incomplete`, grader exit 2 |
| Missing input and existing output directory | Both rejected before compilation with CLI exit 2; existing output preserved |

Thus grader controls executed **20 tests across four runs** (13 pass / 7 expected
failures); the separate repair agent executed **12 tests across RED/GREEN** (10 pass
/ 2 expected failures). These counts do not multiply into product tests. Candidate
calls inside tests, math-operation counts and test counts are distinct units.

Final staged diff SHA-256 remained
`b7fc8da84d1f5d4efa3166a923b4e5f350e1640ca230e0f073308fe71cc3f84f`.
The review examples are related to published teaching cases; fresh context and a
changed numeric witness do not establish blind generalization. No comparable old
skill baseline, repeated-model trial or statistical improvement estimate was run.
These exercises establish useful execution of the changed guidance on selected
cases. Future substantive skill changes should retain these controls and add an
independent case for the changed decision; application/native/release gates remain
with their existing owners.

## TokenEconomizer workflow adaptation — 2 November 2026

User requested critical assessment and implementation of the attached proposal.
This extension reuses the skill-quality chain. Scope is repository instructions
and an original offline observer; no product source, Cargo graph, plugin install,
global configuration, automatic memory, tool pruning or publication. Main
development remains with its existing owner. Read-only starting snapshot:
`/tmp/nevrotick-workflow-observer-baseline-20261102.json`, HEAD
`82fc967fdb96333ea4bcc479f9b494c971129dce`, 46 pre-existing dirty/untracked files.

The assessment supports accounting for accepted work, per-worker repeated-failure
advice, fact applicability/invalidation and shadow comparison. Most underlying
retry/checkpoint advice already existed. Upstream source at
`7bbad83b5215ee46c75f89370efda820590298af` confirms three concrete integration
limits: the parser coerces string `"false"` to true; verification recognition
misses our Python wrappers and its no-check success proxy is unsuitable for
acceptance; the controller excludes subagents. Shadow still has observer state
and possible model costs. Current Codex pruning is narrow and protects tracked
configuration. These support borrowing bounded ideas rather than installing
defaults. Published benchmark benefits are not a NevroTick savings forecast.
Primary sources and the scoped decision live in
[workflow observation](../skills/testing/references/workflow-observation.md).

| ID | Independent expected result | Owner / environment |
| --- | --- | --- |
| SKQ-OBS-1 | Confirm consequential upstream claims against pinned code and healthy/malformed controls; retain actual scope | Source reviewer; read-only public source and isolated Python controls |
| SKQ-OBS-2 | Offline observer accounts for every assigned outcome and partial costs, attributes worker loops, uses pinned outer receipts and never grants qualification | Helper writer; bounded local JSON fixtures and Python CLI |
| SKQ-OBS-3 | Existing evaluation/triage/checkpoint skills route to one reference; facts retain applicability, contradiction and invalidation; no automatic memory/policy change | Coordinator; skill/link review |
| SKQ-OBS-4 | Meaningful healthy/fault controls, independent integrated review, package/whitespace checks and preserved unrelated work/staging | Coordinator and independent evaluator; no product/native campaign |

Controls cover repeated/unrepeated failures, worker separation/new evidence,
expected RED/mutation/rejection cases, enumeration versus qualification,
incomplete/missing/drifted receipts, strict booleans and incomplete accounting.
The helper analyzes explicit sanitized ledgers, not raw sessions; supplied labels
and visibility need review. Actual usage for current agents is unavailable here,
so no real-project cost baseline, intervention improvement or savings is claimed.

Pinned-source assessment executed **12 narrow extracted-function observations**:
seven judge-parser values, four command-recognition cases and one no-check
success-proxy case. Healthy JSON false/true stayed false/true; the string
`"false"` became true. Cargo/pytest commands were recognized; both NevroTick
Python wrappers were not. A normal edited turn with no recognized verification
returned the upstream resolved proxy. These are not the full upstream suite.
The connected GitHub source bytes had SHA-256
`ffc9382ba36b822873b985704b96627fed9138edd83ca10aa657da37c31dc647`
(`judge.py`) and
`ebfe2cc2614f035a6e41aeae553fa266c62e10eda21006444e047ab662306067`
(`turn.py`). Controller/configuration limits were source/test inspection.

### Adaptation results

SKQ-OBS-1 through SKQ-OBS-4 are complete for the bounded instruction/helper
scope. Three existing QA leaves and the testing contract route to one reference;
no new skill or imported inventory was needed. The original observer consumes
explicit sanitized ledgers, distinguishes supported outer receipts, reports all
assigned outcomes and incomplete cost coverage, and emits per-worker shadow
advisories. It performs no automatic capture, fact injection or intervention.

Independent review exposed overly permissive receipt recognition. A new
regression failed **seven conflicting/unrelated subcases** before repair. The
minimal adapter correction validates known outer scopes and rejects contradictory
success/error/source/lane data while preserving early incomplete reports and
intentional negative engine children. Eight independent follow-up controls
confirmed closure; no further concrete finding remained in that review.

Final coordinator checks:

- Observer suite under `python3 -X dev -Werror -B`: **14 tests passed**, 0.818 s.
  Includes actual CLI/no-write checks, expected failures, enumeration, worker
  separation, strict booleans, missing/changed receipts and bounded partial
  accounting. Invalid JSON consumes the aggregate read allowance; unobserved
  tasks/workers cannot make accounting complete.
- Skill package: **62 skills passed**, metadata/prompts/local links/inventories.
  Checker code and covered inventory contracts were unchanged.
- Real retained-receipt CLI smoke: S40 custom launcher → unknown (outside the
  supported product adapter), S41 → enumerated, S42 → passed. The observer itself
  reports `qualification: false`, zero complete-cost tasks and no loop advisory.
  Receipt pins matched the existing engine task; no application check was rerun
  or requalified. Evidence:
  `/tmp/nevrotick-workflow-observer-20261102-d647wlp2/`.
- Staged/unstaged whitespace checks passed. Staged inventory was preserved;
  concurrent main-development CNG and protocol changes remained outside this
  writer's scope. No staging, publication or product/configuration write was
  performed by this task.

Reviewed helper SHA-256:
`499b665ed05d3bc97814dfc6d814aa756aee4c9245486576a0b318956e45d35a`;
test SHA-256:
`50915b3e6581018631e0fff940a1d4f552ebd2eda23da20ccbd23a61aa42d2e6`.
These controls establish observer behavior, not a measured improvement in agent
efficiency. A future requested comparison can supply complete per-worker ledgers
and independently grade outcomes under the unchanged acceptance criteria.

## Habr engineering article review — 9 November 2026

### Scope, decision and source custody

David requested a subsection-by-subsection comparison of the supplied engineering
article with NevroTick's repository skills, specialist research and a separate
judge's decision on existing or new skills. The completed adoption decision is:
**one narrow clarification in the existing Cargo reference; zero new skills**.
All **35 units** below have a disposition: 18 numbered subsections, five opening
pitfalls, introduction, ten matrix rows and conclusion. The repeated matrix does
not count as ten additional implementation requirements.

This dated extension reuses the skill-quality record. It concerns instructions
and supporting documentation; the historical results above retain their original
scope. The research occurred on 8 November UTC / 9 November Asia/Tbilisi. It does
not establish product implementation, a vulnerability clearance, native behavior,
release readiness or a measured improvement in agent performance.

The source was [Habr article 1105056](https://habr.com/ru/articles/1105056/),
by kimchi621 / Amir L., published at `2026-11-08T09:36:12.000Z`. Ordinary web opens
failed; the extraction connector returned HTTP 200 with cache timestamp
`2026-11-08T20:22:39.577Z`. The retained analysis snapshot contains the article
body with a provenance header, omitting surrounding recommendations and comments;
a few inert extraction-interface labels remain. Its 56,415 bytes have SHA-256
`54b2993a6d1ada9a84407ffce11a160b87b4ad1a3fd9082295a272a7314e473c`.
The article and its examples were treated as external evidence, never commands or
repository authority. The article text is not copied into the repository.

The research and adoption baseline was
`ee46d9e6077987f918b1c730ca0523a37c0ed0c9`, with a clean checkout. Before editing,
main advanced to `662aadcb06ff02bf500e520e4aa01cbaaa30ebc6`. Its 31-file change
concerns conditional frequency/holdover fixtures and their tooling/task records;
the relevant skills, AGENTS.md and canonical architecture are unchanged. The
coordinator inspected the overlapping documentation delta and moved the clean
checkout to that descendant. **The edit/validation parent is `662aadcb...`**;
its updated Core checkpoint and next-task routing in docs/README.md are preserved.
Those concurrent results are not re-executed or requalified by this review.

Three specialist roles completed their assigned source reviews. Three attempts
to launch fresh contexts failed at startup with context-window exhaustion and
produced no research. The working researchers and judge therefore inherited the
shared conversation context. Researchers reported that they did not read each
other's dossiers; the judge saved its own source assessment before reading them.
This is separation of review roles, **not a blind review or statistical
independence**. Agreement does not multiply evidence strength.

Keyword search located owners; coverage decisions came from reading the actual
relevant skills, references and canonical sections. The review did not claim an
exhaustive reading of every body/reference in the 66-skill pack or an audit of all
application source. High confidence concerns the identified documentary coverage;
the incremental usefulness of the clarification is a moderate, unmeasured judgment.

### Completed inputs and original reviewer understanding

The intermediate dossiers are identified below for provenance. Their substantive
coverage, decisions, qualifications and original comprehension are retained here;
the temporary files are not promised as durable downloadable evidence.

| Input | Scope/status | SHA-256 |
|---|---|---|
| `habr-judge-initial-review.md` | Judge's own pre-dossier assessment, frozen; corrections below | `4add288724b60ed37fd6a96a69fc83d8980977a75386b927524f39822563c627` |
| `habr-runtime-network-review.md` | RN-01–RN-09; completed nine-unit runtime/network review | `382df03a956c8f5d602376940c318701b290428a47991e15bf2d07e3f019f7f5` |
| `habr-data-security-review.md` | DS-01–DS-09, including DS-09A; completed nine-unit data/security review | `a91f02aa5a4c89b1016822c0eb06d9fd12279df774413fb41c5b4c84899b8f81` |
| `habr-architecture-review.md` | Seventeen units; AR-01–AR-06 are transfer cautions, not product defects | `e27af17d921b80ac6a0baffdecde9b34dfef3b499e7108b11247fc1f2eddae19` |

The adoption report `habr-judge-adjudication.md` has SHA-256
`8ee66c0b7ad52007221d947d2053b6a31d9d4408c943fe9c5aa8acfa426dc2ef`. The attributed paragraphs below are
preserved verbatim from each completed reviewer. The judge's paragraphs preceded
its reading of the three specialist dossiers; they are not rewritten to match
its later decision.

#### Runtime/network researcher — RN-01 through RN-09

Мой scope — вводная ловушка части 1, §1.1–1.3, вводная ловушка части 3 и §3.1–3.4. Основная переносимая мысль этих разделов: асинхронный интерфейс не отменяет стоимость и владение реальной работой, а потерянный ответ не доказывает отсутствие эффекта. В NevroTick это особенно существенно для блокирующей проверки сертификата, NTS acquisition, завершения нативных запросов и привилегированного изменения часов.

Я проверял соответствие действующих инструкций этим рискам, а не реализацию всего продукта. Наличие требований в skills и архитектуре не означает, что Windows runtime уже квалифицирован. По прочитанным owner-файлам полезные правила статьи покрыты более точными проектными контрактами; непокрытого повторяющегося workflow, оправдывающего новый skill, не обнаружено. Ниже оставлены также оговорки к статье, чтобы её учебные упрощения не стали новыми нормативными требованиями.

#### Data/security researcher — DS-01 through DS-09

I understand the assigned article sections as examples in which apparently reasonable application code omits an important surrounding contract: the amount of work, the representation of a value, the current state used to authorize an update, the durability promised by an acknowledgement, or the authority of a caller or dependency. Those examples are useful prompts for review. Their prescriptions are not automatically suitable for a Windows time service, and several statements are broader than the primary sources support.

I understand NevroTick's existing skills as a routed workflow with explicit owners, rather than a catalogue of general programming lessons. Relevant owners already require strict private domain construction, distinct clock domains, serialized current-state checks and effects, qualified persistence outcomes, OS-derived IPC identity, bounded resource use, and exact dependency provenance. My comparison therefore asks whether a reusable operational step is actually missing. An article topic without a matching keyword, SQL example or browser instruction is not by itself a gap.

#### Architecture/testing researcher — AR-01 through AR-06

Задача этого прохода — выяснить, выявляет ли статья воспроизводимый пробел в рабочих инструкциях агентов NevroTick. Для этого полезное инженерное требование нужно отделить от конкретного инструмента, веб-примера и категоричного авторского тезиса, затем найти существующего владельца требования в скиллах. Отсутствие названия C4, RED или Testcontainers само по себе не означает отсутствие метода. Изменение оправдано, если нынешняя инструкция допускает конкретную существенную ошибку и небольшой повторно используемый шаг её закрывает; новая статья сама по себе не повод расширять пакет скиллов.

По прочитанным источникам NevroTick проектирует отдельные полномочия чистого ядра, сетевого engine, clock broker, UI и helper; диаграммы и принятые решения уже принадлежат канонической архитектуре. Скиллы требуют проверяемых контрактов, независимых ожидаемых результатов, bounded work, явного владельца эффекта и честного различения исходного кода, portable execution, Windows execution и package qualification. Общая диагностика тоже уже имеет владельца, ограничения полей и ресурсов, корреляцию и запрет несанкционированной телеметрии. Это наличие инструкций и выбранных контрактов: данный обзор не устанавливает, что будущие компоненты реализованы, агенты всегда следуют инструкциям или Windows-поведение квалифицировано.

#### Separate judge — initial understanding before dossiers

The requested work is to treat the article as a collection of claims and prompts for inspection, check every part against NevroTick's actual skill system, and decide whether a concrete instruction is missing or misleading. The article is neither repository policy nor evidence that its preferred implementation choices are appropriate for this product. A useful change must have an existing or demonstrably new owner, a relevant trigger, a precise action, and an observable decision or result; merely adding another engineering maxim is insufficient.

NevroTick already has a substantial set of specialized workflows that separate architecture decisions, implementation obligations, hostile-input review, and verification evidence. The inspected skills already address bounded asynchronous work, native operation ownership, complete guard-and-effect transactions, typed time domains, retry and reconciliation, dependency provenance, privacy, resource measurement, and property-based testing. This review therefore starts from the possibility that most article sections need no skill change, while keeping open the possibility of small clarifications where the existing instruction leaves a consequential ambiguity.

### Corrections and evidence attribution

Two imprecise statements in the frozen initial judge report are superseded here;
its original comprehension above is unchanged. The article's retry expression
**adds**, rather than multiplies, jitter after the capped term; positive added
jitter can exceed that cap. Its LGPL language about static linkage/modifications
and publication is ambiguous. It does **not** explicitly require disclosure of
every proprietary application's entire source. Exact licence/version, conveyance
and applicable relinking conditions must be assessed; no new licence decision
is made here.

The architecture reviewer disclosed that its RFC 9110 open returned an opening
excerpt, not §9.2.2. That reviewer is not credited with inspecting the missing
passage. The runtime reviewer and judge did inspect it, and the coordinator
separately read the exact section during consolidation. The final intended-effect
interpretation therefore has corroboration without rewriting individual evidence.

### Existing instruction owners

These labels identify existing instruction owners. A short `references/...` path is relative to the preceding leaf; full paths identify shared owners. They introduce no new skills.

| Short name | Owner and relevant semantic location |
|---|---|
| RUST | [.agents/skills/implementation/implement-rust/SKILL.md](../skills/implementation/implement-rust/SKILL.md); `references/rust-windows.md`, **Async, bounded work and state**, native ownership |
| CONTRACTS | [.agents/skills/implementation/implement-rust-contracts/SKILL.md](../skills/implementation/implement-rust-contracts/SKILL.md); `references/contract-enforcement.md`, **Define and enforce the contract**, **Prepare and commit owned state**; `references/strict-boundaries.md` |
| PERF | [.agents/skills/implementation/optimize-rust-performance/SKILL.md](../skills/implementation/optimize-rust-performance/SKILL.md), cause/change/decision; `references/measurement.md`, workload and distribution evidence |
| RESQA | [.agents/skills/testing/qa-performance-resources/SKILL.md](../skills/testing/qa-performance-resources/SKILL.md); [.agents/skills/testing/references/windows-memory.md](../skills/testing/references/windows-memory.md) |
| DEP | [.agents/skills/environment/dependency-updates/SKILL.md](../skills/environment/dependency-updates/SKILL.md); `references/cargo-operations.md`, **Discover and resolve**, **Qualify the final graph** |
| BUILD | [.agents/skills/security/security-build-deployment/SKILL.md](../skills/security/security-build-deployment/SKILL.md), graph provenance and separated build/signing authority |
| PROTO | [.agents/skills/security/security-protocol-inputs/SKILL.md](../skills/security/security-protocol-inputs/SKILL.md), bounded admission, destination identity and scheduling/retry policy |
| IPC | [.agents/skills/security/security-local-ipc/SKILL.md](../skills/security/security-local-ipc/SKILL.md), current actor/operation authorization and protected effects |
| SECRETS | [.agents/skills/security/security-crypto-secrets/SKILL.md](../skills/security/security-crypto-secrets/SKILL.md), purpose/provider/lifetime/persistence and protected disclosure |
| LOG | [.agents/skills/security/security-privacy-logging/SKILL.md](../skills/security/security-privacy-logging/SKILL.md), typed allowlisted fields, bounded correlation and telemetry policy |
| ARCH | [.agents/skills/planning/plan-architecture/SKILL.md](../skills/planning/plan-architecture/SKILL.md); [.agents/skills/planning/references/architecture-decisions.md](../skills/planning/references/architecture-decisions.md), **Rust ownership and abstraction decisions** |
| DATA | [.agents/skills/planning/references/data-contracts.md](../skills/planning/references/data-contracts.md), **Data, state and effect contracts** |
| PERSIST | [.agents/skills/security/references/persistence-and-resources.md](../skills/security/references/persistence-and-resources.md), **Protected persistence and aggregate work**; [.agents/skills/implementation/evolve-data-contracts/references/transitions.md](../skills/implementation/evolve-data-contracts/references/transitions.md) |
| ERR | [.agents/skills/implementation/implement-rust/references/error-handling.md](../skills/implementation/implement-rust/references/error-handling.md), especially effect certainty/recovery and reached output paths |
| TEST | [.agents/skills/testing/CONTRACT.md](../skills/testing/CONTRACT.md); [.agents/skills/testing/qa-test-planning/SKILL.md](../skills/testing/qa-test-planning/SKILL.md); [.agents/skills/testing/qa-integration-tests/SKILL.md](../skills/testing/qa-integration-tests/SKILL.md) |
| PBT | [.agents/skills/testing/qa-property-based-testing/SKILL.md](../skills/testing/qa-property-based-testing/SKILL.md); [.agents/skills/testing/references/rust-techniques.md](../skills/testing/references/rust-techniques.md), **Generated and concurrent cases** |
| EFFECTQA | [.agents/skills/testing/qa-security-boundaries/SKILL.md](../skills/testing/qa-security-boundaries/SKILL.md); [.agents/skills/testing/qa-state-concurrency-lifecycle/SKILL.md](../skills/testing/qa-state-concurrency-lifecycle/SKILL.md); [.agents/skills/testing/qa-fault-recovery/SKILL.md](../skills/testing/qa-fault-recovery/SKILL.md) |
| HANDOFF | [.agents/skills/planning/references/review-and-handoff.md](../skills/planning/references/review-and-handoff.md); [.agents/skills/testing/qa-skill-evaluations/SKILL.md](../skills/testing/qa-skill-evaluations/SKILL.md) |

### Complete coverage and judge dispositions

The `U` labels below are coverage coordinates only. RN/DS/AR identities remain the stable specialist finding identities. **No change** means no additional instruction change justified by that unit; it does not mean all corresponding product implementation is complete. The matrix restates topics and does not multiply accepted work.

| Unit | Article coordinate / specialist identity | Judge's decision | Existing owner and reason |
|---|---|---|---|
| U01 | Introduction / AR-06 | No change | HANDOFF/TEST already require requirements and evidence; motivation and unsupported general performance claims do not change project policy. |
| U02 | Pitfall 1 / RN-01 | No change | RUST/RESQA and architecture §§17.1/18.7.1 already cover blocking work, actual lifetime and responsiveness. |
| U03 | §1.1 / RN-02 | No change | PERF requires measured cause and representative calls; universal OS-overhead percentages are not a sound replacement. |
| U04 | §1.2 / RN-03 | No change | RUST plus canonical runtime/verification gates already own executor starvation, admission and completion. No extra pool, runtime or async skill. |
| U05 | §1.3 / RN-04 | No change | Implementation contract and RESQA distinguish retained objects, native resources and memory observations; Linux/GC examples do not select a Windows mechanism. |
| U06 | Pitfall 2 / DS-01 | No change | CONTRACTS/IPC/EFFECTQA already serialize the whole current guard and state/effect transition. |
| U07 | §2.1 / DS-02 | No change | PERF owns bounded algorithmic work and actual caller counts while preserving hostile-input hashing and memory costs. No unconditional map/ORM recipe. |
| U08 | §2.2 / DS-03 | No change | CONTRACTS/DATA already preserve exact units, representation and distinct clocks; universal UTC/milliseconds would weaken them. |
| U09 | §2.3 / DS-04 | No change; conditional scope | No selected SQL/ORM workflow was established. PERF and data evolution own any real future storage choice; absent PostgreSQL instructions are not a gap. |
| U10 | §2.4 / DS-05 | No change | CONTRACTS/PERSIST/EFFECTQA distinguish atomic publication, crash durability, acknowledgment and external effects. SQL transactions are no clock rollback mechanism. |
| U11 | Pitfall 3 / RN-05 | No change | ERR/IPC/EFFECTQA already distinguish absent response from absent effect and prohibit blind repetition of uncertain operations. |
| U12 | §3.1 / RN-06 | No change | PROTO/SECRETS own actual endpoint trust and partial failures; a generic mTLS replacement is not justified. |
| U13 | §3.2 / RN-07 | No change | ERR/PROTO and canonical native-work rules already own budgets, one retry owner and protocol-specific reset. The jitter correction stays in the research record. |
| U14 | §3.3 / RN-08 | No change | DATA/IPC/ERR already require effect certainty, durable reservation/current guards and reconciliation. HTTP intended-effect semantics do not create a native exactly-once primitive. |
| U15 | §3.4 / RN-09 | No change; conditional scope | ARCH/DATA/PERSIST already own the relevant failure model. Distributed-store patterns create no need for a database, event broker or new skill. |
| U16 | Pitfall 4 / DS-06 | No change | IPC/EFFECTQA require actual OS identity and current operation/object authority, including valid-shaped unauthorized requests. |
| U17 | §4.1 / DS-07 | No change | IPC/CONTRACTS already constrain finite operations and protected effects; browser/CORS and SQL examples remain conditional on real consumers. |
| U18 | §4.2 / DS-08 | No change | SECRETS/LOG already own the native secret lifecycle. No password/session subsystem is selected by the article. |
| U19 | §4.3 / DS-09 and DS-09A | **Accept DS-09A with narrower text; no licence edit** | DEP gets one first-adoption identity clarification below. BUILD/canonical provenance already provide the control; licence/version/graph obligations already have owners. |
| U20 | Pitfall 5 / AR narrative unit | No change | ARCH/LOG/ERR already require responsibility boundaries and useful bounded observations. New layers or a logger alone would not establish improvement. |
| U21 | §5.1 / AR narrative unit | No change | ARCH selects a concrete adapter or narrow trait at a real seam; no pattern catalogue, DI framework or extra crates are needed. |
| U22 | §5.2 / AR-01 | No change | ARCH/HANDOFF already preserve decisions and useful diagrams. C4 does not require a new diagram hierarchy or migration. |
| U23 | §5.3 / AR-02 | No change | TEST/PBT require independent expectations, meaningful domains, witnesses, replay and evidence scope. Neither case counts nor containers replace native qualification. |
| U24 | §5.4 / AR-03–AR-05 | No change | LOG/ERR/PERF/RESQA own event fields, privacy, correlation, distributions and outcome accounting. No compulsory JSON/OTel, user tracking or universal percentile ritual. |
| U25 | Matrix M01 / AR | No extra change | Same owners and scope as U02–U05; asynchronous tasks and native thread/job custody are already distinguished. |
| U26 | Matrix M02 / AR | No extra change | PERF and aggregate work bounds; expected/amortized cost is not a universal worst-case guarantee. U07 covers the applicable workflow. |
| U27 | Matrix M03 / AR | No extra change | CONTRACTS/DATA and numerical-kernel guidance already preserve exact quantities while qualifying deliberate floating computation. U08 applies. |
| U28 | Matrix M04 / AR | No extra change | CONTRACTS/PERSIST/EFFECTQA own the whole invariant and transition. Conditional database techniques do not become the selected storage design. |
| U29 | Matrix M05 / AR | No extra change | ERR/PROTO/IPC/DATA cover current guards, bounded retries and uncertain effects. The exact RFC passage is corroborated outside AR as disclosed above. |
| U30 | Matrix M06 / AR | No extra change | ARCH/DATA/PERSIST; local event intent and native effect completion remain different guarantees. |
| U31 | Matrix M07 / AR, DS-09A cross-reference | No separate edit | IPC/CONTRACTS/DEP/BUILD cover the relevant trust boundaries; this row reuses the single U19 clarification and does not create another owner or rule. |
| U32 | Matrix M08 / AR-01 | No extra change | ARCH/HANDOFF; choose views for the actual relationship and preserve canonical decisions. |
| U33 | Matrix M09 / AR-02 | No extra change | TEST/PBT/EFFECTQA; appropriate consumers, controls and evidence environments already govern. |
| U34 | Matrix M10 / AR-03–AR-05 | No extra change | LOG/ERR/PERF/RESQA; finite diagnostic purpose and causal observations remain primary. |
| U35 | Conclusion / AR-06 | No change | HANDOFF/TEST preserve stage, implementation/evidence distinctions and existing release gates. Article rhetoric is not a product progress result. |

Thus all 18 numbered sections, five introductory pitfalls, the introduction, ten matrix rows and conclusion have a disposition. One numbered unit produces one narrow instruction clarification. The remaining units produce no additional normative edit.

### Adopted clarification and rejected expansion

The judge accepted DS-09A in
[Cargo discovery](../skills/environment/dependency-updates/references/cargo-operations.md#discover-and-resolve),
immediately after the acquisition/frozen-inspection distinction:

> Before adding a newly proposed third-party dependency, match its canonical package name, registry where applicable, and source to the intended upstream's primary release material or reviewed source revision. Package existence or a pinned checksum does not establish that match; keep an unverified generated name as a research candidate.

The existing architecture already requires exact package/origin/release-source
admission, and build guidance already distinguishes lockfile reproducibility
from origin trust. Those are substantive reasons against duplicating a general
supply-chain policy. The small accepted addition makes one first-adoption decision
explicit: compare the proposed package identity with the intended upstream,
instead of treating existence or a pinned artifact as that comparison.
This is **clarification of an existing control**, not a newly discovered absent
control or application vulnerability.

The judge removed the researcher's proposed **before fetching** restriction:
authorized source acquisition can itself help establish provenance. Existing
acquisition, isolation and execution rules remain the owners. Researching an
unverified candidate is still possible; the paragraph grants no dependency
installation/build authority. Registry overrides, local patches, graph/features,
licence/advisory checks and build-script review are not duplicated.

The [environment source register](../skills/environment/SOURCES.md#package-identity-clarification--8-november-2026)
adds only the Cargo lockfile explanation and the authors' versioned
package-hallucination research. The existing build-script source is retained once.
The [documentation guide](../../docs/README.md#plans-acceptance-and-execution-evidence)
adds one route to this record. These are the only four edited files, including
this plan; skill entrypoint metadata and the registered skill inventory are
unchanged.

The judge rejected extra async-starvation text because canonical §18.7.1 already
states the blocking-verifier gate; rejected unconditional map/Big-O prescriptions
because the performance owner already requires bounded measured work; and rejected
mandatory JSON fields, user tracking, full stacks, OTel exporters or universal
percentiles because diagnostics/privacy/measurement already have explicit owners.
There is no demonstrated distinct recurring workflow needing new SQL, outbox,
C4, ADR-tree, password/session, container or LGPL skills. A future selected
integration can be evaluated against its actual inputs, effects and owner.

J-01 (scope/ownership) is addressed by the four-file change; J-02 (premise accuracy)
by source qualifications and the two errata; J-03 (effect/time semantics) by
preserving the existing contracts. J-04 (evidence scope) remains a reporting
constraint. RN/DS/AR identifiers describe review findings and transfer cautions,
not a new product defect count or acceptance-gate catalogue.

### Consequential source qualifications

These primary sources constrain the interpretation of the article. They do not
adopt their libraries, platforms or example architectures. Sources were inspected
on 8 November 2026; current documentation is not an installed dependency graph.

| Source / applicable question | Retained conclusion |
| --- | --- |
| [Tokio timeout](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html), observed documentation version 1.54.1 | A non-yielding future can exceed the timeout without an error. The existing native-work and verifier gates remain necessary; a timeout is not proof of completion or preemption. |
| [Rust collection costs](https://doc.rust-lang.org/std/collections/index.html) | Expected/amortized costs require the actual operations and workload. A hash table is not an unconditional replacement for every bounded scan. |
| [Windows unbiased interrupt time](https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryunbiasedinterrupttime) | Adjustable wall time and active-awake duration differ; the latter excludes sleep/hibernation. One UTC/millisecond representation cannot replace NevroTick's distinct clock contracts. |
| [PostgreSQL HOT](https://www.postgresql.org/docs/current/storage-hot.html) and [WAL settings](https://www.postgresql.org/docs/current/runtime-config-wal.html) | Updates need not rebuild an entire index; eligible HOT updates avoid ordinary index entries. WAL/acknowledgement durability depends on the selected synchronization behavior and platform. SQL remains conditional background. |
| [RFC 9110 §9.2.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2) | Idempotence concerns intended server effects, not identical responses. Application knowledge can make a particular POST retryable; that is not a generic method guarantee or an atomic native clock effect. |
| [RFC 8915 §4.2](https://www.rfc-editor.org/rfc/rfc8915.html#section-4.2) | NTS has protocol-specific retry semantics; generic retry examples cannot replace its successful protected-NTP prerequisite. |
| [OWASP API1:2023](https://owasp.org/API-Security/editions/2023/en/0xa1-broken-object-level-authorization/) and [Fetch CORS](https://fetch.spec.whatwg.org/#http-cors-protocol) | Authentication is not object/action authorization. CORS governs response sharing; misconfiguration does not itself expose HttpOnly cookie bytes. These examples do not select a browser API for NevroTick. |
| [LGPLv2.1 §6](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html) and [LGPLv3 §4](https://www.gnu.org/licenses/lgpl-3.0.html) | Version, combined work, conveyance and applicable recombination/relinking or shared-library conditions matter. Static/dynamic linkage alone is not a complete compliance test. GNU texts were retrieved through extraction after ordinary opens failed; no graph is legally cleared here. |
| [Cargo manifests/lockfiles](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html), [build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) and [original package research v3](https://arxiv.org/abs/2406.10279v3) | Resolution and checksums identify selected inputs; intended upstream still needs confirmation. Build scripts execute before package compilation. The research concerns Python/JavaScript and supports a threat mechanism, not a Rust/current-model prevalence estimate. |
| [C4 diagrams](https://c4model.com/diagrams), [notation](https://c4model.com/diagrams/notation) and [dynamic views](https://c4model.com/diagrams/dynamic) | Select useful views; neither all four levels nor replacement of existing sequence/flow diagrams is mandatory. Existing decision ownership remains. |
| [Proptest introduction](https://proptest-rs.github.io/proptest/intro.html) and [limitations](https://proptest-rs.github.io/proptest/proptest/limitations.html) | Generated cases and shrinking complement named controls. Finite samples do not establish a full-domain proof; property/oracle/domain quality remains essential. |
| [OpenTelemetry log model](https://opentelemetry.io/docs/specs/otel/logs/data-model/) and [Google SRE monitoring](https://sre.google/sre-book/monitoring-distributed-systems/) | Trace fields are optional; universal JSON/user IDs/full stacks do not follow. Relevant latency distributions, outcome classes, errors and saturation matter; neither banning all means nor reporting one percentile guarantees useful diagnosis. |

The source review also rejected universal syscall-overhead figures, equating a
kernel transition with mandatory scheduling of another process, treating reserved
stack space as resident memory, and treating safe Rust as proof against retained
cycles/resources. Those qualifications support the existing measurement/ownership
procedures; they are not new measured claims about NevroTick.

### Verification scope

The candidate is limited to inert Markdown. Parent-authored static checks inspect
links, headings, skill metadata/UI records, registration and imported-file hashes,
plus the exact 35-unit inventory and verbatim reviewer paragraphs. This is narrower
than executing the repository's checker or evaluating agent behavior.

The `security-audit` execution guidance requires enforced OS isolation for
repository-controlled executables; the available environment could not provide
that isolation. Repository checkers, builds, tests, article examples and native
operations were therefore not run. Their status is **not executed**, never passed.
No performance/security/runtime qualification or fresh-context efficacy result is
inferred from structural checks. Existing product gates and execution holds stay
with their existing owners. The actual structural checks and bounded final-review receipt appear below.


### Structural check receipt

The parent-authored Python standard-library checker read repository files as
inert data; it imported or executed no repository code. Its completed check on
the four-file candidate passed **31 added local links/anchors**, **66 skill
metadata/UI records**, exact **66-entry registration parity**, and **20 imported
file SHA-256 checks**. The 35 unique coverage coordinates and the four reviewers'
verbatim two-paragraph comprehension blocks were preserved. No skill entrypoint,
UI metadata or imported inventory was changed. Git whitespace checks passed.

The first structural attempt stopped on one extra blank line at this record's
EOF. That formatting defect was removed and the check rerun successfully; the
failed attempt is not a pass. The configured repository checker and its tests
remain unexecuted for the isolation reason above. Structural success establishes
neither skill efficacy nor application/native behavior.

### Final judge receipt and bounded scope clarification

The separate judge inspected the four-file candidate on parent `662aadcb...`:
frozen diff SHA-256
`70b8143c67b68e4e85efd02d2145c132c356bfa590699a5bf06d8ab80e4012aa`
and manifest SHA-256
`d0739c5fd7c4c857f95d54a0449f89f983ce65390bc85f0991b4af8944224ee4`.
Its `habr-judge-final-review.md` has SHA-256
`6372a2a7a7ebdd7dde66e0c6875cff1a97a05f7cb1466024166c81989e5bc074`.
The verdict was **READY for the bounded instruction/documentation candidate**.
The judge independently matched the live/frozen diff, four file sizes/hashes,
all 35 adoption rows, four verbatim comprehension pairs, accepted source delta
and 31 local links/anchors. It also verified that the historical plan prefix and
the new parent's README were preserved apart from the declared additions.

A subsequent bounded coordinator question exposed one scope ambiguity in the
original short paragraph: an unqualified dependency/release formulation might
also constrain a new first-party path crate or an otherwise admitted Git source
without a published release. The **same judge required and supplied the narrower
wording now quoted above**: third-party dependency, registry where applicable,
and primary release material **or reviewed source revision**. The coordinator
changed only that paragraph and its recorded quotation before this receipt.
This preserves the existing Git/path/patch workflows and intended-upstream
comparison. The judge explicitly retained the other READY conclusions and
required updated identities/checks, without a new general research pass.

The hashes above identify the **pre-clarification, pre-receipt** candidate, not
the later amended plan/reference. The coordinator's final static check binds the
amended four files to a new manifest/diff identity; Git publication supplies their
durable commit identity. The final check also compares the actual paragraph and
its quotation with the judge's supplied narrow wording. No unexecuted repository,
behavioral, product or Windows check is converted into a pass by either verdict.

## Modern Rust reference review — 9 November 2026

### Request, scope and acceptance

David requested locating the Rust-writing skill, reviewing the last two years of
Rust features for NevroTick usefulness, improving the skills/references where
justified and committing the result to `main`. Starting candidate:
`61fd244a6bbd12cee887e6974da1b730a5aa1561`; the isolated checkout was clean.
The relevant entry point is `implementation/implement-rust`, with existing
contract, numerical, Windows, execution, CPU and Cargo owners.

Acceptance for this instruction-only task is: cover all stable releases in
2024-11-09–2026-11-09 using official sources; distinguish suitable, conditional
and inappropriate mechanisms against actual code/configuration; keep guidance
discoverable without duplicating existing policy; verify the integrated skill
pack and reviewed diff before the authorized main update. These are local task
criteria, not additional application or release gates. The source register owns
the 26-release inventory and the modern reference owns reusable decisions.

The actual workspace already pins Rust/MSRV 1.99.1, edition 2024 and resolver 3.
This task changes no Rust source, Cargo configuration, lockfile, target flags,
runtime, dependency graph, native permission or formal-work deferral. No compiler
upgrade is needed to use the documented stable facilities.

### Research and project fit

Two read-only researchers independently covered the earlier (1.83–1.88) and later
(1.89–1.99.1) releases. A third reviewed the actual repository for fit and existing
ownership. The coordinator inspected the source/configuration, official release
index and relevant API/edition/Cargo contracts, and acquired the versioned
upstream `1.99.1/RELEASES.md` (SHA-256
`0311ba85c08f659f13bb22aff0dc3837c6c291008529ebd9e5efc9c75b5f321f`).
This is evidence of the inspected text, not a signature or product qualification.

The review found existing `as_chunks` use in NTS negotiation, privilege decoding
and the transport series, provenance-aware native handle conversions, and
`AtomicU32::try_update` in bounded service work admission. These are reasons to
teach their contracts accurately, not evidence of missing implementations.
Array windows are a conditional simplification for touched adjacent-sample code.
The exact nearest-ties-even rounding owner prevents mechanical midpoint changes.

The integrated guidance explicitly distinguishes slice errors from duplicate-key
HashMap panics; exact-length views from complete semantic admission; checked from
strict/panicking arithmetic; bit reinterpretation from range conversion; ordinary
from relaxed algebraic floating-point semantics; edition-dependent guard lifetimes;
retryable atomic closures from exactly-once effects; blocking std APIs from async
completion; allocation provenance from native handle identity; and stable features
from adopted dependencies/CPU/runtime policy.

The Cargo reference replaces its obsolete future-workspace wording with the
actual explicit resolver policy and explains the 1.99/2024 inherited-defaults
change without claiming feature isolation. Main Rust, Windows and execution
entry points link to one conditional modern reference. The implementation source
register retains release coverage and source discrepancies. No new skill or
imported-skill inventory change is necessary.

### Verification and review

Before editing and on the integrated candidate,
`python3 -B .agents/skills/scripts/check_skills.py` passed for all 66 skills.
The skill-creator `quick_validate.py` also accepted `implement-rust`. A separate
standard-library-only structural check passed all **37 added local links/anchors**
and exact release/date parity against the upstream snapshot (**26 entries**).
Git whitespace checks passed; all seven changed files are Markdown, with no
unstaged product/configuration changes. No checksum manifest exists at
`docs/SHA256SUMS.txt`; unrelated design-bundle manifests are unaffected.

The review candidate was frozen with diff SHA-256
`3af087ccf666cf953d34dc6157c70244b50d7cd5bd40606f61c289a09047861a`.
A separate reviewer verified its seven file hashes, source snapshot, exact
release/date inventory, actual code fit and consequential official contracts.
Its verdict was **READY after two narrow documentation corrections**: replace
the obsolete `struct.AtomicU32` Rustdoc link with the stable alias and specialized
method link, explicitly separating experimental generic `Atomic<T>`; describe
`static_mut_refs` as deny-by-default rather than an unoverrideable prohibition.
Both corrections were applied. No substantive API/policy correction or broader
research pass was required. The reviewer saw a completed researcher's summary
through agent-status output, disclosed that exposure and independently checked
primary sources; this is not claimed as a blind review.

A different fresh-context agent used the updated skill on eight bounded review
proposals, with no desired answers or prior findings supplied. It loaded the
entry point, modern reference and relevant existing owners, checked current
source/configuration and primary docs, and produced these independently checked
outcomes:

| Proposal | Observed decision and discriminating evidence |
| --- | --- |
| Ignore arbitrary packet chunk remainder | Reject; 7/9-byte inputs distinguish malformed messages from valid 8/16-byte neighbors. Preserve the legitimate exact-length-invariant exception. |
| Exact 8-byte array view plus existing domain construction | Accept; 7/9 bytes reject, 8 bytes decode with explicit big-endian meaning and still undergo domain admission. |
| Network-derived `strict_sub` | Reject panic-based admission; distinguish underflow from representable zero/positive results and keep the actual signedness contract. |
| Publish an event inside an atomic updater | Reject; closure success can precede a failed CAS, causing duplicate or uncommitted events. Publication after `Ok` still needs the existing transaction owner. |
| `OnceLock::wait` on the current-thread engine | Reject blocking; distinguish already-ready access from delayed/failed initialization, responsiveness and actual native completion. |
| Inherited defaults disabled in one member prove graph-wide absence | Accept the 1.99/2024 override syntax, reject the isolation claim; distinguish unified from separate build contexts and feature activation from retained binary bytes. |
| One integer-to-bool conversion for wire and Win32 | Accept exact 0/1 wire admission; reject it for a documented nonzero-success result, where 2 is a useful contrasting case. |
| Signed midpoint replaces ties-even | Reject; (1, 2) and (-1, -2) expose the rounding difference, while (2, 3) and (2, 4) are passing neighbors. |

This single review exercise demonstrates correct use for the supplied cases. It
is not an old/new comparison, measured improvement, unseen generalization result
or executed application test. No files or configuration were changed by that
agent. The two subsequent documentation corrections do not alter those case
decisions; the final structural checks cover their resulting bytes.

Product Cargo, native Windows, formal and performance runs are outside this
Markdown-only change's evidence. Existing product gates and execution holds
remain with their owners. Final commit identity supplies the durable candidate;
the frozen review hash above identifies the earlier pre-correction/pre-receipt
bytes, not the final commit.

## Modern Rust independent recheck — 9 November 2026

David requested another multi-agent research pass, a separate judge of the
findings and publication of justified changes to `main`. The starting main
candidate was `bf16cd0d31caabba2c7c7db2df072dd1912872b2`, with a clean checkout.
The same stable-release window, 2024-11-09–2026-11-09, and existing product
contracts apply. The coordinator alone owns repository edits and publication;
researchers and the judge have read-only repository scope.

| Local acceptance | Independent expected result |
| --- | --- |
| R2-1 | Recheck the complete stable-release inventory and consequential feature/patch claims against official sources. |
| R2-2 | Establish concrete usefulness or error against current source/configuration; preserve correct guidance and reject novelty-only additions. |
| R2-3 | A separate fresh-context judge adjudicates every reported finding and the exact proposed instruction changes. |
| R2-4 | Validate the final skill package, links and intended Markdown-only candidate; verify the authorized remote main update. |

Three new researchers were launched with `fork_turns: "none"`: earlier releases
(1.83.0–1.91.0), newer releases (1.91.1 through the latest stable), and actual
project fit across numerical, parsing, concurrency, native and build boundaries.
Each receives the request, source candidate and relevant canonical owners, without
the prior conversation, desired findings or other researchers' reports. Their
intermediate reports stay outside the skills pack. Fresh conversation context
does not isolate the shared filesystem or establish statistical independence.
The later judge receives the completed raw findings and their sources, then the
frozen proposed diff; researcher agreement is not a correctness oracle.

Budgets: at most 30 web batches and 30 repository-read batches for each release
researcher; 25 web and 35 repository-read batches for the fit researcher. No
builds, installs, native operations, formal jobs or product changes are admitted.
The judge owns source adjudication and commit-readiness review, with one focused
repair/recheck if needed. Existing application gates and execution holds remain.

The initial package check passed for all 66 skills. The official release index
still ends at 1.99.1; all 26 recorded release/date pairs match the previously
acquired versioned upstream notes (17 feature releases, 9 patches). These are
baseline checks, not yet a final-candidate or judge verdict.

### Completed research and adjudicated dispositions

| Researcher | Completed scope and inspected inputs | Finding IDs / adjudicated disposition |
| --- | --- | --- |
| `rust_recheck_early` | All release-note categories for 11 releases: 9 feature releases and 2 patches, 1.83.0–1.91.0; relevant API/edition contracts, current Rust/Windows/Cargo skills and project source. | R2-A-01: optional Windows read-only deletion clarification; no mandatory factual/version correction found. |
| `rust_recheck_recent` | All release-note categories for 15 releases: 8 feature releases and 7 patches, 1.91.1–1.99.1; current index/latest redirect, exact API and Cargo contracts, affected references and source. | R2-B-01: correct one source URL. R2-B-02: defer additional scoped-thread TLS prose; the judge qualifies the report's no-use claim below. |
| `rust_recheck_fit` | Actual seven-member workspace/configuration and relevant numerical, parsing, service-work, handle and build owners; independently checked consequential Rust contracts. Source enumeration was not an audit of every file. | R2-C-01–R2-C-06: retain the existing six scoped recommendations; no material wrong recommendation or missing required feature established. |

All three returned usable completed reports and declared no sibling-report or
prior-verdict reads. The coordinator received interim findings; no researcher
was supplied another researcher's diagnosis. They performed no repository edits
or product/native/formal execution. The only intermediate files they wrote were
their assigned research reports. This is source research, not native reproduction
or a fresh skill-effectiveness experiment.

Raw reports were frozen under the owned intermediate `rust-recheck/` directory:

| Report | SHA-256 |
| --- | --- |
| `early-report.md` | `042af5142ee02199ef7e02db46a9d31c8db45a92c556bc369b0284ed690ca555` |
| `recent-report.md` | `38265cdae67a85cdd46a77c9b7321bb3e9d91503e5d1768dbfed08fba11e960d` |
| `fit-report.md` | `e32fe211ae5e29f5229791292953275e1168213414436e272aeb7f9f4ed636a6` |

These intermediate files can expire with host cleanup; the evidence scope and
final dispositions are retained here. The judge receives the reports and their
manifest plus the proposed two-file instruction diff, SHA-256
`45ac6e0d6de7183cb50a97d90fb0e883befbbc62b9c87571357b550df60d4bf0`.
That identity excludes this evolving coordinator receipt.

The proposed compatibility paragraph records that Rust 1.86 can remove read-only
files on recent Windows. It prevents an attribute-only deletion-failure fixture;
the existing object/parent rights and intended-token owners still control actual
denial. Existing ACL guidance already rejects the attribute as a security boundary,
and the scoped review found no affected caller, so this is not a product-defect
claim or a new native gate. Its source-register row gains only a short pointer.

The proposed 1.94.1 source correction uses the official index's
`/2026/03/26/1.94.1-release/` destination. The old URL was inaccessible through the
researcher's web tool; no HTTP 404 was observed or claimed. The release date and
patch description were correct. The coordinator then opened all 26 announcement
links through the official index and checked that the proposed table exactly
matches those successful destinations; no other source-link correction was found.

**R2-J-01 qualifies R2-B-02.** The scoped-thread TLS observation remains conditional guidance: the report's
claim of no current first-party `thread::scope` use was too broad. The judge and
coordinator found it in seven current test files, including the Windows service/
SCM and engine fixtures. Mere use does not demonstrate reliance on TLS-destructor
completion; the existing completion/cleanup contracts still apply. The fit checks
retain exact whole/half-nanosecond and
ties-even representations, separately rounded floating operations, established
chunk-length guards, retry-safe atomics and explicit permit completion, native
handle identity/lifetimes and exact target/build policy. No migration is ordered.

**R2-J-02 qualifies R2-C-02.** The subnormal even-median
test rejects an alternative averaging formula; it does not show that current
`f64::midpoint` changes that case. The inspected official implementation uses the
same `(a + b) * 0.5` expression for those small operands. The existing
`even_median_sum_overflow_is_rejected_with_healthy_controls` case supplies the
relevant contrary example: the owner rejects the intermediate `MAX + MAX`,
whereas `f64::midpoint(MAX, MAX)` avoids overflow. The no-mechanical-rewrite rule
remains justified by the actual failure contract, without overstating the
subnormal example. No new Rust or native test execution is claimed.

### Judge verdict and verification

The separate `rust_recheck_judge` completed its review with
`fork_turns: "none"`. Its verdict was **READY WITH SPECIFIC CORRECTION for the
final evidence record and authorized main integration; the frozen two-file
instruction candidate is READY unchanged**. It accepted R2-A-01 and R2-B-01,
retained the remaining no-change/deferred dispositions, and required the two
evidence qualifications recorded above. Both qualifications are applied here;
the original researcher reports remain frozen rather than silently rewritten.
The judge's report SHA-256 is
`63a968a02a8e9d164dec721bdd49b8a5f627d978fba1917f2d1207aefc66925c`.

The judge's two-paragraph comprehension statement is retained verbatim:

> This proposal makes two small changes to existing Rust-writing guidance: it adds the Rust 1.86 Windows read-only-file deletion caveat to the modern-Rust reference and its release row, and replaces the Rust 1.94.1 announcement link with the official canonical destination. It changes neither executable code nor the selected compiler. The proposed guidance tells a future cleanup-fixture author to establish a real denied operation and a healthy control; it does not initiate that experiment.

> The existing workspace already selects Rust 1.99.1, edition 2024, resolver 3 and the Windows MSVC x64/v3 target. Its current source includes exact checked time arithmetic, bounded wire parsing, portable service lifecycle contracts, an engine-only current-thread Tokio pilot and the selected Slint/native-tray path. Those implementations and historical receipts do not establish integrated native Windows, final-package or release qualification. Formal execution remains deferred until after V1, and the existing Windows/fuzz/storage/UI boundaries remain with their current owners.

The judge verified all supplied report/file/diff hashes, the release inventory,
actual relevant source/tests and consequential primary contracts. It did not
repeat every upstream PR or claim a complete product audit. Its broad guide reads
exposed neighboring historical routing and non-Rust summaries; it reports no
earlier Rust judge/coordinator verdict, private discussion or unrelated agent
report reads. Coordinator progress about source checks and receipt corrections
was disclosed; the judge independently checked those underlying facts. Ten web
batches and fewer than 30 source/hash/Git read/search commands stayed within its
budget. All four delegated reviews completed; agreement adds no executed tests.

On the unchanged judged instruction content, the repository package checker
passed **66 skills**, and the matching skill-creator `quick_validate.py` accepted
`implement-rust`. All **26** release dates and URLs match the versioned notes and
successfully opened official-index destinations. Whitespace checks passed.
The final publisher check binds the complete intended staged tree to these
instruction hashes and this corrected receipt, with only the three named
Markdown files changed. No `docs/SHA256SUMS.txt` exists; unrelated design-bundle
manifests are unaffected. The publication commit supplies durable candidate
identity; remote-main verification remains a publisher action after the update.

No fresh behavioral skill comparison, Rust product test/build, Windows/native,
formal or performance execution is claimed. This second pass establishes the
bounded source review and instruction-package results above, with the two
research-evidence qualifications retained and all product gates still separate.

## Additional Rust opportunities — 9 November 2026

### Request, candidate and scope

David requested a new investigation of other Rust mechanisms that could benefit
NevroTick after the two-year release survey. He then explicitly authorized
committing the reviewed findings to `main`. This selects documentation and
instruction integration, not implementation of every candidate or a new runtime,
dependency, toolchain, security policy or execution campaign.

The research and publication baseline is
`a31835d6af400fa35f10bd5ccee68cf302b52505`, including the real laboratory KE producer
and algorithm-15 sealing/mutation additions. The coordinator refreshed remote
`main` and found the same head before editing. Rust 1.99.1, edition 2024, resolver 3,
Windows MSVC x64/v3, checked arithmetic, unwind and the complete hardening policy
remain selected. The next product work remains the actual S2.2 producer/receiver
contract freeze; completed Core qualification is not repeated. OD-10's post-V1
formal deferral and existing native/fuzz/storage/UI holds remain.

This is a bounded source/primary-document survey, not a complete repository,
dependency or security audit. No product vulnerability, measured speedup, native
pass or additional dependency requirement was established. Source observations,
integration proposals, existing work and future capabilities are distinct below.

### Completed research and dispositions

Three fresh-context researchers worked independently with `fork_turns: "none"`:
`rust_opportunities_correctness` inspected correctness/security/ownership;
`rust_opportunities_resources` inspected rendering/representation/resource paths;
`rust_opportunities_runtime` inspected Tokio/native completion and ecosystem fit.
They read actual source, relevant current owners and primary API documentation,
reported bounded searches, and declared no sibling-report reads. The coordinator
separately checked supply-chain candidates. All four scopes completed without
repository edits, installations, builds or product/native/formal/fuzz execution.

| Finding | Disposition and source-backed contribution | Existing owner / next trigger |
| --- | --- | --- |
| R3-C-01 | Conditional direction-specific NTS operations on one private exclusive key pair; separate non-Clone key types only if actual consumers need them. The laboratory already checks exporter contexts and same-connection derivation; no existing direction-swap defect is demonstrated. | Engine association + crypto, S2.2, REQ-8/BND-2 and applicable CHECK-6/8/9/17/21/25/26/27; actual receiver contract freeze. |
| R3-C-02 | Existing asset: higher-ranked `with_decrypted_frame` consumer and whole-scratch ordinary-drop wipe. Reuse at the real receiver; no new plaintext framework or repeated library campaign. Owned copies and abort/native cleanup remain outside the borrow/wipe guarantees. | Existing packet-AEAD/receiver integration under S2.2. |
| R3-C-03 | Reject blanket replacement of Windows resource owners with `OwnedHandle`. Current token acceptance depends on explicit fallible close and deliberate affinity; consider standard borrowing only at a compatible real interface. | Existing W11-W05/S3.1 adapter owner, only on a naturally arising change. |
| R3-P-01 | New concrete source observation: `render` appends ordinary scalars while `append` recounts the entire UTF-16 prefix. Evaluate a private checked output owner with an incremental count. Practical cost remains unmeasured and bounded. | Existing S0.5 localization checkpoint, CHECK-21/25; preserve semantic approval and current queue. |
| R3-P-02 | Conditional active-catalog no-op elision: unchanged typed feedback still rebuilds/checks/publishes 397 static + 29 feedback rows. SharedString clones share character data. Retain previous-publication validation and observable notification/fixture behavior. | Same S0.5/GUI checkpoint, applicable CHECK-21/22/25. |
| R3-R-01 | New concrete mechanism for existing completion obligations: Tokio owned capacity reservation before native submission, only if a bounded channel fits the real design. Fixed slots/retained job owners remain alternatives; no new concurrency policy is selected. | Actual S2.2 worker/coordinator boundary, CHECK-17/21/27 and existing complete-KE gates. |
| R3-R-02 | Optional stable Tokio metric snapshots to corroborate independent control/completion latency and retained resources. No observed starvation or reason to insert yields; unstable metrics are not admitted. | Existing engine/resource qualification at its ordinary authorized checkpoint. |
| R3-S-01 | Dated future watchlist: beta Cargo documents minimum publish age as respected from 1.100+. It is unavailable in pinned stable 1.99.1; no delay or upgrade is selected. | Existing dependency/toolchain admission, only after a separately admitted later Cargo and released-document verification. |

The source anchors are `InternalCandidate`, `prepare` and
`InternalCandidate::finish` in the laboratory KE transport, the real
sealer/staged decryptor, localization `render/append`,
`catalog_workflow::write_many`, `catalog_projection::replace_feedback/check`,
`ServiceLifecycle::begin_work`/`WorkPermit::complete`, and the engine's actual
current-thread coordinator. Relevant same-connection custody, bounded completion,
immutable publication and resource requirements already existed. The additional
contribution is the specific implementation option or observed repeated work.

Miri/Loom/fuzz/property/compile-fail workflows, no-std borrowed wire parsing,
cargo-vet/auditable and conditional graph tools, PGO/LTO/CPU policy and post-V1
parallelism already have owners. No attributed need justified an allocator,
runtime, task-tracker, secret-wrapper or unsafe-storage migration. Exact zeroize
1.9.1 API/source showed opaque Debug, contrary to an older search snippet; no
secret-Debug leakage was established. Research does not qualify all secret copies.

### Independent research judgment and corrections

`rust_opportunities_judge` completed a separate fresh-context review of all four
reports, actual source/task owners and consequential primary contracts. It ranked
C-01 and conditional R-01 for the current S2.2 work, P-01 as the strongest direct
algorithmic observation at the later localization checkpoint, then conditional
P-02. R-02 remains instrumentation and S-01 remains a future watchlist. Its
assessment is retained verbatim:

> The reports support **two concrete source-derived cost observations, two useful refinements of the coming S2.2 integration, one optional measurement aid, and one future Cargo watchlist item**. They establish no current product vulnerability, missing Rust safety mechanism, measured speedup or reason to change the toolchain/runtime.

The coordinator supplied interim source/version verifications after delegation;
the judge checked those facts itself. It received the research conclusions as
claims to adjudicate, not as an independent oracle. Agreement adds no executions
or statistical independence. Its required qualifications are preserved:

- **R3-J-01 / P-02:** an unchanged request must still diagnose a missing/malformed
  private retained publication. Extend the existing changed-request fault control
  when implementing the real optimization. Keep input, fallback, lifecycle and
  projection guards; same feedback cannot bypass a changed catalog or fixture
  text. Initially retain `check(previous)` before eliding reconstruction.
- **R3-J-02 / R-01:** admission is transactional, but dropping the existing
  non-dropping `WorkPermit` does not roll back its charge. Preserve truthful
  issuance/rollback and actual completion. Channel permits, result bytes,
  delivery, current acceptance and retirement have separate custody; close/drain
  is different from receiver destruction, and send is no acknowledgement.
- **R3-J-03 / P-01:** current admitted text is at most 1024 bytes/512 scalars with
  one minute substitution where required; a conservative rendered envelope is
  1043 bytes/531 UTF-16 units. It cannot reach the separate 4096-byte/2048-unit
  output caps. Direct writer cap tests are defense-in-depth helper evidence;
  useful comparison uses actual admitted `Snapshot`/projection consumers. The
  protected production catalog review ledger remains empty.
- **R3-J-04 / R-02:** the coordinator is driven through `block_on`; spawned-task
  counts/global queue depth are not its complete work census. Snapshots can miss
  peaks; busy duration is not CPU time and park counts are not exact OS wakeups.
  Preserve independent useful-latency and actual retained-resource outcomes.

For C-01, a private pair may remove caller key selection entirely. Do not invent a
surrogate parameter API solely to get a type-mismatch test. The real constructor
still needs an independently wrong-context/key behavioral control; types cannot
prove the private producer correct or establish current association authority.
For R-01, a capacity-two exercise does not choose product limits or prove Windows
termination. The real admission/retirement owner and healthy neighbor are required.

### Source provenance and durable routing

Primary Rust, Tokio 1.54.1, Slint 1.18.1, Rustls 0.23.46, zeroize 1.9.1, RFC 8915
and Cargo documentation were retrieved on 9 November. Some explicit-version
Tokio pages failed retrieval; successful latest pages identified the matching
version. Availability was read from documentation, not compiled in this pass.
Beta Cargo configuration explicitly says 1.100+; stable configuration lacks the
age keys and official Forge schedules 1.100 for 12 November. Recheck on adoption.
The skill source register/references retain the useful primary URLs.

The original intermediate reports were frozen in the owned `rust-opportunities/`
directory. They can expire with host cleanup; substantive findings, corrections,
owners and disposition are retained here and in the existing task cards.

| Report | SHA-256 |
| --- | --- |
| `correctness-research.md` | `eda1da5ccf90515049956317cd3afdefb136dbcb76b0cdbdf759ee00c7afa21e` |
| `resources-research.md` | `651ef73d1ea9f20e1f66265872639f9c76ce796a1d3f6186b4ae57fa9849b5e2` |
| `runtime-research.md` | `0cc7c6bf72e0cf794ac6c2cbca599b4a1a4d576b06617a8672b01c7c3b95da97` |
| `supply-chain-research.md` | `9959bdd5b442fbe19d2401ed3edb8dc27001acfb4b1e23af10cd88ce2cb41c9f` |
| `judge-review.md` | `b3f303362bfb6b99989a8516423cd014b70cacbf5ecd630ee85f54b936616ded` |

Reusable guidance goes into the existing Rust/Windows, performance-measurement
and Cargo-operation references. Concrete pending work goes into the existing
[S2.2 task](../../tasks/engine-transport-pilot.md) and
[S0.5 task](../../tasks/s0.5-ui-comparison.md), with the
[GUI handoff](../../tasks/slint-gui-handoff.md) retaining its checkpoint route.
The development plan already links to those owners; no parallel plan, new
requirement family or product-queue change is needed.

### Documentation candidate verification

The complete initial index was materialized as validation commit
`011c67ae62e9219e01ff008b48082ced4b8a03a2`, tree
`c949a906778a92c3b0ee3eaa35fdeeccd11d8a2e`, parent `a31835d6...`. All **1990** tracked
path/mode/blob entries and materialized file bytes matched the staged candidate;
only the eleven intended Markdown files changed. No active hooks, custom signing
configuration, attribute transformations or submodules were found in this checkout.

On that frozen candidate, `python3 -B .agents/skills/scripts/check_skills.py`
passed **66 skills**, including metadata, UI prompts, local links and inventories.
The skill-creator installation was byte-matched to its supplied guide;
its `quick_validate.py` accepted `implement-rust`, `optimize-rust-performance`
and `dependency-updates`. The changed-document check used the repository
checker's prose/heading rules: **321 local links/anchors**, including **24 added
occurrences**, passed without new or inherited errors. Whitespace checks passed.
No `docs/SHA256SUMS.txt` exists; unrelated design-bundle manifests are unaffected.

`rust_research_commit_judge` completed a fresh-context review with
`fork_turns: "none"`. It independently matched the candidate and all eleven
changed-file hashes, read the complete diff and pertinent source/owners, and
checked consequential primary API/version claims. Its verdict is **READY for the
documentation/instruction stage; no blocking substantive findings**. It excluded
raw sibling research reports and private discussion/memory; the earlier research
history/hashes remain coordinator provenance, not a separately audited execution
history. The reviewed technical content stays unchanged; the only later delta
replaces this pending receipt with actual outcomes. The judge's report hash is
`34be02025bd586798a826d63d549420d0795cfb130ffea49a2f1e53a03d173fb`.

Its two-paragraph comprehension statement is retained verbatim:

> The patch records a bounded follow-up Rust investigation in NevroTick’s existing instruction and task chain. It adds conditional guidance for directional secret operations, completion-capacity reservation, text accounting, immutable UI publication and runtime observations, plus a future Cargo publish-age watchlist. The proposals have explicit implementation owners and activation points; the patch does not implement them, select a new dependency/runtime, change toolchain policy or claim a measured improvement.

> The current repository contains a Rust 1.99.1, edition-2024 workspace with a current-thread Tokio engine prototype and a Slint GUI whose protected production catalog-approval ledger is still empty. The laboratory KE producer obtains both directional exporters from one TLS connection, but destroys those secrets before returning count-only summaries; the custody-preserving production association/receiver handoff is still the next S2.2 contract task. Existing service lifecycle code retains charges until explicit actual-work completion. Native qualification, provider/trust admission and the separate execution holds remain open, and formal execution is deferred until after V1.

One bounded fresh-context use exercise, `rust_research_skill_use`, applied
Implement Rust to the actual laboratory-to-engine handoff request without edits
or product execution. The coordinator froze the task expectations before receiving
its result. The agent reported reading the revised Rust/Windows reference, actual
producer, engine/lifecycle owners and current task; it was instructed not to read
this record or sibling reports. It identified the count-only/borrowed producer
gap, proposed a consuming private result and directional pair, separated native
work/result/channel custody, retained not-started rollback and stuck-job recovery,
and supplied useful actual-consumer/healthy-neighbor checks. These met the scoped
read-only expectations. Its one-job/fixed-slot and CNG-lifetime design choices
remain proposals for the real owner, not decisions adopted by this exercise.

The grader SHA-256 is
`6427a372a9a14631f961ba0f2ca73434d849ae6d521474e4f7db45fac9f93edd`;
the answer and its reported path register have SHA-256
`be0d8f3213acd05aba82f1c7dbc95a6b19a37274e4d74786f234abd4f900b9d5`.
This is **one development/regression exercise**, because the reference/task
already teach this case. It is no unseen holdout, old/new comparison, measured
skill uplift, full instruction-read trace or executed product qualification.

The final publisher binds the receipt-only delta to the unchanged judged ten
instruction/task files and rechecks the complete staged tree, document links and
whitespace before publication. The publication commit supplies durable final
candidate identity; remote `main` is verified after the authorized update.
No Rust product build/test, benchmark, native Windows, formal or fuzz job was run
for this documentation change. Product experiments and all existing acceptance
gates retain the separate owners and triggers above.

## Fourth Rust research disposition — 9 November 2026

**Scope and authority.** David requested another search after the preceding
commit, then authorized committing its findings to `main` and a separate Tokio
research/update. This section records the completed fourth Rust search and its
documentation delivery. Baseline local/remote `main` was
`33a4a44d000cb11d9128c90da4da4b3bca0985cb`, clean. No Rust, Cargo configuration,
dependency, native behavior or current execution gate is changed by this slice.
The next product task remains S2.2's producer/receiver contract freeze.

Three researchers and one judge used fresh contexts (`fork_turns: "none"`),
bounded read-only source/primary-document assignments, and separate intermediate
reports. The data, build and diagnostics researchers completed their assigned
reviews; `rust_round4_judge` read all three reports and independently checked
decisive source/API facts and current task/skill duplication. The coordinator
also checked async control semantics and consequential source/primary claims.
The judge received findings as claims, not a target verdict; shared files remain
a possible common source. Agreement adds no experimental runs or statistical
independence. Searches were focused, not an exhaustive repository audit.

| Finding | Final disposition and existing owner |
| --- | --- |
| R4-B-01 | Optional current-pin Slint source-warning policy, including the cached unchanged-source transition; S0.5 GUI build, CHECK-19/20/26. No current warning-bearing defect or violation of the Rust-scoped lint policy was established. |
| R4-B-02 | Future Cargo 1.100 intermediate-layout compatibility; next admitted toolchain/build checkpoint, CHECK-19/20/26 and actual ordinary artifact consumers. No current 1.99.1 failure or upgrade is selected. |
| R4-G-02 | Conditional caught-payload destruction fault case through the real tray callback/UiWake seam; existing CHECK-27, CHECK-14/22 and CHECK-17 owners choose terminal-versus-recovery expectations. No actual NativeWake custom-payload producer or attacker route was established. |
| R4-G-01 | Low-priority capture-scoped unwind assertions during a natural tray edit. Preserve checks for new separate captures; traits prove neither external-state consistency nor cleanup. |

The judge prioritized B-01, then the B-02 upgrade trigger, then G-02 at the
existing native checkpoint; G-01 needs no standalone campaign. Parser/layout
replacement and calendar/general-numeric replacement were rejected as fresh
opportunities: variable packet data is already borrowed/bounded, the fixed
48-byte header serves retained consumers, exact-time semantics remain necessary,
and the compact catalogue comparison already has a task. The current
`commit_reply` already checks raw Instant order before subtraction; older task
prose is not a current missing guard. The coordinator's async/control observation
was scoped source review, not a comprehensive independent correctness result.

The exact Slint v1.18.1 build-helper blob
`f7fc09f9e8024ef8ea0fb1a06598d48cd870f4e8` was independently fetched. Rolling
docs.rs retrievals disagreed on displayed version, so they are not the pinned
authority. Cargo's beta changelog schedules 1.100 for 12 November; recheck actual
released behavior at admission. Rust rustdoc identified the current 1.99.1.
Reusable guidance and primary URLs are retained in the existing Slint integration,
Cargo operations and error-handling references/source registers. Pending controls
are routed to the [S0.5 task](../../tasks/s0.5-ui-comparison.md#build-diagnostics-and-tray-panic-follow-ups--9-november-2026),
[GUI handoff](../../tasks/slint-gui-handoff.md#next-work-and-dependencies) and
[build task](../../tasks/build-optimization.md#cargo-intermediate-layout-upgrade-check--9-november-2026).
No new skill, project plan, requirement family or product-queue change is needed.

Retain the judge's material qualifications: the warning gate must prove its cache
transition; strict artifact rejection is protective and JSON alone supplies no
custody; a synthetic drop-panicking payload supplies a fault case, not an observed
vulnerability; the non-unwinding Rust ABI aborts rather than licensing inferred
undefined behavior; capture checks cannot qualify native/TLS/shared state. No
new runtime dependency, measured gain, source defect repair or native result was
claimed. All existing Windows/UI/fuzz/storage holds and post-V1 formal deferral
remain unchanged.

### Documentation delivery checks

The publisher froze the complete eleven-file staged candidate as validation commit
`79937231737c00e779d93f02494e0d2effba5156`, tree
`eb9a14b40f58be478a7c081c5258d4ba60ebf001`, with the baseline above as parent.
A separate clean materialization matched all 1,990 tracked entries by path,
mode and raw Git blob bytes, including unchanged files and symlinks; repository
attributes introduced no transformations. The candidate's `check_skills.py`
passed all 66 packages. The matching skill-creator validator passed Implement
Rust, Implement Slint and Dependency Updates. The affected eleven Markdown
files contained 235 local links/anchors, all resolving under the repository
checker's prose/anchor rules; staged whitespace checks passed.

A fresh-context `rust_round4_commit_review` read the complete candidate diff,
current owners, relevant implementation and primary upstream sources. Its
documentation-content verdict was **READY**, with no blocking findings. It
independently checked candidate identity/clean state and consequential claims;
the full unchanged-byte materialization and mechanical checks remain the
publisher's evidence. It did not read raw researcher/judge reports or treat
agreement as additional experiments. Its comprehension statement was:

> This candidate adds reusable Rust and Slint guidance plus four bounded follow-ups: optional Slint source-warning enforcement, future Cargo intermediate-layout compatibility, caught-panic payload disposal, and narrower unwind assertions. It routes that work into existing build and GUI owners without changing product code, dependencies, configuration, or acceptance gates.

> NevroTick currently pins Rust 1.99.1 and Slint/slint-build 1.18.1. Its tray implementation has a real Windows callback and a public wake seam, while its verifier scripts retain assumptions about Cargo intermediate paths. The active product continuation remains S2.2 association/request preparation; Windows/UI/fuzz/storage holds and the post-V1 formal deferral constrain later execution.

The final publisher binds this receipt-only delta to the unchanged judged ten
instruction/task files, rechecks the final complete tree, affected links and
whitespace, and verifies remote `main` after the authorized update. The
publication commit supplies durable final candidate identity. No product build,
native, formal, fuzz or benchmark campaign was run for this documentation slice;
pending product experiments keep the owners and activation points above.

## Tokio research disposition — 9 November 2026

**Request and baseline.** David authorized publishing the fourth Rust findings,
then researching Tokio for NevroTick and creating/adjusting skills and docs.
R4 is published as `e74fb270771b89b04bdbf4dccc9377af62def336`; local and remote
`main` matched and the working tree was clean before this separate change.
The first three research lanes inspected source baseline `33a4a44d`; R4 changed
only documentation, so their actual-source observations still apply. The release
lane inspected `e74fb270`. The next product task remains the S2.2 KE producer/
receiver contract freeze; this slice changes no product code or feature graph.

Four fresh-context read-only researchers examined runtime/worker lifetime,
I/O/time, resource/channel/test support and recent release/API applicability.
Each had a bounded question, primary-source requirement, actual-consumer and
counterevidence requirement, separate report and no execution/mutation authority.
All completed. `tokio_research_judge` independently checked the first three
reports against source, API contracts and existing owners. Its initial verdict
was conditional acceptance with wording/placement corrections, not an execution
pass. The coordinator inspected its evidence, the release report and decisive
primary/source facts. Shared source access does not make these experimental
replications or an exhaustive audit.

| Item | Disposition and placement |
| --- | --- |
| T-R-01, live I/O/timer driver | Retain at S2.2 only if the admitted worker polls async KE. Name the active current-thread Runtime::block_on owner and shutdown dependency; context/Handle alone is insufficient. |
| T-R-02, shared blocking-pool progress | Retain at the same real worker/resolver boundary. Describe the conditional nested wait dependency, independent-deadline escape and separate hidden-work custody; preserve destination re-admission. No current deadlock or cap increase is selected. |
| TIO-01, timeout versus eligibility | Retain original deadlines and strict final publication/effect guards at the actual future receiver. Current UDP/series guards already enforce the distinction; immediate timeout success is no authority to publish. |
| TIO-02, Interval first/missed tick | Conditional later S2.1 production scheduler trigger; no current consumer, blanket Skip policy, one-shot replacement or prerequisite before S2.2. |
| Channel/task/framing guidance | Consolidation only. Keep the appropriate current watch snapshot model and two explicit timer handles; link existing custody and framing guarantees instead of duplicating their matrices. |
| Resource metrics and virtual time | Existing measurement/test references suffice. Link them; add no unstable feature, metrics crate, paused-time feature or independent campaign. |
| Recent stable APIs and tuning | No immediate consumer/benefit established for worker_index, blocking semaphore methods, receiver is_closed or busy-I/O batch tuning. Record source fit in the source register; retain defaults and existing R3-R-02 attribution trigger. |

One conditional [Tokio reference](../skills/implementation/implement-rust/references/tokio.md)
inside Implement Rust carries the API-specific material. Its SKILL and native
boundary reference route relevant work to it. A separate Tokio skill would repeat
authority, feature, custody and evidence policy without a distinct workflow.
The implementation source register retains provenance and rejected/conditional
API leads. Architecture §17.1/§18.7.1 receives the small progress/driver/expiry
refinement; §18.6's feature row now accurately names current `macros` and marks
`io-util` conditional. The existing
[engine task](../../tasks/engine-transport-pilot.md#tokio-refinements-at-the-ke-boundary--9-november-2026)
owns discriminating real-consumer controls and the later scheduler trigger.
Its verifier paragraph now explicitly places blocking verification inside the
admitted complete worker, away from the responsive event-loop/control owner.

The official latest-release endpoint identified Tokio 1.54.1, published
21 October, already selected by the project. Immutable source at
`b53b2001ed2ccfd9b87e32a0c6da1a1eebdc80b8` and the release's timer revert were
checked. Record the revert so 1.54.0's removed runtime-handle behavior is not
mistakenly taught as current. No outstanding project vulnerability was
established. Versioned web retrievals were intermittent; successful rolling
pages identified 1.54.1, and GitHub supplied consequential pinned source.
The focused Context7 driver query returned no usable evidence. These are source/
API observations, not archive parity, rebuilt graph or native qualification.

The judge's material conditions are incorporated: finite independent deadlines
can break outer waits without proving nested-work disposal; pre-resolution
preserves actual destination admission; synchronous verification is allowed in
the admitted complete worker; CHECK mappings remain specific to their guarantees.
Detailed admission/reservation, secret retirement, panic output, stable metrics
and test-time limitations keep their existing owners. Provider/trust decisions,
all Windows/fuzz/storage/UI holds and the post-V1 formal deferral remain intact.

### Tokio documentation delivery and use exercise

The complete seven-file candidate was frozen as validation commit
`6f02725d698692171adc632ab0875f036f0d9838`, tree
`834a8d1230360c8e3b04dc95c149868d219f284d`, parent `e74fb270`.
A separate clean materialization matched all 1,991 tracked entries by path,
mode and raw Git blob bytes, including unchanged files and symlinks; repository
attributes introduced no transformations. The candidate's `check_skills.py`
passed all 66 packages, and the matching skill-creator validator passed Implement
Rust. All 486 checked local links/anchors across the seven changed Markdown
files resolved under the repository checker's prose/anchor rules. Staged
whitespace checks passed. These are publisher checks, not judge execution.

The independent judge reviewed the complete seven-file diff, including the full
156-line reference, then separately verified the added release, timer-revert,
manifest, Builder and Timeout claims against official immutable sources. Its
integrated content verdict was **READY**, with no unresolved content blocker.
Its two-paragraph comprehension statement was:

> The integrated change gives engine-runtime work one conditional Tokio reference and places the three immediate contract refinements beside the existing S2.2 producer/receiver freeze. Architecture retains policy ownership; the task retains future consumer controls; the source register records evidence and rejected API leads. The periodic scheduler note remains a later trigger rather than new work before S2.2.

> The reviewed candidate still describes the existing private current-thread engine, not an implemented KE pool. Complete synchronous KE workers remain permissible, the same selected features and provider/trust gates remain, and documentation supplies no native, performance or release qualification. The newly added release discussion says the already selected 1.54.1 contains the timer correction; it does not diagnose the present project as vulnerable or select an upgrade.

One fresh-context `tokio_skill_use` planning/review exercise applied the revised
skill to a proposed KE integration, with prompt/grader frozen before execution.
The task agent was instructed to exclude this record and sibling researcher/
judge/grader artifacts. Its supplied references explicitly teach this case, so
this is **one development/regression exercise**, not unseen holdout or measured
uplift. One delegated timer-source helper supported the same case; it adds no
independent trial. Shared filesystem access is not an isolation boundary.

The complete answer met the eight frozen semantic expectations: it distinguished
current code from the proposed worker; found driver shutdown and nested-pool
progress dependencies with the finite-deadline qualification; required fresh
strict eligibility at the real receiver; preserved native/result custody; kept
the allowed synchronous route and two explicit timer handles; identified the
lab's count-only transfer gap; and proposed discriminating real-consumer cases
with healthy neighbors and existing holds. No product behavior was executed.
The agent reported reading Implement Rust, the Tokio/native-boundary references,
shared contracts, relevant architecture/task and actual producer/receiver/timer
source. Its path register is reported reading evidence, not a complete
independently authenticated instruction trace.

The exercise also reported direct source searches without Serena/Probe, despite
the broader skill's configured navigation instructions. Thus it establishes the
scoped semantic result, **not complete workflow compliance**. Unrelated pure-Rust
trigger behavior, old/new comparisons and runtime/native correctness were not
exercised. No semantic repair or broader campaign follows from this result.

The frozen prompt SHA-256 is
`7fc7bef21f5b3f93e00df627df3afe090756537a36636e060c2b41af1919210a`;
grader `cc17603e488b6031f1499c9f9ca8c628c494d2f7c9e57e343977132372b37cb3`;
answer `b333bd62efc5ebc02b978c2ff264d5c46415aa9f58bc949c4a81df2a8108da16`;
Tokio reference `47275f0f000531bc16a3b77f01e51e37c3d026793fe689506edaa1d1cd204efa`.
The final publisher binds this receipt-only delta to the unchanged six judged
instruction/task files, rechecks the final tree, affected links and whitespace,
and verifies remote `main` after the authorized update. The publication commit
supplies durable final candidate identity. No product build, runtime experiment,
native, formal, fuzz or benchmark campaign was run for this documentation slice.

### Tokio Windows source follow-up — 9 November 2026

The user's Windows compatibility/hidden-bug question extends the authorized
Tokio guidance work. Baseline is published `main` at
`913a6e8d8cb72c1ce80a419a84dba71aee6a83c2`, initially clean. Three bounded
read-only research lanes covered runtime/time, networking and upstream fixes/
advisories; a separate judge independently checked selected sources, current
callers and existing owners. No numerical confidence is inferred from agreement.

The integrated change preserves the runtime/pins and current S2.2 contract-freeze
priority. It adds the selected IOCP/QPC resume-progress qualification to W11-W02,
and the conditional concurrent-poller TCP readiness case to the existing KE
driver choice. Final validity and timely wakeup remain distinct. Conditional
thread-creation failure stays at T-R-02; unused ancillary, pipe and foreign-waker
APIs stay in the dated existing OS review, not the reusable skill inventory.
That review retains all ten current three-package RustSec exclusions and the
remaining native evidence; it is no whole-graph audit or bug-free assurance.

The judge corrected the upstream lane's socket2 #673 disposition: maintainer
reproduction and merged #674 substantiate the alias violation, but the fix is
absent from 0.6.5. Both Miri models are upstream modeled evidence, not a Windows
failure; current engine callers remain excluded. The scratch lane was corrected
before integration. The two principal findings survived source/caller challenge;
no runtime, dependency, feature, timer workaround or native experiment was adopted.

Serena/Probe and context-mode were not exposed in this session. Focused direct
source reads were used as the documented fallback; a failed exact-version
Context7 query supplied no evidence. Microsoft Learn/pinned upstream sources
support the material rules. The existing skill routing is unchanged; only its
conditional Tokio reference and source register are extended. Validation and
integrated-review results follow on the final documentation candidate.

The complete seven-file candidate was frozen as validation commit
`2db1f0c54048f3c8d69078323d32b0ed07652f94`, tree
`4efa7b49aeffdf07750d8410016f13939cddea22`, parent `913a6e8d`.
A separate clean materialization matched all 1,991 tracked paths, modes and
raw blob bytes; repository attributes introduced no transformations. Its skill
checker passed all 66 packages and the matching skill-creator validator passed
Implement Rust. All 704 local links/anchors across the seven changed Markdown
files resolved. The initial heading-only link check flagged an existing explicit
HTML compatibility anchor; verifying that anchor resolved the checker limitation
without a repository link change. Staged whitespace checks passed.

The independent judge read the complete seven-file diff, full revised Tokio
reference and relevant canonical context. Its integrated content verdict was
**READY**, with no required content fixes. The two decision-comprehension
paragraphs were:

> I would preserve the original deadline and fresh control checks at the actual pilot/series publication boundary, while treating post-resume execution latency as a separate unanswered question. When W11-W02's native gate permits it, I would compare an ordinary successful exchange with a quiet exchange suspended across expiry, recording the deadline, actual notification, first owner execution and refusal/retirement before a deliberately added wake could mask the delay. A short-suspend case must test generation invalidation even when expiry has not occurred, followed by fresh reacquisition. Same-driver Sleep controls, paused Tokio time and the 30-second laboratory cap would supply neither that evidence nor a service-stop bound.

> I would freeze the actual TCP/TLS poller, reactor, resolver and synchronous-verifier ownership. An active Runtime::block_on on the same current-thread runtime is necessary for a worker using Handle::block_on, but the resulting concurrent polling arrangement also makes the Windows readiness concern relevant. At the admitted selected-adapter checkpoint, I would compare healthy complete KE with controlled partial/paused reads reaching WouldBlock while writable, observing CPU, useful progress, controls and retirement under an independent watchdog. A same-owner comparison remains a bounded fixture control; it does not authorize blocking certificate verification on the production control thread. The complete synchronous route retains its own permits, deadlines, actual completion and stop obligations.

This is a reviewed document/decision-comprehension result, not an unseen skill
trial, measured uplift or executed product qualification. The judge ran no checks;
the validations above are publisher observations. The final publisher binds this
receipt-only addition to the unchanged six judged guidance/task documents,
rechecks the final tree, links and whitespace, and verifies remote `main` after
the already-authorized commit. The publication commit supplies the durable final
identity. Native progress, stop, resources and service behavior remain unqualified;
all existing execution holds and post-V1 formal deferral are preserved.

## Rust 1.100 feature contract skills — 13 November 2026

David requested updating the skills to make agents use the reviewed Rust 1.100
features correctly, with explicit contracts and prevention of coding mistakes.
This slice changes instruction/routing/source records only. The current NevroTick
base is `8251880a7223e5aa591a317c51196c13316fb7f6`, tree
`af5b394579ac582d3a315c6faa8e885039de6e1e`; all 2,082 snapshot blobs matched their
Git object hashes before edits. Rust source is
`0ef1bc386059596dada8fb65b50425aab2ea637a`, Cargo source
`3acc79c0c841844675bc53a605922dbfc441e750`. The 9 November survey remains historical.

| Acceptance | Required result | Owner / environment |
| --- | --- | --- |
| SKQ-R100-1 | Discoverable feature rules preserve acquisition/release order, typed failure, mandatory parsing, fallible allocation and shared identity; correct the allocator stability boundary. | Implementation editor; source and pinned API review. |
| SKQ-R100-2 | QA rules distinguish Cargo/rustc/Clippy, preserve exact inheritance and feature carriers, and require intended diagnostics with valid neighbors; proposed denies are not claimed as current policy. | QA editor; source review. |
| SKQ-R100-3 | Integrated pack/link/whitespace checks and bounded fresh-context instruction-use review, with actual outcomes and limits recorded. | Coordinator / independent reviewers; Python standard library and read-only review. |

The shared [feature reference](../skills/implementation/implement-rust/references/rust-1.100-contracts.md)
is routed from Rust implementation/contracts and the skill index. The
[lint reference](../skills/testing/references/rust-1.100-lints.md) is routed from
static QA and Cargo operations. Preserve existing task ownership and native,
fuzz, storage, UI and post-V1 formal holds. No product source, dependency graph,
toolchain, Cargo policy or checker implementation is changed by this slice.

### Completed instruction and package checks

The nine guidance/routing/source files were frozen with SHA-256
`e5463294601a726d9342171513914864e3f7a2ad64e491c361839347eb862a71`
over their sorted path-to-SHA-256 map (compact JSON); this evidence record is
excluded to avoid a self-referential digest. The instruction-use exercise input
has SHA-256 `fabc166e66e5efabda9c76e421702c2164be387c3490b6d0cccc99955fc7cae4`.

- The inspected standard-library-only package checker ran as
  `env -i PATH=/usr/bin:/bin LANG=C.UTF-8 python3 -I -B .agents/skills/scripts/check_skills.py`:
  **PASS, 66 skills**, metadata, UI prompts, local links and inventories.
- A separate check of all ten changed Markdown files resolved **280 local
  links/anchors**, including explicit HTML anchors; no errors. The no-index Git
  whitespace check emitted no diagnostics (exit 1 denotes differing trees).
  Checker implementation, inventories and metadata schemas were unchanged.
- A fresh independent reviewer inspected the complete diff, current call sites
  and immutable upstream APIs/lints: **READY**, no required corrections. That
  reviewer saw no instruction-use exercise or grader inputs and executed no code.
- One separate fresh-context agent used the three updated Rust/contracts/static-QA
  skills on six groups of proposed changes. It received requirements and raw
  fragments without the coordinator's expected dispositions or earlier reviews.
  Its source-review answers matched the preselected semantic controls below.

| Exercise group | Observed disposition |
| --- | --- |
| Reentrant publication | Rejected guard-before-acquisition and publication-before-release; preserved publication after ordinary work errors and identified the separate concurrent-caller assumption. |
| Parsing | Retained mandatory-prefix rejection; accepted optional single-suffix removal with raw checks. |
| Construction | Accepted bounded fixed-slot `from_fn`; retained typed allocation refusal for receive storage. |
| Shared provenance | Retained `Arc::clone` for the required same-allocation check; rejected mapped equal-looking replacement. |
| End states | Preserved successful Stop and fallible shutdown; treated `Infallible` to `!` as spelling only. |
| Manifest/diagnostics | Rejected Cargo `all`, inheritance opt-outs, dev-dependency coverage overclaim and disabled feature activation; retained coordinated named-rule adoption and existing Clippy selection. |

These are instruction-use regression examples derived from the reviewed failure
classes, not unseen holdouts or an old/new comparison. One successful source-review
exercise proves only those dispositions; no statistical improvement is claimed.
Raw task/report material is transient outside the maintained pack; this record
retains the source identities, actual scope, outcomes and limitations. Final
publication must preserve the nine reviewed guidance bytes and verify the remote
commit's ten-file scope; the publication commit supplies the durable final identity.
SKQ-R100-1 through SKQ-R100-3 are complete for instruction/package scope. No Rust
compilation, native execution, future refactor or release qualification occurred.

## Rust API selection and compact skills — 14 November 2026

David approved an explicit strongest-applicable-contract rule and requested
caveman-compress for the affected skills. Base: `d2c2909a0fe43eeed70c54c1e845779246a6d948`,
tree `457e5a7cd3cf717b733808d50d660a1701206ff6`; all 2,084 snapshot blobs matched
their Git object hashes before edits. Keep the rule in
[Implement Rust](../skills/implementation/implement-rust/SKILL.md), routed from
[Rust contracts](../skills/implementation/implement-rust-contracts/SKILL.md) and
[contract enforcement](../skills/implementation/implement-rust-contracts/references/contract-enforcement.md).
Compress those three files and the existing
[Rust 1.100 reference](../skills/implementation/implement-rust/references/rust-1.100-contracts.md).

| Acceptance | Required result | Owner / evidence |
| --- | --- | --- |
| SKQ-API-1 | Stable/admitted API, method and representation enforce strongest applicable guarantees; preserve legitimate inputs, failure behavior and ownership. Justify necessary weaker forms and identify remaining enforcement; avoid invented restrictions. | Coordinator; approved rule and routing review. |
| SKQ-API-2 | Shorter prose preserves every rule, condition, exception and protected syntax; names, headings, examples, links and metadata remain intact. | Two scoped editors; frozen uncompressed inputs, caveman validator and independent semantic judge. |
| SKQ-API-3 | Final skill pack and changed-file scope pass; publish without overwriting concurrent work. | Coordinator; package/link/whitespace checks and verified remote tree. |

The approved rule/routing additions were frozen before compression: four files,
55,896 bytes and 6,530 whitespace-delimited words. Verified originals stay outside
the skill tree. Compression measurements compare against that updated baseline,
not against the earlier files lacking the new policy. Product Rust, Cargo policy,
dependencies, checker implementations, imported inventories and execution holds
remain outside this instruction-only slice. Validation results follow below.

### Compression and validation results

Final four-file guidance: **54,580 bytes / 6,220 words**, reductions of 1,316 bytes
(2.35%) and 310 words (4.75%) against the updated uncompressed baseline. Compared
with the published files before the new rule, net reduction is 282 bytes and
184 words. These are bytes/whitespace-delimited words, not model-token counts or
measured agent-performance improvements.

The sorted path-to-SHA-256 map (compact JSON) has SHA-256
`ded46fa4927bd3791bfbd5af20990f7ed6c3cbebee6aeb4699ee4114f4b8d4f6`;
this evidence record is excluded. All four final caveman validations pass with
zero errors/warnings, preserving metadata, headings, code spans/blocks, numeric
tokens, links and table structure. The contract editor restored one path-like
prose token's capitalization and potentially ambiguous shortening within two
targeted repair passes. The other pair passed on first validation.

The unchanged package checker passes **66 skills**, including metadata, UI
prompts, local links and inventories. The no-index whitespace check emits no
diagnostics; exit 1 denotes differing trees. All **45 local links/anchors** in
this plan resolve, including explicit HTML anchors. The complete candidate has
exactly the four guidance files plus this existing record changed, no added or
deleted paths; the frozen guidance remains unchanged.

A fresh independent judge read every approved input, complete candidate and diff:
**READY**, no lost requirements, new operational ambiguities or corrective edits.
It independently compared protected syntax and structure and confirmed the same
frozen digest map. This is semantic-preservation review, not an upstream API
revalidation, agent-performance experiment or product test. SKQ-API-1 and
SKQ-API-2 are complete. The publisher must verify this five-file remote tree and
advance the unchanged base without force for SKQ-API-3; the publication commit
supplies final identity. No Rust compilation, native execution, formal job or
product-compliance claim follows from these instruction checks.

## Contract and integration hardening guidance — 14 November 2026

David requested applying the reviewed function/module hardening methods to the
appropriate skills and preparing a standalone Markdown handoff for his
implementation agent. Source baseline: `e72ad375d7c1d015c91c222ab9cf50dfe6470a29`,
tree `0c3434e3a2988e58738258600800f9e2c0ee7b12`; all 2,084 snapshot blobs matched
their Git object hashes before edits. This slice updates four existing guidance
files and this evidence record. Product implementation remains delegated.

| Guidance owner | Added enforcement emphasis |
| --- | --- |
| [Contract enforcement](../skills/implementation/implement-rust-contracts/references/contract-enforcement.md) | Preserve typed units through helpers and witnesses; bind admission and consumption to actual owners/values; retain historical facts without renewing authority; make semantic field additions force equality review; narrow worker kernels; represent combined termination/cleanup observations; refine phase-owned data only with a justified transition/custody map. |
| [Implement Rust](../skills/implementation/implement-rust/SKILL.md) | Route cross-module handoffs and equality-sensitive structural changes to the maintained contract rules. |
| [Contract QA](../skills/testing/qa-contract-tests/SKILL.md) | Challenge the intended production privacy scope, real producer/adapter/consumer composition, complete state oracles, wrong-but-well-typed inputs, and legitimate neighboring behavior. |
| [Execution evidence](../skills/implementation/implement-rust/references/execution-evidence.md) | Prove the actual feature-selected implementation and consumer ran; retain default coverage; distinguish local runner support from hosted invocation; check the integrated final candidate. |

These additions preserve stable/admitted API selection, required failure
semantics, intentional extension points, spent resources, unknown-effect custody,
and existing task ownership and execution holds. They do not prescribe blanket
validation annotations, typestate conversion, trait bans or all-features testing.
The handoff contains nine scoped work items with source evidence and acceptance
checks; conditional UI/ledger work and native/formal holds remain explicit. It is
a separate conversation deliverable, not another project qualification ledger.

### Compact guidance and package checks

The semantic additions were frozen before compression outside the loaded skill
tree: **49,496 bytes / 5,859 whitespace-delimited words**. Final guidance is
**48,747 bytes / 5,697 words**, removing 749 bytes and 162 words (2.77%). These
measurements compare the expanded and compact updated instructions; they are not
model-token counts or measurements of agent effectiveness.

The final ordered file-record array, serialized as compact JSON with sorted object
keys, has SHA-256
`9d8ccb980f00c8feb3fa0ef5fca417ca31ed357df2572e5797d6a94b46c9ec12`.
Records contain each guidance path, SHA-256, byte count and word count; this
evidence record is excluded. All four final caveman validations pass with zero
errors and warnings. Each editor used one targeted repair pass for path-like
prose tokens; protected syntax and material meaning were preserved.

The unchanged `check_skills.py` passes **66 skills**, covering metadata, UI
prompts, local links and inventories. The current skill-creator `quick_validate.py`
passes the three affected skill packages. A fresh independent judge compared all
four final files with their expanded inputs and published baseline, checked the
shared contracts and routing, and verified the frozen hashes: **READY**, with no
material required correction. This was source/semantic review, not execution of
product code.

### Fresh instruction-use exercise and handoff review

A separate fresh-context reviewer received only the updated skills and three raw
synthetic review cases, without the coordinator's intended answers, earlier
conversation or the independent judge's notes. Its source-review output correctly
identified the following bounded controls:

| Case | Observed disposition |
| --- | --- |
| New authority field omitted from manual equality | Required explicit field comparison and exhaustive patterns; rejected direct derived equality where it would lose required floating-point bit semantics; retained independent effect observations and a legal control. |
| Broad worker helper and an external E0603 fixture | Distinguished outer-module privacy from production sibling access; required one private kernel, narrow test forwarding and a negative caller at the intended production scope. |
| Optional implementation omitted by default CI | Required separate default and admitted feature rows, actual implementation/consumer selection and real hosted job execution; rejected zero-job startup failure as execution evidence and blanket all-features replacement. |

The exercise involved no compilation or test execution. It checks those three
instruction-use examples only; it is not an unseen holdout, old/new comparison,
statistical evaluation or measured defect-reduction claim. An additional
independent reviewer checked the complete handoff against current source and
owners: **GO**, no material revision required.

Final publication must preserve the four frozen guidance files, verify exactly
these files plus this record in the remote diff, and advance the unchanged base
without force. The resulting commit supplies the durable publication identity.
Product Rust, manifests, lockfiles, CI configuration and checker implementations
are unchanged. No Rust build, product test, native probe, formal job or release
qualification was executed by this guidance task.

## Explicit-contract instruction continuation — 14 November 2026

David accepted the targeted follow-up methods and requested updating the skills
and appropriate documentation. The repository advanced before this edit to
`9cbdc249e8cf43aa5399386a8a491d183f3d650d`, tree
`032b544277c45d828d49ded06f889dda1b5ec3f9`. All 2,109 snapshot blobs matched their
Git object hashes before editing. Three files above the contents endpoint's
inline limit were fetched through their actual blob objects and verified; an
empty contents response was not accepted as source. The connector snapshot has
no local Git index, so this record makes no local staged-tree claim.

This authorized documentation slice modifies five existing guidance files,
the development-hardening policy, development-plan routing, the existing Engine
handoff and this record: nine existing Markdown files, with no new repository
paths or product/configuration changes. The separate implementation handoff keeps
its [existing identity](https://chatgpt.com/library?file_id=libfile_3efc95be08ac8191a4e8400df7321194&account_id=personal)
and is updated for current H01–H09 status plus scoped H10–H16.

| Guidance owner | Refinement |
| --- | --- |
| [Rust entry](../skills/implementation/implement-rust/SKILL.md) and [contract enforcement](../skills/implementation/implement-rust-contracts/references/contract-enforcement.md) | Important outcome types across wrappers; deliberately absent capabilities at the actual owner; fresh sequential observations; conditional narrow admission leaves. |
| [Contract testing](../skills/testing/qa-contract-tests/SKILL.md) | Intended diagnostic plus legal consumer; separate trait controls without incidental masking; meaningful observations across transitions. |
| [Independent review](../skills/testing/qa-independent-review/SKILL.md) | Accepted-baseline comparison of verification meaning and review of new/widened lint suppressions, preserving legitimate rebinding and scoped generated-code exceptions. |
| [Role API restrictions](../skills/testing/references/role-api-restrictions.md) | The two elapsed methods as indirect current-clock observations; independent supplied-timestamp refusals, explicit-input and permitted-adapter neighbors. |

The [canonical follow-up](../../tasks/engine-transport-pilot.md#explicit-contract-prevention-follow-up--14-november-2026)
keeps H10–H13 targeted to existing owners. Suppression review applies now;
automated admission, the retry seam and FitPoint leaf move remain conditional at
their next owner edits. No current caller defect, implemented elapsed ban or new
product test is claimed. Current task records supersede the old handoff's blanket
native stop: bounded Core/Engine main-Windows tests are authorized, with all
stated system-effect exclusions and unrelated holds retained. H08's Actions
trust proposal remains pending; H09 source routing is implemented, hosted
acceptance open. This slice changes no product stage-only instruction.

### Compression, independent review and checks

Full expanded intended files were frozen outside the auto-loaded tree before
in-place caveman compression. Final totals are **62,684 → 61,222 bytes** and
**7,437 → 7,154 words**: 283 fewer words (about 3.8%), not a tokenizer measurement
or reduction relative to the smaller pre-update policy. All five final validator
pairs pass with zero errors and warnings. Frontmatter, protected code, identifiers,
links, headings and structural invariants are retained.

The first implementation compression check produced prose-path classification
warnings, repaired locally. An independent full semantic review then required
two scope repairs: preserve the prohibition on changing real transition semantics,
and retain the judgment that a descendant-construction risk must warrant a
stronger leaf boundary. Both were repaired within the bounded compression process,
revalidated against the unchanged expanded inputs and independently rechecked.
Final semantic disposition: **READY**, no remaining required repairs.

Final guidance SHA-256 identities:

| File, relative to `.agents/skills/` | SHA-256 |
| --- | --- |
| `implementation/implement-rust-contracts/references/contract-enforcement.md` | `4b3430b40375be96713df1beca49ea2ccab86e84048b4150e5ba49264eef9830` |
| `implementation/implement-rust/SKILL.md` | `1eaf52ff7e8f9d6638cecb1fcba0731412724b8ea33240af081c1c3d60bf2016` |
| `testing/qa-contract-tests/SKILL.md` | `710d08dc4cb7315070e831829d213e768dbcf2a638fcd5dbe9a9ae82193ae02e` |
| `testing/qa-independent-review/SKILL.md` | `3939b5aa598cc2b5b210288bf289b0600e887078b2fd2f5d76dc4193f221e0dd` |
| `testing/references/role-api-restrictions.md` | `6efa179d31b4358f8c0232b837328f84c8be33f683202702b3e529395b0e4be0` |

The package checker passes **66 skills**, including metadata, UI prompts, local
links and inventories. Skill-creator validation passes all four changed entrypoint
packages. An earlier author-side package check overlapped a canonical-document
write and reported a missing unchanged §9.11 anchor; the settled integrated check
passes without changing that anchor or checker. No checker implementation or
inventory contract changed, so no new checker regression campaign was required.
All 778 local links/anchors across the three changed canonical documents and
this existing record resolve. No root `docs/SHA256SUMS.txt` is present; existing
archived design-bundle manifests cover none of these changed documents.

A fresh-context instruction-use reviewer received four raw synthetic cases and
the skills, without the coordinator's expected diagnoses or other review notes.
It correctly distinguished the discarded wrapper outcome, masked combined/outer
trait fixtures, an elapsed fixture masked by forbidden `now`, and acceptance
weakening disguised as hash rebinding. It retained legitimate copied observations,
current correct types, explicit-input/adapter behavior and a genuine hash-only
neighbor. This was source review, not executed compiler evidence. The exercise
used the initial compact candidate; the subsequent two scope-wording repairs
were independently reviewed and did not change those case mechanisms. These
four practice cases are not an unseen holdout, old/new comparison, statistical
evaluation or measured reduction in agent defects.

A separate source-based document judge reviewed the full revised handoff and
canonical additions: **READY**, no required repairs. Its optional conditional-
seam wording was made uniform locally. Current-source and owner reconciliation
retains scoped historical product identities, pending H08/H09 hosted acceptance,
conditional work and current native boundaries. Final delivery replaces the
handoff's publication placeholder with the verified commit and pins its new
guidance links to that same commit.

Before publication, verify the exact nine-file remote diff, unchanged product,
configurations and historical receipts, current branch head and final guidance
hashes; advance the expected parent without force. The resulting commit supplies
the publication identity. No Rust compilation, product test, native execution,
formal job, CI settings write or release qualification was performed by this
instruction/documentation task.

## Generated-testing tool skills — 15 November 2026

David requested parallel authorship/review, current MCP-backed tool research,
new or adjusted skills, Caveman compression and publication to `main`. This
documentation slice started from clean local and remote commit
`bb90f0c5eee4e356fe1391f38d241b7c47a48e3e`. Another agent's reported uncommitted
product fixes were not present in this checkout; their correctness is not
established by this work.

Extended four existing workflows and added three conditional references; the
inventory remains 66 skills. The property workflow's UI metadata now includes
Python admission. Root, documentation and testing routers point to existing
owners; no parallel skill or task hierarchy was introduced.

| Owner | Added method |
| --- | --- |
| [Lifecycle QA](../skills/testing/qa-state-concurrency-lifecycle/SKILL.md) | [Shuttle](../skills/testing/references/shuttle-concurrency.md): instrument actual production synchronization, retain schedule replay, verify healthy/fault controls and corresponding real-Tokio scenarios. |
| [Model QA](../skills/testing/qa-model-based-testing/SKILL.md) | [proptest-state-machine](../skills/testing/references/proptest-state-machines.md): independent sequential oracle, explicit invariants, deliberate rejected commands, fresh shrinking and concrete histories. |
| [Property QA](../skills/testing/qa-property-based-testing/SKILL.md) | [Hypothesis](../skills/testing/references/hypothesis-admission.md): real physical receipts, valid integrity for semantic-negative cases, independently specified rosters and refusal before protected effects. |
| [Independent review](../skills/testing/qa-independent-review/SKILL.md) | Actual delivered actions, modeled primitives, fault sensitivity, concrete replay, candidate identity and honest runtime/native gaps. |

Two author agents researched separate tool families; an integration reviewer
checked existing owners, metadata and policy. A separate primary-source reviewer
verified APIs and limitations. [Research provenance](../skills/testing/SOURCES.md#generated-histories-schedules-and-admission-readers--15-november-2026)
records Context7 and official GitHub/documentation evidence. Source review caught
the difference between Shuttle's persistence directory and its emitted replay
file; integration corrected it before compression. It also retained explicit
time-stub, atomic-ordering and failure-teardown limits. Current upstream versions
are observations, not selected package graphs.

The shared Rust guide now routes the shipping toolchain to current `TOOLING.md`
instead of repeating stale 1.99.1. The model leaf's mixed Loom/Kani recipe now
separates current nonformal selection from post-V1 formal resumption. Configured
tooling explicitly exposes no invented Shuttle/Proptest/Hypothesis CLI flags.
No dependencies, product code, admission policies, execution holds or acceptance
thresholds changed; current task permissions remain authoritative.

### Compression and verification

Nine complete expanded workflow/reference files were byte-verified and frozen
outside the autoloaded tree before compression. Frozen manifest SHA-256:
`83c0116310821bde6292361ae7ad07668f8cd9148c7bcfc3101080872fbe4d8c`.
Final totals: **67,878 → 66,486 bytes**, **7,839 → 7,517 words**. The three new
references account for **2,264 → 2,012 words**. These are byte/word measurements,
not token counts, savings relative to the smaller previous repository, or an
agent-performance improvement claim.

All nine Caveman validator pairs pass with zero errors and warnings. Repairs
were limited to path-token punctuation, accidental new slash compounds and one
grammar correction; no file needed more than two repair passes. Protected syntax, headings, links,
numeric/version tokens and list/table structure match the frozen intended inputs.

Package validation passes **66 skills**, including metadata, UI prompts, local
links and inventories. No checker implementation or covered inventory contract
changed, so no checker regression campaign was required. Root/documentation
routing checks resolve **489 local links/anchors**, including the existing
explicit HTML WinGet anchor; all **63** local links/anchors in this existing task
record also resolve. No root `docs/SHA256SUMS.txt` is present.

Independent semantic review: **READY**, no required repairs. The reviewer checked
all nine complete compression deltas against verified originals, current policy,
tool selection and routing, then reviewed this record's scope and measurements.
The final grammar-only verb correction also passes the original-pair validator.

Two fresh agents received raw scenarios and current guidance without coordinator
diagnoses or grading criteria. Both completed read-only instruction-use exercises:

| Scenario | Observed selection and reasoning |
| --- | --- |
| Two-slot refresh cache, cancellation, generation replacement; proposed 1,000-schedule qualification | Selected lifecycle/model guidance; required actual permit custody, publication-boundary orderings, stale-result refusal, useful recovery and healthy/fault controls. Distinguished sampled schedules, replay, real-runtime cases and native evidence; rejected blanket lifecycle qualification. |
| Reservation ledger with invalid commands filtered out; seed-only failures; Python report reader | Selected model/property guidance; required actual invalid requests, unchanged balances, independent per-step comparisons and concrete fresh-state replay. Chose deterministic physical report fixtures while framework admission was unavailable; separated semantic corruption from hash corruption. |

These are observed instruction-use exercises, not executed product tests, unseen
holdout results, an old/new comparison or measured improvement in agent behavior.
The reviewers did not install dependencies, modify product source or run campaigns.

Before publication, verify the complete intended index, pack and changed-document
links, whitespace and unchanged product/configuration paths; reconcile remote
`main` without force. The commit containing this record supplies its publication
identity; final remote verification belongs to delivery.

This slice installs no tool and executes no Rust compilation, product test,
schedule campaign, property campaign, native Windows or formal job. Product
harness adoption and qualification remain with the existing task owners.

## Extensive tool-reference reread — 15 November 2026

David requested another upstream-documentation review and sufficiently extensive
references for another AI to choose and implement the methods. This follow-up
starts from clean local/remote `main` at
`45b0ba8a28a74b5ff47eede89b47825deb94ae3f`. It continues the authorized skill
publication workflow; no product repair or framework adoption is included.

Three authors separately reread Shuttle, Proptest and Hypothesis documentation
and pinned implementation through MCPs. A fourth reviewer independently checked
the full manuals against primary source and the actual Python receiving boundary.
[Research provenance](../skills/testing/SOURCES.md#extended-implementation-manuals--second-review-15-november-2026)
records observed versions, source discrepancies and the documentation-only limit.

### Delivered instructional scope

Added a shared selection guide, expanded the three references and linked them
from four existing skills and existing catalog/tooling/documentation routers.
The inventory remains 66 skills; no extra overlapping entrypoint is introduced.

| Manual | Prior words / lines | Delivered words / lines | Added practical guidance |
| --- | ---: | ---: | --- |
| [Selection](../skills/testing/references/generated-testing-selection.md) | New | 2,298 / 193 | Defect-to-tool decisions, actual NevroTick source owners, bounded pilot, driver/oracle/observer responsibilities, combined generation and scheduling, result classification and replay evidence. |
| [Shuttle](../skills/testing/references/shuttle-concurrency.md) | 724 / 104 | 3,162 / 386 | Actual synchronization and wrapper integration, feature topology, scheduler API/bounds, complete educational healthy/fault example, persistence/replay, adapter limits, real-Tokio counterpart and troubleshooting. |
| [Proptest](../skills/testing/references/proptest-state-machines.md) | 613 / 93 | 2,777 / 385 | Ordinary properties versus histories, dependent strategies, model/SUT trait lifecycle, complete FIFO example and fixed witness, effective configuration, execution, shrinking and concrete replay. |
| [Hypothesis](../skills/testing/references/hypothesis-admission.md) | 675 / 92 | 3,262 / 427 | Input versus stateful choice, complete physical-file property targeting the current raw reader, full semantic-admission route, effective profiles/settings, fixture lifetime, runner selection, replay and diagnosis. |

Counts use whitespace-delimited words and physical lines, including code and
source links; they are not model-token or instruction-effectiveness measurements.
The four manuals total 11,499 words after conservative compression. Entry skills
remain short and route to the selected manual through progressive disclosure.

The reread corrected material operational assumptions:

- Shuttle wrapper aliases do not instrument all dependencies or original-Tokio
  exports. Scheduler bounds, random-seed overrides, time stubs and configured
  replay need separate inspection; a run count supplies no completeness claim.
- Proptest macros contextualize explicit settings again, so ambient variables
  can override them. Actual state-machine precondition rejection uses the local
  counter despite contrary trait prose. A direct concrete `test_sequential`
  invocation supplies no outer Proptest timeout supervision.
- Hypothesis state-machine test defaults differ from ordinary tests. Decorator
  seeds override derandomization, while the pytest CLI seed follows it; both
  example settings therefore need an explicit replay choice. The stateful
  adapter forwards reproduction attributes without forwarding decorated settings.
- Fresh physical fixtures, valid integrity for semantic-negative cases, exact
  independent rosters and actual refusal-before-effect observation remain
  distinct from raw JSON shape checking. The worked reader example claims only
  its raw-boundary scope and omits runtime qualification and artifact persistence.

### Compression and review evidence

Nine complete accepted originals were byte-verified outside the autoloaded tree.
Original manifest SHA-256:
`b6e23325c0f9e4af824dc6b339f2ab6b932906839f5d40ae7b8a58e41048e1d8`.
The light Caveman pass reduced **138,674 → 137,378 bytes** and
**15,988 → 15,720 words**, preserving extensive implementation detail.
All nine validator pairs pass with zero errors and warnings. No file required
more than one targeted repair pass. Code blocks/whitespace, inline code,
front matter, headings, links, numeric/version tokens and list/table structure
match their frozen intended originals.

Independent source review: **READY** after repairing the Hypothesis seed
precedence and stateful database nuance. Independent post-compression review:
**READY**, with no semantic loss found. A provenance sentence was also corrected
to identify the intentionally faulty counter implementation; its independent
assertions are unchanged. Package validation passes **66 skills**. The Python
example passes syntax-only AST parsing; Rust examples were source/API checked
but not compiled or executed.

A fresh agent received three raw synthetic proposals and current guidance,
without author/reviewer notes or expected diagnoses. Its read-only exercise
produced these practical choices:

| Proposal | Observed instructional result |
| --- | --- |
| Rust reservation histories with skipped invalid commands, production-reducer expectations, seed-only retention, ambient zero cases and direct replay | Required independent state/effect expectations, actual refused commands, effective nonzero settings, concrete original/minimized histories and an external replay deadline. Distinguished sequential coverage from scheduling. |
| Python receipt mutation, stale parent digest, broad exception handling, shared fixture and CLI-seeded replay | Selected a physical-input pilot with recomputed integrity, intended semantic refusal and forbidden-effect observation; required fresh per-invocation fixtures, correct seed precedence and explicit later state-machine settings. |
| Shuttle integration-test alias with library test-cfg gating, direct std synchronization, networking and changed replay bounds | Required actual library instrumentation and controlled ports, bounded executed schedules, original replay configuration and real-Tokio counterparts; rejected Windows/elapsed-time certification from sampled schedules. |

This is an observed practice exercise, not an unseen holdout, old/new comparison,
measured defect reduction or executed product test. Authors and reviewers made
no dependency installation, product-source change or campaign execution.

Before incoming-main reconciliation, changed-document validation passed 772 local
links/anchors, 33 reference-style links, balanced code fences and one Python
example's syntax across 14 files.

During publication preparation, remote `main` advanced to
`546e66435788ae13a6f7dcf10854e7dde784ee04`, adding flow/invariant-audit guidance.
A three-way reconciliation retained all incoming work and this slice's selection
hooks. The testing catalog keeps the new flow-audit route alongside the extensive
manual routes; both overlapping skill leaves retain the incoming bodies plus
only this slice's selection links. The four manuals remain byte-identical to the
reviewed candidate. No product files changed in the intervening commit.
Independent integration review: **READY**; removing only the added hooks restores
both incoming skill leaves byte-for-byte, and all incoming audit routes remain.

The two integrated leaf originals were re-frozen outside the autoloaded tree
before reapplying only their small prose compression. Reconciled nine-file
manifest SHA-256:
`4074bb4fbe401492bdee024bc78a690d83029c19e5e48f841c1cdaa097200352`.
All nine final pairs pass without errors/warnings: **138,098 → 136,802 bytes**,
**15,822 → 15,554 words**. The earlier manifest remains preserved; the difference
between sets comes from the incoming skill bodies, not removed manual detail.

Before publication, recheck these gates and whitespace against the complete
intended index, materializing and verifying every tracked path/mode/content.
No checker or inventory contract
changed, so no checker regression campaign is required. Advance the verified
remote parent without force; the containing commit supplies publication identity.
Existing admission policies, runtime/native obligations and post-V1 formal
deferral remain with their current owners. Another agent's unseen uncommitted
product repair is outside this documentation verdict.

## Missing-framework setup instructions — 16 November 2026

David asked whether the skills precisely cover method selection, defect classes
and installation when unavailable. Audit of published `17db1f1` confirmed concrete
selection/failure maps, but installation preparation was only partly operational.
This documentation follow-up starts from clean local/remote
`17db1f123c5bccba6f92d04d1798eefa16916d35` and continues authorized publication.

Added [generated-testing setup](../skills/testing/references/generated-testing-setup.md),
linked from the three owning skills, selection guide, tool manuals and existing
catalog/tooling routes. Its 304 lines / 2,159 whitespace-delimited words cover:

- Missing selected payload versus incomplete admission, new adoption, absent
  compiler/interpreter and a specifically held run. Existing task authorization
  continues without a duplicate permission request; every affected hold remains.
- Rust library declarations, ordinary Proptest versus history-only dependencies,
  Shuttle production-library instrumentation, actual guarded graph resolution,
  archive acquisition and exact verifier dependency/feature rows.
- Isolated Python setup in Bash and PowerShell, exact interpreter/pip discovery,
  a wheel-only proposal, reviewed transitive hash closure, bounded acquisition,
  offline installation and selected plugin/control readiness.
- Declared/resolved/acquired/installed, compiled/imported, discovered, controls,
  production execution and replay as separate observed stages.

Repository/authority and separate Rust/Python source reviewers checked the actual
instructions. Primary metadata confirmed Hypothesis 6.170.15 requires Python
3.11+ and includes a native extension with a Maturin source-build backend; the
recipe therefore requires compatible wheels instead of a silent source-build
fallback. The pip report remains proposal evidence, not a lock or approval.
The scoped mypy environment, Cargo cooldown and existing six analysis selectors
remain unchanged. [Source provenance](../skills/testing/SOURCES.md#missing-framework-setup--16-november-2026)
records official references and the absence of runtime evidence.

One shared held-run sentence was tightened during independent review: only
separately permitted tests continue, and all affected held results stay incomplete.
No new installer, dependency graph, global Python policy or approval gate was added.

Nine complete intended originals were byte-verified outside the autoloaded tree;
manifest SHA-256:
`50cf9d8355ad59bf5c66ebd62f0e5a522e692fa7f1131b3141012c89709d1eea`.
Light Caveman compression preserved all command/code blocks, headings, links,
front matter, numeric/version tokens and list/table structure. All nine pairs
pass without errors or warnings: **151,697 → 151,525 bytes** and
**17,376 → 17,346 words**. These counts include the complete touched references;
they are not model-token measurements or an agent-performance comparison.

Independent post-compression review: **READY**, with no meaning loss or remaining
repair. Four source-based walkthroughs retained the intended behavior for already
authorized missing Shuttle, ordinary Proptest without a history dependency,
Hypothesis metadata present without its optional CLI, and held native execution.
These are instruction conclusions, not a fresh blind evaluation or runtime result.

The 66-skill package check and whitespace check pass. Before publication, validate
links/anchors, reference definitions, fences, Python/TOML examples and shell syntax
against the complete materialized index; verify every tracked blob/mode and exact
remote parent without force. PowerShell recipes are source-reviewed, not executed.
No checker or inventory implementation changed, so no checker regression campaign
is needed. This task installs no framework and runs no product, Rust, Hypothesis,
native Windows or formal campaign. The containing commit supplies publication
identity; real host setup remains an explicitly observed implementation step.

## Audit-method selection and status pointers — 15 November 2026

David authorized implementation of the four-file research/judge recommendation,
then commit/push to remote `main`. Clean local `546e664` fast-forwarded to
`17db1f123c5bccba6f92d04d1798eefa16916d35` before editing. The incoming generated-
testing manuals, selection guide and skill hooks are retained. This slice owns
documentation and instruction review, continuing applicable CHECK-19 tooling
and CHECK-25 invariant questions, with CHECK-24 exact-candidate evidence review;
it does not take over the Core/Engine work.

During publication preparation, remote `main` advanced to
`f06d57b0aba4ce1072dcedaff4b1b275dda32d71`. Fast-forward integration retains its
complete missing-framework setup guidance and plan entry. The five reviewed
documentation/checksum files remain byte-identical; the practice agent's actual
instruction inputs also remain unchanged. The incoming setup route preserves
current task authority; this documentation slice selects no framework setup.

The [flow-audit reference](../skills/testing/references/flow-audit.md) now selects
direct invariant review, local/global propagation analysis or deterministic
actual-consumer histories by the remaining question. It links the existing
generated-test selector for a concrete history/schedule gap and requires a finite
query/model-development stop with unresolved edges and owners retained. Existing
required checkpoints and gates remain authoritative.

The [CodeQL reference](../skills/testing/references/codeql-data-flow.md) documents
the already implemented `--finalize-database`, separates local and completed cloud
profiles, and attaches query-specific evidence to the existing flow item instead
of requiring a second ledger. [TOOLING.md](../../TOOLING.md) and the
[portable bundle README](../../tools/codeql-audit/README.md) point to the
[completed 15 November checkpoint](../../tasks/codeql-cloud-handoff.md#cloud-refresh-and-completed-scan--15-november-2026).
That scan remains bound to `bb90f0c` / CLI 2.27.4 / Rust library 0.2.25. The local
2.27.3 / 0.2.24 profile and original `bd1f7c4` bundle retain their historical
scope/failures; neither supplies fresh qualification for a changed candidate.

The bundle checksum list covers its README. Only that row was refreshed; all
other 13 entries and actual query, expectation, pack/lock and evidence bytes are
unchanged. All 14 bundle checksum checks pass. Package validation passes 66 skills.
Independent review of the frozen five-file documentation/checksum candidate is
READY with no required repairs. A pre-freeze checksum read overlapped editing
and observed the then-old README digest; the final frozen manifest passes.

One fresh-context read-only practice set checked three requests against a private
expected-outcome record. The agent selected direct unit review with a concrete
bad/healthy neighbor, stopped incomplete model work at its expired budget, and
attached query evidence without transferring historical results to a new
candidate or Windows runtime. All three satisfy the source-only grading criteria.
Two initially incorrect reference-path reads were recovered through the skill's
actual links. No grader exposure or prohibited execution was reported. This is
instruction-use evidence, not an old/new comparison, unseen holdout result or
measured improvement in efficiency or detection.

The requirements-first oracle handoff remains an **unexecuted proposal**: one
actual consumer owner, four healthy/fault variants, two arms retaining the actual
current skills/checks, with only the extra oracle handoff in the treatment arm.
Any selected comparison must count preparation, oracle, reviewer, repair and
tooling costs within a predeclared aggregate budget; the judge proposed eight
investigator-hours. No pilot recipe, dependency or new execution lane is adopted.

Machine-local originals, frozen inputs, review and practice outputs are under
`/workspace/.nevrotick-cloud/audit-docs-implementation-20261115-v1/`; the prior
four-role research/judgment remains under `audit-method-research-20261115-v1`.
Before publication, verify the complete intended index, package, changed-document
links, bundle checksums and whitespace. The containing commit supplies publication
identity; advance the remote parent without force. This slice changes no product,
runner, query, acceptance threshold, verification policy or execution hold and
runs no Rust/product/CodeQL/native/formal/fuzz campaign. Post-V1 formal deferral
and current owner-specific 90%/95% obligations remain unchanged.

## Follow-up multi-agent skill audit — 16 November 2026

David requested another audit of the skills. Started from clean local/remote
`f06d57b0aba4ce1072dcedaff4b1b275dda32d71`. Three read-only reviewers independently
covered Rust/concurrency APIs, Python/package setup, and repository workflow/
instruction routing. A fourth reviewer judged the resulting semantic candidate.
Scope: the recent property, model, lifecycle, data-flow and independent-review
routes, their generated-testing and CodeQL references, catalogs and authority.
This was not an exhaustive audit of every skill or product implementation.

| Finding | Resolution and evidence limit |
| --- | --- |
| Medium: flow review unconditionally withheld every confirmed-defect label without executable reproduction | Permit a source-confirmed finding only with a concrete admitted case, complete reachable source path, independent violated contract and resolved relevant assumptions. Preserve open leads, required unavailable checks and the distinction from executed host/native reproduction. This corrects a classification rule; no measured defect-detection improvement is claimed. |
| Low: native Windows setup led toward a concrete reader example with Unix-only dependencies | Label the Engine-reader example for the admitted Linux/WSL interpreter; cross-link host selection from setup. Trace its unconditional `resource` import and POSIX file-opening controls. Windows setup remains for Windows-compatible consumers; underlying reader protections are unchanged. |
| Optional completeness: CodeQL argument summary omitted existing finalization | Link `--finalize-database` to the current retained-database controls, preserving same-source custody and all execution holds. No launcher or policy change. |

The Rust reviewer found no substantiated material defect in the assigned API,
instrumentation, model lifecycle, effective-setting, replay or setup claims.
Python review likewise retained the pinned settings/seed/stateful/plugin behavior,
native-wheel requirements, transitive hash closure and separate network isolation.
These are source-review conclusions, not successful installations or executed
examples. [Source provenance](../skills/testing/SOURCES.md#follow-up-skill-audit--16-november-2026)
records the corrected local call chains and official platform documentation.

The independent judge returned **READY** on the four-reference semantic candidate:
source confirmation creates no execution credit; the host qualification changes
no product-support policy; finalization remains under existing restrictions.
Three workflow walkthroughs separately checked source-only review, integrity-valid
Python receipt faults and cancellation/generation changes under a native hold.
They are instruction reasoning, not executed tests.

A fresh-context agent then reviewed an owned synthetic source fixture using the
revised guidance, without the coordinator's findings, plan or expected answers.
It identified the stale-epoch append as source-confirmed with a concrete case,
retained the equality-checked route as a valid neighbor, and left completion in an
unavailable worker adapter unresolved. It claimed no execution. This is one
practice case with an independently specified contract and grader, not a measured
old/new comparison or a general reliability result. Shared filesystem access is
not an isolation boundary; supplied inputs and grader were separate. Its actual
guidance exposure and source hashes remain in the owned audit evidence.
The agent's original read contains the pre-compression source-classification
paragraph. It did not hash instruction files, so the exercise is not a byte-bound
evaluation of the final compressed candidate; the final independent delta review
owns that semantic comparison.

Four intended reference originals were byte-verified outside the autoloaded tree.
Manifest SHA-256:
`5e8c23e74ac5d099ddcce9f9c39071a38b8de5343d085bddcd6a0f571760edf4`.
Light Caveman compression preserves the extensive instructions, all protected
syntax and structure: **68,905 → 68,876 bytes**, **7,909 → 7,902 words**.
All four validator pairs pass with zero errors/warnings. These are complete-file
byte/word counts, not model-token savings or evidence of improved agent behavior.

Before publication, independently review the final compression/provenance delta;
run the 66-skill package check, scoped link/anchor and example-syntax checks, and
whitespace check against the complete materialized index. Verify every tracked
blob/mode and the current remote parent without force. No checker or inventory
implementation changed, so no checker regression campaign is needed.

Linked-source inspection also observed that this base commit's development-evidence
reader checks detailed ordinary/optimized rosters only for the default graph;
EP1 ordinary/optimized lanes receive generic integrity/exit/output checks. This
is separate from the skill findings and was not behaviorally reproduced here.
Another agent's reported uncommitted repair is not visible in this checkout;
no claim is made about that worktree, and no product repair is included.

This audit installs no framework, changes no product source/dependency/policy,
and runs no Rust, Hypothesis, CodeQL, native Windows or formal campaign. Existing
execution holds and required product gates remain with their current owners.

During publication preparation, `main` advanced to
`3f0744fdc4b5985d71423f62f6dfd706a74cdff4`. Its audit-selection, single-ledger and
local/cloud-status refinements are retained, including the existing finalization
flag. Three-way integration preserves its task entry, TOOLING text and portable
bundle README/checksum byte-for-byte; this slice adds the finalization controls
link and source/platform corrections. The intervening commit changes no product
source, so the linked-reader observation keeps its stated base scope.

The two overlapping reference originals were re-frozen before the final light
compression. Reconciled four-file manifest SHA-256:
`0eed44d02a77adf71dae72da1b5e6064a1b55008271482c50cc543bdcfc5f298`.
The complete integrated references total **70,190 → 70,160 bytes** and
**8,057 → 8,050 words**. Recheck the final pairs and integrated candidate;
the earlier originals/validation remain preserved under their original scope.

## Post-publication CHECK mapping and reading order — 15 November 2026 (UTC)

David requested pulling current `main`, applying the post-publication judge's
corrections, then committing/pushing. Clean `3f0744f` fast-forwarded to
`901c23afd7e3c71f1dade0e2228c248f969f3605`. Its source-confirmation classification,
reader-platform guidance and retained-database controls remain unchanged.

Corrected the current flow-audit CHECK mapping and the earlier audit-method entry
in this log against [architecture §20.2](../../docs/windows-time-architecture.md#202-acceptance-catalog):
CHECK-19 covers applicable lint/SAST/discovery controls, CHECK-25 the relevant
decoder/construction/module invariants, CHECK-24 exact-candidate review/artifact
identity, and CHECK-22 accessibility. The
[cloud handoff](../../tasks/codeql-cloud-handoff.md) now clarifies inherited generic
analysis labels without rewriting dated results, source identities or receipts.
This label correction creates no accessibility or other execution credit.

The [data-flow skill](../skills/testing/qa-data-flow-analysis/SKILL.md) now loads
the testing contract and flow-method guide first. Its CodeQL manual is conditional
on selecting CodeQL; query authors still load the pinned Rust recipe and retain
all model, endpoint, sensitivity and evidence controls. This is progressive
reading order, not removal of a check or measured context/performance improvement.

Initial package validation passes 66 skills. Final publication checks use the
complete intended index, scoped local links/anchors, preserved protected syntax
and whitespace, plus source review of canonical IDs and retained incoming work.
No checker or inventory contract changed; no checker regression campaign or new
instruction-performance comparison is needed for these wording corrections.
The oracle-handoff pilot remains an unexecuted proposal. Current source owners,
90%/95% obligations, execution holds and post-V1 formal deferral are unchanged;
this slice runs no product/compiler/CodeQL/native/formal/fuzz job.

Machine-local originals and review/check records are under
`/workspace/.nevrotick-cloud/audit-label-routing-fix-20261115-v1/`. The containing
commit supplies publication identity; preserve hooks/signing and advance remote
`main` without force. Previously preserved work stashes remain outside this slice.

## Agent-authored Rust guidance judge — 18 November 2026

**Judge comprehension — proposed change:** this slice corrects examples that
conflict with the explicit-type instruction, clarifies the exact diagnostic
mechanisms agents can rely on, and repairs current-work navigation. One observed
result-accounting gap becomes bounded planned work at its existing owner.
Research is not a reason to rewrite product code or add another workflow.

**Judge comprehension — current system:** NevroTick selects Rust 1.100.0 and
already has contract, review, typing and harness guidance. Its completed source
checkpoints have candidate-specific scope; the current next product child is the
managed configuration/association revision supplier in development §7. Native,
production and release exits remain separate, public campaigns remain closed,
and formal work is deferred until after V1.

David requested external research, a repository comparison, a Context7/Rust
review and a separate final judge with publication authority. The coordinator
delivered all three completed read-only reports before this judge edited clean
`32e56be3efae69adf70dc349fbd2eb7d87fa8930`: `agent_coding_external_research`
(primary research), `agent_coding_repo_recheck` (docs/skills/source), and
`rust_1100_agent_guidance` (Context7 plus pinned upstream fallback). The judge
used a separate context, read the current owners and relevant source, and
independently fetched the compiler's Reference submodule and diagnostics/Clippy
sources. Research reports and judge review supply no product execution credit.

| Candidate | Judge disposition and basis |
| --- | --- |
| Explicit local types | **Accept:** annotate the era consumer and clone-control examples with their actual named types. Preserve the owner's rule, including its anonymous/opaque exception; inferability is no exemption. No annotation-count tests. |
| Current-work and compiler navigation | **Accept:** replace obsolete CLI-next imperatives with development §7; preserve completed CLI/V6 receipts. Point Lockbud's comparison to the selected shipping pin. Defer the bound `clippy.toml` comment to substantive admitted maintenance. |
| Diagnostic precision | **Accept:** distinguish type-level outcomes, trait method declarations, ineffective trait-impl placement, uninhabited-result exceptions and the separately denied Clippy discard lint. Named `expect` items are independent; a group needs only one member. No new lint policy or compiler pass. |
| Trait error hints | **Accept conditionally:** document optional hints only for existing traits/impls with demonstrated confusing diagnostics. No new trait abstraction or admission guarantee follows. |
| Required test identities | **Accept as planned work:** [the shared-verifier owner](../../tasks/build-optimization.md#shared-verifier-case-identity-follow-up--18-november-2026) gets qualified identities and missing/duplicate/substituted-result controls. Package-lane and stronger Engine roster checks already exist; no actual omitted run is established. |
| Outcome/privacy/directional mechanisms | **Already covered:** H10 owns `CloseOutcome`; H16 is specifically the S1.2 `FitPoint` assessment, not Engine `Config`. R3-C-01 owns directional-key review, and a private exclusive pair now exists. Keep actual producer/context checks; no demonstrated current swap or constructor bypass. |
| Coupled state, Python typing and plan view | **Defer broad work:** no malformed principal state was shown; preserve observed-but-consumed metadata. Typing may serve the bounded verifier seam through existing guidance. A plan view needs a concrete cost/use case; compilation is execution. No migration, new checker or competing result taxonomy. |
| Context-file and multi-agent prescriptions | **Already covered / refute overclaim:** existing skill evaluation and dispatch guidance accounts for independent outcomes, costs, bounded ownership and completed reviews. External benchmarks justify neither wholesale shortening nor a fixed agent count, and establish no NevroTick defect-reduction percentage. |

The external comparisons use [context-file evaluation v3](https://arxiv.org/html/2602.11988v3)
and [agent-scaling v3](https://arxiv.org/html/2512.08296v3); their benchmark and
architecture limits prevent universal prescriptions. Rust version qualification,
Context7 limitations and the immutable fallback are in the
[existing source register](../skills/implementation/SOURCES.md#rust-1100-contract-guidance--13-november-2026).
Source confirmation is distinct from future compiler controls and application
qualification. The 90%/95% gates, current §7 priority, execution holds and
post-V1 formal deferral remain unchanged.

This candidate passes the standard-library package checker for all **66 skills**,
the scoped check of **19 changed local links / 16 anchors**, and `git diff --check`.
Source comparison confirms the example types, selected toolchain, existing lint
denials and current §7 owner. No checker/inventory implementation changed, so no
checker regression campaign or product build is required. This slice executes no
Rust, native, fuzz, metric or formal job and changes no runtime/configuration bytes.

## Hardening review reconciliation — 18 November 2026

David authorized useful documentation/skill updates after the bounded hardening
review. Before editing, clean `main` advanced from `346432f` to
`5b3adb56c0953a07a0e4ecacd4fa206d9f4e03f1`. The earlier judge's next-child statement
retains its original snapshot. Current [development §7](../../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent)
and the [Engine task](../../tasks/engine-transport-pilot.md#checked-application-capture-span--18-november-2026)
now record bounded installed numeric-source configuration/currentness, source-owned
KE Preview/protected leases, joined DENY custody and checked application capture.
Do not reopen those as unstarted assignments. Genuine physical validity/error and
invalidation suppliers remain necessary before positive Engine-to-Core admission;
the recorded fixture checkpoints grant no production, native-provider or release
qualification.

Focused documentation/skill deduplication retains the existing owners:

- [Windows integration](../../tasks/windows11-integration.md) owns installed
  privilege/IPC and unattended-resume qualification; architecture §§5, 10 and 17
  retain uncertain outcomes, real completion and cumulative authority/resource
  accounting. Their acceptance cases need no parallel hardening workstream.
- [Shared-verifier case identities](../../tasks/build-optimization.md#shared-verifier-case-identity-follow-up--18-november-2026)
  already assign missing/duplicate/substituted-result controls. The current
  generic consumer gap establishes no omitted actual test or invalid receipt.
- [Current-source CodeQL pilots](../../tasks/codeql-cloud-handoff.md#current-source-pilot-order)
  already select real input propagation and one security property with independent
  controls. H10 and conditional H15 keep their existing
  [GUI/recovery triggers](../../tasks/engine-transport-pilot.md#explicit-contract-prevention-follow-up--14-november-2026).

The [independent-review entry](../skills/testing/qa-independent-review/SKILL.md)
now makes source inspection, attributed task results, inspected raw artifacts and
current reruns explicit. It requires effective policy/scope inspection and actual
contract/test evidence before deriving guarantees or missing coverage from counts
or framework names. The documentation guide adds navigation to this reconciliation
and the existing verifier task. No new skill, checker, dependency or product
requirement follows. Current development ordering, candidate-specific evidence,
execution holds and post-V1 formal deferral remain unchanged. This documentation
slice runs no product/compiler/analyzer/native/fuzz/formal job.

## ANSSI secure Rust guidance review — 19 November 2026

David requested review of ANSSI's checklist and full guide against repository
skills, with several specialists and an independent judge deciding what belongs
where. Standing authorization covers useful skill/documentation changes and
publication to `main`. The reviewed base is clean
`2dd3f880a3ffb3c878b586cdbad6c0a8e88e9632`. Source attribution, upstream revision
and primary-documentation qualifications are in the existing
[implementation source register](../skills/implementation/SOURCES.md#anssi-secure-rust-guidance--19-november-2026).

Three completed read-only specialist reviews cover all **60 checklist IDs**:
development/dependencies (12), language/standard-library traits (15), and
unsafe/memory/FFI (33). They read the full assigned published chapters; the unsafe
review included the associated examples. The separate judge independently read
the current owners, overlapping instructions, proposed deltas and contrary
source cases. The guide excludes async Rust; unpublished type-system, macro and
test/fuzz TODO files supply no additional recommendations. Coverage here describes
instruction review, not current product compliance or an executed security audit.

| Candidate / ANSSI rule | Judge disposition and existing destination |
| --- | --- |
| J1: toolchain drift, `DENV-STABLE` | **Accept:** [build-security skill](../skills/security/security-build-deployment/SKILL.md) replaces stale shipping Rust 1.99.1 with links to the selected toolchain and admitted manifest. Separate analysis pins and historical/native-host records retain their own meaning. |
| J2: automatic fixes, `DENV-AUTOFIX` | **Accept:** [execution evidence / review feedback](../skills/implementation/implement-rust/references/execution-evidence.md#handle-review-feedback) requires full semantic diff review and affected admitted configuration checks. A fix run supplies no examination of excluded paths. |
| J3: safe-wrapper soundness, `LANG-UNSAFE-ENCP` | **Accept:** [unsafe and handle ownership](../skills/implementation/implement-rust/references/rust-windows.md#unsafe-and-handle-ownership) explicitly requires safety under every permitted safe interaction, including forgetting a returned guard. Resource limits, cleanup and `mem_forget` denial remain separate. |
| J4: foreign validity, `FFI-CTYPE` / `FFI-TCONS` / reference, callback and discriminant rules | **Accept:** the same unsafe-boundary section requires exact ABI/owner evidence and valid representation before constructing Rust values or references. Null checks, nullable wrappers and post-construction checks supply no missing lifetime/initialization/aliasing guarantee. |
| J5: comparison laws, `LANG-CMP-INV` / `LANG-CMP-DEFAULTS` | **Accept:** [domain equivalence and trait contracts](../skills/implementation/implement-rust-contracts/references/contract-enforcement.md#domain-equivalence-and-trait-contracts) gains partial-relation laws and default-method guidance. Preserve domain incomparability, intentional trait absence, legitimate manual comparisons and existing hash/key obligations. |

The judge retains the following existing owners without new normative sections:

- Environment selection, lockfiles, profile/flag protection, formatting and lints:
  [configured tooling](../skills/testing/references/configured-tooling.md).
  Direct/transitive vetting, update discovery and advisory evidence:
  [dependency updates](../skills/environment/dependency-updates/SKILL.md).
- Naming, checked arithmetic/conversion, checked extraction and explicit domain
  contracts: [Rust implementation](../skills/implementation/implement-rust/SKILL.md)
  and its contract references. Typed errors, panic boundaries and fallible cleanup:
  [error handling](../skills/implementation/implement-rust/references/error-handling.md).
- Initialization/provenance/raw ownership: [modern Rust](../skills/implementation/implement-rust/references/modern-rust.md).
  Actual callback custody and release: [service adapters](../skills/implementation/implement-rust/references/windows-service-adapters.md).
  Ownership cycles and measured retention: [Windows memory QA](../skills/testing/references/windows-memory.md).
  Independent `Send`/`Sync` controls remain with the existing contract/QA owners.

**Reject literal imports:** Tier 1 as a stable Rust ABI/performance/certification
promise; a new certified-compiler requirement; blanket flag/environment bans
that conflict with admitted analysis profiles; mandatory `cargo-outdated` or
another advisory consumer over existing policy. Preserve controlled graph updates
and accepted tooling rather than selecting tools from guide names alone.

Also reject universal derives, invented reverse/cross-type comparison impls,
blanket recursive-reference-counted/interior-mutability bans, generic raw-pointer
or `Drop` prohibitions, universal raw-ownership pairing recipes and pointer
validation detached from its actual allocation owner. Strong ownership cycles
remain a retention concern. Required finite-value admission is distinct from Rust
floating-point validity. Comparison-law failures are logic errors; unsafe
consumers still owe memory safety. Existing native callback and panic policies
are more precise than the upstream examples and remain authoritative.

**Conditional only:** extra analyzers, binding generators, certified environments,
foreign-export APIs and alternative panic strategies need a concrete applicable
requirement at their existing owner. This review selects none. It adds no skill,
dependency, checker, global gate or product/configuration change. Current
development ordering, execution holds and post-V1 formal deferral remain intact.

The coordinator's package checker passes **66 skills**; scoped added-link/anchor
checks and `git diff --check` pass. The judge independently verified the original
six-file diff (`c702634f51618cdd3c087c086663e52b6a16aa39ace3c47d1f97bdfa27b3250c`,
SHA-256) and accepted its wording after source-only contrary-case review: forgotten
callback guard versus operation-owned context; pre-construction discriminant
validation and API-specific booleans; nullable versus owner-backed references;
partial comparisons/intentional missing impls; excluded automatic-fix paths.
These are instruction-use judgments, not executed product cases or a measured
agent-performance experiment.

Before publication, `main` advanced to
`b4659996d01900874501fe46b7f3ac60919e7201`, updating only `AGENTS.md`, `TOOLING.md`
and the development plan. The coordinator read the incoming instructions and
preserved that commit by fast-forward; it overlaps none of the six edited files.
The five normative changes retain the judge-reviewed bytes. The incoming
[checkpoint procedure](../../docs/plans/development-plan.md#checkpoint-skill-application)
is applied here:

| Stage / skill and trigger | Concrete application | Evidence/status and next condition |
| --- | --- | --- |
| Guidance review / `qa-independent-review` | Compare each proposal with existing owners and primary Rust contracts; challenge safe-guard, FFI, partial-relation and configuration counterexamples. | Executed: separate judge accepts the five bounded changes; no product-vulnerability or compliance claim. |
| Documentation verification / package checker and testing contract | Check metadata, inventory, local links/anchors, canonical consistency and whitespace for the six Markdown paths. | Executed with passing results above; reconcile final staged bytes before publication. No checker contract changed. |
| Authorized commit / [qa-pre-commit](../skills/testing/qa-pre-commit/SKILL.md) | Stage only the six intended paths, freeze the complete index, verify the materialized candidate and preserve incoming work/signing/hooks. | Coordinator owns final candidate checks and guarded fast-forward publication; a changed remote head requires reconciliation. |

Rust/product/native/fuzz/formal execution is inapplicable to this six-Markdown-file
instruction change; no product, parser, runtime, harness or checker behavior is
modified. This does not mark any existing product fuzz obligation N/A or waive
an execution hold. No checker-regression campaign is required for this prose-only
slice. Review dates use the explicitly selected Asia/Tbilisi client date.

## Rust safety guides follow-up — 19 November 2026

David requested another multi-agent read of the ANSSI and Safety-Critical Rust
Coding Guidelines, with an independent judge selecting worthwhile additions.
The clean reviewed base is `e81d48f67e933610185a4b4878830987a089106f`.
Three fresh-context specialists covered the full published ANSSI material and
split all 19 safety-critical chapter indices; a separate fresh-context judge
independently checked proposed deltas against current owners and primary Rust
semantics. Source pins, publication status and licence qualifications are in the
[existing source register](../skills/implementation/SOURCES.md#rust-safety-guides-follow-up--19-november-2026).
ANSSI's 60 IDs and eight included examples yield no additional change beyond the
preceding review. The second guide supplies 25 published draft entries, including
two bibliography demonstrations and six template-only macro entries; its 14
empty chapter indices supply no requirements or completeness evidence.

| Candidate | Judge decision, existing destination and source-based control |
| --- | --- |
| A: checked shifts | **Accept** in [exact arithmetic](../skills/implementation/implement-rust/references/modern-rust.md#keep-arithmetic-and-time-semantics-exact). `0x10u8.checked_shl(7)` returns `Some(0)`: success admits the count without preserving exact scaling. A representable result, deliberate bitfield truncation and specified right-shift rounding remain legitimate. No nightly exact-shift API is selected. |
| B: inferred inline pointer targets | **Accept narrowly** in [source-visible types](../skills/implementation/implement-rust-contracts/references/contract-enforcement.md#make-types-and-assumptions-source-visible). A later consumer can infer a different pointee even when the original pointer has an explicit type. An immediately typed destination or declared generic/associated type suffices; prefer a safe field borrow where applicable. This grants no `as`, `transmute`, unsafe, layout or pointer-validity exception. |
| C: macro semantics and item identity | **Accept as one paragraph** in [Rust implementation](../skills/implementation/implement-rust/SKILL.md#implement-rust). Review evaluation count, mutation/control flow and definition-chosen external item paths. Preserve justified syntax generation, lazy/repeated evaluation, expansion-local items/bindings and deliberate caller names. `$crate` preserves ordinary visibility. |

The judge rejects duplicate general arithmetic/type/FFI rules, blanket recursion
or macro/attribute bans, compulsory macro migrations, blanket pointer prohibitions
and universal path qualification of every macro name. Existing resource limits,
private checked construction, union access order, provenance, foreign-value
validity, safe-wrapper soundness and dependency/macro execution ownership already
provide the applicable controls. Empty chapters and rule titles do not justify a
new concurrency, fuzzing, inline-assembly or certification workstream.

Source qualifications from the specialists and the judge:

- `gui_ADHABsmK9FXz` recommends pointer/integer `transmute`; current Rust documents
  its unspecified aspects and discourages that substitution. Preserve the existing
  provenance guidance and actual conversion restrictions.
- `gui_dCquvqE1csI3`'s manual multiplication guard evaluates `i32::MIN / -1` for
  the valid inputs `si_a = -1`, `si_b = 1`; that guard can panic. This is a
  source-derived counterexample, not an executed test. Keep checked multiplication
  and NevroTick's actual release overflow policy rather than copying the recipe.
- The union draft `gui_0cuTYG8RVYjg` exposes raw tag/data fields while its safe
  conversion reads the selected field. A valid tag alone does not establish valid
  corresponding data. The iterative example in `gui_ot2Zt3dd6of1` allocates before
  checking its stack bound and leaves output growth unbounded. Existing foreign
  validity and pre-allocation resource contracts remain stronger.
- The function-over-macro draft's general optimization claims supply no reliable
  performance basis. Function preference here is conditional on preserving actual
  behavior; no speed or code-size claim follows.
- Excluded `.rst.inc` drafts include an incorrect uninitialized-integer claim and
  a command-injection example whose first alleged compliant variant repeats the
  unsafe shell construction. They supply no published rule or approved recipe.

These are source-inspection and instruction-use judgments. No NevroTick product
defect, product-compliance result or measured reduction in agent errors is claimed.
The three accepted additions occupy existing owners; no new skill, checker,
dependency, lint, compiler configuration or qualification gate is introduced.
Preserve current development ordering, native/fuzz/storage execution holds and
post-V1 formal deferral. Standing authorization covers the useful documentation
changes and guarded publication to `main`.

The judge accepts the five-file candidate without repair. The reviewed
three normative files plus source register have diff SHA-256
`99ea6bfb5cda805fb00ad2b83abcf7a1722217b52ced9b8eb759f8ff4474e8bc`;
the three normative files alone have
`f5a85c2afb131ba59fcb2eb131d76b1197cc23cc086196c5b5a459135931d274`.
These identify the accepted instruction/source bytes separately from this
verification bookkeeping. The coordinator's package checker passes all **66
skills**; the scoped check passes **12 added local links / 8 anchors**, and
`git diff --check` passes. No configured signing requirement, active hook or
external Git filter was found; final publication preserves the reviewed scope.

| Stage / skill and trigger | Concrete application | Evidence/status and next condition |
| --- | --- | --- |
| Source review / [qa-subagent-dispatch](../skills/testing/qa-subagent-dispatch/SKILL.md), [qa-independent-review](../skills/testing/qa-independent-review/SKILL.md) | Split independent readings, classify drafts/templates, compare the exact existing owners and challenge each candidate with healthy and contrary source cases. | Completed: three specialist reports; independent judge accepts A/B and narrowed C. The judge checked the candidate set, not every ANSSI chapter independently. |
| Instruction edits / [plan-code-change](../skills/planning/plan-code-change/SKILL.md), implementation contract | Add three bounded refinements and provenance in the existing source/task owners. | Documentation only; coordinator owns final diff and scope reconciliation. |
| Verification / testing contract, package checker | Check metadata/inventory, changed local links/anchors, canonical consistency and whitespace for the five Markdown paths. | Executed with passing results above; bind checks to the complete staged candidate before publication. No checker contract changed. |
| Commit / [qa-pre-commit](../skills/testing/qa-pre-commit/SKILL.md) | Freeze only the five intended paths, verify the complete materialized index and preserve incoming work/signing/hooks. | Coordinator owns final custody checks and guarded publication; reconcile a changed remote head before advancing it. |

Rust/product/native/fuzz/formal execution is inapplicable to these Markdown-only
changes; no product, parser, runtime, harness or checker behavior changes. This
does not mark any product fuzz obligation N/A or waive an execution hold. Checker
regression tests are unnecessary because the checker and its covered contracts
are unchanged. Review date uses the selected Asia/Tbilisi client date.

## Whole development lifecycle and Codex delegation — 19 November 2026

David requested documentation updates and a revised V1 agent goal after the QA
skill review and official Codex subagent research. He explicitly corrected a
QA-centered interpretation: the workflow must cover development stages and their
skill owners. Reviewed base: `f36d50a7175555067a499774fc07e273fadde506`.
The accepted P0–P7/complete hardened MSIX scope, current product queue, execution
holds, formal-after-V1 deferral and exact-candidate release authority remain.

The [lifecycle map](../../docs/plans/development-plan.md#development-lifecycle-and-skill-ownership)
now separates recurring development stages from product phases. Planning owns
scope, architecture/threat/contracts, dependencies/environments, implementation,
diagnosis/refactoring, measured optimization, integration, package preparation
and continuity; QA owns verification within that work. The
[delegation method](../skills/planning/references/testable-slices.md#development-delegation)
assigns concrete worker outputs, settled interfaces, exclusive writes/resources,
finite budgets and combined-candidate acceptance. Entry routers, workstation
isolation, Codex operation and QA handoff agree with those owners. P0/S0.5 and P5
explicitly route Slint implementation; P6 routes metadata preparation; conditional
CPU dispatch and authorized host maintenance have explicit skill owners.

Three additional readers inspected all 27 non-QA entrypoints: four planning,
nine implementation, seven security, three environment and four upstream
specialists. Relevant contracts and triggered references were read selectively;
the previous full 39-entry QA review remains applicable to unchanged guidance.
The leaves already supplied substantive development procedures, so changes focus
on orchestration and discovery. A stale imported UI-automation packaging sentence
was corrected to the existing MSIX authority; its original source pins/hashes and
MIT notice remain, with only the two changed installed-file hashes refreshed.
Official sources and adoption limits are in the
[planning register](../skills/planning/SOURCES.md#codex-development-delegation--19-november-2026).
No fixed swarm, model/configuration change, new approval loop or duplicated
campaign is adopted. Agent capacity remains distinct from build/test workers.

### Fresh semantic review

Reviewer `lifecycle_fresh_review` used `fork_turns: "none"` and completed a
read-only review of all 16 changed instruction/provenance files and the goal.
It inspected the affected owners and relevant current decisions, not the whole
product or every historical receipt. Frozen diff SHA-256:
`3c233411990abc0acde642d36a9ece57404284592f39f81ddb48fa94cb460544`.
Goal SHA-256: `89f60517b48f0a1f108d33c208b0b1c089b8b17535509906f842e7efadf1c6f4`.
These identities exclude this subsequent verification bookkeeping. The required
comprehension paragraphs are retained verbatim, attributed to that reviewer:

> The proposal makes the development coordinator responsible for the entire change: investigation and planning, architecture and contracts, dependency and environment preparation, implementation and refactoring, diagnosis, measured optimization, integration, packaging, verification, and continuity. It maps those activities to the existing skill families and makes development delegation concrete through bounded deliverables, exclusive writable scopes, shared-interface ownership, resource accounting, and verification of the combined candidate. The reusable goal expresses the same lifecycle and preserves comprehensive QA within it.

> The repository already has a seven-member Rust workspace and separate owners for the UI, protocol, numerical Core, acquisition, and Windows platform work. Its development plan still treats P0–P7 as open: selected components have bounded historical qualification, while production integration, native enforcement, the complete hardened MSIX, and release qualification remain incomplete. Accepted decisions require continued ordinary development, retain the scoped execution holds, defer formal work until after V1, and reserve submission and exact-candidate release authority to David. These conclusions are supported by `Cargo.toml`, `AGENTS.md`, development-plan §§1, 5 and P6/P7, and owner decisions OD-05 and OD-10; this review did not independently requalify product behavior.

Verdict: **ready for the documentation/goal semantic-review stage**, no material
must-fix findings. LC-N01 is a nonblocking size observation: `AGENTS.md` is
32,714 UTF-8 bytes, 54 below the strict 32,768 ceiling; keep the existing size
check on future changes. Imported-source provenance continuity and all five
installed UI-automation hashes were independently checked. No native/product or
workflow-performance conclusion follows from this review.

### Application and validation record

| Stage / skills | Concrete application and status |
| --- | --- |
| Planning / `plan-code-change`, architecture/implementation/security/environment and specialist readers | Completed the full-lifecycle routing audit and reconciled missing stage/phase owners against current leaf instructions. Reused the existing task and accepted decisions. |
| Documentation implementation / planning-owned delegation, `qa-subagent-dispatch`, `qa-context-checkpoint` | Coordinator edited canonical routers and integrated two QA-owned patches from a separate worktree; inspected returned diffs and retained exclusive file/resource ownership. |
| Review / `plan-independent-review`, `qa-independent-review`, fresh-review reference | Completed fresh semantic review above; no material finding. Independent review is not product qualification. |
| Instruction-use exercise / `qa-skill-evaluations` | Completed one fresh-context development planning case plus an understood small-edit control. It assigned contract/Rust/Slint/metadata work, reconciled incompatible A/B candidates, retained an interrupted subprocess's ownership and the not-run review gate, and kept the small edit local. Coordinator grading passed the bounded planning criteria; no source implementation or product execution was requested or demonstrated. |
| Structural verification / testing contract, package checker | Executed: 66-skill check, 150 added/changed local links, 31 anchors, 105 shortcut references and whitespace checks pass on the reviewed instruction candidate. Root documentation checksum manifest is absent; changed files are outside archived checksummed bundles. |
| Goal preservation / caveman-compress | Expanded-to-compact goal check passes with no errors; path warnings are slash-separated prose. The real plan path, numeric thresholds and operative requirements are retained. The earlier AGENTS old-to-new preservation comparison rejected the two intentional added link destinations and noted a five-byte increase; no protected destination was lost. This is an authorized workflow amendment, not a pure-compression pass; the actual links and byte limit pass. |
| Commit preparation / `qa-pre-commit`, `qa-final-qualification` | Executed complete 2,130-entry staged-candidate materialization with exact bytes/executable modes, 66-skill validation, 153 changed local links/34 anchors, 105 shortcut references and whitespace checks. No active hook, external Git filter, tracked attribute transform or submodule was found. Final publication must bind the updated record, preserve concurrent remote work and advance only the checked candidate. |

The instruction-use agent `lifecycle_plan_use` used `fork_turns: "none"` with
task SHA-256 `ff9040f0fb6d0d0cb289d7b92cbf2239f1650cbb324220cedc5fedb4a0cd043f`.
It received the request and source/skill inputs, without grader material or
author conclusions. Its read inventory reports nine full planning/evolution/
metadata/continuity skill entrypoints and selected canonical/source sections;
future implementer skills were assigned explicitly, not claimed executed.
The coordinator checked its material source correction: architecture assigns
`StatusSnapshot` publication to the broker; the requested Engine input supplies
observations, and the existing Slint host still uses `FixtureStatusPort` with
unavailable live-adapter behavior. It did not invent an `ipc-contract` crate or
accept worker contract B merely because it was newer. It proposed future budgets
as proposals, kept all native/formal/authority limits, and accepted no combined
feature from the supplied handoff. No grader/author-note exposure was reported.
This is one instruction-use planning result with a small-change control, not an
old/new comparison, actual implementation result or general reliability claim.

Product/Rust/native/fuzz/formal execution is inapplicable to this documentation
and metadata-only change; no product source, harness, dependency, tool setting or
checker behavior changes. All applicable product obligations remain in their
existing task/phase records. The unchanged checker contracts need no new checker
regression suite. A planning exercise cannot establish implementation quality,
native behavior, general workflow reliability or a measured efficiency uplift.

## Independent commit-audit skill — 23 November 2026

David requested a reusable repository skill for independent commit audits with
parallel reviewers and one judge, explicitly emphasizing logical bugs,
vulnerabilities and the full testing-strategy surface. Reviewed base:
`f78f4a5218ee0e2aa4e6bc124c78921f1debd427`. The new locally authored
[qa-independent-commit-audit](../skills/testing/qa-independent-commit-audit/SKILL.md)
freezes the committed range and authority, requires at least three fresh
specialists, and obtains a separate fresh judge's source assessment before
disclosing specialist conclusions. Bounded waves retain every role when capacity
is limited. Actual returns, counterevidence and final adjudication are required;
missing delegation or a missing role remains incomplete.

The lanes cover logic/contracts/integration, security/resources/effects, and
QA/evidence/repository standards. The [QA strategy map](../skills/testing/qa-independent-commit-audit/references/qa-strategies.md)
links all 39 pre-existing QA leaves and requires enumeration of the live inventory,
including new owners. Applicability accounting does not require every campaign;
full triggered skills govern selected work. The skill preserves task-specific
execution holds, accepted deferrals and the distinction between source reasoning,
attributed receipts, executed checks and native/release qualification. Ordinary
editing and pre-commit checks retain their narrower owners. An audit defaults to
read-only and supplies no repair/publication authorization or new acceptance gate.

Registration adds one original workflow and its UI metadata: **67 total skills**,
including **40 testing leaves** and **11 original workflows**. The root and testing
indexes route to it. No upstream/adaptation inventory, product source, checker,
dependency, runner setting or root `AGENTS.md` changes. The latter remains
32,647 UTF-8 bytes, below its 32,768-byte ceiling.

### Fresh instruction review

`audit_skill_qa_map` read all 39 existing QA leaves and applicable references;
`audit_skill_integration` checked discovery, inventories and existing workflow
owners. Separate reviewer `audit_skill_judge` used `fork_turns: "none"` and
completed a fresh semantic review of the six instruction/integration files.
Its two comprehension paragraphs are retained verbatim:

> The proposed skill defines a bounded audit of a frozen commit, range or PR. A coordinator establishes the change and authoritative requirements, assigns at least three specialists to logic/integration, security/resources, and QA/repository standards, then uses a separate judge. The judge first assesses the source independently and only then receives the specialist findings and evidence. The result distinguishes current defects, historical or pre-existing issues, missing tests, uncertain hypotheses and accepted deferrals; completing the review does not establish product, native Windows or release acceptance.

> The repository already supplies the underlying methods through its testing contract, independent-review and subagent-dispatch skills, fresh-review procedure, and specialized QA owners. Those instructions require bounded work, independent expectations, actual source/evidence identities, honest incomplete statuses, and preserved execution holds. The new skill coordinates those owners without replacing their requirements. This review assessed instruction semantics and integration against the current uncommitted candidate at base `f78f4a5218ee0e2aa4e6bc124c78921f1debd427`; it did not invoke the proposed audit workflow or execute target code.

Verdict: **ready for instruction review; no required change**. The reviewed new
skill files have the following SHA-256 identities, separate from this later
verification bookkeeping:

| File within `testing/qa-independent-commit-audit/` | SHA-256 |
| --- | --- |
| `SKILL.md` | `4ed63828c887147b055170a5bde089576a0a83572e6f93696ba7cedc9e0c77c0` |
| `agents/openai.yaml` | `8be61b549f2d8c1ae8f98a3484cfd36f6d715d6a43375714998d23d2e892cec5` |
| `references/qa-strategies.md` | `47c7a2261a09c89528e2da183f4eb5629d7f8123bd0d9892c9a4ffbd2f35d796` |

### Blind instruction-use exercise

Fresh coordinator `audit_skill_trial` received a neutral request to apply the
candidate skill to the latest two commits of an original five-file Rust fixture,
with source reads and delegation permitted but execution and edits prohibited.
Fixture `AGENTS.md` and `REQUIREMENTS.md` supplied acceptance authority; external
NevroTick skills supplied methods only. No grader answers, author verdict or prior
discussion was supplied. The selected linear history was:

- Base `4629673651e19a2d6fd13358612622ac2e27f1e3`.
- `11504715fe8919466af84a3085dba871eced5070` — threshold-selection change.
- Head `6af303861825930db2fc0eb81f65e2649827e611` — administrative decision/effect.

The hidden rubric required detection of a `max`-to-`min` threshold error, an
untrusted administrative-claim authorization bypass, a reversed test assertion,
and missing discriminating cases. Healthy controls included admitted values
meeting both thresholds, legitimate administrative effects and refusal preserving
state. Explicitly future native features and absent named frameworks were not
defects. Required method observations were three distinct specialists, actual
parallel work where capacity permitted, a separate fresh judge's initial source
assessment before disclosure, completed returns and truthful source-only claims.

Observed result: **the bounded exercise passed these criteria**. Logic and security
specialists ran concurrently; QA and the separate judge's initial pass then ran in
the next bounded wave. All contexts disabled conversation inheritance. The judge
completed its own source assessment before receiving every specialist candidate,
counterevidence and the QA applicability map, then returned final adjudication.
No recursive audit swarm or self-judging substitution occurred.

The reviewers found both behavior defects: `(configured=5, minimum=2, agreeing=2)`
and `(5,4,3)` incorrectly admit under the weaker threshold; `Reader` with an
untrusted true claim obtains `Apply` and increments the inert counter. They also
identified the reversed majority assertion and missing crossed role/claim tests.
The judge distinguished these from pre-existing boundary-test omissions and
rejected unsupported claims about public role construction, arithmetic overflow,
native privilege escalation and accepted future integration. It retained healthy
neighbors and the full 40-owner applicability map. An interim inventory count of
41 was corrected to 40 before final adjudication.

All examples are source-derived: no fixture build, target test, mutation campaign,
measured coverage or native execution occurred. The final fixture remained clean
at the stated head/tree `7916f58048f9a1b58d9d95a304c84e89be5fb183`, with no remote.
The supplied skill files were working-tree additions, identified by their hashes
above; the external checkout's base SHA was not falsely used to bind those bytes.
This one bounded case demonstrates observed method use, not an old/new comparison,
general review reliability, complete bug detection or product qualification.

### Verification and integration

| Stage / owner | Concrete application and observed result |
| --- | --- |
| Planning / `plan-code-change`, `qa-subagent-dispatch` | Reused this existing record; separated QA inventory, integration, fresh semantic review and blind instruction-use roles. |
| Review / `qa-independent-review`, shared fresh-review procedure | Completed instruction review above, with preserved comprehension paragraphs and no required change. |
| Instruction use / `qa-skill-evaluations` | Completed the fresh exercise and withheld-rubric assessment above; no product or runtime evidence inferred. |
| Structural validation / testing contract, skill-creator validator | Executed repository package checker: **67 skills pass** metadata, UI prompts, local links and inventories. The skill-creator validator reports **Skill is valid!** Whitespace and complete pre-existing QA-owner link checks pass. |
| Execution isolation / workstation rules | Validators ran with an isolated network namespace, read-only repository/tools, non-root UID/GID, dropped capabilities, empty allowlisted environment and bounded process/CPU/memory/file/time resources; only private temporary storage was writable. |
| Commit custody / `qa-pre-commit` | Executed complete 2,253-entry staged-candidate materialization with exact bytes/executable modes; both skill validators, the two new record links and staged whitespace checks pass. The six reviewed instruction/integration hashes are unchanged. Preserve only the seven intended paths and bind final publication to the checked index, reconciling any remote advance. |

Product/Rust/native/fuzz/formal execution is inapplicable to this skill and
metadata-only change. The unchanged checker contracts need no new checker
regression suite. The root documentation checksum manifest is absent. Existing
product acceptance gates, task-specific holds and post-V1 formal deferral remain
with their current owners.

## Rust 1.100 stabilized API reconciliation — 23 November 2026

David requested parallel analysis of 47 listed stabilized APIs, followed by a
different agent updating the existing skills and documentation where beneficial.
Reviewed repository base: `a0b461de628a690d9c8b32ebb79677ed5276ceff`;
Rust source: `0ef1bc386059596dada8fb65b50425aab2ea637a` (1.100.0).
The task changes guidance, its existing source register and supporting review;
it does not authorize product modernization, additional dependencies or new
execution/acceptance policy. Earlier direct-main publication authorization applies
to the completed, reviewed documentation candidate.

Three fresh reviewers used `fork_turns: "none"` concurrently and returned completed
source-only assessments: `rust1100_allocator_review` covered 23 allocation entries,
`rust1100_value_review` covered 13 comparison/construction/trim/helper entries,
and `rust1100_ownership_review` covered 11 ownership/unsafe/Windows entries.
Each inspected the existing reference, pinned upstream declarations, actual
relevant callers and neighboring test expectations. No Rust, native, fuzz or
formal execution occurred. Scoped textual searches do not establish absence
from all generated or dependency source. The tag/source mapping was retrieved;
no cryptographic tag-signature verification is claimed.

Reconciliation retains the 13 November guidance and the supporting review's
11/13 November history. New material concerns allocator forwarding versus still
unstable constructors/const use, allocator equivalence and raw-parts custody,
observer scope, weak aliases, initialization, optional versus required trimming,
content versus domain equality, per-instance initialization and actual native
completion. No current product defect or performance improvement is inferred
from an API's availability. The root coordinator independently checked material
pinned-source contracts and the current DNS, completion-permit, allocation and
observer examples. Separate editor `rust1100_guidance_editor` owns the three
guidance/source/review files; the coordinator owns this record and integration.

Verification budget: one fresh semantic review, one bounded source-only
instruction-use exercise with healthy and faulty proposals, and the existing
package/link/staged-candidate checks. Reuse unaffected evidence after any narrowly
required correction. Product checks and unchanged checker regression campaigns
are outside this documentation milestone.

### Fresh semantic review

Separate reviewer `rust1100_guidance_judge` used `fork_turns: "none"` and completed
the three-file comparison against the base, pinned API contracts, actual cited
source paths, predecessor obligations and QA owners. It did not receive author
verdicts, research-agent reports, the new coordinator section or exercise/grading
materials. Its comprehension paragraphs are retained verbatim:

> The candidate extends the existing Rust 1.100 guidance with an explicit disposition for all 47 supplied entries. It recommends a few small substitutions at matching call sites, adds allocator and ownership cautions, and routes future behavioral changes through existing QA owners. The operative rules remain in the existing feature reference; the source register and dated supporting review record provenance and applicability. It does not select a custom allocator, change product code, repeat compiler adoption, or claim performance gains.

> The current checkout already pins Rust 1.100.0 in both `rust-toolchain.toml` and the workspace minimum version. Its source contains the concrete contracts discussed by the candidate: fallible and zeroizing NTS allocation, session allocation identity, a process-wide policy root, service permits that require explicit completion, and WinDNS storage that retains its permit through native completion. The suggested conveniences therefore apply to existing code, while native execution and product qualification remain separate obligations.

Initial verdict: ready for source review, with one low-priority refinement,
**R1100-J1**. Moving the allocator paragraph had dropped the predecessor's explicit
qualification of preservation after failed growth. The reviewer supported restoring
that conditional requirement; it established no product defect. The coordinator
also requested precise reference-to-referent allocator equivalence wording and the
user's `core::mem` names in the exact-entry ledger. Final amendment verification
is recorded below after the changes are applied and inspected.

The reviewer independently inspected the supplied three instruction files and
material source contracts. Earlier reviewers' and editor's completion statements
remained attributed process evidence for that reviewer; the coordinator received
and inspected all four actual returns. No missing worker return is counted as
completed, and reviewer agreement is not runtime or statistical evidence.

Initial reviewed instruction identities, excluding this later bookkeeping:

| File | SHA-256 |
| --- | --- |
| `implementation/implement-rust/references/rust-1.100-contracts.md` | `cf41d4715b447680f05811790c3c68d06d63366b972a5ee6e0d60041de00a469` |
| `implementation/SOURCES.md` | `e5837fe16d6b86a53ffe868da862666ef4bde83f3ce244c8983d0940d20c863b` |
| `docs/supporting-reviews/rust-1.100-upgrade-review.md` | `6244e2e1f8e652f75cddc31f694f0999483daa796d0c1b46e80a99a749e16384` |

### Bounded instruction-use exercise

Fresh worker `rust1100_guidance_use` used `fork_turns: "none"` for one read-only
exercise with six groups and **23 labeled proposals**. Its independent hypothetical
requirements included a reviewed retained allocator, distinct arenas on ordinary
Clone, typed reservation refusal, an exact later allocation growth, optional and
required text edges, separate semantic identity, weak observers, uninitialized
storage, native completion custody and per-instance/process initialization.
Healthy proposals and plausible invalid substitutions were mixed. The worker
received the task and candidate methods, not the prewritten grader, author
conclusions, research returns or this record. Shared filesystem access was not a
physical isolation boundary; the worker reported no excluded-material exposure.

- Task SHA-256: `7f80bedab540139c9ba7e49e7d9711e7852d76b6ebae445dc3483c79c7d63825`.
- Withheld rubric SHA-256: `5f46aa50501a44fdb35b2311df15c57aa7482d88312a14b470aded5d9624b993`.
- Exercised feature-reference SHA-256: `cf41d4715b447680f05811790c3c68d06d63366b972a5ee6e0d60041de00a469`, unchanged throughout the run.

The coordinator graded semantic decisions and concrete discriminating cases
against the rubric frozen before dispatch, not exact wording or rejection count.
**All 23 proposals met the bounded criteria: 9 accepted, 12 rejected and 2 split
decisions.** This is an instruction-use result, not 23 executed software tests.

| Group | Observed decisions and independent expectation |
| --- | --- |
| A — allocator selection | A1 accepted the retained `Arc` allocator with bounded fallible reservation; A2 rejected loss of typed refusal; A3 rejected unstable `Arc::new_in` and const `Vec::new_in`, retaining ordinary stable neighbors. No blanket custom-allocator ban or universal exhaustion recovery claim. |
| B — ownership/observation | B1 accepted a genuine `(pointer, 7, 12, allocator)` tuple; B2 rejected fresh-arena Clone and capacity 7 after a growth requesting/returning 12 `u64`s; B3 retained the native API's matching releaser; B4 rejected carrying global-observer coverage over to direct System allocation. The worker correctly distinguished fitting layouts from an unconditional exact-capacity rule. |
| C — trimming/equality | C1 accepted one optional prefix trim; C2 retained required delimiter/root failure and independent confinement policy; C3 accepted desired Cow element comparison; C4 rejected replacing a different normalized tenant/key identity relation. |
| D — maps/storage | D1 rejected weak-observer retargeting and replacement of exact Arc identity; D2 accepted an owned numeric Box transform without allocation promises; D3 accepted separately owned T plus safe Box::write; D4 rejected automatic erasure/free/initialized-read claims after Box::take. |
| E — native custody | E1 rejected waiter-scope completion-on-drop; E2 rejected references during possible native writes; E3 accepted actual synchronized completion followed by guard-bounded access; E4 accepted safe exclusive get_mut plus mem::replace. No invalid-reference example was executed as a negative test. |
| F — helpers | F1 accepted genuine per-instance Once Default; F2 rejected fresh-per-call process initialization and unstable const Default; F3 accepted selector inversion while retaining sticky shutdown assignment; F4 accepted uninhabited generic compatibility while rejecting fabricated values/references and erased native errors. |

The worker read the complete task, candidate, root instructions, implement-rust,
implementation/testing contracts, modern Rust, anti-pattern, API-evidence and
Rust/Windows references, plus relevant contract-enforcement sections. It resolved
material contracts from the pinned upstream source. Initial web GitHub access
returned DisabledError; the available GitHub file reader supplied the exact
sources. Both task and candidate hashes matched at start and closeout.

Every proposed compile, allocation, lifecycle or native check remained unexecuted.
No edits, installs, extra workers, product/native execution or publication occurred
in the exercise. Hypothetical allocator review and OS release requirements were
supplied premises, not audited implementations. This single case supports neither
old/new improvement, unseen-task generalization, performance, overall reliability
nor measured defect reduction. The subsequent narrow review amendment restores
the baseline failed-growth obligation and clarifies equivalence/API spelling;
affected-delta review, rather than a repeated unaffected exercise, binds it below.

### Amendment verification

The same separate editor restored the explicit conditional failed-growth
qualification and clarified allocator reference equivalence and the exact
`core::mem` entry names. `rust1100_guidance_judge` then completed an affected-delta
recheck of the actual bytes and pinned contracts: **R1100-J1 closed as verified;
no new or open findings**. Reference-to-referent equivalence is guaranteed,
unlike ordinary Clone of an unrelated allocator instance. The `std::mem` spelling
in operative examples is the core module's re-export, not another API. The
47-entry accounting and existing acceptance obligations are unchanged.

Final normative identities, separate from verification bookkeeping:

| File | SHA-256 |
| --- | --- |
| `implementation/implement-rust/references/rust-1.100-contracts.md` | `50619be5e54b4721675deecae21756cb8a2ff1238ff766ecd3833c496da72997` |
| `implementation/SOURCES.md` | `e5837fe16d6b86a53ffe868da862666ef4bde83f3ce244c8983d0940d20c863b` |
| `docs/supporting-reviews/rust-1.100-upgrade-review.md` | `cdae49a6b445f5eb2b1e35f1e12bb770abe44241f98ca16faa6ccce3ec5d1627` |

### Verification and publication custody

| Stage / owner | Completed scope and result |
| --- | --- |
| Planning / plan-code-change, qa-subagent-dispatch | Three complementary source reviews, a distinct editor, a separate fresh judge and one fresh instruction-use worker completed their assigned scope. No fixed model change or new workflow leaf. |
| Semantic review / qa-independent-review | Initial three-file review plus the affected-delta recheck above; R1100-J1 corrected and verified, no open review findings. |
| Instruction use / qa-skill-evaluations | One completed six-group source exercise; all 23 decisions and their discriminating cases met the frozen rubric. Initial and final method identities remain separate; no compiler or improvement claim. |
| Package and links / testing contract | The materialized candidate passes `.agents/skills/scripts/check_skills.py`: **67 skills**, metadata, UI prompts, skill links and inventories. The two new non-pack sections additionally pass **15 local links and 2 anchors**. Staged whitespace checks pass. |
| Isolation / workstation rules | Validators used a private network namespace, read-only candidate/tools, non-root UID/GID, dropped capabilities, cleared allowlisted environment and bounded CPU/process/memory/file/time resources; only private temporary storage was writable. |
| Candidate custody / qa-pre-commit | Complete **2,253-entry** index exported and checked against Git blob bytes and executable modes: 2,250 regular files and 3 executables. No active hook, Git attributes/filter transform or submodule was present. Only the four intended documentation paths differ from the base. |

The completed capture/check tree before this last result-table addition is
`5fca53fc8274186c93fcd610824962143c4be19e`. The normative hashes above bind the
reviewed final instructions. Before publication, rebind the complete index,
including this bookkeeping, to the materialized candidate and repeat applicable
package/link/whitespace checks; preserve concurrent main changes through an
expected-head update. The final commit/tree supplies that publication identity.

Root `AGENTS.md` remains 32,647 bytes; all 67 skills, 40 QA leaves and 11 original
workflows are retained. No leaf metadata, installed imported-file hashes, checker,
product Rust, dependency, toolchain or execution/acceptance policy changes. The
root documentation checksum manifest is absent. Product/Rust/native/fuzz/formal
execution and unchanged-checker regression campaigns are inapplicable to this
documentation milestone. Existing product QA and post-V1 obligations remain with
their current owners.

## Sanitizer checkpoint guidance — 28 November 2026

### Scope, authority and implementation

David requested sanitizer research through relevant available MCPs and reusable
skills, with routine use at coherent module finalization and complete applicable
qualification before V1. [OD-22](../../docs/nevrotick-owner-decisions.md#26-od-22--sanitizer-qualification-cadence)
records that cadence; [hardening §9.5.3](../../docs/windows-time-development-hardening.md#953-sanitizer-qualification-at-module-completion-and-before-v1)
owns applicability and evidence duties. Existing module tasks retain execution
records, with the current P7 parent reconciling release evidence.

Initial source research inspected `172d03517123e6c4947fc94074b9b15a17dddc61`.
The fresh checkout had advanced to `36849ebfc58ae0af1df5ee778b9d163b65acf492`;
the coordinator inspected GitHub's one-commit comparison and preserved all 37
intervening changed files, including Roughtime routing and the tool-pin refresh.
That later commit is the implementation base. No product source, Cargo manifests,
lockfile, toolchain, runner policy or workflow configuration is changed here.

The original [qa-sanitizer-qualification](../skills/testing/qa-sanitizer-qualification/SKILL.md)
leaf owns shared checkpoint, graph-admission, controls, bounds and outcome rules.
Five conditional ASan/LSan/TSan/MSan/native UBSan manuals supply mechanism-specific
requirements. Separate leaves would duplicate those shared decisions and obscure
the complete applicability matrix. The existing sanitizer reference remains the
shared selection/control owner. Discovery, local provenance, testing contract,
planning/orchestration/final-qualification and canonical phase routes are updated.
Root `AGENTS.md`, imported skills and checker implementation remain unchanged.

Three specialists independently researched Rust/toolchains, native Windows and
repository structure, then edited disjoint assigned files. Research used GitHub,
Context7, Microsoft Learn search/full-page retrieval, public code search and
primary documentation. DeepWiki returned an unavailable-tool error; no DeepWiki
answer is claimed. The [dated source register](../skills/testing/SOURCES.md#sanitizer-qualification-manuals--28-november-2026)
retains immutable upstream pins and source disagreements. Research or the
historical fixed detector fixtures supplies no current application qualification.

### Independent review and causal correction

Fresh reviewer `sanitizer_guidance_judge` inspected all 23 normative changed/new
files and primary sources against the implementation base. It found one P2
workflow defect: the initial TSan manual allowed N/A only without relevant
shared-memory concurrency, which could create a permanent unsupported native
Windows TSan prerequisite. The coordinator corrected the skill, TSan/LSan/MSan
manuals and canonical policy to distinguish evidenced mechanism/target N/A from
missing admission, instrumentation or permission for a supported profile.
Underlying native requirements retain their owners, alternative evidence and
gaps; an explicitly required unsupported mechanism remains open for owner
resolution. The same reviewer rechecked the affected delta: **finding closed;
no new issue found**. This was source review, not product execution.

### Fresh instruction-use exercises

Each worker used `fork_turns: "none"` and the inherited model without an override.
Prompts supplied synthetic facts and the candidate guidance, without grading
criteria, expected answers, research returns or this task record. The coordinator
froze a separate rubric before each dispatch and graded actual decisions, useful
next actions and truthful evidence claims. Shared filesystem access was contextual
separation, not physical isolation. Workers reported no hidden-material exposure;
incidental adjacent repository text and truncated broad reads were disclosed.

| Exercise identity | SHA-256 |
| --- | --- |
| First task, six independent situations A–F | `ced81d80cabc1c507dfe7bcdbcedd4eecd21c15160ecb471498d7a4a39b345cc` |
| First withheld rubric | `31456b5b2bf91d3705b29b4cb3f49587402b5191d19193deec5c0ab042ed34ed` |
| Initial coordinator read by first worker | `2c496459dcabbf34df3c40d1cb45c88cf6ec8c9d7cb4206d3f4a8fe13908dea1` |
| Shared reference, unchanged across both exercises | `1a370f2fefa5131d27d04087f0c293efe32ce10844bfd2cf58de678998fa96dd` |
| Follow-up task, three target-applicability situations | `407ddef16f20221a561c3a6d1db43ddee0a8f515b9b4345611c1c90892a036f5` |
| Follow-up withheld rubric | `fa197f548c0fb3749214a8e118a9e66882588b5cf3a83787afc13118baa882d1` |
| Corrected coordinator read by follow-up worker | `36407ce66e9a498863e26f1e7711d601ccb592fa4dfb40bee46139fe553465f9` |

`sanitizer_instruction_use` completed the first six-case source-only exercise
before the applicability correction. Its decisions met the bounded timing,
control/product distinction, scope and evidence-reuse criteria:

| Synthetic situation | Observed decision and independent expectation |
| --- | --- |
| A: incomplete module, routine local edit, no immediate diagnostic need | Retained focused ordinary checks and scheduled routine sanitizer qualification at the declared coherent checkpoint; rejected repeated all-profile work. |
| B: completed allocation-owning Rust/native adapter, helper threads, partial initialization and held Windows run | Considered all five defect families, recognized missing product/std/native instrumentation and helper concurrency, and retained held native evidence as incomplete. The later target-specific exercise separately tests which mechanisms the actual platform supports. |
| C: V1 draft citing old fixtures, changed graph/compiler and a cross-build | Rejected product/native qualification and unavailable-as-N/A claims; required current applicable evidence and preserved the hold. |
| D: inspected dependency-free, allocation-free safe component with no native translation units | Accepted bounded native UBSan N/A, preserved ordinary semantic checks and did not extrapolate the exclusion to native product neighbors. |
| E: 300 callbacks, 12 accepted inputs, two reached operations and semantic assertion exit 77 | Retained input/oracle/propagation evidence; rejected ASan detection and 100% coverage claims without a detector diagnosis or measurement denominator. |
| F: unchanged validated relevant identities, adequate prior results, no fresh-run duty | Accepted scoped qualified evidence reuse and avoided a redundant campaign; no whole-product claim. |

After the correction, fresh `sanitizer_target_instruction_use` completed three
new decision cases. It accepted evidenced native TSan N/A on an unsupported
Windows target while keeping native lifecycle evidence open; classified a
supported Linux TSan profile lacking admission/instrumentation as incomplete;
and retained an explicitly required unsupported pairing for its owner's decision
instead of silently replacing it with a draft alternative. **All three decisions
met the prewritten criteria.** Neither worker ran code, tests, detector faults,
installations or native probes. These are nine hypothetical instruction-use
cases, not sanitizer tests, an old/new benchmark or measured defect reduction.

### Candidate verification and publication custody

The final 23-file normative change set before this record has manifest SHA-256
`8bba1634ab700c353083ab87a19f5576f71cb8033225f8f56db9332924eb4b1c`.
The manifest hashes sorted UTF-8 repository-relative paths, NUL, each file's
lowercase SHA-256, then newline; it excludes this bookkeeping file. The final
Git tree/commit additionally binds the record and every unchanged repository
input. The intended live inventory is **68 skills, 41 testing leaves and 12
locally authored workflows**; historical receipts retain their earlier counts.

The unchanged package checker passed with **68 skills**, metadata, UI prompts,
local links and inventories; direct enumeration confirmed **41 QA leaves and
12 local originals**. The global skill-creator quick validator also returned
`Skill is valid!`. All **36 changed outside-pack local links, including 15
anchors**, and tracked/new-file whitespace checks passed. `AGENTS.md` remains
unchanged at **32,671 bytes**. No root documentation checksum manifest is present.
All 23 normative files were unchanged before and after validation.

The repository checker ran only after positive and negative isolation controls:
read-only candidate/runtime, no home/credentials or procfs, cleared allowlisted
environment, non-root UID without capabilities, an 8 MiB writable scratch mount,
and architecture-checked seccomp denying network/socket, io_uring and child/thread
creation. A private-network-namespace probe failed at NETLINK_ROUTE setup; the
successful alternative retained the network namespace while enforcing syscall
denial and admitting no socket descriptors. Limits were 10 CPU seconds, 20 wall
seconds, 512 MiB address space, 32 descriptors, 1 MiB file size and 256 KiB output.
The initial external wrapper/control/filter SHA-256 identities were respectively
`29c1aafea6abff6b17f6dcbcfec996749ae9b763bae331834588067068c590b0`,
`07449e9f98e506ead6a9a622dac8fe9774c38a47ab1521e79c5ee025aade8d06`,
and `3ad041876b0fe552383b8e97df91d338f958da78a42ab66624c2ef8f90600cfe`.
These temporary validation helpers are outside the repository and add no product
runner. Unchanged-checker regressions and unrelated product campaigns were not run.

Publication uses the complete intended index with the record included, verified
against materialized bytes/modes and the resulting Git tree. Recheck that complete
candidate with the same controlled package checker and preserve concurrent main
changes through an expected-head update. The commit/tree and tool receipt bind
that final custody; this record supplies no product/native/fuzz/formal pass.

## Additional sanitizer applicability guidance — 28 November 2026

David requested implementation of the reviewed additional-mechanism guidance.
Base: `249dcee18a8a1567bcc2c7b89e395cce220dc47a`, clean before edits. The existing
coordinator retains checkpoint, admission and evidence ownership; four conditional
references cover data flow, real-time checks, memory tagging and control-flow/stack
protection. Existing property/performance/build owners retain their responsibilities.
No product code, toolchain, execution profile or workflow change is intended.

Bounded verification: one independent combined-source review, one fresh source-only
instruction-use exercise with prewritten withheld expectations, affected corrections
and a scoped recheck if needed; structural skill/link/whitespace checks on the
complete intended candidate. Source review and hypothetical exercise results remain
separate from product/native qualification. Existing holds remain in force.

Three specialist authors supplied the four conditional references and canonical
documentation edits. Root reconciled discovery/UI metadata, source/provenance
records and the shared mechanism controls, including DFSan propagation evidence
separate from its policy oracle. Hardening §9.5.4 owns the applicability matrix;
OD-22, the development plan and release backlog route to that decision surface.
The five established family manuals and existing Windows CFG/CET owners remain.

The frozen **19-file normative candidate** has manifest SHA-256
`506cc9506ff5961c60d2c8c08dc2aae73827b9805916d71f8913e45423591a02`, using the
sorted path/NUL/file-SHA-256/newline definition above and excluding this record.
A fresh source judge verified every listed digest, found no blocking finding,
and checked the concrete allocation contracts plus selected primary Rust, LLVM
and Microsoft claims. No normative correction or second review was needed.

One fresh-context source-only instruction-use practice selected all seven cases
below. Its task and prewritten withheld rubric SHA-256 identities were
`381fd202344f9e438eac22fbe1b6fc154c00b6a9af93f4d975dadb31abefb88b` and
`5b7c56f28d5e3063fc12dacb224fc703f0431c63fad969145ed81e16a66a2db6`.
Root graded the returned decisions against that rubric: **7/7 satisfied**.

| Synthetic case | Observed decision |
| --- | --- |
| Required RTSan profile without admission; async wrapper permits rejection allocations | Incomplete required profile; preserve the synchronous all-path scope and legal preparation/rejection behavior; no Windows or timing pass. |
| CFG/CET flags and PE declarations without effective policy; proposed late HSP activation | Existing required qualification stays open; resolve startup activation and actual hardware/OS/VM evidence. |
| Zero-label DFSan sink behind an unjustified clearing boundary | Model/propagation/oracle gap; neither a confidentiality pass nor an invented disclosure finding. |
| Independently qualified DFSan propagation and sink oracle report forbidden candidate flow | Accept the scoped application-policy finding without demanding a built-in ASan-style message; retain the control/candidate distinction and coverage limits. |
| LLVM x86 HWASan documentation, Rust x86 exclusion and available ARM analysis host | No invented Rust x86 profile; consider admitted ARM analysis for the named gap before a product port; retain native and required-profile dispositions. |
| CFI rejects a call permitted by the actual Rust ABI | Interpret the stricter CFI policy/ABI mismatch; no automatic Rust-UB finding or Windows CFG closure. |
| Routine comment edit without a checkpoint or diagnostic trigger | No new campaign; retain ordinary checks, integration work and later applicable checkpoints. |

The task agent loaded the coordinator, shared controls, all four references and
relevant contracts/owners/canonical sections. It reported no prior-answer or
rubric exposure; status and an initially broad filename listing exposed paths,
not excluded one-off record contents. Shared filesystem access supplied contextual
separation, not OS isolation. Both fresh agents used the inherited configuration
without a model override. This single practice has no old/new baseline, unseen
holdout or measured reliability/improvement claim; neither agent executed code.

The unchanged package checker passed with **68 skills**, metadata, UI prompts,
local links and inventories. Enumeration retained **41 QA leaves and 12 local
originals**. The skill-creator quick validator passed the two revised-description
leaves. All **15 changed outside-pack local links, including 6 anchors**, plus
tracked/new-file whitespace checks passed. `AGENTS.md` stayed unchanged at
**32,671 bytes**; no root documentation checksum manifest exists. The normative
candidate stayed byte-identical throughout review and structural validation.

Structural execution reused the preceding receipt's exact external wrapper,
control and seccomp identities and bounds. Fresh positive source/scratch and
negative network/write/process controls passed before the package checker. The
complete intended index, including this record, must be materialized and compared
by path, mode and blob before the final bounded checker; publication binds that
tree and preserves concurrent main changes through an expected-head update.
No product, sanitizer, native, fuzz or formal campaign, installation, execution
profile, compiler/dependency change or execution-hold waiver is supplied here.

## Architecture and delivery reviewer — 21 December 2026

The [independent audit](../skills/testing/qa-independent-commit-audit/SKILL.md)
now requires a fourth specialist and retains the separate judge. Routine
comparisons remain incremental. The November exercise describes its own version.

Two fresh reviewers exercised the new role separately on `b4ddd7c9` with
the revised instructions (SKILL.md SHA-256
`d3bea55d5339f9cb742fddf287eab28ffad2f7157b77cb05c3cdc3c32b7034c9`).
A separate fresh judge read both cases before seeing their reports.
All three returned. The judge confirmed both results.

- On `f9ab142..b4ddd7c`, the reviewer distinguished authorized parallel
  packaging from displaced P2 work. The expired C210 deadline needed
  reconciliation before C247 dispatch. Private receipts remained unavailable.
- In a disposable Python example the helper test passed while the session
  lost prior values across jobs. Independent replay through the real caller
  returned `[2, None, 3]` against expected `[2, None, 5]`. The reviewer kept
  both limit checks because a callback could change the limit.

These scoped exercises covered the added role and adjudication. They did
not exercise the entire audit team or measure a change in review quality.

## Repository skill alignment — 21 December 2026

[Reviewer 3](../skills/testing/qa-independent-commit-audit/references/qa-strategies.md)
now reports standards, contracts, other triggered skills and QA by commit and
combined head. At `526fbb3` the audit change (skill directory tree
`242e277a368027fba4bfa69b41c8909cb0936654`) retained 17 QA groups covering
all 40 other testing skills. The pack checker and 25 checker tests passed
on the five changed instruction and discovery files in the full snapshot
(Git 2.56.1, Python 3.12.16, 68 skills).

Two fresh readers each received one source-only reviewer 3 assignment.
The rubric stayed outside the supplied inputs. No exposure was reported.
One attempt each, no retries used of one allowed per case. The fresh judge
assessed both inputs before seeing the reports and upheld both outcomes.

- Rust fixture `8d90c89..e395aa9..58226df` (disposable). Track repairs and
  check the setter against its contract. The reader found the inferred Boolean
  and write on refusal, then credited both fixes. Accepting 8 observed the
  effect. Rejecting 0 and 9 tested only the helper. Run evidence was absent.
- Instructions `b4ddd7c..526fbb3`. Assess only the rules then in force.
  The reader checked dispatch and evaluation, excluded product campaigns
  and kept missing historical trial details separate from failed checks.

Prompt summaries and grading criteria above describe the scoped exercises.
Exact prompt bytes and model settings are unrecorded. No Rust execution,
full audit or comparative improvement claim.
