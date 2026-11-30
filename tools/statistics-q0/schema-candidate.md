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

The private pure functions in `typed_fixture.py` accept inert tuples and return checked immutable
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
same admitted snapshot. The owned in-memory SQL extension below wires that
restricted consumer. A production adapter still needs complete page/output/work
accounting, exact schema and effective connection admission, and its full
persisted-context/reader lifecycle before this becomes a product reader.

Output is advisory, generation/schema/evaluator/coverage-labelled, with the exact
anchor and separate delta. Age is explicitly unknown. Unavailable is an explicit
summary state, never zero or renewed freshness. Refusals raise bounded code-only
ValueError before returning a request/projection. No function takes or changes
authentication, votes, E, restriction/correction budgets or clock state. Q-P04/05
integration and mandatory-state sentinels are therefore still required later;
the absence of such an interface is no evidence of live enforcement/recovery.

## Owned in-memory SQL family extension

`sql_fixture.py` adds a private collaborator for the same six-table RTT profile.
It creates only its own `:memory:` connection, on the original thread, and
accepts no caller connection, application path or SQL. Source/context and 1–17
bucket seeds are admitted before connecting; 17 is the synthetic neighboring
page, not a product setting. The DDL, pure helpers and original Q0 trio are
unchanged. Schema/connection authentication and production adoption remain open.

`write_family` admits the parent and full reason-count population before SQL,
derives every child key from the admitted parent, and commits the whole family
in one transaction. A late child failure rolls back the parent and earlier
children. Nested or reentrant operations and wrong-thread/closed owners refuse;
uncertain commit or failed rollback makes later operations unavailable, while
close remains owned. No retry or acknowledgement-recovery protocol is implied.

`read_page` uses one explicit transaction for at most 16 parents and each exact
four-field child key. Its eight-row sentinel refuses more than seven children;
shared admission checks reason codes, positive counts and full population.
It reconstructs both stored contexts and compares each complete meaning with
its constructor-admitted original, so changing both together under the same IDs
cannot pass on mutual compatibility alone. Only a fully checked page is returned,
with each complete metric key, advisory projection and ordered absence breakdown.
Empty output remains a bounded page, not a freshness or latest-health conclusion.

Seven focused development controls exercise populated/empty/unavailable values,
keys and context redefinition, corrupted child populations/no partial publication,
16+1 pagination and child bounds, late-child rollback, one-snapshot tracing, and
owner/nested/close behavior. Their current results and the discriminating replay
of the first reviewed context bug belong to the
[Q-S01 SQL-family checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s01-absence-family-sql-fixture-child--30-november-2026).
This is neither the frozen Q0 adapter trial nor complete schema, general moments,
production writer/frontier/quota, Windows protection, durability or release evidence.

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

## Q-S03 bounded general RTT source profile

The existing task's **30 November frozen Q-S03 profile** separately selects
schema `(1,1)`, representation `2`, evaluator `1` and the fixed literal
`schema_general.sql`. `_Fixture` defaults to the unchanged legacy `(1,0)` /
representation `1` / evaluator `1` profile and `schema.sql`. Selection passes
through an exact private checked value before connection creation; unknown and
cross-profile combinations refuse. No migration, implicit upgrade, caller path,
SQL or DDL hook is added. The two layouts have the same columns and different
literal revision/available-value constraints.

`general_fixture._fact` checks immutable original synthetic identity, full
transport context and exactly one RTT/absence state. `_population` inspects at
most **200 facts**, rejects repeated original identities within that supplied
population and incompatible source/history/context/frame values, and admits at
most **184** nonnegative exact signed-64-bit RTT values spanning at most
**1,649 ns**. It constructs counts and absence children, then enters the actual
`_metric_request` rule. This is not cross-handoff deduplication or persistent
bucket/cohort lineage ownership; those remain Q-S04. No summary merge, subtraction
or re-anchor entry is exposed.

