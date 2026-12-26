# TUF-authenticated updates: assessment for the Windows time client

**Date:** 28 October 2026  
**Status:** Historical assessment with the adopted-design amendment in §12, 25 November 2026, and the Tough source-patch direction in §12.5, 29 November 2026. TUF authentication and the user-initiated complete-MSIX updater are selected; client/crypto/runtime admission, keys, time authority, protected storage and Windows deployment/recovery qualification remain open.<br>
**Baseline:** `windows-time-architecture.md`, RWTC-ARCH-001 revision 1.4.  
**Input:** David Osipov's ArtCraft proposal, issue 888, its supplied Markdown attachment, and the live issue discussion. [P1, P2]

**Current routing, 25 November 2026:** [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
adopts the TUF-authenticated complete direct-MSIX updater design with **Check for
updates → verified eligible offer → “Update now?” → Yes automatically downloads,
independently verifies and installs the exact approved target**. Normal UAC/OS
prompts remain; there is no separate routine Download or Install click. Use
[architecture §19.8](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
for the canonical contract and [§12 below](#12-adopted-direct-msix-updater--25-november-2026)
for adoption, corrections and open work. The older 21 November routing that
adopted neither TUF nor an updater is superseded. Store publication remains
rejected, MSI unselected, and signing/provider/trust/native work unresolved.

**Patch direction, 29 November 2026:** [OD-05 §7.12](nevrotick-owner-decisions.md#712-tough-verification-time-patch--29-november-2026)
selects the pinned Tough 0.24.0 verification-time patch in
[§12.5](#125-tough-source-patch--29-november-2026). The C288 default-feature
upstream scope passed on 22 December. [OD-05 §7.13](nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026)
permits qualification of narrow on-demand runtimes for both existing updater
roles. [OD-05 §7.14](nevrotick-owner-decisions.md#714-gpl-20-only-updater-code-and-compatible-crypto--22-december-2026)
retains GPL-2.0-only for those roles and holds the current AWS-LC graph before
linkage. [C289](../tasks/development-backlog.md#c289-resolve-the-compatible-updater-graph-prerequisite--22-december-2026)
owns compatible-provider feasibility and re-entry. Product dependency
admission and independent time authority remain open.

**Historical scope:** §§1–11 retain the 28 October MSI-era assessment, candidate
language and original evidence limits. Their “current plan,” “before a decision”
and “if adopted” wording describes that checkpoint, not today's disposition.
The proposal's research and library observations are not executed product tests.
The later correction in §12 qualifies the incomplete `rust-tuf` comparison.

## 1. Assessment

**The proposal is relevant to this product. Independent release authorization, persistent trust, explicit downgrade policy and preservation of verified bytes would strengthen a future update path. TUF is a credible framework to evaluate for that purpose. Its implementation cannot be selected yet.**

The largest additional problem is specific to this application: it must repair incorrect time, while authenticated-update freshness needs a defensible time basis. The inspected `tough` 0.24.0 client also retains system wall-clock history and rejects backward movement. That can conflict with a legitimate clock repair. Dependency compatibility and the Windows installation boundary create two further gates.

The current plan already specifies a complete signed MSI and no bespoke privileged auto-updater. TUF could authenticate acquisition of that same complete MSI, including a user-initiated update. It need not imply automatic installation, separate UI/service packages, or another continuously running privileged service. Those are integration choices, not consequences of choosing the protocol. This assessment leaves revision 1.4 in force. [A, §19.5]

The user's follow-up comment makes a useful distinction: independent release authentication can have its own milestone, while the full TUF lifecycle has a separate cost and decision. This evaluation preserves that distinction. The fetched discussion contains the proposal, a related-issue bot comment, and the author's impact assessment; it does not establish maintainer approval. [P2]

### Review method and confidence

Three independent reviewers examined protocol/time, Rust dependencies, and Windows integration. They received the relevant pinned website guidance: independent review, architecture, threat modeling, dependency discovery, cryptography, build/deployment and fault recovery. Their initial observations were retained before technical reconciliation. The coordinator separately checked the consequential `tough` source paths, Microsoft interfaces and current specification.

This is source and document evidence. No application was built, dependency graph resolved, package installed, clock changed, signing key created, repository published, or Windows behavior tested. Proposed scenarios below are unexecuted. A source-derived failure possibility is not a demonstrated vulnerability in a deployed product.

## 2. Requirements worth carrying forward

The following transfer directly from the proposal as candidate requirements. Most concern the application's authority boundaries as much as its cryptography. [P1]

| Requirement | Interpretation for this product |
| --- | --- |
| Release authorization is independent of delivery | A feed, allowed hosting account, filename, redirect or downloaded checksum cannot authorize replacement code by itself. |
| Authenticate the complete target identity | Enforce product, complete-package format, architecture, supported OS policy, channel, release version, digest and exact size. Authenticated fields still need application policy. |
| Retain trust across restarts | Bootstrap once, retain authenticated root and required metadata, and reload them on later attempts. Ordinary errors must not restore the embedded root. |
| Distinguish root administration from release approval | Independent root custodians do not compensate for a compromised release signer that alone can approve targets. |
| Verify all downloaded bytes | Completion, cached files, resumed transfers and the final privileged copy must satisfy the same authorized identity. |
| Preserve platform verification | Required Authenticode publisher policy remains an additional admission condition. |
| Fail update admission safely | An update failure leaves an otherwise valid installed time client usable under its existing clock-safety rules. |
| Assign operational ownership | Bootstrap, renewal, intermediate-root retention, compromise recovery and long-offline clients need maintained procedures. |

The launcher/app delegation hierarchy is not immediately useful here. The time client has one product lifecycle. A single complete target per supported architecture/channel is a reasonable starting candidate; separate UI, broker, engine or helper updates would reopen the deliberately unified lifecycle. Delegations can be evaluated later if there is a concrete authority-separation need.

TUF's security model addresses substitution, replay, inconsistent repository views and bounded freshness. It cannot compel delivery or detect malicious behavior in code approved by sufficient authorized signers. A compromised build followed by the required valid approvals remains a release-process problem. [S2]

## 3. The clock is the decisive adaptation

### 3.1 What the protocol provides

The inspected TUF specification is **1.0.37, dated 8 October 2026**. It uses a fixed start time for an update workflow. It allows an expired installed root and expired intermediate roots during sequential authenticated rotation, but requires the final root to pass expiry before continuing. Ordinary failure is not permission to reset trust. Some authenticated key-rotation transitions intentionally discard specified timestamp/snapshot history; an application must preserve those protocol rules rather than invent a universal never-reset-counter rule. Support for bogus clocks remains an open question in the specification. [S1]

Consequently, this product must supply a separate answer to: **what evidence is sufficient to evaluate freshness at the start of this update?** Neither the protocol's timestamp role nor a publisher's release date supplies current UTC to the client.

### 3.2 Concrete `tough` behavior

At the package-associated source commit `98d8eb8b2ce63515d9b4981c938ef6453c5b5771`, `Datastore::system_time()` samples system wall time, compares it with `latest_known_time.json`, rejects a smaller value, and saves the new sample. `Repository::load` invokes that routine before loading and validating repository metadata. The examined loader offers no caller-supplied verification-time parameter. [S4, S5, S6]

**Source-derived failure scenario:** Windows incorrectly says 2040; an update attempt persists that sample and subsequently fails metadata verification; the time client legitimately repairs Windows back to the correct date; a later update attempt encounters a persisted time floor above the repaired clock. The source supports this possible availability failure. Its exact reachable behavior and recovery require fixtures against the selected artifact; no reproduction was performed.

A normal backward correction can also interact with that floor, even without an extreme date. Setting `ExpirationEnforcement::Unsafe` is not a resolution: it removes expiry protection, and the inspected load path samples time regardless. [S5, S7]

An entry check that waits for acceptable OS time is useful but insufficient on its own. Windows time may change between that check and subsequent library reads or writes. Qualification needs a supported caller-time interface or an evidenced transaction/time-generation policy covering every consequential read, persistence operation and final admission. This assessment does not propose freezing the global clock.

### 3.3 A time value needs provenance and uncertainty

NTS authenticates exchanges with an identified peer; it does not guarantee every peer's UTC claim. RFC 8915 explicitly discusses the initial certificate-time difficulty and residual delay attacks. A successful NTS exchange therefore cannot erase an earlier weak bootstrap basis or the assumptions behind source selection. [S8]

| Available evidence | Candidate update treatment to evaluate |
| --- | --- |
| Fresh NTS-derived estimate under an independently qualified policy | Consider only with explicit source authority, provenance, age and uncertainty assumptions. |
| Qualified holdover during known continuity | Consider only while its growing uncertainty remains within policy; specify sleep and elapsed-time behavior. |
| Persisted conservative authenticated-time floor from a previous boot | Derived from the accepted estimate minus its uncertainty under the qualified model; useful as a historical lower bound, but insufficient by itself to establish present freshness after an unknown offline interval. |
| NTS acquired using plain-NTP or operator-approximate certificate time | Preserve that provenance; decide explicitly whether it satisfies update policy. |
| Plain NTP helper, HTTP Date, release date or unreliable OS clock | Cannot become release-freshness authority merely because the value looks plausible. |

A useful candidate rule follows from elementary interval reasoning. If a justified model places current UTC at update start in `[L, U]`, and expiry is `E`, conservative freshness admission requires **`E > U`**. If expiry falls inside the interval, freshness is uncertain. A historical lower bound gives no finite `U`.

This is an additional application policy for evaluation, not a standardized TUF extension. The actual interval must be defensible under the chosen threat and oscillator model; statistical confidence alone is not an unconditional security guarantee. The selected library must still execute the normal protocol correctly.

There is also an authority issue. The accepted threat model includes a compromised synchronization engine. A `time_is_trusted` boolean or interval supplied by that engine cannot silently become new authority to install privileged code. Its influence would concern freshness and release eligibility; it would not let the engine forge target signatures. The update-time evidence producer and verifier need a documented trust boundary. Broker clock-correction limits do not, by themselves, prove UTC to an updater. [A, §§6.3, 14.2–14.4]

### 3.4 Recovery must avoid circular dependence

An engine defect might prevent acceptable time acquisition while an update is needed to fix that defect. The eventual design needs one qualified remedy:

1. Restore acceptable time through an already authorized, adequately authenticated path, then perform normal update verification.
2. Provide an explicitly authorized complete-MSI maintenance route with independently authenticated artifact identity and version policy, preserving existing trust state.
3. Remain blocked when neither route can meet policy, while retaining the installed client's safe operating state.

The second route cannot be an automatic fallback after TUF rejection. Its trust bootstrap, publisher verification under a wrong clock, version restrictions and state preservation require evidence. An arbitrary checksum from the failed delivery channel is insufficient. Resetting the root, ignoring expiry or writing Windows time from an untrusted helper merely to unlock installation is not an acceptable recovery design.

## 4. A concrete Windows integration option

**Option A, for evaluation:** an ordinary on-demand acquisition worker plus the installed elevated maintenance helper, all delivered within the same MSI. The ordinary worker can preview and download. The helper is the sole writer of authoritative machine update trust and independently authorizes installation.

```mermaid
flowchart TD
    R["Repository and delivery hosts"] --> W
    subgraph U["Ordinary user context"]
        UI["Native UI"] --> W["On-demand update worker"]
        W --> C["Untrusted candidate cache"]
    end
    UI -->|"Authorized elevation"| H
    C -->|"Bounded metadata and bytes"| H
    Q["Qualified update-time evidence: open design"] --> H
    subgraph M["Elevated maintenance context"]
        H["Independent verifier and trust owner"] --> T["Protected UpdateTrustState"]
        T --> H
        H --> S["Protected complete signed MSI"]
        S --> I["Windows Installer"]
    end
    I --> P["One installed product: UI, engine, broker and helper"]
```

This diagram describes a candidate, not an adopted architecture. Its important cost is that the helper gains bounded offline metadata parsing and signature verification. It avoids assuming that a normal-user process can safely own machine trust history, but it does not make that added privileged parsing surface free.

### Authority and handoff

1. **Preview:** the ordinary worker reads an allowed snapshot of current trust and downloads into a disposable cache. Its result is nonauthoritative. It cannot write the canonical root, metadata history or installed-version policy.
2. **Admission:** after authorized elevation, the installed helper takes the machine update lock and loads protected state itself. It independently verifies bounded metadata and target eligibility. A serialized `VerifiedTarget`, digest or success flag from the worker remains untrusted input.
3. **Final staging:** the helper copies into its own protected location, completely verifies the final artifact, and applies the required publisher policy. It constrains names, paths, parent directories, reparse points and links.
4. **Installation:** the helper invokes only the permitted local MSI and fixed, allowlisted parameters. The existing product lifecycle then quiesces and replaces the coherent component set.
5. **Commit:** installed-version state follows the real MSI outcome. Authenticated trust progress is not automatically undone when installation fails. Unknown outcomes are reconciled before retry.

The proposed privileged routine needs no direct download access; missing metadata can cause a bounded refetch request or failure. Verification still parses hostile material. Limits must cover file size, role/delegation count, rotations, signatures, strings, total work and storage before expensive processing.

**Actual-byte continuity is a qualification gate.** `WINTRUST_FILE_INFO` can identify an open file handle, whereas `MsiInstallProductW` receives a path and properties, including potentially a URL or network path. Therefore, verifying a handle and later passing a path does not itself establish that Windows Installer consumes the same bytes. Protected final staging, constrained parameters and real Windows reopen/read behavior need verification. [S9, S10]

The package must already contain all required product payloads. Later signing, timestamping or any byte mutation invalidates an earlier target digest, so repository metadata must describe the final signed MSI. External transforms, repair sources or custom-action arguments cannot acquire authority merely because the base MSI is authenticated.

### Boundaries retained

The clock broker receives no updater HTTP client, TUF parser, arbitrary executable path or installation command. The engine does not acquire update dependencies simply because it already performs networking. The UI presents operations and status without owning machine trust. A separate restricted updater identity is another possible topology, but would add provisioning, IPC and trusted-output questions. It is not selected here.

For a future complete MSIX distribution, deployment ownership must be resolved separately. A voluntary in-app TUF check does not demonstrate enforcement over every Store, App Installer or managed repair/update path. Keep one supported update owner per distribution route; do not create competing installers. This is an integration requirement, not a claim that MSIX makes TUF impossible.

## 5. Persistent trust and four different rollback policies

Use a distinct conceptual **UpdateTrustState**. Existing clock trust, correction budgets and W32Time ownership journals have different writers and purposes.

| State or operation | Required distinction for a future design |
| --- | --- |
| Metadata replay protection | Retain authenticated history and follow protocol-defined recovery transitions. |
| Application downgrade | A new metadata version can identify an older application; enforce product policy separately. |
| MSI transaction rollback | Restore a compatible authorized previous installation after failure without silently restoring obsolete update trust. |
| Repair/reinstall | Preserve established update identity, policy and accepted trust unless an explicit supported reset is authorized. |
| Disposable download cache | May be deleted and refetched; it carries no authoritative machine history. |
| Installed-version record | Records committed installation, not merely discovery or acceptance of newer metadata. |

For ordinary update and repair, missing, corrupt or unwritable established trust blocks update admission rather than triggering fresh bootstrap. Full uninstall/reinstall needs an explicit retention/reset policy. An intentional administrator or complete VM/disk snapshot rollback can defeat ordinary filesystem history; no device-wide irreversible antirollback guarantee is established here.

The proposal's persistent-datastore warning is correct: the `tough` loader defaults to temporary storage. Its caller must also explicitly supply the retained trusted root on restart. In the inspected implementation, state uses direct file writes and root replacement includes remove/create operations. This does not establish the required atomicity, power-loss durability or cross-process ownership contract. A persistent directory setting alone is insufficient. [S4, S5, S6]

Trust-state commit is not one all-or-nothing transaction that necessarily rolls back every accepted role if a later target fails. The application must preserve valid protocol progress and separately track the installer transaction. Conversely, no target installation may proceed when a required persistence step failed.

## 6. Dependency findings

| Candidate | Verified or qualified observation | Disposition |
| --- | --- | --- |
| `tough` 0.24.0 | Own license is `MIT OR Apache-2.0`; package-associated source pin recorded below. Mandatory AWS-LC metadata crypto; hardwired wall-clock history; persistence integration remains open. | Credible candidate; not admitted. |
| `tuftool` 0.17.0 | Publisher-side repository/signing tool from the same project. | Assess independently as release tooling; not a Windows runtime prerequisite. |
| `tuf` 0.3.0-beta14 | Registry release observed by dependency reviewer; mandatory `ring`. Release-era source has supplied-time methods but constructor paths still use wall time. Exact published archive/source parity unverified. | Comparison lead; no demonstrated compatible replacement. |
| `libdd-tuf` 0.3.1 | Reviewer observed a registry fork with mandatory `ring`; exact source association unresolved. | Secondary lead only. |
| `tuf-on-ci` 0.21.0 | Publisher tooling at pinned release commit; online signing choices require client interoperability checks. | CI/signing candidate; no selection. |

The primary `tough` package is **not Apache-only**. Its own license does not clear the entire linked graph. The current Chrony-derived plan holds AWS-LC/ring native graphs pending authoritative review of the exact distribution. This remains an existing dependency-admission constraint, not a new blanket legal verdict about every possible use of TUF. A process split does not automatically resolve that question. [A, §§18.6–18.7; S11]

The distinction between TLS and metadata crypto matters. `HttpTransportBuilder` has a TLS `CryptoProvider` hook, but metadata verification directly calls AWS-LC. Disabling HTTP or supplying the planned CNG TLS provider does not remove the mandatory metadata dependency. A supported compatible metadata backend would require additional evidence or upstream work. [S11, S12, S13]

Stream completion is another concrete integration obligation: `read_target` exposes data before final checksum validation. Successful stream creation or a verified prefix is insufficient. Consume and validate the whole target before treating it as executable material, and require exact signed size in the qualified path. [S14]

The evidence identifies candidates, not a complete dependency audit. No new Cargo lockfile, native graph, SBOM, Windows build or resource measurement exists. Publisher tools and runtime libraries need separate manifests and admission records. The dependency reviewer also recorded vendor patch floors; these do not constitute current whole-graph vulnerability clearance.

## 7. Release operations and Windows signing

The proposal appropriately treats key custody as an operational design. Candidate root and targets thresholds must be chosen separately. Two keys accessible to one compromised release job do not create independent approval. Root backups, successor-root publication, targets approval and emergency recovery need named maintainers with rehearsed procedures. [P1]

A small first repository can avoid delegation complexity, but it still needs renewal monitoring, retained intermediate roots, an explicit supported offline window, and a process for an authorized release that later proves unsafe. Expiry periods must fit real maintainer availability and the intended security window; no numerical periods are selected by this assessment.

Publisher/client compatibility must be demonstrated with the exact keys and metadata formats. In the inspected `tuf-on-ci` documentation, Sigstore online signing is experimental and not supported by all clients. A shared TUF label does not establish compatibility. Do not select experimental or newer algorithms merely because a publishing tool offers them. [S15]

TUF metadata signatures do not substitute for Windows publisher signing, installer UAC behavior, DLL-loading protections or enterprise application-control policy. The existing free-OSS-signing objective remains a separate provider/eligibility question. This assessment offers no guarantee of free Authenticode issuance or reputation.

## 8. Threat-model delta

These are assessment-local scenarios, not new canonical THR identifiers. They describe candidate controls and remaining assumptions; likelihood and CVSS are not established.

| Scenario | Proposed control to evaluate | Residual or unresolved question |
| --- | --- | --- |
| Delivery host supplies replacement executable and digest | Independently authorized target plus required publisher verification | Compromise of sufficient release authority remains capable of authorizing bad bytes. |
| Old metadata replayed after restart or repair | Protected retained history and explicit initialization | Valid whole-machine rollback is outside ordinary file-based protection. |
| New metadata withheld while time is wrong | Qualified time basis, expiry and observable failure | Delivery cannot be forced; false or unbounded time can defeat freshness claims. |
| Future OS time contaminates saved client clock history | Qualified time interface and explicit recovery | `tough` behavior is source-supported; a safe integration has not been demonstrated. |
| Compromised engine supplies a trusted-time label | Explicit update-time authority and evidence checking | Reusing engine status as privileged release authority is unresolved. |
| Worker/cache altered before installation | Helper re-verification and protected final artifact | Real MSI path/reopen behavior must be tested. |
| Crash or disk-full during accepted metadata persistence | Durable ordered state transitions and restart recovery | Existing library writes do not establish product durability. |
| Failed update restores obsolete keys or resets clock budgets | Separate trust, install and clock state ownership | Compatible rollback and blocked-release policy still need concrete definitions. |
| Routine update failure disables healthy time synchronization | Separate update health and time health; admission before quiescence | Existing unsafe clock states must remain blocked under their own rules. |

## 9. Lightweight operation and user experience

An on-demand worker would be a way to preserve the lightweight goal: start for an explicit or later approved scheduled check, stream bounded data to disk, publish status, and exit. It is an architectural option, not a measured performance claim. Measure idle footprint, active memory, package size, network use and cancellation after selecting a real graph.

The UI should keep synchronization health and update health distinct. For example: “Time synchronization is healthy. Update verification is waiting for reliable time,” or “An update was found; administrator approval is needed to install.” Messages should reflect actual state rather than claiming the device is fully secure. Preserve keyboard operation, screen-reader labels and actionable error details without exposing secrets.

An update error must not reopen the W32Time ownership race, relax time-step budgets, erase mandatory policy or label weak bootstrap as authenticated tracking. Only an admitted installation should quiesce the services. If recovery cannot restore a valid coherent product, report that blocked state honestly.

## 10. Evidence required before a decision

Keep this investigation finite. The next decision package should answer four questions:

1. **Clock:** name the authoritative time source and allowed provenance, uncertainty/age limits, fixed-start handling, clock-change behavior and independent repair route. Demonstrate a usable library interface rather than an assumed wrapper.
2. **Dependencies:** identify a maintained client and exact compatible metadata-crypto graph, storage capabilities and package/source relationship. Compare upstream-supported changes with alternatives; do not solve this by blindly adding a fork.
3. **Windows authority:** select the sole UpdateTrustState writer and specify byte continuity through the actual MSI entrypoint, including repair and concurrency.
4. **Operations:** assign root/release custody, renewal, offline support, key compromise recovery and publisher/client compatibility, with a sustainable cost model.

After those choices, a bounded qualification campaign should include these paired observations:

| Hostile or fault case | Legitimate neighboring observation |
| --- | --- |
| Far-future time, backward repair and restart | Qualified correct time remains usable without resetting trusted roots. |
| Only a saved lower bound or fabricated engine status | An admitted current interval/provenance passes; insufficient evidence does not. |
| Expired final metadata, insufficient distinct signers, skipped root | Valid sequential rotation, including permitted expired intermediates, succeeds. |
| Replayed or corrupt state after reboot/repair | Current consistent metadata works with retained authenticated progress. |
| Interrupted trust writes or simultaneous helpers | One owner commits; failures preserve recoverable legitimate state and block installation when required. |
| Partial stream, modified resume/cache, copied-file race | Complete final artifact matches independent expected bytes, exact size and identity. |
| Valid TUF target with wrong publisher, or valid publisher on forbidden target | Both authorization layers pass only for the policy-eligible package. |
| Path/link replacement or hostile MSI properties | Actual installer consumes the protected authorized MSI with allowed parameters. |
| Installation fails after root rotation | Compatible authorized recovery preserves current update trust and one clock owner. |
| Time engine is broken and update is required | The documented independent maintenance/time-recovery route works, or remains explicitly blocked. |
| Workflow stalls, sleeps or changes time generation | A fresh bounded workflow works; old admission is not reused indefinitely. |
| Release metadata renewal or intermediate-root publication fails | Monitoring and a rehearsed repair restore update availability without a weaker automatic path. |

## 11. Documentation impact if adopted later

The current architecture, diagrams and ASVS profile must receive one coherent revision after a choice. This assessment is input to that revision; it is not a parallel normative security plan.

Affected areas include architecture/process boundaries (§§3–6), time and recovery (§§8–10), durable ownership and lifecycle (§§11–12), threat model (§14), mitigation qualification (§15), dependencies (§18), distribution (§19) and verification/rollout/open questions (§§20–22). Existing OPEN-1 and OPEN-8 remain relevant; CHECK-13/15/18/23/25/26/27 need update-specific cases rather than being presumed satisfied by earlier review.

The ASVS 5.0.0 worksheet needs targeted reassessment for actual update HTTP, URL construction, signatures, target selection, privileged authorization, persistence and check-to-effect continuity. In particular, the existing conditional HTTP rows 4.2.1/4.2.2/4.2.3/4.2.5/12.2.1/15.3.2 gain an explicit client workflow; 1.2.2's prior dynamic-URL assumption needs review. Adding an HTTP client does not introduce an HTTP server or invalidate every server-only exclusion. No ASVS conformity or implementation status changes follow from this research.

**Recommendation for discussion:** keep TUF as a serious candidate and retain the proposal's independent-authentication requirements. Defer protocol/library/topology adoption until the clock, dependency, Windows handoff and release-operation gates have concrete answers. A smaller signed-manifest milestone remains possible, but its missing freshness, rotation and replay guarantees must be stated; adding those back informally risks recreating a bespoke update protocol.

## 12. Adopted direct-MSIX updater — 25 November 2026

**Authority:** David accepted the preceding complete-package/TUF design and
replaced its three-step Check → Download → Install UX with one update decision
after a successful eligible check. [OD-05 §7.10](nevrotick-owner-decisions.md#710-tuf-authenticated-direct-msix-updater--25-november-2026)
records that choice; [architecture §19.8](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
owns technical semantics. This amendment changes design status, not implementation
status. No key generation, provider onboarding, signing, host configuration,
dependency adoption, package deployment or native qualification follows merely
from this record.

| Decision or retained boundary | Current disposition |
| --- | --- |
| Delivery and scope | One complete directly distributed signed MSIX, one initial stable channel, full-package updates; UI/Engine/broker/helper remain one lifecycle. Store stays rejected and MSI is no automatic fallback. |
| User action | Check downloads metadata only. A verified eligible target can produce “Update now?”; Yes starts its automatic download/verification/apply sequence. No or dismissal downloads no package. Changed target/material terms or stale/expired intent needs renewed consent; normal UAC and unavoidable OS prompts remain. |
| Runtime ownership | An ordinary on-demand retrieval/preview worker plus one narrow privileged maintenance/trust writer. No new resident privileged updater or Broker updater command. [OD-05 §7.13](nevrotick-owner-decisions.md#713-bounded-updater-tokio-qualification--22-december-2026) permits qualifying the two on-demand Tokio runtimes. |
| Trust history | `UpdateTrustState` is protected mandatory metadata state. An ordinary check/cache is nonauthoritative for machine history. Independent privileged verification and protocol-ordered durable progress precede lifecycle effects. |
| Independent policies | Metadata progress, installed version, security floor/recovery eligibility and clock authority have distinct transitions. Failed deployment does not erase accepted metadata or refund correction budgets. |
| Live apply | Both qualified trust/time/client/state and surviving Windows deployment/recovery are mandatory. Passing only one does not admit live apply. |
| Existing delivery/UI obligations | Pre-V1 WinGet capability, x86-64-v3, both Windows families, required signatures/mitigations, UI-M0/D2 boundaries and current native/fuzz/storage holds remain. |

### 12.1 Evidence retained and corrected

The TUF specification was rechecked at **1.0.37, 8 October 2026**, on 25 November.
Its fixed workflow start, sequential authenticated root rotation, permitted
expired intermediate roots, specified role-history reset and retained numbered
root requirements remain applicable. TUF authenticates target acquisition; it
does not install MSIX or supply trustworthy current UTC. The normal protocol
must not be replaced by a bespoke signature/checksum design. [S1, S2]

**Unpatched `tough` finding remains source-derived.** The inspected loader writes wall-time
high water before later metadata admission. A future-clock attempt followed by
legitimate backward repair can therefore conflict with it. No fixture has
executed that scenario here. Product-owned retained-root handling, durable
storage/locking, final stream completion and exact-byte custody remain separate
integration obligations. A CNG TLS hook does not remove mandatory AWS-LC metadata
verification. The 25 November Engine-only runtime rule precluded transplanting
this graph into the UI or maintenance helper. The 22 December qualification
direction in OD-05 §7.13 resolves the updater-role runtime selection, with exact
per-process graph and crypto/licence admission still due. [S4–S7, S11–S14]

**Correction to §6's incomplete `rust-tuf` comparison:** at the already recorded
source pin `37b51666633b100a51eb1e6eaf700314e17ccfb4`,
`Database::from_trusted_metadata_with_start_time` accepts explicit time, and
`Client::from_database` can construct from that database; supplied-time update
APIs also exist. A caller is not forced to use only a wall-clock constructor.
The trusted constructor is for embedded or retained authenticated trust, never
TOFU of an arbitrary downloaded root. Ring, Chrono, beta/API maintenance,
provider/licence and protected-storage questions still require exact graph
admission. No published-archive parity, build or Windows result is established;
removing optional HTTP transport does not qualify that graph. [U1]

Microsoft's `AddPackageAsync` documentation describes current-user package
registration from a URI. That does not qualify machine provisioning, alternate
administrator identity, multi-user service behavior or survival of the packaged
helper. Deployment options can terminate associated package processes; an
in-memory await/destructor is not a recovery owner. `packageManagement`
applicability depends on the actual caller/AppContainer context. These facts
invalidate simplistic “just call AddPackage” and “all MSIX updaters require this
capability” assumptions, but choose no supported NevroTick invoker. [U2, U3]

### 12.2 Choices still requiring concrete qualification

The Tough patch direction is selected in §12.5; the actual client/crypto/runtime
graph and updater time-evidence mechanism remain unadmitted.
An Engine `trusted_time` flag, OS wall clock, HTTP Date or NTS authentication
alone cannot establish privileged freshness. If qualified UTC evidence supplies
`[L,U]`, the conservative expiry rule is `E > U`; a historical floor alone is
insufficient. Preserve fixed-start TUF verification and separately revalidate
the bounded admission lease before effect. Windows PKI still has its own actual
time/offline/revocation behavior; a supplied TUF time does not change it.

The custody design is adopted: final target hash/length follow **all** signing
and timestamping; the privileged owner independently copies/verifies into a
protected local stage and preserves the same bytes through deployment. The
exact storage schema, native locking/durability/path API and deployment invoker
remain to qualify. Missing/corrupt established trust blocks update admission;
repair/Reset/reinstall and deliberate decommission/reenrollment require explicit
retention rules. An OS acknowledgement is not proof of a healthy installed
version, and a floor advance must not eliminate the only eligible recovery path.

The preceding design proposed separate 2-of-3 root and targets custody, with
restricted online snapshot/timestamp roles. This remains the concrete custody
recommendation to qualify; it is not an inventory of provisioned keys or a
substitute for David's single human release authority. Select actual algorithm,
key format/provider, independent custody domains, backup/recovery, expiry/renewal
cadence and supported offline window before key creation or production use.
Two keys exposed to one CI compromise do not supply independent custody.

David's “PGP key or similar” comment is signing-design uncertainty, not key
generation authorization. TUF metadata keys and Windows code/package-signing
credentials serve different trust paths. OpenPGP alone supplies no Windows MSIX
publisher trust; the selected UX introduces no manual detached-signature step.
[Signing guide §10](windows-time-signing-guide.md#10-updater-signing-and-key-operations)
owns the operational distinction and required renewal/compromise cases. [U4]

The delivery direction uses David's `david-osipov.vision` domain. Its proposed
update endpoint, Cloudflare R2 `/metadata/` and `/targets/` layout and exact-byte
GitHub immutable-release mirror remain hosting candidates, not configured
infrastructure. DNSSEC is owner-reported, not independently audited;
DNSSEC/HTTPS strengthen transport but do not authorize releases.
Publish immutable final artifacts and dependent metadata before timestamp;
retain the root chain and define cache behavior so mutable metadata can renew.
No client API credential, telemetry identifier or remote script is needed.
Exact URLs, cache/TTL constants, roles/access and availability checks remain
deployment work. Direct, WinGet, any later App Installer and enterprise routes
retain separate authority; none is automatic fallback after TUF denial.

### 12.3 Bounded continuation and acceptance ownership

Use the [existing W11 updater assignment](../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
and existing P5/P6/P7 owners, not a parallel updater project. First freeze the
state/intent/target contract and independent accepted/refused observations.
The [HTML updater checkpoint](../tasks/slint-gui-handoff.md#html-updater-prototype--25-november-2026)
records the completed offline, in-memory presentation sample and its current
browser-verification gap. Native UI integration and UP-UI-01–12 remain planned
within the existing GUI handoff. Then qualify the
trust/time/client/state track and an inert complete MSIX N → N+1 deployment with
surviving recovery. They may proceed independently within current authorization;
their successful join, publisher/trust prerequisites and applicable holds govern
live integration. Final signed/delivered/native and release-operations evidence
still precedes a production claim.

Reuse §10's paired cases with MSIX-specific consumers and add no-package-before-
consent, exactly one routine update intent, stale/changed-target reconfirmation,
denied elevation, helper death/reboot/no login, failed successor launch,
alternate-admin/multi-user registration, final stage substitution, security-floor
commit/recovery and external-manager ownership. Exercise incomplete metadata
progress and unknown native outcomes without erasing legitimate prior state.
The healthy neighbor must reach the same actual consumer; reject-all behavior,
cross-builds, source review or an observer performing recovery supplies no pass.

AC-23–26 in the feature plan own the user journey, independent admission,
lifecycle outcomes and truthful accessible status. THR-15/16/17/20/23/25/26 and
CHECK-9/12/13/15/18/20/21/23/24/25/26/27 retain their owners. Reassess the affected ASVS HTTP-client/URL, cryptography, persistence and
authorization rows before implementing them; this adds no HTTP server or ASVS
conformity claim. Exact resource/notes/network budgets remain to freeze. The
current plan closes no native, package, security-coverage/mutation or release gate.

#### Concrete closure deliverables — 26 November 2026

The [architectural closure inventory](windows-time-architecture.md#221-architectural-closure-coverage--26-november-2026)
and [W11 execution inventory](../tasks/windows11-integration.md#442-architectural-closure-execution-inventory--26-november-2026)
route the following deliverables through the existing decision and phase
owners. They refine the open work above; they are not six new product gates or
completed decision records. Keep decision, implementation, qualification and
accepted deferral status separate. Each task entry identifies its exact candidate,
prerequisites, next bounded action, independent expected observations and evidence
location. A written card or supplied-time fixture cannot close production UTC,
Windows enforcement or release operations.

##### Independent updater UTC evidence

The maintenance/time/security owners must produce a decision record naming the
actual evidence producer and privileged consumer; authenticated provenance and
bootstrap dependencies; independence from a compromised Engine; source/fault
assumptions; interval construction, uncertainty and maximum admissible age;
elapsed-age basis, boot/suspend continuity and policy/evidence generations. Map
owner-captured fixed TUF workflow start and the separate finite effect-admission
lease to their enforcement points. Show the maintenance path when the installed
Engine cannot supply acceptable time, including any prerequisite for trusted
recovery-code activation. An unsupported or circular dependency remains explicit.
This selects no time source. NTS bootstrap date/era/floor evidence, updater UTC
evidence and [actual Windows PKI](windows-time-signing-guide.md#51-wrong-clock-and-offline-activation-matrix)
remain three distinct qualifications.

**Exit:** an admitted current interval reaches the actual verification/admission
consumer. A fabricated Engine flag or interval, NTS authentication alone and a
historical lower bound after unknown offline time cannot manufacture freshness.
Exercise future-clock poisoning followed by legitimate backward repair: a fresh
qualified interval remains usable without a trust reset. Check expiry at and on
either side of the conservative `E > U` boundary, plus suspend, reboot,
overlong work and changed evidence/policy/operation generations. Observe fresh
workflow recovery beside stale refusal. Qualify the actual Windows verifier,
calling/delegated process, time/retrieval policy and completion custody separately;
supplied TUF time does not establish wrong-clock helper or package availability.

##### Exact client and publisher admission

W11-W10/security/dependency owners must freeze the maintained client and publisher
revisions, relevant published-artifact correspondence, algorithms/key encodings,
metadata/signature representation and target-policy schema. Record the actual
trusted-root reconstruction, explicit-time/fixed-start API, protocol-progress
persistence, stream-completion and error seams. Inventory the complete selected
features, licence, build, crypto, TLS and runtime graph for each using process.
Publisher/client interoperability, HTTP transport and Windows signatures need
separate evidence; optional transport removal alone does not admit the graph.
Qualify the on-demand updater runtimes within OD-05 §7.13 before dependent
product graph admission. Retain the unresolved publisher, exact linked-crypto
and licence decisions.

**Exit:** the chosen integration accepts a valid eligible target and sequential
root rotation, including the protocol's permitted expired intermediates and
specified history resets. It rejects insufficient distinct signers, skipped or
forged roots, expired final metadata, inconsistent roles, wrong application
policy, malformed/over-budget input and incomplete target streams. Execute the
future-clock/backward-repair discriminator and restart after accepted metadata
followed by later failure. Bind results to the exact graph and retained bytes;
source inspection, client-only fixtures and a generic signature pass have narrower
scope than this integrated exit.

##### Protected state and commit order

The narrow privileged maintenance owner supplies the updater rows of the
[mandatory-state lifetime contract](windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery)
and [release compatibility matrix](release-policy.md#61-freeze-the-compatibility-matrix-before-new-writes).
Freeze record schemas/versions, readers/writers/migrators, protected locations,
cross-process lock, publication/flush/acknowledgement phases and restart recovery.
Keep authenticated metadata progression, installed identity, security-floor
advancement and existing clock authority as separate transitions. The record
must name the eligible usable recovery version before a floor change, and define
initial enrollment versus damaged established state, Repair/Reset/ordinary
reinstall, authorized decommission and later reenrollment. ST-W03 supplies
filesystem/object-custody evidence; it does not own the updater's state policy.

**Exit:** compatible update and recovery preserve useful current state. Reached
partial-write, disk-full, lock/race, lost-acknowledgement, mixed-reader and
bad-writer-schema cases cannot reset trust or refund authority. Deployment failure
after root rotation preserves required progress; a floor change cannot strand
the only recovery version. Old readers, writers, data and recovery code have
separate retirement evidence. Merely retaining files or rejecting unknown state
does not demonstrate that an outstanding machine obligation can be recovered.

##### Windows route and surviving recovery profile

W11-W10/W11-W05 own the supported profile: exact Windows family/build and
CPU/protection requirements; direct, WinGet and admitted enterprise route;
exclusive update owner and management policy; actual API/caller/token/package
context; standard-user/alternate-admin and multi-user registration/provisioning;
protected-stage-to-OS byte custody; and recovery code/data/authority/invocation
lifetimes. Link the existing [WinGet authority rules](plans/winget-distribution.md#53-relationship-to-the-adopted-in-app-updater--25-november-2026)
and [surviving-recovery investigation](plans/windows-msix-store.md#76-independent-removal-with-outstanding-recovery--5-november-2026).
The profile chooses no production invoker through this assessment and does not
infer external management from an acquisition-origin guess.
[OD-05 §7.11](nevrotick-owner-decisions.md#711-w32time-handover-and-windows-sandbox-proof--29-november-2026)
selects the bounded MSIX-first feasibility direction and
[Windows Sandbox proof](../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026).
The existing lifecycle helper owns W32Time service operations; retaining the
clock Broker alone does not supply that authority or unattended helper invocation.
Initial takeover requires verified W32Time stopped and disabled before normal
product-service startup. Updates transfer current ownership without reenabling
W32Time between generations. Sandbox receipts must join actual provisioner rights
and surviving invocation; they do not by themselves qualify all target platforms.

**Exit:** a healthy complete update reaches the intended user/machine scope and
retains one current controller. External replacement between check, consent,
admission and reconciliation invalidates stale work. Test old-helper/UI death,
failed successor, no-login reboot, Reset, last-user removal, queued SCM restart,
lost acknowledgement and version handoff with the obligation still pending.
The observer supplies no recovery activation. Trusted retained bytes alone do
not establish invocation; old cleanup cannot reset a successor, and final
retirement must account for all owned privileged residue. These Windows results
must join the independently qualified trust/time/client/state exit before live
Apply; neither track can waive the other.

##### Finite updater allocations and retained history

The worker/maintenance, W11-W08 diagnostics, storage and release owners must
freeze one allocation table: unit, maximum live/retained amount, aggregate scope,
enforcement owner, release/completion event and exhaustion result. Cover wire and
decoded metadata, nesting/fields, roots/delegations/signatures, requests/redirects/
retries, cryptographic/native work, concurrent users and operations, stage/cache
disk use, cleanup backlog, notes/rendering/speech, diagnostics and admission
leases. Charge cancelled work until actual native completion; use the existing
installation-wide budget rather than independent unbounded per-user allowances.

Reconcile supported offline duration, publisher root availability, client catch-up
work and retained-state growth with the actual protocol/client. Any compaction
preserves protocol-required published/retained metadata, every authenticated
transition needed by supported clients and outstanding recovery/history evidence.
A declared support window does not waive protocol-required root availability.
Arbitrary "keep latest N" deletion, skipped roots or a universal no-reset counter
cannot replace protocol rules. If an allocation cannot contain required history,
return the capacity/retention decision to its owner before exhaustion. Exact
limits and retention periods remain unselected.

**Exit:** a useful operation at each declared boundary succeeds; just-over-limit
input, many individually valid requests, simultaneous users, retry storms,
long-offline catch-up, disk exhaustion and cancellation with work still running
remain bounded. Observe retained resources after both success and failure, and
preserve current trust/recovery evidence when cleanup or compaction is interrupted.

##### Publisher readiness and corrective delivery

Release/security/W11-W10 must complete the public-safe
[publisher readiness record](windows-time-signing-guide.md#104-publisher-readiness-record--26-november-2026),
referencing protected private custody evidence without publishing it. Its exact
client/publisher/key profile, renewal and absence coverage, backups, offline/root
retention, delivery/cache behavior and Windows signer transition feed the
[operational rehearsal exit](release-policy.md#publisher-rehearsal-evidence--26-november-2026).
This does not create keys, configure accounts, delegate David's approval, select
expiry periods or make optional enhanced provenance mandatory.

**Exit:** an unchanged binary release remains usefully obtainable through normal
metadata renewal and the declared absence/offline window. Reached key-loss,
compromised-role history, failed renewal/publication, stale/missing mirror objects
and Windows signer-transition cases have bounded observed outcomes beside valid
neighbors. Distinguish recoverable custody loss from loss of sufficient root
authority. Demonstrate compatible corrective delivery to the supported affected
population without expiry bypass, arbitrary-root bootstrap, automatic external
installer fallback, security-floor reduction or clock-authority refund. Written
procedures, inert rehearsals and separately authorized real operations retain
their own evidence scopes in W11; all these exits are open here.

### 12.4 Primary evidence for this amendment

- **U1:** Pinned `rust-tuf` [database construction](https://github.com/theupdateframework/rust-tuf/blob/37b51666633b100a51eb1e6eaf700314e17ccfb4/tuf/src/database.rs), [client construction/update](https://github.com/theupdateframework/rust-tuf/blob/37b51666633b100a51eb1e6eaf700314e17ccfb4/tuf/src/client.rs) and [manifest](https://github.com/theupdateframework/rust-tuf/blob/37b51666633b100a51eb1e6eaf700314e17ccfb4/tuf/Cargo.toml). Coordinator source inspection establishes the explicit-time seam, not published archive parity or qualification.
- **U2:** Microsoft [AddPackageAsync](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager.addpackageasync) and [DeploymentOptions](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.deploymentoptions), checked 25 November 2026. The exact chosen overload/options and surviving invocation remain open.
- **U3:** Microsoft [app capability declarations](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/app-capability-declarations), checked 25 November 2026; full-trust and AppContainer caller requirements differ.
- **U4:** Microsoft [MSIX signing overview](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview), checked 25 November 2026, and this repository's existing [signing trust matrix](windows-time-signing-guide.md#61-direct-msix-trust-and-publication-boundaries). Package signatures and target-device trust remain separate from TUF.

### 12.5 Tough source patch — 29 November 2026

[OD-05 §7.12](nevrotick-owner-decisions.md#712-tough-verification-time-patch--29-november-2026)
accepts patching Tough for independently supplied verification time. The
[pinned patch bundle](../tools/tough-clock-patch/README.md) pins version 0.24.0 to
upstream commit `98d8eb8b2ce63515d9b4981c938ef6453c5b5771` and preserves upstream
licences, exact source identities, patch bytes and regression source. It adds no
workspace member, Cargo dependency or privileged service.

The additive `RepositoryLoader::verification_time(jiff::Timestamp)` captures one
caller-owned point and retains it for target reads. Explicit mode does not touch
`latest_known_time.json`; default mode retains the system-clock/high-water path.
The separate expiry-boundary correction changes metadata admission from `<=` to
strict `<` in both modes. Safe expiration enforcement, signatures, version rules,
root rotation and protocol-ordered state progression remain required. Consume
the entire target stream before accepting its hash, and retain the application's
exact final-length and protected-byte-custody checks.

The caller must establish the current UTC interval and provide its upper bound
`U`; the API does not prove that evidence. A fresh interval may narrow to a lower
`U`, so the supplied point is not a persisted clock floor. Keep the fixed TUF
workflow point separate from the finite effect-admission lease, and discard the
workflow when its evidence or continuity is invalidated. A supplied point
changes neither the OS clock nor Windows PKI time.

**Evidence status, 30 November 2026:** the patch applied to the pinned Tough
0.24.0 checkout in an isolated, frozen offline Rust 1.100.0 environment.
Formatting passed. The selected strict-expiry library case passed 1/1 and the
new verification-time integration suite passed 9/9. The
[patch checkpoint](../tools/tough-clock-patch/README.md#application-and-qualification)
retains exact source and raw-log hashes. Strict Clippy stopped on four
diagnostics in unchanged upstream statements. A broader upstream test run
stopped during compilation without test results.

**22 December 2026:** [C286](../tasks/development-backlog.md#c286-qualify-the-selected-tough-verification-time-regressions--22-december-2026)
completed 28 selected active upstream cases on the original patch. All ten
refined integration tests then passed, including preservation of authenticated
metadata versions when a later workflow uses a lower upper bound.
[C288](../tasks/development-backlog.md#c288-complete-the-default-tough-client-regression-and-lint-scope--22-december-2026)
passed 89 of the 90 discovered default-feature upstream test identities, with
one documented upstream ignore, plus strict selected and all-target Clippy.
The isolated normal/build candidate graphs contain 105 GNU and 107 MSVC
packages. Tokio and AWS-LC/Rustls remain present even with HTTP disabled. David
approved the bounded updater runtime qualification in OD-05 §7.13. The later
GPL-2.0-only decision holds that graph before linkage.

**26 December 2026.** [C348](../tasks/development-backlog.md#c348-reverify-an-offline-update-handoff--26-december-2026)
exercises the isolated verification-only alternative through an offline
preview and a fresh local read. The independent reader refuses expired or
altered staged metadata and target replacement.
[C349](../tasks/development-backlog.md#c349-refuse-damaged-updater-history-on-restart--26-december-2026)
adds restart checks for damaged timestamp and snapshot records.
The development configuration
still refuses product linkage. Publisher interoperability, exact linked
licences, independent maintenance time, protected state and native qualification
remain required.

## Sources and reproducibility

- **P1:** [User's proposal, issue 888](https://github.com/storytold/craft-launcher/issues/888). Supplied attachment SHA-256: `5b2bf4eabb183dcec647232e0cf1e8533ccef2281db59532d0bd6dd35a0e0694`. The attachment and live issue body were read in full.
- **P2:** [Author's impact assessment and prioritization](https://github.com/storytold/craft-launcher/issues/888#issuecomment-6401872434). Both live comments were read. Linked launcher implementation and incident accounts were not independently re-audited in this assessment.
- **A:** `windows-time-architecture.md`, revision 1.4; SHA-256 `a9bd1432ecb2d04e55b77e1a270eb1a135027d9f4a7988d58d9299367a6ca075`. Pinned website guidance commit: `6530d3a8d44cbe4f829b1e09edd3a1c90cffc087`.
- **S1:** [TUF specification](https://theupdateframework.github.io/specification/latest/), observed version 1.0.37, 8 October 2026, especially §§5.1–5.6 and 7.1. A live version, not an immutable source pin.
- **S2:** [TUF security model](https://theupdateframework.io/docs/security/).
- **S4:** [RepositoryLoader 0.24.0](https://docs.rs/tough/0.24.0/tough/struct.RepositoryLoader.html).
- **S5:** [Pinned tough lib.rs](https://github.com/awslabs/tough/blob/98d8eb8b2ce63515d9b4981c938ef6453c5b5771/tough/src/lib.rs), particularly loader, root reload and persistence paths.
- **S6:** [Pinned tough datastore.rs](https://github.com/awslabs/tough/blob/98d8eb8b2ce63515d9b4981c938ef6453c5b5771/tough/src/datastore.rs), clock and file writes.
- **S7:** [ExpirationEnforcement 0.24.0](https://docs.rs/tough/0.24.0/tough/enum.ExpirationEnforcement.html).
- **S8:** [RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html), especially §§8.5–8.7.
- **S9:** [Microsoft WINTRUST_FILE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/ns-wintrust-wintrust_file_info).
- **S10:** [Microsoft MsiInstallProductW](https://learn.microsoft.com/en-us/windows/win32/api/msi/nf-msi-msiinstallproductw).
- **S11:** [Pinned tough Cargo.toml](https://github.com/awslabs/tough/blob/98d8eb8b2ce63515d9b4981c938ef6453c5b5771/tough/Cargo.toml). Reviewer observed registry 0.24.0, publication 10 July 2026, checksum `35b378d98765c2ae9cdc3e9963ea7e670da8cdd9ee39611b8d722083c7f1ac11`, and package VCS association to this commit. Full archive/source parity was not established.
- **S12:** [Pinned metadata crypto](https://github.com/awslabs/tough/blob/98d8eb8b2ce63515d9b4981c938ef6453c5b5771/tough/src/schema/key.rs).
- **S13:** [Pinned HTTP/TLS provider hook](https://github.com/awslabs/tough/blob/98d8eb8b2ce63515d9b4981c938ef6453c5b5771/tough/src/http.rs).
- **S14:** [Repository 0.24.0 target-stream contract](https://docs.rs/tough/0.24.0/tough/struct.Repository.html#method.read_target).
- **S15:** [TUF-on-CI online signing at release commit](https://github.com/theupdateframework/tuf-on-ci/blob/662382a8295b89a9d538390ce8b9bb85b207a93d/docs/ONLINE-SIGNING-SETUP.md).
- **Alternative-client evidence:** [rust-tuf registry](https://github.com/rust-lang/crates.io-index/blob/master/3/t/tuf), [beta14-era source](https://github.com/theupdateframework/rust-tuf/blob/37b51666633b100a51eb1e6eaf700314e17ccfb4/tuf/src/client.rs), [libdd-tuf registry](https://github.com/rust-lang/crates.io-index/blob/master/li/bd/libdd-tuf). Evidence and parity limits are stated in §6.

Independent first-pass records were retained under `architecture-research/tuf-assessment/{protocol,dependencies,windows}/`. Those records are research evidence, not additional accepted product specifications. At the original 28 October checkpoint, all maintained revision 1.4 documents remained unchanged; §12 records the later authorized adoption.
