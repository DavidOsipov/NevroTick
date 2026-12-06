# Advisory statistics: SQLite schema v1 candidate

**2 December 2026 owner amendment — operative V1 scope.** V1 Q retains typed SQLite, one serialized blocking writer, and one bounded transaction per actual terminal round (including failure/manual/recovery). Persist compact typed observations with sliding 48h retention target; retain existing compatible short cohorts/preliminary views and seal separate fixed disjoint 48h final summaries. Exact window median is over the admitted retained population, with counts/mean/M2/extrema, compatible context and explicit coverage; no median-of-medians or double count of raw and sealed representations. Preserve original identities, finite late cutoff and stable window chronology across restart/clock changes; close even during pause. Confirm finalization and required durability barrier before normal raw retirement; pressure/loss is explicit. Former production 10 MB cap is superseded by workload-derived hard complete-family B_Q; 100 MB is only a candidate within 50–200 MB evaluation. Preserve historical Q0 limits and receipts. Include all journals, temporaries, held objects and migration/recovery headroom; Q failure leaves valid live acquisition and mandatory state intact.

Earlier dated receipts retain their exact historical scope. This records design, not runtime/native qualification or a hold release.

**Document:** NV-Q-SCHEMA-001, revision 0.4.
**Status:** concrete design candidate, updated 30 November 2026; no implemented database,
stable storage ABI, admitted dependency or executed qualification is claimed.
**6 December 2026 source checkpoint:** a separate [V1 physical candidate](../../tools/statistics-v1-candidate/schema.sql)
and [closed-code registry](../../tools/statistics-v1-candidate/registry.py) now map the
12 logical families plus recent observations and 48-hour final windows. The
[focused controls](../../tools/statistics-v1-candidate/test_schema.py) establish
selected in-memory SQLite shape and refusal behavior. The
[one-row fixture](../../tools/statistics-v1-candidate/recent_row.py) now checks
typed recent-observation values and direct parent bindings on insert and
readback. The [connection factory](../../tools/statistics-v1-candidate/connection.py)
checks the reviewed DDL and effective SQLite settings for fresh in-memory
fixture databases. The [terminal batch fixture](../../tools/statistics-v1-candidate/terminal_batch.py)
joins typed observations, preliminary counts and summaries, receipts and the
frontier for a single bounded synthetic NTP cohort. Full typed batch admission,
the frozen product schema, §7's
workload-derived complete-family ceiling, durability and native protection
remain open under the existing task.
**Owner:** the existing engine statistics writer and
[catalogue/statistics task](../../tasks/server-catalogue-and-statistics.md).
**Authority:** [OD-04 §6.7/6.7.1](../nevrotick-owner-decisions.md#67-sqlite-advisory-statistics--29-november-2026)
selects typed SQLite Q and a hard workload-derived complete-family `B_Q` (former 10 MB historical).
[OD-04 §6.7.2](../nevrotick-owner-decisions.md#672-statistics-schema-planning--29-november-2026)
records the planning request, not adoption of all candidate details below.
[OD-04 §6.7.3](../nevrotick-owner-decisions.md#673-statistics-protection--29-november-2026)
accepts the layered protection baseline and separate authenticated-storage
evaluation; dependency selection and native enforcement remain open.
[OD-04 §6.7.4](../nevrotick-owner-decisions.md#674-statistics-follow-synchronization-cycles--30-november-2026)
requires updates per actual synchronization cycle, with no separate five-minute timer.
The [minimum records](server-catalogue-and-statistics-draft.md#101-minimum-logical-records)
and [architecture §12.1.3](../windows-time-architecture.md#1213-network-state-reuses-existing-storage-owners)
retain their meanings and owners. This plan makes the next schema freeze concrete.

## 1. Scope and useful consumers

The first schema supports bounded source/path health, usable-measurement coverage,
compatible-window comparisons and sparse diagnostic explanations. Later preference
and cooldown consumers need OPEN-DATA-01's policy, minimum coverage and live
re-admission rules; this schema does not enable automatic exclusion or recovery.
Current path hints and estimator history remain bounded RAM state.

One engine-owned serialized writer receives a bounded handoff outside timestamp
capture, sample admission and clock-critical work. UI and support consumers use
bounded engine projections, never direct SQLite connections or arbitrary SQL.
Q failure preserves ordinary acquisition and separately owned mandatory state.

Compact typed recent per-observation rows are selected; no packet, certificate-chain, secret, current-policy or clock-authority archive. C remains the release catalogue; E retains
mandatory policy/journals and the separate drift-prior owner; H remains conditional.
Historical source snapshots explain retained Q and never authorize a connection.

## 2. Common representation and ownership rules

These definitions are a proposed logical schema, not executable DDL. The next step
produces one reviewed DDL artifact and typed adapters from these meanings.

| Notation | Exact proposed meaning |
| --- | --- |
| `I` | SQLite `INTEGER`, exactly signed 64-bit; nonnegative unless explicitly signed. Reject overflow; never saturate or pass through floating point. |
| `R` | SQLite `REAL`, used only for declared approximate centered moments; finite and within the metric-specific admitted range at write and read. |
| `B16`, `B32` | `BLOB` of exactly 16 or 32 bytes: opaque local identity or named digest. A digest beside writable data is not authentication. |
| `T(n)` | UTF-8 `TEXT`, at most `n` encoded bytes, with existing identity/label normalization and control-character rules. No silent truncation. |
| `?` | Nullable only under the stated presence rule; absent is not zero, an empty identity or a permissive default. |
| `enum` | `INTEGER` with a closed versioned code-owned set. Unknown required codes make that record unavailable; no arbitrary extensible payload. |

Use `STRICT` tables and explicit `NOT NULL`, `CHECK`, `UNIQUE` and foreign-key
constraints where expressible. STRICT still allows lossless type coercion;
constraints supplement mandatory typed domain construction, rather than proving
domain validity or current authority. Enable and verify foreign-key enforcement
on every connection before transactions. Do not use `ANY`, generic JSON,
extension-loaded functions, `INSERT OR REPLACE`, unconditional conflict-ignore,
SQL text from records or unbounded text/error payloads.
[STRICT](https://www.sqlite.org/stricttables.html),
[foreign keys](https://www.sqlite.org/foreignkeys.html),
[conflict handling](https://www.sqlite.org/lang_conflict.html).

`history_id` namespaces every ID and cursor. Row IDs never escape without that
generation. Opaque IDs use the existing qualified identity producer, not hardware
serials. The current writer is registered through an internal capability; an
unseen producer ID in a batch is not an enrollment request.

The schema/metric catalogue owns units, sign, reason codes and context requirements.
Query output includes schema/evaluator version, coverage and generation. Check
application/version markers against the code-owned expected schema; markers alone
do not validate hostile or semantically incompatible content.

### 2.1 Protection at every persistence boundary

The accepted [draft §5.6 contract](server-catalogue-and-statistics-draft.md#56-how-can-unauthorized-sqlite-changes-be-prevented)
applies to database creation/open, every read/write, query transformation,
recovery and migration. Verify connection hardening and the code-owned schema;
disabled extensions and unused capabilities cannot replace mandatory private
typed construction at each boundary. A stored enum, marker, checksum or valid
SQLite constraint is not evidence of an authorized observation. Bound hostile
schema/data processing and preserve required foreign-key enforcement.

The actual service owner/DACL and object/parent access must protect all Q files
from creation through retirement, including newly created/replaced sidecars.
Only the serialized engine writer has ordinary mutation access; lifecycle
maintenance has a separately qualified narrow path. Do not expose raw handles,
SQL or paths to UI callers. [Task §13](../../tasks/server-catalogue-and-statistics.md#13-statistics-protection-preparation--29-november-2026)
refines Q-S08 into paired valid/refusal controls without adding a new execution
campaign. SQLCipher and external freshness state remain separate choices, not
columns or mandatory crypto dependencies introduced by this schema.

Even an authenticated old store cannot refresh age or source authority. Refuse
affected Q on failed admission; retain bounded observed diagnostics and preserve
E/current authentication/quorum/restrictions/correction accounting. Any Q-owned
authentication metadata or retained failed/migration copy consumes §7's shared
ceiling. Missing keys in a later authenticated profile cannot select plaintext.

## 3. Table structure

Every table, child-kind set and text field has a finite count/byte/work bound.
Exact aggregate caps precede writer admission; they are not inferred from the
16 active-source limit. All references below are within one `history_id`.
All fields are NOT NULL unless marked `?`; enums need exact literal code maps
in the reviewed DDL/adapter artifact before execution.

### 3.1 `q_meta`: one database generation

| Column | Type and invariant |
| --- | --- |
| `singleton` | `I PRIMARY KEY`, exactly 1. |
| `history_id` | `B16 UNIQUE`; new only under the authorized new-store/reset lifecycle. |
| `schema_major`, `schema_minor` | `I`; exact supported pair, no best-effort reinterpretation. |
| `last_commit_seq` | `I`; monotonic transaction identity; exhaustion stops optional writes. |
| `retained_from_commit`, `gap_detail_from_commit` | `I?`; earliest retained descriptive coverage and lower boundary of still-detailed gap accounting; NULL means none/unknown under `coverage_state`. These do not promise complete coverage of every intervening interval. |
| `coverage_state` | enum empty/known-retained/incomplete/unavailable. |

This singleton is not a cumulative event log or a security/rollback floor.

### 3.2 `producer_frontier`: one current input stream

| Column | Type and invariant |
| --- | --- |
| `singleton` | `I PRIMARY KEY`, exactly 1; at most one current producer. |
| `producer_id` | `B16 UNIQUE`; freshly registered engine incarnation. |
| `state` | enum open/sealed; sealed producers accept no new facts. |
| `committed_through_seq` | `I`; starts at 0, first input sequence is 1. |
| `last_batch_id`, `last_batch_digest` | `B16?`, `B32?`; both NULL only before the first batch. |
| `last_commit_seq` | `I`; transaction that advanced the frontier. |

Historical buckets store their own producer/clock context and **do not foreign-key
pin this table**. Rotation does not create an unbounded frontier per restart.
An old producer cannot become current merely because its row was retired.

### 3.3 `batch_receipt`: bounded ambiguous-commit reconciliation

| Column | Type and invariant |
| --- | --- |
| `producer_id`, `batch_id` | `B16`, composite primary key. |
| `first_input_seq`, `last_input_seq` | `I`; positive ordered inclusive interval. |
| `content_digest` | `B32`; binds canonical admitted batch meaning and schema. |
| `commit_seq` | `I UNIQUE`; one accepted batch per transaction identity. |

`batch_id` is the canonical 16-byte concatenation of the positive first/last
input sequences as two unsigned 64-bit big-endian integers, each admitted within
`I` range. Validate that derivation rather than accepting an arbitrary reused ID.
The producer identity namespaces this interval. The digest also binds the history
generation, producer, interval, schema and complete canonical typed operations.
Receipts have a finite count/reconciliation horizon. Producer identity is
descriptive, not an FK to the current frontier; no bucket FK pins all receipts.
Pruning never permits replay. Outside the horizon, refuse old input or report
reconciliation unavailable. The existing two-receipt Q0 pilot retains both.

### 3.4 `source_snapshot`: immutable historical labels

| Column | Type and invariant |
| --- | --- |
| `source_id` | `I PRIMARY KEY`; positive local surrogate. |
| `definition_namespace`, `logical_source`, `endpoint_id` | `T(128)` each; stable source/endpoint identity within the explicit definition namespace. |
| `definition_digest`, `catalogue_digest` | `B32`, `B32?`; local definitions explicitly identify non-catalogue provenance. |
| `protocol` | enum NTP/NTS/Roughtime; no automatic enablement. |
| `service_host`, `service_port` | `T(253)`, `I` in 1–65535; admitted service identity, not necessarily observed peer. |
| `label` | `T(128)`; bounded historical display label. |
| `operator_id`, `dependence_id`, `region` | `T(128)?`; NULL is explicitly unknown, never a new independent group. |
| `profile_digest`, `provenance_kind` | `B32`, enum; public protocol/scale/key-profile meaning, no secrets. |

Unique `(definition_namespace, logical_source, endpoint_id, definition_digest)`
identifies a snapshot. Retain
only fields needed by consumers. NTS-KE identity differs from the negotiated time
packet destination. Labels neither grant present admission nor establish independence.

### 3.5 `aggregate_context`: immutable metric meaning

| Column | Type and invariant |
| --- | --- |
| `context_id`, `source_id` | `I PRIMARY KEY`, `I FK source_snapshot`; restricted deletion. |
| `scope`, `compatibility_revision`, `evaluator_revision` | enum and `I` revisions; coverage/transport/phase-residual/uncertainty scope. |
| `network_id`, `path_kind`, `address_family` | `B16`, enum unknown/direct/proxy, enum unknown/IPv4/IPv6. |
| `remote_address`, `remote_port`, `peer_presence` | `BLOB?` of exactly 4/16 bytes, `I?` in 1–65535, enum; explicit unknown peer. |
| `policy_digest`, `protocol_profile_digest` | `B32`; meaning-affecting source/path/profile policy. |
| `clock_segment_id`, `clock_kind` | `B16?`, enum?; qualified clock/frame identity where applicable. |
| `scale_id`, `leap_dataset_digest`, `leap_rule_revision` | enum?, `B32?`, `I?`; required for phase/scale-sensitive metrics. |
| `reference_profile_digest`, `reference_population_digest` | `B32?`; named comparison method and relevant population/provenance. |
| `source_in_reference`, `applied_effect_generation` | enum?, `B16?`; absent only when irrelevant; unknown forbids dependent residual merging. |

The compatibility constructor enforces conditional presence and deduplicates the
exact normalized tuple. An index digest can accelerate lookup but cannot replace
meaning equality. No attempt, ingestion-batch, per-association or per-assessment
identity belongs in this key unless its change affects this metric's meaning.
Otherwise aggregation silently degenerates into per-poll persistence.

### 3.6 `quality_bucket`: a disjoint attempt cohort

| Column | Type and invariant |
| --- | --- |
| `bucket_id` | `I PRIMARY KEY`. |
| `producer_id`, `coverage_context_id` | `B16`, `I FK aggregate_context`; coverage scope required. |
| `window_index`, `window_width_ns` | `I`, positive `I`; elapsed-time window, not GUI polling cadence. |
| `cohort_start_ns`, `cohort_end_ns` | `I`; half-open interval in the qualified clock segment. |
| `first_input_seq`, `last_input_seq` | `I`; covered envelope, not proof every enclosed sequence is an attempt. |
| `first_observation_ns`, `last_observation_ns`, `last_usable_ns` | `I?`; original qualified instants, not ingestion freshness. |
| `last_completion_ns`, `clock_segment_id`, `clock_kind` | `I?`, `B16`, enum; sufficient meaning after producer retirement. |
| `state`, `coverage_state` | enums open/sealed and complete/incomplete/unknown. |
| `created_commit_seq`, `last_commit_seq` | `I`; immutable first-commit order for retirement, separate latest-update identity. |
| `calendar_state`, `calendar_profile_digest` | enum unknown/qualified, `B32?`; checked historical UTC interpretation, never current authority. |
| `first_utc_lower_s`, `first_utc_lower_ns`, `first_utc_upper_s`, `first_utc_upper_ns` | signed `I?` seconds and `I?` fractional nanoseconds for the original first-observation UTC enclosure. |
| `last_utc_lower_s`, `last_utc_lower_ns`, `last_utc_upper_s`, `last_utc_upper_ns` | Same pair representation for the original last-observation UTC enclosure. |

Unique `(producer_id, clock_segment_id, clock_kind, coverage_context_id,
window_index, window_width_ns)`; a monotonic reset within one engine incarnation
cannot collide with its earlier window. Cohort bounds are checked against that
segment's origin and the selected width; overlapping representations cannot
receive duplicate credit. No receipt FK.

Calendar fields are all NULL under unknown; qualified requires the complete
profile and both ordered enclosures, with fractions in 0–999,999,999. The proposed
carrier is Unix-epoch seconds plus fractions under the declared UTC/leap profile;
the domain owner still freezes supported dates and conversion. Record original
qualified mappings before their live source disappears; do not reconstruct old
UTC from today's wall clock. Historical calendar labels aid display/qualified
expiry but never replace original monotonic ordering or establish fresh evidence.

### 3.7 `bucket_coverage`: explicit known denominators

| Column | Type and invariant |
| --- | --- |
| `bucket_id` | `I PRIMARY KEY FK quality_bucket`. |
| `scheduled`, `admitted`, `sent`, `delivered_attempts` | `I`; known populations, never inferred from sequence distance. |
| `received`, `parse_valid`, `protocol_valid`, `estimator_eligible` | `I`; observed stage counts. |
| `auth_applicable`, `auth_checked`, `auth_passed` | `I`; plain NTP authentication is not applicable. |
| `selection_assessed`, `selection_selected` | `I`; distinct assessment facts, not observation counts. |
| `known_missing_attempts`, `missing_count_state` | `I?`, enum exact/lower-bound/unknown; NULL only for unknown. |

Each counter's named population and protocol/stage mapping is part of the adapter
freeze. Under incomplete coverage these are known counts, not complete-rate
denominators. Later selection assessments are separately deduplicated facts about
the original cohort. Never divide assessment counts by eligible-observation
counts or treat unassessed as rejected. There is no universal nested stage chain.

### 3.8 `metric_summary`: exact inputs, approximate moments

| Column | Type and invariant |
| --- | --- |
| `bucket_id`, `metric_id`, `metric_context_id` | Composite PK; FKs to bucket/context, closed metric enum. |
| `population_count`, `valid_count` | `I`; declared known metric population and valid-value count, not an interchangeable attempt denominator. N/A belongs to an explicit absence category. |
| `min_ns`, `max_ns`, `anchor_ns` | signed `I?`; exact integer-normalized extrema/anchor. |
| `mean_delta_ns`, `m2_ns2` | `R?`; finite centered mean delta, finite nonnegative summed squared deviation. |
| `representation_revision`, `value_state` | `I`, enum no-valid-values/available/unavailable. |

Kinds distinguish RTT, four-timestamp NTP delay, KE duration, Windows-relative
offset, qualified residual and defined uncertainty. The metric context has the
same subject/path as its bucket but its own relevant compatibility. RTT can
remain comparable across a phase-invalidating clock step; residuals cannot
inherit that permission. Counts/extrema never use REAL. See §5 for numeric gates.

### 3.9 `stage_outcome_count`: sparse stage/reason populations

`(bucket_id FK, stage enum, outcome enum)` is the composite primary key;
`count I > 0`. Closed outcomes distinguish not reached/not applicable/not run,
success, peer timeout, local send/receive refusal, before-send cancellation,
after-send cancellation, protocol/authentication rejection and unknown completion.
Only declared combinations are legal. Outcomes are mutually exclusive within a
stage; summing different stages is not an attempt total. Packet-flood counts do
not become scheduled-attempt failures.

### 3.10 `metric_absence_count`: missing is not zero

`(bucket_id, metric_id, metric_context_id, reason enum)` is the composite primary
key, referencing the metric-summary key; `count I > 0`. Closed reasons distinguish
not applicable, not produced, rejected input, reference/continuity unavailable,
outside-summary-range, transformation failure and intentionally not retained.
Each known input in the declared metric population contributes one valid value
or one absence category, so `valid_count + sum(absence counts) = population_count`.
The registry defines each population; rows split by metric context must be
disjoint. Lost inputs are coverage gaps, not invented metric rejections.
The code-owned reason set bounds child cardinality.

### 3.11 `diagnostic_event`: sparse, descriptive history

| Column | Type and invariant |
| --- | --- |
| `producer_id`, `event_seq` | `B16`, positive `I`, composite PK. |
| `context_id`, `bucket_id` | `I FK`, `I? FK`; retain context or retire the event coherently. |
| `event_kind`, `reason`, `event_ns` | Closed enums, qualified `I`; context/collection change, assessment summary or conditional operational transition. |
| `clock_segment_id`, `clock_kind` | `B16`, enum; event time remains interpretable after producer retirement even when its subject context is not clock-sensitive. |
| `recorded_commit_seq` | `I`; immutable Q transaction that recorded this event; no receipt FK. |
| `evaluated_commit_seq`, `basis_first_seq`, `basis_last_seq` | `I?`; separate descriptive evaluation frontier, no FK pinning receipts. |
| `rule_digest`, `reference_id`, `effect_id` | `B32?`, `B16?`, `B16?`; typed public references only. |
| `old_state`, `new_state`, `known_basis_count` | enums?, `I?`; applicable only to the variant. |
| `reconstruction_state` | enum summary-only/evidence-unavailable; no exact raw replay. |

Use immutable `recorded_commit_seq` for ingestion order and keyset pagination.
An event recorded later may concern an older evaluation basis or unknown-age
observation; its `evaluated_commit_seq` and original `event_ns` are never replaced
by recording time. A link to a subsequently mutated bucket is not a snapshot of old decision inputs.
State only the explanation supported by retained fields. An automated transition
needing richer inputs requires a bounded typed extension and its policy contract
first. Events neither renew evidence nor clear restrictions or restore deadlines.

### 3.12 `coverage_gap`: bounded loss and retirement knowledge

| Column | Type and invariant |
| --- | --- |
| `gap_id`, `producer_id`, `context_id` | `I PRIMARY KEY`, `B16`, `I? FK`; NULL context explicitly means stream-wide. |
| `first_seq`, `last_seq`, `first_ns`, `last_ns` | `I?`; ordered if present; unknown end is explicit. |
| `count`, `count_state`, `reason` | `I?`, enum exact/lower-bound/unknown, enum capture-loss/storage-loss/retention/unknown-tail. |
| `first_commit_seq`, `last_commit_seq`, `precision` | `I`, `I`, enum exact/coalesced. |

Coalesce with conservative scope/count interpretation; never double-add loss.
This family has finite count/bytes, not indefinite exact loss history. The
retained-prefix/coverage state records when finer gap detail was itself retired.
Storage loss is not provider failure. Time bounds need a retained clock context;
stream-wide gaps without such context use sequence-only or unknown bounds.

## 4. Population, commit and restart protocol

Use attempt-start cohorts: a terminal attempt contributes its complete known
stage vector to the window selected by qualified scheduling/start time. A send
before a boundary and response afterwards share one denominator cohort. Preserve
observation/completion instants for freshness. Later assessments retain their own
identity and refer to the original population.

One-hour and 15-minute elapsed buckets are candidate profiles, not accepted
defaults. Choose one base resolution first; no implicit daily rollup. Split
relevant incompatible contexts. Unknown UTC stays a labelled run segment;
an unqualified wall clock cannot establish age, ordering or expiry.

Seal only after bounded logical-attempt deadlines, the known later-fact window
and handoff reconciliation. A late/unadmitted callback cannot reopen a cohort.
Native buffers/handles/permits remain owned until actual native completion.

1. Validate current producer capability, history generation, bounded input,
   exact content identity and domain/context constraints before mutation.
   The live producer assigns one sequence to each distinct outcome/assessment
   and refuses repeat delivery of the same logical fact before this boundary.
   Repackaging a duplicate as a new sequence is forbidden; Q's envelope frontier
   alone cannot deduplicate arbitrary recycled observations without raw history.
2. New input requires `first_input_seq = committed_through_seq + 1` and a finite
   ordered interval. Explicit loss facts account for known skipped inputs;
   sequence distance alone never manufactures attempt or metric counts.
3. One transaction writes necessary dictionaries, changed buckets/counts/moments,
   events/gaps, receipt, frontier and `q_meta` commit sequence atomically.
4. Same retained batch identity/content returns existing acceptance; changed
   content is refused. Input at/below the frontier is never added twice.
   Additive UPSERT stays inside this idempotency-gated transaction.
5. A COMMIT error does not prove rollback. Reconcile transaction/receipt before
   retry; outside retained receipts refuse replay or report unavailable
   reconciliation. Never infer absence from an error or discard the frontier.
6. On restart, recover under the declared durability model, reconcile attributable
   ambiguity, seal the old producer and mark any unknowable RAM suffix. Register
   a fresh producer; the current-incarnation guard refuses old producer IDs.
   No old pending attempt is restored.

Replace the singleton frontier only after bounded recovery. Old buckets keep
their own identity/clock context. New history/reset requires its authorized
lifecycle; opening corrupt, unsupported or full Q does not automatically reset it.

### 4.1 Cycle-driven updates and persistence — 30 November 2026

A cycle is the scheduler's actual bounded synchronization round, including an
authorized manual or recovery round. It is not one packet, one server attempt,
one retry, a GUI refresh or a statistics bucket. Reuse the scheduler's round and
producer identities; the 2 December extension adds compact typed recent observations, not a packet or general evidence archive.

Maintain current observations and live projections in bounded RAM. At each
round's terminal outcome, hand the writer one bounded batch of newly accounted
facts and changed summaries, coverage and applicable explanations. Under healthy
admitted Q, commit that ordinary batch in one transaction using §4's existing
frontier/receipt protocol. Do not wait five minutes, the next cycle or a bucket
boundary. Update open buckets while preserving their original cohort/context;
later distinct assessments still obey §4's bounded later-fact protocol.

The serialized handoff assigns each accepted terminal batch a contiguous input-
sequence interval before writer admission. Preserve the distinct observation/
attempt identities and original times. Overlapping rounds or later assessments
must not interleave an unfinished batch's sequence interval; pending staging stays
bounded. Input sequence orders ingestion, not measurement chronology, and cannot
be reassigned to make a repeated fact new.

An admitted late assessment that is not already included in a pending round's
completion batch triggers its own bounded event-driven handoff. Serialize it
after the original cohort's publication, retaining the same logical fact and
cohort identities and the existing receipt/frontier rules. Do not wait for another
round, a bucket boundary or shutdown: the user may have paused synchronization
after the originating round. This supplemental batch is not a new synchronization
cycle and does not repeat its attempt counters. Before handoff and mutation,
recheck the producer/history/context, original cohort and bounded later-fact
window; sealed, retired or otherwise inadmissible cohorts cannot be reopened.
Missing capacity or an unavailable store uses the existing bounded gap/unavailable
accounting. No unbounded deferred assessment list or second recurring timer is
introduced. Q-S09 must cover this no-next-round case explicitly.

Successful, failed, timed-out and cancelled rounds all contribute their actual
known outcomes. Keep local exclusion, not-run stages, capture loss and storage
loss distinct from remote failure. Before/after-send cancellation retains Q-S02's
meaning. A scheduler opportunity with no actual round creates no synthetic
measurement; required existing lifecycle/coverage facts keep their own semantics.
Per-server retries belong to their existing attempt/round accounting. Duplicate
completion or a lost commit reply never creates a new logical observation.

Drive this handoff from completion events, not another recurring timer. A changed
GUI setting affects scheduling only through the reconciled effective service
policy; Automatic uses the scheduler's effective period and Custom its admitted
value. In-flight work retains the applicable scheduler policy/generation rules.
Uncertain activation requires reconciliation, not a guessed period or duplicate
round. Existing backoff, pause and aggregate-work limits remain binding.

The writer stays outside timestamp capture and clock-critical execution. Bound
pending bytes/count/work and write/busy/recovery deadlines before admission;
queue overload or an unavailable/full store cannot block synchronization or
grow memory indefinitely. Report bounded persistence gaps or an unknown suffix,
never provider-failure credit. A graceful stop may drain existing dirty batches
within its qualified deadline; do not rely on shutdown as the only save point.
Unfinished or ambiguous work follows §4 recovery, not blind replay or an invented
successful flush. Preserve native-operation custody through actual completion.

SQLite open/recovery, prepare/step, reads, commit/checkpoint and close run through
one serialized blocking owner outside the engine's current-thread async scheduler.
Freeze connection lifetime, the admitted threading mode and bounded service of
writes, reads and maintenance with the runtime/resource profile; the Q0 trial's
one-worker limit is not a production thread decision. Charge outstanding work and
all queued bytes to the existing aggregate budgets. A deadline or interruption
request cannot release a permit, close a still-used connection or start a
replacement writer before actual completion. Apply [architecture §17.1](../windows-time-architecture.md#171-bounded-async-and-native-work)
to stalled work and coordinated engine recovery. Handled Q failures preserve
acquisition; process-fatal native failures retain the existing engine/broker
recovery contract, rather than an unsupported in-process fault-isolation claim.

SQLite [interruption](https://www.sqlite.org/c3ref/interrupt.html) is cooperative,
may race with successful completion and requires a live connection throughout the
interrupt call. [Progress callbacks](https://www.sqlite.org/c3ref/progress_handler.html)
and [busy timeouts](https://www.sqlite.org/c3ref/busy_timeout.html) address statement
progress and lock waiting respectively; they do not prove a hard wall-clock bound
on arbitrary filesystem/provider I/O. Preserve uncertain commit reconciliation
and actual-completion custody; exact controls need the admitted build and native
evidence, not a new storage process or runtime selected by this plan.

Write changed records rather than serializing the entire database after each
cycle. If WAL is later selected, a commit and a checkpoint are distinct operations;
checkpoint work follows the qualified size/work/recovery profile inside §7's cap.
No per-cycle full VACUUM, full backup or full-store rewrite is part of this
cadence. [SQLite WAL](https://www.sqlite.org/wal.html) and
[VACUUM](https://www.sqlite.org/lang_vacuum.html) explain these mechanisms.

Enqueue, commit acknowledgement and survival of a process crash or power failure
are distinct observations. Freeze journal/synchronization and restart semantics
before claiming durability; a transaction per cycle alone does not guarantee a
one-cycle maximum loss. [SQLite synchronization](https://www.sqlite.org/pragma.html#pragma_synchronous)
depends on the selected profile and storage assumptions. Mandatory E state keeps
its independent barriers. RAM/queue budget is separate from complete-family disk quota; no whole-store RAM copy.

## 5. Numerical and temporal fidelity

This candidate chooses **INTEGER anchor plus REAL centered mean delta and M2**.
The mean is the pair `anchor_ns + mean_delta_ns`, not a forced REAL conversion of
the anchor. APIs/export projections preserve the pair or separately checked
formatted/rounded result. Exact extrema/counts survive every adapter, including
the existing `9,007,199,254,740,993` control.

For `no-valid-values`, `valid_count = 0` and all five value fields are NULL.
For `available`, `valid_count > 0`, all five are present and min <= max; for
`unavailable`, all five are NULL and known counts/absence/coverage remain explicit.
The adapter must report a concrete unavailability reason in the bounded event or
projection contract. For one available value, anchor/min/max
equal that exact integer and mean delta/M2 are zero. For larger populations,
use deterministic exact anchors and checked centered updates. Freeze ranges,
rounding/error tolerances, re-anchoring and merge rules with the independent
oracle. M2 is summed squared deviation in ns²; sample variance M2/(n−1) requires
n>1 and is not an absolute clock-error bound.

Never subtract large integers after converting them individually to REAL. Use
checked wide integer differences before qualified centered conversion. Reject
non-finite/overflowed transformations. An unrepresentable optional summary is
explicitly unavailable and does not invalidate an admitted live measurement.
No silent negative-delay clamp, saturation or zero fallback is allowed.

Merge disjoint metric populations only with compatible units, profile, path,
clock/scale/reference regime and evaluator; preserve between-mean M2 terms.
Never average percentages/variances, merge overlapping resolutions or treat
statistical spread as authentication. Integer nanoseconds describe the summary
input profile, not all absolute dates or native clock types.

Qualified calendar projections use the original bucket enclosures and the
architecture-owned supported date/era contract, with scale and provenance.
Cross-restart age is available only if the current qualified time and retained
mapping can be compared under that contract; otherwise report unknown age. Signed 64-bit Unix nanoseconds are not assumed to cover
century-scale recovery. Unknown mapping remains unknown. Q supplies neither a
wall-clock freshness shortcut nor a current trusted time floor.

## 6. Query contracts and minimal indexes

| Query | Required result and bound | Candidate index |
| --- | --- | --- |
| Latest source/path health | Finite requested sources/contexts/windows; newest original attempt cohort within an explicitly comparable producer/clock/context/window-width domain, including a newer cohort with only failed attempts or no valid metric. Original observation/completion age and latest persistence revision remain separate. | Context `(source_id, scope, context_id)` and the existing unique cohort key, traversed by descending `window_index` within the fixed comparison domain; qualify the exact recipe/index at DDL freeze. |
| Compatible-window comparison | Explicit bounded interval/output count; same-segment elapsed bounds or qualified calendar mapping; compatible disjoint rows only. | Bucket unique cohort key plus metric PK; bounded selected context set. |
| Recent explanations | Finite events, generation-bound keyset cursor, summary-only scope; recording order is distinct from original event time and evaluated basis. | Event `(context_id, recorded_commit_seq DESC, producer_id, event_seq)`; stable ties use the event identity, never a claim that producer IDs encode chronology. |
| Coverage view | Available intervals/gaps/unknown suffix and coalescing precision. | Gap `(producer_id, context_id, first_seq, gap_id)`; stream-wide NULL scope is explicit. |
| Cleanup | Bounded parent IDs and children, oldest eligible committed populations first. | Bucket `(state, created_commit_seq, bucket_id)`. |

`last_commit_seq` identifies a bucket's latest mutation, not the newest measured
population. A late assessment may update an older cohort after a newer cohort
was stored; it must not displace that newer cohort in the health projection.
Do not select only the largest `last_usable_ns`: that would hide a newer failed
cohort behind an older success. Keep the latest known usable measurement as a
separately labelled value with its own age. The caller selects an admitted
comparison domain; incomparable restart/clock segments remain separately
labelled history unless a qualified mapping establishes the needed ordering.
Commit order alone cannot turn historical data into current health or prove
cross-segment chronology. Recent-explanation pagination still uses immutable
recording order under §3.11; this correction does not reorder that event stream.

Integer rowid keys suit entities; narrow composite tables may use `WITHOUT ROWID`
after a concrete size/query check. Every index must serve a named query and count
toward Q. Child primary keys begin with their parent bucket/metric key. Context,
event and gap foreign-key retirement lookups need the listed index, a narrowly
justified child-key index, or a demonstrably bounded scan before DDL freeze.
No unbounded joins, OFFSET/export, arbitrary filter language or long UI
reader. [WITHOUT ROWID](https://www.sqlite.org/withoutrowid.html).

Count/mean/M2/extrema cannot distinguish every within-bucket ordering of recovery
and deterioration. Report compatible bucket comparisons and recorded events;
never claim exact trend shape, causal diagnosis, percentiles, new retrospective
metrics or raw/cryptographic replay that was not retained.

## 7. Retention and complete-family budget

Preserve [draft §5.4](server-catalogue-and-statistics-draft.md#54-retention-physical-bounds-and-interrupted-work):
`main/index allocation + active journal/sidecars + temporary/staging/retired copies
+ reserved transaction/cleanup/recovery growth <= B_Q` at every
admitted peak, using conservative logical/allocated accounting. Reserve is inside
the ceiling; files remain charged until actual native release.

Reserve worst-case growth before work; perform bounded eligible cleanup as needed.
Delete coherent bucket/coverage/metric/reason groups; retire attached optional
events deliberately. Bound child fanout/work as well as parent count. Do not rely
on DELETE LIMIT availability or a parent limit to bound cascading work. Restrict
dictionary deletion until no surviving record needs its meaning.

Keep current frontier and meaningful surviving coverage; retire receipts only
under their reconciliation contract. Reuse free pages; deletion need not shrink
the file. No unreserved VACUUM/migration or live journal deletion. Page/journal
settings alone do not enforce the complete-family ceiling.
[Maximum pages](https://www.sqlite.org/pragma.html#pragma_max_page_count),
[journal size](https://www.sqlite.org/pragma.html#pragma_journal_size_limit),
[temporary files](https://www.sqlite.org/tempfiles.html),
[VACUUM](https://www.sqlite.org/lang_vacuum.html).

Freeze component/reserve budgets, watermarks, source/context/event/gap/receipt
caps, batch/reader/queue/work limits and quota-aware I/O before writer admission.
No fixed history duration is promised. Unknown age uses committed ordering for
size-pressure retirement; resource loss is not a source-quality failure.

## 8. Version transition and recovery matrix

| Combination | Required behavior |
| --- | --- |
| v1 code, valid v1 database | Validate schema/settings/domain data, recover boundedly, then use one writer. |
| v2 code, v1 database | Supported v1 decoder; bounded validated migration only when explicitly implemented and budgeted. |
| v1 code, v2/unknown major | Refuse Q writes, expose unavailable history; no guessed downgrade or destructive reset. |
| Old/new processes overlap | Single-writer identity excludes concurrent schema mutation; version mismatch refuses access. |
| Interrupted migration/activation | Reconcile exact old/new identities and phase; no blind second copy or invented completion. |
| Corrupt/missing/oversized Q | Existing bounded optional recovery; preserve E/acquisition; no automatic quota increase. |
| Failed protection/schema/domain or selected authentication admission | Stop affected Q reads/writes; bounded history-unavailable projection and recovery, preserving live admission and E. Do not infer malicious intent or silently change the protection profile. |

Migrations use the same domain construction as fresh input and preserve exact
integers, context, coverage and replay exclusion. Added optional fields carry
explicit unknown meaning; old rows do not acquire fresh evidence. All copies
share the final B_Q. Insufficient peak headroom defers migration or uses an already
authorized optional-data retirement path, never a hidden second database.
In-place transactions also need bounded journal/recovery peak. Qualify downgrade
and interrupted recovery. [ALTER TABLE](https://www.sqlite.org/lang_altertable.html),
[transactions](https://www.sqlite.org/lang_transaction.html).

## 9. Acceptance and next implementation slice

These IDs belong to the existing task, not executed tests or replacements for
DATA-A01–03, ST-T/CHECK, the literal oracle or the Q0 envelope.

| ID | Observable acceptance |
| --- | --- |
| **Q-S01** | Schema/typed admission preserves exact integer control, conditional NULL, units/sign and immutable snapshots; invalid types/codes/ranges fail beside valid neighbors. |
| **Q-S02** | Cross-boundary attempt has one cohort/correct denominators; before/after-send cancellation, unknown stages and auth N/A differ. |
| **Q-S03** | RTT preserves permitted compatibility across phase-invalidating steps; incompatible phase/reference/leap merges fail; moment and zero/one-value controls retain meaning. |
| **Q-S04** | Duplicate/ambiguous batches apply once; changed content fails; receipt pruning/restart/rotation never re-admits old input. |
| **Q-S05** | Named consumers have bounded work/output and honest coverage; a late assessment of an older cohort cannot displace a newer health cohort, including an all-failure cohort, and incomparable segments remain labelled. Later events based on older/unknown evaluation frontiers page once in recorded order with original age intact; identical moments/different order cannot fabricate a detailed trend or diagnosis. |
| **Q-S06** | Bounded cleanup preserves surviving context/coverage/frontier; churn, children, gap coalescing and pinned readers stay within admitted work/family bounds. |
| **Q-S07** | Supported transitions preserve meaning; unknown version, interrupted migration, low headroom and downgrade recover/refuse without resetting E. |
| **Q-S08** | The accepted protection contract and task §13's Q-P01–06 controls cover final-token ownership/access, complete-family creation/replacement, effective SQLite/schema/typed admission, advisory authority and bounded failure; any crypto profile has separately admitted graph/key/temp/rollback limits. Actual-completion accounting and quota growth still need their native gates; portable SQL checks prove no native pass. |
| **Q-S09** | Each actual scheduled/manual/recovery round updates RAM and hands off its bounded delta at completion, including failed/cancelled rounds; no independent five-minute timer, bucket-end delay, invented sample or full-store dump. An admitted distinct late assessment has an event-driven handoff even with no next round; duplicates, expired facts and sealed cohorts cannot gain new credit. Effective-policy changes, interleaving, duplicate/ambiguous completion, bounded queue/storage failure, occupied/interrupted blocking work and stop/restart retain correct counts, honest gaps, actual-operation custody and independent E barriers. |

The [published host-only Q0 input/oracle](../../tools/statistics-q0/README.md)
already supplies the six-slot ledger and two synthetic batches, with its prior
checks recorded in task §3. Reuse those independent inputs; their JSON is not the
relational schema. This amendment does not rerun or extend that host receipt.

Next, the [existing task](../../tasks/server-catalogue-and-statistics.md) freezes
the single DDL/typed boundary, literal enum/numeric/compatibility/counter profile,
concrete caps and query recipes, then independently reviews these cases. Admit
the exact SQLite/Rust/native graph, settings and durability/failure contract.
Execute only the ready authorized Q0 slice with its unchanged literal ledger,
two batches, receipt scope and finite envelope. Existing storage/native/fuzz holds
and Core execution order remain. This document authorizes no new benchmark
campaign, raw-history feature or production integration.

## 2 December 2026 — selected 48-hour storage extension

Extend the existing logical families with `recent_observation` (original observation/attempt/cohort identity, typed values/absence, context and age) and `aggregation_window` (stable boundaries, frontier, completeness, open/closing/sealed/retired states); physical mapping and DDL remain open. Atomic terminal batches include observations, preliminary summaries, contexts, coverage and receipts; event-driven late facts retain original identity. At close freeze input/cutoff, compute exact retained-population median and moments, validate generation/frontier, seal summary/coverage atomically, reconcile ambiguous commit, then retire eligible detail after required durability. No duplicate raw/aggregate representation. Retain compatible shorter cohorts. Derive B_Q using actual capture rates/retries, contexts, row/index sizes, sidecars, recovery and maintenance; 16 sources every 60s gives 46,080 rows before retries over 48h, not a selected cadence. Freeze finite late allowance, chronology, numeric and even-count convention, loss model, retained-summary horizon, queues and all work bounds under existing Q-S/DATA. Historical Q0 no-raw recipe is unchanged.
