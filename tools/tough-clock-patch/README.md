# Tough verification-time patch

**Status — 30 November 2026:** the pinned patch applied in an isolated upstream
checkout, and its selected Rust controls passed. Strict Clippy and the broader
upstream suite remain incomplete. This bundle implements
the bounded direction accepted in [OD-05 §7.12](../../docs/nevrotick-owner-decisions.md#712-tough-verification-time-patch--29-november-2026).
It is outside the product Cargo graph and does not enable an updater.

## Pinned source and contents

The patch applies to [awslabs/tough at
`98d8eb8b2ce63515d9b4981c938ef6453c5b5771`](https://github.com/awslabs/tough/tree/98d8eb8b2ce63515d9b4981c938ef6453c5b5771),
whose `tough/Cargo.toml` declares **0.24.0**. The commit is the authority for
application; a package version alone is not an equivalent source pin.

- [tough-0.24.0-clock.patch](tough-0.24.0-clock.patch) changes `tough/src/lib.rs`
  and adds `tough/tests/verification_time.rs`. It contains actual Rust changes and
  tests, not a proposed diff outline.
- [UPSTREAM-SOURCE.json](UPSTREAM-SOURCE.json) records the immutable revision,
  retrieved file identities, before/after source hashes and exact patch hash.
- [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE) retain upstream
  terms. The modified Rust source retains upstream notices; additions are
  provided under the same `MIT OR Apache-2.0` choice. These terms apply to this
  upstream patch and do not relicense the rest of NevroTick.

## Behavior and caller contract

The additive API is `RepositoryLoader::verification_time(jiff::Timestamp)`.
Its private optional value defaults to `None` and is copied into the loaded
`Repository` and its clones. There is no mutable clock callback or setter on an
already loaded repository.

| Mode | Metadata verification | Target reads and saved clock |
| --- | --- | --- |
| Default, no supplied value | Existing `Datastore::system_time()` path | Reads sample/check/persist system time as before; a backward system-time observation can still be refused. |
| Explicit point `U` | One fixed point for the workflow, including the existing root, timestamp, snapshot, targets and delegated-role expiry paths | Reuses the same point for `read_target`, and therefore `save_target` and target caching. Does not read, compare, write, clear or advance `latest_known_time.json`. |

The default remains `ExpirationEnforcement::Safe`. The patch preserves signature
checks, metadata version rollback checks, protocol-ordered persistence, sequential
root rotation and target hashing. It does not replace Tough's datastore or repair
its wider protected-storage/concurrency integration.

**Intentional boundary correction:** the common metadata expiry guard changes
from `update_start <= expires` to `update_start < expires`. Its existing TUF
comment already requires expiry to be higher than the fixed workflow start, and
`read_target` already used strict comparison. Equality is now refused in both
default and explicit modes. The default clock mechanism is retained; this equality
behavior is deliberately changed.

NevroTick's caller must establish a currently admissible independent UTC interval
`[L,U]` and capture `U` for this TUF workflow. Tough cannot authenticate that
provenance. A fresh narrower interval may have `U₂ < U₁`; an upper uncertainty
bound is not a historical lower clock floor. Do not persist `U` in the wall-time
file, compare it with an old upper bound, or reset trusted metadata to recover.
Any separately required protected lower-floor policy remains with its existing
owner; this API supplies no such policy.

The fixed workflow time is separate from the finite effect-admission lease.
Recheck authority and freshness at the installation effect. Suspend, reboot,
invalidating evidence/generation changes, or excessive duration requires
discarding the workflow and loading a fresh one with newly admitted evidence.
This method changes neither the OS clock nor Windows certificate validation time.
See [architecture §19.8.3](../../docs/windows-time-architecture.md#1983-trustworthy-time-and-client-admission)
for the canonical time/lease contract.

`read_target().await` can return a stream before its digest is checked. Consume
the entire stream successfully before using bytes, and refuse any terminal error.
Tough bounds the stream by the signed maximum size; NevroTick still owns exact
final-length verification and protected custody of the bytes installed.

## Regression source

The patch adds nine filesystem-based integration tests and one unit test. No test
changes the host clock or contacts a public service.

| Control | Expected observation |
| --- | --- |
| Explicit time, absent clock file | Load and fully drained target succeed; normal metadata persists; no clock file appears. |
| Explicit time, future saved clock | Clone, target read, save and cache succeed; the existing clock-file bytes are unchanged. |
| Two workflows with `U₂ < U₁` | Both succeed using one datastore; authenticated timestamp progress remains; no upper bound is persisted as a clock floor. |
| Default loader, future saved clock | `SystemTimeSteppedBackward`; saved bytes unchanged. |
| Default target read after a future clock file is introduced | The read still refuses backward system time. This control, like upstream default-clock tests, requires the host UTC date before the fixture's 2030 expiry. |
| Explicit time and expired timestamp | `ExpiredMetadata` for the timestamp role; clock file unchanged and rejected timestamp not persisted. Valid earlier root progress need not roll back. |
| Expiry boundary | A full workflow succeeds one nanosecond before expiry; equality and one nanosecond after refuse at the root. A separate unit test directly exercises strict boundaries for root, timestamp, snapshot, targets and delegated-targets objects. This is not full integration branch coverage for every downstream role. |
| Sequential root rotation | An expired initial root can rotate to its valid, correctly signed successor under the existing protocol. |
| Target integrity | Correct bytes drain successfully; same-length alteration, truncation and oversize fail during consumption and cannot produce a successfully saved target. Restored correct bytes succeed. |

The tests reuse upstream signed fixtures without modifying signatures or weakening
expiration enforcement. Existing upstream signature/version/persistence tests
remain necessary in the later admitted qualification lane.

## Application and qualification

Use a clean, isolated checkout at the exact upstream revision. First verify its
identity and the patch/source hashes in the manifest. From that checkout, with
`/path/to/nevrotick` replaced by the actual NevroTick checkout:

```sh
git apply --check --whitespace=error-all /path/to/nevrotick/tools/tough-clock-patch/tough-0.24.0-clock.patch
git apply /path/to/nevrotick/tools/tough-clock-patch/tough-0.24.0-clock.patch
git diff --check
```

The selected check recipe uses the pinned toolchain, exact offline dependency
inputs and a bounded execution environment:

```sh
cargo fmt -p tough -- --check
cargo test --frozen -p tough --lib strict_expiration_boundary_for_each_metadata_role
cargo test --frozen -p tough --test verification_time
cargo clippy --frozen -p tough --lib --test verification_time -- -D warnings
```

The 30 November isolated checkout matched upstream commit
`98d8eb8b2ce63515d9b4981c938ef6453c5b5771`, tree
`2eb4bd2fc529460a9f0e021dae88861a3632e1a9`, and upstream lockfile SHA-256
`4614aae895dc084dc1abb34a13f3322f60456108a3abf529f52af246f6b5bfdb`.
Patch SHA-256 was
`bcdfd2712ac1869e3b943f04728182cff7b8ee6587d9c0c9e6addd855b9bfee3`.
With Rust 1.100.0 and frozen offline dependencies, patch application,
`git diff --check`, and `cargo fmt -p tough -- --check` passed. The selected
library boundary test passed **1/1** and the `verification_time` integration
suite passed **9/9**, with no ignored, failed or skipped cases. Their raw logs
under `/mnt/d/NevroTick-tough-98d8-20261130/` have SHA-256 values
`644f14ba13f77aa3a7c5a8705aa042245763eeaa215aed1a2192eb06eef85713`
for `unit.raw` and
`9988a25cc897e4ef0680695695df9c5d4a20ac34c7345cb29638d24a5286e088`
for `integration.raw`.

Strict Clippy stopped on four diagnostics in statements unchanged from the
pinned upstream source, including the two unchanged statements shifted in
`lib.rs` by the patch. The Clippy log `clippy.raw` hashes to
`1ccbd7e3a73cabacc41d3de7d1cec8b176c876a002bd69a9accb847ce9d8bfcb`.
The broader `cargo test --frozen -j 2 -p tough` run stopped during compilation
without a test result. Its retained `upstream-all.raw` hashes to
`52d8524fb41262f6cbb368473958b95a54ff71c3227e896f40c759586f35f39f`.
Strict lint and broader upstream regression gates remain incomplete.

Then run the relevant existing upstream signature, version rollback, delegation,
root rotation, persistence and target/cache regressions in the admitted feature
configuration. Preserve actual failures and valid neighboring controls. Compiler
success alone does not qualify the security behavior or Windows integration.

**29 November source-only checks:** exact retrieved Git-blob
identity checks; patch application check; application to an isolated source copy
with byte-for-byte candidate comparison; reverse-application check and source
restoration; whitespace checks; source inspection of the time-selection and
expiry paths. These are data/static checks, not Rust execution.

**29 November execution limit:** the earlier source-only checkout had no
available Cargo toolchain in the checked locations, and its namespace probe
failed. The 30 November isolated checkpoint above supersedes its unrun status
for the selected Rust controls. Product graph, updater integration, coverage,
mutation and native Windows results remain open.

## Integration and maintenance

The existing [item-7 task](../../tasks/development-backlog.md) and
[updater assessment §12.5](../../docs/windows-time-update-assessment.md#125-tough-source-patch--29-november-2026)
own the remaining work. Mandatory Tokio, AWS-LC and Rustls dependencies still need
an admissible process/crypto/runtime arrangement. Protected persistence and
cross-process coordination, publisher/client interoperability, the independent
maintenance UTC issuer, Windows trust, complete-MSIX deployment and surviving
recovery remain open. No Roughtime maintenance-source profile is selected here.

For every upstream update, inspect changes to loader/target clock selection,
all expiry propagation, datastore progress/locking, root rotation, stream
completion and the complete dependency graph. Rebase deliberately, update the
manifest and patch identities, and rerun affected regression and review gates.
A clean textual application alone is insufficient. Remove the local patch only
after an upstream equivalent is independently checked against these requirements.
No upstream issue or pull request has been submitted by this change.