The exact minimum is the anchor. `general_moments._moments` subtracts integers
before conversion and computes integer S=Σxi, Q=Σxi². Mean delta S/n and M2
Q−S²/n use exact rational intermediates and one final nearest-even binary64
conversion per output field. Equal/singleton populations produce +0.0.
Uniform codec error bounds are **2^-43 ns** and **2^-27 ns²**, respectively;
these are numerical conversion bounds, not physical accuracy or uncertainty.
`_admit` first rejects invalid endpoint/count/span/REAL/negative-zero fields,
recovers S/Q by exact rational integer rounding and requires canonical codec
re-encoding plus exactly the task's necessary range, parity and extrema
conditions. This does not prove complete integer-population feasibility or
observation truth. There is no arbitrary epsilon.

Actual writes use `_Fixture.write_family`; actual reads re-enter `_read_row`
and `_project` inside the same SQL snapshot as their absence children. Both
transactions compare bounded metadata/source/context/bucket rows with immutable
constructor-admitted seeds before mutation or publication, even on an empty
page. Changed or missing seeds refuse; the existing thread, transaction,
rollback/uncertain-commit poisoning and lifetime guards remain.

General advisory output exposes exact population/valid counts, min/max/anchor,
mean delta/M2, schema/representation/evaluator/state and named exact codec bounds.
No numeric value or error bound is invented for empty/unavailable states.
Known unavailable counts and all seven absence reasons retain their meanings.
Age stays unknown; truth, original identity proof, authentication, eligibility
and clock authority stay unavailable.

`test_general_fixture.py` prepares controls for every count 0..184, equal and
maximum populations, all original Q0 per-source populations, exact i64 endpoints,
literal cancellation and codec tie parities, REAL bit roundtrip, absences,
typed/direct-constructor refusal, raw write/transformed-read numeric neighbors,
profile/seed substitutions and late-child failure atomicity. Halfway ties are
direct codec controls: the supported small integer-population rationals cannot
reach a binary64 halfway tie. Original `fixture.py`, `oracle.py`, `test_fixture.py`
and legacy DDL remain byte-identical. These new controls are source-prepared;
AST parsing is not import, test or SQLite execution. Root owns runtime admission
and actual results; full Q-S03 and production/storage/native gates remain open.

**Host-fixture follow-up — 30 November 2026:** the preceding paragraph records
the source-only preparation stage. The [Q-S03 task checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s03-bounded-general-rtt-fixture-profile--30-november-2026)
now records independent source review, the retained incomplete setup attempt
and a separately admitted 28/28 Python/SQLite host run with independent raw
readback. Full Q-S03, production persistence and native qualification remain
open.

## Q-S04 atomic ingestion and retained replay

The original `schema_ingestion.sql` used host-only schema 1.2. Schema 1.3
added diagnostic events, schema 1.4 added elapsed coverage gaps, schema 1.5
added an optional exact skipped-sequence prefix to one ordinary terminal
batch, and schema 1.6 adds an exact loss-only commit. All versions use metric
representation 2 and evaluator 1. Each run creates a fresh in-memory database;
older fixture envelopes are rejected, with no file-backed migration claim.
`receipt_fixture.py` owns a same-thread in-memory database
for one synthetic history and producer. It accepts preassigned terminal
envelopes of up to 32 original facts in one attempt-start cohort. It checks
disjoint half-open windows before SQL changes and when admitting stored state.
Touching and out-of-time disjoint windows remain usable.

One transaction commits the family, original-content receipt, frontier and
history sequence. Exact retained replay returns the original affirmative
receipt after rereading the family. Changed content and pruned old intervals
refuse. A late pre-commit failure rolls back all changes. A reported COMMIT
error makes the owner unavailable for subsequent use. The fixture retains
at most three cohorts and its two most recent receipts.

