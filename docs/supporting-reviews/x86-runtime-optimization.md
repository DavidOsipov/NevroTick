# x64 baseline and runtime optimization research

Research checked on **30 October 2026**, Asia/Tbilisi. This report supports
[OD-07](../nevrotick-owner-decisions.md#11-od-07--x64-baseline-and-runtime-optimization),
[hardening §6.7](../windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch)
and the [planned implementation workstream](../plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream).
Those canonical records own the adopted policy and acceptance gates. The existing
[build-optimization task](../../tasks/build-optimization.md) remains the execution
record for subsequent configuration, artifact and measurement evidence.

**6 November supersession note:** the current target configuration and exact
admission controls now select required `x86-64-v3` and the expanded hardening
vector. See the [implementation checkpoint](../../tasks/build-optimization.md#required-v3-and-maximum-compatible-hardening--6-november-2026).
The generic settings and pending migration below describe the 30 October
research snapshot, not permission to restore that product floor. Native/startup
qualification and measured higher-feature work remain open.

## Decision and present implementation

David selected an **`x86-64-v3` minimum**, superseding the earlier v2 proposal,
with optional higher-feature optimization.
The accepted direction is a baseline executable containing separately compiled
functions selected through runtime feature detection. AVX2 is already available
in the selected baseline; an optional v3/AVX2 fallback layer is unnecessary.
Useful AVX-512 paths are to be implemented and qualified for measured workloads;
availability alone does not establish that a path improves NevroTick.

At this research snapshot, `.cargo/config.toml` and its admission checker still
select **generic `x86-64`**. The v3 migration, optional kernels, native compatibility
matrix and comparative performance results are pending. This documentation task
changes no compiler flags, Rust code, dependency graph or historical receipt.
The selected floor is a deliberate compatibility change; supporting a Windows
version alone does not qualify the effective CPU/OS/VM feature combination.

## What Rust supports

Rust can compile selected functions with `#[target_feature(enable = "...")]`
while the rest of the program retains its declared baseline. A dispatcher uses
`std::is_x86_feature_detected!` to choose a compatible precompiled implementation.
This is ahead-of-time function multiversioning: detection neither recompiles the
application nor changes its global instruction requirements. Rust documents both
the [dispatch pattern](https://doc.rust-lang.org/std/arch/index.html#dynamic-cpu-feature-detection)
and [per-function code-generation rules](https://doc.rust-lang.org/reference/attributes/codegen.html#the-target_feature-attribute).

The CPU names are cumulative feature bundles, not interchangeable performance
ratings. The [primary x86-64 psABI definitions](https://gitlab.com/x86-psABIs/x86-64-ABI/-/raw/master/x86-64-ABI/low-level-sys-info.tex)
give the following additional requirements above each preceding level:

| Level | Added architectural requirements |
| --- | --- |
| v2 | CMPXCHG16B, LAHF/SAHF, POPCNT, SSE3, SSSE3, SSE4.1 and SSE4.2 |
| v3 | AVX, AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE and OSXSAVE |
| v4 | AVX512F, AVX512BW, AVX512CD, AVX512DQ and AVX512VL |

`is_x86_feature_detected!("avx512f")` establishes that particular feature, not
the entire v4 bundle. A kernel enabling only AVX512F can use its exact check;
one compiled with additional features must establish all its requirements.
Omitting an unused extension does not inherently generate invalid code. Use all
five when declaring a full-v4 implementation; a narrower kernel may enable only
its required subsets. Intrinsics and called functions remain part of that safety
contract, so checking just the name of the outer function is insufficient.
Rust's detection macro accepts individual supported feature names, with
[separate checks for multiple features](https://doc.rust-lang.org/std/macro.is_x86_feature_detected.html).

CPU feature bits alone do not establish usable AVX state. Rust's
[x86 detection implementation](https://doc.rust-lang.org/src/std_detect/detect/os/x86.rs.html#181-201)
checks OSXSAVE and XCR0 state before reporting usable AVX/AVX-512 features. Use
that supported detector; do not substitute raw CPUID tests or change OS extended
state. VM masking is assessed from the features available inside the guest.
Missing baseline AVX state rejects a v3 payload before launch. Missing only the
additional AVX-512 state, with usable v3, selects the v3 implementation.

Executing a target-feature function without its required support is undefined
behavior. The Rust Reference also prevents higher-feature functions from being
inlined into contexts lacking those features. Every unsafe dispatch crossing
needs a narrow reviewed safety owner; detection and a comment are not substitutes
for checking the actual callee's complete enabled feature set.

### Detection caching and dispatch ownership

Rust 1.99.1's [pinned feature cache](https://github.com/rust-lang/rust/blob/58cf8f9c35b355199727627d07ae34a4e2846d67/library/std_detect/src/detect/cache.rs#L55-L90)
already stores discovered features in atomics. The x86 cold probe uses CPUID and
XGETBV; warm feature checks consult cached bits rather than making a syscall for
each packet. Features enabled at compile time can resolve to true through the
[macro's documented behavior](https://doc.rust-lang.org/std/macro.is_x86_feature_detected.html).
This is feature caching, separate from caching the chosen application kernel.

For a measured repeated-selection cost, prefer selecting a typed implementation
at initialization and retaining it in its ordinary owner. A
[`OnceLock<Kernel>`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html)
is a supported safe publication mechanism when shared lazy initialization is
needed; reading it or making an indirect call still has costs to compare.
Do not adopt raw `AtomicPtr` conversions as an automatic optimization. Mutable
publication requires an actual use case and ordering/lifetime/safety proof.
Check cold/concurrent initialization, warm lookup, fallback and immutable feature
preconditions. No cache makes a synthetic feature override safe for native
instruction execution. These are implementation choices, not measured speedups.

## Pinned compiler observations and build implications

The subsequent multi-reviewer research is consolidated in the skill's
[x86 caveats and discriminating controls](../../.agents/skills/implementation/implement-cpu-dispatch/references/x86-caveats.md).
It covers inherited flags and DLL startup before prerequisite checks; cfg/helper
compilation and post-LTO instructions; callable/vector ABI safety; AVX512VL OS
state and Windows CONTEXT API meaning; OnceLock initialization and platform cache
lifetime; input-size and sparse-cadence profitability; and vector tail, arithmetic
and rejection contracts. Findings use primary Rust, Microsoft and Intel sources;
the selected controls are proposals until executed on an admitted candidate.
No universal AVX-512 slowdown, required affinity pinning, new compiler defect or
permission to adopt nightly SIMD follows from those sources.

The research queried the hash-admitted **Rust 1.99.1** compiler with
`--print cfg --target x86_64-pc-windows-msvc -C target-cpu=<level>`. This generated
no application artifact. Relative to the preceding Windows CPU selection, the
reported cfg additions were:

| Query | Additional reported target features |
| --- | --- |
| `x86-64-v2` | `popcnt,sse4.1,sse4.2,ssse3` |
| `x86-64-v3` | `avx,avx2,bmi1,bmi2,f16c,fma,lzcnt,movbe,xsave` |
| `x86-64-v4` | `avx512bw,avx512cd,avx512dq,avx512f,avx512vl` |

These are compiler-visible additions over that target's existing defaults, not
replacement definitions of the architectural levels. A cfg query proves neither
whole-package compatibility nor execution on the supported Windows matrix.
The [rustc CPU and feature controls](https://doc.rust-lang.org/rustc/codegen-options/index.html#target-cpu)
govern code generated for the selected compilation; they do not rebuild supplied
standard libraries, external native objects or system DLLs automatically.

During migration, change the admitted target-specific CPU entry and its policy
controls together. Preserve the complete CFG/ASLR/DEP and `/WX` vector, checked
arithmetic, symbols and other selected profile settings. The quoted standalone
`RUSTFLAGS="-C target-cpu=..."` recipe can replace this repository's configured
target flags. It is unsuitable as the product migration command. The selected
future target CPU is `x86-64-v3`; keep `native` and global v4 features out of the
distributed baseline. A higher-feature function still needs exact runtime gates.

Below-v3 rejection must run in qualified lower-baseline-compatible prerequisite
code before any v3 payload executes. It must establish the full cumulative v3
CPU set and OS-enabled AVX state, including the required OSXSAVE/XCR0 conditions.
A check inside an already v3-compiled application does not prove safe admission
on an unsupported processor. Keep the currently selected
complete-MSIX delivery model under OD-05 and lifecycle ownership; this requirement creates no
separate download, installer package or generic privileged execution surface.

## Fit to NevroTick and numerical constraints

The current core has small bounded histories and prescribed chronological
floating-point operations. A useful SIMD benefit is therefore a hypothesis to
measure, rather than a result implied by the feature level. Start with a named
hotspot and its real caller; avoid a generic dispatch framework or a new product
crate solely to manufacture an optimization target.

Preserve private checked construction, typed errors, resource limits, independent
oracles and all existing security gates. The pure core's `forbid(unsafe_code)`
remains. A required unsafe CPU-specific adapter must have an admitted owner and
safe checked interface without weakening that prohibition.

Parallel reductions, changed accumulation order, approximate operations and
deliberate FMA can change numerical results or which checked rejection is reached.
Rust's [`f64::mul_add`](https://doc.rust-lang.org/std/primitive.f64.html#method.mul_add)
has single-rounding semantics. Enabling an instruction feature does not authorize
new arithmetic semantics. Preserve specified results and errors; any proposed
numerical change needs its own reviewed contract and independent expectations.
Do not add fast-math, flush-to-zero/denormals-are-zero, changed rounding modes or
unchecked transformations as an incidental optimization.

AES, PCLMUL and VAES are separate capabilities, not guarantees of the v2/v3/v4
levels above. Prefer the admitted maintained crypto provider's per-feature
dispatch. The ISA decision changes no held TLS/provider, licence, trust or NTS
algorithm-admission gate, and calls for no new cryptographic primitive.

## Conditional candidate: safe_unaligned_simd — 15 December 2026

**Disposition:** evaluate only when an actual measured SIMD memory-access need
emerges under OD-07. David requested preserving this option for future use.
This is not dependency selection, an optimization result or a new V1 gate.
The required v3 floor, existing workstream, native holds and algorithm scope
remain unchanged.

### Capability and limits

The [published 0.2.5 documentation](https://docs.rs/crate/safe_unaligned_simd/0.2.5)
lists a 28 February 2026 release, MSRV 1.88 (1.89 for optional AVX-512),
MIT OR Apache-2.0, no normal dependencies and support for x86/x64 loads/stores,
NEON and Wasm SIMD128. The
[reviewed manifest](https://github.com/okaneco/safe_unaligned_simd/blob/fc51530a9e0c7c7e7685fb58179d6ba649b97079/Cargo.toml)
has empty default features and optional `avx512`. Its
[published AVX source](https://docs.rs/safe_unaligned_simd/0.2.5/src/safe_unaligned_simd/x86/avx.rs.html)
illustrates the benefit: a load receives `&[f64; 4]` rather than a raw pointer;
a store receives `&mut [f64; 4]`. Supported integer loads use width-constrained
types. The library contains the underlying unsafe operations; it does not
eliminate them from the trusted dependency graph.

Use these wrappers when an independently justified explicit SIMD kernel needs
full-width loads/stores and the checked reference API removes caller-owned
raw-pointer memory obligations. Unaligned access relaxes the vector alignment
requirement, not Rust reference validity, scalar alignment, initialization,
lifetimes or aliasing. Form correctly sized references from checked slices
(e.g. `as_array`/`as_mut_array` on the pinned Rust where applicable); handle
incomplete tails explicitly. Do not reinterpret arbitrary domain structs or
create an invalid reference to satisfy a wrapper. Use ordinary safe Rust or
already-safe stable standard-library intrinsics when adequate.

The crate neither vectorizes arithmetic nor supplies dispatch, fallback, checked
fixed-point operations, endian conversion, gather/scatter or AVX2 masked
load/store wrappers. Higher-feature execution still needs the caller's exact
CPU/OS feature admission and the reviewed dispatch seam outside pure owners
where unsafe is necessary. Preserve their `#![forbid(unsafe_code)]`.
Do not enable AVX-512 globally or add a separate AVX2 tier to the v3 Windows
baseline. NEON/Wasm availability does not select additional product targets.

### Candidate workloads

The [14 December source review](https://github.com/DavidOsipov/NevroTick/tree/e3288717bc11bac9c3aea3bb0e27b8754f8c4d0b/crates)
found no handwritten first-party SIMD loads/stores to replace. At the
15 December documentation baseline (`0026479b0b93`), the lockfile
still lacks this crate and the following numerical candidates retain their
relevant contracts:

| Candidate | Revisit condition and reservation |
| --- | --- |
| [Conditioned suffix selection](../../crates/time-core/src/conditioned_fit.rs) | Profile representative and worst-case repeated fitting (up to 62 suffix fits, each with five chronological passes). Separate repeated work, interval computation, validation and memory traffic before selecting a kernel. Interleaved scratch records and sequential reductions may make packing and SIMD unprofitable. |
| [Window variance divisor transformation](../../crates/time-core/src/window_variance.rs) | A narrower pointwise candidate with contiguous scalar input/output after threshold calculation. Evaluate only if its measured cost matters; preserve conditional and intermediate checks over the bounded window. |
| Future bounded statistics or replay | Revisit for a real admitted large-batch consumer with attributable CPU work. A replay-only benefit earns only replay credit; preserve storage, population and retention contracts. |
| Existing protocol, crypto and native scalar adapters | No default use: the reviewed NTP header is a checked 48-byte representation, scalar native unaligned reads are not vector kernels, and crypto stays with its admitted provider. |

A small source/history bound does not rule out repeated computational work.
It also does not establish a memory bottleneck. The current O3/ThinLTO/v3
configuration permits compiler vectorization; inspect generated code before
writing intrinsics. No throughput, accuracy, power or latency gain is measured.

### Adoption and qualification

1. The existing algorithm/performance owner identifies the actual caller,
   useful workload and attributable cost. Predeclare finite attempts, primary
   metric, guard metrics and decision rule. Compare the ordinary optimized
   safe implementation first; include data preparation, dispatch and tails.
   If safe scalar/auto-vectorized code suffices, retain it. Do not introduce
   the dependency just for future-proofing or a feature probe.
2. For an explicit kernel that requires these wrappers, inspect the exact
   published version, used functions and sealed width traits, internal unsafe
   contracts, dependency/feature/target graph and upstream changes. Recheck
   MSRV, provenance, advisories, licence compatibility (evaluate the MIT
   grant for GPL-2.0-only consumers) and the existing 14-day cooldown under
   [dependency admission](../../.agents/skills/environment/dependency-updates/SKILL.md).
   No dependency, feature or audit is admitted by this dated review. Select
   only required features, with AVX-512 separately justified.
3. Independently compare the new kernel and unchanged reference at the actual
   consumer. Preserve exact integer time arithmetic and overflow refusal,
   chronological floating-point operations and interval enclosures, finite
   and underflow checks, canonical zero where required, first error
   precedence and atomic publication. Do not add reassociation, FMA,
   approximate arithmetic or changed rounding as incidental optimization.
   Exercise valid and refused neighbors, short/empty/exact-width and
   tail lengths, alignment offsets, final buffer boundaries, multiple
   failing lanes and failure/no-effect behavior. A reference-based load
   does not prove the surrounding algorithm.
4. Use the [CPU dispatch skill](../../.agents/skills/implementation/implement-cpu-dispatch/SKILL.md)
   and the existing native matrix below. Qualify each executed feature set
   and the v3 fallback; synthetic selection evidence alone does not qualify
   an instruction path. Compare complete useful-work CPU/latency,
   wakeups/power, memory and binary size on admitted Windows rows with
   normal protections, including sparse tracking and bounded bursts.
   Require numerical/rejection parity and applicable CHECK-19/20/21/25/26
   evidence before retaining a specialization. If a candidate is not
   beneficial, retain the baseline and record the cause and re-entry trigger.

Keep results in the
[existing build task](../../tasks/build-optimization.md#conditional-simd-memory-wrapper-candidate--15-december-2026).
No benchmarks, product tests, new dependency, feature, implementation or native
qualification were performed for this documentation decision.

## When to evaluate fearless_simd

**18 December 2026.** If profiling justifies explicit vector arithmetic or
runtime dispatch, evaluate `fearless_simd` first. Its
[vector API and `dispatch!`](https://github.com/linebender/fearless_simd/blob/2ac6acdd13efb7689a6e80049a4933516a57ec20/fearless_simd/README.md#L41-L114)
let a kernel use safe slice access, lane-wise arithmetic and runtime backend
selection without writing a separate set of intrinsics for each CPU. Keep
[`safe_unaligned_simd`](#conditional-candidate-safe_unaligned_simd--15-december-2026)
for kernels that only need safer loads and stores. Neither dependency is
approved. In the [dependency graph at `03b057dd8418`](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/Cargo.lock),
the [Engine](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/nevrotick-engine/Cargo.toml)
does not depend on the workspace `time-core`. Measure Core and replay work
separately until an integrated caller can demonstrate an Engine benefit.

### Check for repeated work first

[Window preparation](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/time-core/src/conditioned_window.rs#L1445-L1469)
derives the divisors once. The [selector](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/time-core/src/conditioned_fit.rs#L2337-L2402)
keeps them fixed while trimming one row at a time. Each fit's
[geometry pass](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/time-core/src/conditioned_fit.rs#L1004-L1040)
recomputes each remaining row's rounded reciprocal and its interval enclosure.

The [suffix selection fixture](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/time-core/tests/conditioned_fit.rs#L2556-L2599)
with `h = 27` and minimum 3 expects start index 8. The nine fits cover
12 down to 4 rows. This gives 72 evaluations of the reciprocal and its
enclosure for 12 distinct rows. Reuse could reduce that count from 72 to 12
in this fixture. Any time saved depends on search depth and storage costs.

If repeated fits are costly, benchmark scalar reuse within **one selection**.
As the first fit proceeds, save each successful pair by original row in
bounded scratch. Reuse it only for that immutable batch. Recompute each
suffix's sums in chronological order and discard scratch on return. Compare
first-fit success, repeated trimming, stopping at the minimum and early
failure. Check selected rows, interval bounds, result bits and the first
error with its original indexes. Include scratch cost even on an early exit.

### Where SIMD fits

- Start with the independent [variance divisor loop](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/time-core/src/window_variance.rs#L307-L387)
  only if profiling identifies it as costly. Measure the complete operation
  for 1–64 samples, including validation, sorting, masks and tails. Distances
  at or below the threshold must keep a divisor of one. Preserve subnormals,
  separate rounding and the first failing row's arithmetic stage. Publish
  results only after all rows succeed.
- Check error order with precision $q = 2^{-1074}$ (the smallest positive
  binary64 value) and distances $[2^{-500}, 1, q, q, q]$.
  The first distance overflows at `Square`. The second would fail at `Ratio`.
  Swapping them must change the reported stage to `Ratio`. Checking all lanes
  for division failure first would report the wrong error in the original order.
- Keep the [five chronological passes](https://github.com/DavidOsipov/NevroTick/blob/03b057dd841838e596c319e1888a5a54248cbe2f/crates/time-core/src/conditioned_fit.rs#L1403-L1415)
  in order. The [1.3.0 four-lane sum](https://github.com/linebender/fearless_simd/blob/2ac6acdd13efb7689a6e80049a4933516a57ec20/fearless_simd/src/generated/simd_trait.rs#L6094-L6099)
  pairs the two halves. For binary64 inputs $[1, 2^{-53}, 2^{-53}, 2^{-53}]$,
  a left fold yields 1 while this pairing yields $1 + 2^{-52}$. Fixed-width
  reproducibility alone cannot ensure scalar parity. Preserve the left fold
  and separate arithmetic steps. Avoid `reduce_sum()`, fused operations and
  approximate reciprocals in these fits.
- Future statistics or replay code could vectorize across independent
  observations. Measure those batches separately from live tracking.

### Dependency and dispatch checks

The [1.3.0 release](https://docs.rs/crate/fearless_simd/1.3.0) dates to
24 November 2026. Its [workspace](https://github.com/linebender/fearless_simd/blob/2ac6acdd13efb7689a6e80049a4933516a57ec20/Cargo.toml#L11-L18)
declares Rust 1.89 and Apache-2.0 OR MIT. The [core crate](https://github.com/linebender/fearless_simd/blob/2ac6acdd13efb7689a6e80049a4933516a57ec20/fearless_simd/Cargo.toml)
defaults to `std` with no mandatory dependencies. Review optional `libm` and
the separate [`fearless_simd_macros` crate](https://github.com/linebender/fearless_simd/blob/2ac6acdd13efb7689a6e80049a4933516a57ec20/fearless_simd/README.md#L51-L67)
only if used. Recheck the exact graph, internal unsafe code, advisories, MIT
grant and 14-day cooldown under [dependency admission](../../.agents/skills/environment/dependency-updates/SKILL.md).
Keep `#![forbid(unsafe_code)]` in Core.

The [x86 detector](https://github.com/linebender/fearless_simd/blob/2ac6acdd13efb7689a6e80049a4933516a57ec20/fearless_simd/src/lib.rs#L282-L349)
requires an Ice Lake feature set for `Avx512`, including VNNI and VBMI2
beyond x86-64-v4. A v4 machine can therefore take the v3 path. Keep v3
launch admission separate from `Level::new()`. Compare the best safe
O3/ThinLTO/v3 implementation against each eligible backend under the
[native qualification rules](#required-qualification-and-selection-rule).
Include dispatch, code size and power costs. Record the decision in the
[build task](../../tasks/build-optimization.md#evaluate-reciprocal-reuse-and-simd-arithmetic).

## Required qualification and selection rule

Freeze the selected component, feature sets, source/graph/tool identities, scalar
reference, useful workload, metrics and decision rule before an experiment.
Retain actual selected-path evidence with input/output facts; test-path labels
alone establish no executed instruction coverage.

| Environment/control | Required observation |
| --- | --- |
| Below v3, including a v2-only CPU or masked VM | Lower-baseline-compatible prerequisite rejects before v3 payload execution; no illegal-instruction-based admission scheme |
| Qualified v3 CPU and OS | The v3 baseline completes healthy and hostile cases, including its AVX2-capable code, without requiring AVX-512 |
| Qualified v4 host | Execute each eligible AVX-512 kernel and verify its correctness and benefit. Confirm v3 fallback when a required extra feature is missing. |
| AVX unavailable to OS or guest | Prerequisite rejects before v3 payload execution despite physical CPU capability |
| AVX-512 unavailable but full v3 usable | Dispatcher selects the v3 baseline despite underlying physical CPU capability |
| Forced fallback on capable hardware | Baseline executes through the real dispatcher and retains expected results and failures |
| Invalid/stale/boundary inputs on every usable path | Identical applicable admission, bounds, error/effect and lifecycle guarantees remain observable |

Tests may suppress optional higher-feature capabilities to exercise the v3
fallback. Missing required v3 support must instead fail prerequisite admission.
Tests must never force an unsupported feature true and then execute its kernel.
Pure selector tests and mocked feature masks establish routing logic only; native execution remains
necessary for each claimed instruction path. Inspect final emitted artifacts and
the complete native dependency graph for accidental higher-feature requirements.

Use bounded repeated comparisons under comparable Windows/protection conditions.
Record useful-work latency, CPU time, allocations/private bytes, wakeups/power
where applicable, startup, dispatch overhead and final binary size. Preserve
coverage/mutation and required native evidence for the changed scope. Retain a
fast path only when its declared benefit and guard metrics pass; choose the lower
implementation when evidence favors it. The fallback remains a supported path.
No speedup, native ISA qualification or complete-product gate is established by
this report. Candidate results belong to the existing build-optimization task.
