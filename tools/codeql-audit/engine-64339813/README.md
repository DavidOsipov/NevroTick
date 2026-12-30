# Engine correctness evidence at `64339813`

This snapshot preserves a bounded exploratory investigation of commit
`64339813387ae7d52816ba06100612142d1b786e`, using
[qa-data-flow-analysis](../../../.agents/skills/testing/qa-data-flow-analysis/SKILL.md).
No credible functional defect was validated in the reviewed slices. It extends
the evidence recorded in the [existing audit ledger](../../../tasks/codeql-cloud-handoff.md);
it does not promote a query into CI or change product behavior.

The review followed numerical provenance, conditional publication, session
reuse, source-policy changes, cadence, and worker retirement through actual
callers. Eighteen selected numerical/lifecycle tests passed initially; twelve
different policy/cadence tests passed in the continuation: **thirty distinct
tests**. A later export replay passed those same thirty identities again. That
is thirty unique tests, not sixty.

## Scope and retained evidence

Behavioral execution used Rust **1.101.0**, default Engine features, and isolated
offline Cargo/nextest on Linux. The CodeQL projection used CLI **2.27.3** and
`codeql/rust-all` **0.2.24**, with Engine, ntp-wire, and time-domain library roots
and two explicit local dependency edges. Its Linux x86-64 configuration excludes
`test` and optional feature cfg. Third-party bodies and macro expansion are
omitted. Optional KE/Roughtime paths received source review, not behavioral
execution. Native Windows behavior, physical accuracy, broader Core composition,
unreviewed schedules, and whole-system qualification remain open.

| Path | Evidence |
| --- | --- |
| [originals/analysis/](originals/analysis/) | Exact authored queries/models, pack lock, independent oracles, original runners, four historical logs, all seventeen BQRS files with metadata/full decodes, SARIF, and comparison receipts. |
| [projection identity](originals/projection/verified.json) and [configuration](originals/projection/source/rust-project.json) | Historical source/database/configuration binding; extraction metadata is retained alongside them. |
| [source input map](identity/source-inputs.json) and [projection hashes](identity/projection-files.sha256) | Recorded identities for 883 admitted product inputs and the extracted product projection. Product source bytes, databases, tool installations, and caches are not duplicated here. |
| [exact test identities](derived/exact-test-identities.json) | Original selections, receipt paths, original JUnit hashes, and missing-original flags. |
| [export replay](derived/export-replay/) | Genuine new execution: three raw JUnit reports, discovery/output, receipt, and the exact executed runner. |
| [SHA256SUMS](SHA256SUMS) | Relative checksums for the retained snapshot. |

**Original JUnit XML, full discovery inventories, and full test stdout were not
retained.** The original runners deleted their temporary directories after
checking those artifacts. Their unchanged logs retain selected identities,
counts, stage exits, input/tool/vendor identities, and original JUnit hashes.
The files under `derived/export-replay/` are separately labeled new execution;
they do not reconstruct or replace missing originals. The earlier setup smoke
receipt is retained too, without adding its repeated tests to the unique count.

The retained failures include an unmet positive expectation in the original
global query, the first model-compilation error, and a path-reader JSON-shape
error. The errors and corrected artifacts remain distinguishable.

The immutable JSON source maps also contain five public file digests that the
generic secret rule initially flagged at three retained paths. Their complete
Git preimages were recomputed at the candidate. The repository secret policy
disposes only those exact field/hash assignments at those exact paths; its
scanner controls still reject same-line/adjacent tokens, changed source fields,
unknown digests and unrelated paths. No receipt bytes were rewritten to hide a
scanner finding.

## What the CodeQL controls establish

The unmodeled global query returned zero rows despite two independently
specified magnitude dependencies. Endpoint and partial-flow diagnostics reached
both `abs_diff` inputs but did not reach their results. That empty result was
retained as an analysis gap, not an absence-of-dependency finding.

