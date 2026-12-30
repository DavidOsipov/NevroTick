# Engine correctness results at c4babfb0

This compact, non-executing receipt preserves selected results from two
investigation passes on **c4babfb02ca140ab36b892661747582ce87b7293**. It records
**ENGINE-QL-01**, a confirmed compatibility limitation in the pinned CodeQL
pointer classifier, and **43 distinct passing Engine test identities**. No
Engine defect was validated in the inspected slices.

The original investigation and its guidance were both at `c4babfb0`.
Publication review incorporated later main changes, including the updated
`aa6dfc63` QA guidance; [revision provenance](revision-provenance.json) records
that distinction. These historical observations do not qualify a later main
base, this preservation commit or subsequent product changes. The [audit handoff](../../../tasks/codeql-cloud-handoff.md#engine-correctness-results-at-c4babfb0)
retains the continuation and existing execution holds.

## ENGINE-QL-01: pointer classification

With CodeQL CLI **2.27.3**, `codeql/rust-all` **0.2.24** and the recorded Rust
**1.101.0** sysroot, the executed control returned:

| Actual extracted type | Pinned classifier path | Observation |
| --- | --- | --- |
| `alloc::rcs::rc::Rc` | `alloc::rc::Rc` | Unrecognized |
| `alloc::rcs::arc::Arc` | `alloc::sync::Arc` | Unrecognized |
| `alloc::boxed::Box` | `alloc::boxed::Box` | Recognized healthy control |

The [raw result](results/PointerClassification/PointerClassification.bqrs),
[complete decode](results/PointerClassification/decode.json) and
[execution receipt](results/PointerClassification/receipt.json) preserve the
three-row result. [Literal query transcripts](query-transcripts.json) retain
all sixteen captured query versions and their exact source digests as data,
including the classifier query. No query is installed in a recurring check.
The [fixed expectation](records/continuation/expected-pointer-classification.json)
remains independent of the result.

The recorded `Stdlib.qll` classifiers require the older Rc/Arc canonical paths.
`Type.qll::validSelfType` and `complexSelfRoot` feed `TypeInference.qll` root
stripping and field lookup. The new paths therefore omit one concrete builtin
route needed to follow `self.claim.facts` into `UpdateFacts`.
[Primary-source hashes and reviewed ranges](records/continuation/classifier-primary-source-bindings.json)
and [tool/configuration identity](records/tools-and-projection.json) bind this
conclusion. The exact installed tool sources remain external prerequisites.

The [declaration diagnostic](results/RcShape/decode.json) resolves the facts
type to `alloc::rcs::rc::Rc`. The [field diagnostic](results/RcDiagnostics/decode.json)
resolves eleven field types, but selects no implicit-dereference chain for
that receipt-transfer body. This does not establish absence of the runtime
dereference or prove that one classifier change restores the entire graph.

## Preserved positive and incomplete results

| Question | Expected | Actual disposition |
| --- | --- | --- |
| Immediate quality dependencies | 12 pairs | Exact match; selected output-exclusion and wrong-target controls give 9/0 and fail the healthy oracle. |
| Cadence claim/outcome provenance | 5 pairs | Only claim to claim-reading and outcome to outcome found. Revision, due and cutoff positives remain missing. |
| Endpoint inventory | Original 33 rows | Executed 39; independent source review counts eighteen quality reads, including six final-field reads. The original count assertion remains failed. |
| Pointer classifier | Three type/control rows | Exact match, including recognized Box. |

The [five-pair cadence expectation](records/expected-cadence.json),
[unmet result](results/CadenceReceipt/decode.json) and
[failed comparison](records/cadence-query-receipts.json) are retained. No missing
positive was converted into an absence claim. The
[inventory reconciliation](records/continuation/inventory-source-reconciliation.json)
corrects source-node accounting without changing the twelve-pair quality oracle.
Selected [compilation-failure receipts](failures/) remain failed. Complete
original logs, runners and unexecuted controls remain in the external export.
No model, tool-pack edit or full-flow restoration pass was performed.

## Executed consumer checks

The [exact selection index](test-identities.json) binds four original JUnit
reports and case lists:

| Selection | Feature profile | Passed | Listed | Filtered |
| --- | --- | ---: | ---: | ---: |
| [Initial](tests/initial/junit.xml) | Default | 20 | 356 | 336 |
| [Receipt](tests/receipt/junit.xml) | Default | 1 | 356 | 355 |
| [Refresh](tests/refresh/junit.xml) | Default | 7 | 356 | 349 |
| [Protected](tests/protected/junit.xml) | `ke-association-prototype` | 15 | 893 | 878 |

These disjoint selections total **28 default-feature plus fifteen optional
identities**. All selected cases passed without selected skips; filtered
neighbors are not executed coverage. The index records the exact original
receipt and runner hashes, command argv, tool/vendor identity, source-input
fingerprint and paths inside the complete export. Each selected
[original-copy record](original-copies.json) binds unchanged source bytes to
its export member. Full 883-entry input maps remain in that export.

The reached cases distinguish strict/inclusive quality limits, original
measurement/age, source-triplet rollback, catalogue-prefix progress, withdrawal
before quorum shortage, cumulative confirmed movement, chart/handoff limits,
and actual resolver custody. In particular, rollback is atomic within the
failed source triplet; earlier accepted catalogue-source replacements persist.

For the in-flight A/B receipt case, the reply completed before B activated
and both policies used the same due/cutoff. The checks therefore distinguish
revision/claim/outcome and historical routing, but equal timing values do not
prove which policy supplied those fields. The separate activation-transfer
case uses different deadlines and observes detached/current receipt fields;
that is a different event history. Keep the three missing analyzer pairs open.

All four retained behavioral runs passed. Their saved XML establishes report
retention on those actual runs, not the original runners' behavior following
a failed exit or XML validation. Later export helpers supply no retroactive
failure-path qualification.

The [exact arithmetic observation](records/continuation/independent-movement-oracle.json)
distinguishes cumulative capture rounding at **−38,100 ns** from per-movement
rounding at **−38,200 ns**. The executed handoff case checks wall/phase and
combination observations but does not independently recompute the complete
regression fit.

The tests used Rust 1.101.0, nextest 0.9.150, controlled inputs and isolated
offline Linux execution. Optional cases exercise controlled cfg(test)
receiving/history/catalogue integration. They supply no native Windows,
physical timing, production mapping/clock authority or release qualification.
The projection requested Windows/test syntax and both Engine feature flags,
with no local Cargo dependency edges and incomplete macro/third-party bodies.
Its table results establish no exhaustive paths, numerical equality or current
authority.

## Complete export and verification

[Export identity](export.json) records the owner-delivered
`engine-evidence-c4babfb0-both-passes.zip` by size and SHA-256. The ZIP is an
external artifact, not a download endpoint in this repository. It preserves
352 original files from the current passes and the separately labeled
[64339813 supplement](../engine-64339813/README.md), along with the projection,
portable verifiers/reproduction helpers and extraction/query diagnostics.
The old supplement's models, SARIF and thirty identities do not become current
c4 results. Its known lost original JUnit/discovery/stdout remain documented;
its later replay reports are not reconstructed originals.

This directory is intentionally a compact subset. Complete raw discovery,
full command output, source maps and executable reproduction helpers remain
in the immutable ZIP. Its read-only verifier passed after fresh extraction;
all original copied evidence matched the source. The repository stores no
ZIP, dependency cache, full database or new executable verification mode.

From this directory, `sha256sum --quiet -c SHA256SUMS` checks the compact
receipt's exact contents. Reproducing queries or tests requires the exact
historical source/tool/feature/dependency inputs and the complete export's
portable instructions. A new execution must receive its own identity and
cannot replace the original failures. The next decisive analyzer step is a
separately qualified pointer-classifier correction/update with the healthy
Box/Rc/Arc controls, followed by a fresh five-pair cadence comparison. Existing
product, native, coverage/mutation, hosted and release gates remain open with
their owners.
