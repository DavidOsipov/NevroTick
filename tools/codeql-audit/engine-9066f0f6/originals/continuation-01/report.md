# Engine uncovered-area continuation

Candidate and guidance: **9066f0f68a06b3d213f63395ec0c3af233e5513b**, 30 December 2026. Review/tests only. No product source, policy, dependency version or acceptance threshold changed.

**No new Engine defect was validated in the investigated paths. Eighteen additional exact tests passed:** ten default-feature cases and eight controlled KE-prototype cases. They are disjoint from the previous fourteen, giving **32 distinct executed identities across the two current passes**. This continuation adds receiving, policy and real Core-consumer evidence; it does not establish whole-Engine or Windows correctness.

## What this pass adds

| Outcome | Source path and observation | Result and limits |
| --- | --- | --- |
| Receive chronology before managed control effects | Staged reply → `try_commit_managed_reply` → original correlation/epoch guards → whole-bracket chronology check → `PolicyState::control` | Reversed or pre-send control brackets preserve the pending request and policy; a subsequent ordered/equal bracket succeeds. An ordinary header instead retains inert Header/CaptureOrder history. Cutoff/Stop/epoch cases preserve their own precedence. No defect found. |
| Exact receive-work boundary and fallback | `charge_selected_datagram` → `stage_selected_series_reply` → `can_receive` → original request timer → `expire`/address fallback | In the actual driver, 63 rejected reads plus a valid sixty-fourth produce first-peer Header. Sixty-four rejected reads stop further receives but wait for the original cutoff before Budget and a successful second peer. No third-peer traffic. No defect found. |
| Retained control across policy contention | Serial read owner → `ReplyCommit::retain` → repeated final policy acquisition | The same already charged candidate retains its original deadline and raises its processing lower bound across two releases. Reversed/equal/later observations, Stop and expiry have distinct tested outcomes. No duplicate RATE mutation or receive debit was observed. |
| Selective re-enable atomicity | `SourcePolicyAuthority::reenable` validates the whole selection before its mutation loop | A valid prefix followed by a stale/foreign/duplicate target leaves state unchanged. Accepted source-only/endpoint-only and 96-target selections retain own RATE intervals/floors while advancing selected revisions/epochs. No defect found. |
| Receiving chronology | Actual socket registrations → `SeriesReceiver::issue`/`receive` | A later socket registered before the preceding terminal instant refuses without consuming the next position or changing history; a fresh sequential registration succeeds. Terminal transitions here are modeled and neither socket sends a request. |
| Protected Engine-to-Core publication | Original joined receipts → conditional sample/`HistoryInput` → actual Core append → closing guards → committed source | Prepared-append failures and late receipt-age, mapping, clock, policy, power or control refusals preserve the relevant prior state. Healthy reissue advances the same source chart. Eight actual Core-consumer tests passed; mapping/authority are controlled fixture objects, not the production Broker supplier. |

The [previous report](/workspace/engine-analysis/9066f0f6/report.md) stays frozen. Its capture-array field-resolution gap remains open. Resolving the different, explicitly typed fields in this pass does not repair or discharge that earlier obligation.

## Behavioral evidence

The existing guarded runner was copied byte-for-byte into this continuation. A current advisory snapshot and all **883 product inputs**, **29,772 vendor files** and admitted tool identities were checked before use. The standard `engine-ke-association` dependency row then passed its target/feature checks; the default receipt was not substituted for KE admission. No dependency acquisition, installation or policy relaxation was required.

| Execution | Discovered | Selected and passed | Filtered | Original evidence |
| --- | ---: | ---: | ---: | --- |
| Default Engine | 356 | 10 | 346 | [Selection](/workspace/engine-analysis/9066f0f6/continuation-01/validation/default-selection-10.json), [summary](/workspace/engine-analysis/9066f0f6/continuation-01/validation/default-run-01/summary.json), [JUnit](/workspace/engine-analysis/9066f0f6/continuation-01/validation/default-run-01/execution/junit.xml) |
| KE-prototype Engine | 893 | 8 | 885 | [Selection](/workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-selection.json), [summary](/workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-run-01/summary.json), [JUnit](/workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-run-01/execution/junit.xml) |

Both selections have zero failures/errors and zero selected skips or ignored cases. Boundary, discovery and execution exits are zero. Raw output/results and original XML were retained before postchecks or temporary cleanup. Separate parsers reconciled exact discovery/JUnit identities, original execution results, source/runner/selection/helper hashes and profile-specific dependency bindings: [default reconciliation](/workspace/engine-analysis/9066f0f6/continuation-01/validation/default-run-01-independent-reconciliation.json), [KE reconciliation](/workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-run-01-independent-reconciliation.json).

