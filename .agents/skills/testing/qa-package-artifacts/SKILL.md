---
name: "qa-package-artifacts"
description: "Independently verify emitted Windows binaries and complete MSIX packages: metadata, signatures, provenance, lifecycle and actual directly distributed artifacts."
---

# Inspect built Windows artifacts

Read [the testing contract](../CONTRACT.md).

For field inventory, provenance, source storage and generation/readback details,
use [maintain-windows-metadata](../../implementation/maintain-windows-metadata/SKILL.md).
Keep this workflow as the final artifact/native qualification owner; authored
records and metadata parsing alone do not prove a complete or trusted package.
For service and diagnostic metadata, apply [the current field/readback contract](../../../../docs/plans/windows-package-metadata.md#12-service-and-diagnostics-metadata-refinement--7-november-2026).
Compare expected per-role fields with final embedded resources, installed SCM
stored/resolved labels and actual publisher/event rendering under admitted locales.
Preserve query failure, missing, empty, unresolved, mismatch and not-run outcomes;
challenge missing/replaced resources beside a healthy installed candidate. A
catalogue count, signature description or self-reported version/hash proves no
installed identity, signer trust or package completeness.

Apply [the adopted delivery controls](../../../../docs/plans/windows-package-metadata.md#135-adopted-metadata-delivery-controls--7-november-2026)
at MD-P4–MD-P5: derive required component/field/locale/resource bindings from the
admitted record, then read actual emitted bytes independently. Challenge
equal-count wrong ownership and mutually consistent declarations that disagree
with the artifact. Verify consumed-input warm-build invalidation and actual
selected compiler/SDK/target/profile identity through the existing build owner.
Inspect the exact approved final payload for internal authoring/private-value
leakage; a public source allowlist cannot qualify a later whole-directory copy.
The source delivery report's `public_artifacts` describes exposure, not the
approved shipping inventory; generated Rust/RC source remains a build input.
Retain one frozen metadata generation and separate compiled, packaged, signed,
distributed and installed observations. Source-only delivery
results leave these real consumer/native gates open.

Identify frozen source/configuration/toolchain/dependency/feature inputs, actual final binary/package hashes. Inspect emitted PE/runtime protections, architecture, versions, manifests/resources, DLL loading dependencies, expected component/service inventory.

Verify the complete [per-file signature inventory](../../../../docs/windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory)
under [architecture §19.7](../../../../docs/windows-time-architecture.md#197-signatures-for-the-complete-shipped-inventory).
Include every shipped signable format, nonbinary files and nested/stream content;
extension globs alone cannot find all PE images. Record the expected project or
approved upstream signer and actual embedded/catalog/package source separately.
Preserve approved upstream signatures; do not replace them just to obtain a pass.
Challenge missing/removed/invalid or wrong-signer signatures, omitted nested PE
and changed signed scripts beside the fully covered healthy inventory. Reconcile
required inner signatures again on the actual distributed package. Missing
signing capability under the declared profile is open work/release blocked, not N/A; signature presence
alone proves no runtime enforcement. Reuse existing CHECK-18/23/26 and receipt.

When a release decision consumes CI evidence, inspect the actual run attempt,
source revision, required step outcomes and final artifact identities. Exercise
[matching and mismatched records](../../../../docs/plans/release-provenance.md#check-what-the-release-job-actually-produced)
at that decision. A green job cannot supply a skipped required check. Keep
optional provenance optional. For a staged update, trace the verified object
through the [actual OS read](../../../../tasks/development-backlog.md#verify-the-package-handoff)
and report any gap between handle retention and what Windows consumed.

Apply [the interim self-signed MSI procedure](../../../../docs/windows-time-signing-guide.md#71-interim-self-signed-msi-profile)
only under its declared owner-approved profile. Verify expected-key integrity in
the recorded controlled context, then retain the unchanged clean-machine chain
distrust and actual policy/installation outcome. Do not call that public trust,
equate every self-signed artifact with a lab-only fixture or reject the profile
solely for lacking a public CA certificate. Wrong-key, invalid/removed signatures
and other required-control failures remain blockers; no blanket ignore of tool
errors or customer certificate import follows.

Apply [PE-padding and final-byte qualification](../../../../docs/windows-time-signing-guide.md#52-pe-certificate-padding-and-exact-final-bytes)
at the existing admitted artifact stage. Record embedded versus catalog/package
verification and the effective strict Windows policy; a catalog-derived `Valid`
result does not prove embedded-padding rejection. Pair the applicable harmless
padding-negative case with a healthy signed PE, without executing either file.
Bind full-file hashes and lengths to the protected approved release record and
retain stage-specific custody. Every shipped PE now requires its own embedded
signature; package/catalog trust cannot substitute. Current native holds remain.

Trace any reached artifact-data consumer through
[the canonical content-trust rule](../../../../docs/windows-time-architecture.md#196-authenticated-artifact-content-and-consumer-trust)
and [security-boundary QA](../qa-security-boundaries/SKILL.md). Use harmless markers
and inert effect sinks at the real admission boundary to challenge inherited
trust in excluded content or substituted components; admitted healthy input
must still work. Keep these consumer observations separate from signature
verification, and record source-based non-applicability where no such consumer
exists. Do not create a downloader or custom verifier merely to exercise a case.

The selected target is one complete hardened MSIX with UI/engine/broker/administration helper for direct distribution, under [architecture §19.4](../../../../docs/windows-time-architecture.md#194-future-complete-msix-gate) and [OD-05 §7.9](../../../../docs/nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026). Store publication is rejected; signing/trust choices are deferred. Compare actual payloads/installed results; source selection proves no package or qualified implementation. Check package/catalog and project-specific identity, tamper controls, clean-machine operation, one product lifecycle and source/SBOM/provenance obligations. Use [MSIX plan §3](../../../../docs/plans/windows-msix-store.md#3-package-trust-and-the-privileged-helper) for integrity, immutable code and the actual per-role DLL/mitigation profile.

Follow [the existing stages in §7](../../../../docs/plans/windows-msix-store.md#7-bounded-continuation-and-existing-acceptance-owners). Inspect the complete local candidate; test-signed Windows mechanics run only when prerequisites and execution holds permit. Signing choices do not block independent source/resource preparation. No Store trial, approval, refusal or delivered-Store-artifact gate applies. Requalify Store-dependent CIG/catalog/activation assumptions for the eventual direct-signing profile; preserve required protections and leave unavailable cases open. Independently inspect the signed/distributed package and run affected trust, load, runtime and servicing cases before release. Keep build, signed, distributed and installed hashes distinct. Schema success is no application pass. Current Core priority, Windows stop, separate fuzz hold and storage pause remain.

Use the [configured release-inventory workflow](../references/configured-tooling.md#coverage-mutation-and-release-inventory)
and existing `scripts/generate-sbom.py` wrapper for its current Windows x64
policy target, matching build features and fresh owned external outputs. Other
targets require explicit policy/wrapper admission. Require real
manifests, lockfile and cached dependencies; a fixture inventory is not a product
SBOM. Reconcile its admitted frozen Rust dependency inventory against the actual
native libraries, generated/build inputs and complete package payload. The wrapper does not
establish full-product completeness, final-byte/signature parity or publication
authority by itself.

For direct MSIX, verify the exact installed package/publisher/release and content trust, not just a generally trusted signer. Challenge tampered, wrong-project, copied-out and unapproved old-release artifacts beside the intended healthy package. Common catalog trust does not establish independently embedded signatures on every extracted PE or helper authority. CIG admission must match the actual selected mode and runtime image closure, not the Cargo crate list.

MSI delivery remains a later owner decision, not a parallel deliverable or automatic fallback. Every selected route needs the required individual signatures plus its package checks. SignPath may supply inner-file signatures even on MSIX if qualified. The unsigned-MSI/OpenPGP exception is superseded; detached verification cannot replace native signatures. No profile waives native gates or David's release approval.

For a conditional SignPath configuration review, use [artifact signing restrictions](../../implementation/maintain-windows-metadata/references/artifact-signing-restrictions.md).
Reconcile the effective selectors, per-file expectations and signature operations
with the approved payload; exercise its relevant mismatch cases before adoption.
Provider acceptance leaves independent final-byte, project-identity and installed
qualification with their existing owners.

For update/repair/Reset/removal and fault/restoration claims use [Windows evidence](../references/windows-evidence.md). Test-signed experiments qualify only declared mechanics; they do not establish public trust or final loading-policy admission. Signing/packaging can change bytes; record reproducibility, build lineage and final authenticated identity separately.

Reject mismatched/tampered artifacts beside legitimate neighboring package controls. For the [adopted TUF updater](../../../../docs/windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater), verify one consent for the exact target, independent helper admission, final post-signing length/hash, protected custody through the OS read and surviving recovery after helper termination. Distinguish protocol history, installed identity and floor commits; require both trust/time/storage and Windows lifecycle qualification before live Apply. Report exact inspected outputs, stage-specific gaps and unavailable Windows/security-profile evidence; a concrete direct-MSIX incompatibility returns the affected decision to David rather than silently selecting MSI or restoring Store publication.