A subsequent source-justified taint summary covers only the two exact
`<core::u128>::abs_diff` calls in this candidate's `reference_difference`.
The [fixed oracle](originals/analysis/expect/modeled-reference-controls.json)
requires **6 / 3 / 3 / 0 / 3** rows for both-input, receiver-only,
argument-only, wrong-target, and broken-source variants. Exact tuples matched;
each broken variant also failed the healthy six-row expectation. The active
model produced no denominator dependency. Wrong-target is a selector sensitivity
control, not an executed same-name collision fixture.

The path query yielded two modeled influence observations, one per original
reference parameter, with two displayed routes each: **four bounded routes**.
The full graph has thirty edges, twenty-seven nodes, two subpaths, and two result
rows. Explicit model edges remain identified. These paths establish existential
derived influence under that summary, not arithmetic equality, sign, scale,
rounding, equality-arm behavior, current authority, or exhaustive paths. The
summary and frozen line selectors are not a general library model or defect
detector.

## Inspect without Cargo or CodeQL

From this directory, use Python 3.11 or later:

```sh
python3 -I -B portable/verify-evidence.py
python3 -I -B originals/analysis/reference-oracle.py
python3 -I -B originals/analysis/reference-oracle.py 12 15 8 10
```

The verifier is read-only. It checks file integrity, recorded input-map
agreement, decoded table counts and exact control tuples, bounded SARIF paths,
test identities, and the new replay JUnit reports. It does not reexecute an
analyzer or test, or rehash the omitted 883 product files. Original absolute
paths inside historical scripts, manifests, and results are provenance; the
portable helpers resolve the preserved snapshot without editing those files.

## Reproduce in new owned output directories

Use a checkout containing the exact historical Git commit, an admitted CodeQL
2.27.3 installation with the supplied pack-lock closure, and Rust 1.101.0 with
matching `rust-src`. Preserve tool identity and bounded command logs. The
projection helper extracts the bound Git source and verifies its hashes; it
does not use current checkout files as a substitute for the historical source.

```sh
python3 -I -B portable/prepare-projection.py \
  --repo /absolute/path/to/checkout \
  --sysroot /absolute/path/to/1.101.0-x86_64-unknown-linux-gnu \
  --output /absolute/path/to/new-codeql-reproduction
```

From the new reproduction directory, with the locked query dependencies already
admitted and available:

```sh
codeql database create database --language=rust --build-mode=none \
  --source-root="$PWD/source" --threads=2 --ram=5000
codeql query run --database=database --threads=2 --ram=10000 --warnings=error \
  --output=ModeledReferenceBoth.bqrs queries/ModeledReferenceBoth.ql
codeql bqrs info --format=json ModeledReferenceBoth.bqrs > ModeledReferenceBoth.info.json
codeql bqrs decode --format=json ModeledReferenceBoth.bqrs > ModeledReferenceBoth.decode.json
```

Run the other four model variants against their exact oracle tuples, retaining
the broken-versus-healthy comparisons. Reconcile every decoded result set with
BQRS metadata. For `ModeledReferencePaths.ql`, interpret as a path problem using
its metadata, `--max-paths=2`, and `--no-group-results`; retain BQRS, full graph
decodes, SARIF, and the display limit separately. The original bounds were 600
seconds for extraction and 1,200 seconds per query, with two analyzer threads.
A relocated extraction is new evidence with a new path/configuration identity.

For a new behavioral replay, use an exact admitted product checkout, matching
Rust/nextest tools and vendor tree, and the original Linux isolation
prerequisites. The helper checks the recorded product input map before running
the three selections and retains raw output:

```sh
python3 -I -B portable/replay-behavior.py \
  --repo /absolute/path/to/exact-checkout \
  --toolchain /absolute/path/to/1.101.0-x86_64-unknown-linux-gnu \
  --nextest /absolute/path/to/cargo-nextest \
  --vendor /absolute/path/to/admitted-vendor \
  --output /absolute/path/to/new-replay-evidence
```

Keep output outside this frozen snapshot. The new replay and any relocated
queries require their own admission and receipts. Committing this evidence
does not rebind it to later product changes or satisfy native, mutation,
coverage, full-suite, package, or release gates.
