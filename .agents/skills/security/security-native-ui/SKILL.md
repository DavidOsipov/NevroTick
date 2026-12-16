---
name: "security-native-ui"
description: "Implement or review normal-user UI trust, tray/toast actions, bounded service commands, narrow elevated helper requests, safe text and diagnostic exports."
---

# Keep presentation and privileged authority separate

Read [the security contract](../CONTRACT.md), architecture sections 4.2, 5, 8.3, 12 and 16. Use [implement-native-ui](../../implementation/implement-native-ui/SKILL.md) for native control/accessibility implementation.

Apply architecture section 16.5 first: UI-M0 remains fixture-only, with D1/D2/D3 deferred. The production IPC/effect requirements below apply when their integrations exist; this skill adds no input surface or milestone blocker.

At D2 apply the [session and approval cases](../../../../docs/supporting-reviews/windows-service-security-and-ipc.md#users-sessions-and-approval).
Separate the initiating user, approving actor and other sessions. Pair a
fresh view with a delayed old result after reconnect. Reconcile a lost
protected reply through its owner before showing success.

For tray/toast boundaries, apply [desktop delivery](../../implementation/implement-native-ui/references/desktop-delivery.md):
budget before native work, establish the selected mirroring policy before Show,
and distinguish callback/banner/history cleanup with current observer ownership.
For diagnostic Copy, apply [privacy/logging](../security-privacy-logging/SKILL.md)
before clipboard publication. These mechanisms preserve the canonical feature
scope; they do not add native adapters or qualify unavailable behavior.

For localization, apply the [hostile-catalog boundary](../../../../docs/plans/ui-localization.md#hostile-catalogs-security-amendment--6-november-2026-asiatbilisi).
All JSON/CBOR, including English/generated/signed bytes, is untrusted input.
Catalogs cannot select actions, routes, severity, icons or accessibility state.
Use bounded literal text with each sink's escaping; no automatic markup, fetch or
URI activation. Critical visible/spoken/action wording needs independent
exact-content review or complete admitted English-group fallback. Review meaning
with the owner's closed emoji-free repertoire and narrowly admitted Unicode
controls; no blanket non-ASCII/RTL ban or unrestricted joining-control allowance.
Check decoded catalog text at JSON and CBOR admission, retaining fixed actions
and the last admitted state. Schema/signature
success and the HTML design establish no truthful wording or native UIA result.

1. Treat product user input as potentially malicious with the same care as external programmatic input. Cover typing, paste and direct handler/control bypass, plus displayed service/helper/native results at implemented surfaces. Local, authenticated, administrator or previously accepted origin proves neither payload safety nor current permission. Trace original representation → bounded admission → mandatory shared garde/private domain construction → current trusted-owner guard → IPC/effect. Normal UI stays `asInvoker`; closing/hiding leaves background synchronization running. Enabled controls, signed UI binaries or client-side validation grant no service authority. Receiving trusted service independently validates/authorizes every protected request.
2. Use Slint widgets with explicit semantic exposure and bounded literal text. Separate untrusted server names/errors/source labels from format strings, shell arguments, command identifiers and filesystem/URI effects. Reuse typed action/target policy; construct no shell commands. [OD-13](../../../../docs/nevrotick-owner-decisions.md#17-od-13--slint-as-the-default-ui-toolkit) selects Slint, with narrow Windows adapters; drawn widgets provide no automatic Win32 accessibility or authority guarantee. Toolkit selection waives no dependency/licence or native qualification gate. This UI introduces no WebView, HTML sanitizer or browser policy.
3. Distinguish authentication, certificate-time basis, agreement, freshness, uncertainty and current correction state. Service liveness alone proves no synchronized time. Bootstrap text states unauthenticated date estimate is checking secure servers; system clock has not changed. Never label two hints secure quorum or NTS absolute accuracy guarantee.
4. `Sync now` requests earlier measurement under existing policy; no caller-supplied clock value/server/address. Machine-source, bounds or bootstrap-policy changes use narrow elevated helper; helper rereads authoritative state/expected revision. No user-writable command file, arbitrary path/service/registry/script or general execution API. UAC cancellation preserves policy.
5. Bind exceptional corrections to exact current proposal/evidence/identity/revision/generation and single-use expiry. Present denied/stale/outcome-unknown states honestly; never retry non-idempotent steps to hide lost acknowledgements. UI preferences cannot change machine trust policy.
6. UI generates diagnostic exports from bounded redacted service snapshots/pages. Service endpoints receive no arbitrary output path. Review clipboard, links, drag/drop, file dialogs and error details only where features exist; require no speculative surfaces.

Use applicable real native UI/service paths for changed claims: direct handler requests bypassing control restrictions, malformed and valid-shaped unauthorized/stale inputs, repeated requests against aggregate budgets and useful accepted neighbors. Verify bounded redacted errors, preserved valid state and no forbidden effects. At the relevant post-UI-M0 integration gates, cover allowed/denied identities, UAC cancellation, stale snapshots, keyboard/assistive-technology behavior and service continuity after UI close. UI Automation/accessibility support requires no broad UIAccess or elevation. Report actual actions/sinks, authority owner, visible trust behavior and evidence limits.

Qualify actual GUI token elevation/integrity/privileges for selected launch paths,
including an elevated-parent control; `asInvoker` alone proves no unelevated token.
Keep effective image/DLL policy and establishment phase separate from manifest or
setter presence, under the existing per-role/native/package owners.
