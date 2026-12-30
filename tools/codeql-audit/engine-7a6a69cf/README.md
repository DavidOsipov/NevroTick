# Engine cutoff and history evidence at 7a6a69cf

This compact, non-executing receipt preserves selected original results from
two investigation passes on **7a6a69cfcd6741d81cd9e87657c49f249c8586a3**.
It records **28 distinct passing Engine test identities**, local and global
cutoff-forwarding results, and independently rejected broken selectors.
No product defect was validated in the examined slices.

Both the tested product and the guidance used for those runs were `7a6a69cf`.
[Revision provenance](revision-provenance.json) distinguishes that source from
the later publication base and guidance. Preservation supplies no renewed
qualification for current main. The [owning audit handoff](../../../tasks/codeql-cloud-handoff.md#engine-cutoff-and-history-evidence-at-7a6a69cf)
retains scope, continuation and existing execution holds.

## Cutoff-forwarding observations

All six query variants concern **one** question: whether independent request
and whole-round cutoff values retain their roles through setup forwarding.
They are not six independently reviewed Engine guarantees.

| Query | Complete selected rows | Disposition |
| --- | ---: | --- |
| [Endpoints](results/CutoffEndpoints/decode.json) | 8 | Exact original source/sink roles and locations. |
| [Local pairs](results/CutoffPairs/decode.json) | 4 | Request→request and round→round at forwarding and guard sites; crossed pairs absent within selection. |
| [Broken local selector](results/BrokenCutoffPairs/decode.json) | 2 | Omits both request pairs and fails the unchanged four-pair oracle. |
| [Global pairs](results/GlobalCutoffPairs/decode.json) | 2 | Request 986→1031; round 987→1028. |
| [Broken global selector](results/BrokenGlobalCutoffPairs/decode.json) | 1 | Omits request→request and fails the unchanged two-pair oracle. |
| [Global paths](results/GlobalCutoffPaths/locations.json) | 2 | Eight nodes, six edges, no subpaths. |

The [SARIF](results/GlobalCutoffPaths/paths.sarif), bounded to two displayed
paths per result, retains these actual `address_round.rs` routes:

- Request parameter **986** → call argument **994** → callee parameter
  **1020** → request guard **1031**.
- Round parameter **987** → call argument **995** → callee parameter
  **1021** → round guard **1028**.

Raw BQRS, metadata and complete decodes are preserved for each query.
[Literal query/model transcripts](query-transcripts.json) retain original
source and digests as inert data. No active query, runner, flow model, barrier
or recurring CI rule is introduced. Expectations and actual healthy/broken
oracle exits remain separate under [records](records/).

These are expected propagation observations, not defect alerts. They establish
neither numerical sign/rounding nor every caller, temporal authority or complete
branch feasibility. The wrapper result does not qualify direct callers of the
underlying setup function. Source review traced candidate construction and
immutable retries separately; failed Tokio expansion at `address_round.rs:1129`
leaves that contention branch outside the analyzer result.

## Executed consumer observations

The [selection index](test-identities.json) binds three disjoint original
case lists and raw JUnit reports:

| Selection | Feature profile | Passed | Discovered | Filtered |
| --- | --- | ---: | ---: | ---: |
| [Initial](tests/initial/junit.xml) | Default | 15 | 356 | 341 |
| [Supplemental](tests/supplemental/junit.xml) | Default | 3 | 356 | 353 |
| [Protected](tests/protected/junit.xml) | `ke-association-prototype` | 10 | 893 | 883 |

All selected cases passed without selected skips or failure/error elements.
Filtered neighbors are not execution coverage. The initial checks observe
signed/pre-Unix nominal arithmetic, half-nanosecond references, exact RTT
conversion, strict/inclusive quality thresholds, session retirement, original
cutoffs and Stop before versus after commit. The supplemental controls reach
the actual default-setup request/global deadline distinction, an expired
owner's no-start outcome and managed serial contention across two releases.

The protected cases observe original history age and scored replacement,
last-live-contributor equality/expiry, delay-donor closing limits, missing-stamp
continuity, original component authentication brackets, selected success-return
revision checks and original-error preservation after replacement. Error
preservation alone does not show that a revision check ran on the failing arm.

The mixed-delay rollback control starts with **five** accepted donors (two
singletons and a triplet). An accepted `0.28125` prefix followed by a rejected
`0.3125` observation must not leak into committed state. A subsequent
`0.3125`-first proposal distinguishes full rollback from that leaked prefix.
This is atomicity within a source proposal, not rollback of earlier independent
catalogue-source progress.

These are controlled Linux Engine/Core observations using test-only positive
mapping suppliers and component transports. They supply no calibrated physical
mapping, ordinary Windows PKI, production source independence, Internet accuracy
or native Windows teardown credit. The original runners saved XML only after
a successful command; these passing XML files establish no failure-path XML
retention guarantee for those runners.

## Export identity, failures and remaining evidence

[Export identity](export.json) records the owner-delivered **23,130,426-byte**
ZIP, SHA-256
`58d3eb3ac19326dc8080fb6b92a4eba3a9b1e605a50ddbcdb98100173c416df7`.
The complete external archive contains 1,175 files, preserving all 125 original
evidence files unchanged, source arithmetic assertions, runners, full logs,
projection configuration, manifests and portable reproduction instructions.
The ZIP is not a repository download endpoint. [Original-copy mappings](original-copies.json)
bind this selected subset to exact members of that archive. `SHA256SUMS` binds
this compact receipt.

The first behavior attempt failed discovery because two Roughtime cases were
not in the default graph. The first endpoint invocation retained display text
only; the included endpoint BQRS belongs to its explicitly labelled later replay.
The first SARIF interpretation omitted its required source-archive argument;
corrected interpretation reused the same successful BQRS. Original failures
and corrections remain in the complete external export; no missing original
output was reconstructed. Temporary test images were removed; supplemental
and protected image digests are retained, while the first run has no image
digest. Verification of existing artifacts or export helpers adds no product
test identities.

The source projection uses CLI **2.27.3**, Rust library **0.2.24** and Rust
**1.101.0** sysroot, with Windows/test syntax and both Engine feature flags,
but empty dependency edges for every root. It retains 85 diagnostics across
16 files, including 30 across nine Engine files. Third-party bodies, unsupported
macros, generated code, complete schedules and cross-process/native effects
remain gaps. The separately recorded [ENGINE-QL-01 pointer limitation](../engine-c4babfb0/README.md#engine-ql-01-pointer-classification)
is not repaired or discharged by these direct forwarding paths.

Production mapping/error composition remains an existing W11-W01 supplier
obligation, not a newly validated defect or backlog item. Roughtime lifecycle
review remained source-only because its configured profiles admitted dependency
evidence only. In particular, combined seeded retry debt, partial TCP write,
cancellation, peer EOF/no tail and the subsequent retry floor were not executed
as one integrated case. Original supplier/withdrawal, native, coverage/mutation,
formal, hosted, package and release prerequisites remain with their owners.
