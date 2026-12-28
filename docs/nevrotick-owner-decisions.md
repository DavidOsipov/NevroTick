# NevroTick — owner decisions and remaining policy choices

**2 December 2026 owner amendment — operative V1 scope.** OD-23, OD-04 §§6.7.5/6.8.1 and OD-02 recovery clarification supersede the former spare-group gate, numerical Q target and blanket RAM-only V1 target. Ordinary NTS requires `W >= 2` and `A >= max(q, floor(W/2)+1)` over the complete fresh admitted pre-disagreement working operator population. Apply additionally requires `q <= W` and `W >= 2` against the current proposed set. Default q=3 permits unanimous 3/3, not 2/3; q=1/W=1 remains refused. Preserve saved q, unique-component/common-witness, freshness/current trust, separate physical UTC enclosure and broker authority. No automatic downgrade or removal of dissenters. Five qualified ordinary groups are the planning target for the worked q=3, F=1 faulty and O=1 additionally unavailable honest group scenario. Count-only bound `n >= max(max(q,2)+F+O, 2*F+O+1)` gives five, including faulty silence. Provider admission and physical fault model remain open. Freeze finite authorized defaults/reserves, fair progressive acquisition, promotion/retirement independent of agreement, useful acquisition at lost quorum, actual-work bounds and preserved obligations. The bounded campaign is required at existing owners; additional history/ranking/archive/attestation deferred.

Earlier dated receipts retain their exact historical scope. This records design, not runtime/native qualification or a hold release.

