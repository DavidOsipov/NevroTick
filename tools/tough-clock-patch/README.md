# Tough verification-time patch

**Status — 22 December 2026:** the isolated Linux default-feature upstream suite
passed all 89 active cases, with one retained upstream ignore. Strict selected
and all-targets Clippy both passed. This bundle implements
the bounded direction accepted in [OD-05 §7.12](../../docs/nevrotick-owner-decisions.md#712-tough-verification-time-patch--29-november-2026).
It is outside the product Cargo graph and does not enable an updater.

## Pinned source and contents

The patch applies to [awslabs/tough at
`98d8eb8b2ce63515d9b4981c938ef6453c5b5771`](https://github.com/awslabs/tough/tree/98d8eb8b2ce63515d9b4981c938ef6453c5b5771),
whose `tough/Cargo.toml` declares **0.24.0**. The commit is the authority for
application; a package version alone is not an equivalent source pin.

- [tough-0.24.0-clock.patch](tough-0.24.0-clock.patch) changes `tough/src/lib.rs`
  and adds `tough/tests/verification_time.rs`. It also retains the small lint
  compatibility changes in `tough/src/transport.rs`, `tough/tests/transport.rs`
  and `tough/src/schema/verify.rs` described below.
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

The pinned Rust 1.100 lint compatibility changes remove two redundant borrows
from delegated-role filename formatting and the unused asynchronous disabled-HTTP
helper. The disabled HTTP/HTTPS arm retains the original transport error kind,
URL and cause. The feature-enabled helper remains unchanged. Concrete test
errors are boxed in the three private test helpers while preserving variant
checks. The existing ignored signature-only expiry test has an explicit reason.
The manifest and dependency graph are unchanged by these edits.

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

The patch adds ten filesystem-based integration tests and one unit test. No test
changes the host clock or contacts a public service.

| Control | Expected observation |
| --- | --- |
| Explicit time, absent clock file | Load and fully drained target succeed; normal metadata persists; no clock file appears. |
| Explicit time, future saved clock | Clone, target read, save and cache succeed; the existing clock-file bytes are unchanged. |
| Two workflows with `U₂ < U₁` | Both succeed using one datastore; authenticated timestamp progress remains; no upper bound is persisted as a clock floor. |
| Retained metadata version at lower `U` | The older version is healthy in a fresh datastore. An established newer version refuses the older version with `OlderMetadata` for timestamp; retained metadata and saved clock bytes stay unchanged. The current version also loads at the lower `U`. |
| Disabled HTTP and HTTPS transport | Both synthetic URLs produce the original `UnsupportedUrlScheme` kind, exact URL and disabled-feature cause. The upstream FTP refusal and local-file success remain. |
| Default loader, future saved clock | `SystemTimeSteppedBackward`; saved bytes unchanged. |
| Default target read after a future clock file is introduced | The read still refuses backward system time. This control, like upstream default-clock tests, requires the host UTC date before the fixture's 2030 expiry. |
| Explicit time and expired timestamp | `ExpiredMetadata` for the timestamp role; clock file unchanged and rejected timestamp not persisted. Valid earlier root progress need not roll back. |
| Expiry boundary | A full workflow succeeds one nanosecond before expiry; equality and one nanosecond after refuse at the root. A separate unit test directly exercises strict boundaries for root, timestamp, snapshot, targets and delegated-targets objects. This is not full integration branch coverage for every downstream role. |
| Sequential root rotation | An expired initial root can rotate to its valid, correctly signed successor under the existing protocol. |
| Target integrity | Correct bytes drain successfully; same-length alteration, truncation and oversize fail during consumption and cannot produce a successfully saved target. Restored correct bytes succeed. |

The tests use upstream signed fixtures. The retained-version case creates local
metadata using the upstream fixture-only signer. Expiry, verification and
persistence remain active. Complete upstream regression qualification remains open.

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
cargo test --frozen --offline -p tough --lib strict_expiration_boundary_for_each_metadata_role
cargo test --frozen --offline -p tough --lib schema::verify::tests
cargo test --frozen --offline -p tough --test verification_time
cargo test --frozen --offline -p tough --test interop --test raw_metadata_verification --test rotated_root --test repo_cache
cargo clippy --frozen --offline -p tough --lib --test verification_time -- -D warnings
cargo test --frozen --offline -p tough --target x86_64-unknown-linux-gnu --jobs 2 -- --test-threads=1
cargo clippy --frozen --offline -p tough --target x86_64-unknown-linux-gnu --jobs 2 --all-targets -- -D warnings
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
Those two checks remained incomplete at that checkpoint.

**22 December isolated checkpoint (C283–C286):** the original patch passed 28
active cases: schema verification 6, strict expiry 1, verification-time 9,
interop 3, raw metadata 2, root rotation 1 and cache 6. One existing upstream
expiry test remained explicitly ignored. After the test-only addition, all ten
verification-time cases passed, including the retained-version refusal and its
healthy controls. The library patch is byte-identical to the earlier one. The
refined patch, exact 396-archive input and raw result digests are in the
[manifest](UPSTREAM-SOURCE.json). The test binary used Rust 1.100.0, Linux GNU,
default Tough features, disabled debug information and isolated offline execution.
An independent review verified the results and clean application/reversal.

**C288, 22 December:** the final 198-file candidate passed 89 active cases
(55 library, 32 integration and two doctests). All 90 discovered identities
match the execution record, including the original ignored signature-only
expiry test with its explicit reason. Selected and all-default-targets Clippy
exit zero with warnings denied. The Cargo manifest warning for `rustls` in the
default no-HTTP profile remains recorded. Both normal/build graph selections
were read without compiling optional features or changing the lockfile.

The [C288 record](../../tasks/development-backlog.md#c288-complete-the-default-tough-client-regression-and-lint-scope--22-december-2026)
and [manifest](UPSTREAM-SOURCE.json) bind the final patch, identical tested source
and raw results. [OD-05 §7.13](../../docs/nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026)
now permits qualification of the two narrow on-demand updater runtimes.
[OD-05 §7.14](../../docs/nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026)
holds this AWS-LC graph before GPL-2.0-only product linkage. Compatible crypto,
the exact role graphs, protected state, maintenance time, Windows integration
and release evidence remain due.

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

## Isolated verification client

[OD-05 §7.14](../../docs/nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026)
requires GPL-2.0-only updater additions. [tough-0.24.0-client.patch](tough-0.24.0-client.patch) builds on
the C288 time patch. The separate [offline caller](client/client.rs) uses a
current-thread runtime and the filesystem transport. It delivers a delegated
file from a preview cache to a second loader with a separate datastore. The
reader admits its own root and time, authenticates staged metadata and verifies
the target through completion. The fixtures supply the anchor and instants.

This profile selects only `rustcrypto-client`. The client uses
RustCrypto libraries for SHA-256 and Ed25519, P-256 and RSA-PSS verification. The original schema
selects the declared scheme, computes the canonical input and counts distinct
role signatures. The provider requires uncompressed P-256 points, DER signatures,
an RSA public key in the inclusive 2048–8192-bit range, and the exact algorithm
parameters. PEM input also requires the `PUBLIC KEY` label. The consumer lock excludes the
signing helpers, HTTP and the default publisher graph. The
combined client fork declares GPL-2.0-only. Upstream Tough and the time patch retain
their original terms, with the [MIT option](LICENSE-MIT) selected here. Carry
the pinned upstream notices and licence files forward.

[tough-0.24.0-history.patch](tough-0.24.0-history.patch) applies only to the isolated client.
It checks incoming and retained timestamp and snapshot records before map
conversion. It rejects ambiguous envelopes and duplicate decoded names, then
uses Tough's role parser and current root. Only an authenticated incoming role
that clears the existing version and expiry checks can replace its saved bytes.
The [restart test](../../tasks/development-backlog.md#c355-retain-an-authenticated-timestamp-advance--26-december-2026)
observes a saved version 2 after a snapshot digest failure. Two fresh loaders
refuse the signed version 1 before the mirror is restored.

Give each role a private directory and the current trusted root on restart.
Treat missing established state as a recovery event. The loader allows missing
files at initialization and after key rotation, so its caller must detect loss
and enforce exclusive ownership. The owner still needs crash-safe publication and recovery.

### Replay the client outside the product workspace

Use a fresh bounded directory outside every Git worktree. Set `repo` to the
absolute path to this checkout. Put the upstream revision below in `upstream/`.
Keep the test data intact and check the [manifest](UPSTREAM-SOURCE.json).

To reproduce the [C375 input inventory](#reproduce-the-c375-input-digest),
use a clean export without Git administration files. Prepare the signed
sample below and check the combined inputs before running either Cargo
command. Keep build output and the separately supplied Python TUF notices
outside that tree. Retain the upstream licence and notice files in the export.

`98d8eb8b2ce63515d9b4981c938ef6453c5b5771`.

Apply all three patches in order. Keep the upstream lock outside the
isolated copy. The outer consumer lock governs this replay.

```sh
bundle="$repo/tools/tough-clock-patch"
git -C upstream apply --check --whitespace=error-all "$bundle/tough-0.24.0-clock.patch"
git -C upstream apply "$bundle/tough-0.24.0-clock.patch"
git -C upstream apply --check --whitespace=error-all "$bundle/tough-0.24.0-client.patch"
git -C upstream apply "$bundle/tough-0.24.0-client.patch"
git -C upstream apply --check --whitespace=error-all "$bundle/tough-0.24.0-history.patch"
git -C upstream apply "$bundle/tough-0.24.0-history.patch"
mkdir .cargo
cp "$repo/.cargo/config.toml" .cargo/
cp "$bundle/client/Cargo.toml.in" Cargo.toml
cp "$bundle/client/Cargo.lock" .
git -C "$repo" show 9517b35da6503f37cc7e92e2f411280af7e1d954:tools/tough-clock-patch/client/client.rs > client.rs
cargo test --lib --offline --frozen --target x86_64-unknown-linux-gnu --jobs 4 -- --test-threads=1
cargo check --tests --offline --frozen --target x86_64-pc-windows-msvc --jobs 4
```

The 17 tests use the pinned compiler, both standard libraries and admitted,
age-checked, checksum-verified offline sources.
`exclude = ["upstream"]` keeps publisher tests outside the 152-package
consumer lock. Use this [manifest](client/Cargo.toml.in) with this
[lock](client/Cargo.lock) and no feature overrides. The original isolated
default results cover the clock patch alone.

[C347–C348](../../tasks/development-backlog.md#c348-reverify-an-offline-update-handoff--26-december-2026)
record the configured licence and build-script refusals. HTTP/TLS, the
publishing pipeline, maintenance UTC and protected state remain due before
product integration. Files saved by this exercise stay in a temporary tree.
The installer must independently enforce exact length and final-byte custody, and
renew current effect authority before deployment.

### Cross-check the signed Python TUF sample

Use the isolated client above and a separately pinned data checkout. Set
`sample` to `tests/repository_data/repository` at
[Python TUF revision 3720b235](https://github.com/theupdateframework/python-tuf/tree/3720b2358e3f263d20d3452080bab9edabd6b573/tests/repository_data/repository).
Keep its licence notices with the fixture. Copy only the seven listed
metadata files and one target into a fresh test directory. Check the
original bytes with the [eight digests](client/python-tuf.sha256)
before running the [integration test](client/tests/publisher.rs).
The current tree can carry a different delegated role.

```sh
set -eu
mkdir python-tuf python-tuf/metadata python-tuf/targets tests
for name in 1.root root timestamp snapshot targets role1 role2
do
    cp "$sample/metadata/$name.json" python-tuf/metadata/
done
cp "$sample/targets/file1.txt" python-tuf/targets/
(cd python-tuf && sha256sum --strict --check "$bundle/client/python-tuf.sha256")
cp "$bundle/client/tests/publisher.rs" tests/
cargo test --test publisher --offline --frozen --target x86_64-unknown-linux-gnu --jobs 4 -- --test-threads=1
cargo check --tests --offline --frozen --target x86_64-pc-windows-msvc --jobs 4
```

Both signed histories share the same keys and version numbers. Swapping
only the snapshots must fail at the signed length or digest. After repairing just the remote
snapshot, a fresh loader reopens the same datastore.
The two integration cases also check the direct file and the root expiry boundary. This sample
does not qualify a running publisher, the actual MSIX or its trust chain.

### Reproduce the C375 input digest

The [212-path manifest](client/c375-inputs.sha256) lists the 199 patched
upstream files including dotfiles, the outer Cargo config, manifest, lock
and client, the eight sample files and `tests/publisher.rs`. The inner
`upstream/Cargo.lock` is absent. Keep this inventory outside the measured
directory. Use relative POSIX paths and lowercase SHA-256 of each file's
original bytes. The manifest uses the same two-space checksum format
as `python-tuf.sha256`. From the fresh, owned directory, compare the
**entire** inventory and reconstruct the recorded JSON digest.

```sh
python3 -IB - "$bundle/client/c375-inputs.sha256" <<'PY'
import hashlib, json, sys
from pathlib import Path

def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

files: dict[str, str] = {}
for index, path in enumerate(Path(".").rglob("*")):
    if index >= 512 or path.stat(follow_symlinks=False).st_size > 262144:
        raise SystemExit("Unexpected C375 input size")
    if path.is_symlink() or not (path.is_file() or path.is_dir()):
        raise SystemExit("Unexpected file type")
    if path.is_file():
        files[path.as_posix()] = digest(path.read_bytes())
encoded: bytes = (json.dumps(files, sort_keys=True, indent=1) + "\n").encode("utf-8")
lines: bytes = "".join(f"{files[name]}  {name}\n" for name in sorted(files)).encode("utf-8")
if (len(files) != 212 or lines != Path(sys.argv[1]).read_bytes()
        or digest(lines) != "c5cabd37919928d75d5c9f8abda2ff5f2bb7f499a652a929d591839d9c59ccf9"
        or digest(encoded) != "00c01d5bb829e95b4934031fed66c982b24426f015f598b14fa60f1cc55e90b6"):
    raise SystemExit("C375 input inventory differs")
print("C375 JSON", len(encoded), digest(encoded))
print("C355 line format on the same files", len(lines), digest(lines))
PY
```

The JSON with its final LF is 24,534 bytes and hashes to
`00c01d5bb829e95b4934031fed66c982b24426f015f598b14fa60f1cc55e90b6`.
The same 212 entries in sorted two-space lines occupy 23,259 bytes and
hash to `c5cabd37919928d75d5c9f8abda2ff5f2bb7f499a652a929d591839d9c59ccf9`.
The original C355 line digest covers the 203 inputs before adding the
integration test and the eight signed sample inputs.

### Verify a delegated file in a subdirectory

[C469 and C470](../../tasks/development-backlog.md#c469-and-c470-carry-a-delegated-target-through-an-offline-handoff--30-december-2026)
add a [fourth isolated patch](tough-0.24.0-nested.patch) after the three
client patches. Apply it only to a verified copy of C375. The original
clock-only, upstream-default and isolated client records describe their
own bytes. This change has no product or publisher admission.

**Reference layout.** A signed request for `manual_repo/basic_repo.py`
retains that identity through delegation. In a consistent repository,
the transport reads `manual_repo/<sha256>.basic_repo.py`. Digest export
and cache use that same layout. An ordinary save writes the logical
name. The original client prefixed the directory and missed the file.
The [reference updater](https://github.com/theupdateframework/python-tuf/blob/49eb1da48c58cf0cbb0f2e490f7ad39fbd8c1f15/tuf/api/_payload.py#L1680)
splits off the leaf first. There is one target address and no alias retry.

Digest paths in this client profile require a canonical relative name
with nonempty slash-separated components of ASCII letters, digits or
`-._~`, excluding `.` and `..`, and a 32-byte SHA-256. An unsupported
signed spelling fails before fetching that target. An unknown name
still returns `Ok(None)` on read with current metadata. Keep the existing
unprefixed layout for ordinary reads and unprefixed local saves.
These restrictions cover this layout. The deployment owner must still
admit names, storage, file identity, final length and effect authority.

**Test data.** The [manual example](https://github.com/theupdateframework/python-tuf/blob/49eb1da48c58cf0cbb0f2e490f7ad39fbd8c1f15/examples/manual_repo/basic_repo.py)
from Python TUF 7.0.1 ran offline with securesystemslib 1.4.0. It used
seven disposable signers and produced eight original role files. The
[test mirror](client/tests/manual.rs) serves the six current files plus
the inert target at the path above. The harness stages the target.
The example publishes metadata only. The [fixture](client/manual/)
retains both superseded files too. The original script, copied byte for
byte as `basic_repo.py.txt`, and its [MIT notice](client/manual/LICENSE-MIT)
stay together. The tests compare the script as bytes. Never run it from
the sample. The public test root and explicit historical instants grant
no product trust. Its timestamp expires at `2026-12-30T21:35:04Z`. A new
execution produces different keys, times and signatures.

**Preview and transfer.** The [offline library](client/client.rs#L129)
takes the exact delegated name, signed length and SHA-256 from the preview.
A cold reader checks the metadata at its own fixed instant. At timestamp
expiry it refuses. One nanosecond earlier, matching facts allow one request
for the digest-prefixed file. Only complete verified bytes reach the caller.
Editing the last byte on disk fails at the end of the stream.

[Selection controls](client/tests/manual.rs#L794)
vary the earlier choice against the same signed sample. A different digest,
an alias for the same path or a length off by one in either direction
requires a new preview. The transport counts requests across clones before
opening files. Checking and leaving, stale selections and expiry each
produce zero target requests with the file still available.

The caller checks the fresh signed length against a per-file allowance.
A changed selection takes precedence in the caller.
The [offline boundary case](client/tests/manual.rs#L580) refused at 14,628
bytes without a request and transferred once at 14,629 bytes in
[C575](../../tasks/development-backlog.md#c575-verify-the-signed-length-at-the-offline-transfer-boundary--2-january-2027).

[C579](../../tasks/development-backlog.md#c579-bound-repeated-target-transfers-across-cold-readers--2-january-2027)
also reserves one target request and the signed length together before
each open. A missing file and a terminal digest failure both spend that
reservation. [New readers](client/tests/manual.rs#L719) share the same
caller’s allowance.

One current-thread owner admits one cold reader at a time. [Revocation](client/tests/manual.rs#L1026)
closes that owner permanently. Finish driving the original future even
after revocation. A started transfer must still finish its digest check.
The caller receives no bytes. Abandoning a pending read leaves its slot
occupied. Metadata, wire traffic, memory, installation-wide budgets and
native work retirement remain separate.

The inert file stands in for traffic. A product offer still needs the
MSIX identity and release policy, fresh consent and independent maintenance
checks under the [manual update contract](../../docs/windows-time-architecture.md#1981-scope-and-one-update-intent).

**Replay.** Use a clean isolated C375 consumer after the
[212-file inventory check](#reproduce-the-c375-input-digest). Leave the
manifests outside the candidate. The abbreviated commands below require
the same admitted offline runner, tools, frozen lock and resource guards.

```sh
git -C upstream apply --check --whitespace=error-all "$bundle/tough-0.24.0-nested.patch"
git -C upstream apply --whitespace=error-all "$bundle/tough-0.24.0-nested.patch"
cp -R "$bundle/client/manual" .
cp "$bundle/client/client.rs" .
cp "$bundle/client/tests/manual.rs" tests/
python3 -IBS - "$bundle/client" <<'PY'
from pathlib import Path
import hashlib, json, sys

def read_list(path: Path) -> dict[str, str]:
    rows: list[str] = path.read_text(encoding="ascii").splitlines()
    table: dict[str, str] = {row[66:]: row[:64] for row in rows}
    assert len(table) == len(rows)
    return table

base: Path = Path(sys.argv[1])
pins: dict[str, str] = read_list(base / "c375-inputs.sha256")
delta: dict[str, str] = read_list(base / "c470-delta.sha256")
assert len(pins) == 212 and len(delta) == 13
assert pins.keys() & delta.keys() == {"upstream/tough/src/cache.rs", "upstream/tough/src/lib.rs"}
pins.update(delta)
wire: bytes = (json.dumps(pins, sort_keys=True, indent=1) + "\n").encode("ascii")
assert len(pins) == 223 and hashlib.sha256(wire).hexdigest() == "0b13bfd004415c50d184bc16fed0bb87467a4eb5ac9dcb06fe867576569ba0ca"
# Apply each caller change to the inventory. Keep the full C470 check above.
pins["tests/manual.rs"] = "ca7d19f79d638b5ffbdc01bdcc651208985ab3151574ce0af4825612f676c6a4"
wire = (json.dumps(pins, sort_keys=True, indent=1) + "\n").encode("ascii")
assert len(pins) == 223 and hashlib.sha256(wire).hexdigest() == "1d15ba64f21883740583592571e54903d8c7b33e5df223d55fc048c3b8c9aa0f"
pins["tests/manual.rs"] = "f471718772a0ed4864afab655ae54ceb243cb7404dccb5e66b25eaf83845c77c"
wire = (json.dumps(pins, sort_keys=True, indent=1) + "\n").encode("ascii")
assert len(pins) == 223 and hashlib.sha256(wire).hexdigest() == "e57306ff7f881e98627b100f3ed39bbc82b044456c2e5f42d7db8c560020f047"
pins["tests/manual.rs"] = "16de438db578cbd4b7d5a290422b74ca81db61b1c0b7e0a188365d063f2bc5a2"
wire = (json.dumps(pins, sort_keys=True, indent=1) + "\n").encode("ascii")
assert len(pins) == 223 and hashlib.sha256(wire).hexdigest() == "16cdff30f2434d361dd2f25556638558c485a4774b469f763c9498f29919ef34"
pins["tests/manual.rs"] = "afe1d4286177171bb920ec06005e2bdc693cbbb8079fca3ef8e0ee4df77ba858"
wire = (json.dumps(pins, sort_keys=True, indent=1) + "\n").encode("ascii")
assert len(pins) == 223 and hashlib.sha256(wire).hexdigest() == "b6b5fed9334a3dd5cce6ec5c9e896ee271c566a8bfa9af1bf019890bef27b229"
pins["client.rs"] = "e5d7198dd0e3e7229489b5d6687a2079a67d0e9ee94c0c25526b0d5aca38c7c2"
pins["tests/manual.rs"] = "abfd8846732a24efcc2de9ee0924d96612fa9631b145fd84ee7e1c2cd89ac5fa"
wire = (json.dumps(pins, sort_keys=True, indent=1) + "\n").encode("ascii")
assert len(pins) == 223 and hashlib.sha256(wire).hexdigest() == "6443671210f294902ebb9659cded080f7dbc302461636ff8d82ade7f804cb328"
files: dict[str, str] = {}
for index, path in enumerate(Path(".").rglob("*")):
    assert index < 540 and not path.is_symlink() and (path.is_dir() or path.is_file())
    if path.is_file():
        assert path.stat().st_size <= 262144
        files[path.as_posix()] = hashlib.sha256(path.read_bytes()).hexdigest()
assert files == pins
PY
cargo test --test manual --offline --frozen --target x86_64-unknown-linux-gnu --jobs 4 -- --test-threads=1
```

Repeat the other client and publisher checks on the same tree. The
[delta](client/c470-delta.sha256) replaces two source identities and adds
eleven inputs. The new patch hashes to
`c312083e733e60f215a3a5238ddf552b0eee17536dccdcec5e4f66734197d098`.
The original C470 inventory of 223 files in C375's two-space format hashes to
`7d70bc4008d653bdf1577079afa1f83e4e6d9da36655756c0efaf13547c7db10`.
The C492 preview changed that inventory to
`b86631fb2911bf79cea9aad0062570e7dc612890647fda9cf1b45ca60c6daae2`.
The C494 caller gives
`264d4a7a5cc6e048b73b753d4744c20277f213db06ccc4fa01c1857f6a7d1e5b`.
The per-attempt allowance gives
`e23b45b07a621da0321bc3cb7c15cab7ecb4e845a22953c0574ce04071f13230`.
The shared allowance gives
`6ae53940451b05e2a11fddd4f5407919f786dfd2fa5ee09a9966526c302c1da0`.
Five blank context markers omit the space for repository whitespace
checks. Keep upstream MIT and NOTICE. NevroTick's additions to this
consumer fork are GPL-2.0-only. Its offline graph and the publisher
example remain outside the product build.

## Integration and maintenance

The [item 7 record](../../tasks/development-backlog.md#c347-freeze-the-isolated-updater-client-graph--26-december-2026) and
[updater assessment §12.5](../../docs/windows-time-update-assessment.md#125-tough-source-patch--29-november-2026)
own the remaining work. The default AWS-LC graph remains held. Each
updater role still needs an admitted runtime, provider and dependency graph. Protected persistence and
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