These eighteen are additional to the current fourteen-case selection. Three persistent-source cases also appear in historical `c4babfb0` evidence; they receive fresh execution credit here, not a claim of never having been tested. There is no overlap with the historical `595ac2ef` fifty-case selection. One default case, `managed_serial_retry_transfers_latest_control_across_two_releases`, also appears in historical `7a6a69cf` evidence. The [raw historical overlap record](/workspace/engine-analysis/9066f0f6/continuation-01/validation/historical-overlap-all18.json) keeps these distinctions. Iterations inside a test are not extra identities, and discovery totals are not added together as coverage.

### Distinctions the assertions actually make

- **Chronology versus history:** the managed control test rejects a pre-send/reversed bracket and later accepts a valid control on the same outstanding request. The header counterpart retains the observation but makes numerical capture unavailable. Those are different intended dispositions.
- **Budget versus timer:** the selected 63/64 case observes actual driver cutoff/fallback timing. A separate lower-level unknown-control fixture manually calls `expire`; that fixture alone would not establish the driver's wait. The executed boundary case uses wrong-mode packets, not a claim to cover every control-code family or aggregate service load.
- **Contention:** modeled clock samples and real locks/datagrams distinguish the latest processing floor from the original one. The address-round counterpart uses actual free/released/held-past-cutoff schedules and checks policy intervals, read counts and absence of alternative-peer traffic.
- **Re-enable:** already enabled selected records intentionally advance their epochs too. The 96-target case expects this, while preserving numerical restrictions. This is not an allowance-reset defect.
- **Core drafts versus committed sources:** three guarded-Core cases begin with a private two-row warmup. Refusal retaining those rows is prepared-draft atomicity. The persistent-source cases separately begin with a committed live source and compare its full snapshot after later refusal. These observations are not interchangeable.

## Numerical provenance and lifecycle at the Core consumer

`prepare_sample` retains exact nominal phase, peer distance for weighting, and separate root-delay/dispersion terms. `HistoryInput::new` forwards the phase numerator to `ExactObservationRow`, constructs the reference from the original send/receive captures on the retained chart, and passes half root delay plus dispersion/skew to projection terms. It does not replace these distinct quantities with one distance.

The persistent test's `assert_commit` independently checks the signed phase using raw wall nanoseconds and literal peer coordinates:

`phase = 1_000_000_000 * peer_sum - 2^32 * wall_sum`.

It also checks that twice the whole reference plus its half bit equals the original send/read nanosecond sum on the retained chart. The chart origin is reconstructed from the closing coordinate and bounded by the source-construction observation bracket; this is not an external absolute-clock reference. Peer-distance/root-term forwarding comparisons partly use the producer's output, so they do not independently establish every floating-point operation.

Closing tests distinguish inclusive receive/acceptance-age limits from exclusive job/mapping ends. One-nanosecond neighbors refuse without overwriting prior state. Reissue and restored healthy authority advance the same chart; stale/foreign mapping and late Stop, Resume or source restriction do not. The lost-clock case poisons a Rust clock-owner lock after preparation under the unwind profile; it is not an induced OS clock fault. An occupied Core destination retains its first publication's identities, terms, phase and timing.

This closes part of the previous pass's **portable behavioral** frontier. It supplies no production eligibility, operator independence, original Broker mapping withdrawal, Windows QPC/FILETIME accuracy, actual CNG/TLS provider qualification or live clock-effect evidence.

## CodeQL questions and controls

The original source-only projection was verified and cloned before use, so its archived source and the first pass's original database/logs remain untouched. Source, caller, manifest, cfg and tool identities match: CLI **2.27.3**, Rust library **0.2.24**, Rust **1.101.0** sysroot, linked Engine/ntp-wire/time-domain/time-core roots. The requested graph has Linux and both Engine optional features with no test cfg. Copied test syntax and the previously recorded 34 macro-warning sites remain an extraction limit; this is not a Cargo production build. [Reuse record](/workspace/engine-analysis/9066f0f6/continuation-01/preflight/projection-reuse.json).

Each dependent query was blocked until its complete source-derived inventory matched the expected schema and identities, with current source/database/query/tool/expectation binding and clear process custody. Actual `DataFlow::Node` membership was required up front for the managed-time sources, argument and sink. No additional flow steps, barriers, summaries, primitive models or artificial field propagation were added.

### Guarded time versus the earlier processing input

The independently authored two-row inventory identifies the actual `observation.read()` result at `source_policy.rs:4706`, the competing `processing` input at `4674`, the `Ok(true)` publication call at `4754`, and `finish_valid_reply` parameter 2 at `lib.rs:2193`, including canonical static/runtime targets.

The global value query returns exactly **fresh → commit** and no **processing → commit** pair. The processing-only broken selector returns zero and fails the unchanged healthy one-pair oracle. This is a value-preservation distinction: the earlier processing input still affects the guard decision. It is not an absence of control influence, proof of clock accuracy or proof that every return commits.

The helper separately computes receive-to-commit age. Only its ordinary Header arm stores those time facts; the stratum-zero Control arm publishes a control code without time facts. Managed `Ok(true)` is the selected call; unmanaged fallback and early refusals keep their own contracts.