The [Q-S04 task checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s04-atomic-terminal-ingestion-fixture--30-november-2026)
records the independent review, overlap regression and 39-case host result.
The [bounded producer handoff](../../tasks/server-catalogue-and-statistics.md#q-s04-bounded-producer-handoff--30-november-2026)
then added one prebound same-context successor. A single transaction replaces
the open frontier after reading the exact terminal receipt and family. The
global batch sequence and historical rows continue. The successor starts at
sequence 1 under its own producer ID. The existing DDL represents the sole
open row throughout. Persisted restart and durability, late-fact updates,
production admission and Windows storage are separate gates.

### Q-S04 exact skipped-sequence prefix and loss-only commit

Schema 1.5 introduced one explicit contiguous loss interval immediately before
the real facts in an otherwise ordinary terminal batch. Both sequence
endpoints must be present together. The loss count is exact, positive and equal
to its sequence length; the combined loss-plus-fact span is at most 32. An
elapsed-only gap remains possible with both endpoints unknown. The real facts
remain contiguous and keep their own original identities and attempt starts.

The batch receipt and producer frontier cover the complete span, while the
quality bucket and metric population cover only actual facts. The same
transaction writes the gap, family, receipt and frontier. Readback reconstructs
every committed interval from its optional gap and real cohort, including
commits whose receipts were pruned and the prior producer after handoff. An
absent or changed gap cannot silently turn lost input into provider attempts.
Exact replay compares the original complete meaning. Schema 1.6 also admits a
separate loss-only envelope with one exact sequence interval of 1–32 positions,
checked current producer/history and the fixed coverage context. It has no
provider facts, cohort or metric population. One transaction records its gap,
receipt, frontier and global commit sequence. The `coverage_gap.is_loss_only`
0/1 field survives receipt pruning and requires exactly one representation per
commit: an ordinary cohort (possibly with a prefix gap) or a marked loss-only
gap without a cohort. Stored-state admission rejects a missing ordinary cohort
or missing/changed loss-only gap even after its receipt is pruned. The retained
receipt and original-content digest distinguish replay from changed meaning;
an uncertain COMMIT blocks owner reuse. The fixture keeps its three-commit,
two-receipt and two-gap limits. A loss-only tip cannot authorize the existing
real-terminal producer handoff; a later real tip may do so.

Stream-wide or unknown-time loss, late assessment, file-backed restart and
production storage require separate owners. This in-memory revision neither
changes the fixed Q0 two-commit adapter trial nor qualifies durability.

## Q-S05 latest health in one current domain

`receipt_fixture.py` uses the same checked snapshot for comparison-domain
admission and family readback. It selects by original window start within
the supplied current producer, transport context, clock segment and width.
The family can have zero usable RTT. The result retains observation and
persistence revision as separate fields. No matching cohort yields no
projection. Point reads can still return original retired-producer history.
The [Q-S05 checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s05-latest-health-within-one-cohort-domain--30-november-2026)
records the selected query evidence and the pending late-assessment and
consumer work.

The [bounded comparison query](../../tasks/server-catalogue-and-statistics.md#q-s05-bounded-compatible-windows--30-november-2026)
reads complete cohorts within one exact current domain and a finite half-open
elapsed interval. It preserves gaps and original observations, returns rows
oldest first, and refuses the complete read when a selected row is invalid,
partial, a different width, or beyond the caller's row limit.

## Q-S05 recent diagnostic events

The [diagnostic-event checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s05-recent-diagnostic-events--30-november-2026)
introduced schema 1.3. The terminal receipt binds up to two typed events to
the same transaction as the cohort and producer frontier. Exact replay
preserves the first recorded events. The fixture retains up to six events
across its three commits, including after receipt pruning.

The recent-event cursor binds the owning history and query context. A page
contains up to three events in descending recording-commit order, then
producer and original event sequence. Each row retains the original monotonic
observation and an optional earlier evaluation revision. The fixture reports
unknown age. A separately published late assessment, production durability
and live consumers retain their own exits.

## Q-S05 recorded elapsed loss

The [recorded-gap checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s05-atomic-elapsed-coverage-gap-recording--30-november-2026)
adds one optional elapsed storage-loss fact to an ordinary terminal envelope.
Schema 1.4 admits two retained rows. Each row holds the original producer,
coverage context, elapsed bounds, count state and precision. Its accepting
transaction supplies the recording identity. The loss has unknown input
sequence bounds and leaves the terminal fact frontier and provider counts
unchanged. The fixture uses a fresh in-memory database and refuses schema
1.3 envelopes and metadata.

The receipt binds the gap to the original batch. The owner checks the stored
row in its transaction and reads it under its original domain for coverage
projection. An unrecorded interval remains unknown. Restart, loss-only
handoff, stream-wide gaps, retained-detail cleanup and native custody remain
open.