**Document:** NV-DEC-001, revision 1.46<br>
**Decision dates:** 29 October 2026; OD-07 added 30 October; OD-08 added 2 November; OD-05 delivery direction amended, OD-01 future replacement and OD-02 Roughtime/coordination directions added and bootstrap priority refined 3 November; OD-09 leap research/design integration added 4 November; OD-10 mandatory mathematical proofs, OD-11 SOCKS5 scope/deferral, OD-12 GeoIP experiment placement, OD-13 default Slint UI and OD-14 compact Windows platform scope added 5 November; OD-10 first-release deferral and proof-purpose/completion amendment, OD-13 complete GUI migration/licence clarification and OD-15 localization integration added 6 November 2026, Asia/Tbilisi<br>
**Owner:** David Osipov  
**Security clarification:** every JSON/CBOR input remains potentially malicious, including contributor/translator catalogs and packaged/generated/English data.
**6 November CPU/hardening correction:** OD-07's v3 minimum is mandatory and now configured; OD-05 requires every applicable final-product protection at its strongest supported compatible setting. Missing implementation or qualification is open work, not an optional policy.
**Research baseline:** [NevroTick at db53dda222739b9b076b1b47a81ace7761b1596b](https://github.com/DavidOsipov/NevroTick/tree/db53dda222739b9b076b1b47a81ace7761b1596b)  
**Repository integration base:** [77ad8c416db32d5edfdc9e6a538d76637eaf44f0](https://github.com/DavidOsipov/NevroTick/tree/77ad8c416db32d5edfdc9e6a538d76637eaf44f0); later tooling, SBOM and dependency-refresh changes are preserved.  
**Status:** Records owner instructions, engineering recommendations and unresolved research separately. This is documentation, not implementation or release qualification.

**Emergency reporting — 3 December 2026:** the [OD-13 amendment](#emergency-reporting-amendment--3-december-2026)
requires emergency information in logs and user-visible GUI and/or native Windows
notifications. The [implementation plan](plans/emergency-handling.md) makes the
remaining reporting and recovery work actionable under existing owners; it does
not establish runtime/native completion or release an execution hold.

**Correlated-source scope — 1 December 2026:**
[OD-23 §27.1](#271-correlated-source-scope-for-v1-and-deferred-clock-assurance--1-december-2026)
accepts bounded V1 default/reserve composition work and preserves the larger
ordinary observer/anchor/inhibition proposals for the Khronos/Ananke checkpoint.
The detailed [deferred-clock plan](plans/post-v1-deferred-clock.md) is future
design work; no new ordinary watchdog, source-count default or production
qualification follows from this documentary decision.

**Ordinary NTS lifetime and local trust — 1 December 2026:**
[OD-04 §6.8](#68-ordinary-nts-authentication-and-trust-lifetime--1-december-2026)
accepts a 48-hour hard association/full-authentication/key lifetime, proactive
full renewal by 24 hours, a 60-second local trust grant and 30-second reassessment.
The initial S2.2 implementation is memory only; V1 S2.3 protected selective restoration is selected (§6.8.1). Production issuance, enforcement
and Windows qualification remain open; the trust grant is not a remote
revocation-publication or delivery guarantee.

**Statistics protection — 29 November 2026:**
[OD-04 §6.7.3](#673-statistics-protection--29-november-2026)
accepts service-specific ownership/access control, strict SQLite and typed-data
admission, advisory-only consumption and bounded failure/recovery for Q. Evaluate
SQLCipher or another established authenticated-storage mechanism separately;
no crypto dependency, key fallback or native qualification is adopted.

**Tough patch direction — 29 November 2026:**
[OD-05 §7.12](#712-tough-verification-time-patch--29-november-2026)
accepts a pinned source patch for caller-supplied TUF verification time.
The patch and regression source remain outside the product dependency graph;
Rust execution, independent UTC issuance and integrated updater qualification
remain open.

**Brokered coarse recovery — 29 November 2026:**
[OD-02 §4.7](#47-brokered-roughtime-coarse-recovery--29-november-2026)
selects qualified Roughtime evidence → existing broker coarse Windows correction
→ ordinary strict NTS → normal refinement for an admitted materially wrong-clock
recovery. A justified coarse correction remains useful if NTS is unavailable;
precision stays pending. This supersedes the universal isolated-verifier-first
requirement, preserves ordinary NTS precedence, and adopts no numeric envelope,
weaker certificate policy or production qualification.

**Exceptional recovery and cadence — 29 November 2026:**
[OD-02 §4.6](#46-exceptional-recovery-and-shared-synchronization-period--29-november-2026)
accepts bounded automatic re-verification, interval-based evidence and a narrow
exceptional-correction conflict gate. Recovery rounds use the GUI-configured
effective synchronization period, not a separate five-minute default. Item 3's
numerical correction/holdover limits and production/native enforcement remain open.

**Production quorum decision — 29 November 2026:**
[OD-23](#27-od-23--production-quorum-and-evidence-policy), amended in the same
discussion, accepts default NTS quorum `q=3`, configurable in Advanced mode,
and `W >= 2`, `q <= W` working independent NTS groups. Default three can qualify with unanimous three working groups. Source loss preserves saved `q` and can suspend
fresh agreement. The profile records the recommended five-group target and open
freshness, uncertainty, provider and consumer qualification; documentation and
the offline GUI prototype do not complete item 2.

**Sanitizer qualification direction — 28 November 2026:** [OD-22](#26-od-22--sanitizer-qualification-cadence)
places routine sanitizer qualification at coherent module completion and requires
the complete applicable matrix before V1 release. Focused development checks and
necessary early diagnostic/prerequisite checks continue; execution evidence and
existing holds retain their separate status. Its same-day applicability
refinement routes additional mechanisms by supported target and declared
contract; existing Windows CFG/CET qualification remains required.

**V1 scope clarification — 27 November 2026:** [OD-02's current scope](#v1-protocol-and-hardware-scope--27-november-2026)
includes NTP/NTS and Roughtime bootstrap; local PPS/GNSS/refclock inputs remain
outside V1. RGT-C01 moves into V1 qualification. The blocked laboratory-reference
trial does not require recurring equipment questions or halt independent source
work. Other post-V1 work and unmet accuracy/security/native gates retain their scope.

**Current delivery decision — 21 November 2026:** [OD-05 §7.9](#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
selects one complete MSIX for direct distribution and rejects Microsoft Store
publication because David rejects its broad publisher indemnity requirements.
Signing and certificate-trust decisions are deferred; continue permitted product
development and package preparation. Earlier Store-attempt, rejection-first,
Partner Center and Store-delivered qualification directions are superseded.

**Updater decision — 25 November 2026:** [OD-05 §7.10](#710-tuf-authenticated-direct-msix-updater--25-november-2026)
adopts the TUF-authenticated complete-MSIX updater design. About checks metadata
and asks **Update now?** for an eligible release; Yes continues through download,
independent verification and installation without separate routine Download or
Install confirmations. Dependency, time, storage, Windows recovery and signing
qualification remain open; this is an accepted plan, not an implemented updater.

**Current post-V1 scheduling:** [OD-16 §20.4, 29 November](#204-nts-pool-srv-first--29-november-2026) places NTS pool discovery through DNS SRV first immediately after actual V1 release. Mathematical estimation experiments are second, TRUST-0 certificate distrust/revocation is third, then MT-0, CLK-0, PQC-0, Khronos/Ananke, GeoIP and Android under [OD-24 §28.1](#281-pqc-placement-before-khronos--5-december-2026). Earlier ordering decisions retain their scope and relative dependencies except for this new first stage. Existing V1 correctness, service isolation, Roughtime bootstrap and certificate qualification remain required; these post-V1 stages add no new V1 gate.

**PQC planning decision — 5 December 2026:** [OD-24](#28-od-24--post-v1-post-quantum-cryptography)
adds a separately tracked post-V1 cryptographic migration plan. David's low-impact
assessment concerns passive recording and later decryption of time traffic;
active authentication, retained-key/privacy and signing risks remain separately
assessed. [OD-24 §28.1](#281-pqc-placement-before-khronos--5-december-2026) places PQC-0 after CLK-C01 and before KHR-0, with no new V1 prerequisite.

**Later 13 November qualification direction:** [OD-18](#22-od-18--literature-derived-qualification-before-v1) places small literature-derived tests/cases before V1 and records longer implementations in the roadmap and detailed documentation. Existing phase owners and the post-V1 order remain authoritative.

**13 November dependency decision:** [OD-19](#23-od-19--14-day-registry-dependency-cooldown)
sets a 14-day minimum publication age for routine new registry-version selection,
including transitives. The existing build/dependency owners retain implementation
and fixture evidence; urgent exceptions use OD-04 individually.

**Later 7 November distribution decision:** [OD-17](#21-od-17--winget-capability-before-v1) requires WinGet capability before V1, now following OD-05 §7.9's directly distributed complete MSIX; the current post-V1 order is governed by amended OD-16.

**8 November signing decision:** [OD-05 §7.7](#77-sign-every-supported-shipped-artifact--8-november-2026)
requires signatures on the installer/package and every shipped file with a
supported format-appropriate signing mechanism, including nonbinary files.
This supersedes the unsigned-MSI/OpenPGP permission and catalog-only exemptions
for individually signable payloads; implementation and qualification remain open.

**Later 8 November signing-resource clarification:** [OD-05 §7.8](#78-signpath-and-interim-self-signed-msi--8-november-2026)
permits an interim self-signed MSI profile while David lacks a personal publicly
trusted code-signing certificate. All-file signing remains required; public
Windows trust and signature correctness are separate results.

**4 November release-operations addition:** section 7.4 records authorized
research/documentation and a proposed support baseline, not a new accepted
maintenance commitment or release approval.

**Later 4 November provenance decision:** section 7.5 records David's accepted
instruction to retain enhanced source-to-Store evidence as optional work, with
no new release blocker. This decision is separate from the proposed support
terms in section 7.4.

## 1. Authority and purpose

This record captures David's replies about reuse, correction policy, default servers, case-by-case decisions, release signing and future research. It also incorporates his supplied [NTS server directory](https://github.com/jauderho/nts-servers) as a discovery input.

Read this alongside the [architecture](windows-time-architecture.md), [feature plan](windows-time-features.md), [signing guide](windows-time-signing-guide.md) and [research handoff](nevrotick-research-handoff.md). The accepted changes are integrated into those canonical documents. Use this record to distinguish owner decisions from pending recommendations when reading or changing them. Existing requirements remain in force except where an accepted change below explicitly amends them. Recommendations do not become owner decisions merely because an agent wrote them down.

OD-13 owns the complete Slint replacement; OD-15 owns hostile-catalog localization. The current UI-M0 restriction remains intact: fixture-only, unelevated UI, with D1/D2/D3 deferred at their existing gates. These decisions enable source migration, not live service/clock authority or native qualification, and do not block unrelated permitted product work.

## 2. Decision summary

| ID | Owner instruction | Recorded status | What still needs evidence or a decision |
| --- | --- | --- | --- |
| OD-01 | Take selected upstream code, stress-test it, and alter it when bugs or justified optimizations are found; independently replace Chrony-derived implementations after Roughtime | **Accepted current reuse and future replacement direction** | Exact source/dependency licence inventory and notices; permitted Rust/native graph; justified behavioral deviations; future replacement qualification, rights review and public licence selection |
| OD-02 | Support authenticated large-error recovery; qualified Roughtime authorizes a brokered coarse correction before ordinary strict NTS refinement; bounded exceptional re-verification uses the GUI-configured synchronization period | **V1 scope clarified 27 November; recovery/cadence and direct coarse-recovery sequence accepted 29 November 2026, §§4.6–4.7** | Supported true-date/era and coarse-error envelope, source/fault profile, ordinary Windows PKI, qualified anomaly/conflict/clearance rules, step/slew and cumulative limits, holdover/epoch continuity and real Windows enforcement; RGT-C01 before V1. No local PPS/GNSS/refclock input or separate five-minute recovery default |
| OD-03 | Prefer `pool.ntp.org` as the default source; use the supplied NTS directory to find secure servers | **Accepted provider preference; default-profile interaction unresolved** | Pool vendor-zone allocation; which role the Pool fills alongside NTS; qualified NTS operators and compatible time scales |
| OD-04 | Bring concrete policy choices to David when agents encounter them and record the outcomes | **Accepted decision process; item 6 bounded state/first proof and item 8 SQLite advisory statistics accepted 29 November 2026, §§6.6–6.7; ordinary NTS lifetime/local trust accepted 1 December, §6.8** | Individual exceptions, concrete mandatory/Q schemas, SQLite dependency/settings, remaining numerical caps, physical mechanisms and implementation/native qualification stay open; NTS issuer/enforcement and later S2.3 reuse remain separate work |
| OD-05 | Prepare one complete hardened MSIX for direct distribution; no Microsoft Store publication. Add the TUF-authenticated About updater with one target-bound Update now decision; preserve approved upstream signatures, required signing scope and David's release authority | **Direct distribution accepted 21 November; updater accepted 25 November; lifecycle ordering/Sandbox proof and Tough patch directions accepted 29 November 2026; qualification open** | §7.10 assigns the updater plan and phase joins; §7.12 selects the bounded Tough source patch. Client/crypto/runtime admission, key custody, trustworthy update time, durable trust, supported provisioning/recovery and final native/signature evidence remain open; no unsigned-release or trust-bypass approval |
| OD-06 | Leave remaining research questions documented for another AI to investigate | **Deferred research** | The companion brief names questions, owners, evidence and stop conditions; deferral grants no implementation waiver |
| OD-07 | Require x86-64-v3 as the Windows product minimum and configure it now; retain runtime-selected higher-feature optimizations | **Accepted 30 October; implementation correction explicitly required 6 November 2026** | The target config and exact admission controls select v3. Qualify CPU/OS/VM startup admission, final artifacts, exact-feature dispatch, numerical equivalence and measured benefit; historical generic receipts do not qualify this configuration |
| OD-08 | Build the future Windows DNS feature for the whole computer and its applications; include DNSSEC with hardware acceleration and multiple CPU cores; document the adaptive-cache proposal | **Accepted product and optimization direction, 2 November 2026; detailed cache design remains an evaluated proposal** | Windows integration and observed application coverage, DoQ/bootstrap/pin policy, DNSSEC/crypto admission, CPU dispatch and worker bounds, statistics privacy, cache parameters and measured benefit |
| OD-09 | Use several research agents, including GitHub MCP and Windows Learn MCP, to select a concrete leap policy that handles silent servers and integrate it into repository documents | **Authorized research and documentation, 4 November 2026; engineering design selected in §13** | Implementation, native mapping/event behavior, finite guard/recovery limits and exact event-time evidence remain S1.4/OPEN-7/S0.4/P4; no new clock-authority or execution waiver |
| OD-10 | Defer formal proof work until after the first released software version (V1); require useful product guarantees when it resumes | **Amended by explicit owner instruction, 6 November 2026** | [First-release deferral](#141-first-release-deferral--6-november-2026) supersedes proof-first sequencing and first-release proof prerequisites; [proof purpose and completion](#142-proof-purpose-and-completion--6-november-2026) governs scope, stopping and honest accounting; preserve historical scoped evidence, post-V1 obligations and every nonformal gate |
| OD-11 | Design a concrete SOCKS5-only proxy profile and its checks; defer it to the roadmap if implementation/support cost is excessive | **Authorized conditional deferral, 5 November 2026; engineering assessment selects deferral** | First Windows delivery remains Direct; SOCKS-0 retains a limited future loopback/no-auth/local-DNS profile and SOCKS-C01. Protocol, dependency, Windows, resolver/verifier, timing and support qualification remain unexecuted |
| OD-12 | Put the geography-assisted time-source selection experiment in the roadmap after Khronos | **Accepted future experiment placement, 5 November 2026** | GEO-0/GEO-C01 compare optional geographic ordering with ordinary acquisition/history reuse. Evaluation/disposition precedes Android; adoption, data/provider choice and any production implementation remain separate decisions supported by evidence |
| OD-13 | Use Slint as the default UI toolkit and complete Win32 replacement; license original GUI code GPL-3.0-only while preserving GPL-2.0-only Core/engine | **Accepted toolkit direction, 5 November; GUI composition clarified 6 November 2026** | Qualify the exact Slint/backend/feature/licence graph, generated-code safety boundary and migrated Windows UI; preserve UI-M0 limits, D1–D3 re-entry, resource and complete-package gates. See the [24 November calendar dependency decision](#slint-calendar-dependency--24-november-2026). |
| OD-14 | Limit initial intended OS scope to Windows 11 26H2 and a corresponding Windows Server; delegate the other parameters | **Accepted scope direction, 5 November 2026; researched counterpart and engineering fixtures recorded in §18** | Windows Server 2025 Desktop Experience is the selected current counterpart; exact OS/CPU/protection profiles, suitable available environments, complete MSIX delivery and native results remain open. This is not first-stable support approval |
| OD-15 | Make the UI easy to translate through separate string catalogs; prefer binary delivery such as CBOR | **Accepted localization requirement and binary-format preference, 5 November 2026** | Readable authoring → validated CBOR resource design; typed Rust/Slint/tray/notification bridge, codec/formatter and package profile, actual catalog/runtime/native evidence. English remains the adopted locale; independently imported user language packs remain a separate scope choice |
| OD-16 | Adapt NTS pool SRV discovery immediately after V1, then mathematical experiments, certificate distrust and multithreading before later follow-ups | **7 November direction amended 13/14/27 November; NTS-SRV-0 placed first by David on 29 November 2026 in §20.4** | NTS-SRV-C01 precedes MATH-C01, TRUST-C01, MT-C01, CLK-C01 and Khronos; planned discovery and experiments establish no implementation or performance gain. Existing V1 correctness and native lifecycle duties are not deferred |
| OD-17 | Add WinGet distribution capability before V1, after comprehensive verification of the supplied AI proposal, and record the plan/roadmap | **Accepted capability and scheduling requirement, 7 November 2026; channel amended 21 November** | WGT-0 within P6/P7: non-Store source/identity, metadata/release preparation and native qualification; WGT-C01 readiness remains distinct from WGT-C02 external catalog availability. Preserve directly distributed complete MSIX; no automatic MSI selection, catalog publication or update guarantee |
| OD-18 | Add small literature-derived tests/cases before V1; document longer implementation in ROADMAP.md and detailed docs | **Accepted qualification and planning direction, 13 November 2026** | Actual-consumer tests and reached V1 cases need candidate-specific results; absent future runtime cases remain prepared, not executed. LIT-0/NV-NCR-001 map longer work to existing owners without adopting TPKI, NTxMon or new estimator constants |
| OD-19 | Apply a 14-day minimum publication age to routine selection of new registry versions, including changed/new transitives | **Accepted and implemented in the bounded tooling scope, 13 November 2026; isolated fixtures qualified under R4-B-02** | Product/native qualification remains separate; future updates need exact changed-graph/source approval and any concrete individual exception. Aging does not establish package safety |
| OD-20 | Defer OneCRL and CRLite integration until after V1; add a roadmap entry and detailed plan, deciding its priority | **Accepted deferral, 14 November 2026; original delegated placement was second; now third under §20.4, still after MATH-C01 and before MT-0** | TRUST-0/TRUST-C01: authenticated updates, accepted-chain checks, coverage/freshness, association invalidation and separate root-policy scope. No implementation or native pass; existing V1 OPEN-8/R-05 requirements remain |
| OD-21 | Record a detailed restricted local clock-permissions plan and place the feature immediately before Khronos | **Accepted documentation and post-V1 placement, 27 November 2026** | CLK-0/CLK-C01 and NV-CLK-001 follow MT-C01; §28.1 of OD-24 inserts PQC-0 before Khronos. User acceptance covers planning and order; mechanisms require reassessment, bounded implementation/qualification and an explicit disposition. No automatic host mutation, V1 prerequisite or unrestricted-administrator exclusion is approved |
| OD-22 | Run routine sanitizer qualification when a coherent module is ready, and complete every applicable sanitizer obligation before V1 release | **Accepted cadence and applicability guidance, 28 November 2026** | Reconcile the five established families and relevant additional mechanisms under hardening §§9.5.3–9.5.4; distinguish required profiles, unsupported native modes and conditional analysis candidates. Preserve separate detector/product evidence, justified reuse and current Windows hardening requirements. Current tool controls supply no product or release pass |
| OD-23 | Default NTS quorum three, Advanced setting, full-population majority and ordinary minimum two groups | **Accepted and amended, 2 December 2026** | W>=2, A>=max(q,floor(W/2)+1); Apply q<=W with W>=2; unanimous 3/3 may qualify. Five-group planning target, admission open. |
| OD-24 | Plan PQC migration in the documentation and roadmap; treat passive recording/later decryption of time traffic as low impact for NevroTick | **Accepted planning and post-V1 deferral, 5 December 2026** | PQC-0/PQC-C01 and NV-PQC-001 follow CLK-C01 and precede KHR-0 under §28.1; provider/algorithm/fallback choices and implementation/native qualification remain open. No V1 PQC gate or blanket acceptance of active authentication, retained-key/privacy or signing risks. |

No item here establishes a completed security assessment, provider acceptance, safe numerical bound, verified release, or native Windows result.

## 3. OD-01 — source-derived port with independent verification

David intends to reuse actual code and permit evidence-driven repairs and optimization. Treat that as a source-derived port. There is no fixed percentage of changed code that agents can use to declare it independent.

The selected Chrony baseline remains **4.9, commit `8df4f1263e206585e6c4e61352d042c2dd12916a`**. For example, the inspected selection-code header grants GNU GPL version 2 without an “or later” clause. The GNU FAQ treats translation into another programming language as modification covered by the original grant. Fixing or optimizing a Rust translation therefore does not establish permission to relabel the derived code GPL-3.0-or-later. This record confirms the reuse direction; it does not invent an additional licence grant or declare the whole future dependency graph cleared. [S1, S2]

Agents must maintain a port ledger containing upstream project/revision/file/function, selected licence, retained notice, Rust owner, independent test expectations, upstream tests reused, and intentional deviations. Preserve any reproducible upstream counterexample. A differential disagreement requires investigation: either the port, the reference, the fixture or the assumption may be wrong.

Apply the existing architecture §20.1 and development-hardening §9.7 policy: independent numerical expectations, property/fuzz tests, adversarial simulation, bounded stress, actual Windows integration checks where required, and performance measurements with protections enabled. Compare optimization against correctness and resource evidence; neither faster output nor agreement with Chrony alone is sufficient. Keep bug fixes and performance changes separately reviewable where practical.

Before shipping, resolve the root application licence and actual source/native/build/procedural-macro graph under OPEN-1/CHECK-20/26. Keep proprietary branding and application-source licensing explicit and separate. Do not remove upstream attribution, fabricate clean-room provenance or treat process boundaries as automatic licensing exemptions.

**Future direction — 3 November 2026 (direct owner instruction):** David placed
[CHR-0, independent replacement of Chrony-derived implementations](../ROADMAP.md#chr-0--independently-replace-chrony-derived-implementations),
immediately after the Roughtime stage. The goal is a qualified replacement that
does not rely on Chrony's licence. The future public distribution licence remains
undecided; David will grant Microsoft permission to use and incorporate the
resulting code into Windows, including proprietary components, within the rights
established for it. The roadmap owns the replacement scope and exit evidence.
Current source-derived development, GPL-2.0-only obligations and provenance remain
in force until the replacement and release decisions are qualified; this future
direction is not an immediate licence change or an upstream permission grant.

**Scheduling clarification — 27 November 2026:** [OD-02 below](#v1-protocol-and-hardware-scope--27-november-2026) moves RGT-C01 into V1. CHR-0 retains RGT-C01 as a prerequisite and stays post-V1; the earlier immediate-successor timing no longer applies.

**Owner escalation:** a proposed reuse/dependency change requires incompatible rights, a deliberate algorithm deviation changes security or observable behavior, or a measured performance tradeoff changes the product requirements. Routine compatible fixes within the approved contracts need no repeated policy approval.

## 4. OD-02 — distinguish authenticated recovery from ordinary correction

### 4.1 What is accepted

The product should aim to recover a badly wrong local date without an arbitrary small limit merely because the offset is large, provided the authenticated evidence and correction policy justify it. A local clock wrong by approximately 100 years is an explicit research/acceptance target.

That is different from accepting an unrestricted target date or allowing any large step during normal operation. Until the wider path is qualified, existing conservative broker limits apply. Preserve source agreement, fresh evidence, current machine-policy authorization, sole clock ownership, cumulative accounting, and acknowledgment of the actual applied effect.

#### V1 protocol and hardware scope — 27 November 2026

**Direct owner clarification and documentation-repair instruction:** David states
that V1 is purely an NTP/NTS/Roughtime client. V1 includes NTPv4, NTS and bounded
Roughtime cold-date bootstrap. Direct PPS/GPS/GNSS/refclock inputs are outside
the product scope. Neither installation, runtime operation nor ordinary source
development requires David or an end user to own or attach reference-clock hardware.

[RGT-0/RGT-C01](../ROADMAP.md#rgt-0--roughtime-bootstrap-for-a-badly-wrong-clock)
now belongs to P2 acquisition/recovery and P7 integrated V1 acceptance. This
supersedes its earlier future-only placement, including dated sequence references
below. Protocol, provider/key, interval, dependency, Windows-verifier and actual
bootstrap-to-NTS evidence remain open. David reconfirmed Roughtime followed by
NTS. The original isolated-date interpretation is superseded by §4.7's later
accepted brokered coarse correction, followed by ordinary strict NTS refinement.
Roughtime does not become an NTS vote, gain a separate privileged writer or bypass
the applicable certificate, source-agreement, date/era/scale or broker checks.
Healthy retained/strict NTS need not invoke bootstrap. Roughtime-only qualification
does not require the deferred Khronos/Ananke reserve; unavailable bootstrap must
remain honestly unavailable under the applicable recovery policy.

CHR-0 remains post-V1 with RGT-C01 as a prerequisite; moving RGT-0 does not move
Chrony replacement, Khronos/Ananke, Android or other deferred work into V1. Their
existing relative order and acceptance obligations otherwise remain.

Independent reference equipment is a qualification method for a declared physical
timing envelope. PPS/GNSS is one conditional laboratory option, with no selected
device or purchase requirement. The [W11 reference disposition](../tasks/windows11-integration.md#reference-feasibility-disposition--26-november-2026)
owns the missing evidence and changed-input re-entry condition. Stop repeated
device-inventory questions, procurement research and unchanged feasibility passes;
agent/session handoff is not a changed input. Continue the bounded source child
selected in [development §7](plans/development-plan.md#7-next-executable-task-for-a-development-agent).
Physical qualification and dependent positive mapping/Core-admission claims stay
open. This scope clarification supplies no calibration, native result, hold lift
or release approval and changes no numerical/security/coverage/mutation threshold.

**Future bootstrap direction — 3 November 2026 (direct owner clarification):**
The following dated routing records its original scope; §4.7 supersedes its
prohibition on a qualified preliminary Roughtime-derived broker correction.
David identified Roughtime servers as the intended initial time source for a
severely wrong local clock. [RGT-0](../ROADMAP.md#rgt-0--roughtime-bootstrap-for-a-badly-wrong-clock)
records the future stage: establish an authenticated approximate-time interval,
qualify its handoff to NTS certificate validation and date/era interpretation,
then complete the existing authenticated recovery and broker gate. Protocol,
provider/key and Windows-verifier qualification remain outstanding. This extends
the recovery plan; it does not make Roughtime an implemented source, permit a
direct bootstrap clock write or replace the current recovery policy before its
extension is qualified.

**Coordination request — 3 November 2026 (direct owner instruction):** record
the Roughtime research and design its cooperation with Khronos/Ananke.
[NV-TA-001](plans/time-assurance-integration.md) and its
[shared future task](../tasks/time-assurance-integration.md) own that proposal.
The design separates the initial rough interval, primary NTS, candidate watchdog
and Ananke-inspired pool admission, preserving one clock broker and explicit
dependencies between evidence. This instruction selects the documentation/design
work; it does not adopt Khronos, a provider/key list, new quorum, direct Roughtime
clock correction or watchdog inhibition policy. Those decisions remain subject
to their concrete evidence and existing owner-decision process.

**Later bootstrap-priority refinement — 3 November 2026 (direct owner instruction):**
David selected Roughtime as the preferred initial date source before NTS, with
Khronos/Ananke using an NTP population only when Roughtime is unavailable or
cannot provide a usable date for NTS. [NV-TA-001 revision 1.1](plans/time-assurance-integration.md)
records the source census and the bounded provisional-date reserve interpretation.
This future automatic-reserve role supersedes the earlier periodic-watchdog
proposal; continuous monitoring is a deferred alternative. It does not establish
that every NTS failure is a date error or that a large offset from a broken local
clock makes signed evidence wrong.

Both proposed routes complete the applicable NTS identity/trust/revocation,
fresh-observation, configured agreement, candidate-time revalidation and broker
gates. This instruction does not select a preliminary global clock step, weaker
NTS quorum, exact reserve limits or a production source list. Retain existing
cached/strict NTS when its trusted basis is adequate; the priority concerns cold
date bootstrap. Until this scoped extension is specified and qualified, the
current strict-default/explicit-helper baseline remains. OD-03 still owns Pool
vendor deployment and default-source admission. The earlier request and review
remain historical evidence for their original scope.

### 4.2 Roles of the sources

- **NTS sources:** supply authenticated observations eligible for agreement and selection under the configured policy.
- **Roughtime:** supplies the complete admitted coarse UTC interval; §4.7 permits that evidence to justify one qualified broker correction before NTS succeeds. It supplies no NTS vote or fine-precision claim.
- **Plain NTP helper:** supplies a bounded provisional date to resolve certificate-time circularity, under the current explicit-enable baseline or the separately qualified future automatic-reserve profile above. It has no vote in the NTS source population and no direct clock-setting authority.
- **Broker:** makes the current authorization/effect decision after the applicable route's guards pass. Qualified Roughtime coarse correction and later NTS refinement have separate evidence; neither a handshake nor an engine proposal alone grants authority.

Thus “several NTS servers plus one NTP server” is supported as different roles in one recovery flow. The NTP helper does not turn into an authenticated supporting source. If ordinary NTS acquisition or cached associations work, avoid unnecessary helper queries. If authenticated agreement fails, the helper cannot become a fallback clock controller.

### 4.3 What Chrony and NTPsec actually establish

| Project evidence | Relevant behavior | Consequence for NevroTick |
| --- | --- | --- |
| Chrony 4.9 manual and pinned configuration source | Normal correction slews. `makestep` enables threshold/count-controlled steps. `maxchange` separately limits accepted offsets; compiled defaults do not enable that limit | Keep step eligibility separate from maximum correction authority; do not assume a shipped Linux configuration is the library default |
| Chrony FAQ example | `makestep 1 3` is an example configuration | It is not a mandatory security threshold or a restart-safe Windows Service budget |
| NTPsec manual and pinned loop filter | Step threshold is 0.128 s; panic threshold is 1,000 s. `-g` permits an exceptional large initial adjustment; panic can be disabled explicitly | Twelve hours is much looser than the ordinary panic threshold; inspect the exact startup state machine before adapting its behavior |

These are distinct implementations/configurations, not universal NTP protocol requirements. Neither establishes a qualified “100 years with NTS, 12 hours with NTP” rule for NevroTick. [S3–S6]

### 4.4 Why the era and trust checks matter

NTP's wire seconds repeat after roughly 136 years. Usual relative interpretation has an approximately 68-year ambiguity boundary; authenticated packets do not add an era number. Recovery from a 100-year-wrong local clock is feasible only with additional date/era information and appropriate arithmetic. It is not categorically impossible. The existing Chrony build-controlled era mapping is a useful source to study. [S7, S8]

Define a **supported true-date interval** separately from the amount by which Windows can be wrong. An approved build/persisted authenticated anchor may help choose an era, but neither an old build date nor a lower bound alone proves current UTC. An ambiguous or out-of-policy candidate remains blocked.

NTS authenticates the peer and data under its trust basis; a faulty source, correlated sources, delayed packets or a manipulated certificate-time bootstrap can still produce bad evidence. Keep architecture §8's selected route, protected observations and retained bootstrap provenance. Isolated plain-helper routes retain candidate-time revalidation before any effect; §4.7's Roughtime route first qualifies its own coarse correction. Do not disable certificate verification or set the global clock from a plain hint to make TLS work. [S9]

### 4.5 Recommendations to investigate, not adopted constants

1. **Quorum recommendation superseded, 29 November 2026:** [OD-23](#27-od-23--production-quorum-and-evidence-policy) accepts a default floor of three fresh independent NTS groups, including evidence for exceptional recovery. The earlier four-source target and exceptional-only three-source candidate are historical. The recommended five-group target, provider admission and additional exceptional-recovery requirements retain their separate qualification.
2. Prefer automatic exceptional recovery during a clearly defined acquisition/recovery window. Evaluate large backward and forward changes after normal tracking separately; obtain fresh evidence before either. A Windows service starting does not prove other applications are not running.
3. For plain NTP, compare a **1,000-second outer guard and smaller limits** against realistic drift/outage cases. Retain David's “12 hours or smaller” as the question to answer, not a value to hardcode. A small per-update bound alone does not prevent accumulated manipulation.
4. Keep normal corrections gradual and bounded. Require explicit policy or a current one-use approval outside the qualified automatic envelope. Service restarts, retries, reconnects and sign changes must not replenish consumed authority.
5. For helper policy, retain strict-default disabled pending resolution of OD-03. If enabled, prefer two helpers when operationally practical; allow one only as the visibly weaker policy already requested. Two-helper failure never silently becomes one-helper mode.

OPEN-5/6/7/8 remain open for the exact parameters and enforcement evidence. See research R-02/R-03/R-05.

### 4.6 Exceptional recovery and shared synchronization period — 29 November 2026

**Direct owner acceptance:** David accepted the item-3 recovery recommendation
and instructed that retries use the time synchronization period configured in
the GUI instead of a separate default retry interval. The following is accepted
product behavior for implementation and qualification, not a runtime pass:

- Re-verify an admitted unexplained post-startup anomaly automatically within
  finite source, work and elapsed-time budgets. Check local continuity and clock
  ownership, acquire fresh NTS evidence, and use a bounded event-triggered
  Roughtime cross-check where useful. Refine complete UTC intervals; do not vote
  or write calendar fields independently. The greater-than-one-second trigger
  is a qualification candidate, not a Roughtime accuracy guarantee or step grant;
  an already authorized repair must not loop through repeated reacquisition.
- Retain Roughtime's coarse bootstrap role, NTS's precise authenticated role,
  explicitly enabled plain-helper limits, OD-23's quorum and one privileged
  clock writer. No protocol-majority vote or auxiliary replacement for missing
  NTS groups is selected. Khronos remains separately deferred.
- A fresh, independently established, useful and qualified material Roughtime/NTS
  contradiction in exceptional recovery withholds that proposed exceptional
  correction until its qualified resolution policy is satisfied. Missing, stale,
  invalid or too-broad optional evidence cannot itself veto independently healthy
  ordinary NTS. Retain signed conflicts and bootstrap ancestry; timeout or
  lower-trust agreement does not clear them. This is the explicit narrow addition
  to the earlier no-implicit-veto rule, not continuous Roughtime supervision.
- Use the same reconciled effective service policy behind **Time check interval**
  for ordinary checks and subsequent recovery rounds: Automatic uses the
  scheduler's effective period; Custom uses the admitted value. No separate
  recurring recovery setting or fixed five-minute fallback is selected.
  Per-peer backoff, KoD/exclusions, in-round protocol timing and aggregate limits
  remain binding. Drafts do not reschedule; uncertain activation requires
  reconciliation under architecture §12.2.
- Provide bounded Retry now, one-off postponement and explicit pause/resume under
  existing authority. Muting reminders is separate. Preserve evidence aging,
  holdover expiry, pending-effect cleanup and consumed correction authority.
  Show observed failure, useful remedy and actual next eligible attempt, or an
  unknown schedule. A timeout, certificate failure or installed root alone does
  not prove interception. No new certificate trust/pinning policy is adopted.

[Architecture §8.6](windows-time-architecture.md#86-exceptional-recovery-and-synchronization-period-scheduling--29-november-2026)
owns the contract; [NV-TA-001 §6.1](plans/time-assurance-integration.md#61-exceptional-recovery-and-the-configured-synchronization-period)
and the existing TA, R-02, W11/P4 and GUI owners carry implementation and checks.
Item 3 remains partial: exact trigger/hysteresis and materiality/clearance rules,
supported automatic correction envelope, step/slew and cumulative limits,
holdover expiry, boot/epoch continuity and incomplete-effect recovery still need
their existing decisions and evidence. Earlier illustrative 500 ppm or holdover
values are not adopted by this amendment. Existing native/execution holds remain.

**Independent-review amendments, 29 November 2026:** David requested that the
completed decision review's amendments be implemented in the documentation and
that a useful quorum principle/mechanism be made explicit. For this recovery
contract, keep historical signed-conflict evidence, current scoped effect
inhibition and a qualified resolution record distinct. TA-W02 must freeze the
resolution predicates and restart/missing-state/uncertain-commit behavior before
dependent production admission. A useful positive recovery path must preserve
provenance and spent authority; retaining a conflict forever cannot satisfy that
case. Timeout, proof pruning or a merely successful later round supplies no
clearance. No blanket quarantine store or new trust authority is selected.

The whole UTC enclosure used for certificate-time or clock decisions must be
justified under the admitted source-fault model. An accuracy disclaimer cannot
substitute for this receiving guard. Architecture §§7.2.2/8.6 and
[NV-TA-001 §6.3](plans/time-assurance-integration.md#63-review-amendments-and-quorum-principle--29-november-2026)
own the concrete obligations; exact numerical/fault/clearance profiles and
consumer/native qualification remain open.

### 4.7 Brokered Roughtime coarse recovery — 29 November 2026

**Direct owner acceptance:** after reviewing the isolated Windows-verifier
candidate, David proposed correcting Windows from Roughtime first and using NTS
afterward for precision, then instructed that the recommended sequence be
integrated into the repository. The selected V1 recovery path is **qualified
Roughtime interval → existing broker coarse correction → ordinary strict NTS →
normal refinement/tracking**. This amends the earlier isolated-only interpretation;
it is an accepted implementation direction, not a pass for the current source.

Use this route when the clock is materially wrong/unreliable, independently
usable strict or policy-eligible cached NTS cannot supply recovery, and the
qualified coarse-recovery policy admits the effect. A service start, restart,
ordinary anomaly or TLS failure alone is not authorization. Healthy NTS retains
precedence; §4.6's runtime checks do not automatically acquire a coarse-step grant.

**2 December clarification:** Prefer admitted restored NTS or fresh full strict NTS-KE. Separately authorized bounded Roughtime assessment may establish whether the clock is materially wrong; proof of material error is not an acquisition precondition. NTSN, TLS date failure or timeout alone is not proof. Coarse effect only after independent complete Roughtime evidence establishes material error, no independently usable strict NTS recovery exists, and current broker predicates pass. After acknowledged coarse correction use fresh strict NTS; if unavailable retain approximate time with precision pending. No ordinary Roughtime vote, certificate bypass or repeated uncertain effect.

**The first effect stands on Roughtime evidence alone.** Admit approved keys and
independent operators under an explicit fault model; preserve the complete
feasible UTC set, original observations, delay/elapsed-time uncertainty, age,
policy and scale/era context through the actual write. Freeze a sufficiently
narrow residual-error profile and supported targets. An arbitrary midpoint or
three signed replies is not that proof. The controlled all-group intersection
has no nonzero-fault qualification and remains ineligible for production effects.
The NTS quorum does not automatically define a Roughtime quorum.

Only the existing broker may apply the coarse correction. Retain current
ownership, direction/size and cumulative authority, protected floor/supersession,
generation and uncertain-effect reconciliation. Account for the actual outcome;
invalidate or explicitly rebase old UTC-relative observations and mappings.
Retries, reboot and reconnect cannot replenish consumed correction authority.
The network engine gains no clock privilege or second controller.

After acknowledged restoration, perform fresh full NTS authentication using the
restored Windows clock and the selected ordinary strict Windows trust/revocation
policy. Preserve bootstrap ancestry, current policy and original authentication
age. Fresh protected measurements, OD-23 agreement, mapping/scale/quality and
broker guards govern subsequent refinement; Roughtime supplies no missing NTS
vote or positive mapping result. Small residual corrections follow the normal
discipline policy; the sequence does not require another abrupt step.

**Assurance selected for this route:** bounded-error clock restoration followed
by ordinary strict platform PKI. Retain the full Roughtime enclosure for source
and effect admission; setting a point does not prove every certificate/status
predicate over that set. Freeze the permitted residual uncertainty and handling
of known validity-boundary cases before production admission. The stronger
whole-interval isolated-PKI contract is a separately selected alternative, not a
universal RGT-C01/V1 prerequisite or an automatic fallback. No ignored certificate
error, softer revocation, added root or changed trust authority is selected.

**If NTS is unavailable after a justified correction:** retain the corrected
clock and an explicitly aged coarse estimate; show approximate restoration with
precise synchronization pending, not NTS Tracking or renewed NTS freshness.
Retry using §4.6's reconciled GUI period and applicable backoff/budgets. Expired
or unknown coarse assurance is reported honestly; it does not authorize another
step. Do not automatically restore the known-bad old date. A material
authenticated contradiction follows the qualified conflict policy and can
withhold further dependent effects; a later correction requires new evidence
and authority. Neither a timeout nor a later NTS success rewrites the first
effect's provenance or accounting.

This is a real system-wide correction, with effects on running applications;
reversing the clock cannot undo their actions. The selected recovery envelope
must cover those effects. Deployments prohibiting an early correction need a
separately chosen isolated or maintenance-controlled route, not an unqualified
automatic fallback or a second mandatory V1 implementation.

[NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
and [TA §4.7](../tasks/time-assurance-integration.md#47-direct-coarse-recovery-controls--29-november-2026)
route the existing R-02/R-05, TA-W02/04/07/08, W11/P4 and GUI work. Exact
source/fault/uncertainty/date/effect constants, shipping service/store/offline
policy, floor supersession and native enforcement remain open. Current source
priority, historic receipts, spent execution budgets and provider/native holds
are preserved; no held experiment is restarted by this decision.

## 5. OD-03 — the Pool preference and an NTS preset

### 5.1 Two constraints on the requested default

The public NTP Pool currently does not provide authentication/NTS. Its distribution policy also requires an assigned vendor zone for applications shipping Pool defaults, including open-source projects. Generic `pool.ntp.org` names must not simply be embedded as NevroTick's fleet default. No zone has been requested or allocated by this work. [S10, S11]

Record the preference as **NTP Pool is the desired provider for the product's plain-NTP use**. This cannot by itself populate an NTS-only preset. Do not claim that a made-up NevroTick Pool hostname exists. User-entered ordinary Pool configuration and a redistributed built-in default are different cases.

### 5.2 Recommended resolution

Engineering recommendation, pending an owner decision:

| Purpose | Proposed source policy |
| --- | --- |
| Normal default synchronization | Qualified independent NTS providers |
| Optional certificate-date recovery | One or two explicitly configured plain helpers; use the allocated Pool service where suitable |
| Explicit plain-NTP profile | The NTP Pool, through the assigned vendor names, with an unauthenticated status label and conservative policy |

This preserves the requested Pool integration and the earlier NTS-first objective. It is a **recommendation**, not an assertion that David has approved this exact role split. If David instead wants unauthenticated Pool synchronization as the primary shipped profile, record that as an explicit change to DEC-5 and its security claims. Until resolved, agents may build profile support and controlled fixtures, but may not publish a supposedly settled zero-configuration default.

### 5.3 How to use the supplied server directory

Use [jauderho/nts-servers](https://github.com/jauderho/nts-servers) to discover candidates, then check each operator's own documentation. Its listing is not provider permission, proof of current uptime, an independent-operator guarantee, or qualification of the Windows implementation. Importing its entire sample configuration would exceed our intended small preset.

Research should choose one logical source per selected operator, compatible leap/smear behavior, allowed fleet use, viable reachability and bounded polling. Several addresses belonging to one operator must not acquire multiple independent votes. The proposed shortlist and exact directory pin belong in the research brief; no runtime download of executable scripts or automatic ingestion of an unreviewed GitHub list is adopted.

## 6. OD-04 — decisions when evidence makes them concrete

Agents should proceed with ordinary implementation and bounded experiments under existing authority. Ask David when the next action actually depends on a material unresolved product or risk choice, after doing the authorized work needed to present a concrete recommendation.

Use the architecture OPEN register for issue ownership, this document for owner decisions, and the ASVS worksheet for affected clauses. Do not create a separate hidden decision list in each agent's notes.

### Server discovery and joint decision review — 28 November 2026

David directed agents to collect the NTS list from
[jauderho/nts-servers](https://github.com/jauderho/nts-servers), find Roughtime
servers, and retain the other eight audit topics as TODOs for joint consideration
with him. The [dated discovery record](server-lists/2026-11-28/README.md) owns
the collected sources and provenance. The
[joint production-decision TODO](../tasks/development-backlog.md#joint-production-decisions--28-november-2026)
retains items 2–9 with their existing owners and dependencies.

The default quorum of three in item 2 was subsequently accepted and amended in
[OD-23](#27-od-23--production-quorum-and-evidence-policy), 29 November 2026:
Advanced configuration, W>=2, q<=W and strict majority.
Item 3's recovery direction and shared GUI cadence are subsequently accepted in
[OD-02 §4.6](#46-exceptional-recovery-and-shared-synchronization-period--29-november-2026).
Item 4's brokered coarse-recovery direction is accepted in
[OD-02 §4.7](#47-brokered-roughtime-coarse-recovery--29-november-2026), item 5's
W32Time ordering/MSIX feasibility and Sandbox proof in
[OD-05 §7.11](#711-w32time-handover-and-windows-sandbox-proof--29-november-2026),
and item 6's bounded mandatory-state direction and first broker-ledger proof in
[OD-04 §6.6](#66-bounded-mandatory-state-and-broker-ledger-proof--29-november-2026).
Item 7's Tough patch direction is accepted in [OD-05 §7.12](#712-tough-verification-time-patch--29-november-2026),
and item 8's SQLite statistics direction in [OD-04 §6.7](#67-sqlite-advisory-statistics--29-november-2026).
Remaining item-2–item-8 choices, implementation and qualification, and item 9,
stay open for joint discussion. Collection alone does not approve a production
server preset. Continue already
authorized preparation and implementation under the current contracts. Bring a
concrete decision when the dependent work needs it; this instruction neither
reopens accepted V1 requirements nor pauses unrelated work or changes the
existing execution holds.

### Decision card

```text
Decision ID / related OPEN, DEC, THR, CHECK or ASVS clause:
Current status: Researching | Ready for owner | Accepted | Rejected | Superseded
Specific next action that depends on this decision:
Current rule and exact proposed change:
Evidence: source revision, test environment, observations, limitations:
Options: usually 2–3, with concrete behavior, risk, resource/cost effects:
Recommended option and reason:
Residual risk and compensating controls:
Owner and date / exact scope of recorded approval:
Validation needed after the decision:
Revisit trigger and unaffected work that can continue:
```

Bring a card for a wider clock authority envelope, weaker trust/authentication/revocation rule, ASVS exception, incompatible licence, material security/performance tradeoff, paid commitment or new release channel. An external provider's eligibility decision is evidence to obtain, not a policy agents can approve on David's behalf.

David decides exceptions **individually**. This is not blanket acceptance of ASVS deviations, TLS soft failure, weaker source counts, or a compromised engine's residual clock authority. Keep those items open and stop only the dependent feature/claim. Once accepted, update the canonical rule, threat/risk record, relevant applicability rows and verification expectations together. Do not ask again without new evidence or a meaningful scope change.

### 6.1 S2.2 cookie reissuance

**Card:** S2.2-COOKIE-01; REQ-8/BND-2, AC-04, CHECK-6/8/9/17/21/25/26/27.
**Status:** Accepted by David, 11 November 2026 — option A. Fresh cookies on the
wire; explicit return only before actual adapter invocation, under the same live
association and original expiry. No post-invocation reuse is approved.
The dependent action is the association owner's explicit cookie-return/reuse
transition in the [existing S2.2 request contract](../tasks/engine-transport-pilot.md#next-source-contract-one-nts-association-and-one-outstanding-request).

No production-qualified association exists. EP3's default-off source now moves
one genuine KE result into a private original-context association. Its default
preview remains unsendable; explicit `--protected-datagram` selects one bounded
protected UDP source path. Real KE/TLS and protected-UDP execution and production
adoption remain unqualified; the linked Windows scripted component cohort has
passed separately. Its count summary is not an association or send receipt.
The former request draft recorded emission facts without granting reissuance.
The accepted transition below supersedes that pending policy status. The
decision establishes policy; the implemented EP2/EP3 transitions and their
source-specific evidence are recorded below, separately from native/product
qualification.
[RFC 8915 §5.7](https://www.rfc-editor.org/rfc/rfc8915.html#section-5.7)
prefers fresh cookies while allowing a user/application resilience choice;
[§9.1](https://www.rfc-editor.org/rfc/rfc8915.html#section-9.1)
explains the network-linkability concern. Neither establishes a local default.

| Option | Concrete behavior and cost |
| --- | --- |
| A — fresh on the wire; return only before invocation (**selected**) | Never reissue a cookie after its send adapter was invoked, including error, short, cancelled or ambiguous results. An explicit owner operation may return an unchanged cookie only after proving that adapter was never invoked, retiring its old UID and rechecking the same live association and original expiry. When no fresh cookie remains, use bounded KE recovery. KE outages may interrupt acquisition. |
| B — one resilience reuse | Additionally permit one reuse of a possibly sent cookie after KE is unavailable, only within the same still-current association/path/trust context and original expiry, with a fresh UID and a retained reuse count. This improves outage resilience but exposes a repeatable wire identifier. No network/path-change reuse is allowed. |
| C — retire every reserved cookie | Never return even a proven-uninvoked reservation. This simplifies disposition but can consume cookies during local failures without any privacy benefit from avoiding an actual transmission. |

Recommendation A avoids wire reuse while recovering resources on a genuinely
uninvoked path. A transport error, dropped future or numeric byte count is not
that proof. An unqualified native no-send result remains ambiguous. Cookie age,
association expiry and request credit never reset on return; drop alone does not
return anything. No option permits plain fallback, weaker authentication or
unbounded retries. Persistent secret storage remains under its separate hold.

**Owner/date:** David, 11 November 2026. Exact reply: “Fresh cookies; pre-send
return only (Recommended)”. This accepts option A only; B and C remain unselected.
The selected source transitions exist within EP2/EP3's original-context scope;
continuous recovery and native/product qualification remain open. Follow the
[current source exit and recovery receiving boundary](../tasks/engine-transport-pilot.md#recovery-receiving-boundary-reconciliation--11-november-2026).
Validate actual
pre-invocation return, stale/expired return refusal, fresh-UID issuance and every
post-invocation/ambiguous refusal with genuine owner and adapter controls.
Revisit only for contrary interoperability/privacy evidence or a changed scope.
Association transfer, one-slot reservation and emission accounting can proceed
independently once their own real producer/graph/lifetime prerequisites are met.

### 6.2 S2.2 zero replacement cookies

**Card:** S2.2-COOKIE-02; same S2.2 requirements and receiving owner as above.
**Status:** Accepted by David, 11 November 2026 — option A. Reject zero-cookie
responses without publishing an observation or new cookies, preserving a healthy
pending request under its original deadline and receive-work budget. No
interoperability tolerance is selected; this decision supplies no native or
production receiver qualification.
The dependent action is protected-response acceptance/completion when the
authenticated plaintext contains zero replacement-cookie fields.

[RFC 8915 §5.7](https://www.rfc-editor.org/rfc/rfc8915.html#section-5.7)
requires the server's protected response to carry at least one encrypted cookie;
its client checks bind UID and S2C authentication to the outstanding request.
It does not prescribe the client's zero-cookie acceptance/completion policy.
David selected the strict local disposition below. Structural acceptance of an
empty plaintext is not a decision to admit that response or its time sample.

| Option | Concrete behavior and cost |
| --- | --- |
| A — reject the nonconforming response (**selected**) | Publish no observation or replacement cookies and leave the original healthy pending request usable until its unchanged deadline, within its existing receive-work budget. A later conforming reply may complete it once. Expiry retires it normally; a fresh request needs another issuable cookie or bounded KE recovery. No immediate retry loop or renewed deadline follows. |
| B — tolerate authenticated zero-cookie responses | After all other current UID, AEAD, endpoint, NTP and admission checks pass, complete the request once and expose its otherwise admissible observation, recording zero new cookies. Next issuance still needs another fresh cookie or bounded KE recovery. This is a local interoperability tolerance for a server that violates its sending requirement; RFC 8915 does not select the client's disposition. |

Recommendation A keeps the first product profile strict and preserves the existing
rule that rejected packets cannot consume a healthy pending request. Its cost is
loss of observations from an otherwise authentic but nonconforming peer. Option B
does not authorize reuse, infer physical time quality or relax any other guard.
One cookie with a zero-length body is a separate representability question; it is
not the zero-field case addressed here.

**Owner/date:** David, 11 November 2026. Exact reply: “Reject; preserve pending
request (Recommended)”. This accepts option A only; B remains unselected.
EP2/EP3 implement this rejection in their bounded original-context source and
retain linked Linux and Windows scripted-component evidence. Real TLS/transport,
product qualification and continuous recovery remain open. Required controls are
zero versus one encrypted cookie, wrong UID/tag/endpoint, late and duplicate
responses, a valid neighboring reply after rejection, original deadline and
finite receive budgets, and no history/phase effects on refusal. No first-send,
provider/native or production-history hold is lifted by either choice.

### 6.3 Mandatory cookie-policy acceptance — 11 November 2026

David added the following requirements after accepting both A choices. These
clarify their implementation; they are not additional pending decisions.

- Charge each received packet's admitted processing work before the affected
  parsing/cryptographic stage. Rejection preserves the **remaining** budget after
  that charge, never the initial budget or an earlier snapshot. No refund or
  deadline renewal follows from rejection. Budget exhaustion uses the existing
  terminal path and cannot leave an indefinitely usable request.
- Cookie exhaustion uses finite, rate-limited KE recovery with backoff or another
  suitable configured trusted source. Bound the aggregate recovery work as well
  as each invocation. No tight reconnect loop, implicit cookie reuse, duplicate
  source vote, reduced agreement requirement or silent plain-NTP fallback follows.
- Published state distinguishes an unsuccessful current attempt from the last
  successful synchronization. Rejected replies cannot update last-success time,
  renew freshness or claim a fresh synchronization. A still-valid older result
  keeps its own unchanged age and expiry; failed attempts do not manufacture a
  newer result or erase the distinction.
- Required paired cases cover cancellation before and after actual send
  invocation, repeated authenticated zero-cookie replies through budget
  exhaustion, cookie-pool exhaustion/backoff, and return attempted after
  association replacement. Observe actual effects and genuine valid neighbors,
  not only returned error variants. Native and UI execution retain their own
  environments and holds; the state contract applies before those bindings.

### 6.4 Hosted Actions trust policy — 14 November 2026

**Decision:** NV-DEC-001 §6.4 / H08, CHECK-19/25/26/27. **Status: Approved
by David on 27 November 2026.** The dependent action is restoring the existing mandatory
GitHub Actions jobs. Independent Core/Engine implementation and isolated local
checks continue. This card changes no product trust, native or release policy.

**Observed rule and cause:** on main `02e7e907`, repository API reads report
`enabled: true`, `allowed_actions: local_only`, `sha_pinning_required: true`.
The public repository's [Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/43509873376)
and [Security run](https://github.com/DavidOsipov/NevroTick/actions/runs/43509875354)
have startup failure, attempt 1 and zero jobs. Their startup annotations explicitly
reject pinned upstream checkout and CodeQL action references under that rule.
This is an observed trust-policy incompatibility, not a Rust failure or a billing
diagnosis. Disabled CodeQL steps are still checked at workflow startup.

**Options:** retain `local_only` and keep those hosted jobs blocked, or permit
only these two exact upstream repository commits using the documented selected
actions policy:

```text
actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
github/codeql-action@9b3254085494b55a0f7c4c2b3d2d52cc712ce370
```

**Recommendation:** the selected, commit-pinned policy. These two repository
patterns cover the three existing checkout/init/analyze references. GitHub's
documented granularity is repository/ref; this is not a claim that only two
CodeQL subdirectories are trusted. Keep `github_owned_allowed: false`,
`verified_allowed: false`, full-SHA enforcement, read-only workflow tokens,
`can_approve_pull_request_reviews: false`, active required checks and explicit
CodeQL deferral. No broader owner wildcard, floating ref, all-Actions allowance,
new analysis execution or protection bypass is proposed.

**Original proposed operation:** after fresh settings/active-run checks, temporarily
disable this repository's Actions while selecting the policy, install the exact
two-pattern list, read it back, then re-enable. If any operation fails, restore
the original top-level policy; never re-enable with an unverified selected list.
The [GitHub REST permission schemas](https://docs.github.com/en/rest/actions/permissions)
require `allowed_actions: selected` before updating selected actions. The exact
three proposed request bodies are below. Bodies 1 and 3 use
`PUT /repos/DavidOsipov/NevroTick/actions/permissions`; body 2 uses
`PUT /repos/DavidOsipov/NevroTick/actions/permissions/selected-actions`.

```json
{"enabled":false,"allowed_actions":"selected","sha_pinning_required":true}
```

```json
{"github_owned_allowed":false,"verified_allowed":false,"patterns_allowed":["actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1","github/codeql-action@9b3254085494b55a0f7c4c2b3d2d52cc712ce370"]}
```

```json
{"enabled":true,"allowed_actions":"selected","sha_pinning_required":true}
```

Rollback body for the top-level endpoint:

```json
{"enabled":true,"allowed_actions":"local_only","sha_pinning_required":true}
```

**Original approval state:** David's decision was pending at the earlier readback.
API reads reported repository-admin status, while Administration-write token
acceptance was untested. Residual trust includes all action code within each selected
immutable repository commit. A changed action pin needs a new reviewed allowlist
update. The approved list permits those two commits only.

**Owner approval — 27 November 2026:** David approved the two exact SHA pins
above and restoration of the required workflows. The transition and its readback
are recorded separately by the existing build task. The approval preserves
full-SHA enforcement and both required checks.

**Applied — 27 November 2026:** GitHub rejected the planned disabled-plus-
selected REST request. The original policy remained in effect. David saved
the selected-policy form, and the API readback exposed enabled broad allowances
and one combined pattern. The coordinator immediately replaced these with
`actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` and the exact
`github/codeql-action/init` and `github/codeql-action/analyze` paths at
`9b3254085494b55a0f7c4c2b3d2d52cc712ce370`. Both broad allowances read false,
full-SHA pinning remains true and the two required checks remain active.
These three path patterns retain the two approved immutable commits.

**Validation and revisit:** verify settings/read-only tokens/rules after the
transition, then observe actual mandatory jobs and their candidate-specific
results. Old-main execution cannot qualify dirty or unpushed H09 code. H09 may
prepare explicit EP1 source routing independently; its hosted acceptance stays
open until that exact candidate is published and actually executes. Revisit on
changed pins/policy or a concrete startup annotation; do not retry an unchanged
failure. The existing build task owns raw observations and follow-through.

**Audit follow-up for `4f3a1ba`.** GitHub startup annotations on that commit
and its parent identified the same pinned `actions/checkout` refusal in Rust
and the same checkout and CodeQL action refusals in Security. Each run
recorded zero jobs. The repository API still reported `local_only` with
mandatory SHA pinning. The proposed two-pattern exception above remains
pending. [Rust startup](https://github.com/DavidOsipov/NevroTick/actions/runs/45275725447) ·
[Security startup](https://github.com/DavidOsipov/NevroTick/actions/runs/45275727052) ·
[Parent Rust startup](https://github.com/DavidOsipov/NevroTick/actions/runs/45247944834) ·
[Parent Security startup](https://github.com/DavidOsipov/NevroTick/actions/runs/45247942367)

GitHub CodeQL default setup ran separately and passed its Rust job. The
repository workflows and their strict-fixtures step still require execution
on the intended candidate. [Default setup run](https://github.com/DavidOsipov/NevroTick/actions/runs/45275725088)

The Rust and Security push runs for `a17d499` and its scheduled Security
run again report startup refusals for the same pinned external actions.
Each run recorded zero jobs and the repository API still reported `local_only`
with mandatory SHA pinning. The separate GitHub default setup run
completed its Rust job. [Rust push](https://github.com/DavidOsipov/NevroTick/actions/runs/45282749422) ·
[Security push](https://github.com/DavidOsipov/NevroTick/actions/runs/45282747154) ·
[Scheduled Security](https://github.com/DavidOsipov/NevroTick/actions/runs/45326689696) ·
[Default setup Rust job](https://github.com/DavidOsipov/NevroTick/actions/runs/45282745777/job/138071151247)

### 6.5 KoD source lifecycle — 15 November 2026

**Decision:** NV-DEC-001 §6.5 / S2.1–S2.2, REQ-8/BND-2,
CHECK-6/8/9/17/21/27. **Status: Accepted as amended by David — 15 November
2026.** Approval covers bounded, same-process source-to-send integration in
the [existing Engine task](../tasks/engine-transport-pilot.md#current-kod-send-owner-cut--14-november-2026).
The earlier Chrony/ntpd-rs comparison is complete. David selects continued
probes at the checked RATE maximum and amends the proposed IP-only sharing to
exact remote endpoints without transitive propagation. **Heavy qualification
still requires separate restart confirmation; this approval does not grant it.**

**Existing rule and evidence:** [RFC 5905 §7.4](https://www.rfc-editor.org/rfc/rfc5905.html#section-7.4)
with verified [erratum 3007](https://www.rfc-editor.org/errata/eid3007)
requires RATE to slow polling and DENY/RSTR to cease sending to the server.
Unknown codes have no control effect. [RFC 8633 §5.4](https://www.rfc-editor.org/rfc/rfc8633.html#section-5.4)
requires origin correlation, permits an implementation-defined increase and
warns against blindly adopting the received poll value. Its suggested maximum
is not an adopted NevroTick constant. [RFC 8915 §5.7](https://www.rfc-editor.org/rfc/rfc8915.html#section-5.7)
retains the special correlated NTS control/NAK path and delayed, rate-limited
KE recovery. Correlation supplies no authenticated time. Direct retrieval of
the erratum page remained unavailable on this date; the RFC Editor's
[informative rendering](https://www.rfc-editor.org/rfc/inline-errata/rfc5905.html#eid3007)
displays the verified correction. This rendering is supporting evidence,
not a replacement normative RFC.

On `c85918ce` plus the preserved staged checkpoint, the real plain-UDP
`stage_reply` retains the header, `commit_reply` consumes every stratum-zero
result, and the next `attempt_send` has no source-owned KoD guard. The current
series/session fixtures do not implement continuous policy. No new runtime
failure or production vulnerability is claimed.

**Accepted policy — explicit source-owned and endpoint-owned restrictions:**

1. Inspect correlated controls before destructive request commit. Discard
   all unhandled codes, including unknown/experimental codes, while retaining
   the healthy original pending request, its deadline and remaining charged
   receive budget. No receive-work refund
   or renewed timeout. Recognized RATE/DENY/RSTR consumes that outstanding
   request once, with no time/cookie/freshness publication.
2. Use one checked KoD bounds profile for the bounded source owner; admit
   positive bounds only when minimum ≤ effective interval ≤ maximum for all
   retained source/endpoint intervals. A new profile cannot bypass existing state.
   An admitted RATE directly updates its logical-source record and exact
   endpoint record. Each doubles its own retained interval, saturating at the
   checked maximum without an overflowing intermediate. It never reduces the
   retained interval; a later
   policy cap below it is refused. Ignore the untrusted peer's
   poll value for scheduling. The new earliest send is no earlier than either
   the existing floor or a full revised interval after control admission.
   At the maximum, retain that interval and full wait; continue finite capped
   probes subject to all other current guards. Reaching the cap alone must not
   suspend the source. Replays cannot extend the wait because their request has
   been consumed. Jitter can only delay it.
   An unrepresentable deadline refuses sending without clearing the restriction.
   Doubling and capped continuation are selected local policy, not RFC formulas.
3. Keep distinct restriction records for the stable logical source and the
   canonical remote endpoint: **remote IP + UDP port + required IPv6 scope/zone**.
   IPv4-mapped aliases normalize to the same IP; local socket identity is not
   part of the endpoint key. Independently configured services at different
   ports or zones have distinct endpoint records. Exact wire-endpoint
   correlation is unchanged.
   Aliases of the same endpoint share its state and allowance. A send must
   satisfy both its source record and its exact endpoint record and reserve
   the shared endpoint eligibility; separate aliases
   cannot each acquire an independent full polling allowance. Actual or
   possibly sent attempts advance each applicable floor using that record's
   own interval and the owner's fresh send-attempt observation, preserving any
   later existing floor; uncertainty grants no refund. Do not copy an inherited
   source interval into another endpoint's state, or an endpoint interval into
   another source's state. A request rejected before sender invocation cannot
   erase an existing floor.
   The logical source retains its own restriction across DNS, address, port,
   session, refresh, network and association/KE changes within the owning
   process. A valid reply supplies no automatic rate reset. An explicit trusted
   source-policy operation may revise the interval; it cannot shorten an
   already admitted earliest-send floor. There is no selected shipped interval.
4. An admitted DENY/RSTR stops its affected logical source and associations to
   its restricted endpoint. Mark exactly those two records; do not disable all
   independently configured services sharing an IP. Restriction propagation is
   **not transitive**: if source A receives a control at endpoint E, alias B at
   E observes E's shared restriction without acquiring A's source restriction.
   If B subsequently uses endpoint F, it remains subject to B's own and F's
   existing records. A remains restricted at F by A's own record, without
   spreading that restriction to F or its other sources. No alias, DNS or
   session/association change silently resets either original record.
5. Re-enable requires an explicit authorized source-policy operation identifying
   exactly which source/endpoint records it changes and their current revisions;
   validate the complete selection before changing any record. Ordinary Sync now,
   DNS/KE success,
   cancellation, reconnect or a generation change is insufficient. Re-enable
   preserves every unselected or otherwise applicable restriction and every
   already admitted earliest-send floor. Clearing a selected refusal does not
   implicitly reset RATE state. It permits only ordinary bounded acquisition,
   supplies no burst allowance and invalidates old outstanding correlation.
   It grants no plain-NTP downgrade.
6. Apply RFC 8915's outstanding-UID requirement to **all applicable NTS KoD
   controls**, including RATE/DENY/RSTR, not only NTSN; retain its
   previously-authenticated-server condition and the other admission checks.
   Keep NTSN's separate delayed recovery: its forbidden cookie/authenticator
   fields, no immediate KE loop or cookie flush, and bounded replacement.
   Ordinary NTS replies still require authentication. No new NTSN reset or
   persistent-cache policy is selected by this card.

The actual source owner must retain these restrictions outside individual
invocations and check them again **after readiness, immediately before send**.
Reserve bounded restriction state before admission; exhaustion cannot evict a
live restriction and grant a send. Callers cannot manufacture a trusted reset
by constructing a new session. This is an implementation acceptance condition,
not an assertion that the owner already exists.

**Decision history:** the original proposal's IP-only sharing and suspension at
the RATE cap are not selected. David accepts capped probes, explicit re-enable,
and the amended non-transitive endpoint scope. Automatic DENY/RSTR retry
remains forbidden. The earlier proposal review qualifies only its historical
decision-preparation scope; it is not review or execution of this amendment.

**Residual risk and scope:** correlated unauthenticated control can still reduce
availability for the affected logical source and shared endpoint. Preserve
entropy/OPEN-9, exact endpoint/origin/currentness checks, once-only consumption and a healthy
neighbor. The immediate child uses explicit laboratory bounds and genuine
same-process owner custody; no production configuration issuer is invented.
Cross-restart/reboot enforcement needs the existing mandatory-state and
trusted-configuration owners: do not restore process-local monotonic instants,
claim persistence, add a new store or treat missing continuity as a fresh burst.
That later exit stays open under architecture §7.3. No shipped polling default,
native/provider/clock authority or release completion follows.

**Owner/approval:** David's explicit instruction on 15 November 2026 accepts
this amended, bounded same-process integration only. It selects no shipped
polling interval or persistence mechanism and closes no production/native
qualification. Heavy qualification restart is explicitly **not approved**.
Recording this decision runs no tests, mutations, native operations or policy
execution. Required implementation validation must reach the actual receive
owner and post-readiness sender: unknown-code
storms retain the spent budget/deadline; recognized replays do not reapply;
RATE below/at cap and zero/overflow bounds; old/revised deadline neighbors;
stop/policy change while awaiting readiness; endpoint aliases versus independent
ports/zones; non-transitive A/E, B/E, A/F and B/F cases; session/DNS/address/port
replacement; exactly targeted current/stale re-enable preserving other
restrictions/floors; all applicable NTS control UID checks; delayed NTSN and a
permitted healthy source. Observe actual sends and absence of time/cookie
effects. Revisit on identity aggregation, restart persistence, poll/reset or
protocol-contract changes. Independent qualification and source work may
continue under their existing authority; the separate heavy-work stop remains
in force.

**Later separate restart — 15 November 2026:** David subsequently states,
“I've also restarted - you may continue.” The reviewed Core/Engine qualification
may resume through the existing Engine task's fresh resource/recipe admission.
This is a separate execution instruction, not a widening of the KoD policy
approval. All unrelated holds, cumulative budgets and publication limits remain.

### 6.6 Bounded mandatory state and broker-ledger proof — 29 November 2026

**Status:** accepted direction and first proof; implementation and qualification
remain open. David accepted the recommendation to reuse the existing storage
analysis and requested the documentation update. This resolves the direction of
joint audit item 6 without selecting a new database or a universal storage format.

- Preserve strict versioned UTF-8 JSON for machine policy and broker journals.
  Supporting mandatory records retain their existing formats, canonical writers
  and admitted readers. Shared persistence helpers acquire no policy authority
  or cross-role write rights.
- Bound necessary current state, protocol-required history, consumed allowances,
  replay-prevention state and unresolved operations. Retire completed detail only
  when retained records preserve those meanings and every outstanding obligation.
  No fixed age, optional-history deletion or newer executable grants clearance.
- Follow the existing broker sequence: durable reservation before the effect,
  durable known outcome before successful acknowledgement. Uncertain effects
  remain charged; a missing reply permits neither repetition nor a refund.
- Freeze record/count and aggregate peak disk/RAM/recovery-work limits, including
  staging, replacement and migration. Admit new protected work only with qualified
  settlement/recovery capacity. External exhaustion can still occur: preserve
  unresolved records, refuse affected new work and expose bounded recovery or a
  truthful blocked state.
- Keep required state through update, repair, Reset and ordinary reinstall.
  Compatible migration, current ownership and lawful retirement remain explicit;
  full decommission and later reenrollment are separate transitions.

The [architecture §12.1.4](windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery)
owns the contract. The [S3.3 broker-ledger proof](../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026)
is the first bounded persistence slice when its existing prerequisites are due:
one reservation/effect/outcome/acknowledgement lifecycle with a simulated clock
effect, useful restart/recovery and paired interruption, replay, stale-writer,
full-storage and permitted-retirement cases. Actual Windows durability, clock
effects and independent recovery invocation need their own later evidence.

Reuse the [storage comparison](plans/server-catalogue-storage-tables.md#5-reviewed-format-candidates)
and existing upstream lessons. Advisory Q statistics keep their separate scope
and later [SQLite decision in §6.7](#67-sqlite-advisory-statistics--29-november-2026);
optional secret storage keeps its separate choices and scope. Exact production schemas/caps and
physical publication/checkpoint mechanisms remain with their current owners;
summaries or compaction are conditional on preserving authority and obligations.
This decision neither selects a hardware rollback guarantee nor accepts a weaker
security profile. Item 5's W32Time/MSIX/Sandbox proof, current development §7
priority, execution holds and post-V1 formal-work deferral retain their scope.
No storage test, native operation or proof pass is reported by this amendment.

### 6.7 SQLite advisory statistics — 29 November 2026

**Status:** accepted backend direction; implementation and qualification remain
open. David selected SQLite for statistics in the item-8 discussion. Use typed,
queryable relational rows for the existing **Q advisory quality store**: summaries,
historical context, coverage and sparse explanatory events. C catalogue encoding,
H detail/defaults, mandatory E state and JSON policy/journals stay with their
separate owners; this decision does not migrate them into Q.

Reuse the [draft §§5/10](plans/server-catalogue-and-statistics-draft.md#53-small-mutable-summaries-optional-detailed-history)
contracts: one engine-owned serialized writer; atomic batch updates to summaries,
context/dictionary bindings, coverage and commit/replay identities; fixed SQL with
bound parameters, explicit schema constraints and validated domain values. SQL
column types alone do not establish valid units/ranges or compatible populations.
Bound queues, readers, transactions and maintenance/recovery work outside timing
paths; the UI receives bounded projections. Missing, corrupt, full or unavailable
Q preserves ordinary bounded acquisition and the separate mandatory-state rules.
Count the complete database family, temporary files, reader-held copies and
migration/maintenance headroom within the same shared Q budget. Unknown ages,
gaps, compatible disjoint aggregation, privacy and export rules still apply.

The [existing task §3](../tasks/server-catalogue-and-statistics.md#3-next-bounded-preparation)
now qualifies **Q0 SQLite**, with the retained independent oracle and finite
no-raw workload. Q-J is historical/reference material, not a required competing
implementation. Preserve dated reviews and their exact results, and all applicable
correctness, failure, restart, idempotency, migration and bounds controls. Backend
selection is an owner decision, not a measured performance win.

Exact SQLite version/wrapper/features/native build, schema, journal mode,
synchronization, loss tolerance, age/cardinality/work limits and effective Windows
protection remain open. The aggregate Q byte ceiling and automatic cleanup are
selected in §6.7.1 below. [Atomic commit](https://www.sqlite.org/atomiccommit.html) depends on
the qualified storage assumptions; [WAL](https://www.sqlite.org/wal.html) is optional,
and actual [foreign-key enforcement](https://www.sqlite.org/foreignkeys.html) must
be configured and checked. No WAL/FULL setting, encryption/authenticity mechanism,
new scheduler, quality/exclusion rule or dependency graph is adopted. This
source-only decision changes no execution priority or hold and reports no test,
benchmark, native or production qualification.

#### 6.7.1 Statistics size and automatic cleanup — 29 November 2026

**Accepted product requirement, amended 2 December 2026:** select a workload-derived hard complete-family ceiling `B_Q` before production growth and retire eligible statistics automatically. Former 10 MB product target superseded; historical Q0 limits unchanged. 100 MB remains a candidate, not a selected quota. The ceiling is shared
by the main database/indexes, rollback/statement journals or WAL/SHM, temporary
files, staging, retained generations and simultaneous maintenance/migration
copies. Detail stored inside Q shares it. Separate C/E state, external H, logs,
RAM and deliberate exports retain their own budgets and choices; the complete-family
ceiling is not an installation-wide limit. Charge each Q-owned file conservatively
for logical length and allocated space, including allocation rounding. Open or
delete-pending files remain charged until actual release; directory removal alone
does not restore quota. Filesystem metadata and OS-owned backups are outside this
application-file measure.

Reserve a smaller main-file allowance and protected transaction, cleanup and
recovery capacity within that total before admitting the writer. Enforce the
whole-family ceiling before any file growth, including during failure/recovery,
through qualified quota-aware I/O or an independently demonstrated equivalent.
Directory-size polling is supplementary. Read back the main-file page cap;
[max_page_count and journal_size_limit](https://www.sqlite.org/pragma.html)
do not alone cap all active journal and temporary growth. Exact component budgets,
adapter coverage, SQLite build, journal mode and Windows allocation/refusal
behavior remain qualification work; no custom VFS or weaker durability setting
is adopted here.

The [existing cleanup contract](plans/server-catalogue-and-statistics-draft.md#54-retention-physical-bounds-and-interrupted-work)
uses the serialized engine writer, before growth and at bounded maintenance or
recovery opportunities. Retire the oldest eligible committed populations and
unneeded explanatory records in finite transactions; preserve coherent coverage,
still-referenced contexts and the bounded replay frontier. Age expiry requires
qualified continuity; unknown-age data stays size/count bounded using attributable
committed order. No new raw-history or rollup default is implied.

Deletion normally makes database pages reusable; it need not shrink the physical
file. Stop cleanup when reusable capacity and reserved transaction headroom satisfy
the next admitted operation, or when its finite work bound is reached. A high
file length alone must not cause repeated deletion. Physical shrinking is a
separately qualified bounded operation; [full VACUUM](https://www.sqlite.org/lang_vacuum.html)
or migration cannot consume unreserved temporary/copy space outside the cap.

When safe cleanup cannot provide capacity, stop new optional Q writes, report
bounded gaps/storage pressure and continue ordinary acquisition and mandatory
state handling. Resume only after bounded recovery establishes capacity; no
automatic quota increase, busy retry loop or blanket history reset. An existing
oversized/corrupt store is unavailable for new growth until the existing Q-only
recovery/migration contract restores admissibility; never truncate a database or
discard a live recovery journal merely to reach the limit. Exact age windows,
watermarks, row/context/work limits and native implementation evidence remain
open. The requirement grants no completed enforcement or Windows qualification.

#### 6.7.2 Statistics schema planning — 29 November 2026

**Owner request:** plan the table structure and database schema as part of the
SQLite statistics work. The [Q schema candidate](plans/statistics-sqlite-schema.md)
concretizes tables, columns, keys, units/presence, compatibility, bounded consumer
queries, commit/replay, cleanup and version transitions. It refines the existing
DATA inventory and [continuation task](../tasks/server-catalogue-and-statistics.md#12-sqlite-schema-preparation--29-november-2026),
not a new database or execution queue.

The schema is an engineering candidate for the next bounded preparation, not a
stable on-disk ABI or an accepted production retention/scoring profile. SQLite
and a workload-derived hard complete-family ceiling remain required. Physical DDL, code-owned
enums/ranges, numerical error and window profiles, cardinality/work allocations,
exact dependency/build/settings, loss tolerance and Windows quota/protection
qualification remain explicit prerequisites at their respective owners. Initial
health/diagnostic consumers and later constrained preference/cooldown are planned;
no persisted-history consumer is claimed implemented. Current source admission,
quorum, mandatory E state and the existing Q0 oracle/pilot budget remain unchanged.

#### 6.7.3 Statistics protection — 29 November 2026

**Accepted direction:** David asked how to protect the statistics database from
malicious changes and accepted the layered protection recommendation. Make the
following requirements explicit in the existing Q design and implementation task:

- Restrict the complete Q file family to the intended engine service and narrowly
  authorized lifecycle maintenance. Qualify the actual service token, owner,
  DACL, inheritance and parent/child create, write, delete and replace rights.
  Service-SID entries alone do not establish ownership isolation between services
  sharing an account. UI clients receive bounded service projections.
- Treat stored bytes and schema as untrusted at admission. Use fixed prepared SQL,
  bound values, verified defensive settings, disabled extension loading and unused
  schema capabilities, the code-owned schema and mandatory typed construction on
  writes, reads and migrations. Bound work, memory and output.
- Keep Q advisory even after successful structural or cryptographic verification.
  History cannot establish current authentication, independent votes, fresh
  agreement, restriction clearance, restored correction budgets or clock authority.
- On protection, schema, authentication or resource failure, make the affected Q
  history unavailable and stop its writes. Preserve independently admitted live
  acquisition and mandatory E rules. Use bounded recovery; do not automatically
  reset history/E, increase quota or claim that every failure proves an attack.

The [protection contract](plans/server-catalogue-and-statistics-draft.md#56-how-can-unauthorized-sqlite-changes-be-prevented)
and [task §13](../tasks/server-catalogue-and-statistics.md#13-statistics-protection-preparation--29-november-2026)
own the detailed controls and evidence. The fixed installer-provisioned engine
directory remains the placement direction; its exact namespace, supported MSIX
lifecycle and final security descriptor remain qualification work.

**Accepted evaluation, not dependency selection:** assess SQLCipher or another
established authenticated-storage mechanism for additional tamper detection.
Freeze its precise guarantee, supported Rust/Windows/native crypto graph,
licensing/hardening, key custody, temporary-file coverage and failure behavior
before adoption. Any new persistent key must obey the existing qualified VBS /
separately qualified TPM / no-persistent-secret-cache direction; no new DPAPI,
software-key or plaintext-secret fallback is authorized. This direction does not
claim that the SQLite process or working keys reside entirely inside VBS/TPM,
or that ordinary nonsecret Q requires a newly selected encryption mechanism.

Authentication alone proves neither truthful measurements nor latest-state
freshness. Whole valid-store rollback requires independently protected freshness
state if a named consumer needs that guarantee; an adjacent rollbackable counter
is insufficient. No immutable audit trail or protection against a compromised
authorized writer, administrator controlling that writer, or kernel is claimed.
Q-only crypto metadata, retained failures and simultaneous migration/recovery
copies share the workload-derived complete-family ceiling. Resource profiles, dependency
admission, native evidence, current execution order and scoped holds remain open
at their existing owners; the accepted plan completes none of those gates.

#### 6.7.4 Statistics follow synchronization cycles — 30 November 2026

**Direct owner correction:** statistics must update for each synchronization
cycle under the existing GUI-configured synchronization policy. There is no
independent fixed five-minute statistics timer. The earlier five-minute suggestion
in the discussion is not a selected persistence requirement.

Collect observations in bounded RAM during the actual round and submit its changed
summaries, coverage and applicable explanations to the existing serialized SQLite
writer when the round reaches its bounded terminal outcome. Scheduled, authorized
manual and recovery rounds use the same handoff. Include unsuccessful rounds;
individual peer attempts/retries retain their own identities and stage meanings,
and a skipped send is not a failed server. Under healthy admitted Q, use one
ordinary bounded transaction per completed round, not one per packet or a full
database-image dump. Preserve exactly-once accounting across ambiguous commits.

This follows actual round completion, not a second timer copying the configured
duration. Automatic/Custom scheduling uses the reconciled effective service
policy under OD-02 §4.6; editing a draft does not change it. No round means no
invented sample. Statistical bucket widths remain a separate unresolved profile:
update open aggregates each cycle rather than waiting for a bucket to close.

The [schema contract](plans/statistics-sqlite-schema.md#41-cycle-driven-updates-and-persistence--30-november-2026)
and [task §14](../tasks/server-catalogue-and-statistics.md#14-cycle-driven-statistics-preparation--30-november-2026)
own the implementation refinements, bounded queue/failure/shutdown behavior and
cadence controls. Persistence cannot stall synchronization. Maintenance and
reconciliation remain separately bounded opportunities, not periodic rewrites.
The hard complete-family limit and protection baseline remain required; the final value is open.

This selects neither RAM-only operation as the normal Q mode nor new SQLite
journal/synchronization settings, loss tolerance or a power-loss guarantee.
Mandatory E/trust/correction records retain their own required persistence
ordering. SSD cost needs measured write/flush/maintenance volume under the
supported sync workload; the database size alone proves neither writes per cycle
nor endurance. Implementation and native qualification remain open.

#### 6.7.5 Recent observations and final statistics — 2 December 2026

V1 Q retains typed SQLite, one serialized blocking writer, and one bounded transaction per actual terminal round (including failure/manual/recovery). Persist compact typed observations with sliding 48h retention target; retain existing compatible short cohorts/preliminary views and seal separate fixed disjoint 48h final summaries. Exact window median is over the admitted retained population, with counts/mean/M2/extrema, compatible context and explicit coverage; no median-of-medians or double count of raw and sealed representations. Preserve original identities, finite late cutoff and stable window chronology across restart/clock changes; close even during pause. Confirm finalization and required durability barrier before normal raw retirement; pressure/loss is explicit. Former production 10 MB cap is superseded by workload-derived hard complete-family B_Q; 100 MB is only a candidate within 50–200 MB evaluation. Preserve historical Q0 limits and receipts. Include all journals, temporaries, held objects and migration/recovery headroom; Q failure leaves valid live acquisition and mandatory state intact.

See [existing V1 campaign](../tasks/server-catalogue-and-statistics.md#v1-source-selection-storage-and-lifecycle-qualification--2-december-2026) and [deferred quality/history plan](plans/post-v1-source-quality-history.md).

### 6.8 Ordinary NTS authentication and trust lifetime — 1 December 2026

**Authority:** direct owner acceptance, 1 December 2026, Asia/Tbilisi. David
accepted the revised recommendation after asking for 48 hours with proactive
renewal at 24 hours, and instructed the docs and tasks to be updated. The earlier
24-hour maximum / 18–20-hour renewal discussion was an unadopted proposal.
This is the selected initial ordinary S2.2 policy, not implemented enforcement
or a native qualification result. It does not replace the implemented controlled
profile's separate 60-second invocation cutoff.

[Architecture §7.4](windows-time-architecture.md#74-nts-implementation-contract)
owns the technical contract. The [crypto issuer task](../tasks/s0.1-crypto-feasibility.md#ordinary-s22-lifetime-and-trust-issuer--1-december-2026)
and [Engine integration task](../tasks/engine-transport-pilot.md#ordinary-s22-lifetime-integration--1-december-2026)
own its bounded implementation and qualification through OPEN-8/R-05.

| Selected ordinary policy | Meaning |
| --- | --- |
| Hard lifetime: **48 hours / 172,800 seconds** | Measure from the earlier monotonic reading bracketing the original accepted full certificate-authenticated handshake. Cookies, protected UDP, reassessment and failed renewal cannot move that deadline. |
| Proactive full renewal: **by 24 hours / 86,400 seconds** | Initially schedule independently jittered renewal in the **23–24-hour** window, once per association. Use a new full strict handshake with resumption and early data disabled. Native admission, provider limits and bounded retry/backoff remain binding; the target is not a guarantee of completed renewal by 24 hours. |
| Local trust grant: **at most 60 seconds from assessment start** | Clamp it to earlier applicable evidence-validity boundaries and the original association deadline. A late, obsolete or out-of-generation native result cannot mint fresh authority. |
| Local reassessment: **every 30 seconds**, bounded and coalesced | Relevant detected changes invalidate affected authority promptly. Reassessment is local security maintenance, not a new synchronization/recovery cadence or a required CRL/OCSP download every 30 seconds. |
| Initial S2.2 lifecycle: **memory only**; V1 S2.3 restoration selected | Retire old grants and pending exchanges. Re-admit inactive restored association under §6.8.1 or require fresh full strict KE. |

The existing Engine issues scoped association/trust authority. A narrow Windows
adapter owns native observations, handles and cleanup; this decision creates no
new privileged service or Broker watcher. Effective service identity, stores,
policy inputs, evidence freshness, native-work limits and complete consumer
coverage still require an exact qualified implementation under OPEN-8/R-05.
The subsequent [§6.9 decision](#69-strict-windows-native-certificate-trust-for-v1--1-december-2026)
selects the Windows-native strict revocation direction for that implementation.

| Event | Required transition |
| --- | --- |
| Trust grant lapses, assessment transiently fails, or a relevant local store change is not yet classified | Suspend current sends/admission and retire affected outstanding exchanges. A fresh qualified current assessment may restore the same retained, still-young association for fresh requests, with its original hard deadline intact. A benign store change alone does not require a new full handshake. |
| Applicable revocation, compromise, source removal or algorithm prohibition is established | Retire affected authority and fence affected current evidence. Recovery must satisfy current policy; new KE cannot override a still-active prohibition. |
| Original hard age reaches 48 hours | Retire the association; require a complete new strict full KE before further association use. |
| Replacement is temporarily unsuccessful | The old association may continue only while every original age, current trust/source/algorithm, endpoint, exchange, cookie and work bound remains valid. Failure never extends the hard deadline or an expired grant. |
| Complete replacement succeeds | Build and validate privately, then publish atomically. Retire superseded send authority and affected outstanding exchanges without partial overwrite or two unrestricted send authorities. |

Reassessment or recovery never revives old grants, obsolete jobs, retired
requests, used cookies, consumed authority or observation timestamps. Apply the
current contract at the actual sender, response/cookie commit, delayed handoff
and later eligibility/derived-evidence/effect consumers. Routine renewal or
normal expiry preserves useful estimator history under its existing freshness,
uncertainty and holdover rules; it neither rejuvenates that history nor undoes
previously applied clock corrections. Confirmed compromise separately fences
affected evidence and current derived authority.

Preserve original authentication-time identity/validity evidence while assessing
current applicable distrust, revocation and algorithm policy. Original leaf
`notAfter` is not automatically an association deadline. Revalidating the old
leaf wholly at current time could accidentally impose that cutoff; checking
only at the old authentication time can miss later revocation. This decision
adopts no generic ignore-time flag, softened revocation exception or particular
Windows API/provider mechanism. Cached status is usable only under the selected
freshness/evidence profile; rechecking it does not make the evidence younger.

These values are accepted initial policy targets, not RFC mandates or measured
optima. The 60-second grant is not a bound on remote CA/CTL publication, delivery
or complete Windows-global trust-change detection. A sender admission/submission
guard cannot retract an OS-queued datagram or promise zero physical packets
after expiry. Qualify the actual enforcement and native resource cost; if the
selected targets cannot be met, return through OD-04 rather than silently
extending them. Strict ordinary NTS, saved quorum, no automatic plain-NTP
fallback and GUI synchronization/recovery cadence remain binding.

**Still open:** production trust issuer and exact service/profile/input coverage,
native resource/deadline/cleanup bounds, actual runtime consumer integration and
paired qualification; concrete construction and qualification of the V1 protected
restoration selected in §6.8.1. TLS resumption and cumulative resumed lineage
limits remain a separate choice. Policy acceptance closes the ordinary numerical
choice, not OPEN-8, R-05/CRYPTO-04, implementation, native evidence or release
readiness.

Protocol context: [RFC 8915 §§8.2, 8.5](https://www.rfc-editor.org/rfc/rfc8915.html#section-8.2)
distinguishes compromise exposure from certificate expiry;
[RFC 8446 §4.6.1](https://www.rfc-editor.org/rfc/rfc8446.html#section-4.6.1)
addresses cumulative resumption lifetime. Neither selects NevroTick's durations.

#### 6.8.1 Protected selective restoration — 2 December 2026

S2.2 remains initially in-memory; selective protected restoration is selected for V1 through existing S2.3, not a new S2.2 storage subsystem. Preserve original 48h full-authentication lifetime, 23–24h jittered renewal, 60s max trust grant and 30s bounded reassessment. Load inactive encrypted/authenticated purpose-specific NTS checkpoints only with exact committed generation/digest, proven upper bound on original elapsed age, current strict Windows trust/source/algorithm/destination/custody and cookie guards. Old grants, requests and pending work are not restored; use fresh requests and measurements. Unknown age requires fresh strict KE where permitted; RTC alone is not age proof. Retain mandatory restrictions, consumed budgets, uncertain effects independently; cookie-use reservation/commit and exact key/provider/native profiles remain open. The accepted [OD-04 §6.1](#61-s22-cookie-reissuance) policy remains binding: no reissue after adapter invocation, including ambiguous or failed completion; restoration must not make a possibly consumed cookie unused. Freeze crash-safe pre-use reservation or an equivalent non-reuse mechanism; this selects no new privacy/resilience option. No weaker trust or plaintext/DPAPI fallback; full-environment rollback protection is not implied.

### 6.9 Strict Windows-native certificate trust for V1 — 1 December 2026

**Authority:** David's direct direction in “Finalize Decision Gap Reassessment 2”,
continued on 1 December 2026, Asia/Tbilisi: retain CRLite later in the roadmap;
use Windows mechanisms for V1 and remain strict about security. This settles
the mechanism/failure-policy direction. It does not qualify the existing
laboratory verifier as a production implementation.

[Architecture §18.7.2](windows-time-architecture.md#1872-certificate-policy-is-a-separate-windows-integration-decision)
owns the technical contract. The existing
[crypto acceptance task](../tasks/s0.1-crypto-feasibility.md#v1-strict-windows-trust-acceptance--1-december-2026),
[Engine integration](../tasks/engine-transport-pilot.md#v1-strict-windows-trust-integration--1-december-2026)
and [Windows qualification](../tasks/windows11-integration.md#430-ordinary-s22-windows-qualification--5-november-2026)
own the next bounded implementation and evidence.

| Selected V1 rule | Required behavior |
| --- | --- |
| Windows-native chain and revocation evaluation | Use the Windows certificate-policy mechanisms through the qualified adapter. Loading Windows roots into a separate verifier alone does not satisfy this choice. Preserve the existing TLS/provider admission order. |
| Strict chain scope | Require revocation evaluation of the accepted leaf and intermediate chain, excluding the root from ordinary revocation checking. Current root trust, explicit distrust and applicable algorithm/enterprise policy remain mandatory. |
| Fail closed | Revoked or definitively distrusted identities are rejected. Unknown, missing, stale, unsupported or otherwise unusable required status cannot authorize acquisition or continued association use. No soft-failure or ignore-error mode is selected. |
| Useful offline operation | Currently valid, authenticated cached evidence may satisfy the same strict policy. Failure to obtain usable evidence blocks the affected source; an unavailable network does not by itself invalidate still-usable evidence. No stale-cache grace period is selected. |
| Existing association lifetime | Preserve §6.8's 48h/24h/60s/30s contract, original authentication proof and separate current distrust/revocation checks. Neither successful cache rechecking nor cookie renewal extends evidence age or the original deadline. |
| Bounded retrieval and ownership | Native or delegated PKI retrieval must satisfy the effective network/privacy policy and existing native-job limits. Windows API selection grants no proxy, DNS, interface, destination or transport exception. |
| Supplementary distrust | OneCRL/CRLite remains post-V1 TRUST-0 in its existing position under OD-20/OD-16. It is not needed to close this V1 policy choice and cannot silently rescue native rejection. |

For a new full handshake, require the complete strict name, server usage,
signature, algorithm, trust, certificate-date and revocation policy. For an
already established association, preserve original authentication-time validity
while checking applicable current distrust/revocation. Original leaf `notAfter`
alone remains insufficient to retire that association; old-time validation alone
is insufficient to establish current revocation status. The adapter must qualify
both meanings without general ignore-time flags.

Temporary inability to establish current evidence pauses affected use and
retires pending exchanges as in §6.8; a fresh qualified assessment can restore
the same still-young association for fresh requests. Confirmed applicable
revocation/distrust/prohibition retires affected authority and fences affected
evidence. Keep saved quorum, honest failure reasons and no automatic plain-NTP
fallback. The approved Roughtime coarse-restoration path remains separate:
strict NTS failure does not undo an independently justified coarse correction.

**Tradeoff and limits:** this policy can make a source unavailable when its
required revocation evidence cannot be established. Strict refusal does not
guarantee immediate remote revocation publication/delivery, complete Windows
distrust data or resistance to every CA trusted by the selected Windows policy.
Enterprise pinning and supplementary trust enhancements retain their own scope.

**Still open:** exact service/store context, adapter/evidence interface, finite
freshness and native-work profiles, permitted retrieval enforcement, complete
consumer integration and paired native qualification. These are implementation
and qualification obligations under OPEN-8/R-05/CRYPTO-04; the Windows-native,
chain-wide strict failure direction is settled. No runtime/native/ASVS pass,
execution hold lift, new service or change to current Core/Engine ordering follows.

### 6.10 Private Engine status authorization — 21 December 2026

**Status: accepted for development and qualification of the first private
Engine-to-Broker status operation.** David accepted the recommendation after
the [C203 review](../tasks/windows11-integration.md#c203-first-protected-private-status-authorization-policy-intake--21-december-2026)
and directed continuation. This resolves the scoped OPEN-4 lifetime and
failure-policy choice under BND-3, THR-22 and CHECK-2/3/12/14/25/27.

- Authenticate both endpoints. At the Broker, retain the original connected
  process, fixed own-process SCM service record, primary token and original
  query-only request token. Establish the effective service role and
  protections, current component and approved installed release independently
  of reported configuration. The Engine independently authenticates its Broker.
- Obtain a fresh complete observation immediately before each protected reply
  submission and again before its confirmation. Use the original checked
  monotonic clock and power context. The final decision must occur before the
  original request cutoff while the observation age is strictly less than
  one second, measured from the start of acquisition. Equality expires.
  The one-second value is an initial development and qualification bound.
  Measure actual latency and resource behavior before freezing the shipping
  profile. Reuse no authorization observation across effects or requests.
- The serialized Broker owns the current product-grant revision and immediate
  invalidation at the next protected decision. Withdraw on relevant
  role, process, component, session, configuration or power changes. Unknown,
  incomplete, expired or failed authority refuses the operation. Reconnection
  requires fresh admission. No retry renews an original cutoff or work charge.
- A refusal before native submission sends zero reply bytes. Later withdrawal
  withholds confirmation and any second reply while retaining the native work
  until actual retirement. Bytes already authorized at submission may arrive
  after withdrawal. The private status operation permits only a correlated
  read-only reply, including truthful unavailability.

SCM status can lag, configured values can describe the next launch and
issued tokens can retain earlier account/group information. The bound limits
local observation age. External reporting and revocation latency require
separate evidence. The broader OPEN-4 actor/directory policy, actual
product-grant and installed-component issuers, native rights, mutual identity
and retirement qualification remain open. Administrative delegation remains
unavailable pending its own admission. Preserve the public redacted status
and argument-free refresh rules, the local-RPC fallback criterion and all
existing Windows execution and release holds.

Chrony 4.9's
[command dispatch](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/cmdmon.c#L1618-L1638)
and [private helper](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/privops.c#L345-L407)
support the separation of monitoring and finite privileged operations.
Its private socket pair is established during helper creation. NevroTick
requires continuous observation of independently activated Windows services.
The Windows authority model and lifetime remain the accepted profile above.

## 7. OD-05 — signing and release ownership

### 7.1 Accepted choices

**Historical 3 November 2026 amendment, Store direction superseded by §7.9:** David asked to maximize MSIX protection, then try
publishing the complete application in Microsoft Store with its services. He will
reconsider delivery after an actual rejection or a concrete technical blocker.
This supersedes the earlier MSI-first direction and the requirement to obtain
Store approval before selecting MSIX for preparation. It does not pre-approve an
unsupported service topology or unsafe lifecycle.

- **Selected preparation target:** one complete hardened MSIX containing the UI,
  network engine, clock broker, narrow lifecycle helper and required payloads;
  direct distribution outside Microsoft Store is selected by §7.9. No split
  MSI-service/MSIX-UI product or external service prerequisite.
- **Security objective:** use the strongest compatible, supported and verified
  controls for each process, including package-content integrity and the
  signer-compatible code-integrity profile in the
  [MSIX plan](plans/windows-msix-store.md#3-package-trust-and-the-privileged-helper).
  A required protection failure must prevent the affected authority/operation;
  no silent disabling, broader service privilege or weakened recovery to make
  packaging or certification succeed.
- **6 November enforcement clarification:** every applicable protection is a
  required final-product obligation, not an optional optimization or an item an
  agent may indefinitely leave as a research candidate. Select supported build
  protections now and implement/qualify role-specific runtime and package
  protections at their existing gates. Missing implementation or native evidence
  means **open work**, not inapplicability or accepted risk. A non-adoption record
  must name the exact role/toolchain/OS/hardware limitation, evidence and owner;
  a weaker release profile or security tradeoff needs David's explicit decision.
  Hardware-conditional enforcement does not silently raise the v3 CPU floor.
  This clarifies the existing objective without enabling incompatible switches,
  adopting an unpinned/nightly compiler or lifting unrelated execution holds.
- **Distribution outcome:** prepare the complete direct MSIX under §7.9.
  Microsoft Store publication, account onboarding, submission and waiting for a
  refusal are no longer part of the plan. David retains release authority;
  direct distribution still requires actual package and application qualification.
- **Signing-service candidate:** SignPath Foundation, if the project qualifies,
  may supply required inner-file signatures for the selected MSIX or signatures
  for a later owner-selected complete MSI. Eligibility and actual format support
  remain open; resolve the outer package and required inner signatures later
  under §7.9, without blocking independent source preparation.
- **Publisher display:** the Foundation's publisher identity is acceptable to David. Exact issued identity and renewal policy still require verification.
- **Human release/signing approver:** **David Osipov**.
- **MSI delivery alternative:** reconsider only after David's later decision.
  The 8 November requirement in §7.7 supersedes the earlier unsigned-MSI/OpenPGP
  exception; preserve legitimate upstream signatures under the current policy.

The [existing W11-W10/W11-W05 task](../tasks/windows11-integration.md#48-owner-selected-hardened-msix--3-november-2026)
owns the preparation and later qualification. The current portable Core priority,
Windows execution stop, separate fuzz no-retry hold, storage pause and UI-M0
deferrals remain. This amendment authorizes source/design preparation; it claims
no working MSIX, native mitigation enforcement, signing or Store acceptance.

Under §7.7, missing signing capability required by the declared profile blocks the
affected release, not source/design preparation; §7.8 permits interim self-signed
MSI without public CA trust. No delivery decision authorizes automatic
publication, removes unrelated gates, approves a paid certificate or turns absent
evidence into a pass. SignPath's acceptance remains external. [S12]

### 7.2 Separate release profiles

The selected direct MSIX profile uses the actual distributed package/catalog,
selected publisher identity and installed component lineage, with the exact
service, mitigation and recovery evidence in
[architecture §19.4](windows-time-architecture.md#194-future-complete-msix-gate)
and [signing §6.1](windows-time-signing-guide.md#61-store-msix-trust-and-publication-boundaries).
Publisher trust is not an arbitrary image allowlist or helper authorization;
Store-dependent policies need requalification for the eventual direct signer.
The current profile additionally requires the per-file signatures in §7.7.
The following table is **historical: the two MSI profiles recorded on 29 October,
with the unsigned-MSI/OpenPGP release permission superseded on 8 November 2026**.
Its key-management and compatibility discussion records the earlier proposal;
it is not an admissible release exception or an instruction to set up that route.

> | Requirement | Preferred Authenticode profile | Initial OpenPGP profile |
> | --- | --- | --- |
> | Installable product | One complete MSI | The same complete-product MSI contract |
> | Artifact authenticity | Qualified payload/package signatures and expected publisher | Detached OpenPGP signature over exact final MSI bytes; trusted full release-key fingerprint |
> | Release manifest | Final hashes, commit/build identity, source and SBOM lineage | Same information, with an OpenPGP-signed manifest binding version and exact artifacts |
> | Windows publisher trust | Verify actual Windows signature/chain/timestamp behavior | Explicitly absent for unsigned owned files; an OpenPGP check does not supply it |
> | Installation compatibility | Test actual protections and policies | Test actual protections and report blocking restrictions honestly |
> | Human release approval | David approves the identified candidate | David approves the identified candidate |
>
> A valid OpenPGP signature proves a relationship between bytes and a key; the expected key/fingerprint must also be authenticated. Select a release key, publication channel, protected signing process, backup, expiry/revocation and rotation policy before release. This document selects no existing personal key and contains no secret material. Agents may prepare candidates and evidence; they do not acquire signing authority by generating an artifact. [S13]
>
> Windows UAC and application control do not treat detached OpenPGP as Authenticode. Unknown unsigned code can be blocked under Smart App Control or deployment policy. Do not promise warning-free installation or universal Windows 11 compatibility, and do not make disabling protections or installing a development root the normal user procedure. [S14, S15]
>
> OpenPGP sidecars and the release manifest are verification material, not additional application packages. The fallback does not introduce an embedded updater or require adding an OpenPGP library to the runtime. Ordinary MSIX deployment has separate signing requirements; Microsoft's unsigned-MSIX facility is for testing, so it is not the broad-distribution fallback. [S16]

### 7.3 Required follow-through before using the fallback

**Historical follow-through, superseded 8 November 2026:** the requirements below
were attached to the former unsigned-MSI/OpenPGP permission. They preserve its
original limits but cannot authorize a release now. Current work follows §7.7
and R-06's native signing qualification, without substituting detached signatures.

> Keep CHECK-18's Authenticode result **not qualified**. Add separately identified OpenPGP-profile evidence: expected key, valid and modified MSI controls, wrong signer, mismatched manifest/version, exact payload inventory, and complete lifecycle observations under the declared Windows protection configurations. Do not mark skipped Windows-signature tests as passed.
>
> Review every place that currently assumes a signed helper/payload. Establish how an approved package reaches protected installed paths, how ordinary users are prevented from substituting the helper or DLLs, how callers/endpoints are authenticated, and how maintenance validates its inputs and artifact lineage. A hash stored beside an attacker-writable executable is insufficient. Do not replace a signature check with unconditional acceptance. R-06 must produce the branch-specific integrity/identity design before this release route is qualified.
>
> All licence/source obligations, runtime hardening, privileged-boundary checks and relevant feature gates remain. Later migration to Authenticode must preserve one-product upgrade identity and reject unsupported rollback or silent reversion to a weaker release policy.

### 7.4 Release operations and proposed stable support — 4 November 2026

The owner requested research and integration of the missing stable-release
support and bad-release recovery procedures. The resulting
[release policy](release-policy.md) is the operational owner for support records,
backports, promotion, containment, corrective packages and publishing-authority
recovery. It now follows §7.9's complete direct MSIX and David's publishing
and exact-candidate authority; Store account/submission work is superseded.

**Proposed, not yet approved:** the latest explicitly designated, qualified,
non-withdrawn stable release is the normal maintenance target, with a recorded
transition for users still served its predecessor. No stable release, LTS term,
parallel backport promise, fixed response/remediation deadline or backup release
approver is established. Use the existing decision-card process before the first
stable commitment to settle the actual support matrix, capacity, communication
and rollout criteria. Silence or completion of this research is not approval.

The [existing W11 task](../tasks/windows11-integration.md#421-release-operations-integration--4-november-2026)
routes the remaining OPEN-11/14 operational decisions and rehearsals to
W11-W10, with W11-W05 for ownership and mandatory-state recovery. The procedure
does not close OPEN-3/12/14's provisioning/removal gaps. Account recovery,
distribution containment and installed-device recovery require distinct
evidence; an authentic malicious package from compromised publication authority
has no established independent on-device rejection guarantee. Preserve the
existing THR-15 risk decision and current execution dispositions.

### 7.5 Optional enhanced build provenance — 4 November 2026

**Accepted owner instruction:** record the research on proving a release's
connection to the repository, but do not make that additional assurance a
mandatory release blocker. The [focused provenance record](plans/release-provenance.md)
retains the evidence, limitations and possible later experiment.

GitHub/Sigstore artifact attestations, an independently reproduced Windows
build, and a public source-to-distributed-artifact verification bundle are **optional**.
Their absence alone does not block a release, P6/P7 closure, direct MSIX preparation
or the current Core work. Do not import them as mandatory work through a task
index, CHECK mapping or the release-policy qualification matrix. A later
decision to require them must explicitly amend this instruction.

Existing source/build/artifact custody, corresponding-source and licence
obligations, required SBOM/payload reconciliation, package trust and tamper
checks, installed-product identity, lifecycle and native qualification remain
under their existing owners. Reproducible generation of admitted public data
is likewise distinct from an independent bit-for-bit rebuild of the complete
application. An optional experiment's absence or lack of reproducibility is
not itself a release blocker; a discovered failure of an existing mandatory
integrity or security requirement still follows that requirement.

No complete reproducible release or source-to-delivered-byte proof is claimed.
Neither signing, attestation nor matching rebuilds prove that approved source,
dependencies or build infrastructure contain no malicious behavior.

### 7.6 Extensive, correct product and package metadata — 5 November 2026

David requires the maximum useful, correct metadata whether the selected
delivery is MSIX or a later MSI route. The
[metadata contract](plans/windows-package-metadata.md) maps executable resources,
installer/package and installed-app information, historical Store fields, localization,
versions and source-of-value rules. Populate applicable supported fields and
record justified absence; do not invent identities, support contacts or shipped
capabilities, or enable package behavior merely to fill optional fields.

W11-W10/P6 own the shared record, generated outputs and actual artifact/readback
checks under existing CHECK-18/20/23/26/27. The field/generation design is source
preparation, not implemented metadata or a qualified package. The selected
complete-MSIX direction, possible later MSI reconsideration, Core priority and
execution holds remain; enhanced public build provenance stays optional under
§7.5.

### 7.7 Sign every supported shipped artifact — 8 November 2026

**Accepted owner instruction:** sign the installer itself and all binaries
inside, then extend that requirement to every shipped file that supports an
appropriate signature, including nonbinary files. This is a final-product
obligation for the selected complete direct MSIX and any later selected MSI;
it is not a statement that the current repository already produces signed files.

- Maintain one complete shipping inventory. Every supported signable artifact
  must have its own verified format-appropriate signature, in addition to its
  enclosing package's authentication. Include every PE by actual format, nested
  and third-party binaries, and admitted script or other signable formats if
  shipped. The [signing guide's inventory contract](windows-time-signing-guide.md#41-required-signatures-for-the-shipped-inventory)
  owns the format matrix, verification receipt and order of operations.
- Preserve acceptable signatures from approved upstream publishers. Do not
  silently replace them, attribute upstream code to NevroTick or sign unknown
  content merely to satisfy coverage. Resolve any unsigned third-party component
  through the approved provenance/licence/provider process before it can ship.
- Remaining data must be authenticated by the signed complete package and bound
  to its approved inventory. Do not invent a new JSON/XML envelope, script host
  or verifier merely because an arbitrary-byte signing tool exists. Assess the
  real format and its admitted consumer; provider/key unavailability is open
  signing work, not a reason to call a supported format inapplicable.
- Package/catalog trust and individual signatures require separate
  evidence. Qualify the actual directly distributed artifact and preservation of
  required inner signatures through packaging and delivery. Missing signatures, unsupported
  signing capability required by the declared profile or incompatible transformation block release
  pending resolution; there is no catalog-only exemption for signable files.
- The former unsigned-MSI plus OpenPGP release permission in §§7.1–7.3 is
  superseded. Ordinary users must not perform detached-signature verification as
  a substitute for native installer/payload trust. Optional enhanced provenance
  remains optional under §7.5; it is not expanded by this instruction.

[Architecture §19.7](windows-time-architecture.md#197-signatures-for-the-complete-shipped-inventory)
owns technical acceptance; W11-W10/S6.4 and P6 reuse CHECK-18/23/26, with CHECK-25/27
only for reached consumers/native verification. Finish metadata before signing,
sign and verify from inner artifacts outward, and preserve approved final bytes.
Signature presence does not establish automatic runtime enforcement or benign
code; package integrity, process/loader admission and the padding/content-trust
rules remain independent obligations.

The direct MSIX direction in §7.9, Foundation publisher-display acceptance, David's
human signing/release authority, Core priority and existing execution holds
remain. This records no provider selection, paid certificate, account action,
production signing, Store submission or completed native result.

### 7.8 SignPath and interim self-signed MSI — 8 November 2026

**Direct owner clarification:** David reports that he currently has no personal
publicly trusted code-signing certificate. For MSI, the available approaches he
intends to use are SignPath Foundation, subject to acceptance, or his own generated
certificate; he prefers a self-signed artifact to an unsigned one. Record this as
an accepted interim signing option, not proof of an existing key or provider access.

For a later selected MSI release, an owner-controlled self-signed certificate
may sign the complete installer and the required owned payloads. This permission
is not confined to laboratory builds. Lack of a publicly trusted certificate
alone does not block that explicitly declared interim profile. It does not waive
§7.7's full supported signature coverage, approved upstream signatures, protected
release approval or the other applicable product/channel gates.

Self-signed Authenticode supplies checkable integrity and signer continuity only
relative to an independently approved key. It supplies no public CA validation
of David's identity, automatic Windows publisher trust or promise of warning-free
installation. Keep signature/key verification, the expected untrusted-chain
result on an unchanged clean machine and actual installation/runtime behavior
separate. Do not turn an arbitrary trust failure into a successful verification.
Use [signing guide §7.1](windows-time-signing-guide.md#71-interim-self-signed-msi-profile)
for the bounded evidence and transition procedure.

SignPath remains the intended public-trust option if the provider admits this
project and artifact graph; its Foundation certificate identifies the Foundation,
not a newly acquired personal certificate. Preserve its provenance and upstream
restrictions. The self-signed option does not satisfy Store MSI/EXE CA-chain
requirements or automatically provide trusted sideloaded MSIX/CIG admission.
It permits no customer certificate-store installation, disabled OS protection,
manual detached-verification requirement or unconditional helper/loader acceptance.

At that 8 November checkpoint, complete Store MSIX remained selected; §7.9 now
selects direct MSIX distribution. This earlier signing clarification
does not itself switch to MSI or authorize a release. David retains exact-candidate
approval. No paid certificate, provider application, key generation/export,
signing operation, upload or native execution is performed or authorized by this
documentation update. W11-W10/S6.4 and R-06 retain the concrete qualification work.

### 7.9 Direct MSIX distribution; Microsoft Store rejected — 21 November 2026

**Accepted direct owner instruction, 21 November 2026, Asia/Tbilisi:** NevroTick
will not be published in Microsoft Store. David rejects the Store publisher
agreement's broad duty to defend and indemnify Microsoft and other covered
parties, and considers it an unacceptable publication condition. The cited
provision is [App Developer Agreement v8.11, §10(c)](https://cdn-dynmedia-1.microsoft.com/is/content/microsoftcorp/microsoft/store/documents/legal/ada/fy26/MS.Store.ADAv8.11.US.EN.pdf),
effective 17 April 2026. This records the owner's decision; it does not claim a
court ruling, automatic GPL incompatibility or universal unenforceability.

**Selected route:** one complete hardened MSIX containing the UI, engine, broker,
helper and required payloads, distributed directly outside the Store. Microsoft
documents [direct MSIX distribution](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/choose-distribution-path).
Keep the existing complete-product boundary; no automatic MSI fallback, split
installer, external service prerequisite or broader service privileges.

**Superseded:** the 3 November Store attempt, refusal-before-reconsideration,
Partner Center onboarding/production identity, Store listing/submission,
`msstore`-first WinGet route, and Store-delivered artifact requirements. Retain
useful dated research and receipts as historical evidence. Store-specific fields
or checks still present in metadata/tooling are legacy consumers to reconcile,
not prerequisites for the selected release. Do not invent a Store identity to
satisfy them. No Store account, application, agreement acceptance or upload is
part of the approved distribution work.

**Signing deferred:** David will address signing and certificate trust later.
Continue permitted development, resource compilation and MSIX authoring; do not
make choosing a signer, buying a certificate or obtaining provider acceptance a
prerequisite for that independent work. This changes scheduling, not §7.7's
signing scope or required trust/native evidence before an actual public release.
It approves no unsigned public MSIX, customer certificate import, disabled
protection or fabricated trust result. No signer, key, hosting endpoint or update
service is selected by this decision. §7.8's interim MSI permission does not
automatically qualify MSIX installation.

**Qualification ownership:** W11-W10/P6/P7 and W11-W05 retain exact distributed
bytes, full dependency/resource/licence inventory, installed identity, service
provisioning/removal/recovery and per-role mitigation checks. Reassess the
Store-dependent code-integrity assumptions against the eventual signer and
actual loaded images; a generic trusted signature does not establish Store
signing. Custom-capability requirements, including the proposed machine-scope
event provider, can still apply outside the Store and remain unresolved. Preserve
the strongest supported compatible protections; record concrete incompatibility
instead of silently weakening the policy. WGT-0 remains before V1 with a
non-Store source and identity to qualify. Optional enhanced provenance stays
optional and follows the actual direct-distribution artifacts.

**Licence boundary:** refusing the Store agreement does not waive the independent
terms for SDK tools, generated code, Microsoft runtime inputs or a later signing
provider. This decision accepts none of those agreements and changes no existing
source or asset licence. It establishes no installable package, native pass or
release approval and leaves unrelated execution holds intact.

### 7.10 TUF-authenticated direct-MSIX updater — 25 November 2026

**Accepted owner instruction, 25 November 2026, Asia/Tbilisi:** David approved
the independently reviewed TUF-authenticated complete-MSIX updater design and
requested its integration into repository documents/tasks, with one UX change:
when a user checks and an eligible update exists, ask whether to update now;
Yes must carry the operation through download, verification and installation.

**Accepted first scope:** About → **Check for updates** → verified eligible
release → **Update now / Later**. The offer identifies installed and target
versions, authenticated package size, relevant network-cost/policy implications,
expected interruption and applicable elevation/restart consequences. Yes grants
bounded intent for that exact release, then code downloads, verifies and installs
without another ordinary Download or Install-now decision. Later starts no
package transfer or maintenance. Required Windows/UAC consent remains; new
target bytes/version, materially changed terms or invalidated/expired intent
require a fresh offer. Cancellation withdraws future-effect permission while
already admitted native work retains its completion/recovery owner.

Use one stable channel and complete packages. The ordinary worker owns retrieval
and preview; the existing narrow privileged maintenance owner independently
verifies raw metadata, protected machine history, time evidence, application
policy, complete final bytes and Windows identity/signatures before installation.
The UI's Yes or worker's verified type is not installation authority. No new
resident privileged updater, clock-broker download/install verb, split-component
update, automatic startup check or background installation is selected.

**Signing clarification:** David's suggestion of a PGP key expresses the need
for authenticated packages, not selection or creation of a particular key.
Use TUF release-signing roles plus independent Windows-compatible package and
supported per-file signatures under §7.7. OpenPGP cannot replace MSIX publisher
trust or the TUF freshness/rotation/rollback contract; no detached-signature user
step or unsigned fallback is adopted. Separate 2-of-3 root and targets custody
remains the recommended initial profile to qualify; exact keys, algorithm,
provider, renewal durations and target-device trust remain unresolved. No key
generation, signing, certificate-store change or hosting operation occurred here.

**Delivery design:** use David's `david-osipov.vision` domain with a proposed R2
custom-domain metadata/artifact endpoint and GitHub immutable-release mirror of
identical final bytes. DNSSEC is owner-reported configuration, not an independently
audited release-authentication result. Hosts and transport do not authorize a
release; actual endpoint configuration, publication and account/key operations
remain separate work under David's release authority.

**Non-negotiable implementation joins:** qualify both (a) independent update-time
evidence, exact per-process client/crypto/runtime graph and durable machine trust,
and (b) supported Windows staging/registration/provisioning plus recovery invocable
after old-helper termination, failed successor, reboot and no-login operation,
before enabling live Apply. TUF's time input does not establish Windows PKI
behavior under a wrong clock. Preserve accepted metadata history, separately
commit installed identity/security floors, and never refund clock authority.
Ordinary repair/Reset/reinstall cannot reset established trust; full removal and
reenrollment need an explicit protected-state retention/decommission policy.

WinGet remains required before V1. Direct administrative installation, WinGet,
enterprise deployment and repair are separate authority routes, never automatic
fallbacks after TUF rejection. An admitted management policy determines exclusive
external management; installation-origin guesses do not. Prefer forward corrective
releases; no generic downgrade, weaker verification or remote runtime kill switch.

**Ownership/evidence:** [architecture §19.8](windows-time-architecture.md#198-tuf-authenticated-direct-msix-updater)
owns the contract; [the assessment's current disposition](windows-time-update-assessment.md#12-adopted-direct-msix-updater--25-november-2026)
retains research and open choices. [W11-W10/W11-W05 §4.40](../tasks/windows11-integration.md#440-tuf-authenticated-updater-integration--25-november-2026)
owns phased work within P5/P6/P7, with ST-W03/time/security/release owners and
the [GUI handoff](../tasks/slint-gui-handoff.md#manual-updater-contract-and-acceptance--25-november-2026).
Restore D2 before live UI integration and D1/D3 at their existing triggers.
Keep current Core priority, scoped native/fuzz/storage holds and post-V1 formal
deferral. Adoption supersedes current 'TUF/updater unadopted' routing, while dated
research remains historical. It proves no implementation, executed updater test,
Windows qualification, provider acceptance or release readiness.

### 7.11 W32Time handover and Windows Sandbox proof — 29 November 2026

**Accepted owner instruction, 29 November 2026, Asia/Tbilisi:** David requires
Windows Time (service name **W32Time**) to be properly turned off before normal
startup of NevroTick's synchronization services. He accepts the MSIX-first
feasibility direction and selects **Windows Sandbox as the next proof
environment**. This is an accepted requirement and validation plan; successful
provisioning, surviving recovery and production qualification remain unproved.

The existing elevated lifecycle helper owns the handover. Preserve the actual
prior W32Time configuration/running state and current policy/ownership in the
protected journal, establish pre-start service isolation, and arm usable
independent recovery before changing W32Time. Disable its startup and stop any
running instance; require fresh readbacks of **SERVICE_DISABLED** and
**SERVICE_STOPPED** before normal product-service startup and active
synchronization. A stop request, timeout, pending state or disabled-but-running
service is not completion. Failure blocks normal startup; recover partial
changes only under current ownership, without overwriting later administrator
or Group Policy choices. The helper remains usable for provisioning/recovery;
observation-only qualification grants no clock ownership. Update handoff keeps
one current controller and does not reenable W32Time between generations or
recapture the already-disabled takeover state as the original baseline.

Assess one joined profile under W11-W05/W11-W10: supported pre-start provisioner
plus retained compatible trusted complete-package code, protected machine state,
current recovery authority and independent invocation of the existing helper.
A native persisted main-package dependency and hardened Windows task are the
candidate to qualify, not an already supported production mechanism. The Broker
retains its narrow clock role; it receives no general SCM/configuration or
privileged helper-launch authority. Exact principals, rights, activation,
version handoff and finite retirement still need evidence and any material
remaining decision under NV-DEC-001. Complete direct MSIX remains selected;
MSI is an explicit later alternative if the supported composition fails.

Use the [MSIX proof plan](plans/windows-msix-store.md#78-owner-selected-sandbox-proof--29-november-2026)
and [Windows task §4.44](../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026).
Start with inert isolation/removal cases, then qualify the bounded guest-only
W32Time handover/restoration on an admitted candidate. Include failed startup,
helper death, stopped-service removal, failed successor and interrupted recovery.
Observe restoration and retirement before disposing of the guest. Export actual
results; a plan, successful deployment or guest destruction is not a recovery
pass. Sandbox evidence covers its recorded profile; unsupported no-login,
multi-user, physical-clock or Server claims remain for an appropriate disposable
Windows environment. Existing unrelated execution holds and host protections
remain; this documentation change performs no Windows operation. OPEN-3/12/14
remain open until their joined evidence exists.

### 7.12 Tough verification-time patch — 29 November 2026

**Accepted owner instruction, 29 November 2026, Asia/Tbilisi:** after identifying
Tough as an alternative to the beta `rust-tuf` client, David requires a narrow
patch for the updater's independent verification-time requirement. Prepare the
[source-only patch bundle](../tools/tough-clock-patch/README.md) against Tough
**0.24.0**, upstream commit
[`98d8eb8b2ce63515d9b4981c938ef6453c5b5771`](https://github.com/awslabs/tough/tree/98d8eb8b2ce63515d9b4981c938ef6453c5b5771).
This selects the patch direction, not production dependency admission or a
qualified updater.

The additive `RepositoryLoader::verification_time(jiff::Timestamp)` accepts one
immutable caller-supplied point for a verification workflow, retained for target
reads. Without it, Tough retains its system-clock/persisted-high-water path.
With it, the workflow does not read, compare, overwrite or clear
`latest_known_time.json`. Preserve signature and version checks, protocol-ordered
metadata persistence, sequential root rotation and full-stream target validation.
Correct the existing metadata-expiry equality inconsistency to require strict
`verification_time < expires` in both modes; `ExpirationEnforcement::Safe`
remains the default. Do not disable expiry or reset established trust.

[Architecture §19.8.3](windows-time-architecture.md#1983-trustworthy-time-and-client-admission)
owns the caller's time evidence and separate finite effect-admission lease.
For an admitted current interval `[L,U]`, pass `U` at workflow start. A newly
qualified narrower interval may have `U₂ < U₁`; its upper bound is not a saved
historical lower floor. Invalidating evidence, suspend or excessive duration
requires a fresh workflow. Supplying a timestamp authenticates no UTC source and
changes neither Windows time nor Windows certificate/deployment policy.

Keep the pinned patch, upstream notices, regression source and actual check
status in the bundle. Rust compilation and test execution remain outstanding;
source inspection and patch-application checks are narrower evidence. The
mandatory Tokio/AWS-LC/Rustls graph, protected state and locking, publisher/client
interoperability, independent maintenance UTC issuer, Windows trust and surviving
deployment/recovery still need their existing qualification. No specific
Roughtime maintenance-source profile is adopted here. Item 7 is partially decided;
current Core/Engine priority and execution holds remain.

### 7.13 Bounded updater Tokio qualification — 22 December 2026

David selected **Allow a narrowly scoped, on-demand Tokio runtime in the two
updater roles** after reviewing the C288 candidate graph. This amends the
Engine-only runtime restriction in DEC-19 for the ordinary update retrieval
and preview worker and the existing independent privileged maintenance
verifier. The Engine runtime profile remains separately owned.

Use [C288](../tasks/development-backlog.md#c288-complete-the-default-tough-client-regression-and-lint-scope--22-december-2026)
as the isolated Tough candidate evidence. Its default-feature normal/build
Windows graph requires Tokio 1.52.3 with `rt`, `fs`, `io-util`, `sync` and
`time`, alongside its other resolved features and AWS-LC/Rustls dependencies.
Qualify an on-demand current-thread runtime candidate with one original work
owner and finite per-operation and retirement bounds in each updater role.
Determine the exact product dependency versions and features at admission.
The UI, clock Broker, pure Core and unrelated administrative operations
retain their existing runtime boundaries. No new resident privileged updater
service is selected.

The ordinary worker retains retrieval and preview. The privileged maintenance
owner independently admits bounded local metadata and actual package bytes
from its protected state, under current time, identity, policy and effect
guards. The runtime qualification direction supplies no privileged network
or deployment authority. It imposes no exception to dependency cooldown,
exact linked-distribution licensing and metadata crypto/TLS admission, or
the independent maintenance UTC, protected storage, Windows lifecycle,
recovery, coverage, mutation and final-release requirements. Product graph
admission and live Apply remain open under their existing owners.

### 7.14 GPL-2.0-only updater code and compatible crypto — 22 December 2026

David selected **Keep new updater code GPL-2.0-only and require a compatible
client/crypto graph before linking**. This covers the ordinary retrieval and
preview worker and the independent maintenance verifier. The original GUI's
existing licence grant is unchanged. Apply the decision to the actual linked
components, including shared Windows crates and native dependencies.

The isolated C288 Tough graph contains mandatory AWS-LC-sys 0.41.0, whose
published licence expression includes required Apache-2.0 terms. Under the
existing GPL-2.0-only compatibility policy, hold that graph before product
linkage. Retain the qualified isolated time patch and the §7.13 runtime
direction. Qualify a compatible maintained client and crypto-provider graph,
including the supported metadata signature schemes, canonical representation,
hashing and publisher interoperability. No licence change, cryptographic
reimplementation or relaxation of metadata trust, expiry, state, native or
release admission follows from this decision.

## 8. OD-06 — future research and decision queue

The [research handoff](nevrotick-research-handoff.md) is the bounded assignment for another AI. It separates protocol/platform findings from choices that require David and from provider decisions nobody on the project can grant.

Priority order:

1. Confirm selected-source licence obligations and an admissible crypto/native graph before port/dependency commitments.
2. Resolve the Pool/NTS default interaction and provider permission before shipping defaults.
3. Prove era-aware authenticated recovery and propose conservative plain-NTP limits before clock actuation.
4. Prepare the owner-selected complete hardened MSIX for direct distribution
   with services through OD-05 §7.9 and the existing W11 task. Qualify supported
   provisioning, recovery, installed trust and per-process protections. Resolve
   production signing for every supported shipped format under OD-05 §7.7,
   at the later signing checkpoint, including SignPath eligibility if pursued.
   Signing resolution does not block independent MSIX source preparation.
5. Continue the existing native account/IPC/clock/lifecycle/resource investigations at their phase gates. Bring concrete exceptions rather than a speculative list of approvals.

The proprietary-artwork/free-signing question is **unresolved**. This work neither concludes SignPath rejects the project nor changes the brand licence. Research and any later authorized provider clarification must answer it.

The [30 October contract assessment](supporting-reviews/architecture-contract-review.md)
adds specificity to that queue, without recording new owner approvals. OPEN-5
needs the measured legitimate-drift versus residual compromised-engine authority
tradeoff (100 ppm integrates to 8.64 seconds/day), durable settlement and boot
semantics. OPEN-5/6 retain production quorum/freshness and floor-supersession
authority; OPEN-8 retains association/full-authentication lifetime and trust-change
policy; OPEN-11/14 retain signing key policy, wrong-clock recovery and maintenance
qualification. Prepare a decision card when evidence makes the dependent choice
ready. No TTL, additional reset power, wider correction budget or weaker trust
rule is approved by this review; unaffected implementation continues.

## 9. Integration and evidence

The maintained architecture integrates these instructions into requirements, decisions, large-error policy, packaging/release branches, relevant checks and the OPEN register. The feature/signing/hardening guides and diagram companion are aligned. Start from `AGENTS.md`, the root README or `docs/README.md`; the semantic context registry also lists this record and the research assignment. Existing numbering, earlier review history, UI-M0, independent upstream-verification policy and subsequent tooling/dependency updates are preserved.

Checks for this amendment concern document consistency, preserved concurrent changes, source/diagram/link identity and independent review of the documentation candidate. No NTP/NTS server was load-tested, application compiled, Windows clock changed, installer run, certificate obtained, release key generated, or software signed as evidence for these decisions.

## 10. Primary references

References were inspected on 29 October 2026. Mutable provider policies must be rechecked before release. User instructions are the authority for owner choices; these sources support technical/legal facts and identify research leads.

- **S1:** [Chrony selection source, selected 4.9 pin](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/sources.c).
- **S2:** [GNU FAQ: translating code](https://www.gnu.org/licenses/gpl-faq.en.html#TranslateCode); [GNU licence compatibility](https://www.gnu.org/licenses/license-list.html#GPLv3).
- **S3:** [Chrony 4.9 configuration manual](https://chrony-project.org/doc/4.9/chrony.conf.html); [pinned configuration defaults](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/conf.c).
- **S4:** [Chrony FAQ](https://chrony-project.org/faq.html).
- **S5:** [NTPsec ntpd manual](https://docs.ntpsec.org/latest/ntpd.html).
- **S6:** [NTPsec loop filter at 61eaa902b90e374698c1b4e380b0f27ed6632c65](https://github.com/ntpsec/ntpsec/blob/61eaa902b90e374698c1b4e380b0f27ed6632c65/ntpd/ntp_loopfilter.c).
- **S7:** [RFC 5905, date formats and timestamp arithmetic](https://www.rfc-editor.org/rfc/rfc5905.html#section-6).
- **S8:** [Chrony selected-era configuration](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/configure); [timestamp conversion](https://github.com/mlichvar/chrony/blob/8df4f1263e206585e6c4e61352d042c2dd12916a/util.c).
- **S9:** [RFC 8915, especially security considerations](https://www.rfc-editor.org/rfc/rfc8915.html#section-8).
- **S10:** [NTP Pool authentication](https://news.ntppool.org/docs/authentication/).
- **S11:** [NTP Pool vendor policy](https://www.ntppool.org/vendors.html).
- **S12:** [SignPath Foundation terms, currently labelled Draft](https://signpath.org/terms.html).
- **S13:** [GnuPG signature/fingerprint verification](https://gnupg.org/download/integrity_check.html).
- **S14:** [Microsoft UAC behavior](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works).
- **S15:** [Microsoft Smart App Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview).
- **S16:** [Microsoft unsigned MSIX testing feature](https://learn.microsoft.com/en-us/windows/msix/package/unsigned-package).
- **S17:** [RFC 8633, source count and diversity](https://www.rfc-editor.org/rfc/rfc8633.html#section-3.2).
- **S18:** [User-supplied NTS directory](https://github.com/jauderho/nts-servers); see the research brief for its inspected revision and operator evidence.

## 11. OD-07 — x64 baseline and runtime optimization

**Owner/date:** David Osipov, 30 October 2026, Asia/Tbilisi. David requested
compilation for v2 with dynamic higher-level optimizations, then instructed agents
to document the research and adjust the current documents and plan because this
optimization is required. During documentation, David revised the selected
baseline to v3. This records the final instruction without another approval round. It establishes a required workstream, not an observed performance result.

**Decision and alternatives:** Require `x86-64-v3` as the minimum for the
Windows x64 product and retain ahead-of-time, runtime-selected specialized functions.
**6 November implementation correction:** David explicitly instructed agents to
install the already selected v3 minimum and resolve contradictory build/security
policy. `.cargo/config.toml`, the exact checker and independent controls now
select `target-cpu=x86-64-v3`; generic x86-64 is no longer the product build floor.
Missing native qualification cannot justify reverting that decision or deferring
the configuration indefinitely. Globally compiling for v4 would exclude
the supported v3 baseline machines. Do not use `target-cpu=native` for distributed
artifacts. Additional v4 capabilities authorize only functions whose full enabled feature
set is available; CPU capability alone does not establish a speed benefit.

**Evidence and limits:** The [research report](supporting-reviews/x86-runtime-optimization.md)
records primary Rust and processor-level sources, the pinned compiler's feature
queries and limitations. There are no new native Windows compatibility or
performance results. The decision does not admit an unreviewed dependency,
unsafe numerical shortcut, weaker mitigation, new floating-point environment or
crypto provider. AES acceleration remains a separate per-feature provider choice.

**Implementation/validation:** The build owner maintains v3 and the complete
hardening vector as one exact configuration contract; each measured kernel owner and an
independent reviewer qualify the dispatch, fallback and mathematical contract.
The package owner proves that a baseline-compatible prerequisite check rejects
unsupported CPU/OS/guest combinations before any v3 payload is started. Preserve one complete
package and existing process/privilege boundaries. Qualification must cover actual
supported CPU/OS/VM rows, masked/disabled vector support, numerical and rejection
parity, latency/resources/artifact size and existing CHECK-19/20/21/25/26 gates.

Use [hardening §6.7](windows-time-development-hardening.md#67-v3-baseline-and-runtime-cpu-dispatch)
and the [execution workstream](plans/development-plan.md#81-x64-baseline-and-runtime-optimization-workstream).
Independent pure work, including the current S1.3 fixture, can continue. Revisit
only for incompatible supported-machine evidence or a material measured tradeoff;
do not silently replace this decision with a wider CPU requirement.

## 12. OD-08 — system-wide Windows DNS and DNSSEC

**Owner/date:** David Osipov, 2 November 2026, Asia/Tbilisi. David explicitly
clarified that the planned DNS feature is a DNS answering service for the whole
computer and its programs, rather than a resolver used only by NevroTick's own
components. In the preceding feature discussion he required DNSSEC with hardware
acceleration and multiple CPU cores. He requested a detailed English record of
the adaptive-cache design in the repository with a roadmap link.

**Accepted direction:** deliver future Windows-wide DNS service with the existing
DoQ-only upstream and leaf/intermediate certificate-pinning direction. Qualify
hardware-accelerated validation and bounded parallel work on the actual supported
CPU/OS/provider graph. This does not select a backend, worker count, numerical
speedup or a broader CPU minimum than OD-07.

**Scope and evidence:** all applications are intended consumers. Actual routing
through Windows, VPN/enterprise namespaces and independent application DNS paths
requires qualification; the owner clarification is not proof of universal
interception. Local UDP/TCP loopback ingress is a proposed integration hop and
does not authorize plaintext upstream fallback. Android-wide DNS integration
remains separate from the accepted Windows scope and needs its own evidence.

**Detailed proposal:** [System-wide Windows DNS and adaptive cache](plans/system-dns-cache-design.md)
owns the proposed demand aggregates, decay, hot/warm/cold/frozen classes,
optional seasonal heatmap, useful-refresh accounting, encrypted statistics,
privacy controls, resource limits and staged acceptance. The request to record
these ideas does not approve unmeasured thresholds, retention periods, storage
identity, cryptographic provider or default-on autonomous refresh. Use OD-04 for
material dependent choices when evidence makes them concrete.

**Delivery:** the [roadmap DNS workstream](../ROADMAP.md#5-planned-dns-over-quic-and-certificate-pinning)
links this plan. The current Windows time-client execution plan, UI-M0 limits,
existing privilege boundaries retain their authority. The post-V1 order starts
with NTS-SRV-0, then MATH-0, TRUST-0, MT-0, CLK-0 and KHR-0 under
[OD-16 §20.4](#204-nts-pool-srv-first--29-november-2026),
[OD-20](#24-od-20--supplementary-certificate-distrust-after-v1)
and [OD-21](#25-od-21--restricted-local-clock-changing-permissions). No DNS implementation, host configuration change, benchmark, native
Windows result or new release qualification is established by this amendment.

## 13. OD-09 — leap policy and silent servers

**Direct owner instruction, 4 November 2026:** after requesting verification of
the Habr leap-file article, David requested several research agents, specifically
one using GitHub MCP and one using Windows Learn MCP. The required outcome is a
clear, checked decision for NevroTick that works with servers which do not
announce leap seconds, followed by integration into all affected repository
documents. This delegates selection of a concrete design within the existing
trust/correction boundaries; it does not record a verbatim owner choice of an API.

**Selected engineering resolution:** [architecture §10.5](windows-time-architecture.md#105-leap-seconds-and-time-scales)
and [NV-LP-001](plans/leap-second-policy.md) require reviewed release-bundled
history plus separately effective UTC rules; ordinary admission of silent LI=0
sources with established unsmeared-UTC provenance; no dynamic LI-vote event
authority; Windows as sole explicit-event executor; bounded protection of
ambiguous intervals followed by fresh-quorum measured-residual recovery.
Future-calendar expiry retains history and permits ordinary event-free tracking
with a visible qualifier. The continuous-UTC rule effective 20 May 2027 comes
from the cited CGPM resolution, not from a guessed text-file expiry.

The release uses its existing authenticated complete-package channel for immutable
calendar/rule data. No new downloader, trust root, global Windows leap setting,
undocumented event setter, synthetic ±1-second operation or correction-budget
exception is selected. Default process compatibility presentation is the v1
qualification target; presentation is distinct from global event ownership.

**Evidence and limits:** the focused plan pins primary sources and GitHub
implementation comparisons. Microsoft Learn MCP was used for the OS research.
Source inspection establishes documented mechanisms; it does not establish their
behavior in NevroTick on a supported Windows build. Exact UTC during a leap needs
native event-knowledge/behavior evidence; otherwise the selected contract is
visible uncertainty and qualified later convergence. OPEN-7 remains open for
that evidence and finite bounds. The current Core priority and Windows/fuzz/storage
holds, UI-M0 deferrals, source minima and ordinary broker authority remain.

The [S1.4 task](../tasks/s1.4-leap-policy.md) records implementation owners,
independent cases, review and publication verification. Revisit the policy if
the authoritative UTC rule changes, a supported Windows contract contradicts
the selected mapping/ownership design, or a proposed stronger event-time promise
requires new mechanisms or authority. Routine work under this selected contract
needs no repeated design permission; material exceptions still follow OD-04.

## 14. OD-10 — mandatory mathematical proofs

**Current disposition:** the [6 November first-release deferral](#141-first-release-deferral--6-november-2026) supersedes the proof-first execution and acceptance requirements below. The 5 November instruction and receipts are retained as historical policy.

**Direct owner instruction, 5 November 2026:** David stated that formal proofs
are now mandatory, supplied the source-bound rounding/era proof handoff and
instructed the main development agent to synchronize the repository and continue.
This supersedes earlier guidance that treated whole-domain mathematical proofs
as optional assurance. It does not select a new compiler or verifier, or weaken
the admitted execution controls.

**Required outcome:** product mathematical algorithms need machine-checked
proofs tied to their actual executable source and declared admitted domains.
The contract includes required success, rejection/error classification, exact
units, machine representability and the declared rounding/error bounds; include
state preservation, termination and bounded work where applicable. Inventory
assumptions, omitted constructors/callees and source correspondence explicitly.
Behavioral examples, a standalone tool control, a proof of a separate model or
an always-error-compatible postcondition cannot close that requirement.

The existing S1.1 domain, S1.4 leap and S1.2/S1.3 Core owners retain their proof
obligations under CHECK-7/8/25. The
[S1.1 continuation](../tasks/s1.1-time-domain.md#mandatory-proof-continuation-and-remote-integration--5-november-2026)
owns the initial rounding/era campaign and outstanding inventory. A completed
bounded theorem closes only its declared scope; other mathematical obligations
remain open before their owners' acceptance. Runtime validation, independent
tests, coverage/mutation, security, native Windows and final-package evidence
remain separately required. No protected host execution is authorized here.

The choice and admission of additional proof tools remains evidence-led. This
requirement is distinct from optional enhanced release/build provenance in
OD-05 §7.5, and grants no publication or release approval.

**Conditional tool direction, 5 November 2026:** David asked to use Verus if it
is better and to document justified work in the plan, backlog, tasks and relevant
docs. The [bounded Core addition pilot](../tasks/s1.3-source-selection-readiness.md#verus-addition-pilot--5-november-2026)
records the current evidence-led evaluation, finite gates and acceptance.
This instruction preserves the source-bound proof requirement and conditional
adoption: a justified pilot is not demonstrated superiority, general verifier
selection or a weaker mathematical acceptance rule.

### 14.1 First-release deferral — 6 November 2026

**Explicit owner instruction:** David directed the agent to finalize, commit and
push the current work, defer formal proofs until after the first released
software version (V1), document the decision, adjust the existing tasks and
continue product development. This amends OD-10's 5 November proof-first policy;
formal proof completion is no longer a V1 prerequisite, acceptance blocker or
release gate. The whole-product objective continues.

**Owner-reported rationale:** this proof work took more than one day without a
new demonstrated product mathematical defect. This is the owner's account of
this work, not a measured assurance claim or a claim that the product has no
software defects. Deliberately injected semantic mutants and defects in proof
tooling or harnesses remain distinct from demonstrated product defects.

**Current execution:** defer formal compiler/solver/proof jobs, proof authoring,
verifier/tool extensions, admission/metadata work and the pending metadata-consumer
repair until after V1. Do not restart them automatically because an old task,
skill, verifier capability or missing theorem says proof comes first. Continue
the ordinary product plan and its applicable nonformal acceptance. Ordinary
product compilation and testing are unaffected by this formal-work deferral.

Retain existing proofs, failed/incomplete receipts and unproved obligations in
their current task/evidence chain. Completed proofs retain only their exact
historical source/domain/configuration scope; neither this decision nor changed
source extends them. Track unfinished and newly affected obligations as post-V1
work, not permanently waived work or completed mathematical assurance. After V1,
resume through normal bounded planning and reconcile the source-bound contracts,
controls and candidate identity before claiming new proof acceptance.

Runtime validation, garde-backed private construction and invariants, checked
arithmetic, independent behavioral/property/boundary tests, security checks,
90% security-primitive executable-line coverage, 95% per-critical-file mutation,
native Windows, packaging and release requirements remain unchanged. Existing
Windows execution, fuzz, protected-storage and UI-M0 holds/deferrals remain.
Amended OD-05's complete hardened MSIX direction and David's release authority
remain canonical; this amendment grants no native execution, publication-account
action or release approval.

### 14.2 Proof purpose and completion — 6 November 2026

**Explicit owner instruction:** after the scoped review of the existing formal
proofs, David asked to make the agent skills prevent low-value proof activity and
to document the product guarantees that still need coverage. This amendment
changes planning, review and accounting; §14.1's post-V1 execution deferral stays
in force. It neither discards useful existing proofs nor asserts that their
author fabricated results or that the product contains a demonstrated new bug.

**Required behavior:** choose a meaningful product-operation contract before a
verifier, harness or convenient helper. Record its required success/errors,
admitted domain, actual constructor/callee/caller chain, independent expected
relation, plausible semantic defects and finite completion/stop budget. A local
lemma is useful when it closes a named requirement or a necessary dependency of
that contract. Its pass never closes omitted callers, validation, state effects
or a parent algorithm. A sound proof need not discover a previously unknown bug;
its value is the precise guarantee established and its demonstrated sensitivity
to relevant incorrect behavior.

When a pilot exhausts its budget or cannot establish the selected property,
record the incomplete obligation and blocker. Do not continue by silently
changing the target to easy helpers, restarting clocks, repeating an unchanged
failed approach or expanding proof infrastructure. Any later attempt must name
the diagnosed cause, material change, expected path to closure and bounded cost
in the same task. Infrastructure work must unblock that selected guarantee; it
is not product-proof progress by itself. Reconcile reports by distinct completed
product guarantees, remaining assumptions and unproved scope, separately from
attempted/qualified jobs, controls and tooling checks.

The [existing post-V1 backlog](../tasks/development-backlog.md#product-guarantees-still-open)
owns the consolidated debt and closure criteria; existing S1.1/S1.2/S1.3/S1.4
tasks retain detailed source/evidence ownership. The
[formal-proof workflow](../.agents/skills/testing/references/formal-verification.md)
owns operational guidance for planning, independent semantic review, real
verifier-output compatibility and reusable future invocation. Updating these
instructions and recording debt is authorized now; formal proof authoring,
execution and deferred consumer/toolchain repairs remain post-V1.

## 15. OD-11 — SOCKS5 scope and deferral

**Direct owner instruction, 5 November 2026:** David asked for a concrete working
proxy profile and its checks, proposed supporting only SOCKS5, and authorized
moving the functionality to `ROADMAP.md` if it would create disproportionate
implementation and maintenance work. He did not authorize a weaker routing,
authentication or storage guarantee.

**Assessment and disposition:** implementing only a TCP SOCKS handshake would
not support NTP/NTS. A usable profile also needs the UDP relay/control lifecycle,
cross-stage endpoint identity, strict route preservation, service-context recovery
and defensible timing evidence. The source-based assessment in the
[existing engine task](../tasks/engine-transport-pilot.md#socks5-feasibility-and-deferral--5-november-2026)
therefore selects deferral under the owner's conditional instruction. This is an
engineering judgement about scope, not a measured schedule estimate or a claim
that SOCKS5 is infeasible. Implementing it during current P2/P5 was considered;
its additional qualification and support duties are not justified for first
delivery. Deferral retains a concrete next stage instead of promising partial
TCP-only support.

**Scope now:** first Windows delivery uses Direct. Current direct-family/interface
policy, upstream-failure recovery and successful-path reuse stay with their
existing P2/P5 owners. Unsupported proxy configuration, including an imported
newer profile, must be rejected explicitly; it cannot be silently erased or
interpreted as Direct. Existing shared policy cutover, storage and security
requirements remain. This does not reorder the ordinary product plan or future KHR/Android and
RGT/CHR sequences; formal work follows the [first-release deferral](#141-first-release-deferral--6-november-2026).

**Proposed first future subset:** manual numeric loopback SOCKS5, method 0x00
only, explicitly local DNS, admitted numeric targets, NTS TCP CONNECT and a
separate monitored UDP ASSOCIATE owner. The
[architecture](windows-time-architecture.md#limited-socks5-profile--deferred)
owns exact semantics; [SOCKS-0](../ROADMAP.md#socks-0--optional-socks5-time-acquisition)
owns timing and SOCKS-C01. No password input or new secret purpose is needed for
this subset. Remote proxies, authentication and proxy DNS are later SOCKS5
extensions with their own qualification; other proxy protocol families and
automatic browser/system import are outside the selected direction.

**Revisit:** after first Windows delivery, when a real use case and maintenance
capacity justify the bounded stage. Keep independent review and exact-candidate
portable/native/interoperability evidence open until executed. No implementation,
dependency, protected-storage experiment, host reconfiguration or production
proxy support is approved or established by this documentation decision.

## 16. OD-12 — GeoIP experiment after Khronos

**Direct owner instruction, 5 November 2026:** David asked to place the discussed
experiment in `ROADMAP.md` after Khronos. The discussion proposed locating time
sources and optionally the client's public egress to test geographically favorable
server selection, with GeoLite2-City as a possible input.

**Roadmap integration:** [GEO-0](../ROADMAP.md#geo-0--evaluate-geography-assisted-source-ordering)
sits between KHR-C01 and Android. Its GEO-C01 comparison/disposition belongs to the
[existing catalogue task](../tasks/server-catalogue-and-statistics.md#deferred-geoip-experiment--after-khronos),
reusing catalogue and advisory-history owners. `ADOPT_LIMITED`, `DEFER` or `REJECT`
all close the experiment; production GeoIP implementation is separately scoped
and is not an Android prerequisite. An adopted Khronos implementation retains its
existing qualification requirement before Android. Under the 27 November OD-02
amendment, RGT-C01 belongs to V1 P2/P7 while CHR-0 remains post-V1; the GeoIP
experiment does not change those gates.

**Engineering experiment boundary:** geography may order ordinary acquisition
candidates but cannot grant trust, replace actual measurements, weaken independent
agreement or change a qualified Khronos/Ananke sampler. The roadmap defines
comparison controls, missing/incorrect-location cases and cost evidence. No
GeoIP database, mandatory client-IP lookup, additional persistent store or public
probe is selected or authorized by this planning instruction. Data/licence/update
review, exact experiment admission and independent review remain future work;
the instruction establishes no measured performance benefit.


## 17. OD-13 — Slint as the default UI toolkit

**Accepted owner decision, 5 November 2026, Asia/Tbilisi.** After the
[live-Windows Slint experiment](../tasks/s0.5-ui-comparison.md#slint-software-renderer-live-host-result--5-november-2026),
David instructed: “We'll use it as default! Put this decision in all docs.”
The unpublished local draft called this OD-11; integration with published
SOCKS5 OD-11 and GeoIP OD-12 renumbers the Slint decision to OD-13 without
changing its accepted scope.
Slint is the default for subsequent NevroTick UI work. This supersedes DEC-3's
Win32-common-controls toolkit selection and the 30 October instruction to retain
Win32 as the default. It does not erase the earlier candidates or their evidence.

**Reaffirmed after the iced comparison, 5 November 2026.** After the reported
iced experiment, upstream source review and development/community assessment,
David explicitly decided to continue with Slint. The consolidated
[Slint/iced assessment](supporting-reviews/slint-iced-assessment-2026-11-05.md)
retains the evidence, competing strengths and unresolved source concerns.
The reported measurements show no clear runtime-resource winner; this is a
reaffirmation of OD-13, not a new performance claim or qualification waiver.

| Decision card | Accepted direction and remaining qualification |
| --- | --- |
| Related owners | DEC-3, OPEN-10, S0.5, UI-M0, CHECK-21/22; OPEN-1/13 and CHECK-20/26 own dependency/licence admission |
| Starting configuration | Slint 1.18.1 with explicit winit/software rendering and Fluent-style widgets, as measured. Freeze the exact admitted version/features for the migration; a later renderer/feature change needs its own graph and affected evidence |
| Evidence and reason | Three live-host Slint trials measured 7.730 MiB visible private memory and 23.629 MiB working set, with no detected CPU-time increment in the selected visible/minimized idle phases. The 228-line UI adapter suggests less UI coding than the 1,432-line Win32 implementation. Different layouts/DPI, short sampling and incomplete interaction/accessibility limit those conclusions |
| Options and outcome | Retain Win32, select Slint, or continue other toolkit experiments. David selected Slint; agents must not reopen the general toolkit choice because qualification remains pending |
| Existing implementation | The earlier main snapshot retained Win32; this merged candidate contains the Slint fixture host, with the Win32 adapter unexported as historical source. Preserve checked-domain behavior and candidate-specific receipts. Implemented fixture source and portable results do not establish native cutover or live backend qualification |
| Product boundaries | Ordinary-user UI only. Preserve the engine/broker/helper authority split, fixture-only UI-M0 effects, D1/D2/D3 deferrals and their re-entry triggers, current Core priority and existing execution holds |
| Required follow-through | Reuse the existing UI-M0/S0.5 task chain for exact dependency/licence admission, generated-code/lint and lifetime ownership, checked validation reuse, native window/editor/lifecycle observations, actual accessibility at its gate, resources and complete MSIX delivery |
| Revisit trigger | Concrete licensing, target, accessibility, security or resource evidence prevents the selected delivery. Bring that bounded issue under OD-04; no automatic fallback or blanket exception follows |

**Selection is separate from admission.** The private pilot disabled accessibility
and tray features; that does not remove the product's keyboard/UIA/Narrator or
optional-tray requirements at their existing gates. Slint draws its Fluent-style
widgets rather than inheriting Win32 child-control semantics. Qualify actual
behavior and accessibility exposure on Windows; old Win32 passes cannot transfer.
The software renderer is the starting configuration, not a mandate to introduce
continuous redraw, a browser runtime or a GPU loop.

The original toolkit decision did not settle the GPLv3/Apache-2.0-only
composition issue. The accepted GUI-specific GPL-3.0-only amendment below now
resolves the original-code direction, preserving GPL-2.0-only Core/engine. Exact
source rights, dependency grants, supplemental notices and final distribution
remain separately reviewed; a process split alone supplies no licence clearance.
No paid agreement, Core relicensing or release approval is implied.

The private `slint!` prototype also exposed a generated-unsafe/lint boundary:
Slint-generated allowances conflict with crate-level `forbid(unsafe_code)`.
The product migration must define and review that boundary explicitly rather
than silently relaxing the workspace's unsafe policy. Retain bounded input
admission, weak callback ownership, UI-thread affinity and deterministic teardown.

The [architecture §16.1](windows-time-architecture.md#161-toolkit-and-interaction-model)
controls the toolkit contract; [S0.5](../tasks/s0.5-ui-comparison.md) and the
[GUI handoff](../tasks/slint-gui-handoff.md) own current continuation. UI-M0
retains its original fixture acceptance. This decision records direction, not completion
of S0.5, CHECK-21/22, P0/P5 or release qualification.

### Complete migration amendment — 6 November 2026

The earlier unpublished GUI decision was called OD-11; its accepted scope is
now retained under OD-13 without replacing published SOCKS5 OD-11.


**Direct owner instruction, 5 November 2026:** David selected Slint as the
complete replacement for the Win32 UI and explicitly named the
[S0.5 task](../tasks/s0.5-ui-comparison.md) and this decision record for the change.
He considers Slint suitable for the interface he needs. This is an accepted
product direction, not a request to choose between toolkits again.

**Selected outcome:** implement the Rust UI with Slint against the
[current v0.4 reference](nevrotick-design-v0.4/README.md) and canonical feature,
state and security contracts. Slint replaces Win32 common controls as the UI
toolkit; a second product UI or automatic Win32 fallback is not selected.
Windows platform APIs remain available through narrow reviewed adapters for
required OS integration. DEC-3 and architecture §16 are amended accordingly.

The existing Win32 source, native observations and closed Win32/egui comparison
remain historical baseline evidence. The earlier instruction to retain Win32
and UI-M0's prohibition on a replacement framework are superseded for this
migration. Those results prove nothing about Slint's memory, accessibility,
renderer, mitigation compatibility or native lifecycle. The current source candidate contains the Slint fixture implementation; actual
native qualification and production cutover remain open.

**Execution and ownership:** continue the existing S0.5 record as the bounded
Slint migration chain. Source and licence review, presentation/fixture contracts
and admitted fixture-only implementation can proceed in parallel with the
current ordinary Core/acquisition work; UI work does not require completion of
unrelated Core tasks. One owner serializes Cargo graph/lockfile changes and
shared presentation schemas; workers may implement disjoint views after that
boundary is frozen. Native desktop interaction and shared outputs remain
serialized. No further confirmation of the toolkit choice or repeat of the
closed egui comparison is required.

Before admitting Slint dependencies, pin the actual version, Windows
backend/renderer/features and build/runtime/native graph, and establish a
compatible licence basis under OPEN-1/CHECK-20/26. This instruction does not
relicense Chrony-derived code, grant commercial rights or accept licence terms.
A separate UI process is not automatic legal clearance. Bring any concrete
incompatible-rights conflict or required resource/security-policy exception to
David under OD-04; routine work within the selected direction continues.

The first implementation remains unelevated and fixture-only, with visible
sample-data context, transient checked editing and unavailable protected actions.
The richer HTML service, ownership, recovery and notification simulations are
design references, not authority to add live network/IPC, persistence, services,
elevation or clock effects. D1/D2/D3 keep their existing re-entry triggers;
production S5.1–S5.4 and actual Windows qualification remain separately gated.
Retain the proposed resource targets, native execution restrictions, separate
AES fuzz hold and storage pause. Adoption needs Slint-specific evidence; the
toolkit decision itself is not a passing build, release or Windows result.

### GUI licence/composition decision — 6 November 2026

**Accepted owner decision, 6 November 2026:** David approved licensing the
original GUI under **GPL-3.0-only**, preserving Chrony-derived Core/engine under
**GPL-2.0-only**. Do not ask for this choice again. Apply the GUI-specific grant
and provenance inventory before admitting the actual Slint runtime/build graph;
the licence direction does not replace package/feature/security review.

**Conflict that led to this decision:** the workspace declared GPL-2.0-only and
the UI inherited it. The inspected [Slint 1.18.1 grants](https://github.com/slint-ui/slint/blob/372cf0ee5577c3dfec309a45e7b778ba4e81b734/LICENSE.md)
offer GPL-3.0-only or separately conditioned royalty-free/commercial grants;
none inspected establishes a GPL-2.0-only-compatible combined distribution.
The proposed Windows Winit backend also selects [Apache-2.0-only Winit](https://github.com/rust-windowing/winit/blob/e9809ef54b18499bb4f2cac945719ecc2a61061b/Cargo.toml#L370-L374),
so a Slint-only exception would not clear all affected inputs. These are exact
source/grant findings, not an admitted NevroTick Slint dependency graph.

| Concrete direction | Required consequence and remaining evidence |
| --- | --- |
| **Selected:** separately license the original GUI as GPL-3.0-only, preserving Chrony-derived engine/Core as GPL-2.0-only | Confirm rights over the GUI/presenter/model and any shared contract code; use a package-specific UI licence rather than changing the whole workspace. Keep the GUI an independently composed program using the defined process protocol, without linking GPL-2.0-only Core/Chrony code. Review actual shared code, runtime/build/transitive graph and notices; process separation alone is insufficient evidence. |
| Retained alternative, not selected: GPL-2.0-only for the linked GUI | Would require compatible permissions covering Slint and required transitives, or a concrete compatible graph. The public royalty-free/commercial descriptions and a purchase alone supply no such evidence. No supplier contact or purchase is authorized here. |

**Implementation status:** S0.5 records the GUI-specific manifest/licence notices,
reviewed source inventory and admitted fixture runtime/build graph. Re-admit
affected graph changes under the selected GPLv3 direction before execution. Keep Core and its GPLv2 inputs independent; formal work remains deferred under
OD-10 §14.1. No framework reselection, Core relicensing,
blanket dependency-policy relaxation, automatic Win32 fallback or new release
permission follows. S0.5 retains candidate-specific graph/rights and remaining distribution checks.

### Slint calendar dependency — 24 November 2026

David requested a source, security, performance and compatibility comparison
of Jiff and time, followed by replacement of unmaintained Chrono. He then
asked to record the selected implementation. The desktop UI uses
`time 0.3.55` through a pinned GPL-3.0-only derivative of Slint Core 1.18.1.
The root graph has dropped Chrono and both `iana-time-zone` packages.
OD-19 admitted the seven new registry identities without an exception.
[Chrono maintenance advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
[Slint patch provenance](../third-party/i-slint-core/NEVROTICK-PATCH.md)

`time` preserves the calendar year interval from −262,143 through 262,142
and obtains the local offset using the active Windows timezone rules.
Jiff 0.2.41 supports civil dates from −9999 through 9999 and uses an
IANA mapping for the Windows system zone. The selected adapter keeps
the default DatePicker input grammar and bounds text and format strings
to 1,024 bytes. Other accepted input patterns describe one Gregorian
year, month and day. Unsupported patterns and invalid dates return the
adapter's existing failure values. An unavailable local offset returns
the unavailable-date sentinel. This derivative requires desktop `std`.
The existing GUI licence direction, Core/engine separation and clock
authority boundaries continue to govern.

The selected adapter passed 22,260 comparisons with the original
module. In the qualified GNU microbenchmark, default parsing took
26.8 ns with the new adapter, 59.2 ns with Jiff and 105.9 ns with Chrono.
Jiff was fastest in the month-length and weekday case. These are
isolated calendar measurements. The default and KE graph checks
validated GNU and MSVC. Cargo-deny cleared the Chrono finding at the
calendar checkpoint. The later URL update under OD-04 cleared the
separate advisory in the dependency graph. Native Windows local-date
behavior and package qualification remain open.
[Calendar candidate, controls and receipts](../tasks/build-optimization.md#replace-chrono-in-the-selected-slint-desktop-graph)
[URL security update and receipts](../tasks/build-optimization.md#clear-the-url-advisory-under-the-approved-cooldown-exception)


### Emergency reporting amendment — 3 December 2026

**Explicit owner instruction:** for any emergency, put information into logs and
tell the user through the GUI and/or the native Windows notification service.
David requested documentation, plans and tasks for future AI agents following
the five-role thought review of power loss, damaged/unstartable components and
other failures. The review itself is source reasoning, not executed fault evidence.

The [canonical contract](windows-time-architecture.md#1236-emergency-reporting-and-user-notification)
requires bounded structured emergency recording independently of optional
verbosity, persistent current GUI incidents and an explicit native-notice
route/disposition. Importance controls presentation and coalescing; it does not
exclude a recognized emergency from reporting. User/Windows suppression and
observer absence remain real delivery limits. Total power loss and a component
that never starts require the first surviving/restarted qualified owner to report
observed facts and unresolved state; neither instant emission nor a guessed cause
is promised. Dismissal, OS acceptance and actual recovery remain separate.

The [six implementation assignments](plans/emergency-handling.md#3-work-packets-in-existing-owners)
reuse W11-W08/W09, S3.3/S4, S2.3, Q and W11-W05/W10. Required emergency reporting
is planned within those existing V1 stages; the older broad rich-notification
deferral does not defer this path. Unrelated richer notification features remain
deferred. No new resident observer, driver, authority journal or weaker recovery
policy is selected. Preserve current development order, UI-M0 D1–D3 re-entry and
all scoped native/fuzz/storage holds. Implementation and useful-recovery/native
qualification remain open with the named tasks.

## 18. OD-14 — compact Windows platform scope

**Direct owner direction, 5 November 2026:** David limited the initial intended
OS scope to **Windows 11 26H2 and a corresponding Windows Server**, delegating
the other parameters. This supersedes the generic Windows-11-only direction for
platform preparation; it establishes no supported stable release or native pass.

**Researched mapping:** Microsoft's dated release records identify Windows 11
26H2 as GAC/build family **26300** and Windows Server **2025** as current
LTSC/build family **26100**. The engineering counterpart is Server 2025, not a
Server release called “26H2” or a promise of identical builds/features/servicing.
[Client release information](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information)
and [Server release information](https://learn.microsoft.com/en-us/windows/release-health/windows-server-release-info)
were checked on 5 November 2026.

**Engineering fixtures:** start with Windows 11 26H2 **Pro x64** and Windows
Server 2025 **Standard x64 with Desktop Experience**, using the MSVC target and
OD-07's required v3 baseline. These edition/install choices keep the complete
desktop UI/services product concrete; they are not David's separate edition
instructions or all-edition support promises. Exact UBR/KB, hardware, effective
protections and availability remain inputs. Historical generic binaries do not
qualify the current v3 configuration. Server Core and further editions are outside these first fixtures.

The [existing W11 task §4.32](../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026)
owns two rows and shared controls under existing CHECK/P0/P4/P6/P7 owners.
OPEN-2 remains open. Qualify package applicability, product OS-family admission,
safe CPU preflight, Server acquisition/update applicability and actual delivered
bytes separately; one complete directly distributed MSIX follows OD-05 §7.9's
owners. Managed-domain observation and administrator-authorized takeover retain
architecture §1.2; DC/PDC time service remains outside the product.

First-stable terms remain proposed under the [release policy](release-policy.md).
Current Core/proof priority, native/S134 stop, separate fuzz hold, optional-storage
pause, scoped Sandbox permission, UI-M0 D1–D3 deferrals, the Direct network profile,
Slint and optional enhanced release provenance retain their existing scope.


## 19. OD-15 — externalized UI translations and binary catalogs

This GUI decision was called OD-12 in its unpublished branch. Integration
assigns OD-15 so published GeoIP OD-12 retains its existing identity and scope.


**Direct owner instruction, 5 November 2026:** David requested an easy translation
mechanism using separate files containing translated interface strings, naming
JSON/XML or other formats and expressing a preference for binary formats such
as CBOR. This selects the mechanism requirement and binary-delivery preference;
it does not require translators to edit binary bytes.

The [localization design](plans/ui-localization.md) defines the engineering route:
editable UTF-8 JSON sources, build-time validation and deterministic CBOR language
resources, with a typed application-owned Rust catalog projecting text into
stable Slint properties/models and the tray/notification/accessibility adapters.
Adding a translation changes catalog data rather than UI layout or business
logic. Source editing, binary generation and package delivery are separate steps;
CBOR is a serialization format, not compression or an automatic performance gain.

Slint's built-in PO bundling is a documented alternative, but is not a CBOR
loader. The inspected Windows Rust path does not establish ordinary gettext/MO
loading or a stable custom CBOR-to-`@tr` hook. Do not use private Slint internals
or claim such support to implement this direction. S0.5 now implements the
fixture codec, typed interfaces, finite bounds and admitted graph. Independent
critical-meaning approval, new locale adoption and native/package qualification
remain open in the existing S0.5/P5 chain.

Catalogs cover visible labels, errors, explanations/tooltips, dialogs, tray menu,
local notifications and accessible names under one language/fallback policy.
Keep stable error/action IDs and typed arguments; translation changes no wire,
policy, source identity, numeric-unit/sign or authorization semantics. Preserve
complete built-in English, check placeholder/plural contracts and display text
as inert content. A locale change is a per-user presentation operation, never a
service/clock or Windows-wide locale change.

English remains the only adopted product language. This request adopts no
complete Russian translation, automatic OS-language selection or arbitrary
third-party pack import. The initial design reads reviewed packaged resources;
independent post-install packs need their own explicit loading/trust contract.
The original design addition changed no implementation. The merged Slint fixture
now implements the catalog pipeline; S0.5 owns its exact evidence and remaining
semantic/native qualification.
Source preparation may parallel Core; native integration, locale qualification,
D1–D3 re-entry, package integrity, licensing and execution holds retain their
existing owners and gates.

### Security clarification — 6 November 2026

David explicitly declared all JSON and CBOR potentially unsafe because they
contain contributor/translator-controlled data, and requested malicious-payload
defenses. Treat every such input as hostile at each raw-byte admission boundary:
English source, other locales, schemas/metadata, generated output, previously
accepted or signed/package-delivered files are not exempt. Review/signing establish
different provenance/approval facts; they never replace parser/resource/sink checks.
Immutable privately constructed validated values may still be reused within
their unchanged context under the existing enforcement contract.

The [localization plan](plans/ui-localization.md) now specifies layered build,
decode, format, rendering and semantic controls. Message IDs/types/plural policy,
required facts, action/link/activation IDs and criticality come from a separately
controlled typed contract, never from catalog declarations. Translation bytes
cannot change those rules or the checker that admits them. Build conversion is
isolated from credentials/network/release authority; runtime independently admits
final bytes. Reject malformed/overbudget candidates atomically and retain the
last admitted state; invalid English data cannot become its own fallback.

Syntactically valid wording can still deceive. Critical warning/action/accessibility
groups need independently controlled per-locale semantic approval bound to exact
content and contract revision. Missing/unreviewed critical groups fall back as a
whole to admitted, approved English. No catalog field, signature, LLM verdict or
schema pass proves the truth of a translation. These requirements refine OD-15
and the existing security boundaries; no extra locale, import mode, dependency,
validator/runtime implementation, fuzz execution or native/release pass is granted.

David additionally requested strict UTF-8 for original JSON and a strict schema.
The engineering profile is UTF-8 without BOM, no encoding detection/transcoding
or lossy repair, and strict JSON escape decoding into Unicode scalar values.
Valid escaped surrogate pairs remain supported; lone surrogates do not. The
independently owned versioned schema is closed at every object layer, with exact
required/allowed fields, types and finite bounds, plus decoded-key duplicate and
typed semantic checks. No catalog selects or fetches its own schema. These rules
apply before CBOR generation and equally to English. The merged fixture now
enforces the complete closed schema and validator; current source/test evidence
and remaining critical-meaning/native gates belong to S0.5.

### Character repertoire clarification — 6 November 2026

David requires all emoji and unusual symbols in translation input to reject.
Implement that requirement as a code-owned closed repertoire for each adopted
locale/field, with hard emoji denial and exact versioned Unicode/UCD/emoji data.
Literal and escaped spellings are equivalent: inspect every decoded key/string
in original JSON before generation and independently in runtime CBOR admission.
No file header, translator exception or text-presentation selector waives it.

The [localization character profile](plans/ui-localization.md#emoji-free-closed-character-repertoires)
rejects emoji/pictographic forms, their flag/modifier/keycap/variation/tag variants,
private-use/unassigned/noncharacters, U+FFFD/U+FEFF, authored bidi controls and
unapproved controls/format/invisible/symbol characters. Plain ASCII digits,
`#` and `*` remain ordinary text; a blanket Unicode `Emoji` property ban would
incorrectly reject them. Ordinary letters, marks, punctuation, spaces and units
need explicit code-owned repertoire membership. Orthographic joining controls
require a reviewed locale/field/context rule and cannot admit emoji.

This supersedes any earlier example treating literal U+FFFD or an arbitrary
valid surrogate pair as fully admitted catalog content. Unicode decoding can
succeed while character admission rejects. English remains the only adopted
locale; all files reject atomically on a character violation, retaining admitted
state. The merged fixture implements pinned inventories, tables, budgets and
receiver enforcement; S0.5 binds its portable results. This clarification adopts
no extra locale or native result, and never supplies critical-text approval.

## 20. OD-16 — multithreading first after V1

**Direct owner instruction, 7 November 2026:** create the multithreading plan
under docs and place this work first in ROADMAP.md immediately after release of
the first software version (V1), before Khronos.

**Original accepted order, 7 November (amended below):** actual V1 release →
MT-0 / MT-C01 → KHR-0 / KHR-C01 → GEO-0 / GEO-C01 → Android. This superseded
older descriptions of Khronos as the first Windows follow-up. The
[13 November amendment](#201-mathematics-experiments-first--13-november-2026)
inserted MATH-0 / MATH-C01 before MT-0; the [14 November amendment](#202-certificate-distrust-second--14-november-2026)
inserted TRUST-0 between them. The [27 November amendment](#203-restricted-clock-permissions-before-khronos--27-november-2026)
now inserts CLK-0 after MT-C01, immediately before Khronos. OD-12's relative Khronos → GeoIP → Android order
remains. The later 27 November OD-02 amendment places RGT-C01 in V1 and keeps
CHR-0 post-V1 with RGT-C01 as a prerequisite.

[NV-MT-001](plans/post-v1-multithreading.md) records the phased plan, resource/
ownership contracts, independent healthy/fault observations and MT-C01 exit.
The [roadmap entry](../ROADMAP.md#mt-0--post-v1-multithreading-and-concurrent-acquisition)
sets priority; the existing engine task owns implementation and evidence.

This schedules the enhancement; it does not select four workers, a multithread
Tokio runtime, a provider or new production constants. Re-inspect the actual
released implementation and qualify justified changes. An incomplete or blocked
attempt is not completion and cannot silently advance the queue.

Current V1 correctness, blocking-native-work isolation, permit/cookie custody,
policy checks, responsive control and release gates remain required. MT-0 adds no
pre-V1 enhancement prerequisite and lifts no Windows/fuzz/storage/UI hold.
OD-10 still defers formal work until after V1; that eligibility does not put the
whole formal backlog ahead of the explicitly scheduled post-V1 sequence. This decision
establishes no measured improvement or implementation/native qualification.

### 20.1 Mathematics experiments first — 13 November 2026

**Direct owner instruction, 13 November 2026 (Asia/Tbilisi):** put the reviewed
scientific papers and mathematical improvement experiments in ROADMAP.md as the
first TODO experiment after V1 is released.

**Accepted order on 13 November (subsequently amended through §20.4 below):** actual V1 release → MATH-0 / MATH-C01 →
MT-0 / MT-C01 → KHR-0 / KHR-C01 → GEO-0 / GEO-C01 → Android. This supersedes
MT-0's first position while preserving the relative order of the existing
follow-ups, OD-12, the pre-V1 WinGet requirement and the separate later
RGT-0 → CHR-0 sequence. Publishing source changes alone is not V1 release.
The 27 November OD-02 amendment subsequently moves RGT-C01 into V1 while
retaining post-V1 CHR-0; it does not alter the MATH/TRUST/MT/KHR/GEO ordering.

[MATH-0](../ROADMAP.md#math-0--post-v1-mathematical-estimation-experiments)
records the bounded comparison, primary references and MATH-C01 exit. Evaluate
lower-envelope frequency estimation, compensated/QR arithmetic, asymmetry and
uncertainty controls, Kalman/noise/holdover models and conditional native
clock/temperature extensions against equivalent inputs and independent truth.
The existing Core task owns the comparison evidence; native and GEO-0 extensions
retain their stated prerequisites and owners.

This is an experiment-priority decision. No paper's algorithm, numerical bound,
provider, dependency or production performance claim is selected by recording it.
An evidence-backed comparison and candidate dispositions admit the next scheduled
stage (now TRUST-0 under OD-20); production
adoption is not required. Preserve current numerical/clock-authority contracts,
source provenance and the released baseline for later comparisons. Any proposed
adoption must define its bounded implementation and complete the applicable
qualification before affecting product decisions.

Current V1 implementation, correctness, acceptance and release work retain their
order and gates. This adds no V1 blocker, starts no experiment before release and
lifts no existing execution hold. OD-10's post-V1 eligibility and bounded
product-purpose rules remain; the complete proof backlog is not inserted ahead
of MATH-0.

### 20.2 Certificate distrust second — 14 November 2026

[OD-20](#24-od-20--supplementary-certificate-distrust-after-v1) records David's
explicit post-V1 deferral of OneCRL/CRLite and the requested priority judgment.
The selected engineering placement on 14 November (amended by §20.3 below) was
**MATH-0 / MATH-C01 → TRUST-0 / TRUST-C01 →
MT-0 / MT-C01 → KHR-0 / KHR-C01 → GEO-0 / GEO-C01 → Android**, after actual V1
release. MATH was first at that checkpoint; §20.4 later inserts NTS-SRV-0 ahead
of it while preserving the other follow-ups' relative order.
Use OD-20 and NV-TRUST-001 for scope, finite exit and preserved V1 obligations.

### 20.3 Restricted clock permissions before Khronos — 27 November 2026

[OD-21](#25-od-21--restricted-local-clock-changing-permissions) records David's
instruction to retain the detailed plan and schedule this feature immediately
before Khronos. The accepted order on 27 November (amended by §20.4) was **actual V1 release → MATH-0 /
MATH-C01 → TRUST-0 / TRUST-C01 → MT-0 / MT-C01 → CLK-0 / CLK-C01 → KHR-0 /
KHR-C01 → GEO-0 / GEO-C01 → Android**. Earlier MATH/TRUST/MT priorities and the
Khronos → GeoIP → Android relationship remain.

CLK-C01 records assessed implementation/qualification and an explicit
evidence-supported disposition. Planning or blocked work cannot silently skip
the feature or supply an implemented pass. This scheduling decision neither
activates host changes now nor makes optional host-wide rights restriction a
new V1 requirement; existing service/broker isolation and complete-product
installation duties remain mandatory.

### 20.4 NTS pool SRV first — 29 November 2026

**Direct owner instruction and clarification, 29 November 2026 (Asia/Tbilisi):**
David selected NTS pool discovery through DNS SRV, referring to
[Pendulum's chrony fork](https://github.com/pendulum-project/chrony), and requested
placement immediately after actual V1 release. The referenced `srvrecord` branch
is an NTS-KE prototype; the requested feature is NTS discovery.

**Current order:** actual V1 release → NTS-SRV-0 / NTS-SRV-C01 → MATH-0 / MATH-C01 →
TRUST-0 / TRUST-C01 → MT-0 / MT-C01 → CLK-0 / CLK-C01 → KHR-0 / KHR-C01 →
GEO-0 / GEO-C01 → Android. This supersedes MATH-0's first position and TRUST-0's
second position while retaining their scope, exits and relative later order.

[The roadmap entry](../ROADMAP.md#nts-srv-0--nts-pool-discovery-after-v1) pins the
reference and defines the discovery/trust/qualification work;
[the existing Engine task](../tasks/engine-transport-pilot.md#post-v1-nts-pool-discovery--nts-srv-0)
owns NTS-SRV-C01 with DNS, catalogue and protocol/security QA. DNS discovery does
not establish NTS authentication, independent operator votes or clock authority.
Existing V1 NTP/NTS and Roughtime bootstrap, current implementation priorities,
qualification requirements and execution holds remain. No upstream code,
dependency, current runtime behavior or completed qualification is selected by
this scheduling amendment.

## 21. OD-17 — WinGet capability before V1

**Owner instruction, 7 November 2026:** David requested WinGet distribution
capability before the first software release, and comprehensive verification of
the supplied AI proposal before creating the document and adjusting the roadmap.
This places the capability in existing P6/P7 work. The later
[13 November amendment](#201-mathematics-experiments-first--13-november-2026)
places MATH-0 before MT-0, with TRUST-0 now inserted by OD-20; WinGet remains a pre-V1 capability requirement.

The [WinGet plan](plans/winget-distribution.md) records the researched engineering
approach, primary sources, metadata/installer/automation contracts and native
acceptance cases. [WGT-0](../ROADMAP.md#wgt-0--winget-distribution-capability-before-v1)
and [W11-W10 with W11-W05](../tasks/windows11-integration.md#433-winget-distribution-before-v1--7-november-2026)
own scheduling and evidence.

Preserve OD-05 §7.9's one complete hardened MSIX for direct distribution.
The former `msstore`-first route is withdrawn. Qualify a non-Store WinGet source,
identity and exact installer; Community `winget` publication remains subject to
its own acceptance and a compatible authorized public trusted artifact. This
instruction selects neither MSI, a new signing provider, a split installer nor
a service self-updater. Existing platform/CPU, privilege, lifecycle, recovery
and release gates remain.

**WGT-C01** records implemented and appropriately qualified pre-V1 preparation
and delivery capability. **WGT-C02** records actual public source availability
after external acceptance/propagation. Neither a document, generated YAML, PR
nor merge proves a functioning public installation. No fixed review deadline,
universal automatic customer update or public availability before a legitimate
release artifact exists is promised. Missing mandatory native evidence remains
open; concrete external blockers use the existing owner-decision process.

David retains actual account, credential, signing, submission, visibility and
release actions under OD-05. This research/documentation instruction creates
no external PR or release and lifts no current Core/native/fuzz/storage/UI hold.

## 22. OD-18 — literature-derived qualification before V1

**Direct owner instruction, 13 November 2026 (Asia/Tbilisi):** commit the reviewed
follow-through to main. Add further small tests/cases before V1; for work that
takes substantial implementation time, update ROADMAP.md and create detailed
documentation under docs.

**Accepted scheduling:** implement bounded missing tests against existing
production consumers now, with independent expected results and healthy/refused
controls. Prepare the remaining applicable cases before V1 and execute reached
V1 behavior before its existing phase/release exit. Existing correctness,
security, native, package and release requirements are not deferred merely
because their implementation is substantial.

Some reviewed cases concern V1 Roughtime, post-V1 Khronos or an unselected TPKI
protocol. Specify their concrete input, expected result and consumer/stage early;
execute applicable Roughtime cases at its P2/P7 exit and deferred cases when
their actual mechanism reaches its selected implementation.
Preparation or a shared-component test does not qualify an absent runtime, and
agents must not build a dummy mechanism solely to report passing cases.

[LIT-0](../ROADMAP.md#lit-0--literature-derived-qualification-before-v1) and
[NV-NCR-001](supporting-reviews/chrony-ntpsec-noncore-research.md) record priorities,
primary evidence, independent cases, prerequisites, success/refutation criteria
and longer-work dispositions. Existing engine, W11-W01, catalogue, P4 recovery
and TA task owners retain implementation and candidate-specific evidence.
Reuse adequate existing cases rather than creating a parallel acceptance suite.

This instruction adopts qualification work and detailed planning. It does not
select a time-certificate authority, NTxMon service, live catalogue updater,
provider/dependency, timestamp correction, polling constant or new estimator.
Conditional mechanisms require the specified evidence and a concrete later
adoption decision. Paper percentages and server serving counts establish no
NevroTick performance or security result.

Preserve RGT-C01 before V1, actual V1 → NTS-SRV-C01 → MATH-C01 → TRUST-C01 → MT-C01 → CLK-C01 → KHR-C01 →
GEO-C01 → Android and post-V1 CHR-0’s dependency on RGT-C01. Ordinary regression tests do not run MATH-0
early or complete its exit. OD-10's post-V1 formal deferral and existing
native/fuzz/storage/UI execution holds retain their scopes; source preparation
and separately admitted portable tests continue within current authorization.

## 23. OD-19 — 14-day registry dependency cooldown

**Accepted 13 November 2026, Asia/Tbilisi.** David's supplied implementation
handoff records his instruction, **“14 days it is.”** Fourteen days supersedes
an earlier assistant proposal of 30 days; it requires no further duration choice.
The existing R4-B-02 / CHECK-19, CHECK-20 and CHECK-26 owners implement and qualify
it in [the build task](../tasks/build-optimization.md#accepted-14-day-dependency-cooldown--13-november-2026).

Routine acquisition/resolution uses admitted Cargo 1.100 or a separately admitted
later cohort, `registry.global-min-publish-age = "14 days"` and
`resolver.incompatible-publish-age = "deny"`. Apply the rule before approving
new registry versions, including direct, transitive, host/build and proc-macro
closure changes. Keep ordinary verification frozen. Preserve the exact existing
accepted graph; this decision alone selects no dependency update or new provider.
An imported/manual/bot lock needs reproduction from the accepted baseline and
review of its whole delta before lock/policy/vendor admission.

The threat is a defective or malicious new release of an already-used legitimate
dependency. The Rust Security Response Team's 20 August 2026 arrayref campaign
report gives three short exposure intervals from one campaign. It supports the
conditional usefulness of delaying some rapidly removed releases; it supplies no
Rust-wide detection rate, optimum or measured justification for fourteen days.
RFC 3923's fourteen-day value is an example. David chooses this tradeoff, which
can delay fixes and does not prove aged code safe. The existing intended-upstream,
checksum, patch, licence, advisory and build-time review remains required.

Cargo exempts already-locked versions and permits missing publication times;
git/path/vendor sources and `cargo install` have no equivalent guarantee.
A changed registry version with unverified publication time remains unadmitted
unless covered by a concrete exception. The existing accepted baseline is not
reclassified. Ancestor/home/config/environment/command overrides must not
silently weaken ordinary acquisition.

A verified urgent fix or blocking compatibility issue follows OD-04 with exact
package/version, primary evidence, urgency, age, targets/features and the entire
proposed direct/transitive delta. Only that owned acquisition child may receive
`CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`; retain its exact-graph exception
record and verify subsequent normal invocations use 14/deny. Never persist an
allow, shorter registry override or package exclusion. Removing the variable
cannot retrospectively reject the now-locked versions. No exception is granted
by this general policy.

The [Cargo operations reference](../.agents/skills/environment/dependency-updates/references/cargo-operations.md)
owns the detailed procedure. Configuration, changed-graph integration, isolated
fixture results and product/native qualification are separate evidence layers.
This decision lifts no native/resource, fuzz, storage, UI or post-V1 proof hold.

### URL dependency cooldown exception — 24 November 2026

**Accepted by David under OD-04.** Decision ID `OD-04-URL-20261124`.
David explicitly authorized the early dependency update to clear
RUSTSEC-2026-0592 after reviewing the blocked product verification and
the required dependency pair.

The authorized selection is `url 2.5.8 → 2.5.9` and
`form_urlencoded 1.2.2 → 1.2.3` in the selected Slint graph. It applies
to the GNU and MSVC targets in both default and explicit KE dependency
verification. The guarded precise update may relax publication age
for that Cargo child only. Its complete resolved delta must match the
two approved registry replacements. Ordinary acquisition retains
14 days and `deny`. Product, hosted and native qualification remain
separate verification obligations.
[RustSec fix record](https://rustsec.org/advisories/RUSTSEC-2026-0592.html)
[Fixed release manifest](https://raw.githubusercontent.com/servo/rust-url/v2.5.9/url/Cargo.toml)
[Build owner evidence](../tasks/build-optimization.md#replay-the-integrated-dependency-graphs--24-november-2026)

### Pin-project-lite dependency cooldown exception — 2 December 2026

**Accepted by David under OD-04.** Decision ID
`OD-04-PIN-PROJECT-LITE-20261202`. David answered **“Approve exact exception”**
to the one-update proposal after the configured dependency gate reported the
locked version yanked and primary registry/upstream review found no aged,
nonyanked version compatible with the unchanged graph.

Authorize only `pin-project-lite 0.2.17 → 0.2.19`, crates.io checksum
`f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe`.
The complete 610-package proposal changes only this registry identity and no
other package, dependency edge, manifest, feature, source or provider. Baseline
lock SHA-256 is `7c8b1bd0d043f7866f6c944dcdec97a187dcdb23c1b90a0dc055ccf672a9abb6`;
proposal SHA-256 is `bbce1b21a685af3d2f436ebb48efd51529ea03026ee3986ee9258dab89c6844b`.
These are reviewed proposal bytes, not a generated or accepted replacement lock.
Guarded whole-lock reproduction from the accepted baseline must establish the
actual graph before lock/policy/vendor admission. A different resulting delta
is not approved.

The release was published at 16:29:14 UTC on 2 December, below OD-19's normal
14-day age. Only the exact owned precise-update child may use the existing
age exception. All subsequent ordinary selection retains 14 days/deny; no
persistent override, yank ignore or source/licence/security exception follows.
GNU/MSVC targets and existing workspace features stay unchanged; no crate feature
is added. Default/explicit-KE graph, compiler and behavioral qualification, Windows
native evidence and release approval retain their existing requirements.

[Registry release metadata](https://crates.io/api/v1/crates/pin-project-lite/0.2.19),
[upstream release](https://github.com/taiki-e/pin-project-lite/releases/tag/v0.2.19)
and [immutable changelog](https://raw.githubusercontent.com/taiki-e/pin-project-lite/84b4841c36fc562b54b8c4be8f31d741cf20dc83/CHANGELOG.md)
support the version, yanks and upstream soundness-fix claim; they establish no
NevroTick exploit or completed qualification.
[Build owner](../tasks/build-optimization.md#pin-project-lite-yank-remediation--2-december-2026)
owns guarded resolution and its retained results.

### Curve25519 dependency cooldown exception — 2 December 2026

**Accepted by David under OD-04.** Decision ID
`OD-04-CURVE25519-DALEK-20261202`. David answered
**“Approve exact crypto update (Recommended)”** to the separate exact proposal
after current Roughtime graph admission refused RUSTSEC-2026-0620. The preceding
PPL-only approval supplies no authority for this update.

Authorize only `curve25519-dalek 5.0.0 → 5.1.0`, crates.io checksum
`94c1aa5a9b7626ed65ac0cf5ea9d4f1547af89017fbac20bd4de40022fff516f`.
The complete 610-package proposal changes only that version/checksum; every
other package, dependency edge, manifest, feature, source and provider remains
unchanged. Baseline lock SHA-256 is
`bbce1b21a685af3d2f436ebb48efd51529ea03026ee3986ee9258dab89c6844b`;
proposal SHA-256 is
`62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085`.
These are proposal bytes. The existing guarded precise-update owner must reproduce
the complete lock and exact delta before source/vendor or graph adoption. A
different resulting delta is not approved.

The fixed release was published 29 November at 06:38:12 UTC, below OD-19's normal
14-day age. Only this exact owned update child may receive the age exception.
Subsequent ordinary selection retains 14 days/deny. No advisory/yank ignore,
persistent override, weaker source/licence/crypto policy or native execution
permission follows. Existing GNU/MSVC targets and features stay unchanged.
Preserve both preceding URL and PPL decisions when carrying the accepted baseline.

This is a minor release with additional APIs/performance changes alongside the
fix. Primary source/configuration review excludes the affected AVX-512 backend
under the admitted inputs, but emitted/native exclusion remains unverified. No
current NevroTick signature forgery or exploit was established. Independent
archive/build/macro/source review and all current graph/compiler/Clippy/behavioral,
Windows/native/package/release gates remain required. The configured failure is
retained; a proposal, source review or age exception is no qualification pass.

[Official advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html),
[registry release metadata](https://crates.io/api/v1/crates/curve25519-dalek/5.1.0)
and [immutable changelog](https://github.com/dalek-cryptography/curve25519-dalek/blob/d0d2dd7863decd4db8e05d7c575c16cdca94b83b/curve25519-dalek/CHANGELOG.md)
supply the primary evidence. The [build task](../tasks/build-optimization.md#curve25519-advisory-remediation--2-december-2026)
owns this bounded reproduction and qualification.

### Standalone fixture PPL cooldown exception — 2 December 2026

**Accepted by David under OD-04.** Decision ID
`OD-04-PIN-PROJECT-LITE-FIXTURE-20261202`. David answered
**“Approve exact fixture update (Recommended)”** to the separately reviewed
38-package standalone proposal needed to qualify PR #41. The preceding
610-package root approval is not reused as authority for this distinct lock.

Authorize only `pin-project-lite 0.2.17 → 0.2.19` in
`tools/windows-service-fixture/Cargo.lock`, retaining all 37 other package
records, all dependency edges, manifests, features, sources and providers.
Baseline SHA-256 is
`7946166bf913eabec7b2534d82253a919154c895af9e01e32d8b78a2f70d92fd`;
proposal SHA-256 is
`df0208f2f64fa7c8fb47ed25982fabd144da6a7f08092f75914bdcbf9f323bcb`.
The selected crates.io checksum remains
`f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe`.
These bytes are an inert proposal; the guarded metadata owner must reproduce
this complete lock and exact delta before graph admission. A different delta
or another standalone workspace is not approved.

Only the fixed fixture precise-update child may relax the 14-day publication
age. Preserve the complete containing source snapshot and its relative local
path dependencies, pinned tools, finite quota, metadata-only acquisition,
whole-lock comparison and bookends. Ordinary operations retain 14 days/deny;
no persistent override, yank/advisory ignore, new supplier or weaker licence,
provider, native/security rule follows. Source preparation, portable checks,
actual Windows effects and 90%/95% qualification remain distinct obligations.

The same [registry release](https://crates.io/api/v1/crates/pin-project-lite/0.2.19)
and [immutable upstream changelog](https://raw.githubusercontent.com/taiki-e/pin-project-lite/84b4841c36fc562b54b8c4be8f31d741cf20dc83/CHANGELOG.md)
reviewed for the root update supply release evidence. The
[build task](../tasks/build-optimization.md#standalone-fixture-ppl-reproduction--2-december-2026)
owns the exact nested-lock reproduction; PR #41's existing S3.3 backlog owner
retains its implementation and qualification boundaries.

### serde_json dependency cooldown exception — 7 December 2026

David approved decision `OD-04-SERDE-JSON-20261207` for the root workspace.
The approved proposal has SHA-256
`062c0cb609afa3fcf87fb06587c7bbe8c67a6529ba751b959aaf5ca9fd8f152c`.
It selects `serde_json 1.0.154 → 1.0.157`, index checksum
`debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc`,
and the matching exact pin in the UI manifest. The root proposal retains
all 610 package records and edges apart from this version and checksum.
GNU and MSVC keep the existing target and feature profiles.

The fixed version addresses RUSTSEC-2026-0649 and RUSTSEC-2026-0650.
It was published at 03:08:15 UTC on 7 December, with ordinary eligibility
on 21 December at that time. Only the guarded root precise-update child may
relax the age filter. The standalone fixture and other independent graphs
need their own admission. Keep the earlier URL, pin-project-lite and
Curve25519 decisions in the root history.
[RustSec 0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html)
[RustSec 0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html)
[Registry metadata](https://crates.io/api/v1/crates/serde_json/1.0.157)

The [build task](../tasks/build-optimization.md#serde_json-advisory-remediation--7-december-2026)
owns full-lock reproduction, archive and graph review, and the configured
checks. Native and release acceptance remain open.

### Standalone fixture serde_json cooldown exception — 8 December 2026

David approved decision `OD-04-SERDE-JSON-FIXTURE-20261208` for the
standalone Windows service fixture. The approved proposal has SHA-256
`982fbe397471e835a50b2fbba3208e3ef2d65cc31e0fb43104689985d5f25cc4`.
It selects `serde_json 1.0.154 → 1.0.157` and the matching exact
development pin, with all 37 other package records and all dependency
edges preserved. The selected checksum is
`debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc`.
GNU and MSVC retain their existing feature profiles. The prior fixture
pin-project-lite exception stays in the lineage.

The update addresses the two advisories described in the
[root decision](#serde_json-dependency-cooldown-exception--7-december-2026).
Only the fixed standalone fixture precise update receives this approval.
Guarded reproduction and exact graph readback precede adoption. The
ordinary 14-day cooldown, the root and other independent graphs, and
native, metric and release gates keep their existing requirements.

### Field-offset dependency cooldown exception — 28 December 2026

David approved `OD-04-FIELD-OFFSET-20261228` for one guarded root
workspace update. [Product verification](https://github.com/DavidOsipov/NevroTick/actions/runs/52169962376/job/161322518563)
rejected Slint’s locked `field-offset 0.3.6`. The
[registry](https://index.crates.io/fi/el/field-offset) yanked every
older release satisfying `const-field-offset 0.2.1`’s `^0.3.2` requirement.
It lists `0.3.8` from 27 December 2026 at 20:13:27 UTC. The ordinary
14 days end on 10 January 2027 at 20:13:27 UTC.

From root admission `0389083f…`, update only that package to `0.3.8`
with checksum `ad8997c5852f91b33ca373ba3682ce7bb3f17e42f92b801a138cd9ecec0b596c`.
The [new manifest](https://github.com/Diggsey/rust-field-offset/blob/b9e952d12be13b18dd07997cabdeca0ec5e0c685/Cargo.toml)
drops its `rustc_version` build edge. All 609 other package records, all
manifests, features and both x64 targets remain unchanged. The
[decision receipt](../policy/dependency-age-field-offset-exception.json)
binds the approved lock proposal by SHA-256
`272a03ec72ba2c3a0013025629d13d8c4e70513b6c48a38e9e537345d1b85b69`.
Cargo must reproduce those bytes exactly. Only that precise resolution
child may override age. All yank, source, licence, build, advisory and
qualification checks and the ordinary 14-day policy remain in force.

## 24. OD-20 — supplementary certificate distrust after V1

**Direct owner instruction, 14 November 2026 (Asia/Tbilisi):** postpone OneCRL
and CRLite integration until after V1; record the work in ROADMAP.md and a
detailed document, deciding whether it belongs first, second, third or later.

**Current placement:** third under [OD-16 §20.4](#204-nts-pool-srv-first--29-november-2026),
after MATH-C01 and before MT-0. The original delegated placement on 14 November
was second; the new NTS-SRV stage precedes MATH without changing this dependency. Settle authenticated
trust snapshots, accepted-chain rejection and association-generation invalidation
before expanding concurrent acquisition. MT-0 is not a technical prerequisite:
bounded native-work isolation, admission and actual-completion custody are
already V1 requirements. The current order is actual V1 release → NTS-SRV-C01 → MATH-C01 →
TRUST-C01 → MT-C01 → CLK-C01 → KHR-C01 → GEO-C01 → Android, as amended by
[OD-21](#25-od-21--restricted-local-clock-changing-permissions). OD-02’s 27 November amendment
places RGT-C01 before V1 and retains CHR-0 post-V1. TRUST-0’s placement is the requested engineering judgment,
not a claim that David specified the original number two verbatim.

[TRUST-0](../ROADMAP.md#trust-0--post-v1-certificate-distrust-and-revocation) and
[NV-TRUST-001](plans/post-v1-certificate-distrust.md) plan both mechanisms,
implementing and qualifying OneCRL before CRLite. Root-store removals and
issuance-date constraints have a separately identified policy gap; the two
feeds do not establish complete Firefox trust-policy parity. Selecting their
scope/source and any new root restrictions remains part of the future contract,
not implicit adoption of all Mozilla policy or replacement of Windows stores.

The existing crypto task coordinates TRUST-C01; engine/Windows/delivery and
later DNS tasks retain their actual consumers and evidence. First qualify
additional rejection of the Windows-accepted path. No Windows rejection may be
silently converted into acceptance. A future replacement of only missing native
leaf-revocation evidence with conclusive CRLite evidence is a separate qualified
policy choice under OD-04, not approved here. Freeze a finite budget at stage
entry; an incomplete attempt is not a pass. A documented deferral or replan must
retain unfinished integration and use the existing owner process before queue
advancement. Do not turn the stage into an unbounded general updater project.

**V1 boundary:** this supersedes the earlier research recommendation to complete
these supplemental integrations before V1. Both feed implementations, their
new update mechanism and corresponding native campaigns are deferred until
actual V1 release, NTS-SRV-C01 and MATH-C01; this documentation alone activates
none of them.
No additional V1 release blocker is created. Existing certificate-chain,
hostname, signature, usage, validity, revocation/explicit-distrust, retrieval,
bootstrap, association-lifetime and release requirements retain their current
owners and gates. OPEN-8/R-05 and actual shipping/service qualification remain
open; neither the deferral nor strict laboratory error handling establishes
current cross-vendor distrust coverage. V1 must not claim the deferred feeds.

The dated source comparison supports complementary evidence, not universal
Microsoft delay or a reproduced NevroTick exploit. No production dependency,
feed freshness/polling constant, weaker trust policy, automatic executable
updater, native result or completed integration is selected by this decision.

## 25. OD-21 — restricted local clock-changing permissions

**Owner instruction, 27 November 2026:** investigate whether NevroTick can guide
users through restricting other actors' ability to change the Windows clock,
use Microsoft Learn MCP to research the feature, retain a substantial detailed
plan under docs with sources and future reassessment criteria, link it from the
roadmap and schedule the feature immediately before Khronos.

**Accepted scope of this decision:** documentation and post-V1 work placement:
MT-C01 → [CLK-0 / CLK-C01](../ROADMAP.md#clk-0--restrict-local-clock-changing-permissions)
→ KHR-0 / KHR-C01. [NV-CLK-001](plans/windows-clock-permissions.md) records the
proposed engineering design, threat boundary and finite work. The instruction
does not approve every proposed policy mutation, select a production identity or
claim that NevroTick can exclude an unrestricted administrator, SYSTEM/kernel
compromise or a controlling hypervisor.

At stage entry, reassess the actual released implementation and current Microsoft
guidance, including service identities, effective/existing tokens, managed policy,
package provisioning, recovery and clock-owner compatibility. Reuse W11-W05 and
W11-W10 for the service/broker/lifecycle and complete-package consumers, with UI,
security and independent native review. Then implement and qualify the admitted
optional profile under the detailed plan and record CLK-C01's assessed
implementation/qualification, exact evidence, remaining limitations and explicit
disposition. Incomplete or blocked work is not an implemented/qualified pass;
deliberate deferral or queue reordering requires an explicit owner decision.

**V1 and authority boundary:** mandatory least-privilege process/service isolation,
broker-only product clock effects and supported complete-package provisioning
retain their existing pre-release obligations. Optional host-wide revocation of
other principals' clock-changing rights is the later feature. This decision adds
no V1 release gate, optional-setup substitute for a mandatory protection, new
elevated runtime service or current host mutation. Preserve Core/P0–P7 priority,
RGT-C01 before V1, post-V1 CHR-0's prerequisite, current execution holds and the
hardware/reference boundaries. Sources, assessments and planned checks establish
no implemented protection, benchmark or native pass.

## 26. OD-22 — sanitizer qualification cadence

**Owner instruction, 28 November 2026:** create reusable sanitizer guidance,
schedule its routine use when a coherent module is ready for qualification,
and use every applicable sanitizer before the first software release (V1).

Declare the module's behavior, consumers, planned cases and completion checkpoint
in its existing task. Continue focused behavioral tests and cheap required checks
during implementation. At coherent completion, freeze the candidate and qualify
the applicable affected sanitizer lanes. A named immediate diagnostic question
or a prerequisite needed to admit the next action can justify an earlier bounded
check. This cadence does not require a full campaign after each edit or permit
renaming incomplete work to move its declared qualification gate.

Before V1 release, reconcile ASan, LSan, TSan, MSan and native C/C++ UBSan across
the actual shipped components, dependency/FFI graph and relevant configurations.
Complete all applicable obligations under
[hardening §9.5.3](windows-time-development-hardening.md#953-sanitizer-qualification-at-module-completion-and-before-v1),
using [qa-sanitizer-qualification](../.agents/skills/testing/qa-sanitizer-qualification/SKILL.md).
Every row needs a result or qualified evidence reuse, an evidenced N/A, or an
explicit incomplete disposition with its owner and next condition. An incomplete
required row leaves the release gate open. Missing tools, instrumentation or
permission do not make an applicable obligation N/A. Any weaker release exception
remains David's explicit decision under OD-04.

Evidence that a mechanism is unsupported on the actual native target may justify
a bounded mechanism N/A under §9.5.3; retain the underlying requirement and its
alternative evidence/gaps. An unavailable supported runner is different. No
mechanism exclusion supplies a clean detector result or silently waives an
explicitly required mechanism.

**Same-day applicability refinement:** David requested implementing the reviewed
[additional-mechanism guidance](windows-time-development-hardening.md#954-additional-sanitizer-and-hardening-applicability)
in skills and documentation. Keep one sanitizer coordinator with conditional
manuals and existing data-flow, performance/resources and build/deployment owners.
Select DFSan, RTSan, memory-tagging or LLVM control-flow/stack instrumentation only
for a relevant supported target and declared guarantee or diagnostic question;
the guidance does not adopt every research candidate as a V1 campaign. Native
Windows exclusions retain underlying obligations and separate portable-analysis
questions. Existing CFG/CET integration and qualification remain required, with
startup prerequisites considered during implementation. Preserve current module
contracts, including permitted rejection-path allocations; this amendment adds
no runtime annotation, execution profile or native result.

Reuse evidence only through immutable references and a documented match of the
tested/current source, consumers, graph, configuration, fixtures, tools and
environment relevant to the claim. Rerun invalidated or required fresh checks.
Successful standalone detector controls establish their mechanism, not execution
of an instrumented product graph. Separate incompatible sanitizer builds and
retain independent semantic tests, native Windows memory/resource observations,
coverage/mutation and other required qualification.

The existing module owners retain their execution records; P7 reconciles them
through the [development plan](plans/development-plan.md#p7--final-integrated-acceptance)
and [release parent](../tasks/development-backlog.md#p7-final-qualification).
This decision grants no tool installation, arbitrary runner flags, production
profile change or Windows/fuzz/storage/UI hold lift. OD-10's formal-work deferral
remains distinct. Instruction/source research and historical tool fixtures do not
claim a current product run, completed module, native pass or V1 approval.

## 27. OD-23 — production quorum and evidence policy

**Owner instruction, 29 November 2026 (Asia/Tbilisi), amended in the same
discussion:** after the Chrony, ntpd-rs and NTPsec comparison, David first endorsed
a quorum of three. He then specified **three by default, configurable in Advanced
mode**, with the quorum **strictly less than the number of working NTS servers**,
and requested the GUI prototype and its interaction states be updated. That 29 November amendment then superseded the earlier fixed-floor wording and the earlier three-working-group example; the 2 December amendment below removes its spare-group restriction. Implementation and
qualification remain distinct.

**Accepted requirement, amended 2 December 2026:** Ordinary NTS requires `W >= 2` and `A >= max(q, floor(W/2)+1)` over the complete fresh admitted pre-disagreement working operator population. Apply additionally requires `q <= W` and `W >= 2` against the current proposed set. Default q=3 permits unanimous 3/3, not 2/3; q=1/W=1 remains refused. Preserve saved q, unique-component/common-witness, freshness/current trust, separate physical UTC enclosure and broker authority. No automatic downgrade or removal of dissenters.

Advanced input remains whole number 1..15 under the maximum-16 active-source policy. One vote per operator; plain NTP/Roughtime add no ordinary votes. Separate labelled single-source profile unchanged.

Advanced mode edits a draft through the existing authorized policy-Apply path;
it does not mutate active policy while typing. Show saved and draft values,
working/agreeing counts, the applicable range, default reset, reduced-redundancy
or availability consequences, and pending/refused/stale outcomes. Recheck current
evidence and expected policy revision at Apply and consumption. Simple mode keeps
the active quorum visible in its summary. Source loss never auto-clamps a draft
or saved quorum, reports a save as synchronization, or discards the user's draft.

The same configured quorum, working-count and majority gates apply to ordinary
authenticated evidence reused for exceptional recovery. Passing them grants no
step, wider correction, floor-reset or certificate-verification privilege.
OD-02/OPEN-5/6/8 retain those additional recovery and broker-authority choices.

**Documented engineering direction:** retain the Chrony-derived V1 estimator and
controller; preserve unique-component/common-witness refusal, separate witnesses
from numerical contributors, renew freshness only from useful accepted time
observations, and carry evidence age/generations/expiry to the actual consumer.
Keep statistical precision, selection distance, arithmetic enclosure and a
conditional physical UTC-error envelope distinct. Existing contracts already
require truthful freshness/uncertainty reporting; a smaller overlap or model
variance cannot establish a physical accuracy claim by itself.

**Main quorum principle, 29 November 2026:** preserve four separate decisions:
admit the current source population, establish configured-minimum/majority
agreement, establish a source-fault-qualified whole UTC enclosure, and authorize
the particular consumer/effect. One successful decision cannot stand in for the
next. Keep the configured quorum and frozen pre-disagreement population through
this chain; source loss or inconvenient disagreement never authorizes reducing
the required evidence.

Architecture §7.2.2 supplies a conservative feasible-time reference mechanism:
retain every time hypothesis supported under the declared faulty-group budget,
or a conservative enclosure of all such hypotheses. A narrow maximum overlap
cannot be reused as a physical bound merely because it has many witnesses.
This refines the evidence contract around the retained Chrony-derived estimator;
it selects no replacement estimator, runtime algorithm, numerical fault budget
or new clock writer.

Five qualified ordinary groups are the planning target for the worked q=3, F=1 faulty and O=1 additionally unavailable honest group scenario. Count-only bound `n >= max(max(q,2)+F+O, 2*F+O+1)` gives five, including faulty silence. Provider admission and physical fault model remain open. Freeze finite authorized defaults/reserves, fair progressive acquisition, promotion/retirement independent of agreement, useful acquisition at lost quorum, actual-work bounds and preserved obligations.

**Recommendations still requiring profile qualification or a later decision:**

- Target five qualified groups for the worked count scenario; exact providers, independence, permission, freshness and recovery profile remain R-04/OPEN-CAT-02.
- Use at most one incorrect group as the initial qualification baseline, with
  outages exercised separately and together. Record common-path/reference limits;
  this is a proposed fault model, not an accepted accuracy or availability guarantee.
- Qualify finite observation-age and aged-uncertainty ceilings. The suggested
  `min(3 * anchor_poll_interval, profile_age_cap)` is an experiment candidate only;
  no seconds, ppm, statistical multiplier or physical-error ceiling is adopted.
- Qualify the versioned working population, grouping and retained-majority
  contract for every admitted custom setting. Changing `q` neither approves new
  providers nor removes fault, freshness, uncertainty or consumer-authority gates.

[Architecture §7.2.2](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026)
owns the production contract and useful/refused cases;
[R-02/R-04](nevrotick-research-handoff.md#item-2-implementation-comparison--29-november-2026)
own source evidence and remaining parameter/provider work. The existing
[Core task](../tasks/s1.3-source-selection-readiness.md) and
[joint TODO](../tasks/development-backlog.md#joint-production-decisions--28-november-2026)
retain consumer implementation/qualification, item 3's remaining choices and
items 4–9; OD-02 §4.6 now owns the accepted recovery direction/cadence. The
[v0.4 HTML prototype](nevrotick-design-v0.4/README.md) illustrates the configurable
policy; [GUI handoff](../tasks/slint-gui-handoff.md) owns the later native work.
The HTML simulation does not implement protected persistence, UAC or production
selection and does not lift UI-M0/D1–D3 deferrals. Current fixture
results, controlled Engine observations and this decision do not establish a
production voting path, Windows accuracy or phase completion. MATH-0, execution
holds and the current development order are unchanged.

### 27.1 Correlated-source scope for V1 and deferred clock assurance — 1 December 2026

**Owner instruction:** after the six-report correlated-time review, David accepted
its bounded V1 direction, requested updates to the existing docs/tasks, and
requested a detailed deferred-clock document linked beside Khronos/Ananke in
the roadmap. The reviewed project baseline was `eb138a8f0e2f020ed5749121f5512a57c7b05f37`.
This records that adoption; it does not adopt every proposal in the six inputs.

**Accepted V1 scope:** retain the existing synchronization, strict trust,
agreement, physical-enclosure and exceptional-recovery contracts. Review the
population intended to ship and its complementary reserves under R-04 and
DATA/OPEN-CAT-02. Prefer a curated default composition and reserve order as the
simple baseline. Record operational primary/fallback references, supported
physical reference sites, known overlapping dependencies, provenance, review
dates and explicit unknowns. Administrative operator groups still govern votes;
shared-reference/site/path labels describe different risks.

Complete one bounded admission/scenario table for those intended defaults and
reserves. Do not make complete ancestry for all 113 discovered hostnames a new
release prerequisite. A small deterministic diversity preference may be used
where it fits the existing selector, with stable tie-breaking, hysteresis and
truthful unavailable-diversity reporting; a new optimizer is not required.
Retain useful precision and availability as well as the safety controls.

Exact providers, the recommended five-group target's qualification, production
fault/age/error bounds and automatic source-activation/replacement policy remain
with their existing owners. Catalogue membership or reserve order authorizes no
contact with disabled/unselected entries. Promote a reserve only through
permitted acquisition and fresh admission. Preserve the frozen pre-disagreement
`W`, saved `q`, applicable conflict, original deadlines and consumed work across
replacement; old success statistics supply no present vote. Routine replacement
does not require freezing membership forever.

**Mathematical scope:** correlation alone does not invalidate the existing
deterministic `U_f` enclosure or count-capacity argument. A shared event affecting
several groups consumes that many units of the admitted faulty-group budget.
Cover invalid observations retained over the whole acquisition/projection window,
not just simultaneous faults. Count agreement and physical enclosure retain
separate assumptions; neither supplies clock-write authority. Unknown common
dependencies or faults beyond the admitted model can still produce coherent
wrong agreement. No universal detection deadline or accuracy guarantee is accepted.

**Deferred scope and placement:** preserve a new recurring ordinary witness,
independently retained UTC anchor advanced by qualified elapsed time, adaptive
refresh, generalized runtime fault-family evaluation, ordinary correction veto
and runtime game-theoretic/statistical detector for later evaluation. The
[detailed plan](plans/post-v1-deferred-clock.md) sits with KHR-0 after CLK-C01 and PQC-C01 under [OD-24 §28.1](#281-pqc-placement-before-khronos--5-december-2026);
it adds no serial roadmap stage or V1 gate. Record an explicit scoped disposition
at the existing KHR checkpoint. Warning, prevention and useful recovery require
different evidence; advisory success cannot silently authorize inhibition.

Existing Roughtime bootstrap/exceptional recovery, required mappings, prediction,
broker accounting and conflict handling remain V1 duties. Small diagnostics may
reuse already acquired and qualified evidence without creating new recurring
acquisitions or durable anchors. The new ordinary anchor must not be assumed
to follow primary consensus or obtain an unqualified Windows drift bound.

**Receiving owners and status:** [architecture §7.2.2](windows-time-architecture.md#722-production-quorum-and-evidence-profile--29-november-2026),
[TA §6.4](plans/time-assurance-integration.md#64-correlated-source-v1-scope--1-december-2026),
the [catalogue composition task](../tasks/server-catalogue-and-statistics.md#bounded-v1-default-and-reserve-composition--1-december-2026)
and [TA acceptance refinements](../tasks/time-assurance-integration.md#48-correlated-source-review-integration--1-december-2026)
own the bounded next work. Documentation acceptance qualifies no provider,
runtime consumer, native Windows result or release. Current Core/Engine priority,
all execution holds and the remaining production/native gates remain.

## 28. OD-24 — post-V1 post-quantum cryptography

The original planning direction below is retained as dated history. Its initially unassigned serial placement is superseded by [§28.1](#281-pqc-placement-before-khronos--5-december-2026); the accepted threat scope and implementation/qualification limits remain.

**Owner instruction — 5 December 2026 (Asia/Tbilisi):** after discussing the
Rust Foundation's PQC guidance and its applicability to NevroTick/NTS, David
requested several planning agents and an independent judge to record a PQC
implementation plan in the documentation and roadmap. He assessed passive
recording and later decryption of NevroTick's time traffic as low impact for
this product and directed that the migration be deferred to the roadmap.

**Accepted scope and placement:** prepare
[NV-PQC-001](plans/post-v1-pqc.md) and record
[PQC-0/PQC-C01](../ROADMAP.md#pqc-0--post-v1-cryptography-migration) as a separately
tracked post-V1 security workstream. Implementation and qualification are
deferred until after actual V1 release; its later scheduling remains open.
NTS-SRV-0 → MATH-0 → TRUST-0 → MT-0 → CLK-0 → KHR-0 → GEO-0 → Android keeps the
existing order and exits. PQC-0 is no new predecessor or V1 release gate, and
completion of V1 alone grants no experiment or deployment permission.

**Risk assessment boundary:** preserve the low-impact statement as David's
assessment of passive time-traffic exposure. It neither establishes a measured
risk level nor accepts every cryptographic failure. Active source impersonation,
still-usable or restored NTS key exposure, privacy-sensitive retained data,
Roughtime authentication and signed catalogue/software/update trust need their
own threat and lifetime assessment. Source quorum and time freshness do not
automatically repair a cryptographic break. Existing V1 authentication,
revocation, key-custody, recovery, resource and incident-response duties remain.

**Planning direction:** inventory the actual released crypto graph and consumers;
separate NTS-KE key establishment, peer/certificate authentication, NTS packet
protection and other signed or retained state. Compare interoperable provider
paths under the existing GPL-2.0-only provenance, strict Windows trust,
x86-64-v3, dependency-age, native-completion and qualification contracts.
The plan must name bounded implementation work, independent healthy/refused
cases, truthful negotiated-algorithm reporting and the remaining gaps. Record
PQC-C01 only for its actually implemented and qualified scope; deferred or
unsupported surfaces cannot be reported as protected.

**Choices left open:** the exact provider or maintained adapter, algorithms,
per-source negotiation/fallback policy, migration/retirement rules and deployment
profile require their existing owners and concrete evidence. This decision
selects no dependency, protocol extension, trust relaxation, runtime change or
new signing format. Earlier advice to prioritize PQC within V1 was an engineering
recommendation, not an adopted release requirement.

**Reassessment trigger:** new evidence of an applicable cryptographic break, a
material provider advisory/withdrawal, or a concrete supported interoperable path
may reopen a bounded threat/feasibility review through OD-04. Record what changed,
which consumers are affected, the limited next observation and whether scheduling
needs revision. Such evidence does not automatically start implementation,
change the serial roadmap, authorize live probes or lift any execution hold.
Documentation and independent plan review establish no native or performance
result and no whole-product post-quantum security claim.

### 28.1 PQC placement before Khronos — 5 December 2026

**Owner instruction and disposition:** David requested PQC as the first post-V1 item if it is an easy change, otherwise immediately before Khronos/Ananke. The inspected NevroTick path is not a simple upgrade: [vendored CNG KX](../tools/crypto-cng-lifecycle/vendor/rustls-cng-crypto/src/kx.rs) lists only X25519, SECP256R1 and SECP384R1; [transport](../crates/nevrotick-engine/src/nts_ke_experiment/transport.rs) explicitly constructs that provider; [strict profile](../crates/nevrotick-engine/src/nts_ke_experiment/profile.rs) does not record the proposed negotiated group and authentication provenance. Provider selection/admission, actual integration, interoperability and native/resource qualification remain necessary. This is a source-based scheduling judgment, not a provider or implementation decision.

**Accepted amended order:** actual V1 release → NTS-SRV-0 / NTS-SRV-C01 → MATH-0 / MATH-C01 → TRUST-0 / TRUST-C01 → MT-0 / MT-C01 → CLK-0 / CLK-C01 → PQC-0 / PQC-C01 → KHR-0 / KHR-C01 → GEO-0 / GEO-C01 → Android. This supersedes only the original unassigned placement in OD-24 and immediate CLK-to-Khronos adjacency in earlier scheduling records, including OD-16 and OD-21. Earlier dated decisions and review receipts remain historical evidence. All V1 requirements, current product priority, RGT-C01/CHR-0 dependency and execution holds remain unchanged.

[NV-PQC-001](plans/post-v1-pqc.md) retains the exact bounded work and scoped exit. Begin PQC-0 only after actual V1 release and the accepted CLK-C01 disposition, subject to existing execution and candidate admission. PQC-C01 requires an implemented, qualified hybrid NTS-KE profile with truthful residual classical authentication/AEAD and separate signature migration. A blocked, deferred, or unsupported investigation is not completion; advancing to KHR-0 without PQC-C01 requires an explicit owner decision under OD-04. No blanket PQ security claim, V1 blocker, provider, dependency, policy or experiment is approved by this amendment.
