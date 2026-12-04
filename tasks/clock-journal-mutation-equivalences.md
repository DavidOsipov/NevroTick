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
