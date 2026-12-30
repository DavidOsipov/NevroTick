# Engine functional correctness evidence at 9066f0f6

This compact historical receipt preserves selected observations from two passes
on product and guidance revision
**9066f0f68a06b3d213f63395ec0c3af233e5513b**, dated 30 December 2026.
The three original selections passed **32 distinct Engine test identities**.
No new Engine defect was validated in the reviewed slices.

[Revision provenance](revision-provenance.json) separates those historical inputs
from publication. This receipt adds documentation and inert recorded data. It
adds no product change, active query, runner, flow model, scanner exception or CI
gate. The [owning handoff](../../../tasks/codeql-cloud-handoff.md#engine-functional-review-at-9066f0f6)
retains the next action and existing execution holds.

For behavioral interpretation, follow the [later owner corrections](../../../tasks/codeql-cloud-handoff.md#engine-functional-review-at-9066f0f6).
They supersede wording in the original reports about relative refusals, input
age, publication ownership and contention schedules. This receipt preserves
test outcomes and identities, static-query results and arithmetic records.

## Selected static observations

All results use CLI 2.27.3, Rust library 0.2.24 and the Rust 1.101.0 sysroot.
The source-only projection links Engine, ntp-wire, time-domain and time-core,
requests Linux and both Engine optional features, and requests no test cfg.
Its 163 archived Rust files are an input denominator, not semantic coverage.
Thirty-four distinct macro-warning sites across eleven Engine files, copied
background test syntax, external dependency bodies and native/generated seams
limit the graph. It is not a Cargo production build.

| Question | Complete selected observation | Limit |
| --- | --- | --- |
| [Retry forwarding](originals/results/retry-02-flow/decode.json) | Three global submitted/joined/failures argument-to-parameter pairs; all six crossed pairs absent. The broken selector retains two pairs and fails the unchanged healthy oracle. | One forwarding question; no native retirement or every-caller guarantee. |
| [Checked-object return](originals/results/whole-object-01-flow/decode.json) | One `CheckedLocal` return-to-caller path; the scalar-only selector has zero observations. | Whole-object transfer does not establish array positions, numerical arithmetic or every return. The actual-node check was retrospective; the original prerequisite was the separate five-role AST/site inventory. |
| [Managed commit time](originals/continuation-01/results/managed-time-02-flow/decode.json) | Exactly fresh-read → commit, with no earlier-processing → commit pair. The processing-only selector has zero. | Same-value flow only: processing still affects the guard decision, and the selected managed call does not qualify other arms. |
| [Receive-bracket condition](originals/continuation-01/results/control-guard-02-flow/decode.json) | One exact lexical refusal shape after a twenty-role AST inventory; the changed first-operand selector has zero. | Lexical structure/order, not taint propagation, CFG dominance or branch feasibility. Behavioral interpretation follows the later owner review. |

The **E906-QL-FIELD** observation remains open. The original capture inventory
has exactly 18 of 22 expected roles. Four caller coordinate/remainder accesses
after array-pattern destructuring lack inferred receiver types and resolved
fields, while three explicitly typed neighboring controls resolve correctly.
The [seven-row diagnostic](originals/results/measurement-fields-01/decode.json)
and [primary-source diagnosis](originals/numerical/measurement-field-diagnosis.md)
support this bounded projection limitation. Neither an absent product flow nor
a universal Rust/library defect follows. No dependent full-field query ran,
and no artificial propagation was added to erase the gap.

[Query/model transcripts](query-transcripts.json) preserve exact authored text
and digests as inert data, including failed selectors and corrected versions.
Raw BQRS, complete info/decodes, original native exits, logs and gate records
remain under `originals/results/` and `originals/continuation-01/results/`.
The five original comparisons keep authored healthy/broken expectations
separate from later frozen readback records.

## Consumer and arithmetic observations

[Exact selections and test identities](test-identities.json) bind the original
JUnit reports and retained discovery/execution records:

| Selection | Profile | Passed | Discovered | Filtered |
| --- | --- | ---: | ---: | ---: |
| [First pass](originals/validation/default-run-01/execution/junit.xml) | Default | 14 | 356 | 342 |
| [Continuation default](originals/continuation-01/validation/default-run-01/execution/junit.xml) | Default | 10 | 356 | 346 |
| [Continuation protected](originals/continuation-01/validation/ke-run-01/execution/junit.xml) | `engine-ke-association` | 8 | 893 | 885 |

All selected cases passed without selected skips, ignored cases, failures or
errors. The selections are disjoint from each other; filtered cases add no
execution credit, and histories inside one test are not extra executed test
identities. Within the eighteen-case continuation, three protected cases overlap
historical `c4babfb0` evidence, and one default contention case overlaps
`7a6a69cf`; their new executions do not make them never-before-tested cases.
`test-identities.json` separately records the overlap sets for all 32 cases.

The [independent arithmetic receipt](originals/numerical/first.stdout.json)
contains five asymmetric vectors, two epoch neighbors and a cancellation vector.
The latter is exactly −1/10737418240 seconds, with once-rounded binary64 bits
`0xbdd999999999999a`, distinct from subtracting separately rounded intervals.
These are arithmetic-oracle records, not additional Engine test identities or
branch-execution evidence.

Use the [later retrospective review](../../../tasks/codeql-cloud-handoff.md#engine-functional-review-at-9066f0f6)
on publication base `2c49051d` for behavioral interpretation. That review narrows
relative/refusal coverage, input versus returned age, Engine-publication versus
committed-Core ownership, and separate DENY/RATE schedules. The original reports
remain byte-identical historical records. This receipt preserves outcomes and
identities; JUnit and test names do not establish assertions, reached branches or
new functional qualification.

## First failures and path scope

The **21 query attempts** comprise nineteen successful native BQRS executions
and two retained continuation compiler failures. Native query success and
inventory-gate success are separate:

- The first retry inventory returned zero of three expected roles; its initial
  flat expectation schema also raised `KeyError inventory`. The dependent stayed
  unstarted. Diagnostic name locations justified the separate V2 selector.
- The measurement inventory returned 18/22 and withheld its dependent query.
  Its twenty-two-role expectation was preserved.
- The initial managed-time alias collision and reserved `result` local in the
  chronology model each exited 2. Separate V2 files correct naming without
  weakening the source roles or expectations.
- The first retry SARIF interpretation rejected `--database` with exit 2;
  corrected interpretation reused the same retained successful BQRS.

Three SARIF files retain five result observations and six displayed routes,
bounded to two routes per observation: [retry](originals/path-render/retry/paths.sarif),
[checked object](originals/path-render/measurement/paths.sarif) and
[managed time](originals/continuation-01/path-render/managed-time/paths.sarif).
The retry file has three direct production argument-to-parameter routes and
one longer failure-count route through background test syntax. That extra route
supplies no runtime or production-reachability credit. BQRS edge/node records
and displayed routes are not exhaustive execution-path counts.

The new Cloud custody/timeout controls belong to these passes. They do not
retroactively settle the unconfirmed historical `3574f3a7` command retirement.

## Complete external export and verification

[Export identity](export.json) binds the **56,548,889-byte**, **2,453-member** ZIP:

`6681741484faa8ea73cd262cf5c0359a6a0a8445da79b10792d25929b35996b0`

[Google Drive archive](https://drive.google.com/file/d/1FIMak4gUtpTi4zC_m_vP5eYBo9SeX6d4/view)
access follows the owner's Drive permissions. The full archive supplies all 59
authored QL/QLL copies, runners/oracles, full logs, source archives, the exact
883-input candidate snapshot, projection configuration, portable reproduction
instructions and offline verification support. Its ledger accounts for 6,656
original files: 1,024 retained and 5,632 omitted generated database/cache files.
The original evidence tree remained unchanged.

This compact receipt intentionally selects a smaller set. [Original-copy
mappings](original-copies.json) bind every selected raw copy to its exact full
archive member, digest and size; transcripts are separately labeled transformed
containers of exact original text. `SHA256SUMS` binds the compact receipt.
Original prose and logs retain historical paths; the full archive's path map
and catalog locate those references without rewriting the originals.
The transient host process inventory and full input maps remain only in the
complete archive. The ZIP, database datasets, tool binaries, source snapshot and
dependency caches are not committed here.

Export checks passed after fresh extraction, including original/candidate bytes,
raw test/query reconciliation, all displayed SARIF routes and corruption/omission
controls. The portable verifier uses frozen snapshots of reviewed observations;
it does not recompute every original authored expectation or readmit expired
dependency receipts. The corrected guide states this distinction explicitly.
Archive verification and arithmetic readback create no new application or
analyzer execution credit.

## Remaining work and invalidation

The original full capture-field trace remains partial. Before relying on an
admitted tooling correction, challenge the exact receiver/field identities and
rerun the unchanged twenty-two-role prerequisite on a newly bound graph.
Controlled Core observations do not close its optional/test-only static transfer
or production Broker mapping withdrawal. Roughtime execution still requires its
admitted analysis installation/toolchain and cargo-llvm-cov. Joined-resolver
runtime discriminators, same-condition NoProfile/CaptureOrder next-operation
execution, and unequal A/B deadlines in the committed-before-activation branch
remain open.

CHECK-19/24/25, current development §7 order and the existing supplier, native,
coverage/mutation, fuzz, hosted, installed-package and release prerequisites
retain their owners. Changed source, callers, cfg, tools, query/model, runner or
expectation bytes need current admission and new evidence; this historical
receipt grants no current-main or whole-Engine qualification.
