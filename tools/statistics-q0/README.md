# Q0 no-raw fixture preparation

This is a **host-only synthetic input and independent oracle** for the first
SQLite Q0 preparation in `tasks/server-catalogue-and-statistics.md` §3 and
`docs/plans/server-catalogue-and-statistics-draft.md` §10.3. It performs no SQLite
I/O, network work, application admission, persistence, cleanup, native operation
or product publication. Its JSON is a test representation, not an adopted Q table
schema. Synthetic operator labels do not prove independent providers; synthetic
UTC is fixture time, not trusted client time.

Run the bounded standard-library checks from the repository root:

```sh
python3 -I -B -S tools/statistics-q0/test_fixture.py -v
```

`fixture.py` deterministically emits an independent six-slot ledger and exactly
two 1,600-slot batches covering source IDs 0–15 and ticks 0–199. It never writes
those payloads to disk. The six ledger slots are 0, 16, 48, 80, 96 and 248; it
has five delivered outcomes, two successes, three RTT values and two offset
values. Each batch has 1,600 scheduled slots, 1,568 outcomes, 1,408 successes and
1,472 RTT values. Together they have 3,200 scheduled slots, 3,136 outcomes and
2,816 successes. Full canonical-byte lengths and SHA-256 digests are pinned in
`oracle.py`; numeric counts, sums and squared sums are independent literals.

The fixture makes **absence distinct from zero**. Every metric is either
`{"presence":"value","ns":INTEGER}` or
`{"presence":"absent","reason":CODE}`. A telemetry gap has no outcome ID;
other categories have `o:<slot>`, and only successes have `m:<slot>`. The fixture
chooses a before-send cancellation for its `r=5` category, with no RTT; that
choice is synthetic stage truth, not an assertion about actual Engine events.
Timeout and verification rejection have distinct stages and reasons. The source,
run, catalogue revision, context label and evaluator are retained on each row;
metric frames are explicit in the envelope.

`oracle.py` imports neither the generator nor product code. Its merge oracle
requires disjoint covered slots, the same history generation/source/run/context/
catalogue/evaluator, and the **metric's own frame**. A synthetic clock step can
leave RTT's frame mergeable while splitting phase; changing uncertainty meaning
splits uncertainty. Tests challenge duplicate credit, overlapping rollups, wrong
generation, wrong source and incompatible frames. Exact rational moment controls
include `[-20,0,20]` ns, an empty bucket and an integer above 2^53.

This slice prepares only deterministic inputs and expected results. Before a
SQLite writer or Q0 trial, task §3 still requires a concrete relational schema,
producer-stage and unknown-outcome rules, per-metric compatibility at real
consumers, answerable queries, bounded queue/reader/transaction behavior,
acknowledgement and actual persisted-artifact restart/idempotency recovery,
configured runner/dependency/build and resource accounting. In particular,
[OD-04 §6.7.1](../../docs/nevrotick-owner-decisions.md#671-statistics-size-and-automatic-cleanup--29-november-2026)
requires **10,000,000 bytes across the complete Q file family**, with protected
transaction/cleanup/recovery reserve and enforcement before growth. This fixture
provides no cap or cleanup evidence. The future pilot's one SQLite trial, 60-second
trial ceiling, 15-minute total budget, 512-MiB process ceiling and 256-MiB
output ceiling remain unchanged. Native Windows, package and release holds remain.

The separate [partial Q-S01 candidate](schema-candidate.md) adds typed synthetic
RTT rows and six-table DDL. Its six bounded in-memory host controls passed under
their own admitted runtime; the [task checkpoint](../../tasks/server-catalogue-and-statistics.md#q-s01-partial-fixture-host-checkpoint--30-november-2026)
retains exact source/results and the remaining schema, numerical and writer work.
The original Q0 generator, oracle and test inputs above remain unchanged.
