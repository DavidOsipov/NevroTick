# Direct MSIX distribution: hardening and delivery plan

**Status, amended 29 November 2026:** complete MSIX for direct distribution; Microsoft Store publication rejected. TUF-authenticated, user-initiated complete-package updater design adopted in §7.7. Section 7.8 records the owner-selected joint provisioning/recovery feasibility direction, W32Time-before-normal-start requirement and Windows Sandbox proof plan. Signing, client/time/trust integration and the actual supported Windows mechanism remain unresolved; implementation and native qualification remain open.<br>
**Recorded:** 3 November 2026 (UTC+04:00); sources checked 2 November 2026 UTC.  
**Repository basis:** `070927855ed99e1a0683d9f291d3462d33343118`.  
**Hardening amendment:** 3 November 2026, against `661281ad0e6504338d352b943154522b800974fa`; new Microsoft Learn sources checked on that date.<br>
**Source-profile continuation:** 3 November 2026, Asia/Tbilisi, against `01bcb679cdf09720a1ae54dfdcae25b0864f4d77`; sections 3.1.1 and 7.1 onward record the concrete profile and remaining supported-mechanism gaps.<br>
**Lifecycle research continuation:** 3 November 2026, against `474698543a07a69830d606388c5c2539e9a4e2ec`; section 7.4 records supported building blocks, unselected alternatives and distinguishing observations. David requested this research be retained in English; no alternative is adopted by that request.<br>
**Operational continuation:** 4 November 2026, against `dcda54448241d54c0554d141f636fab55364d1f4`; the [release policy](../release-policy.md) adds support proposals, Store containment and incident/recovery procedures, with actual rehearsals and product evidence still pending.<br>
**Method:** Microsoft Learn MCP searches and full-page retrieval, supplemented by
the official SignPath conditions. Search snippets were not the final evidence.

## 1. Decision, authority and evidence limits

**Owner decision, 21 November 2026:** NevroTick will **not be published in
Microsoft Store**. David rejects the Store App Developer Agreement's broad
publisher obligation to defend and indemnify Microsoft and other covered
parties, including legal costs. The reviewed agreement is version 8.11,
effective 17 April 2026, §10(c). This is the owner's distribution decision, not
an assertion about enforceability in every jurisdiction. [S122]

