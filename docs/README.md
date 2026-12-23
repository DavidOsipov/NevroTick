# NevroTick documentation guide

## Plans, acceptance and execution evidence

| Question | Where to start |
| --- | --- |
| What should I work on next? | [Current work and blockers](../tasks/README.md#current-work) → [development order and exit](plans/development-plan.md#current-v1-continuation) |
| What behavior is required? | [Accepted decisions](nevrotick-owner-decisions.md), [technical contracts](windows-time-architecture.md), [user journeys](windows-time-features.md) |
| What must I check? | [Method selection](plans/development-plan.md#5-required-skill-reading-and-use-by-phase), [phase gates](plans/development-plan.md#6-phase-implementation-and-acceptance-gates), [CHECK](windows-time-architecture.md#202-acceptance-catalog) and [AC](windows-time-features.md#8-acceptance-scenarios-and-evidence) |
| Where is the result? | [Phase and task owners](../tasks/README.md#phase-and-stage-ownership) → the named checkpoint for its exact candidate |
| How do I review changes? | [Incremental review and independent audit](../AGENTS.md#review-commits), [progress and effort](plans/development-plan.md#planning-effort-and-reporting-progress) |
| What can ship? | [Release policy](release-policy.md), [signing](windows-time-signing-guide.md) and the installed candidate's acceptance evidence |

Choose the relevant [workstream](#agent-workstream-routing) and follow
its links as needed. For a large task file, locate the named heading, read
through its result and remaining obligations, then search for later references
to that checkpoint or requirement. A timestamp alone cannot resolve a
conflict with an accepted decision.

## Current baseline and amendments

The [owner decisions](nevrotick-owner-decisions.md) control the scopes they
accept. Follow [architecture revision 1.4](windows-time-architecture.md) for
technical contracts, [development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
for execution order and each task for evidence. Keep proposal, source,
controlled test, native qualification and release claims separate.

Use [OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
and the [source, storage and lifecycle work](../tasks/server-catalogue-and-statistics.md#v1-source-selection-storage-and-lifecycle-qualification--2-december-2026)
for the amended V1 scope. The [emergency plan](plans/emergency-handling.md)
and [Chrony comparison](supporting-reviews/chrony-core-engine-deviations.md)
route follow-up to the existing owners. [OD-10](nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026)
keeps formal work after V1. Required nonformal checks remain in force.

### Where to put an update

- Change a decision or technical requirement in its authoritative document.
  Preserve its ID, applicability, rationale and predecessor.
- Keep the evidence for one candidate in the owning task. Include the first
  failure, corrected result, skipped work and what would invalidate reuse.
  Keep raw logs and generated evidence in their approved storage.
- Change the task map only for a changed outcome, blocker or next step. Change
  the plan only for a changed priority, prerequisite, contract or gate. Link
  to the result from other affected locations instead of retelling the run.
- Update this guide when navigation or document ownership changes. Keep
  the [guide history](guide-history-2026-12-21.md),
  [task map history](../tasks/task-map-history-2026-12-21.md) and
  [earlier plan records](plans/development-history-2026-12-21.md) as dated
  snapshots. Do not add new results to these archives.

## Agent workstream routing

Use the [current continuation](plans/development-plan.md#current-v1-continuation),
[task map](../tasks/README.md) and [workspace roster](../Cargo.toml). The
[source owner map](plans/development-plan.md#1-purpose-authority-and-current-state)
distinguishes shipped candidates, fixtures and planned components. Use the
affected routes below at stage entry.

- **Core, Engine and time.** Follow [S1.3](../tasks/s1.3-source-selection-readiness.md),
  [Engine receiving and shared publication](../tasks/engine-transport-pilot.md#shared-engine-to-core-publication),
  and [S1.4 leap policy](../tasks/s1.4-leap-policy.md). Qualify actual clock
  mapping, withdrawal, trust, scale and once-only Core admission. Scope the
  engine-only current-thread runtime and TLS provider graph through
  [architecture §18.6.1](windows-time-architecture.md#1861-engine-runtime-decision-and-alternatives)
  and [§18.7.1](windows-time-architecture.md#1871-license-gate-and-finite-provider-choice).
  Use [OD-23](nevrotick-owner-decisions.md#27-od-23--production-quorum-and-evidence-policy)
  for working-population agreement and [OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
  for brokered recovery.
- **Windows adapters and IPC.** Reuse [role-owned adapters](windows-time-architecture.md#34-shared-windows-adapters-and-diagnostics)
  and the [IPC contracts](windows-time-architecture.md#54-native-ipc-implementation-and-qualification).
  The [Rust service and IPC comparisons](supporting-reviews/windows-rust-ipc-upstream-lessons.md)
  map pipe loss, service shutdown, GUI reconnect and status snapshots to
  pinned examples and the existing task owners.
  The [Windows service security and IPC guide](supporting-reviews/windows-service-security-and-ipc.md)
  maps installed privileges, recovery without a GUI, per-request authorization,
  reply loss and mixed versions to Rust, C++ and C# source and tests.
  Use the [W11 task](../tasks/windows11-integration.md), its
  [second-pass assignments](../tasks/windows11-integration.md#44-microsoft-learn-second-pass-integration--3-november-2026)
  and the [two-family matrix](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026).
  Reconcile SDK declarations with generated bindings. Qualify effective caller
  identity, endpoint ownership, fatal reversion and original native completion
  under [hardening §9.9](windows-time-development-hardening.md#99-ipc-identity-framing-and-native-lifetime-verification).
  W11-W01 resumes on changed reference or method evidence, or an owner decision.
- **Future DNS.** Use the [DNS stages and acceptance owners](plans/system-dns-cache-design.md#12-staged-delivery-and-next-action) and [DNSSEC contract](plans/system-dns-cache-design.md#32-dnssec-contract). Review the [cross-RFC DNSSEC vulnerability follow-up](plans/dns-upstream-lessons.md#dnssec-cross-rfc-vulnerability-follow-up--23-december-2026) before DNS-2 validator admission or optional DNS-R06 aggressive-cache work. Preserve ordinary validation, signer-zone authority, exact-signature provenance, NSEC/NSEC3 proof coherence, NTA/unchecked-state boundaries and existing DNS-C qualification. This is post-V1 future work; it does not reorder §7, authorize a new dependency or establish a qualified resolver.
- **Protected storage.** Use [architecture §12.1.2](windows-time-architecture.md#1212-protected-optional-storage-and-explicit-fallback),
  the [storage task](../tasks/windows-protected-storage.md) and the
  [imported queue](plans/development-plan.md#imported-hardening-work-queue).
  ST-W01 documentation is complete and its engineering freeze is open.
  ST-W02 is unadmitted. Apply ST-W03–ST-W07 before related filesystem, CNG,
  mitigation, IPC-completion, sensitive-memory or diagnostic adapters.
  Retain the storage pause, actual completion, mandatory-state ownership
  and the candidate gates for RedirectionGuard and hardware rollback epochs.
- **UI.** Use [architecture §16.5](windows-time-architecture.md#165-restricted-first-ui-milestone-ui-m0),
  the [Slint handoff](../tasks/slint-gui-handoff.md) and
  [S0.5 addenda](../tasks/s0.5-ui-comparison.md). Follow the
  [design and brand references](#ui-design-and-brand-references) for v0.4.
  Apply the [localization design](plans/ui-localization.md) to actual
  catalog, Rust and toolkit consumers. Check the
  [archived React dependency findings](../tasks/ui-m0.md#publication-and-hosted-qualification)
  before executing the historical viewer.
- **Windows hardening and delivery.** Apply
  [hardening §6.2–6.4](windows-time-development-hardening.md#62-target-specific-windows-compilerlinker-settings)
  and the [build task](../tasks/build-optimization.md#required-v3-and-maximum-compatible-hardening--6-november-2026)
  to exact process roles and emitted bytes. W11-W10 owns complete direct MSIX
  and TUF delivery. Preserve [all-file signing](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory),
  [native trust checks](windows-time-signing-guide.md#61-direct-msix-trust-and-publication-boundaries),
  and [release authority](release-policy.md). Use the
  [updater plan](windows-time-update-assessment.md) for the single Update now
  decision and qualified client, time and recovery prerequisites.
- **Diagnostics.** Follow [architecture §12.3](windows-time-architecture.md#123-logging-and-support)
  and [hardening §9.8](windows-time-development-hardening.md#98-diagnostics-and-shared-adapter-verification).
  Use typed fields, per-process sinks, required-event routing and authorized
  expiring DEBUG sessions. Derive current UI and clock-journal state from
  their actual owners.

## Reading guide

| Order | Document | Scope and status |
| --- | --- | --- |
| A | [nevrotick-owner-decisions.md](nevrotick-owner-decisions.md) | Owner instructions of 29 October; accepted choices, recommendations and unresolved policy distinguished. |
| B | [nevrotick-research-handoff.md](nevrotick-research-handoff.md) | Bounded future research, NTS operator candidates, evidence requirements and owner decision cards. |
| C | [release-policy.md](release-policy.md) | Current support status and proposed stable-maintenance model; exact-candidate promotion, withdrawal, corrective recovery and publishing-authority incidents. Required operational rehearsals and product qualification remain open. |
| 1 | [windows-time-features.md](windows-time-features.md) | V1 product feature plan: ten capabilities, main journeys, authority, recovery, AC-01–AC-26 acceptance scenarios and staged delivery. |
| 2 | [windows-time-architecture.md](windows-time-architecture.md) | Canonical creation specification, revision 1.4: technical contracts, threat model, NTP/NTS, Windows authority and release gates. |
| 3 | [windows-time-diagrams.md](windows-time-diagrams.md) | Editable Mermaid architecture views aligned with revision 1.4. |
| 4 | [windows-time-development-hardening.md](windows-time-development-hardening.md) | Strict Rust/Windows agentic development policy, CI, auditors, tool qualification and evidence requirements. See the current tooling record for adopted bootstrap checks; application/native/release qualification remains pending. |
| 5 | [asvs-5.0.0-applicability.md](asvs-5.0.0-applicability.md) | All 345 ASVS 5.0.0 requirements mapped to proposed applicability/verification; not completed compliance. |
| 6 | [windows-time-signing-guide.md](windows-time-signing-guide.md) | Selected direct MSIX trust/workflow and retained MSI alternatives; signing resolution is deferred and final artifact qualification remains open. |
| 7 | [windows-time-update-assessment.md](windows-time-update-assessment.md) | Historical TUF research plus §12's adopted direct-MSIX updater disposition; exact client/time/storage/signing/native qualification remains open. |
| 8 | [windows-time-review.md](windows-time-review.md) | Independent architecture review and revision 1.4 reconciliation. Its earlier reviewed-baseline label is intentional. |

Accepted owner decisions govern their stated scope; recommendations and open questions remain proposals. The architecture controls the corresponding technical/security contracts. The feature plan supplies proposed presentation and product scope; unresolved provider, numerical, Windows, licensing and signing decisions retain their gates. The selected target under OD-05 §7.9 is one complete hardened MSIX for direct distribution with services; Microsoft Store publication is rejected and signing resolution is deferred while preparation continues. [OD-05 §7.7](nevrotick-owner-decisions.md#77-sign-every-supported-shipped-artifact--8-november-2026) requires the signed package and every supported individual artifact signature, including nonbinary files; use [architecture §19.7](windows-time-architecture.md#197-signatures-for-the-complete-shipped-inventory) and [signing guide §4.1](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory). MSI delivery remains a later owner choice; the unsigned-MSI/OpenPGP exception is superseded. None of these routes is qualified by documentation. Historical reviews/receipts retain their original candidate scope.

## UI design and brand references

David selected design v0.4 as the current HTML reference on 5 November 2026.
Use it for screen composition and interaction flows, and the AVIF kit for brand
artwork and variants. Design v0.2 remains historical with its original scene IDs.

| Reference | Start here |
| --- | --- |
| Design guidance | [Current design v0.4](nevrotick-design-v0.4/README.md), [usage and scenes](nevrotick-design-v0.4/README-RU.md), [tray/exit update](nevrotick-design-v0.4/review/tray/REPORT-RU.md), [status/notification audit](nevrotick-design-v0.4/review/status-notifications/REPORT-RU.md). |
| Visual and interaction examples | [Interactive HTML preview](nevrotick-design-v0.4/NevroTick-UI-v0.4.html), [editable sources](nevrotick-design-v0.4/src/), [tests](nevrotick-design-v0.4/tests/). |
| Historical design | [Design v0.2](nevrotick-design-v0.2/README.md), [retained UI specification](nevrotick-design-v0.2/docs/02-ui-spec.md) and [old screen/scene catalogue](nevrotick-design-v0.2/screens/README.md). |
| Brand assets | [AVIF kit README](NevroTick-AVIF-kit-v1/README.md) and [asset manifest](NevroTick-AVIF-kit-v1/manifest.json), including transparent, light/dark and size variants. |
| Asset rights and provenance | [Brand notice](NevroTick-AVIF-kit-v1/BRAND-LICENSE.txt) and the kit's per-image metadata; keep these separate from the application source-code licence. |

Apply the references within the current UI-M0 scope and D1–D3 deferrals. HTML
validators, dependencies and mock outcomes do not define the Rust/Slint
implementation selected under OD-13. Imported Win32 descriptions reflect the
pre-migration baseline. Simulated service, ownership, notification and updater flows in v0.4 do
not implement or qualify native behavior. The live canonical architecture and accepted owner
decisions retain precedence over archived copies in the design bundle.

## Supporting reviews and comparison

These preserve first-pass findings and correction checks, not competing specifications or claims of runtime qualification.

- [tuf-protocol-review.md](supporting-reviews/tuf-protocol-review.md): protocol, time assurance and recovery.
- [tuf-dependency-review.md](supporting-reviews/tuf-dependency-review.md): Rust clients, crypto graphs and evidence limits.
- [tuf-windows-review.md](supporting-reviews/tuf-windows-review.md): authority, staging, MSI handoff and lifecycle.
- [signing-guide-review.md](supporting-reviews/signing-guide-review.md): provider onboarding and signing-guide corrections.
- [development-compiler-review.md](supporting-reviews/development-compiler-review.md): compiler/lint/profile and Windows mitigation review.
- [development-evidence-review.md](supporting-reviews/development-evidence-review.md): CI trust, isolation, mutation contract and correction verification.
- [basic-features-review.md](supporting-reviews/basic-features-review.md): integrated product feature, UX, authority and acceptance review.
- [ui-toolkit-comparison.md](supporting-reviews/ui-toolkit-comparison.md): historical Win32/egui measurements and decision, now superseded by OD-13's Slint default; subsequent GPUI, Reactor and Slint evidence stays in the S0.5 task.
- [slint-iced-assessment-2026-11-05.md](supporting-reviews/slint-iced-assessment-2026-11-05.md): consolidated resource, source-quality, accessibility, verification and community/development assessment; David's reaffirmation of Slint, exact source pins, evidence limits and existing migration follow-through.
- [x86-runtime-optimization.md](supporting-reviews/x86-runtime-optimization.md): v3 baseline and ahead-of-time runtime dispatch, precise feature/OS gates, numerical constraints, compatibility and benchmark qualification; implementation follows OD-07 and the existing build task.
- [architecture-contract-review.md](supporting-reviews/architecture-contract-review.md): critical disposition of the external assessment, primary-source basis, contract amendments and remaining decision/native-evidence gates.
- [state-guided-fuzzing-experiment.md](supporting-reviews/state-guided-fuzzing-experiment.md): completed four-defect mutation/oracle comparison, retained defaults, per-class results, reusable lessons and frozen evidence references.
- [verus-assessment.md](supporting-reviews/verus-assessment.md): historical source assessment and dated bounded Core pilot, retained Kani evidence, same-contract comparison, proof/trust boundaries and conditional adoption criteria.
- [hifitime-lessons.md](supporting-reviews/hifitime-lessons.md): critically checked proof-specification, harness-reachability, conversion-anchor and leap-data lessons; current proof-status corrections and bounded adoption through existing domain/leap owners, without a new numerical dependency.
- [ntp-usg-reuse-assessment.md](supporting-reviews/ntp-usg-reuse-assessment.md): pinned comparison of protected exchanges, cookie/control lifecycles, numerical consumers, clock feedback, benchmarks and feature-specific CI; concrete cases routed to existing S0.1/S1.3/S1.4/S2.2/P4 owners, with file-grant and dependency limits. Selects no donor code, controller or new dependency.
- [chrony-ntpsec-noncore-research.md](supporting-reviews/chrony-ntpsec-noncore-research.md): Langer/TPKI and wider non-core literature, evidence limits, pre-V1 actual-consumer regressions and early acceptance-case preparation under OD-18/LIT-0. The [development handoff](plans/development-plan.md#46-apply-the-chronyntpsec-non-core-literature) routes existing W11, engine, catalogue and time-assurance owners; longer implementations retain explicit prerequisites and current roadmap order.
- [tychron-fulltext-assessment.md](supporting-reviews/tychron-fulltext-assessment.md): complete Tychron chapter assessment, exact offset/asymmetry limitation, qualified Chrony/NTPsec results, population and plot checks, and concrete MATH-W04/W05 comparison cases. It resolves the earlier full-text gap while keeping model implementation and adoption conditional under the existing post-V1 experiment.
- [ntpv5-benefits-and-adoption.md](supporting-reviews/ntpv5-benefits-and-adoption.md): dated NevroTick/ntpd-rs/draft comparison, F323 experiment proposal, authenticated metadata ownership, version-specific compatibility and independent benefit measurements. Exact source pins and draft identity bound the findings; existing protocol, Engine, Core and Windows owners retain implementation and qualification.

Some records retain workspace paths, initial hashes and source identifiers for provenance. Read correction addenda alongside the first-pass findings. Main documents control current requirements; the tooling record identifies completed tool controls separately from pending application, native-product and signing qualification.

## Format and integrity

All documents are UTF-8 Markdown. Mermaid remains editable fenced source. Keep the extracted directory together for relative document links.

An exported bundle may supply `SHA256SUMS.txt` for byte-integrity comparison; this checkout currently has no root documentation manifest, so it establishes no bundle-integrity result. The design subdirectories maintain their own separate manifests. Checksums do not authenticate a publisher or replace a digital signature.

Older PDF/CSV exports, intermediate candidates, helper scripts, credentials and executable tools are excluded. No application build, Windows installation, clock change, scanner execution, signing request or conformance test was performed to create the feature-plan addition.
