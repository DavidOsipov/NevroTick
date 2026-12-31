# Portable CodeQL Rust audit queries

Start with [the cloud handoff](../../tasks/codeql-cloud-handoff.md). These are
bounded propagation questions, not a complete vulnerability query suite or a
security certificate. The original product candidate is signed commit `bd1f7c4`.

The `.ql`/`.qll` files and `queries/expected.json` preserve the exact authored and
independently reviewed bytes used during local preparation. `files.sha256` binds
the portable bundle. `evidence-summary.json` distinguishes completed inventory and
selector results from failed/not-run flow stages. No CodeQL library, binary,
database, vendor cache or private installation record is included.

The pack requires `codeql/rust-all` 0.2.24 and the retained exact lock closure.
Match CLI 2.27.3 and the handoff's source/model/configuration identity; a different
version requires compatibility and control evidence. Frozen expectations describe
`bd1f7c4` product inputs. Verify relevant byte/configuration equality before reuse
on a tooling-only successor; independently update facts when product inputs change.

The later [15 November cloud scan](../../tasks/codeql-cloud-handoff.md#cloud-refresh-and-completed-scan--15-november-2026)
completed four configurations and scoped global-flow queries on `bb90f0c` with
CLI 2.27.4 / Rust library 0.2.25. It does not rebind this bundle's `bd1f7c4`
expectations, local pins or historical incomplete results below. The current
`files.sha256` reflects this README update; query, lock and evidence bytes retain
their existing identities.

## Inside an already qualified isolated cloud runner

The following is a command shape, not permission to bypass repository admission
or run build scripts against an unreviewed dependency graph. Use the environment's
qualified equivalents and privately owned new output directories. Do not paste
WSL installation paths into a cloud environment.

```sh
# Set these to the admitted query pack, database and new output locations.
NV_AUDIT=/absolute/checkout/tools/codeql-audit
NV_DB=/absolute/owned/database
NV_OUT=/absolute/new/private/output

# After exact library/dependency admission and database extraction:
codeql query run "$NV_AUDIT/queries/Selectors.ql" \
  --database="$NV_DB" --output="$NV_OUT/selectors.bqrs"
codeql bqrs info "$NV_OUT/selectors.bqrs"
codeql bqrs decode "$NV_OUT/selectors.bqrs" --format=json \
  --output="$NV_OUT/selectors.json"
```

Apply reviewed finite RAM/thread/time/disk controls through the qualified runner.
Run `LocalFlow.ql`, `GlobalFlow.ql`, optional `GlobalPaths.ql` and the broken
variants only after endpoint membership matches. Decode complete results to files
or bounded pages and reconcile them with BQRS row counts. Compare rows as exact
sets against `queries/expected.json`; preserve expected absences and require the
broken outputs to fail the healthy comparison. Never accept an empty healthy
result as a new baseline.

The existing local MCP supports evaluator logging level 1 and
`tuple-counting:false` to reduce unnecessary logging. Its allowlist and sandbox
remain authoritative. Large native decoder stdout exceeded an upstream buffer;
file output succeeded for all 16,699 inventory rows. The relevant flow results
from original local preparation remain incomplete—do not interpret that inventory
as a passed data-flow audit.

## Candidate-bound Engine investigation

The [64339813 snapshot](engine-64339813/README.md) preserves the later
Engine correctness investigation, its independent numerical expectations,
exact raw/decoded results, and explicitly labeled behavioral replay evidence.
Its own manifest and read-only verifier do not rebind the older bundle above
or promote the exploratory queries into CI gates.

For a new run of those 30 selections, use the [current replay guide](REPLAY.md).
Its driver keeps the command result and each fresh report before checking
the exit code or parsing XML. The command in the sealed README records the
historical procedure.

The [c4babfb0 compact receipt](engine-c4babfb0/README.md) records the later
43-test investigation and confirmed ENGINE-QL-01 pointer-classifier limitation.
It preserves selected raw artifacts and the complete owner-delivered export's
identity. Its observations remain bound to c4babfb0; no missing cadence positive
or inherited gate is promoted to a pass.

The [7a6a69cf compact receipt](engine-7a6a69cf/README.md) preserves 28 distinct
passing identities, cutoff-forwarding local/global controls and selected raw
results from two separate passes. It records the complete external export's
identity while keeping the original failures and limited projection scope
explicit. It introduces no active query, runner or recurring check.

The [9066f0f6 compact receipt](engine-9066f0f6/README.md) preserves 32 distinct
passing identities and the subsequent bounded cross-call/conditional results.
It retains the capture-field resolution gap, all query-attempt dispositions and
the complete external archive's identity. The recorded observations remain
historical; publication adds no active analysis or current-main qualification.
