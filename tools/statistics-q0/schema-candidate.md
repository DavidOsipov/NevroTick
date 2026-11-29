# Q-S01 partial RTT fixture candidate

Source-only preparation against NV-Q-SCHEMA-001 revision 0.3 at
`7212c69069a5b39038c1c6304c1398fda81e0e75`. This is **not the full proposed
schema**, an adopted storage ABI, production adapter or executed qualification.
`schema.sql`, `typed_fixture.py` and `test_schema_candidate.py` form one candidate.
The original `fixture.py`, `oracle.py`, `test_fixture.py` and their historical
six-slot/two-batch Q0 recipe remain unchanged. These new controls do not replace
or enlarge that pilot and do not attribute its old passes to this candidate.

The canonical plan has since advanced to **revision 0.4**. This historical
partial profile implements no latest-health selector, late-assessment handoff or
blocking SQLite worker. Its bucket-ID cursor supplies bounded fixture pagination,
not original-cohort chronology; `last_commit_seq` is mutation metadata. The
synthetic index containing that column must not become a latest-health recipe.
The current [Q-S05/Q-S09 refinements](../../tasks/server-catalogue-and-statistics.md#15-independent-statistics-review-closeout--30-november-2026)
still require comparable original-cohort ordering (including newer failures),
bounded late publication even without another round, and actual-completion
custody at the serialized blocking owner. None is discharged by this fixture.

## Ready subset and literal profile

Six reduced families retain generation, historical source identity/label,
coverage/transport meaning, a cohort, one RTT summary and reasoned absences.
All parent/child keys carry `history_id`; buckets do not pin retired producers.
The original plan has twelve families and more fields. Omitted source protocol/
provenance, contexts for other metrics, window/calendar mapping, coverage stage
counters, events/gaps, frontier/receipts and commit recovery remain unimplemented.
Reduced columns such as `metric_frame` are explicitly synthetic frame identity;
they do not freeze a production clock/compatibility registry.

| Registry | Literal fixture codes |
| --- | --- |
| Schema / representation / evaluator | `(1,0)` / `1` / `1` |
| Scope | `1 coverage`, `2 transport` |
| Metric | `1 RTT in integer nanoseconds` |
| Path / address family / peer presence | `0 unknown,1 direct,2 proxy` / `0 unknown,4 IPv4,6 IPv6` / `0 unknown,1 known` |
| Coverage | `1 complete`, `2 incomplete`, `3 unknown` |
| Value state | `0 no-valid-values`, `1 available`, `2 unavailable` |
| Absence | `1 not-applicable`, `2 not-produced`, `3 rejected-input`, `4 reference-continuity-unavailable`, `5 outside-summary-range`, `6 transformation-failure`, `7 intentionally-not-retained` |

The known-peer branch requires exact 4/16-byte address and port 1–65535;
unknown peer has no address/port and family zero. Scope, metric and state codes
outside this profile refuse. Unknown peer is not an independent source group.
Text is bounded in UTF-8 bytes, rejects C0/C1 controls and is not truncated or
normalized. Only synthetic identities already in canonical form are supported;
real source normalization remains its existing owner's prerequisite.

Counters and exact RTT fields use strict Python integers, excluding bool,
float and text, in signed-64-bit range. RTT is nonnegative; this profile does
not implement signed offset or century-scale calendar carriers. DDL INTEGER
constraints supplement the mandatory fixture constructors: SQLite STRICT's
lossless coercion does not establish the original input type.

For `available`, exactly one valid value has equal exact min/max/anchor and
floating delta/M2 exactly zero. Thus `9,007,199,254,740,993` and INT64_MAX never
pass through REAL. Empty and unavailable summaries have all five values NULL;
empty requires zero valid values. Unavailable requires more than one valid
value and projects the bounded reason `moments-profile-unqualified`; it cannot
stand for an unrelated storage/authority failure. Every known input is one valid value or one
positive absence category, with duplicate/unknown reasons refused. A larger
population can retain exact counts while reporting its moments unavailable.
The production ranges, centered multi-value updates, rounding, re-anchoring,
merges and numerical tolerances are still Q-S03/DATA-A02 work. This subset
chooses no product sampling window, retention, scoring or numeric default.

## Boundary and consumer contracts

The private fixture functions accept inert tuples and return checked immutable
tuples or frozen advisory projections. Every SQL request has literal text and
bound values. There is no connection factory, writer, transaction/retry loop,
file path, application import, raw-cycle table, new dependency or live capability.
Python underscore/frozen conventions are not Rust privacy or unforgeable
authority; request/project functions re-admit even directly constructed contexts.

`_source_request` checks generation and bounded source fields. `_context_request`
checks the actual source binding and exact normalized tuple, refusing duplicate
or redefined contexts in its bounded supplied registry. SQL nullable UNIQUE
alone cannot deduplicate unknown peers. The real adapter must supply a complete
admitted relevant registry/snapshot, not omit existing rows to bypass that rule.
`_bucket_request` checks coverage scope, ordered cohort/input bounds and explicit
schema version. These intervals describe the fixture; they establish no scheduler
cohort mapping or absence of overlapping credited populations.

`_metric` is shared by write requests and projections; it checks metric key,
expected bucket, generation, same source/path/profile/frame, conditional presence,
counts and exact numbers. Cross-row subject/scope/count rules supplement FKs.
The proposed query is keyset-based with a fixture maximum of 16 rows. It returns
actual stored coverage/metric contexts, schema markers, coverage and original
observation time. `_read_row` reconstructs and compares those contexts before
projection; caller-provided contexts cannot hide a substituted stored context.
The separate absence tuple must be read for that exact metric key within the
same admitted snapshot. A future adapter still needs complete page/output/work
accounting, absence-query wiring, row ordering/cursor validation, exact schema
and effective connection admission before this can be a usable reader.

Output is advisory, generation/schema/evaluator/coverage-labelled, with the exact
anchor and separate delta. Age is explicitly unknown. Unavailable is an explicit
summary state, never zero or renewed freshness. Refusals raise bounded code-only
ValueError before returning a request/projection. No function takes or changes
authentication, votes, E, restriction/correction budgets or clock state. Q-P04/05
integration and mandatory-state sentinels are therefore still required later;
the absence of such an interface is no evidence of live enforcement/recovery.

## Q-S09 terminal envelope

`_terminal_interval` validates a bounded, already serialized terminal handoff:
one supplied contiguous ingestion interval immediately after the supplied
frontier, distinct fact IDs, original attempt IDs and unchanged original times.
Multiple distinct facts may concern one attempt. Times may run backwards in
ingestion order. Batch identity concatenates positive admitted first/last
sequences as two big-endian u64 values, within signed-64-bit input range.
Previously seen or repeated fact IDs and noncontiguous intervals refuse.

This pure fixture does not assign real observations/sequences, register a
producer, deduplicate beyond supplied bounded history, stage overlapping rounds,
schedule work, create a queue or claim durable commit. The real serialized
producer/frontier and terminal callback must establish current incarnation,
distinct-fact ownership, no duplicate-as-new across the retained horizon and no
interleaved unfinished interval. Q-S04/Q-S09 completion and scheduler cadence
remain open; synthetic Q0 ticks/batches are not production rounds.

## Independent controls and execution boundary

The six proposed tests cover exact integer and invalid type/range neighbors;
zero/absence/empty/unavailable and population accounting; context/key/version
substitution and direct constructor bypass; original-time terminal intervals
beside gaps/replayed fact IDs; fixed bounded queries and delimiter-bearing data;
and actual in-memory STRICT/keys/FK/readback with structurally valid stored
context substitution. The latter deliberately mutates an owned fixture to test
the receiving boundary. It is not a production mutation interface.

**Bounded host development checks passed on 30 November 2026:** all six controls
executed once in the admitted namespace with Python 3.12.3 and SQLite 3.45.1.
The [owning task](../../tasks/server-catalogue-and-statistics.md#q-s01-partial-fixture-host-checkpoint--30-november-2026)
retains exact source/runtime identities, receipt, setup failures and observed limits.
The in-memory test is not the Q0 adapter trial and supplies no
complete-family quota, defensive/trusted-schema/extension admission, bounded
hostile schema processing, crash/ambiguous acknowledgement, migration, authenticated
storage, native token/DACL, durability, power-loss or resource measurement.
The exercised DDL and typed readback passed only this synthetic profile. The schema
markers alone are not schema identity or authentication. Required production
resource profiles and whole-family 10,000,000-byte enforcement remain open.

The source exit is independent review plus source freeze. Integration and all
execution/phase/native claims remain with the existing task/root checkpoint.
