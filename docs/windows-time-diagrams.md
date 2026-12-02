# Rust Windows Time Client — Architecture diagrams

**2 December 2026 owner amendment — operative V1 scope.** Prefer admitted restored NTS or fresh full strict NTS-KE. Separately authorized bounded Roughtime assessment may establish whether the clock is materially wrong; proof of material error is not an acquisition precondition. NTSN, TLS date failure or timeout alone is not proof. Coarse effect only after independent complete Roughtime evidence establishes material error, no independently usable strict NTS recovery exists, and current broker predicates pass. After acknowledged coarse correction use fresh strict NTS; if unavailable retain approximate time with precision pending. No ordinary Roughtime vote, certificate bypass or repeated uncertain effect.

Earlier dated receipts retain their exact historical scope. This records design, not runtime/native qualification or a hold release.

**Plan:** RWTC-ARCH-001, revision 1.4, 28 October 2026  
**Status:** selected design with 29 October owner-decision and 30 October contract amendments; diagrams establish no runtime qualification

These editable Mermaid views are extracted from the [canonical architecture and threat model](windows-time-architecture.md). Keep each diagram in that plan authoritative and regenerate this companion when the architecture changes. GitHub and other Mermaid-capable Markdown renderers display the diagrams directly; the fenced source is also available to edit.

**UI toolkit amendment, 5 November 2026:**
[OD-13](nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit)
selects Slint (winit/software and Fluent-style starting configuration). The
diagrams show the selected process owner; the checked-in Win32 reference is not
yet migrated or replaced by qualified Slint evidence.

**Distribution contract, amended 21 November 2026:** one complete hardened MSIX per
supported architecture is selected for direct distribution outside Microsoft Store with
services. It contains the native UI, engine service, privileged clock broker,
helper and required payloads. One product owns install/update/repair/removal;
runtime process separation does not require separate packages. Architecture
sections 19.4–19.5 distinguish this target from unqualified provisioning, recovery,
signing/trust resolution and actual distributed-artifact evidence. MSI designs remain
alternatives for a later owner decision.

