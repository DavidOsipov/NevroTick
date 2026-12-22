---
name: "dependency-updates"
description: "Research, update and qualify a bounded Cargo dependency set: features, MSRV, Windows support, licenses and supply-chain changes."
---

# Rust dependency updates

Use architecture section 18, especially 18.3 and 18.5–18.10. Package/version register
is retained research, not installed/qualified graph or permission for defaults.
Without Cargo, produce requested research/admission proposal; create no workspace
or installed packages merely to update skills. Existing task authorization controls
actual updates.

Inspect branch/HEAD, staged/unstaged/untracked ownership, manifests, Cargo.lock,
toolchain/MSRV/edition, target/features, patches, git sources, Cargo configuration
and build/tool policy. Preserve work, lockfile and receipts. Use owned isolated
candidate when updates conflict with another worker's graph/tests. Never
reset/stash/overwrite or expose registry credentials.

Record baseline graph identity, enabled features, runtime/build/proc-macro/native
components, advisory database revision and findings. Research bounded cohort against
primary release notes, manifests/source, security policy, Windows support and
license grants. Separate patch/minor/major/zero-major, prerelease and git-source
changes; SemVer proves no behavioral/license compatibility.

Triage each advisory against the selected target/features and actual consumer,
including host/build execution and local patches; a lockfile match alone does not
establish runtime reachability. Distinguish security defects from maintenance or
yanked notices. Exclusion needs current graph/source evidence and its scope;
metadata-only placement or an old policy annotation is not an emitted-binary pass.
Record incomplete/truncated/error responses separately from no-match results and
corroborate consequential ranges/mechanisms in primary records. Preserve the
existing warning/remediation policy instead of fabricating ignores or urgent
runtime replacements from a maintenance notice. See the
[dated OSV disposition](../../../../docs/supporting-reviews/windows-os-integration-risk-research.md#5-exact-version-dependency-lookups)
for the method, not a permanent package allowlist.

For generated or unresolved dependency/API claims, first use
[API evidence and diagnostic triage](../../implementation/implement-rust/references/api-evidence.md).
Separate Rust names, Cargo keys/package aliases, feature/target/version gates and
actual package identity. Neither a compiler error nor a registry near-match
authorizes adding or replacing a package.

Before resolution, decide cohort and visible holds. Re-evaluate affected Serde/parser
behavior, TLS provider/trust/licensing, NTS packet AEAD and Win32/service boundaries.
Preserve held/optional candidates and the selected validation model. The
[adopted TUF design](../../../../docs/windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
does not admit a library: qualify its exact per-process runtime, complete crypto/
license graph, time injection, retained-root reconstruction, durable storage and
publisher interoperability. [OD-05 §7.13](../../../../docs/nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026)
permits a narrow on-demand Tokio qualification for the ordinary update worker
and independent maintenance verifier only. Preserve Engine ownership and keep
Tokio outside the UI, clock Broker and other helper paths. Native-crypto and
licence admission remain required for each candidate graph.

Apply [OD-19's accepted 14-day registry cooldown](../../../../docs/nevrotick-owner-decisions.md#23-od-19--14-day-registry-dependency-cooldown)
before graph approval, including new transitives and imported locks. Follow the
[guarded update and whole-delta exception procedure](references/cargo-operations.md#registry-dependency-cooldown--13-november-2026);
an accepted locked baseline, metadata refresh or archive checksum supplies no new
publication-age evidence. Do not ask the owner to choose the settled duration again.

The owner's revised DEC-18 selects garde 0.23.0 for shared pure DTO/settings
validation inside mandatory private construction. Admit it with defaults disabled
and only `derive` initially; inspect the resolved graph and feature unification
before adding rules/features. It is no longer an optional settings experiment.
Run the [contract enforcement](../../implementation/implement-rust-contracts/references/contract-enforcement.md)
fixtures for field coverage, actual constructor invocation, bypasses, finite
values and bounded errors. Selection does not claim an installed or qualified
application graph; retain the no-scaffolding rule when Cargo source is absent.

Use [Cargo operations and evidence](references/cargo-operations.md) for scoped
resolution, feature/source inspection and qualification. Review whole lockfile delta,
including unexpected transitives; preserve justified patches and explain changes.
New build scripts/proc macros/native compilation execute code: review provenance
before build, not only runtime-crate audits afterward.

After the intended resolution/acquisition, use the
[configured-tool workflows](../../testing/references/configured-tooling.md) for
applicable pinned format/compiler/Clippy/rustdoc, selected tests/build and graph
checks on the final target/feature rows. Keep the final analysis frozen; dependency
updates themselves are explicit resolution operations, not frozen checks.
Run configured cargo-deny for the selected graph rows; any selected complementary
cargo-audit supplies lockfile advisory evidence, not a feature-row graph check.
Use admitted RustSec/index snapshots with verified refresh receipts no older
than 24 hours. Missing acquisition/freshness evidence remains incomplete; never
silently fetch during frozen analysis or suppress inherited findings.

When the dependency-review policy applies, use admitted cargo-vet for the exact
final graph through the guide's
[analysis lane](../../testing/references/configured-tooling.md#additional-rust-analysis).
Missing reviews remain a blocking policy result, separate from advisory/license
checks. Preserve canonical audit data; use an owned writable store copy and
verify its full entry/byte inventory before and after even locked checks.
Never manufacture audits, imports or exemptions to clear an update.

Add causal parser/protocol/Windows tests
where changed guarantee requires; no blind expensive-gate campaign. Advisory/license
checks need actual graph/fresh database; shared-database tools provide no independent
assurance.

Report admitted versions/checksums/origins/features/license grants, reasons, holds,
transitive delta, old/new findings, executed checks and Windows/release evidence gaps.
Separate inherited failures. Dependency maintenance implies no staging, commit,
signing, publication or release.

Adapted David Osipov skill material: [licence and notices](THIRD_PARTY_NOTICES.md).
