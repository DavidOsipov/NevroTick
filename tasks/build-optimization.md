# Windows x64 application build optimization

Initial record: 29 October 2026; its executed checks below are historical.
**Current checkpoint, 6 November:** required v3 and the expanded hardening vector
are configured and admission controls are updated; final-image, startup and
native qualification remain open. See the [current amendment](#required-v3-and-maximum-compatible-hardening--6-november-2026).

**Current closure queue, 28 November:** the [bounded artifact and coverage work](#exploit-hardening-closure--28-november-2026)
below imports the source audit at `a95da288d07cb4fc1bf0ff925ec7f453eaa2d70b`.
Earlier build and native receipts retain their original candidate and scope.

David requested heavy x64 build optimization settings, comments in build config,
and documented Windows issues in the maintained docs and repository skills.
This is a bounded build-policy task under the existing
[development plan](../docs/plans/development-plan.md), not a new product milestone.

## Conditional SIMD memory wrapper candidate — 15 December 2026

**Status:** deferred until a concrete profiling-supported need; not admitted.
Owner: build optimization with the actual numerical/batch consumer and
independent QA owners under OD-07 and development §8.1. Follow the
[conditional research and gates](../docs/supporting-reviews/x86-runtime-optimization.md#conditional-candidate-safe_unaligned_simd--15-december-2026)
and existing CPU dispatch/performance/dependency skills.

**Next action on re-entry:** name a real costly operation and compare the
current optimized code before selecting explicit SIMD. Revisit the repeated
conditioned suffix fits and pointwise variance divisor loop if profiling
supports them; future bulk workloads require their own concrete consumer.
Consider `safe_unaligned_simd` only where its reference-based loads/stores
replace needed raw-pointer SIMD memory operations. Record candidate identity,
exact feature/graph admission, scalar and independent correctness controls,
native useful-work measurements and the adoption or rejection reason in this
task. If no such need emerges or the full comparison fails, retain baseline
and stop this candidate. No new V1 gate, priority change or benchmark receipt.

## Evaluate reciprocal reuse and SIMD arithmetic

**18 December 2026 · Deferred pending profiling.** Under
[OD-07 and development §8.1](../docs/plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream),
the build and numerical owners can use the
[worked examples and source review](../docs/supporting-reviews/x86-runtime-optimization.md#when-to-evaluate-fearless_simd)
when a real caller shows material CPU cost. No dependency or new V1 gate
is selected.

1. Measure the optimized v3 baseline. For repeated suffix fits, compare
   scalar reuse within one selection against the original, including
   searches that stop immediately. Report counts separately from timings.
2. If independent arithmetic still warrants explicit SIMD, try `fearless_simd`
   first on the variance loop or a measured batch consumer. Compare against
   the best safe baseline, including dispatch, tails and scratch space.
3. Have independent QA check result bits, enclosures, first-error order and
   failure atomicity. Exercise v3 fallback on a host missing part of the
   optional feature set. Record the executed paths, dependency review and
   native Windows results under CHECK-19/20/21/25/26. Keep a change only
   if it preserves behavior, meets the predeclared benefit and stays within
   resource limits. Otherwise record the reason for rejection and when to retry.

## Scope and independent expectations

- Owners: workspace `Cargo.toml`, `.cargo/config.toml`, admitted policy/checkers,
  product Windows release-link/export path and direct allocation-observer profile.
- CHECK-19/20 subsets: the actual release profile must select level 3, ThinLTO and
  one codegen unit; `verify-release` inherits these settings. Healthy configuration
  passes, changed/missing optimization settings and mitigation/CPU overrides fail.
- Preserve overflow checks, explicit unwind qualification policy, nonstripped
  matching symbols and Windows CFG/ASLR/DEP. The original qualified configuration
  retains generic x86-64. OD-07's later v3 direction and pending migration are
  recorded in the follow-up below; historical checks do not qualify that floor.
- Windows compiler/Clippy and release cross-link answer build questions. CHECK-21
  native performance, effective mitigations, UI instrumentation and release gates
  remain separate. No faster-code claim, public-network training, tool installation,
  service/clock changes, signing or publication is included.

## Exploit-hardening closure — 28 November 2026

**Scope and authority:** this is a source-audit continuation at
`a95da288d07cb4fc1bf0ff925ec7f453eaa2d70b`, under OD-05/OD-07 and existing
CHECK-16/18/19/20/23/26. It implements the planning handoff from
[architecture §15.4](../docs/windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission)
and [hardening §6.4](../docs/windows-time-development-hardening.md#64-per-process-mitigation-qualification).
The review found coverage and qualification gaps; it did not establish a missing
effective OS protection or an exploitable defect. Build flags, source checks and
historical native receipts remain different evidence layers.

**Current coverage:** target Rust flags reach the selected rebuilt Windows code,
including generated Rust and selected path patches. They do not retrofit host
build scripts/procedural macros, native C/assembly, prebuilt standard libraries/
CRT or OS providers. The current UI links `nevrotick-ui`; Observe links the
Engine, wire, time-domain and Windows-native adapter graph. `time-core` and
`ntp-exchange` have no normal dependency edge into either current workspace
release binary; `windows-platform` belongs to the separate laboratory services.
Keep normal, build and dev edges distinct. The general Roughtime-only and combined
verifier profiles currently supply dependency-lane evidence, not a complete
Windows link/runtime result. The exact source/configuration and actual final
images must determine the next matrix.

The five labels below are local work items, not new CHECK IDs. **Source preparation
is ready when its existing owner reaches the affected slice.** Build, native,
signing and installed qualification require their existing admitted candidates,
environment and phase gates. This queue starts no campaign and does not displace
[development §7](../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent),
the Windows/fuzz/storage holds or UI-M0 D1–D3.

| Local work / existing owner | Prerequisites and concrete next action | Independent acceptance and finish / re-entry |
| --- | --- | --- |
| **B1 — bind every image to a role**; build/dependency owners, CHECK-20/26; W11-W05 owns the policy record | Source-ready from the exact manifests, selected feature graphs and direct build recipes. Implement §15.4's required manifest through the existing artifact/verification owners, covering every current and planned executable and its actual module/build inputs: UI, Observe, both lab services, the CNG/TLS automatic main plus three declared binaries including feature-gated init-probe, allocation observer, generated native-observer helpers, and future production Engine/Broker/helper/updater entry points. Include selected patches/generated Rust, C/assembly, prebuilt std/CRT/providers, managed hosts and the optional resource DLL. Mark missing production composition as planned. | Independently reconcile the roster with Cargo targets/features, direct recipes and emitted/staged payloads; a dev-only edge or host tool cannot count as linked product code. Every row identifies role, image class, activation owner, source/toolchain/features and required versus observed evidence. Finish the source roster with all omissions resolved or a named dependent blocker; reopen affected rows on target, feature, dependency, generated-input or payload changes. No native coverage follows from enumeration. |
| **B2 — match the PE gate to the artifact**; build/artifact owner, CHECK-19/20/26 | Source-ready after B1 identifies each class. Reconcile [`windows_pe.py`](../scripts/windows_pe.py)'s EXE-only, exact-`0xA00` profile with future independently justified `0x800` static-import profiles and code-bearing DLLs. Resolve [`verify-time-domain-windows-allocation.py`](../scripts/verify-time-domain-windows-allocation.py)'s narrower AMD64/PE32+/DllCharacteristics gate by sharing the appropriate complete reader or explicitly enforcing its narrower diagnostic claim. Preserve the separate resource-only DLL reader. | For each selected profile, independently inspect required load-config/CFG, CET, sections, relocations, import mask and debug/PDB identity beside healthy and deliberately incomplete artifact controls. An eligible `0x800` image must use that declared expectation; no broad mask acceptance or weakened EXE gate. Code DLLs require their own applicable checks; a validated no-code resource DLL gains no executable CFG/CET credit. Finish source enforcement separately from actual emitted-image qualification; re-enter after the checker, profile, linker or final bytes change. |
| **B3 — close native and prebuilt coverage**; build/security with native dependency owners, CHECK-16/20/26 | Source-ready after B1. Record exact C/assembly flags and emitted-object/library coverage independently of Rust flags. The current UI and service C-entry recipes select strong stack protection and CFGuard; determine whether protected pre-CRT frames are emitted and, if so, how their cookie is initialized before use. Assess supported Spectre protection for sensitive native paths and the exact CRT/library variant, including uncovered prebuilt std/native code. | Use compiler/object/source evidence appropriate to each component; a CFG-positive final EXE or absence of literal `/GS` settles neither whole-graph coverage nor a C-stack defect. Distinguish MSVC `/sdl` and Spectre switches from supported pinned-Clang/Rust mechanisms. Finish with implemented coverage or a concrete supported/incompatible/unavailable disposition, owner and remaining evidence; reopen on compiler, object, library or entry-order changes. Missing coverage remains open required work where applicable. |
| **B4 — separate diagnostic hosts and children**; existing allocation/native-observer and W11-W08 owners, CHECK-16/19/20/26/27 | Source-ready after B1 identifies each direct/generated executable, managed C#/PowerShell host and compiler/runtime input. Declare which fixed product flags are inherited, which diagnostic-only CPU substitution is already admitted, and which JIT/interop/supervision requirements belong to the host. Keep Observe and all four CNG/TLS entries in their explicit diagnostic roles; absence of the UI/service startup sequence is an applicability/readiness task, not evidence that OS mitigations are disabled. | Independently compare actual host/child recipes and artifacts with each profile; a protected Rust child cannot qualify its CLR/PowerShell observer. Useful observation, bounded cleanup and diagnostic failure must remain distinguishable from product behavior. Finish the declared source/artifact scope without promoting it to shipping qualification; native observation stays held until its existing gate, and changes to host, generated code or child policy invalidate affected evidence. |
| **B5 — reconcile the final build with installed protection**; build plus W11-W05/W11-W10/S6.4/P6/P7, CHECK-16/18/20/23/26 | Source preparation follows B1–B4; final execution is held on the admitted complete graph, actual packaging/signing choices and applicable native gates. Feed the exact build and artifact identities into the [Windows closure queue](windows11-integration.md#exploit-hardening-closure--28-november-2026), [GUI queue](slint-gui-handoff.md#exploit-hardening-closure--28-november-2026) and existing package/signing owners. Reconcile build, signed, distributed and installed inventories, including supported individual-file signatures and resource-only content identity. | Finish only the evidence layer actually observed. Final closure requires effective per-role policies, healthy operation, required denial and startup/lazy/recovery/shutdown module coverage for exact installed images under real launch owners. Failed, audit-only, unsupported and unexecuted results stay distinct. Re-enter on affected source/feature/compiler/package/signature/OS/hardware/launch changes; no previous fixture result substitutes for the changed candidate. |

When selecting a row, freeze its finite case/work budget in this task and stop on
its stated exit or concrete prerequisite failure; retry only after the relevant
input or justified method changes. [OD-22](../docs/nevrotick-owner-decisions.md#26-od-22--sanitizer-qualification-cadence)
keeps routine sanitizer qualification at coherent module completion and the
applicable product matrix before V1. Such diagnostics contribute their declared
instrumented coverage; they neither postpone required startup integration nor
replace final Windows exploit-protection evidence. No new tool, dependency,
signing provider or verification campaign is selected here.

### B1 first source child — bind the current Windows export pair

After the `e89066b` pull, the selected independent source child binds the existing
`verify.py::export_windows_artifacts` UI/Observe assignments through the existing
verification manifest. `plan-code-change`, `security-build-deployment`,
`evolve-data-contracts`, `qa-contract-tests` and `qa-static-checks` own the source
and checks. The strict configuration reader and direct exporter share one closed
section validator. An alternate source checkout must use its own declaration.
Role names, target/entry references and required features must agree with the
selected Cargo target; unknown, duplicate, substituted or malformed rows refuse.

This first child covers the current workspace release export pair only. The
remaining B1 image roster, per-image/module graphs and full W1 runtime schema
are still open. A fixed pending-qualification state cannot be changed into an
observed/enforced claim. The Rust entry reference does not qualify pre-CRT C,
toolchain or loader execution; its separate owner remains explicit. No native
mitigation setter, target flag, receipt field, signing or package route changes.

Independent plan review required validation from the helper's `source`, preservation
of the existing receipt shape and a precise failure boundary: before PE/PDB reads
or payload/public-output creation. An outer private staging directory may already
exist and keeps its existing cleanup contract. Healthy sealed PE/PDB export must
remain useful beside missing/duplicate/unknown role, incorrect target/entry/
feature, role substitution and false-qualification controls.

Budget: one focused isolated Python checkpoint over the new role controls and
existing Windows export/publication controls, with two causal repair passes and
one final independent source review. Keep actual failures and consumed runs.
These inert source/artifact controls need no Rust build or Windows execution;
the existing WSL-root reserve and earlier UI compiler allocation failure still
block the separate Rust checkpoint. No native, coverage, mutation, sanitizer,
installed or release pass follows from this child.

**Source checkpoint:** the shared strict reader now returns immutable checked
UI/Observe records from the supplied checkout. The exporter reconciles both
records before opening either PE/PDB pair; original receipt keys, complete-pair
admission and publication behavior remain. The record explicitly limits entry
coverage to the Rust source and leaves complete-role qualification pending.
Fresh independent source review found no material issue in this child.

The first isolated Python cohort passed 76 role, strict-policy and existing
export/publication tests in 2.359 seconds. The additional 48 product-admission
tests reached three diagnostic assertions whose expected older guard was now
preceded by the mandatory role check. All three malformed inputs were refused.
The repair assigns the specific new source/entry diagnostic only to those
faults, retains the original diagnostics elsewhere and pairs restoration with
healthy admission. The final frozen cohort passed all 124 tests in 8.603 seconds.
Syntax and whitespace checks passed; no cast, suppression or additional tool was
introduced. These runs used inert artifact bytes and executed no Windows image.

The exact source/control receipt is
`~/.local/share/nevrotick/b1-export-role-bindings-20261128.mcqrhid4/receipt.json`,
SHA-256 `49eec60b8422517212e84e4ade7e9e92f2b4fd5816058e5351a57543a8420ca1`.
It retains the initial failures, final logs, twelve source/input pins, the patch
and the new untracked control file. This is partial B1 enforcement for the two
existing exports. The remaining image roster and module attribution, W1/G1,
actual artifact/native/installed qualification and applicable metric/sanitizer
checkpoints remain open. Changed verifier/manifest inputs require re-admission
of dependent current-candidate recipes; earlier hash bindings are historical.

### B1/B2 allocation-observer pair admission — 28 November 2026

The next independent source child covers the existing test-only allocation
observer, not a new product executable. Its role is a console diagnostic emitted
by `verify-time-domain-windows-allocation.py::build` from
`policy/time-domain-windows-allocation-observer.rs` and the admitted `time-domain`
library/dependency artifacts. The fixed basename is `NevroTick-<uuid>.exe` with
matching PDB; activation belongs only to that script's explicit native lane and
its generated bounded ordinary-user supervisor. Debug, release and verify-release
retain the admitted compiler/std, exact `ENV.MSVC_FLAGS` (`0xA00` loader profile,
CFG/CET and v3) and existing profile flags. No runtime or shipping-role qualification
is claimed. This identifies the artifact needed for B2; the complete B1
machine-readable image/module roster remains open.

| Stage / skills | Required change and useful/refused observation | Evidence / remaining owner |
| --- | --- | --- |
| Scope and independent plan review; `plan-code-change`, `security-build-deployment`; B1/B2, CHECK-19/20/26 | Trace the actual build-export and native-staging calls. Existing full target flags justify the unchanged shared console-EXE `0xA00` reader. | Independent scouts agree the class is source-ready. No shared PE-mask relaxation or Windows execution is needed for this source child. |
| Producer/consumer evolution; `evolve-data-contracts`, contract enforcement | Admit one bounded EXE/PDB snapshot pair through `windows_pe.py` before retaining either artifact; retain the admitted bytes/hashes and matching GUID/age. Native admission must recheck both original artifacts before creating its Windows directory or dispatching. | Outer build/native evidence advances to schema 2. Schema-1 receipts remain historical and cannot authorize the new native consumer; allocator counter JSON retains its separate schema 1. |
| Focused controls; `qa-contract-tests`, `qa-test-planning`, `qa-static-checks` | Independent complete PE/PDB healthy controls beside the old 160-byte header, missing CFG/CET/relocations/loader protection, wrong subsystem/RWX, missing/swapped/stale symbols. Observe refusal before retention or native staging. | One focused RED/GREEN cohort plus one final existing allocation/PE regression checkpoint, at most two causal repair rounds and one fresh source review. No compiler, native, fuzz, mutation or sanitizer execution is selected. |

The existing shared reader bounds and source/tool admission stay mandatory.
Static declarations and matching symbols establish neither effective OS policy
nor absence of allocator faults. Actual emitted-image and supported-Windows
qualification, complete B1 module attribution and affected metric gates remain
with their existing owners. This budget is independent of the closed P5 UI
checkpoint and does not reopen its test-build retries. Symbol generation is
configured but actual PDB filename/page-size evidence is unavailable in the
retained old artifacts; a new pair must pass the fixed default reader profile.

**Source checkpoint:** the actual build now admits the full console EXE/PDB
pair through the unchanged shared reader before retaining either file. It writes
the admitted snapshots and records both hashes plus CodeView/PDB GUID and age.
Native admission rechecks the original pair and frozen record before creating
its Windows directory, then stages only the admitted executable bytes under its
new name. Original symbols remain retained on Linux and are checked again at
final readback. TerminalServerAware remains optional. Shared PE/PDB and immediate
control sources are now included in the explicit initial/snapshot/bookend input
map; the independent reviewer caught and resolved the initial reader-pin omission.

The admitted RED specimen showed the old header-only reader accepting a 160-byte
flag-bearing file despite the new complete-artifact expectation. The focused
cohort then passed 25 controls. The first broader run reached 124 tests with two
sparse-file fixture setup errors at the harness's 64-MiB file ceiling; this was
not a product refusal or a pass. The corrected harness permits 128 MiB for those
known boundary specimens while retaining 512-MiB AS, 90-second CPU, 120-second
wall, one CPU, read-only source and credential-free/network-isolated execution.
No product/compiler resource limit changed. A direct native-receiver case also
reproduced an untyped `RuntimeError` on a cyclic artifact path; the receiving
guard now returns `Incomplete` before staging.

The final combined allocation/PE/Windows-export controls passed **126 tests in
10.346 seconds**. They include actual native-receiver refusal before directory
creation/dispatch and both normal staging and post-admission replacement of the
original EXE/PDB paths. Dispatch is mocked; no Windows program was executed.
Afterward, two explicit declaration annotations were added. Their normalized
executable AST matches the retained tested source; syntax/whitespace and source
identity were refreshed, and independent review confirmed the annotation-only
delta. This justifies reuse of those behavioral observations, not new runtime
validation from types. No mypy/compiler/coverage/mutation result is claimed.

The source/patch/log/identity receipt is
`~/.local/share/nevrotick/b2-allocation-pair-20261128-x_rsxm6l/receipt.json`, SHA-256
`cef20326e9ebe2d70f41eb826d653fa3072736b9c5c5fb46690d9f5eafa39982`.
It preserves setup failures, REDs, both final attempts and the pre-annotation
tested runner. Fresh independent final source review found no remaining scoped
material issue. The finite source/checkpoint budget is consumed. This completes
this B2 allocation-admission source child; actual new MSVC emission, PDB naming/
page-size and supported-Windows outcomes remain unqualified. Complete B1
machine-readable image/module attribution, other B2 profiles and all applicable
native, metric, sanitizer, signing and installed-product gates remain open.

### B3 pre-CRT stack-cookie observation — 28 November 2026

The next qualification question is the existing conditional requirement for the
two separately compiled C entries: determine whether the selected strong stack
protection emits cookie-dependent frames before CRT startup. This is component
artifact evidence, not another whole-product build or a source rewrite.
`security-build-deployment`, the unchanged CPU-entry contracts,
`qa-environment-preflight`, `qa-test-planning` and `qa-positive-paths` own it.

Reuse the retained UI `entry.obj` and service `service-entry.obj` only after their
recorded compiler/library pins, exact compile flags, current C/header bytes and
object hashes agree. The independent source review found the no-LTO C inputs
unchanged; new Rust/catalog inputs do not change these exact objects. They do
invalidate any broader final-image or runtime reuse. Inspect the complete symbol
and relocation records with the already pinned LLVM reader. Calibrate observation
with one benign address-taken stack-buffer helper compiled under the same Clang
Windows object flags, once with strong stack protection and once without it.
The latter is a control artifact only; no product protection is removed.

Budget: one tool/source/object admission pass, two control-only Clang compilations
and four object readbacks, at most 30 seconds per command / 180 seconds total,
one CPU, 1-GiB AS, 15-second CPU, 128 descriptors and 8-MiB output-file ceiling.
Use credential-free, network-isolated read-only inputs and one owned work root.
Stop on a pin/binding failure or non-discriminating controls; no install, Cargo,
Windows execution, mitigation mutation or automatic retry is selected. A current
object with cookie references requires a separate causal startup-order repair;
absence closes only this conditional observation for those exact C objects.

**Observed result:** the pinned-source/tool/object admission passed. Both
control compilations and all four complete COFF readbacks returned zero in
1.111 seconds total. The protected control contains relocations to
`__security_cookie` and `__security_check_cookie`; its unprotected neighbor
contains neither. Neither exact retained product entry object contains those
symbols or `__stack_chk` references. Independent raw COFF review confirmed the
symbol/relocation observations. This closes the conditional cookie-reference
question for the two C objects only. It does not qualify final-image startup,
CRT behavior, every native dependency or Windows runtime mitigation. Product
strong stack protection remains selected; no entry-source change was needed.

The full source, tool, receipt and object bindings, commands and readback logs
are retained under `~/.local/share/nevrotick/b3-precrt-20261128-ltv7_51k/`.
`receipt.json` SHA-256:
`d5525d519c8e8cbfe2b17d383ed64be2b7287e7b088fd7d8d16cd68ee212e225`.
The UI object is `eef45628c5d35e6faa1dae6954da700043b7a54a777bf27dd2d1b0a5adbb2b7b`;
the service object is `4e6b70fb7b0ffc723c0f617dd2a724da9accdd8ab2ed22dbca5905feab023575`.
The finite budget is consumed, with no Cargo build, Windows execution or product
protection change. Complete B1 module attribution and native/final-package
qualification retain their existing owners.

### B1 laboratory service role binding — 28 November 2026

The next source child binds the two existing standalone laboratory service
targets in the same verification manifest, through a separate closed section.
`plan-code-change`, `security-build-deployment` and contract/regression QA own
CHECK-20/26 attribution. Reuse the immutable role record and bounded source
reader; retain the workspace UI/Observe section's exact two-role contract.
Both service entries remain fixtures with pending complete runtime qualification.
The cross-link receiver must validate current bindings before setup and the
copied read-only source before compilation, then record each admitted image's
binding and the selected ordinary or guarded preentry owner. Library-test
artifacts cannot receive service-role attribution.

Independent expectations cover the real export record, missing/duplicate/crossed
roles, substituted package/entry/features, redirected source and false runtime
claims, with ordinary and guarded healthy exports. The existing graph, source,
PE/PDB and publication checks remain mandatory. Budget: one focused source-test
cohort and one final combined role/export regression checkpoint, two causal
repair rounds total, one fresh independent source review, 120 seconds per test
command, one CPU, 512-MiB AS and 128-MiB output-file limit. No Cargo compilation,
Windows execution or metric campaign is selected. Required source identities
change and need fresh admission before a later real cross-link.

**Source checkpoint:** the separate closed manifest section and immutable rows
now bind the actual service package, declared binary paths, empty required
features, console/fixture classification and pending runtime qualification.
The cross-link owner checks the original source before cache/work setup,
rechecks the copied source before compiler dispatch and uses those copied rows
in each retained artifact record. Ordinary and guarded routes retain distinct
selected preentry owners; library-test artifacts receive neither service field.
Existing source bookends, graph, PE/PDB and publication checks are retained.

An actual mocked export produced the intended pre-change RED because its record
lacked `source_role`. The focused role cohort passed 16 tests. The final combined
role/strict/service-export/PE/verifier/text-generation run reached 349 cases:
348 passed and one kernel-limit control failed because the outer harness's hard
ceilings prevented its declared child limits. A targeted rerun of that same
control passed with the original soft limits and sufficient hard ceilings for
its exact 4/8-GiB AS, 300-second CPU, task/descriptor/file probes. No compiler or
package code runs in that control. Its parent limits remain unchanged, as the
test independently checks. The earlier import-only setup failure without a
private HOME and both failed logs are retained; neither is product RED or GREEN.
Fresh independent source review found no material issue in the combined patch.
The bounded source/checkpoint budget is consumed.
After execution, the new `baseline_entry` test parameter received an explicit
boolean annotation. With postponed annotations retained, its executable AST is
unchanged; the separate annotation readback binds tested and current bytes.

Raw outputs, the original RED, runner, source hashes and patch are retained at
`~/.local/share/nevrotick/b1-service-roles-20261128-1brasep9/receipt.json`, SHA-256
`cc4de55725bb526f29fb7507aba9f7069c277e21464129ce9a7ca012a7974251`.
These are source and mocked-artifact observations. A fresh graph/source
checkpoint and cross-link must admit the changed inputs before real emitted
service images can carry the new record. Complete B1 module attribution,
B3 prebuilt/native coverage, effective policy, final package/signing and
installed-service qualification remain open.

### Standalone strict-checker role-source custody — 28 November 2026

The independent `78bbbda` review identified a current B1 verification-integrity
gap: standalone `check-strict.py` validates four workspace role sources outside
its snapshot/hash/final-recheck set. `qa-failure-triage`, contract implementation
and regression selection own the causal repair. Capture those bounded no-follow
inputs separately from parsed TOML configuration, validate the captured bytes,
record their digests and recheck them before standalone success. The broader
product verifier's inventory is retained; no product-export bypass is inferred.

Use actual standalone `main()` controls with environment/tool inspection mocked:
unchanged source, each role input changed after admission, changed live source
after capture but before validation, and restored healthy source. No Cargo or
native work is selected. Budget: one focused RED/GREEN cohort, one affected
combined strict/role/export regression checkpoint, two causal repair rounds,
120-second wall/90-second CPU per test command, one CPU, 512-MiB AS and 128-MiB
file ceiling. Independent source review must reconcile captured/validated/hashed/
rechecked identities. The accompanying eight allocation-test return annotations
are a separate clarity-only edit, with AST comparison and no new runtime tests.

**Observed closeout:** actual standalone `main()` returned success after an
owned UI manifest changed during mocked environment inspection, and its healthy
receipt lacked the four role hashes. The new controls retain both pre-change
RED observations. The repaired standalone path captures bounded immutable source
bytes, validates that capture, emits `role_source_sha256` and rechecks those
same paths through the bounded no-follow reader before passing. Configuration
parsing still sees only its TOML roster. Default product/service callers retain
their live source admission and existing outer custody guards.

The focused cohort passed 18 cases. The final affected strict/role/service-export/
product-export cohort passed all **173 tests in 25.280 seconds**, including the
captured-before-validation mutation, each later edited role source, restored
healthy cases and malformed supplied snapshots. A fresh independent source
review found no material issue. Environment/tool inspection is mocked in the
standalone controls; this is no Cargo, Windows or final-artifact qualification.
The finite repair/checkpoint budget is closed.

Exactly eight allocation-test methods introduced by `78bbbda` now declare
`-> None`. Postponed annotations remain enabled, and an AST comparison with
only those annotations removed is identical to the reviewed source. No method
body, argument or runtime assertion changed; no annotation-counting or new
behavioral test was added for this clarity-only correction.

The existing B1 evidence root retains the RED/GREEN/final raw logs, source map,
patch and annotation comparison in
`~/.local/share/nevrotick/b1-service-roles-20261128-1brasep9/strict-custody-receipt.json`,
SHA-256 `96325e1ce2596b94992a26acb8019e154ce08735cd18adcfe1c1fba5813e09d3`.
The review's catalogue-migration issue is addressed in `fa1d7dc` and `b4ae328`
as recorded in the GUI handoff; current hosted product execution retains its
own result and must not be inferred from the commit titles or these Python tests.

### B1 standalone CNG/TLS diagnostic source roles — 29 November 2026

The next B1/CHECK-20/26 source child starts from `93204c570fa5e568a7c832262a46a86bd14e36d0`
in an isolated detached worktree. `plan-code-change`, `security-build-deployment`,
`evolve-data-contracts`, contract and static QA own this source-only step. The
existing closed immutable role record now binds the standalone CNG fixture's
automatic main and three declared binaries, including the `init-probe` feature
forwarding edge. The separate five-file source snapshot, exact package/target
roster, auto-discovered `src/bin` entries, pending runtime state, source hashes
and final live recheck are admitted by standalone `check-strict.py`. The existing
workspace UI/Observe and laboratory-service sections retain their own rosters.

Independent controls require four healthy immutable source bindings; refuse
missing, duplicate, foreign and crossed rows, false qualification, package,
entry, target and feature substitutions, extra declared or auto-discovered bins,
redirected/oversized/missing sources and changed source after capture. A CNG
source refusal occurs before tool inspection; restored source remains healthy.
The selected finite checkpoint uses one focused role cohort, the affected
strict-policy cohort and one actual standalone strict invocation, each bounded
to 120 seconds wall, 90 seconds CPU, 512 MiB address space and 128 MiB output.
Two causal repair rounds are available; no Cargo, native Windows or PE campaign
is selected for this source child.

The initially executed focused role cohort passed 27 cases, the strict-policy
cohort passed 45, and the actual standalone strict command returned `PASSED`.
The final source candidate adds two standalone refusal controls after that first
run. Its final focused role cohort passed 29/29, the strict-policy cohort 45/45,
and the actual standalone command returned `PASSED`, with exit zero in every case.
Raw logs remain under `/tmp/nevrotick-b1-cng-source-93204c5/`; the final role log
has SHA-256 `33df4f42280197ed8817de083d77089648c48c872fc331ffc9f53dcbaf5fa29a`,
the strict-policy log `d6f5c20cb5b82f80e1d21ab629707291638c8b5a49a98947d8e6e288bfd8dd02`
and the standalone log `b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984`.
These checks establish code-owned source attribution only. Complete module/build input
closure, actual emitted PE/PDB and startup effects, linked native/provider code,
supported Windows behavior, complete MSIX/signatures and installed protection
remain open under B1–B5 and W11-W05/W11-W10. The main and init probe still need
an identified checked-in laboratory activation owner; client/peer controller
source is not native qualification.

**Fresh-review repair, same source child:** an independent reviewer found that
adding `features = ["fixture-init-probe"]` directly to the selected Windows
`rustls-cng-crypto` dependency bypassed the initial check of the root feature
forwarding edge. The new actual source-admission control produced the intended
pre-repair RED: 30 role tests ran, 29 passed, and only the direct-vendor-feature
case failed because `Incomplete` was not raised. The first failure is retained at
`/tmp/nevrotick-b1-cng-source-93204c5/roles-vendor-red.log`, SHA-256
`a94372e706320929e99b63ba4a0404bb8ca8dcf027df5ff94df489f5785b904a`.

The causal repair requires the exact selected Windows dependency declaration
(`=0.1.2`, `default-features = false`, no explicit feature list), and refuses
another direct declaration or alias for that vendor in this standalone Cargo
manifest. Controls also refuse omitted or enabled vendor defaults and an alternate
Windows target declaration, then restore the healthy candidate. The final role
cohort passed 31/31, the affected strict-policy cohort 45/45, and standalone
`check-strict.py` passed. Final logs in the same directory are
`roles-vendor-green.log` (`d9f7b509b61f7c8747580cfaf669b2759af3b0c4eda434392eb7960928e93f97`),
`strict-policy-vendor-final.log` (`dbf59354aa42bbcddff97ef1ea8602b7109c7b4938b056a22c3d50d3ca359a95`)
and `standalone-vendor-final.log` (`b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984`).
The repaired checker and role-test SHA-256 values are
`56fc79be5f9b1bc5d9f43399da07341f687cf9d1091133a255165d70f6bbcb50` and
`04339013aecf591fdf467bd8adc86b5df5b2cdc5a3573ffaa819390488ba1ae6`.
One of two allowed causal repair rounds was used. Complete transitive feature
unification, linked modules, emitted PE/PDB and native policy still require their
separate B1–B5 evidence; this source control does not qualify them.

**Second and final bounded repair:** fresh review found two additional ways for
the selected manifest to evade the first direct-dependency check. TOML integer
`0` compared equal to Python `False` in the selected dependency dictionary;
a `[workspace.dependencies]` alias with `fixture-init-probe` could be inherited
through `{ workspace = true }` without exposing its package name in the scanned
direct table. Two separate actual source-admission controls produced the intended
RED: 33 tests ran, 31 passed and exactly these two refused-case assertions failed
because `Incomplete` was not raised. The original failure is retained at
`/tmp/nevrotick-b1-cng-source-93204c5/roles-workspace-bool-red.log`, SHA-256
`a7292774e163f043cbe2c0624ea3a3a9c589d7154013d48577fdb3888ccff3a4`.

The final checker requires a boolean `default-features = false` on the selected
Windows vendor dependency and the exact current standalone `[workspace]` shape,
which has no inherited dependency table. The healthy source remains accepted;
the final role cohort passed 33/33, strict policy 45/45, and actual standalone
strict admission returned `PASSED`. Final logs are
`roles-workspace-bool-final.log` (`ad2217fa85cd2b84dbb05fe218fd570b2cfd7a27129752c096965b6f91380d4a`),
`strict-policy-workspace-bool-final.log` (`50a4b11e9a6bb7bc550a12cec1eabaa48977e724f7314baca1720aeeb7fed02a`)
and `standalone-workspace-bool-final.log` (`b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984`).
The checker and role-test SHA-256 values are now
`e5cd46bf05622afd38a9fd7456e90f2b2b0811604409a38ed8929b677b956543` and
`88784df3e32e4b3b935a0190ce03219bde5347dc7f1f409392db23a921457897`.
Both allowed causal repair rounds are consumed. Any further source-policy issue
must be reported as incomplete under this checkpoint; it cannot be retried by
renaming this slice. No Cargo graph, linked binary, Windows policy or package
qualification follows from these source checks.

### B1 CNG laboratory activation source child — 29 November 2026

This separate CHECK-20/26 source child starts from staged tree
e669aa0985c1b8a8cbaad4da365641acd578328e in an isolated worktree.
The existing four CNG role rows remain diagnostic and runtime-pending. Their
public-API main and feature-gated initializer probe now identify the same
checked-in guest-only launch owner, tools/windows-sandbox/cng-lab-launch.ps1.
The standalone strict reader adds that exact bounded source to its immutable
snapshot, hash receipt and final live recheck, and requires its reviewed
SHA-256 fe13b0ebca8a7068fed2eaec77332e189c25b45a1f5469340972137533676128.
The Cargo role admission still requires the automatic main, exact declared
init-probe bin and root feature forwarding; the launcher selects only those
two image names and their distinct closed case sets. The separate frozen
Windows build commands are recorded in the fixture README. A supplied image
digest and this source link do not establish which graph produced PE bytes.

The launcher accepts only exact role/case labels and a bounded RunId, checks
the selected guest username/build/bitness markers and nonredirected fixed input
and output leaves, holds read-only controller and image handles while checking
their supplied hashes, launches one child with only its fixed case, caps each
output stream at 4 KiB and the original monotonic deadline at 20 seconds,
and attempts kill plus bounded exit/reap on every incomplete path. The
post-exit source/image reads also precede the final deadline check. Blocking
native calls, file I/O and process start need an independent external
watchdog; the markers prove neither actual Sandbox identity nor an unelevated
token. Exit zero is labelled only as a laboratory child observation. No native, provider,
Windows Sandbox, PE/PDB, package, product or release execution occurred here.

The initial role cohort passed 46/46, but source review found that a
case-insensitive PowerShell hashtable lookup would have admitted a differently
cased role spelling. The one causal repair replaced that lookup with an exact
closed role comparison and added a source-drift negative. The first source role
cohort passed 46/46; strict-policy controls passed 45/45; actual standalone
strict admission returned PASSED. Those pre-review logs under
/tmp/nevrotick-b1-cng-activation-checks/ have SHA-256 values
4b07a2dd36662bb486c63bf86226ed243fbff6451be503fe38a4e0ce9adfbb0d
(roles-final.log),
258044ffa526b46478604d6dad3e5b32e88f4b23d8a74099bd936bd898c0cf1a
(strict-policy-final.log), and
b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984
(standalone-final.log). The source controls reject missing, crossed, extra,
feature-bypassed, redirected and post-capture-changed recipe/role inputs and
restore the healthy candidate. The runner itself has not been parsed or run
under PowerShell on an admitted Windows guest; source-only guards do not prove
runtime cleanup. B1 complete module/build input attribution, B2 PE/PDB,
B4 host/child policy and B5 installed/native protection remain open.

**Fresh source review and final repair:** a reviewer found that a child could
exit after HasExited returned false but before Kill, causing Kill to throw and
skip the only WaitForExit call. The launcher now attempts the bounded exit/reap
observation independently after a failed kill. The same review required the
post-hash deadline check, source-visible types on consequential PowerShell
state and the narrower guest-marker claim above. The source control now also
rejects removing that wait or final deadline check. This consumed the second
and final causal repair round for this activation child. The final launcher
SHA-256 is the pinned value above. The final focused cohorts passed 46/46 role
tests and 45/45 strict-policy tests; standalone strict returned PASSED. Final
logs in the same directory are roles-review-final.log
(SHA-256 b6a4f62c8a28c8850173b0c6515131dace5298bc9b45a5e6bda4c00857ea4b4b),
strict-policy-review-final.log
(309d71da27aba3038e23726663fb74f791edd253552fc54f5d432a7d1da1ed5d)
and standalone-review-final.log
(b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984).
PowerShell parse/execution, native timing/cleanup and token/Sandbox-context
admission remain open for the separately owned Windows handoff.

**Independent-audit correction — 29 November 2026.** The later review of
`4a1cb788` and `9d16d3e` found two defects in this launcher. The host Windows
PowerShell 5.1 parser reproduced two missing-parenthesis errors at the split
`New-Capture` calls; the corrected script parses with zero errors. For exactly
the three cache cases, the parent now redirects stdin, writes the 23-byte
`NEVROTICK-CACHE-ARM-V1` line with LF and closes the stream so the child can
observe EOF before provider work. The other cases retain their original input
policy. The corrected source SHA-256 is
`39eb8644bc93ba78b5f1408cf1f8f8e7235ebca6e5d560221126ffaada9ec39f`,
now bound by standalone strict admission. The focused role controls passed
11/11, the combined strict-policy controls passed 46/46, and standalone
`check-strict.py --workspace --fixtures` returned `PASSED`. These are source,
parser and host-fixture checks. Actual launcher-to-child cache execution and
failure cleanup in an admitted Windows Sandbox, PE/build provenance, provider
lifetime and product qualification remain open under B1/B2/B4/B5. This
corrective finding does not rewrite the earlier two-round checkpoint.

**Conditional stdin-preamble prevention — 29 November 2026.** Source review
of `8ad0f73206f723c9424d32deb63531cdf3ed9b24` found that raw arm bytes alone
do not control the Framework-created stdin writer. Framework `Process.Start`
constructs it from `Console.InputEncoding` and enables `AutoFlush`; that writer
can emit the encoding's preamble before the later raw arm. This is a conditional
source risk, not a newly observed CNG failure. The separate S0.6 no-preamble
receipts qualify their own launchers, not this CNG activation owner.
For the three cache cases only, the parent now saves `Console.InputEncoding`,
selects `UTF8Encoding(false)` around `Start`, and restores the saved setting in
`finally`, including a failed or throwing `Start`. It records a successful
launch before restoration so failure cleanup still owns that child. The exact
23-byte ASCII arm, LF and EOF contract and other case input policies remain.
The reviewed launcher SHA-256 is
`6bd32f8874abeba767b7b5cb00b229b1bdf7dff351dabc264ba76cd80c0db602`,
with its existing strict source pin updated.

`manage-windows-sandbox`, `security-build-deployment`, `qa-contract-tests` and
`qa-static-checks` cover B1/CHECK-20/26's source boundary and preserved failure
ownership. The private candidate's first local role cohort passed 53/53 in
13.840 seconds and strict-policy controls passed 46/46 in 12.141 seconds;
direct CNG source admission also passed. Logs under
`/tmp/nevrotick-cng-preamble.oJE3y5/` are `roles-first.log` (SHA-256
`536bd8b770e58219c50acfced1ea03a323ba78cfc19fedebed211174b1570a48`),
`strict-policy-first.log` (SHA-256
`59f8ebb1a200ad231d21bdf774c993cd4949a6b7816f7a59d5b4240de103f656`),
and `cng-admission-first.json`. No local PowerShell parser is available;
source review is not a PowerShell parse result. No Windows execution occurred.
The next separately admitted native observation must capture the original
stdin bytes and EOF with BOM-bearing and controlled no-preamble encoding,
observe encoding restoration on successful and failed start, and retain actual
child exit/reaping and stream retirement. Cache/provider behavior and B1/B2/B4/B5
qualification remain open.

### B1 direct-rustc allocation observer role — 29 November 2026

The next source child binds the existing test-only allocation observer under a
separate closed `windows_allocation_observer_role` section. It is generated by
the direct `rustc` path in `verify-time-domain-windows-allocation.py::build`,
not a Cargo binary. The row fixes its generated EXE and matching PDB names,
Rust entry source, build/native owners, `time-domain` library, MSVC target,
three profiles, console subsystem, ordinary-user supervisor and pending
runtime qualification. The standalone strict checker captures bounded
observer and runner bytes separately from TOML configuration, records both
hashes and rechecks both before reporting success.

Build admits the same role before vendor/tool admission, uses its checked
source and target for the direct compiler calls, and records the role in
outer build receipt schema 3. Native admission reads one at-most-1-MiB
regular receipt through a no-follow path, hashes and decodes those same
bytes, and checks that file identity again before Windows staging and at
final readback. It compares the current role, profile, source hashes and
schema-3 receipt before creating the staging directory. Schema-2 receipts
are historical and refuse. Generated
image/PDB names are checked against the role. The existing complete PE/PDB
reader, exact `0xA00` console EXE gate, original pair recheck and source-map
bookends remain in force.

The final focused source-only cohorts passed **113 tests**: 36 role,
45 strict-policy and 32 allocation controls;
the standalone strict entry passed and recorded the two allocation-source
hashes. The tests cover healthy and missing/foreign/false-qualified roles,
bounded source snapshots, post-admission source changes, literal generated
EXE/PDB suffixes, schema-2 and altered role receipts, receipt swap during
read and after snapshot, oversized/symlinked receipts, malformed top-level
and lane shapes, and refusal before product/tool or native staging. Dispatch is
mocked; no Rust compiler, Cargo build, native Windows observer, fuzz,
mutation, package or product verifier ran in this child. Final role,
strict-policy and allocation logs are respectively
`/tmp/nevrotick-b1-alloc-roles-receipt.log` (`c95bb17f238e92d118f38a8d70ba6277202d1251c9a573001700d29d6fc0ccde`),
`/tmp/nevrotick-b1-alloc-strict-receipt.log` (`110e3b84c5394e6cb08a27157cc49125c62c6131079b723e3b6711021c7773d7`),
and `/tmp/nevrotick-b1-alloc-allocation-receipt.log`
(`a2a81a74e3695a6e9cd6d350755645e5ae97c1145337a5818cefbcf630fb437f`).
The strict receipt is `/tmp/nevrotick-b1-alloc-strict-receipt.json` (SHA-256
`1bd297628b50616afb0a526079ab8bfb9fba1847bca1769dc2f68c778b6d6588`).
The first command selected CPU 24 outside this environment's 0–13 affinity;
`taskset` refused before any test ran. The bounded retries used CPU 0.
Fresh source review found that the previous native lane hashed and decoded
separate live reads of its receipt. The single snapshot and pre-staging
identity check close that specific custody gap; the check's supported scope
is the bounded local file, not a native Windows execution result.
These are local source-policy results for the isolated stacked candidate;
current emitted-image/native, module closure, product and release gates remain
open under B1–B5 and CHECK-19/20/26.

### B1/B4 generated allocation supervisor source roles — 29 November 2026

The next bounded source child separates the OS-owned PowerShell host, the
generated `native-supervisor.ps1`, its Add-Type C# source for
`native-supervisor-adapter.dll`, and the existing direct-rustc observer child.
The closed managed-role table records each producer, receiver and pending
runtime boundary. The OS host remains an externally installed image whose
hash is read before native launch; its row does not borrow the observer child's PE
flags or establish a CLR/JIT mitigation. The adapter row identifies literal
C# source, not an independently admitted emitted DLL.

The strict checker snapshots the runner source, extracts its one literal
supervisor and C# here-string, and checks the source-visible script write,
fixed OS-host launch, Add-Type output and load relationships. It records
separate source hashes and rechecks the captured runner before success.
Build records both managed roles alongside the unchanged observer role in
receipt schema 4. Native admission matches that exact role/source record
before creating its Windows staging directory, checks the staged PowerShell
bytes against the literal source hash, and rechecks source/role identity
after execution. Earlier schema-3 receipts deliberately refuse. Existing
observer PE/PDB gates, original receipt custody and child-token checks remain.

Focused source controls exercise healthy host/script/adapter roles; missing,
changed and mismatched declarations; changed literal producer/load/host paths;
missing or substituted build-receipt source identity; and refusal before
build product admission or native staging. These checks are source-only and
mock native dispatch. Actual emitted adapter DLL bytes are reported by the
PowerShell supervisor but are not independently read back by the Python
receiving owner. PowerShell/CLR execution, effective mitigation, emitted DLL
custody, installed Windows behavior and product/release qualification remain
held under B1–B5 and CHECK-19/20/26.

The final incremental source candidate passed **116 focused Python tests**:
38 role, 45 strict-policy and 33 allocation controls. The standalone strict
entry passed and recorded separate supervisor and C# source hashes. Its
receipt is `/tmp/nevrotick-b1-managed-strict-receipt.json` (SHA-256
`cd3a9e4b524bb28c4648b8986df88943b594846517314de2b7e9ec699a299c6e`).
The role, strict-policy and allocation logs are respectively
`/tmp/nevrotick-b1-managed-roles.log`
(`99f58fe3270214b1679e2e26222effb103f1b38f23448777d28425c908067600`),
`/tmp/nevrotick-b1-managed-strict.log`
(`9482d8df1af9e480490be6764bad64788a2d1f50d978482798279e6942c0070e`),
and `/tmp/nevrotick-b1-managed-allocation.log`
(`7b7ee34eaf9729a5fe6eed8c304479049053cf6fa11d6e930de312b0a6949a0d`).
No Rust compiler, Cargo build, native Windows observer, fuzz, mutation or
package execution ran in this child.

**Managed-role schema audit correction — 29 November 2026.** A later review
found that Python dictionary equality admitted TOML Boolean `true` and
floating-point `1.0` as substitutes for the integer schema version `1`.
`windows_allocation_managed_roles` now requires the exact `int` type before
the closed dictionary comparison. The new control reaches both that reader and
`read_configuration`: integer `1` is accepted; Boolean, float and string
substitutes refuse. The focused strict-policy cohort passed 46/46 and the
strict-analysis configuration cohort passed 13/13. This repairs source
admission only; emitted adapter, native process and package evidence remains
under the existing B1–B5/CHECK owners.

### B1/B4 emitted allocation adapter byte custody — 29 November 2026

The subsequent isolated source child closes the Python receiver's missing
readback of the generated `native-supervisor-adapter.dll`. After the guarded
PowerShell result and child-cleanup record, the native lane now opens that
exact child under the original fresh directory through no-follow path
components. It requires a nonempty regular file within the existing 64 MiB PE
byte ceiling, stable file and parent-directory identity, and equality between
the SHA-256 of bytes actually read and the supervisor's `adapter_sha256`.
The same snapshot must remain unchanged before `status=passed`. Refusal keeps
the raw supervision and cleanup observations in the incomplete report. This
is byte custody only: it does not establish that Add-Type executed or loaded,
that the emitted DLL is a valid protected PE, or that PowerShell/CLR/native
Windows behavior qualified. The earlier source-role note above remains its
historical, narrower checkpoint.

The actual Python `native()` receiver is controlled with a healthy emitted
byte file and wrong digest, missing file, leaf/parent redirection, oversized
file and same-byte replacement after first readback. A separate bounded
snapshot control checks exact maximum versus one over and a named-file swap
during reading. The first attempted `unittest -k` selection used a literal
`|` and selected zero tests (exit 5); no pass is claimed from that attempt.
The corrected full allocation file passed **35 tests** in 2.161 seconds
(`/tmp/nevrotick-b1-adapter-allocation-tests.log`, SHA-256
`f84b3b5f6b4f72ae3bf8010eb2e8bbdba0e4ad54206228f084792a2a0b90c87f`).
The unchanged-role and strict-policy cohorts passed **38** and **45** tests
respectively (`/tmp/nevrotick-b1-adapter-role-tests.log`, SHA-256
`e285d8b8016cfd20da0fde595f891fa2c9f4597269e7f003734c491463c87bf0`;
`/tmp/nevrotick-b1-adapter-strict-tests.log`, SHA-256
`716c47020f9cb52f8e98555792cd2a50a5466149f43690f1584ac8bf6758fb42`).
The standalone `check-strict.py --workspace --fixtures` entry passed with
`/tmp/nevrotick-b1-adapter-strict-receipt.json` (SHA-256
`5b4c3a488343257e6a96603f0d558021cf5c91b14d30672832d67eba1767f984`).
An independent source reviewer found no defect in this narrow patch and did
not execute its tests. These are isolated source-fixture results; the shared
candidate and native/package qualification remain separate.

An adjacent preexisting resource boundary remains open: `native()` currently
calls `supervision.read_bytes()` before `decode()` applies `MAX_JSON = 1 MiB`.
The next bounded source child should read that original report through a
no-follow, pre-allocation size-limited snapshot, retaining a healthy report
and rejecting oversized, missing, redirected and changed reports before
parsing. No current pre-allocation JSON bound or native Windows result is
claimed here.

### B1/B4 bounded native supervision report — 29 November 2026

The immediately preceding open item is closed for this subsequent isolated
source child. `native()` now snapshots the original `native-supervision.json`
through the same no-follow regular-file reader before JSON decoding. The
reader requires 1–1,048,576 bytes, checks the original native-directory and
file identities before/after the read, and refuses oversized files before
reading their payload. A SHA-256 and byte count bind the decoded original
report, and an exact second snapshot is required before `status=passed`.
The raw file remains in the owned native directory. A parseable partial
supervision/cleanup record is retained in the incomplete Python report if
the native command fails; if the file is absent, redirected or malformed,
the snapshot/parse error is recorded while an actual command failure keeps
precedence. No report-file size or parse outcome is promoted into a Windows
execution pass by itself.

Source review found two related valid-JSON failure shapes after the byte
snapshot repair: extreme nesting can make `json.loads` raise
`RecursionError`, and shallower parseable nesting can make the later
incomplete-receipt `json.dumps` raise it. The shared bounded decoder now
normalizes parser recursion to `Incomplete` and limits parsed container
depth to 32 before placing values in any report. Its actual callers are the
two Cargo artifact-line readers, native observer output, the frozen build
receipt and this supervision receipt. The admitted producer uses
`ConvertTo-Json -Depth 16`; current inert fixtures for those callers have
maximum container depth five. These source/fixture observations justify
the common 32-depth limit for this child, without asserting all possible
Windows output has been observed.

An actual `native()` fixture checks ordinary success, a valid JSON document
at exactly 1 MiB, an over-cap file with a no-read sentinel, missing and
redirected files, named-file replacement during read and after parse, and
command failure with both a retained partial cleanup record and an absent
report. Additional actual-consumer cases use a 1,200-array valid JSON value
that must be rejected before storage/receipt serialization and a 10,000-array
value that reaches the decoder recursion guard. Both retain the original
command failure when its result is nonzero. A direct decoder control accepts
32 nested containers and refuses 33; every actual-consumer case also
serializes its retained Python report. Before the production change, the
focused one-test run failed in
five subcases and errored in three; it established missing hash/readback,
redirect handling and final-recheck behavior, not a passing test. Its log is
`/tmp/nevrotick-b1-supervision-red.log` (SHA-256
`2099754444d8adf05fa285c501d62e5cebf689aa814cc2631adbdbb8ade5523f`).
The first full allocation run after the change had one fixture-expectation
failure: a parent symlink is now refused before parsing, so no decoded
supervision object exists. The test was corrected to require the retained
command and snapshot error in that case; the first failure log is
`/tmp/nevrotick-b1-supervision-allocation-tests.log` (SHA-256
`f4e20e1a8bbd8b159659cfcfb5c331fafe3e4513ce5d0b81bcbb59314f33825f`).
The first full allocation pass of **36 tests** preceded the nested-JSON
challenge (`/tmp/nevrotick-b1-supervision-allocation-tests-final.log`,
SHA-256 `c125c26292d0709d44ec9ddff2b8679b4fccb671fcb7489a694f4ad549b5ad4a`).
After the depth repair, both focused controls passed (log
`/tmp/nevrotick-b1-supervision-deep-focused.log`, SHA-256
`0dd567ca4c1c62ba5f2f9f9c265eb7f88c158e8f37c53546185d47c618211620`)
and the complete allocation file passed **36 tests** in 3.700 seconds
(`/tmp/nevrotick-b1-supervision-allocation-final2.log`, SHA-256
`40c0cc49a88ec65b6a8c7971c31a25a51d484c4c81c2ea1cefa638222e8094af`).
Strict-policy and role cohorts passed **45** and **38** tests on that source
(`/tmp/nevrotick-b1-supervision-strict-final2.log`, SHA-256
`5ce98168fe7eb5c1df2c5a71dfd194f05a70a41db53f14021ae2e327d1f7c4cb`;
`/tmp/nevrotick-b1-supervision-roles-final2.log`, SHA-256
`0138ca80173ff327933ac01545bac0ebce05d1eda8c9bd88f7610025c70681cb`).
The standalone strict entry passed with
`/tmp/nevrotick-b1-supervision-strict-final2.json` (SHA-256
`5657e0bbd99a1cff7d58c41f3137ecb9322bf6c74f5b45a87db457b0686861b6`).
An independent read-only source reviewer found no remaining blocker in the
bounded receiver, depth refusal, command-failure precedence or file recheck.
This is an isolated source-fixture result. Actual PowerShell/CLR execution,
emitted DLL PE/profile admission, Windows runtime and complete product/package
qualification remain held under B1–B5 and their existing owners.

### B1 optional event-resource DLL source role — 29 November 2026

This bounded CHECK-20/26 source child binds one optional ScmFixture image,
`nevrotick-test-events.dll`, as a resource-only DLL in the existing verification
manifest. The closed fixture row identifies `metadata/build_event_resource.py`
as producer, `metadata/event_resource_pe.py::read_resource_dll` as the unsigned
no-code reader, the explicit `msix/prepare_payload.py::event_resource_image`
payload route and `msix/check_package.py --include-event-resource` package route.
The builder retains its exact `/dll /noentry /nodefaultlib` link profile. The
default `metadata/product.toml` still leaves `diagnostics.provider` pending under
W11-W08, so this row selects no production provider or default package payload.
Its activation and signed/installed resource outcomes remain pending. It grants
no CFG/CET or process-mitigation credit and changes neither the EXE `0xA00`
gate nor any possible, separately justified `0x800` profile.

`check-strict.py` now admits bounded immutable snapshots of the five checked
source files, matches the exact role and selected producer/reader/optional-route
syntax, records separate source hashes and rechecks live source before standalone
success. This structural source control does not prove arbitrary reader/linker
semantics, emitted image bytes, signed representation, native loading or installed
provider behavior. Those remain with their existing MD-P4, W11-W08/W11-W10 and
B1–B5 owners; complete image/module attribution is still open.

The initial actual strict-path RED had four intended failures: missing, crossed
and falsely qualified resource rows passed configuration admission, and a changed
producer after snapshot still allowed standalone success. Independent source
review then found three more false accepts in the first candidate: a default-on
package option, a reader return before its PE check and a post-assembly linker
argument. Each was reproduced by a separate failing in-memory source mutation.
One causal repair round made all three refuse. The reviewer rechecked those
specimens and found no remaining scoped material issue.

The final focused role/strict-policy cohort passed **90/90** in **15.383 seconds**
with exit zero. The actual standalone `python3 -B scripts/check-strict.py`
returned `PASSED` with exit zero; its own message retains pending application
workspace and critical-code gates. Logs are
`/tmp/nevrotick-b1-resource-red.log` (`31f79d9ceedeaf647b29fc7f27cf050454d6c70dbe87b558d4f88b5fd69980ef`),
`/tmp/nevrotick-b1-resource-review-red.log` (`4258100c0b26955932277137c76025bc05fbc752271b260890e435371d530fb0`),
`/tmp/nevrotick-b1-resource-focused-final.log` (`c5e4842ff0a011a22bc79605e7e2913567801eae4ecf3da5fb6bd77399ae2c11`)
and `/tmp/nevrotick-b1-resource-strict-final.log`
(`b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984`).
One reached indirect test fixture needed its existing source roster repaired:
`scripts/verify.py::admit_product` calls the strict configuration reader, but
`scripts/tests/test_verify.py::ProductAdmissionTests` initially omitted even the
earlier CNG source-role inputs. Its healthy graph control failed at that missing
source before reaching the new event row; this is a fixture setup failure, not a
product RED. The single fixture copy list now includes the existing CNG and
allocation inputs plus this event-resource roster. The same healthy graph
control and its missing-member refused neighbor each passed, one test per
command. Their RED, healthy and refused logs are respectively
`/tmp/nevrotick-b1-resource-product-fixture-red.log`
(`ac0f27848d2d0b85f59bc8415629b85a0a66e95ec5491dd4eae5214f67d1592f`),
`/tmp/nevrotick-b1-resource-product-fixture-green.log`
(`f858292fd414d2f142fab0cb592bbe994624bddd944d16796164c4411ec6fb12`)
and `/tmp/nevrotick-b1-resource-product-fixture-negative.log`
(`34574adfe353760633c38e5200dc03c3b1fe37b422ea666b8e3ba8950b936f38`).
This consumes the second and final allowed causal repair round; it changes only
the inert product-admission test fixture, not the product verifier.
The earlier shared staged tree `87d43e10921c385b338e4b0eed8a46f7be765c61`
independently reproduced that missing-CNG fixture failure before integration
(`/tmp/nevrotick-stage-tree-87d43e10-product-admission.log`, SHA-256
`bf4ad4ea40025064081d646bb266884128cddf96edda182fd0a68d99c4e42852`).
The reviewed adapter-byte, supervision-report and event-resource patches were
then applied to the shared candidate; all seven affected code/test files matched
the isolated final bytes. On that combined working candidate, the allocation,
role/strict, full product-admission and SBOM cohorts passed **36**, **90**, **48**
and **44** tests respectively. The standalone strict entry also passed. Their
logs are `/tmp/nevrotick-combined-final-{allocation,roles-strict,product-admission,sbom,strict}.log`
with SHA-256 respectively `d11c6c3f28c5ea3c2ec878059a68f2ec7d65790eb355b235bb689b364bbe24d4`,
`4cbe6106f7c0df76f2791273d4ad4d049ea6a7c0347d20f414921f89701d2990`,
`b594c25decd1d3f155c8ca7befbc501cd53a30a3fbb557b31ba6c198147ff79a`,
`84b146d7b59cf418f125d95559848b7cbef02f448af2094f51c180258c759283`
and `824436bccf77218e231dbb32aa390eddbd2e952d4a203a2c10e5210fe0807814`.
The exact Core product/source map and staged tree still need requalification
after these bound-input changes. No Rust compiler, Cargo, emitted DLL, Windows,
signing, package or native qualification follows from these Python controls.

### B1 Engine native diagnostic helper source binding — 29 November 2026

This successor source child was prepared in the isolated
`/tmp/nevrotick-b1-engine-helpers-e669aa09` worktree from staged tree
`e669aa0985c1b8a8cbaad4da365641acd578328e` on HEAD `93204c570fa5e568a7c832262a46a86bd14e36d0`.
It has **not** been applied to the main staged candidate. The closed manifest
section names the three direct-`rustc` diagnostic images: gated launcher,
CPU-v3 probe and generated gate control. The strict checker binds their
checked-in/literal sources, complete native runner source, diagnostic x86-64
substitution, release build, export and fixed native-child route. The Engine
product/facade path retains its separate v3 requirement. These rows assert
source attribution only, with runtime policy explicitly pending.

The first source-admission RED accepted a forged qualification section.
After two implementation repair rounds, the role cohort passed 51 cases and
standalone strict passed, but the combined 96-case run retained four failures
and thirteen errors because the separate strict-policy fixture omitted the
new source inputs. A coordinator-owned one-line fixture copy resolved that
integration seam: 96/96 passed. Fresh read-only review then identified two
remaining source-admission counterexamples: a later top-level producer
reassignment and TOML Boolean `schema_version`. The bounded review repair
pins the complete producer bytes, requires an exact integer version and adds
both refusal controls. The final combined cohort passed **97/97** in
17.358 seconds; standalone strict returned `PASSED`. The late-rebinding
control inserts its valid top-level assignment before the producer's `build`
function, so it models a reachable change. Raw final log:
`/tmp/nevrotick-b1-engine-helpers-e669aa09.logs/final-combined.log`
(SHA-256 `62e61bb1682edb3670d6d20268ea013995012be2efd30af17df0c5e7b5bf933d`).
The initial RED, incomplete combined run and prior green runs remain in the
same log directory; neither their failures nor the consumed repair rounds
are erased. The reviewer confirmed the two original blockers closed in
source; it did not run target code. No Cargo, image/PDB, native Windows,
complete module, package, signing or installed-policy qualification follows.

The reached `verify.py::admit_product` fixture then exposed one more source
copy omission: its synthetic checkout lacked the three new helper inputs.
The healthy graph control failed at that setup read, before its intended
assertion; this was not a product-behavior RED. Adding only the helper roster
to `ProductAdmissionTests.setUp` made the full `test_verify.py` cohort pass
**213/213** in 52.679 seconds. The first failure log is
`/tmp/nevrotick-b1-engine-helpers-e669aa09.logs/product-fixture-red.log`
(SHA-256 `3fc2736a32484b0ecee5a6e84dae087d359c56ec9c3e317427020403bc54bf41`);
the full green log is `product-fixture-final.log` in the same directory
(SHA-256 `920a53a4525a6fdfc36e7538e1b3b64b1246bb3d44f5ff0f410d399914566148`).

The changed manifest and checker invalidate the preceding Core source map.
For this isolated successor, the 840-file Core map is
`21f645e836261f10503388b3997189a8e8ccd9eafdcc2f5bb4409388aadc5af8`;
the one-owner policy changes only those two direct input pins and its candidate
hash. Fresh configured preparation passed on that map: **627 ordinary plus 114
doctests**, **41/41 executable lines**, the same **18** listed descriptors and
the legal external consumer plus the intended private-field `E0451` refusal.
The four retained receipts are `/tmp/core-quorum-{baseline,coverage,enumerate,contracts}-20261129-b1-1/verification.json`;
their SHA-256 values in that order are `3b79245b9346b42e508b93b7769533fb40ea74602e6e3ca4e1acc4fbe04dc8d3`,
`c37c7231ccf0c96ddbe0423db0ae3e6eaca059bfb24aea476ae881e648fc5686`,
`9bd4793b7b00a100058effad28b11564b30d6cc967751687a1e68abe9e8f9446`
and `f4df4fe1222a7405bf769e1648af14b75766a9628e67382da7413258e8513cfe`.
The newly admitted bounded mutation run generated **18** variants: **16/16
viable killed**, two compiler-unviable, zero survivors or timeouts; its report
is `/tmp/core-quorum-mutation-20261129-b1-1/verification.json` (SHA-256
`e0062ced49beaab845a998d61dab8a52bf7ab2015be1d9e304ecaecdaa14d8cc`).
An independent read-only review checked every outcome against the private
quorum assertions; ungenerated constructor/default/None/maximum rules retain
direct boundary controls. Display has no viable generated mutant and only two
of four enum variants receive direct formatting assertions. This is the scoped
static-file result; the runner deliberately reports `qualification_passed:
false`, and live group/vote/Apply/native/release qualification remains open.
The 13 strict-analysis configuration tests and standalone `check-strict.py
--workspace --fixtures` also passed on the isolated successor. A fresh
read-only seven-file review found no material defect and retained the source
attribution limit for the diagnostic Rust helper bodies.

Integrate only after the preceding signed staged candidate is closed. Then
confirm the successor reproduces the source map below, bind P6 SBOM to its
exact commit and retain B1–B5/native/complete-MSIX gates.

### B1 combined source and Core gate checkpoint — 29 November 2026

The Engine-helper and final CNG-activation source children were combined over
staged tree `e669aa0985c1b8a8cbaad4da365641acd578328e` in the isolated
`/tmp/nevrotick-b1-engine-helpers-e669aa09` worktree. The new launcher is
`tools/windows-sandbox/cng-lab-launch.ps1` (SHA-256
`fe13b0ebca8a7068fed2eaec77332e189c25b45a1f5469340972137533676128`).
The CNG function, activation test and B1 task section match the final reviewed
child byte-for-byte; the overlapping manifest/checker retain both new role
families. A fresh independent review found no further material source defect
in this bounded combination. Its PowerShell, emitted PE/PDB and native Windows
behavior remain unexecuted and unqualified.

The combined role/strict cohort passed **98/98** (`/tmp/nevrotick-b1-combined-roles-strict-final.log`,
SHA-256 `2b8801462429ab77e7f093be406760118ceeff8bb8e2846d3e36d8a00e28e58c`).
The full product test cohort passed **213/213** with its declared test import
path (`/tmp/nevrotick-b1-combined-product-final-with-path.log`, SHA-256
`ced8ee35008f21166a91da48b9ae1d8e924710057ac096e8b4d7e8b976d8d095`).
Its first module-style invocation lacked `scripts/tests` on `PYTHONPATH`, so
eleven MSIX fixture cases failed to import `test_windows_versioninfo` before
their assertions; that setup failure is retained at
`/tmp/nevrotick-b1-combined-product-final.log` (SHA-256
`f7207e9cd4560683b55b6f59b4fb09bf191f1498c5d5f4789742170aec1e1ed3`).
The corrected invocation changed only the runner import path. The standalone
`check-strict.py --workspace --fixtures` returned `PASSED`
(`/tmp/nevrotick-b1-combined-strict-final.log`, SHA-256
`824436bccf77218e231dbb32aa390eddbd2e952d4a203a2c10e5210fe0807814`);
the strict-analysis configuration cohort passed **13/13**
(`/tmp/nevrotick-b1-combined-strict-analysis-final.log`, SHA-256
`f64c70bbc7f1636ac8efd877f93fbb5fc4278688556ee273e5558ef47d176e7c`).

The combined complete product map remains **840 files**, now with canonical
SHA-256 `ff78f262dae91ce02364847abc7148289b8d05a2dbbfaf075f4ad93056964de9`.
The changed bound inputs are only the manifest (SHA-256
`4b858c42f4876d2fc08c0f16a370ef33d138e9b6fda1b9a3c8ad1a7a76cdcb6d`)
and strict checker (`87b6101af30fb92c5b481d26b77b4b0bee2c2ee9e1ed0dd20a9a01023d7f5a1b`).
The four fresh Core preparation reports for this exact map are
`/tmp/core-quorum-{baseline,coverage,enumerate,contracts}-20261129-combined-1/verification.json`,
with SHA-256 values respectively
`fb87a5b3b5ee13f00eac8c929b65de7e9a5a1e193a8ca6e530eacaf8b079afe6`,
`6d83f931e49a8ed82c39c699e3796e2b0ad7d0a3a2d9b0020f3296a94288a9d0`,
`285fa6e3dacc52b703fa605048875038c0141121e6cf6d6163650f787d4dc35d`
and `2b1e29d8bec1bac40bf8babd02c9a9c82c2a2d965dd89ffbf687a8ec6d461bc8`.
They passed **627 ordinary plus 114 doctests**, **41/41** executable lines,
the same **18** mutation descriptors and the legal external consumer plus its
intended private-field `E0451` refusal. The admitted policy has SHA-256
`e9d458b615a8e26248b402cc4d0e93394835843bd8b41df7b0afd30d0210af1b`.

The separately retained mutation outcome is
`/tmp/core-quorum-mutation-20261129-combined-1/verification.json` (SHA-256
`adba5104bc630d7df3d69544b37edae7e65a57588654be12ffd65ea4ebc9a821`).
It reports **18 generated, 16/16 viable killed**, two compiler-unviable, zero
survivors/timeouts/exclusions and a passed **95% per-file gate**. An independent
read-only judge matched all 16 kills to quorum behavior test failures after
successful build and both unviable variants to compiler failures; ungenerated
constructor/default/None/maximum guards have direct boundary controls but no
mutation credit. The wrapper correctly reports `qualification_passed: false`:
this is the static Core quorum file gate, without live group/vote/Apply,
Engine-to-Core, native or release qualification.

The policy's `campaign_admission` deliberately binds **four preparation
receipts**; this fifth mutation result is cited here rather than made a
circular policy input. The Core task's existing reference to mutation outcomes
must be read with that separation. Its bytes are a policy-bound input, so
editing that task after these runs would invalidate this exact candidate and
all five receipts. This combined successor is still isolated and must follow
the signed staged predecessor; P6 complete-workspace SBOM and exact-commit
publication remain separate next actions.

### Audited Core quorum current-file gate — 29 November 2026

The independent audit repair changed the strict checker, the synthetic
four-receipt reader control and its owning Core task input. The previous
`ff78f262…` campaign remains historical. The new closed predecessor policy
bound the 840-file product map `9044b8ca815d0e8e9f7ab34899cc5c52f2eb31966d20f222826ad504cbce57d5`.
Fresh configured baseline, coverage, enumeration and external-consumer lanes
then passed with separate physical receipts. The admitted policy binds those
four receipts and has SHA-256
`fd3973462ed513a69f4147583e5ab19f5e6ed382381d5930a9e9dfc2ba2c47eb`.

| `*` in `/tmp/core-quorum-*-20261129-auditfix-1/verification.json` | SHA-256 |
| --- | --- |
| `baseline` | `a5207fb58d97054a7077846923b36dc92de34ecc55fea4ee30a7fadb62a4cfda` |
| `coverage` | `09440ab44402101ce90c60035e50367f62f119a4c61b06ca2f7dab686ccae2e0` |
| `enumerate` | `6ee7c2308a94f9d850bf72906cfadd8f21630778a19a6dbdf483de44dd9d684d` |
| `contracts` | `0541d38df3dab1eeda9c55c3a960ff9738fba72e8855eea108b5be403480e57b` |
| `mutation` | `1a60b90c54733f71bdfc84ed5ca310374261d9ae1971039b530828c7f2c94af4` |

The current baseline selected **627 ordinary and 114 doctests** with zero
failures or ignores. Coverage observed **41/41 executable lines** in the
one Core quorum file; the separate branch counter was unmeasured. The legal
external consumer compiled and ran, and the forbidden field construction
produced E0451. The mutation run listed **18** variants, killed **16/16
viable**, and classified two compiler failures unviable; there were no
survivors or timeouts. An independent readback checked all 16 kills against
successful builds followed by named quorum assertion failures, both
compiler-unviable causes, exact source copies and matching tool/vendor
custody. The 95% single-file gate passes; the runner still reports
`qualification_passed: false`. This does not admit live group/vote/Apply,
Engine-to-Core samples, native Windows or release behavior. The Core task's
earlier pending-campaign sentence describes the closed predecessor at that
point; this later record supplies the current admitted successor without
changing the task input bound by these receipts.

## Candidate and custody

Initial HEAD: `bd78e324f697ae9492e9c567b5234d408e5eb636`, with concurrent staged,
unstaged and untracked implementation work. The review captured task-owned input
copies and the existing index digest under
`/home/david_osipov/.local/share/nevrotick/build-optimization-9wgak8ww/`.
The task does not stage, commit, refresh historical receipts or alter dependency
versions. Only build-input hashes affected by this profile change are refreshed;
inherited mismatches remain explicit rather than silently admitted.

## Changes and source-backed constraints

The canonical policy and primary sources are in
[hardening section 6.5](../docs/windows-time-development-hardening.md#65-windows-x64-optimization-policy-and-evidence-limits).
The cited Rust guide builds the compiler itself. Its linked unstable DLL/ThinLTO
issue does not establish a blanket failure of ordinary Cargo application LTO.
Conditional PGO needs representative native execution and compatible profile
tools; its effective flags must retain target mitigations. BOLT's documented ELF
inputs provide no adopted Windows PE lane. CPU specialization and cross-language
LTO require separate admitted experiments. Dev build settings remain unchanged.

## Executed checks and remaining evidence

- RED: the new explicit-profile expectation and Windows release-link expectation
  both failed through their real configuration/command owners; the existing
  healthy policy control passed. Observer release/verify-release parity assertions
  separately failed before adding LTO/codegen flags, with debug healthy.
- GREEN: 127 focused strict-policy, environment, product-verifier and
  allocation-observer unit controls passed after configuration changes. These are
  guard/accounting controls, not product/native performance observations.
- `python3 -B scripts/check-strict.py --workspace --fixtures`: passed; four workspace
  members adopt policy and 37 isolated fixture lanes passed, including positive
  release arithmetic, expected overflow rejection and inherited `verify-release`.
- `python3 -B scripts/verify.py --lane portable` with the admitted Linux vendor
  copy and private `/tmp` work: passed format/compiler/Clippy/rustdoc, **93 ordinary
  tests, 51 doctests and 66 optimized tests**, none skipped. The package counts and
  commands are retained in `portable.json` under the evidence directory above.
- `python3 -B scripts/verify.py --lane windows` with the same vendor copy and new
  private output: passed Windows compiler/Clippy and the actual release UI link.
  `windows.json` retains the `--release` command, executable/PDB hashes and profile.
  Both files are preserved under `windows-artifacts/`. This is cross-compilation
  and linking; no Windows executable was run by this task.
- Read-only `objdump -p` on that emitted PE64 reports `HIGH_ENTROPY_VA`,
  `DYNAMIC_BASE`, `NX_COMPAT` and `GUARD_CF`; raw output is in
  `windows-pe-headers.log`. These are emitted-header observations, not effective
  runtime-policy or indirect-call enforcement qualification.
- Skill package checker: **59 skills passed**; checker regression controls:
  **25 passed**. All **245** checked local Markdown link targets exist, the new
  section anchor resolves, TOML profile policy matches and `git diff --check`
  passes. No `docs/SHA256SUMS.txt` exists; no bundle-integrity claim is made.
- Independent source review found no material issue in profile/flag admission or
  release/PDB export. PDB custody is the unique expected companion from a fresh
  build plus hashes, not an independent PE/PDB GUID comparison.
- At the initial build-settings handoff, strict and Windows receipt input hashes
  matched that source/config snapshot;
  the captured Git index digest remains unchanged. Historical receipts retain
  their original candidate identities. No staging or dependency-version changes
  were performed by this task.

Remaining evidence: representative native Windows performance/resource comparison,
new-profile native memory/runtime-mitigation observations and the normal later
package/release gates. The pre-existing time-domain fuzz dependency-policy pin
already differed from this task's captured baseline; it was deliberately retained.
Its owner must re-admit that graph before claiming a new fuzz result. This task
refreshes only root-manifest/dependency-policy identities directly changed by its
build settings and leaves inherited analysis gaps explicit.

## LLVM settings follow-up

David additionally requested the best LLVM settings for this workload and a written
record. Research selects a defensible baseline, not a demonstrated global optimum:
the existing O3/ThinLTO/one-CGU profile, bundled backend defaults and no additional
raw LLVM arguments or custom pass pipeline. Source-backed decisions belong to
[hardening section 6.6](../docs/windows-time-development-hardening.md#66-llvm-settings-for-this-workload);
the performance skill's measurement reference owns the small future native
comparison matrix and diagnostic controls.

The admitted compiler's binary digest matched policy. Metadata commands confirmed
Rust **1.99.1**, commit `58cf8f9c35b355199727627d07ae34a4e2846d67`, embedded LLVM
**23.1.1**, and the MSVC target's default `x86-64` CPU. Pinned source establishes
normal optimized vectorization/linker behavior; the actual compiler help confirms
supported diagnostics, removed `inline-threshold` and available raw option names.
Help defaults alone do not establish the effective options of every pipeline.
Raw outputs and the compiler hash are retained in `llvm-settings/` under the same
external evidence directory. No application code or native workload was executed
to obtain this metadata.

This follow-up changes prose and build comments only. It preserves every parsed
Cargo profile and target flag, along with the dependency/CPU/ABI/security contract.
Earlier executed build receipts retain their original byte identities; reuse of
their semantic settings requires the recorded TOML equality check, not relabelling
them as fresh builds. Native performance remains unmeasured.

Follow-up checks: the 59-skill package checker, strict workspace-policy admission,
whitespace checks and all 198 scoped local link targets passed; the new section
fragments resolve. Parsed `Cargo.toml` and `.cargo/config.toml` are identical to
the captured pre-follow-up settings. Independent documentation review found no
material issue; source links were reconciled to the exact compiler/LLVM commits.
The captured index digest is unchanged. Receipts are in `llvm-settings/`.
No application rebuild, benchmark, native run, tool installation or dependency
change was performed for this prose/comment-only follow-up.

## Windows ThinLTO issue review

David challenged the Windows choice with #109114 and broader #27438. Fresh
independent research confirmed that the compiler-selfbuild reproducer distinction
is correct but incomplete: ordinary ThinLTO applications also had related import
failures (#81408), and #27438 includes native-data import concerns independent of
LTO. Both cited issues remain open in the inspected records.

The actual pinned compiler contains later #129079/#122790 handling and a native
regression test exercising ordinary ThinLTO with both MSVC linkers. This was
verified in source, not executed by this task. The retained UI artifact imports
Win32/CRT DLLs and no Rust DLL; that narrows the specific #109114 trigger but proves
no general runtime immunity. No current-candidate miscompilation was demonstrated.

Decision: retain the existing parameters solely as an unqualified optimization
candidate under the requested tuning work. Replace the overly strong
"best-supported baseline" wording, expand the canonical caveat and build comment,
and keep explicit native `"off"` versus `"thin"` correctness/performance comparisons
before Windows release qualification. A conservative non-LTO baseline is a valid
alternative policy, not a demonstrated fix for all DLL-import bugs. No compiler,
linker, LTO mode, CPU requirement, panic behavior or security setting changes here.
Evidence and pre-edit copies are retained in `lto-windows-review/` under the same
external directory. Historical build/native receipts retain their original scope.

Fresh independent review preferred `lto="off"` as a conservative baseline until
native qualification, while recognizing that the pinned in-process ThinLTO path
is technically defensible as an experiment. The coordinator retains the existing
candidate because later pinned handling/regression coverage materially changes
the historical failure analysis; no current failure or measured winner is shown.
This disposition grants no Windows release approval or residual-risk acceptance.

Review checks passed: strict workspace-policy admission, the 59-skill checker,
all 39 scoped local link targets and whitespace checks. Parsed Cargo settings are
unchanged, comment-affected manifest input hashes match, and the Git index digest
is unchanged. No application/native test or benchmark was rerun for these prose
and input-identity changes.

## Required v3 baseline and runtime-dispatch follow-up — 30 October 2026

**Status:** owner direction and implementation plan recorded; CPU configuration,
runtime fast paths, native compatibility and performance qualification pending.
David first proposed v2, then explicitly revised the baseline to **x86-64-v3**.
[OD-07](../docs/nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization)
is the final accepted direction. Earlier generic-build observations above remain
historical results for their exact flags.

The maintained [research](../docs/supporting-reviews/x86-runtime-optimization.md)
records Rust function multiversioning and OS-aware detection, cumulative processor
levels, pinned compiler feature queries, mitigation-vector custody, numerical
constraints and a supported/unsupported native matrix. The [architecture](../docs/windows-time-architecture.md#182-dependency-and-build-controls)
and [hardening §6.7](../docs/windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch)
now require a v3 migration and measured higher-feature optimization. The
[execution workstream](../docs/plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream)
assigns build, platform/package, kernel, independent QA and performance owners.

Next action: at the next single-owner build-policy checkpoint, prepare a v3
candidate with coordinated checker/control and input-binding changes. Preserve
CFG/ASLR/DEP, checked arithmetic, fault policy, symbols and the current graph.
Qualify a lower-baseline-compatible prerequisite before starting v3 payloads;
missing AVX OS state rejects v3, while missing only AVX-512 state selects usable
v3. Then profile a real admitted workload and compare narrowly specialized
AVX-512 functions against the v3 path. AVX2 is already in v3. No global v4,
unsafe pure-core exception, relaxed FP arithmetic or automatic provider admission
follows from the decision. Existing CHECK-19/20/21/25/26 remain.

The original local [implement-cpu-dispatch skill](../.agents/skills/implementation/implement-cpu-dispatch/SKILL.md)
provides implementation/review instructions; the existing performance skill owns
measurement. It distinguishes pure selection controls from actual supported
instruction execution, and a feature probe from a demonstrated optimization.
No compiler flag, Rust function, dependency, native setting or historical receipt
is changed by this documentation/skill amendment. Record actual implementation
and qualification here when reached; do not infer them from the plan.

Documentation/skill validation: a fresh-context independent review found no
material policy, safety or plan-consistency gap. The new leaf passed the skill
validator; the package checker admitted all 61 leaves and its 25 regression
controls passed. One fresh-context use exercise repaired a pure selector model:
the original failed 80 of 128 independently checked feature/baseline/enablement
cases, while the resulting artifact passed all 128. Fixture costs were supplied
facts; no SIMD instructions or product benchmarks were executed, and no general
agent-quality improvement is inferred from this one exercise. Link/anchor and
whitespace checks cover this amendment; the root docs checksum manifest remains
absent. Task evidence is retained under
`~/.local/share/nevrotick/cpu-policy-20261030-ruh2q4my/`.

The subsequent external-feedback review clarified full-v4 bundles versus narrow
kernels and Rust's existing atomic feature cache. The research and skill now
distinguish cached CPU discovery from an application's cached kernel choice;
typed owner/optional `OnceLock` selection is preferred when useful, with measured
lookup cost and cold/concurrent initialization checks. No blanket five-feature
attribute rule, per-packet-syscall assumption or custom `AtomicPtr` requirement
was adopted. The earlier 128-case exercise covers selector safety, not shared
cache initialization or native instruction execution.

## Hidden-caveat research and skill review — 30 October 2026

Three fresh-context read-only research assignments covered CPU/OS/VM and Windows
admission, compiler/ABI boundaries, and cache/performance lifecycle. The
coordinator also checked vector memory/arithmetic and pinned-version limitations
using Context7, primary Rust documentation and installed intrinsic source. No
product code, CPU flag, dependency, native setting or historical receipt changed.

The skill now routes to [seven caveat groups and concrete controls](../.agents/skills/implementation/implement-cpu-dispatch/references/x86-caveats.md):
inherited flags/DLL startup and direct entry paths; cfg/helper and optimized-code
boundaries; callable/SIMD ABI; AVX512VL/OS state and Windows CONTEXT semantics;
OnceLock initialization and platform cache lifetime; per-length and sparse-work
profitability; and vector tails, arithmetic and rejection precedence. Sources
support named platform/compiler observations, not universal penalties, affinity
requirements or a newly discovered compiler defect.

A fourth fresh-context agent used the revised skill on a review/repair exercise.
It rejected the supplied v3-compiled checker, deleted specialization, reentrant
initializer and out-of-bounds tail-load proposals, while accepting the supplied
exact AVX512F-only feature boundary under its stated preconditions. Its repaired
pure Python model passed the coordinator's 72 ordered-length-pair cases; the
original passed 54 and failed 18 because it cached a first-request cost decision.
The agent also reported 300 individual checks on its larger exercise selection.
These are fixture policy facts and source arguments, not hardware measurements,
executed Rust cache/ABI/load controls or general agent-reliability evidence.
Coordinator imports created bytecode caches during grading; source-input hashes
remained unchanged and no grader answers were exposed in the agent's input scope.

The current skill/package/local-link checks pass. Evidence and source identities
are retained under `~/.local/share/nevrotick/cpu-caveats-20261030-pg3xgcyy/`.

## Required v3 and maximum compatible hardening — 6 November 2026

**Authority and scope:** David explicitly confirmed that the Windows product's
minimum is **x86-64-v3**, required its immediate configuration and instructed
agents to deliver every applicable hardening. This implements OD-07 and clarifies
OD-05; it supersedes the earlier pending-migration instructions above without
rewriting the historical generic-build results. Base: main
`66f69b37d27309ca0882b6fb237b922c16f4ddbb`, isolated worktree/branch
`fix/v3-required-hardening-20261106`. Existing worktrees remain untouched.

**Changed enforcement:** `.cargo/config.toml` and `check-environment.py` now
select v3, full CFG, disabled Rust switch jump tables, ASLR/DEP, explicit
relocation/large-address prerequisites, CET plus strict-CET image declarations,
the `0xA00` static-import search mask and fatal linker warnings. The exact
supported vector and primary-source exclusions are owned by
[hardening §6.2–6.3](../docs/windows-time-development-hardening.md#62-target-specific-windows-compilerlinker-settings).
The pinned bundled-LLD/xwin lane is the selected linker route; another linker
needs admission rather than silently deleting an unsupported switch.

The common configuration validator is used by environment inspection, actual
`verify.py` product admission and the prepared CodeQL admission consumer.
Previously, product admission hashed Cargo configuration without checking this
exact vector, while CodeQL's duplicate comparison omitted the build/test budget
tables. Both now consume the same complete contract. CodeQL execution remains
deferred; fixing its policy consumer does not activate hosted extraction.

**Independent expectations:** the complete selected v3 profile passes the
configuration boundary; generic/v2/v4/host-native replacements, missing required
flags, metadata-only CFG, CET relaxations, broad/empty import-search settings and
trailing overrides fail before a compiler or target process starts. Controls
exercise the real environment and product-admission entry points. The existing
Rust CI job now explicitly runs the environment controls and repository skill
checker inside an offline, empty-environment sandbox with read-only inputs,
bounded scratch storage and process/resource/time limits. Product-admission
controls remain in its existing selected test file.

**Policy reconciliation:** active architecture, tooling, plans, UI/Windows task
handoffs and repository skills now agree on mandatory v3 and final-product
hardening. Untested or unimplemented protection is **open required work**.
Record exact toolchain, platform or necessary-feature exclusions with evidence
and an owner; a weaker supported release profile needs David's decision.
Hardware-conditional CET must be enforced on its supported class without
silently making CET hardware a new universal CPU floor. Runtime fallbacks may
disable optional higher-feature kernels, never replace the product's v3 minimum.

| Existing owner / acceptance | Remaining observation and exit |
| --- | --- |
| Build/artifact; CHECK-19/20/26 | Cross-compile/link the actual graph with the pinned toolchain; inspect final CFG instrumentation/tables, ASLR/DEP/relocations, both CET bits and the real `DependentLoadFlags` field. Linker acceptance alone cannot pass. Old artifact/signature/configuration receipts remain historical. |
| Platform/package; S0.6/P6 and CHECK-19/20/26 | Implement a lower-baseline-compatible prerequisite that rejects unsupported CPU/OS/VM state before any v3 payload, including direct/service/update launch. Observe a valid v3 baseline, below-v3 rejection and masked/disabled vector-state cases; an illegal-instruction crash is not admission. |
| Loader/package; CHECK-16/18/20/23/26 | Freeze the actual CRT/native/import closure and protected executable directories. Tighten each role to `0x800` when app-local executable imports are unnecessary, otherwise record the exact required modules. Exercise legitimate cold/lazy loads and harmless forbidden-path canaries; static imports do not replace dynamic-load or package-identity checks. |
| Runtime/security; CHECK-16/18/23/26, W11-W05/W11-W10 | Implement and qualify the strongest applicable per-role runtime/package profile, including Strict CFG, supported strict CET, ACG, selected CIG, image/extension/handle/heap controls and compatible service Win32k/child restrictions. Record real SCM/UAC/package activation, effective fields/audit state, normal work and denied operations. Preserve GUI-required Win32k and approved activation. Missing production adapters are not implemented by flags. |
| Numerical/performance; CHECK-21/25 | Preserve checked arithmetic, unwind/callback contracts, symbols and normal FP semantics. Qualify new code generation and native correctness/resources before claiming a speedup or complete release pass; keep useful measured higher-feature work under §8.1. |

**9 November lab prerequisite preparation:**
[`tools/windows-sandbox/cpu-os-v3-admission.rs`](../tools/windows-sandbox/cpu-os-v3-admission.rs)
is the selected std-only diagnostic for the next owned-Sandbox witness. Its
direct-build recipe derives baseline x86-64 from the exact product flag vector
for this probe only, preserving the other hardening/profile/lint settings. It
checks complete v2/v3 bits and guarded OS XCR0 state, with three positive and 30
negative embedded controls. Source, format/Clippy/rustdoc, baseline linking and
static PE/import readback are independently accepted. David installed the paired
x64 VC++ runtime in the guest, but the subsequent launch was refused by
application-control policy (guest exit 4551). No CPU admission or native control
execution was established; dependent v3 witnesses remain unexecuted. Retain the
block under [W11 §4.19](windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026).
The production prerequisite row above remains open: this tool does not establish
installer/service/update launch enforcement, masked-VM execution or release
support. Root CPU configuration and validators remain v3.

**Historical policy-checkpoint verification boundary:** local source/diff and configuration consistency checks
are possible, but local target-code execution is unavailable: bubblewrap cannot
create the required network namespace and unshare cannot establish its UID map;
Rust/Cargo are also absent from the inspected PATH. No local RED/GREEN, native
execution, PE observation or benchmark is claimed. The policy test was prepared
before its repair and its expected discrimination inspected in source; that is
not an executed failing test. Exact automated results belong to the associated
PR's checks and review record. Required failed/missing checks cannot be reported
as passes.

That policy change neither refreshed old proof receipts nor ran formal work.
Its native-stop statement is historical; current scoped Sandbox authorization
and the new application-control refusal follow W11 §4.19 above. OD-10's
post-V1 deferral, S134 block, separate fuzz/storage holds and UI-M0 scope remain.
Source preparation is authorized; final release still needs
the existing nonformal product, native, package and owner-approval gates.

### Interrupted-work continuation and hosted harness correction

The resumed review recovered published candidate
`6a698337b59a199992a90d61802bf81d3385cb3e`, tree
`1b301c7c6cd365876525b4575962e865a35db802`, exactly matching the retained staged
changes. [PR #12](https://github.com/DavidOsipov/NevroTick/pull/12) owns its hosted
checks and final integration. A separate worktree merged main's dependency
refresh `cb0a4ec254cf45e6efd7f49079b4bdb6e071dd35` without conflicts; the three
overlapping documents retain both changes. Independent guard and Windows-source
reviews found no material defect in their bounded scopes. The integration review
also checked the new compiler minimum and dependency-policy bindings; none of
these source reviews executed product or native code.

The [first hosted Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/42282353428)
failed in the new isolated environment-control step: 24 tests ran, with six
subcase errors in the environment-override test. Clearing the environment removed
`TMPDIR` before Python's first temporary-directory lookup, while the sandbox had
no standard `/tmp`. Those errors occurred before the intended policy rejection;
they are a harness failure, not behavioral RED. An initial `/tmp` symlink into
the existing scratch tmpfs let those controls reach their intended rejection,
but the [second hosted run](https://github.com/DavidOsipov/NevroTick/actions/runs/42282841308)
then exposed two receipt-fixture path-identity failures: the fixture retained
`/tmp/...` while the real CLI correctly resolved it to `/scratch/tmp/...`.
The final harness correction mounts the single 64 MiB scratch tmpfs directly at
`/tmp`, with its private home at `/tmp/home`. It supplies the standard fallback
without a path alias. It adds no host mount, network access or writable repository
path and preserves all resource limits and every test assertion. Fresh
final-candidate hosted results remain authoritative in the PR; this record does
not predict a passing rerun.

Local isolation remains unavailable: the resumed bubblewrap preflight failed
opening `/proc/5/ns/ns` before repository code ran. No unisolated test substitute,
local compiler run, PE inspection or Windows qualification is claimed.

### Merge and final hosted verification — 6 November 2026

David merged [PR #12](https://github.com/DavidOsipov/NevroTick/pull/12) as
`5ef985388d3350b707e91be1b78e8f8e9039f6ff`. GitHub reports a valid signature,
parent `cb0a4ec254cf45e6efd7f49079b4bdb6e071dd35` and tree
`721baa7b4d012a645fdb9710f3dfe997ad8426a5`, exactly matching the inspected local
integration and tested PR merge tree. The final PR head was
`c091c697a672d3d4a4dd26fbe6ecc2d7bb214501`.

Both required PR checks completed successfully:
[UI-M0 portable model](https://github.com/DavidOsipov/NevroTick/actions/runs/42283219785)
and [Security gate](https://github.com/DavidOsipov/NevroTick/actions/runs/42283219754).
The subsequent main-push [Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/42285216535)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/42285216718)
also completed successfully on that exact merge. CodeQL remained explicitly
deferred; a passing Security gate supplies no CodeQL SAST result. These results
close the hosted harness continuation without transferring portable checks to
Windows linking, final PE, runtime mitigation, CPU prerequisite or package
qualification. Those existing required owners remain open.

## SBOM admission follow-up from source review — 7 November 2026

**Status: OPEN, bounded admission/evidence gap; no demonstrated exploit.** The
documentation/source recheck of main `b4f78a5864d0e994b577a5494233220c45319ec4`
compared [the SBOM helper](../scripts/generate-sbom.py) with the owner's hostile
JSON/CBOR rule. The helper reads regular reports with a 16 MiB per-file,
64 MiB aggregate and 128-report budget, then calls plain `json.loads` and checks
the consumed CycloneDX structure and exact Cargo inventory closure. It retains
the original report bytes for output. These are real controls, but decoded
object validation cannot recover duplicate-key distinctions, and no explicit
raw nesting/node policy is established by that source. Its own validator
correctly disclaims full CycloneDX schema validation.

The pinned generator runs offline against a private snapshot, source JSON is
excluded from generated reports, and source/lock custody is checked. The review
did not establish a contributor-controlled path to arbitrary malformed generator
output, inspect the generator's entire producer path or execute it. A recursion
failure before output publication is a failure, not successful admission. The
catalog-specific closed-schema rule is not silently extended into a claim that
this helper already implements a complete CycloneDX validator.

**Owner and exit:** build/release under CHECK-19/20/26 and P6 S6.4, using the
existing [package task](windows11-integration.md#48-owner-selected-hardened-msix--3-november-2026).
Before claiming complete raw-report admission for an SBOM/release candidate,
trace the actual pinned producer and define the applicable original-encoding,
duplicate-key, nesting/node and consumed-field contracts. Challenge the real raw
report boundary with independently specified healthy and malformed/overbudget
neighbors; observe atomic rejection, bounded work and unchanged accepted output.
Repair demonstrated deviations in that owner rather than weakening the hostile
input rule or using successful inventory comparison as parser qualification.
This note adds no formal-work campaign or native/release authorization.

The current receipt and tooling guidance now name the selected complete
native/resource/package and submitted/Store-delivered MSIX reconciliation.
That scope-label correction performs no new inventory generation and closes
neither this raw-admission follow-up nor the complete-product SBOM gate.

**Bounded raw-report source continuation — 29 November 2026.** On the
`c91107846e7a5941cc1856f55d26e799457f6de4` checkout, the SBOM wrapper
now checks strict UTF-8, decoded duplicate field names, finite and bounded
numbers, nesting, node count and the consumed CycloneDX field shapes before
retaining a report for publication. The existing 16 MiB per-report, 64 MiB
aggregate and 128-report budgets remain. The added limits are depth 64,
262,144 JSON token starts and 128 characters per number. The wrapper still
publishes the original admitted bytes and does not claim full CycloneDX schema
validation. `scripts/generate-sbom.py` hashes to
`a609512d7e7a50d51ca6a204d0b79b05039477f8d63161550a6a7c74774027d9`;
the focused test file hashes to
`920632f1dee3207208be2b0f8ccb0d72511b4bf54afb193b1d67fcb5670fed90`.

The real two-member generator fixture first reproduced the gap: adding an
escaped-equivalent duplicate `version` field to one emitted report allowed
the old wrapper to create output. After the repair, the same case refused
after one other healthy report was checked and left no output directory.
Restored reports were retained byte for byte. The focused command
`timeout 110s python3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_sbom.py -v`
passed all 16 cases in 56.013 seconds, including original Cargo graph,
target and feature controls and new malformed/healthy boundaries.
An independent source review found no new defect in the decoder and checked
its exact 64-depth, 262,144-node and 128-character number boundaries with
pure calls. Focused permanent controls for those actual boundaries were then
added; six `ReportAdmissionControls` cases passed in 0.086 seconds. The same
full focused command was repeated on the resulting test file and passed all
17 cases in 53.395 seconds, including the actual pinned generator fixtures.
`git diff --check` passed. The reviewer also identified pre-existing graph
topology and component-multiplicity limits in the wrapper's set comparison;
the pinned producer was not shown to emit those shapes. Write failure after
output-directory creation can still leave partial files. These remain
separate complete-graph/publication checks. This is source and local fixture
evidence only; native/generated/package inventory reconciliation, signing and
installed MSIX qualification remain open under their existing owners.

**Bounded SBOM output-publication continuation — 29 November 2026.** The
generator now finishes its private Cargo workspace, stages every admitted
original report byte and the receipt in a private sibling directory, rechecks
the source snapshot, then publishes the complete directory with Linux
`renameat2(RENAME_NOREPLACE)`. An existing empty destination is preserved;
partial second-report and receipt writes, post-staging source drift and private
workspace cleanup failure leave no final output. A close error after a
successful rename cannot turn visible complete output into a false
`INCOMPLETE`; no fallible status print follows publication.

The focused pinned-producer suite passed **22 tests in 130.444 seconds** under
its 220-second limit, including those fault controls, an unchanged healthy
emission and receipt hashes. `git diff --check` passed. The tested scripts were
unchanged by the intervening direct documentation successor `9472be48`; their
current SHA-256 values are `46a7c4fd289d9a54b449d1cdf20db3f763a85f9304c70bcbabb17490e5d2c88b`
and `ee7dfa8f5cf3d2973d23381b3210330b3fadc402a813e7b6eaf723f5ed76c818`.
This is local Linux source/fixture evidence, not power-loss durability,
Windows/package qualification or complete-product SBOM reconciliation. Exact
Cargo graph topology and component multiplicity remain the next source child.

**Bounded SBOM package-graph continuation — 29 November 2026.** The wrapper now
uses the same target-filtered Cargo resolve and pinned `cargo-cyclonedx 0.5.9`
normal/build traversal to check each member report's exact reachable package
IDs, names, versions, dependency rows and direct-edge occurrence counts. Dev-only
nodes stay outside that traversal. It still retains the admitted generator bytes
and checks the existing Cargo-tree inventory separately. These checks reject a
duplicated package, missing or redirected direct edge, extra dependency row,
and an altered repeated-edge count before publication.

In the real two-member fixture, three malformed graph emissions were accepted
before this change; a fourth attempted negative exceeded its 45-second test
bound without a result. Synthetic repeated-alias edge controls then failed
against the first set-based repair and passed after occurrence counting. The
final focused actual-graph control passed 1/1 in 35.864 seconds, and
`timeout 240s python3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_sbom.py -v`
passed **25/25 in 169.109 seconds**. `git diff --check` passed. The final
script/test SHA-256 values are
`85071a9c9cb0c376a7664d13e6970f21d6f23ae582bfacd982924798898d3792`
and `c319a8117afe856234210cc1dcecded7286e9ca9b36499bbd0ea7990e2249fdb`.

Cargo rejected the attempted real duplicate-alias manifests before generator
emission, so the repeated-edge healthy control is synthetic Cargo metadata;
the pinned producer's direct `NodeDep` serialization was checked in source.
CycloneDX 1.5 marks `dependsOn` items unique, while the pinned producer path
can retain repeated package IDs from distinct dependency entries. This exact
producer-shape admission does **not** establish full CycloneDX schema validity;
the existing shallow nested-component and full-schema limits remain open.
This is local Linux fixture evidence, not complete-product/native/package SBOM
reconciliation or release qualification.

**Bounded SBOM nested-target continuation — 29 November 2026.** The wrapper
now compares each workspace root's ordered nested target components with a
target-filtered Cargo metadata package row captured from the same private
source snapshot supplied to pinned `cargo-cyclonedx 0.5.9`. It checks each
emitted target's `bom-ref`,
name, version and application/library type, the root's application/library
type, and the absence of unaccounted descendant components. The checked
producer source filters tests, examples, benches and build scripts before
numbering binary/library targets. Top-level dependency packages have no
producer-emitted nested targets. Original admitted report bytes and the
existing package-graph and Cargo-tree checks remain intact.

The real offline generator fixture contains both an explicitly named binary
and library plus an excluded build script. Before the repair, its omitted,
inserted, renamed and reordered nested-target emissions all reached the
generator and were accepted by the wrapper: the new focused test produced
four expected assertion failures in 54.135 seconds. After the repair, the
focused test passed in 30.767 seconds. A further dependency-package nested
insertion is refused, and a healthy report is retained byte for byte. The
complete focused command
`timeout 300s python3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_sbom.py -v`
passed **26/26 in 206.712 seconds**. `git diff --check` passed. The final
script/test SHA-256 values are
`bfbf5a1a7155f3cc0e79899ed70e1d71057afa1336ace08f242bbe50e3e218ad`
and `86b36e56eedee3e0ff240970053ac95366f59da1eb771fb4bb798184e472046f`.

This is a producer-shape check for the consumed nested target identity fields;
it does not attest each nested `purl` or provide full CycloneDX schema
validation. The possible repeated-`dependsOn`/schema tension and complete
native, generated, package and installed-product SBOM reconciliation remain
open. The run is local Linux fixture evidence, not Windows or release
qualification.

**Private SBOM vendor input continuation — 29 November 2026.** A read-only
complete-workspace schema probe on committed `93204c570fa5e568a7c832262a46a86bd14e36d0`
stopped after 1.408 seconds: frozen offline Cargo could not obtain
`clipboard-win 5.4.3` from its cache. No product report was emitted. The
temporary detached worktree was removed; the exact tool/schema/script pins and
stderr are retained under `/tmp/nevrotick-p6-full-schema-u_208ryd/`. A separate
healthy two-target generator fixture produced 3,217 original bytes that passed
the official CycloneDX 1.5 JSON schema under local Draft 7 validation, but
that fixture is not the complete product graph.

The wrapper now accepts an **explicit absolute canonical** `--vendor-dir` and
uses the existing product dependency-policy, cooldown, lockfile and full-file
vendor admission before Cargo graph/generator commands. It mounts only that
tree read-only at `/vendor`, with a private Cargo source replacement and no
shared pointer or configuration change. The private Cargo configuration is
self-bound read-only in the sandbox and checked after generation. The source
snapshot binds the policy and lock; the receipt records vendor file-map,
policy, lock, configuration and cooldown digests without absolute vendor or
checkout paths; a second full admission precedes atomic
report publication. A missing, linked, foreign or malformed vendor and changed
lock bytes refuse before Cargo graph/generator commands. Later source, vendor
or private-config drift refuses before publication. The read-only bind cannot
freeze the original host vendor against transient edit-and-restore between
hash checks; the bounded run assumes a stable owned vendor without an
adversarial concurrent host writer. The two synthetic vendor-admission tests,
the actual missing-vendor refusal and two actual path-only route/configuration
controls passed locally; the first complete-workspace attempt and schema
observation are recorded below. The independently checked owned
595-package vendor store contains the missing package, but that observation
alone does not qualify the new wrapper or a package SBOM. Keep the original
native/generated/package/installed reconciliation open. The repeated-`dependsOn`
question is answered only for the diagnostic producer reports below.

**Legacy-license producer warning continuation — 29 November 2026.** One
isolated complete-workspace run on `93204c5` plus the P6 vendor-input patch
passed full vendor admission, then withheld publication when pinned
`cargo-cyclonedx 0.5.9` emitted eight invalid-SPDX warnings. No wrapper output
directory or product SBOM receipt was published. The retained raw diagnostic
under `/tmp/nevrotick-p6-vendor-schema-vYce1H/` isolates the source: frozen
Cargo metadata emitted no warning; the producer generated eight original
reports and warned on the raw slash-form license declarations of `cexpr`,
`filetime`, `minimal-lexical`, `quick-error`, `rustc-hash 1.1.0`,
`scoped-tls-hkt`, `unicode-vo` and `version_check`. Independent read-only
validation of all eight diagnostic reports against the pinned official
CycloneDX 1.5 JSON schema found zero errors and no duplicate `dependsOn`
entries. This schema result describes **diagnostic producer bytes only**; it
does not undo the wrapper refusal or qualify a package/native/product SBOM.

The [Rust Style Guide Cargo convention](https://doc.rust-lang.org/style-guide/cargo.html)
recognizes `/` as a conventional spelling of `OR` in a Cargo license field.
The producer retains those eight raw declarations as CycloneDX **named
licenses**, not SPDX expression fields. Only the explicit fully admitted
private-vendor route has a narrow exception for those reviewed full registry
package IDs, versions and raw strings; the default cache route still refuses
every producer warning:
each exact producer warning must resolve uniquely against reachable Cargo
metadata, every reached report component and nested component is checked,
and the simultaneously reached `rustc-hash 2.1.3` must retain its separate
ordinary SPDX expression. An extra or missing warning, wrong identity/version,
wrong raw or emitted license, unlisted slash-form named license or missing
report component still refuses. The receipt retains original raw strings,
the exact warning lines and a separately labelled conventional OR reading,
with no absolute private vendor or checkout path;
it does not rewrite vendor manifests, claim a validated SPDX expression for
the named field or select a broad lax license mode. The full 37-case SBOM test
file passed on the current dirty candidate in 214.314 seconds, before an
annotation-only cleanup; focused controls and a read-only check against the
retained diagnostic bytes passed. A fresh bounded vendor-backed wrapper run
and an exact final committed-candidate source/receipt check remain pending.

**Active target/feature graph projection — 29 November 2026, open source
slice.** The next bounded dirty-candidate run on HEAD `93204c5` plus the
retained Core and P6 changes passed private-vendor admission, frozen Cargo
metadata and the pinned generator. It exited 1 after about 322 seconds at
the independent `cargo tree` comparison, before publication:
`SBOM components disagree with the actual target/feature Cargo tree`.
The original UI producer report contained 324 distinct package name/version
pairs, while the Windows-target, normal/build, UI-root Cargo tree contained
249. A separate workspace-wide tree had 261 pairs versus 335 in the union of
the eight producer reports. The producer's metadata traversal reaches
inactive optional or non-Windows branches; even an all-target UI tree omitted
ten report components. No projected report or receipt exists for this run.
The preserved dirty-source patch, source-hash map, 26 child-command outputs,
exit status and raw diagnostic comparisons are under
`/tmp/nevrotick-p6-dirty-candidate-Utyw2i/`. This is a local development
observation, not final committed-source, native, installed-package or release
qualification. Do not remove the exact target/feature guard to make it green.

The next P6 source slice retains each original producer report and its hash as
separate diagnostic provenance, first checks it against the exact producer
metadata graph, then derives a bounded selected report from an independently
parsed per-member `cargo tree --prefix depth --edges normal,build` under the
same target/features. Admit only unambiguous Cargo-ID mappings and complete
selected node/direct-edge equality; reject malformed, oversized, ambiguous or
unreconstructible trees without output. Validate the selected report against
the pinned CycloneDX 1.5 schema and independently specified healthy/negative
controls. Preserve all eight exact raw license warnings, recheck named-license
content for selected packages, and distinguish warnings for removed packages
from selected report components. An observed tree and selected SBOM still do
not establish the exact linked Windows binaries or complete package payload;
P6's native/generated/signed/distributed/installed reconciliation remains
open. Run one bounded complete-workspace vendor-backed candidate only after
the parser/projection and focused controls are frozen and independently reviewed.

**Projection development checkpoint.** The first full focused run exercised 42
cases in 217.903 seconds: 41 passed and one old target-leakage test failed
because it still expected the newly projectable producer superset to be
refused. That assertion was replaced with a real-Cargo healthy Windows-branch
selection, retained raw Unix-branch diagnostic, and a tree edge absent from
the raw report that must still refuse without output. Five new small parser/
projection controls passed; the updated real-Cargo branch control passed in
16.946 seconds. The parser now accepts only the observed depth-row grammar;
unexpected build/proc-macro headers refuse. Repeated displayed rows contribute
a union of distinct direct ID pairs, while the raw producer retains its
separate metadata occurrence-count check. Selected dependency `scope` is
omitted because the tree does not label build versus runtime context; raw
scope remains in unchanged diagnostic bytes. Projection admits only the pinned
producer/target metadata properties and known report sections, preventing
unreviewed reference-bearing sections from surviving component removal.

Read-only replay of the eight archived original producer reports and depth
trees yielded the independent graph counts, including UI 249 package IDs and
554 unique edges. Each of the eight selected diagnostic projections passed
the pinned official CycloneDX 1.5 JSON schema with zero errors; the UI
projection contains 248 dependency components, 249 rows and no dependency
`scope`. Those are archived diagnostic observations, not a wrapper publication
or a current candidate qualification. The final focused source/test freeze,
independent review, vendor-backed run and final package reconciliation remain
open.

The complete focused test file was then run once with the updated target
fixture and strict producer/target metadata-property controls:
`timeout 360s python3 -X dev -Werror -B -m unittest discover -s scripts/tests -p test_sbom.py -v`.
It passed **43/43** in 225.329 seconds, exit 0, with unchanged source hashes
before/after. The raw stdout/stderr, command and identity record are under
`/tmp/nevrotick-p6-projection-focused-lj2yx9rs/`. The tested generator and
test hashes were `4e9aef31dac8356222074ed651a6fb367eef13bdc5b4a62a5ea51138883a9cc1`
and `919f272bd643b1ecf1e8166cb5dcc3e419b43e0c83c17e8830440d3328f18fff`.
This is local focused fixture evidence, not a complete-workspace wrapper pass.
The selected schema observation above was independently run on archived inputs;
full CycloneDX schema admission is still a separate mandatory check before a
selected report can be treated as qualified. No final package/SBOM release
claim follows from the focused fixture or archived validation.

**Source-snapshot custody follow-up.** Independent review found that the
standalone wrapper parsed `policy/sbom.toml` and
`policy/tool-manifest.json` before taking the source snapshot used in its
receipt. A persistent concurrent edit in that interval could have caused a
receipt to hash bytes different from those used for policy or producer
admission. The wrapper now captures the source first, parses both files from
their captured bytes with strict UTF-8 decoding, and compares each original
file's exact bytes again before Cargo graph or generator commands. Its later
whole-source rechecks remain. A focused fixture changes each file separately
during environment inspection using semantically harmless edits and requires
refusal before any Cargo graph/generator command or output.

The resulting complete focused test file passed **44/44** in 224.527 seconds,
exit 0, with unchanged source hashes before/after. The exact command, raw
stdout/stderr and source-hash record are under
`/tmp/nevrotick-p6-source-custody-focused-nd5ewhnl/`; the tested generator
hash was `0998c9735eace20756f975f256612b8d4d922f1c3c9b3e0b4e2f0b9ef1705b4b`
and test hash was
`48b9fe3d22681d5bdfd4dd1f8ee2fc7903f29c0bf796c70733373347f7074293`.
This is local fixture evidence. At that checkpoint, a complete-workspace
vendor-backed wrapper run and separate pinned CycloneDX schema validation
remained open.

**Complete-workspace local projection diagnostic — 29 November 2026.** One
bounded explicit-vendor run then exited 0 in 19.587 seconds with unchanged
source during execution. Its raw result, logs, selected reports, original
producer diagnostics, tree captures and receipt are under
`/tmp/nevrotick-p6-full-projection-dveicb7c/`; the receipt SHA-256 is
`9d9cc7e6d2c7e510607c38d65703d774dd87f6fce0789b533bb66a716696c206`.
This was `HEAD 93204c5` plus staged Core and unstaged P6/tooling source, not an
exact committed candidate. The receipt binds 2,536 source inputs and the
wrapper's admitted 29,754-file private vendor map. The output contains exactly
eight selected CycloneDX reports, eight unchanged raw producer reports and
eight Cargo tree captures, with no missing or extra files. Independent readback
matched every recorded output hash and every selected package/direct-edge set
to the captured tree; the UI has 249 selected packages and 554 unique edges,
versus 324 packages and 824 unique edges in its raw producer report. All eight
selected reports had zero errors under the pinned official CycloneDX 1.5
Draft 7 schema, SHA-256
`2d956c1d05c092695457a91f3b5c57c749793c013ec224a0935807cfc8ae4480`.
Eight original legacy-license warnings reconcile to raw named-license
components; five are present in the selected graph and three are correctly
marked absent. The independent readback did not repeat full vendor admission;
the wrapper performed its own admission and final recheck.

This is local Rust dependency-inventory evidence. It does not validate the
exact compiled Windows units, native/generated inputs, complete MSIX payload,
signatures, distributed or installed bytes, or release readiness. The external
schema check is distinct from the wrapper's structural admission. This task
note changes a source-snapshot input after the run, and the eventual signed
commit changes its candidate identity; a final exact-candidate SBOM receipt
and complete-product reconciliation remain open.

**CycloneDX scope audit correction — 29 November 2026.** Independent review
found that removing every selected dependency `scope` changed the meaning of
build-only components: CycloneDX 1.5 treats an absent scope as `required`.
The selected projection now retains a second Cargo tree with the same target
and feature selection but only normal dependency edges. It marks packages
reachable through an ordinary runtime path `required`, and selected
build-only or proc-macro subtrees `excluded`; a dual-context package with an
independent runtime path remains `required`. Both trees and their hashes are
retained with the output. The original raw producer report remains separate.

The first 47-case SBOM run passed 45 cases and found two stale test
expectations, not a production projection failure. After correcting those
expectations, both affected actual-Cargo cases passed (2/2); 15 focused pure
graph/structure controls, the real mixed-context fixture and the Windows
feature fixture also passed. The final generator and test SHA-256 values are
`ed7f6e5f7e9761d53590a80cfdd9e2a91169bb8e34e5833dc2e5851297882321`
and `c580552b152701636fc38cbeaa291ac0f6bd65675655860075f82cab2e1ace14`.
The final complete file then passed **47/47** in 261.194 seconds on those
unchanged bytes. Its raw log is `/tmp/nevrotick-sbom-auditfix-final.log`
(SHA-256 `333f3c73406b96384048e73ecb53569348f595eb26bab11d07da6c8f47381627`).
This is local dependency-graph projection evidence, with a final exact-candidate
SBOM and generated/native/package/installed-component reconciliation still
open under P6/P7.

**Shared host/target feature context correction — 29 November 2026.** A later
review found that the normal-edge Cargo tree still included proc-macro branches.
When the same package appeared in both target and host contexts with different
features, merging its package ID could make a host-only child look runtime
required. The second tree now uses Cargo's `normal,no-proc-macro` edge filter
before package-ID merging. The combined `normal,build` tree still defines the
selected package and edge inventory; the runtime-only tree defines scope. A
proc macro in that runtime-only tree causes refusal rather than publication.

A local resolver-3 fixture used actual Cargo 1.100.0 and the pinned
`cargo-cyclonedx` 0.5.9 on the Windows target. It placed one shared package on
both ordinary and proc-macro paths, with an optional child enabled only by the
host path. The prior generator labeled that child `required`; the corrected
generator labels it `excluded`, then `required` when an ordinary path enables
the same child. The baseline assertion failed in 27.060 seconds; the corrected
fixture passed both cases in 35.430 seconds, and 32 focused pure controls
passed. The first attempted baseline run failed at sandbox setup before the
fixture ran and is not behavioral evidence. Captured trees, raw producer output,
commands, logs and file hashes are under
`/tmp/nevrotick-sbom-context.rCvEGPTN/cargo-control/`; `receipt.sha256` has
SHA-256 `1710a670d799ef27d81fc19243bcc78a8c8b4710622771be13682705c4ed7fbd`.
That executed checkpoint used generator SHA-256
`1124454aed46f227d3760da70495e96d09c874df9e444018b7124a49d6827b83`
and test SHA-256
`5d8b61e9195a6a2843e84b3bb45d4a26c8390d1fff6de8d77644a9ae074ef189`.
These are local fixture results. A fresh complete-product SBOM on the exact
candidate, native/generated/package reconciliation and release qualification
remain open.

**Exact default-row Rust inventory after the context repair.** On clean signed
`0b2fc5371bda29fc432030d11b06057c573ac1fd`, the configured offline vendor-backed
wrapper exited zero in 21.756 seconds. Independent readback rehashed all 2,537
source inputs and the exact eight selected reports, eight raw reports and
16 Cargo trees. Each selected report passed the pinned CycloneDX 1.5 schema;
independent tree parsing matched every selected node, direct edge and explicit
scope (239 required and 94 excluded component rows). The preceding `ba44f1e`
inventory has identical graph/scope semantics; report timestamps differ.
The wrapper admitted and rechecked the 29,754-file vendor map; the separate
readback checked its policy/lock/config/tool pins without rescanning that map.
The retained receipt is
`~/.local/share/nevrotick/p6-sbom-0b2fc53-default/report/sbom-inputs.json`,
SHA-256 `3ec4ee374bec580a956030e3f45250d76b9bceab760f822c4b0dd42db8364609`.
This closes that candidate's default-row Rust inventory, with the original
source identity preserved after later documentation changes. Complete-product,
native/generated, final MSIX, signing and installed reconciliation remain open.

**Current Windows-target inventory — 29 November 2026.** Against source
commit `31fe308853c25bd3139e79abac4ff8ca30694fda` with the pending
`TOOLING.md` correction, the configured generator first refused its final
source recheck when that documentation changed during the run. The refusal
published no selected report. A stable-input retry completed for the default
feature set and `x86_64-pc-windows-msvc` target. Its receipt is
`/tmp/nevrotick-p6-sbom-31fe308-20261129-2/sbom-inputs.json` (SHA-256
`3bac1963b9279e2c92f85f8dfe8aab6003edea522e4a1d7f5e9a7820c53c0f5e`):
2,537 source inputs, eight selected reports, eight retained raw reports and
16 Cargo tree captures. Independent standard-library readback matched the
source and output hashes and selected graph/scope classifications; the eight
selected reports passed the pinned CycloneDX 1.5 Draft 7 schema. This is a
dirty-source development inventory. This task update changes the source
snapshot again. Re-run on the frozen exact candidate and reconcile the
complete distributed MSIX, native roles and installed bytes before P6/P7
qualification or publication.

## Cargo intermediate-layout upgrade check — 9 November 2026

**R4-B-02: future compatibility watch; no current failure or upgrade selected.**
The [fourth Rust review](../.agents/plans/2026-10-30-skill-quality.md#fourth-rust-research-disposition--9-november-2026)
checked the official [beta Cargo 1.100 changelog](https://doc.rust-lang.org/beta/cargo/CHANGELOG.html#cargo-1100-2026-11-12),
dated 12 November, after this research date. It changes intermediate artifact
layout; current Rust 1.99.1 remains pinned. Recheck the released behavior when
admitting a later compiler. This is separate from the existing `build.build-dir`
and publication-age guidance.

The actual consumers include `verify-time-domain-windows-allocation.py`'s
legacy custom-build/deps path validation, `verify-core-analysis.py`'s build-script
`out_dir` validation and `copy_contract_dependencies`, and the ordinary engine/
time-domain analysis collectors' `target/debug/deps` enumeration. Some consume
Cargo JSON yet still assume old path shapes. Their current strict rejection
protects evidence integrity; final top-level EXE/PDB exports are not established
to break. No candidate compiler or consumer was executed by this research.

**Owner/trigger:** existing build/toolchain admission CHECK-19/20/26, coordinated
with the ordinary time-domain/Core/engine contract owners at the next admitted
upgrade. Keep old healthy parser fixtures and add actual new-layout JSON from
that compiler, with wrong package/host-target role/profile, redirected/escaped
path, substituted bytes and incomplete inventory as rejection neighbors. Use one
bounded admitted build reaching a library, host proc macro and build script,
then the smallest affected external-consumer check. Discover artifacts through
messages while retaining identity, root containment, inventory and byte custody.
Do not resolve incompatibility by removing checks or accepting arbitrary paths.
Native allocation observations retain their independent gate; formal work and
its deferred consumers remain after V1. No parallel campaign is created.

## Rust 1.100 candidate admission — 11 November 2026

**Research prepared; no toolchain upgrade or candidate execution.** The
[dated release review](../docs/supporting-reviews/rust-1.100-upgrade-review.md)
adds language/library/lint/Windows/tool coverage to R4-B-02 above. Its inspected
notes are still a candidate for 12 November; rolling beta docs may already
identify another release. Keep the actual 1.99.1 product baseline and all
existing execution holds. CHECK-19/20/26 and the existing affected product/native
owners retain this work; no parallel upgrade campaign or new prerequisite for
unrelated current implementation is created.

**13 November handoff — receiver source checkpoint before the requested upgrade.**
The owner requested finishing the current work before another agent upgrades and
tests Rust 1.100. The [conditional numerical receiver](engine-transport-pilot.md#conditional-numerical-receiver--source-development-13-november-2026)
is implemented on the retained 1.99.1 baseline, with 594 product inputs,
409 ordinary tests (228 KE), format and GNU/MSVC-target Clippy passing in its
exact recorded scope. Its actual caller supplies `None`; the checked explicit
model remains a component control. No production eligibility, Core transaction,
clock effect or native execution is added. The final source closeout retains
its actual compiler-contract/Python/staged results in that same task.

Start the upgrade from the signed receiver checkpoint in local/remote `main`,
after confirming its clean Git state. Keep the existing owner/hold boundaries.
The older KE analysis role still describes `964a9573` (593 inputs, 400 tests /
222 KE) and its old helper/source hashes. It is closed and intentionally cannot
admit this changed receiver; the 607 outcomes/E9 remain historical. Before using
the role, re-admit and bind the complete new compiler/source/helper/roster and
reconcile generation. Include the fixed roster checks in
`validate_engine_ke_execution` and `_admit_engine_ke_debug_retirement`, the new
privacy compiler matrix and diagnostic fixtures, role/dossier bindings and
relevant analysis-tool identities. Do not substitute a count edit or stale
receipt for actual discovery, execution, custody and independent review.
Optimized tests, current doctests/compiler controls as applicable, 90% file-line
coverage, 95% per-owner mutation and generation gaps remain required; record
what the final source closeout actually completed before selecting reruns.
No old metric result transfers across the compiler/source change.

At the next admitted toolchain checkpoint:

1. Reconcile the final 1.100 release/tag against the review, including omitted or
   changed entries. Freeze an exact compiler/Cargo/rustfmt/Clippy cohort, source
   and lockfile, targets/features, installer/manifest and binary identities.
   `beta` alone is not a version: inspect `rustc -Vv` and `cargo -V`. An available
   newer beta cannot supply a 1.100 result under that label.
2. Inventory the coupled controls before changing any pin: `rust-toolchain.toml`,
   workspace `rust-version`, `policy/tool-manifest.json`, environment admission,
   `.github/security/prepare_rust.py` and the CI toolchain-directory paths.
   Decide MSRV separately from the build compiler rather than raising it
   incidentally. Obtain and verify real new distribution/compiler/LLVM/tool
   identities; preserve wrong-release/commit/LLVM, substituted-byte and source-
   override rejection controls in `test_tool_admission.py`. Never manufacture
   hashes or loosen admission so an unqualified candidate can run.
3. Extend the existing R4-B-02 collectors and parser fixtures with candidate
   layout evidence. Include host proc-macro/build-script and target-library
   identity, missing/multiple artifacts and escaped/redirected paths. Preserve
   original healthy controls and copied byte custody. A separately pinned Kani
   verifier already knowing another layout is not a product pass; leave formal
   execution and its deferred consumers after V1.
4. With the admitted candidate and unchanged graph first, select the existing
   format/compiler/Clippy/rustdoc/doctest and contract suites that cover the
   review's inference, trait, macro, lint, Unicode/output and ABI changes.
   Include generated code, explicit vendored regressions and host build tools.
   Match negative tests to intended diagnostics with a legal-use neighbor;
   retain meaningful expectations instead of bulk suppressions or automatic
   snapshot updates. Compare effective test-harness arguments/discovery.
5. Run the affected native Windows/MSVC boundary, mitigation and resource
   qualification only in its authorized environment when its prerequisites and
   holds allow. Rebuild consistent final artifacts; source/host/cross-link
   success is not native correctness, compatibility or performance evidence.
   Retain the v3 floor, overflow checks, panic policy, complete hardening vector,
   symbols and numerical/security contracts. New allocator APIs, sample PGO and
   Windows conveniences remain optional separate proposals, not upgrade repairs.
6. Record exact candidate, commands/results, inherited versus new failures,
   review dispositions and unresolved native/companion-tool checks here. Promote
   only after the required current gates pass; retain a rollback baseline and
   never relabel old receipts as results for the new compiler. Diagnose genuine
   dependency incompatibility before any separately scoped graph change.

Documentation-only verification is separate from these planned acceptance steps.
This amendment performs no build, beta installation, global-toolchain switch,
format sweep, dependency change or native/formal execution.

## Rust 1.100 implementation — 13 November 2026

**Owner/request:** David requests upgrading Rust 1.99.1 to 1.100.0. This is the
execution child of R4-B-02 / CHECK-19, CHECK-20 and CHECK-26 above, incorporating
the supplied independently reviewed final-release handoff; it creates no new
campaign or acceptance owner. The final-release reconciliation is appended to
the [existing review](../docs/supporting-reviews/rust-1.100-upgrade-review.md#final-release-implementation-follow-up--13-november-2026).

**Starting candidate/custody:** clean HEAD
`a25696b8bf67a53ebbcf40c4c0ba43c613159ff1`, 2,078 tracked input files.
The complete initial file/index/HEAD identities are retained in
`~/.local/share/nevrotick/rust1100-20261113-v1/baseline.json`.
`Cargo.lock` SHA-256 is
`2ccabde33a800b745c42b4fe96dc4a6c300b1961ac87e149d313cae41fde5f2e`.
No dependency, patch, feature or product-semantic change is selected.

**Declared minimum decision:** raise workspace `rust-version` separately to
1.100.0, matching the exact build/CI admission cohort. This avoids advertising
continuing minimum-version qualification on a second compiler without its own
ongoing lane. No new standard-library API is required. Preserve the installed
1.99.1 cohort and starting commit for rollback; historical receipts remain
bound to their original compiler/source.

**Bounded execution/independent expectations:**

1. Admit the authentic distributed 1.100.0 compiler/Cargo/rustfmt/Clippy and
   matching host/Windows components. Update coupled live pins, CI/setup and
   ordinary-analysis pointer/inventory, preserving separate analysis compilers
   and deferred proof consumers. Wrong release/commit/LLVM, substituted bytes
   and ambient source overrides must still fail before product execution.
2. Repair the six reached artifact consumers using message-derived identities
   and actual new-layout evidence alongside old healthy layouts. Wrong package,
   host/target role or profile, escaped/symlink paths, missing/ambiguous artifacts,
   incomplete inventory and changed bytes must fail. A shared narrow parser may
   serve the ordinary collectors; final EXE/PDB exports remain separately checked.
3. Run affected admission/preparation/collector/strict tests, then the admitted
   default and explicit `engine-ke-association` dependency/portable/Windows rows
   as prerequisites permit. Linux host and Windows cross-builds establish their
   own scopes only. No direct Cargo fallback follows a failed preflight.
4. Keep the changed Engine analysis role closed until complete W2R source/helper/
   roster/role/dossier rebinding. Preserve historical 400/222, 607/E9 and current
   409/228/34/69 receipts without metric transfer. Its capture-forwarding control,
   optimized/coverage/mutation/generation exits remain with the existing owner.

The coordinator owns graph, task/review and integrated verification; separate
workers own cohort admission and artifact collectors; independent review checks
the resulting candidate. Existing resource/native Windows, fuzz, storage and UI
holds remain. Formal execution and pending proof-tool repairs remain post-V1.
Actual results, source/tool identities, limitations and next action follow here.

### Cohort and reached compatibility results

The WSL cohort is installed and environment/complete `stable-core` admission
passes: Rust/Cargo **1.100.0**, compiler
`0ef1bc386059596dada8fb65b50425aab2ea637a`, LLVM/LLD **23.1.5**,
rustfmt **1.11.0**, Clippy **0.1.100**. The distributed manifest SHA-256 is
`3051e859570f64a8c5acb9d09e87425db52c7d97287c67e8f6d57d7d34ef9258`.
The complete stable inventory has 3,975 entries, 1,110,579,075 regular-file
bytes, SHA-256
`ee3099ad012b8b779bb7b3e4d6c5b2bc735009e535d2add2c51127af010c0d90`.
Bundled LLD SHA-256 is
`9fe419ad20d121580a5289b36b4c32a1d4ce13cf6c5d113d71d890a1a43cdeba`.
The previous compiler, inventories and private installation pointer have preserved
rollback copies. The native Windows installed inventory remains **1.99.1**;
only its setup default and the WSL cross-target cohort change here.

The existing strict gate passes **47 strict + six pure-API lanes**. Cargo 1.100
exposed the synthetic workspace's absent `nevrotick-ui` profile override, then
rustc rejected two needless `Future` qualifications. Both RED receipts remain;
the fixtures now name their actual adapter and use the edition's prelude type.
Real product profile values and warning enforcement are unchanged. The actual
offline workflow gate passes all three workflows using pinned actionlint,
ShellCheck and pedantic zizmor, including two healthy/three rejection controls.
Exact command outputs, focused Python suites and tool/pointer bookends reside in
`~/.local/share/nevrotick/rust-1.100-admission-20261113/`.

Fresh metadata acquisition used a private mount namespace and a dedicated
512-MiB/16,384-inode tmpfs; it exported 2,083 metadata files, preserved the lock
and retired its mount. The default and explicit KE dependency rows each passed
28 lanes, including Linux/Windows graph and warning-free cargo-deny checks, on
their retained source/helper candidates. The deliberate root MSRV change was
independently checked as the sole parsed manifest delta; only its manifest hash
and the canonical code-owned dependency-policy pin were rebound. All package,
feature, licence and patch records remain unchanged. Receipts are in
`~/.local/share/nevrotick/rust1100-20261113-v1/`.

The ordinary product snapshot currently has 594 inputs, canonical candidate
`a514f0dcfc898bce49c9502515341c80cd6e80f0a5af82504ed17495b1567a72`.
The full portable default row passes patched-dependency controls and formatting.
Its initial cold 12-job compiler command failed with rustc/LLD thread-creation
`Resource temporarily unavailable` under the unchanged 128-task sandbox. The
small causal repair uses the existing six-job budget for cold workspace compiler,
Clippy/rustdoc and corresponding Engine/Windows links. Command-construction RED
controls and 154 focused verifier/profile Python controls pass. A real six-job
retry clears that failure and reaches the inherited missing `fontconfig.pc`
prerequisite (`yeslogic-fontconfig-sys`); the full portable row remains incomplete.
The retained Debian-13 optional SDK also mismatches this WSL host's four runtime
hashes. No ambient SDK, dependency or admission exception is substituted.

The six artifact boundaries have old/new-layout and rejection controls. A real
Windows debug library build emits libraries, host proc macros and build scripts
in the new layout, after a reached preflight caught and repaired the old LLD pin.
Its collector then exposed an inherited full-lockfile unique-name assumption;
the repaired closure resolves exact locked versions/sources. Separate replay of
the immutable successful build output attributes and independently copies 28
artifacts, preserving original bytes. This is parser/copy evidence; a fresh
complete observer build and other current execution rows remain separately
recorded below. Core build-script output admission follows the actual emitted
`build/<package>/<hash>/out` shape. The shared ordinary collectors validate each
observed unit and its complete files; wholly omitted unrelated units still need
an independent selected closure and are not claimed covered by Cargo JSON alone.

The time-domain ordinary contract driver stops before compiler execution: its
nested `ntp-wire-analysis` policy hash is already stale at starting HEAD, and its
166-input role predates the current 594-input snapshot. The Engine legacy role
likewise declares 168 inputs. Their source/role admission remains open. No
unrelated fuzz metadata repair, count-only bypass or old-campaign resurrection
is made. The changed KE role's complete W2R, capture-forwarding discriminator,
coverage/mutation/generation and native obligations remain open. No product Rust,
lockfile, verification inventory or hardening configuration change follows.

### Final bounded handoff

All results below bind the final 594-input product candidate
`a514f0dcfc898bce49c9502515341c80cd6e80f0a5af82504ed17495b1567a72`;
each receipt also retains its actual helper, tool, vendor and configuration
identities. Product Rust source, lockfile, v3/mitigation configuration,
verification inventory and the closed KE campaign policy remain byte-identical
to the starting candidate. The workspace MSRV and its exact manifest/policy
admission are deliberately changed as recorded above.

| Executed row | Actual result and boundary |
| --- | --- |
| Final default dependency row | **Passed**, 28 lanes, Linux/Windows metadata/features and cargo-deny. `dependencies-final-default.json`. |
| Final explicit KE dependency row | **Passed**, 28 lanes, same unchanged graph with the separately selected prototype. `dependencies-final-engine-ke-association.json`. |
| Full portable default | **Incomplete** at the inherited missing Fontconfig prerequisite. Format and reached patched-dependency controls pass. The six-job retry clears the earlier thread-creation failure. `portable-default-v3.json`; no prototype portable retry against the identical missing SDK. |
| Windows explicit KE row | Workspace compiler and strict Clippy **pass** for all seven members, including Slint. Release UI rustc is then killed by signal 9 during LTO; a matching-time kernel record reports `CPU Watchdog Timeout (hard)`. The existing 90-CPU-second cap remains. UI release/export and the later observe release link are **incomplete**; no full default Windows repeat against the same release blocker. `windows-ke.json`, `kernel-cpu-watchdog.jsonl`. |
| Fresh allocation observer, debug | **Passed**, all seven stages: boundary/compiler/format, actual library build, sealed dependency boundary, observer Clippy and Windows link. Exactly 28 attributed artifacts are copied and sealed. `allocation-debug-v3/verification.json`; emitted AMD64/PE32+ image SHA-256 `9a69ae18128dbbac5c9a654068537f8fd556694bb8c3bafde480f2d25d8c3da9`. No native execution. |
| Engine Windows libtest build | **Passed**, including actual new-layout executable selection and separate PE checks for test/control/launcher/CPU images. `engine-libtest-build/verification.json`; no native lane. |
| Fresh bounded Engine compatibility | Actual **409 ordinary + 409 optimized** tests, **228 KE** each; GNU/MSVC Clippy, **69 doctests** (56 compile-only) and **34 ownership/privacy compiler controls** (six healthy/28 intended refusals). Exact names/causes match the independently retained roster and new freeze. **Aggregate incomplete**, as explained below. |

The task-owned Engine recipe adapts the existing source-closeout/resource owner,
binding all 594 product inputs, 24 reached helper inputs, authentic tool/vendor
identities and unchanged Rust source to fresh recipe/freeze v2. It uses the
unchanged 3-GiB RAM, 512-MiB swap, 512-task outer caps, inner sandbox limits,
four-GiB startup headroom, finite 600/660-second child/parent budgets and
768-MiB aggregate allocated-output cap. Earlier prepared-only freezes remain
historical; no previous compiler execution or metric result is reused.

The optimized command itself exits zero and executes the exact 409 cases, but
its **after-command** storage check observes **846,266,368 bytes** against
**805,306,368 bytes** (768 MiB). The raw workload and resource receipts remain
incomplete, `qualification_passed=false` and `campaigns_reopened=false`.
Independent offline adjudication verifies the actual ordinary/optimized names,
doctest classifications and intended compiler diagnostics without converting
that failed resource gate into a pass:
`engine-ke-compatibility-v2-offline-adjudication.json`, SHA-256
`b274b20b40f38d8f75c20e5d7e6cf660cb60544460692917100687c7aef1fa65`.

Observed Engine peak RAM is 1,612,906,496 bytes, swap 20,766,720 bytes and
51 tasks/one Cargo process; no OOM or PID-limit event occurs. Lowest observed
host available memory is 3,265,007,616 bytes. Independent live readback verifies
the unit and cgroup retired, no recorded PID/start identity remains alive and
no observer/cleanup error occurred. Exact input bookends and private-source
restoration pass. This supplies bounded behavioral/compiler evidence, not W2R,
coverage/mutation/generation, native or release qualification.

Final focused Python evidence: shared collector 154, Core 358, Engine 125,
time-domain 29, allocation 19 and native selector 19 tests pass. Affected Core
and Engine cases were rerun after the last shared-helper changes. Cohort,
strict, workflow, cold-command and linker controls retain their separate
receipts and overlaps; no pooled test or product-completion percentage is used.
Independent integrated review found no remaining material defect in this bounded
patch. `git diff --check` passes; nothing is staged, committed or published.

**Next single bounded action:** keep R4-B-02 as owner and prepare a resource
recipe that retires only verified disposable profile caches between the completed
compiler/ordinary and optimized phases, or separates optimized execution into
its own admitted slice, while preserving source/raw evidence and the 768-MiB cap.
Retain this first failure; do not delete evidence or raise the cap to manufacture
GREEN. Then finish the existing SDK/release resource admission and complete the
W2R source/helper/roster/dossier binding before current metric campaigns. The
Linux Fontconfig profile, UI release CPU budget, ordinary analysis roles and
all native/fuzz/storage/UI/post-V1 proof holds retain their existing owners.
No further heavy campaign is running at handoff. Rollback remains the coherent
preserved 1.99.1 cohort plus starting commit; revert only this task's changes if
needed, without discarding later work.

## Accepted 14-day dependency cooldown — 13 November 2026

**Authority/owner:** the new supplied implementation handoff records David's
settled **“14 days it is”** decision, now [OD-19](../docs/nevrotick-owner-decisions.md#23-od-19--14-day-registry-dependency-cooldown).
Continue R4-B-02 / CHECK-19, CHECK-20 and CHECK-26; no second campaign or new
package-identity programme. This supersedes the earlier optional/no-delay
status for this policy only. Fourteen days needs no further owner approval.

**Custody/prerequisite:** HEAD remains `a25696b8bf67a53ebbcf40c4c0ba43c613159ff1`.
Preserve all 37 dirty files from the preceding Rust upgrade. The complete
starting worktree hashes/status/index are in
`~/.local/share/nevrotick/cooldown-20261113-v1/baseline.json`.
The installed and admitted Cargo is 1.100.0, source `3acc79c0c841844675bc53a605922dbfc441e750`;
its compiler/MSRV selection and outstanding qualification remain above. This
policy adds no real dependency upgrade and changes no MSRV, provider or product
Rust behavior. The accepted lock remains SHA-256
`2ccabde33a800b745c42b4fe96dc4a6c300b1961ac87e149d313cae41fde5f2e`.

**Bounded contract and implementation sequence:**

1. Preserve exact whole-config admission and Windows v3/hardening while adding
   `registry.global-min-publish-age = "14 days"` and
   `resolver.incompatible-publish-age = "deny"`. Refuse global/named-registry/
   resolver age environment overrides, including empty/equal values, using
   names-only diagnostics. Preserve ancestry/home/legacy refusal.
2. Reuse the existing schema-3 graph owner before archive/vendor publication
   and frozen verification. Grandfather only the exact accepted graph. New,
   imported, manual or bot lock changes need guarded baseline reproduction,
   complete graph/delta comparison and verified publication-time admission for
   every new registry identity, including host/build transitives. Unknown age
   remains unadmitted unless an individually recorded OD-04 exception applies.
3. Share config/cwd/ancestry checks with locked metadata refresh. Keep its lock
   byte-identical, no crate downloads and dedicated filesystem quota. This
   refresh is not graph-update approval or a cooldown attestation. Use fixed
   reviewed argv and cleared environments; one urgent acquisition child may
   receive `allow` only under an exact concrete decision covering the whole delta.
4. Run isolated sparse-registry controls with real admitted Cargo: old/young
   direct and transitive neighbors; exact-young refusal and eligible control;
   locked/missing-timestamp coverage limits; per-registry precedence; transient
   override followed by normal refusal; publication, frozen/metadata and cleanup
   controls. Fixtures execute no package code and contact no public registry.
5. Update maintained owner/review/skill/source/tooling/CI surfaces, and record
   configuration, route integration, fixture qualification and product/native
   status separately. Existing resource/native/fuzz/storage/UI/proof holds remain.

The coordinator owns graph integration, refresh and maintained documents; separate
workers own config admission, sparse fixtures and the shared changed-graph owner.
No direct Cargo or relaxed-admission fallback follows a missing prerequisite.
Results and remaining gaps follow after the integrated candidate is frozen.

### Cooldown completion receipt

**Decision recorded:** OD-19 is accepted and implemented in this bounded tooling
scope. **Configuration/guards implemented:** exact 14 days/deny; CPU/test-thread
budgets, complete v3/Windows hardening vector and whole-config equality are
preserved. The shared `require_cargo_context` performs bounded unchanged config
reads, rejects inherited age overrides by name only, and checks canonical Cargo
home plus ancestor/home/legacy shadows. Acquisition and verification reuse it;
CI explicitly unsets only its inherited manager selection at the affected direct
entrypoints. Arbitrary command/configuration overrides are not accepted.

**Relevant update paths integrated:** the current schema-3 owner requires
`cooldown_admission`, with an exact pre-policy lock/registry checkpoint and no
retrospective age claim. Product execution and both direct/CLI vendor preparation
must pass the actual graph decision; acquisition rechecks it before publishing.
Changed graph records reconstruct the complete direct/transitive registry delta,
retain raw publication rows/checksums and compare the entire reproduced lock,
including local records and dependency edges. Unknown ages fail ordinary approval.
The small code-owned checkpoint attaches each accepted graph/admission hash and
prior exception references, so later updates start from the current accepted
baseline and do not reclassify its unchanged previously approved young versions.
No new audit database or full provenance inventory is created.

The new structured metadata-only `dependency_cooldown.py` producer covers scoped
precise updates (including safe qualified selectors), manifest/feature/target/
patch resolution, independent initial workspaces and imported-lock comparison.
It binds candidate manifests/config/tool/source before and after acquisition,
uses fixed argv, an isolated cleared child and the existing dedicated quota, and
exports only new lock/decision/result files through an owned directory descriptor.
It never writes the accepted checkout/policy/vendor. Output path aliases, extra
or escaping filenames and oversized payloads fail. The production urgent-exception
map is **empty**; a JSON assertion of approval cannot grant an exception. Future
concrete OD-04 approval binds the entire delta and only one precise-update child
receives `allow`. Parent/subsequent normal environments remain 14/deny.

The only earlier live Cargo update route, metadata refresh, remains exactly
`cargo update --workspace --locked` followed by RustSec acquisition. Its new
context/cwd binding and drift checks do not turn it into graph approval or
cooldown attestation. Source/download/export bounds, identical lock and no-crate
checks remain. Frozen CI/verification consumes the approved graph. No updater,
bot, real dependency/provider change, cargo-install route or global config is added.

**Isolated qualification and current checks:**

| Boundary | Executed result |
| --- | --- |
| Real admitted Cargo sparse fixtures | **2 tests / 14 Cargo calls pass** across two bounded groups: old/young direct and transitive selection/backtracking, exact-young refusal beside eligible control, safe qualified selector, one-child exception/complete delta, locked-young retention, subsequent fresh normal refusal, missing timestamp and registry precedence limits, and frozen offline metadata. Three calls intentionally return 101; eleven return zero. 15 + 17 HTTP requests remain inside the isolated namespaces; zero cooldown archives or compiled artifacts. |
| Original sparse metadata/archive control | **1 test passes**, retaining metadata-only refresh versus explicit inert archive-fetch discrimination. This archive positive control is separate from the zero-archive cooldown cases. |
| Graph/admission/producer/custody controls | **28 tests pass**, including sequential approved updates with a retained young exception, forged/missing raw publication rows, complete delta/edge comparison, generated/imported lock mismatch, manifest/config/source/tool drift, oversized-before-read and canonical output bypasses. Five controls exercise the actual `resolve(args)` dataflow while substituting only Cargo acquisition and quota capacity. |
| Final focused environment/graph/profile/archive/refresh/Cargo-policy suites | **204 tests pass** together. Environment/context has 36; Slint profile 33; Engine profile 19; archive/publication 30; metadata refresh 37; Cargo policy 21; the graph 28 above is included, not extra. |
| Product admission/result accounting | **123 tests pass**, including mandatory age-boundary refusal before execution. Legacy archive/source-profile fixtures explicitly isolate the higher age authority; separate real-boundary missing-decision, manual-lock, post-download drift and healthy baseline controls prove it. |
| Environment + strict configured entrypoints | **Pass**. Strict has 47 fixture lanes + six pure-API lanes; no compiler/MSRV/cohort change is made by this policy. |
| Security/workflow/skill validation | **48 Python security tests pass**; the actual three-workflow actionlint/ShellCheck/pedantic-offline-zizmor gate passes with two healthy/three rejection controls; **66 skills** pass metadata/link/inventory checks. Hosted CodeQL remains deferred. |
| Current frozen dependency rows | **Both pass, 28 lanes each**, Linux/Windows default and explicit Engine-KE graph scopes. They consume the unchanged approved lock/vendor and fresh admitted advisory snapshot; they do not prove fresh selection age or execute package code. |

Meaningful RED receipts remain: the previous acquisition entry reaches its
transport boundary with no age decision; the new entry refuses before network
and preserves the accepted-baseline healthy neighbor. Metadata refresh previously
accepted inherited/shadowed age settings and config drift; three new rejection
cases plus a positive context receipt now pass. Early paired dependency rows
completed their Cargo checks but correctly returned incomplete when the last
publisher guard changed bound helper bytes; final rows use fresh destinations
and unchanged input bookends. No earlier result is silently relabeled.

The earlier Rust upgrade left six-job command expectations stale in the Engine
profile tests. Their historical command digests remain unchanged: controls now
independently require only the documented eight cold-build rows to use six jobs,
normalize just that difference for historical comparison, and retain every other
command/flag/test-selection assertion. This fixes the test expectation inherited
by this policy slice; it changes no production command here.

**Final identity/custody:** source candidate
`e7cd91df3737cac9f5f820d0228179698603ee76d876dfcb6a89d11bddbc12a1`,
595 product inputs. Graph helper SHA-256
`9ce605317da2e4054614e385c54e3d3ab4a5f1efbb9d3f97a37fefcb1e5c2f94`;
shared environment checker
`df124d3c05865882fda7a18ff6b5c6e70d76e453a0196e777fa39ca0aa6a5b27`;
Cargo config
`0f56f93b35b5d85a490afe3d62f53511f5697465b0d18564ffee805b761232a5`;
dependency policy raw SHA
`30c5b238af6a94d379348b71341e4d6422a32f82fd458d7821fb3a2603d3aac4`.
The package/source/feature/grant/patch policy data differs only by the new
`cooldown_admission` subrecord; the existing independent canonical policy pin
is updated coherently. Lock SHA remains `2ccabde33...f2e` as recorded above;
291 compiler/MSRV/Rust/lock/verification/closed-role files match this slice's
initial dirty snapshot. No staged content, commit, push or deployment is made.

Exact commands/exits, RED/GREEN logs, source maps and current frozen receipts
are in `~/.local/share/nevrotick/cooldown-20261113-v1/`. Final real-Cargo qualification
is `~/.local/share/nevrotick/cooldown-fixtures-20261113-v1/fixture-qualification-v3.json`,
SHA-256 `7e7f7e6feaa0dd55baf335cba237660ac89b6388a4d11b13382f704ff9ef393f`.
It binds the final helper/guard/fixture bytes, exact Cargo, UTC intervals and
publication data, expected failures and cleanup. Graph-producer and fixture
receipts remain separate; no pooled product-completion percentage is used.

**Product/native qualification:** no gratuitous real version update or public-
registry producer invocation was performed. Actual Cargo selection/environment
semantics are exercised in the local sparse peer; producer source-copy/quota/
import/output plumbing has the explicit controlled seams above. A future real
update must execute that guarded producer with its own reviewed candidate and
retained decision before new graph approval. The earlier full UI/CPU/scratch
qualification gaps remain above; native/fuzz/storage/UI and post-V1 proof holds
are unchanged. No current product/native/release pass is inferred from fixtures.

**Next action:** use this selected rule for the next authorized dependency
change. This bounded policy implementation has no remaining required work;
continue the ordinary product/build queue with the existing resource/role/native
owners and holds. No owned acquisition or test process remains running.

### Final qualification decision — 13 November 2026

This retained checkpoint precedes David's prerequisite installation and explicit
resumptions. The [current continuation](#rust-1100-qualification-continuation--13-november-2026)
below supersedes its stop and next-action instructions; its original failures
and candidate-specific observations remain historical evidence.

**Request/scope:** David requests final qualification of this Rust-upgrade and
cooldown work. R4-B-02 / CHECK-19, CHECK-20 and CHECK-26 retain ownership. This
checkpoint closes the cooldown tooling assessment; it does **not** close the
incomplete Rust application/build qualification above.

**Cooldown: qualified within the declared tooling scope.** Independent final
review found no remaining required cooldown gate or must-fix defect. It reviewed
the last publisher tightening on helper `9ce60531…`: exact three-file payload
inventory and bounds, canonical private parents, no-follow directory descriptors
and exclusive publication. The 28 producer/admission controls, 14 actual Cargo
fixture calls and both 28-lane frozen dependency rows retain their separate scopes.
Controlled producer acquisition/quota seams are explicit; a gratuitous real
public-registry version update is not required to complete this policy slice.
The next actual update must execute that producer and the existing graph/source
review before approval.

**Evidence reuse/current identity:** both dependency receipts still bind all
595 current inputs to candidate
`e7cd91df3737cac9f5f820d0228179698603ee76d876dfcb6a89d11bddbc12a1`,
with zero drift. The final sparse-fixture and producer receipts bind the current
helper, environment checker and tests; all twelve executable identities in each
real-Cargo group match their retained hashes. All worktree bytes match the prior
handoff before these two documentation amendments. Unchanged checks are reused;
no fresh execution or broader result is inferred. HEAD, index and lock are
preserved; no stage, commit, publication, installation or package change occurs.

**Rust qualification: incomplete, not promoted.** The remaining actions are:

| Open gate / owner | Actual limit and required next action |
| --- | --- |
| Portable UI / existing host-SDK owner | Ubuntu 24.04 has Fontconfig/Freetype runtimes but lacks development headers, pkg-config records and linker inputs. Follow the existing CI host preparation (`pkg-config`, `libfontconfig-dev`), verify both pkg-config queries, then execute the configured full portable rows on a fresh admitted snapshot. The retained Debian-13 SDK has mismatching runtime/pkgconf hashes and cannot substitute. Installing prerequisites alone supplies no test pass. |
| Windows release/export / R4-B-02 resource owner | Retain the release rustc SIGKILL and matching hard CPU-watchdog record. A reviewed finite release-link resource profile is needed before retry; the present 90 CPU seconds/process and other bounds remain. No lower-job-count remedy or completed executable/PDB export is claimed. Native Windows remains separately held. |
| Engine compatibility / existing source-closeout resource owner | Preserve v2's 846,266,368-byte after-command failure against 805,306,368 bytes. Prepare a fresh v3 recipe/freeze for the current source/helper bindings. After exact 409/228 ordinary, 34 compiler-control and 69/56 doctest identities pass and all commands are reaped, narrowly retire only that new slice's verified disposable GNU `work/target/debug` cache before optimized execution. Record inventory/hash, allocated bytes, protected-input bookends and pre/post storage checks. The historical retirement guard expects 400/222 and cannot be reused unchanged or given fabricated records. Keep all raw results and the failed v2 tree. |
| Analysis/source binding / existing ordinary-role and W2R owners | The old time-domain/Engine source roles and changed KE dossier/roster/helper bindings remain unadmitted. Complete their source admission before the respective required rows or any new coverage/mutation/generation campaign. Historical counts supply no current metric pass; all campaigns remain closed. Formal work remains post-V1. |

The read-only cache measurement found 518,811,648 bytes exclusively owned by the
retained GNU debug cache. Removing an equivalent **fresh-run** cache projects
327,491,584 bytes for that measured tree. This is a sizing estimate, not an
executed retirement or resource pass. The proposed v3 recipe does not yet exist.
Keep the 768-MiB output cap, 3-GiB RAM, 512-MiB swap, 512-task outer cap, inner
limits, six Cargo jobs, 600/660-second budgets and existing disk floors unchanged.

**Current stop/resumption:** the recorded preflight observes **3,195,342,848
bytes available RAM**, below the **4,294,967,296-byte** Engine startup minimum.
No heavy workload, mount, installation or product process was started. No other
process was stopped. Stop heavy work here; do not wait for resources or restart
automatically. On David's resumption after resource recovery, the next single
bounded action is the reviewed v3 cache-retirement recipe preparation above,
followed by its fresh resource preflight and execution. SDK preparation and the
release-link budget remain separate required gates; this checkpoint lifts none
of the native/fuzz/storage/UI/proof holds.

The existing `~/.local/share/nevrotick/cooldown-20261113-v1/` evidence chain now
also contains `qualification-start.json`, `qualification-preflight.json`,
`qualification-tools.json` and the final qualification/custody receipt. They
record the current stop and reuse argument, not a successful heavy rerun.

### Qualification retry — 13 November 2026

**Resumption/authority:** David explicitly requests another attempt. Continue the
same R4-B-02 / CHECK-19, CHECK-20 and CHECK-26 qualification, preserving the prior
failures and all product/native execution holds. Initial worktree bytes still
match the final qualification receipt; the resumed freeze is retained as
`cooldown-20261113-v1/qualification-retry-start.json`. Available RAM initially
improves to about 3.8 GiB, still below the unchanged 4-GiB Engine launch minimum.
Prepare/review the bounded recipes first; repeat that preflight immediately
before any heavy launch. No unattended restart follows a terminal resource stop.

**Reviewed release-build resource decision:** permit **one fixed 300-CPU-second
per-process trial** for the two existing Windows release-link commands only.
The original 90-second failure remains recorded. A CPU limit counts a process's
threads, so a multithreaded LTO process can exhaust it before the independent
300-second wall timeout. The observed failure establishes that 90 was
insufficient; it establishes neither a sufficient nor an optimal replacement.
Three hundred is a predeclared finite compilation ceiling for this trial, not a
measurement or an inference equating CPU with wall time. Do not escalate again
automatically if it fails. Extending the selected profile to the Engine release
link prepares that coherent artifact cohort; only the UI failure was observed.
The [Linux resource-limit contract](https://man7.org/linux/man-pages/man2/getrlimit.2.html)
supplies the per-process/thread, inheritance and hard-limit SIGKILL semantics;
[util-linux prlimit](https://github.com/util-linux/util-linux/blob/master/sys-utils/prlimit.1.adoc)
defines a single numeric limit as both soft and hard.

The coordinator and independent resource reviewer select this narrow build
profile within the existing build-owner action above. Admit only the exact
reviewed Windows row identity/argv/profile; expose no free-form CLI/environment
budget and record the effective profile in each lane receipt. All other commands
keep 90 CPU seconds. Keep the 300-second command wall timeout, 4-GiB address-space
limit, 128-task inner limit, selected build jobs, isolation and complete product
hardening unchanged. This changes no product runtime/CHECK-21 budget, privilege
or security exception. Discriminating selection/refusal and actual lightweight
kernel-limit controls precede any trial; they do not establish a release pass.

**Other bounded preparation:** a fresh external v3 Engine recipe must guard
cache retirement against the current independently retained ordinary/compiler/
doctest rosters and protected source/helper/tool bindings. Its 768-MiB storage
cap, 3-GiB RAM, 512-MiB swap and all other prior limits stay unchanged. The old
failed v2 evidence and caches are preserved. For portable UI, passwordless sudo
is unavailable; David has been asked to supply the existing Ubuntu development
prerequisites. No missing-capability fallback or development-header installation
is treated as a completed portable check. Actual results follow after source
freeze, focused controls and fresh resource preflight.

**Reviewed ordinary-contract resource decision:** the two inert external-contract
rows have no global 4-GiB host-RAM launch rule. Their shared 2-GiB output
requirement is a **disk** floor. Independently review and attempt them sequentially
under a separate owned **1-GiB memory / 512-MiB swap / 512-task** envelope, with
fresh host available RAM at least **2 GiB**, a **360-second** outer deadline and
the unchanged disk floor. Keep each analysis command's existing deadlines, jobs,
8-GiB address-space limit and timeout-derived CPU limit unchanged. This is a
separately bounded compatibility attempt, not a reduction of the larger Engine
recipe's 4-GiB minimum or a claim that 1 GiB is sufficient. Retain actual caps,
peak/OOM/PID events, exits and owned cleanup; do not raise limits automatically
after an OOM or timeout.

Before either row, admit its exact complete current product count **and digest**,
capture the full source/helper map and retain the normal input bookends. The
time-domain contracts-only role must not consume or re-admit the stale fuzz
bindings. The Engine role remains limited to checked configuration/schedule
construction; neither role admits metrics, the closed KE campaign or formal work.

**Host capability and actual ordinary results:** David reports installing the
requested Ubuntu development inputs. Live `pkg-config --modversion fontconfig
freetype2` succeeds (2.15.0 / 26.1.20); dpkg identifies Fontconfig development
2.15.0-1.1ubuntu2 and Freetype development 2.13.2+dfsg-1ubuntu0.2. The original
missing-SDK stop is preserved; this enables a later full portable execution.
The optional Debian SDK is neither changed nor used.

Both real stable-core contract entrypoints now **pass** on the current
595-input candidate
`9e5b1ecfcb5bdb3d2ecd2a01090f94336e16776431b9f92c77c72bef74e054eb`.
Time-domain executes 80 lanes, two legal runtime consumers and 75 intended
compiler refusals; Engine executes 15 lanes, one legal runtime consumer and
12 intended refusals. Their observed maximum memory is 721,420,288 and
647,159,808 bytes respectively, zero swap, and observed task maxima 37 / 27.
The 1-GiB envelopes pass, with source/tool bookends, retired units/cgroups,
no remaining owned PIDs and no cleanup errors. Raw driver/resource evidence is
under `rust1100-20261113-v1/ordinary-{time-domain,engine}-contracts-v1/`.
These are current external-contract/compiler results, not metric or native passes.

The fixed wrapper's independent review first found a parent-loss exclusion gap,
then an initial-readback foreign-InvocationID adoption gap. Retained RED controls
reproduce both. One shared systemd unit plus complete exact mode/nonce argv proof
before ownership adoption closes those paths; all 11 controls pass on frozen
wrapper `c31a4487…`. Actual runs use that reviewed version. Historical variants
and preparation receipts remain separate.

**Later explicit resource steering:** after being told that available RAM was
about 3.96 GiB, David says **“carry on. Windows would adapt”**. For this attempt,
select a **3.5-GiB startup-availability floor** in new Engine v4 and product
envelopes. Keep the **3-GiB hard RAM / 512-MiB swap / 512-task** caps and the
**1-GiB live available-memory stop**. This changes only startup headroom; actual
observation determines whether the workload can finish. It is not a pass of
the earlier 4-GiB admission. Preserve prepared v3 / freeze `4d46b474…` unchanged;
v4 uses fresh versioned output/freeze names. Independent normalized-diff review
and 29 cache-retirement controls confirm all other Engine limits unchanged.

For the four fixed full-product rows (portable/Windows, default/explicit KE),
select the same hard caps and new startup floor, 5-GiB startup / 4-GiB live disk
floors, and a finite **1,800-second** outer deadline with **1,750-second** child
budget. The configured CI job has a 35-minute overall timeout; this separately
declared 30-minute per-row trial leaves its existing 300-second command deadlines
and all compiler/test limits unchanged. Expose no arbitrary argv or budgets.
Use one shared unit per product envelope family and the reviewed ownership
predicate; run only one compiler workload at a time. No automatic resource
escalation follows a failure. Actual full-row results remain pending below.

**Engine v4 actual result: bounded compatibility/resource pass.** Fresh freeze
`1e8d904c…` binds the same 595 product inputs and 25 helpers. All 42 raw lanes
reconcile to the independent exact 409 ordinary / 409 optimized (228 KE each),
34 compiler controls and 69 doctests (56 compile-only). The guarded, quiescent
retirement records 1,591 cache entries / 518,815,744 allocated bytes, then removes
only `work/target/debug`. All 87 storage samples stay below 805,306,368 bytes;
maximum 626,487,296 and final optimized after-sample 327,929,856 bytes. This closes
the earlier aggregate scratch failure without raising its cap.

The actual envelope passes with observed maxima 1,820,184,576 memory bytes,
53,248 swap bytes and 56 tasks, zero OOM/PID events, matching input/private-source
bookends and complete owned cleanup. Independent review reparses the raw roster,
diagnostic and resource receipts and confirms the unit/cgroup retired. The raw
`qualification_passed=false` and `campaigns_reopened=false` intentionally remain:
this is the named compatibility/resource exit, not W2R/metric/native completion.
Evidence remains in `rust1100-20261113-v1/engine-ke-compatibility-v4/`.

**Full portable v1 first failure: retained cgroup OOM.** The 3-GiB full-product
trial ends incomplete after about 202 seconds, at simultaneous UI library/libtest
compilation. Systemd records `Result=oom-kill`, SIGKILL and the kernel names the
exact unit with `CONSTRAINT_MEMCG`. The observed RAM/swap maxima equal the hard
3-GiB / 512-MiB caps. The last sampled zero OOM counters precede unit loss and do
not contradict those terminal kernel/systemd outcomes. No driver result survived;
partial artifact timestamps establish no completed portable row. Owned cleanup
passes, with no remaining PIDs/unit/cgroup. Keep the original source and complete
`product-portable-default-v1/` evidence.

**Separately reviewed next full-product profile:** the host minimum during that
failure is 2,488,844,288 available bytes, above the unchanged 1-GiB live stop.
Current free capacity after cleanup is about 5.6 GiB. The recorded failure is
aggregate compiler allocation, not a product runtime-budget defect. The original
3-GiB product envelope was an unqualified build trial borrowed from the smaller
Engine slice. Select one manually reviewed fresh **4-GiB build-RAM** experiment,
requiring **5 GiB available at startup**, with unchanged 512-MiB swap, task, CPU,
address-space, job, wall, disk and live-memory bounds. Four GiB is not yet shown
sufficient. Stop if this experiment also fails; implement no automatic ladder.
The successful Engine **3-GiB / 768-MiB** profile is unchanged.

New external product v2 output paths preserve the failed v1 tree. Both versions
share the same fixed systemd-unit family, preventing overlap after parent loss.
Independent review and 12 preparation controls check the exact profile delta;
the product driver report has a fixed 16-MiB read bound, independently exercised
with actual prior report sizes and oversized refusal before `read_text`. Stdout
stays bounded at 4 MiB. These are compiler-build controls; shipped runtime
budgets and product hardening do not change. Actual v2 results follow separately.

**Product v2 result and causal repair:** the 4-GiB attempt reaches and passes
the workspace compiler, strict Clippy, host Engine build and rustdoc. It then
returns a normal exit 101 while linking the UI `tray_ui` test: bundled LLVM/LLD
throws `std::system_error: Resource temporarily unavailable`. The observed task
peak is 131, with the inner 128-task limit and surrounding wrapper processes;
the host exposes 14 CPUs. OOM counters remain zero. Memory-limit reclaim is
recorded separately and is not relabeled OOM. The driver partial receipt survives
with 25 lanes, and owned cleanup passes. Preserve
`product-portable-default-v2/`; it is no complete portable pass.

Reduce **only** portable `product-tests:nevrotick-ui` cold compilation from six
Cargo jobs to **two**, in both dependency profiles. Keep all test execution,
other package build concurrency, selections, compiler flags, hardening and
resource/time limits unchanged. The actual linker failure is RED; 130 verifier
and 19 profile controls pass after the narrow repair. Existing historical
command digests remain, with an independent exact UI-two-jobs assertion before
normalizing that one token to its historical six. Independent comparison of
1,167 configured rows confirms no other command delta.

**New final product identity:** 595 inputs,
`e4c4ebd162f392098fa6284579e35f995d4075253840ff0d90df8e6932e3ec8f`.
The only two changed product entries are the verifier and included profile test;
all 351 Rust inputs, manifests, lock, configuration, tool and vendor inputs are
unchanged. Rebind only the three ordinary-contract candidate-pin literals to
this complete map; 29 focused admission controls pass. All historical policy
fields and closed campaigns remain unchanged.

**Explicit unaffected-state evidence reuse:** retain the original `9e5b…`
Engine-v4 and ordinary-contract receipts and their actual source maps unchanged.
They are not executions of the new full product snapshot. Their Rust/tool/vendor/
configuration and selected Cargo/rustc commands remain identical; neither path
invokes the changed portable UI command-builder branch. All other verifier
functions/classes, including sandbox, admission, collectors and result accounting,
are AST-identical. Ordinary role changes are only the independently reviewed
candidate-pin literals. Independent review accepts those observations for their
unchanged component/compiler guarantees. Fresh full-product executions on
`e4c4…` must still qualify the changed UI scheduler and complete integrated rows.

New external product v3 binds `e4c4…` and fresh output paths. Its inverse
normalization reproduces v2 exactly after reversing only candidate/output/doc
labels; the fixed unit family and every 4-GiB/startup-5-GiB limit are unchanged.
Twelve preparation controls pass. No further memory/process/time escalation is
selected; actual new-candidate rows follow below.

**Product v3 disk stop and storage disposition:** the two-job portable attempt
reaches 231 seconds with no OOM, observed task maximum 50 and orderly owned cleanup,
then the unchanged 4-GiB live disk reserve stops it. No complete driver receipt
survives. Keep this separate from both the v1 OOM and v2 linker failure; it is
not a completed portable row.

The two task-created failed target caches occupy 7,912,312,832 unique allocated
bytes. Their exact paths are
`product-portable-default-v1/scratch/nevrotick-product-hgvhcbu0/work/target`
and `product-portable-default-v3/scratch/nevrotick-product-9f6x_0xz/work/target`
under the existing Rust evidence root. Before retirement, a bounded streamed
inventory retains 19,670 path/inode/size/block/hash entries, all protected
non-target source/raw bytes, and 1,633 forensic mappings to 93 unique objects /
11,930,222 retained bytes. These include all six generated Rust identities,
the 11.86-MB generated UI source and the compiler/build-script diagnostics.

Independent review approves only those two terminal failed-cache trees, under
script `5841f95d…` and preparation SHA
`a88ffe9f738915606fdb362fd7f70562d4ea3312ecc358ec770401bab5e905e5`.
Fresh unit/cgroup absence and all 533 recorded PID/start identities being dead
precede fixed-path, descriptor-anchored removal; all inventory/protected/forensic
bytes are revalidated. The actual retirement succeeds, recovering exactly
7,912,312,832 available bytes (3,935,936,512 to 11,848,249,344). Earlier statements
retaining the complete failed trees now exclude only these explicitly retired
generated caches. Raw failure/source/forensic evidence remains; those discarded
cache bytes cannot be replayed from the manifest alone. The failed Engine v2
tree, current sources, tools, vendors and unrelated data remain untouched.

**Configured Windows scratch route:** the existing pointer already selects
`/mnt/c/Users/perso/AppData/Local/NevroTick/ui-m0/work`, with about 226 GiB free.
A fresh owned probe confirms bytes, hardlinks and symlinks; the configured
isolated std-only compiler fixture also passes all eight lanes, two unit tests,
one doctest and the MSVC compile check on that filesystem. This is readiness
evidence, not a product or native-Windows pass. Drvfs reports mode 0777; no Linux
private-mode or Windows ACL qualification is inferred.

New product wrapper v4 puts only fresh, fixed per-mode generated scratch there;
run control, raw reports and exported artifacts stay on Linux. It binds the
pointer bytes and exact selected route, refuses existing/symlinked scratch, and
enforces the same 5-GiB startup / 4-GiB live disk floors on **both filesystems**.
All source `e4c4…`, RAM/swap/task/CPU/time/job/hardening, ownership and isolation
guards remain unchanged. Fifteen preparation controls and independent review
pass. Ordinary analysis remains on Linux. Actual full-product results follow.

**WSL memory reconfiguration and fresh continuation:** David increases WSL's
configured RAM from 12 to 17 GiB and requests continuation. Live Linux readback
now reports 16,576 MiB total / 9,248 MiB available. The prior C-scratch portable
v4 run has no terminal driver/workload/resource receipt; its last sample is at
156.271 seconds. Preserve it as interrupted, not passed or as a new resource
failure. The fixed unit is now absent and all 595 current source bytes still
match `e4c4…`.

External v5 changes only version labels and fresh output/C-scratch leaves; every
per-build limit remains unchanged. Fifteen preparation controls pass. The
post-resumption custody snapshot also records externally changed staging; this
task preserves that index state and qualifies the actual working-tree candidate.

**Portable v5 reached result:** after the WSL increase, the fresh C-scratch row
passes 152 Python controls, patched `spin_on` three tests / one doctest, UI 192,
wire 119, time-domain 66, exchange 63 and Core 557 tests. Format, workspace
compiler, strict Clippy, host Engine build and rustdoc also pass. Engine test
compilation then fails before execution: its remaining default 12-job row
produces rustc worker-spawn `errno 11` and LLD `Resource temporarily unavailable`.
The row is incomplete (29 successful lanes / one failed), with no exported
artifacts. Preserve all three terminal receipts under
`product-portable-default-v5/`.

The actual resource envelope reports zero OOM/kills and cgroup PID-limit events,
sampled task maximum 83 / 512 and complete owned cleanup. This sample does **not**
establish saturation of the inner 128-task limit. It supports the narrower
observed conclusion: concurrent compiler/linker workers could not be created.

**Remaining default Engine scheduler repair:** add only `nevrotick-engine` to
the existing six-job bounded-package set. Default ordinary and optimized test
builds change from 12 to six jobs; explicit KE rows already use six and remain
unchanged. UI stays at two. All test workers, selections, flags, bounds and other
commands remain unchanged. Four causal default-row RED controls retain their
KE healthy neighbors; 131 verifier and 19 profile controls pass after repair.
The earlier six-job KE compatibility run is a healthy resource neighbor, not a
pass of the newly changed default nextest rows.

The new 595-input source identity is
`369bec84fada1a1e1c18460d1a9ec6a44380cf5564bd825d6ac61c4c9e211fa3`.
Again only the verifier and included profile test change; all 351 Rust inputs,
lock, manifests, configuration and dependency graph remain unchanged. Rebind
the ordinary source-identity pins to this actual map. Earlier `9e5b…` / `e4c4…`
raw observations retain their exact original scopes; the changed default
Engine ordinary/optimized rows require fresh execution in the new full matrix.

### Rust 1.100 qualification continuation — 13 November 2026

**Retained bounded-worker UI-trial candidate:** all 595 product inputs bind
`e63103cd62483664b9a000adf6d466847e3b64342aac38f03599127a6ac9b301`.
The retained v6 executions below bind their original `369bec84…` source map;
the reviewed UI-only resource delta and unaffected-state bridge follow below.
The later [owner-requested worker restoration](#owner-requested-worker-restoration-and-publication--13-november-2026)
owns the current publication candidate and its execution limitation.
The 351 Rust inputs and lockfile remain unchanged. This continuation owns
R4-B-02 / CHECK-19, CHECK-20 and CHECK-26 within the Rust-upgrade and cooldown
tooling scope. Expected results are complete configured host/compiler/test
rows, Windows cross-build/export rows, exact source/tool/artifact custody and
successful bounded-resource cleanup. Native Windows and release qualification
retain their separate owners and holds.

Both retained `dependencies-candidate369-{default,engine-ke-association}.json`
receipts pass all 28 ordered lanes each. Independent review reconciles every
receipt-bound source byte, GNU/Windows metadata and selected trees, exact command and
resource profiles, and successful advisory/bans/licences/sources outcomes.
Fresh dependency rows also execute on the recorded candidate `e63103cd…` and pass all
28 lanes each. Their corresponding `dependencies-candidatee631-*.json` SHA-256
identities are `614ff61d8ca0af070aa136a4ea69620fa8b40e9ddfb4760d5801d0b76cc2c622`
and `88c87e0e79ae486557ce60f1e7e9d5570214cfcb1c30f1ffdfdc0b7420e647bf`.

The fixed v6 product recipe is
`~/.local/share/nevrotick/rust1100-20261113-v1/run-product-qualification-resource-v6.py`,
SHA-256 `3e23838f261ed3e634e7d7e071ef444156be1f05c9af2c7a7dd69d134e5227f2`.
It retains the reviewed 4-GiB RAM, 512-MiB swap, 512-task and 1,800-second
envelope, startup/live memory and both-filesystem disk reserves, fixed invocation
ownership, per-command limits, isolation and product hardening. The modes run
sequentially with fresh scratch. David's larger WSL allocation supplies host
headroom; it does not increase the per-job cap.

| Retained v6 row | Actual terminal result |
| --- | --- |
| Portable default | **Passed**, all 42 lanes, 152 Python controls, 1,226 ordinary tests, 868 optimized tests and 327 doctests; no required skips. The repaired default Engine rows execute 181 ordinary and 181 optimized cases. The GNU dev observe export is sealed as `a06e5a1dc0885c68d390fd60ee6e96358c43e7daf99d888ed801f823f1643c2a`. |
| Portable explicit KE | **Passed**, all 42 lanes, 152 Python controls, 1,454 ordinary tests, 1,096 optimized tests and 327 doctests; no required skips. Engine executes all 409 ordinary and 409 optimized cases, including 228 KE cases each. The GNU dev observe export is sealed as `1e7c745877b88beb9934ffc047192e83145bea8e4c85fd9704f89b9a4c1229a8`. |
| Windows default | **Incomplete**, 19 successful lanes including MSVC compiler/strict Clippy, then the UI release binary's LLVM allocation failure. No Windows artifacts exported. |
| Windows explicit KE | Unattempted after the default-row failure; no native execution selected. |

Portable-default completes in 975.77 seconds. Observed peak RAM is 4,294,967,296
bytes, swap 120,479,744 bytes and 83 tasks; minimum host available RAM is
5,365,870,592 bytes. Reclaim at the cap is recorded separately from the zero
OOM/kills/PID-limit events. Source bookends match its `369bec84…` candidate, the
unit/cgroup and all owned PIDs retire, scratch is empty and the shared lock is
available before the next row. The stable receipts remain under
`product-portable-default-v6/{resource-verification.json,verification.json,driver-verification.json}`
in the existing evidence root. Their SHA-256 identities are respectively
`c2e2d0fd46edf2f281d8383ddce40ccd560697130df6c79b62d603ade76daf74`,
`fc47bd8ad08eb925e4f9ea01381b796e775f21d752b869068dcb2fa7fd91e0c1` and
`d4dacd21daa7ac8443018e01874d2ffd32f239ec061d8791e070c987b58dceaa`.

Portable KE completes in 1,060.95 seconds, with peak RAM 4,294,967,296 bytes,
swap 189,734,912 bytes and 83 tasks; minimum host available RAM is 5,210,062,848
bytes. It also has zero OOM/kills/PID-limit events, matching `369bec84…` source
bookends and complete owned cleanup. Its same three receipts under
`product-portable-ke-v6/` have respective SHA-256 identities
`c7a27623be83cefcf0042bdd3fcd7d3bb2007f1c7b2faac5200b797bdc858091`,
`d0e3ccb815db9146571785743f3e92f0987ba662eab5b92e6e70a75ae16e13df` and
`c0876eae9c9637bb1ca18923758800229fd3dc2547c43682067a646a50c5f5fd`.
Independent review of portable default additionally reparses the exact raw
Nextest pass indices/names, doctest outcomes, all ordered command/resource rows,
exported bytes and resource hash chain; it confirms the scoped pass with zero
source drift and all 1,268 recorded PID/start identities dead. Portable KE's
independent terminal review also confirms the scoped pass: exact 42 command
rows, raw test names/counts with zero skips, byte-identical metadata/tree
outputs, exported ELF identity, 1,061 resource samples and all 1,275 recorded
PID/start identities dead. It finds no material inconsistency in either host row.

**Windows v6 first failure:** the final UI release binary reports
`rustc-LLVM ERROR: out of memory` / `Allocation failed`, followed by SIGABRT and
Cargo exit 101. This is a compiler allocation failure, not a recorded CPU/wall
timeout. The resource envelope peaks at 3,323,604,992 RAM bytes, 125,206,528 swap
bytes and 73 tasks, with zero cgroup OOM/PID-limit events. Minimum host available
RAM is 3,707,154,432 bytes. The row completes its failure/cleanup path in 733.29
seconds; Engine release/export is unreached. Source bookends still match all
595 inputs of its `369bec84…` candidate, with empty scratch, retired
unit/cgroup/PIDs and free lock.

A direct `/proc` observation retained in the execution transcript samples the
final UI rustc at virtual size 4,294,950,912 bytes and RSS 2,354,073,600 bytes
(CPU 128.14 seconds), beside the configured 4-GiB per-process address-space cap.
There is no standalone per-process sample or `/proc/limits` receipt. Together
with the admitted exact `prlimit` wrapper and absence of outer OOM, this strongly
supports address-space exhaustion; the raw LLVM allocation diagnostic is the
direct observed failure. More WSL RAM does not change that process cap.

Preserve `product-windows-default-v6/` and its resource/workload/driver receipt
SHA-256 identities, respectively
`e58146569786afdb4fdeb6d82fca988e64fafc3c98f07d1e79e4b0981504d799`,
`ed5068f14da1f9c8890be6739d46f70a3d6de74a9482ffd6502f20fd5eaa55eb` and
`3a4ebd374cb3c4bfff6f4663aa16bde1bb917b38446618256c35c1af637d69b1`.
The next bounded action is independent causal review and the smallest exact
UI-release resource-profile repair. No failed row is relabelled, no dependent
Windows retry starts before review, and the host passes retain their actual scope.

**Reviewed UI-only correction:** admit exactly the configured Windows UI release
Cargo invocation and its children to AS 8,589,934,592 bytes, CPU 300 seconds and
wall 600 seconds. Keep Engine AS 4 GiB / CPU 300 / wall 300, all other selected
commands AS 4 GiB / CPU 90 / wall 300, and every outer RAM/swap/task/reserve/
isolation/hardening bound unchanged. The failed cold release command had already
used approximately 272–280 of 300 wall seconds before unfinished allocation
work failed. The 600-second selection is finite headroom for this new trial,
not a claim that a timeout occurred or that 600 seconds is proven necessary.
Stop for review on a new failure; implement no automatic limit ladder.

The sole changed product input is `scripts/verify.py`, SHA-256
`4b3aaf37abc52b90119dca7f0cd6a2f6bde95d8befd01827225a6b0556f4b696`.
Only `command_resources` and `sandbox` ASTs change. Focused AS/wall expectations
are RED before repair; 132 verifier and 19 profile controls pass afterward,
including three actual Python-only kernel CPU/AS limit readbacks. Independent
comparison of 51 cases / 1,167 command rows finds identical Cargo argv throughout;
only 17 exact UI Windows resource occurrences and their AS sandbox token change.
All non-UI resource dictionaries and complete sandbox frames are identical.
This establishes the explicit unaffected-state bridge to both successful v6
host rows and unchanged dependency/Engine/ordinary-contract paths. Their raw
receipts stay tied to their actual original maps. New Windows rows must execute
the new profile; no host compiler repeat is needed for this unused branch.

Three ordinary-role candidate literals are independently rebound to `e63103cd…`;
byte-inverse review verifies no other policy changes. All 29 focused controls
pass, actual source-only Engine/domain admission accepts 595 inputs, and legacy
full analysis/fuzz roles remain closed. External v7 runner SHA-256
`98443b6486f82168842e797d24359ad7686b1219407d3f98046255796909beae`
and preparation receipt
`afa6d24484e1801847bda315146ea5acab7c1a1c20f4b2ed0fb90ed4162e3176`
pass independent prelaunch review. Exact inverse normalization preserves the v6
runtime/ownership/cleanup logic, changing only fixed candidate/versioned output
and scratch identities plus the profile description. Fifteen preparation controls
pass, including forged UI AS/wall/CPU rejection and Engine/bootstrap neighbors.
The first preparation run's stale v6 test-path expectation is retained as a
fixture-only failure; changing those two literals supplies no product pass.

| Fresh v7 Windows row | Actual terminal result |
| --- | --- |
| Windows default | **Passed**, all 21 ordered lanes and 152 Python controls, MSVC all-target compiler/strict Clippy and both release links. Two executables and their two PDBs are exported and sealed; no native execution. |
| Windows explicit KE | **Passed**, all 21 ordered lanes and 152 Python controls, MSVC all-target compiler/strict Clippy and both release links. Two executables and two PDBs are exported and sealed; no native execution. |

Windows-default v7 completes in 820.04 seconds with peak RAM 3,755,732,992 bytes,
swap 74,887,168 bytes and 87 tasks; minimum host available RAM is 3,837,775,872
bytes. It has zero OOM/PID-limit events and matching current-source bookends.
All 825 owned PID/start identities, unit and cgroup retire, scratch is empty,
and the lock is free before the KE row. Supplementary UI library/binary process
snapshots retain their actual identity and CPU/AS kernel limits. No sample above
4-GiB virtual size was captured between polls; none is claimed.

| Windows default release export | SHA-256 |
| --- | --- |
| `nevrotick-ui.exe` | `16cc27cb5b07c5ea65f43a4c52249a6418e1057ffcc8e0adbce616cf66635f0c` |
| `nevrotick_ui.pdb` | `008dd58da78b8d4c8829d0c5b326ecd93c6f1868698a06f2b2cb78c2b7d8719b` |
| `nevrotick-observe.exe` | `b23567b5ff5c50434ef96cbbb80c436f16bd950db408bea3876fd39f58128042` |
| `nevrotick_observe.pdb` | `d7cb581584cb8310a81ea46d2852e1cac2313d053d1931e5972437b35dd253b5` |

The stable `product-windows-default-v7/` resource/workload/driver receipt SHA-256
identities are respectively
`749bd093d57ecf3fb53798ca6cd963d8247e6f8646a11d1f0a8d2a71a3f170e1`,
`74d9b2a41f7d73fa503b73c28519744db685b32fffe053e6629b8ae1ab2594d6` and
`92cbe8bc32d35bbc6638f94cc3818769260e715bbcf656f4c9e9cff8abda98c0`.

Windows KE v7 completes in 841.30 seconds with peak RAM 3,683,254,272 bytes,
zero swap and 84 tasks; minimum host available RAM is 3,839,242,240 bytes.
Its current-source bookends, every exported byte, fixed resource dictionaries
and cleanup reconcile. All 921 owned PID/start identities retire; unit/cgroup
are absent, scratch is empty, the lock is available and OOM/PID-limit counters
remain zero. There is no remaining task-owned compiler job.

| Windows KE release export | SHA-256 |
| --- | --- |
| `nevrotick-ui.exe` | `5791add876ae15035e14e086d60ee10d7904ef7e52767837d1f057e36fa9ae26` |
| `nevrotick_ui.pdb` | `1cd7250b48d7685c78c7987d19644bfffd1404ab82e92a297fdfcf96465c2301` |
| `nevrotick-observe.exe` | `b9ddcdac232bfc7bf8a103595bd0332d0edf6826f5145ce4f4fc28a9d70a7033` |
| `nevrotick_observe.pdb` | `5702140bfae26ada52adbca00fd5a7c6ebdd05fbdde808d15eff7bf3ddc77a88` |

Its `product-windows-ke-v7/` resource/workload/driver receipt SHA-256 identities
are respectively
`f2f379d45cbb46ed7e0880c07bacf32f4817d250372819e1a7fc92fe4e7ed899`,
`6980ac38a9b27c8b1e1614e544b95944e542a69decdf3ba7ce5243fddcc0bf15` and
`ff29b908900606f8f9b03664f808c44d253a56582ff81927efd51e29b2938627`.

The supplementary `ui-release-bin-over4gib-process.json`, SHA-256
`79951ae9cdfa578875f079954b9d9264718e93b80f91f8750887ae3c6006c4a8`,
directly samples final UI rustc at 6,078,521,344 virtual bytes, 226,852,864 RSS
bytes and 157.15 CPU seconds, under actual soft/hard AS 8,589,934,592 and CPU
300 limits. PID/start, cgroup, timestamp and InvocationID bind it to the owned
run. This actual virtual use exceeds the old AS cap while remaining within the
unchanged RAM envelope. The Engine process snapshot, SHA-256
`b4fbc7ab6d1630de08d8f7e35908f5480f6b7900be5165c9ca8dda10f5e11d25`,
separately confirms its unchanged AS 4-GiB / CPU 300 limits. Neither sample
claims peak per-process RSS or a Windows-native runtime observation.

Independent review of Windows default confirms all 21 ordered commands and
152 controls, paired metadata/tree bytes, exact profiles and complete hash chain.
Both executables are PE32+ AMD64 (UI/console respectively), both PDBs are MSF7,
all four exports rehash exactly and every recorded owned PID/start is dead.
PE header readback remains static header evidence, not effective native-process
mitigation qualification. Independent KE review likewise confirms the full
ordered command/graph/export/resource chain, zero source drift and all 921 owned
PID/start identities dead. The fixed unit is absent at final handoff.

The independently accepted unaffected-state bridge for the original Engine-v4
compatibility and ordinary-contract executions remains exact: unchanged Rust,
tool/vendor/configuration and selected compiler commands; only unrelated
scheduler branches and ordinary-role identity literals differ. Their raw source
maps and results are not relabelled as executions of either newer full snapshot.
No additional standalone, metric, mutation, formal, fuzz or native campaign is
required by those reviewed scheduler/identity changes. Coverage/mutation/native
and product-release obligations remain open under their existing owners.

**Retained bounded-worker local checkpoint:** **qualified within its declared
Rust-upgrade and 14-day cooldown tooling scope**. Both dependency rows pass on `e63103cd…`, both
full portable rows pass on `369bec84…` with the independently verified unchanged-
frame bridge, and both fresh Windows release/export rows pass on `e63103cd…`.
Independent review confirms the KE row's 21 commands, 152 controls, paired graph
outputs, all four export bytes/formats, resource limits and complete cleanup.
The exact Engine-v4 and ordinary-contract component bridges remain bounded as
recorded above. No required local gate remained open for that bounded-worker
checkpoint; all earlier failures and interrupted attempts retain their outcomes.
The later worker restoration below changes command concurrency and is not covered
by this full-execution conclusion.

Checkpoint source admission verifies 595 inputs / 351 Rust files and candidate
`e63103cd62483664b9a000adf6d466847e3b64342aac38f03599127a6ac9b301`.
HEAD remains `a25696b8bf67a53ebbcf40c4c0ba43c613159ff1`, the preserved index SHA-256
is `97e22fb280501e8c8dc67055cc60baf186550d3b01b6ac546e1c030047f66907`, and
the unchanged lock SHA-256 is
`2ccabde33a800b745c42b4fe96dc4a6c300b1961ac87e149d313cae41fde5f2e`.
The final full dirty-tree/source/receipt custody snapshot is
`~/.local/share/nevrotick/rust1100-20261113-v1/final-local-qualification-e631-v1.json`.
Skill metadata/links/inventories pass for all 66 skills and `git diff --check`
passes. No staging, commit or publication was performed at that checkpoint.

**Remaining product work:** native Windows execution and effective mitigations,
fresh per-owner coverage/mutation/generation admission, production/Core-positive
receiving, package and release qualification retain their existing owners and
holds. Historical 607/E9 metrics do not transfer. Formal work remains post-V1.
Continue the existing receiver qualification/consumer work from development §7;
this local toolchain exit does not reopen a held campaign or grant release approval.

### Owner-requested worker restoration and publication — 13 November 2026

David explicitly requests restoring the previous worker limits, then committing
and pushing the upgrade. The restored 595-input product candidate is
`8a70ac66f3b5f9275750f357cbf02ec79f23c0a5dd4a2732a65f679496beb5d1`.
Only `scripts/verify.py` and its included KE-profile test change from `e63103cd…`;
the allocation helper's worker restoration is outside this product source map.
The Rust 1.100.0 selection, accepted 14-day cooldown, lockfile, v3 hardening and
all 351 product Rust files remain unchanged by this restoration.

The shared verifier's Cargo argv now match the pre-upgrade HEAD in all 51
reviewed cases / 1,167 constructed commands. Of these, 115 rows differ from the
qualified bounded-worker commands only in worker arguments; their resource
profiles and sandbox prefixes remain unchanged:

| Owner | Restored previous worker selection |
| --- | --- |
| Default workspace compiler/Clippy/rustdoc, observe build and Windows compiler/Clippy/release links | 12 build jobs. The original explicit KE workspace/Engine override remains six. |
| Portable ordinary/optimized tests | UI ordinary builds return from two to six; default Engine ordinary/optimized builds return from six to 12. Existing wire/domain/Core bounded builds stay at six; exchange/platform and other original 12-job selections remain. Explicit KE Engine builds stay at six. |
| Patched `spin_on` controls | Existing six build jobs, unchanged. |
| Windows time-domain allocation observer build | 12 build jobs, restored. |

The existing Cargo default of 12, Nextest/libtest's 12 test workers, ten outer
mutation workers and one inner build job/test thread per mutation worker are
unchanged. Worker restoration changes no isolation, hardening, resource ceiling
or test selection. The exact Windows UI release profile retains AS 8 GiB / CPU
300 seconds / wall 600 seconds; Engine retains AS 4 GiB / CPU 300 / wall 300,
and other commands retain AS 4 GiB / CPU 90 / wall 300. The existing outer
RAM/swap/task caps and memory/disk reserves remain.

**Publication evidence limit:** the full restored-concurrency Rust matrix is
**not rerun**. Current verification passes 132 verifier, 19 KE-profile and 19
allocation controls. These Python/policy and command-construction checks, plus
publication source admission, do not execute all restored Cargo rows.
The successful v6 portable results on `369bec84…`, v7 Windows results on
`e63103cd…`, earlier component bridges and every first failure retain their exact
source maps, worker selections and raw receipts above. They are historical
bounded-worker evidence, not full execution of the restored candidate. Known
resource failures are not rerun during this publication closeout.

Commit and push follow David's explicit request with that limitation recorded.
The complete staged-tree checks retain one first fixture failure: the Slint
preflight test's sandbox double rejected the new `lane`/`label`/`profile`
keywords before its intended graph rejection. Updating only that double's
keyword acceptance restores all 33 profile controls without changing the
production path or its preflight/no-compiler expectations. Publication checks
run from a byte/mode-verified complete staged worktree, with the original index
and patches preserved externally before authorized staging.
All 19 affected Python modules then pass, totaling 1,165 tests, alongside 48
repository-security controls, the 66-skill pack, environment/strict workspace
policy, pinned workflow analyzers and redacted history/working-tree secret scans.
The initial whole-Core Python invocation exceeded the closeout runner's
120-second unit-test budget without an assertion failure; a fresh full run
passes all 358 tests in 512.648 seconds under one declared 600-second unit-test
budget. Both logs remain retained. This changes no product or compiler limit.
Future dependent execution must admit the restored source and actual worker
commands under the existing R4-B-02 / CHECK-19, CHECK-20 and CHECK-26 owners.
Native Windows, metrics/generation, package/release gates and all existing
native/fuzz/storage/UI holds and post-V1 formal deferral remain unchanged.

### Hosted startup and explicit EP1 routing — 14 November 2026

H08/H09 belong to the owner's [additional contract handoff](engine-transport-pilot.md#additional-contract-and-integration-handoff--14-november-2026),
under CHECK-19/25/26/27. Current main/guidance is `02e7e907`; the dirty/staged
product is separate. Live push runs 43509873376 (Rust) and 43509875354 (Security)
retain startup_failure, attempt 1 and zero jobs/check-runs. Their startup annotations
explicitly reject upstream checkout and CodeQL action references under the actual
repository policy enabled=true/allowed_actions=local_only/sha_pinning_required=true.
No billing or Rust-error inference is needed. CodeQL's false execution conditions
do not avoid startup validation. Existing rulesets 26069359/26110199 retain the
Security gate/UI-M0 portable model checks under integration 15368. Read API admin
status is not proven Administration-write capability.

[NV-DEC-001 §6.4](../docs/nevrotick-owner-decisions.md#64-hosted-actions-trust-policy--14-november-2026)
owns the concrete pending two-repository/immutable-SHA allowlist and rollback.
Only that owner trust decision/settings transition and actual hosted execution
are held; no settings write/rerun is performed without it. Keep read-only tokens,
full pinning, rules and CodeQL deferral. Old-main runs cannot qualify new dirty
source. Raw current API/annotation observations are retained under
`/home/david_osipov/.local/share/nevrotick/contract-integration-hardening-20261114-v1/hosted-audit/`.

**Recheck on `b161229` — 26 November 2026.** Both required workflows
again stopped at startup with zero jobs. The actual Rust annotation lists
the pinned upstream checkout action. The Security annotation lists checkout
and both pinned CodeQL actions. The repository API still reports
`local_only` and requires full-length commit SHAs. The existing §6.4 owner
decision remains the prerequisite to restoring these hosted runs.
[Rust startup annotation](https://github.com/DavidOsipov/NevroTick/actions/runs/45785019484)
[Security startup annotation](https://github.com/DavidOsipov/NevroTick/actions/runs/45785021276)

**Policy transition and hosted readback — 27 November 2026.** David approved
the exact checkout and CodeQL commits in §6.4. GitHub rejected the proposed
disabled-and-selected REST request, and the original policy read back intact.
After David saved the selected-policy form, the coordinator corrected the
readback to disable both broad allowances and select the exact checkout,
CodeQL `init` and CodeQL `analyze` action paths at the approved commits.
Full-SHA pinning and both required checks remained active. GitHub refused to
retry the startup-failed runs, so two exact-head workflow dispatches were
started. The first Security dispatch still refused the repository-level
CodeQL pattern; the path-qualified readback admitted the next run, whose
Security gate passed with the four planned CodeQL jobs skipped.

The Rust dispatch reached its actual runner. Its environment test selection
failed in two cases because the isolated environment contained no passwd
entry and the fixtures cleared their `HOME`. This is a test-fixture failure
before the intended assertions. The existing targeted fixture repair keeps
the controlled home and cleared-environment cases independent. The new
candidate still needs its own hosted run.
[Security run](https://github.com/DavidOsipov/NevroTick/actions/runs/45896284360)
[Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/45896174041)

The signed test-fixture repair `c123ee52af79174d55083b994b3b774b93091327`
passed the 39 isolated environment tests, the skill checker and the pinned
secret scan before publication. Its hosted Security gate passed. The Rust
job passed the former failure, then reached two cooldown-publication test
failures under the actual product-admission step. One bounded diagnosis and
repair interval runs from 2026-11-26 21:24 UTC through 21:44 UTC, with at
most two causal candidate repairs and their focused controls. Retain each
first failure and do not infer a complete product run from earlier steps.
[Current Security](https://github.com/DavidOsipov/NevroTick/actions/runs/45897406767)
[Current Rust](https://github.com/DavidOsipov/NevroTick/actions/runs/45897407288)

The two failures came from test fixtures retaining an accepted-baseline
assumption after the selected policy moved to a resolved graph. The fixture
also omitted 13 manifests required by the resolution, so its intended
post-download control stopped before transport. The corrected tests admit the
actual current resolution, check the complete manifest set, and require the
specific pre-download lock and post-download configuration refusals. The
isolated 30-case acquisition cohort and 29-case age/graph cohort passed.
The exact historical baseline still passes its age control. Replaying that
historical policy at today's actual acquisition entry refused the current
code-owned schema pin before transport. Signed test-only commit `f760b9c`
publishes the correction. Its hosted gates require fresh results.
An additional coordinator isolation attempt initially lacked the expected
passwd entry and then lacked the fixture toolchain and sparse-file allowance.
The final isolated graph control supplied a task-owned passwd entry, the
admitted read-only toolchain and a 256-MiB file limit. Its 29 cases passed.
The earlier failed outputs remain under
`~/.local/share/nevrotick/hosted-cooldown-publication.tAB5SV6H/`.

The second and final repair in that interval is signed commit
`ec78e4408791d72b963b90f8f2113df4ebb89f95`. The real graph-admission
suite now runs after pinned compiler acquisition and selects the private
`RUSTUP_HOME`; its digest checks remain enforced. The 29 focused controls,
eight workflow controls, pinned workflow analyzers and secret scan passed
locally, with an independent source review and full staged-tree custody.
The [hosted Security run](https://github.com/DavidOsipov/NevroTick/actions/runs/45899384282)
passed, and the formerly failing graph-admission step passed in the
[hosted Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/45899384381).
That run then failed before its portable product commands because the workflow
exports `NEXTEST_BINARY`, which the verifier rejects as an unreviewed build
override even though the workflow also passes its value as `--nextest`.
The retained failed-step log SHA-256 is
`447a26adf46438a9a326f007f69e160126e67f0862e2891158fe0e138e485b1e`.
Both permitted repairs are consumed; the hosted Rust gate remains incomplete.
The separate [CodeQL workflow](https://github.com/DavidOsipov/NevroTick/actions/runs/45899384195)
passed all five configured language jobs on `ec78e44`; it is not a substitute
for the failed Rust product gate.
The signed pushes used the repository administrator bypass while required
checks were pending; subsequent hosted results are recorded separately.
On later `6e8aaac`, the [Security gate](https://github.com/DavidOsipov/NevroTick/actions/runs/45902612864)
passed and the [Rust gate](https://github.com/DavidOsipov/NevroTick/actions/runs/45902612907)
failed at the same `NEXTEST_BINARY` environment refusal before portable
product execution. Its failed-step log SHA-256 is
`879f215828f5d61447505e176b77ac50ad1f3a7cd081200af0408c3cd0fa431d`.
The intervening `74eddba` Rust run was cancelled by the newer run and supplies
no product result. The separate [CodeQL run](https://github.com/DavidOsipov/NevroTick/actions/runs/45902612989)
passed on `6e8aaac`; it does not replace the Rust gate.

**Distinct hosted test-oracle failure — 27 November 2026.** The
[Rust run for `45e2fca`](https://github.com/DavidOsipov/NevroTick/actions/runs/45954309654)
failed earlier in the isolated environment checks: 39 cases ran and
`test_descendant_cannot_outlive_a_successful_leader` raised
`FileNotFoundError` when `/proc/7/stat` disappeared between `exists()` and
`read_text()`. The real product row was not reached. This is an observed
test-oracle race, not a demonstrated failure of the process runner. The prior
`NEXTEST_BINARY` issue and its exhausted repair interval remain unchanged.

A separate, failure-specific source/control stage runs `06:52:05Z`–`07:12:05Z`
on 27 November 2026. It allows one causal test-only correction, independent
review and at most one focused failing-control and one corrected-control
invocation after isolation and resource admission. Its exit is the actual
disappearance race accepted as retirement while live, malformed and denied
observations remain failures, with the existing healthy process neighbor.
Preserve real cleanup ownership and do not signal an unrelated reused PID.
No product Cargo or Windows operation is authorized by this stage. A setup
failure, missing selection or expired allowance remains incomplete; this
distinct cause does not replenish the old hosted repair allowance or establish
that the full Rust gate passes.
The private draft at
`~/.local/share/nevrotick/hosted-proc-retirement-fix-20261127/retirement.patch`
has SHA-256 `3fc1c228b716cdda0bcc46f177a8586f60632f30241294263a9d48984b8d330c`.
Independent review found that its disappearance control reaches the extracted
helper but not the actual failing test loop; the inherited numeric-PID
fallback's ownership across PID reuse also remains unproved. The stage was
interrupted for the owner's time-sensitive GPS observation and stopped
**incomplete**: no corrected candidate was admitted, no test ran and the
shared source was not changed. These gaps remain open; the earlier hosted
failure and the separately exhausted `NEXTEST_BINARY` issue are preserved.

**Audit follow-up — 27 November 2026.** The owner brought a fresh review of
`45e2fca`. The follow-up took one test-only correction and a bounded WSL run
through the actual failing test. The observer reads the process status once
per poll. It accepts disappearance or observed termination and still fails
at the original deadline for a live child. The runner retains process-group
cleanup. The fixture has a finite lifetime and the enclosing PID namespace
provides teardown, so the observer sends no signal to a potentially reused PID.
Injected disappearance reproduced the original error and passed on the updated
test. Live, denied and malformed observations retained their failures. All 39
tests in the hosted environment-policy test module passed locally in the
isolated Linux boundary. The source digests, command and logs are under
`~/.local/share/nevrotick/audit-45e2fca-python-20261127.2xd6Tc6T/`.
`environment.log` has SHA-256
`c167c9726e898ac5952ac0eb40023a14032ea3ec59a37ccf3090359da83aa106`.
The earlier interrupted stage remains recorded. Hosted downstream product
results remain unverified on the correction.

### Bound the GNU UI test build separately from test execution

The [About cancellation checkpoint](slint-gui-handoff.md#about-cancellation-candidate--27-november-2026)
stopped in its UI test build on a rustc/LLVM allocation failure. Its one
attempt ran 8 minutes 52 seconds and ended before its original deadline; the
failed process did not establish which allocation boundary caused the error.
The current verifier builds and runs that UI row together under the ordinary
4-GiB per-process address-space limit. Raising the combined command's limit
would also raise the test-process limit.

The independently reviewed next tooling stage proposes one exact default-GNU
UI archive build at a finite 8-GiB per-process address-space limit, followed
by separately bounded discovery and replay at the existing 4-GiB limit. The
three steps share their original wall deadline and retain current CPU, source,
tool, environment, test-status and custody controls. Exact selector and full
wrapper checks must reject changed commands, lanes, profiles, flags or paths.
Reconcile complete discovered and executed qualified case identities, fresh
JUnit and mandatory current UI cases; test actual effective process limits and
healthy/refusal neighbors. The six-job build exception also reaches build
subprocesses, so aggregate headroom is a separate prerequisite.

Stage A starts at `2026-11-26T22:10:00Z` and ends at `23:10:00Z`, including
implementation, focused controls, review and cleanup. It permits one coherent
candidate and at most one causal repair within that same interval, with the
fixed test invocations and limits in the retained design. No product Cargo or
UI test run is admitted by Stage A. The reviewed design is
`~/.local/share/nevrotick/ui-test-build-resource-2711/design-v3.md`, SHA-256
`fe111ccf16180b0538797bfe83df3e1c60a669987868d8e89c6f8c94e37c37a2`.

The independent reviewer traced the existing combined UI row, the Engine
archive route and current result consumer, then corrected the prior elapsed
time and the stage's test/repair bounds. A second recheck corrected the new
synthetic-control timeout without changing existing supervisor-test limits.
The final review marked Stage A ready only. Archive compatibility, safe
extraction, actual JUnit placement, UI roster, aggregate resources, remaining
budget and a feasible product-run deadline remain prerequisites for any later
Stage B. Preserve the earlier failed receipts and do not relabel them as a
successful or unspent attempt.

Stage A stopped incomplete at 22:13 UTC before candidate edits or test
invocations. The selected Nextest archive listing extracts and invokes
discovery while its work tree is writable; neither safe prevalidation of the
complete compressed archive nor immutable replay inputs and actual remapped
JUnit placement were established with the currently admitted primitives.
The existing Engine archive mocks do not establish these UI properties. No
decoder was admitted and no product Cargo or native work ran. The sampled
resource-monitor log SHA-256 is
`e73f98ce7df65f10302e68e6f2afee8d5953382a34e9bbbf3357edf898f89813`
under `~/.local/share/nevrotick/ui-stage-a-2711/`; its clean detached
worktree was retired. Re-entry requires a reviewed, bounded approach to those
specific custody and reporting gaps, not merely a new label or timeout.

The independently reviewed re-entry approach avoids archive extraction:
the pinned Nextest `binaries-only` listing builds without executing test
binaries, then separate metadata-based discovery and replay use the existing
4-GiB limit. An owned build tree is mounted read-only for replay, with a
separate writable report store and explicit checking of the complete binary,
dynamic-library, `OUT_DIR` and loader closure. This bounds writes from the
sandbox; it assumes no concurrent same-user host writer and does not claim
that the mount prevents such a writer. If that custody cannot be established,
stop. Fresh JUnit, independent mandatory UI identities, full discovery/result
equality and effective process limits still need actual controls.

The re-entry uses the original 23:10 UTC deadline, original candidate and
repair limits, and already consumed work; it does not authorize Stage B.
The reviewed delta and concrete synthetic-fixture proposal are retained as
`~/.local/share/nevrotick/ui-test-build-resource-2711/no-archive-alternative-review-v3.md`,
SHA-256 `9faee74642080c0aca067ee9315b64e98509b2440fd130a747567e6094c7acee`.
The fixture's loader, nested build output, discovery-entry marker, five-second
subprocess bounds and report placement are unexecuted requirements. An
independent reviewer initially mistook escaped display text for literal
backslashes in the proposed arguments, then withdrew that finding after
byte-level readback; the exact arguments contain no such backslashes.

Re-entry stopped incomplete at 22:30 UTC. A read-only target and restricted
`PATH` do not by themselves prove that executable or library resolution
cannot use writable temporary or report paths, and no admitted mechanism was
established for the reviewed complete-closure claim. The disabled partial
scaffold is retained in `~/.local/share/nevrotick/ui-stage-a-2711/reentry-tree`;
its patch SHA-256 is
`6ed02cd127cdb6085fd56b9af63a9ee8c329177cc701339e05f1ac355399615b`.
It has no connected selector or test methods. No test, Cargo, compiler or
native operation ran in this re-entry. The sampled resource-monitor log
SHA-256 is `b53f067f2df23f389b8e2fdc63e20e14e35fdad144ced3bd24524e06ba544372`.
Further work needs a reviewed enforceable confinement mechanism or an
explicitly narrower evidence claim; the UI candidate remains unverified.

Independent source and contract review found that the existing §3.3 sandbox
does not establish a universal ban on execution or dynamic loading from its
writable work and temporary paths; that stronger claim was introduced by the
stopped proposal, not an existing completed gate. The reviewed narrower
re-entry keeps the original isolation, exact selection, result and resource
checks and mounts the built artifacts read-only to the sandbox, while stating
the writable-path and same-user-host-writer limits explicitly. It scopes the
no-build claim to the pinned Nextest metadata-reuse mechanism and requires
real known-path refusal controls rather than treating `PATH` masking as proof.

The independently reviewed mount and custody delta is retained as
`~/.local/share/nevrotick/ui-test-build-resource-2711/no-archive-alternative-review-v5-delta.md`,
SHA-256 `5b5ca64438224755fd3556e11f682a70e0cba621b3e42b9bac40ab20d67fc9d9`.
The follow-up v6 corrects the source-anchor explanation without changing scope.
The existing disabled partial scaffold remains the same unfinished candidate;
no repair or test invocation was consumed. Resume only within the original
23:10 UTC deadline and original remaining control limits. Stage B stays
unadmitted; no universal loader closure, hostile same-user test-code protection
or product pass follows.

The focused controls first ran 37 cases with one synthetic fixture link
failure. The one permitted causal repair added its missing library linkage;
the second focused invocation passed all 37, including the pinned synthetic
build, discovery and replay controls. Independent source review then found
that the new JUnit reader opens the sandbox-writable report before checking
its type, without nonblocking mode. A FIFO at that path could block the
verifier outside the subprocess deadline. The repair allowance was already
spent, so the broader suite did not run and Stage A stopped incomplete. The
focused pass does not establish the missing FIFO refusal or a UI product pass.
The first and repaired focused receipts are retained under
`~/.local/share/nevrotick/ui-stage-a-2711/`, with SHA-256 values
`b2488fd5fbf0490d10a675d6d83d76728d324779f33bd2ca5d60156027cba89d`
and `806e9245212c18a5eec2de88e4afdf06be77d85e81de035c385413c5ff86ee59`.
The frozen repaired patch has SHA-256
`15251fcd167c7c50db398ccc06445deb269c2f8faf8d20f9278370ba33c8f1f9`.
Further source review found that its unfiltered Cargo metadata is checked
against a host-filtered graph policy; the synthetic control replaces that
validation. A real workspace rejection is a source-supported concern, not an
executed result. The focused synthetic replay also compares identities in a
test helper rather than challenging the actual UI dispatch with equal-count or
wrong-binary substitutions; required entry-point metadata-refusal controls
were not located. The actual UI dispatch does compare full sets in source, but
that is not an executed discriminator. These findings remain to be resolved
before reuse.

The H09 source child retains both default verification rows and adds explicit
engine-ke-association dependency/portable rows with unique receipts and the same
complete freshly acquired lockfile/vendor/tool/advisory inputs. There is no new
prepare-product profile flag, dependency or all-features row. Existing verifier
selection requires twelve KE cases in ordinary and optimized Engine runs. Extend
the actual-shell workflow controls for profile routing, fail-fast and fresh
receipts; their inert execution is not an actual hosted product run. Preserve the
35-minute job/worker bounds and native/provider holds. Record integrated source
checks separately from the still-required hosted exact-candidate results.

The source checkpoint now passes all 51 repository-security Python controls and
pinned workflow analyzers. Local explicit-EP1 Engine tests, default compatibility
and GNU/MSVC static rows pass within their focused source scope. The broad local
folder secret scan remains blocked on ignored retained service receipts; current
tracked-candidate paths are not those findings. Preserve that raw failure and
check the complete materialized candidate with unchanged scanner configuration.
H08 owner approval and actual hosted exact-candidate execution remain missing;
source routing and passing inert shell controls are not their substitutes.

Complete staged-source materialization now passes the same pinned scanner and
unchanged-config directory check, with all raw failure/scope distinctions retained.
This satisfies this source candidate scan only; ignored local service receipts
remain outside it and their broad-folder findings remain unresolved. H08/H09
settings/hosted qualification remains open under the pending owner decision.

### Pure-role indirect-clock restrictions — source-only H12, 14 November 2026

**Later execution result:** the [focused hardening verification](engine-transport-pilot.md#focused-hardening-verification--14-november-2026)
records all twelve configured pure-role lanes passing under Rust 1.100.0.
Each of the six added role/method cases fails with its intended Clippy
`disallowed_methods` diagnostic; both healthy controls compile. These fixture
functions never execute clock reads. The earlier source-only/hold record below
is superseded by that scoped result, not whole-product qualification.

The [unified continuation](engine-transport-pilot.md#unified-handoff-source-only-continuation--14-november-2026)
routes selected H12 through this strict-policy owner under CHECK-19/25/26/27.
Baseline is `bad2db638bb112496d16bb1172835473440b421e`, declared Rust 1.100.0.
No compiler, test, mutation or configured check driver executes under David's
current hold. Existing future qualification commands do not override it.

**Applied, not executed:** `scripts/check-strict.py::PURE_METHOD_PATHS` and
the `time-domain`, `ntp-exchange` and `time-core` Clippy configurations now ban
exactly `std::time::Instant::elapsed` and `std::time::SystemTime::elapsed`, with
the existing pure-role reason. These methods read the ambient clock; retaining
a timestamp type or computing a difference between two supplied coordinates
does not. No product call to either method was identified in these pure crates
in this source slice.

Six separate proposed compiler lanes cover each role/method. Each receives its
timestamp as a parameter, so a forbidden `now()` constructor cannot mask an
absent elapsed restriction. Healthy explicit-pair arithmetic and the permitted
adapter remain in the same fixture; existing alias/function-reference controls
are retained. Configuration omission controls now independently remove each of
the four clock paths in each pure role, restoring healthy bytes afterward.
Nothing claims these controls have compiled or run.

H13 acceptance comparison against `bad2db63`: only the two selected bans and
six corresponding negative lanes are added; thresholds, old selections,
diagnostic requirements and admission are retained. H14 review finds no new or
widened lint suppression in this delta. Source-aware suppression automation is
deferred: this bounded path-list edit supplies no selected syntax/scope contract
for conditional or generated-code exceptions. No dependency/parser framework,
blanket API ban or graph/toolchain change is introduced. Current-source compiler
and policy results remain pending; historical receipts retain their own bytes.

### Effective mutation compiler concurrency — 14 November 2026

The [current Core trial and causal correction](s1.3-source-selection-readiness.md#seven-owner-mutation-admission--14-november-2026)
show that ten outer workers plus ten inherited jobserver tokens admit twenty
compiler jobs despite `CARGO_BUILD_JOBS=1`. This is an execution-recipe defect;
it does not establish a Rust-upgrade regression or product mathematical defect.
The GNU-only phase/Step fix selects zero additional tokens and strict 10/8/6
outer profiles, preserving all existing caps and gates. Its 302 Python controls
pass. After David's resource authorization, the actual control observes sixteen
compiler processes under eight extra tokens versus eight under zero, one per
Cargo. Its 88 compiler traces have independent raw-log/identity/interval review;
both five-case baselines and ten-variant fixture sets complete, with zero product
kill credit. Peak memory is 414,908,416 bytes in 19.758 seconds, without OOM or
PID-limit events. Subsequent product trials and causal-reader repairs retain
their exact historical scopes in the Core task; they supply no current score.

The [V5 numerical assertion stop and final V6 envelope](s1.3-source-selection-readiness.md#v5-numerical-assertion-stop-and-final-v6-envelope--14-november-2026)
preserves ten outer workers with zero extra jobserver tokens. V5 product
`a3facab1` ran all 1,243 variants and passed six scoped owner gates; phase-numeric
remains incomplete after 23 caught rows lack admitted causal evidence, including
three without a semantic assertion. Its original failure and V5's baseline,
coverage, compiler and validation results retain their historical scope.

The [V6 final qualification](s1.3-source-selection-readiness.md#v6-final-qualification--seven-selected-owners)
passes on 603-input product `7701e3b3`, private policy `5e127c28`: 720 baseline
cases (608 ordinary/112 doctests), seven line gates, 3 legal/32 negative compiler
controls, 21 validation specimens and all seven 95% mutation gates. All 1,243
variants reconcile as 819 caught, 408 compiler-unviable and 16 exact equivalents,
with zero owner timeouts and no added kills from equivalence.
The first union remains incomplete at 90 seconds; its one reviewed data-only
completion passes in 156.470110368 seconds, peak 322,715,648 bytes. Both attempts
remain charged to the original 9505.109141993/10,800-second ledger; no reset,
Rust rerun or old-receipt adoption follows. Main stays closed.

After staging, [development §7](../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent)
routes the accepted [truthful numerical CLI projection](engine-transport-pilot.md#truthful-numerical-cli-projection--contract-preparation-14-november-2026)
child. Freeze its source/checks/budget before implementation; this routing claims
no implementation or new qualification.

Outer-worker configuration is not a universal compiler-process-count ceiling.
Reconcile effective implicit/shared slots before admitting other profiles.
No compiler/tool binary, dependency graph, shipping profile or Windows setting
changes follow. Native 235-case evidence remains tied to historical `1cbddfb3`;
full Core/native/release qualification and the separate H02/H08/H09 and supplier
gates remain open.

### Engine resource continuation — 15 November 2026

The [V13 association exit](engine-transport-pilot.md#v13-association-gate-and-bounded-resource-exit--15-november-2026)
uses the current two-thread full-inventory checker and reviewed fd-relative
observer, after owner-requested RAM cleanup and explicit heavy-work restart.
Six mutation workers/zero extra tokens execute all 35 descriptors beside the
484-case baseline. Independent raw review accepts 28/28 viable kills and this
bounded six-GiB resource cohort: peak 5,724,635,136 bytes/112 tasks, zero limit
events, final tool/source/vendor custody and actual cgroup retirement confirmed.
The two-second guard stays unchanged; its observed maximum age is
1.375076063 seconds. Disposable copies are deleted and raw results retained.
No compiler, graph, shipping policy, Windows setting or security threshold
changes. Eleven GNU mutation owners and four additional critical/native owner
gaps remain. Further selections retain shared deadlines, fresh private admission
and cumulative budgets; one cohort is no whole-profile/resource guarantee.

### Shared-verifier case-identity follow-up — 18 November 2026

**Source review, planned implementation:** on `32e56be3efae69adf70dc349fbd2eb7d87fa8930`,
`scripts/verify.py::validate_test_result` rejects empty, wrong-package, skipped
and failed results and checks selected Engine/optimized sentinels. It does not
generally reject absent testcase names or duplicate qualified testcase identities,
nor require every claim-critical ordinary case. `summarize_test_counts` already
rejects missing or duplicate package lanes; retain that distinct protection.
Stronger Engine analysis readers already check their selected rosters. This
source observation establishes no omitted actual product test or invalid receipt.

At the next substantive shared-verifier edit, the existing build/tooling owner
under CHECK-6/19/25 should bind each selected mandatory case to package, test
binary/suite and case identity in the affected target/feature/profile. Keep
planned, discovered and executed identities separate. Reuse current roster and
receipt owners; no second accounting framework. Observable exit: the actual
result consumer rejects missing names, missing mandatory cases, duplicate
qualified identities and same-count substitutions; healthy selections and equal
test names from distinct legitimate binaries remain accepted. Preserve existing
package/sentinel, status, native-exit, custody and failure-propagation checks.
Apply [harness qualification](../.agents/skills/testing/references/harness-qualification.md)
and validate only the affected admitted lanes when implementation is authorized.

If precise result types help that bounded change, apply
[Python verification typing](../.agents/skills/testing/references/python-verification-typing.md)
to this result and its immediate dynamic-import/consumer seam under the admitted
checker. Complete/partial records, real module compatibility and bounded runtime
validation remain separate obligations; do not hide unchecked data behind casts
or expand to a repository-wide conversion. A non-executing plan view remains
conditional on a measured need and the existing command builder. The command
`cargo test --no-run` compiles and may execute build scripts; it is not a plan view.

The stale Clippy version comment is in a bound product input, `clippy.toml`.
Refresh it with the next substantive admitted pin/configuration maintenance,
including normal source re-admission; this documentation slice leaves those
bytes and historical receipts intact. The current product priority remains
[development §7](../docs/plans/development-plan.md#7-next-executable-task-for-a-development-agent).
No runner implementation, tool admission, product/native execution, campaign
restart or post-V1 formal work is performed by this follow-up.

#### Bind selected Nextest cases to their binaries — 26 November 2026

CHECK-6/19/25. The review of `b161229c` confirmed the scheduled gap on
`a5d877c`. The previous JUnit consumer admitted unnamed and duplicate
cases, a same-count substitution and a required Engine case reported
under the wrong binary. These were directed report controls.

The [shared verifier](../scripts/verify.py) now checks successful JUnit
identities by package, Nextest binary ID and case name. Equal names
remain valid in different binaries. The planned portable selections
cover the two retained-reply controls beside the existing Engine
processing and profile-specific KE cases, the four optimized
discriminators and the patched `spin_on` controls. For these rows a
separate Nextest JSON listing must contain the mandatory identities.
The passing JUnit identities must match that live selection. The receipt
keeps planned, discovered and executed identities and the prior count
fields. Doctest accounting remains a separate lane.

The release EP1 lane builds the same archive, lists the original
extraction and runs against its cargo and binary metadata. Archive build,
discovery and execution share the original 300-second wall deadline.
Only the original archive build receives 240 CPU seconds. Discovery
and replay keep the ordinary 90-second limit, and a fresh JUnit is
required for execution credit. The focused controls cover the same
name in different binaries, a missing mandatory discovered case, a
missing discovered case at replay and expiry during discovery.

The guarded GNU EP1 run passed 28 selected lanes on 761 inputs, including
the Engine compiler, strict Clippy, 91 doctests and 674 qualified cases in
each mode across the same nine binaries. Each listing matched its fresh
JUnit, and both modes executed the two retained-reply cases. The optimized
execution reused the listed archive without compiling and started with
163.775 seconds of the shared wall budget remaining. The final verifier
retains semantic refusals in the command row and reports a pass only
after validation. Its current parser reproduced both rosters from the
guarded raw listings and JUnit files. The isolated suites passed 206 shared-verifier
and 63 dependency-profile controls.

| Record under `~/.local/share/nevrotick/gnu-ep1-q01-audit-2611.pf9FLDhg/` | SHA-256 |
| --- | --- |
| `verification.json` | `ff151afd70585af949f5c20f0d6ea905f63b0582f04e8f6cd56a8bece9013e64` |
| `final-parser-readback.json` | `bcd50a3f844eb0339618eb497bee4b8caa41daddc064ead596a9da67aaf769eb` |
| `reply-outcome-diagnostics.json` | `de78ec252c5170916a39f053e232506dab78e357df3c5403ee01408d18305297` |

The final verifier also passed the six selected GNU default-profile
identity comparisons. Engine matched 315 cases in each mode. The
optimized domain, exchange and Core rows matched 71, 63 and 624,
respectively. The patched `spin_on` row matched all three required
cases. The 29-lane receipt at
`~/.local/share/nevrotick/q01-portable-selected-2611.NdHsuHpI/verification.json`
hashes to `6a6c7d2d2a3d1b24426456fec7a531f296f5fe205b673aee2f72772a835e2e3c`.

The same audit confirmed the missing Rust `must_use` conditions at the
direct managed result and the serial tuple result. Type-level attributes enforce
those conditions. The two wrappers that return an optional retained reply
also carry the handling requirement because an ignored `Option` can hide it.
Pinned Rust 1.100.0 diagnostics at the extracted wrapper bodies pair each
ignored call with legal handling. The new expressible locals in the retry
and tray paths use the existing domain types. Four source-extracted portable
tray controls passed. Native Windows and fresh metric qualification remain
with their existing owners.

#### Type Nextest discovery and exercise equal-count replay substitution

CHECK-6/19/25. The follow-up against `91265bd` confirmed two gaps in
the current verifier. The discovery reader now keeps decoded values
unknown until the existing shape checks admit them. The command runner
declares its text-or-case-set result. An unexpected result kind fails
the discovery row before it records case identities or emits a pass.
The discovery caller narrows the result before replay.

The archive control keeps every mandatory case and replaces one other
discovered case with a different successful JUnit case. It checks the
replay row's retained failure, absence of test credit and absence of a
pass message despite a successful subprocess exit. The identical
inventory and missing-case neighbors still distinguish success and
omission. A one-change count-only comparator passes those neighbors
and fails the new substitution control. Removing only the early
result-kind guard fails the new discovery control. The admitted Linux
Python 3.12.3 namespace passed 211 verifier and 63 dependency-profile
controls on the final source. The separate repository mypy lane covers
its selected accounting helpers and supplies no verifier typing result.

All four historical receipt digests above match. Independent readback
reconciled the recorded source and tool hashes and exact command
selections. The two original EP1 listing/JUnit pairs each contain 674
qualified passing cases in nine binaries, and the retained output
records 91 passing doctests. The current parser reproduced both pairs.
It also reproduced all six default inventories from the retained
listings. Their case records agree with the original PASS transcripts.
The historical compiler receipt and reconstructed specimens match their
source hashes and record four intended `unused_must_use` rejections
alongside successful legal handling. Its compiler identity comes from the
retained GNU rustc 1.100.0 version output. The receipt lacks a compiler
binary hash for that specific specimen invocation.

Raw default JUnit XML, the original EP1 archive and extraction, the
historical vendor snapshot and sandbox mount state, and separate logs
for the earlier 206 and 63 controls were unavailable to this readback.
The current controls and parser replay ran without a new Rust product
build or Nextest execution.

| Record under `~/.local/share/nevrotick/q01-type-and-substitution-2611.vAYiVX3G/` | SHA-256 |
| --- | --- |
| `source-map.json` | `a3c0c5219c615ca9d2ac5cbfb8897e8abf33eb7d6e814edcda9748851faf7af8` |
| `verifier.log` | `a9f03898c27dede5871d067f50ad77687a015803fe59716b58f021072aaf71c7` |
| `profiles.log` | `ac416affc13e220a8242e3c3cb8831e4afebcfa6989941cbc01fbd4b6283cb0d` |
| `ep1-profile.log` | `1ee2ed7722dcda75bef051a7403abf8bdb1e9f0a6c76c04b37f57e1fabafac40` |
| `count-only.log` | `a3fa155a4fbf1f009d1941bf32f0b8235b7426f496c9f4d7ce3f11a30a31274b` |
| `no-kind-check.log` | `de8850f6716a26dae8b5bed22e602c9befd351bec0b159975149ee20b4dea20e` |
| `current-parser-readback.json` | `9132aca9e6c62cc07ef658fc0d378ea6ab6d38735bc4360a6ab620f14bb9a5a7` |

## Linked Windows PE hardening gate — 21 November 2026

W11-W10/P6, CHECK-18/20/23. The configured Windows build now checks the
hardening declarations on the actual UI and Observe executable bytes before
accepting VERSIONINFO or exporting either image. It reuses the service
fixture's static PE reader with separate GUI and console expectations. The
bounded reader checks AMD64 PE32+, executable and relocation declarations,
CFG, ASLR, DEP, high-entropy VA, strict CET, the selected dependent-load
mask and the absence of writable executable sections. It bounds the
file-backed CFG function table using its encoded stride, and checks that
the RVA and on-disk pointer name the same CET and CodeView records.
The parsed bytes' SHA-256 controls subsequent LLVM/readback and export.
The selected PDB basename must agree with CodeView before either pair
is copied. The service and Engine artifact owners use the same reader and
keep the captured image digest through inspection and export.

Build-security, package-artifact and regression skills guided the
selection of actual image controls, the parser extraction and output
custody. Microsoft Learn MCP confirmed the [PE CFG metadata layout](https://learn.microsoft.com/windows/win32/secbp/pe-metadata),
[RVA and raw-pointer meanings](https://learn.microsoft.com/windows/win32/debug/pe-format#special-sections)
and the [static dependent-load flag scope](https://learn.microsoft.com/cpp/build/reference/dependentloadflag).
The parsed declarations and file-backed CFG extent keep their static
scope. Code-path instrumentation, effective Windows mitigations, the
per-role `0x800` import closure, package contents, signatures and
installed trust retain their existing acceptance owners.

On baseline `82ea4c68710f` with the prior verified VERSIONINFO working
changes, the actual former consumer admitted both retained release images
even with only `NX_COMPAT` cleared. The same modified bytes now fail the
static check before LLVM runs. Both original artifacts still pass with
their exact original build hashes. The reader controls also cover missing
flags, wrong subsystem, bad CFG table spans, inconsistent debug addresses,
relaxed CET, disallowed load flags, truncated images and nonregular or
oversized inputs. Final host selections passed 141 product-verifier,
93 Engine-admission, 12 VERSIONINFO and seven PE reader tests. The
Engine admission control changes the artifact after its initial
inspection. The old exporter accepted it and the repaired consumer
refuses it. A separate product control accepts the exact CodeView
basename and refuses the other allowed spelling before either copy.

Independent review checked the combined helper bindings and found the
inspection-to-copy identity gap and the PDB selection ambiguity. It
accepted the follow-up guards. Two retained Engine facade images also
passed the new static reader through the fixture's console adapter.
Their former native and compile receipts retain their original scope.
The actual NX controls are retained at
`~/.local/share/nevrotick/windows-pe-admission-20261121.daxkxk4o/`.
`red.json` has SHA-256 `6f3adbe69b990f5becb9810158cdfd2f17e5b2d7fdf5fdb9246e0951c7646557`
and `green.json` has SHA-256 `2698b2cf80e4ac7f278aeb32fc4d5148c8f2506f5fd2a87f8d30802cbf1a6274`.

The amended default `scripts/verify.py --lane windows` passed all 32
configured rows. Rust 1.100.0 and LLVM RC 22.1.8 used the admitted vendor
and MSVC libraries. The 637-input candidate's canonical map SHA-256 is
`f4445b252e22c8bc646df4864313c0e5ec631604bcf708105c47d5f770318cc8`.
Every input matched the working bytes after export. With six CPUs and an
owned `/dev/shm` scratch directory, the run finished in 392.66 seconds
within its 1,000-second budget. The scratch volume retained at least
4.13 GiB free and the run retired the temporary build tree. The
durable service-metric admission remains a separate ext4 requirement.

Both final PE files report `0xC160` DLL characteristics, `0x10500` CFG
flags, `0xA00` dependent-load flags and CET declarations `0x3`. The
file-backed CFG table contains 7,914 UI entries and 302 Observe entries.
The independent export inspection confirmed the exact two EXE/PDB pairs
by image hash, CodeView GUID, age, and basename. It checked the complete
five-file export inventory. The same directory retains the full records.

| Receipt | SHA-256 |
| --- | --- |
| `fresh-build.json` | `f0058423d481da67119f4b892f55ddb32f99de47e8d24c85572672c007752cff` |
| `fresh-build-custody.json` | `49a7c1fee2ef31f11aadaf0e5a49be890dc4ee0c80b9ebe400377c9a49347a90` |
| `inspected-exports.json` | `f6a2487b0f474756d49d68e423771a38a597ef9f205cc656ba6515485477b9e1` |

### Configured export needs EXE/PDB pair identity — 21 November 2026

Under CHECK-18/20/23, the actual `export_windows_artifacts` accepted both
genuine pairs and an Observe export using the genuine UI PDB under the exact
`nevrotick_observe.pdb` basename. Both executable hashes stayed identical.
Independent LLVM readback recorded Observe's expected CodeView GUID
`5385F3A4-5460-E43A-4C4C-44205044422E` and the substituted PDB's actual GUID
`E0A6EABA-C806-42DB-4C4C-44205044422E`. Both are age 1. The receiver checks
the symbol basename and copy identity. Pair matching also requires the PDB
signature and age. [Microsoft Learn](https://learn.microsoft.com/visualstudio/debugger/debug-interface-access/idiadatasource-loadandvalidatedatafrompdb?view=visualstudio)

The offline readback used live exporter SHA-256
`dd14e14624e0817cec3392d3801d43b3355bdccb036269e649e521b4668bf780`, the admitted
retained images, a private output tree and independent readers. The receipt
`pdb-pair-export-readback-20261121.json` under the same PE admission directory
has SHA-256 `958ede85790a95c0dcc6760294098c539ba517758185a5ef254f440dd6d35c4e`.
It preserves the initial import setup failure. The retained inputs and tool
hashes matched at both bookends, and the probes retired scratch. The earlier
real matching pairs retain their recorded scope.

#### Pair admission implementation and controls

The configured exporter loads `windows_pe.py` from its frozen source snapshot.
It captures both regular PE/PDB pairs, compares the RSDS basename, GUID and age,
then writes the inspected bytes. Both image hash checks and the source and
output digest bookends remain in place. The reader follows the bounded MSF 7
directory to the VC70 Info header. It rejects malformed extents, reserved pages
and overlapping block references. The admitted emitter uses 4 KiB pages. A PE
may be at most 64 MiB and a PDB at most 256 MiB, matching the existing file cap.
This gate checks symbol identity. Debug stream payloads remain opaque.
[LLVM MSF layout](https://llvm.org/docs/PDB/MsfFile.html) · [LLVM PDB info stream](https://llvm.org/docs/PDB/PdbStream.html)

The maintained export function accepted the genuine retained pairs and their
restored copies byte-for-byte. A same-name wrong-role PDB and a same-GUID
wrong-age PDB both failed with an empty output directory. A separately seeded
page-layout check executed 32 healthy two-page directories and 96 malformed
neighbors, covering scattered page positions, directory aliases, stream aliases
and an overlong directory map. Each case used a physical input and the real
reader. The test corpus added no tool dependency.

All 199 selected Python tests passed after restoring the existing vendor-first
admission order. An initially oversized sparse PDB fixture was refused by the
configured sandbox before the reader could run. The corrected fixture exercises
the same size guard with a lower test-only bound. The exact isolated PE/PDB test
command passed all ten cases before restarting the Windows row. The reported
first attempt and its setup failure remain in the evidence directory.

The `windows-pdb-pair-current-20261121.6Zfr92yL` evidence directory under
`~/.local/share/nevrotick/` holds the current checks. The first retained-pair
green receipt remains with the original PE evidence. A later I/O or source-drift
failure can leave partial copied output. Such an exit is incomplete.

The configured `--lane windows --profile default` replay passed all 32 rows
on 637 inputs. The canonical source-map SHA-256 is
`bdf556427cf0d885dbc0db5b15a75ebe15514b9077f82363e1050f97dfb36762` and the
unchanged lockfile SHA-256 is
`26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db`.
It used the pinned Rust 1.100.0/MSVC cross toolchain and admitted libraries.
The first stopped attempt and successful replay consumed 469.58 seconds,
including admission and final custody, within the original 1,000-second
allowance. The replay kept at least 4.13 GiB free in its owned scratch and
retired that scratch after source and output verification.

Independent `llvm-readobj` and `llvm-pdbutil` readback matched basename,
GUID, age and the four emitted file hashes against the export receipt. The
real export then accepted healthy and restored copies of the newly emitted
pairs. It refused both a wrong-role PDB and a separate age-only change at the
same Observe basename with zero destination files.

| Evidence leaf | SHA-256 |
| --- | --- |
| `custody.json` (first attempt) | `65a2d201ea11068220550848679c5ac76bffe73beff88d1dc598f6c03713b721` |
| `pdb-page-layout-controls.json` | `bfaa3c6750b4f192c2dad3c18d3738ec251a9e9096c69a09a5fe17ff0b44089a` |
| `replay/final-python.json` | `847725c06a26ddda34df2a9ed1467c87c80ebb41476cd6393236adf145274dba` |
| `replay/runner.json` | `941ebee105a151093cd1dda822d817ee37f922f7572aae01a3f4837b049ee7cf` |
| `replay/custody.json` | `dae441d8c0dcb6242d5988f626da2715b99b7bdae05e49e978a365b05c11096e` |
| `replay/independent-pair-readback.json` | `1e4b408b9b1230c977ba5b34bea0533ffb3a89d9b494bf5a4b1612c76af2bf59` |
| `replay/fresh-pair-controls.json` | `9289e2686ca534bf8ea9aaa119e3a156bc22e1da7da0134754916ddb45d5c018` |

The service fixture and Engine native reports establish byte custody. Semantic
PDB pair admission remains open for those two exporters. The shared reader
hash changes their future candidate bindings. Installed behavior and complete
MSIX delivery remain under W11-W10 and their respective native owners.

### Engine and service fixture symbol admission

The sibling exporters now require the original CodeView basename, GUID and
age for every selected pair before publishing any pair. The Engine exporter
uses private staging and retires already published owned links if a later
publication fails. It preserves a foreign replacement. The service exporter
uses one private directory publication after verifying PE declarations,
LLVM inspection, input hashes and the final index. Failed publication or
receipt custody leaves the lane incomplete.

The baseline accepted substituted symbols with the correct basename. The
Engine and service controls refuse wrong-role and age-only substitutions
before export. Healthy and restored controls export exact bytes. The service
controls also reject a drifting symbol, index drift and an existing linked
receipt. All 110 focused Python cases pass. The first actual Engine lane
refused the missing test-helper import in sealed source. Adding that exact
test fixture to the runner's helper inventory made the import reachable.

The configured Engine facade cross-build passed all 20 lanes after the fix.
The 623 product inputs and 17 helper inputs matched that checkpoint and
all four physical PE/PDB pairs passed independent LLVM CodeView, GUID, age
and hash comparison. Both attempts consumed 141.74 seconds cumulatively.
Evidence is under `~/.local/share/nevrotick/windows-sibling-pdb-20261121.XcyOx9CT/`.
The independent readback has SHA-256
`096782e577cacfea5d080c2a8b72cb601558ed5990b8b56a32a7630ac5b5b8ca`.
The later service receipt repair changed a shared Engine helper. The earlier
Engine build receipt keeps its original helper identity.

The service cross-link receiver previously required a four-command graph
while the configured graph producer and its own semantic reader required
six. It also expected receipt paths and test counts from an old source
checkpoint. The receiver now checks the exact current six-command graph and
twelve-command source checkpoint, reads and hashes the same receipt bytes,
reconciles the source, index, command, vendor and tool identities, and binds
the independently reviewed full test names. Controls reject stale or
substituted receipts, wrong commands, same-count wrong tests and skipped
cases. Direct invocation now reaches all 13 service reader/export controls.

Fresh configured graph and source checks passed on 654 inputs, candidate
`c142837a97520cfb5cc11fb51bdcd8f31aa2061588bf72ba65a47ec9e9e1da6a`.
Each profile ran exactly 70 platform and 121 fixture tests. The matched source
checkpoint also ran 28 platform doctests and the explicitly empty fixture
doctest selection. Six graph, twelve source and three cross-link commands
passed under the current tool, vendor, index and resource guards. Both fixed
AMD64 console roles cross-linked and exported. Independent LLVM matched the
exact CodeView basename, GUID, age and hashes of both PE/PDB pairs. The shared
reader refused the freshly built broker PDB under the engine PDB basename
and accepted the restored file. An independent reviewer confirmed the command
and named-roster evidence against the current test declarations.

The source graph, checkpoint and link receipts `pair-current-graph-2111a.json`,
`pair-current-development-2111a.json` and `cross-pair-current-link-2111a.json`
are under `artifacts/windows-services/recovery-20261107-v1/`. The cross-link
accepts the exact checkpoint via `--source-checkpoint`. The link receipt's
SHA-256 is `437c8b73dcf84fd3cde76c3bcfcf85646d7fe27952a60569b0e3c7c509a87213`.
The `service-cross-current-20261121.sC3OnkTu` evidence directory under
`~/.local/share/nevrotick/` retains both bounded scratch supervisors and
independent PE/PDB readback SHA-256
`1f39e02a3e8308a6b2c6f55dece3df872abeeed0c8f0f4312437f16663eba212`.
Native Engine and service qualification and each existing metric gate retain
their separate evidence.

### Preview admission source checks — 23 November 2026

The strict checker has a dedicated source-only lane for the private
`PreviewInput` declaration in the UI model. It requires the direct
Garde derive and the three current private field-rule associations, and
reports the prohibited `allow_unvalidated` option. The selected rules
return an occurrence location and a structural finding. Changes to the
reviewed declaration require a corresponding checker and control review.

The ordinary Rust workflow executes the lane and the focused Python
controls, alongside both existing strict-policy Python suites. Local controls
use actual model-source copies and the real CLI dispatch. They distinguish
healthy syntax and comment/string decoys from removed or weakened rules,
conditional derives, widened visibility, missing owners and unsupported
syntax. The workflow shell control checks exact routing and propagates an
injected lint failure. Hosted execution remains open.

On HEAD `8066540e0c2649178b096fbaa6fbb5ba47da00f9`, tree
`c34d5877c1f94b42cb20460b563085fc778631ba`, the checker overlay
passed the 62 strict and preview controls, seven workflow routing controls,
189 shared-verifier controls and the skill-pack check. The selected source
SHA-256 is `e433cba003ba7dff0c20e3259f5815ea6962182f85b999ef09739622aa63a49f`.
Independent review caught a literal scanner false positive and a workflow
selection that could succeed with a missing suite. An ordinary string ending
in `r` now passes, and CI names each suite directly.

This is the declaration portion of CR-03. CR-01, constructor call and order,
the fixture and actual Slint commit chains, and occurrence-specific closure
for advisory findings retain their separate design and acceptance work.
The selected rules do not infer effective cfg, Garde expansion, effect ordering or runtime
behavior from source spelling. The Stage A Engine receipt retains its
original source and tooling identity.

### Review selected preview contracts and commit seams

This continues the 23 November declaration check under CHECK-25. The local
baseline and live Main were `70586c24ba2ebad6d531db6be5e6fa669c72625d`,
tree `96ff3089ff1fc528278759894ec892838203bfd9`. The report inspects the
unchanged handwritten model, fixture presentation, source-draft and Slint
workflow source. It adds no Cargo dependency, generated input, toolchain
selection or proposal to change hosted trust.

CR-03 retains the declaration checks and reports token changes to the
constructor and its checked commit body. The rest of the small model module
is a separate surface check for new construction/mutation routes, changed
bounds and changed validation rules. CR-01 screens nine named interfaces
and the named receiving bodies for edits that may change error or commit
behavior. An exact adjacent CR-01 expectation can close a supported
advisory and retains its raw record, owner, consumer, evidence and recheck
condition. The control with a well-formed but false forwarding rationale
checks attachment only. Independent source review refuses that specimen
because it swaps host and label. No production expectations were added.
Use the [tool instructions](../TOOLING.md#ui-preview-source-report) for
selection, syntax and review. Import and alias resolution, expanded macros,
unselected callers and effective cfg are outside the selected syntax report.

The candidate keeps the previous declaration refusal cases and adds controls
for omitted validation, bounds moved after validation, a scoped output
field, added unchecked construction and mutation routes, early state
mutation, all named consumers, conditional impl scope, and missing rule or
backend. Valid source and ordinary comments pass. Exception controls keep
the finding attached and fail malformed, misplaced, duplicate or stale
comments. A lexical control transplants the actual Core `RowCandidate`
declaration into a copied consumer file. Its typed `NonZeroU64` skip is
accepted and the prohibited-option companion is reported. This changes
no Core source and adds no Core execution credit. Sources that use
unsupported literals fail as incomplete. The
unchanged Rust workflow runs the real command and names the focused suites.
Its seven local shell-routing controls verify nonzero status propagation.

Python 3.12.3 produced a passing source report with no findings.
`scripts/preview_contract.py` SHA-256 is
`6a6becae40202e441a578094f321b96c1e39ac322d7d5d0ad88b36d8b229d506`.
The captured report records hashes for all four sources in
`/tmp/nevrotick-preview-strict.M2mB2V9T/preview.json` with SHA-256
`d2803866e52617597241a9c316136d0f3813ed6e5289535fc59781b14824abbf`.
The local pinned Rust 1.100.0 strict run passed 47 compiler/tool controls and
12 pure API controls. The final `fixtures.json` beside that report hashes
to `8bde21f5876ba7f856641cf238805b048c9e60d42cf8db2a45c5cf32c8321692`.
An earlier 59-lane attempt correctly returned incomplete when concurrent
editing changed the checker input. Its receipt remains at
`/tmp/nevrotick-stage-b-fixtures.RfPMArw4/result.json`.
Independent review traced both UI consumer chains and challenged the report
with its own source changes. The [UI owner record](slint-gui-handoff.md#preview-admission-contract-controls--23-november-2026)
binds GNU validation, visibility, and callback checks to their exact scope.
Hosted execution and native evidence remain open.

The focused Python suites passed 70 tests. The first combined invocation
of the separate verifier suite used module loading and seven cases could
not import their sibling test helper. The configured discovery command
passed all 189 tests.

The Stage B standalone-policy comparison confirmed that CNG lacks
`let_underscore_drop`, `unused_macro_rules`, `unused_lifetimes` and
`string_slice`, and retains its stronger unsafe prohibition. The existing
OD-19 resolution accepted 21 frozen manifests and the separate AES
admission accepted its 43-file inventory. Either proposed lint-table edit
alone failed complete manifest-context admission. Updating the AES manifest
and inventory hashes in a control still failed the independent exact
manifest-shape gate. Route these changes through a fresh OD-19 resolution,
coordinated AES admission and affected GNU/MSVC checks if adopting them.
The hosted Python suites and source-report route are active. Hosting the
full compiler-fixture runner also requires its pinned bootstrap and
extension setup, which the current workflow does not supply. These
assessments made no standalone policy or hosted trust changes.

### Route strict fixture controls through the Rust workflow

The default Ubuntu product job now runs the 47 strict and 12 pure API
fixture lanes after acquiring the exact Rust and cargo-nextest binaries and
before product verification. The explicit tool paths select existing product
tool admission. The workflow fixes system PATH, removes the inherited
Rustup override and records the observed helper identities. An eight-lane
environment smoke run qualifies the actual sandbox before the fixture rows.
The normal local command retains exact bootstrap helper admission and its
full extension inventory. Neither route changes any fixture oracle or product
Clippy policy.

On the working-tree overlay of `70586c24ba2ebad6d531db6be5e6fa669c72625d`,
tree `96ff3089ff1fc528278759894ec892838203bfd9`, both invocations passed
all 59 lanes under pinned Rust 1.100.0 and nextest 0.9.150. The nextest
positive ran two tests. The empty selection refused with status 4. The
explicit runner positively observed isolation and passed the additional
eight smoke lanes. A wrong nextest executable refused before smoke or
fixtures. The first mismatch returned a traceback because the product
module loads its own exception type. The corrected entry point retains an
incomplete JSON receipt with the intended digest diagnostic. The focused
Python suites passed 72 tests, and the eight workflow controls passed,
including exact shell routing and injected nonzero propagation.
Independent H13 review compared both routes against the prior local
receipt. All 59 lane commands, expected outcomes and observed outcomes
matched in order. The additional smoke controls belong to the explicit
runner path.

Local receipts are in `/tmp/nevrotick-runner-final.HMUIr1rw/`. SHA-256 values
are `da8e6ad3e451861c1ad1767f36fdac4424d0e40a02dd3937e87ada1370936039`
for `explicit.json`,
`fb3e6c02bb3d9e4563517b02571a271854d7b357b2399a5e62eb2e39b524fbf9`
for `local.json` and
`1e44dc8d16b2ac6a8603a73956cc428a716a5884b2aa729cca165d5a99fe496c`
for `wrong-nextest.json`. The explicit command was executed on the local
Linux host with the workflow's argument and environment selection. A
GitHub-hosted run remains open under the existing trust decision.
The explicit route passed again after integrating the standalone manifest
and AES admission changes below. Its receipt is
`/tmp/nevrotick-goal-integrated.5zNkWrp6/explicit.json`, SHA-256
`4348d8e242b5979d1cff0407f721463b3b81ffca0939dd487bcc22f36b45b428`.

The admitted local workflow analyzer passed actionlint, ShellCheck and
pedantic offline zizmor on all three workflows, including two healthy
and three rejection controls. The live Actions permissions readback still
showed enabled Actions, `local_only`, and mandatory SHA pinning. The last
Main Rust and security runs for this base both ended in startup failure
with zero jobs.
The local workflow change leaves that owner decision pending.
[Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/45247944834)
[Security run](https://github.com/DavidOsipov/NevroTick/actions/runs/45247942367)

### Standalone crypto lint policy — 23 November 2026

The standalone CNG lifecycle fixture now carries the four missing workspace
rules. The standalone AES witness carries the canonical Rust, Clippy and
rustdoc tables. Both use the stronger `unsafe_code = "forbid"`. Product
admission still checks the AES nonmember graph and source inventory and now also
requires the exact lint tables. A focused control recomputes both AES source
pins after removing `unused_must_use` or weakening the unsafe rule. The real
admission function refuses both changes and accepts the healthy manifest.

The coordinated OD-19 decision on base `70586c24ba2ebad6d531db6be5e6fa669c72625d`,
tree `96ff3089ff1fc528278759894ec892838203bfd9`, reproduced the unchanged
root lock `26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db`
in a private 512 MiB/16,384-inode acquisition filesystem. Only the two
standalone lint tables changed in the 21-manifest context. The resolver
recorded zero registry additions, zero removals and no exception. The first
attempt refused the missing code-owned baseline checkpoint before Cargo.
The retry registered the exact prior pinned and admitted lock, registry and
admission identities through the existing checkpoint mechanism. It changed no
registry selection. Both standalone lockfiles also matched their previous bytes.

The independent strict configuration reports for Rust/Cargo 1.100.0 and Clippy
0.1.100 used the root Clippy discovery context, pinned inputs, read-only
vendored sources and bounded offline commands. CNG all-target Clippy passed
with `init-probe` on GNU and MSVC. AES all-target Clippy and private-item
documentation checks exposed genuine omissions in the test fixture contracts.
The repair documents actual setup errors and assertion failures at those test
owners. A fulfilled `clippy::too_many_lines` expectation on
`generate_ep2_response_fixtures` keeps its complete ordered corpus visible beside
the healthy case. Revisit the expectation if fixture ownership or corpus
layout changes. The original and repaired generator each ran once through the
existing result reader, producing the same 36 fixtures and 15,832 packet
bytes. The emitted source hashes to
`7c903e833aa2913a6e6239359a5d214c275f00208bd99d9fa45640087930b2b8`.

The final AES lane passed formatting, all-target Clippy and rustdoc on both
targets, 21 GNU unit/integration cases, and 11 GNU doctests. An earlier
qualification wrapper expected one combined doctest total, while the admitted
rustdoc emitted two successful groups of 2 and 9. The corrected wrapper
requires both groups and retains the earlier output. Initial Python attempts
on an incomplete archive omitted configuration, metadata and discovery
inputs. Configured discovery on the integrated worktree passed 22 KE,
36 Slint dependency, 189 product verifier and two cooldown tests. Actual
product source admission passed with 651 inputs, including all 43 bound AES
files. The dependency policy pin is
`429f31495d870e6f7474bca58d621ce405177fad592cc17683bcfe5ad97f5113`.

Raw results and the input inventories are retained in
`~/.local/share/nevrotick/standalone-lints-20261123.TuOt7c9V/`.

| Result | SHA-256 |
| --- | --- |
| `product/cooldown-resolution.json` | `fc66bac33cb262316ac86b0e79bc5ee9235eb36a1fb423387b495d29376f5210` |
| `cng-with-config-compile-status.json` | `0ed5f0045f87073c216cf03ec0a300abf0f61d3ac1c25d94eb2a24ba61842b12` |
| `aes-complete-compile-status.json` | `f7067788d21700c7b365d3283dcf05f3adb8d2253c68f724aa07d324f2ab4d3a` |
| `aes-complete-generator-reconciliation.json` | `bea3278a1a2030f98fcea69fd0757a241b12e664229a5380659356f79640e8c7` |

These results cover standalone policy, compiler selection and the actual AES
host checks. The CNG Clippy receipt predates the final AES test-only
documentation edits. Its dependency's production body, both manifests, lockfiles
and CNG source are identical in the integrated candidate. Earlier CNG and
Engine records retain their own source identities. Native Windows execution,
hosted status and any product release remain with their existing owners.

### Guard the preview files against inner outcome lint overrides

H14 applies to a specific gap in the CR-01/CR-03 report. An inner
attribute in a selected consumer file can weaken outcome-handling
diagnostics while leaving all selected method tokens unchanged. The
report now examines inner `allow`, `expect` and `warn` for the selected
Rust and Clippy result, future and drop diagnostics and their broad
groups. It follows attributes applied by nested `cfg_attr` without
evaluating the predicates. Each finding points to the owning attribute
span and names the matched lint. Exact item-level expectations,
including the AES generator expectation, retain their own review.

Actual fixture-source controls cover a direct inner waiver, a nested
conditional group, multiline syntax, comments, raw identifiers, and
lowering a deny to warn. Quoted lint names, commas in reason strings,
comments, an unrelated lint and an inert nested attribute remain healthy.
Independent review found the reason-string and inert-attribute
counterexamples in the first implementation. The repaired scanner uses
balanced token arguments and visits only applied conditional attributes.
This is a structural check of the four selected source files. Effective
compiler cfg, outer module attributes outside these files, and macro
expansion retain their separate review.

Python 3.12.3 passed all 73 selected strict, preview and analysis-policy
tests. The real preview command passed with no current findings. The
checker source SHA-256 is
`20461815348c7eabfd6cbbdfe0eadc26a36a6e1468271bba65c107e71fa0e861`.
The four selected source hashes are recorded in
`/tmp/nevrotick-h14.HyNxyGqq/preview.json`. The skill pack and
whitespace checks passed on the integrated overlay of `70586c24`.

### Replay the integrated dependency graphs — 24 November 2026

The affected default and explicit KE graph selections both validated frozen
metadata and all ten workspace and package trees for GNU and MSVC. Rust/Cargo
1.100.0 used the same 651-file source map,
`a8f8ab4c1404d8b59ca36999f1cedf3c5cc593c97e3013afe6136d1e3101f834`,
and the admitted read-only 585-package vendor. The fresh advisory receipt
bound 2,156 files. The normal verifier stopped after GNU for each profile.
The supplemental MSVC rows used the same sandbox, admitted tool/source/vendor
and advisory inputs, graph validators and unchanged cargo-deny commands.
Their source, vendor and tool bookends passed.

All four cargo-deny 0.20.2 invocations returned status 1. Bans, licences
and sources passed. The configured advisory gate reported unmaintained
`chrono 0.4.45` through `i-slint-core` and a security vulnerability in
`url 2.5.8` through the Slint compiler and through `webbrowser` in the
MSVC UI graph. The former has no patched version. Independent review found
both advisories in the selected UI scope and did not find calls to the
affected URL functions in either admitted direct consumer. The graph
findings remain open under the configured advisory criteria.
[RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
[RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html)

The first fixed URL version, `2.5.9`, permits the current Slint compiler
constraint and raises `form_urlencoded` from `^1.2.2` to `^1.2.3`.
The current lock contains `1.2.2`. Registry publication times are
23:03:07 UTC for `url 2.5.9` and 23:02:49 UTC for
`form_urlencoded 1.2.3` on 20 November 2026. Their earliest joint ordinary
OD-19 eligibility is 4 December at 23:03:07 UTC, or 5 December at
03:03:07 in Tbilisi. This is a manifest-based lower bound on a future
resolution, subject to review of the complete delta. An earlier
acquisition would require an exact OD-04 exception. Slint 1.19.0 still
declares `chrono ^0.4`; the maintenance gate needs removal or replacement
in the selected graph, or its own owner-approved risk disposition.
The lock, cooldown and advisory criteria remain in force.
[URL registry record](https://index.crates.io/3/u/url)
[Form encoder registry record](https://index.crates.io/fo/rm/form_urlencoded)
[Slint Core registry record](https://index.crates.io/i-/sl/i-slint-core)

For the next dependency decision, keep the two findings separate. The
default and KE Engine package scopes contain neither dependency on either
target. The affected URL API was absent from the admitted Slint compiler
and browser backend call sites reviewed. The maintained UI browser action
uses a fixed HTTPS repository link. This supports waiting for normal
cooldown eligibility for the URL update unless further reachability or
urgency evidence warrants an early OD-04 decision. The projected two-package
change still requires exact graph resolution and qualification.

Chrono is a direct, nonoptional dependency of Slint Core, even with
the public Slint crate's defaults disabled. Slint 1.19.0 keeps that
dependency and changes the Windows accessibility path to AccessKit
`0.25` and `accesskit_winit 0.34`. That path would require review of
the existing exact AccessKit patches and separate UI qualification.
The ordinary repair is a reviewed Chrono-free upstream release or
replacement in the selected Slint dependency. A temporary acceptance
of the maintenance finding would need a separate owner decision that
binds the exact Slint/Chrono graph, expiry and migration trigger. This
handoff records the choice and retains the failing gate.
[Slint 1.19 Core manifest](https://raw.githubusercontent.com/slint-ui/slint/v1.19.0/internal/core/Cargo.toml)
[Slint 1.19 Windows backend manifest](https://raw.githubusercontent.com/slint-ui/slint/v1.19.0/internal/backends/winit/Cargo.toml)

The exact root-lock compiler and Clippy follow-up remains open. The
configured product commands select the entire workspace and require
successful dependency admission first. The existing Engine-only
`ke_association` analysis entry point requires the separately admitted
620-input candidate and 7 GiB of scratch. The current 651-input
candidate and both available Linux scratch stores failed those entry
conditions. The earlier GNU and MSVC standalone CNG Clippy receipts
include the real Engine and AES path dependencies, but resolve
`ctutils 0.4.7` and `inout 0.2.5`, while the root lock resolves
`0.4.8` and `0.2.6`. The follow-up launched no compiler.
[Product instructions](../TOOLING.md#starting-implementation)
[Engine analysis gate](../scripts/verify-engine-analysis.py)

Raw receipts are in
`~/.local/share/nevrotick/integrated-graphs-20261123.NxbuUknf/`.

| Receipt | SHA-256 |
| --- | --- |
| `advisories.json` | `4ab31284672b539396aa1f2f73934652c2ae68ca1b1f139bc7dd0af2b30b70f3` |
| `default.json` | `0d61f0f2a469b476f88c04b63f6457cdd3fb3a542f5a7228eb8b8a88fab07a82` |
| `engine-ke-association.json` | `4843232a201a55761d4bbaaf544b7696b9f764326f17bf84a26f2f89c250c5a9` |
| `default-msvc-supplement.json` | `bab94a0572348dc27875505d89436b427ec564654d3c3beebc6ff4cdd9743650` |
| `engine-ke-association-msvc-supplement.json` | `baed3b9cebc3aeefff77a76f84a7148bfc80f464f435e943d932b847503e3a90` |

### Replace Chrono in the selected Slint desktop graph

The owner decision is recorded under
[OD-13](../docs/nevrotick-owner-decisions.md#slint-calendar-dependency--24-november-2026).
This replacement clears the Chrono finding in the preceding graph replay.
That replay retains its original candidate and results.

CHECK-19/20/26 and S0.5. The actual published Slint Core 1.18.1
calendar module is the sole Chrono consumer in the accepted root graph.
The calendar functions take civil Gregorian days, format or parse
DatePicker input, and read a local date. The maintained NevroTick GUI
contains no DatePicker or direct calendar call. The replacement still
preserves the widget defaults and existing civil date bounds.

The comparison used checksum-verified published archives of
`jiff 0.2.41` (upstream revision
`649fa73ffac9ed41023aa95ea0d81616b6978e3c`) and
`time 0.3.55` (upstream revision
`857d9c404c5b6f6cb64d1bfa604c695be3369e12`).
Jiff provides checked allocation-only civil parsing and formatting.
Its year limit is ±9999, and its Windows system-zone implementation
uses cached CLDR/IANA rules even where the active Windows rules
differ. The `time` candidate preserves the original year interval
with `large-dates` and uses the system's Windows local-time conversion
with an explicit error return. Its allocation-backed strftime
description parser and output writer have different costs from
Chrono's formatter. Whole-UI throughput, binary size, and Windows
local-date timing require independent measurements for any claim.
[Jiff Windows source](https://github.com/BurntSushi/jiff/blob/649fa73ffac9ed41023aa95ea0d81616b6978e3c/crates/jiff/src/tz/system/windows/mod.rs)
[time Windows source](https://github.com/time-rs/time/blob/857d9c404c5b6f6cb64d1bfa604c695be3369e12/time/src/sys/local_offset_at/windows.rs)

The RustSec Chrono finding is a maintenance notice. The known
`time` stack-exhaustion advisory was patched before 0.3.55. The selected
adapter bounds untrusted descriptions and input, uses a fallible
calendar library, rejects extra Gregorian fields that the library
might ignore, and propagates local-offset unavailability as the
existing unavailable-date sentinel. The adapter does not mutate the
environment or refresh time zones. On Unix the selected local-offset
path calls `localtime_r`. On Windows it validates OS success before
reading the output record and checks the returned offset. These are
selected implementation findings, with native local midnight, changed
timezone and DST behavior still needing native observations.
[Chrono notice](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
[time advisory](https://rustsec.org/advisories/RUSTSEC-2026-0009.html)

The selected derivative is desktop std only. It retains the default
DatePicker format and its one- or two-digit month and day plus
variable-width signed and unsigned year rules within a 1,024-byte
input cap. Other accepted input patterns must specify one Gregorian
year, month and day; arbitrary Chrono-specific directives and
alternate representations are outside this derivative's contract.
The original Slint package, original manifest, license grant and
unchanged GDB visualizer remain traceable to the archive.

The guarded OD-19 resolver reproduced the prospective desktop candidate
without an exception. It selected `time 0.3.55`, `deranged 0.5.9`,
`num-conv 0.2.2`, `num_threads 0.1.8`, `powerfmt 0.2.1`,
`time-core 0.1.9`, and `time-macros 0.2.32` in the lock. It removed
Chrono and both IANA zone packages, and substituted the local
Slint Core for the registry copy. Registry `time-core 0.1.9`
and first-party `time-core 0.0.0` retain separate identities.
The lock SHA-256 is
`044f4a7e97a97da0400299a9990c5395bfc2ec8290e0d2ba25baa175f1c61d52`.

The initial candidate failed against the real Chrono-backed module
on variable-width widget input. Its generic date parser also accepted
contradictory fields. The revised module
(`1099e71d220fa94f2ce06d52ab51feb365b8ac412088b7c91c87602d592d3552`)
passed five sandboxed GNU tests. The oracle compared 12,600 default
parse inputs, 840 calendar inputs, and 8,820 default rendering
inputs with the original module. Directed cases covered conflicting
and duplicate fields and the 1,024-byte boundary. The focused
harness substitutes `String` for Slint's `SharedString`. Its raw receipt
is `~/.local/share/nevrotick/calendar-controls-20261124.SuCaqtiG/differential_after-result.json`,
SHA-256 `1c49775f8835955e836ba78689ff241bc1a0247d8072e5a66d4522b98d899d55`.

The published archive reconstruction independently matched all 100
original file identities except the selected manifest and calendar
module. The derivative retains the original normalized manifest and
adds one patch notice. The existing GDB visualizer bytes match the
reviewed hash.

The bounded optimized GNU microbenchmark alternated the old and
new module calls in one process with the same `String` shim. Median
nanoseconds per call over seven 150,000-call batches were 132.9 → 29.0
for default padded input, 128.8 → 28.0 for unpadded input, 114.1 →
71.5 for a month header, 161.0 → 87.5 for the day summary, and 17.5 →
9.6 for month length plus weekday layout. These are isolated numbers
for the adapters and common widget patterns. GUI redraw timing, native
Windows timing and artifact size remain unmeasured. Raw output is in
`~/.local/share/nevrotick/calendar-controls-20261124.SuCaqtiG/calendar-benchmark-result.json`.

A separate three-way GNU benchmark used version-pinned Chrono, the
actual revised time adapter and a Jiff civil adapter with `std` only.
The Jiff arm does not include system-zone features. Measurements are
medians in nanoseconds per call over seven rotated 150,000-call samples.
The harness requires matching results for the timed inputs first.

| Calendar operation | Chrono 0.4.45 | time adapter | Jiff civil adapter |
| --- | ---: | ---: | ---: |
| Padded default input | 105.9 | 26.8 | 59.2 |
| Month header | 115.8 | 71.0 | 71.9 |
| Day caption | 160.2 | 88.0 | 93.6 |
| Month length and weekday | 16.8 | 9.2 | 3.3 |

The Jiff probe also verified its ±9999 bounds directly. The two
adapters are comparable on these selected common cases. They have
different parsing and local-date contracts. Raw output
`~/.local/share/nevrotick/calendar-controls-20261124.SuCaqtiG/jiff-compare-result.json`
hashes to
`e69afdcb7fc5fc53a8920e0035fd88af1cdd7e7f665582ee1888696755777a86`.

The calendar patch is integrated in
`third-party/i-slint-core` and the root patch and lock. The full
product source admission accepted 753 inputs. The source map
SHA-256 is
`18b7b0633cc67760f557610f6a867350929e044f32175fc831d521327f8c55f2`.
The active root lock contains no Chrono package. The published
Slint lock and manifests are retained as source provenance inside
the derivative. They do not govern the patched product graph.

Actual GNU and MSVC default and KE graph validation passed. The
first advisory replay also identified that Cargo-deny treated the two
unrelated `time-core` packages as duplicates. The reviewed projection
records both exact versioned identities with the existing per-version
mechanism. Active product package selectors explicitly address the
first-party `time-core@0.0.0`. Other versions and widened matches
retain rejection. Historical Core analysis receipts retain their own
package selectors and exact source bindings.

The 254 focused Python controls passed, including the exact-source
derivative refusals and duplicate-name control. Final Cargo-deny
0.20.2 on each of the four graph rows reported the existing URL
advisory alone and passed bans, licences and sources. The Chrono
advisory and the new duplicate-name refusal both cleared. The final
receipt is
`~/.local/share/nevrotick/jiff-graph-20261124.gTF6LF5c/calendar-final-cargo-deny-projections.json`,
SHA-256 `287ed64ef1b9821e98b3b81a7dee5dc93b34459cf16a5df557ad32f9d59add24`.
The same directory retains the frozen source bundle, official
resolution and fresh 2,159-file advisory metadata receipt. The
URL vulnerability gate remains open with its existing cooldown.
Root-lock product compilation and native UI qualification remain
open under their respective prerequisites.

### Reconcile the state-and-error handoff after the calendar change

The 23 November handoff reviewed `2868a53d97dd308015a0c5ff055bf815af06e439`.
This checkpoint is the working-tree candidate based on
`70586c24ba2ebad6d531db6be5e6fa669c72625d`, tree
`96ff3089ff1fc528278759894ec892838203bfd9`. Reuse the earlier source
and behavioral receipts within their original candidate scope.
The calendar derivative changes the UI dependency graph. It leaves the
selected Engine classifier, preview constructors, notification wrappers,
retry boundary, ledger and regression owner source unchanged from the
respective preceding handoff checks.

The calendar candidate passed the explicit runner's 47 strict fixtures,
12 pure API fixtures and eight environment smoke lanes under
Rust 1.100.0. The preview CLI returned no findings and all eight shell
routing tests passed. These replay the existing local CI controls on the
changed verifier. They do not establish hosted execution. The live
GitHub settings still report Actions enabled, `local_only`, and
required SHA pinning.
The receipts are in `/tmp/nevrotick-handoff-post-calendar.79iIYF9k/`.
The explicit runner receipt SHA-256 is
`377c89c44cb82714b6cfc498f65f987c340c3f8f09dffc25df3cc4f1e9c6f31c`.
The preview report SHA-256 is
`d2803866e52617597241a9c316136d0f3813ed6e5289535fc59781b14824abbf`.

| Handoff item | Disposition and owner |
| --- | --- |
| H01–H06 and AUDIT-BINDING-01 | Retain the implemented source protections and the scoped reader closure under their [Engine record](engine-transport-pilot.md#focused-hardening-verification--14-november-2026). Preserve their current consumers. |
| H07, H15, H16 | Keep the ledger, retry and regression triggers with the [Engine and Core owners](engine-transport-pilot.md#recheck-the-conditional-recovery-and-regression-triggers). The calendar change reaches none of those seams. |
| H08–H09 | Hosted approval and exact-candidate execution remain open. Existing default and KE selection and the new strict runner routing are locally exercised. The [owner decision](../docs/nevrotick-owner-decisions.md#64-hosted-actions-trust-policy--14-november-2026) retains its scope. |
| H10–H11 | H10 stays at the next notification-boundary edit. The [GUI record](slint-gui-handoff.md#private-apartment-trait-controls--h11-23-november-2026) has separate actual MSVC Send and Sync controls on its recorded candidate. Native notification cleanup retains its own exit. |
| H12 | Retain the existing three-role elapsed-clock restrictions and their scoped compiler controls. |
| H13–H14 | Independent acceptance comparison remains part of every affected admission edit. The [selected H14 structural check](#guard-the-preview-files-against-inner-outcome-lint-overrides) is verified. Wider suppression scope and semantic rationale remain with their reviewers. |

| Rule | Implemented coverage and remaining owner |
| --- | --- |
| CR-01 and CR-03 | The [preview pilot](#review-selected-preview-contracts-and-commit-seams) covers the named declaration, constructor, commit and nine receiving seams. The source gate and focused Rust receipts have separate scopes. The occurrence-specific exception is a structural attachment, with meaning reviewed at the actual caller. |
| CR-02 and CR-04 | Retain the Engine and numerical owners' existing typed inputs and checked outputs. The calendar change had its own conflicting-field and boundary controls. No resolved detector was selected for those rule families. |
| CR-05 | The [session classifier](engine-transport-pilot.md#require-an-explicit-session-coherence-decision--23-november-2026) has two actual-source exhaustiveness controls and legal neighbors. H11 carries the separate capability controls. Additional equality, trait and variant decisions remain with the changed owner. |
| CR-06 | GUI and static-policy owners retain H10's wrapper diagnostic obligation. A named-result detector needs its residual handling case after that compiler mechanism. |
| CR-07 and CR-08 | The preview pilot has a selected early-write control. Wider failure custody and current-effect binding remain with the actual UI, Engine, service and Windows owners. No interprocedural backend was selected for those guarantees. |

The standalone CNG and AES policies and the bounded preview pilot have
local verification. The full root-lock compiler and Clippy rows still
require dependency admission. The calendar replacement clears the
Chrono finding, and the separate URL advisory remains the configured
product refusal. There is no selected typed or interprocedural backend
with qualified current extraction. Existing native and post-V1 holds
retain their scope.

### Clear the URL advisory under the approved cooldown exception

David's exact OD-04 decision authorizes the two registry replacements
required by RUSTSEC-2026-0592. The ordinary precise-resolution control
refused `url 2.5.9` at three days old under the 14-day policy. The
approved precise Cargo 1.100.0 child then replaced only
`url 2.5.8 → 2.5.9` and `form_urlencoded 1.2.2 → 1.2.3`.
Independent review compared all 603 lock records and their edges,
the package archives and published checksums, and the accepted
manifest context. Both replacement archives identify upstream release
commit `ad1c66cbff6e318393d872641e30589ff9687b9c`. Both packages
retain their existing license choices and selected feature roles.
[Owner exception](../docs/nevrotick-owner-decisions.md#url-dependency-cooldown-exception--24-november-2026)
[Upstream release](https://github.com/servo/rust-url/releases/tag/v2.5.9)

The lock SHA-256 is
`d0cbe60cb93954940854e14cbf0b27f6d4edececcb06b79dd09377fbd5378515`.
The ordinary cooldown and deny settings retain their existing values.
The exact exception is retained as resolution provenance. Frozen
verification selected the exact admitted vendor and a fresh 2,159-file
advisory/index snapshot. Both configured dependency runs passed
all 30 lanes each, covering GNU/MSVC metadata, package trees, and
cargo-deny. All four advisory, bans, licences and sources results
passed. This clears the URL advisory and product dependency gate
recorded in the preceding handoff. Product execution and hosted
qualification retain their own evidence.

Both dependency receipts match all 753 admitted working-tree inputs.
Their canonical source map hashes to
`41d83f55a856314eb37ad9399b36046fd64a3bc32388481f9e83e28b906dc4dc`.
The 282 affected Python controls passed. The historical age tests
now use the separately pinned original registry inventory. The
current admission control verifies the live exception-backed graph
and its exact predecessor. This preserves the original refusal
controls after the calendar and URL graph changes. The graph-admission
suite passed again with 29 tests after adding exact exception-delta
and publication-age controls. Removing either tested guard in memory
made its intended control fail.

**Next ordinary resolution checkpoint — 27 November 2026.** The live-root
control reproduced a missing-checkpoint refusal at the lookup that the
guarded product resolver uses before Cargo. The registered
checkpoint binds the existing lock, the accepted registry digest and the
original `OD-04-URL-20261124` history. The old exception stays historical
under the ordinary 14-day deny policy. The current manifest and lock remain
the accepted inputs. The new live-root control detected the missing entry
and the final isolated selection passed all six root and child controls.
The first receipt and final log are retained under
`~/.local/share/nevrotick/url-cooldown-checkpoint.vaalLW2G/receipt.json`
(`9559836ca50ca2a3b4ece8d52946445314e2f9662d3657cff7bc60a5521508bb`) and
`~/.local/share/nevrotick/url-baseline-control-final.9aZoHa1p/tests.log`
(`2d7fc66d71ec581a11a7af125ead50be91d5dea88157e2e08c658a2439266176`).

Raw receipts are in
`~/.local/share/nevrotick/url-20261124.FRJBoTOA/`.

| Receipt | SHA-256 |
| --- | --- |
| `resolution/cooldown-resolution.json` | `ff31c57183702b4b8ebca4ca14f6354de65b1b7d98c0820030ea0c2bcb3707bb` |
| `advisories.json` | `801de52514db60f319419628ad6646f794f1bf9cec2c469479c98b42a791f8b7` |
| `default.json` | `9ef6d7351ed84d6b4b164969418151c9f435cb44ee67dcb3be98124df8c0ba72` |
| `engine-ke-association.json` | `363d67db90252bd553a5c6456cc634b60585cbb2c16f86c4c9c3b24e3c6c0ac0` |

The default portable follow-up used the same admitted source map.
Its first attempt stopped during the `rustversion` build-script link
after the linker reported unavailable resources. A retry limited host
CPU affinity to four CPUs with the same verifier and command limits.
Workspace compilation, Clippy, the Engine build and rustdoc passed.
The UI ran and passed 202 tests, including the generated Slint
callback and fixed repository URL controls. Wire, time-domain and
exchange package tests also passed. The later first-party
`time-core@0.0.0` test build ran out of tmpfs space before completing.
The full portable row remains incomplete with a separate storage
limit. This does not change the passing dependency gate.

The initial and retry receipts are `default-portable.json` and
`default-portable-affinity.json` in the same directory. Their
SHA-256 values are
`3bf9961034c18a8d7957cb1e9f235f53b5836e9d69dd9050db5da0e39172905b`
and `d103b650f9d71954436d8b031aead5f4c003d19bb46ae143f4b753342531b9e2`.

The next default run used fresh owned scratch on the Windows data volume
and retained the four-CPU affinity. All 45 configured GNU portable lanes
passed with Rust and Cargo 1.100.0, Clippy 0.1.100 and nextest 0.9.150.
The verifier accounted for 1,531 ordinary tests, 1,069 optimized tests and
384 doctests. UI ran 202 tests and Engine ran 311 in each selected test
profile. The previously stopped first-party `time-core@0.0.0` completed
624 tests in each selected profile and 112 doctests. The receipt retains
the same 753 source hashes as the passing dependency rows.
`default-portable-drvfs.json` hashes to
`1969ba999688581353c12981efc4344e18151756103e1d775251b8e9412d1eab`.

The default MSVC cross-build passed all 35 configured lanes, including
all-target compiler and Clippy checks, generated version-resource checks,
release linking, and static import readback for the UI and Observe.
It admitted the pinned MSVC toolchain, the 529-file CRT and SDK library
inventory, and 767 source inputs. The 753 shared inputs match the
portable and dependency receipts. The resource generation hashes to
`4c91da3ab7d67d9f7ad45a1e67c89530f299a68705d3e917d6c07311c607d740`.
The UI and Observe image hashes are
`5690460e4b6d6dc6985f39dc6b20709939fefae1f1ea2695dc26279791985fb6`
and `a60b8f9a575266c23cfbc7e533dd262162c79af211cb9f2f838c177c5cf7ac8f`.
The MSIX source inspection ran and returned `assembly-inputs-incomplete`.
The lane executed no Windows image. The `default-windows-drvfs.json`
receipt hashes to
`ea7bf0ade745c490fd589176a491b4b5fe62b84b051eae3349ef679bea11b5e1`.

The configured GNU KE run passed 42 lanes before the optimized Engine
unit-test build exited 101. The kernel journal recorded a hard CPU
watchdog during ThinLTO. A scoped retry retained the 90-second process
CPU limit, selected the same release command, and moved its scratch
to tmpfs with two physical CPUs. That attempt reproduced the compiler
SIGKILL and a second watchdog entry. Both stopped before optimized
Engine tests ran.

A separate scoped replay used the
[reviewed Engine recovery allowance](engine-transport-pilot.md#original-receive-brackets-and-final-cutoff--w11-w01)
of 240 CPU seconds for the exact optimized Engine command. It kept six
build jobs, ordinary release settings, the 300-second wall deadline
and the remaining sandbox limits. Independent review read the live
Rustc process arguments and limits. The two remaining Linux
`windows-platform-native` lanes used the original 90-second limit.
The replay passed all three test lanes, including 660 optimized Engine
cases, 69 adapter tests and four doctests. The Engine case names match
the ordinary Engine run exactly. Independent comparison matched the
753 input hashes, tools, effective configuration and selected argv.

Together the two passing selections cover all 45 GNU KE obligations,
with 1,880 ordinary tests, 1,418 optimized tests and 385 doctests.
The standard 90-second GNU KE verifier remains incomplete on this host.
The exact Engine behavior under the separate resource allowance belongs
to the scoped receipt below. Shared verifier limits retain their
existing owner.

| Retained GNU KE receipt | SHA-256 |
| --- | --- |
| `ke-portable-drvfs.json` | `25245bbf3c88dec5e1cfebaafcffb1fc1597249620c5466ecf58804f39963fed` |
| `ke-portable-tail.json` | `e6a84c8cf1b7f9e10e81d089905df38399ed900b7dfb2076e34ab961991a051a` |
| `ke-portable-tail-engine240.json` | `aecdbf777237fa97c608956b78449b0b3a948c5e42718035fa5c26543285b8c1` |
| `ke-portable-cpu-watchdog.log` | `cd5fafac3061ecce95c13f2605af68fe5b61a3bc657e559d3cf7f40c274eeaa9` |

The explicit KE MSVC cross-build also passed all 35 lanes. It reused
exactly the default MSVC source, tool, CRT/SDK and metadata generation
identities with the KE graph selection. The linked UI and Observe image
hashes are
`1cd8584951260df7045f2c1931817c0a23df5b1c15960caa3ede5127f28c5925`
and `e504214ea45e322392bac4f545df7de9b0bfade73c688a2805903e7001bd9995`.
The MSIX inspection retains `assembly-inputs-incomplete`. The
`ke-windows-drvfs.json` receipt hashes to
`e53c4c091909f49bdbacb18d221a3a0de2e6a57c4eaf1c49bf0274eef84856b7`.

### Bind preview exceptions to their reviewed seams

CHECK-25, CR-01 and CR-03. Independent readback found that a structurally
valid exception could name invented owner and consumer symbols. The
selected source-draft baseline receiver also had no report coverage.
Under the same HEAD and tree as the URL checkpoint, the preview report
now binds rule, context, occurrence, owner and related selected tokens.
Its exception requires the exact owner and a named related symbol from the
finding. The two model method bodies have their own first-line exception
slots. An interface exception attaches immediately before its own selected
declaration. The report retains both raw findings when a change reaches both
slots. Declaration, Garde, inner outcome lint and whole-model surface
findings still need a code fix or a reviewed baseline update as applicable.

The tenth seam, `SourceDrafts::from_baseline`, checks capacity before
reserving storage and derives each candidate through `DraftSource::parse`.
It rejects duplicate identities before retaining each entry. The Slint
startup path reaches it through `SourceDrafts::fixture`.
`RecoveryPreview::parse` forwards its refusal as `RecoveryError::Source`.
The independent reviewer traced both real callers. The source report selects
the common baseline constructor and the other nine existing seams. It names
the two callers for review of guarantees beyond that selected token chain.

Under Python 3.12.3, the old checker failed six new expectations on
actual-owner copies. The repaired checker passed all 18 preview controls.
The controls remove the actual baseline capacity guard, change the two
model bodies, try invented or unrelated owner and consumer identities,
and distinguish the two legal attachment slots. Stale, misplaced, duplicate
and broad exceptions are refused. A structurally valid rationale for
swapping host and label still passes attachment. The independent caller
review rejects that rationale. No production exception is present.
The first scratch run's two setup errors are retained separately.

The integrated Rust workflow suite command passed 76 Python tests, its
shell-routing tests passed all eight cases, and the source-only CLI
returned no findings. Skill-pack admission and all 25 checker controls
passed. Source report syntax, imports, effective cfg and unselected call
coverage retain their documented limits. The independent reviewer confirmed
that all 753 admitted input bytes still match both prior dependency receipts.
The selected Rust behavior, compiler and graph receipts retain their
individual source scopes.

| Input or receipt | SHA-256 |
| --- | --- |
| `scripts/preview_contract.py` | `a5f0ae567b2bf44d237d0e93c4863ee2ef2079a2a3841a2f9e0cfebdefa98774` |
| `scripts/tests/test_preview_contract.py` | `8546af66715cd44110d7b2e3bd9f570e1747d737611cf93b2e2dfe247da50a7d` |
| `preview-exact-baseline-red.log` | `badcb2214e147babb95e1fbe88aa5d3f18fd0e7ea9cf00d488225996b6e54ee0` |
| `preview-exact-integrated-tests.log` | `597341d1fdc7f16d43a5f9e77e5aa832813747591d93d8df2a996d55e8461b2f` |
| `preview-exact-integrated-report.json` | `d2803866e52617597241a9c316136d0f3813ed6e5289535fc59781b14824abbf` |
| `preview-exact-workflow-tests.log` | `cb9eff82ad433c153d837cbafbfb8dcdc1b4486e0e38347daa1cf39f5f6ba678` |

Receipts are in `~/.local/share/nevrotick/url-20261124.FRJBoTOA/`.
The exact tracked and untracked working-tree input inventory is
`handoff-final-worktree.sha256` in that directory. The handoff retains
H10 at the next native notification-boundary edit and the separate
GUI, hosted, native, metrics and post-V1 gates at their named owners.

### Repair the audit finding on inner lint groups

The audit of `4f3a1baeddcddb4b24fa59407852606f52ef0164` found that the
H14 source report missed inner overrides of `clippy::suspicious` and
`let_underscore`. Rust and Clippy 1.100.0 confirmed those groups can
suppress the selected future and drop diagnostics. The compiler probes
also found that `clippy::default` is the group behind `clippy::all`.
The deprecated bare spellings `clippy_all`, `clippy_suspicious` and
`clippy_restriction` still take effect when the renamed-lint diagnostic
is waived. The report now recognizes all six spellings.

The fixture adds attributes to a copy of the real `presentation.rs`
without changing a method. The new direct and nested `cfg_attr` cases
require a nonzero result and the exact
`preview-inner-outcome-suppression` finding. Restoring only the
published scanner roster reproduced nine failed expectations. The
repaired source passed all 76 focused Python tests and eight workflow
routing controls, and the repository preview report returned zero
findings. Healthy unrelated suppressions still pass. Raw logs are in
`~/.local/share/nevrotick/url-20261124.FRJBoTOA/audit-followup/`.
The scanner SHA-256 is
`279ba6599c395acacb3c4a709c1fad16e41adfd06f248909e1310ee215c35e96`.

The startup annotations on the audited commit and its parent establish
that `local_only` refused the same pinned external actions before any
job ran. The [owner decision](../docs/nevrotick-owner-decisions.md#64-hosted-actions-trust-policy--14-november-2026)
records the exact proposed allowlist and pending authorization. GitHub
CodeQL default setup reported its separate Rust success. The current
dependency graph checkpoint is needed before the next dependency
resolution under OD-19.

### Run calendar controls with the UI integration tests

The two Slint calendar controls previously lived in the excluded dependency
crate. The workspace UI now owns them in
[`slint_calendar.rs`](../crates/nevrotick-ui/tests/slint_calendar.rs),
reachable through the existing `nevrotick-ui` Nextest `--lib --tests`
selection without a new workflow or Cargo dependency. They call the real
patched adapter through Slint 1.18.1's generated-code exports. The cases cover
month lengths, leap centuries, weekdays, year limits, default formats, and
refusal of invalid and conflicting fields. The third test pairs
otherwise valid 1,024-byte input and format cases with 1,025-byte refusals.

The adapter now spells the split iterator and format description types
explicitly. The Slint inventory, the calendar file pin and the canonical
policy pin were refreshed. Independent comparison found only the two
expected hash changes in the policy JSON. The three dependency admission
suites passed all 92 controls after the canonical policy pin was updated.

The scoped GNU replay passed all 20 selected lanes under Rust 1.100.0,
including format, frozen graph admission and targeted Clippy with warnings
denied. The ordinary UI Nextest command ran all 205 tests. Independent
readback matched the 202 prior cases plus the three calendar cases and all
754 frozen inputs. The replay used default GNU features. Native date
behavior retains its separate Windows execution requirement.
The receipt is
`~/.local/share/nevrotick/calendar-audit-followup.8mg5JKHD/result.json`
with SHA-256
`84fe032236c21e3edbd0d4bede475aa71b54e9857e9f0a25a4836040aab0fa2a`.

The dependency-updates and preflight skills guided a fresh frozen replay
from `a17d499412c0b4d6ec61b96e47bbcff1bac5d507` with the existing worktree
overlays. The selected preview, strict-policy and graph suites passed 155
Python controls. Both configured `--lane dependencies` profiles, `default`
and `engine-ke-association`, passed all 30 lanes each. GNU and MSVC both
passed Cargo metadata and feature-tree admission, followed by cargo-deny
advisory, bans, licence and source checks. The verifier rechecked the
admitted advisory snapshot and its age. It used the existing lock and
vendor without fetching. Both receipts match the current 754 product and
checker inputs. The canonical source map SHA-256 is
`cbd1386df292416b40b43dacb36fa19df6347f881d440ab3704ea115b87ad7e2`.
Scratch was removed after both runs exited zero.

| Receipt under `~/.local/share/nevrotick/calendar-current-graphs-20261124.hAoE6BwZ/` | SHA-256 |
| --- | --- |
| `default.json` | `54d812a0baad0c4a6bc7cec843cb0eda58302e33b9d844879ee1c61fef643cf2` |
| `engine-ke-association.json` | `a9d2b83bc6c8065a26fc2242f3c417ea4ec65012edb212347c27de0367a1bbe8` |

Independent readback located the separate default MSVC build for the
committed `a17d499` calendar candidate. It passed 35 lanes including
compiler and Clippy checks, both release links and PE readback. The
`cross-build.json` under `%LOCALAPPDATA%/NevroTick/msix-default-a17d499/`
hashes to `60a573d0cef8e99378611af70dd1be85f394b1fe3c914130c8bc5226cda6a666`.
The Windows build was reused for that candidate. Native local-date
behavior and installed-package qualification remain open.

### Close alternate outcome lint spellings

Audit `R-A17-01` reproduced 16 missed findings against the
`a17d499` scanner by adding inner lint attributes to copies of
`presentation.rs`. The checker now derives the bare spellings from its
protected Clippy names and recognizes `clippy::let_underscore_drop` as
the moved Rust lint. Findings retain the spelling used in the source.

Metadata-only Clippy 1.100.0 probes produced each of the eight expected
denials, then confirmed that the direct and nested overrides each change
the intended level when the renamed-lint and unknown-lint diagnostics
are allowed. All 16 scanner regressions now return 1 with the exact
`preview-inner-outcome-suppression` finding. The unrelated lint, other
tool namespace, quoted reason, documentation and comment controls pass.

The 77 selected Python tests and eight workflow routing controls passed.
The preview CLI returned zero findings on the repository sources. Evidence
is in `~/.local/share/nevrotick/a17-lint-alias-followup/`. The scanner
SHA-256 is `7ca2e6e95b0e08c5f68b795fca2542047565ae105564ce54d8239f46ad61b120`.

### Correct Sunday-based weekday formatting in Slint

Audit `SEC-CAL-01` reproduced Sunday `"1"` instead of `"0"` through
the real Slint export in the default GNU UI Nextest lane. The `a17d499`
snapshot with only the new tests ran 207 cases with exactly the new
`%w` test failing. Its `%u` and literal `%%w` controls passed.

The adapter now sets zero indexing on the parsed Sunday weekday
component before formatting. The two UI tests check all seven weekday
values, ISO numbering, literal `%%w`, and a mixed date and weekday format.
The first fixed build stopped during an unrelated UI binary link with
`Resource temporarily unavailable`. The four-CPU-affinity retry passed
all 20 selected default GNU lanes on Rust 1.100.0, including all 207 UI
tests and targeted Clippy. The two calendar files in the integrated checkout
match the tested bytes. The combined source-policy admission covered 754
inputs and the three dependency admission suites passed 92 tests.

Receipts are in `~/.local/share/nevrotick/calendar-weekday-audit.ECSEzGvc/`.
The failing `red.json` hashes to
`d4dd22df7014be69ca5589db9472c057a2ee7d3f630e332636e80b441517f880`.
The passing `green-affinity.json` hashes to
`409a9f35e83522ce5f8825d045a20f6df325bc2c0b2e4bb69ab353961ad5b19b`.
That receipt binds the isolated audit snapshot. The separately admitted
integrated policy includes existing rustls-platform-verifier edits and
uses canonical SHA-256
`47204cbff0a0790b36ae69c12d1c573c4f8f768df454290fc2ac5b1ccf168ed3`.

### Pin-project-lite yank remediation — 2 December 2026

OD-04/OD-19, R4-B-02 and CHECK-19/20/26. Exact main `d2a86afc` failed
[configured Rust run 46929916861](https://github.com/DavidOsipov/NevroTick/actions/runs/46929916861)
at default dependency admission: Cargo Deny reported yanked `pin-project-lite
0.2.17` through Tokio 1.54.1. Bans/licences/sources passed; later default/KE
product lanes were skipped. This is a new graph-admission failure, not the
historical compiler abort. Raw 263,892-byte job log SHA-256 is
`2ea20bb5239b7af2021fa1d9d694d068b9e1a461672d72500825a10591647506`,
retained under `main-rust-failure-20261202j.tQYG9Y/`.

A bounded 146-second primary registry/upstream review found all currently
compatible older versions yanked; remaining nonyanked 0.2.5/0.2.6 cannot satisfy
the actual graph's requirements. Version 0.2.19 is compatible with all twelve
locked reverse requirements, has no normal/build dependencies or features,
MSRV 1.37 and Apache-2.0 OR MIT. It was published today, so ordinary eligibility
starts 16 December 16:29:14 UTC. Source/metadata review establishes no Windows
runtime result or NevroTick exposure. Research is retained in
`pin-project-lite-admission-20261202j.json`.

David approved the exact one-crate exception in the
[canonical decision](../docs/nevrotick-owner-decisions.md#pin-project-lite-dependency-cooldown-exception--2-december-2026).
The approved 610-package proposal changes only the old/new registry identity,
with no edge/manifest/feature change. The root lock, accepted dependency policy,
vendor bytes and ordinary 14-day/deny configuration remain unchanged. The new
`policy/dependency-age-pin-project-lite-exception.json` must be admitted by its
exact code-owned hash; it grants no arbitrary caller-supplied approval.

**Next bounded stage:** reuse the existing guarded metadata-only resolver with
`precise pin-project-lite@0.2.17 → 0.2.19`, the exact accepted baseline, proposal
and exception. First establish an admitted remote resolution venue; local WSL
Cargo is prohibited and the prepared Windows guest has no admitted Cargo.
No package code or vendor/build execution precedes successful guarded whole-lock
reproduction and independent graph review. No age/yank policy is weakened.
Planning/feasibility is limited to four minutes, exception source to eight,
resolution workflow source to eight, fresh combined review to four and one
15-minute metadata-only hosted attempt plus five-minute raw readback. Each
source worker has disjoint owned output; root alone owns graph/lock integration.
Missing venue, unexpected transitive/edge changes or exhausted work stops this
stage incomplete. Normal dependency/compiler/Clippy/behavioral rows follow only
on the admitted candidate; Windows-native/package/release gates remain open.

**Resolution-source checkpoint.** The exception author used 223.598 of 480
seconds, adding only the exact approved receipt hash and four focused controls;
AST comparison preserved all former guard logic and tests. Workflow source froze
at 17:35:45.432 UTC after 484.432 seconds against an eight-minute allocation:
the 4.432-second overrun is retained, and authoring stopped. Embedded Python AST
and delimiter literals parsed as inert data only. This is no runtime pass or
budget reset. The current combined review remains separately bounded to four
minutes; the metadata job stays unadmitted until its source prerequisites pass.
The root Cargo.lock and accepted graph policy still retain the original baseline.

Fresh combined review completed in **128/240 seconds**, tracing the exact
exception/child environment, full graph reproduction and post-cleanup output
binding. No blocking source finding was established; readiness is limited to
configured source controls. The authoring overrun remains recorded and grants
no further source budget. Four new controls and the metadata workflow remain
unexecuted. The accepted root lock and dependency graph policy are unchanged.
The frozen five-file identity map is retained as
`pin-project-lite-proposal-20261202j/combined-source-candidate.json`.

The first combined preview `bf5c6998` failed configured security run
`46934479762` solely at pedantic zizmor's `anonymous-definition` rule: the
resolution job lacked a display name. Its test/metadata steps passed; the
required security gate remains failed for that exact candidate. A descriptive
job name is the only operational-file correction. No parser, shell, age/yank
rule or resolver behavior changes. The individual source overrun remains
recorded; this label-only correction uses the remaining combined sixteen-minute
source allowance. The original source observation stop remains 17:55:28 UTC.


**Configured source gate and resolution dispatch.** The label-only successor
`5e2f2f0d` passed security run
[46934958703](https://github.com/DavidOsipov/NevroTick/actions/runs/46934958703):
118 selected controls reported 117 passes and one explicit real-environment
skip; 272 package and ten metadata controls passed. Actionlint, ShellCheck and
pedantic offline zizmor admitted all six workflows. This source result does not
admit a generated lock, vendor source, compiler result or native behavior. The
prior failed source candidate and bounded observation overrun remain retained.

The first manual metadata run
[46935369844](https://github.com/DavidOsipov/NevroTick/actions/runs/46935369844)
stopped at startup with zero jobs and zero Cargo invocations: repository selected-
actions policy excluded the separately reviewed exact uploader. David then
approved adding only
`actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9`.
API readback confirms the former three entries, selected-actions mode, required
full-SHA pinning and both broad GitHub/verified allow flags remain unchanged.
The exact settings proposal/application/readback are retained in
`pin-project-lite-proposal-20261202j/`.

A rerun requested at 18:14:42 UTC did not create jobs. The last queue observation
at 18:20:05 consumed 323 seconds against a 300-second observation allocation;
the 23-second overrun is retained. GitHub's run API still reported queued while
cancellation returned “Cannot cancel a workflow run that is completed.” Neither
successful cancellation nor execution is claimed. A single fresh manual dispatch
at the verified unchanged SHA created
[46938773091](https://github.com/DavidOsipov/NevroTick/actions/runs/46938773091),
job `143667353454`, recorded at 18:20:33 UTC. Its existing 15-minute job ceiling
and five-minute independent terminal readback remain the execution limits; no
second actual resolution is authorized by the dispatch repair. Root lock and
accepted dependency policy remain unchanged pending its result and graph review.


**Actual guarded resolution and source adoption.** The fresh run completed at
18:21:43 UTC. Its full log (64,946 bytes, SHA-256
`40cf0b8efa916e16ca986faf481bc4dc07d0043265441ec3e6a543633b825c02`)
records 35 graph-admission and two real isolated cooldown tests passing,
including all four new PPL controls. The actual precise update exited zero;
quota unmount/removal completed before publication. Independent terminal
readback completed within its five-minute allocation: the exact three-file ZIP
is 164,734 bytes, SHA-256
`7e6c8f17e6f2d55442a456460a8e4da0211651a1d02ffbe5d26855931b0b29c7`.
Generated Cargo.lock SHA-256 is
`bbce1b21a685af3d2f436ebb48efd51529ea03026ee3986ee9258dab89c6844b`;
all 610 package records and edges match the approved proposal, with only PPL's
version/checksum changed. All 22 manifest hashes, pinned Cargo and ordinary
configuration match the candidate. Original raw outputs/readback remain in
`pin-project-lite-proposal-20261202j/resolution-readback/`.

A separate inert archive review used 158.251/300 seconds in its recorded source
inspection and 171 seconds through final handoff. It verified the exact approved
archive, all 94 published files, both unchanged grants and revision
`84b4841c36fc562b54b8c4be8f31d741cf20dc83`. The complete file-map SHA-256 is
`4bce7246bb945fccd50f043b56a2b14d3152f02ca69cef316a52f4d94831ba40`.
MIT selection, edition 2018/MSRV 1.37 and no normal/build dependencies, features,
build script, proc macro or native links remain. The package's own development
harness changes are not product dependencies. Its compiletest/expandtest return
early outside nightly; no upstream test or pinning-soundness pass is claimed.
The complete source/grant review is retained in
`pin-project-lite-archive-20261202k.iioee1m2/REVIEW.json`.

The actual generated lock, selected package row, 28 existing profile identity
keys and two code-owned admission anchors are now integrated. The unaltered
emitted resolution retains URL history and its exact active PPL exception; the
new next-baseline checkpoint preserves both decisions. The historical Roughtime
receipt moves into a hash-pinned inert fixture with its original refusal
controls. A current-receipt test binds the actual PPL output and challenges
missing exception/history. This test-source worker used about three of seven
minutes without executing project code. The configured Rust workflow additionally
checks both existing Roughtime dependency-only profiles before package code;
default/KE product checks remain unchanged. Source inspection caught that the
existing shell-routing control required a one-call expectation. Its recorder and
assertions now cover all three exact graph commands and refusal at each call,
with the existing step title preserved. No local behavioral pass is claimed.
Fresh combined source review completed in 294/300 seconds, including the
changed-input shell-control follow-up within its original deadline; no blocking
source issue remained. Configured final-candidate gates are pending. Old vendor/advisory/compiler and
metric receipts do not qualify this changed graph. Windows/native/package/release
qualification remains open, and no execution hold is lifted.


### Curve25519 advisory remediation — 2 December 2026

OD-04/OD-19, R4-B-02 and CHECK-6/19/20/26. The automatic push run
[46943893189](https://github.com/DavidOsipov/NevroTick/actions/runs/46943893189)
at signed `08844585` passed the complete default dependency row at 18:51:43 UTC,
then refused the first Roughtime dependency-only profile for
[RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html).
The selected `curve25519-dalek 5.0.0` arrives through Ed25519 3.0.0.
Bans/licences/sources passed; advisories failed. Combined Roughtime, default/KE
product execution and later KE graph rows were not reached. This is a retained
qualification failure, not a PPL yank or behavioral-test failure.
Complete job `143686383102` log: 272,556 bytes, SHA-256
`b6099f9292448cff65ef9ca058e056dbe96e895ef93f25c04f8cfb92f36173e7`,
retained in `pin-project-lite-proposal-20261202j/current-product-failure.log`.

The manual same-SHA run `46943245605` had earlier passed 36 graph controls,
two isolated cooldown tests and reviewed vendor acquisition. GitHub's delayed
push run then superseded it under the existing concurrency rule; strict compiler
fixture work was cancelled and later rows skipped. Its complete log is retained
as `cancelled-product-manual.log`. No cancellation or skipped work receives
qualification credit, and no retry was launched against the unchanged failure.

Independent primary and backend reviews completed in 275 and about 285 seconds
against separate eight-minute limits. The upstream bug requires AVX-512 backend
selection, suitable compiler flags and runtime hardware. Exact configuration,
ambient-input rejection, environment clearing and the pinned build/derive source
exclude that backend under currently admitted inputs; runtime CPU capability
alone does not add it. Emitted/backend/native qualification remains absent.
No current NevroTick signature forgery or exploit was established. A package-
version advisory refusal still remains a real refusal. The reviews supplied no
advisory ignore, execution permission or automatic crypto adoption.

The only published fixed version is 5.1.0, a minor release with additional APIs
and performance changes. It was published 29 November at 06:38:12 UTC, below
the normal 14-day age. MSRV 1.85/edition 2024/BSD-3-Clause and published runtime,
build dependency and feature declarations are unchanged. Existing Ed25519's
`^5.0.0` accepts it. Actual full-lock reproduction and source review are required;
manifest similarity alone is no graph or compiler result.

David approved the [separate exact exception](../docs/nevrotick-owner-decisions.md#curve25519-dependency-cooldown-exception--2-december-2026).
The complete proposal contains 610 packages, changes only Curve25519's version
and checksum, and preserves every other field/edge. Baseline lock is
`bbce1b21a685af3d2f436ebb48efd51529ea03026ee3986ee9258dab89c6844b`;
proposal is `62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085`.
Root lock, admitted package policy and archive/vendor bytes remain unchanged.
Only the existing fixed metadata workflow's cohort literals, labels and output
paths are adapted; helper guards, quota/retirement, whole-lock reproduction,
three-file custody, source checks and exact uploader pin are preserved.
No generic argument/command surface or relaxed advisory policy is added.

**Finite next stage:** source starts at 19:04:35 UTC, with root authoring limited
to twelve minutes, disjoint exception/control source to eight, fresh combined
review to five, one existing 15-minute guarded metadata job and five-minute
terminal artifact readback. Preserve all PPL/source/dispatch failures and prior
work; this separate owner-approved crypto cohort resets none of those results.
Newly selected archive/code execution follows only successful reproduction and
independent graph review. Then review actual archive/build/macro/source changes,
update the existing graph/policy anchors and retained URL/PPL history together,
and execute normal frozen dependency/compiler/Clippy/behavioral gates. Native,
metrics, complete-package and release acceptance remain open.

**Source-control checkpoint:** the disjoint exception worker completed in
189.4/480 seconds, adding only the exact approved receipt hash and four controls
for identity admission, changed-field refusal, fresh-child isolation and unrelated
actual-delta refusal. Root AST comparison preserves every prior guard/checkpoint
and old URL/PPL test body. These are source/data observations; all four new
controls and the adapted workflow remain unexecuted. Fresh combined review
completed in approximately two minutes within its five-minute limit, finding no
source blocker; configured checks and actual reproduction remain pending. No
root lock or package-policy adoption.


**Guarded result and independent readback.** Source commit `9e65df06` passed
configured security run `46949921498` (119 selected controls: 118 passed and one
explicit real-environment skip; 272/10 metadata suites; six workflow checks and
mandatory scanner/gate success, four CodeQL jobs explicitly deferred). Its full
95,007-byte source log SHA-256 is
`df733a9a63c1fb33b0860aabb5ae1defcf7e9ccf2472ca52a067abc525e37f37`.
Normal fast-forward publication bypassed two expected required branch checks;
that publication receives no product qualification credit.

The single metadata run
[46951019236](https://github.com/DavidOsipov/NevroTick/actions/runs/46951019236),
job `143711971210`, passed 40 graph controls and two real isolated cooldown
controls. Its actual precise child completed at 19:22:57 UTC with successful
quota cleanup. Independent readback finished at 19:24:36 UTC, within five minutes:
all 610 package records and every edge match the approved proposal, with exactly
one version/checksum change. Source/configuration, pinned Cargo, all 22 manifests,
actual exception, preceding PPL/URL history and result bindings match. The exact
three-file artifact ZIP is 169,833 bytes, SHA-256
`5c6dbcf892db30bb4db5070653e0562e7bf760bf19f3b6aa3293062dcee9aab3`;
raw log is 65,883 bytes, SHA-256
`87ce06e2d11914bb1fb43b95f0e72bf3d74cf37bf42d37d9c577c0c35df937de`.
The complete packet is retained under
`curve25519-proposal-20261202k/resolution-readback/`.

The subsequent source-admission stage retains the prior completed metadata-source
allocation (598.315/720 seconds), worker/review consumption and every earlier
failure. This distinct, prerequisite-enabled stage bounds root source adoption
to twelve minutes, separate archive and test-source workers to eight each, and
fresh combined review to five; it starts only after successful generated-output
readback. No repeated metadata attempt is authorized by that next stage.

**Actual archive and coordinated adoption.** The checksum-bound 5.1.0 archive
has 78 regular files, 366,637 compressed bytes, 1,564,160 tar bytes and 1,503,804
payload bytes. Independent source inspection and root rehash of all files bind
file-map SHA-256
`ea9cfc7b154a5160ac98b72fdf9bd7bdddb9a3cded820e2c7bbf3fcc1ed870e6`
and VCS revision `d0d2dd7863decd4db8e05d7c575c16cdca94b83b`. Retain the updated
BSD-3-Clause copyright, including the Beneficial AI Foundation, with the exact
published source. `build.rs`, features, runtime/build/target dependency declarations,
MSRV/edition and existing derive role remain unchanged. The archive's manually
invoked `tests/build_tests.sh` is byte-identical to the old allowance; its exact
file hash is retained while only the package identity changes. This scanner
allowance grants no script execution. Review evidence is retained in
`curve25519-source-admission-20261202m-jihb99aw/`.

The source review also retains an unexecuted conditional compatibility concern
for AVX-512 without precomputed tables, and an imprecise upstream `square2`
postcondition. Neither is represented as a reproduced current v3 defect or as
qualified outside the selected profile. AVX-512 admission remains excluded by
current configuration; no new backend/feature is selected or patched locally.

The actual generated lock, package row, 17 qualified identity references,
`RGT_CURVE_ID`, complete policy anchor and new three-decision age checkpoint are
integrated together. Old checkpoints and the exact PPL receipt remain as history;
41 graph tests and unchanged 44 Slint profile tests are prepared, not yet run on
this adopted candidate. A source-assembly assertion first rejected an auxiliary
hash computed with the previous outer baseline; it failed before root graph
writes. Independent recomputation bound the wrapper to the actual emitted
predecessor and produced accepted-checkpoint digest
`472c14557b03b2a730e122b091585be1b2d03ebcf4fe438785859ae3e288707e`.
No guard or raw result was weakened or rewritten. The fresh five-minute source
review completed at 19:38:18 UTC with no blocking finding. It independently
reconciled the exact lock, policy, checkpoint, archives, emitted artifact and
staged operational inputs; no target code ran during that review. Configured
candidate checks remain pending. Roughtime profiles still admit
only dependency verification; current compiler/runtime/native/90%/95% and
production integration qualifications remain open.


### Standalone fixture PPL reproduction — 2 December 2026

**Parent checkpoint:** signed `dc8eab7` adopts the independently reproduced
610-package Curve25519-only update. Its source security run
[46955311504](https://github.com/DavidOsipov/NevroTick/actions/runs/46955311504)
passed: 119 selected controls, 118 passing and one explicit real-environment
skip; 272/10 metadata controls; six workflow analyses, history/tree secret scans
and the final gate. Four CodeQL jobs remain explicitly deferred. Full workflow
log SHA-256 is `743461bc37adbb334b26a1b5060bdc7942f24e2f8681b7faa6deb6a0abe4376c`.
Normal publication bypassed two expected branch checks; that is no product pass.
Automatic Rust run `46956140503`, job `143730857428`, began at 19:48:21 UTC and
is pending at this checkpoint. Preserve its 35-minute job limit, five-minute
terminal readback, first failure and skipped/cancelled descendants. No duplicate
manual run or early successor push is selected.

**PR #41 prerequisite:** three independent source reviews of frozen journal
candidate `03b937c4` found no source blocker; compiler, behavioral, native and
metric qualification remained unexecuted. The standalone fixture's fixed whole
lock and policy-derived closure still select yanked PPL 0.2.17 and cannot satisfy
current root PPL 0.2.19 policy. David separately answered **“Approve exact fixture
update (Recommended)”** to the [38-package proposal](../docs/nevrotick-owner-decisions.md#standalone-fixture-ppl-cooldown-exception--2-december-2026).
Only that version/checksum changes; all 37 other records and every edge remain.
Baseline is `7946166bf913eabec7b2534d82253a919154c895af9e01e32d8b78a2f70d92fd`;
proposal is `df0208f2f64fa7c8fb47ed25982fabd144da6a7f08092f75914bdcbf9f323bcb`.
These are proposed bytes, not a generated/admitted lock. Exact private proposal:
`pr41-standalone-proposal-20261202n/proposal.json`.

**Source route and budget:** the existing guarded metadata owner adds literal
`service-fixture` scope, selecting only its nested manifest/lock while retaining
the complete containing source and relative local dependencies. Preserve ordinary
root/standalone behavior, scope-specific approval, complete delta comparison,
input/tool bookends, 512-MiB/16,384-inode quota, metadata-only acquisition, actual
cleanup and three-file sealed output. The existing fixed workflow selects only
this cohort; it accepts no arbitrary command or manifest path. Root lock/policy
remain unchanged. A synthetic future publication keeps the missing-exception
control discriminating after the real release's cooldown expires.

This prerequisite-enabled stage starts at 19:50:28 UTC: root source authoring
has twelve minutes, disjoint helper/control source eight, fresh combined review
five. One existing 15-minute metadata job follows successful source gates and
main registration, then five-minute independent raw artifact readback. Preserve
all earlier work/budgets/failures and the active parent run. New controls remain
unexecuted here; no source, graph or native pass is inferred.

PR #41's approved test improvements were formatted in prepared Sandbox
`e4371db0-0f42-4c7e-b0d1-7e4a99fd3b3a`: one pinned version child, three formatter
children and three check children exited zero and were reaped; private scratch
and exact C staging were removed after ten-file readback. No compiler or tests
ran. Its fixed local target roster must add only `clock_journal`; the standalone
lock pin follows actual guarded reproduction. Existing Linux graph/platform/
fixture lanes require pinned tools and complete admitted vendor bytes. Root
platform checks do not execute the standalone file/process tests. Refresh
cross-link test rosters from actual complete observations only. The runner is
Linux-specific and cannot execute unchanged inside Windows Sandbox. Native,
storage/fuzz holds, 90%/95%, package and release gates remain open.


**Actual result and PR integration — 3 December local time.** Parent `dc8eab7`
Rust run `46956140503` completed successfully at 20:13:13 UTC on 2 December.
The complete 300,514-byte log SHA-256 is
`00518c16313447c34c31d630007e68ab38aaf01c010aba9f28e5c6615adb4704`.
Four dependency profiles and default/KE portable rows passed, including the
optimized KE test build. This does not explain earlier compiler aborts or
execute optional Roughtime. After terminal readback, signed source `0a6b0fa` was
fast-forward published. Its source security run `46958536825` passed: 119 selected,
118 passing and one real-environment skip; 272/10 metadata, six workflows,
scanner/final gate and four CodeQL deferrals. Full source log SHA-256 is
`f7b67053a6fbff443be2491b8254742782c837a868d55c94e40cbc5eaa275396`.

Single metadata run `46961328069`, job `143749898403`, passed 44 admission and
two real isolated cooldown controls. The fixture child ran at 20:16:20 UTC;
helper exit zero and quota cleanup preceded three-file publication. Independent
readback completed at 20:20:16 UTC within its five-minute window: all 38 records/
edges and all 22 manifest/configuration/tool/exception/result bindings match.
The exact 17,748-byte ZIP SHA-256 is
`3f2e41617b1eed5914604fe6be3873b02f7c65c1ce5c28e883e6e0c180e93856`;
67,045-byte raw log SHA-256 is
`bc49899785b925e940d8ff1c81ef0dbb27423b5aed31d22db0f63a50e262a0d4`.
The complete packet remains in
`pr41-standalone-proposal-20261202n/resolution-readback/`.

The PR adopts these generated bytes and the fixture lock pin, retaining its
7,959-byte old baseline as a literal historical fixture. Root lock/package policy
and approval checkpoints remain unchanged. This prerequisite-enabled integration
stage starts at 20:20:16 UTC: root source assembly fifteen minutes, fresh combined
review five, then configured PR jobs (35-minute portable parent, 45-minute fixture
source child) and five-minute terminal readback. Prior source/helper/review/format
allocations and failures remain; the single source-derived lint repair is retained
separately. No compiler, behavioral, native, metric or merge pass is claimed here.


**First PR workflow admission failure.** Refreshed source `65d4238` preserved
original authors in three signed commits and matched reviewed tree
`076b05ca7765e37eb51a2c2310c375eabc577e80`. Its lease-guarded PR refresh bypassed
the branch's no-force rule; original head `03b937c4` is retained. Subsequent
updates use ordinary fast-forward pushes. Run `46966015009` failed before any
job: GitHub reports five unsupported `runner.temp` references in job-level env
(lines 230–234). There is no build/test result or child cleanup obligation from
that attempt. Preserve this failure; it is not a failed behavioral test.

The causal repair moves those same five path expressions to the first step's
supported env context and exports the fixed values through `GITHUB_ENV` for later
steps. Existing tool, source, namespace, resource and graph guards are unchanged.
This first observed workflow failure enables one bounded eight-minute source
repair and three-minute focused review. Prior source/qualification allocations
remain consumed; the first runtime jobs have not run and retain their original
limits. Four embedded Python blocks parsed as inert data; configured workflow
validation and actual target execution remain pending.

The repair also selects the existing fixture-admission unittest module explicitly,
including the two new direct target-roster controls. Its bounded raw log joins
the existing collector. The prior draft's real healthy graph did not execute
those rejection tests. This selection adds no parser, test framework or metric
campaign and remains within the same first-runtime checkpoint.


**First admitted portable failure.** Corrected head `839b9e5` passed source security
run `46968357656` (119 selected/118 passing/one real-environment skip, 272/10
metadata controls, six workflow checks, scanner/final gate and four CodeQL
 deferrals). Its complete workflow log SHA-256 is
`35d5ec0bf773ca4af516a9459b46a1cb120e9ec84c579ceb5f0b8351304640ce`.
Rust run `46968357797`, portable job `143775633653`, passed configured format and
compiler gates, then failed Clippy at 21:07:37 UTC: one missing error-contract
section, two borrowed scalar/context diagnostics for the mandatory Garde custom
validator signature, and one redundant private-field prefix diagnostic.
The complete raw log SHA-256 is
`974027d12183bb5984755fa309d5057d3b6ed64951541a5a8fd2b3c869191d80`.
No behavioral test pass follows; the fixture job was skipped.

The causal repair documents the actual zero/minimum correction refusals, keeps
Garde's required borrowed signature with a helper-scoped lint expectation and
reason, and renames only the private operation-capacity field. Public accessors,
serialized schema, limit values, validation and admission behavior are preserved.
The two independently admitted source jobs now run in parallel; each retains its
own source/graph/resource guards and both must pass before merge. This avoids
withholding useful fixture diagnostics behind the observed fourteen-minute
portable failure. No gate, threshold or child deadline is reduced.

This first runtime diagnostic enables one bounded ten-minute source/format
repair and three-minute focused review. All prior allocations and failed work
remain consumed; any successor run uses changed source, not an unchanged rerun.
The same 35-/45-minute job limits and five-minute terminal readback apply.

Guest formatter follow-up completed at 21:18:47 UTC in the preserved prepared
Sandbox: pinned rustfmt 1.11.0-stable version, format and check children all
exited zero and were reaped; formatting left the repaired source unchanged
(SHA-256 `82b0b1691845d39f4866f85eda9455f970f42577a9d2b1a969d13d0b77a62cc7`).
Guest scratch and the owned mapped input/output payloads were removed; the guest
remains open. Focused independent source review found no blocker in the Garde
signature, public/wire preservation or independent job admission. These are
format/source results; successor configured Clippy, tests and fixture gates are
still required before merge. No local compiler or target tests ran in WSL.


**First standalone checkpoint readback.** On `249883e`, run `46973219077`,
fixture job `143793444328`, passed all 35 direct admission/resource controls,
all six graph commands and both configured formatting commands. Its platform
Clippy then refused twelve empty-vector assertion forms; no behavioral tests
ran. The complete decoded job log SHA-256 is
`8679f0d7c4b54ac542879a163a323803f47e2bd41d00f7aedde6628b42251c15`.
Artifact `15654902255`, SHA-256
`758fdbb72211e4446afeece765b7de3129d463a0d98028538aab73c235355d88`,
retains every declared raw file with matching collection pins, successful
bookends and unchanged index; all 978 source pins match its tested candidate.
The virtual merge source `a53d7e9` has the same complete tree as `249883e`.

The narrow follow-up preserves all nineteen matching assertions (twelve core,
six fixture and one process control), their original observation calls and
failure propagation, using cast-free typed empty-vector equality. Independent
review caught that Clippy's generic cast suggestion would violate this project's
existing `as_conversions` denial; that draft was corrected before publication.
Prepared-Sandbox formatter version/format/check children all passed (five zero
exits/reaped), the returned three files were reconciled, guest scratch and owned
mapped payloads removed, and the prepared guest preserved. No target tests or
compiler ran in WSL.

The artifact also exposed an independent collector prerequisite: both pinned
tool archives contain only their executables and no licence/notice member.
Independent inert archive inspection verified both exact archive hashes and
complete member rosters. The installer therefore correctly created no notice
cache. Preserve the collector's required-notices gate: the job now acquires
project licences separately from the immutable release source commits
`8ab1dc786a1f61a4e370416cc6c68b81a704e917` (cargo-mutants 27.1.0) and
`0dc905679ae6b4740b186f6e2c2ef1ab78fb76d7` (cargo-llvm-cov 0.9.1), with literal
SHA-256 pins, the existing bounded downloader, 64 KiB/file and 30-second command
limits. Their locally read bytes also match the independently observed Git blob
identities. These are upstream project licences, not archive-extracted notices
or a complete bundled-dependency licence audit. Missing/mismatched licences
still fail; the actual notice bytes join the existing held-file collector.
No general installer, tool version, target policy or runtime gate changes.

This observed follow-up consumes a further bounded ten-minute source/format
repair from 21:24:07 UTC and focused three-minute review, without resetting the
previous allocations or failed runs. Fresh configured runtime/security results
remain required before merge; the earlier portable job remains in progress
at source freeze. Native storage/clock and per-file 90%/95% gates remain open.

Focused licence-path review caught a timeout hazard before publication: downloader
scratch must remain outside enumerated notice directories. Each bounded download
now stages in the existing non-enumerated archive cache and moves only its
successfully verified result into the notice directory. An interrupted download
therefore leaves missing-notice status while allowing the always-collector to
retain the other failure evidence. No cleanup success is inferred from a timeout.

The parallel portable job `143793443446` subsequently failed at 21:29:43 UTC
on the same twelve integration-test assertions, confirming the fixture diagnosis;
its complete raw log SHA-256 is
`5d5a3bfbe3ae4a8bf464bd5f9ca70c1791832c52a0336acc92fe104835984226`.
The final focused source review confirms the cast-free expectations and staged
licence acquisition repair. Both earlier job failures remain failed; the next
combined candidate still requires fresh configured checks before merge.


**Fixture documentation checkpoint.** Source `487ce17` passed both formatting
commands and the platform Clippy gate. The standalone fixture Clippy then
reported exactly 81 documentation diagnostics (61 error sections and 20 panic
sections), before behavioral execution. Artifact `15657027711`, SHA-256
`f247dde39712885174ce7039a046948831bbfc3102b917796d50add2f101fb28`,
retains all raw outputs and all three exact upstream licence files, with no
missing notice caches. Independent readback verified every collection pin,
all 978 source pins, graph binding and successful bookends. The full job log
SHA-256 is `6b201a38da2d2c096e8f3d5e743835d50511415d204472f2775b80434527c5cc`.

Three bounded parallel authors documented the actual codec/storage, support/
process and fixture-test failures and assertions. Cross-review and coordinator
inspection reconciled all 81 diagnostics across five files. All non-documentation
bytes remain identical; no lint suppression, API, validation or test oracle
changed. Prepared-Sandbox formatter version/format/check children passed with
zero exits and confirmed reaping; returned sources were reconciled and owned
scratch/mapped payloads removed, preserving the prepared guest. No local target
execution ran in WSL. This further twelve-minute documentation repair began
at the 21:36:50 UTC budget epoch; earlier source allocations and failed runs
remain consumed. Source freeze precedes the next configured checkpoint.
Fresh fixture and portable results remain required before merge; native storage,
clock authority and the per-file 90%/95% qualification gates remain open.


**Final comment diagnostic.** Run `46978450363`, fixture job `143812678826`,
accepted the added error/panic sections and retained all source/bookend/licence
records. Platform Clippy passed; fixture Clippy reported only `doc_markdown`
for the existing unquoted `NoWrite` comment. Artifact `15657419756`, ZIP SHA-256
`86698d5d2111f54897e335b22a1a186a3053ef5e9a8974ed5fc21447f48b2f52`,
passed complete collection and 978-source-pin readback. The single-comment
correction adds Markdown backticks without changing any executable bytes or
lint policy. Its bounded 90-second source correction is additional consumed
work; earlier failures/allocations remain. Both fresh configured jobs remain
required, and no fixture behavioral pass is claimed yet.


#### PR #41 source checkpoint closeout — 3 December 2026

PR #41 merged through GitHub MCP as `3f3bb8030c302d0c9729959550de15f2ea6b1ba2`.
The rebased merge changes commit identities, not the complete tested tree:
`42e92483c25979bc8f2d3e3a87704cdb1855ebfb` matches source `765ed03` and its
actual virtual-merge checkout `c44faca3`. Original signed source commits remain
in the PR evidence; do not transfer their signatures to the new merge identities.

- Rust run `46980395014`: required portable job `143819726103` passed default
  and explicit KE dependency, format/compiler/Clippy, ordinary/doctest/discovery
  and selected optimized rows, including the KE release archive. Full raw log
  SHA-256: `3c233ad9128e08bf4f4d9ee529fac8d47c1dcd030b6bc2b15802223aa71ff993`.
  Terminal readback completed within five minutes. This log exposes command
  outcomes, not numerical target-test totals.
- Additional fixture job `143819725643`: all six graph and twelve source
  commands passed. Each debug/release profile passed 87 platform cases (17
  journal) and 223 fixture-library plus one external case (18 journal parents).
  One ignored internal worker was actually invoked seven times by the parents;
  its deliberate failing child control was correctly observed by a passing
  parent. Platform doctests passed 37; fixture doctests discovered zero.
  Artifact `15659044422`, SHA-256
  `55a5473437a075aa7f822ac3193855772d405fa9c541ab9e864dcdfe32a98f96`,
  passed complete collection, 978 source pins, graph binding, tool/licence and
  bookend readback in 146 seconds. A separate inert-parser count correction
  excluded summary lines without rerunning tests or resetting the readback clock.
- Required security run `46980394978` passed: 118/119 controls with one explicit
  lifecycle skip, 272 metadata and ten typing controls, six workflow checks and
  secret scans. Four repository-owned CodeQL jobs retain accepted deferrals.
- The separate CodeQL aggregate check still fails on 17 path-flow alerts
  (258–274). Two independent source/SARIF reviews traced them to `temp_dir()`
  in the private test module under the runner's fixed private temporary root.
  Closed parents choose fresh directories and fixed filenames; payload fields
  supply no path components. No actionable defect was established within this
  admitted fixture contract. The adapters do not sanitize arbitrary paths or
  qualify Windows filesystem security. Queries and alerts were not suppressed
  or dismissed; no clean scanner pass is claimed.

All earlier failures and cancelled attempts remain preserved. Local formatting
ran only in the prepared Sandbox, which remains open with owned payloads retired.
The owner asked to stop further checks; this closeout changes documentation only
and reuses the exact tested code without another local or manual hosted run.
The three journal owners' metric admission/90%/95% gates and native, production,
package and release obligations remain open in the existing S3.3 task.


#### Isolated WSL readiness and journal checkpoint — 3 December 2026

David explicitly authorized isolated WSL portable work after the earlier
Sandbox-only execution constraint, then offered Docker if useful. This checkpoint
uses the existing `bubblewrap` namespace and bounded process owner, rather than a
new distro or container. Writable source-test scratch and retained evidence are
under `~/.local/share/nevrotick/wsl-qualification-20261203.j2m4j74m/`.
No D: work, Windows operation, package installation, signing, commit or push ran.
Native Windows, vendor-provider, fuzz, storage and formal holds are unchanged.

The first configured environment check exited 1, before smoke, because installed
`prlimit` differed from its bootstrap pin. A separately labelled admitted
`bwrap` + OS `true` probe returned 0 and established namespace creation only.
Both installed changed helpers match exact official package members:

| Helper / installed package | Official package SHA-256 | Installed/member SHA-256 |
| --- | --- | --- |
| `prlimit`; `util-linux 2.39.3-9ubuntu6.7` | `87935e6e31f3619836c2976dfd3febf4c0f9a4a5b9c63a40adc77934f2ad5086` | `126ce96f87d718eb0660fc3772de85ff21381a418512bd0bce78d0087cb0d12f` |
| `python3.12`; `python3.12-minimal 3.12.3-1ubuntu0.18` | `b39f263f2d9e91a82b118b24d3ff16ddd4d1739b9c885972d52ca01185c21d2d` | `6aadb2fdb67d93edade833a074619e6be6b060d25ef47b0cebb6f0aa952bd410` |

A separate agent acquired 3,466,110 bytes of package archives without installing
or executing their payloads. Root independently verified complete package/member/
installed-byte equality, both complete Packages indexes against their signed
InRelease records, the selected exact package/version/architecture records and
`gpgv` signatures under the existing Ubuntu Archive 2018 trust anchor
`F6ECB3762474EDA9D21B7022871920D1991BC93C`. A second independent source/data review
confirmed that only the two helper hashes changed. No criteria, path, compiler,
version requirement or resource limit was relaxed. The new tool-manifest digest
is `8e549bf8bd15cf431729008ab37bfad71dba9e57b6e5d3ffbc784fd7e00a88ba`.

With `TMPDIR` explicitly set to the owned WSL scratch directory, the existing
`python3 -B scripts/check-environment.py --smoke --json <fresh receipt>` then
passed all eight lanes: boundary controls, format, Clippy, two unit tests, one
doctest, Windows-target check, intended unsafe diagnostic (exit 101), and restored
positive control (exit 0). No product graph or native execution receives credit.
The unchanged wrapper clears ambient environment, unshares namespaces, mounts
only admitted inputs, and applies its existing 4 GiB address-space, 90-second CPU,
128-task, 256-FD and 256 MiB/file limits. Address-space, CPU, FD and file-size limits apply per process; NPROC limits
the namespaced UID. They do not form an aggregate cgroup resource guarantee.

A separate 180-second bounded checkpoint used those existing namespace/process
owners, the existing product boundary observer and a complete read-only snapshot
of all 2,605 regular tracked/untracked source inputs (106,585,958 bytes). Each
selected Python invocation used `-I -X dev -Werror -B`, a private writable HOME,
a maximum 45-second wall limit and the unchanged resource wrapper. The boundary
observer ran without HOME and checked host credentials/network exclusion,
read-only source and owned output. Each requested case name was reconciled with
its actual verbose result; source and snapshot bookends matched.

| Existing selection | Actual passed cases |
| --- | ---: |
| `test_service_journal_metrics.py`: `JournalMetricArchiveControls` | 7 |
| `test_verify_service_analysis.py`: `JournalMetricAnalysisControls` | 9 |
| `test_metrics.py`: `JournalMetricControls`, `JournalOwnerMetricControls` | 22 |
| `test_journal_parent_failures.py`: `JournalParentFailureControls` | 19 |
| `test_durable_metrics.py`: exact stage-lock method | 1 |
| `test_durable_metrics.py`: exact process-deadline method | 1 |
| **Total; no skips, failures or errors** | **59** |

The checkpoint completed in 5.708 seconds, including source snapshot/admission.
The archive selection includes the actual shared-dispatch regression preserving
the original compiler-contract policy. Reader expectations use synthetic
source-derived records; they do not establish genuine Rust failure transcripts,
compiler diagnostics or metric scores. The lock control uses actual Linux flock
exclusion but substitutes disk/core-policy collaborators. The process control
uses real owned Python children, deadline/interrupt retirement and refusal of a
later dispatch; Cargo and expensive workload admission are substituted. This is
new Linux-specific final-source receiver evidence, not a reset or third run of
the earlier two-run Windows registration allocation.

| Retained file relative to the checkpoint root | SHA-256 |
| --- | --- |
| `environment-smoke.json` — original refusal | `e5a2667e302aa05d69168c88a94a60a61aea03eea7b466c287f02234e85a05c9` |
| `environment-smoke-2.json` — configured bootstrap pass | `cf5c890e1663b5a22ec7608fee7a39b3e1a9cc4564c44ab663e70ed4ae0e339b` |
| `package-provenance/provenance.json` | `744f8067387d00356fb088507d16650e0ccbd3e67290fedbe69d456caa040a86` |
| `journal-source.json` — complete tested source map | `39671257a27a27dbb093e8d033f20cd3cc9c1706f9cc63fc06ef33236f19f7c6` |
| `journal-results.json` — commands/results/exact case names | `5f4158adae2f9ceb499d78bf4de9e2d0c4788c47177afe0e2ba9d89e71085d06` |
| `run-journal-regressions.py` — one-off use of existing owners | `f96f656e90e774cb1283dd537c49e9bdd4c69c574a8b5b5c10e8a006b8f403af` |

Relevant skills applied: environment preflight/configured tooling (real admission
and smoke); regression selection (changed receiving seams and genuine Linux
custody neighbors); independent review (package/pin and raw-result readback).
The existing failure-triage and testing contracts preserve the first refusal,
exact changed prerequisite and narrower scope of each pass. Current metrics,
Windows-only Engine/Garde/vendor tests, native acceptance and package/release
qualification remain open. Existing old whole-manifest/campaign bindings retain
their original candidates and are not bulk repinned. At this first checkpoint no current complete vendor store was available;
the stale default pointer supplied none. The later acquisition and incomplete
compiler checkpoints below supersede that prerequisite status. Shared pointers
remain unchanged; all commands use explicit WSL paths.


##### Source-policy admission, acquisition and incomplete Rust rows

The first existing `prepare-product.py` invocation refused in 0.258 seconds,
before network I/O or publication: the verifier derivative source pins had been
updated in the working tree while `REVIEWED_POLICY_SHA256` still matched HEAD.
Root and an independent reviewer reconciled all 58 derivative files, all six
modified pins, eight preserved pins, all 50 original upstream files and unchanged
licences/manifests. Only six verifier source-hash fields differ in the policy;
all registry packages, roles, features, grants, lock and cooldown evidence remain
unchanged. The deliberate code-owned anchor now matches canonical policy digest
`dcc2a062e038aef62b3f36a3cc18cb59a186282ff6bf1926d75de8cb6265c74f`.
This pending source-policy repair is separate from the staged bootstrap refresh.

The isolated actual product source reader admitted 846 inputs. A well-shaped
altered policy reached the intended code-pin refusal, and restored input passed.
Existing source-policy/acquisition suites passed **44 Slint + 24 KE-profile + 30
archive controls = 98**, with exact case names reconciled and no skips/errors.
Independent raw readback confirmed the result. The stage consumed 127.073 of its
original 150 seconds, including preparation/triage. Its first probe was a harness
setup failure: compiler-row CARGO overrides were inappropriate for pure-source
admission. Removing those three variables from that data probe retained isolation
and limits. A later collector initially counted 42 of 44 Slint results because
two printed multiline output; corrected raw readback recovered the actual 44
passing records without rerunning tests. `policy-results-2.json`'s `seconds`
field measures only the continuation; aggregate timing is recorded separately.

One changed-prerequisite acquisition retry completed in **205.171/300 seconds**.
All **595 selected and metadata-only registry archives** matched their original
checksums and reviewed complete source maps before publication to the new
`current-vendor` directory. Source bookends matched. No dependency code or Cargo
ran during acquisition, no version/edge was selected, and no shared pointer was
changed. The 610-package lock also includes local/path components; it is not a
595-package lock. Subsequent configured verification admitted the vendor store.

The subsequent default portable row remains **INCOMPLETE**:

1. Its first run stopped after **235.098 seconds** at the added 512 MiB operational
   free-space guard. Captured stdout reports successful boundary/text controls,
   selected dependency trees, spin controls, format, compiler, Clippy, host Engine
   build and rustdoc. The outer stop prevented a final verifier receipt/bookend;
   those observations do not qualify the complete candidate. Raw stdout, process
   outcome and the incomplete source snapshot remain retained.
2. The cleanup skill retired only this stopped row's generated scratch after
   checking ownership, mounts, process references and Git state. That reclaimed
   **2,829,479,936 net filesystem bytes**. The incomplete source and small nextest
   observations were retained. Root then measured the main ignored Cargo target:
   5,489,430,528 allocated bytes, including 2,698,412,032 in its inactive incremental
   cache. The exact cache contained object, depgraph/query, lock and metadata
   files, with no source/Git/link/foreign-owner entries or active compiler/path
   references. Removing only `target/debug/incremental` reclaimed another
   **2,679,717,888 net bytes**, leaving about **5.38 GiB free**. Staged/unstaged
   diffs and Git status remained identical. Source, tools, vendor, native artifacts,
   historical evidence and the other generated target directories were preserved.
3. The one changed-capacity retry kept the original **1,200-second total row and
   repair deadline**. It ended after **82.386 seconds** with compiler exit **101**:
   LLVM's linker threw `std::system_error: Resource temporarily unavailable`
   while linking the `rustversion` build script, then aborted with signal 6.
   The verifier wrote an explicit incomplete receipt. No behavioral Rust test
   failure or introduced source defect follows from this compiler observation.
   The first run's compiler success under the same configured limits is relevant
   contrary evidence; exact exhaustion of a particular limit is not established.

The allocation is exhausted; no third full run or wider-limit fallback ran.
Next diagnose linker/compiler worker scheduling against the admitted process and
memory limits through a bounded targeted observation before selecting a causal
repair. Preserve the 128-task and other limits, strict configuration, complete
row, original failures and scoped native/provider holds. No ambient RUSTFLAGS,
raw Cargo fallback, weaker assertion or clean qualification claim is justified.
The 157 separately passing Python cases remain scoped to their frozen sources;
application test execution and native Windows/Garde/vendor tests remain open.

Docker was observed through the read-only `docker system df` command: one active
container, one active image (277.3 MB), one active volume (10.29 GB), zero reported
reclaimable space and no build cache. No container/image/volume/daemon operation
or Docker qualification ran. No C:/D: or native Windows operation occurred.

Additional retained evidence under the same WSL checkpoint root:

| File | SHA-256 |
| --- | --- |
| `policy-results-2.json` — 98 controls and actual source admission | `4363921e1bcf900c7626d25c05a05ab7f54e3a99b16815c2903723ec94b71831` |
| `policy-stage-accounting.json` — aggregate timing and first failures | `f554f201b975f3897471605df24d0dccce273f2350d7022013ea53442fb4568d` |
| `vendor-acquisition-2.json` | `46bf7f04ca258032972c83ffe784b87621d016ccf5aed6b992f2029e5a1a6796` |
| `portable-default-owner.json` — first space stop | `40502d181f10a50f2303954dca2a8b680207d2f76ff3346d97abba0e4e4e8b53` |
| `portable-default-2.json` — configured compiler failure | `d0f3bb04dd677cd92bd1b44be1e42897709bbad44a28184d10c9364ebfb30c50` |
| `owned-scratch-cleanup.json` | `ad13fdd6dec8e5f81d941475a70396eb3fee21e0da705c6b52bb21d713bc149c` |
| `incremental-cache-cleanup.json` | `437c8c837d2cee7931c7725cb73f9d20ffc08656dbaaea5d7deb50d706f2eb78` |


#### Final Rust verification after WSL cleanup — 3 December 2026

The owner explicitly requests cleanup and completion of the configured Rust
source checkpoint. Previous failures/exhausted allocations remain recorded.
Root owns all mutations/execution; parallel agents independently inspect exact
cleanup boundaries, linker/resource evidence and required profile/target rows.
Finite follow-up: 900 seconds for diagnosis/causal repair, 300 for focused runner
controls, then one 1,500-second attempt per selected configured row. Select
portable default/explicit KE and default/KE Windows cross rows for changed Windows
source, subject to existing tool/SDK admission. Native execution/provider graphs,
coverage/mutation and release qualification retain separate prerequisites/holds.

The cleanup skill retired only inactive ignored `target/debug/build` and
`target/debug/examples`, after checking exact directory identities, ownership,
tracked membership, links, process references and Git state. Actual net recovery
was **2,690,777,088 bytes**, leaving about **7.9 GiB free**. The outside
`target/debug/nevrotick-observe` hardlink bytes remained identical. Sources,
worktrees, staging, vendors, tools, evidence, Docker and Windows disks were kept.
No byte-identical reconstruction of the retired historical cache is claimed.

Two compiler-only controls used the same immutable 846-input snapshot/vendor and
existing namespace/process owners, separate empty output directories, and
unchanged 4 GiB AS/90 CPU seconds/128 tasks/256 FDs/256 MiB per-file limits.
A trusted sampler adds one process and one thread. At 12 Cargo jobs the compiler
failed101 in **3.559 seconds**, with a non-atomic summed task sample of129 near
the128 limit. At six jobs it passed in **58.032 seconds**, sampled peak67.
LLD VmPeak was about2.03/2.21GiB, below4GiB. Current cgroup task/memory limits are
unlimited and recorded limit/OOM counters zero; no syscall trace or exact atomic
failure attribution is claimed. These paired controls support scheduling pressure
rather than a need to raise resource limits.

The smallest repair gives the five shared workspace compiler/Clippy/rustdoc rows
six Cargo jobs. Runtime test workers remain12; other build counts, assertions,
features, source custody, all resource limits and Windows mitigations are intact.
The new literal command/wrapper control first failed against12. Historical
command hashes remain unchanged; the comparison independently requires6 for
only the five affected fields before restoring12 for historical byte comparison.
An additional existing per-owner expectation was reconciled to those same five
rows; other workers retain their exact expectations.

Focused GREEN: **217 verifier +24 KE-profile controls =241**, no skips/failures,
source bookends matched. The first full helper-test attempt also exposed harness
setup issues: direct `-I` file invocation hid sibling test modules, and its outer
4GiB/90CPU hard caps could not host existing4/8GiB,90/240/300CPU kernel probes.
The trusted unit-test supervisor now uses8GiB/300CPU with read-only source,
cleared environment/network namespace and the same task/FD/file bounds; unittest
discovery supplies the read-only sibling directory. This supervisor runs no
Cargo/package code. Inner product envelopes and actual full-row limits are
unchanged. The original setup failures and10 stale scheduling subcase failures
remain retained, not counted as application defects. Exact case names/raw results
are in `green2-results.json`; initial failures in `green-*`, intended RED in
`red-*`, cold controls in `compiler-{12,6}.json`.

Source repair/focused-control exit is complete. Freeze the combined candidate
before full rows; complete row receipts/bookends, selected test discovery,
ordinary/doctest/optimized results and Windows artifact readback are required.
No new all-features, raw-Cargo or wider-limit fallback is selected. The new output
root is `~/.local/share/nevrotick/wsl-rust-final-20261203-r2sepy7u/`.


##### Capacity-admitted private scratch follow-up — 3 December 2026

The six-job repair alone did not complete the full row on the 14-CPU host.
The first complete-row attempt failed after **253.473 seconds** while linking a
UI test (`EAGAIN`/SIGABRT/Cargo101). Restricting only the owner's process affinity
to four CPUs passed that earlier point, but its disk-backed attempt stopped after
**313.840 seconds** at the operational free-space guard. Its generated scratch
had grown to roughly 7 GiB. Both attempts remain incomplete; raw results are retained.
No thread-limit increase, ambient compiler flags or weakened tests were used.

Further cleanup preserved active stores, histories, installed tools, all 17 dirty
worktrees and exact qualification inputs. Two independently checked clean linked
worktrees were removed through Git; their branches and evidence-parent siblings
remain. Four old VSIX download files were retired; installed extensions remain.
The worktrees' earlier allocation was 227,823,616 bytes, but this operation has no
before/after free-space measurement. Do not report it as an exact net recovery.
Recorded cleanup-episode deltas total 15,190,843,392 bytes, including failed-build
scratch created and then removed; that gross sum is not net session improvement.
An independent post-cleanup observation found about 8.10 GiB available on WSL ext4.

The independently reviewed capacity alternative uses a private 16 GiB capacity
tmpfs for **all owned verification scratch**, with persistent raw logs/receipts
on ext4. The outer nonroot namespace exposes only read-only source/vendor/tools,
clears credentials, has no actual host HOME/network, and is retired after each
row. It invokes the unchanged configured verifier and its normal inner process
owners. Root's own four-CPU affinity is inherited; host-wide settings are intact.
The actual nested preflight checked source/credential/network isolation, all 846
inputs, effective unchanged 4 GiB AS/90 CPU seconds/128 tasks/256 FDs/256 MiB per-file limits, affinity,
the 16 GiB filesystem size and an actual separate tiny-filesystem `ENOSPC` control.

Sixteen GiB is a scratch-capacity ceiling, **not reserved RAM or an aggregate
memory quota**. Sampled operational guards require 512 MiB scratch/evidence free
space and 4 GiB combined available memory/swap. Finite row/output limits remain.
Earlier disk-method failures and exhausted allocations are retained; this
changed-capacity method admits one 1,500-second attempt per selected row.
No Docker, C:/D: mutation or native Windows operation was used.

The one-off method helpers and exact commands are retained in
`~/.local/share/nevrotick/wsl-rust-final-20261203-r2sepy7u/`.
`method-helper-identities.json` pins their preserved bytes under root's sole-writer
custody; those helper pins were recorded after the default run and do not appear
in its original owner JSON. This is a documented method-identity limit, not a
backdated execution observation.

The **default portable row passed**, 51 successful steps in 559.746 seconds:
**1,648 ordinary tests, 399 doctests and 1,079 optimized tests**, including 248 UI
cases and both pending notification-feedback controls. All 846 source, 30 checker
and 13 tool hashes matched the row's frozen candidate at its original bookend;
later source/checker deltas are reconciled below.
A separate readback confirmed the counts, exact case names, log identity, owner
completion and empty host scratch. Receipt `portable-default-ram.json` SHA-256:
`5bc2ac57430d86f24956756121b1706fe7ef64aa07d4c331b5aabe6f05e755fe`.
The **explicit KE portable row also passed**, 52 successful steps in 573.578
seconds: **2,034 ordinary tests, 400 doctests and 1,465 optimized tests**. Engine
executed 704 ordinary and 704 optimized cases plus 91 doctests; both case sets
match discovery, all required discriminators ran and no case was skipped.
The release archive/list/replay preserved its shared deadline and compiled-byte
custody. The complete source/checker/tool maps equal the default row. Separate
raw readback confirmed the result. Receipt `portable-ke-ram.json` SHA-256:
`75236bc048d2f3f235c6f3c69f4f48cd235142b314b9806a275f9fcb45e90112`.
The first Windows KE cross attempt compiled successfully, then strict Clippy
refused Windows-only documentation, lifetime and pointer-style errors after
185.340 seconds. Its incomplete receipt and diagnostics are retained. The causal
three-file repair adds required documentation, elides one single-input borrow,
uses typed borrowed destructuring in the test accessor and explicit `from_ref`
address comparisons. No lint allowance, guard, Garde rule, effect or graph changed.
The repaired row retains the original 1,500-second allocation and deadline.

A separate review confirmed all changed executable items are Windows-gated.
`portable-result-reuse.json` records the exact three old/new source hashes and
qualified reuse of the costly Linux execution rows. Original portable receipts
retain their original maps; they are not fresh hash matches to repaired bytes.
Fresh configured formatting passed on the final 846-input candidate; its first
check refused one pointer-assertion wrap, which was corrected without other edits.
The final map SHA-256 is
`435f5ed5488b87392ed3a35428ede952ada268f7410625ac771f7801ff8e8e88`.
The **repaired Windows KE cross row passed**, all 35 steps in 452.233 seconds,
inside that original allocation. Compiler, strict all-target Clippy, UI/Observe
release links, VERSIONINFO, static imports and static MSIX-input inspection
completed; all source/tool/vendor/SDK bookends passed. Its 860-source closure is
the common final 846 inputs plus 14 Windows metadata/checker inputs, rather than
a conflicting portable map. The first root collector expected equal map lengths;
readback identified those additional inputs without rerunning any product check.
Both EXE/PDB pairs were retained under `windows-ke-lint-repair-export/`.
Receipt SHA-256:
`3684f27d633b15faad24d925ec085982e75d28803079b56e5763df1de61a28bb`.
The **default Windows cross row also passed**, all 35 steps in 453.524 seconds.
Its source closure equals the repaired KE row. Both actual EXE/PDB pairs, version
resources, static imports and UI execution manifest were independently read back.
Receipt SHA-256:
`fceec61add26ecaaedbabf30876c914ad93dfc90d2b612a605e7c611a2c7f2ba`.
This completes the four selected configured source rows; no native execution ran.

This is configured source qualification in the recorded Linux environment,
not native Windows execution, a reproduced hosted pass, storage durability or
release qualification. The two Windows-only Garde controls, five manual native
TLS/KE controls and eight verifier-unit controls remain separately unexecuted.
The verifier's dev-only AWS-LC graph remains unadmitted. Current advisory freshness,
per-critical-file coverage/mutation and existing native/package gates are not
closed by these rows. No signing, commit or push occurred.


##### Final source checkpoint reconciliation — 3 December 2026

| Configured row | Result | Ordinary | Doctests | Optimized | Seconds |
| --- | --- | ---: | ---: | ---: | ---: |
| Portable default | Passed; qualified reuse below | 1,648 | 399 | 1,079 | 559.746 |
| Portable explicit KE | Passed; qualified reuse below | 2,034 | 400 | 1,465 | 573.578 |
| Windows default cross | Passed; qualified reuse below | Not executed | Not executed | Not executed | 453.524 |
| Windows explicit KE cross, repaired | Passed; qualified reuse below | Not executed | Not executed | Not executed | 452.233 |

Counts overlap across configurations; they are not a unique-test grand total.
Both Windows receipts contain 35 successful configured steps and explicitly
record native execution as not performed. Their static MSIX-input inspection
retains `assembly_ready=false`, incomplete roles and no admitted package identity.

Final review also identified missing explicit local/return types in the two
materially changed KE runner-test methods. The bounded annotation-only repair
preserves the complete Python AST after stripping annotations. No expectation,
assertion, command or production verifier behavior changed. Fresh execution of
the existing isolated focused suites passed **217 verifier + 24 KE-profile = 241**
cases in **63.781 seconds**, with no skips/failures and matching source bookends.
The existing trusted unit-test supervisor and inner product limits retain their
separate envelopes described above; this follow-up ran no Cargo/package code.

That helper belongs to both the source and checker inventories. Its new hash
therefore differs from each original raw Rust receipt; the portable receipts
also retain the three earlier Windows-only lint preimages. The exact deltas,
annotation equivalence, actual source readmission and independent cfg review
justify reuse; no receipt was rewritten or relabeled as a new execution.
All other current input hashes reconcile. Current actual product admission has
846 inputs; the Windows closure has 860 including its 14 additional inputs.

Retained final records under the same WSL root:

| File | SHA-256 |
| --- | --- |
| `green3-results.json` — fresh 241 controls | `b60bb5a29f6a7897830df4bcbedcc3ed156e5f5edb25fada911490a5bbaf6538` |
| `final-source-readmission.json` — current source/checker maps | `284e4961db07908c7cb079332008d524a0b9385945495e5d9400c67f3659613c` |

`final-checker-annotation-readmission.json` records all four receipt identities
and the precise reuse relationship. All four raw row receipts, first failures,
source snapshots, exact commands, method helpers, output logs and both Windows
artifact exports remain retained. Independent readback verified each result and
both EXE/PDB GUID/age pairs in each export. No owned Rust/test process or private
scratch mount remains after successful owner completion.

This checkpoint qualifies the selected **working-tree source candidate**, based
on HEAD `d5afe9a9b7159534201c8f741d3d0e43955ce213` plus the recorded input maps.
It is not a full-index execution receipt. The narrow bootstrap/runner/docs cohort
can be staged for review; original native, journal and UI workstreams retain their
own coherent candidate/staging obligations. No signature, commit, push, new
provider-dev graph admission, native hold lift or release approval is supplied.
The next dependent work remains the existing native/provider and per-file metric
prerequisites, not repetition of these unchanged expensive source rows.


##### Curated source publication — 3 December 2026

Publication starts from remote `e32ac681a5125193eda483add4512c0805850ba6`, a
documentation-only successor of the tested `d5afe9a9` base. Its emergency-reporting
contracts are preserved without implementing or claiming their future native
journey. An isolated Git worktree retains the complete candidate while the main
checkout's unpublished work remains intact.

The selected changes are the six reviewed runner/bootstrap files, three checked
UI feedback files, ten journal receiver/registration files, their fixture README
and matching task/plan updates. The native-acceptance adapter, its new unit/manual
controls, derivative source maps and paired Slint policy/anchor remain excluded.
The earlier Rust receipts therefore retain their working-tree scope: reuse for
the unchanged UI source/role graph and runner guarantees needs explicit current
candidate admission. They are not automatically whole-index passes.

The journal's later 59-case Linux checkpoint includes the final shared-dispatch
regression, and 98 additional shared-consumer controls now pass. The journal
source-publication entry records the exact counts, collection repair, source
bookends and remaining campaign/native limitations. Six source-visible local
types were clarified without changing runtime behavior. Freeze and admit the
complete curated index, run its applicable focused controls/format check, and
retain candidate-specific reconciliation before committing. No signing or
publication result is asserted by this preparation paragraph.


**Curated-index result.** The complete 2,602-file candidate passed **398 focused
Python cases** (217 verifier, 24 KE-profile and 157 journal/compatibility/custody),
configured formatting, actual 842-input source/tool/vendor admission, and fresh
host-default Cargo metadata/UI-tree validation. Index and source bookends matched.
No package versions, feature declarations, target flags, gates or holds changed.

An external readback collector then incorrectly assumed the UI root appears in
the policy's dependency-only feature inventory. Its attempted fresh-call breadth
remains **incomplete**, and its original 300-second execution allocation is
exhausted; no further target execution was performed. This was a collector
failure after successful underlying checks, not a failing application test.

Independent data-only adjudication establishes scoped UI reuse: all relevant
Cargo/lock/build declarations, all four UI target/profile graphs and selected
local patches remain identical. The actual metadata identifies the UI root
separately from dependency feature records. All 279 GNU and 325 MSVC local
UI/dependency source inputs match the retained Rust receipts; the unpublished
Engine/CNG/verifier inputs are outside those UI graphs. Therefore those existing
UI compiler/Clippy/test/doc and cross-artifact observations remain valid for the
selected source delta. They are not eight fresh Cargo steps, a renewed complete
workspace run, an Observe-artifact qualification or native/package acceptance.

The capsule's `candidate-evidence-adjudication.json` retains exact prior/current
identities and the independent reuse decision, SHA-256
`43ceb58c178450a73a3dc2e4b0d72e7fa7a2ac856a693b02e5e142f726f0c267`.
The failed collector and original receipts remain intact. This final task-text
reconciliation changes no bound source or executable input; the final index and
all source/checker bytes are re-read before signing.

### B1 selected Engine native image and managed-observer source child — 6 December 2026

The isolated source candidate starts at `bf26e9c91bc035cf90b098d5c62fc6c7ee844acf`.
The new closed `windows_engine_selected_roles` section binds the Engine native
runner's alternative fourth image, `engine-tests.exe` (Cargo libtest) or
`engine-facade-consumer.exe` (direct `rustc` against Cargo-built Engine libraries).
The former has no-default-features and explicit KE selections; the facade
has the explicit KE selection only. The existing three direct-`rustc` helpers
retain their separate diagnostic x86-64 substitution; both fourth-image paths
retain the selected x86-64-v3 vector. A separately named OS PowerShell host,
generated `supervise.ps1` source and generated CLR code DLL avoid transferring a
Rust child's protection result to its observer. The reader reuses the existing
pinned Engine producer; strict configuration separately admits the allocation
managed-role template through its existing owner. The standalone
strict source snapshot now includes the Engine Cargo, libtest and facade inputs.
The new module/build-input list names **owners to reconcile**; prebuilt CRT,
Rust std, OS/CLR and provider entries are not claimed linked, loaded, inspected
or effectively protected.

The first complete role cohort had eight failures because the temporary strict
checkout lacked the newly read facade source; this was fixture setup, before
the intended policy assertions. Its source copy was repaired. Independent source
review then found a real candidate mismatch: the facade was wrongly allowed the
no-default-features mode. The bounded source correction made it KE-only,
added the opposite-mode negative, and included Cargo/selected source in the
captured/final-rechecked Engine roster. The final frozen Python checks passed:
**57** Windows role cases, **46** strict-policy cases, **50** product-admission
cases, the standalone strict entry, syntax compilation and whitespace check.
The controls include healthy rows, omission/crossing, wrong feature and false
native-evidence claims through the closed reader, facade source drift after a
captured snapshot, and false evidence refusal at `verify.py::admit_product`.
They execute no Engine image or Windows process.

The final read-only source review exposed a narrower standalone-binding gap:
with otherwise valid Engine TOML, `autolib=false` or an explicit `[lib]`
substitution could leave the implicit Cargo libtest row accepted by the selected
reader. The direct `autolib=false` control first failed because no refusal was
raised. The second bounded source repair rejects both substitutions, with the
healthy target retained. `verify.py::admit_product` separately checks the
Engine manifest against its exact dependency-policy SHA-256; this was not a
demonstrated product-admission bypass. The source correction remains necessary
for the direct/standalone B1 role claim.

Exact final source commands were:

```
python3 -B -m unittest scripts.tests.test_windows_release_roles -q
python3 -B -m unittest scripts.tests.test_strict_policy -q
python3 -B -m unittest scripts.tests.test_verify.ProductAdmissionTests -q
python3 -B scripts/check-strict.py
python3 -B -m py_compile scripts/check-strict.py scripts/tests/test_windows_release_roles.py scripts/tests/test_verify.py
git diff --check
```

All returned zero. The final raw Python logs are
`/tmp/nevrotick-b1-selected-{roles,strict-policy,product,standalone,syntax}-20261206-final.log`;
their SHA-256 values in that order are
`ca2b9185b12b9a9eef71a501109e860a3277b513218fb70810cc0f5d243a287a`,
`c0a6423620ca2adbf90fcfca680f8a071e7cd25d293cb8fd5cded88aae2f633b`,
`05077e3807d647a67ae2d1faf738752f6aac70d9dbe2eb326e5e7c3ba0cdb6d3`,
`b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984`
and the empty syntax log hash
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
The verified manifest/checker source hashes are respectively
`0d851d75f03018c362656386393638f085d2e7a97e8ed93b29b47482176d6400`
and `d88eb83ddfffbdd453d836969023abe80e90ea6acbca22209406d58c8cf66572`.
The earlier unsuffixed logs remain attributable to the pre-libtest-guard candidate;
they are superseded by these final checks.

This is a **partial B1 source binding**. The broader current image census still
needs separate owner reconciliation for the service fixture libtest executable,
MSIX lab `Inert.exe`, W11 prestart managed helpers, CNG peer compiler output,
UI native-test Add-Type host, the separate OS `conhost.exe` child of the Engine
native observer, and any further direct/generated payloads. Future
production UI, Engine, Broker, helper and updater composition remains planned.
Exact selected Cargo normal/build/dev/optional graph, C/assembly and prebuilt
object coverage, emitted and loaded module closure, artifact/PDB, effective
native role policy, signed/installed package and release evidence remain open
under B1–B5 and W11-W05/W11-W10. The changed manifest/checker invalidate exact
current-candidate and metric input bindings; closed Phase/Step and historical
Core policies were not rebound. Their recorded results remain attributable to
their old candidates. The coordinator owns any later current-candidate
readmission before dependent execution.

### B1 selected Engine hosted fixture repair — 6 December 2026

The exact `1635b3ec6f86b30f81d5cf4f2fa92f29e59c2a2c` push passed
Repository security but its [Rust product checks run](https://github.com/DavidOsipov/NevroTick/actions/runs/47572552680)
failed in the isolated hardening-policy step before Rust product execution.
The first failure was one error among 268 portable-analysis controls:
`test_equivalence_session_copies_complete_resolution_context` copied a fixed
older Engine source list into its synthetic checkout, omitting the newly bound
`lib.rs` and facade source. `portable-analysis.py::Session` correctly refused
the missing `lib.rs`; this was a test-fixture setup failure, not an Engine
behavioral failure or a relaxation of source admission.

The failing case was reproduced locally at the pushed commit. Its independent
literal copied-role fixture now includes both newly admitted Engine sources.
The same named case then passed, and the affected Python group passed **268/268** under
`python3 -X dev -Werror -B -m unittest -q scripts.tests.test_portable_analysis
scripts.tests.test_verify_service_analysis scripts.tests.test_service_journal_contracts`.
The hosted failure remains retained against `1635b3e`; the corrective candidate
needs its own hosted result. No Rust, Windows, native mitigation, package or
release qualification follows from the local fixture result.

### B1 service fixture libtest source child — 6 December 2026

This bounded CHECK-20/26 and W11-W05 child started from isolated source
`aff1b6319f306b9a3f5843fb2c63968ee12018d2`. The applicable stage owners were
`plan-code-change`, `security-build-deployment`, `evolve-data-contracts`,
`qa-contract-tests` and `qa-static-checks`. The independent expectation was one
closed, source-only role for the standalone fixture's Cargo `test --lib --no-run`
image, separate from the two laboratory SCM service executables. It must refuse
missing/crossed roles, disabled or substituted implicit library targets,
development-feature drift and false native-evidence claims before compiler work.

The new `windows_service_libtest_role` manifest section and strict reader bind
`src/lib.rs`, the exact release-test target/features, a paired 16-hex Cargo
output-path pattern, the `libtest-link` recipe and its owned fixture-test
activation. The normal/build service graph and development test graph remain
separate: `qualification.py::manifest_admission` requires the exact standalone
Cargo manifest, and `receive_graph` checks distinct normal/build and dev trees;
the new strict row checks only the selected implicit target and dev edges and
names other inputs to reconcile, not linked or loaded modules. The strict
standalone check captures, hashes and rechecks the service manifest, library
source and cross-link recipe. `verify.py::admit_product` reaches the same strict
reader. The actual cross-link consumer checks the role in root and copied source
before compiler dispatch; its existing Cargo JSON, linker output and PE/PDB
reader then bind the hash-suffixed executable to the checked role, which is
recorded as source-only in the new receipt. The libtest has no baseline C entry
and no SCM activation claim. Historical cross-link receipts retain their old
candidate scope.

The initial direct-reader RED failed because the new reader/section did not yet
exist. The first combined role cohort then failed before policy assertions in
temporary checkouts missing the newly read service sources; their copied-file
setup was repaired. Product admission's first run had one false failure: its
older Engine evidence mutation selected the new earlier libtest marker. The
test now mutates the Engine section explicitly. Independent review found a
real copied-source refusal: `qualification.py::source_identity` did not include
the cross-link recipe required by the new reader. A focused unmocked source-copy
control reproduced refusal with that recipe absent and admission after adding
it. The recipe is now in the sealed service identity and the portable analysis
equivalence-copy roster. Review also found TOML integer `0` could compare equal
to Boolean `false` in selected dev edges and the standalone fixed manifest.
The strict reader now checks exact selected edge types; the single fixed
manifest comparison in `qualification.py` checks exact types recursively.
Healthy and `0` controls passed. No production bypass or native effect was
observed from the setup/oracle faults or source-only controls. The final tests
exercise healthy, missing, crossed, malformed-version, feature and false-claim
rows, implicit-target and source-snapshot drift, strict/product readers,
the root/copied cross-link consumer, and mismatched Cargo JSON source, output
and PDB controls.

Final source-only checks on this worktree: `test_windows_release_roles` 61/61,
`test_service_cross_link` 37/37, `test_strict_policy` 46/46,
`test_verify.ProductAdmissionTests` 51/51, the two selected portable-analysis
copy tests 2/2, and `tools.windows-service-fixture.test_qualification` 36/36.
Standalone `check-strict.py`, parsing of ten changed Python sources and
`git diff --check` also passed. Raw logs are
`/tmp/nevrotick-b1-service-libtest-{roles,cross,strict,product,portable,qualification,standalone}-20261206-final.log`;
their SHA-256 values in that order are
`c729c15dc2a970e5d08e019b757c26c7becde4dfc612b51860a30a69e78e448b`,
`8de3f4350a5b10fe89627d7655ad40413917b66aede39825916c352170c22dfe`,
`043e663cff41632617840da1ad122f6cb1848e4396d5604e3b1dc64cae7913ff`,
`abfc619769ed681ee8c6b90f508b3cba4d14149878e5c810017591ef7039c6a8`,
`e87115c60e6932a6c6b9594f57279547a0b7c652cfe600716c662ed73f321389`,
`33501678d717a22869a2a158cfc7952ca5fef9f38a496e88acfebc445c2fdcb1`
and `b2414867b50784e676f83a31de213ad027e2c5a03ac72f22ff3745caf7105984`.
These are inert Python source/admission fixtures; no Cargo build or Windows
execution was performed.

This closes only the current service-libtest **source attribution** row. B1 still
needs MSIX lab `Inert.exe`, W11 prestart managed helpers, CNG peer compiler
output, UI native-test Add-Type host, the Engine observer's separate OS
`conhost.exe`, other direct/generated payloads, future product compositions and
the complete per-image/module graph. B2–B5, emitted/loaded module coverage,
actual native process policy, signed/installed MSIX and release qualification
remain open. The changed verification manifest/checker/recipe require exact
current-candidate readmission before dependent execution; closed metric policies
and historical receipts gain no current pass from this source child.

### B1 service libtest hosted fixture follow-up — 6 December 2026

The exact `dc8bd018c3b629e9f02ba6cc6491a0fde46b707d` push passed
[Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47575100978),
but its [Rust product checks run](https://github.com/DavidOsipov/NevroTick/actions/runs/47575101036)
failed in the isolated hardening-policy step before Rust execution. One of the
117 selected Core layout/Phase-Step controls errored: the synthetic complete
nine-receipt union identity omitted the newly admitted service-libtest source
roster, so the unchanged reader refused its owner-custody equality. The new
role was not a Core mutation result. The fixture now includes the same
`WINDOWS_SERVICE_LIBTEST_SOURCES` roster as the actual equivalence copier.
The analogous Engine equivalence copied-root fixture was also updated; its
focused healthy control passed. The affected configured Core-layout and
Phase-Step Python group passed **117/117** locally with `-X dev -Werror -B`.
This corrective source candidate still needs its own hosted result.

A separate local full Engine-analysis control run initially found **23 failing
subcases in six methods** of the historical Stock19 reader class. Its synthetic
physical fixtures assumed the live **854-input** product identity equalled an
older **840-input** candidate. The two Engine metric policies still pin that
older candidate, with campaigns closed; they were not rebound. The reader
controls now use an explicitly synthetic 840-entry identity and test-scoped
candidate pins. An unpatched public-route control proves that both historical
bindings refuse the live product before receipt read. The final isolated
Engine-analysis module passed **229/229** with `-X dev -Werror -B` (log
`/tmp/nevrotick-stock19-full-final-20261206.log`, SHA-256
`42e4267554b734fab9ab7b46267f5283ce2e84db360bed406841a00ca5dd07d9`).
This is test-reader coverage, not a current metric pass or verification of the
original historical receipt. A separate read-only local readback then found the
original 469,438-byte `stock19-successor-88e8590` terminal at its pinned SHA-256
`252dad6491f64cdc3effb6b0add5e5cdd3c0b9a30d52679b8e57d4c92734c64b`.
Its stored 840-entry source map independently matches the historical
`f7fc1049…` candidate, and `admit_current_stock19` accepted 79 pinned physical
members with each historical KE and source-policy binding. That is historical
packet readback only: the unpatched public routes still refuse the live product,
and no current mutation or coverage score follows. The first 23 failures remain
recorded as the reason for the portable fixture repair.

### B1 environment descendant-status test race — 6 December 2026

The exact `7d8f2aac9102806b1eafe4e1b338398edb7c72f0`
[Rust product run](https://github.com/DavidOsipov/NevroTick/actions/runs/47576232515)
failed in the first isolated environment-control cohort before the corrected
Phase/Step group or any Rust execution. Its 40-test group had one error:
`test_descendant_cannot_outlive_a_successful_leader` read `/proc/<pid>/stat`
after the descendant exited, and procfs raised `ProcessLookupError` (`ESRCH`)
instead of `FileNotFoundError`. The runner had already returned the required
outliving-descendant refusal and retired its owned process group. The exact
[Repository security run](https://github.com/DavidOsipov/NevroTick/actions/runs/47576232587)
passed.

The test now accepts both disappearance outcomes during that final status read;
it still rejects a live descendant and does not change runner cleanup or
product behavior. The focused healthy/outliving controls passed **2/2** and
the complete environment suite passed **40/40** both directly and under the
workflow's isolated `bwrap`/`prlimit` lane. The next exact-candidate hosted Rust
result remains required; the failed and cancelled earlier runs supply no pass.

### B1 ScmFixture Inert application source child — 6 December 2026

This finite CHECK-20/26, W11-W05/W11-W10 child starts from the isolated
`7d8f2aac` source after the local source-roster repair; that push's hosted Rust
run later stopped on the separate environment-test race above. `plan-code-change` and
`security-build-deployment` bound the role; `evolve-data-contracts`,
`qa-contract-tests` and `qa-static-checks` own its exact declaration and
independent source controls. The expected result is one closed **source-only**
ScmFixture application role, separate from both disabled SCM services and the
older ArtworkLab launcher. No product package or service activation is added.

The source row names the baseline `inert.c` entry, its two admission headers,
the separately compiled `inert_v3.c` body, the ScmFixture manifest's hidden
medium-integrity application, the bounded `prepare_payload.py` image read and
`check_package.py` package member. The x86-64 baseline is only the preentry
CPUID/XCR0 probe; the application continues only after v3 admission, and this
source row does not lower OD-07's final-product x86-64-v3 requirement. The
strict reader checks selected C/manifest/stager/member declaration shapes,
including Content Enforcement and both Disabled service extensions. It does
not establish the full package reader's behavior or emitted-member equality;
the existing package reader and actual artifact gates own those observations.
The source checker also rejects a second direct write to `payload["Inert.exe"]`
and a changed staging call. It checks only the current pinned bytes and selected
shapes: an arbitrary repinned Python edit, including alias or `update` writes,
needs fresh source review and real stager/reader behavioral controls. It is no
general dataflow or image-byte preservation proof. Its seven source pins reject
an omitted, crossed, substituted or changed input at strict and product admission
boundary. At that checkpoint, the stager accepted a supplied image only against
the caller's exact SHA-256 and retained its bytes in the private payload. That
digest does
**not** establish which C sources produced the image. The historical
`build-r4.sh` is named by SHA-256 in the W11 task, but the script and exact
compiler/link arguments are unavailable in this checkout. Clang 18.1.3,
separate baseline/v3 objects, the two native-library hashes and the 4,096-byte
PE remain historical evidence for their recorded candidate. The role records
the current build recipe and source-to-image proof as open rather than
transferring those receipts to this source revision.

Budget: one isolated Python cohort of the affected strict, role, product,
stager and hosted step-4 copied-source controls; one combined-candidate rerun
and an independent source review. The observed repairs were the copied-source
roster, diagnostic-precedence test and later-overwrite source guard; no further
source expansion belongs to this child. Healthy
source/staging and crossed/omitted/repinned route, false-qualification,
wrong-image-pin and post-snapshot drift controls are required. Any held
historical Engine metric assertion remains a separate reported failure; do not
rebind closed metric policy to make this source child pass. Exact emitted PE,
source-to-image build, unsigned/signed MSIX membership, installed activation,
effective native role policy and release qualification remain with B1–B5 and
W11-W05/W11-W10. The remaining B1 image roster stays open.

**Source checkpoint in the isolated worktree and combined candidate:** the new role's four focused
controls pass, including repinned C/manifest/stager/reader route changes and
false native evidence; a repinned later Inert overwrite is refused. The actual
stager's wrong-Inert-pin refusal and healthy
payload/manifest neighbor pass; the actual package reader refuses a re-sealed
archive with crossed Inert bytes beside a healthy package. The strict standalone
reader, syntax compilation and whitespace check pass. The first combined
role/strict/product cohort had one diagnostic-precedence assertion failure:
the new Inert source pin refused a mutated event-resource reader before the old
event diagnostic. The corrected test checks the event reader directly and the
earlier standalone refusal. The complete integrated role/strict/product cohort
then passed **162/162**.

The first 268-test portable-analysis group found one synthetic copied-source
fixture missing the new C inputs. After the literal roster repair, the combined
candidate passed **268/268**. The hosted step-4 Core-layout/Phase-Step group
passed **117/117** locally, and the separate Stock19 test-only correction brought
the full Engine-analysis module to **229/229** without rebinding a metric policy.
The environment suite passed **40/40**; actual stager and package-reader suites
passed **20/20** and **33/33**. Standalone strict admission also passed. These
seven disjoint groups total **869/869** locally on the integrated worktree.
Independent source review found no remaining material issue within this
source-only claim; the structural C/AST checks prove no gate behavior or binary
provenance. No Rust build, Windows image, package signing, installation or
native policy ran in the local checkpoint. The exact signed `7142245` candidate
subsequently passed [hosted Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47578438910)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47578438925).
The Rust job log binds that SHA and records the configured portable product,
explicit KE, optimized Engine and Windows-platform lanes as passed. The
PR41-only inert service job was skipped on this main push, so it supplies no
separate fixture result. These hosted checks do not qualify a later source
candidate, the emitted Inert image or native/package policy.

### B1 W11 pre-start installed-identity source child — 6 December 2026

The next finite CHECK-20/26 and W11-W05 source slice binds the existing
`prestart_observer_child.cs` launch, `observe_installed_identity.ps1` entry,
`installed_identity.psm1` import and named `prestart_image_path.dll` load to a
closed four-file source roster. The intended `prestart_image_path.cs` is pinned
as source, with no current compiler argv or source-to-DLL proof. The observer
requires `Environment.SystemDirectory`'s Windows PowerShell path and checks the
three sibling inputs before its `CreateProcessW` call; the entry imports the
module, and the module uses the named precompiled helper. The strict reader
checks selected source fragments and exact bounded bytes. This is one
**source-only** role, separate from the deployment guardian, owner, watchdog,
access parent and the final image/module roster. A changed source pin needs
fresh route review and actual receiving/loaded-byte evidence. A repinned edit
can preserve the selected fragments while changing active behavior. These text
checks are neither C#/PowerShell semantic parsing nor a build or load
observation.

The role's `source-attribution-only` status leaves emitted helper DLL bytes,
actual loaded modules, effective Windows policy, installed package membership,
signed distribution and native activation open under B1–B5 and W11-W05/W11-W10.
No runtime exception, package qualification or host mitigation result is
inferred from this row. The fixed OS host is identified by its source path
guard; this does not pin a particular installed Windows image.

The finite verification exit for this child is healthy, omitted, crossed,
wrong-type, false-qualification, repinned selected-fragment and post-snapshot drift
controls, plus strict, copied-source and product admission through their actual
readers. Its code and checks remain source-only; the broader native and
complete-MSIX holds stay with their existing owners.

**Isolated source checkpoint:** four focused identity-role controls pass, and
the current checkout passes direct `read_configuration` admission. The
configured step-4 portable group passed **268/268** after adding the four
sources to a synthetic copied-root fixture; the Core-layout/Phase-Step group
passed **117/117**. The affected role/strict controls passed **115/115**,
product verification controls passed **231/231** using their normal discovery
path, and the real-product Engine equivalence copied-root control passed
**1/1**. These disjoint selections total **732/732** Python cases. The first
combined role/product command was incomplete: one service fixture omitted the
new files, and invoking `test_verify` by module name caused sibling-import
setup errors. Both setup causes were corrected before the listed passes. The
selected source route and exact pins were checked; no PowerShell/C# compiler,
emitted DLL, native Windows child or package was executed by this child.

### B1 ScmFixture Inert WSL static recipe — 6 December 2026

The current `build_inert.py` binds the four C sources, selected Clang/LLD,
Microsoft link libraries, fixed compiler/link commands and a private copy of
the pinned PE reader. It compiles the baseline entry separately from the v3
body, links one unsigned `Inert.exe`, checks the matching PDB, entry, imports,
static mitigation declarations and object/linked ISA, then publishes a fresh
private output without replacing an occupied slot. The strict Inert source
role now pins this recipe alongside its existing C and package routes; that
role still grants only source attribution. The historical `build-r4.sh` and
its earlier PE are not reconstructed by the new recipe.

**Current WSL feasibility receipt:** `python3 -I -B
tools/windows-service-fixture/msix/build_inert.py --output
/home/david_osipov/.local/share/nevrotick/b1-inert-build-20261206/main-final`
completed seven selected commands with exit zero. The retained `receipt.json`
hashes to `9276717d5c86d37ce8f19c853c072b2ea4600bb467ecf04d47aaf915b4ef6def`;
its 4,096-byte PE hashes to
`b569bb30d237708b49b22b96a0fd620965a21fa582b1e9c2d5e87bdae1b55a38`,
and its 90,112-byte PDB hashes to
`488470ce198907eac8f9a7bdf3cbe4887e8d7ddd7c86af329782175816abcdb3`.
The receipt records isolated Python, exact source/tool input hashes, final
artifact hashes and `native_execution=false`. Ten focused Python controls
pass; the PE/PDB and static ISA observations are bound to this private build
path. No Windows process or MSIX package was produced by this command.
The recipe reads the current pinned xwin splat and inventory under `/mnt/c`;
their loss or change after a Windows reinstall stops a rerun until those
inputs are reacquired and admitted. This receipt grants no portable toolchain
availability claim.

This is **static feasibility, not final B1/B2 hardening acceptance**. The
selected xwin splat lacks the PDB referenced by `libcmt.lib`; the exact link
suppresses LNK4099 while retaining `/WX` for other warnings. A fully
warning-fatal build still needs the exact CRT companion PDB inputs. The
original image declared dependent-load flags `0xA00`; its sole observed
direct import was `kernel32.dll`. The following B2 source child selects
and statically reads back an exact `0x800` Inert profile. Pre-CRT
stack-cookie behavior, complete loaded modules, effective native mitigation,
package membership, signed installation and release remain open under B1–B5,
W11-W05/W11-W10 and CHECK-20/26. The tool retires its launched process group;
it does not establish custody over a tool descendant that creates a new
session. Re-enter final image acceptance only after those independent gates.

### B2 Inert System32 only static profile — 6 December 2026

The identified Inert C image has one observed direct import, `kernel32.dll`,
and no delay imports. Hardening §6.3 requires System32-only static-import
search when the actual dependency closure permits it. The common
`scripts/windows_pe.py` reader now has two closed exact profiles: existing
callers retain the default `0xA00`; only the Inert recipe selects
`system32-only`, requiring `0x800` in both bounded PE readback and
matching PE/PDB admission. Unknown profiles, a weaker or crossed flag, and
incomplete image/PDB structures refuse. The recipe links
`/dependentloadflag:0x800` and independently checks the emitted flag,
sole direct import and no pre-entry TLS or delay import before publishing its
private WSL output. The strict Inert role rebinds the exact recipe bytes;
the recipe pins and privately copies the changed reader bytes.

**Isolated WSL source candidate:** the recipe completed seven fixed commands
from the `9fcc687` source plus this B2 patch, publishing
`/home/david_osipov/.local/share/nevrotick/b2-inert-build-20261206/final-800b`
without native execution. Its `receipt.json` SHA-256 is
`753836f4c314eec87c65b97aa6d7d0d3448c32ab5295404e2f1c07093ac82812`.
The 4,096-byte PE SHA-256 is
`7c0f933c2be9b672630dec7f6eb79ac268107cbdc5c9f78a70e8043dafe36ee3`;
the 90,112-byte matching PDB SHA-256 is
`c346b2ab7238cdf184db654687bf8785761a50ea0b0c9b6a9fda213538dd1951`.
Independent LLVM text readback reports `DependentLoadFlags: 0x800` and
`KERNEL32.dll`; the bounded PE reader reports AMD64/PE32+, CFG and strict
CET declarations, relocations, one direct import, zero delay imports and the
matching CodeView/PDB identity. The 26 reader and 10 recipe controls passed,
including exact-profile crossings and default-`0xA00` preservation.

This finishes only the Inert **source/static-profile child**. The selected
link still suppresses LNK4099 for missing CRT PDB data; full warning-fatal
emission, complete legitimate/delayed/explicit runtime module closure,
final package bytes, effective native policy and signed installed operation
remain open. The common reader's byte change invalidates any exact-source
receipt that included it; prior results remain bound to their original
candidates, and current product/metric admission requires its normal source
reconciliation. Other executable roles continue to require `0xA00` until
their own justified profile is selected. No Windows native action or hold lift
follows from this WSL result.

### B1 ScmFixture Inert receipt-to-payload handoff — 6 December 2026

The later B2 recipe makes a source-bound static PE/PDB receipt available. The
ScmFixture payload stager previously accepted any bounded `Inert.exe` when its
caller supplied the matching image SHA-256. That image pin alone did not tie
the staged bytes to the current C/recipe source. This CHECK-20/26,
W11-W05/W11-W10 source slice makes the adjacent build receipt and its
independently selected SHA-256 mandatory for the ScmFixture route. Before any
payload publication, the stager holds the private build directory, reads its
single-link `receipt.json`, `Inert.exe` and `Inert.pdb`, checks the selected
source/recipe/PE-reader pins, exact receipt profile and command/artifact
rosters, then rechecks the held pair's digest, size, CodeView/PDB identity,
System32-only declarations and the receipt's recorded ISA shape. The image's
caller pin must also agree. The strict source role now requires the mandatory
receipt option and the one receipt-consuming Inert assignment. The separate
historical ArtworkLab Inert mode retains its fixed old digest and scope.

The retained B2 receipt
`753836f4c314eec87c65b97aa6d7d0d3448c32ab5295404e2f1c07093ac82812`
admitted its recorded 4,096-byte image through the new static reader against
the literal image digest above. This checks current reader compatibility with
those private bytes; the caller-provided pin is not an authentication source.
The updated self-contained stager controls passed 25/25, including a
repinned false source claim, wrong image hash, changed image with a matching
new caller hash, receipt tamper, crossed PDB, missing receipt option and
restored healthy neighbors. Fresh review found that a Boolean `log_bytes`
could equal a zero-length integer log; exact integer admission and a repinned
Boolean refusal/healthy-restoration control repaired that narrow parser defect
before freeze. The affected ArtworkLab, release-role and strict
policy suites passed 37/37, 78/78 and 47/47; standalone strict admission
passed. These are portable source/fixture results on the staged candidate.

The build receipt records a selected WSL feasibility run with LNK4099 still
suppressed. The stager does not independently execute compiler commands,
reinspect object/map/log bytes or authenticate a newly supplied receipt.
Package readback checks authored
members against the staged input set; it does not independently prove the
build receipt's provenance. Complete warning-fatal output, loaded modules,
signed package membership, installed activation, effective native policy and
release qualification remain open under B1–B5 and W11-W05/W11-W10. No native
Windows operation or hold lift follows from this handoff.

#### Inert build-receipt command and tool reconciliation — 6 December 2026

The former ScmFixture stager accepted the selected receipt digest and command
labels while allowing arbitrary nonempty command arguments. Exchanging the
baseline and v3 compiler vectors and supplying the recomputed receipt hash
still published the payload through its actual CLI. The repaired stager
compares all seven recorded compiler, linker and inspection vectors with the
fixed recipe. It also checks the eleven selected tool/library pins, the xwin
library root from the pinned configuration, recorded Python invocation and
five typed limit fields. It interprets historical paths as receipt text, so
staging need not reopen the isolated build checkout or tool paths.

The repaired CLI refused the crossed commands before creating a payload and
accepted the restored healthy receipt. Independent readback admitted retained
B2 receipt `753836f4c314eec87c65b97aa6d7d0d3448c32ab5295404e2f1c07093ac82812`
and returned the recorded 4,096-byte PE
`7c0f933c2be9b672630dec7f6eb79ac268107cbdc5c9f78a70e8043dafe36ee3`
with its matching PDB. The retained recipe digest is unchanged. Selected
Python checks passed 27 ScmFixture stager, 37 ArtworkLab stager, 33 package
reader, 10 Inert builder and 8 affected release-role controls. Strict
bootstrap admission passed with the rebound source role. Stager SHA-256 is
`e204e6aa01c804ac832a66521b098ada908696f1894706310b3a2aac409f9b4b` and
stager controls SHA-256 is
`f941b436e5efc0a329586790d0eca6b072c85116e365a522d7a7891ab5d8793e`.

The receipt check establishes consistency of the selected static build
profile. The historical compiler and non-staged logs, objects and linker map
were not executed or independently read from that receipt. Exact signed
membership, installed activation, loaded modules, effective policy and the
warning-fatal build remain open under the existing B1–B5 and W11 owners.

#### Guarded service handoff for fresh ScmFixture staging — 6 December 2026

The [selected S0.6 per-role profile](../docs/plans/windows-msix-store.md#v3-admission-at-activation)
requires the baseline gate for both fixed service entry points. The fresh
staging CLI used the historical role reader's default and published both
images when the selected receipt lacked guard evidence. The downstream
MakeAppx input set and archive reader bind payload bytes. They receive no role
map or entry-object evidence. The stager now selects the existing guarded
reader before publication. Its direct-reader default remains available for
retained evidence.

The actual CLI regression supplied a correct pin for an export with both
guard records removed. The earlier CLI exited 0 and published. The repaired
CLI exits 1 for the expected guard refusal, leaves no payload and accepts
the restored guarded receipt, both PE/PDB pairs, both maps and the shared
entry object. Focused ScmFixture (28) and ArtworkLab (37) controls passed.
The stager SHA-256 is
`a8f7a49c0240fd0e516611c74f5d6f11c306d5cbf25274041ef184824ea65b97` and its
tests SHA-256 is `4f7257d2ad55712400fbc701a7946ec02f6de83efd03d66e6532f4efff965fc1`.

An actual WSL pack-input staging run used the retained guarded two-role link
export, the B2 Inert build and the six admitted SDK files. Independent readback
matched all seven authored files and six SDK inputs. The private record in
`~/.local/share/nevrotick/w11-guarded-retained-pack-inputs-20261206.t9zyuugs/`
includes `handoff-readback.json` (SHA-256
`894faa841fb82bcc6ccfd89036612c45baf65a55cfd73ddd5ebff3edcd142302`). Its
input-set SHA-256 is `6c58f991bb2af62597629a1369135f2a290924c73945922593a27cf7946d2ac7`.
The service binaries retain their original source binding. W11-W10 still owns
current-candidate role linking, MakeAppx and archive readback before signed
installation, effective protections and release qualification. No Windows
process ran during this staging check.

#### Current guarded ScmFixture link and pack inputs — 6 December 2026

W11-W05/W11-W10, S0.6 and CHECK-19/20/26. The configured offline WSL lane
bound staged tree `ffa66274de3c764e9c89df49e7623cadeace9e4a` and 1,830 source
inputs with digest
`aa3e7c8c822c36e5105748bfd1992005ac6234cb4feb873d05164f7cc8aa9060`.
The graph, privilege checkpoint and guarded link passed all 6, 12 and 4
commands, respectively. The ordinary and optimized modes each passed 100
Windows-platform and 227 service-fixture cases. Windows platform passed 37
doctests. The journal parent cases launched their internal worker separately
from the ordinary fixture roster.

Independent readback reconciled all source hashes, command and index
bookends, both PE/PDB pairs, both entry maps, the shared entry object and
the two LLVM reports. Both 226,304-byte AMD64 console images declare `0xA00`
dependent-load flags. The map identifies the baseline entry and original
CRT for each role. Both images also declare a TLS callback table. Actual
pre-entry module and callback behavior remains a separate native checkpoint.
The run passed the configured 4 GiB free-space and 1 GiB available-memory
checks. The owned scratch was retired after terminal receipt and artifact
readback.

| Configured receipt | SHA-256 |
| --- | --- |
| `w11-scmfixture-guarded-graph-20261206.json` | `1bf3277cada77ba2d061735cbc17c646d0a3891bc2f6bf18ac1621f292aebb0a` |
| `w11-scmfixture-guarded-checkpoint-20261206.json` | `808bc2fc22b6f01ab041148cc0e8594cb16928d258d0baedd0da1b1e03dcc0e3` |
| `cross-w11-scmfixture-guarded-link-20261206.json` | `9318095f788666b282b509948ce77f8ba91cccb26064a6f32cdc470abe7e6cf5` |

The fresh outputs supplied both service binaries to the existing stager.
The B2 Inert image retains its scoped static build evidence and warning
exception. The seven authored files and six pinned SDK inputs matched their
independent digests and the manifest check passed. The input set is
`~/.local/share/nevrotick/w11-scmfixture-current-20261206.0_vi9b1r/pack-inputs/input-set.json`,
SHA-256 `ffc69d1c7e65fb0c516527a1ea1c93ca840753f57b43f1aff8dd77362473d338`.
The sibling `pack-input-readback.json` has SHA-256
`ffb9f49c948bd8da17533431aa905ca5b34c7437581aa8e934285a461d635a93`.
This documentation follows the frozen link epoch. The exact pack-input set
is ready for a separately admitted MakeAppx invocation and independent
archive readback. Signing, installed behavior, warning-fatal Inert build
and complete product package qualification remain open.

#### Exact ScmFixture pre-CRT entry readback — 6 December 2026

B1/B3, CHECK-19/20/26. For the two exact guarded images above, the TLS directory
points to RVA `0x2ef60`. The first eight-byte table slot is zero, which
terminates the array. One `DIR64` relocation covers the table address field at
RVA `0x2ea78`, and none overlaps the null slot. The maps attribute the table
to `msvcrt:tlssup.obj`. Thus the two executables have zero local loader TLS
callbacks. The separate CRT TLS getters are on the `mainCRTStartup` path.
[Microsoft PE TLS directory](https://learn.microsoft.com/windows/win32/debug/pe-format#the-tls-directory)

The two emitted 162-byte entry bodies are identical, SHA-256
`b85101eef98d300257409e23065f18f003ac220d7bb31caefbdfabf1073365ff`.
Reversing the five exact REL32 fixups matches the shared COFF object's text.
The linked guard checks CPUID availability and the required masks before
executing `XGETBV`, then checks XCR0 before the direct `mainCRTStartup` edge.
Every failed predicate bypasses the CRT and reaches `kernel32.dll!ExitProcess`
with status 50. The independent object and linked unwind readbacks show no
stack-cookie or exception-handler helper reference in the pre-CRT gate. Pinned
LLVM logs and command vectors under
`~/.local/share/nevrotick/w11-service-precrt-readback-20261206.l_6jot_1/`
are bound by `commands.json` SHA-256
`8575120dee1951fcf411b50b8496c5229e9780f9bd53b0062fe66977d77e0d1d`.
The first isolated inspection refused before decoding because its environment
omitted the pinned LLVM library path. Repeating with that read-only path passed.

Each image's 26 direct import descriptors and 110 symbol rows match its own
retained 30 November guarded link in order. Twenty-two entries are API-set
contracts. The other declared names are `kernel32.dll`, `advapi32.dll`,
`ntdll.dll` and `vcruntime140.dll`. The independent `imports.json` under
`~/.local/share/nevrotick/w11-service-import-readback-20261206.w9pz9q9g/`
has SHA-256 `b8cd2ce4dbc9f6e3b3041f88c128a5c1c002fcd4c77dfc204881c18fa0067171`.
Require actual module resolution and backing identity, initializer behavior,
cold CPU/OS refusal and installed SCM activation under the selected profiles.
VC runtime delivery retains its existing owner decision. [Windows API sets](https://learn.microsoft.com/windows/win32/apiindex/windows-apisets)

#### Inert warning-fatal link with the original type-server PDB — 6 December 2026

The retained Microsoft CRT acquisition pins the 65,954,407-byte Desktop
payload SHA-256 `b86f502f4092c11af0c99de3e1b535da17d0116af07e8b18dfec58e0b514485c`.
The exact reacquisition supplied the previously admitted member
`Contents/VC/Tools/MSVC/14.51.36231/lib/x64/libcmt.amd64.pdb`, SHA-256
`b9a941afdf078e9caeb04fdfc7fafbea16404e9fd2aee349d71515d5a9af9885`.
The private 323,584-byte companion is retained under
`~/.local/share/nevrotick/inert-crt-symbols/`. The download archive was retired
after verification and extraction.

An isolated two-arm link kept the retained B2 Inert objects, the pinned
`libcmt` and `kernel32` libraries, `/WX`, and the `0x800` dependent-load
profile. With warning suppression removed, LLD refused the missing companion
with LNK4099. Supplying the exact PDB beside the copied `libcmt.lib` yielded
exit zero and an empty linker log. Independent readback checks the matching
program PE/PDB, the sole `kernel32.dll` import and empty pre-entry TLS. Both
arms and command vectors are in the private
`w11-inert-warning-fatal-discriminator-20261206.21utddbn/comparison.json`,
SHA-256 `89b7e8440e12540df514e351af3a4489409f6605b60df396515746d59e5729b7`.
This comparison used the original object bytes. Native and installed policy
qualification retain their existing gates.

The maintained Inert builder now admits the companion as its nineteenth
input, verifies the private CRT copies at link admission and final readback,
then retires them before publication. The independent stager checks the
companion pin and the complete warning-fatal link vector. Missing and crossed
PDB pins, reintroduced suppression and copied input drift refuse. The strict
source role binds the new recipe and receiving bytes.

The actual seven-command recipe passed in the network-isolated WSL namespace.
The linker log was empty, and the independent reader matched the 4,096-byte
PE and 368,640-byte PDB at the `0x800` System32-only profile. The new image was
staged with the same separately verified guarded service exports and six SDK
inputs. Independent readback matched all 13 staged files and the manifest.

| File under `~/.local/share/nevrotick/w11-b2-inert-warning-fatal-20261206.KnJk7inQ/` | SHA-256 |
| --- | --- |
| `inert/receipt.json` | `df5b1f9868bdad3b7332ad1588e6ee105a0dce0d45e3ce29a384636117d324b1` |
| `inert/Inert.exe` | `872fe91e88cd482a7c0dee3100f5ad7fa83a12b0dcd19f88579b8d099b434c34` |
| `inert/Inert.pdb` | `c33528351b94f7ede07b826b4209bcf5c038f0440d39c76e50fbcd2956f852db` |
| `pack-inputs/input-set.json` | `7ad48065336f8d6f691d865112de4f032b0c019f93bbe67a856aadae53b52055` |
| `pack-input-readback.json` | `770e2b976b79ee12e84a96c9df00c95ccf1805e1f88236010d4d3faaeb23904b` |

The rebuilt Inert and new input set supersede the earlier B2 pack-input
selection. The earlier PE/PDB and pack inputs retain their original bindings.
The guarded service and SDK inputs retain their verified byte identities.
MakeAppx, signing, runtime module closure and installed qualification remain
open. The bytes were built and staged in WSL.

#### PE pre-entry TLS index admission — 6 December 2026

The shared WSL reader formerly checked the callback pointer and its empty
slot through base relocation without checking the writable location where
Windows stores the TLS index. Both the service and UI pre-entry readers now
require a complete index DWORD in one writable mapped section, within its
declared virtual extent. The index storage must be separate from the TLS
directory and any callback terminator. The reader requires one exact
`DIR64` relocation for the address-of-index field and retains the existing
callback relocation checks. [Microsoft PE TLS directory](https://learn.microsoft.com/windows/win32/debug/pe-format#the-tls-directory)

Ten in-memory malformed cases passed the predecessor and refused at their
intended index checks after the repair. The healthy zero-filled index,
no-TLS and empty-callback cases retained acceptance. All 28 focused PE
controls passed. Exact public-reader replay admitted both fresh guarded
ScmFixture service exports and the retained 30 November guarded Slint
export. The service index is file-backed. Slint places its index in the
zero-filled tail of `.data`, so file-backed index storage would reject a
healthy image. The returned pre-entry record shape stays the same.

The warning-fatal Inert recipe bound the updated PE reader and passed all
seven WSL commands. Its TLS directory remains absent. The maintained stager
accepted that output and read back the seven authored and six SDK files with
the same guarded service pair. The updated input set under
`~/.local/share/nevrotick/w11-tls-index-inert-20261206.qe5WZEJd/pack-inputs/input-set.json`
has SHA-256 `01f724e0fc42828ef751a2ecd187ea8e43adc800f4ad51978047585807740baa`.
The build receipt SHA-256 is
`920d225a7c08ebd158f36d954ec0cd076c34642ad120a140cf15154db6ba5e1d` and the
sibling `readback.json` SHA-256 is
`245c1cefd172ba7db05ddf0c0486e0e9b7c94bee4480c83606472e6320692e61`.
The pre-entry observations remain static. The admitted native MakeAppx
invocation, actual loader initialization and installed startup still need
their own evidence.

#### Linked CRT TLS index readback — 6 December 2026

The earlier PE check accepted a TLS address-of-index that pointed to a
neighboring writable DWORD while the guarded linker map still identified the
CRT's original `_tls_index`. The linked UI and service readers now require
one exact `_tls_index` public, matching the image address and section offset,
from the `msvcrt` `tlssup.obj` member. The mapless service structural reader,
images without TLS, and the public pre-entry record shape retain their
existing contracts. [Microsoft's PE TLS directory](https://learn.microsoft.com/windows/win32/debug/pe-format#the-tls-directory)
defines the address where the loader writes the TLS index.

The healthy synthetic cases and the neighboring-DWORD refusal run through
both linked public readers. A separate read-only replay admitted the retained
guarded Slint UI, Engine and Broker PE/map pairs against their original
pinned artifact digests and refused that same in-memory pointer change for
each pair. The replay checked that all previously published pre-entry fields
remained identical. Its raw JSON log is
`~/.local/share/nevrotick/linked-tls-index-20261206.ATEjYzYO/artifact-readback.log`,
SHA-256 `78e56c15fecdcdee300453aeb06d4c313d728923831c9ac15ec576f32911ceb3`.
The corrected reader hashes to
`7101d57ee2a349355d5d24c9f0cbd5c4de26d53ecf8a6e2968bd62793ecc6a59`.

The staged-index snapshot plus this four-file source repair passed these
selected isolated WSL suites with no skips: PE 29, Inert builder 11, service
cross-link 42, payload staging 28, artwork staging 37 and MSIX handoff 13,
for **160/160**. Logs are named `windows-pe.log`, `inert-builder.log`,
`service-cross-link.log`, `prepare-payload.log`, `prepare-artwork.log` and
`verify-msix.log` under the same private evidence directory. The first
builder and cross-link invocations stopped at test import because the
isolated namespace had no home-directory lookup; binding public account
records read-only fixed that setup. The first Inert build invocation stopped
before Python because its read-only root lacked a `/repo` mountpoint; the
corrected mount used the existing checkout path.
The source-only strict workspace gate passed on the current candidate;
`strict-current.json` in the same evidence directory hashes to
`05c8b2b35581ce9b8450d9ba2cdcb1759fafc2ed1eda57814a5ade201d0fbf57`.
The verification manifest's new Inert recipe pin matches the actual recipe
bytes. Its changed manifest bytes invalidate earlier complete portable
verification receipts for the present candidate; those receipts retain credit
only for their original tested tree.
The four exact MSIX Inert source-role controls also passed from the complete
staged snapshot; `release-inert-role.log` in the same evidence directory has
SHA-256 `9451b320e7db2d3b429f05d82384e161157687d03204b534d16576b9a9c6e234`.

The warning-fatal WSL Inert recipe then completed its seven selected
commands with exit zero. The new static-only receipt at
`~/.local/share/nevrotick/w11-linked-tls-inert-20261206.xmP2QB4J/inert/receipt.json`
has SHA-256
`1aacc77aab1905ee7ba25143954dfaac35311526514c551e1de6a94d1860b5b4`.
The new unsigned `Inert.exe` hashes to
`c0ada8fe0023a40a5cb59afc14c7da4a09c06a4950da14618841052151df31ee`;
its PDB hashes to
`40c50e0271d5ad7efc048e682ad2461aef9fdb90ae1a4809ad76e3229698fd78`.
The maintained stager accepted that receipt, the unchanged guarded service
pair and six pinned SDK files. Independent readback matched all seven payload
and six SDK hashes; the fresh `pack-inputs/input-set.json` hashes to
`f11741a598e19ffb0d4a68f6dfbe1ea60a52d84eba87141e541e7f387a182f7f`.
This refresh is WSL static/package-input evidence. MakeAppx, actual loader
behavior, installed service startup, signing and release remain open under
their existing native and package owners.

#### Guarded ScmFixture archive build readback — 7 December 2026

The [unsigned fixture reader](../tools/windows-service-fixture/msix/check_package.py)
now has an explicit [guarded-build profile](../tools/windows-service-fixture/README.md#read-back-a-freshly-packed-unsigned-guarded-scmfixture).
It first checks the independently pinned archive and authored payload. It then
matches both archived service images against their selected guarded PE/PDB
exports, linker maps and entry object, and matches the archived Inert
launcher against its selected static build receipt and PE/PDB. The report
records the two receipt digests. The inputs can originate from separate
builds. The signed and event-resource fixture profiles retain their separate
checks.

The isolated WSL suite passed 345 portable MSIX tests. Its guarded controls
refused incomplete options, missing baseline evidence, a wrong Inert receipt,
and crossed or replaced members even after the archive and authored inputs
were repinned. The two new tests first reached the previous CLI and failed
because that profile was absent. The strict bootstrap check, ten focused
release-role controls and the product export source-binding control passed.
The initial broad release-role selection reached its 58-second wall bound
and remains incomplete. The affected copied-context portable-analysis
control passed in a private Linux scratch mount after the initial paths
refused on free space and external-path admission. The fixture's isolated
test setup required a private home and its own process filesystem for the
existing held-file reader.

The new CLI also passed on a synthetic ZIP envelope assembled from the
exact retained pack inputs above, including the three emitted images.
It independently rechecked the original service link receipt
`9318095f788666b282b509948ce77f8ba91cccb26064a6f32cdc470abe7e6cf5` and
Inert build receipt
`1aacc77aab1905ee7ba25143954dfaac35311526514c551e1de6a94d1860b5b4`.
The readback under
`~/.local/share/nevrotick/guarded-archive-evidence-20261207.ZrsA7o4s/readback.json`
has SHA-256 `91cd5fff4deba0afaf5097b6583b7be3c377bf6d9d7cf2a3c7905ea2cc912259`.
Use the same profile on the exact output of a separately admitted MakeAppx
run. Native packing, Windows loader behavior, signing, installed startup and
complete package qualification remain open.

#### Refresh the ScmFixture Inert reader after PR #47 — 10 December 2026

W11-W05/W11-W10 and CHECK-18/26. The configured Inert builder on `020f6b2`
stopped at the PE reader pin before launching a compiler or creating output.
The builder and its verification-manifest row now bind the PE reader that
contains PR #47's guarded-entry relocation checks. The C sources, compiler
vectors, warning-fatal link and exact `0x800` dependent-load profile keep
their existing bindings.

The corrected recipe passed seven commands in read-only, network-isolated
WSL. Its link log was empty. The receipt records the matching 4,096-byte
PE and 368,640-byte PDB, one direct `kernel32.dll` import and no TLS callback
table. The actual stager refused the exact earlier Inert receipt before
publication with `Inert C, recipe or PE-reader source pin differs.`. It
accepted the fresh receipt with both retained guarded service exports and
the six pinned SDK files. Independent readback matched all 13 staged files
and confirmed the two disabled `localService` declarations.

The builder, payload, archive, role and PE controls passed 112/112. The
configured strict workspace check passed after adding its admitted Rustup
and tool binaries to the read-only namespace. The two setup refusals remain
in the original strict logs. The current scope is static pack inputs, with
the service images selected under their original joined link receipt. A
rebound source tree requires its own full link qualification if the receipt
is used to qualify that tree.

| File under `resume-pr47-20261210.xUHU9wtG/scm-inert-reader-20261210/run/` | SHA-256 |
| --- | --- |
| `original-refusal.log` | `128583ea9ee0cee44b3f5b81506277c20eb9a7e0e7c10f68b77d13c55d7bd763` |
| `inert/receipt.json` | `9ad195e9f17933fc3537876cf6fa7f8dbe2979871976defd460d97e1044deb19` |
| `pack-inputs/input-set.json` | `a081f6ab1ca15967ee7f7d8620d0293716be39653d1f37bb43eb516a5d6f3455` |
| `pack-input-readback.json` | `bb383b4d02939055623b0d5e6f72654f8a028c8293f754193a16d7c939a4cace` |
| `strict-admitted.json` | `6dde507626463cad3e0059100786aa1c270f5e7e04f92171da593e9aa371a673` |

The existing offline MakeAppx owner needs current native admission before
packing these inputs. Keep the exact input-set pin and read the emitted
archive against the original build receipts. Native loader, signing,
installed behavior and release remain separate requirements.

### B1 W11 rendered pre-start deployment-owner source child — 6 December 2026

This finite CHECK-20/26 and W11-W05 slice records four **candidate
authoring/host sources** for the rendered `prestart_deployment_owner.ps1` entry:
the Python renderer, its `.ps1.in` template, the conditional mapped attempt,
and the activation publisher. The renderer creates an entry and pin from the
template; the mapped attempt can publish those bytes after a guest's `prepare`
call. That `MappedRelayGuest` is only a `Protocol`; this checkout has no
concrete non-test guest implementation, and `MappedDeploymentAttempt` is
composed only by a test. The native test generates its relay PowerShell entry.
The [W11 task's installed-attempt continuation](windows11-integration.md#bind-full-pre-start-rendering-to-the-original-role-launches)
explicitly still requires a concrete guest activation owner. This row does
not assert a connected host-to-guest receiver or installed activation.

`plan-code-change` and `security-build-deployment` bound the one-role scope;
`evolve-data-contracts` and `qa-contract-tests` require exact field/source
admission and a real product consumer; `qa-static-checks` requires healthy,
omitted, crossed, wrong-type, false-qualification, repinned selected-route and
post-snapshot controls. The checker reads the four bounded regular sources,
requires their exact ordered digests and selected authoring/host fragments,
and rechecks bytes after the strict snapshot. The role explicitly fixes the
test-composed host attempt and pending concrete guest/installed activation
state. The template declares an import of `prestart_deployment_session.psm1`,
but this row does not pin that module or its further `prestart_child.psm1`
import. The downstream module roster remains open. The PowerShell receiver,
relay, watchdog, guardian and C# job sources were traced as candidate
downstream owners, without claiming that the publisher reaches them in an
installed run. Fragment checks are source sentinels, not Python or PowerShell
semantic parsing. A repinned edit outside those fragments needs fresh review.

The strict configuration reader and `verify.py::admit_product` consume this
bounded source declaration before product work. The standalone strict report
records its exact source hashes. No host image is bound by this row. A concrete
guest owner and its exact receiver/relay/guardian/watchdog/module chain must be
admitted before this can become an integrated route. Rendered/staged byte
identity, actual CLR compilation and loaded modules, effective native policy,
complete signed MSIX and release qualification remain open under B1–B5,
W11-W05/W11-W10 and their existing native holds. OD-10's formal hold remains.

**Isolated source checkpoint:** the four dedicated healthy/refusal controls pass.
The full role, strict-policy, product-admission and copied-root Engine analysis
selections passed **73/73**, **46/46**, **53/53** and **229/229** respectively.
The existing Python renderer, activation publisher and mapped-attempt test
composition selections passed **31/31** from the MSIX fixture directory. These five
disjoint selections total **432/432** local Python cases. The standalone
`python3 -B scripts/check-strict.py` entry, syntax compilation and
`git diff --check` also returned zero. Product admission refused a changed
template, a crossed owner role and a false native-evidence claim before any
product command; the healthy copied source passed. These tests do not supply
the missing concrete guest. No PowerShell/C# compiler, Windows process,
rendered/staged script, compiled CLR image or package ran in this child.

### B1 W11 pre-start imported-module source follow-up — 6 December 2026

The rendered owner template holds and imports `prestart_deployment_session.psm1`.
That module directly imports `prestart_child.psm1` and, in the full-mode entry,
asks the child module to load the named `prestart_deployment_helpers.dll` from
its separately pinned bytes before actor work. This is a real source-level
parent/import chain even though `MappedDeploymentAttempt` is composed only in
tests and `MappedRelayGuest` has no concrete non-test implementation.

The strict role now pins the two module sources alongside the earlier four
renderer/template/conditional-host sources. It checks exact bounded hashes,
the selected session-to-child import and helper path, and the child's named
assembly and byte-array load. Repinned changes to those selected fragments
refuse; product admission also refuses changed module bytes before executing
product commands. The child module contains a separate `Add-Type` branch with
C# sources, but this row does not claim which compiled bytes it emits or whether
the installed path reaches that branch. No current source producer of the
precompiled helper DLL was found. The historical private helper bytes in the
Windows task do not bind this source candidate to an emitted DLL. The module
source relationship is now bound; helper source-to-DLL attribution and loaded
module closure remain open.

This follow-up changes the still-unpublished strict role schema-1 candidate;
there is no old external data or reader to migrate. The earlier four-source
checkpoint remains a historical observation of its exact candidate. The next
B1 action is to identify a concrete guest/guardian/receiver owner and the
helper compiler recipe, then compare emitted/staged bytes against the pinned
sources and require the actual native loaded-module observations under W11-W05.
No host image, installed activation, native policy, package membership or
release qualification follows from these source sentinels. Existing W11 native
holds and OD-10 formal deferral remain.

**Isolated source verification:** after an expected focused RED for the missing
module fields, the six-source candidate passed the complete role suite 73/73,
strict-policy controls 46/46, product-admission controls 53/53 and copied-root
Engine analysis controls 229/229: **401/401 selected Python cases**. The
product-admission case now rejects changes to each template/session/child file
before any product command, while the repinned source controls reject changed
import/helper-load fragments. Standalone `python3 -B scripts/check-strict.py`
passed, and `git diff --check` passed before handoff. These results establish
source-reader sensitivity and copied-root composition only; no PowerShell
parser, C# compiler, helper DLL, Windows process or package was executed.

### B1 W11 pre-start helper compiler-contract source child — 6 December 2026

The full-mode child requires a named `prestart_deployment_helpers.dll` with
four public sealed types. The new
[`prestart_helper_build.py`](../tools/windows-service-fixture/msix/prestart_helper_build.py)
binds the exact four current C# source bytes, returns one fixed Framework64
`csc` argument sequence for an x64 library with `/nostdlib+` and four absolute
assembly references, and admits a single fixed-name output only against an
independently supplied length and SHA-256. It does not execute a compiler or
admit its executable/reference assembly bytes. The
fifth guardian/relay job source is a separate in-memory assembly route and
is not silently included in this DLL plan. The existing rendered-owner role
now pins the helper plan and four source files along with its six prior
sources. Strict/product admission and repinned selected-fragment controls
refuse omitted, crossed or drifted source declarations.

This is **source preparation only**. No current compiler, reference-assembly,
Windows job or output artifact is admitted here; no emitted CLR bytes were
observed or compared to the historical private helper DLL. The real build
owner must use a fresh protected work directory with no outside writers,
recheck staged source bytes at the compiler effect, record the actual tool and
four explicitly selected reference identities, observe the exact command and process/descendant
settlement, and supply an independent expected output pin before claiming
source-to-DLL attribution. Then the existing child and package owners must
qualify actual CLR load, type closure, mapped guest activation, installed
identity, native policy and complete signed MSIX. The current W11-W05 hold
and B1–B5 image/module work remain in force.

**Isolated source checkpoint:** the five new helper-plan controls passed,
including current-source, omitted/crossed/changed-source, exact-command,
foreign-output and wrong-pin cases. The full role, strict-policy,
product-admission and copied-root Engine analysis selections passed 73/73,
46/46, 53/53 and 229/229 respectively: **406/406 selected Python cases**
including the five helper controls. Direct strict admission passed. These are
portable checks of a source/readback seam, not a C# compilation or native
Windows receipt. The complete combined staged candidate requires its own
final verification after integration.

### B1 W11 pre-start guardian runtime Add-Type source child — 6 December 2026

The full-mode guardian has a **separate** runtime compilation route from the
fixed four-source `prestart_deployment_helpers.dll` plan. Its PowerShell source
lists, for `Add-Type -LiteralPath`, `prestart_actor_token.cs`,
`prestart_archive_facts.cs`, `prestart_observer_child.cs`,
`prestart_scm_window.cs` and `prestart_deployment_job.cs` beside
`prestart_deployment_guardian.ps1`. That call names `System.dll`,
`System.Core.dll` and `System.Security.dll`, specifies no `-OutputAssembly`, then the script calls
`PrestartObserverChild.RunDeploymentOwnerJob`. The job source selects the fixed
System32 Windows PowerShell path and checks the guardian or relay entry name
before its `-File` launch. This source route is an in-memory CLR assembly role,
not an extension of the four-source output-DLL plan.

The distinct `windows_prestart_guardian_role` binds exactly those six source
files, their SHA-256 bytes, ordered Add-Type inputs, host/reference/entry
fragments and source-only status in strict and product admission. A changed
file requires reviewed manifest repinning; source fragments alone are not a
compiler, CLR load or semantic behavior proof. The surrounding route remains
test-composed: `test_prestart_mapped_deployment.ps1` generates a relay entry and
copies guardian inputs; `prestart_deployment_relay.psm1` imports
`prestart_deployment_activation.psm1`, which starts the watchdog; the watchdog
source calls `RunDeploymentGuardianJob`. These are traced launch identities,
not an admitted concrete guest receiver or staged script inventory.

| Stage and skill | CHECK-20/26 action and observed evidence | Remaining owner/condition |
| --- | --- | --- |
| Planning and build security — `plan-code-change`, `security-build-deployment` | Traced the five-input Add-Type route and kept its in-memory image class separate from the fixed helper DLL and test-composed upstream launch. | W11-W05 must identify the concrete guest and exact staged/loaded host and helper inputs. |
| Contract and static QA — `qa-contract-tests`, `qa-static-checks` | Strict/product admission binds the six-file manifest and rejects omitted/reordered/changed fifth input, stale source snapshots and false native status before product runner work; current healthy source remains admitted. | Actual compiler/reference resolution, in-memory CLR assembly/load and watchdog image need independent evidence. |
| Candidate review — `qa-pre-commit` | The frozen staged baseline and this source-only patch are reviewed separately; focused checks and final candidate identity are recorded below. | B1–B5 module graph, native runtime/mitigation, installed complete MSIX and hosted qualification remain open. |

**Isolated source checkpoint:** the initial whole release-role selection failed
9/77 cases because two copied fixture roots omitted the new job source; those
cases stopped before their intended assertions. The copied rosters and standalone
receipt expectation were repaired, then `scripts.tests.test_windows_release_roles`
passed 77/77. `scripts.tests.test_strict_policy` passed 47/47,
`scripts.tests.test_verify.ProductAdmissionTests` passed 54/54, direct
`scripts/check-strict.py` passed, and `git diff --check` passed. These are local
Python source/admission checks. No `Add-Type`, compiler, Windows, emitted DLL,
native mitigation or package run occurred. At that checkpoint the combined
candidate still needed strict/product and hosted checks; this row does not
close B1, CHECK-20/26 or W11-W05. Those 77/47/54 checks belong to the prior
`29102b20f8de4ea9edf1f6441330ce3b7c206108` source candidate.

**Independent source-checker follow-up:** a copied guardian script could
override `$sources = @()` immediately before its unchanged Add-Type and pass
after only the manifest digest was repinned. A block comment spanning the
unchanged names-to-Add-Type text could also pass. The first exact mutation was
reproduced through the role and failed its new direct control before repair;
the whole-block comment failed its own direct control before repair. The
checker now requires the literal adjacent names → sources → Add-Type block,
bounded variable occurrences and one exact Add-Type line. It also pins the
guardian script SHA-256 in checker code, so a manifest-only repin cannot admit
any changed guardian script. The direct controls cover the empty-source
override, a `Set-Variable` reassignment, a whole-block comment and the
unchanged healthy route. This is a bounded lexical source check, not a
PowerShell parser or proof of executed data flow, CLR compilation, load or
native protection. The corrected direct role class passed 5/5 locally; the
standalone receipt neighbor passed 1/1, the focused strict/product consumers
passed 2/2, direct `scripts/check-strict.py` passed and `git diff --check`
passed. Hosted checks for the repaired candidate remain open.

**Integrated staged readback:** with the repaired checker and the other staged
B1/B2 and Core source changes present, the complete release-role,
strict-policy and product-admission selections passed 78/78, 47/47 and 54/54.
Standalone `scripts/check-strict.py` also passed. These are portable source and
admission results; no hosted run or native/CLR/package qualification is credited
to this uncommitted candidate.
One copied-root Engine equivalence control initially stopped during setup
because its fixture omitted the new job source. After adding the guardian
roster to that copied root, the exact control passed and the affected
`EngineAnalysisTests` class passed 45/45; the setup error received no test
credit.

### B1 pre-start helper native-method feasibility — 6 December 2026

The next emitted-DLL step still lacks an admitted **first compiler owner**.
The fixed four-source `prestart_helper_build.py` produces an exact command and
checks independently pinned output, but launches no compiler. The C# job owner
in `prestart_deployment_job.cs` belongs to the separate guardian `Add-Type`
route; using it to build the first helper DLL would require the same unowned
compilation. The existing direct `csc` test invocation and the PRI controller's
real-`wsb.exe` refusal provide no substitute descendant custody. A prior fixed
compiler-owner design for a different inert bridge remained source-only and
has no admitted image/build supplier for this selected helper role.

A read-only host preflight observed Sandbox CLI `0.8.114.0` and one instance
matching the retained prepared-guest identity. Windows build `26300` was x64
with 6,306,700 KiB free physical memory at that observation. No guest command,
compiler, `Add-Type`, target test or Sandbox lifecycle mutation ran. The earlier
guest token observation was Administrator setup; current guest compiler,
reference bytes, runtime and output identities remain unknown.
Host inventory and memory establish neither a usable compiler nor an ordinary
guest actor.

The next **source-only** slice is a fixed native compiler owner for this exact
four-file role, with an independently admissible owner image/build route and
bounded process/descendant/stream/scratch retirement. Review its source and
healthy/refused contracts before any guest execution. Emitted-DLL attribution
then requires the concrete owned guest, current compiler and four selected
reference identities, protected work and output, the actual command/terminal
receipt and an independent output pin. CLR load, guardian in-memory assembly,
watchdog image, native policy and complete signed MSIX remain separate gates.
This feasibility result uses `plan-code-change` and `manage-windows-sandbox`;
it authorizes no native hold lift or new target execution.

A private `b1-prestart-helper-compiler-20261206/owner-protocol.md` source
proposal (SHA-256
`dc4e2a1fe6f1b97805eda32e950f8c46e664e0f7619dd344584e4d7596b0df55`)
sets out one fixed compiler/job/receipt route. Independent challenge corrected
two proposed controls: `/warnaserror+` makes a reached warning a nonzero
failure, and the WSL `admit_output` reader cannot inspect guest output without
an admitted held-file readback and guest-to-WSL byte transfer. A post-build
self-hash is only an observation; the expected `FilePin` must be separately
reviewed. The protocol is design-only, with no owner code, build, test or
native evidence. A clean compile with only observed output is recorded as
`OutputObservedOnly`, without DLL admission. Its image supplier, reference
resolution, transfer and host
dispatch custody remain open.

Two independent source-feasibility traces of the current checkout found no
fixed guest compiler entry, owner image/build/export supplier, protected guest
work-root/receipt paths, or actual Framework64 reference-resolution witness
for this four-source role. The existing PowerShell `csc.exe` call builds a
different observer fixture; the guardian `Add-Type` job cannot bootstrap this
DLL. A permanently refusing guest binary or uncallable native adapter would
leave the required healthy owner/effect contract unimplemented, so no such
scaffold was added and no guest operation ran. Select and source-bind one exact
owner image/build/export route, fixed existing-guest work/staging/output and
receipt locations, actor and host/guest correlation before implementing that
owner. Guest compiler/reference closure, bounded native custody, transferred
output and an independent expected DLL pin still require their own admission.

**Source-method selection:** use one fixed native C diagnostic owner at
`tools/windows-service-fixture/msix/prestart_compiler_owner.c`, with a separate
pinned WSL LLVM 18/xwin recipe at
`tools/windows-service-fixture/msix/build_prestart_compiler_owner.py` producing
`PrestartCompilerOwner.exe` and its PDB. These are proposed files and outputs,
not present or admitted artifacts. The Inert build demonstrates only the tool
route; its image pin and mitigation profile do not transfer. Do not add a
second `windows-platform-native` Rust process owner. The C owner must enforce
the exact four-source roster and closed `prestart_helper_build.py` command,
hold the actual compiler and reference identities, create its original child
inside a bounded nonbreakaway job at creation with an explicit inherited-handle
list, and observe exit, descendant/stream/handle
retirement before reporting completion. A clean first DLL may be recorded as
`OutputObservedOnly`; its own hash is no independent expected pin. The WSL
`admit_output` and later load gate require an independently selected DLL pin
and admitted guest-held readback and guest-to-WSL byte transfer.

This selects a source implementation route, **not** guest dispatch. Before
implementing the effect, source-bind the owner build/export and choose the
preserved guest's actor, protected staging/work/output/receipt locations,
compiler configuration and exact reference resolution, and
host/guest run correlation. Review a healthy compile path and omitted/crossed
input, changed command, child-creation, timeout and retirement refusals before
native use. No current owner source, build, guest receipt or output pin is
credited by this selection; B1, CHECK-20/26, W11-W05/W11-W10 and final package
gates remain open.

**Source-route reassessment:** the C selection above is superseded before
implementation. The installed xwin inventory pins 529 files but no headers;
the Inert recipe uses only a few handwritten imports. A C owner for process
creation, job assignment, inherited handles and retirement would need a newly
admitted transitive SDK-header closure or separately reviewed ABI declarations.
The smaller leading source candidate is one diagnostic Rust binary in the
standalone `tools/windows-service-fixture` crate, provisionally
`src/bin/prestart_compiler_owner.rs`, with its narrow unsafe Win32 calls owned
there rather than in a product `windows-platform-native` façade. That crate
already selects `windows-sys` 0.61.2 and has reviewed local unsafe patterns;
the JobObjects feature and any other required bindings still need exact
locked-graph admission. First establish a fixed contract and Windows-target
compile/static PE/PDB readback for this distinct image, including its own v3
and hardening profile. C remains a fallback only after its header/ABI route is
bounded and pinned. Neither candidate may execute in the guest before actor,
protected locations, compiler/reference closure, host/guest correlation and
native process custody are admitted. An observed first DLL remains observed-only
until independent expected bytes and transfer/readback are established.

**Preserved-guest read-only predicate, 6 December:** the registered Sandbox CLI
0.8.114.0 addressed only the retained instance
`24b56a8b-c025-4725-9d52-7dd49b6241fb`. One `ExistingLogin` PowerShell
predicate returned host exit 0, guest `ExitCode: 49` and empty host stderr in
2.5 seconds. Its fixed exit bits were Administrator membership 1, System token
2, `C:\SandboxInput` directory 4, `C:\SandboxOutput` directory 8, Framework64
`csc.exe` leaf 16, and presence of `mscorlib.dll`, `System.dll`,
`System.Core.dll` and `System.Security.dll` in that Framework64 directory 32.
Thus the observed setup actor had Administrator membership, was not System,
and the named compiler/reference files existed; neither proposed mapping
existed. The command only queried these predicates and created no guest child
of its own, staged file, compiler output, service or policy change. A file's
presence proves no bytes, ownership, exact reference resolution or protected
work root. Current boot identity, effective source/output mapping, host/guest
dispatch custody and an ordinary-user actor remain unqualified. Select and
admit the exact protected shares and private guest work/receipt locations
before invoking any compiler-owner image; do not treat this bitmask as a native
build or B1 qualification receipt.

**Explicit helper reference plan, 6 December:** the fixed four-source
`prestart_helper_build.py` now selects `/nostdlib+` and four absolute
Framework64 references, including `mscorlib.dll`. The exact command, source
pin and selected strict fragment were rebound; the focused source contract
and a rebound-source wrong-assembly control check the intended distinction.
This resolves the plan's implicit/relative reference ambiguity in source only.
The preserved guest has not executed the command, and presence of the four
assembly names does not establish their bytes or legal compiler resolution.
The first compiler owner, protected shares, actor, terminal job custody,
independent DLL pin and native/package evidence remain open.

**Fixed share-plan source child, 6 December:**
`tools/windows-sandbox/prestart_helper_mapping.py::share_plan` now prepares
only two fixed `wsb share` argument vectors for one canonical run UUID. It
requires a direct C: or D: DrvFS input directory containing exactly `source/`
with the four pinned C# leaves, and a separate empty output directory. It
reuses the existing checked Windows path conversion, including ambiguous-name
and covering-mount refusal. Seven focused mapping controls and seven helper
build controls pass in WSL. This is a source plan, not an effective mapping or
permission to dispatch: no `wsb share` or guest compiler command ran. The
effect owner must retain and re-admit the actual directory/file identities and
bytes immediately at sharing, observe the guest's mapped objects, and exclude
concurrent writers; a returned argument tuple alone has no such custody. The
guest output share is intended to hold `receipt.json` and the observed DLL;
the WSL `admit_owner_output` consumer requires exactly those two leaves, checks
the fixed receipt meaning against the same held DLL bytes, and requires a
separately selected expected `FilePin`. The existing `admit_output` consumer
still requires a DLL-only directory. Neither reader proves effective mapping
or native source/tool/job custody. The preserved guest still lacks both shares
and an admitted ordinary-user compiler actor.

**Diagnostic Rust-owner source child, 6 December:** the third diagnostic binary in
the standalone fixture now implements a fixed four-source Framework64 compiler
route. A Windows-target offline check passed against an already admitted vendor
tree, and source review found creation-time job/three-handle custody, suspended
child identity checks, terminal process/pipe observation, and an observed-only
receipt. Reviewer-found close-failure and post-create work-root cleanup paths
were corrected before this checkpoint. A final source review also found that
the four pre-existing share/private-parent directories needed an explicit
`SE_DACL_PROTECTED` check; the corrected owner checks the control bit on the
same captured security descriptor as its owner/ACE checks. Source and file
leaves may still inherit from those protected parents. The final source is
SHA-256 `c778a44c11abae27f15525a4550ce05b96f340bc501ea5c635a0e2748f56efef`.
This is cross-target source evidence: the prepared guest has not executed the
image. Host-side same-account writer exclusion, a whole-attempt watchdog,
a guest scratch/TEMP storage bound,
independent compiler/reference and DLL pins, actual mapped-object identity,
ordinary actor and held native readback remain prerequisites. No B1 native or
MSIX acceptance is claimed.

The guarded product and standalone fixture resolutions are retained under the
private `b1-graph-20261206-ok_z5wzn/output/` packet. Their receipt hashes are
`fdabe1228c5bd1747f187ac2abddded131fafb16ec581838d7c31fbf26fe3e7a`
and `1928aa2352ff7da8eca32eb307e2ff148d50b6963f03336d1aa293921e7e81bd`.
The generated root lock matches the current 610-package lock with no package
delta. The 38-package fixture resolution changes only the already approved
`pin-project-lite` 0.2.17 → 0.2.19 exception; the generated lock matches the
current fixture lock. The current policy and root-admission readers pass their
focused controls. These are graph/source admissions, not compiler or native
results.

The final candidate's configured private graph receipt
`artifacts/windows-services/recovery-20261107-v1/b1-prestart-compiler-graph-20261206f.json`
passed all six frozen/offline GNU/MSVC metadata and tree commands with source
and index bookends; its SHA-256 is
`4ed36e3e913ea1944887a9d6a5c7cd0bb9d56abab3f3923423bebc4c15b021a5`.
The bound fixture format, GNU fixture Clippy, fixture test and Windows-target
Clippy lanes each passed their selected command. Their retained receipt hashes
are respectively `05a06b750e693250f5728867f149aee4023e6db7fa448d03f22ac4ba62a7d9f6`,
`a2d043c396ff6bc0be53c89d95d62b09f859f7ae986652f886387707b2bdbea9`,
`6cb01f87bc2bd0d80db4357b49b35a809c79f16436a4a98ff9672ded2df64ecd`
and `b22b891cf9308bc4d63ca084b09cba0b7211ab522a4290ca57904823b089cea9`.
The two failed GNU Clippy attempts remain retained with their original diagnostics;
the final source uses an explicit host-only `drop(run_id)`. Focused WSL controls
passed: mapping 7/7, helper build/readback 7/7, Windows source roles 81/81 and
strict policy 47/47. The native image, v3/hardening profile, actual actor and
job/share/output behavior, installed load and complete signed MSIX remain open.

**Separate diagnostic image export lane, 6 December:**
`scripts/cross-link-service-fixture.py prestart-link` now selects the checked
`prestart-compiler-owner` source role without adding a third SCM host. The
source role names this lane as its intended pre-entry build owner while keeping
`rust-entry-source-only` and `pending-complete-role-qualification`. The lane
requires the root and copied-source bindings, one exact release Cargo artifact,
one matching linker `/out`, and one static PE/PDB pair with the default console
dependent-load declaration before atomic artifact-directory export. The final
receipt is a separate write; a failed write can leave an unqualified orphan
pair, which has no B1 image credit. It accepts either
exact Rust PDB basename spelling only when the independent PE/PDB reader finds
one matching pair. Focused fake-build controls cover the healthy export,
changed source/profile/role, missing or crossed output, hardening mismatch,
and rollback. The old `link` and `libtest-link` selections remain distinct.
The current source-only cross-link control module passed 42/42 cases; the changed
role-binding module passed 81/81. A fake build does not establish actual Cargo
filenames, image bytes or a native process.

The previous graph and fixture receipts above belong to the earlier staged
source/index epoch. This new link recipe and documentation change require a
fresh six-command graph and bound twelve-command privilege checkpoint before
any configured `prestart-link` execution; the fixture-test roster pin was
reconciled to 227 executed names with SHA-256
`28a5c2cb266009c57b249d3b0f4e46d6adb47484a1f23f49f0f8c37c3606a7ab`.
At this source-only checkpoint, no compiler-owner Windows image had been
emitted or admitted. The ordinary Sandbox actor, actual share identities, protected scratch
and descendants, compiler/reference bytes, independent expected DLL pin,
native transfer/readback and complete signed MSIX remain open under B1–B5.

The first configured `prestart-link` attempt on that staged epoch stopped before
Cargo or linker execution with `The platform-test executed test roster changed.`
Its incomplete receipt has zero commands and is retained as
`cross-b1-prestart-link-image-20261206a.json`. The bound twelve-command source
checkpoint itself passed. Independent name partitioning showed that its 100
ordinary and 100 optimized platform tests equal the prior 70-name roster plus
27 new journal integration and three journal contract tests; the remaining 70
hash to the old pin. Its 37 platform doctests equal the prior 28 plus nine
journal doctests; the remaining 28 also hash to the old pin. The two platform
roster constants were rebound to the exact current successful names,
`36650cc49af975c31316d54659aecaa9fded575552dd6f1ad0de177246a90c85`
and `fad585ce77b37b838ced8afb09c3611580fd4325ae5c5e77276a04d4f49330d9`.
No old name was dropped or renamed. Because this recipe edit changes the source
and index epoch, the earlier graph/checkpoint cannot authorize a later link;
new bound receipts are required. The failed attempt grants no image credit.

A second configured attempt used a fresh six-command graph and twelve-command
checkpoint, then compiled the diagnostic target successfully. The link reader
refused before export because Cargo attributed the final
`release/prestart-compiler-owner.exe` while its single linker invocation wrote
`release/build/nevrotick-windows-service-fixture/<16-hex>/out/prestart_compiler_owner.exe`.
The final and intermediate EXEs had identical SHA-256
`5a6e2eef4ebc615f055eb8af9ff4fdb1de9ca61d58aa2c4cecae6110aa64a7f9`;
their PDBs both had
`5ee00b61f07fea37a26c0eed3b91d950ce829f28c64c286b15cc28f41d0a337c`.
The strict static PE/PDB reader accepted the final pair with the required
`0xA00` load flags, but that diagnostic readback does not override the
incomplete `cross-b1-prestart-link-image-20261206b.json` receipt. The repaired
reader accepts only the exact bounded Cargo intermediate layout or the direct
final path; it checks both PE/PDB pairs' full bytes, rejects hidden response
files and rechecks the four files before export. Mocked healthy and crossed,
missing, changed-byte, malformed-path and late-drift controls pass. This is a
second causal repair. Its one planned fresh replay is recorded below. The
private emitted bytes had no admitted export or native result at this second
attempt.

### Diagnostic image static cross-link checkpoint — 6 December 2026

The final configured replay passed on staged tree
`61382dcd459fdb39742bf1e04282b4a4c500d5aa` and complete source-map digest
`b345b921b4f40a80f50c4d5288c319954cb5ffa6482cc9967d69fd1d1bed5cbd`.
The fresh graph passed six commands (receipt SHA-256
`5d21888ba923e02b1012e663866066e0d5e8bb29ecefb19b425ac94b84ea6b97`),
and its bound privilege checkpoint passed twelve (receipt SHA-256
`d8df32de04216039929d6cd825dd6f767e581651a9d5b0084f4ec1c85ccb98bb`).
The `prestart-link` receipt
`artifacts/windows-services/recovery-20261107-v1/cross-b1-prestart-link-image-20261206c.json`
is SHA-256 `42746742f26679c3f19bee6aedfa1ffd96ead1c5d4efd3431d90c0c770c24f1c`:
two actual commands passed, source/index bookends passed, and one bound
diagnostic pair was exported. Independent readback matched the Cargo final,
linker intermediate and exported EXE SHA-256
`9c16859c466db48bd2eee84797a0ea6692e2e70a7be3e8c9046512a5ca09db9b`
and PDB SHA-256
`5ee00b61f07fea37a26c0eed3b91d950ce829f28c64c286b15cc28f41d0a337c`.
The PE/PDB reader reproduced the CodeView identity and exact `0xA00` console
dependent-load declaration. The earlier incomplete `a` and `b` receipts retain
their first failure and one-command result respectively.

This task/plan status addendum was written after the successful run. It changes
the staged index epoch, so the `c` receipt remains exact evidence for the tree
above; the newly staged documentation candidate needs source/index re-admission
before any dependent image-use claim. This is WSL cross-build and static
readback evidence only. The preserved Sandbox still lacks an admitted ordinary
actor and both mapped shares. Actual image launch, compiler/reference identity,
complete descendant and output custody, emitted-DLL transfer and independent
pin, native load, installed package and release remain open. No B1 or CHECK
acceptance is promoted by the static image result.

### B1 diagnostic image handoff source checkpoint — 6 December 2026

The inert [`prestart_compiler_image.py`](../tools/windows-sandbox/prestart_compiler_image.py)
prepares a third, read-only Sandbox share containing only the diagnostic
`prestart-compiler-owner.exe`. The PDB stays in private WSL artifact custody.
The reader requires an independently selected cross-link receipt digest,
candidate digest and EXE/PDB digests; compares the receipt with this main
checkout's exact staged index; checks the exported pair and a separately
prepared one-leaf host image directory; and refuses overlapping, linked or
ambiguous mapped paths. One canonical UUID names both the Sandbox instance and
the guest's private attempt. The returned command selects only `ExistingLogin`
and the fixed mapped image. A failed or uncertain attempt does not authorize
reuse of that UUID. The existing source/output share contract remains separate.

This helper invokes no Windows command and stages no host file. Its portable
controls cover the healthy fixed requests, wrong receipt/index/command meaning,
crossed or changed exports, wrong share roster and post-plan drift. Its index
check binds the staged candidate, not unstaged worktree bytes. The focused
image handoff module passed 10/10 controls under Python 3.12 with
`-X dev -Werror -I -B`; the unchanged source share and output reader modules
each passed 7/7. Independent scoped source review found no material defect.
The actual share/exec owner must first re-admit configured current source and prerequisite
receipts, keep the host image and source bytes protected through each effect,
observe effective guest mappings and an ordinary actor, and establish private
work, terminal descendant and bounded output custody. The earlier `c` image
receipt fails the new current-index requirement; it remains historical static
evidence until a fresh exact-candidate cross-link succeeds. The read-only CLI
inventory still identifies the preserved Sandbox
`24b56a8b-c025-4725-9d52-7dd49b6241fb` under client `0.8.114.0`;
no guest token, share or native compiler predicate was rerun. The last admitted
guest predicate remains Administrator with neither required mapping. No native
B1, CHECK-20/26, installed package or release gate is closed.

### B1 exact image readback and refusal-effect correction — 6 December 2026

After the handoff source checkpoint, a fresh configured six-command graph,
twelve-command privilege checkpoint and two-command `prestart-link` all passed
for staged tree `494e3532b023e306c6ca5a84a228ba58ea7c82c7`. Their private
receipts under `artifacts/windows-services/recovery-20261107-v1/` are,
respectively, `b1-prestart-handoff-graph-20261206a.json` (SHA-256
`4f4e19ca1b7abf65df6f0391a09ca811109f2edd2aba44a549e97540c5c707e4`),
`b1-prestart-handoff-checkpoint-20261206a.json` (SHA-256
`51b75b5163a6344d0c566cc63b7a711d79a29b9974dbd04be4f06b3bb0c166cf`),
and `cross-cross-b1-prestart-handoff-image-20261206a.json` (SHA-256
`4fa7effb9775a2586cacc0fe4e296d53330a0ebc5c1c094f146269afe9dbe629`).
All three bind candidate digest
`2541a6ec0fd517338d5dc31dc1c9aede4bdde763ad246c559bb896e40a84fad3`;
the cross-link also passed exact source/index bookends. Independent static
readback matched the exported diagnostic EXE at 234,496 bytes, SHA-256
`ca7d82c6ad3044a507ee3a6f892af18c97103d524e8307b85630afac19efc6de`,
and PDB at 1,314,816 bytes, SHA-256
`5ee00b61f07fea37a26c0eed3b91d950ce829f28c64c286b15cc28f41d0a337c`.
The PE/PDB pair carried one matching CodeView identity, a console subsystem
and the selected `0xA00` dependent-load declaration. This is WSL static
image evidence; it establishes no guest execution or helper DLL.

Independent source review then found that the diagnostic owner wrote a
`Refused` receipt even if output-share admission had rejected an unprotected
directory. The owner now completes actor, input, output and source admission,
including held compiler/reference capture, before the path that may emit a
failure receipt. A preadmission
refusal reports its bounded stage to stderr and creates no output file. This
change invalidates the exact staged-index binding of the image receipt above;
re-run configured source/privilege/cross-link admission on the final staged
candidate before any dependent image use. The source correction has no native
runtime credit yet.

Native dispatch remains held: the preserved `ExistingLogin` was observed as
Administrator; no supported ordinary-user actor has been demonstrated. A
read-only host ACL check also found that the proposed C: staging parent
inherits a reader ACE, so any dedicated input/image/output root needs a
reviewed protected Windows DACL before bytes are copied. No C: staging or
Sandbox mutation occurred in this checkpoint. Effective guest mapping and
private-parent identity, exclusion of concurrent writers, held output-directory
identity across DLL and receipt writes, aggregate Windows process custody and
a hard host output quota remain separate prerequisites. `wsb` sharing or
execution is not authorized by static image readback; B1, CHECK-20/26,
installed package and release qualification remain open.

### B1 native actor and bounded-output method feasibility — 6 December 2026

The repaired diagnostic-owner candidate passed a fresh configured six-command
graph, twelve-command privilege checkpoint and two-command `prestart-link` on
staged tree `7007a5f97f22872a2b4dc606267ab88bc12deaaa`. The private receipts
are `b1-prestart-repair-graph-20261206a.json` (SHA-256
`753602e5a242c55f9ff9dc4df213a128557d67e39ee8ff70a7433b950b815db6`),
`b1-prestart-repair-checkpoint-20261206a.json` (SHA-256
`07bb7d6a8c9b33336d759d73a8f484636e72fbe0af5eb4bde7aaf29848ec2344`)
and `cross-b1-prestart-repair-image-20261206a.json` (SHA-256
`0d1582b46261e727c102e47328e471c86beac2189f1534da6b9199f6e2ba796f`).
All twenty commands passed with exact source/index bookends and candidate digest
`7194af281c85965b152f113a29f5e7a0783b03b67184ad1c336283dff75e3dad`.
The receipts carry 1,830 source-map hashes. Independent readback matched the
1,000 paths present as blobs in that staged Git tree; the other 830 entries
name generated or ignored fixture files and were not independently rehashed in
this review. Independent readback also matched the exported diagnostic EXE
(233,472 bytes, SHA-256
`3ebd3d90eb103ed2bf4d029b3e3709ce0ebbedff34bce0c768d7a92ba1644e03`)
and PDB (1,314,816 bytes, SHA-256
`fdbe20054753f1fb79bf6784e17ccf3a2865d4607a63a0106315dcdc53a15ba6`).
The PE/PDB reader accepted their matching CodeView identity, console subsystem
and selected `0xA00` dependent-load declaration. These are static WSL results;
this task update changes the staged index, so the receipts are not current-index
image-use admission after it is staged. No native execution occurred.

**Actor method — requires owner decision.** The installed Sandbox CLI 0.8.114.0
offers only `ExistingLogin` and `System` for `exec`; the fixed image plan uses
`ExistingLogin` directly. The preserved guest's last observed `ExistingLogin`
predicate had active Administrators membership and a non-SYSTEM token; that
observation does not identify the account name or elevation type. The
diagnostic owner requires a genuine medium-integrity
ordinary primary token with `TokenElevationTypeDefault`, no active
Administrators SID and no thread impersonation; a filtered administrator or
SYSTEM cannot satisfy that contract. Microsoft documents no arbitrary-user
selector for [`wsb exec`](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-cli)
or account selector in the
[Sandbox configuration](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-configure-using-wsb-file).
One option is a bounded guest-only standard-account/sign-in feasibility trial,
but support for switching the managed Sandbox session is unestablished and the
prepared guest state must be preserved. A credentialed child launch would
change the fixed handoff and needs its own credential and process-custody
contract. Another candidate is an owned disposable Windows VM signed
in as a standard user, with a newly bound controller instead of `wsb share`/
`exec`. David owns the equipment/guest-state choice; the B1/W11 owner must
observe the intended process's exact primary-token predicates before using
either method. No account, login, image launch or guest setting changed here.

**Output method — feasible design, not qualification.** `wsb share
--allow-write` exposes a host folder but documents no folder quota. A dedicated
fixed-size host VHDX/NTFS volume with a protected, initially empty run directory
is a candidate hard capacity boundary; sharing that directory as
`C:\SandboxOutput` and collecting only the bounded DLL and receipt still need
native validation. The current resolver admits direct C:/D: DrvFS mounts, so a
selected new drive needs a narrow volume-to-VHDX identity witness and the same
nonlink, overlap, ACL and recheck rules. A post-run collector must hold both
guest-produced file identities, refuse extra/reparse/partial outputs and copy
the exact bytes to private WSL custody. The DLL's self-hash or owner receipt is
not an independent expected DLL pin. Windows' documented
[VHD management](https://learn.microsoft.com/en-us/windows-server/storage/disk-management/manage-virtual-hard-disks)
supports a finite host volume; the combination with this Sandbox share and
actual capacity behavior remains unobserved. No VHDX, host staging root, share
or output transfer was created in this pass.

**Stop and re-entry.** The present fixed Sandbox route is blocked for native B1
because no ordinary actor is admitted; the output-volume method is not yet
implemented or observed. Select one actor environment and an independently
owned bounded-output method before host staging or guest dispatch. One finite
method trial must show the genuine actor token, effective mapped object and
protected ACL, hard output capacity, bounded Windows descendant completion,
and exact two-file readback; wrong actor, crossed mapping and over-capacity
neighbors must refuse without a compiler child or unbounded host write. A
successful method trial is not a helper-DLL pin, package or release pass.
Re-admit the exact current staged source/image after this documentation change
only when a dependent image use is ready. B1, CHECK-20/26, W11-W05/W11-W10 and
the complete signed-MSIX gate remain open. Independent V1 work continues.

#### Selected ordinary-actor sign-in feasibility trial — 6 December 2026

David selected one bounded standard-user sign-in trial in the preserved
Sandbox, rather than changing the fixed compiler handoff or selecting a new VM.
The installed CLI still exposes only `ExistingLogin` and `System` for `exec`,
and `connect` has no account selector. A host read-only inventory returned only
the retained instance `24b56a8b-c025-4725-9d52-7dd49b6241fb`; current host
available physical memory was 5,296,456 KiB. One read-only, no-script-file
`ExistingLogin` guest role predicate returned host exit 0, guest `ExitCode: 41`
in 2.3 seconds, meaning active Administrators membership. This establishes
neither the account name nor the full B1 primary-token predicates. Private WSL
trial and predicate records are under
`/home/david_osipov/.local/share/nevrotick/b1-actor-trial-20261206a/`, with
SHA-256 `f9de41034e549390f9953f9f22adddff8c903a24680b3d9a344768fa34316de5`
and `f89a3ca9d11a3aac1548be263cb89127719ea1773334a499598a4b925ae72447`,
respectively. No host security, guest account, share, compiler, helper or
service state changed.

The next prerequisite is a visible guest **Switch user / Other user** route,
guest-UI credential entry and a credible return to the
existing session. A user observation is pending. If those conditions hold, the
trial is limited to one unique guest-local passworded standard account, one
switch/sign-in attempt and one read-only `ExistingLogin` identity dispatch.
The exact resulting process SID must match that account and lack active
Administrators membership. Do not place a password in CLI arguments, mapped
files, task text or receipts; the Sandbox remote client necessarily transports
guest-UI keystrokes. If the managed Sandbox session reconnects to its
original account, sign-in requires RDP/policy changes, or the return path is
uncertain, stop and preserve the guest. Cleanup of the trial account occurs
only after verifying the original session; uncertain cleanup remains recorded
and must not be disguised by destroying the prepared instance. This trial
selects no compiler dispatch and lifts no B1/output/native/package gate.

The owner then observed that **Switch user / Other user is unavailable** in
the prepared Sandbox. The selected sign-in trial stopped before creating an
account or changing any guest policy; no sign-in or second identity dispatch
occurred. The private `outcome.json` has SHA-256
`dd03cf08619904f240dfaf239927fa849937a8ca98da95b358e6f972dbf69445`.
A later read-only `wsb list --raw` ended in a `localhost:80` gRPC timeout, so
current inventory is unconfirmed; this trial neither stopped nor reset the
preserved guest. David selected the disposable standard-user Windows VM route
for the next B1 actor method. Check installed VM tooling, owned media, host
headroom and a protected bounded output route before creating or starting a
VM. The current Sandbox sign-in route is closed at this stop; B1 native
compiler dispatch remains held.

#### VM preflight and Sandbox-only reassessment — 6 December 2026

The disposable VM was one candidate for providing an ordinary Windows user. A
read-only Windows host preflight found Hyper-V installed, but `Get-VMHost`,
`Get-VM` and `Get-VMSwitch` each returned permission denied under the current
medium-integrity token, whose Administrators membership is deny-only. No ISO or
VHD(X) appeared in the bounded top-level accessible Downloads, Documents and
Desktop locations or the checked C: VM roots; this is not a complete media
inventory. At 07:02:35 UTC, host available RAM was 3.11 GiB and C: free space
was 154.98 GiB; an earlier RAM sample was 1.72 GiB. The observed RAM was below
the [Windows 11 guest's 4 GiB minimum](https://learn.microsoft.com/en-us/windows/whats-new/windows-11-requirements)
before host overhead. Two `vmwp` processes were observed but not attributed to
owned VMs. No VM, Sandbox, account, disk or host policy was changed. This VM
route is **blocked at preflight** until an already authorized Hyper-V owner can
identify an owned guest or media and remeasure headroom.

The prepared Sandbox remains possible. Its [CLI](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-cli)
offers only `ExistingLogin` and `System`, so the current direct image plan
cannot launch a genuine standard-user actor. The documented
[`CreateProcessWithLogonW`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createprocesswithlogonw)
could launch a guest-local standard account without switching the desktop;
`LOGON_NETCREDENTIALS_ONLY` does not change the local token. This has not been
tried. The next bounded read-only guest observation is the Secondary Logon
service state. A positive result would support a token feasibility trial. A
source-bound launcher must keep the password guest-only and out of arguments,
files and receipts, bind the exact child and ordinary primary token, and own
job, stream and terminal cleanup. The new account's Log On Locally right,
desktop access and actual mapped-share ACLs are unobserved. A read-only retry
of `wsb list --raw` succeeded but listed a different ID from the earlier
prepared guest, so the operator must establish the current instance's
ownership before any guest command. No command targeted the newly listed ID.

A direct development compile on the main Windows system could check whether
its installed compiler accepts the four helper sources. B1 additionally
requires the ordinary primary token, bounded process and write custody, and
independent readback of the emitted DLL from the admitted invocation. The
existing static cross-link covers the diagnostic EXE. The host compile smoke
check remains optional and has not been run.

The current C:-host `wsb share --allow-write` has no documented folder quota.
A fixed-size VHDX mounted beneath C: is a candidate mapped-output cap, but
the present WSL path and image admission reject linked/nested mounts and do
not bind VHDX, volume, directory and capacity identities. A plain C: folder
has no hard cap, and a capped mapped folder would not bound guest-local
compiler scratch under `C:\ProgramData`. Do not use D: for this work. A
narrow reviewed C:-only mapping/collector method and separate scratch bound
precede any compiler child. No Sandbox was stopped or reset. B1,
CHECK-20/26, W11-W05/W11-W10, native image and complete MSIX gates remain
open. Independent V1 source work continues without a broad mutation campaign.

#### Confirmed Sandbox Secondary Logon check — 6 December 2026

David confirmed the open Sandbox, and the current user's Windows inventory
returned only `23770e3b-ccd0-4cdd-9c18-7b2ae9955ab9`. At 07:27:13 UTC one
read-only `ExistingLogin` predicate addressed that ID. The host CLI exited 0
with empty stderr in 5.429 seconds, and the guest returned `ExitCode: 53`.
The predicate encodes active Administrators membership as `+10` and a stopped
Secondary Logon service with Manual or Automatic startup as `+3` on base
`40`. The result leaves the account's ordinary primary-token predicates open.
The private WSL receipt is
`b1-sandbox-readiness-20261206.w89m7y0f/predicate.json` under
`~/.local/share/nevrotick/`, SHA-256
`9883739c07e32fa8f42708f590a51d4dcb6124750d3e1b0f7c7df0df2ad7c75a`.
The predicate changed no account, service, share, compiler or host policy.

The next test is one built-in Run as attempt inside the confirmed guest. The
operator creates a fresh local Standard user, supplies the password only at
the guest prompt, and compares the child `whoami /user` and `/groups` output
with the intended account, medium integrity and absence of Administrators.
Observe the result before retiring the child and trial account. Stop if the
account already exists, the service stays unavailable, or launch or cleanup is
uncertain. The documented [Secondary Logon prerequisite](https://learn.microsoft.com/en-us/troubleshoot/windows-server/shell-experience/use-run-as-feature)
does not establish that Run as will start the stopped service on this guest.
The test authorizes no service configuration change, compiler, or writable
host mapping. A successful observation would support a later source-bound
actor handoff. The full B1 token, job, scratch and output requirements remain.

David supplied `whoami` and `whoami /groups` output from the guest's original
PowerShell session. It identified `WDAGUtilityAccount`, enabled Administrators
membership and High Mandatory Level. The separate Run as Command Prompt then
reported the `NevroTickB1Trial` local account, `BUILTIN\Users`, Medium Mandatory
Level (`S-1-16-8192`) and no Administrators entry. Both observations are
operator-supplied command output. This establishes a working guest-local
standard-user shell. The exact compiler-owner process still needs its own
primary-token and thread checks, independent file pins, protected share and
bounded output evidence before native dispatch.

#### Independent compiler input pins in helper readback — 6 December 2026

The earlier WSL `admit_owner_output` reader checked the syntax of the observed
compiler and reference digests. A synthetic receipt with substituted compiler
or reference hashes still returned the exact independently pinned DLL. The
reader now requires a separately selected compiler SHA-256 and the four
reference SHA-256 values in `FRAMEWORK_REFERENCES` order, alongside the run
and DLL pins. The receipt schema and `OutputObservedOnly` meaning remain.

The actual reader refused validly formatted compiler replacement, reordered
references and a substituted reference with the original run and output pins
held fixed. Malformed expected pins refused before reading receipt or DLL.
The healthy receipt passed before and after the replacements. Eight focused
helper controls passed. Verification-manifest source admission now binds the
updated reader.

The current preserved guest observation establishes the five Framework64
paths' presence. The native owner hashes and holds the named compiler and
references around its effect, then records those observed digests. A future
caller needs independently admitted expected bytes from a trusted matching
installation inventory or an independently controlled pre-dispatch observation
outside the output transfer. Effective reference resolution, actual native
operation, output pin selection and loaded modules retain separate checks.

#### B1 ordinary-user handoff data — 6 December 2026

The original image planner emitted a `wsb exec --run-as ExistingLogin` request.
Microsoft's [Sandbox CLI](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-cli#exec)
selects the active session for that option. In the observed guest this is
the elevated `WDAGUtilityAccount` desktop. The Run as trial opens a separate
standard-user child without replacing the desktop session.

The [image planner](../tools/windows-sandbox/prestart_compiler_image.py) now
supplies the fixed guest executable and its one canonical UUID argument.
The same UUID binds the three share requests, the native attempt directory
and the output receipt. The source controls require the exact guest argument
vector, refuse a crossed executable or UUID on recheck, and observe zero
subprocess invocations. The old planner failed the healthy argument-vector
expectation. All 11 image-planner controls passed after the repair.

The [Microsoft configuration reference](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-configure-using-wsb-file#logon-command)
documents `LogonCommand` under the container account after sign-in. The offline
`NevroTick-B1-StandardUser.wsb` profile starts guest-local account creation and
opens a second Command Prompt under that account after interactive password
entry. The profile has no host mappings or App Control settings. XML readback
confirmed the expected command and isolation settings. The exact profile has
SHA-256 `20024eb618c490faefd19fa73871ff50077d8ea82e1bc93a559a072bbbc22ebb`.
The manual commands worked in the observed guest. Startup from the file still
needs a fresh guest trial. Keep the existing guest for the independent
Framework64 fingerprint observation. Before a compiler launch, the effect
owner needs exact process token checks, C:-only protected effective mappings,
separately bounded private scratch and output, and terminal job custody. No
native dispatch ran in this source checkpoint.

#### Held B1 output-transfer readback — 6 December 2026

The WSL `admit_owner_output` reader previously reopened the output path for
inventory, receipt and DLL reads. A focused synthetic control renamed its
parent between the first inventory and the reads, then restored it before the
final path bookend. The original output directory's own metadata remained
unchanged, and the old reader accepted a replacement DLL and matching receipt
from the other directory. The control failed against the old reader with
`Incomplete not raised`; a direct output-directory rename was separately
rejected by the old `ctime` bookend.

The reader now holds one no-follow directory descriptor, checks its entry and
exit identity against the direct path, and performs both exact inventories and
both bounded no-follow leaf reads relative to that descriptor. It retains the
independently selected run, DLL, compiler and reference pins, the receipt
schema, and the `OutputObservedOnly` meaning. The parent-swap control now
refuses the crossed DLL; linked leaves, an oversized receipt, a partial DLL
and a restored healthy pair are also checked. Both the held and the pre-existing
single-file reader close an opened leaf if stream construction fails; fault
controls observed descriptor closure while preserving the primary refusal.
The focused helper suite passed 11/11 under Python 3.12 in WSL with
`-I -B -X dev -Werror`; this is portable
readback evidence, not a native Sandbox execution. The exact reader source is
pinned by `policy/verification-manifest.toml`.

This closes only same-call WSL receipt/DLL transfer consistency. No actual
guest-to-WSL collector has used this path. Effective Sandbox mapping identity,
same-account writer exclusion, independently admitted Framework64 bytes,
the compiler-owner primary token and terminal job custody still need native
observation. The writable host share and guest-local compiler scratch still
lack proven hard capacity limits, so B1 compiler dispatch remains held. The
next source work is a C:-only bounded output and scratch method with exact
volume, ACL, mapping and capacity witnesses; no D: work is selected.

#### B1 C:-only capacity-method correction and owner inventory — 6 December 2026

This is a feasibility update to the held pre-start compiler route, not native
admission. David's read-only **host** PowerShell 7.7 observation reports an NTFS
C: volume of 1,021,821,579,264 bytes with 155,826,233,344 bytes remaining and
`New-VHD` available. His read-only **Sandbox admin** PowerShell 5.1 observation
found no `MSFT_Volume` for C: through `Get-Volume`, but `Win32_LogicalDisk`
reported an NTFS C: of 85,764,059,136 bytes with 82,754,932,736 bytes free.
`New-VHD` was unavailable in the guest; `diskpart.exe` was present. These are
owner-reported command outputs, not a successful VHDX create/attach, fixed
capacity, mapped-object identity, or compiler-child token observation. A WSL
host `Get-Volume` attempt timed out at 20 seconds, and a subsequent read-only
`fsutil volume diskfree C:` attempt returned Access denied. WSL DrvFS reported
host C: free space separately; free space is not a per-run write bound. No
volume, share, account or host/guest policy changed in this check.

Microsoft documents fixed-size VHDX volumes and C: NTFS folder mount points,
so a dedicated fixed host output volume remains a conditional candidate.
[`wsb share --allow-write`](https://learn.microsoft.com/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-cli#share)
documents no folder quota. The current WSL mapped-path admission rejects the
nested mount this host design would create; the guest owner rejects a reparse
mount point at its scratch parent. A separate fixed guest scratch VHDX would
bound only writes that actually land on it. The native owner sets the compiler
child's TEMP/TMP and working directory, but launches an ordinary token without
filesystem namespace confinement; its Job has kill-on-close, process-count and
memory bounds, not a hard cumulative disk-write limit. The child can still
reach other writable guest C: objects. A denied write to one outside path is a
useful negative control, not proof that every writable path is confined.
[Windows file access](https://learn.microsoft.com/windows/win32/fileio/file-security-and-access-rights)
is per-object; [Job I/O notification limits](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-jobobject_notification_limit_information_2#remarks)
do not stop the process at the limit. NTFS user quotas exclude metadata and
reparse points from charged data streams, while FSRM folder quotas are a Server
role; neither is selected as this Sandbox guest's whole-run hard cap.

**Disposition:** native B1 compiler dispatch remains held. Select and source
review an OS-enforced boundary that covers every guest-writable object reachable
by the compiler and descendants, or a hard bound on the entire writable guest
backing store, alongside the separately bounded host C: output volume. The
method must independently witness exact volume/backing identities, maximum
capacity, primary token, ACL and other-writer exclusion, effective mapping
before the first write, and terminal Job/transfer custody. A guest-only
DiskPart capability probe may precede method selection but grants no capacity
admission. After the selected boundary is source reviewed, perform an inert
mapping and over-capacity trial with a useful outside-scratch refusal and
healthy neighbor; the single negative path cannot replace the full boundary
argument. `wsb exec` does not return guest process output, so removing the
writable share without another admitted transfer path cannot export the DLL.
No compiler child, native trust, package or release gate is credited here.

#### Offline VC++ v14 Sandbox provisioning trial — 6 December 2026

This is a runtime-prerequisite lab, not B1 compiler admission. The installed
`sandbox-mcp` v1.2.0 (source commit `b5ea2b2348c157581a3991dfc6064f19655e02d5`)
can explicitly provision `vcredist:x64` for an individual managed app run, but
its default does not install dependencies and a fresh Sandbox does not inherit
another guest's runtime. The tool's host cache and report distinguish a
provisioned run from a clean-machine result. The per-user Codex MCP registration
completed a JSON-RPC handshake reporting 27 tools, and the Windows CLI doctor
reported all five platform checks passing; the current Codex process may need
restart before it exposes the newly registered tools. A separate reusable
offline `.wsb`
profile was prepared under the operator's C: local application data at
`NevroTick/SandboxTemplates/vcredist-v14.51.36247/`; it maps only a read-only
installer/script directory and starts a bounded guest-local installer check at
logon. This profile selects neither the compiler image nor B1 execution.
The portable [template and guest script](../tools/windows-sandbox/vcredist-v14-lab/README.md)
are retained without the installer binary. Replacing the template's sole
`INPUT_HOST_PATH` placeholder with the exact inspected C: input path reproduced
the native-trial `.wsb` byte for byte. The original retained script matched
that trial; the later source correction below has a different hash and no
native result yet. A later rendered path or installer needs its own identity
and effective mapping checks.
Its `LogonCommand` can start before `wsb start` returns an ID, so it is limited
to disposable prerequisite setup and does not satisfy B1's pre-effect ID
custody. The source/configuration was frozen before launch and the returned
exact ID was captured for cleanup; startup without an attributable ID would
remain incomplete.

The host input is the Microsoft-signed x64 VC++ v14 installer, file version
14.51.36247.0, 18,731,856 bytes, SHA-256
`843068991daaa1f73ad9f6239bce4d0f6a07a51f18c37ea2a867e9beca71295c`.
The native trial used `.wsb` SHA-256
`a404d430046d7ba6fa6aa846d078c9541279a7064ab3a69299f45609c970417e`
and PowerShell source SHA-256
`5c4b89a46af4ea7c7e56aadd01ddfe13a1d71574827ab5538c1ad899558ee236`.
The script checks the installer hash, Microsoft Authenticode signature and
version in the guest; its already-present shortcut samples the installed x64
registry entry and two named DLL versions, not the complete runtime package,
otherwise invokes `/install /quiet /norestart` with a 600-second bootstrapper
limit. Timeout, reboot-required and failed/incomplete runtime states are
recorded without a ready result. The profile requests disabled networking,
vGPU, audio, video, printers and clipboard; requested XML is not an effective
state witness.

The first tool-managed guest's installer command timed out, and David also
installed VC++ in that same guest. Its later registry/DLL presence cannot be
attributed to the timed-out command. That guest was stopped. A fresh native
`.wsb` trial started as exact Sandbox ID
`0713ddf2-c0bb-400f-adcf-a9b667a9c76d`. Its guest status
`9ccd64f8-6139-46d2-986e-88eb5f2f2990` reached `ready` after an installer
exit code 0. The host-exported `status.json` is 616 bytes with SHA-256
`6bed885c5cdf52f54bea0b48b7fda259d2d240694cb6f80b25d71c3a5dd800b7`;
the main Burn log SHA-256 is
`022f351505f687de1023fef5071696713eb4f51b6724048a8ac997fed234f8cd`
and ends in `Apply complete, result: 0x0, restart: None`. Both component MSI
logs report successful completion. A separate `wsb exec` probe returned guest
exit 0 after checking the installed x64 registry version/flag, both System32
DLL versions at 14.51.36247.0, the input mapping and zero enabled network
adapters. The exact encoded predicate command and raw output were not retained
in the six exported files, so that check is a recorded session observation;
the exported status, registry probe and installer logs have narrower direct
readback. A fixed write attempt into the read-only input mapping raised
`UnauthorizedAccessException`, and the host input roster remained the two
expected files. The exact receipts are retained under the operator's C: local
application data at
`NevroTick/SandboxTemplates/runs/0713ddf2-c0bb-400f-adcf-a9b667a9c76d/output/`.
The writable output share was attached only after installation to export the
six listed receipt/probe files. It had no hard quota; the owned guest was then
stopped and `wsb list` returned empty.

**Disposition:** the fresh offline guest demonstrated this pinned VC++ runtime
setup, with an active Administrators-role installation actor and
provisioned-machine status.
It does not establish a clean-machine package prerequisite, the ordinary B1
compiler token, whole guest write confinement, bounded host output mapping,
effective compiler image custody or native product qualification. The next B1
action remains the capacity and actor method above; a future app-specific MCP
run may use explicit `--provision vcredist:x64`, but its own installer result,
guest runtime and product effects need separate readback.

**Source correction and rerun preflight:** a fresh review found that the
original script set `installerExecuted=true` before `Start-Process`, making a
launch failure look like execution. Its already-present shortcut could label a
registry-plus-two-DLL sentinel `ready` without establishing the complete
runtime. The retained source now sets the execution marker only after process
creation and reports `preexisting-sampled` with exit 3 for that shortcut;
`ready` requires a successful installer exit and sampled postcheck. Its
SHA-256 is
`633870c06eb7aae769eb53ff3fafcc520046ebc0d8fb892560fa37244c427222`.
The script and input copy match; PowerShell 5.1 AST parsing, the exact XML
render, the pinned installer and closed two-file roster pass. The prior native
receipt retains its original script hash and does not qualify this revision.
The planned fresh guest rerun stopped at preflight: native `wsb list --raw`
returned `StatusCode=Cancelled` after about 30 seconds, and MCP `sbx status`
timed out at 20 seconds. David closed his guest, but the same inventory failure
persisted. One exact user-owned `WindowsSandboxServer.exe` control-process
restart did not restore the API; no new guest or installer process was started.
That restart exceeded the Sandbox skill's normal guest-only teardown boundary;
no further host control-process action is selected for this attempt.
Hyper-V/HCS inventory was unavailable to the ordinary host token. Do not retry
native launch until the CLI reports an empty inventory and can return an exact
owned ID. The next run should retain a self-describing bounded probe file for
registry, both DLLs, effective network state and mapped-input refusal, plus
the guest exit and component logs. No fresh native credit is claimed for the
source correction.

#### Corrected VC++ v14 2 GiB Sandbox rerun — 7 December 2026

The later fresh inventory recovered. A clean isolated checkout at
`5bf4d27bd1a1b54235ed437a0d1fda083a18236d` admitted the corrected script
SHA-256 `633870c06eb7aae769eb53ff3fafcc520046ebc0d8fb892560fa37244c427222`,
the same Microsoft-signed 18,731,856-byte installer SHA-256
`843068991daaa1f73ad9f6239bce4d0f6a07a51f18c37ea2a867e9beca71295c`,
and an exact two-file, non-reparse C: input. The canonical lab template
remains at 4,096 MiB, SHA-256
`5df17c80f7a224530188407495afa8c9059d7339e0a21e2c0887ae3dacf60da5`.
A private render substituted the checked literal input path and changed only
`MemoryInMB` from 4,096 to the documented 2,048-MiB guest minimum. Its
835 bytes hash to
`774d62ed1b4ccca609821779349cc0a2d268d2eb4fdeb90de5c06108ae2912e1`.
Native `wsb start` returned the exact owned ID
`56d65955-b42a-45e7-bbe3-71352a60d9b1`, and immediate inventory contained
only that guest. The first `ExistingLogin` probe dispatch failed before payload
with `0x80070520` (no logon session). `wsb connect` hit its 45-second host bound,
but established a usable session; the subsequent exact-ID probe dispatched.
No second guest or installer retry occurred.

The guest status reached `ready` with `installerExecuted=true`, installer exit
0, and x64 registry/two System32 DLL versions at 14.51.36247.0. Its 616-byte
`status.json` hashes to
`95d007af971e0756ab876d853669ac6bd0f51c9ac15900a734b4344c0985230a`.
The Burn log ends `Apply complete, result: 0x0, restart: None`; both component
MSI logs report success status 0. The independent probe observed registry
`Installed=1`, text version `v14.51.36247.00`, both exact DLL versions, the
guest-mapped script/installer hashes and two-file roster, zero up network
adapters, active Administrators role, and `UnauthorizedAccessException` on a
fresh mapped-input write; the host roster stayed unchanged. The first probe
returned guest exit 2 solely because it compared the registry version as a
literal string to `14.51.36247.0`; its source/result were retained. A single
AST-clean readback correction compared parsed `System.Version` values, did not
reinstall, and returned host exit 0 plus guest `ExitCode:0`. Its 1,542-byte
`probe.json` hashes to
`3c0cca5da81b7db8c6fab54d29469c512e2867829b398c8b0139cb273e3875bf`.
The first probe, corrected source and all raw logs remain under the private
C: local application data directory
`NevroTick/SandboxTemplates/runs/56d65955-b42a-45e7-bbe3-71352a60d9b1/`;
`host/run-summary.md` SHA-256 is
`54cc08f94850d5b33d133337d4eb681de181759e4db6814bd726c91d42eb3f32`.

**Resource disposition:** Windows available physical memory was 5,103,252 KiB
just before launch and fell to 2,041,816 KiB, about **54 MiB below** the
selected 2,048-MiB host floor. The 2,048-MiB guest setting did not bound
aggregate host consumption; resource qualification is **incomplete**. The
owned guest was stopped promptly by exact ID. Immediate native inventory was
empty, MCP reported no guest, and available physical memory rebounded to
4,567,940 KiB. A later redundant native inventory call timed out at 20 seconds
with no output; it was not retried. The installer/readback pass is a pinned,
provisioned prerequisite observation. The exact memory readings and
stop/empty-inventory results are recorded in the session summary; separate raw
meter, stop, and immediate inventory outputs were not retained. The pass does
not establish a generally safe 2-GiB profile, clean-machine product or B1
compiler/package pass. Keep fresh host headroom checks and a margin for
measured variation before any new guest. The output share had no hard quota
and grants no B1 output-cap credit.

If later separately admitted, a simple owned `sandbox-mcp` compiler run may
supply development smoke evidence only. It leaves the B1 ordinary actor,
host-output/guest-write bounds and terminal descendant/transfer custody open.
A VHDX is one possible bounding method, not a baseline B1 requirement. This
trial selected no compiler or VHDX.

### B1 watchdog and relay source roster — 6 December 2026

The separate `windows_prestart_watchdog_relay_role` binds the intended x64
watchdog entry and six C# source inputs, the fixture script that generates the
relay entry, the relay's activation-module import, and the activation module's
watchdog launch. The role records the managed CLR host as unselected. Its source
hashes and selected edges are checked by strict configuration and product
admission, with source bytes rechecked after the captured snapshot. This is a
bounded source relationship: the fixture composes the relay; no concrete
non-test guest receiver or actual staged relay entry is admitted.

| Stage / skill | Requirement, action and evidence | Remaining status |
| --- | --- | --- |
| B1 planning — `plan-code-change`, `security-build-deployment` | Trace the fixture producer through relay, activation and watchdog under CHECK-20/26 and W11-W05. Keep the six C# files as intended inputs because no fixed watchdog compiler recipe exists. | Source roster bound; compiler recipe, emitted EXE and managed host unresolved. |
| Contract and static QA — `qa-contract-tests`, `qa-static-checks`, `qa-regression-selection` | Healthy role and strict/product admission pass. Omitted/crossed fields, false native status, repinned changed source, commented import, later watchdog-path override and post-snapshot drift refuse. | Lexical/hash checks do not prove PowerShell execution, CLR load or Windows effect. |
| Candidate review — `qa-pre-commit` | Independent source review found no remaining material defect after the fixture producer and host-status corrections. Selected local release-role, strict-policy and product-admission suites passed 85/85, 48/48 and 234/234. The closed Core policy reader admits its source bindings and still refuses mutation dispatch. The twelve intended staged files match their worktree bytes and have no unstaged delta. | Exact source/fixture and native qualification remain separate. |

The existing four-source helper DLL plan is separate from this watchdog EXE
route. Whole-guest writable capacity, hard host output bounds, exact ordinary
actor, mapping identity, loaded modules, effective policy, complete signed
MSIX and release evidence remain open. The Sandbox CLI inventory failure above
still bars a native launch. The next dependent B1 action is a reviewed hard
capacity/actor method, then an exact compiler/image and installed-load
qualification; this source row lifts none of those holds.

**Hosted integration repair:** the first published source candidate
`5d555d3` reached the portable-analysis suite in [Rust product checks run
47660390376](https://github.com/DavidOsipov/NevroTick/actions/runs/47660390376).
That suite reported 268 tests with one setup error: the synthetic
`test_equivalence_session_copies_complete_resolution_context` root lacked
`prestart_deployment_watchdog.cs`. Its handwritten fixture roster had omitted
the four newly required watchdog/relay-only files, although the actual copied
source reader required them. The follow-up adds exactly those four fixture
paths. The original failing test and its copied-source drift neighbor pass
2/2 locally; the complete affected portable-analysis module passes 198/198.
The other broad copied-root sites were complete on review. The first
hosted failure remains recorded. The exact repaired `f4121c8` head's
[Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47661134368)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47661134412)
both completed successfully. Portable product and explicit KE steps passed;
the PR41-only service job was skipped. This closes the hosted integration
repair for that head, not the newer observer source row or native qualification.

### B1 observer fixture EXE source role — 6 December 2026

The `windows_prestart_observer_fixture_role` records a separate source-only
image class for `nevrotick-prestart-observer.exe`. The fixture's C# here-string
is written to `observer.cs` and passed to the selected runtime `csc.exe` with
`/nologo /target:exe /platform:x64` and an output path. The fixture then hashes
the emitted local file, copies it to its test directory and invokes its
observer controls. Those are source-checked edges, not an observed compiler or
image result. The fixture exercises both `Invoke-PrestartObserver` and a direct
`PrestartObserverChild.Start` test branch; no claim that every case traverses
the PowerShell wrapper is made.

The four external C# files in `launcher_host_sources` are **not explicitly
passed** to that EXE compilation. `prestart_child.psm1` may load them
through Add-Type for the launcher host; `prestart_scm_window.cs` is conditional on `Test-Path`, and
the current source roster pins its present bytes. The Cargo service libtest
role separately produces a hashed build artifact with its own build identity.
An eventual staged observer path may select either image class only after
its actual producer and bytes are established; this row does not equate their
build outputs or authorize substitution.

| Stage / skill | Requirement, action and evidence | Remaining status |
| --- | --- | --- |
| B1 source planning — `plan-code-change`, `security-build-deployment` | Trace fixture here-string, C# source file, x64 compiler call, hash/copy and the two launch branches. Keep source, emitted image and installed load separate under CHECK-20/26 and W11-W05. | Compiler defaults remain active because `/noconfig` is absent; referenced assembly closure, emitted bytes and staged choice remain open. |
| Contract/static QA — `qa-test-planning`, `qa-contract-tests`, `qa-static-checks`, `qa-regression-selection` | Closed manifest/strict/product source admission and a post-snapshot bookend bind the six source files. Focused healthy/refusal cases cover omitted/crossed fields, x64 command, copy/hash/launch edges, false native status and later source drift. Rebound-source route cases reach the selected-edge refusal after updating test-local code and manifest pins. | Lexical source checks do not prove the PowerShell AST, C# compilation, CLR load, process effects or native policy. |
| Candidate review — `qa-pre-commit` | Six new focused Python cases pass. The first broad release-role run failed 8 cases and errored 4 because older synthetic roots omitted new inputs; those copied roots are repaired. A concurrently running product suite used two different in-flight source shapes, so its one failure is not candidate evidence. On the frozen source, release-role 89/89, strict-policy 49/49, portable-analysis 198/198 and Phase/Step 113/113 pass. Direct strict admission passes. | The full product-admission module ran 235 cases with two unrelated metadata generator 10-second timeouts; both exact cases pass 2/2 in isolation. The full local module remains incomplete; hosted exact-candidate admission and native qualification remain separate. |

The two frozen-run timeout cases were
`test_msix_handoff_marks_every_observed_leaf_and_leaves_all_production_slots_open`
and `test_msix_handoff_reconciles_both_pe_declaration_records`. Both stopped in
their fixture's `metadata/pipeline/__main__.py generate` subprocess after its
existing 10-second limit, before their own assertions. Their isolated 2/2 pass
does not convert the 235-case run into an all-pass result. No observer-role
assertion failed in that run.

An independent source review found two bounded claim gaps: the direct
C# Start call sites were not selected by the route guard, and the
external launcher-host C# inputs were described too strongly as absent
from implicit compiler inputs. The guard now binds both direct calls,
the source/output aliases and a positive direct-switch fixture case;
repinned route mutations challenge those edges. New handwritten locals
carry explicit types, and the record says only that the external files
are not explicitly passed to csc. After those repairs, the complete
release-role, strict-policy, portable-analysis and Phase/Step modules
pass 89/89, 49/49, 198/198 and 113/113 on the revised candidate. The
focused product-admission observer case passes 1/1; the earlier full
235-case module remains incomplete as recorded above.

The earlier watchdog/relay role and four-source helper DLL remain distinct. The
Sandbox inventory and hard whole-guest/output bounds still hold native B1
dispatch. No Core mutation, full Windows image, package or release gate is
lifted by this source row.

### B1 watchdog EXE fixed compiler-contract source child — 6 December 2026

**Handoff audit and scope.** At parent `825a9ee`, the B1 watchdog/relay role
names six intended C# sources and `prestart_deployment_watchdog.cs` contains the
EXE `Main`. The activation module selects `prestart_deployment_watchdog.exe`.
`test_prestart_mapped_deployment.ps1` copies an assumed prebuilt EXE into stage;
it does not compile one. The four-source `prestart_helper_build.py` plans a
separate DLL, and the observer fixture's here-string compiles a different EXE.
Therefore the prior rows do not bind a watchdog compiler command or emitted
watchdog bytes. The source of the six C# inputs and the launch name is present;
the Windows compiler, references, managed host and build/output owner remain
unobserved.

The bounded source child adds `prestart_watchdog_build.py` as a distinct,
nonexecuting compiler plan. It pins those six source files and admits only an
ordered Framework64 `csc` argument tuple: x64 EXE, no `csc.rsp` or implicit
standard-library selection, warning-fatal, no debug output, one fixed output
name and four explicit reference paths. The manifest and strict/product role
reader bind the recipe source with the existing watchdog source/launch chain.
This is a candidate command contract for a later owner; no current fixture
calls it to compile, and no legal Windows compile or reference-resolution result
is claimed. The existing role remains source-only and keeps its host unselected.

| Stage / skill | Independent expected result and selected check | Status |
| --- | --- | --- |
| B1 plan/security — `plan-code-change`, `security-build-deployment` | Preserve the watchdog EXE, four-source helper DLL, guardian in-memory Add-Type and fixture observer EXE as distinct image classes. The fixed command must contain the six actual watchdog inputs and the selected output name; it must not dispatch a compiler. | Source contract selected; compiler and reference bytes, legal compile, emitted image and actual host/launch are pending. |
| Contract/static QA — `evolve-data-contracts`, `qa-contract-tests`, `qa-static-checks`, `qa-regression-selection` | Healthy six-source admission and exact command succeed. Omitted/substituted/changed/linked source and omitted/reordered/ambient/crossed command refuse; manifest role and post-snapshot checks refuse changed recipe bytes or false native status. | Focused recipe 3/3, role 4/4, copied-source portable analysis 198/198, combined release-role/strict-policy 138/138 and direct strict entry passed locally on this isolated worktree. |
| Focused assertion sensitivity — `qa-mutation-testing` | In disposable copies of the exact recipe and six sources, remove source-hash comparison, remove command equality, or let an embedded-NUL path escape as `ValueError`. Run only the three new recipe tests for each variant. | All 3 selected faults caused their named test to fail or error; the unmodified 3/3 baseline passed. This is a selected Python sensitivity check, not a complete mutation inventory, a 95% critical-file score, or native compiler evidence. |
| Candidate integration/review — `qa-pre-commit` | Inspect the combined script, manifest, source reader, test fixtures and this task on the final working tree. Preserve the prior hosted and native evidence at its own identity. | Independent source review found no remaining material issue after the malformed-path and status repairs. At local candidate review, exact-candidate hosted results remained open. A broad direct-module `test_verify` invocation ran 235 tests and had 13 unrelated `test_windows_versioninfo` import setup errors; the affected watchdog product-admission case passed. |

The selected mutation packet is retained outside the repository at
`~/.local/share/nevrotick/b1-watchdog-mutation-20261206.json` (SHA-256
`c5aafa3c64e46daa5936c9e6e17ab999b15e7a47a697921fcd7a27cebd4b8ab3`),
bound to recipe SHA-256
`56a7d771d4385236c87b05dc01267734dc7082d9c88b861b1f1286952111e8da`.
The observed named test failures are limited to those three selected faults;
no full generated denominator or release metric is inferred.

**First hosted secret-scan refusal — 6 December:** draft PR #44's exact
`50c30b7` tree `1bedd8a7f02cda4e25b362d9e1ad8c6f8ce28071` failed the
[Repository security run](https://github.com/DavidOsipov/NevroTick/actions/runs/47677443409)
after its scanner controls passed. The redacted one-commit diagnostic found
one `generic-api-key` match in this recipe's line that paired the public
`prestart_actor_token.cs` filename with its SHA-256 pin. No credential value
was observed or printed in this task. The candidate now places the filename
and digest on separate lines and rebinds the recipe identity. Because the
required scan includes retained Git history, the source fix must replace this
owned draft branch's offending commit; appending a repair commit alone would
leave the failed line in the scanned history. This first security result stays
failed; at that point the replacement tree still needed its own hosted scan.

**Replacement-head hosted readback — 6 December:** signed `4bfa06f` (tree
`85b662c8e358b8bd828152d9b72a3855bc1c21de`) passed [Rust product checks
47678571937](https://github.com/DavidOsipov/NevroTick/actions/runs/47678571937)
and [Repository security
47678571884](https://github.com/DavidOsipov/NevroTick/actions/runs/47678571884).
The Linux portable-model job passed, including the affected copied-source
control and hosted `test_verify` discovery (235/235). The PR41-only service
job was skipped. Security inventory, full retained-history and working-tree
Gitleaks scans, workflow policy and security gate passed; four CodeQL jobs were
skipped under explicit deferral and supply no SAST result. This hosted pass
does not erase the first failed scan or the earlier local direct-module
`test_verify` setup errors. The selected mutation packet remains limited to
three faults; no 95% critical-file score or Core/Engine metric re-admission
is claimed. The native Sandbox, compiler/reference, actor, bounded output,
emitted/staged image, signed-package and release gates remain open.

The next dependent B1 step requires an observed ordinary compiler actor; pinned
`csc.exe`, configuration and exact reference bytes; a legal six-source compile;
protected input/work/output locations, hard whole-guest and host-output bounds,
mapping and DACL witnesses; an exact emitted EXE and actual staged selection.
Native dispatch also awaits recovery of the timed-out Sandbox inventory and the
existing B1/W11 custody gates. Later loaded-module, effective mitigation,
v3 admission, complete signed MSIX and release checks remain open. This source
child changes the verification manifest and cannot reuse historical Core or
Engine metric admission for a new product candidate.

### B1 fixture observer compiler-input source closure — 7 December 2026

The separate fixture-generated `nevrotick-prestart-observer.exe` source still
selected the Framework runtime's `csc.exe` while allowing ambient `csc.rsp`
and automatic standard-library selection. Its embedded C# uses types from
`mscorlib.dll` and `System.dll`; it does not select the four-source helper
DLL, six-source watchdog EXE or a Cargo libtest image. This source child
keeps that image class separate while closing the command's implicit reference choice.

The fixture now names `csc.exe`, `mscorlib.dll` and `System.dll` beneath the
same 64-bit runtime directory, refuses a missing input, and invokes one ordered
x64 EXE command with `/noconfig`, `/nostdlib+`, warning-fatal and debug-off
switches plus the two explicit references. The code-owned source pin, strict
reader and manifest bind that command block, its reference names and the
unchanged wrapper/direct-launch branches. A repinned source change that
removes either implicit-input exclusion, crosses a reference or changes the
invoked compiler is refused by focused controls. The exact runtime executable
and reference **bytes**, their ownership, a legal Windows compilation, emitted
EXE, actual load, policy and package status remain unobserved; this is source
contract preparation under B1/W11-W05/CHECK-20/26 only.

The one-case pre-fix control failed at the expected old three-flag tuple.
After the source and binding change, four focused observer-role controls and
the complete 89-case Windows release-role module passed in an isolated WSL
worktree.
The receiving `verify.py` product-admission control, mandatory strict-policy
control and direct strict entry also passed. These Python/source results do
not qualify PowerShell parsing, `csc.exe`, native actor/capacity, the selected
image, signed MSIX or release. Before a native dispatch, retain the existing
hard whole-guest and host-output bounds, mapped-object/actor/DACL witnesses,
and independently pin the actual compiler/reference bytes and resulting image.
The changed role manifest and strict reader create a new product source identity;
historical Core/Engine metric admissions do not transfer to this candidate.

### B1 guest-only fixed-volume capacity probe — 7 December 2026

The current `sandbox-mcp` inventory was empty. After measuring 6,999,656 KiB
of available host physical memory and 162,323,836,928 free bytes on host C:,
one owned, offline 2,048 MiB disposable guest (`6788f0c2-8934-4e58-90e3-8bb13b6d0c28`)
ran a **guest-only** DiskPart capability probe. The guest agent's
`WDAGUtilityAccount` session created a fixed 64 MiB VHDX under its private Temp,
attached it as a 65,990,656-byte NTFS R: volume, and attempted a 60 MiB
sequential write. The write stopped at 53,477,376 bytes with the observed
`There is not enough space on the disk` error; 151,552 volume bytes remained.
DiskPart detached the VHDX, the owned guest was stopped, and a final MCP
inventory reported no running Sandbox. No compiler or product image ran, and
no B1 input or output mapping was admitted. The MCP's own guest-writable C:
output mailbox carried the selected receipt; this experiment did not establish
its hard capacity or map it to the B1 output method. The probe changed no
account or host security setting.

The exported 515-byte guest observation has SHA-256
`ebfb559f95b5bb26197a3779e9d9f6c45a98157f2912d030ee01362ea27102e0`;
the MCP audit log has SHA-256
`1dad62a2696d2db805b65af54d80daaf032527ffd873cc2856f4e038ab1572a5`.
Both are retained privately in `~/.local/share/nevrotick/b1-capacity-20261207/`.
This supports only a fixed-volume **guest scratch** capability on this guest
build. It does not establish a host C: VHDX share, effective mapped-object
identity, a whole-guest write bound, a standard-user compiler token, protected
DACLs, or terminal descendant custody. The B1 native compiler dispatch remains
held. Re-entry requires a reviewed C:-only host-output/mapping and guest-scratch
method with exact capacity/identity witnesses and an ordinary primary-token
owner; then run the inert mapping and over-capacity neighbors before the
compiler child.

A subsequent source review of pinned
[`sandbox-mcp` v1.2.0](https://github.com/shanselman/sandbox-mcp/blob/v1.2.0/src/core.js#L307-L346)
found that its start path always shares the run's host `out` directory writable
at guest `C:\sbx\out`, including offline runs. Its allowed-root setting
constrains copy-in, not that share. A fixed-capacity B1 output share alone would
therefore leave another guest-writable host path. The compiler owner also uses
guest C: scratch, which the R: probe did not bound. This is a source-level
method limitation, not a general impossibility result. The previously selected
fixed-disk VM route remains blocked by the recorded ownership/media/headroom
preflight; a changed VM environment or a reviewed Sandbox method must cover the
entire writable guest backing and every host share before native B1 dispatch.

### B1 observer fixture PowerShell parser readback — 7 December 2026

One owned offline 2,048 MiB Sandbox (`c3941ce9-aa2d-4e95-bae5-021314090577`)
received only the staged 33,716-byte `test_prestart_observer.ps1` fixture.
The host and guest SHA-256 both matched
`c5e243dc0ddd7501779b0c6bed1150155e7a5b1f21632340e82569bf3405d66a`.
Windows PowerShell 5.1.26100.10068 parsed it with zero syntax errors and
found exactly one active `& $compiler @compilerArgs` command AST node. The
source and its compiler were **not executed**. The 451-byte guest receipt
has SHA-256 `e89e4d69726219fa94de5afa545195599c9388e569cf6f1e084208e709ac93af`;
the MCP audit has SHA-256
`545053d01dae11cb5c34817b5bea3dc00acb2fbbaa997ed0c152083cdcfa144c`.
Both are retained privately in `~/.local/share/nevrotick/b1-psparse-20261207/`.
The owned guest was stopped and final inventory was empty. This establishes
only native parser acceptance of the staged fixture text. It supplies no
compiler/reference-byte custody, legal compile, emitted image, standard-user
execution, hard output bound, or B1 qualification; the native dispatch hold
above remains.

### Integrated staged portable and Windows cross-build checkpoint — 7 December 2026

At this earlier checkpoint, the **uncommitted, staged** integration was based
on `e4cd3a9` and had 23 changed paths. The retained receipts bind the checked
source files; later documentation of those results does not change their Rust
input bytes. That checkpoint combined the reviewed B1 observer-source, Q-S09
Engine timing, S3 journal guard, statistics late-assessment/readback, archived
UI dependency, CodeQL readback and task/plan children. No Cargo lock or selected
dependency graph changed. A first verifier attempt used the ordinary 8.1 GiB
WSL tmpfs; it was stopped after four early controls and **before Rust
compilation** when the
earlier successful rows' approximately 7.5 GiB scratch peak was reconciled.
That attempt is incomplete; its owned process and scratch retired.

The configured `scripts/verify.py` was then run in the previously reviewed
private 16 GiB **capacity** tmpfs method, adapted to this exact checkout and
the current 595-package admitted vendor. It retained four-CPU affinity,
1,500-second outer and 1,490-second inner row limits, a 2 MiB log limit,
512 MiB scratch/evidence free-space guards, the 4 GiB available-memory-plus-swap
guard and the verifier's normal inner process limits. The fresh nested
preflight passed source admission, read-only isolation, effective inner limits
and a real separate tiny-filesystem `ENOSPC` control. Sixteen GiB is a
filesystem ceiling, **not** reserved memory or a hard aggregate RAM quota.
All four rows used no network or D: disk and left their host scratch empty.

| Exact staged row | Result | Elapsed seconds | Retained receipt SHA-256 |
| --- | --- | ---: | --- |
| Portable default | 52/52 lanes; 1,711 ordinary, 403 doc and 1,128 optimized tests passed | 441.519 | `c962d453281fab03de0c2de1876058e064363481bce3be89398c0fb31b96124a` |
| Portable `engine-ke-association` | 53/53 lanes; 2,100 ordinary, 404 doc and 1,517 optimized tests passed | 506.928 | `f2fb6a668f72ac02de5b7a27e4547e10187fdc87e779ca632fc7515915f19429` |
| Windows target default | 35/35 compiler, Clippy, UI/Observe release-link and static artifact lanes passed | 430.937 | `b6fd03688d99c5237574506d1172cbbe888b6f0522009ea1a1b3c6063bbb2ef5` |
| Windows target `engine-ke-association` | 35/35 corresponding static lanes passed | 437.952 | `164e0886e24bfc954539b8b4bb62bc394aa2b6d1ba819b1879d55fc245a1e104` |

The exact receipts and raw logs remain under
`~/.local/share/nevrotick/v1-rust-integrated-20261207/`. Independent portable
readback reconciled every selected test with discovery and execution, zero
skipped/ignored/filtered cases, both owner exits, 854 current source hashes,
31 checker hashes and empty scratch. The Windows rows each bind 868 source
inputs and export matching UI/Observe EXE and PDB bytes. The verifier's
`windows-msix-inspect` still reports incomplete assembly inputs; these are
cross-build and static PE/resource/import checks, not native Windows execution
or an assembled, signed or installed MSIX. The separate 74-case Q-S09
statistics fixture repair and archived UI build retain their own evidence.

At that earlier checkpoint, advisory freshness, exact-candidate hosted checks,
Engine/Core metric re-admission, native actor/mapping/capacity/compiler
custody, package signing and release approval remained open. The required
90% security-primitive line and
95% per-critical-file mutation thresholds are unchanged; no full mutation
campaign was run for this checkpoint. At that time PR #1 and #2 still needed
current branch review, and PR #45 conflicted with `main`; this staged integration
was not a merge or release result.

**Open-PR source reconciliation — 7 December:** a fresh read-only comparison
found that [PR #45](https://github.com/DavidOsipov/NevroTick/pull/45)'s unique
Q-S09 timing changes are already in the staged integration; its stale stacked
base conflicts with merged Q-S02 work and newer `main` documentation.
CodeRabbit completed the
review of that PR head without an actionable comment, which does not qualify
the staged combination. [PR #2](https://github.com/DavidOsipov/NevroTick/pull/2)'s
archived Vite package and lockfile bytes initially matched the staged
candidate, but its `6.4.5` is affected by the network-exposed dev-server
advisory recorded in [UI-M0](ui-m0.md#archived-v02-dependency-pr-2-candidate--7-december-2026).
The staged integration now selects patched `6.4.6` and updates the required
archived checksum manifest, so the old PR #2 bytes no longer match. CodeRabbit
skipped requested reviews of bot-authored PRs #1 and #2 because their authors
have no assigned review seats; neither skip is a review pass.
[PR #1](https://github.com/DavidOsipov/NevroTick/pull/1)'s broad Renovate
`config:recommended` is absent from the candidate. Independent review found
that it could propose updates across frozen patched Cargo sources and the
archived npm prototype without a repository-specific proposal scope or age
filter; existing guarded graph admission remains separate. Both PRs remain
unmerged pending repaired candidates and CodeRabbit review. David confirmed
that he cannot assign the bot review seats now and directed both bot PRs to
remain unmerged. The old PR heads' checks do not qualify the combined staged
tree. Sign and publish the integrated tree for its own review and hosted checks
when the owner is available; close superseded PR #45 only after that
integration lands.

### Final staged Q-S02/Q-S09 Rust source checkpoint — 7 December 2026

The staged Engine source was extended after the preceding checkpoint with the
closed `StoppedSendPosition` projection. The first configured portable default
attempt on that revision passed its compiler lane but failed at
`clippy::must_use_candidate` when the method-level `#[must_use]` attribute was
temporarily removed. It is an **incomplete** attempt, retained under
`~/.local/share/nevrotick/v1-rust-final-20261207/`. The attribute was restored
and no Cargo manifest, lockfile or dependency graph was changed. The final
Rust source binding was frozen at staged tree
`02418cd4f21f6b0cd5ac9700a38846d85c449d22` before documentation-only
checkpoint edits; the task/plan documentation files edited afterward are
outside the verifier's protected source and checker maps.

Using the same admitted read-only vendor/toolchain and isolated WSL method,
the restored source passed these four **new** configured rows. Their retained
receipts and raw logs are under
`~/.local/share/nevrotick/v1-rust-final2-20261207/`.

| Row | Observed result | Elapsed seconds | Receipt SHA-256 |
| --- | --- | ---: | --- |
| Portable default | 52/52 lanes; 1,711 ordinary, 403 doctest and 1,128 optimized cases passed | 432.721 | `00e71b140c8e9381848e13a729cd18d12893874d28cf191d6e82c8a48a7f0e32` |
| Portable explicit KE | 53/53 lanes; 2,100 ordinary, 404 doctest and 1,517 optimized cases passed | 507.979 | `657817b0ddd5eef8a3e225817ecff45bf071ae8ffa8a51bdce1c66e0f3ad1802` |
| Windows target default | 35/35 compiler, Clippy, UI/Observe release-link and static artifact lanes passed | 429.438 | `93eb7679ab9a3f86b733a1017cb8a010a6e15af2bc20dc86cfb9fa9b04b78385` |
| Windows target explicit KE | 35/35 corresponding static lanes passed | 438.203 | `c80175cbd5a65769414ba810e3250b141b5ce90eaea282acce642830b634978b` |

The nested preflight and outer supervisor retained the prior 16 GiB tmpfs
**capacity** ceiling, four-CPU affinity, 1,500/1,490-second row bounds, 2 MiB
log bound, 512 MiB scratch/evidence guards and 4 GiB available-memory-plus-swap
guard. Sixteen GiB was not reserved memory or an aggregate RAM hard quota.
The owner reported exit zero and empty scratch for all four final rows.
Required named case selections matched discovery and execution. JUnit cases
had no skipped or failing entries, and doctests reported zero ignored cases.
The Windows receipts bind 868 source inputs, expose
matching UI/Observe EXE and PDB identities, and report
`native_windows_execution = not performed` and `assembly_ready = false`.
Independent readback rehashed the four receipts, source/checker maps, tool
and export identities, and raw logs without finding a material mismatch. The
529 Windows library hash entries matched the admitted inventory; the Windows
verifier rehashed the payloads during each row, while this readback did not
repeat all 529 payload hashes.

The exact staged source also passed configured dependency/advisory rows in
both default and explicit KE profiles: **30/30 lanes each**, including Linux
and Windows `cargo-deny` results. Their receipts are under
`~/.local/share/nevrotick/v1-final-engine-dependencies-20261207.Chma0vTS/`:
default SHA-256
`52fc9d306de23524240b85953644ac1a0384328c479a13e34408c4257c30e6dc`
and KE SHA-256
`b19c2b3fa735a301da7754a9c1c1420ad88fa4836c01938133620c94e9b8f280`.
Both bind 854 current source hashes, the unchanged Cargo.lock and the fresh
acquisition receipt SHA-256
`34df7616fdd772a1e76a410b6cca78a1063870214050b3c21258ddb0273f636b`.
That acquisition remains a time-limited snapshot; the earlier dependency
receipts for source before the restored `#[must_use]` have no exact-candidate
credit. The private acquisition and row scratch retired without a host mount.

The separate Q-S09 in-memory statistics fixture passed 76/76 after rejecting
unissued coverage gaps. These Rust rows do not close current Engine/Core
coverage or mutation admission. The 90% executable-line and 95% per-critical-
file mutation requirements remain unchanged; no full mutation campaign was
run. Exact-head hosted checks, actual Windows actor/mapping/descendant
custody, complete and signed MSIX, installed-package and release approval
remain open.

### Q-S09 historical series source-context Rust checkpoint — 7 December 2026

The integrated Engine candidate now carries its original checked managed
`SourceContext` into the genuine `SeriesReport`, including a report with no
slot facts. Borrowed source-identity and configuration getters expose immutable
history only. The actual public acquisition consumer and private managed
fixtures exercise completed, replaced-configuration, early-Stop and unmanaged
neighbors. The early-Stop control latches Stop before execution, supplies no
scheduled control job, replaces the installed configuration after preparation,
and requires the report's original revision without a socket attempt or send.
The [Engine task](engine-transport-pilot.md#q-s09-original-series-source-context--7-december-2026)
owns the contract and the still-open Q handoff.

Four development attempts preceded the final frozen source. The first
configured portable default row failed at an unnecessary qualification in a
private test. The second passed compilation but failed Clippy's 100-line test
helper limit. A third row was stopped as incomplete after independent review
found that the new Stop test's zero-delay schedule would mask its prelatched
Stop. A fourth compiled the product but failed on a test-helper boxed-error
type conversion. Each cause was repaired without weakening the gate; the
failed/partial logs remain under
`~/.local/share/nevrotick/v1-rust-context-20261207.UHQt3JBF/`
and sibling `-r2`, `-r3`, `-r4` directories. No attempt is counted as a pass.

The first passing source ran through the configured isolated WSL method under
`~/.local/share/nevrotick/v1-rust-context-20261207-r5/`. Independent staged
review then found three test-local explicit-type omissions in two protected
Engine test files. Those annotations changed the source hashes, so the r5
receipts remain historical for their earlier staged tree. The corrected final
source ran under the same method in
`~/.local/share/nevrotick/v1-rust-context-20261207-r6/`.
Its first preflight stopped before product execution because the outer
launcher omitted the four-CPU affinity; the failed result is retained as
`ram-preflight-attempt1.json`. Reapplying the existing affinity made the
preflight pass without changing product source. It checked a 16-GiB private
tmpfs **capacity** ceiling, an ENOSPC negative control, ordinary UID,
four-CPU affinity and fixed inner limits.
Outer rows had 1,500-second wall limits, a 2-MiB log limit, 512-MiB
scratch/evidence floors and a 4-GiB available-memory-plus-swap floor; this
does not establish an aggregate RAM hard quota. All four row owners reported
exit zero, no resource stop and empty scratch after cleanup. Independent
readback rehashed every protected source file against each receipt: 854/854
portable and 868/868 Windows-target inputs matched. The default and KE maps
match within each target family. Task/plan documentation is outside those
protected source maps and was updated after the rows.

| Configured row | Result | Outer elapsed seconds | Receipt SHA-256 |
| --- | --- | ---: | --- |
| Portable default | 52/52 stages; 1,712 ordinary, 1,129 optimized and 403 doctests passed; Engine 323/323/90 | 441.620 | `23efd835f4f2b53f353082371eb9e03713e1593a23296145e71917542cf5cd14` |
| Portable explicit KE | 53/53 stages; 2,101 ordinary, 1,518 optimized and 404 doctests passed; Engine 712/712/91 | 512.240 | `c738cba63b53f3f98e3458a34d3e35ea55d86fd9cb7032a6b01c24c68d607062` |
| Windows target default | 35/35 compiler, Clippy, UI/Observe release-link and static artifact stages passed | 435.760 | `f6feb6fa11b63b54b0c853e7f764b1ad2ddfce34c6027822a5a61e1168dd5562` |
| Windows target explicit KE | 35/35 corresponding static stages passed | 463.941 | `174cd1e7b7eb5014e11aedcf44a658cbd1791b65b4d2078816d86c13727d6344` |

The configured managed early-Stop case appears in discovery and passed in both
ordinary and optimized Engine selections for both portable profiles. Both
Windows receipts say `native_windows_execution = not performed` and
`assembly_ready = false`; cross-builds do not qualify actual Windows actor,
mapping, descendant lifetime or an installed complete MSIX. The earlier
exact-source dependency/advisory rows bind source before this Q-S09 change.
The unchanged Cargo graph and corrected source were admitted again through
`scripts/verify.py --lane dependencies` in both `default` and
`engine-ke-association` profiles. Each current-source row passed **30/30**
Linux/Windows graph, advisory, bans, licence and source stages with no failed
lane; independent readback matched all 854 protected inputs, the same
time-limited acquisition receipt and empty scratch. The receipts are under
`~/.local/share/nevrotick/v1-dependency-r6/`: default SHA-256
`6b7a87201509f33ec0041bfd340a733056bdad7d42b057913efe522ebabff90d`
and KE SHA-256
`bd6ddc4e85a0e02fabb572311f7a2ead71da12bac8ac661b4d6dde1537ea1150`.
The advisory snapshot was acquired on 7 December at 02:04 UTC and both rows
verified it within its 24-hour admission period; this is no future freshness
grant. Current Engine coverage and mutation policies are likewise not
rebound; the 90% executable-line and 95% per-critical-file mutation gates
remain, with campaigns closed. The user selected targeted new-test challenges
when needed, not a full-suite mutation campaign. No hosted exact-head or
release result is claimed for this unsigned staged candidate.

### B1 guest C-volume shrink and disk-full feasibility — 7 December 2026

This follows the earlier fixed R: scratch probe without treating that separate
volume as a limit on guest C:. [Microsoft's NTFS shrink procedure](https://learn.microsoft.com/en-us/windows-server/storage/disk-management/shrink-a-basic-volume)
permits an administrator to shrink a basic volume, subject to its actual
minimum size and unmovable files. The narrow question was whether the
disposable Sandbox C: volume could itself be reduced and stop ordinary file
writes before any B1 compiler dispatch.

Host preflight reported 9,956,988 KiB available physical memory and
160,350,605,312 free bytes on C:. The first owned, offline, 2,048-MiB
`sandbox-mcp` guest
(`2518c4b1-5ca8-48ec-965f-3edd2df09b79`) ran only DiskPart inventory and
`shrink querymax`. It reported one 80-GB disk, one NTFS C: volume and 79,203 MB
as the then-maximum reclaimable amount. Its 1,309-byte guest receipt is retained
privately at `~/.local/share/nevrotick/b1-c-shrink-query-20261207/guest-query.json`
(SHA-256 `9e3d2d1e3f0005101cee514583f68dbd1c36a0e8ab0902aa8b6cd2fb3d716894`);
the MCP audit is SHA-256
`70e5c60fe753c837d52e5fdb16ca42423d50967d78205d0412534f1fab5d80c7`.
The guest was stopped and inventory returned empty. This was a capability
query, not a C: mutation.

After a fresh empty-inventory and host-headroom check (9,744,052 KiB
available physical memory; 160,349,413,376 free C: bytes), a second owned
offline guest (`f46545dd-42a6-446a-acc6-cf35d818625c`) reduced C: from
85,764,059,136 to 8,590,962,688 bytes using an exact 73,598-MB DiskPart
shrink. A second attempt toward 4 GiB **failed** with Virtual Disk Service
error `-2147211916` (minimum volume size), despite a 5,604-MB `querymax`;
the C: size stayed at 8,590,962,688 bytes. Do not infer that `querymax`
guarantees an arbitrary smaller target.

An inert `FileStream` writer then kept a 64-MiB reserve, wrote repeated 16-MiB
non-sparse buffers with `WriteThrough` on guest C:, and stopped after
5,838,471,168 successful bytes with Windows disk-full `IOException`
`0x80070070` (`-2147024784`). The file length matched those successful bytes;
13,086,720 bytes remained free at refusal. Releasing the reserve restored
80,195,584 free bytes for readback. The writer's maximum planned attempt was
7 GiB. No compiler, product image, native policy or host security setting ran
or changed. The three guest receipts are retained privately under
`~/.local/share/nevrotick/b1-c-shrink-trial-20261207/` with SHA-256 values
`26b846760b60fbdb6ce84e85babcf7ef87094347768a835f005f2b2c09e278c9`
(successful shrink),
`cb4f8b970cb6541f3d5cc74cabb0fca31fd2431c20b034ee8cb24155e88dcda0`
(failed smaller shrink), and
`9bd8b57a98bbcb458c9f2ce3fb6129120f1ac0938fa58c19897ea912c80dc9e4`
(disk-full write). The second MCP audit is SHA-256
`9c16299ad056543ba7b84e53a440ebe9b709f44a111059ca2952ff1802e235ca`.
The guest was stopped; final MCP inventory was empty. Host C: still had
160,109,785,088 free bytes after disposal.
Host preflight and final empty-inventory readbacks were observed in this
session. The retained guest JSON and MCP audits record guest actions and
stops, but do not contain those separate host and inventory readbacks;
writer implementation details are likewise session-attributed.

**Disposition:** this establishes a guest C: volume-cap mechanism and a
reached disk-full refusal for this disposable guest. It does not bound other
guest volumes that might be created later, the always-writable MCP host `out`
mapping, another host share, or the whole B1 run. It does not establish the
ordinary primary token, effective mapped-object/DACL identity, compiler and
reference bytes, native descendant custody or an emitted image. Keep compiler
dispatch held. Next, select one complete host-output method: a fixed-size,
C:-mounted NTFS VHDX containing *every* writable share including MCP home, or
a separately owned native `wsb` route with one bounded output share. Review
the current planner's D:/nested-mount refusal before any C:-mounted output
change. In a fresh exact profile, observe all effective writable volumes and
shares, pair an inert healthy write with an over-capacity refusal, and verify
the ordinary token and terminal Job ownership before admitting the compiler.

#### B1 complete host-output method selection — 7 December 2026

A read-only challenge of the fixed B1 share planner and pinned `sandbox-mcp`
v1.2.0 source confirmed that MCP always adds a writable host `out` share,
including offline. Moving only `C:\SandboxOutput` to a fixed volume would
therefore leave that second host path uncapped. Relocating MCP's home before
its process starts could put both shares on the same volume, but still needs
effective-share and backing-volume evidence. For the **next source design**,
select native `wsb` with one explicitly owned writable output share on a
fixed-size C:-mounted NTFS VHDX. This choice starts no native run and does not
qualify the method.

The current [B1 share planner](../tools/windows-sandbox/prestart_helper_mapping.py)
uses the [direct-drive path guard](../tools/windows-sandbox/artwork_pri_controller.py),
which refuses more-specific WSL mounts and does not authenticate a Windows
NTFS folder mount point. Merely permitting a C: mount path would leave a
replacement window: a host actor with mount or ACL authority could change the
mount or directory after WSL admission and before path-based `wsb share`
resolves it. The guest could then write to ordinary host C: while the later
two-file collector still passes.
Keep the shared direct-drive guard unchanged. The B1-specific source method
must bind the exact attached fixed VHDX, volume and mount identities, capacity,
protected ACL and held directory identity to the share effect; exclude every
other writable host share and same-account writer. Its fresh native trial must
establish an OS-enforced cap on **all guest-writable backing** before compiler
writes, enumerate and exclude any additional writable volume or share, and
prevent later expansion. It must separately prove host VHDX capacity, ordinary
primary token, effective mapping, terminal Job custody and exact output
transfer, with healthy and crossed or over-capacity refusals. Elevated host
ownership and these observations are still missing. The disposed guest C:
shrink trial is feasibility evidence for its own instance only. Compiler
dispatch stays held; no Sandbox was launched in this selection pass.

### Q-S09 issued history and UP-UI-07 sample combined Rust checkpoint — 7 December 2026

The signed `5bf4d27bd1a1b54235ed437a0d1fda083a18236d` main integration
subsequently passed its exact-commit hosted [Rust product
checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47778275667)
and [Repository security](https://github.com/DavidOsipov/NevroTick/actions/runs/47778275642).
The hosted UI-M0 portable job's product and explicit KE steps succeeded; the
PR41-only inert service job was skipped, and the security workflow's CodeQL
jobs retained their existing deferral. Those passes bind the published parent,
not the changed candidate below.

The r9 candidate combined the [Engine issued-without-report source
child](engine-transport-pilot.md#q-s09-issued-request-without-a-transferred-report--7-december-2026)
and the [About unknown-result sample](slint-gui-handoff.md#up-ui-07-unknown-installation-sample-reconciliation--7-december-2026).
The UI source gate passed **546 active / 546 used** IDs with contract revision
7 and zero errors; 145 focused Python codegen/coverage/native controls passed.
Independent UI review found a stale revision-six Rust assertion, corrected
before the configured combined rows. An independent Engine source review found
no material issue with the distinct issued/unreported position.

Two development rows were incomplete before the changed product tests. The first,
under `~/.local/share/nevrotick/v1-rust-context-20261207-r7/`, stopped at
Clippy's 100-line limit in a changed Engine test helper. The second, under
sibling `-r8/`, passed that point but stopped at Clippy's duplicate-match-arm
rule in the UI fixture. Both causes were repaired without suppressing either
lint. Their logs and receipts retain the failures; neither receives pass
credit. The corrected source used the existing nested WSL isolation and
private 16-GiB tmpfs *capacity* method in sibling `-r9/`. Its preflight
checked an ordinary UID, four-CPU affinity, ENOSPC refusal and fixed inner
limits. Each outer row had a 1,500-second wall limit, 2-MiB log cap,
512-MiB scratch/evidence floors and 4-GiB available-memory-plus-swap floor;
these sampled guards are not an aggregate RAM hard quota. All four row owners
reported exit zero, no resource stop and empty scratch after cleanup.

| Configured row | Result | Outer seconds | Receipt SHA-256 |
| --- | --- | ---: | --- |
| Portable default | 52/52 stages; 1,715 ordinary, 1,130 optimized, 403 doctests; Engine 324/324/90 | 440.548 | `85d388fd26cc3ded4e04fb764fc546fb3706af08249625335fa08ce19fecef1d` |
| Portable explicit KE | 53/53 stages; 2,104 ordinary, 1,519 optimized, 404 doctests; Engine 713/713/91 | 508.206 | `ebdb4594d7819d62a42c3bfafe2def639558a3a0a5a96297459ed97ea905f3ea` |
| Windows target default | 35/35 compiler, Clippy, UI/Observe link and artifact stages | 436.689 | `63b9eee38410250105593395c38622a5331faf7161c066528779cace51e8c831` |
| Windows target explicit KE | 35/35 corresponding static stages | 459.338 | `295b7c26f12722ecea3f6e7a0a2134f67fc535c43a8c31375d735fc9d3b2b23b` |

The r9 readback rehashed **854/854 portable** and **868/868 Windows**
protected source inputs against their receipts. The named issued-without-report
case was discovered and passed in ordinary and optimized Engine selections
in both portable profiles. Both unknown-reconciliation cases and the corrected
catalog publication case passed in the UI ordinary selection. The Windows
receipts explicitly say `native_windows_execution = not performed`; source
cross-links and static import checks do not qualify the Windows actor, installed
package, actual update or native clock work. Current Engine metrics, durable Q
handoff, production UI semantic approval, full MSIX and release acceptance
remain open. Both current-source dependency/advisory profiles then passed
**30/30** stages each with the same retained acquisition receipt, SHA-256
`34df7616fdd772a1e76a410b6cca78a1063870214050b3c21258ddb0273f636b`.
The default receipt SHA-256 is
`6edbc2e4be45ad4982c7d23021687853eb0fc4c6675f9d79368270483645054e`;
the explicit KE receipt is
`41e264e551054bc7d151a456a067cce9dbae87952f37ed84575510d1327b55f1`.
Both independently matched **854/854** protected source bytes and identical
source maps. This snapshot was acquired at 02:04:25 UTC on 7 December and is
valid only for its 24-hour admission window; the result is no future advisory
freshness grant.

**r10 confirmed-target follow-up.** Independent pre-commit review found that a
fresh Check after an installed sample could re-offer the fixture's fixed target.
The first repair covered only the immediate Installed phase; a second Check
after No update still re-offered it. The final receiver retains the confirmed
target across repeated generations after both known completion and installed
reconciliation. Selecting a different code-owned sample scenario explicitly
resets that session-only fact. Two new Rust controls require repeated No update,
inert old/fresh Yes callbacks, a same-scenario no-op and a useful distinct
scenario. The reviewer found no further issue in the focused repair. These
changes supersede r9's source binding; its rows and advisory maps above remain
historical evidence for r9 alone.

The corrected r10 candidate passed the same configured isolated WSL profile.
Each row used the 1,500-second outer limit, private tmpfs scratch, four-CPU
affinity and the retained inner limits; the scratch was empty after cleanup.

| r10 configured row | Result | Outer seconds | Receipt SHA-256 |
| --- | --- | ---: | --- |
| Portable default | 52/52 stages; 1,717 ordinary, 1,130 optimized, 403 doctests | 436.313 | `93a0eb11d856c10135fdabeda1e4be017dd33d8d84e96948e20e145c5d14b51b` |
| Portable explicit KE | 53/53 stages; 2,106 ordinary, 1,519 optimized, 404 doctests | 524.565 | `255d534c42e859f3e6ee2a9bbbd5410b1b5ecd358546d050d444619417cadaa3` |
| Windows target default | 35/35 static stages | 433.537 | `93a4bca26669fb583d161110500845b3dd72712495c14929142c01f7ac87a8e8` |
| Windows target explicit KE | 35/35 static stages | 442.566 | `207d7af030a6262d25494836671e20e526823c1fedb5467d814dc6104f5c8960` |

Independent readback matched **854/854 portable** and **868/868 Windows**
protected source inputs. Both new UI cases passed by name in ordinary tests in
both portable profiles; the Q-S09 Engine case remained discovered and passed
in ordinary and optimized selections. The Windows rows explicitly record
`native_windows_execution = not performed`. A separate
`python3 -B scripts/check-strict.py` invocation passed, and
`python3 -B scripts/check-ui-text.py --root <this checkout>` reported
**546 active / 546 used** IDs, contract revision
7 and zero errors. The first r10 dependency attempt used the host's default
advisory pointer, which referred to a different lockfile, and stopped at
admission without product credit. Reusing the exact retained 7 December
acquisition receipt, SHA-256
`34df7616fdd772a1e76a410b6cca78a1063870214050b3c21258ddb0273f636b`,
both r10 dependency profiles passed **30/30** stages and matched **854/854**
current source bytes. The default receipt SHA-256 is
`2967973d74bb50066f1f5e26975d4a9092f7855d31e65c067b0100ed3ec171fd`;
the explicit KE receipt is
`088ccfefc750b0b1844d621584d11fe109c0b1b3dbd750f177e5ffaebe3b05aa`.
The advisory snapshot is valid only within its recorded 24-hour window.
Current Engine metrics, live Q scheduler/writer, durable update reconciliation,
native Windows, complete MSIX and release acceptance remain open. No broad
mutation campaign ran.

### serde_json advisory remediation — 7 December 2026

The exact `fd4b06c` [Rust product job](https://github.com/DavidOsipov/NevroTick/actions/runs/47810927691/job/146600934954)
refused the default graph at the advisory check for RUSTSEC-2026-0649 and
RUSTSEC-2026-0650. Both product execution profiles were unreached. The separate
Repository security workflow passed. Scoped local verification for QA-S01
passed the 89 role tests, two strict/product admission controls, the strict
workspace policy and formatting. The local portable run was stopped after
learning of the advisory refusal. It had reached formatting and the inert
patch controls, with no completed Engine result. Its earlier advisory input
does not establish current dependency acceptance.

David approved the [exact root update](../docs/nevrotick-owner-decisions.md#serde_json-dependency-cooldown-exception--7-december-2026).
The configured, pinned Cargo resolver ran one precise metadata-only child
inside a private 512 MiB, 16,384-inode WSL mount and returned exit 0.
Independent readback checked all 610 packages and 22 manifest hashes.
The reproduced lock equals the proposed bytes, SHA-256
`2c4acdd4a6a956aa9e8ae6452b2ca4cf61afda0cf32ad3ee92c0cab553f4cdb7`.
The result changes one package version and checksum and retains all dependency
edges. The UI manifest updates the corresponding exact pin. The decision
receipt SHA-256 is `8b724e16ee51da5c414ffeeb4fae1293097074ddc3c05a92065992bc90f0eec5`.
The quota mount was retired. Ordinary acquisition retains 14 days / deny.

The 160,492-byte archive matches the registry checksum and upstream revision
`fb0e0849a5f39efdf2847519d762fd130ec9f290`. Its 91-file map SHA-256 is
`a63983fa17a2bfaa53f52d1a35e9f04e8cfd1475c9ad5b8d64bd1ae55db5f660`.
Both license files matched the predecessor. The build script adds two fixed
generated files under Cargo's `OUT_DIR`. Review found no added subprocess or
network operation. The eight selected target/profile rows retain `std` for
the target and `default,std` for the host. The reviewed root rows do not enable
`raw_value` or `arbitrary_precision`. The two advisories remain real admission
failures on the old lock. The source review established no reachable product
defect from them. [Pinned source comparison](https://github.com/serde-rs/json/compare/20572a6d066958542d79cdd6cf1a7cd9f0c8e1f8...fb0e0849a5f39efdf2847519d762fd130ec9f290)

The selected dependency and product-admission control modules passed 173
Python tests. The actual historical journal-equivalence reader initially
refused its positive controls because they read the live root lock. Those
controls now stage the exact historical preimage with its existing hash,
alongside the other reviewed inputs. All 18 journal metric tests passed and
the altered-lock control still refuses. The analysis-verification controls
first hit the WSL filesystem's 2 GiB free-space prerequisite. Repeating
them inside the workflow's bounded read-only source and private 3 GiB scratch
profile passed 381 tests. These controls exercised readers and configured
refusals without launching metric or formal campaigns.

The root vendor admission rechecked all 595 package directories and matched
every unchanged file to the predecessor. The new complete file-map SHA-256 is
`0c9fe73605fa6ad1a42de8ed907d371272242331e714fc852e67638ace59b834`.
A fresh metadata-only advisory receipt
`c9f3bf8eb951ca4d5f6a9073668d27d2159ac6d14c6cf8489636ef3c093a46ba`
fed the four configured GNU/MSVC dependency profiles:

| Profile | Stages | Receipt SHA-256 |
| --- | --- | --- |
| Default | 30/30 | `8203adfcadc8e3886d76f763734044f910ea18a40151a4321807b5c104de889a` |
| Explicit KE | 30/30 | `54710c59c31425995f9cf3b47bccb97f62d34ba7c07bd6fa690396180f3090ac` |
| Roughtime | 30/30 | `40422c84695dafdc1d584e390bb97546d4114d858fac8506f97f19ab6d06e1ca` |
| Explicit KE + Roughtime | 30/30 | `41dd4a44c99261cf7e308ce9dc5ee6c0cfc8564b93e4d0bc68c99c59990f296e` |

These results bind the current root graph and 854 captured source inputs.
The UI text gate passed with 546 active and 546 used IDs and no errors.

The configured isolated WSL portable default row passed **52/52 stages**,
including **1,717 ordinary tests, 1,130 optimized tests and 403 doctests**.
The outer run completed in 563.443 seconds. Readback matched 854 captured
source inputs and found the scratch empty after retirement. The receipt
SHA-256 is `77187a4dd9c212c23127579a92ca312011984524233dc46e7d6a2f59c00368e1`.
Native Windows execution and the explicit KE product row are separate.

The standalone service fixture still pins 1.0.154 and the current fixture
qualification requires its locked packages in the exact root vendor roster.
Its separately approved baseline and resolver need a dedicated update before
using this root vendor. The manual and PR #41 fixture lane therefore remains
incomplete. The separate state-guidance and archived Slint graphs retain their
own admission.

#### Ordinary successor to the adopted fixture lock — 7 December 2026

The standalone fixture resolver now starts an ordinary update from the
adopted 38-package post-PPL lock. It checks the candidate and caller baseline
against the exact nested lock and registry identities, then confirms the
tracked accepted lock before the child and before publication. Its receipt
retains the original fixture PPL decision as lineage and binds it to the
canonical hash of that completed resolution,
`f0db356a1c3a660f48d765581d945f90e688631dc5a2215b7b7947fe1357f8dd`.
The metadata child uses the ordinary 14-day rule. The original precise PPL
reproduction and its historical baseline remain independently verifiable.

The two initial successor controls reached the pre-PPL baseline refusal.
The updated candidate passed 50 graph-admission controls, two pinned Cargo
cooldown controls against an isolated test registry, 198 portable analysis
controls, 18 journal reader controls and strict bootstrap admission. New
controls exercise one ordinary metadata transcript, retained decision
tampering, rejection of a too-young
version, and accepted-lock drift before publication. The earlier PPL
reproduction packet was checked against all 38 current records and edges.
The source scope changes no manifest, lock, advisory policy or vendor tree.
Current journal metric admission still needs its own source binding.

The fixture-only `serde_json 1.0.157` proposal is retained in
`~/.local/share/nevrotick/fixture-cooldown-evidence-20261207.WiWgHT10/proposal.json`,
SHA-256
`982fbe397471e835a50b2fbba3208e3ef2d65cc31e0fb43104689985d5f25cc4`.
It changes only that development pin and the lock's corresponding version
and checksum, with all 38 packages and their edges preserved. Use the
ordinary eligibility date of 21 December 2026 at 07:08 Tbilisi time or a
separately recorded exact fixture decision. Guarded reproduction, review and
the configured standalone fixture checks still precede qualification.

### PR #47 Phase/Step fixture compatibility — 8 December 2026

The [Rust product job](https://github.com/DavidOsipov/NevroTick/actions/runs/47919182421/job/146977216335)
checked out the merge of PR head `dcc6e76` into `e41bd89`. In its isolated
policy step, eight of 119 Python controls failed before Rust compilation.
The synthetic clock-order approval copied the live time-domain crate root.
Exporting `LeapAtDayEnd` changed those bytes while the control still
required the exact reviewed root.

The control now reads the existing frozen `time-domain/src/lib.rs` fixture
for that one product-only dependency and keeps its exact digest assertion.
All other review inputs retain their existing source selection. The control
that substitutes a dependency and rebinds the outer candidate still reaches
the actual refusal. Production admission and historical review hashes are
unchanged.

The original eight failures reproduced locally. The first local repair
attempt asked for frozen copies of other product-only dependencies that
have no such fixture. The narrowed change passed the complete 119-test
Core layout and Phase/Step batch in the same restricted Python command
shape as hosted CI. Raw logs in the private
`nevrotick-pr47-fixture-20261208.1b3zWNvk` packet retain both failures and
the successful isolated run. The successful log SHA-256 is
`21305072dd85271400ef560e6fed3dd77518ac3e996ab843507b586dcde33eaf`.
The follow-up [PR Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47924868949)
passed on head `8423751`; the [post-merge Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/47929687311)
also passed on `main` at `ced0f7e`. This closes the hosted portable regression
follow-up only. The Rust product job did not execute on native Windows or
qualify Rust CodeQL extraction.

### PR #47 UI entry relocation readback — 8 December 2026

[CodeRabbit's review of `bf78f2d`](https://github.com/DavidOsipov/NevroTick/pull/47#discussion_r4832296858)
identified a gap between the linked entry's on-disk comparison and the
writes declared in its PE base-relocation table. The guarded UI reader
now checks the complete table and refuses writes overlapping the entry
body or the table itself. The TLS checks reuse the same bounded AMD64
relocation decoder and retain their existing index and callback checks.

All 34 PE controls passed. The new control exercises adjacent and
overlapping write intervals through the entry reader. A separate readback
also passed on the retained UI image, map and original entry object from
guarded cross-build tree `4e6a522d4fd48b4c60fa5f3b7a7620c5682b7b61`.
The exact reader and artifact identities are in the private
`nevrotick-pr47-fixture-20261208.1b3zWNvk/retained-p6-image-new-relocation-readback.json`
receipt. This is static image evidence. Native loader, effective
mitigations and package qualification remain open.


### Standalone fixture graph and guarded-link roster follow-up — 10 December 2026

The [owner-approved exception](../docs/nevrotick-owner-decisions.md#standalone-fixture-serde_json-cooldown-exception--8-december-2026)
selects only `serde_json` 1.0.157 in the standalone fixture development graph.
The staged lock digest
`b7f6676826bcf0e0460012b0b218faf9644e8926a1a69502bbd1621266ff4181`
matches the proposal, which preserves other packages and edges. The earlier
guarded resolver reproduced the exact proposed lock. Its temporary raw result
disappeared after WSL restarted. The current graph checks and retained proposal
bind the restored staged bytes.

Staged tree `1a4dc2d80d57929e037495d92b116bdbb0916475` passed the six-command
GNU/MSVC graph and twelve-command source checkpoint in WSL. Their hashes are
`f49b8a6e10db34b900a425031b971de16fa7f09a12d5dd961dcd6e1b4cb01ad8`
and `ce004223b9ba877216a86ae44b48dfad3643f70dcc8c0fcc4c186eff9b62a3fe`.
Source and index bookends passed. Each test profile executed 101
Windows-platform and 227 fixture tests. The platform ran 37 doctests, and
the fixture doctest scope stayed empty.

The guarded link prerequisite refused the platform roster before compilation.
Removing only
`clock_journal::contract_tests::nested_constructors_enforce_private_garde_rules`
from each platform result reproduces the [reviewed 100-name roster](#current-guarded-scmfixture-link-and-pack-inputs--6-december-2026).
The fixture and doctest pins still matched. The updated platform pin
`9a83a8bc1b7b6634d8c6b80f2a4b2eb457cd0ab4cf7589ddfc50820672d8cbdc`
includes exactly the Garde control added in `5bf4d27`. The reader continues
to enforce exact identities. The changed recipe requires fresh graph and
source receipts before the two guarded service roles can link. Static image,
native and package acceptance retain their existing requirements.

### Joined standalone service cross-link checkpoint — 10 December 2026

The staged candidate at `e250380a77104095ea5bb1080c04a98ee28902f8` passed
the six offline GNU/MSVC standalone graph commands and all twelve configured
source-checkpoint commands. Both GNU profiles ran 101 Windows-platform and
227 standalone fixture tests. The fixture's internal worker is invoked by
its parent controls. The Deadline child failure in each profile belongs to
the passing ordinary-child error control. The platform also passed 37
doctests. The fixture has an empty doctest selection.

The guarded MSVC cross-link then consumed both exact-current source receipts
and passed all four commands with unchanged source and index custody. The
two fixed laboratory roles emitted PE/PDB pairs and their guarded entry maps.
A separate readback from the retained export matched all nine files and
revalidated both PE/PDB identities, entry maps and entry-object digest.
The first readback stopped at home-directory discovery. The corrected
isolation supplied a private home and completed the check.

The three receipts bind the same 1,004 protected inputs. A later documentation
index still needs its own epoch receipts for any new link. Current evidence
covers the existing fixed-role laboratory images and static declarations.
Native loader, installed service policy, package construction, signing and
release qualification remain open.

The records are under the joined checkout
`artifacts/windows-services/recovery-20261107-v1/`.

| Receipt | SHA-256 |
| --- | --- |
| `joined-exact-20261210-graph.json` | `da8f6c02c6b9eed25ab705312f02263802c19645521657a9dbc563bb47dc40ac` |
| `joined-exact-20261210-checkpoint.json` | `08bff69f4c10ab37934518ec243c44e3f80f721d41f0ee952eeaefdb420fce6b` |
| `cross-joined-exact-20261210-links.json` | `3e2e7a06beb2383887bf47f9c04e68543161da8998fbc10c366ac8aa091fe66a` |
| Private `service-evidence/final-artifact-readback-r2.json` | `76732f0a21511e524cecf61fc098463fb90707929bfa2b4936b3b72bce2aae8a` |

### Hosted copied admission inputs — 10 December 2026

The [Rust product job at signed `e7cfab1`](https://github.com/DavidOsipov/NevroTick/actions/runs/48520043895/job/149060108326)
stopped in the acquisition controls before Rust compilation. The synthetic
checkout contained the reviewed standalone service manifest but omitted its
lockfile. Root admission therefore failed before the test could change Cargo
configuration during the mocked download. The same omission reproduced
locally.

The [acquisition control](../scripts/tests/test_prepare_product.py) now
copies the actual admitted standalone lock. Its original one-download,
configuration-drift and no-publication expectations all pass. The
[analysis input roster](../scripts/portable-analysis.py) also retains the
lock when the approved manifest context includes the service fixture. The
copied-source control checks its exact bytes and refuses drift in either
copy. The actual Engine equivalence fixture reproduced the same missing-lock
failure on `e7cfab1`. These changes preserve the graph and existing closed
analysis campaigns. They supply no new native, mutation or hosted pass.
The isolated Python checks passed 30 acquisition, 52 graph admission,
198 portable-analysis and 229 Engine-analysis controls. In particular, the
existing Engine equivalence consumer re-admitted the copied context with the
standalone lock in place.

Private evidence is under
`resume-pr47-20261210.xUHU9wtG/artwork-inventory-20261210.kEILTn1A/`.

| Log | SHA-256 |
| --- | --- |
| `hosted-149060108326-failure.log` | `690a6c5d7f2d0f920a740509b3bcf35fe0cc21e420ed1ab1841511b98c8d6bc1` |
| `ci-preparation-red.log` | `902b3402f277bf97ef38c10c1e46b67604feeddfb8b67bce18c90c50fe0936ad` |
| `ci-test_prepare_product.log` | `f02c6ceea74b8ee6a3ec3605669c2e14609f05650e5f28ec83b5775b30ac4abd` |
| `ci-test_dependency_graph_admission.log` | `cc1fd55ad6348bc881625c2d64503dda03cdc2d97287980192d047293fbc0fda` |
| `ci-equivalence-red.log` | `72cd53576fb96e1ac4b43dc79ec6eb3b16d1e87eca06bba816c321fa42da6ec3` |
| `ci-test_portable_analysis.log` | `5b123f73d184bca2a24038d8d5956cf84a57a8671ec80a107d3705699a44c3fd` |
| `ci-test_verify_engine_analysis.log` | `63120fbbfac1dfe049e2b6e90213165811106d0f1e11212b032004ade171a649` |

### AUD9 dependency admission and exact fixture replay — 10 December 2026

R4-B-02 and CHECK-23. The copied-source controls now require the complete
current fixture manifest and lock before archive transport. The healthy case
reaches the mocked transport once. Missing and altered locks refuse before
transport and leave no published output. The historical Pin-project-lite
resolver control reconstructs the original manifest from `7412739` alongside
its checked-in lock. The 124 focused combined Python cases passed, including
the real Engine equivalence consumer, the copied-lock refusals, the explicit
test types and encoded UI PE relocation neighbors. A larger combined
selection exhausted its resource allowance without a completed result.

The original standalone `serde_json` resolver output remains unavailable.
A fresh replay used the unchanged guarded producer and approval from
`e7cfab1`, the nested manifest and lock from `9e8990e`, and the exact
approved successor manifest and proposed lock from `e7cfab1`. In an owned
512-MiB/16,384-inode resolution mount, the pinned Cargo child reproduced the
approved lock byte for byte. A separately altered predecessor manifest
refused before acquisition. The replay receives its own evidence identity.

Both ordinary guarded workspace resolutions replace the yanked Serde
1.0.229 trio with 1.0.228. All other package records and edges are preserved
except `serde_derive` selecting the already locked Syn 2.0.119 instead of
Syn 3.0.9. The 14-day rule and both histories of prior exact exceptions
remain in force. Independent archive readback matched all three locked
checksums, file maps, licence grants and the same upstream revision
`a866b336f14aa57a07f0d0be9f8762746e64ecb4`. The 1.0.157 version of
`serde_json` remains selected in both scopes.

All four configured root dependency profiles passed all 30 stages on the
Serde slice. Their exact GNU and MSVC metadata, per-owner feature trees and
fresh advisory checks passed. The standalone fixture's six frozen GNU/MSVC
graph commands passed on its 1,004-input source snapshot. Those graph receipts
precede the Engine and QA merge. The combined candidate retains their exact
dependency choices. The [Engine and facade checkpoints](engine-transport-pilot.md#aud9-joined-timing-export-and-cadence-receipt-controls--10-december-2026)
record their own source and execution scopes.

Private evidence is retained beneath
`resume-pr47-20261210.xUHU9wtG/aud9-repairs-20261210.Yro6enzq/`.

| Receipt | SHA-256 |
| --- | --- |
| `exact-fixture-replay/resolution/cooldown-resolution.json` | `c59a94b2ff062058993577380ae5c72ef9a7e9f2183f27734fe72292456b0c0e` |
| `exact-fixture-replay/resolution/resolver-result.json` | `d78737205db1f2115b3e3867bef878cf67bf2fbd9349a373a0dec3d84acd4446` |
| `exact-fixture-replay/predecessor-drift.log` | `542dd93a9b37d9844cbc926484a6a25b01ce73fb601a74abd4d1e45344645d96` |
| `serde-228/product/cooldown-resolution.json` | `8842702a5defb23bae4e3f8d909e06bc38bb14c25c264df51890b061fedbb054` |
| `serde-228/service-fixture/cooldown-resolution.json` | `208895dfeca19784d3c614659fd5a959532a6ac8fae23d99a2f3e00f966428ea` |
| `serde-228/advisory-acquisition.json` | `5a891d819dc85c9eee0d7cc3d2ebecbcdead2141bddaba0b868f0482a2b57dcf` |
| `fixture-serde-228-graph.6AZJ1tvy/serde-228-gnu-msvc-graph.json` | `3c383f30f43c139d0868fe6366bf6990897f1b1f8469ada34a2b3bda48eea528` |
| `combined-focused-python.log` | `a2837a53248434071027ab3132273c95ec542773e8a9a9729bb9bbfbb83ed9e6` |

The first combined portable explicit KE row reached compiler, Clippy,
rustdoc and the UI, wire, domain and exchange tests. Its 8.1-GiB scratch
filesystem ran out of space while linking Core tests. The same candidate
passed all 53 stages after re-entry through the existing nested WSL
boundary with a 16-GiB private tmpfs capacity. The preflight verified
ordinary user execution, four-CPU affinity, a separate ENOSPC control
and unchanged inner limits. The retry bound all 856 product inputs and
passed 2,136 ordinary tests, 1,549 optimized tests and 410 doctests.
It took 519.47 seconds under the measured scratch, memory-plus-swap and
output guards. Owned scratch retired. The shared checkout received the
audit repair alongside its prior staged work. Its 84 focused admission
controls passed with the same dependency graph and audit source bytes.

The joined-timing follow-up repeated six copied-source controls on the exact
858-input product snapshot, including the real Engine equivalence reader and
the missing- and changed-lock archive admission cases. All six passed. The
current registry rows confirm `1.0.228` is unyanked for Serde, Serde Core and
Serde Derive. The missing local bindings in the UI compiler-output control
now use `Path` and `str`. Pinned Python 3.12.3 passed all 240 verifier and all
35 PE tests, including the actual encoded relocation control. The six-case
log is `copied-source-current.log` under
`resume-pr47-20261210.xUHU9wtG/aud9-joined-timing-20261210.DyeuY4qD/`, with
SHA-256 `39394e044341498d22b6cadaa244f141ed5b35c4ba7f767749393bea37de1fed`.
Hosted verification still needs the corrected candidate.

| Combined and shared-checkout evidence | SHA-256 |
| --- | --- |
| `combined-portable-ke.json` (scratch exhaustion) | `13a6405e1ac4175672014dac3ac54aac63678248eb920b10aa29d8e824c38852` |
| `portable-ram/portable-ke-ram.json` | `9f16b3ce8e28461d1a2a1680772a3cc5d977108987403355bbdf8838bcc7ed22` |
| `portable-ram/portable-ke-ram-inner-owner.json` | `42321d14b5be457d17c223422482860928962559c473db2a2e78ff8dac1983c6` |
| `portable-ram/portable-ke-ram-outer-owner.json` | `46f24a3d5be873b1fab9b838f202060a6c14badf0663390a270cd61404e86a76` |
| `primary-admission-controls.log` | `1f547c84b6f908df43f5919ee77ccf2276890eb45d629924ca330111b3a7bcec` |

Hosted acceptance, live Windows capture-to-join reversal controls and
qualification of the complete signed package remain open.

#### Retained fixture replay and independent readback

The [guarded replay receipt](../scripts/tests/fixtures/service-fixture-serde-json-replay.json)
and its [emitted lock](../scripts/tests/fixtures/service-fixture-serde-json-replay.lock)
are retained as historical test inputs. The graph-admission control binds the
complete emitted graph and owner decision, reconstructs the predecessor by
reverting only the approved version and checksum, and verifies its pinned
bytes. The actual historical receipt reader accepts that pair and refuses a
byte-changed predecessor with the same registry records. This is an offline
readback of the fresh replay. The original resolver output remains unavailable.

Pinned Python 3.12.3 passed 312 product-preparation, verifier, PE and selected
copied-source controls, plus 53 dependency-graph controls including the new
replay case. The read-only isolated checkout retained the original setup
failure and the initial test failure from a mistyped digest. The passing logs
are under `resume-pr47-20261210.xUHU9wtG/aud9-final-check-20261210.gnfULmBu/`.

| Passing log | SHA-256 |
| --- | --- |
| `affected-readback.log` | `ef692f9089a34c7e6bb050721cfedcb5b0c1f2da3031fd17545653816ca0c394` |
| `dependency-graph-current-r3.log` | `6ee89acfd65a2f960ee082e635b11dc022adbac227878042151661a5653c1256` |

The [hosted failure](https://github.com/DavidOsipov/NevroTick/actions/runs/48520043895/job/149060108326)
remains attached to `e7cfab1`. The corrected signed `af6a55a` candidate
passed [Rust product checks](https://github.com/DavidOsipov/NevroTick/actions/runs/48655113766),
including the default and explicit KE graph and execution stages. The job log
binds the full candidate SHA and records both successful portable stages.
The PR41-only standalone fixture job was skipped. The separate
[Repository security run](https://github.com/DavidOsipov/NevroTick/actions/runs/48655113986)
passed. These results have the published candidate's source identity.

### W11 dynamic-code prohibition in the guarded service pack inputs — 10 December 2026

W11-W05/W11-W10 W1 and CHECK-16/20/26/27. The fixed Engine and Broker
laboratory roles now require the dynamic-code guard before SCM. The five
portable adapter controls covered enforcement, tightening, lost inherited
audit, weakening flags, reserved bits and the first native error. Independent
source review checked the SDK layout, dispatch ordering and diagnostic custody.
Windows-target compilation also checked the extended diagnostic and ignored
fresh-process observers. [Service startup contract and native exit](windows11-integration.md#w1-dynamic-code-prohibition-for-the-fixed-scmfixture-services--10-december-2026)

The frozen isolated source tree `3817ed62fe9031ca8bccf51b223c7c4770a3b713`
passed six standalone graph, twelve source-checkpoint and four guarded MSVC
link commands with 1,007 protected inputs. Each GNU profile passed 101
platform tests and 227 fixture parent-level tests. The internal child worker
entry is ignored by the parent harness and exercised by its owning tests.
The platform also passed 37 doctests. The first graph admission refused the
old vendor set before any command. The current admitted vendor set passed.
The link receipt passed before the local wrapper reported a nonempty scratch
root. The cross-link directory had a separately prefixed name. Its exact
derived work was retired and the receipt and artifacts were preserved.

The actual ScmFixture input stager admitted the exact new PE/PDB pairs,
entry object and linker maps from the guarded link. It staged both role
images with the retained verified Inert image and six pinned SDK inputs.
Independent readback rehashed all thirteen files and confirmed the two
disabled `localService` declarations. The shared checkout also contains the
source patch. Exact build and pack-input evidence binds the isolated
candidate. Native denial, installed compatibility, per-file metrics,
archive construction and complete signed MSIX qualification remain open.

| Receipt under `resume-pr47-20261210.xUHU9wtG/w11-service-dynamic-code-20261210.0hyyBDEn/` | SHA-256 |
| --- | --- |
| `native/verification.json` | `2d704cb1d1f258f87bb807e0a710b7c2c45d809a73a5f784e189f69523dfb0f0` |
| `source/artifacts/windows-services/recovery-20261107-v1/w11-dynamic-graph.json` (incomplete) | `f18513c2fc20080a9caafc87efcf589ca99cb8d581595d310651697d720cd4cb` |
| `source/artifacts/windows-services/recovery-20261107-v1/w11-dynamic-r2-graph.json` | `2c34d8d3fa90e12b1c70428016930d2577cbf6fa8e19cdb3ffcd05fc80837f88` |
| `source/artifacts/windows-services/recovery-20261107-v1/w11-dynamic-r2-checkpoint.json` | `fe0be22672806952885571629e5fdeef819fc5598d68b5932543db5653209ce0` |
| `source/artifacts/windows-services/recovery-20261107-v1/cross-w11-dynamic-r2-links.json` | `28aec1c04c33c9d568be74cc99cdcdf91503a4ff9c160bbeb54f184434664db0` |
| `stage/pack-inputs/input-set.json` | `33110781d8a613e633adf6fbf4ed201d24008bdb3be16efee0167e7725e923e1` |
| `static-input-readback.json` | `a2f32740ad723dcdcd46310678f458be1190d798251345950e0cc20667788660` |

[C138 workspace retirement](s1.2-regression-readiness.md#c138-restore-coverage-workspace-capacity--20-december-2026)
preserved the surviving cross-link receipt before retiring the old linked
source checkout. Its same bytes now reside under
`retained-source-artifacts/artifacts/windows-services/recovery-20261107-v1/cross-w11-dynamic-r2-links.json`
in the same December 10 evidence directory. The other three original source
receipt paths were already absent at the C138 inventory. Keep their historical
attribution without assuming raw replay availability.

### Verify the admitted MakeAppx inventory at archive readback — 11 December 2026

W11-W10/P6 and CHECK-18/23/26. The ScmFixture and combined ArtworkLab
readers share an input-set check. It previously verified each SDK
filename and the form of its SHA-256 value, allowing an inventory with
one substituted value to pass after the caller supplied its new input-set
digest. Both CLI controls reproduced that acceptance with the payload
and archive held fixed.

The reader now checks the complete SDK digest map against an independent
pin from the admitted MakeAppx 10.0.28000.2705 inventory. The producer
still stages its original approved SDK bytes. Each reader refuses the
substituted SDK value with the intended diagnostic before returning a
receipt. The original map passes. The ScmFixture role policy binds the
updated reader. Independent review recalculated the canonical SDK
inventory hash from the six producer pins and matched the policy source
digests.

In isolated WSL, Python 3.12.3 passed 128 package-reader, staging, Inert
role and event-resource role tests with zero failures or skips. The
broader first run ended with exit 137 before its final summary. The
selected rerun retained the same input and command limits and scoped the
role controls to the affected consumers. The repaired reader also
accepted the retained dynamic-code ScmFixture input-set digest
`33110781d8a613e633adf6fbf4ed201d24008bdb3be16efee0167e7725e923e1`.
Separate readback matched all seven payload files and six SDK files
and checked the staged manifest. Actual MakeAppx execution, package
signatures, and installed Windows behavior still require their own
evidence.

| Record under `resume-pr47-20261210.xUHU9wtG/msix-sdk-inventory-20261211.mu9smgNk/` | SHA-256 |
| --- | --- |
| `inventory-before.log` | `1c46605af2ca7d55902b7ea6ad2355b522416f0f8d45b162dc5705894fba8d15` |
| `affected.log` (incomplete) | `d44d8f3efad9a5ad744204072fa4f6b460ff5f3ed03cf3a4102cd5eb3abbc4c0` |
| `selected.log` | `c8787a09830bd6692f57c26b9fd3319df68190783225062b4e36b3be2f109bcf` |
| `retained-stage.json` | `57ca6038ba65019f2315322650de270005ad5365dc6859169bd814341c9144c1` |

### Current guarded fixture VC runtime readback — 11 December 2026

W11-W10/P6 and CHECK-16/18/20/26. The current joined Slint receipt and the
dynamic-code ScmFixture input-set digest select four held Windows images.
The existing PE reader and LLVM 18.1.3 agreed on all direct and delay
module names. The bytes matched the original selected digests before
and after readback.

| Selected image | Direct imports | Delay imports | Direct `vcruntime140.dll` |
| --- | ---: | ---: | --- |
| Guarded Slint UI | 27 | 0 | Present |
| Dynamic-code ScmFixture Engine | 26 | 0 | Present |
| Dynamic-code ScmFixture Broker | 26 | 0 | Present |
| ScmFixture Inert launcher | 1 | 0 | Absent |

This confirms the runtime dependency on these newer fixture bytes. The
old static-link comparison remains feasibility evidence for its own
images. A provisioned guest demonstrates a lab input, while the complete
MSIX needs the selected dependency delivery and servicing contract.
Microsoft documents a packaged desktop framework for the dynamic route.
That route still needs a supported dependency supply for both target OS
families and reconciliation with the selected complete-package policy.
A static route needs an exact current guarded link and independent
servicing and distribution basis for the linked runtime. Neither
candidate has been adopted for release.
[Existing VC runtime decision and comparison](windows11-integration.md#vc-runtime-linkage-for-a-complete-direct-msix--22-november-2026)
· [Microsoft desktop framework](https://learn.microsoft.com/en-us/troubleshoot/developer/visualstudio/cpp/libraries/c-runtime-packages-desktop-bridge)
· [Microsoft runtime deployment](https://learn.microsoft.com/cpp/windows/deployment-in-visual-cpp?view=msvc-170).

The read-only WSL check ran on the pinned receipt and input-set SHA-256
values. `imports.json` under
`resume-pr47-20261210.xUHU9wtG/p6-current-crt-readback-20261211.MeVRwtR4/`
hashes to `dc688a8e8f12b4b592782be90d286f1dc1aaa3455398642254feb0e5d3f6e8ed`.
Effective Windows load paths, loaded module bytes, native startup and
the signed package remain separate.

#### Rebind the guarded service CRT comparison — 11 December 2026

W11-W10/P6 and CHECK-16/18/20/23/26. The private comparison uses the
current guarded fixed-role service source, with the original C entry,
x86-64-v3 and required hardening flags. The experimental arm appends
`+crt-static` and seals the original type-server companions beside their
matching CRT archives. Its outputs have a separate evidence location from
the service pack-input stager. This comparison evaluates linking and static
image admission. The supported runtime delivery and servicing choice, native
loading and redistribution clearance remain open.

The original Microsoft Desktop CRT archive rehashed to the previously
admitted `b86f502f4092c11af0c99de3e1b535da17d0116af07e8b18dfec58e0b514485c`.
The two extracted PDBs match the distinct names referenced by `libcmt` and
`libvcruntime` objects in the independently pinned SDK libraries. LLVM
readback observed the shared GUID and the different original object and
PDB ages. Crossed companions failed the exact digest checks. The first
readback's parser omitted the LLVM type-server index. The corrected probe
matched both original records. The temporary download and object captures
retired. The restored, stock-admitted vendor has 595 packages and 29,772
files with canonical SHA-256
`7cdfac7c0a0b0bb7944394c918086bd24d03690c69e8fd97fee1a2510e9a28dc`,
matching the previous guarded-link inventory. Private `/dev/shm` source
and a separate `/mnt/wsl` scratch directory allow the stock runner's two
4 GiB free-space floors. The ext4 checkout was below its floor.

The first six-command graph passed. The fixture checkpoint then stopped at
GNU Clippy. Its test-only Engine worker result had grown to 1,008 bytes for
the Series variant and 560 bytes for the address-round variant. The
[one-result slot](../tools/windows-service-fixture/src/engine_worker.rs)
is allocated before worker startup. Keeping the result inline preserves
allocation-free publication. The repair uses a local fulfilled lint
expectation and a 1,024-byte compile-time ceiling. The second graph and all
twelve configured source commands passed, including warnings-denied GNU
and MSVC test-target Clippy. Both GNU profiles passed 101 platform and 227
parent-level fixture cases. The fixture parent invokes the ignored internal
child worker under its own controls. Platform doctests passed 37 cases.
The shared checkout received the identical checked worker file.

The comparison used one 570-second allowance, retaining the first failed
checkpoint and the time spent before the causal retry. The repaired graph
and checkpoint agree on all 1,006 protected inputs of private tree
`a780c21671f72756e3109fba145f9fd0778902c2`. The worker file hashes to
`c2ca1dd5ae192738076a2f379f9edb9d4eca6058731cf70f4f540eec94b65fb0`.
See the [original CRT comparison](windows11-integration.md#vc-runtime-linkage-for-a-complete-direct-msix--22-november-2026).

| Receipt under `resume-pr47-20261210.xUHU9wtG/p6-crt-symbols-20261211.9jzsjvli/` | SHA-256 |
| --- | --- |
| `acquisition.json` | `2f3ad365cbd4c9a820e137e43c087e60b154d8b6e739ad57605d181667b1eeb2` |
| `type-server-readback.json` | `a6a83e86e422bb092498b8d5316a559a6166780c8cae32ee4d1c1c187c4edbee` |
| `p6-guarded-checkpoint.json` (failed) | `fb256a618b0776c08533af47fd0dafd3172e3d6d373032330a20779e3954fc9b` |
| `p6-guarded-r2-graph.json` | `b3aa2241fb8def875a34e6da209b449a5452a5999cf220c9772cadea380c30cb` |
| `p6-guarded-r2-checkpoint.json` | `7e69089fb82709ae24340f1cb3cdb8c0e3fb7a00586ad58a1e528930386496dc` |

The exact vendor replay receipt is `p6-service-vendor-replay-20261211.p30zispt/vendor-admission.json`,
SHA-256 `c705357221332f97c9f66579a0b951f24f578930b4538bdfedd7648fcb546dc3`.

The remaining allowance expired 73.393 seconds into the repaired dynamic
command. Its two linker calls carried `/WX`, the original guarded entry,
and separate role maps. Both EXE/PDB pairs and maps survived. The existing
hardening, entry, and TLS readbacks passed on their exact bytes, and LLVM
agreed with the PE reader on 26 direct modules per role, including
`vcruntime140.dll`, and zero delay imports. The outer timeout left the
configured custody receipt incomplete and prevented static dispatch. These
retained images supply scoped static readback only. The comparison stage
therefore remains incomplete. The timed-out build scratch retired under the
same writer lock. The private source, graph, checkpoint and exact vendor
remain available for identity-checked reuse within a separately bounded
contrast. Finish the existing startup and runtime-dependency comparison
before using the static route as a delivery candidate.

| Closeout receipt in the same packet | SHA-256 |
| --- | --- |
| `probe-execution.json` (initial checkpoint stop) | `dd4d13c725874c62d33fcc46b00155449df27cdc11b27cb18d39e1e01ff6014a` |
| `probe-execution-r2.json` (aggregate timeout) | `514d3d718716307a98b79739b1f9c523ecadf60512c05f77987cc3a9f0e11d36` |
| `dynamic-partial-readback.json` | `97adf182911f57fbf7f00f6eae575270ba175e5c3bb83a58d327ce83afb76f0c` |
| `comparison-retirement.json` | `87ec8564797fe5c7b1fef5cadcdfaf9201ba765cd63877da847dddb121838eb3` |

#### First static-only guarded service link — 11 December 2026

W11-W10/P6 and CHECK-16/18/20/23/26. The earlier 570-second comparison
remains incomplete. This first static-only dispatch used a separate
480-second allowance and took 318.473 seconds. Preflight found that the
private symbol-copy loop assigned a PDB path to the final receipt variable.
The new private snapshot uses a distinct copy path. The changed producer
received fresh graph and privilege checks before either static link. The
graph passed all six commands and the checkpoint passed all twelve. The
snapshot was `20ec3944c72c9c8f8b4a403887eba3d11d8c92cd` with 1,006 bound
inputs. The original CRT archives, type-server PDBs, reviewed vendor
files, SDK and tools matched their pins. The first dynamic arm
remains the previously retained partial readback.

The original C entry compiled and both selected service EXEs linked.
The actual commands retain `/WX`, the guarded entry, separate linker maps
and the full x86-64-v3 hardening vector. The static arm appends only the
selected CRT flag and uses the sealed companion archives. Both images
refused the existing dynamic-CRT TLS-index provenance rule. The private
recipe records the specific refusal and leaves the stage incomplete.

Independent readback matched both fresh PE/PDB pairs and their maps. It
verified the entry, hardening and empty pre-entry callback lists. The
original TLS index location agreed between PE, LLVM and the map. Each
`mainCRTStartup` resolves to `libcmt:exe_main.obj`, and each `_tls_index`
resolves to `libcmt:tlssup.obj`. Both objects are uniquely present in the
pinned archive. Each image has 23 direct imports and zero delay imports.
Relative to the earlier dynamic readback, each removes `vcruntime140.dll`
and six UCRT API sets and adds four Windows Core API sets. The loader's
actual resolution and initialization still require native evidence.

The next static candidate needs an explicit CRT startup profile that binds
the original executable and TLS index to their exact static archive
members and preserves other pre-entry checks. The matching runtime
distribution and servicing terms, the other Windows roles, exact native
behavior and signed MSIX qualification retain their existing owners.

| Receipt under `p6-static-first-arm-20261211.k03mdt5u/` | SHA-256 |
| --- | --- |
| `p6-static-source-graph.json` | `d23945759c24b5b463fe86bc85b28afe7a6c00c82eca3544927c74ca591445a4` |
| `p6-static-source-checkpoint.json` | `837b04bfbc3af9c4e1cbeae5632be6593b5e33af90aa40cd6d2da558aa3de0e8` |
| `cross-p6-static.json` (incomplete) | `a655bbc9351d4f797a23688abd11172792d61625cb7feb20dd914875f5cebdbe` |
| `static-observed-readback.json` | `3863b1629bef84e80ed06f2b24b9bbc59cca85e413fe40a94e1a8b9faead2a72` |
| `execution.json` | `2a1904103e23bc8e13ab533f99a8045428532572dc2b84628e47fd7935a848d1` |
| `retirement.json` | `c1435184e3ee5794f8e2ea6fec73adc495b1d6343f32e3ed56c2558fd19dcfc4` |

#### Guarded-service CRT comparison readback — 11 December 2026

W11-W10/P6 and CHECK-16/18/20/23/26. The shared reader now accepts an
explicit `static-comparison` profile for the two guarded service fixtures.
It requires the PE's mapped TLS index, binds `mainCRTStartup` to
`libcmt:exe_main.obj` and `_tls_index` to `libcmt:tlssup.obj`, and checks
the exact 23 direct imports with zero delay imports. The configured
cross-link and package-staging routes still select the dynamic reader.
The Inert builder and manifest pins were refreshed for the shared reader.
Existing build receipts retain their original source and reader digests.

Under isolated Python 3.12.3, readback accepted all four retained Engine
and Broker PE/PDB/map sets with the intended profiles and refused all four
crossed selections at the CRT-origin checks. Each input was matched to its
original receipt, including map role and digest, PE/PDB identity, empty
pre-entry TLS callbacks, exact imports and the `0xA00` hardening declaration.
The readback program and `readback.json` are in
`p6-crt-profile-readback-20261211.1kTIDGWv/`. The result SHA-256 is
`a1803a5d9c5305cece978778db576de17fcbd7a909c813fe45086976ec6152aa`.

The PE, cross-link, Inert builder, release-role, service payload and artwork
payload suites passed 35, 44, 11, 89, 28 and 39 tests respectively. The new
controls exercise mixed CRT origins, missing TLS, and added, removed,
duplicate and delayed imports. The initial portable runner's small file
limit stopped two sparse PE controls, and its temporary filesystem fell
below the Inert builder's setup floor. A bounded isolated rerun allowed the
existing sparse fixtures and used private scratch with adequate headroom.
The first retained-artifact run stopped at an invalid read-only bind target
before Python ran. The successful run used separate read-only receipt binds.

The earlier configured comparison remains incomplete. This checkpoint
establishes readback of the retained pairs. Re-entry for the configured
comparison requires current source-bound graph and privilege receipts,
the selected CRT route and a finite comparison budget. Native loading and
servicing, redistribution, signing and installed MSIX qualification remain
with their existing owners.

#### Configured guarded-service CRT comparison — 11 December 2026

W11-W10/P6 and CHECK-16/18/20/23/26. Both guarded service roles completed
the dynamic and static comparison links on private tree
`fb1b25d36195348b735f143a603115df1afc2ed9`. The graph, privilege and
cross-link receivers bound the same 1,006 inputs with canonical SHA-256
`0473e791d5b82bb9c0325058e81545e9e42192063b812a7226fd992c2b62aa3f`.
Six graph commands, twelve privilege commands and four commands per link
arm passed with input bookends. The private static arm appended
`+crt-static` to the admitted target flags and bound the original CRT
libraries and type-server PDBs to their sealed copies. The usual fixture
build and package stager still select the dynamic profile.

The first graph passed its six commands and input bookends. The outer
supervisor stopped on an adopted child entry before the privilege stage.
It spent 31.806 seconds and retired its owned processes. The child's
historical state is unknown. The corrected supervisor uses nonblocking
reaping to distinguish terminal children from remaining live work. Local
controls covered no child, an exited child and a live child. The rerun
recorded 26 adopted children exiting zero and no remaining live child at
a stage boundary. It spent 389.943 seconds under the remaining
448-second allowance. Both attempts totaled 421.749 seconds under the
original 480-second limit. The passing attempt retired its scratch.

Independent readback matched the linker ledgers, original role maps,
entry objects, exact PE/PDB pairs and LLVM output. It verified the
x86-64-v3 target and the full linker flag vector, including strict CET
compatibility and `0xA00` dependent load flags. Each static image used the expected
`libcmt` startup and TLS-index members. The dynamic images used the
corresponding `msvcrt` members. All four crossed profile selections refused.
Both static images had 23 direct modules and zero delay imports. Both
dynamic images had 26 direct modules and zero delay imports. Each static
image was 105,984 bytes larger. The separately compiled entry objects
differed only in the COFF timestamp field. The first readback treated the
object hashes as equal. The corrected readback verified both original
hashes and compared bytes outside that field without relinking.

| Record under `p6-configured-crt-20261211.qg_sxonh/` | SHA-256 |
| --- | --- |
| `dispatch/execution.json` (incomplete outer stop) | `1cdc069a2024dfa5cc2c06ce8715a888c1e4aa87f80445fe1edad9e7620ba70f` |
| `dispatch-r2/execution.json` | `0c7dc524448182799ac1c1a99ddca02d4f116c66f2633c2c8c58db457aeb3c56` |
| `dispatch-r2/p6-current-crt-r2-graph.json` | `fe5f6372e98fea2ea414e6db0084f3c73ccb429b9b7589c403d89a2dcbeaf7c1` |
| `dispatch-r2/p6-current-crt-r2-privilege.json` | `ce3d091b2f2d39b9485437f59e98754aee4208a6825cd840c86bf30f51a38a05` |
| `dispatch-r2/cross-p6-current-crt-r2-dynamic.json` | `bd6ded655c19aae11578ff0fbfc1ffb9dade79e09c9410062a50e5ac2df16662` |
| `dispatch-r2/cross-p6-current-crt-r2-static-comparison.json` | `f05d4a0e56bb8655f2835b9ce33900361effd290941ef80a8edc6ccba7467082` |
| `readback-final.json` | `0686f149496c0600a0658156552641205d3fc51ca235bb9a98894034009d3a2a` |
| `final-source-readback-and-retirement.json` | `477789b088b94e998cc23f6295b201bae748d20da6bc23653e81b8035ff66b13` |

This closes the guarded-service static comparison. The delivery owner
still needs a supported CRT and servicing choice for all shipped roles,
native loading evidence, and the complete signed MSIX lifecycle.

#### Historical fixture dependency producer controls — 11 December 2026

AUD9-E3 exercises the real resolver producer with the exact retained
standalone `serde_json` 1.0.154 and 1.0.157 lock and manifest history.
The registry acquisition child is modeled. The producer publishes the
exact approved lock and retained decision on success. The controls
challenge a changed proposal or accepted manifest before acquisition,
and copied or accepted manifest drift during acquisition. Each refusal
checks whether the child was reached and requires no published result.
Two independent guard-omission controls failed as intended. The prior
guarded replay remains the actual resolver evidence.

All 54 dependency and 44 cross-link Python controls passed. The verifier
suite passed 239 of 240 cases on its first run. The harness's CPU ceiling
prevented the remaining kernel control from applying its own configured
limit. A focused run under a sufficient outer ceiling passed the same
control. The verifier selection also covers AUD9-QA1's typed linked-entry
fixture bindings.

| Log under `aud10-engine-20261211.sSxdwtNl/` | SHA-256 |
| --- | --- |
| `python-dependency.log` | `f88f64c10ee7714ddc057acebbd832f2b2005c5a205d4d041cf9295163783b4c` |
| `python-cross.log` | `2f9f8a99d946d6ed43a6542651d5d26127a2e2d111b1f7538397a26d27268230` |
| `python-verify.log` (outer CPU-limit error) | `f1521d525120ebdaf54c3b19b15b8711b4e0dcd1c11cbb4b7c9d2b1b82b8872c` |
| `python-verify-kernel-r2.log` | `3c82ec63671c5f6b54f346f0b66bbe1e76fc7d22c9f23adf08490b056f826269` |

#### Guarded service startup sequencing control — 11 December 2026

AUD10-T2 exercises the fixed Engine and Broker startup sequence used
before the SCM connection. The sequence returns the original policy
failure immediately. The portable refusal test observes the dynamic-code
failure and the absence of later policy calls or SCM dispatch for both
roles. Healthy controls reach the corresponding dispatcher exactly
once. The native adapter keeps the existing individual API calls and
error conversions. The Windows-target refusal control uses the exact
dynamic-code error variant. Native policy and SCM execution remain open.

The frozen tree `1464a0a90d720f540bfc06a1d28e78b961c87039` passed six
graph and twelve privilege commands. Both ordinary and optimized
fixture selections passed all 229 recorded tests, including the two
startup controls. The Windows-target compiler and Clippy scope passed.
Two guard changes in private scratch demonstrated failure when the
startup owner discarded the typed refusal or requested dispatch anyway.
The stock guarded link then admitted the exact revised roster and
completed all four commands, with both Engine and Broker PE/PDB pairs.
Independent readback matched the receipts, linker ledger and role maps.
Both images retain `0xA00` and the stock 26-module direct import roster
with zero delay imports. This is build evidence for the two inert roles.

| Record under `aud10-engine-20261211.sSxdwtNl/service/` | SHA-256 |
| --- | --- |
| `dispatch/aud10-startup-graph.json` | `4bf883a057baee2b04543f00b8319ed6249454c0a444e3e93c35bbe0372ca828` |
| `dispatch/aud10-startup-privilege.json` | `61e48e925efe20762abe8eda5e8ed4f56fcdbcd1e8eeee3fb162cba7c657eeb9` |
| `dispatch/execution.json` | `6ef50e4a2f07c29e19ab0ea34254a88c97ad646e26d03c2bed9d0811e3b24b30` |
| `dispatch-link/cross-aud10-startup-stock.json` | `7452d8549c625654423fdda59a65b4d9dcd88268e8ed92bc46c4530b62de182e` |
| `dispatch-link/execution.json` | `cc35521a91d967ef700e120c376d705623458fb9722835d702bc153e4e13bca5` |
| `link-readback.json` | `53d0a99e3ec393a078da06c33c687cabf8cb935263ceeef252661b5378e4b461` |

#### Configured guarded UI CRT comparison — 11 December 2026

W11-W10/P6 and CHECK-16/18/20/23/26. The explicit guarded UI PE
reader binds the static startup to `libcmt:exe_main.obj` and the
linked TLS index to `libcmt:tlssup.obj`. It also checks the original
COFF gate, transfer instructions and targets, and the mapped image's
hardening and relocation rules. Configured build and package consumers
use the dynamic profile. Portable verification passed 36 PE controls,
seven service entry controls, four Windows source-role controls and two
Inert builder pin and custody controls. A separate source review traced
both profiles and the derivative pins.

The private static build used the configured Windows link row with
x86-64-v3, CFG, strict CET, ASLR, NX, `0xA00` and `/WX`. It appended
only `+crt-static` to the target flags and supplied the two original
type-server companions beside their respective CRT libraries. The first
two links reached LLD and exited 101. The first identified seven SDK
names with different filename case. Supplying those aliases
revealed one more name. The final dispatch used the complete lowercase
projection of the admitted SDK library set. It verified every original,
checked for case collisions and added 179 aliases for byte-identical files.
The retries reused the owned build directory. The three dispatches spent
544.050 seconds under the original 680-second allowance.

The static image linked and passed all 22 selected commands on private
tree `2eda51e428f3f7adfc1bdf715b9d019bdfd003d6`. Its 877 source inputs hash to
`25c0e0abb50f6e2db513b03eac2c1cc0e95f0671a702b7da00fea833ba73efce`. Independent readback matched
the exact PE/PDB pair, resources, imports, map and original COFF object to
the link receipts. The retained dynamic control comes from the
[guarded component checkpoint](windows11-integration.md#build-the-matching-guarded-artworklab-inputs--11-december-2026).
The selected Windows graph, original SDK and compiler inputs, and
compiled UI resource match. The intervening changes affect Engine, platform and
verification sources outside the UI link inputs. The two original entry
objects differ only in the COFF timestamp. The current reader accepted each
image under its own profile and rejected both crossed choices at the
CRT member check.

The static image declares 20 direct imports and the retained dynamic
image declares 27. Both have zero delay imports. Static linkage removes
the direct `vcruntime140.dll` import and six direct UCRT API-set imports.
No other direct import changed. This is a statement about the linked
PE, with native loader and servicing behavior still open.

| Receipt under `p6-guarded-ui-crt-20261211.LBsOyL5Y/` | SHA-256 |
| --- | --- |
| `qualification-r1.json` | `a05a226cca4c23b146c8983b9579d02e05db6b0e9545cb22eb152387b57a3f24` |
| `qualification-r2.json` | `996d241f3117a7b45186e5e269aed88ca60c24f62943a1f59f1632a941c09fe6` |
| `qualification.json` | `d8e6461811161225c1640ee470c7b19ec22c44b1cad2f13ac842318c77c0cc7f` |
| `static-comparison/readback.json` | `c8b9707104056d06ce5bc6e98a628d0522aabaaf559f14d8525fd8b8cdaef1f8` |
| `retained-readback-r3.json` | `eb71ef2e55db08ef018f2be4eefdd233c733152ed0645215050cdb501f165390` |

This is cross-build evidence for the guarded UI. The package still needs
one supported runtime and servicing choice, admitted loaded-module and
startup observations, PRI and archive readback, and the complete signed
MSIX lifecycle.

#### Bind the guarded UI CRT startup members and compare package roles — 11 December 2026

B1/B3, W11-W10/P6 and CHECK-16/18/20/23/26. Read the guarded
Slint UI from the retained [matched ArtworkLab handoff](windows11-integration.md#build-the-matching-guarded-artworklab-inputs--11-december-2026).
The original receipt binds the PE, linker map and Microsoft library
inventory. Its exact 8,228,734-byte `msvcrt.lib` was available.
In isolated WSL, LLVM listed one member each for `exe_main.obj`,
`gs_support.obj` and `tlssup.obj`. Their AMD64 COFF definitions and
original paths match the map rows for `mainCRTStartup`,
`__security_init_cookie` and `_tls_index`.

The linked PE matches all 18 startup bytes and 191 cookie routine bytes
after resolving the original two and eight relative relocations.
The startup call reaches the checked cookie routine. The tail jump uses
the map's local CRT continuation. The COFF `_tls_index` is four bytes of
uninitialized writable storage. Its mapped symbol is the PE TLS
directory's index destination. Four controls refuse a crossed library
origin, changed linked instruction bytes, a consistently shifted cookie
map target and a consistently shifted TLS map symbol. The first shell
attempts stopped on isolated command lookup and archive-name matching.
The first decoded attempt found the CRT continuation in LLD's static
symbol table. The corrected reader selects that exact static row
separately from the public table. Independent source and receipt review
confirmed the final controls and scoped attribution. No Windows image ran.

A separate isolated readback decoded eight exact PEs from the matched
three-role handoff and the historical CRT comparisons. The dynamic
service artifacts at both checkpoints have identical module sets.
The static alternatives retain their original receipts and source cohorts.
Each readback checked unique descriptors, zero delay imports and the
`0xA00` dependent-load declaration.

| Guarded role | Direct modules, matched dynamic | Direct modules, static comparison | Static linked size delta |
| --- | ---: | ---: | ---: |
| Slint UI | 27 | 20 | +174,592 bytes |
| Laboratory Engine | 26 | 23 | +105,984 bytes |
| Laboratory Broker | 26 | 23 | +105,984 bytes |

All three static comparison images remove the direct `vcruntime140.dll`
import and six UCRT API-set imports. Each static service adds four
Windows API-set imports. Actual early, transitive and lazy loads,
installed service activation, the production maintenance helper and
the exact production CRT and SBOM inventory remain open. The current
configured link, payload and archive checks keep the dynamic baseline.

| Record under `v1-integration-20261211.2aYk0oer/` | SHA-256 |
| --- | --- |
| `startup-attribution.json` | `4da7af8a5f58f5beee2bdfab962696c62f2a6dcd3dbac01bfb494f84ea6b540a` |
| `role-readback.json` | `ca7e24764a3dc6fb922a1e740c92161b89578b47f7e4fc2e7d6b2a989ca25365` |
| `check_ui_crt_members.py` | `06f879891794bf40559d9bb3571cf853dd5626713bd02125f3b26e05878e62ea` |
| `compare_crt_roles.py` | `afdb1be09b5527806841dbff4c8e2a7a3194ac496c5c317ce7aeaf9f4c41c9a7` |

**W11-W10 runtime delivery decision preparation.** The single-package
contract includes all required runtime payloads and excludes a separate
runtime prerequisite. Central redistribution gives independent Microsoft
servicing and requires separate runtime installation. Microsoft's Desktop
Bridge guidance uses the associated runtime framework for dynamically
dependent packaged applications. A framework route needs evidence of
supported delivery within the current contract, including clean loading
and no-login service behavior. An app-local copy still needs support and
distribution clearance for this route. The provisioned Sandbox supplies
laboratory runtime evidence. [Packaging limits](../docs/windows-time-architecture.md#1810-packaging-tools-and-dependency-limits) ·
[Single-product contract](../docs/windows-time-architecture.md#191-mandatory-single-product-contract) ·
[Microsoft CRT deployment](https://learn.microsoft.com/cpp/windows/deployment-in-visual-cpp?view=msvc-180) ·
[Desktop Bridge CRT guidance](https://learn.microsoft.com/en-us/troubleshoot/developer/visualstudio/cpp/libraries/c-runtime-packages-desktop-bridge).

Static linkage is the closest current comparison to the single-package
requirement. Microsoft recommends centrally serviced DLLs where delivery
permits them. Static linkage requires a new NevroTick build and release
for a CRT fix. Before route selection, W11-W10 must join the per-role
runtime and rights inventory with build and release owners. Establish
applicable distribution terms for the exact toolset and assign CRT
advisory intake, pinned rebuild, signing and complete TUF update.
W11-W05/W11-W10 own the admitted client and server observations.
Verify clean install, cold and lazy module closure, effective
mitigations, maintenance and recovery. Assess the System32-only flag
against each final role's admitted module closure. Production linkage,
distribution clearance and release approval remain open.
[Microsoft deployment methods](https://learn.microsoft.com/cpp/windows/choosing-a-deployment-method?view=msvc-180) ·
[Microsoft dependent-load flags](https://learn.microsoft.com/en-us/cpp/build/reference/dependentloadflag).

#### Check the guarded UI's linked CRT transition at artifact admission — 11 December 2026

B1/B3, W11-W10/P6 and CHECK-16/18/20/23/26. The current object-backed UI
reader checks the bounded executable 18-byte `mainCRTStartup` sequence
after the existing gate-to-CRT comparison. It decodes the relative call
to `__security_init_cookie` and the tail jump to the local CRT
continuation. The call uses the selected profile's unique executable
`gs_support.obj` public. The tail jump uses the selected `exe_main.obj`
static symbol. Both addresses must agree with the map and PE, be distinct
and lie outside the compared startup bodies. An eight-byte loader
relocation write must be disjoint from the 18-byte CRT body as well as
the existing guarded entry. The two target bodies require separate
evidence. The original Microsoft member attribution remains separately
bound to its exact artifacts.

Fresh Windows build readback, relocated handoff inspection, ArtworkLab
payload staging and archive inspection all reach the object-backed
reader. Historical map-only receipts continue through map-based
admission. The shared-reader pin in the Inert builder and the
builder pin in the source policy were refreshed. The dynamic product
profile and private static comparison keep their original selection.

The unchanged predecessor accepted all 15 malformed PE or map controls.
It also accepted the copy of the handoff with a changed CRT instruction
under repinned inputs and the archive control with a crossed cookie
map origin under a new receipt pin. The corrected readers refused each
case and accepted the original inputs. Synthetic controls exercise both
relative targets, instruction shape, the original member and static
table, and raw DIR64 writes that touch or cross the CRT interval.

In separate network-isolated WSL execution, both exact December 11
UI PE/map/object triples passed the current reader. The earlier
December 10 object-backed triple also passed a fresh readback at its
original identities. The configured MSIX inspection reconciled all 63 held files in the retained
matched handoff, with `assembly_ready=false`.

The final targeted checks passed 40 PE tests, 89 role-source controls,
18 verifier MSIX tests, and 141 Inert, service and ArtworkLab
staging and archive controls. The broader verifier run reached the
new handoff case successfully and stopped before its full summary at
its 95-second ceiling. The configured MSIX selection was then
executed in full. One first service archive run lacked the required
isolated Python flag. One Inert control stopped on its normal 4 GiB
storage preflight. Both setup errors were retained and the same
controls passed with isolated Python and adequate private scratch.
Native Windows execution, release CRT selection and complete signed
and installed MSIX qualification remain open.

The updated reader and policy pass the strict fixture check. The
product admission captures 859 inputs at
`9ae2a5c3dbfc0814ba9e659b8f62f0516e140f1f3653f9921eecbdccbac91401`. The
raw checks, predecessors and retained-input readback are recorded in
`b3-ui-crt-transition-20261211.ibvgPYWS/evidence.sha256`, SHA-256
`d102765ffa4c22ed326519e9ebded64082e63b3264bc926b586c4ac7c719a9c0`.

#### Refuse late terminal observations in the guarded compiler owner — 11 December 2026

B1, W11-W05/W11-W10 and CHECK-20/25/26/27. The fixed compiler
owner previously returned a completed process/job/pipe observation
before testing its 120-second post-launch work cutoff. If the final
observation completed at or after the cutoff, the caller could
continue to validate and transfer the DLL as an observation.

Each observation cycle now checks the original cutoff before polling.
After the original process signal, empty job, both diagnostic pipe
EOFs and exit status, acceptance requires a new clock reading strictly
before that same cutoff. Pending work waits for at most the remaining
time, capped by the existing ten-millisecond polling interval. A
timeout goes through the existing forced retirement and handle-close
path with the original typed refusal. The separate 30-second
retirement budget continues to govern settlement during cleanup.
These checks bound acceptance around the existing native observations.
Actual behavior of those calls and guest cleanup still need native
evidence.

The portable boundary test preserved the earlier success-first
ordering as its failing control. An otherwise complete observation at
equality returned a completed report and failed the exact assertion.
The repaired decision accepts completed and pending cases one
nanosecond before the cutoff and refuses both at equality and after
it. This test exercises the same acceptance decision as the Windows
loop. It uses model observations and executes no Win32 calls. The
cross-link roster is rebound to the independently admitted 237 test
names plus the single new boundary case. The platform and doctest
rosters remain as previously bound. The 11 fixed compiler-plan
controls and all 44 cross-link Python controls passed.

The first graph setup stopped because the isolated checkout lacked its
ignored receipt directory. Creating that directory allowed the configured
graph to run without changing source or admission. On frozen tree
`320b743bca11eb0a1836a60c3a1f140d46e9ff86`, all six graph and twelve
source commands passed, with 238 fixture tests in each of the ordinary
and optimized GNU rows. The new boundary test ran in both profiles.
Windows-target Clippy and the two configured diagnostic cross-link
commands passed. Independent readback verified the exact roster delta,
the 1,008 inputs at `ce618ba25bf5e67214c343664afa6fd7bb42a6a5e031f62dd7e917413ec6ac57`, and
the emitted PE/PDB pair.

| Record under `b1-compiler-completion-cutoff-20261211.PPRtZ6xJ/` | SHA-256 |
| --- | --- |
| `graph-setup.log` | `67dcaabad8c07e9ba21b952109f0681543f4a75768cba706c8bd2d5977d110b0` |
| `red.log` | `822d3c55fb4a417564e8b24369220fb14b99a64229e350ba85041268c902770e` |
| `green.log` | `72af7b60b666b6e4bb7b2c53a5d1818aca16b5bd645a6027d1a66dac6cf1515f` |
| `qualified/b1-compiler-completion-cutoff-20261211-graph.json` | `b8e60bcc5d54734a05d1e1ead8e4d7545dda85e3211dcc1e5a5b0763d4b772a8` |
| `qualified/b1-compiler-completion-cutoff-20261211-source.json` | `2eee670ab85aae126fe527c7eb4ee89bf6bf4bf16023165780fb3287caddbb3b` |
| `qualified/cross-b1-compiler-completion-cutoff-20261211-link.json` | `707d7932a16e670b1b5263bf4fad24b7d57eda2dd99be348fa750cd809f3264e` |
| `readback.json` | `e462a6f14b1312018708558319f94691e11155c77b365b179aa1e1302b523118` |

The native timeout-to-retirement control still needs the admitted
ordinary actor, protected paths, bounded writes, exact compiler and
references, and confirmed process/job/stream observations. The Windows
compiler was not dispatched. DLL pinning, package and release gates
keep their existing scope.

### C394 Replace the yanked Slint dependency — 28 December 2026

**S0.1/S0.5 · CHECK-19/20/26 · NT-19.** The product job on
`ae99efdb` rejected `field-offset 0.3.6`. David's [one-use decision](../docs/nevrotick-owner-decisions.md#field-offset-dependency-cooldown-exception--28-december-2026)
was consumed at 21:37 UTC on 27 December. The guarded precise update from
`0389083f…` produced the exact approved lock `272a03ec…`, graph
`5b7e3190…` and resolution `64100810…`. All other 609 package records
matched. Only this package's `rustc_version` build edge disappeared.
The ordinary successor `9bb52e3c…` carries the historical exceptions.
Do not dispatch the resolution again.

`dependency-updates`, `security-build-deployment`, contract and
integration QA covered source, licence, variance, auto traits, alignment
and provenance through `const-field-offset` into Slint. Independent plan,
source and integration reviews led to a separate spent-exception control
and a new Engine rustdoc binding for moved examples. The admitted vendor
and four dependency rows on C394 passed all 120 commands across GNU and
MSVC targets. The shared lock then passed 66 admission controls. C397
built Slint against 0.3.8 on GNU Linux. All 15 update callbacks and five
calendar cases passed. We separated stderr after Fontconfig warnings
obscured the first result. Font rendering remains unverified.

The full local portable runs stopped at a 4 GiB aggregate memory limit,
then a compiler SIGKILL of uncertain cause, then the storage guard
(4,359,954,432 bytes available against 4,600,000,000 required). Reserve
more output space before repeating. Private receipts include C394
`age-output.sha` 48f8bd06, `deps.sha` f250191a and C397 `slint2.outcome`
32f1c66b. Native Windows and hosted verification need the actual successor.

### C424 Update the admitted compiler and product dependencies — 28 December 2026

**S0.1 · R4-B-02, CHECK-19/20/26, OD-19.** David requested Rust 1.101
and dependency updates after C423. Start at `5d738b55` plus C422–C423
(`d7f05e77…` working patch). Keep the 610-package lock `272a03ec…` as
the comparator and the installed 1.100 cohort for rollback. No exception,
new feature, updater linkage or change to native execution holds.

Stage | §5 skills and trigger | Action and evidence | Owner and next condition
--- | --- | --- | ---
Scope | plan-code-change, plan-architecture, plan-threat-model, plan-independent-review, qa-subagent-dispatch and qa-context-checkpoint | Trace the compiler through setup, inventory, guarded resolution, CI and actual callers. Review the plan before implementation. | Coordinator owns the checkout and private C424 packet. Preserve historical, analysis and proof cohorts.
Environment | dependency-updates, wsl-cleanup, security-build-deployment, security-crypto-secrets and §5 common QA | Verify official 1.101.0, components, Windows target and linker. Compare the unchanged lock first. Survey enabled packages, retained patches, build inputs, features and grants. | Admit exact bounded changes only through the guarded resolver with complete age and licence evidence. Preserve 14-day denial and yank checks.
Integration | implement-rust, implement-rust-contracts, §5 common and P0 graph QA, qa-integration-tests, qa-security-boundaries, qa-fault-recovery, qa-performance-resources and qa-final-qualification | Exercise admitted and mismatched tools, frozen graph rows, collectors, affected Rust tests, Clippy and service thread controls. | Reconcile the changed identities before promotion. Keep native, package, coverage, mutation and release gates separate.

**Compiler and graph.** The [Rust 1.101.0 release](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/)
now supplies the workspace minimum, compiler, Cargo and bundled LLVM/LLD
23.1.8 on WSL. The verified distribution and 4,047-file inventory
(`87cbf0ff…`) sit alongside 1.100.0. The default outside this checkout
is unchanged. Stable analysis admits the new pointer and rejects the old
one. Historical C394 controls retain their exact inputs.

The isolated compiler transition reproduced the old lock byte for byte.
Two guarded resolutions changed only these packages.

| Package | Previous | Selected | Reach |
| --- | --- | --- | --- |
| `ab_glyph` | 0.2.32 | 0.2.33 | GNU metadata |
| `owned_ttf_parser` | 0.25.1 | 0.25.3 | Required by that update, GNU metadata |
| `sha2` | 0.11.1 | 0.11.3 | Engine Roughtime verification |

Lock `a0bde08d…` retains 610 packages, 595 registry sources and 1,819
edges. No new exception, execution feature or build grant. Keep the
shared service, peer, toolkit and held fuzz graphs on their separate
admission paths.

**Verification.** Independent plan, resolver, compiler, graph, roster and
final input reviews covered the transition. The Slint, native UI, CPU and
Windows metadata skills covered the additional consumers. Rust 1.101
flagged a redundant closure in a writer test and the placement of a UI
test module. Matching the writer outcomes and moving the scroll tests
resolved both with the lints intact.

- Before the UI test move, product `cf78eeab…` passed GNU Core 743 and KE
  840 ordinary tests, KE optimized 840 with Nextest identity readback,
  and Core/default Engine/KE documentation 154/102/103. Strict Clippy
  covered Core and four Engine profiles on GNU and the MSVC target.
  Roughtime passed 41 library and 69 integration cases with and without
  KE in debug and without KE optimized. The combined optimized build
  stopped on SIGKILL before listing. Its 69 optimized integration cases
  passed separately. Keep that library run incomplete.
- The final 877-input product `f8ef5dca…` passed 30 dependency checks
  per profile across both targets in default, KE, Roughtime and combined
  configurations. The 204 direct bindings matched and all 772 analysis
  tests passed. Rustdoc controls refused the wrong compiler roster even
  with equal counts. GNU optimized Core 743, both default Engine profiles
  353 each and both fixture profiles 271 each passed. GNU and MSVC-target
  Clippy covered the corrected writer and UI tests. The GNU scroll case
  and 172 text and native UI checks passed.
- The first service graph stopped below the 4 GiB reserve with no receipt.
  C424-S independently checked and archived four C342 compiler caches,
  preserving all 187 partial output files. The archive `2c07f001…`
  restored all 1,279 entries. Net WSL recovery was 479,842,304 bytes.
  The campaign remains incomplete. On the final 1,031-input service
  `0f036565…`, the new graph `490b6fb5…` passed six commands. The ordinary
  single-thread fixture receipt `14e0e918…` matched all 271 expected tests.

The private C424 packet retains first failures, identities and raw results.
The full portable workflow still needs sustainable build space. Repeat
affected checks on the next frozen product. Hosted, coverage, mutation,
native, installation and release gates remain separate. Resume the
[Engine–Core comparison](../docs/plans/development-plan.md#current-v1-continuation).
