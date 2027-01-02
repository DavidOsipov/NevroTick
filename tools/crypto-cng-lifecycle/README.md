# CNG lifecycle feasibility fixture

**Current continuation — 26 November 2026:** use the
[Engine task](../../tasks/engine-transport-pilot.md#current-engine-to-core-admission-handoff--23-november-2026)
for the relocated KE/association source and its later qualification. The
[rebuilt authenticated timing-pair receipt](../../tasks/engine-transport-pilot.md#replay-the-rebuilt-authenticated-timing-pair)
records completed controlled Windows laboratory exchanges and retirement; it
still reports `mapping-unavailable eligible=0 fresh_sync=0`. The dated EP1/EP3
preparation and pending checks below describe their original candidates, not
the current next task. Production trust/date/scale/quality, Core admission and
broader provider/native gates remain separate; this routing lifts no scoped
execution hold.

This GPL-2.0-only standalone test tool is outside the product Cargo workspace.
It supplies the first CRYPTO-01/02 public-API observations in
[`tasks/s0.1-crypto-feasibility.md`](../../tasks/s0.1-crypto-feasibility.md).
The task's S48–S58 checkpoints record dependency policy, Windows builds, an actual
native cleanup RED and its owning-guard correction. All six corrected native
cases pass: three initialization/error controls and three public X25519 cases.
The earlier S52 outer-launch accounting gap remains historical. Native memory,
cached-error/shutdown, concurrency and broader provider qualification remain open.
Use the task's exact candidates and evidence limits when reusing observations.

**11 November EP1 source preparation:** `nevrotick-nts-ke-probe` now delegates to
the Engine-owned private KE/association/request implementation through the
explicit, default-off `ke-association-prototype` feature. The old tool module was
removed after relocation; peer/init binaries remain separate. The explicit
[compiler consumers](tests/contracts/README.md) now challenge the actual external
library boundary. Graph admission and fresh compiler/behavioral qualification of
this migration remain pending under the [existing EP1 task](../../tasks/engine-transport-pilot.md#ep1--actual-ke-producer-into-engine-ownership).
Passes and graph descriptions below retain their exact historical source scopes;
they do not qualify this changed candidate. Native execution remains separately
held.

The historical S51 public-API checkpoint's direct Windows dependencies were exact
Rustls 0.23.46 with defaults off and `std`, and CNG 0.1.2 with defaults off.
That candidate had no verifier or AEAD root. Its frozen lock contained 53 records
and metadata contained 41 records, without new registry versions/checksums or
feature additions. Its Windows normal/build graph had 34 unique identities, 33 external;
the actual S51 compiler records match it, with no ring/AWS-LC compiler artifact.
That minimal graph required no duplicate-version allowance. It is separate from
the former 54-external-package proposal and admits no product dependency graph.
Do not run the upstream CNG test manifests or
dev graph: those explicitly request AWS-LC and are outside this experiment.

The fixed CLI is `--case healthy`, `--case peer-short` or `--case peer-long`.
Each case requires a fresh child process so its process-global provider cache is
fresh. Argument admission precedes CNG startup. Unknown/missing/extra arguments
return exit two. A non-Windows executable returns `status=error`,
`stage=platform`, `cause=unsupported`, all counts zero and exit one.

On Windows, `healthy` creates exactly one `ShutdownHandle` first, starts two
native X25519 exchanges, checks distinct exact 32-byte public shares, completes
each against the other's share, and checks equal, nonzero 32-byte secrets. The
exchange/secret owners drop before the shutdown owner. This checks a key-agreement
property; the public API supplies no fixed private key for an independent known
answer vector, and this tool claims no algorithm interoperability qualification.

`peer-short` and `peer-long` each consume one exchange with an explicitly nonzero
31- or 33-byte peer encoding. The independent expected cause is the provider's
typed `PeerMisbehaved(InvalidKeyShare)`: recovered CNG `src/kx.rs:172–177`
rejects every X25519 length other than 32 before importing a peer key. This is
not a zero-peer oracle. A fresh healthy pair then runs in the same process to
check that the rejected exchange has not disabled its neighbor. Acceptance,
another error or a failed neighbor makes the entire case fail.

The single ASCII result contains only the case, status, stage, closed cause and
actual provider-API call counters, not all internal BCrypt calls. A successful healthy case has two starts/completions and
zero rejections. A successful malformed case has three starts/completion attempts,
two completions and one rejection. Counters record actual attempted/returned
calls, including partial progress on failure. No public-share or secret bytes,
hashes or raw provider error strings are emitted. A write failure returns one.
Dependency panics and native faults are never caught as expected success; the
parent must retain the native exit and stderr, even when no result is produced.

An admitted ordinary-user Windows parent must own one child at a time, bound
wall time and output, drain its pipes, and retain it through actual exit/reaping.
Native calls are synchronous and have no timeout inside this fixture. A timeout
does not prove completion or cleanup. The final report follows the shutdown drop,
but the upstream destructor discards native close status, so neither exit zero
nor process HandleCount proves algorithm-handle release or native leak freedom.

CNG documents one shutdown owner created at program start and dropped at its end.
This tool follows that obligation; it does not test early/repeated shutdown or
post-shutdown reuse as valid caller behavior. CRYPTO-02's partial-initialization
failure/cleanup and cached-initializer panic still need separately reviewed owned
fault instrumentation or correction that preserves actual native failure causes.

Those public-API observations supply no TLS connection, certificate/trust
evaluation, NTS-KE, socket, DNS, service, clock, independent entropy assessment,
secret-erasure or cleanup qualification. CRYPTO-01–04 and provider/product adoption remain
open. Existing native memory/lifecycle requirements apply to any later admitted
Windows experiment.

## Standalone locked graph and dependency policies

This workspace has its own committed `Cargo.lock`. Its Engine dependency includes
the local `windows-platform-native` package on Windows. The registry cohort is
unchanged by that local dependency. Use the committed lock for frozen checks.

Acquire fresh RustSec and registry metadata from an admitted read-only checkout
using the fixed peer selector. Supply a private empty acquisition filesystem
with at most 512 MiB and 16,384 inodes, and two new destinations on admitted
storage. The durable destinations require 5 GiB available before acquisition.

```sh
python3 -B scripts/refresh-product-advisories.py --nts-ke-peer \
  --acquisition-root /path/to/private-quota \
  --cargo-home /path/to/new-peer-metadata --receipt /path/to/new-peer-receipt.json
```

Run this command from the repository root. The producer runs both pinned
metadata commands in the nested workspace and binds the peer lock, manifest,
advisory policy and all locked registry records. It uses the root Cargo
configuration and refuses nested overrides. Supply the resulting peer receipt
to the frozen checks within its original 24-hour freshness window.

`deny.toml` selects the reviewed Windows dependency policy. `deny-gnu.toml`
selects the portable policy, including its different build owners and licences.
Inside the admitted offline environment with matching vendor and current
advisory metadata, run from this directory with the explicit matching target:

```sh
cargo deny --frozen --offline --target x86_64-pc-windows-msvc --no-default-features --config deny.toml check --deny warnings all
cargo deny --frozen --offline --target x86_64-unknown-linux-gnu --no-default-features --config deny-gnu.toml check --deny warnings all
```

The existing CRYPTO-01/02/04 task owns frozen compilation, PE artifact readback
and the separate native trust, handshake, closure and restoration qualification.

## B1 laboratory activation source recipe

The checked-in guest-only activation owner is
tools/windows-sandbox/cng-lab-launch.ps1. It starts one previously built
diagnostic image for one exact case under a 20-second monotonic deadline,
with a 4 KiB cap on each output stream and a bounded kill/reap attempt on
failure. Each provider-global-cache case needs a fresh process. The owner
has no Engine, clock, trust-store, service, production or release authority.
The launcher checks that deadline again after its final source/image reads
before a positive result. Blocking native calls, file I/O and process start
still need the owned Sandbox controller's independent watchdog. Username,
build and bitness markers do not prove Sandbox identity or an unelevated token;
the native controller must admit those separately.
For the three `cached-*`/`unused-shutdown` cache cases, the launcher owns the
child's redirected stdin, writes the exact `NEVROTICK-CACHE-ARM-V1` line with
LF, and closes stdin to deliver EOF before accepting a child result. The other
cases do not receive that arm.

The required separate frozen build selections, from this standalone Cargo
root, are:

    cargo build --frozen --offline --release --target x86_64-pc-windows-msvc --no-default-features --bin nevrotick-crypto-cng-lifecycle
    cargo build --frozen --offline --release --target x86_64-pc-windows-msvc --no-default-features --features init-probe --bin nevrotick-cng-init-probe

Stage exactly the selected image under the fixed
C:\NevroTickCngInput_<RunId> leaf, alongside cng-lab-launch.ps1, and
precreate a separate C:\NevroTickCngOutput_<RunId> leaf in the owned
Windows Sandbox. Supply lowercase SHA-256 digests for the script and image.
The launcher accepts cng-public-api with healthy, peer-short or peer-long;
cng-init-probe accepts its six fixed source-declared labels. Its one-line
result is an observation of child exit and reaping only. The strict source
checker binds the launcher's exact bytes and the Cargo role/feature map;
actual build provenance, PE/PDB, native provider behavior and guest policy
remain under separate admission and qualification owners.

## Managed loopback probe

The Windows `nevrotick-nts-ke-probe` accepts the exact form
`--managed-protected-utc TLS-SOCKET TLS-VERIFICATION-NAME UDP-SOCKET`.
Both sockets must use the same numeric loopback IP and nonzero ports.
The name identifies the TLS peer. The negotiated UDP destination must
match the supplied socket. This mode installs one process policy and
declares unsmeared UTC for the laboratory source.

A joined result reports send counts, authentication, admission and power
observation through retirement. Ordinary replies include the authenticated
`li`. The probe supplies no qualified mapping, so `warning`, `day_end`
and `exchange` stay `absent`. A controlled commit can report `unknown`
when its calendar covers only part of the interval.

An ordinary reply with `cause=mapping-unavailable` and `history_rows=0`
can complete the diagnostic successfully. Success requires `power=no-event`
and successful cleanup and output. Restrictions, other refusals and late
resume return failure. Invalid arguments return 2 if reported.
No result grants synchronization or clock authority. See
[C565](../../tasks/engine-transport-pilot.md#c565-run-a-source-owned-exchange-from-the-existing-probe--1-january-2027)
and [C566](../../tasks/engine-transport-pilot.md#c566-preserve-the-leap-and-power-observations-on-the-managed-result--1-january-2027)
for the controlled checks.

For a three-request diagnostic, replace the leading flag with
`--managed-protected-utc-series`. Use the same sockets and name with the
`--protected-series-ordinary-observe-exit` peer. All requests share one
association and cutoff. The observer acknowledges client exit separately.
The record adds `first` and `middle` admissions. The outcome, authentication
and leap fields describe the terminal operation. `complete=1` requires the
original ordered triplet with no power event. Without a qualified mapping
it can succeed with zero rows. A controlled fit contributes three rows.
Earlier fits never count. Check the exit code too, since later cleanup or
output can fail. An abnormal join reports retained work on stderr when
available. **Windows execution remains held.**

## Bounded ordinary-validation KE producer source

**11 November Engine continuation:** the live CLI delegates to Engine. Its
two-argument default remains a never-send preview. The exact optional
`--protected-datagram` flag selects one bounded protected loopback operation;
this new journey is source/component preparation and has not been executed.
Only final-committed success reports `transmitted=1`, meaning a complete local
send returned, not peer delivery or synchronization. Keys, socket and provider
retire before output. Follow the [existing EP3 task](../../tasks/engine-transport-pilot.md#ep3--private-protected-datagram-source-integration--11-november-2026)
for current checks and holds; the following dated results remain historical.

**9 November handoff source amendment:** the newly authored private receiver
consumes the actual same-connection C2S key and first exact cookie through the
existing algorithm-15 witness, after successful TLS closure and before CNG
shutdown. It constructs one untransmitted packet using CNG UID32/nonce16 entropy;
S2C remains separately owned. The prepared packet retains its original control
until the fresh final commit. Cancellation, expiry or refusal returns no success;
all application-owned secret buffers retire before reporting counts. The fixed
zero-T1 header is a never-send laboratory input. Successful output adds
`sealed_packet_bytes` and `transmitted=0`, never packet/key/cookie bytes.

The current combined graph passes exact Linux/Windows admission; the receiver
passes 40 units plus two actual CLI cases per ordinary/verify-release/release
profile, both-target lint/compiler checks and nine actual privacy consumers.
The [ordinary checkpoint](../../tasks/s0.1-crypto-feasibility.md#actual-handoff-ordinary-checkpoint--9-november-2026)
retains the initial failures and exact scope. The
[final source/host checkpoint](../../tasks/s0.1-crypto-feasibility.md#handoff-sourcehost-final-qualification--9-november-2026)
passes the two selected line gates (51/54 handoff; 25/25 request) and the separate
eight-fault-per-file manual instrument. Generated outcomes remain handoff seven
caught/two unviable and request one unviable, with no request score. Native
qualification remains open. Earlier results below retain their historical
source scopes; product manifests/provider selection, ordinary trust/native
cleanup and complete S2.2 remain separate. See the
[reviewed handoff contract](../../tasks/s0.1-crypto-feasibility.md#s22-actual-ke-to-request-laboratory-handoff--9-november-2026).

`nevrotick-nts-ke-probe` adds the actual Windows CNG/Rustls TLS-1.3-only connection,
ordinary strict-profile verifier, NTS-KE exchange and both regular exporters.
It admits exactly a numeric loopback peer with nonzero port and a separately
checked verification identity. There is no DNS, alternative address, client
certificate, resumption, early data, fake-root path or plain-NTP fallback.
This is source under qualification: **do not run it while Windows execution is
held**. The current checkpoint passes 24 host helper tests plus two actual CLI
integration tests in ordinary,
`verify-release` and `release` profiles, host Clippy,
Windows-target compilation and Clippy. Earlier private Windows-target rustdoc
and seven retained actual-module compiler consumers retain their recorded
legal-use/private-owner refusal scope, without execution. A primary TLS-error precedence repair
has actual-code RED/GREEN: later alert failures preserve the earlier invalid-data
cause, while sticky faults still refuse nominal success. These checks execute no
Windows TLS, verifier or exporter. Native permission, remaining contract controls
and source-bound coverage/mutation remain separate
gates in the [existing S2.2 source contract](../../tasks/s0.1-crypto-feasibility.md#s22-real-laboratory-keexporter-producer--source-contract-9-november-2026).
The later [10 November native refusal checkpoint](../../tasks/s0.1-crypto-feasibility.md#native-ke-refusal-checkpoint--10-november-2026)
adds the exact non-test release/v3 link, separate static readback and five actual
guest argument/connect/TLS-refusal cases. Malformed TLS and EOF preserve distinct
primary errors and their secondary cleanup diagnostics; they establish no
successful TLS closure, certificate verification, healthy KE/exporter or native
cleanup result. The first build remains incomplete at its post-link five-GiB
floor. The prepared Windows 26100 guest, configured SAC Off and process-only
PowerShell `RemoteSigned` are laboratory scope, not the release OS/security
profile. The [healthy fixture checkpoint](../../tasks/s0.1-crypto-feasibility.md#source-preparation-and-resource-stop--10-november-2026)
owns the new peer-only binary, guest store helper and unexecuted controls.
The peer changes only this tool's binary inventory; its dependencies and the
qualified client/verifier remain unchanged. Preparation stopped before guest
dispatch on insufficient host memory at that checkpoint. The
[later Engine task](../../tasks/engine-transport-pilot.md) records selected
peer links and certificate-free guest checks under their exact source pins;
current product, native and installed-role gates remain open.

The default peer CLI is `nevrotick-nts-ke-peer LEAF_DER LEAF_PKCS8_DER READY_PATH`.
All three paths belong to the owned guest's private NTFS directory. It accepts
one loopback connection, requires the literal 16-byte offer, replies with the
literal 32-byte one-cookie response and checks TLS close-notify. Readiness is
`port=<number>\n`. The final stdout reports fixed counts. No certificate,
cookie, exporter or signing-key bytes are logged. The original key read buffer
is wiping-owned; the DER copy consumed by the provider and native copies remain
unqualified. The original source-only fixture description does not by itself
admit a current runnable peer; later linked-image and guest observations retain
their own exact-candidate scope.

For one ordinary exchange append `--protected-initial-ordinary-observe-exit`.
The peer writes `port=<tcp> udp_port=<udp>\n` to a new `peer.ready` before
accepting TLS. The controller supplies `127.0.0.1:<tcp>` and `127.0.0.1:<udp>`
in `NV_NTS_SUCCESSOR_KE_PEER` and `NV_NTS_SUCCESSOR_UDP_PEER` to
`managed-protected-single`. Expect one ordinary reply, unavailable mapping
and zero history rows. Only after reaping the original client may the
controller publish `client-exited=1\n` in the sibling `peer.client-exited`.
Require both child exits, complete output and the one-reply witness with
zero extra datagrams. The controller's `-ProtectedSingle` profile pins
the historical C582 images and requires separate native admission.

For a saved cadence change use one `--protected-series-pair-observe-exit`
peer. Pass its two endpoints to `managed-protected-change` in the same
two variables as `managed-protected-single`. The client installs the
180-second interval after the first 120-second schedule has run. The
first claim is due immediately. The next is due 100 ms after the edit
reading. The same worker and observer stay active through the wait.
Both jobs share one 45-second deadline. The second TLS handshake must
open at or after its claim.
Expect six authenticated replies on two associations, unavailable
mapping, zero history rows and `fresh_sync=0`. Require a clean observer
close. Reap the original client before writing `client-exited=1\n` and
check both exits within the peer’s original 60 seconds. This mode needs
a controller that can verify both endpoints and client retirement.

The same paired peer also serves two fixed, single-revision cases.
`managed-protected-period` starts when due on a five-second interval.
`managed-protected-request` starts early on a 120-second interval
with the first tick five seconds ahead. Both require separate approval
after the first join and before the five-second tick. The second claim
must use that tick. Keep the same 45-second cutoff, six-reply and
retirement checks. These laboratory modes grant no clock authority.

The catalogue fixture appends `--protected-series-ordinary-observe-exit` to
each of two independent peers in separate private directories. Each writes
`port=<number> udp_port=<number>\n` to a new `peer.ready`. The controlled
Windows facade mode `managed-protected-catalogue` takes the two distinct
loopback endpoint pairs in the same four
environment fields as `managed-protected-pair`. Each peer returns a
38-byte KE response and serves three ordinary protected exchanges on
that association within its original 60 seconds. The client has a single
45-second cutoff and requires six unmapped receipts and observer retirement.
Use `managed-protected-quorum` with the same setup to request two
operators under a two-second projection horizon. The two peers share
one declared operator. Both positions must retain all three authenticated
replies. Only a checked `MappingUnavailable` result can print
`quorum=2 agreement=availability-unknown`. A stale policy, a power event
or a missed deadline fails the trial. The original collection
mode expects `quorum=unrequested`. Both require `fresh_sync=0`.
With those same peers, `managed-protected-refresh` spends the due
claim. `managed-protected-refresh-now` requests it before a tick five
seconds ahead and checks the first receipt arrived before that tick.
Both require six replies, `refresh=blocked` on unavailable mapping,
no second pass and `fresh_sync=0`. Only the early case adds
`request=early`. Neither changes the catalogue or grants clock access.
The controller must reap the client before recording `client-exited=1\n`
in each new `peer.client-exited`. An extra queued datagram fails the peer.
Use `managed-protected-catalogue-pair` only with two peers selected by
`--protected-series-pair-observe-exit`. Keep the same four addresses and
separate directories. One 45-second client request acquires both positions
twice, without a quorum. Each peer accepts two full KE connections on the
original listener, shares its 60-second deadline and separate 65,536-byte
TLS input and output limits across them, and serves three replies per
association on the original UDP endpoint. Its completion counts total both
sessions. Fixed public fixture cookies repeat across sessions. They provide
no evidence of production cookie rotation or privacy.

The client checks all four job and association identities, twelve unmapped
receipts, ordered processing across the pass boundary, six retained send
charges per source and endpoint, and the shared observer result. Only
after reaping the whole client may the controller acknowledge exit to
each peer. Reject incomplete output, a peer failure, a late result or an
unexpected datagram. No current controller or native execution is admitted
by adding these selectors.

Keep the guest, controller, trust and clock admission gates separate.

The separately [reviewed guest controller](../windows-sandbox/nts-ke-healthy-peer.ps1)
owns the fixed untrusted → missing-status → healthy → wrong-identity sequence,
bounded child outputs and exact temporary-store restoration. With
`-ProtectedSingle -FacadeSha256 <C582 facade digest>`, all three images
must match C582. Only the healthy slot changes. The facade gets both original
loopback endpoints and the peer waits for acknowledged client exit.
Unknown completion blocks the next case and retains cleanup custody.
[C589](../../tasks/time-assurance-integration.md#c589-reacquire-protected-measurements-when-the-next-schedule-becomes-due--2-january-2027)
covers parsing and inert decisions. Guest execution remains held.

The raw host coverage survey also exercises the actual unsupported-platform
entrypoint and failed diagnostic sink; it does not execute Windows transport.
Its exact 108-item mutation listing identifies constructor, generic-helper and
Windows-generation gaps. Three isolated host controls detect the selected
propagation/entrypoint defects. Cargo-discovered `host_refusal` now catches the
listed default-success entrypoint through the same command that passes all 24
healthy tests: the defective binary compiles, all 22 units pass and both actual
CLI tests fail for exit zero versus required exit one. Future admitted mutation
selection must retain both `--bin nevrotick-nts-ke-probe --test host_refusal`.
Four private constructor controls additionally exercise the raw peer budget,
typed verification identity, origin and deadline bindings. All 32 host-present
generated descriptors are now accounted: 14 caught, 18 compiler-unviable with
no kill credit, no survivor or timeout. An EOF detector now rejects a second
read after EOF instead of hanging on the defective variant. The other 76
Windows-only descriptors remain unexecuted; the generic resolver's empty viable
denominator has no passing score. Fresh raw host coverage retains the actual
CLI counter, inline-test contribution and additional legacy executable's failed
threshold observation. No complete critical-file coverage/mutation or native
gate is qualified by this bounded host checkpoint.

The synchronous job retains real native custody; timeout never means a native
verifier stopped. Connect/full handshake share the original origin plus twenty
seconds; KE commit and ephemeral expiry use that same origin plus sixty seconds.
Equality refuses. Stop and commit have explicit serialized outcomes. Response
bytes, record count, scratch and copied cookie/key payloads have independent
limits. Ordinary-drop zeroization covers application-owned buffers, not all
library/OS copies or abort/crash cleanup. Known local close-notify flush failure
prevents commit; EOM does not require an unbounded wait for the peer's alert.

Only closed cause labels and bounded historical counts leave the job, after
secret/TLS/shutdown owners have dropped. A successful laboratory result creates
no current production authentication, Core eligibility, UDP, service or clock
authority. The prospective endpoint remains bound to the saved actual peer and
pre-admitted identity mapping. Production source/network/trust generation and
installed principal/store/egress enforcement remain open before adoption.

The source graph now names the owned verifier 0.7.1, `ntp-wire`, and exact already
selected `rustls-pki-types` 1.15.1 / `zeroize` 1.9.1. The latter pure dependencies
support host-side admission/response controls; they provide no host TLS route.
The complete producer projection passes frozen Windows and host graph/policy
checks against the retained fresh advisory/index snapshot: 39 Windows identities
(four local, 35 registry), four host identities and no host TLS provider. The
actually generated and tested 85-package lock (four local, 81 registry records)
is now published in this standalone fixture. The exact Windows-link 0.1.3/0.2.1
pair retains its reviewed parent/checksum contract; all other bans remain in
force. Re-admit changed candidates before dependent checks; this is no native
or product-provider qualification.

The owned deny policy allows only the exact hash-bound presence of three upstream
`untrusted 0.9.0` CI helper files. They are absent from selected Cargo build,
proc-macro and runtime invocation paths. Their install/network/shell effects
are not admitted; all global interpreter/archive checks remain enabled.

## Private-initialization diagnostic and scoped correction

The owned MIT derivative at `vendor/rustls-cng-crypto` preserves the recovered
0.1.2 production source and original licence. Its `NOTICE` binds upstream revision
`955b52e27ac76041e04459122ab4652875ab39a8`, archive SHA256
`ce24a0492dd515a9def8c39fc6b4ea6797336ca12b2fb1c1f3d05063a9cb9973`
and individual upstream input hashes. Original normalized/original manifests are
retained. The derivative removes upstream test/dev execution edges, keeps all
normal dependencies and existing features/defaults, and adds only the default-off
`fixture-init-probe` diagnostic feature. No upstream dev lock, separate test
directory, CI or AWS-LC dev graph is copied; internal cfg(test) text remains
outside the selected build. The registry copy is unchanged. The derivative is its own
workspace, preventing implicit addition to this fixture's workspace.

The root's existing two exact dependency declarations are unchanged. A local
`[patch.crates-io]` selects the owned derivative. Root feature `init-probe` forwards
the diagnostic feature, and binary `nevrotick-cng-init-probe` requires it. The old
public-API `src/main.rs` is unchanged. No product workspace is modified. The frozen
fixture lock replaces only the old CNG registry node with its owned path node;
the coordinator publishes the actually generated lock through the task's explicit
bridge. No registry version/checksum is added. Earlier licence/build/native
receipts retain their earlier source identities.

The fixed new CLI cases are `--case healthy-load`, `--case open-invalid-once` and
`--case property-invalid-once`, one safe diagnostic call per fresh process. A
process-wide atomic admission rejects a second call before native work. The safe
entry calls the derivative's actual private `load_algorithm`; it is not a copied
proxy helper. Only feature-gated wrappers change the first native input to a
static terminated UTF-16 invalid name and record the actual returned NTSTATUS.
They return that same status to the initializer. A private algorithm owner now
guards each successful open until transfer or one close attempt. Property failure
closes through that owner and preserves the primary and any close failure;
ownership is disarmed before close, preventing a retry after uncertain cleanup.
Unwind fallback attempts cleanup but cannot return its status to the caller.
Failure means signed NTSTATUS < 0;
positive informational statuses are not misclassified as errors.

Each fault case disarms the override, saves the initial snapshot, attempts fixture
recovery, then calls the same actual initializer once with normal ECDH/25519 inputs
as a healthy neighbor. The healthy-only control calls it once. Fixed storage
admits at most two successful-open handles and eight native
events; the selected sequences need at most two opens, two property calls and two
close attempts. No key exchange, key/secret material or raw handle value is used.

Successfully returned handles belong to the fixture caller and are closed with
role `fixture-close-returned`. Provider error cleanup has the separate role
`provider-close-error`, before the initializer returns. After that initial result
and any normal caller close, a bounded snapshot saves pending unreturned handles.
Only afterward does `fixture-close-recovery` try once to close those orphans. Its
actual status is retained and never credited as provider cleanup. A failed close,
unexpected native output, missing intended native failure or failed healthy
neighbor yields an incomplete observation. A failed open's unexpected nonnull
output is not assumed owned and is not blindly closed.

The corrected property case emits `status=property-failure-cleaned` and exits zero
only after actual property failure, successful provider cleanup, a zero-orphan
snapshot without fixture recovery and a healthy neighbor. The original native
failure remains archived. The diagnostic still emits `status=baseline-red` and
exits three when the actual
open succeeded, the actual property status failed, the initializer returned an
error without ownership transfer, the healthy neighbor succeeded, and the saved
single orphan was successfully closed by subsequent fixture recovery. This is a
causal error-path cleanup witness, not provider qualification or general native
leak proof. Healthy and correctly propagated open-failure controls exit zero;
incomplete/native/output failures exit nonzero. All records have fixed labels,
opaque ordinals and actual signed/hex statuses; no pointers or provider strings.
The snapshot is saved before recovery, but its output is emitted after the safe
probe returns, so it is not a live-process acknowledgement checkpoint. The later
healthy-neighbor result appears only in the final result row, not the snapshot.

These cases construct no `ShutdownHandle`, call no cached initializer and catch
no panic as success. The original cached unwrap and shutdown-init panic behavior
remain a separate gap. The first-party binary retains `#![forbid(unsafe_code)]`;
only the owned provider's narrow native module contains diagnostic FFI. S56
qualifies the declared builds with the diagnostic feature both enabled and
disabled; S57/S58 record six actual native cases. These observations establish
neither general leak freedom nor full provider/TLS/product qualification.