Prepare **one complete MSIX for direct distribution**, including the UI, engine,
broker, helper and required payloads. The
[OD-05 §7.9 amendment](../nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
supersedes the 3 November Store-attempt/reconsider-after-refusal direction.
No Store account, trial submission, certification, refusal or Store-produced
artifact is a prerequisite. Store research below is retained for history and
comparison; its benefits and procedures do not authorize a Store route.

Signing and target-device trust will be resolved later. Continue source,
metadata and package preparation without a signing-provider selection or new
signing approval step. This deferral does not establish a signed artifact,
public Windows trust, an unsigned-release exception or native/release readiness.
The existing supported-file signature requirements in
[OD-05 §7.7](../nevrotick-owner-decisions.md#77-sign-every-supported-shipped-artifact--8-november-2026)
remain for eventual distribution. The 21 November decision selected no hosting,
updater or signing provider; the later [OD-05 §7.10](../nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
now adopts [§7.7's TUF-authenticated updater design](#77-tuf-authenticated-complete-package-updates--25-november-2026),
while concrete hosting/signing and native mechanisms remain unqualified.
Direct MSIX distribution is documented by Microsoft;
SDK tools and redistributed runtimes retain their separate licence obligations.
Rejecting Store terms does not clear those components. [S123, S124]

Preserve the complete-package and strongest-compatible-hardening contracts:
no MSI-service/MSIX-UI split, separate service prerequisite, broadened broker
rights or hidden orphan component. The former Store-compatible CIG assumptions
need a direct-distribution disposition against the actual signer/module graph;
ordinary publisher trust is not Store-signer admission. Services, custom
capabilities, protected state, update/removal and wrong-clock behavior still need
native qualification. MSI remains a possible later owner-selected alternative,
not an automatic fallback or prerequisite. Architecture
[§19.4](../windows-time-architecture.md#194-future-complete-msix-gate) owns those
technical gates.

This report records documented facts, project-specific inferences and unresolved
questions separately. It establishes no signing-provider acceptance, public publisher trust,
package build, native execution, offline activation or release approval. Current
portable Core priority, Windows execution stop, separate fuzz no-retry hold,
storage-experiment pause and UI-M0/D1–D3 boundaries remain unchanged. The existing
[Windows task](../../tasks/windows11-integration.md#w11-w10-re-enter-conditional-mechanisms-only-for-a-concrete-need)
owns continuation under W11-W10, now selected for MSIX preparation, with W11-W05 for lifecycle and
[development §8.5](development-plan.md#85-windows-11-integration-research-and-qualification)
for phase placement. This is not another acceptance catalog or execution plan.

## 2. Distribution economics and publisher identity

**Current route:** direct MSIX; signing and publisher identity remain unresolved.
The Store comparisons, onboarding instructions and dated prices in this section
are historical research, not tasks or prerequisites under OD-05 §7.9. Only a
later explicit owner decision could reopen Store publication.

| Route | Documented responsibility | Consequence |
| --- | --- | --- |
| Complete MSIX through Store | Microsoft re-signs after certification; no developer CA-trusted certificate/token/HSM purchase is required for the outer Store signature. [S01, S02] | Free outer-package signing does not supply the individual signatures required by amended OD-05; their production capability remains open. |
| Complete MSI/EXE listed in Store | Publisher supplies an immutable versioned HTTPS installer URL; installer and all included PE files need trusted Authenticode signatures. Microsoft does not re-sign them. [S03, S08] | Listing the current MSI does not solve signing. OpenPGP sidecars do not satisfy this Store requirement. |
| Developer-built MSIX distributed directly | Publisher establishes package signing and target-device trust. [S123, S124] | **Selected route.** Signing is deferred; preparation continues without claiming public trust or installability. |
| Complete MSI through SignPath Foundation | Free managed signing for accepted OSS projects, subject to provider conditions. [S27] | Existing conditional alternative; compare its actual eligibility and implementation cost with complete MSIX. |

The verified MSIX submission fact is absence of a **CA-trusted developer
certificate requirement**. It does not qualify every unsigned upload/container
combination accepted by every packaging tool. Manifest name, publisher and other
required identity values must exactly match Partner Center, including case and
punctuation. Native/manual packaging remains a future build task. [S02]

### Account onboarding

Current dedicated Microsoft pages waive the former **$19 Individual** and
**$99 Company** registration fees in the new flow, starting at
<https://storedeveloper.microsoft.com>. The Individual FAQ warns that direct
Partner Center, Xbox or Visual Studio entry can show the legacy flow. Recheck
these dated terms when onboarding; no refund entitlement is established. [S04,
S05]

Free registration still requires verification. Individual onboarding uses
government ID/selfie and a personal Microsoft account; Company uses business and
employment verification. Account type follows the actual publisher's activity
and identity, not merely the app's free/OSS status. Store policy §10.14 can require
Company for professional/business publication or a business-like identity;
Individual-to-Company conversion is unsupported. [S04–S07]

Country-specific developer/ID eligibility was not established for every market.
The Individual page's broad market count, consumer Store availability and
supported UI languages do not prove a particular applicant's eligibility.
Resolve the actual publisher and country before reserving production identity;
record verification privately without placing identity documents in this repo.
Opening a Company account does not itself grant restricted capabilities. [S04–S07,
S14]

### Value beyond the certificate

MSIX can retain the native Rust desktop product, whose default UI is now Slint under [OD-13](../nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit); packaging does not require a UWP or
WinUI rewrite. Store supplies package hosting/updates and a stable application
identity. Full-trust desktop packaging is not an AppContainer boundary and does
not grant elevation or clock authority. [S08, S14, S30]

**Inference:** less custom delivery/update code could be a larger benefit than
certificate savings. Product-specific state migration, service authority and
recovery remain engineering responsibilities; no measured effort reduction is
claimed.

## 3. Package trust and the privileged helper

Microsoft documents a **common catalog signature covering the files of an MSIX
application**. App Control can derive a signer rule from the package or its
installed `AppxSignature.p7x`. This provides real content trust, beyond a signature
on an otherwise unrelated outer archive. [S12]

That evidence does not establish an independently usable embedded Authenticode
signature in every EXE/DLL, or retained trust after copying a member elsewhere.
The amended owner policy requires both package/catalog verification and each
supported individual signature, including embedded Authenticode on every shipped
PE. Verify them independently under
[architecture §19.7](../windows-time-architecture.md#197-signatures-for-the-complete-shipped-inventory)
and the [format/inventory procedure](../windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory).
A missing required signature blocks release; generic trust success is insufficient.

Apply [architecture section 19.6](../windows-time-architecture.md#196-authenticated-artifact-content-and-consumer-trust)
to the contents actually consumed by helpers, loaders and metadata readers.
Package/catalog and embedded PE verification have different coverage; an
embedded-padding result requires its own applicable
[signing-guide check](../windows-time-signing-guide.md#52-pe-certificate-padding-and-exact-final-bytes).
No valid carrier signature authorizes excluded application data or a substituted
component. Reuse approved complete-byte custody at each actual delivery stage;
qualify required inner-signature preservation on the actual directly distributed
artifact. A catalog-only shipped PE no longer meets the owner requirement.

**Project inference:** the intended helper must belong to the approved installed
NevroTick package/release and permitted operation. An unrelated legitimately
Store-signed executable remains unauthorized, just as an unrelated
Foundation-signed executable does under the current guide. Preserve process/IPC
identity and protected installed paths; do not use a broad Microsoft/Store signer
class as project authorization. No particular package-aware verifier recipe was
qualified here.

The intended production profile retains **the strongest supported compatible
protections for direct distribution**. The former Store-signed CIG allowance is
not an adopted solution for publisher-signed binaries. Resolve the actual
Rust/native DLL closure, signer classes and activation mechanism per role; a
documented profile is not evidence that the binaries already support it. Test intended imports and allowed workflows beside tampered,
copied-out and wrong-project artifacts. Keep CIG, package identity, helper
authorization and release approval distinct. [S13, S31]

App Control also has an enterprise compatibility caveat: if its base-policy scope
uses any Package Family Name rule, packaged apps in that scope must use PFN rules
rather than mixing PFN and signer rules. This informs compatibility testing; the
product must not rewrite enterprise policy to make itself run. Store's documented
SmartScreen benefit does not guarantee absence of UAC or other Windows/security
policy refusals. [S01, S12]

### 3.1 Package integrity and sealed executable content

Require explicit content-integrity enforcement in the **final packaged manifest**:

```xml
<uap10:PackageIntegrity>
  <uap10:Content Enforcement="on" />
</uap10:PackageIntegrity>
```

This fragment belongs under `Package/Properties`, with
`xmlns:uap10="http://schemas.microsoft.com/appx/manifest/uap/windows10/10"` and the
prefix added to the existing `IgnorableNamespaces` list. It is required in final
package authoring; the current laboratory profiles are distinguished in §3.1.1.
The fragment is **not a deployable product manifest**. The documented minimum
is build 19041; NevroTick still needs its selected client/Server qualification
matrix under [OD-14](../nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope).
Use explicit `on`: the documented `default` behavior is `off`. Package signing
and repair behavior do not remove the obligation to inspect the delivered
manifest and observe tamper handling. [S34–S36]

The package/build owner must also establish:

- All executable product code is in protected installed package content or an
  admitted installed dependency. Forbid `windows.mutablePackageDirectories`,
  `modifiableApp` and enabled `uap10:AllowExternalContent` for this product. No
  plugin directory, downloaded EXE/DLL, executable cache, self-replacement or
  runtime code update outside the declared package lifecycle. These are project
  restrictions; the excluded Windows features are not inherently vulnerabilities.
- Separate immutable binaries/resources from writable state. Optional NTS/DNS
  caches remain disposable; protected policy and clock-recovery journals retain
  their distinct owners and ACL/lifetime requirements. Writable data is always
  untrusted input, even when produced by an earlier signed version.
- Resolve the approved installed identity and actual deployment/path type.
  `PackagePathType_Effective` may select mutable/external content, so it is not
  proof of protected installation. Do not hard-code a `WindowsApps` drive/path
  prefix as the trust boundary; supported package volumes can differ. [S37–S39]
- Minimize and inventory capabilities, extensions, package dependencies,
  COM/protocol/file activations and executable entry points. Declare only the
  justified service and narrowly needed elevation capabilities. Record each
  executable's `RuntimeBehavior`, `TrustLevel`, account, token and allowed work.
  Full-trust MSIX is not an AppContainer sandbox or a manifest-capability network
  firewall. AppContainer/LPAC remain separately qualified role candidates. [S14,
  S30, S40]
- Preserve safe dependency loading: no writable-directory search additions or
  user-selected native libraries. Qualify the packaged dependency graph and
  approved system DLL paths, including transitive and lazy loads. Packaged DLL
  search order differs from unpackaged search; `LoadPackagedLibrary` is available
  for appropriate packaged modules, not a universal system-DLL replacement.
  Full-path loading of the first DLL alone does not prove its dependencies safe.
  [S41, S42]

The frozen release inventory binds source/build inputs, actual PE files, native
dependencies, resources, manifest, package identity, SBOM and corresponding-source
obligations. Preserve prepared, signed and directly downloaded identities because
signing or any other admitted transformation may change bytes. A Cargo crate list is not an inventory of
runtime DLLs; inspect the emitted and actually loaded images.
The [guarded UI staging check](../../tasks/windows11-integration.md#bind-the-guarded-ui-to-the-selected-build-inputs--26-november-2026)
also binds the selected UI build receipts to the same dependency profile and
source before assembling the laboratory payload.
The [guarded archive readback](../../tasks/windows11-integration.md#verify-the-guarded-calendar-at-archive-readback--11-december-2026)
verifies the archived UI against its own recorded offline calendar generation
and the matching frozen inputs.
The [PRI archive check](../../tasks/windows11-integration.md#bind-the-complete-pri-readback-to-the-artworklab-archive--11-december-2026)
also joins the current ArtworkLab archive to its independently pinned
complete PRI readback. It uses the 51 archived artwork bytes and checks the
original Detailed XML and PRI. Native packing and installed resource
resolution remain separate observations.

**Resource-only event DLL:** this existing optional artifact is built outside
Cargo by [the metadata resource builder](../../metadata/build_event_resource.py)
and has [its own structural reader](../../metadata/event_resource_pe.py). Its
profile requires no code, entry point, imports or exports, one read-only `.rsrc`
section, fixed NX/ASLR/high-entropy characteristics and exact resource contents.
The shared EXE gate does not cover it, and executable CFG/CET instrumentation
must not be credited to a code-free image. The current unsigned reader rejects
certificate-directory data, overlays and an individually signed representation.
The optional resource archive route is separate from the signed-base fixture
route; neither establishes its final signing handoff. Preserve the validated
resources and no-code invariant through individual signing, complete-package
assembly and installed resolution under
[signing §4.1's existing inventory](../windows-time-signing-guide.md#resource-only-dll-signing-handoff--28-november-2026).
The default product provider remains unset; source preparation selects no
provider or installed registration. [S126, S127]

The [selected leap dataset and policy](leap-second-policy.md#3-knowledge-and-distribution-contract)
are **reviewed immutable generated data compiled into the admitted consumers**,
delivered through this same authenticated complete release. Bind pinned source
identities, generator version, normalized data/policy revision and digest, and
supported coverage to the build, signed and directly distributed records. No build
silently fetches mutable upstream data; no new downloader, arbitrary runtime file
path, hot replacement or TUF trust root follows. A corrupt payload is a package
integrity failure; valid unknown future coverage is a policy state, not an
installation failure or a reason to erase usable history. Authorized update and
rollback retain protected floors, consumed correction authority and recovery.

#### 3.1.1 Trusted Launch for the supported package profile

Require **Trusted Launch** in the strongest supported compatible package profile
and qualify its actual enforcement. Microsoft documents `trustedLaunch:TrustedLaunch` under
`Package/Properties`, with the value `true`, together with the explicit
`uap10:PackageIntegrity` / `uap10:Content Enforcement="on"` requirement above:

```xml
<trustedLaunch:TrustedLaunch>true</trustedLaunch:TrustedLaunch>
```

Bind that prefix to
`http://schemas.microsoft.com/appx/manifest/trustedlaunch/windows10`. The page
lists minimum build **26100**; its wording says "Windows 10 version 26100", so
use the build requirement and qualify each selected client/Server OS/SDK combination.
This does not settle the product's still-unqualified two-family platform
matrix. A profile claiming Trusted Launch must meet its platform prerequisites
and enforce it. An unsupported/ignored declaration is unavailable, not a passed
protection; any later proposed older-OS profile needs an explicit compatibility
disposition before release. [S50, S53]

The documented boundary is **which executables may run under this package's
identity**: they must be in its signed catalog. CIG separately restricts images
loaded into a process; helper/IPC authorization separately checks NevroTick's
approved identity, release and operation. None substitutes for the others.
Do not use `CodeIntegrityExternal.cat` to admit executable content outside the
sealed package design; external-location content remains excluded. [S50]

The current Microsoft example has a placeholder value comment and lowercase
`uap10:content`; the dedicated schema names the case-sensitive element
`uap10:Content`. Validate the final combined manifest against the selected SDK
schema rather than copying the defective example. XML well-formedness and an
ignorable namespace do not establish schema support or enforcement. [S34, S50,
S53]

**Source and archive-check status — 28 November 2026:** keep the two laboratory
profiles distinct:

| Package profile | Existing authoring and static readback | Remaining qualification |
| --- | --- | --- |
| Base `NevroTick.S06.ScmFixture` | [Its manifest](../../tools/windows-service-fixture/msix/AppxManifest.xml) declares Content Enforcement `on` and has no Trusted Launch declaration. It contains an inert application and two disabled LocalService fixture services. | This profile supplies no Trusted Launch claim or final product activation result. |
| ArtworkLab | [The Properties generator](../../scripts/verify.py) already emits Content Enforcement `on` and `trustedlaunch:TrustedLaunch=true`; [the archive reader](../../tools/windows-service-fixture/msix/check_artwork_package.py) requires both exact declarations. | The supported final manifest/catalog, exact signed and distributed package, and actual installed activation/enforcement remain open. |

The guarded ArtworkLab archive path additionally binds resources read from the
exact archived UI image and the admitted UI/service source and image receipts.
This static continuity is distinct from signatures, loaded-module closure or
installed policy. The ordinary archive path supplies no guarded-startup claim.
Externally supplied digest pins require independent trusted custody; a digest
delivered with arbitrary bytes cannot authenticate their producer.

CHECK-16/18/23/26 must observe a catalog-listed intended executable starting
under the correct identity, and a harmless unlisted executable being refused
when attempting to use that identity through the exercised launch mechanism.
Cover UI, actual SCM services and the installed elevated helper separately;
record whether each really has package identity. Recheck the catalog and launch
results on the final directly distributed bytes. Local test signing, a generic startup result
or one UI observation does not qualify the other roles. No such native case has
run in this source continuation.

### 3.2 Store-compatible code integrity guard

**21 November disposition:** the heading and API research are retained for
existing links. This Store-specific profile is no longer the selected delivery
assumption. W11-W10/security must qualify the strongest compatible direct-MSIX
profile per real role and dependency graph. A CA/SignPath signature does not
become a Microsoft or Store signature; record concrete compatibility limits and
any owner disposition rather than silently dropping or falsely claiming CIG.
Signing-provider selection is deferred; this technical work does not require
a Store trial or interrupt independent source/package preparation.

Microsoft documents CIG for Store-distributed third-party applications with
**“Also allow loading of images signed by Microsoft Store”** enabled. The
Exploit Protection names are `MicrosoftSignedOnly` plus
`AllowStoreSignedBinaries`; strict Microsoft-only and the Store-allowing variant
are different configurations. Neither accepts an arbitrary publisher merely
because its Authenticode chain is trusted, and neither limits accepted Store
images to NevroTick. [S31, S32]

The implementation/qualification record must specify the actual configuration
layer. For process creation, Microsoft documents
`PROCESS_CREATION_MITIGATION_POLICY_BLOCK_NON_MICROSOFT_BINARIES_ALLOW_STORE`
through `PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY`. The runtime
`PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY` has separately documented fields
`MicrosoftSignedOnly`, `StoreSignedOnly` and `MitigationOptIn`; do not invent a
bit-for-bit mapping from PowerShell option names or enable every field blindly.
Use the selected SDK definitions and actual positive/negative observations.
[S13, S33]

SCM, packaged activation and an application-owned child launcher have different
process-creation owners. Document how each role obtains its policy before
exposure. An attribute usable by a child launcher is not automatically an option
on an SCM service manifest. If a role uses early self-opt-in, record the modules
loaded before that call and protect/qualify that path separately; a late setter
does not retroactively prove initial-load protection. No external bootstrapper,
system-wide Exploit Protection rewrite or unsupported SCM hook is selected by
this requirement. [S33, S43]

For the direct route, qualify the exact installed **publisher-signed artifact**
and its selected policy, including lazy-loaded CRT, TLS/crypto/storage providers
and supported UI accessibility workflows. A local test-signed package qualifies
only its declared laboratory mechanics. Audit settings can measure compatibility;
audit-only evidence is not enforcement. Retain actual exported Exploit Protection
settings rather than inventing XML element or attribute names. [S31, S32]

A required effective policy failure denies the affected role's network,
sensitive IPC or clock authority, while preserving separately qualified bounded
recovery. Do not retry by silently weakening the profile or accepting arbitrary
signed DLLs. Reconcile any incompatible CIG signer class with the existing
strongest-compatible policy and owner decision before a production claim.

### 3.3 Strongest compatible process protections

Use the existing [per-process mitigation manifest](../windows-time-architecture.md#154-per-process-mitigation-profiles-and-startup-admission),
not a second configuration owner. The following are production qualification
targets; none are asserted active by this document. [S31, S43–S48]

**6 November clarification:** every applicable control below is a mandatory
final-product requirement at its strongest supported compatible setting under
OD-05. Missing implementation or execution is open work, not optional status.
The selected build vector now includes v3, CET/strict-CET markers, restricted
static imports and disabled Rust switch jump tables; [hardening §6.2–6.3](../windows-time-development-hardening.md#62-target-specific-windows-compilerlinker-settings)
owns its exact flags, source support and exclusions. This does not assert native
enforcement or lift the current execution holds.

| Control | Required target and compatibility boundary |
| --- | --- |
| DEP/NX, ASLR, high entropy, CFG | Preserve the build baseline; inspect final images and instrumented call sites/dependencies. Strict CFG is the target when every executable module supports it; do not manufacture compatibility by dropping instrumentation. CFG has no audit mode. |
| CIG | Direct-distribution compatibility and effective profile under §3.2 for each role; no automatic Store-signer assumption. Keep independently authorized helper/package identity and an explicit disposition for a concrete incompatible profile. |
| Forced image integrity | Assess `/INTEGRITYCHECK` separately from CIG, package integrity and ordinary Authenticode. Microsoft's current signing guidance requires Azure Artifact Signing for images linked with this option; preserve the signer/profile compatibility work in signing §6.1. No provider is selected and no option is added to an unsigned fixture by this plan. [S125] |
| ACG / dynamic code | Target `ProhibitDynamicCode` with no thread opt-out or remote downgrade. Inventory JIT/dynamic-code users; do not add a JIT or escape flag for convenience. Services are strongest candidates; UI compatibility needs its own observations. |
| CET / hardware stack protection | Preserve the selected `/CETCOMPAT` and `/CETCOMPATSTRICT` markers; require strict effective shadow stacks on the supported hardware/OS class and qualify supported non-CET/EHCONT restrictions against the actual metadata/module closure. Rust EHCONT generation is unavailable in the pinned stable profile; a linker-only flag cannot repair it. Image markers are no runtime proof, and v3 does not imply CET hardware. |
| Image loading | Target `NoRemoteImages`, `NoLowMandatoryLabelImages`, `PreferSystem32Images` alongside sealed content and safe search. The last is a search preference; low-IL blocking does not reject every medium-IL writable path. |
| Extension points, handles and heap | Disable legacy extension points where compatible, use strict handle checks and heap corruption termination. Qualify supported UI/IME/accessibility paths; this does not block every injection technique. |
| Win32k | Target prohibition for headless engine/broker when their dependencies permit. Never apply to the desktop UI, including its Slint/Windows backend. |
| Child creation | Block children in leaf engine/broker processes. Inventory UI/helper launch needs and qualify their narrow launch path separately; no broad shell/command interpreter escape. |

For every row record role, OS/architecture/hardware support, required or
hardware-conditional status (or a concrete supported exclusion), exact field/flag,
compile/creation/early-runtime phase, effective readback,
positive work, denied action and failure/recovery behavior. CFG enablement and
initial shadow-stack/context-IP validation cannot all be added with a late
`SetProcessMitigationPolicy` call. Creation and compiler/linker support are
separate prerequisites. Treat unsupported, audit-only and enforced outcomes
separately. [S43, S46, S47]

Select and qualify the strictest supported compatible setting. Do not leave a
supported protection disabled merely because qualification has not run. A necessary exception
must be narrow, justified by a reproduced legitimate case, linked to the owner
decision and visible in the release evidence; never silently weaken every role.
Required-protection failure denies new protected work while preserving the
separately designed recovery path. These are product-process policies, not
authorization to alter global Defender, WDAC, UAC or enterprise security settings.

#### Artifact and activation coverage — 28 November 2026

Populate architecture §15.4's single mitigation record for each **role × artifact
kind × selected feature/dependency graph × actual activation route × supported
OS/hardware/VM class**. Keep required settings and applicability separate from
observations: supported, incompatible, not implemented, failed, not run and
audit-only are different outcomes. Record the setting/query result, effective
state, readiness/refusal decision and bounded recovery. Bind source/toolchain and
native inputs to the exact linked, individually signed, packaged, downloaded and
installed identities; a later byte-changing transformation invalidates the
affected earlier observations. Full catalog applicability remains owned by
architecture §15.4 and the hardening guide, not just the summary table above.

| Eligible artifact or host | Coverage and existing owner |
| --- | --- |
| Product UI, engine, broker and narrow lifecycle helper | W11-W10/W11-W05 and the [GUI task](../../tasks/slint-gui-handoff.md#desktop-delivery-hardening--25-november-2026) qualify each real packaged/UI, SCM or UAC activation route. Laboratory standalone policy readback cannot qualify installed roles or policy before the loader runs. Production composition and helper activation remain open. |
| First-party crates/submodules, generated Slint code, selected path patches, static native code and assembly | [Build/artifact ownership](../../tasks/build-optimization.md#linked-windows-pe-hardening-gate--21-november-2026) follows each selected contribution into its actual EXE or DLL and records which code was rebuilt/instrumented. A library is not a separate process, and one hardened consumer does not qualify another feature or link profile. |
| Prebuilt std/CRT/SDK inputs, shipped native dependencies and admitted Windows modules | Bind provenance, image-kind checks and actual initial/lazy module closure, including crypto/certificate providers, UI/COM/accessibility/font/image paths, recovery and shutdown. Target Rust flags do not instrument prebuilt or external code, and static imports alone do not enumerate later loads. Preserve approved upstream signatures and explicit platform-owned trust. |
| Optional event-resource DLL | Keep its separate resource-only profile and unsigned-to-signed handoff under §3.1 and signing §4.1. Record structural absence of executable code instead of claiming EXE-only CFG/CET coverage; qualify actual installed resource resolution if the provider is later selected. |
| Observe/CNG/TLS diagnostics, tests/examples, generated helpers, C#/CLR and PowerShell supervisors | Record the actual diagnostic image/host and compatible policy separately. Managed/JIT or child-supervision needs do not justify a weaker shipping service profile. Rust child flags confer no protection on the supervising host, and unshipped tools are not package members. |

The final record must pair legitimate functional work with the relevant refusal
under the same profile and actual activation owner, including startup, lazy
features, maintenance/recovery and shutdown. W11-W10/W11-W05 retain
CHECK-16/18/20/23/26/27; build and GUI owners contribute their existing evidence.
Source declarations, support masks, archive checks and diagnostic observations
cannot close final signed/installed enforcement. Current execution holds and
UI-M0 deferrals remain unchanged.

### 3.4 Threats and independent controls

This supplements the existing THR/CHECK contracts without new acceptance IDs.
All execution below is future, bounded work on an authorized disposable Windows
fixture, after the current execution stop is lifted.

| Attacker input or failure | Required observation alongside a legitimate control | Existing owner |
| --- | --- | --- |
| Modified package, mutable/external executable path or user-writable DLL candidate | Tampered content/forbidden load is rejected; clean installed package and approved dependency load work. Exercise the actual loader with a harmless canary; source flags alone are insufficient. | CHECK-16/18/23/26 |
| Unrelated valid Store-signed binary, copied-out helper, unapproved older release | No NevroTick helper/IPC or protected-data authority; intended current installed helper performs only the authorized operation. A CIG-allowed image can still be an unauthorized caller. | CHECK-1/2/15/18 |
| Compromised network engine | Cannot set time, impersonate the broker, write broker memory, duplicate protected tokens, change SCM/ACLs or replace mandatory state; legitimate bounded engine-to-broker IPC still works. | CHECK-1/2/15/16 |
| Unsupported/failed mitigation, early loaded incompatible module | Affected role cannot expose sensitive operations under an undeclared weaker profile; supported protected startup and bounded recovery remain available. | CHECK-16/23/27 |
| Signed but malformed/stale IPC, data or update state | Strict bounded admission, current identity/generation and effect authority reject the request; valid neighboring input succeeds. Code signing does not validate data or authorize clock correction. | CHECK-2/3/12/13/15 |
| Unauthenticated certificate content, changed final bytes or a substituted extracted component | Apply architecture section 19.6 and signing guide section 5.2: no inherited application authority, actual signature-source identification, applicable embedded-padding rejection and approved complete-byte custody; admitted healthy content remains usable. Catalog success alone is not a padding result. | CHECK-18/23/26; CHECK-25 for reached consumers |
| Forced update, crash, Reset or last-user removal | No stale successor overwrite, erased sole journal/recovery path or orphaned W32Time takeover; ordinary maintenance restores the correct owner/state. | CHECK-5/12/13/23/27 |

CIG reduces an image-loading attack surface; ACG/CFG/CET and privilege boundaries
address other mechanisms. None establishes absence of parser, logic, race,
resource-exhaustion, signed-dependency or clock-control bugs, and Store
certification is not a security proof.

## 4. Services, capabilities and the unresolved provisioning bridge

### Store acceptance and platform support are separate

Windows supports packaged services, and installation requires administrative
privileges. The runtime feature guide gives Windows 10 version 2004 as its floor;
the older desktop6 schema's 1903 declaration is not a complete runtime-support
claim. [S15, S16]

| Capability or rule | Current primary-source position | NevroTick disposition |
| --- | --- | --- |
| `packagedServices` | Windows supports packaged services; the separate Store submission policy discourages this capability. [S14, S15] | Qualify direct installation, effective accounts/rights and servicing. Store submission/approval is not a NevroTick task. |
| `localSystemServices` | LocalSystem requires this and `packagedServices`. [S14] | No justification to broaden broker authority. |
| `allowElevation` | The cited Store approval policy is separate from runtime capability/activation support. [S14] | Qualify the narrow direct-distribution helper activation and user consent; no hidden elevation or assumed entitlement. |
| `desktop8` extension category `windows.eventTracing` | The [desktop8 provider schema](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop8-provider) supports a manifest-based provider and channel. Declaring machine scope requires a custom capability. [S14] | Evaluate under [W11-W08 installed delivery](../../tasks/windows11-integration.md#installed-event-delivery-contract-preparation--21-november-2026). Capability applicability, exact installed writer/read access, rendering and servicing remain open. |
| Store §10.2.4 | Historical rejected-route rule about service/driver dependencies. [S07] | Not a direct-MSIX gate; preserve the actual Windows service/provisioning contract. |
| Store §§10.2.7–10.2.8 | Historical rejected-route rules on removal and settings. [S07] | W32Time/DNS ownership, consent and restoration remain independent product requirements, not Store certification work. |

The older desktop preparation page says Store rejects applications needing any
elevation. The specific capability catalog documents conditional approval. Keep
this discrepancy visible; use the specific current policy for the conditional
conclusion in retained research; it is no current Store approval task. Custom
capability requirements can still apply outside the Store and must be checked
for the exact selected extension. [S14,
S29]

**Two-family scope, 5 November 2026:** [OD-14](../nevrotick-owner-decisions.md#18-od-14--compact-windows-platform-scope)
adds the intended Server 2025 Desktop Experience row alongside Windows 11 26H2.
Microsoft's [MSIX platform page](https://learn.microsoft.com/en-us/windows/msix/supported-platforms)
includes Server 2019 and later, while its detailed Server table ends at 2022.
Current [WinGet documentation](https://learn.microsoft.com/en-us/windows/package-manager/winget/)
includes Server 2025; App Installer/WinGet availability does not establish this
complete service-bearing package's acquisition, licensing or update route.
Older Server 2019 Store restrictions do not prove universal Server 2025
impossibility. Supported delivery and actual delivered bytes remain unresolved
under W11-W10 for direct MSIX distribution; no Store attempt is planned.

The [platform card](../../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026)
separates package applicability, product OS-family admission and a safely
executable below-v3 CPU prerequisite before every v3 startup path. No common
numeric minimum selects only the two intended families; `MaxVersionTested` is
not an upper support bound. The supported manifest/activation mechanism remains
open. This adds no invented device family, ordinary-utility custom action,
external installer, split package or automatic fallback.

### Account schema and the strongest credible alternative

Both `desktop6:Service` and `desktop7:Service` expose only LocalSystem,
LocalService and NetworkService for `StartAccount`. Desktop7 adds `delayedStart`,
not virtual accounts. Neither inspected schema declares `RequiredPrivileges` or
`ServiceSidType`. The selected virtual-account broker therefore has no direct
manifest mapping; this does not prove all Windows provisioning methods
impossible. [S16, S17]

A candidate worth examining is **two separate LocalService processes**, with
distinct service SIDs, restricted privileges and explicit object security.
Windows client policy can grant LocalService `SeSystemtimePrivilege`; SCM's
required-privilege list removes unneeded rights at process startup. It does not
grant arbitrary missing rights, and policy/GPO can alter defaults. Shared-process
services receive the union of required privileges. [S18, S19]

Service SIDs provide access-control building blocks, not a separate logon
identity. The same-account candidate must meet
[architecture §4.1](../windows-time-architecture.md#41-selected-account-topology):
engine privilege removal, owner/`OWNER RIGHTS` and ACL isolation, process/token
protection, no injection/duplication/reconfiguration route, broker network denial
and legitimate IPC. [S20]

**9 November privilege selection:** [architecture §4.1.1](../windows-time-architecture.md#411-service-privilege-profiles)
now fixes the complete engine/broker privilege sets and clock-privilege lifetime.
Provision the explicit nonempty role lists before ordinary service work and
observe complete resulting tokens; three forbidden-name checks are insufficient.
The setting filters existing account privileges at service start and cannot grant
missing clock authority. Service SID, object rights/default owners, activation
and supported no-UI provisioning remain separate requirements. This selection
does not qualify either candidate account mapping or the final package.

**Unknown:** a supported complete-package mechanism that establishes these
settings before exposed service execution and preserves them through repair and
update. Do not assume a service can authorize its own `ChangeServiceConfig2`,
require first-launch administrator setup, or insert an external MSI prerequisite.
The alternative needs equivalent isolation and lifecycle evidence before any
topology change is considered.

Freeze a per-object/per-operation matrix for service configuration, process and
thread handles, tokens, IPC, installed files, mandatory state and optional data.
The engine must lack, rather than merely disable, forbidden privileges. Provision
and verify before opening sensitive endpoints or taking clock ownership; repair
and update must re-establish the same boundary. No broad LocalService ACL or
shared-process union of privileges substitutes for isolation. Effective network
restrictions include delegated certificate/DNS retrieval under their real owner.
If this bridge cannot be supported by the complete package, report that precise
blocker and alternatives to David; do not silently select LocalSystem or ship an
external installer workaround.

### Concrete provisioning boundary

The pinned Microsoft reference XSDs confirm that the inspected `CT_Service`
types contain `Name`, `StartupType`, `StartAccount`, `Arguments`, Dependencies
and TriggerEvents. They have no `RequiredPrivileges`, `ServiceSidType`, security
descriptor or `ServiceType` attribute. The exact account spellings are
`localSystem`, `localService`, `networkService`; desktop7 adds the
`delayedStart` startup value. Query the installed service's actual
`dwServiceType` rather than treating a declaration as proof of own-process
hosting. These reference XSDs are pinned source evidence, not selected-SDK
schema validation or an observed deployment. [S16, S17, S63, S64]

The Win32 setters exist: `ChangeServiceConfig2W` accepts
`SERVICE_CONFIG_REQUIRED_PRIVILEGES_INFO` and `SERVICE_CONFIG_SERVICE_SID_INFO`,
and `QueryServiceConfig2W` reads the configured values. The configuration handle
requires `SERVICE_CHANGE_CONFIG`. The generic `CreateService` default-DACL
example does not grant that right to LocalService/NetworkService; it does not
specify the descriptor MSIX creates. Establish each required right on the actual
deployment-created objects under the proposed actor before attempting setters.
Elevation or LocalSystem identity alone is no proof of that grant. A service
cannot bootstrap its own restrictions or sibling isolation merely because it
can report status to SCM. [S54, S55]

The [5 November refinement](#75-pre-start-provisioning-authority-and-admission--5-november-2026)
separates actual object authority from supported no-UI invocation and servicing
reentry. Preserve raw `dwServiceType`, including unknown bits, alongside the
interpreted type: the inspected wrapper can discard the packaged-service bit.
Neither a normalized wrapper result nor a successful rights probe establishes
supported mutation, a production provisioner or effective runtime admission.
[S92, S93]

The missing link is an **authorized installation/maintenance owner and ordering**
that applies and verifies the settings before automatic or manual service
exposure, then re-establishes them after repair/update. A startup mode of
`manual` or `disabled` alone supplies no such owner. Granting the engine broad
configuration rights, starting it with excess rights until the UI fixes them,
or treating a registered service SID as a separate account would change the
required boundary. Keep the virtual-account broker mismatch and the unselected
two-LocalService alternative explicit.

Configured privilege lists are not evidence of an already running token.
Qualify the selected setting's documented activation point and actual new
process after servicing; readback of the SCM database cannot substitute for
token/owner/ACL/denied-operation observations. Required privileges take effect
on the next service start; the service-SID page documents next system start.
Keep separately observed first-install behavior distinct from that documented
contract. Shared-process privilege union and the retained
`SeChangeNotifyPrivilege` exception still apply. [S19, S20]

A supported custom-install route
would also need applicable entitlement and proof that its action runs before
the relevant service, including no first UI launch. The exceptional capability
name in S14 and first-launch GDK behavior in S22 do not establish that ordering.

## 5. Recovery, data and update semantics

### Recovery before removal

The existing contract requires ownership-aware rate cleanup, reconciliation of
mandatory journal state and restoration of the prior W32Time configuration before
the last necessary recovery mechanism is removed. A package transaction, service
stop or clean file removal alone does not establish this application-specific
order. A stop can also mean update, restart or failure; treating every stop as
uninstall would conflate different ownership transitions.

The public `customInstallActions` grant policy is stronger than unspecified
partner eligibility: it limits the capability to particular Microsoft/partner
desktop games and says other scenarios will not receive it. The separate
technical condition names `Microsoft.classicAppInstaller_8wekyb3d8bbwe` as a
custom capability, not a package dependency or a general utility entitlement.
Treat this route as blocked under the published policy for NevroTick's ordinary
scenario; only explicit applicable Microsoft exception evidence could change
that disposition. This does not prove universal OS impossibility. [S14, S21]

The current GDK path runs install actions **before first title launch**, not
initial package installation. It depends on retail Store execution; local
`Add-AppxPackage` does not exercise it. Uninstall actions depend on matching prior
install/repair actions. These facts do not qualify pre-first-UI provisioning or
reliable restoration for NevroTick. [S22]

### Concrete removal and recovery boundary

The following public mechanisms were checked for the missing lifecycle order:

| Mechanism | Documented behavior | What remains unproved for NevroTick |
| --- | --- | --- |
| `PackageCatalog.PackageUninstalling` / its event arguments | Reports activity, result, completion, package and progress; the arguments expose no documented deferral, cancellation or recovery acknowledgement. [S57] | Observation cannot require deployment to wait for restored clock state or guarantee that a stopped service is activated for cleanup. |
| `PackageManager.RemovePackageAsync(String)` | The request cannot be canceled; associated applications are shut down during removal. [S58] | A helper can restore before initiating its own removal request, but that does not intercept independent Settings/administrative removal or Reset. |
| `RemovalOptions` | The caller chooses removal options; `PreserveApplicationData` is limited to development-mode packages. [S59] | A caller-selected defer option is not a package-authored barrier for every removal path; development-mode preservation is not a production journal strategy. |
| Service STOP / preshutdown | STOP is a service-lifecycle event; preshutdown allows a bounded wait until timeout or `SERVICE_STOPPED`. [S60] | Neither identifies final package removal or guarantees recovery after an already stopped/crashed service. Ordinary STOP cannot restore W32Time underneath a successor. |
| `GetServiceDirectory` / `GetServiceRegistryStateKey` | SCM deletes service state directories/registry keys when the service is uninstalled. [S61, S62] | Neither location can be the sole journal that must survive incomplete recovery through service removal. |
| Package retention and Reset | Registration/deregistration and staging/destaging differ; Reset removes app data and reinstalls. [S24, S25] | Remaining payload, another user's registration or a surviving data file alone does not establish an invocable recovery owner. |

**Bounded finding:** no reviewed generally applicable contract currently ensures
that independent Settings uninstall, Reset and last-user/all-users removal
complete NevroTick's recovery before the last necessary code/journal disappears,
or retain an actually invocable recovery path until it does. This is unresolved
support/ordering evidence, not a universal claim that MSIX cannot run uninstall
actions. Preserve the restricted/custom-capability exception above.

A protected journal, service cleanup and helper-driven restore-before-remove are
useful parts of the design. They do not close that independent-removal path.
When removal begins with the service already stopped/crashed and recovery still
pending, trusted code, protected data, current authority and a supported independent
invocation must remain usable together. A clean earlier STOP that already settled
the obligation is a different case. The [focused continuation](#76-independent-removal-with-outstanding-recovery--5-november-2026)
separates genuine package retention from recovery activation and qualifies the
same first experiment with an outstanding inert obligation.
The lifecycle owner must supply the supported mechanism and ordering evidence
before real takeover; a hidden off-package watchdog, mandatory first UI launch
or separate installer is not selected as a workaround. The initial distinguishing
experiment is bounded in section 7.3.

### Distinguishing lifecycle cases

| Case | Documented behavior or existing requirement | Qualification consequence |
| --- | --- | --- |
| First installation | Packaged services require administrative installation. [S15] | Work before first **application UI launch**; this does not promise installation without normal administrative authorization. |
| In-use update | `uap17:UpdateWhileInUse=defer` is Windows 11 24H2+; specified force-update shutdown options are ignored, but required OS updates/reboot may force close. [S23] | Candidate scheduling aid; qualify service behavior, cleanup and bounded adoption of security fixes. |
| Bad directly distributed release | Stop recommending/acquiring unsafe bytes through the selected channel; qualify a higher-version compatible correction for affected installations. Deleting a download is not recall. | [Release-policy §§4–6](../release-policy.md#4-distribution-containment-choose-the-actual-store-operation) distinguish containment, deliverable correction and current mandatory-state recovery. An unsafe fallback is not automatically recommended. |
| Repair versus Reset | Repair retains app data; Reset permanently removes it and reinstalls. [S25] | Map optional caches and mandatory authority/journal state separately; preserve a supported recovery path. |
| Multiple users | Staging, registration, deregistration and destaging differ; other registrations/provisioning/processes can retain payload. [S24] | Define the machine-service owner, last-user transition and ordinary/admin removal outcomes. |
| Update/interruption | Existing architecture requires quiescence, current generation and durable maintenance/recovery ownership. | Old-package cleanup must not restore W32Time underneath its successor or reset consumed correction authority. |

Continue the [wrong-clock/offline matrix](../windows-time-signing-guide.md#51-wrong-clock-and-offline-activation-matrix)
for initial installation, startup before login, helper activation, update/repair
and removal. Record actual verifier, package/OS identity, trust/time/cache inputs,
retrieval policy, finite work and safe refusal/recovery. A valid signature proves
neither universal success nor universal failure with severely wrong dates or no
network. Do not weaken authentication or trust policy to manufacture a pass.

The [release-policy compatibility matrix](../release-policy.md#6-mandatory-state-compatibility-and-owned-recovery)
requires recovery from the bad version's actual schemas, partial migrations,
consumed/uncertain effects and current ownership. Reusing older code in a new
package does not authorize an old authority snapshot. These procedures retain
the independent-removal gap above; they supply no new provisioning mechanism or
native result.

## 6. Delivery, controlled audiences and alternatives

**Current direct-distribution direction, amended 25 November 2026:** retain the
complete MSIX and David's exact-candidate publication authority. [Section 7.7](#77-tuf-authenticated-complete-package-updates--25-november-2026)
adopts the TUF-authenticated in-app route. Actual hosting, controlled-preview
access, client/trust/time and supported Windows invocation remain to qualify.
Microsoft documents direct MSIX delivery and optional `.appinstaller` updates;
this plan adds no competing automatic App Installer association or claim that
the in-app TUF check governs every external route. It establishes no working
channel or public installation before signing/trust and native qualification.
[S123, S124]

The pre-V1 [OD-17](../nevrotick-owner-decisions.md#21-od-17--winget-capability-before-v1)
requirement remains, but its former `msstore`/ProductId-first selection is
superseded. Reconcile the [WinGet plan](winget-distribution.md) to the directly
distributed complete MSIX. The Community source needs its own eligible trusted
public installer and external submission/availability evidence; it supplies no
signing solution. WGT-C01 capability and WGT-C02 actual source availability remain
separate. Signing deferral permits preparation without inventing either pass.

**Historical Store delivery research — unselected:** the following Store Web
Installer, audience/flight and Store download descriptions are retained as
source research only. They create no account, submission, visibility or Store
rehearsal task for NevroTick.

The **Store Web Installer** supports website/GitHub-first acquisition: a Store
badge's Direct mode invokes a Microsoft-provided small EXE that obtains the
published application from Store infrastructure. Free packaged MSIX is supported.
It is an online bootstrapper, not a self-contained offline distribution or free
signing for an MSI listing. [S09]

Private audience must be selected initially; it can become public, while public
cannot become private again. Testers need personal Microsoft accounts; an
unlisted public app is not private access control. Package flights still pass
certification. These are useful controlled-release candidates, not capability
exceptions or guaranteed revocation of copies already acquired. [S10, S11]

The [operational control table](../release-policy.md#4-distribution-containment-choose-the-actual-store-operation)
adds the distinct gradual-update rollout, halt/fallback, cloned-submission and
mandatory-metadata cases with current Microsoft sources. Initial audience,
flight membership and update percentage are different controls; an unavailable
listing is not recall. Qualify the actual former-owner, flight and corrective-
update reach for the selected visibility setting before promising containment
or recovery. These Store operations are unselected; David retains direct-release authority.

There is an official download path: `winget download` can retrieve Store
packages, dependencies and offline licences. Its normal offline-license workflow
requires Entra authentication and specified administrator roles; `--skip-license`
omits the licence and removes that authorization requirement. This does not prove
universal offline activation, dependency completeness, eligibility for a specific
NevroTick product, or permission to rehost arbitrary Store packages. [S26]

SignPath Foundation remains the existing conditional free Authenticode route.
Its published conditions, still labelled Draft, include maintained/documented/
released OSS, restrictions on proprietary components and own-source/upstream
signing, verifiable builds, Foundation publisher identity and manual release
approval. Acceptance is discretionary. Treatment of the chrony-derived port and
brand assets remains unresolved; do not infer rejection or change their licences.
OD-05 already accepts Foundation display and David's approval role. [S27]

Azure Artifact Signing is a separate paid service: its FAQ excludes free, trial
and sponsored Azure subscriptions. Public-trust identity/geographic eligibility
also applies. Free Store onboarding supplies neither a free Artifact Signing
subscription nor eligibility for it. Use the current signing guide for that
fallback; no exact future price is promised. [S01, S28]

## 7. Bounded continuation and existing acceptance owners

The [accepted optional-provenance decision](../nevrotick-owner-decisions.md#75-optional-enhanced-build-provenance--4-november-2026)
keeps attestations, independent reproducible builds and a public verification
bundle outside mandatory release prerequisites. The
[provenance research](release-provenance.md) retains its historical Store
transformation examples; current custody binds build, signing and direct
publication. Identity, integrity, SBOM/licence, installed trust and native/lifecycle
checks remain required without making optional provenance a new gate.

W11-W10 owns the complete direct-MSIX work with W11-W05 and the existing
release/security owners. Source and package preparation continue while David
defers signing. Reuse [task §4.8](../../tasks/windows11-integration.md#48-owner-selected-hardened-msix--3-november-2026)
and the current OD-05 amendment; no Store account or acceptance campaign remains.

1. **Freeze the complete design and security profile.** Inventory real components,
   capabilities, immutable code/data, pre-exposure service provisioning, identity,
   IPC, per-role mitigations and removal/Reset recovery. Replace Store-signer
   assumptions with explicit direct-route questions and owners. Preserve the
   release/support proposals, compatibility matrix and bounded rehearsal plan.
2. **Prepare and qualify local mechanics when admitted.** Implement through the
   existing phases; inspect manifest, dependencies, service declarations, PE
   protections, source/licence/SBOM lineage and package integrity. Qualify permitted
   test-signed mechanics in an owned disposable environment. Record substitutions
   and unresolved production trust rather than requiring signing setup now or
   claiming that local tests establish public installability.
3. **Resolve signing and delivery later.** David will address the signing issue.
   Before public distribution, bind the actual package/publisher identity,
   supported inner/outer signatures, target-device trust and selected hosting to
   one candidate. Provider acceptance, fees and runtime/SDK terms remain separate
   reviews. This stage does not authorize a Store submission, trust bypass or
   unsigned public release.
4. **Qualify the final directly delivered candidate.** Compare the final download,
   package/catalog/manifest/images and dependencies with approved signed bytes;
   exercise affected trust, activation, mitigation, service and recovery cases on
   supported Windows profiles. Reconcile any authorized transformation. Complete
   applicable operational rehearsals and David's stable-support/release decision
   before broad availability. Publication alone proves neither installed recovery
   nor fleet adoption; preserve failed and unexecuted checks.

| Existing owners | Additional distinguishing evidence |
| --- | --- |
| CHECK-1/2/15; platform/security | Intended service/helper succeeds; second same-account service, wrong signed package, unauthorized copied-out helper and unapproved older release cannot obtain broker/data authority. |
| CHECK-5/12/13/23; lifecycle/packaging | Normal and interrupted update/removal preserve current ownership, journal and W32Time restoration; Reset and last-user removal cannot erase the only recovery path. |
| CHECK-18/23; signing/release, CHECK-9 for affected certificate-retrieval policy | Actual package/catalog identity and supported trust/time conditions; tamper/wrong-project rejection alongside valid installed startup and maintenance. |
| CHECK-16/20/26; build/security | Actual directly distributed binary/dependency closure supports explicit integrity enforcement, sealed executable content and the role-specific CIG/ACG/CFG/CET/image policies; source/licence/SBOM lineage and compatible positive controls accompany denied actions. |
| CHECK-24; independent review | Exact candidate, source/approval gaps and native observations remain separate; no planned case or documentation pass becomes a release claim. |
| W11-W10/W11-W05; existing release, state and lifecycle CHECK owners | [Release-policy §9](../release-policy.md#9-qualification-matrix-and-remaining-decisions) supplies support transition, halt/correction, publishing-authority and bad-state recovery cases. The support baseline is proposed; signing/delivery/native rehearsals remain unexecuted; Store rehearsals are unselected. |

Record disposition and evidence in the existing Windows task. The MSIX direction
is selected now; **release qualification** still requires every applicable
architecture §19.4 gate. Revisit provider terms only when signing is resumed,
APIs against the selected SDK/build, and trust/lifecycle evidence when
the delivered package, publisher identity or state schema changes.

### 7.1 Concrete source inventory and manifest profile

**Current source/evidence routing — 26 November 2026:** the inventory below is
the preserved 3 November snapshot. The current [UI entry point](../../crates/nevrotick-ui/src/main.rs)
selects Slint, and the [workspace](../../Cargo.toml) also contains the shared
`windows-platform` and `windows-platform-native` owners. The
[service fixture](../../tools/windows-service-fixture/README.md) supplies separate
inert laboratory hosts. The [guarded combined archive](../../tasks/windows11-integration.md#pack-and-verify-the-guarded-slint-and-service-combination)
has an unsigned pack/readback receipt, and the separate
[ScmFixture paired observation](../../tasks/windows11-integration.md#complete-the-paired-installed-scmfixture-observation)
has a scoped test-signed deployment/identity/SCM receipt. Neither establishes
production services, a lifecycle helper, final signing or installed-release
qualification. Use those owners and actual manifests for current preparation;
the old member/dependency counts and Win32 description below are historical.

**Historical inspected baseline:** `01bcb679cdf09720a1ae54dfdcae25b0864f4d77`, complete
untruncated Git tree, root/member Cargo manifests, lockfile, UI entry point and
Windows target configuration. The main workspace has six members; the lockfile
contains 31 package records, including those six local members. These are source
inventory facts, not a Windows runtime dependency closure or release SBOM.

| Product role | Actual source at this checkpoint | Packaging/activation consequence |
| --- | --- | --- |
| Ordinary-user desktop UI | `crates/nevrotick-ui` has a fixture-only `main.rs` and Win32 adapter; direct dependencies are garde 0.23.0 and Windows-only windows-sys 0.61.2 | It is a Win32 reference candidate for the future Slint UI entry point under OD-13, not a production package payload. Slint graph/licence, generated-code and native/package qualification remain pending in the UI-M0 migration handoff. Retain `asInvoker` behavior and UI-M0 deferrals. |
| Network-facing engine service | `crates/nevrotick-engine` contains a library and explicit `nevrotick-observe` CLI; direct external dependencies are getrandom 0.4.3 and Tokio 1.54.1, plus local `ntp-wire` | The observation CLI is not an SCM service. A production service entry point, host adapter, providers and native dependency closure remain absent/unqualified. |
| Clock broker | No `clock-broker` production crate or executable is present in the inspected tree | Its service identity, clock/IPC/recovery adapters and independently qualified payload must be implemented through P3/P4. Do not substitute the observer CLI. |
| Elevated lifecycle helper | No `admin-helper` production crate or executable is present | The narrow installed helper and supported activation/provisioning mechanism remain prerequisites. A declaration alone supplies neither executable nor authority. |
| Linked portable owners | `ntp-wire`, `time-domain`, `ntp-exchange`, `time-core` | Library code is linked into the relevant process; these are not four additional installed services or runtime DLLs. Their fixture qualifications do not establish production sample/clock eligibility. |

**4 November addition:** NV-LP-001 assigns the shared normalized leap calendar and
effective-dated policy to generated immutable data, with pure implementation
pending in S1.4. Inventory the eventual compiled data and its provenance alongside
the affected linked owners; it creates no extra executable, service, capability,
mutable package-data store or independently updated product. This addition does
not rewrite the inspected-source facts in the table above.

Use the actual Cargo feature graph before naming runtime providers: UI/domain/core
use garde with `derive`; the engine's current-thread Tokio feature set is `rt`,
`net`, `time`, `sync`, `macros`. No production TLS/NTS provider, storage provider,
Windows service wrapper, CRT layout or PSF fixup closure is admitted by this
inventory. `.cargo/config.toml` now selects required `x86-64-v3` and the complete
hardening vector maintained in hardening §6.2. Final PE/import/policy evidence
and OD-07's lower-baseline startup admission remain required work.
`ProcessorArchitecture="x64"` alone is not a v3 CPU/OS-state prerequisite check.

The package author uses this field-level profile when real components exist:

The [cross-format metadata contract](windows-package-metadata.md) supplies the
complete descriptive-field inventory, per-binary resources, localization,
version mapping and independent readback rules under OD-05 §7.6; Store-listing
fields are retained as unselected history under §7.9.
Apply it to this same candidate. It adds no speculative capability, invented
publisher identity or parallel MSI deliverable.

| Manifest/input surface | Concrete intended value or rule | Unfilled input / independent check |
| --- | --- | --- |
| `Identity` | One product identity, `ProcessorArchitecture="x64"`, monotonic release version | Exact `Name`/`Publisher` must match the later selected direct-package signing identity; do not invent them while signing is deferred. Bind prepared, signed and delivered versions separately. [S51, S124] |
| `Dependencies/TargetDeviceFamily` | Candidate `Name="Windows.Desktop"`; resolve the supported family/schema for both intended OS rows and freeze actual `MinVersion` and `MaxVersionTested` | Client 26300 and Server 26100 cannot be selected exclusively by one numeric minimum; `MaxVersionTested` is not an upper support fence. Reconcile required features/Trusted Launch, product-family admission and safe CPU preflight through the [platform card](../../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026); exact activation remains unresolved. [S51] |
| Ordinary UI `Application` | Explicit actual `Executable`, stable unique `Id`, `uap10:RuntimeBehavior="packagedClassicApp"`, `uap10:TrustLevel="mediumIL"` | This expresses the selected ordinary full-trust Windows desktop UI, with Slint as its default toolkit; it supplies no AppContainer or administrative authority. Avoid contradictory legacy `EntryPoint` attributes. [S51, S52] |
| Package `Properties` | Explicit content integrity; Trusted Launch for the admitted supported profile; real display/asset metadata | Resolve namespaces and SDK schema, then inspect the emitted and directly delivered manifest. Protect all executable content as in section 3.1. |
| Compiled calendar/policy provenance | Same authenticated complete release and supported coverage as [NV-LP-001](leap-second-policy.md#3-knowledge-and-distribution-contract) | The [private Windows handoff](../../tasks/windows11-integration.md#bind-offline-calendar-generation-to-the-msix-handoff--11-december-2026) records offline regeneration and the exact Rust source and its inputs. Bind the revision, digests and generator to the actual production payload at assembly. No new manifest capability, runtime download or separate updater is required. |
| `runFullTrust` | Required for the intended medium-IL desktop application | Declare the restricted capability and verify the actual activation graph. It is not elevation. [S14, S51] |
| `packagedServices` | Required for declared `windows.service` extensions | Disclose the real engine and broker; record their own-process SCM service entries, executable paths, accounts and startup configuration. Account/provisioning mapping remains unresolved under section 4. [S14–S17] |
| `allowElevation` | Justified only for the intended bounded elevated lifecycle operations | Exact helper activation and any applicable direct-route capability entitlement remain unresolved; normal UI use stays unelevated. [S14] |
| `localSystemServices`, mutable/external executable content | Excluded from this selected profile | Do not insert broader authority or mutable code to get a package accepted or a mitigation test to pass. |
| `customInstallActions` and `Microsoft.classicAppInstaller_8wekyb3d8bbwe` | Blocked for this ordinary utility scenario under the published grant policy; retain only as an explicitly confirmed exception | The technical capability condition does not override the games-only grant policy. Any actual exception still needs activation/ordering and lifecycle evidence. [S14, S21, S22] |
| Other capabilities/extensions/dependencies | Only individually justified by an actual component | No speculative broad filesystem, COM, protocol, startup-task, shell or networking declaration. Full-trust network confinement still needs the actual service/WFP owner. |

The immutable layout contains the approved UI/service/helper images, admitted
native dependencies, resources and required source/licence metadata. Diagnostics,
optional caches and mandatory policy/recovery state keep their separate existing
owners and lifetimes. Neither per-user package data nor a guessed `WindowsApps`
path is a proven machine-wide recovery store. Final filenames, paths and ACLs
are bound to real build/installed artifacts; this source card is deliberately not
an installable manifest with invented services, publisher or assets.

### 7.2 Concrete per-role activation record

Use architecture §15.4's existing manifest fields; the following rows populate
the source/activation layer without inventing observed enforcement:

| Role / actual creation owner | Earliest supported application-owned work | Remaining creation/compatibility evidence |
| --- | --- | --- |
| Future own-process engine and broker / SCM | Main connects promptly with `StartServiceCtrlDispatcherW`; bounded service-specific initialization in `ServiceMain` establishes supported policies/readback and the existing token/configuration admission before providers, normal network/IPC or clock work. Preserve control/status registration and bounded cleanup. [S43, S56] | SCM owns creation. No reviewed service manifest field supplies a general process-mitigation vector. Loader/static-import/CRT and thread-local-storage callback execution precedes service code; startup inventory and final package trust must cover it. Child restrictions, initial CFG/HSP and any creation-only policy still need their real supported mechanism. |
| Ordinary desktop UI / Windows packaged activation | Its trusted entry point can set supported runtime policies before its application work; retain Win32k and separately qualify the actual Slint backend/widgets/accessibility. [S43, S52] | The application does not thereby control Windows' parent-side creation attributes. Record the initial image/loader state, CIG/ACG compatibility and actual package identity. |
| Installed elevated helper / approved activation and UAC path | The helper's own trusted entry point can perform bounded admission before its permitted lifecycle operation. IPC payloads never choose a weaker role. [S43] | The exact supported activation/account/package-identity path remains unresolved. A UAC-launched helper is not automatically created with attributes set on some different process. Keep its narrow rights and recovery behavior separately qualified. |
| An actually application-created child, if a necessary operation later requires one | `PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY` can carry the documented creation values, including `PROCESS_CREATION_MITIGATION_POLICY_BLOCK_NON_MICROSOFT_BINARIES_ALLOW_STORE`. [S33] | This is a mechanism reference, not selection of a launcher or additional child process. It does not prove SCM/UI/UAC activation or bypass the leaf-service no-child contract. |

For the runtime signature-policy candidate, Microsoft documents
`SetProcessMitigationPolicy(ProcessSignaturePolicy, ...)` and the
`PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY` structure. Its `MitigationOptIn`
description admits the **Microsoft, Store and WHQL signer classes**. Record that
documented breadth explicitly; do not silently relabel it the exact equivalent
of a PowerShell option or infer an OR operation by setting both
`MicrosoftSignedOnly` and `StoreSignedOnly`. The direct-distribution profile's actual
configuration/allowed-image set must be reconciled and observed before adoption;
ordinary publisher signatures do not acquire these signer classes.
This source card adopts no untested native bit combination. [S13, S31–S33, S43]

The early-runtime layer can evaluate ACG, signature/image/extension policies,
strict handles and compatible headless restrictions through their documented
setters. It cannot retroactively protect the loader or enable every initial
CFG/CET state; section 3.3 and architecture §15.4 retain those distinctions.
Long scans before the service dispatcher are not a workaround: Microsoft directs
own-process services to connect immediately and do their initialization in
`ServiceMain`. Query support, successful setting, effective state, denied action
and legitimate operation remain five separately recorded observations. [S43,
S46, S47, S56]

#### v3 admission at activation

OD-07 requires a lower-baseline CPU and OS check before any v3 payload
executes. `Identity.ProcessorArchitecture` declares `x64` and
`TargetDeviceFamily` sets device-family and OS-version applicability. The
documented dependency schema has no CPUID or XCR0 predicate. The PE
machine field identifies AMD64. These metadata fields do not establish
usable AVX state. [Identity](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-f-identity) · [TargetDeviceFamily](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-f-targetdevicefamily) · [Dependencies](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-f-dependencies) · [PE format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format)

| Entry path | First execution edge and evidence status |
| --- | --- |
| S0.6 laboratory application | The [baseline-entry replacement](../../tasks/windows11-integration.md#gate-the-inert-msix-application-before-v3-code) checks CPUID and XCR0 before its in-image AVX2 body. Its direct supported-CPU launch passed. The [current unsigned archive](../../tasks/windows11-integration.md#pack-the-baseline-first-inert-application-with-both-disabled-service-roles) contains the exact gated image and both disabled service images. Cold refusal and installed activation remain open. |
| S0.6 laboratory engine and broker | SCM would load each service executable independently from its `windows.service` declaration. Both start types are Disabled. The [guarded two-role link](../../tasks/windows11-integration.md#bind-the-laboratory-service-entries-to-the-baseline-gate) verifies a baseline entry before each role's original CRT and v3 code. Supported standalone launches passed, and the unsigned fixture contains both exact images. The [unpackaged debugger runs](../../tasks/windows11-integration.md#observe-both-guarded-service-images-before-their-entry-instruction) sampled ten dependencies at both stops for each role. Installed activation, cold refusal and DLL initializer behavior remain open. This fixture has no helper. |
| Product UI | The [guarded Slint fixture](../../tasks/slint-gui-handoff.md#gate-the-selected-slint-fixture-before-its-crt) binds the baseline PE entry to the original CRT and passed supported unpackaged startup and Close. The [unsigned combined archive](../../tasks/windows11-integration.md#pack-and-verify-the-guarded-slint-and-service-combination) contains that exact UI and both guarded laboratory service images. The [unpackaged debugger run](../../tasks/slint-gui-handoff.md#observe-both-pre-entry-module-snapshots-on-the-guarded-slint-image) sampled the same 28 images before initialization and before the linked entry's first instruction. Cold refusal, DLL initializer compatibility and installed activation retain separate checks. |
| Product engine and broker | Each own-process SCM image must have a compatible path before its first v3 execution. `ServiceMain` follows process creation and startup. Production service images and their prerequisite paths remain open. |
| Product elevated helper | The approved UAC activation would load the helper image and startup dependencies. The supported activation path and image remain open. |
| Direct launch and lifecycle reentry | Account for each reachable image or module through direct execution, SCM restart or recovery, and update, repair, Reset and reboot. Identify the executable and loader path before the first v3 instruction, including static imports, CRT and thread-local storage callbacks. A prior install or UI check establishes no current decision on these paths. |

Windows runs imported DLL initialization before the executable entry point.
The SCM invokes the configured service image independently of the UI.
Retain the same service identity, prompt dispatcher connection, required
creation-time protections and recovery access under the selected path.
[DLL entry point](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-entry-point-function) · [Packaged service declaration](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-service) · [Service startup](https://learn.microsoft.com/en-us/windows/win32/services/service-startup)

The existing baseline-compatible diagnostic checks cumulative v2/v3 CPU
features and reads XCR0 only after observing XSAVE and OSXSAVE. An owned
build-26100 Sandbox ran the exact probe and reported `cpu-os-v3=accepted`.
That one guest result and the unsigned fixture readback leave product
launch enforcement open. W11-W10 and W11-W05 retain S0.6/P6 and the existing
CHECK-19/20/26 artifact and CHECK-16/23 activation evidence. At the applicable
native exit, observe refusal before v3 execution with a missing or VM-masked
feature or unavailable vector state, and observe valid work on a supported
v3 system. The installed §7.5 experiment remains held. The startup topology
and signing/trust arrangements remain open. [x86-64 ISA levels](https://gitlab.com/x86-psABIs/x86-64-ABI/-/blob/master/x86-64-ABI/low-level-sys-info.tex) · [Diagnostic source](../../tools/windows-sandbox/cpu-os-v3-admission.rs) · [Guest probe execution](../../tasks/windows11-integration.md#419-owner-ready-sandbox-scope--3-november-2026) · [Unsigned package checkpoint](../../tasks/windows11-integration.md#pack-the-disabled-service-s06-msix-fixture--22-november-2026)

### 7.3 Bounded blockers and the first later package experiment

The source card's exit is **prepared with named unresolved mechanisms**, rather
than a deployable or release-qualified package:

| Existing owner / checks | Exact remaining condition | Next useful evidence |
| --- | --- | --- |
| W11-W05 platform/security; CHECK-1/2/15/16 | Manifest-supported account topology, actual per-operation rights and supported no-UI provisioning/reentry before functional exposure | Begin with section 7.5's handle-only rights discriminator; separately resolve invocation and the section 4 account/ordering bridge. Do not promote two LocalService services to a chosen topology without the same-account isolation proof. |
| W11-W05 lifecycle/storage; CHECK-5/12/13/23/27 | Recovery owner remains invocable until durable restoration, including independent removal/Reset when the service is already stopped | Identify the supported bridge, then compare running versus already-stopped/crashed removal with the same durable pending obligation. Observe actual independent activation and recovery before expanding the matrix; a record or retained bytes alone cannot restore the system. |
| W11-W10 platform/build; CHECK-16/18/20/26/27 | Each role/artifact/feature/activation/OS-hardware row satisfies its required CIG and other policies; Trusted Launch supported and effective for the selected package profile | Extend the existing §3.3 record through real emitted/loaded images and runtime admission once actual roles exist. Preserve the pre-entry loader gap and Microsoft/Store/WHQL signer-class distinctions. ArtworkLab declaration/readback is already present; final catalog and installed enforcement remain open. |
| Release/packaging with W11-W10/W11-W05; CHECK-18/23/24/26 | Real identity, production payloads, all required individual/package signatures and qualified local mechanics | Prepare the complete direct-MSIX candidate through P3/P4/P6. Keep the event-resource structural/signing handoff and `/INTEGRITYCHECK` signer-compatibility assessment explicit. Signing selection is deferred; exact final signed/downloaded/installed qualification remains future work, with no Store prerequisite or interruption of independent source work. |

**First native experiment, still held:** use one inert locally test-signed
package with an automatic test service, no first UI launch and no clock/W32Time
mutation. First name the candidate's supported production provisioning and
activation route. Its own fixture transaction records owner/generation A,
original dummy value X, product-owned value Y and a durable pending recovery
obligation. Immediately before removal, independently observe Y and no matching
completion receipt; neither an observer-written marker nor already completed
cleanup establishes that precondition.

Compare ordinary Settings removal while the service runs with the same removal
after it has already stopped/crashed, keeping that obligation outstanding. The
supported recovery owner must actually run and settle the dummy effect, or
demonstrate a still-usable independently invocable recovery path through the
claimed boundary. A retained-path claim needs a fresh activation after the
relevant deregistration, with no old product process supplying continuity.
Retain ordinary clean STOP and current-successor/no-restoration cases as separate
controls. If SCM recovery or a task completes cleanup before removal, record that
useful result but classify the trial as missing the pending-at-removal condition.

The independent observer records service/package events, actual Y→X and durable
completion without performing recovery, launching its actor or pinning code just
to manufacture survival. Record observer handles, mappings, debugger and real
dependency references that could affect lifetime or scheduling. Retain required
CHECK-27/native-memory instrumentation and an appropriate control for its effects.
Section 7.6 defines the evidence distinctions and receipt. One build's observation
does not establish a platform guarantee. Only a credible mechanism surviving
this pair justifies Reset, update, reboot/interruption and multiuser expansion.
GDK-dependent execution needs its documented Store pipeline and cannot be qualified
by local registration. Existing native and package/environment gates remain.

The provisioning owner first uses [section 7.5's handle-only discriminator](#75-pre-start-provisioning-authority-and-admission--5-november-2026)
on two inert initially disabled services. An explicitly administrative laboratory
harness must establish its required rights on the untouched deployment-created
objects before any setter campaign. Only after that boundary and the relevant
execution scope are admitted may later cases apply fixed SCM settings, perform
a controlled management start, verify fresh effective tokens/objects and test
update/repair before functional exposure. External harness authority proves only
its Windows building blocks; the complete package still needs its own supported
provisioner, no-UI invocation and servicing reentry.

Direct-package preparation can proceed from section 7.1's role/capability table.
The release owner fills it with actual executable/service names, effective
accounts and rights, user-consent/elevation flow, expected network/resource use,
startup before login, restoration/removal results and exact reviewer steps for
the frozen candidate. Missing rows stay unresolved; do not present planned
protections or hypothetical removal results as implemented facts.

### 7.4 Service provisioning and independent-removal research

This continuation refines sections 4, 5 and 7.3 using Microsoft Learn full-page
reads. It separates documented APIs, architecture proposals and native evidence.
The selected complete-MSIX direction, current account/authority contracts and
recovery requirement remain authoritative. None of the candidates below is a
chosen topology, approved capability, implemented mechanism or Windows pass.
The source inventory remains that of section 7.1.

#### Provisioning candidates and decision boundaries

The configuration APIs exist; the unresolved question is which trusted package
role applies them in a safe order and retains the guarantee through servicing.
Do not give the network-facing engine `SERVICE_CHANGE_CONFIG`: that right also
allows changing the service executable. Configuring service DACL/owner requires
the corresponding `WRITE_DAC`/`WRITE_OWNER` authority. Readback through
`QueryServiceConfig2W` is necessary but does not prove the effective token or
object isolation of an already running process. [S54, S55, S69–S71]

| Unselected candidate | Useful property | Remaining cost or evidence |
| --- | --- | --- |
| Initially disabled services plus an explicitly elevated enable/configure operation | Could supply a narrow configuration owner without a permanent LocalSystem runtime role, conditional on actual required object rights and supported invocation | Changes activation UX if it requires an initial user action; helper elevation/capability entitlement, exact package identity and servicing behavior remain unqualified. Section 7.5 separates authority from no-UI invocation/reentry. Do not silently add mandatory first UI launch. |
| Short-lived automatic LocalSystem bootstrap service, with functional services initially disabled | A manifest-supported account/start mode could provide configuration without depending on UI launch | Adds a privileged service registration and `localSystemServices`; process exit does not remove that registration. First-start ordering, protected re-entry, interruption, idempotence and repair/update/SID activation remain unqualified. This is not a broader LocalSystem clock broker or an adopted exception. |
| One SCM broker creating a restricted engine child | Can establish the engine's token restrictions and creation-time mitigations before engine entry | Changes topology and supervision. It does not itself supply all broker/service configuration authority, outbound-network confinement or independent-uninstall recovery. |

The first two candidates are inferred compositions of supported manifest/SCM
building blocks, not Microsoft-endorsed complete MSIX recipes. The manifest
permits disabled and automatic services and LocalSystem/LocalService accounts;
Any applicable Windows capability entitlement remains a separate condition;
Store approval is unselected. Changing a packaged service to a virtual
account through the general SCM setter would likewise require a supported
servicing contract; API support for virtual accounts does not establish that
MSIX preserves a manifest/account mismatch. [S14, S16, S17, S55, S69]

For an explicit enable operation, keep service names, executable ownership,
permitted operations and expected package identities product-controlled. The
helper must not accept arbitrary executable paths, service names, command lines,
accounts or security descriptors from UI/IPC. Configure while functional services
remain disabled and quiescent, subject to section 7.5's actual-object authority
precondition. After configuration and activation prerequisites hold, permit a
controlled SCM start into bounded authenticated management/admission behavior;
creation-time object protection must already hold. Obtain fresh-process evidence
there before normal workers, external networking, sensitive functional IPC or
new clock takeover. This preserves the management path needed for admission
without adding a general command surface. Interrupted provisioning must remain
nonfunctional and recoverable. Reconcile the selected lifecycle with the existing
owner-decision procedure before its dependent implementation.

#### SCM facts that change the implementation design

| Documented fact | Consequence for NevroTick |
| --- | --- |
| A manual service can have a start trigger; Microsoft's desktop10 example uses `StartupType="manual"` with a domain-join trigger. [S67] | Manual mode is not a pre-provisioning barrier. Use disabled state for the candidate and verify that premature starts fail, then separately qualify every permitted activation path. |
| Since Vista, `LockServiceDatabase` is compatibility-only and has no database-locking effect. [S65] | Do not implement a fictitious atomic multi-service transaction by taking that lock. Every interrupted intermediate state needs a safe disposition. |
| Win32 `StartServiceW` returns after SCM learns that the ServiceMain thread was created, without waiting for the first status update. [S66] | Successful launch is not token, mitigation, IPC or application-readiness evidence. Require a bounded admission result bound to the actual process and generation. |
| Required privileges apply at the next service start; shared-process services receive a union, and `SeChangeNotifyPrivilege` is retained. [S19] | Inspect own-process hosting and effective privileges. RequiredPrivileges removes authority; it does not manufacture missing privileges. |
| The service-SID reference documents next-system-start activation. [S20] | Distinguish configuration readback, pending reboot and separately observed first-install behavior. Do not assume a restart alone establishes every requested SID property. |
| UserRights CSP's ChangeSystemTime policy requires LocalService to remain assigned. [S68] | The account name cannot prove that a network engine lacks clock authority. Check actual machine policy and token, including absence rather than temporary disabling of forbidden privileges. |

The CSP statement is scoped to its documented policy/platform support; it is not
a claim that every token on every Windows configuration is identical. The
generic account description and a successful configuration call are insufficient
substitutes for native token and denied-operation evidence.

#### Restricted child: concrete benefit and restart tradeoff

**Disposition after the 9 November privilege selection:** the following is
retained research, not the selected service topology. The
[broker profile](../windows-time-architecture.md#411-service-privilege-profiles)
contains neither `SeIncreaseQuotaPrivilege` nor `SeAssignPrimaryTokenPrivilege`.
A child-creation route requiring either privilege is incompatible with that
profile; its investigation authorizes no retained duplicate token, expanded
runtime set or alternate credential/launcher workaround. Reconsider any material
topology/privilege tradeoff with David through the existing decision owner.

`CreateRestrictedToken` can remove privileges, mark SIDs deny-only and add
restricting SIDs. The documented access check evaluates both ordinary and
restricting SID sets. Microsoft explicitly supports passing a restricted copy
of the caller's own primary token to `CreateProcessAsUserW` without
`SeAssignPrimaryTokenPrivilege`. The latter API still typically requires
`SeIncreaseQuotaPrivilege`; it can temporarily enable a required privilege
already present in the caller's token. [S72, S73]

This makes a broker-created engine a credible way to keep clock/debug/
impersonation authority out of the engine from process creation. It also gives
the broker ownership of supported creation attributes. It does not retroactively
restrict the SCM-launched broker's loader/CRT path, establish package identity
for the child, prove Trusted Launch/CIG behavior, or provide broker network
denial. An AppContainer/LPAC alternative would require its own supported token,
capability, networking, IPC and identity qualification; it is not silently
combined with this restricted-token proposal.

Permanent removal differs from disabling: a removed privilege cannot be restored
to the same token. If the broker removes authority needed by the selected child
creation path, its later engine-restart strategy must still work. Retaining a
necessary minimal privilege or obtaining a fresh SCM process were alternatives
in that research; neither is admitted by the current privilege selection.
Keeping an unrestricted duplicate token merely to regain supposedly
removed authority would preserve that authority. [S74]

Account sharing remains a substantive boundary. Default process security derives
from token security, and dangerous process/handle access can undermine isolation.
Explicit process/thread/token/IPC/journal descriptors and controlled handle
inheritance must deny engine-to-broker escalation while permitting legitimate
IPC. An `OWNER RIGHTS` ACE can replace the owner's implicit READ_CONTROL and
WRITE_DAC permissions; its existence does not prove a proposed descriptor is
correct. Retain the architecture's per-object matrix and actual positive/negative
Windows controls. The broker also becomes responsible for child lifetime,
bounded restart and preventing an orphan engine after broker failure. [S73,
S75, S76]

#### Custom-action policy and lifecycle refinement

The current S14 grant policy blocks ordinary NevroTick use of custom actions;
the separate custom-capability formula does not override it. If Microsoft later
confirms an applicable exception, obtain the exact supported channel, process
identity, service-start ordering, failure/cancellation behavior and cleanup/data
lifetime contract before relying on it.

The GDK/MSIXVC documentation says installation actions run before first title
launch, continue toward launch after failed actions, and retry failed/incomplete
install actions on later launches. Uninstall actions depend on matching prior
install/repair action names; a successful action name may be skipped across an
update, so changing arguments alone is not a migration identity. Local
Add-AppxPackage/wdApp development installation does not execute this documented
Store pipeline. These are GDK-path facts, not a proven description of every
possible exceptional classicAppInstaller path. The launch-failure discussion does
not prove that every uninstall failure is ignored. No service ordering or
uninstall-veto guarantee is inferred. [S14, S21, S22]

#### Recovery lifetime, stop acknowledgement and delayed restart

Detailed MSIX virtualization/uninstallation documentation concerns packaged and
redirected state. It does not promise transactional rollback of arbitrary SCM
changes to the pre-existing W32Time service. This is why clean-uninstall claims
do not close the application-specific restoration requirement. Service-managed
state remains unsuitable as the sole surviving journal because SCM deletes it
when the service is removed. [S37, S61, S62]

`SERVICE_STOPPED` is the final acknowledgement: Microsoft requires necessary
cleanup before that report, one stopped report only, and no further work because
the process may be terminated at any time afterward. Do not acknowledge stopped
and then schedule restoration in a background task. A separately qualified
recovery handoff must actually retain an authorized, invocable owner, not only
a record asserting that somebody will restore later. [S77]

SCM failure actions cover process death without stopped status and, when the
configured non-crash flag applies, stopped status with a nonzero exit code.
A successful planned stop is not equivalent. A recovery command runs under the
service's account, not an automatically elevated one. An already queued restart
cannot be canceled; Microsoft documents explicit disabling to prevent delayed
unexpected restart. Keep the durable maintenance/generation admission barrier
even when the service was manually started and stopped after the failure.
The failure flag's documented next-system-start activation remains separate from
configuration readback. [S54, S78, S79]

Neither the ordinary package uninstall event arguments nor the newer package
extension uninstall arguments establish a deferral/acknowledgement contract.
`SERVICE_NOTIFY_DELETE_PENDING` is an observation after DeleteService is invoked;
it needs a live observer and does not turn service handles into a supported
package-removal veto. DeleteService defers SCM entry removal until relevant
handles are closed and the service stops. That does not prove necessary package
payload, registration and recovery invocation remain available. [S57, S80, S81,
S87]

**Supported design inference:** independent recovery requires all of retained
trusted data, executable code, authority and an invocation path. An in-package
watchdog can supervise another role while alive, but shared package lifetime
alone proves no survivor after final removal. This preserves the bounded open
question; it does not assert that every Windows mechanism is impossible.

#### Alternatives that reduce or move the recovery problem

| Unselected approach | Useful property | Unresolved boundary |
| --- | --- | --- |
| Restore before the helper's own removal request | Controls that request's order | Independent Settings/administrative removal and Reset can bypass it. |
| Preserve W32Time startup configuration and only stop it temporarily | Reduces persistent changes | W32Time can be trigger/task started. Polling and stopping it again leaves a competing-controller interval; exclusivity still needs proof. [S82] |
| Retain an OS-owned recovery task using inbox executable actions | Could preserve an invocable mechanism without a separate installed application binary | Adds privileged state outside MSIX; needs explicit acceptance, protected data/action binding, suitable rights, update/successor discrimination, correct clock handling and eventual self-removal. [S83–S86] |

A fixed `sc.exe` sequence does not implement ownership-generation checks,
clock-rate cleanup and journal reconciliation. A surviving recovery task must
not restore stale pre-update state underneath a valid successor. A calendar
StartBoundary is a date/time, not evidence of a monotonic lease that remains
correct after large forward/backward clock corrections. A post-removal task
could only satisfy the existing alternative of retaining an invocable recovery
mechanism until restoration; it cannot prove restoration occurred before payload
removal. The hidden off-package watchdog remains unselected. [S84–S86]

**Counterexample to design against, not an observed product bug:** version A has
taken ownership and disabled W32Time; version B starts after an update, detects
unsafe token/configuration/mitigation state and correctly refuses normal work;
W32Time is still disabled. Fail-closed admission protects actuation authority but
does not itself restore synchronization availability. Qualify recovery despite
normal-work refusal before allowing the original takeover. Never weaken the
admission checks to make this scenario appear successful.

#### Bounded next evidence under the existing owners

Keep section 7.3's running-versus-stopped removal pair as the first lifecycle
discriminator, with a durable dummy obligation still pending when removal begins.
The already-stopped/crashed row requires actual independent activation, not a
clean STOP that settled the obligation earlier. An external observer records the
effect, durable completion and service/code/data lifetime without supplying
recovery or artificial survival; section 7.6 retains instrumentation controls.
Only a credible mechanism surviving that pair justifies the larger
Reset/update/reboot/multiuser matrix.

For provisioning, section 7.5 first separates actual object rights and supported
invocation. Conditional later inert cases compare disabled initial services,
refused premature start, interrupted configuration, fresh effective tokens after
controlled management start and one update/repair. An external administrative
harness can establish API behavior but cannot supply the production owner.
If the restricted-child alternative is selected for investigation, separately
observe child identity/privilege absence, permitted IPC, denied broker access,
restart after privilege removal and child lifetime after broker failure.
The delayed-restart maintenance case is a distinct later observation. None of
these requires real clock/W32Time changes for its first distinguishing result.

W11-W05 retains provisioning/security CHECK-1/2/15/16 and lifecycle/storage
CHECK-5/12/13/23/27; W11-W10 retains activation/mitigation CHECK-16/26/27 and
release CHECK-18/23/24. The
[continuation task](../../tasks/windows11-integration.md#415-provisioning-and-independent-removal-research--3-november-2026)
records disposition. Current Core priority and all Windows/fuzz/storage/UI holds
remain. Researching a safer Windows laboratory is not permission to run these
experiments on the developer's host or to retry the Defender-triggering fixture.

### 7.5 Pre-start provisioning authority and admission — 5 November 2026

**Source synthesis; supported production bridge still unresolved.** The GitHub,
web and Microsoft Learn investigations refine the existing W11-W05/W11-W10
assignment. They establish neither a deployable provisioner nor a native pass.
Two independent prerequisites remain: the intended actor obtains each necessary
right on the actual deployment-created service objects, and a supported event
invokes that actor before functional work and whenever servicing requires
reconciliation. Configuration readback, fresh-process admission and recovery
remain separate subsequent obligations. OPEN-3/12/14 stay open.

The [current architectural closure inventory](../../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026)
routes these remaining results to the existing phase owners. Actual object
rights, supported invocation, creation-time isolation and fresh installed
admission retain separate completion evidence; the sequence and scoped receipts
below remain the detailed contract.

#### What the evidence supports

| Evidence and source class | Supported conclusion and limit |
| --- | --- |
| Microsoft SCM access/API contracts [S54, S55, S69–S71] | Manager, query, configuration, descriptor and control rights are distinct. The generic `CreateService` default descriptor is not a documented MSIX descriptor. Inspect actual objects and request only rights needed by the selected operation; an `ALL_ACCESS` denial does not locate the missing right. |
| Reporter-supplied packaged-service DACL and access errors [S88] | A concrete reproduction lead challenges the assumption that an elevated helper or LocalSystem service can configure every packaged-service object. The reported DACL grants mutation rights to a SID identified as AppXSvc, but its `D:` string has no owner field. This mutable third-party report is not independent native evidence, proof of ownership, a universal AppXSvc rule or a guarantee that updates reset descriptors. |
| Pinned Microsoft WSL manifest and implementation [S89, S90] | WSL declares an automatic LocalSystem installer service and can invoke installation logic from startup. Its worker uses packaged `wsl.msi`/`UpgradeViaMsi`, its wait can be infinite and its lock/context is process-local. This supplies a building-block example, not a complete-MSIX-only recipe, bounded durable recovery, sibling-service rights, unattended reentry or third-party Store eligibility. |
| Historical Microsoft-ranked employee reply, 23 June 2022 [S91]; automatic-service documentation [S99] | The converted-package report is contrary evidence to assuming service execution immediately follows installation. It is not a universal current Windows 11/Store rule. Observe deployment completion, registration, process creation, reboot and application activation separately; automatic startup alone does not establish the required installation event. |
| Pinned `windows-service` source and Microsoft constant [S92, S93] | The inspected `ServiceType` omits `SERVICE_PKG_SERVICE` (`0x200`), while `ServiceConfig::from_raw` uses `from_bits_truncate`. Preserve raw `dwServiceType` with interpreted flags and unknown bits; wrapper-only evidence can lose the packaged distinction. This selects no new wrapper or dispatcher. |
| Microsoft object/default-owner and status contracts [S20, S75, S94–S98] | Token defaults for later creation, the token object's own security and the initial process/thread descriptors are separate. A START_PENDING SCM PID may be invalid. These contracts require actual creation-time and lifetime-bound proof; late readback alone cannot supply it. |

The inspected UpdateTask, preinstall-task and Package Support Framework script
contracts have different application models and invocation/failure scopes. None
of the reviewed evidence supplies the required privileged initial-install and
servicing transaction. Retain that bounded conclusion, rather than a claim that
all Windows mechanisms are impossible. Service dependencies and delayed startup
likewise do not supply authority or the protected transaction. No framework,
script surface or additional provisioning candidate is adopted. [S69, S100–S102]

All three section 7.4 candidates remain **unselected**. The elevated-helper and
automatic-bootstrap candidates both need actual object rights, supported no-UI
invocation, finite work and servicing reentry. Exiting a bootstrap process does
not remove its privileged registration. The restricted-child candidate can
control child creation but still requires a topology decision, broker
provisioning/protection, child identity, network confinement and bounded lifetime.
Failure of another candidate selects none of these. No external or embedded MSI,
mandatory first-UI setup, wider LocalSystem clock broker or engine clock privilege
is admitted by the WSL analogy or this research.

The [installed elevated-login probe](../../tasks/windows11-integration.md#record-the-elevated-guest-provisioning-actors-first-installed-denial)
confirmed `OpenServiceW` access denied for Engine's `SERVICE_CHANGE_CONFIG`
on the signed ScmFixture. The documented `desktop6:Service` declaration
provides name, start mode, account, arguments, dependencies and triggers.
`desktop7:Service` adds delayed startup to that configuration surface.
The exact required privilege list and SCM service SID type use
`ChangeServiceConfig2W`, which requires the access that this profile was
denied. The `com4:ServiceServer` SDDL controls COM AppID launch and
activation permissions. SCM authorizes service access against the
service object's own security descriptor.
[Service declaration](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-service)
· [Delayed startup declaration](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop7-service)
· [SCM configuration contract](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-changeserviceconfig2w)
· [COM service registration](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-com4-serviceserver)

The [custom-install capability disposition](#recovery-before-removal)
still applies. Microsoft documents the `Microsoft.classicAppInstaller_8wekyb3d8bbwe`
technical condition and separately restricts `customInstallActions` grants
to certain desktop games. An explicit exception applicable to NevroTick
would still require evidence of action ordering and actual SCM access on
the selected direct install and servicing flows. The Sandbox access
refusal applies to the tested actor and service object.

#### Separate creation-time protection from later object defaults

`TokenOwner` selects an eligible existing user/group SID for later default-owner
use; a service SID's presence does not automatically select it. Eligibility and
the actual primary or impersonation token used by each creation path matter.
`TOKEN_ADJUST_DEFAULT` concerns token defaults, not authority to change the token
object's own descriptor. Explicit creation descriptors and eligible per-service
defaults remain mechanisms to qualify, with `OWNER RIGHTS` evaluated on the
actual resulting objects and replacements. [S20, S76, S94–S97]

**Design inference:** setting defaults in ServiceMain cannot retroactively
protect the already-created process, initial thread, token or earlier startup
objects. Before admitting a management start, the chosen launch path needs a
supported creation-time protection argument and native qualification against an
already-running hostile same-account actor. A later safe descriptor or denied
handle request cannot exclude an earlier dangerous handle. This is an unresolved
proof obligation, not an observed Windows vulnerability. Runtime creation,
staging/replacement and impersonating paths retain their separate positive and
denied-access controls. [S73, S75, S94–S97]

#### Conditional ordering under the existing lifecycle owner

Reuse the protected durable lifecycle transaction and per-service configuration
records; the following labels describe obligations, not new runtime states,
wire fields or a parallel journal. Keep durable provisioning progress separate
from each fresh process-lifetime admission result.

| Boundary | Required transition and failure behavior |
| --- | --- |
| Deployment identity, authority and invocation | Bind the actual package/version/payload, fixed services, raw types, proposed actor and supported invocation route. Establish the necessary rights on actual objects. Missing registration, unreadable security, wrong identity and denied rights are distinct blocked outcomes. No ownership takeover, AppXSvc impersonation, registry bypass or service recreation outside deployment. |
| Inhibited, quiescent configuration | Keep the protected maintenance/provisioning barrier current; functional services remain disabled and their actual processes quiescent. Disabled configuration alone does not stop an old process. Preserve queued-restart inhibition and existing ownership/recovery rules. |
| Fixed changes and readback | The supported owner applies only fixed product-controlled changes, preserves unrelated fields and records each fallible outcome and recoverable partial state. Read back required configuration/security. Partial success cannot produce completion; no fictitious SCM multi-service transaction or stale whole-record replay. |
| Activation prerequisites | Track configured state, documented service-start/system-start activation, pending restart/reboot and actual effective state separately. Reenter the supported owner after required activation; pending state cannot admit functional work. [S19, S20] |
| Initial W32Time handover | Before normal product-service startup, apply [architecture §11.1](../windows-time-architecture.md#111-transactional-takeover): preserve the actual original state and current ownership, establish usable recovery, disable W32Time startup, complete its stop and read back Disabled and Stopped. Failed, pending or unknown handover leaves normal startup inhibited. Provisioning/recovery and separately bounded observation-only qualification confer no clock ownership. |
| Controlled SCM management start | Once static configuration and launch prerequisites hold, the authorized owner changes the intended start setting and starts a fresh process into bounded management/admission behavior. Creation-time protection must already hold. StartService success or SCM Running establishes no functional readiness. [S66, S77] |
| Fresh process admission | Runtime checks and trusted verification bind actual package/profile/generation, stable process lifetime and token/object/mitigation evidence through existing identity/IPC contracts. A specifically admitted authenticated management path may report this result or Blocked status. An invalid START_PENDING PID, saved PID, package-family match or old success marker cannot admit the process. [S98] |
| Normal work and later reentry | Only the current admitted generation opens normal workers, external networking and sensitive functional endpoints; broker clock ownership/recovery checks remain additional prerequisites. Update, repair, Reset, re-registration, reboot or interruption must reconcile affected assumptions and freshly admit affected processes. Missing invocation or rights fails that lifecycle row without weaker retry or privilege expansion. |

The self-check/verifier division remains an implementation question under the
existing IPC and lifecycle owners; this refinement adopts no authentication
protocol, token-statistics inventory or numeric timeout. A runtime report has a
stated trust basis, not an attestation guarantee. Existing authorized recovery
for a prior takeover must remain usable when normal admission fails; refusing
version B does not itself restore the state left by version A.

#### First provisioning discriminator: inspect and open handles only

**Current disposition — 26 November 2026:** the
[paired installed ScmFixture observation](../../tasks/windows11-integration.md#complete-the-paired-installed-scmfixture-observation)
completed deployment, installed-image identity and query-only SCM observation
for its named test-signed laboratory profile. Its two roles remained Disabled
and Stopped at the observed points; retirement and removal were verified.
The later [traced paired install](../../tasks/windows11-integration.md#observe-the-paired-installed-scmfixture-from-registration-through-retirement)
adds process-span observations, and the [descriptor/SID receipt](../../tasks/windows11-integration.md#read-both-installed-service-descriptors-through-the-paired-window)
adds matching two-API owner/DACL endpoints and independently resolved SIDs.
Earlier failed and partial attempts retain their exact receipts. The
[elevated-login probe](../../tasks/windows11-integration.md#record-the-elevated-guest-provisioning-actors-first-installed-denial)
recorded the first native denial on the tested Engine object. The
separate Standard-user outcome, positive provisioning access, continuous
SCM property protection or effective inhibition, and supported production
invocation remain open. The
[notification controls](../../tasks/windows11-integration.md#discriminate-scm-description-and-dacl-notifications-on-disabled-controls)
exclude subscription silence as a DACL-continuity witness. These are scoped
receipts for the discriminator below, not a completed access or lifecycle gate.
The [privilege-assisted ownership candidate](../../tasks/windows11-integration.md#privilege-assisted-service-ownership-candidate--pending-owner-disposition)
records a documented helper-only alternative and David's separate bounded
Sandbox experiment instruction. Production adoption remains unselected.
It leaves this original card's ownership-takeover exclusion and handle-only exit intact;
the denied configuration handle does not establish that the alternative API
route is unavailable. No production mechanism or native setter is admitted by
that source review.

W11-W05/S0.6 owns this bounded question; W11-W10 supplies
the exact complete inert package and OS/channel row. The existing disposable
environment card must admit fixture bytes, installation setup, one owned
machine/session, allowed operations, finite resources/time/output, cleanup and
evidence custody. Scoped Sandbox readiness is not admission for this experiment.
The probe after setup is nonmutating; it performs no setter, StartService or
ControlService call, clock/W32Time work, production networking or first-UI setup.

The [unsigned fixture package checkpoint](../../tasks/windows11-integration.md#pack-the-disabled-service-s06-msix-fixture--22-november-2026)
supplies exact packed bytes for these linked laboratory service roles. Both
declarations are Disabled. The receipt binds the lab-only identity and
account input, archive readback and runtime prerequisite. The installation
setup and handle-only probe retain their original admission and exit.
The [bound package readback](../../tasks/windows11-integration.md#bind-unsigned-package-readback-to-the-recorded-makeappx-run--22-november-2026)
matches the frozen inputs and recorded output digest before those unsigned
bytes can be used as the fixture's pack evidence.
The [SCM security adapter](../../tasks/windows11-integration.md#read-scm-service-owner-and-dacl-without-mutation--22-november-2026)
preserves owner and DACL observations through a separate `READ_CONTROL`
handle for step 2. Effective access under the proposed actor is still a
separate handle observation in step 3.
The [configuration identity child](../../tasks/windows11-integration.md#observe-the-configured-scm-binary-path-and-start-name--22-november-2026)
adds the stored binary path and start name to the existing query in step 2.
The [configured privilege child](../../tasks/windows11-integration.md#observe-scm-configured-required-privileges--22-november-2026)
adds a separate bounded query for the stored required-privilege list. Absent
and empty lists fail the eventual explicit role-profile check. The earlier
paired installed observation recorded the bounded shape. The
[updated pre-start observer and reader](../../tasks/windows11-integration.md#configured-service-privilege-observations-before-activation--13-december-2026)
also preserve a redacted comparison with each exact role list before
any changes. Carry mismatches as observations. Require the same fields
at the provisioning access check. The [standard-user probe](../../tasks/windows11-integration.md#original-standard-user-service-types-at-pre-start--13-december-2026)
must report each original status type alongside the exact access
denial. Compare with the final observed status for that role.
Mixed transcript versions fail. Rebuild and admit the paired tools
before the next installed observation. The later configured readback
and effective service tokens each require their own evidence.
The [configured SID-type child](../../tasks/windows11-integration.md#observe-the-configured-scm-service-sid-type--22-november-2026)
adds the raw configured DWORD through the same query-only handle. Its
activation follows the documented next system start. Step 2 observes those
settings on the untouched deployment objects. Both [observation results](../../tasks/windows11-integration.md#c104-configured-sid-types-and-resource-tool-checks--16-december-2026)
retain the pair in Engine, Broker order, including zero or unknown
values. Before the standard-user probe, require the provisioning
probe to reproduce both original rows. The later fixed-changes
stage compares the settings with the approved role profile.
Resolved installed-image and package membership remain separate from these
configured settings and are observed by the companion below. Effective runtime
tokens still require their own observations.
The [two-role pre-start selector](../../tasks/windows11-integration.md#observe-the-two-installed-s06-service-roles-at-pre-start--22-november-2026)
assembles the existing query-only reads for step 2. Its compiled source
reports numeric fields and redacted shape only. The paired installed execution
and image-identity readback retain their scoped receipts; the later descriptor/SID
companion above supplies exact owner/DACL endpoint comparison and SID resolution
for its named fixture and deployment context. The full independent access
sequence and continuous SCM property protection remain open. The
[installed-image companion](../../tasks/windows11-integration.md#bind-disabled-scm-roles-to-their-installed-msix-images)
checks each fixed role against the registered exact lab package. The
path and file controls passed in Windows Sandbox. The completed paired run
binds the independently admitted signed artifact, deployment subject and
same supervised observation window. The [step-3
access probe](../../tasks/windows11-integration.md#observe-pre-start-service-access-for-the-proposed-provisioning-actor--22-november-2026)
prepares the separate required-right acquisition/close observations
and the step-4 standard-user status-access/configuration-denial control.
The [22 November link and input set](../../tasks/windows11-integration.md#link-the-current-pre-start-probe-and-inert-service-roles--22-november-2026)
retain their exact PE/PDB and packer identities. The
[current DLL-search checkpoint](../../tasks/windows11-integration.md#restrict-the-default-dll-search-before-both-service-entries-connect)
supplies the matched observer, both inert roles and checked unsigned archive.
Follow the [service-provisioning order](../../tasks/windows11-integration.md#service-provisioning-and-direct-msix-order--23-november-2026).
The separate access selectors still require independently bound actor contexts
and their own accepted captures under the original observation owner. Descriptor
endpoints do not establish continuous SCM property protection, service startup,
effective role tokens, permitted configuration writes or a production provisioner.

1. Use initially disabled inert functional-service fixtures. Observe whether
   deployment registers them without UI launch; keep absent registration separate
   from denied access, and record unexpected execution rather than concealing it
   by launching the UI.
2. Query installed identity/configuration, raw `dwServiceType`, owner and DACL
   through permitted paths; resolve relevant SIDs independently. Preserve
   unreadable/error/unsupported results instead of synthesizing an empty safe
   descriptor.
3. From the actual proposed provisioning context, request and close narrow
   handles for query/status/read-security and the required configuration rights.
   Probe `WRITE_DAC`/`WRITE_OWNER` only when the proposed operation needs them;
   test required start/stop rights separately without exercising them. Retain
   caller/token context, target, requested mask, result and raw error. [S55, S71]
4. Pair an intended permitted query with an available standard-user/UI mutation
   denial. Engine/broker actor controls wait for the later management-start
   phase; do not start a disabled role just to obtain its token in this probe.
   Label any synthetic same-account actor explicitly.
5. Stop at the first required authority failure and report its exact operation
   and context to the existing owner for a supported-mechanism question or
   NV-DEC-001 card. Do not expand into a setter/lifecycle campaign or repair the
   denial through ownership, privilege or DACL bypass.

**Narrow exit:** the named actor could or could not acquire each necessary right
on the untouched deployment-created targets. A positive result proves neither
supported setter behavior nor correct invocation. Manually invoking an external
laboratory helper proves only that context's access; it cannot be credited as
the in-package production provisioner or its no-UI/reentry mechanism.

After those prerequisites become credible and execution is separately admitted,
extend only to the necessary distinguishing cases: no-UI invocation and required
reboot; interrupted fixed configuration; activation and controlled management
start; earliest process/thread/token protection and later replacements;
exit/restart during verification and stale-result rejection; version A→B update
and a distinct same-version repair/re-registration. Observe every affected field
and earliest execution again. Challenge premature execution during update as a
fault hypothesis; neither unchanged manifest nor retained data proves persistence.
Keep Reset and security-profile migration as separate later lifecycle claims.

These cases retain W11-W05 provisioning CHECK-1/2/15/16 and maintenance
CHECK-12/13/23/27, W11-W10 package/activation CHECK-16/18/23/26/27, and existing
clock/lifecycle CHECK-5/12/13/23/27. The independent-removal/Reset gap is separate:
section 7.3's running-versus-already-stopped/crashed pair remains the first
removal/recovery experiment. No source result closes OPEN-3/12/14, selects a
topology or changes Core priority, scoped Sandbox authorization, the S134/general
native restrictions, fuzz/storage holds or UI-M0 D1–D3 deferrals. Optional enhanced
provenance remains optional; required artifact and lifecycle evidence remains.
The [current task continuation](../../tasks/windows11-integration.md#424-pre-start-service-provisioning-refinement--5-november-2026)
owns disposition and subsequent candidate-specific receipts.

### 7.6 Independent removal with outstanding recovery — 5 November 2026

**Source synthesis; independent recovery remains unresolved.** The completed
GitHub, web and Microsoft Learn investigations refine the same W11-W05/W11-W10
gap against upstream `4e23c781ca0b2e03e80289bca891dae6df09b6d6`. No reviewed
composition yet establishes supported recovery when independent removal or Reset
begins with every product service stopped and a machine obligation outstanding.
The evidence identifies a plausible retention building block and a stronger
discriminator, not an adopted topology or native result. Section 7.5's actual
object-rights and no-UI provisioning/reentry prerequisites remain separate.

The [current closure inventory](../../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026)
joins this discriminator with the exact installation/registration/update-owner
profile and [mandatory-state lifetime contract](../windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery).
The four lifetimes, compatible version handoff and final retirement below remain
required together; bounded retention cannot discard an outstanding obligation.

#### Four lifetimes and the actual removal scope

Under [architecture §11.2](../windows-time-architecture.md#112-upgrade-rollback-and-uninstall),
recovery needs trusted compatible **code**, protected mandatory **data**, current
operation **authority** and supported independent **invocation** together. A
directory/family match, recreated journal, Store signature or event notification
cannot substitute for the corresponding lifetime. The existing journal remains
authoritative; this refinement introduces no parallel recovery record.

Package registration and staged-content lifetime are distinct. Genuine strong
references can prevent destaging; removal can finish before eventual collection.
That is stronger than an incidental open file, but does not establish continued
service registration, removed-user activation or recovery authority. The older
Windows App SDK design describes partial retention caused by in-use DLLs; that
warning does not establish arbitrary partial destaging under a valid native
install-time strong reference. [S24, S103, S115]

Treat one-user, last-user, all-users, deprovisioning, Reset, Repair and update as
separate rows. Repair retains app data; Reset removes that app-data scope and
reinstalls. Neither overview specifies every machine-service/data transition or
a recovery barrier. A staged newer package does not prove an admitted successor.
`GetPackagesByPackageFamily` is current-user scoped; cross-user `FindPackages` /
`FindPackagesForUser` need administrative authority. An empty current-user result
or access denial cannot establish final machine removal for a LocalService actor.
[S24, S25, S112, S113]

#### Conditional retained-package and independent-invoker composition

**Owner-selected feasibility target; production composition unqualified:**
[OD-05 §7.11](../nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026)
and [§7.8](#78-owner-selected-sandbox-proof--29-november-2026) now select the
bounded assessment and Sandbox proof of this inference. A persistent native Windows dynamic dependency
could retain opted-in main-package content while an independently registered
invoker, such as Task Scheduler, supplies recovery activation. This could preserve
sealed package bytes instead of copying out a helper. It adds persistent machine
state and unresolved provisioning, activation, authority, timing, version and
retirement obligations. No task, dependency, provider, copied helper or extra
privileged role is selected by this finding.

Microsoft's specific guide/schema permit the **OS** dynamic-dependency
implementation to target a main package opting in through
`uap15:DependencyTarget` on Windows 11 22H2/build 22621+. The Mdd/Windows App SDK
implementation cannot target Main. Older leaf-page framework wording and a
general API build-22000 floor do not supersede that feature condition. The guide
frames its normal caller as an unpackaged app/installer: this is a NevroTick
applicability gap, neither a blanket packaged-caller prohibition nor a supported
self-pinning recipe. Build 22621 is only this feature's floor; it does not lower
the selected hardening profile's requirements, including Trusted Launch's
separate documented build-26100 floor. [S50, S103, S104]

Persistent dependency criteria include family, minimum version and architecture;
they do not exact-pin version A. Runtime resolution chooses a matching version
in the caller's user context. A process-lifetime dependency ends with its process;
file/key artifacts can outlast the creator. System-scope creation and explicit
deletion need administrative authority. Retention, runtime graph membership and
actual executable activation are separate observations. [S103, S105–S108]

**Version counterexample:** A arms a dependency and a task names A's versioned
executable; B later satisfies the criteria but refuses normal admission.
Retention of B proves neither preservation of A's absolute path nor B's ability
to reconcile A's journal. A supported compatible recovery handoff must precede
loss of A's usable path. `ExecAction.Path` is not a documented package-family /
version resolver; scanning for the newest directory would introduce privileged
resolver logic rather than close this proof. [S103, S110]

Post-deregistration launch is still the decisive missing link. Adding a package
to a graph establishes neither SCM registration, packaged activation, elevation
nor NevroTick authorization. The actual invoker must start compatible trusted
code with the required package identity, Trusted Launch/CIG and module closure.
A copied-out PE, inbox interpreter or unrelated Store-signed image cannot inherit
the product's operation authority. No weakened integrity or mitigation profile
is a recovery substitute; section 3 remains controlling.

Task hardening supplies a task SID for its documented LocalService/NetworkService
action setup and removes unlisted privileges from non-COM executable actions;
COM hosting can carry broader shared privileges. The definition, registration
credentials and actual token must agree. Task/folder DACLs separately govern
modification, execution and deletion, and these settings do not retroactively
prove initial process/thread/token protection. [S85, S109, S111]

Keep clock privilege, W32Time service-object rights, cross-user package observation
and task/code/anchor/journal access as separate authority proofs. Privilege
reduction grants no absent privilege; clock-setting authority grants no SCM
configuration right. Fixed operation-specific targets must remain product-owned,
without an arbitrary path/script/service/descriptor command interface. A proposed
W32Time ACL grant is another persistent change: `SERVICE_CHANGE_CONFIG` does not
provide `WRITE_DAC` to retire it. Dependency use likewise proves no authority to
delete a system-scoped reference. Artifact expiry and explicit deletion need their
own rights and crash-safe ordering proof. [S55, S68, S69, S71, S105–S109, S112,
S113, S116]

After durable completion or qualified transfer, task, anchor/reference and added
rights need interruption-safe retirement; indefinite privileged residue is not
complete removal. A surviving privileged mechanism needs the existing NV-DEC-001
decision before dependent implementation, preserving the complete-product boundary.

Task triggers provide invocation opportunities, not a removal acknowledgement or
hard recovery deadline. `StartWhenAvailable` concerns missed time triggers and
documents a default ten-minute queue delay. Boot-only recovery waits for a future
reboot; polling consumes resources without creating a hard elapsed-time bound.
Event stability, task conditions, retry exhaustion and no-login activation remain
specific evidence gaps. A calendar boundary is not a monotonic lease. [S86, S114]

#### Contrary evidence and limits of transfer

Microsoft documents uninstall restoration for environment variables changed
through `EnvironmentManager`; the pinned tracker records prior/current values,
and its design describes best-effort cleanup. This defeats a universal assertion
that MSIX can never restore external state. It is a resource-specific facility,
not an extension for W32Time, rate or arbitrary journal recovery. Its tracker
registry is not an undocumented command interface. [S117, S118]

| Inspected example | Useful fact and boundary |
| --- | --- |
| WSL uninstall | The pinned path invokes `MsiConfigureProductEx` with `INSTALLSTATE_ABSENT`; WiX owns service/MSIX removal actions. It does not establish a complete-MSIX-only native Settings hook. No embedded/external MSI is admitted. [S119] |
| MSIX Core | Its manager has a separate MSI owner. The inspected synchronous modern-Windows removal path redirects to native removal, while its PSF removal handler does nothing. Do not generalize that dispatch observation to every overload or to a product cleanup callback. [S120] |
| TranslucentTB | An Explorer component restores taskbar appearance after client death and separately terminates Explorer on matching package removal/update; its DLL path uses temporary copies. This is an independent-process, in-memory resource-recovery example, not a durable privileged clock/SCM owner or a selected sealed-code topology. [S121] |

The precise clock-adjustment API supplies no documented process-exit lease or
automatic package-removal rollback. That absence proves neither indefinite
retention nor identical reboot behavior on every build. The inert experiment
below measures no retained rate or residual phase envelope; architecture §10.4
keeps that native obligation. Restoring a universal Automatic/Running W32Time
state would still violate prior-state and successor/GPO requirements. [S116]

#### Held discriminator with an obligation pending at removal

Reuse section 7.3's same two removal cases and the existing S0.6/disposable-
environment card. **Held and unexecuted:** source preparation and scoped Sandbox
readiness do not admit this experiment. First identify a plausible supported
mechanism and its actual provisioning/activation assumptions. Bound attempts,
duration, work/output, interruption and cleanup before any execution. Use inert
dummy state only: no clock/W32Time mutation, production network, first UI or
blocked artifact.

Section 7.3 supplies the pending-at-removal setup and clean-STOP/successor controls.
An earlier cleanup means that precondition was not met; a marker alone proves no
dummy effect. A retained-path claim needs fresh actual activation after the
relevant deregistration, without an old product process or manual laboratory
launcher supplying continuity. An admitted interrupted inert seam must not rely
on required work continuing in the dying process after `SERVICE_STOPPED`. [S77]

Record observer mappings, genuine references, service/debugger/inherited handles
and unrelated registration/provisioning that could affect lifetime or scheduling;
not every query handle pins payload. The observer supplies neither restoration,
completion nor activation. Preserve required CHECK-27/native-memory instrumentation
and its appropriate control. Bind actual package/code/dependency, Windows/channel,
entry point/user, process/token/package identity, task/anchor/generation, raw errors
and independent elapsed order. Teardown follows the result boundary and remains
external cleanup evidence.

Distinguish completed restoration, a verified retained invocable path, authorized
successor/divergence with durable no-restoration disposition, and pending recovery
without a usable actor. These are evidence distinctions, not new runtime states.
A retained path is narrower than completed restoration; read-only Blocked proves
no restored availability. Timeout, queued restart, an old registration, event or
retained bytes alone is no pass.

Only a credible result justifies later pending-obligation Reset, nonfinal/last-user/
all-users/deprovisioning, update, repair/re-registration and reboot/interruption
rows. Prioritize stale A cleanup under admitted B, B refusing normal admission
while A still needs recovery, and criteria retaining B while A's task names A.
Wrong identity/generation, incompatible journal and successor changes must deny
writes beside useful valid controls; no reset of consumed authority or weakened
admission can manufacture success.

**Remaining support question:** which owner can be invoked with every product
service stopped, and either complete pending machine recovery before destructive
removal/Reset or retain trusted compatible code, protected data and current
authority until durable settlement? The answer must cover OS/channel/capabilities,
account/rights, activation, user scope, version handoff, finite failure and final
retirement. It remains with W11-W05 lifecycle CHECK-5/12/13/23/27 and authority
CHECK-1/2/15/16, plus W11-W10's existing package/activation/release checks.

The [current task §4.25](../../tasks/windows11-integration.md#425-independent-removal-with-outstanding-recovery--5-november-2026)
owns disposition and later receipts. OPEN-3/12/14 remain open; dependent takeover
stays blocked before mutation. Complete hardened MSIX, Core priority, scoped
Sandbox disposition, S134/general native restrictions, fuzz/storage holds,
UI-M0 D1–D3 deferrals and optional enhanced-provenance policy remain. No new
topology, privilege grant, external/embedded MSI or mandatory UI setup follows.

### 7.7 TUF-authenticated complete-package updates — 25 November 2026

[OD-05 §7.10](../nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
adopts [architecture §19.8](../windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater).
The UX is **Check for updates → verified eligible offer → “Update now?” → Yes
automatically downloads, independently verifies and installs the exact target**.
Check retrieves metadata only. There is no separate routine Download/Install
click; normal UAC/OS prompts remain, and changed target/material terms or stale
intent require renewed consent. This is an adopted design with unresolved
feasibility and implementation, not a functioning MSIX updater.

Reuse one ordinary on-demand retrieval worker and one narrow privileged
maintenance/trust owner. The broker receives no updater or arbitrary execution
command; no new resident privileged updater service, copied-out helper, task or
off-package watchdog is selected. The on-demand updater runtime qualification
follows [OD-05 §7.13](../nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026).
[OD-05 §7.14](../nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026)
requires a compatible client/crypto graph before GPL-2.0-only updater linkage.
Complete-product service isolation, PackageIntegrity, per-role mitigations and
all-file signing remain.

**Two required qualifications join before live apply:**

| Track | Owner and observable exit |
| --- | --- |
| TUF trust/time/client/state | Existing release/security/storage owners qualify independent freshness evidence, exact client/provider/licence/runtime graph, retained root/metadata progression, durable cross-process ownership and target/security-floor policy. A worker preview cannot authorize the machine or replace independent privileged verification. |
| Surviving Windows deployment/recovery | W11-W10/W11-W05 qualify a supported inert N → N+1 complete-MSIX invocation and compatible recovery when the old helper/UI dies, no user is logged in, successor launch fails, or interruption/reboot occurs. Compatible trusted code, protected data, current authority and supported invocation must survive together. |

Trust/time success cannot fill the surviving-invoker gap; a working package
transaction cannot fill the freshness/authorization gap. Existing native holds
govern both investigations. Only their successful join plus the selected Windows
trust/caller prerequisites admits real product apply; exact final-artifact and
release qualification follows. Sections 7.4–7.6 remain unresolved where their
evidence is missing, including independent removal/Reset with recovery pending.

Freeze the actual API/overload/options, caller identity and registration scope.
Microsoft's [AddPackageAsync](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager.addpackageasync)
describes current-user registration from a URI; this alone establishes neither
machine provisioning nor alternate-administrator/multi-user correctness. Its
applicability and [capability requirements](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations)
depend on the caller. Qualify standard-user initiation, denied/approved UAC,
alternate credentials, other sessions and Server independently. Do not claim
that every service-bearing MSIX universally lacks automatic-update support.

The stage holds exact final **post-signing/timestamping** bytes. The privileged
owner copies into a new protected local object, independently verifies the whole
package and expected publisher/identity, and retains custody through the native
API's path reopen and actual completion. Reject user/remote/UNC execution paths,
reparse/alias/hardlink substitution and arbitrary installation options. Do not
erase staging merely because an old helper exits; the next authorized owner must
be able to reconcile the operation and its exact target.

Before quiescence, qualify trust/time/intent, space/permissions, current policy,
state compatibility and usable eligible recovery. Then durably inhibit restarts,
quiesce original native work and deploy one complete generation. Observe actual
installed identity, service rights/configuration, effective protections and one
current controller before success. Public NTS availability is not the sole local
health oracle. An accepted request or lost reply remains uncertain until
reconciliation; no retry may refund clock authority or restore obsolete TUF state.

Prefer higher-version correction. Any exceptional lower-version recovery needs
narrow separately signed authority and compatible current state. Security-floor
advancement has its own commit rule and must preserve an eligible recovery path;
an update policy is not a remote runtime kill switch. Ordinary repair/reinstall
preserves established trust; deliberate trust decommission/reenrollment needs
its own authorized lifecycle rule.

Pre-V1 [WinGet capability](winget-distribution.md) remains required. Direct,
WinGet, an explicitly admitted future App Installer association and enterprise
management declare distinct update owners. External management is an admitted
policy state, not inferred from WinGet being present or a guessed installation
origin. These routes cannot become automatic fallback after TUF denial.

Use [signing §10](../windows-time-signing-guide.md#10-updater-signing-and-key-operations)
for separate TUF/Windows keys, final-byte publication, renewal and compromise
operations, and [release policy](../release-policy.md) for promotion/correction.
The [existing W11 §4.40 assignment](../../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
records stage owners, paired checks and outstanding evidence under existing
CHECK-9/12/13/15/18/20/21/23/24/25/26/27. No provider, keys, numeric TTL/work budget,
storage mechanism, surviving invoker or release pass is created by this plan.

### 7.8 Owner-selected Sandbox proof — 29 November 2026

[OD-05 §7.11](../nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026)
accepts one joint MSIX provisioning/recovery feasibility direction and Windows
Sandbox as its first native proof environment. Use the existing elevated
lifecycle helper, retained trusted compatible package code and protected machine
state, with independently invocable recovery; assess §7.6's native persisted
main-package dependency plus hardened Windows task. The actual provisioner,
task principal, supported initial/reentry invocation, package activation and
finite retirement remain to be established. The tested elevated-login denial
in §7.5 remains evidence for that actor; approval of a direction is no access pass.

Compare the [separate installer owners](../supporting-reviews/windows-service-security-and-ipc.md#what-installer-projects-actually-demonstrate)
and [independent activation cases](../supporting-reviews/windows-service-security-and-ipc.md#recovery-with-no-interactive-user).
For A → B, compare package readiness with the actual executable and journal
version the invoker can use after deregistration. Preserve any task registration
warning about triggers or logon. Observe the first compatible activation and
dummy settlement independently. These comparisons qualify no provisioner.

The helper owns W32Time service operations, while the Broker remains the narrow
clock writer. Before initial normal startup of the product services, preserve
the prior state and current ownership, establish pre-start isolation and usable
recovery, disable W32Time startup, stop it, and verify Disabled plus Stopped.
Failed/unknown handover prevents normal startup. Failed subsequent activation
must reconcile and restore the applicable prior state; it cannot erase the
obligation or presume a universal Automatic/Running baseline. Updates preserve
ownership between generations instead of reenabling W32Time or recapturing the
already-disabled state as a new baseline.

The [existing W11-W05/W11-W10 task](../../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026)
owns the finite profile and results under CHECK-1/2/5/12/13/15/16/18/23/27:

| Stage | Required evidence |
| --- | --- |
| Fix one supported profile | Name exact package, OS/build, actor/principal, requested rights, creation protection, independent invocation, state/code custody, version handoff and retirement. Missing supported ownership ends the profile with its precise blocker. |
| Inert isolation and removal | Observe actual pre-start protections and the pending-obligation running versus already-stopped/crashed removal pair. Fresh compatible recovery activation and dummy settlement must come from the proposed mechanism, never the observer or a manual laboratory launcher. |
| Guest W32Time handover | After candidate/job admission, observe the exact stopped/disabled readbacks before normal own-service startup, useful restoration after activation failure, and blocked startup after denied/timed-out/uncertain handover. Keep host state untouched. |
| Interruption and retirement | Qualify helper death, failed B, current-owner conflict, supported guest restart and final cleanup on the preserved obligation. Retained bytes or a task definition alone are insufficient. |

Bound attempts, elapsed work and cleanup in the existing task before execution;
stop on an unsupported right/invocation or exhausted budget, and reenter only
with changed relevant evidence or method. Current scoped Sandbox authorization
and candidate admission apply; no blanket host execution or unrelated hold lift
follows. Begin with inert cases; guest W32Time effects need their exact bounded
candidate, authorized operation and restoration plan.

Microsoft documents state-preserving guest-initiated restart from Windows 11
22H2 onward [S128]. Record the actual guest/client behavior; a restart or SYSTEM
launch alone proves no no-login recovery. Observe product restoration and
retirement before explicit disposal, and export the receipt first. New-guest
freshness is not product rollback. Record virtualization time behavior; Sandbox
evidence does not replace missing Server, multi-user, physical-clock or final
signed-package rows. OPEN-3/12/14 remain open, and any material unresolved
production topology choice still uses NV-DEC-001. No MSI switch, copied helper,
broader Broker privilege or native pass is adopted here.

## 8. Primary source register

Sources are dated retrieval evidence, not frozen platform guarantees. The
documentation does not establish actual project eligibility or native behavior.
S128 supports only the stated Sandbox platform behavior, not a NevroTick result.
S88 is explicitly reporter-supplied evidence; S91 is a historical Microsoft-ranked
employee reply. Their limited evidentiary scope is stated in section 7.5.

- **S01:** [Code-signing options](https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options).
- **S02:** [Store MSIX package requirements, identity and version rollback](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/app-package-requirements).
- **S03:** [Store MSI/EXE package requirements](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msi/app-package-requirements).
- **S04:** [Free Individual onboarding](https://learn.microsoft.com/windows/apps/publish/whats-new-individual-developer).
- **S05:** [Free Company onboarding](https://learn.microsoft.com/windows/apps/publish/whats-new-company-developer).
- **S06:** [Opening a developer account](https://learn.microsoft.com/windows/apps/publish/partner-center/open-a-developer-account).
- **S07:** [Microsoft Store policies](https://learn.microsoft.com/windows/apps/publish/store-policies).
- **S08:** [Distribution paths](https://learn.microsoft.com/windows/apps/package-and-deploy/choose-distribution-path).
- **S09:** [Store Web Installer](https://learn.microsoft.com/windows/apps/distribute-through-store/how-to-use-store-web-installer-for-distribution).
- **S10:** [Visibility and private audience](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/visibility-options).
- **S11:** [Package flights](https://learn.microsoft.com/windows/apps/publish/package-flights).
- **S12:** [MSIX catalog trust and App Control rules](https://learn.microsoft.com/windows/security/application-security/application-control/app-control-for-business/design/manage-packaged-apps-with-appcontrol).
- **S13:** [Process binary-signature mitigation policy](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_binary_signature_policy).
- **S14:** [Capabilities and restricted approval](https://learn.microsoft.com/windows/apps/package-and-deploy/app-capability-declarations).
- **S15:** [Packages containing services](https://learn.microsoft.com/windows/msix/packaging-tool/convert-an-installer-with-services).
- **S16:** [desktop6:Service schema](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-service).
- **S17:** [desktop7:Service schema](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop7-service).
- **S18:** [Change the system time right](https://learn.microsoft.com/windows/security/threat-protection/security-policy-settings/change-the-system-time).
- **S19:** [Required service privileges](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_required_privileges_infow).
- **S20:** [Service SID configuration](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_sid_info).
- **S21:** [UninstallActions](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop6-uninstallactions).
- **S22:** [GDK custom install actions](https://learn.microsoft.com/gaming/gdk/docs/features/common/packaging/packaging-custom-install-actions?view=gdk-2604).
- **S23:** [UpdateWhileInUse](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-uap17-updatewhileinuse).
- **S24:** [Package registration and lifetime](https://learn.microsoft.com/windows/msix/package/package-lifetime).
- **S25:** [Reset and Repair](https://learn.microsoft.com/windows/msix/desktop/managing-your-msix-reset-and-repair).
- **S26:** [WinGet download](https://learn.microsoft.com/windows/package-manager/winget/download).
- **S27:** [SignPath Foundation conditions](https://signpath.org/terms.html).
- **S28:** [Artifact Signing FAQ](https://learn.microsoft.com/azure/artifact-signing/faq).
- **S29:** [Older desktop preparation guidance](https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-prepare).
- **S30:** [Packaging overview](https://learn.microsoft.com/windows/apps/package-and-deploy/packaging/).
- **S31:** [Exploit Protection reference: CIG, ACG, CFG and other process mitigations](https://learn.microsoft.com/defender-endpoint/exploit-protection-reference).
- **S32:** [Exploit Protection configuration and PowerShell option names](https://learn.microsoft.com/defender-endpoint/customize-exploit-protection).
- **S33:** [Process-creation mitigation attributes](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute).
- **S34:** [uap10:Content schema, namespace and OS requirements](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-uap10-content).
- **S35:** [Package-integrity enforcement and default behavior](https://learn.microsoft.com/windows/msix/desktop/tamper-protection).
- **S36:** [Signing overview and package-integrity enforcement](https://learn.microsoft.com/windows/msix/package/signing-package-overview).
- **S37:** [Packaged desktop behavior, installed content and virtualization](https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-behind-the-scenes).
- **S38:** [AllowExternalContent](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-uap10-allowexternalcontent).
- **S39:** [PackagePathType and mutable/external path precedence](https://learn.microsoft.com/windows/win32/api/appmodel/ne-appmodel-packagepathtype).
- **S40:** [MSIX containerization and trust levels](https://learn.microsoft.com/windows/msix/msix-containerization-overview).
- **S41:** [Packaged DLL search order](https://learn.microsoft.com/windows/win32/dlls/dynamic-link-library-search-order).
- **S42:** [LoadPackagedLibrary](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-loadpackagedlibrary).
- **S43:** [SetProcessMitigationPolicy and activation restrictions](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessmitigationpolicy).
- **S44:** [Dynamic-code policy and exception fields](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_dynamic_code_policy).
- **S45:** [Image-load policy](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_image_load_policy).
- **S46:** [CFG policy](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_control_flow_guard_policy).
- **S47:** [User shadow-stack policy](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_user_shadow_stack_policy).
- **S48:** [CET compatibility flag](https://learn.microsoft.com/cpp/build/reference/cetcompat) and [EH continuation metadata](https://learn.microsoft.com/cpp/build/reference/guard-enable-eh-continuation-metadata).
- **S49:** [Store MSIX certification and publishing stages](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/app-certification-process).
- **S50:** [Trusted Launch package-identity restriction and build floor](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-trustedlaunch-trustedlaunch).
- **S51:** [Manual MSIX component/identity/application authoring](https://learn.microsoft.com/windows/msix/desktop/desktop-to-uwp-manual-conversion). Use its ordinary-UI authoring guidance, not its generic interactive-user note as a claim about SCM services.
- **S52:** [Application activation attributes and inheritance](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-application).
- **S53:** [Package root and ignorable-namespace semantics](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-f-package).
- **S54:** [ChangeServiceConfig2W configuration rights and setting classes](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-changeserviceconfig2w).
- **S55:** [Service security and default object access](https://learn.microsoft.com/windows/win32/services/service-security-and-access-rights).
- **S56:** [SCM dispatcher connection and own-process initialization](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-startservicectrldispatcherw).
- **S57:** [PackageUninstalling event arguments](https://learn.microsoft.com/uwp/api/windows.applicationmodel.packageuninstallingeventargs).
- **S58:** [RemovePackageAsync, cancellation and shutdown semantics](https://learn.microsoft.com/uwp/api/windows.management.deployment.packagemanager.removepackageasync).
- **S59:** [RemovalOptions and development-only data preservation](https://learn.microsoft.com/uwp/api/windows.management.deployment.removaloptions).
- **S60:** [Finite service preshutdown wait](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_preshutdown_info).
- **S61:** [GetServiceDirectory and uninstall deletion](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-getservicedirectory).
- **S62:** [GetServiceRegistryStateKey and uninstall deletion](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-getserviceregistrystatekey).
- **S63:** [Microsoft desktop6 reference XSD](https://github.com/microsoft/msix-packaging/blob/25a65f5c1690930813bcc10cdf1d59fa865f2bb1/resources/AppxPackaging/Manifest/Schema/2018/DesktopManifestSchema_v6.xsd), pinned `CT_Service` and account/startup types.
- **S64:** [Microsoft desktop7 reference XSD](https://github.com/microsoft/msix-packaging/blob/25a65f5c1690930813bcc10cdf1d59fa865f2bb1/resources/AppxPackaging/Manifest/Schema/2020/DesktopManifestSchema_v7.xsd), same pinned source revision.
- **S65:** [LockServiceDatabase compatibility-only behavior since Vista](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-lockservicedatabase).
- **S66:** [StartServiceW completion and disabled-service error](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-startservicew).
- **S67:** [Predefined service triggers and manual-start example](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop10-predefinedtriggerevents).
- **S68:** [UserRights CSP ChangeSystemTime and required LocalService assignment](https://learn.microsoft.com/windows/client-management/mdm/policy-csp-userrights#changesystemtime).
- **S69:** [ChangeServiceConfigW, startup mode and virtual-account support](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-changeserviceconfigw).
- **S70:** [QueryServiceConfig2W configuration readback](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-queryserviceconfig2w).
- **S71:** [SetServiceObjectSecurity and descriptor rights](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-setserviceobjectsecurity).
- **S72:** [CreateRestrictedToken and restricted own-token process creation](https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-createrestrictedtoken).
- **S73:** [CreateProcessAsUserW rights, descriptors and handle inheritance](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessasuserw).
- **S74:** [Permanent removal versus disabling token privileges](https://learn.microsoft.com/windows/win32/secbp/changing-privileges-in-a-token).
- **S75:** [Process security and dangerous object/handle access](https://learn.microsoft.com/windows/win32/procthread/process-security-and-access-rights).
- **S76:** [OWNER RIGHTS and implicit owner permissions](https://learn.microsoft.com/windows-server/identity/ad-ds/manage/understand-special-identities-groups#owner-rights).
- **S77:** [SetServiceStatus, cleanup and final stopped acknowledgement](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-setservicestatus).
- **S78:** [Service failure actions and recovery-command account](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_failure_actionsw).
- **S79:** [Non-crash failure-action conditions and activation](https://learn.microsoft.com/windows/win32/api/winsvc/ns-winsvc-service_failure_actions_flag).
- **S80:** [Service deletion notification and observer lifetime](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-notifyservicestatuschangew).
- **S81:** [DeleteService and SCM entry lifetime](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-deleteservice).
- **S82:** [W32Time trigger/task startup on Windows clients](https://learn.microsoft.com/troubleshoot/windows-client/active-directory/w32time-not-start-on-workgroup). Do not generalize its historical exact schedule to every supported build.
- **S83:** [Task Scheduler registered tasks](https://learn.microsoft.com/windows/win32/taskschd/tasks).
- **S84:** [Task actions and ordered executable operations](https://learn.microsoft.com/windows/win32/taskschd/task-actions).
- **S85:** [Task registration, execution identity and security](https://learn.microsoft.com/windows/win32/taskschd/security-contexts-for-running-tasks).
- **S86:** [Calendar-based trigger StartBoundary](https://learn.microsoft.com/windows/win32/taskschd/trigger-startboundary).
- **S87:** [Package-extension uninstall event arguments](https://learn.microsoft.com/uwp/api/windows.applicationmodel.packageextensions.packageextensionpackageuninstallingeventargs).
- **S88:** [Reported packaged-service DACL and access failures, issue #89711 comment](https://github.com/anthropics/claude-code/issues/89711#issuecomment-5473112111). Mutable third-party reproduction lead; the DACL string supplies no owner field or universal platform rule.
- **S89:** [Pinned WSL installer-service manifest](https://github.com/microsoft/WSL/blob/8a5e5418f75e70370314976da7fb2dc3fa0a5e06/msixinstaller/AppxManifest.in). Microsoft source example, not a NevroTick provisioning or Store-eligibility result.
- **S90:** [Pinned WSL service startup](https://github.com/microsoft/WSL/blob/8a5e5418f75e70370314976da7fb2dc3fa0a5e06/src/windows/wslinstaller/exe/ServiceMain.cpp) and [MSI worker/reentry implementation](https://github.com/microsoft/WSL/blob/8a5e5418f75e70370314976da7fb2dc3fa0a5e06/src/windows/wslinstaller/exe/WslInstaller.cpp). The MSI operation, infinite wait and process-local synchronization limit the analogy.
- **S91:** [Converted MSIX service activation discussion](https://techcommunity.microsoft.com/discussions/msix-discussions/msix-package-with-service-fails-to-immediately-install-the-service-/3497693), Microsoft-ranked employee reply of 23 June 2022. Historical product/channel observation, not a current universal startup contract.
- **S92:** [Pinned windows-service ServiceType and raw configuration conversion](https://github.com/mullvad/windows-service-rs/blob/aab40570b50c05b8e6f3c375171727e666ee42a0/src/service.rs), including `from_bits_truncate`.
- **S93:** [Pinned Microsoft SERVICE_PKG_SERVICE constant](https://github.com/microsoft/windows-docs-rs/blob/c882d801b7cefbb3e02d8b3c265341441a2207c0/docs/doc/windows/Win32/System/SystemServices/constant.SERVICE_PKG_SERVICE.html).
- **S94:** [Owner of a new object and token default owner](https://learn.microsoft.com/windows/win32/secauthz/owner-of-a-new-object).
- **S95:** [TOKEN_OWNER owner-eligible SID conditions](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_token_owner). DDI description supplies the eligibility condition; no kernel API is selected.
- **S96:** [Access-token object rights and TOKEN_ADJUST_DEFAULT](https://learn.microsoft.com/windows/win32/secauthz/access-rights-for-access-token-objects).
- **S97:** [Thread security and access rights](https://learn.microsoft.com/windows/win32/procthread/thread-security-and-access-rights).
- **S98:** [QueryServiceStatusEx status and PID validity](https://learn.microsoft.com/windows/win32/api/winsvc/nf-winsvc-queryservicestatusex).
- **S99:** [Automatically starting services](https://learn.microsoft.com/windows/win32/services/automatically-starting-services).
- **S100:** [UWP UpdateTask invocation](https://learn.microsoft.com/windows/uwp/launch-resume/run-a-background-task-during-updatetask).
- **S101:** [Preinstall task context, execution and retry limits](https://learn.microsoft.com/windows-hardware/customize/preinstall/preinstall-tasks).
- **S102:** [Package Support Framework script invocation](https://learn.microsoft.com/windows/msix/psf/run-scripts-with-package-support-framework).
- **S103:** [Native versus Mdd dynamic dependencies, package criteria and caller pattern](https://learn.microsoft.com/windows/apps/desktop/modernize/framework-packages/use-the-dynamic-dependency-api). The guide's unpackaged caller framing leaves NevroTick applicability unresolved.
- **S104:** [Main-package DependencyTarget opt-in and feature floor](https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-uap15-dependencytarget).
- **S105:** [TryCreatePackageDependency](https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-trycreatepackagedependency) and [AddPackageDependency](https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-addpackagedependency): criteria, scope and runtime lifetime.
- **S106:** [Package dependency process/file/key lifetime artifacts](https://learn.microsoft.com/windows/win32/api/appmodel/ne-appmodel-packagedependencylifetimekind).
- **S107:** [System-scope dependency creation](https://learn.microsoft.com/windows/win32/api/appmodel/ne-appmodel-createpackagedependencyoptions).
- **S108:** [Package dependency deletion and authority](https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-deletepackagedependency).
- **S109:** [Task Scheduler security hardening](https://learn.microsoft.com/windows/win32/taskschd/task-security-hardening).
- **S110:** [Task executable Path](https://learn.microsoft.com/windows/win32/taskschd/execaction-path).
- **S111:** [Task logon types and service-account context](https://learn.microsoft.com/windows/win32/api/taskschd/ne-taskschd-task_logon_type).
- **S112:** [Current-user package-family enumeration](https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-getpackagesbypackagefamily).
- **S113:** [FindPackages](https://learn.microsoft.com/uwp/api/windows.management.deployment.packagemanager.findpackages?view=winrt-26100) and [FindPackagesForUser](https://learn.microsoft.com/uwp/api/windows.management.deployment.packagemanager.findpackagesforuser?view=winrt-26100): cross-user observation authority.
- **S114:** [StartWhenAvailable time-trigger scope and default delay](https://learn.microsoft.com/windows/win32/api/taskschd/nf-taskschd-itasksettings-get_startwhenavailable).
- **S115:** [Pinned Windows App SDK dynamic-dependency design](https://github.com/microsoft/WindowsAppSDK/blob/3fd98f6ec5f3348d75d62407e828e9cf2fd211b8/specs/dynamicdependencies/DynamicDependencies.md#L666-L784). Incidental in-use retention is distinct from a genuine native strong reference.
- **S116:** [Precise clock-adjustment setter](https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-setsystemtimeadjustmentprecise) and [getter](https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemtimeadjustmentprecise): privilege/mode contract, with no documented process-exit lease.
- **S117:** [EnvironmentManager resource-specific uninstall restoration](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.windows.system.environmentmanager?view=windows-app-sdk-2.0).
- **S118:** [Pinned environment-variable tracking](https://github.com/microsoft/WindowsAppSDK/blob/3fd98f6ec5f3348d75d62407e828e9cf2fd211b8/dev/EnvironmentManager/ChangeTracker/EnvironmentVariableChangeTracker.cpp#L8-L77) and [best-effort design](https://github.com/microsoft/WindowsAppSDK/blob/3fd98f6ec5f3348d75d62407e828e9cf2fd211b8/specs/AppLifecycle/EnvironmentVariables/AppLifecycle%20-%20Environment%20Variables%20(EV).md#L13-L24).
- **S119:** [Pinned WSL MSI uninstall call](https://github.com/microsoft/WSL/blob/8a5e5418f75e70370314976da7fb2dc3fa0a5e06/src/windows/common/install.cpp#L408-L423) and [WiX service/MSIX removal owner](https://github.com/microsoft/WSL/blob/8a5e5418f75e70370314976da7fb2dc3fa0a5e06/msipackage/package.wix.in#L678-L839).
- **S120:** MSIX Core [separate MSI owner](https://github.com/microsoft/msix-packaging/blob/25a65f5c1690930813bcc10cdf1d59fa865f2bb1/MsixCore/MsixMgrWix/Product.wxs#L10-L70), [synchronous removal dispatch](https://github.com/microsoft/msix-packaging/blob/25a65f5c1690930813bcc10cdf1d59fa865f2bb1/MsixCore/msixmgrLib/PackageManager.cpp#L118-L153) and [empty PSF removal handler](https://github.com/microsoft/msix-packaging/blob/25a65f5c1690930813bcc10cdf1d59fa865f2bb1/MsixCore/msixmgr/PSFScriptExecuter.cpp#L13-L75), at the same pinned revision.
- **S121:** TranslucentTB [independent taskbar restoration/package callbacks](https://github.com/TranslucentTB/TranslucentTB/blob/d4636e439865df0a1a1419db408e055740ce5c74/ExplorerTAP/taskbarappearanceservice.cpp#L153-L356) and [temporary DLL copy](https://github.com/TranslucentTB/TranslucentTB/blob/d4636e439865df0a1a1419db408e055740ce5c74/TranslucentTB/loadabledll.cpp#L11-L86). Pinned user-process analogy, not privileged recovery qualification.

- **S122:** [Microsoft Store App Developer Agreement v8.11](https://cdn-dynmedia-1.microsoft.com/is/content/microsoftcorp/microsoft/store/documents/legal/ada/fy26/MS.Store.ADAv8.11.US.EN.pdf), published 17 March 2026, effective 17 April 2026, §10(c). Source for the publisher indemnity David rejects; no Store acceptance is recorded.
- **S123:** [Choose a Windows distribution path](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/choose-distribution-path), including direct MSIX download and optional App Installer delivery.
- **S124:** [Install Windows apps from a web page](https://learn.microsoft.com/en-us/windows/msix/app-installer/installing-windows10-apps-web), including package signing, target-device trust and direct delivery.
- **S125:** [`/INTEGRITYCHECK` and current Azure Artifact Signing requirement](https://learn.microsoft.com/en-us/cpp/build/reference/integritycheck-require-signature-check?view=msvc-170), rechecked through Microsoft Learn MCP on 28 November 2026. This is a distinct signing/profile prerequisite, not selection of a provider or proof of CIG admission.
- **S126:** [Creating a resource-only DLL](https://learn.microsoft.com/en-us/cpp/build/creating-a-resource-only-dll?view=msvc-170) and [`/NOENTRY`](https://learn.microsoft.com/en-us/cpp/build/reference/noentry-no-entry-point?view=msvc-170).
- **S127:** [PE format, image characteristics, resources and certificate table](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format). NevroTick's stricter unsigned resource-only shape is enforced by the linked repository reader; the generic format does not require that profile.
- **S128:** [Windows Sandbox overview](https://learn.microsoft.com/windows/security/application-security/application-isolation/windows-sandbox/), retrieved 29 November 2026; guest-initiated restart persistence from Windows 11 22H2 and disposable guest state. Use the [Sandbox skill](../../.agents/skills/environment/manage-windows-sandbox/SKILL.md) for actual instance ownership, admission, export and termination.