[Original expectations](/workspace/engine-analysis/9066f0f6/continuation-01/queries/managed-commit-time-expectations.json) and [tuple/control comparison](/workspace/engine-analysis/9066f0f6/continuation-01/managed-time-comparison.json) retain exact results. [Location-rich decode](/workspace/engine-analysis/9066f0f6/continuation-01/path-render/managed-time/decode.locations.json) and [SARIF](/workspace/engine-analysis/9066f0f6/continuation-01/path-render/managed-time/paths.sarif) show one three-step path: read at4706:15 → actual argument4754:57 → helper parameter2193:69. The BQRS has one observation, two edge records, three node records and zero subpaths. One path is displayed under a two-path-per-observation bound; these counts are not runtime or exhaustive-path coverage.

### Whole receive-bracket conditional

The second inventory matches **twenty exact AST roles**: owners, resolved `SoftwareClock.mono`/`mono_after`, `Correlation.sent_at`, rejected counter, admission closure, OR/comparisons, then-block increment and `return Ok(false)`, plus the following canonical `PolicyState::control` call in the same lexical block.

The healthy shape query matches the source's `read.mono < stamp.sent_at || read.mono > read.mono_after` refusal. It establishes exact resolved source structure and lexical ordering. It is not a taint path, CFG-dominance result, branch-truth proof or universal authorization barrier. The real-consumer tests above provide the separate reachable refusal/accepted-neighbor observations. The broken first-operand selector requires `mono_after` where the actual first operand is `mono`; it returns zero and fails the unchanged healthy one-row oracle. [Full comparison](/workspace/engine-analysis/9066f0f6/continuation-01/control-guard-comparison.json) preserves both outcomes. No field identity, condition or expected result was weakened to obtain a match.

### Preserved query failures

The first managed-time inventory failed compilation because an output alias collided with the `Function owner` variable and its order-by referred to the pre-alias name. Separate V2 files rename that internal variable and order by the selected alias without changing roles or expectations. The first guard inventory failed because `result` was used as a reserved QL variable; its separate V2 renames only the local binding while retaining the genuine QL return binding and `core::result` identity. Both exited 2, retained original logs/source bytes, confirmed retirement, and started no dependent job.

The initial eight-query allocation was increased to a hard limit of **nine**, before exhaustion, for one additional compile-correction attempt. Original spent attempts remain counted, the same two questions and all healthy/broken expectations remain unchanged, and the 25-minute aggregate analyzer bound remains in force. No native/held analysis or acceptance gate was relaxed.

## Remaining frontier

- The earlier array-pattern capture-field provenance gap is unchanged. This pass neither patches the pinned library nor invents propagation to erase it.
- Protected receiving now has these eight controlled Linux observations, but its optional/test-only static Engine-to-Core path and original Broker/native mapping supplier remain incomplete. Source-level mapping fixtures do not establish native withdrawal or installed authority.
- Roughtime's missing admitted analysis installation and Windows/native prerequisites were not retried unchanged. Their prior holds remain with their owners.
- Joined resolver refresh was source-reviewed: adoption follows original Exhausted, an original Reply discards the answer, and same-set reorder preserves membership/order. Its proposed three runtime discriminators were not selected in this bounded pass. [Source review](/workspace/engine-analysis/9066f0f6/continuation-01/lifecycle/source-review.md).
- The earlier same-condition NoProfile/CaptureOrder next-operation gap and committed-before-activation unequal-deadline gap remain open; none of these eighteen tests silently closes them.

No full coverage/mutation, fuzz, native Windows, installed package, release or whole-standard conformance is claimed. Applicable gates and execution holds retain their existing owners.

## Completion evidence

The finite budget is closed after **9 query attempts**: seven successful executions and the two preserved compilation refusals. Query commands used **9.1 minutes** within the unchanged25-minute analyzer bound. One standard KE dependency row and two focused behavioral selections completed. No new extraction, additional model expansion, native experiment or product repair was started.

Every completed command has confirmed retirement; no analyzer or Cargo work remains active. The coordinator rechecked all3,387 files in the first pass's manifest after this continuation; the original evidence bytes are unchanged. The independent review records this as a coordinator-owned closing check, now completed in completion.json. This continuation has its own [checksums](/workspace/engine-analysis/9066f0f6/continuation-01/SHA256SUMS), original sources, command/exits, complete tables, raw discovery/results/JUnit and [independent final review](/workspace/engine-analysis/9066f0f6/continuation-01/validation/independent-review.md). The product checkout remains clean at the same candidate. Replay requires matching source/tool/profile identities, qualified dependency receipts and fresh output labels; a later execution cannot replace a first failure or silently renew historical qualification.


[Completion record](/workspace/engine-analysis/9066f0f6/continuation-01/completion.json) retains exact counts, budget amendment, clean candidate and command-custody status.
