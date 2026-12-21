# Clock journal: exact mutation-equivalence reviews

This is a bounded independent source review for S3.3 / CHECK-25, not a formal
compiler/solver job, native qualification or general function-correctness proof.
The owning execution/status chain remains in
[the development backlog](development-backlog.md#journal-mutation-execution-and-causal-admission-result--4-december-2026).
The 95% viable-mutation and zero-unresolved gates are unchanged. This record
gives no behavioral kills and cannot exclude an ungenerated or different fault.

Reviewed production file: `crates/windows-platform/src/clock_journal.rs`, SHA-256
`89cd5a6d37bdd11ebab5bc761c2032c0cbe046907d235df49227095d88446c9a`.
The production bodies and original descriptor positions are unchanged from
the original source `82b0b1691845d39f4866f85eda9455f970f42577a9d2b1a969d13d0b77a62cc7`;
only an EOF test-module declaration is added. The private settlement control
lives in an external `/tests/` child file, outside the production line denominator. The complete reviewed 99-descriptor map, excluding only
rendered diffs, hashes to
`5803322bd18a9c54156b4625b29b1f2db350cd2e5e84d1662ea966d3a2cbd347`.
The original campaign's `outcomes.json` hashes to
`7a59e79d243e5d0e4531b508c720eeebb855c0760dd9efbf753fa332b7a90bf7`.
Both named variants were actual `MissedMutant` outcomes with successful Build
and Test phases under admitted cargo-mutants 27.1.0. Its 128-test baseline passed;
its separate four causal-admission gaps keep that original campaign incomplete.

The fresh-context reviewer `journal_survivor_catalog_design` independently read
the source, descriptors/outcomes, callers and prior admitted-domain review on
4 December 2026. Its verdict is `independently-justified-equivalent` for the schema
record below. Runtime admission must still bind the complete current product,
source, configuration, review bytes and descriptor/diff identities. Changed
inputs invalidate the applicable record; naming an ID supplies no new approval.

## JOURNAL-E-SCHEMA-ONE

Exact mutant:
`crates/windows-platform/src/clock_journal.rs:452:9: replace JournalHeader::schema_version -> u32 with 1`.
The full descriptor without its rendered diff hashes to
`9182b1fa2567e7100e25facf1e32cf03e3c0f71851e8792b01a625b8de47066f`;
the rendered diff hashes to
`700ff4b1a04f8e99f9cf1989cff781b18c8ad4080d9e0812c0eda8cbddd2a723`.

**Boundary and domain.** The method directly returns `SCHEMA_VERSION`, currently
the integer constant `1`. It reads no header field. `JournalHeader` has no stored
schema-version member; construction does not choose this return value.

**Argument and counterexamples.** Literal `1` yields the same `u32` for every
call, with no allocation, failure, state, authority or external effect. This
argument needs no invalid checked value. A different constant distinguishes the
expressions, but is a source change outside this review and invalidates admission.
The record approves no different schema, decoder or version migration.

**Invalidation and limits.** Reconcile changes to the constant, method, return
representation or source/configuration pins. Only this actual replacement is
covered; the independent zero-return fault is not equivalent.

## Settlement proposal rejected

The actual `1081:41` OR-to-AND survivor is **not approved as equivalent**.
Earlier source/caller review inferred that the supplied operation must match
its sole pending reservation. Fresh independent implementation review challenged
that interpretation: the helper's own documented state preconditions do not
explicitly exclude pending checked A with a distinct supplied checked B.
Those valid domain objects distinguish the predicates. Current public callers
pass matching operations, so this is no demonstrated public-path defect.

The corrective control must establish pending A through checked construction and
actual internal capacity/reservation methods, call settlement with B, and require
its existing uncertain/fenced refusal. A matching-operation positive case must
still commit. This is actual private-boundary test evidence, not an exclusion,
unchecked state fabrication or a narrower precondition invented for the score.
The schema-only catalog must reject settlement both alone and beside the schema
record. The original survivor remains visible until a newly qualified campaign
observes its disposition.


## Current-source review: same-owner persistence retry — 4 December 2026

**Independent exact-source catalog review approved.** The historical review, old descriptors,
rejection and campaign limitations above remain historical and unchanged. This
appendix binds two exact current-source records reviewed by
`journal_known_persistence_plan_review`; only a subsequent exact actual miss
can receive exclusion and neither record grants kill or execution credit.

Current Rust SHA-256: `20541e49e53d636c37afb7f75601882b24fbf72b5fc9fe533541a9008e834a94`. Actual enumeration:
`analysis-journal-known-listing-c17qy8kd/raw/verification.json`, 114 descriptors,
canonical descriptor-map SHA-256
`51300a007c8b3f5b13c8dd099391d11bc0320faf8af2dbd59fd8bdee71583ac3`.
Enumeration supplies identities, not a mutation campaign or actual misses. Only
a subsequently observed exact `MissedMutant` may receive an approved equivalent
disposition; neither record adds kills or excuses another unresolved variant.

The current schema proposal retains JOURNAL-E-SCHEMA-ONE and its constant-return
argument above. Its new exact descriptor and diff pins are:

- Descriptor: `1d9f897da806956f0a73772fb6394b696a89e3b7786d6ba7ddf0e49318e216ec`.
- Diff: `cb3c041be8d3217ec38d4a93dde35e7528b2f97622a0bc9a16f508f7ce775389`.
- Name: `crates/windows-platform/src/clock_journal.rs:454:9: replace JournalHeader::schema_version -> u32 with 1`.

## JOURNAL-E-POSTWRITE-SETTLE

**Reviewed boundary and domain.** This is solely the post-storage-success
predicate in `persist_known_outcome`, not the pre-write operation/outcome guard
in `settlement_record_count` and not the rejected historical `settle` predicate.
The receiving helper now enforces the matching unresolved tail and reserved-slot
relationship before calling storage, even for mismatched checked private inputs.
That enforcement is part of this helper itself, rather than an inferred caller
precondition.

Exact name: `crates/windows-platform/src/clock_journal.rs:1180:41: replace || with && in JournalOwner<S, B>::persist_known_outcome`.
Descriptor SHA-256: `a115ada0eb55fc276b9444027013ec75b8db00ceac04f9900d43579ec5c5bc3f`.
Rendered diff SHA-256: `6df7cfcad73f321398925d8fce8bcd4ee80cd40ef11df0d27cd06099a3628942`.

**Argument and counterexample search.** Mismatched checked A/B and an already
terminal entry are refused before writing. Reservation/fence/slot failures exit
before storage. Returned NoWrite, uncertainty and unwind never reach this
post-write predicate. On returned Ok, synchronous exclusive owner borrowing and
private entries prevent any admitted, defined storage callback from changing
the checked entry. Both operands are consequently false. Comparisons and
Option::is_some are total and pure; evaluating the second operand under AND or
OR changes no error, return, state, effect, authority, charge or lifecycle fact.
A storage implementation lying about durability violates its declared contract
and is no admitted counterexample; separate storage qualification remains open.

**Invalidation.** Reconcile any change to the pre-write enforcement, entry
visibility/mutation paths, borrow/callback contract, storage result semantics,
operand purity, source, exact descriptor/diff or dependency/configuration pins.
The current pre-write OR-to-AND at 1129:41 is deliberately outside this proposal;
its mismatched-operation witness remains non-equivalent. The historical 1081:41
rejection is not revoked. The exact source/descriptors/diffs were independently approved by
`journal_known_persistence_plan_review`. No current campaign result, metric
score or native qualification is claimed by this catalog review.


## JOURNAL-E-SCHEMA-ONE-C168

**Current source-only review — 21 December 2026, C174/C186.** The preceding
8,019 bytes retain the exact historical review (`ac5b9fdd070d76cfd0911375534388d7f32736f719c39f7742958f93401384da`).
Neither historical catalog entry applies to the current source. This section
records independent reviewer `c186_catalog_plan`'s current, schema-only
review and fixes the exact descriptor eligible for a future recorded miss.
The active policy remains empty and the campaign has not been admitted.

- Source: `crates/windows-platform/src/clock_journal.rs`, SHA-256
  `4a0c8d75a81af774e62663b5bb2f91cbb741ec09071b6b4d27ae474c838ca773`.
- Actual C168 enumeration: 127 unique descriptors, canonical descriptor-map
  SHA-256 `7736ed7795bdec777322a067375e0019cfaaeace14cf2c2661cdc2eabe3d8a37`.
- Exact mutation: `crates/windows-platform/src/clock_journal.rs:471:9: replace JournalHeader::schema_version -> u32 with 1`.
- Descriptor SHA-256 `30849e6129040366af8efec3cdae301d25452378ae7f1688ccf911f8608868ab`;
  rendered diff SHA-256 `67b943b08d051ffb1ab581eba6100bca806984cb851fd49fe8a4ec3ecdfc22a0`.
- The existing journal metric policy binds the current workspace, target/feature,
  dependency and tool configuration. The current reviewed lockfile SHA-256 is
  `37c46405bd0d2d7dec6c8e563b208972b178706280b04a0e29ab49778bee4db9`.
  The code-owned catalogue pins the matching original semantic inputs.

**Boundary, domain and argument.** The public checked header constructor does
not accept a schema value. The `const fn schema_version(self) -> u32` consumes
its value and returns the immutable `SCHEMA_VERSION: u32 = 1`; it reads no
header property. Every admitted header, and every legitimate caller of the
getter, obtains the same typed integer under the literal replacement. Both
expressions are total and have no allocation, failure, state transition,
external effect or authority change. Literal zero (the distinct generated
neighbor) changes the result. No caller-domain restriction is needed for the
literal-one argument. A different schema constant, getter, representation,
reviewed semantic dependency or generated fault invalidates this admission.

**Non-equivalent neighbors.** The old post-write settlement conjunction does
not apply to the current `acknowledge_outcome` boundary. A matching operation
with a resolved outcome and an unresolved different checked operation both
must fail under the existing disjunction. The current conjunction changes
that behavior. C178 exercised the actual private settlement control and C180
observed its directed failure with the current acknowledgment substitution.
The separate reservation-count replacement and literal-zero schema descriptor
receive no equivalence admission. All required ordinary, uncovered-function,
critical-file and native gates remain assigned to their original owners.

The independent source review examined the current original method, constructor
and uses, complete actual C168 descriptors, and their original/context diffs.
This is a source-bound equivalence argument, with no generated mutant execution
or score. Only a subsequent actual, exactly matched `MissedMutant` under the
complete admitted campaign can receive the equivalent disposition. A caught,
unviable, timed-out, missing or different result cannot receive it. The 95%
per-file, zero-unresolved and independent ungenerated-behavior obligations remain.
