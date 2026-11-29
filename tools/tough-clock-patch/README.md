# Tough verification-time patch

**Status — 29 November 2026:** source candidate and regression source prepared;
Rust compilation and behavioral qualification remain open. This bundle implements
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

| Control | Expected observation; not an executed result |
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

The following are **pending commands**, to run only after admitting the pinned
toolchain, exact offline dependency inputs and bounded execution environment:

```sh
cargo fmt -p tough -- --check
cargo test --frozen -p tough --lib strict_expiration_boundary_for_each_metadata_role
cargo test --frozen -p tough --test verification_time
cargo clippy --frozen -p tough --lib --test verification_time -- -D warnings
```

Then run the relevant existing upstream signature, version rollback, delegation,
root rotation, persistence and target/cache regressions in the admitted feature
configuration. Preserve actual failures and valid neighboring controls. Compiler
success alone does not qualify the security behavior or Windows integration.

**Checks actually performed on this source candidate:** exact retrieved Git-blob
identity checks; patch application check; application to an isolated source copy
with byte-for-byte candidate comparison; reverse-application check and source
restoration; whitespace checks; source inspection of the time-selection and
expiry paths. These are data/static checks, not Rust execution.

**Execution limits:** this workspace has no available `cargo` or `rustc` in the
checked conventional locations. A bounded sandbox probe using only trusted
`/usr/bin/true` failed during network-namespace setup with `Operation not permitted`.
No Tough code, build script, test or repository-provided script was executed.
Formatting, compiler, Clippy, behavioral, coverage/mutation and native Windows
results therefore remain unrun. No toolchain/dependency installation or weaker
execution environment was used to obtain a result.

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
