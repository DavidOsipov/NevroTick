# Historical phase-step equivalence reader inputs

The original 10 immutable source fixtures preserve the exact preimages used by the
existing phase-step mutation-diff and review recognizers. They are inert reader
test data, not executed compiler or mutation results, proof evidence, or current
product qualification.

Captured verbatim from repository commit
`1cd8ac2be0be719f87364140bc6b4bc670e58875`, all source hashes match the
unchanged `PHASE_STEP_EQUIVALENCE_REVIEWS` catalog. The `.txt` suffix marks inert
fixtures; original paths, byte offsets, line positions, copyright and licence
notices remain intact. Combined fixture payload: 406,593 bytes.

The test setup uses the existing bounded descriptor-based reader and verifies
each source against its historical catalog hash. CI needs no Git history,
network, compiler, private report or previously built artifact to read them.
The synthetic current nine-owner reader tests also reuse the exact
`time-domain/src/lib.rs` preimage for their product-only dependency binding.
The actual runtime admission function still rejects current changed source
against these historical reviews, even with its outer candidate rebound.
These original fixtures change neither their retained runtime catalog nor
campaign admission.

## Retained regression modules

`regression-fdc2fce3.rs.txt` is the exact `crates/time-core/src/regression.rs`
from commit `64a5aaaa81c6347a4153df3c75c77392ba4086bb`, SHA-256
`fdc2fce3b2f5c98238c5be80a0d0a7f43cc02f678c69581857e4f310c75cc56d`.
It preserves the separate four-review automatic fixture after the current
module gains the prepared adaptive-append re-export. The original ten source
files and their hashes remain unchanged.

`regression-79a86b00.rs.txt` preserves the same path from commit
`ad9b29b6ab29f2b40cae53e2e65614918d2857ab`, SHA-256
`79a86b00b991307ecd719df66be3721372875f0bbddba46d17c17746ca4e5c1d`.
Thirteen of the 22 nine-owner reviews depend on these exact bytes.
The live module now shares the run helpers with the conditioned fit.

The nine-owner tests require the admission reader to reject both the
earlier four-review bytes and the changed live module, even when the
outer candidate identity is updated. Neither fixture grants a mutation
exclusion, execution credit or authority to start a new campaign.

## Phase and Step inputs shared by two review families

The four automatic reviews and the 22 nine-owner reviews both depend on
these exact files from commit `1b52ee4f7d3ff232aaac2ddd1b38fb17f3fce736`.
Their earlier counterparts in the `crates/` fixture tree have different
bytes. These inert copies preserve the original licence notices and line
positions for both review families.

| Source under `crates/time-core/src/reference_input/rate_delivery/` | Fixture | SHA-256 |
| --- | --- | --- |
| `phase_plan.rs` | `phase_plan-06e86faf.rs.txt` | `06e86faf562e874c8c5d9170242f79ead9ddb4481733b7784cee4011fe1e78a9` |
| `phase_plan/step.rs` | `step-48121db9.rs.txt` | `48121db9e5ea85e0518cd9ce7313538049eb30fad3e74daa95ba4b96529da694` |

Only the synthetic equivalence tests use these files. The reader still
checks each review against its exact source and dependencies. Changes to
either live file require fresh review before any exclusions can apply.

`automatic-541bab83.rs.txt` retains `crates/time-core/src/reference_input/rate_delivery/phase_plan/automatic.rs`
from `c8e7f38456e5ef430de7cdb0577cce47f66abf1a` for the exact historical reader controls.
SHA-256 `541bab83496bd5cb36378766228b324e0a9f7bf35d865447960b16d47b535faf`.

## Projection and frequency inputs

These inert files preserve the exact Core sources from
`fb197861e47150907f26be006fa254216eb370ef`. Both automatic and nine-owner
reviews use the projection. The nine-owner reviews also use the rate
delivery module as a dependency and the roundoff module as a mutation subject.

| Source under `crates/time-core/src/` | Fixture | SHA-256 |
| --- | --- | --- |
| `regression/projection.rs` | `projection-cb5af00a.rs.txt` | `cb5af00a9dfb731b5d2b95fd2cd69f6e08b856097948e5b1c3719a6ee9b23dc5` |
| `reference_input/rate_delivery.rs` | `rate_delivery-517a9d3d.rs.txt` | `517a9d3d91af14eabb02efc1f6621a246447fe8df2b232b6e8e23d746281c407` |
| `reference_input/rate_delivery/frequency_prior.rs` | [Existing baseline feedback fixture](../baseline-feedback/crates/time-core/src/reference_input/rate_delivery/frequency_prior.rs.txt) | `81810b88c2e856e8bcd861a53b775deee2d479f7ed494281659ed70dffd536c7` |
| `regression/chart/roundoff/frequency_prior.rs` | `roundoff-frequency_prior-9bef563f.rs.txt` | `9bef563fe624d0b43eb8a546a59b1567a40264a36d52c433e35e3117829528f8` |

Each reader must refuse a substitution of the changed live input even
after the candidate hashes are recomputed. Restoring the reviewed bytes
must restore admission in the synthetic case.