**Release-profile amendment:** [OD-05 §7.9](nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
rejects Store publication and selects complete direct MSIX; signing is deferred
while preparation continues. The [MSIX plan](plans/windows-msix-store.md#7-bounded-continuation-and-existing-acceptance-owners)
separates local mechanics, later signing/trust resolution and actual distributed-artifact
qualification before broad release. [OD-05 §7.7](nevrotick-owner-decisions.md#77-sign-every-supported-shipped-artifact--8-november-2026)
requires all supported individual signatures plus the package; the former
unsigned-MSI/OpenPGP permission is superseded. Requalify Store-dependent signer
assumptions before release. These diagrams specify required
behavior; they prove neither an available MSIX lifecycle hook nor native execution.

The [release policy](release-policy.md) owns support-status proposals, operational
withdrawal and corrective-release recovery. Its procedures and this companion
do not establish an approved support promise or completed rehearsal.

**30 October contract amendment:** the correction sequence now reserves authority durably before the clock effect and records the known outcome before successful acknowledgement. Crash-unknown outcomes follow [architecture §10.2.1](windows-time-architecture.md#1021-durable-authority-reservation-and-uncertain-outcomes); the [critical assessment](supporting-reviews/architecture-contract-review.md) records scope and limitations.

## Reading the views

The runtime view shows where authority changes. The sequence view shows who validates a proposed correction and acknowledges applied state. The validation view traces bounded input through domain construction to current authority and effects. The recovery view separates the selected brokered Roughtime coarse correction from the plain-helper route's isolated TLS date; both retain their own evidence and effect gates. The lifecycle view explains ownership and rollback. Revision 1.4 preserves all five diagram source blocks and their process/installation boundaries. The full review reconciles conditional native HTTP retrieval, entropy exceptions and verifier date-range qualification in the main plan and worksheet; it does not create a new process or package. See the [full review report](windows-time-review.md). Full invariants, threat scenarios, limitations and test gates remain in the main plan.

## 1. Runtime architecture

```mermaid
flowchart TD
    N["Configured NTP and NTS endpoints"]
    O["Local users and processes"]
    subgraph PRODUCT["One installed product"]
        direction TB
        U["Slint UI - normal user"]
        E["Engine service - no clock privilege"]
        B["Clock broker - narrow time privilege"]
        A["Admin helper - elevated on demand"]
        ES[("Engine cache and NTS secrets")]
        BS[("Broker policy and ownership journal")]
    end
    W["Windows system clock"]
    L["SCM and W32Time lifecycle"]
    N <-->|"F1 / BND-1,2: NTP, NTS and TLS"| E
    O -->|"F2 / BND-4: untrusted requests"| U
    O -->|"F2 / BND-4: direct public pipe requests"| B
    U <-->|"F2 / BND-4: authenticated local IPC"| B
    E <-->|"F3 / BND-3: proposals, policy and acknowledgements"| B
    U -->|"F4: request specific UAC action"| A
    A <-->|"F4 / BND-5: authorized policy transaction"| B
    E <-->|"F5 / BND-6: service-owned state"| ES
    B <-->|"F6 / BND-6: protected state"| BS
    B -->|"F7 / BND-7: bounded clock writes"| W
    A -->|"F8 / BND-5,7: installation and restoration"| L
```

The outer box is an **installation boundary**, not a shared privilege boundary. UI, engine, broker and helper run under different effective authorities. The numbered crossings map to the flow inventory in section 14. Other local processes can call the public pipe directly; the official UI is not an authorization boundary. F1 also covers conditional certificate AIA/root/revocation retrieval, potentially performed by delegated Windows services; the held verifier route and actual egress owner must qualify under section 18.7.2. The time-endpoint node is not proof that all retrieval is engine-only or limited to those endpoints. The installer also creates protected files and service configuration, as detailed in section 19.

## 2. Correction request and acknowledgement

```mermaid
sequenceDiagram
    participant U as Slint UI
    participant B as Clock broker
    participant E as Engine service
    participant N as Time sources
    participant W as Windows clock
    U->>B: Request refresh under current policy
    B->>B: Authenticate caller, authorize and coalesce
    B->>E: Request measurements for current generation
    E->>N: Bounded NTP or NTS exchanges
    N-->>E: Untrusted responses
    E->>E: Admit scale, LI, exchange span and generations; select agreement
    E->>B: Typed bounded correction proposal
    B->>B: Check identity, ownership, epochs and total budget
    alt Current proposal is authorized and within bounds
        B->>B: Durably reserve operation identity and authority
        B->>W: Apply permitted correction
        W-->>B: API result and adjustment readback
        B->>B: Persist known outcome; retain unknown on failure
        B-->>E: Return confirmed outcome or explicit unknown
        E->>E: Reconcile confirmed actuation; hold unknown
    else Admission or ownership fails
        B-->>E: Reject with no new clock write
    end
    B-->>U: Coherent status, freshness and reason
```

An API success/readback acknowledges what the backend applied or accepted; it does not itself measure end-to-end UTC accuracy. Publish successful applied-state acknowledgement only after its durable outcome is recorded. Lost acknowledgements and crash-unknown effects follow section 10.2.1; they never authorize a duplicate relative correction. The UI request carries no target timestamp or destination. Both diagrams describe required future behavior, not tested implementation.

[Architecture §10.5](windows-time-architecture.md#105-leap-seconds-and-time-scales)
also gates this sequence by current leap-policy/scale segment and mapping
generation. Silent LI=0 sources may supply ordinary evidence. Windows alone
executes explicit leap events; the broker has no synthetic leap command. During
an event guard no new correction proceeds, and afterward only a fresh compatible
quorum can justify measured-residual correction. A predicted OS leap is not an
`AppliedCorrection` acknowledgement.

## 3. 6.1.1 Input-to-effect validation flow

```mermaid
flowchart TD
    I["IPC bytes or protected file bytes"] --> B["Bounded read and decoder"]
    B --> W["Strict inert wire record"]
    W --> D["Private fallible construction: garde and domain rules"]
    D --> G["Current authority and state guard"]
    C["OS caller identity and broker policy"] --> G
    G --> E["Serialized protected effect"]
    E --> A["Actual result and acknowledgement"]
    B -->|"invalid"| R["Bounded redacted rejection"]
    D -->|"invalid"| R
    G -->|"denied or stale"| R
```

The guard uses trusted caller identity, current policy/ownership and broker-maintained budgets; none is supplied by the wire record as proof. Transport authentication and coarse endpoint access checks already occur before a client is allowed expensive work. Decode and construction failures have no protected effect. A successful clock operation updates the model only through the actual acknowledgement. A file read has a file/schema-specific authority context, not a fabricated IPC caller.

The constructor obligatorily invokes shared garde DTO/settings validation and the
domain rules before publishing a value. Internal function/module contracts carry
unchanged immutable invariants through typed APIs and check transformed outputs
or changed context as required by [architecture section 6.3.1](windows-time-architecture.md#631-contracts-for-every-function-and-module).
This is the adopted design, not an executed application validation result.

## 4. Recovery decision flow

**Recovery amendment — 29 November 2026:**
[OD-02 §4.7](nevrotick-owner-decisions.md#47-brokered-roughtime-coarse-recovery--29-november-2026)
and [NV-TA-001 §9.6](plans/time-assurance-integration.md#96-selected-v1-coarse-recovery--29-november-2026)
select the direct coarse-recovery path below. It mirrors the current
[architecture §8.1](windows-time-architecture.md#81-recovery-order), which owns
all evidence and effect-admission requirements. Eligible cached/strict NTS
retains priority; startup or restart alone supplies no recovery authority.

```mermaid
flowchart TD
    S["Need authenticated time"] --> C{"Usable cached NTS association?"}
    C -->|"Yes"| P["Request fresh protected NTS samples"]
    C -->|"No or rejected"| K["Attempt strict NTS-KE"]
    K -->|"Valid TLS"| P
    K -->|"No independent usable NTS"| D{"Recovery assessment indicated and permitted?"}
    D -->|"No"| H["Holdover or blocked; report cause"]
    D -->|"Yes"| G["Acquire qualified Roughtime enclosure"]
    G --> J{"Material error established, complete evidence and coarse authority pass?"}
    J -->|"No"| H
    J -->|"Yes"| W["Existing broker applies one coarse correction"]
    W -->|"Unknown outcome"| X["Reconcile effect; never replay"]
    W -->|"Acknowledged"| R["Rebase or invalidate mapping"]
    R --> N["Attempt ordinary strict NTS"]
    N -->|"Fresh protected observations"| Q
    N -->|"Failure"| A["Approximate time retained; precision pending"]
    A --> E["Age evidence; retry on effective synchronization period"]
    E --> N
    P -->|"Cached association rejected"| K
    P --> Q{"Fresh evidence meets source policy?"}
    Q -->|"Yes"| B["Broker checks normal correction authority"]
    Q -->|"No"| L["Retain only qualified state; show cause and retry limits"]
    L -->|"If separately indicated/permitted and no usable strict NTS recovery"| D
    B -->|"Authorized"| T["Refine and track; preserve ancestry"]
    B -->|"Rejected"| H
```

The complete qualified Roughtime enclosure must justify the first brokered
coarse effect even if subsequent NTS fails. Preserve original evidence, fault
assumptions, age, uncertainty, saved-floor/supersession rules, current ownership
and cumulative authority at the effect. An acknowledged correction invalidates
old-frame work or uses a qualified rebase; an uncertain outcome requires
reconciliation. Failure of later NTS retains justified approximate time with
precision pending and aged uncertainty, with no automatic rollback or repeated
coarse step. The [shared synchronization-period policy](windows-time-architecture.md#86-exceptional-recovery-and-synchronization-period-scheduling--29-november-2026)
and current protocol/resource limits govern retries. Roughtime adds no ordinary
NTS vote, second privileged writer or TLS-based proof of absolute UTC.

**Separate plain-helper route:** explicit administrator-enabled policy may
collect one or two plain NTP hints for an isolated TLS time provider. It must
pass the existing date/era/floor/delay/agreement rules, preserve normal identity,
chain, signature, algorithm and configured revocation checks, acquire protected
NTS observations with configured agreement, and complete fresh isolated final
validation before an NTS-based broker proposal. The Windows clock remains
unchanged throughout that candidate-time work. Two-helper mode requires both
helpers and cannot silently become one-helper mode. Subsequent NTS success
cannot erase the expired-compromised-key residual or manufacture trusted UTC
from unauthenticated hints.

The [stronger interval-wide isolated verifier](windows-time-architecture.md#1872-certificate-policy-is-a-separate-windows-integration-decision)
is a separately selected alternative, not a universal V1 prerequisite. Ordinary
strict Windows PKI after bounded-error restoration does not prove certificate
or status validity across the complete Roughtime enclosure. The detailed
[architecture §§8.1–8.6](windows-time-architecture.md#8-recovery-when-the-system-date-breaks-tls)
remain authoritative; this diagram adds no numerical policy, implementation,
native qualification or execution-hold release.

## 5. Installation and removal ownership flow

```mermaid
flowchart TD
    P["One complete approved package"] --> V["Preflight complete payload, identities, policy and recovery"]
    V -->|"Fail or required rollback disabled"| X["Stop before clock takeover"]
    V -->|"Pass"| J["Durably record prior W32Time state and ownership generation"]
    J --> O["Quiesce prior owner and activate one broker generation"]
    O --> C{"Activation verified?"}
    C -->|"Yes"| A["One installed product: UI, engine, broker and helper"]
    C -->|"No"| R["Recover transaction using current ownership evidence"]
    A -->|"Update or repair"| Q["Quiesce and validate complete replacement"]
    Q -->|"Compatible and verified"| A
    Q -->|"Failure"| R
    A -->|"Uninstall"| U["Quiesce owned corrections; begin removal"]
    U --> D{"Captured restoration still authorized?"}
    R --> K{"Prior working product can be restored safely?"}
    K -->|"Yes"| A
    K -->|"No"| D
    D -->|"Yes"| W["Restore prior W32Time state and commit result"]
    W -->|"Durable success"| F["Finalize removal of product components or rollback cleanup"]
    W -->|"Restoration failed"| B["Preserve recovery mechanism; report incomplete state"]
    D -->|"No or uncertain"| X2{"Safe removal without restoration established?"}
    X2 -->|"Yes; record later administrator or policy choice"| F
    X2 -->|"No"| B
```

The removal node is a transaction, not an instruction to delete recovery code first: section 11 and section 19.2 require durable restoration results before removing the last recovery mechanism. Update-driven removal of the old version does not release ownership to W32Time. Every rate reset, including cleanup, requires current ownership. A private journal cannot overrule a later administrator or Group Policy decision.

“Prior working product” requires current release eligibility and compatibility
with retained mandatory state, not merely a valid old signature or an earlier
successful run. The [release policy](release-policy.md#6-mandatory-state-compatibility-and-owned-recovery)
separates listing containment, corrective code and owned state recovery.
