# Engine functional correctness evidence at 595ac2ef

This compact, non-executing receipt preserves selected original results from
two investigation passes on **595ac2ef2ebe4d37368941ed8e4b0ea566f02970**.
Five disjoint controlled Linux selections passed **50 distinct Engine test
identities**. Eight CodeQL runs addressed four bounded local questions,
including a broken-selector control for each. No new product defect was
validated in the examined slices.

The tested product and guidance were both `595ac2ef`.
[Revision provenance](revision-provenance.json) distinguishes them from the
later publication base and guidance at `3574f3a7`. Preservation supplies no
renewed qualification for current main. The
[owning handoff](../../../tasks/codeql-cloud-handoff.md#engine-functional-correctness-evidence-at-595ac2ef)
retains current routing and execution prerequisites.

## Analyzer observations and missing transfers

| Query | Full rows | Observed scope |
| --- | ---: | --- |
| [QualityRoles](results/QualityRoles/decode.json) | 13 | Nine local same-value forwarding pairs and four cross-role absences. |
| [BrokenQualityRoles](results/BrokenQualityRoles/decode.json) | 9 | Omits exactly four required compute-quality roles. |
| [CleanupRoles](results/CleanupRoles/decode.json) | 5 | Primary/stop/invalidation parameters reach their corresponding result-method receiver sites. |
| [BrokenCleanupRoles](results/BrokenCleanupRoles/decode.json) | 3 | Omits both invalidation receiver roles. |
| [SessionFailureVeto](results/SessionFailureVeto/decode.json) | 1 | Parameter leaves form `((flag1||flag2)||flag3)`; lexical then block returns `Retired`. |
| [BrokenSessionFailureVeto](results/BrokenSessionFailureVeto/decode.json) | 0 | Dropping the invalidation selector prevents completing the required tree. |
| [PolicyIntervalRoles](results/PolicyIntervalRoles/decode.json) | 6 | Two resolved field roles, three local operand pairs and one cross-role absence. |
| [BrokenPolicyIntervalRoles](results/BrokenPolicyIntervalRoles/decode.json) | 5 | Requiring `Record.floor` omits exactly the control-argument role. |

The broken selectors fail their corresponding healthy expectations.
[Original comparisons](records/initial-query-comparison.json) and
[continuation comparisons](records/continuation-query-comparison.json) retain
that distinction. Raw BQRS, metadata, full decodes, original command logs and
query digests accompany every row above. [Literal transcripts](query-transcripts.json)
are inert data; no active query/model or recurring CI rule is added.

These are **not decoded cross-call paths**. The quality query matches caller
arguments separately within each function; it does not show an
argument-to-callee-parameter or return-to-use transfer. A linked projection
and resolved helper identity do not close that gap. Source and selected
consumer assertions address particular compositions while the requested
static trace across calls remains partial. No SARIF/path output was produced.

Cleanup results stop at method receivers, leaving named aggregate fields,
branch truth and actual reaping to separate observations. The session query
checks an AST/lexical shape, not CFG dominance or every return. The interval
query alone does not establish the loop's record association, saturated return
or atomic mutation. Neither local absence control is a whole-system absence claim.

The source-only projection uses CLI **2.27.3**, Rust library **0.2.24** and the
Rust **1.101.0** sysroot. Engine, ntp-wire and time-domain library roots have
two local dependency edges, Linux configuration, and no test or optional cfg.
[Diagnostics](records/extraction-scope.json) retain 18 failed macro-expansion
sites across five Engine files and 82 copied module files outside the graph.
Archive file counts are not semantic coverage. Third-party bodies, macros,
optional/native routes and the historical Rc/Arc classifier gap remain open.

## Executed consumer observations

The [test index](test-identities.json) binds five exact selections to their
original raw JUnit files and external discovery/execution members.

| Selection | Features | Passed | Discovered | Filtered |
| --- | --- | ---: | ---: | ---: |
| [Initial](tests/initial/junit.xml) | Default | 16 | 356 | 340 |
| [UDP integration](tests/integration/junit.xml) | Default | 3 | 356 | 353 |
| [Protected history](tests/protected/junit.xml) | KE prototype | 8 | 893 | 885 |
| [Continuation](tests/continuation/junit.xml) | Default | 17 | 356 | 339 |
| [Catalogue](tests/catalogue/junit.xml) | KE prototype | 6 | 893 | 887 |

All selected cases passed without selected skips or failure/error elements.
Filtered cases receive no execution credit. Iterations within a test do not
increase the 50-identity count.

- Quality cases distinguish exact RTT conversion before cancellation, signed
  intervals, strict/inclusive thresholds, refusal precedence, zero RTT and
  gradual underflow. Three public UDP cases reconstruct actual captures,
  source ownership, phase/reference and original age independently.
- Completed-error masks preserve distinct primary/stop/invalidation causes.
  Those injected errors do not induce simultaneous OS faults. Separate tests
  observe actual timer retirement before runtime destruction and Linux endpoint
  reuse at the next setup boundary. The pilot completion chronology case uses
  synthetic timestamps and no socket.
- Session cases exercise actual unused/forgotten guards, entered-runtime
  refusal, structural contradictions, a synthetic started-guard unwind, and
  public Stop/invalidation checkpoints. Separate classifier cases cover the
  terminal/failure/coherence matrix.
- Source policy cases distinguish each record's own interval, cap probes,
  reservation no-debit overflow versus received-control restrictions, exact
  send-floor neighbors, a late competing floor, current replies before the
  next-send floor, independent epoch re-enable and source-local configuration
  exhaustion. None supplies physical/native timing qualification.
- Protected cases cover original pair openers, expiry/clock changes without
  relaxing path policy, mapping reissue/currentness and fixed catalogue quorum.
  Catalogue ordering restores original labels/principal position; later
  accounting/handoff readings remain on the original chart, and a consumed
  simulated movement stays spent after late acknowledgement.

The paired `mixed_series_capture_refusal_precedes_retained_healthy_facts_if_profiled`
case has `Stopped`, a slot's `CaptureOrder`, and all three failure flags false.
With a profile it classifies `Unavailable(Capture(CaptureOrder))` and `Retired`;
without a profile it classifies `Unavailable(NoProfile)` and `Idle`, returning
before inspecting the slot. It does **not** attempt another preparation under
that same capture-fault condition. Public checkpoint tests exercise later
reuse/retirement under their own different Stop/invalidation conditions; they
cannot supply that missing paired next-operation observation.

All protected mapping/clock suppliers and correction acknowledgements here
are controlled test/simulation inputs. These observations establish no
production source independence, calibrated mapping/error, ordinary Windows
trust, native clock actuation, AFD/worker teardown or release qualification.

## Original failures, corrections and export

The first session table expectation failed: it expected the qualified path
`SessionState::Retired` and return line 476. The pinned `Path.getText()` emits
only `Retired`, and the query selects the `if` line 475.
[Original](records/continuation-original-expectations.json),
[corrected](records/continuation-corrected-expectations.json) and
[structured mismatch](records/session-expectation-first-mismatch.json) remain
separate. Independent API/source review justified that output-only correction.
No separate original comparison-process traceback was retained.

[Arithmetic transcripts](arithmetic-transcripts.json) preserve the first
harness and corrected harness. The first entered full frequency width 1/32
as half-width; changing that input to 1/64 preserved the original expected
29/512 and 19/512. The failed script and contemporaneous prose survive, but
its original raw traceback/process result was not saved. Export-only replay
of that script is a new execution, not recovery of missing original bytes.

The [Roughtime portable preflight](records/roughtime-portable-preflight.log)
failed before discovery or product execution: the general verifier admits
Roughtime profiles only in its dependency lane. A separate fixed 110-case
GNU coverage lane exists, but this host lacked its admitted installation
pointer, required toolchain directory and cargo-llvm-cov. The
[readiness record](records/roughtime-readiness.json) is a capability gap,
not an Engine defect or an executed/skipped test. No profile, roster, tool
pin or admission guard was changed to evade refusal.

[Export identity](export.json) records the **25,359,445-byte** owner-delivered
ZIP with SHA-256
`406ab08bd1d7c5a316e892c5785140f46ae5d75be4e0781481c3da9eabdacf46`.
It contains 1,547 files, all 179 originals unchanged, the 1,298-file scoped
source snapshot, full logs/runners/oracles, projection source/configuration,
portable reproduction instructions and a read-only verifier. The ZIP remains
external; this receipt is not a download endpoint. [Original-copy mappings](original-copies.json)
bind every selected raw file to its exact archive member; `SHA256SUMS` binds
this compact receipt.

Export-only checks passed archive membership/CRC, relocated offline
verification and arithmetic replay. The pinned redacted secret scan retained
69 generic-rule findings; all were independently recomputed public SHA-256
file fingerprints, including 11 excluded public index-cache preimages. No
credential or scanner suppression was added. These preservation/export checks
add no product test identities or current publication qualification.

Current section 7 routing and all supplier/withdrawal, native, full-workspace,
coverage/mutation, formal, hosted, package and release prerequisites retain
their owners. The static cross-call trace and Roughtime behavioral continuation
remain incomplete in this receipt.
