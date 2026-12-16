# Windows service security and IPC implementation guide

**Source review · 16 December 2026 · [NevroTick 356b843](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/plans/development-plan.md#L1635-L1642)**

The first question for an installed build is who can provision the Engine and
Broker, then recover the machine with both services stopped and no GUI.
The first question for an IPC change is which component can still authorize
or observe an operation after the original connection disappears.

Use the row for the component you are changing. The comparisons cover 14
repositories in Rust, C++ and C#. The [earlier Rust review](windows-rust-ipc-upstream-lessons.md)
covers pipe observation, completion and status delivery in ten other projects.
This follow-up reviews source and test designs only. It adds no runtime
dependency, executable code, installation choice or native result.
[Development §7](../plans/development-plan.md#current-v1-continuation) controls
work order and holds. The [architecture](../windows-time-architecture.md#5-secure-local-ipc)
and owner decisions govern any difference with upstream.

| Work and owner | Start here | Observation that matters |
| --- | --- | --- |
| W11-W05/W11-W10, S0.6 | [Installed identity](#installed-identity-and-service-privileges) and [recovery](#recovery-with-no-interactive-user) | An independent observer identifies the actual starting tokens and the actor that settles an outstanding machine obligation. |
| W11-W05, P3 | [Peer and request identity](#peer-and-request-identity) | Which connected instance supplied the request, and what can its actual actor do now? |
| S0.5 D2, P5 | [Users and sessions](#users-sessions-and-approval) and [status](#status-across-reconnect-and-upgrade) | The intended user sees a fresh result from the current instance. |
| OPEN-4, S2.1/S2.2 | [Original channel loss](#three-different-disconnects) | Observe history and freshness at the final Core writer. |
| S0.7, P3/P4 | [Uncertain effects](#three-different-disconnects) and [Stop](#shutdown-and-bounded-work) | Account for one operation across cancellation, restart and recovery. |
| Conditional P0 evaluation only | [Local RPC](#when-to-evaluate-local-rpc) | An alternative must meet the same identity, resource and retirement contracts. |

## Installed identity and service privileges

**What is open.** In the [installed ScmFixture observation](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/tasks/windows11-integration.md#L27459-L27492)
on build 26100.10075 the elevated guest login could query Engine and read its
descriptor. An isolated `SERVICE_CHANGE_CONFIG` open returned error 5.
That run stopped before Broker and did not exercise the standard user.
[A separate refusal before enrollment](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/tasks/windows11-integration.md#L28263-L28279) executed zero
standard-user tests. Preserve those scopes. Neither observation resolves
all possible provisioners or the two supported Windows families.

The [MSIX schema](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop7-service) exposes three start accounts. It has no direct
virtual-account selection. A [service SID](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_sid_info) adds an identity to a token
for access control. Two LocalService processes with distinct service SIDs
still share the underlying account. [Required privileges](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_required_privileges_infow) filter
the token at service start. Services sharing a process receive the union.
The [service object's access rights](https://learn.microsoft.com/en-us/windows/win32/services/service-security-and-access-rights) separately govern who may
[change its configuration](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-changeserviceconfig2w).

Trace four observations separately under [§4.1.1](../windows-time-architecture.md#411-service-privilege-profiles).

1. Inspect the actual package and registration for the fixed role. Identify the supported provisioning actor and exact operation rights before activation.
2. Compare the SCM configuration with the [role-specific privilege list](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/crates/windows-platform/src/privilege_observation.rs#L73-L116). Prove protection was already effective before ordinary work could start.
3. On the first admitted start and after repair or restart, observe separate processes, service SIDs and complete primary tokens. Engine has only `SeChangeNotifyPrivilege`. Broker adds only `SeSystemtimePrivilege`, disabled outside the authorized clock scope. An extra disabled privilege still differs from the selected profile.
4. Correlate the independent observer with an allowed operation and a refused one under the actual actor. Record configuration, token and operation outcomes separately. Keep any observer-only rights out of both runtimes.

### What installer projects actually demonstrate

| Pinned source | Borrow | Limit |
| --- | --- | --- |
| Microsoft WSL · C++ · [MSIX declaration](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/msixinstaller/AppxManifest.in#L49-L51), [optional MSI input](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/msixinstaller/CMakeLists.txt#L1-L13), [runtime service](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/msipackage/package.wix.in#L297-L307) | Trace each artifact to the service it owns. Compare [compiled action ordering](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/test/windows/wsl/InstallerTests.cpp#L807-L842), [configured and running process state](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/test/windows/wsl/InstallerTests.cpp#L363-L402) and [failed upgrade rollback](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/test/windows/wsl/InstallerTests.cpp#L1079-L1122). | MSIX registers `WslInstaller` as LocalSystem. MSI configures `WSLService`. The rollback case uses a test-only action. Neither establishes a direct-MSIX provisioner. This extends the [earlier WSL comparison](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/plans/windows-msix-store.md#L1275-L1296). |
| Windows OpenSSH · [service authoring](https://github.com/PowerShell/openssh-portable/blob/588d479731d60973ff1a5a4e6b2b18b55667c188/contrib/win32/install/server.wxs#L32-L53) and [checked deferred action](https://github.com/PowerShell/openssh-portable/blob/588d479731d60973ff1a5a4e6b2b18b55667c188/contrib/win32/install/server.wxs#L79-L84) | Inspect the sequence between registration and privilege configuration. Compare it to the actual first start and reinstall. | A source declaration after `InstallServices` alone cannot establish when a process started or what its token contains. |
| WiX · C# [compiler records](https://github.com/wixtoolset/wix/blob/2ff75ae8837ddc5957a175ade87df5cd67e7b6f3/src/wix/WixToolset.Core/Compiler_Package.cs#L2933-L2960) and C++ [old recovery settings](https://github.com/wixtoolset/wix/blob/2ff75ae8837ddc5957a175ade87df5cd67e7b6f3/src/ext/Util/ca/serviceconfig.cpp#L292-L319), [rollback record before change](https://github.com/wixtoolset/wix/blob/2ff75ae8837ddc5957a175ade87df5cd67e7b6f3/src/ext/Util/ca/serviceconfig.cpp#L371-L382), [rollback application](https://github.com/wixtoolset/wix/blob/2ff75ae8837ddc5957a175ade87df5cd67e7b6f3/src/ext/Util/ca/serviceconfig.cpp#L502-L540) | Test configuration fields independently. Preserve the prior owned state before changing it and independently read it back after recovery. | The utility action concerns service failure actions. Its flush does not establish power-loss durability of the NevroTick journal. |

[Windows Installer configuration records](https://learn.microsoft.com/en-us/windows/win32/msi/msiserviceconfig-table) distinguish service SID,
privileges and install events. Microsoft's [specific recovery-action warning](https://learn.microsoft.com/en-us/windows/win32/msi/msiconfigureservices-action)
does not establish that every field fails. These MSI comparisons inform tests.
[OD-05](../nevrotick-owner-decisions.md#79-direct-msix-distribution-microsoft-store-rejected--21-november-2026)
retains a complete direct MSIX. An MSI or hybrid delivery change requires an owner decision.

## Recovery with no interactive user

The [current profile](../plans/windows-msix-store.md#78-owner-selected-sandbox-proof--29-november-2026)
examines retained main-package code plus an independent Windows task. Keep
the existing [four lifetimes](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/plans/windows-msix-store.md#L1527-L1551) together. Failure to identify
a supported provisioner or invoker ends that candidate with a specific blocker.

| Evidence | Read in source | Discriminating observation |
| --- | --- | --- |
| Compatible executable code | Windows App SDK · [package set check](https://github.com/microsoft/WindowsAppSDK/blob/9f298e0e3b74ec82e3565a16538c6d86f4f5b8ca/dev/PackageManager/API/M.W.M.D.PackageDeploymentManager.cpp#L243-L266), [older versus newer registration](https://github.com/microsoft/WindowsAppSDK/blob/9f298e0e3b74ec82e3565a16538c6d86f4f5b8ca/test/PackageManager/API/PackageDeploymentManagerTests_IsReady.cpp#L104-L126), [pending update](https://github.com/microsoft/WindowsAppSDK/blob/9f298e0e3b74ec82e3565a16538c6d86f4f5b8ca/test/PackageManager/API/PackageDeploymentManagerTests_IsPackageRegistrationPending.cpp#L81-L115) | A newer registration can satisfy a readiness query for an older package. Record the exact activated version, publisher, dependency closure and journal compatibility. A ready set alone cannot identify the recovery executable. |
| Independent invocation | Chromium Updater · [principal selection](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/chrome/updater/win/task_scheduler.cc#L430-L450), [task readback](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/chrome/updater/win/task_scheduler.cc#L321-L353), [child signal and exit](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/chrome/updater/win/task_scheduler_unittest.cc#L131-L169) | Check the task definition, actual activation and final settlement independently. A child signal is intermediate evidence. Require a fresh compatible process with no UI, observer launch or surviving service. |
| Current authority | [Task security context](https://learn.microsoft.com/en-us/windows/win32/taskschd/security-contexts-for-running-tasks), [task hardening](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-security-hardening), [registration results](https://learn.microsoft.com/en-us/windows/win32/api/taskschd/nf-taskschd-itaskfolder-registertaskdefinition) | Record the exact registration result, principal, action type, effective token and protected task/folder rights. Successful registration can carry warnings about triggers or logon. An executable and a shared COM host have different privilege behavior. |
| Protected data and retirement | WinGet · [experimental resume path](https://github.com/microsoft/winget-cli/blob/6fbe43b96503c669dbc4640806d6ef0067f65754/src/AppInstallerCLICore/Workflows/ResumeFlow.cpp#L10-L35), [version and attempt checks](https://github.com/microsoft/winget-cli/blob/6fbe43b96503c669dbc4640806d6ef0067f65754/src/AppInstallerCLICore/Commands/ResumeCommand.cpp#L76-L116), [mismatched version](https://github.com/microsoft/winget-cli/blob/6fbe43b96503c669dbc4640806d6ef0067f65754/src/AppInstallerCLITests/ResumeFlow.cpp#L44-L79), [exhausted attempts](https://github.com/microsoft/winget-cli/blob/6fbe43b96503c669dbc4640806d6ef0067f65754/src/AppInstallerCLITests/ResumeFlow.cpp#L230-L276) | Reject incompatible state, preserve the original obligation and bound re-entry. The attempt test skips without its required privilege. Do not adopt RunOnce, a user override or command replay as unattended recovery. |

Microsoft distinguishes [registration from retained staged content](https://learn.microsoft.com/en-us/windows/msix/package/package-lifetime)
and calls [package-set readiness](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.windows.management.deployment.packagedeploymentmanager.ispackagesetready?view=windows-app-sdk-2.0) a quick check. Exercise the
[existing A/B counterexample](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/plans/windows-msix-store.md#L1584-L1598) with A holding an unresolved
dummy obligation and B satisfying version criteria but unable to consume it.
Pair it with a compatible B. In both cases account for the original journal,
current ownership, successor or policy changes and the last usable recovery path.
Only confirmed settlement or qualified transfer permits retirement.

At [W11 §4.44](../../tasks/windows11-integration.md#444-w32time-handover-and-surviving-recovery-in-sandbox--29-november-2026)
compare removal with services running and already stopped. Separate deregistration,
Reset, repair and update. Preserve the exact prior W32Time state across upgrades.
Keep guest handover behind the existing inert checks and authorization.
Only the lifecycle owner handles W32Time. This review exercises no guest or host.

## Peer and request identity

Study both ends. A connection can be genuine while a particular request is
no longer authorized. Start with the [operation matrix](../windows-time-architecture.md#421-service-management-admission-and-administrative-recovery)
and [native contract](../windows-time-architecture.md#54-native-ipc-implementation-and-qualification).

| Interface | Eligible request | Where to check it |
| --- | --- | --- |
| Public UI ↔ Broker | Redacted status or an argument-free, coalesced `Sync now` under existing configuration | Apply interactive-user policy and bounded work. Verify the current server before trusting status. Neither request supplies a time, changes policy or authorizes a step. |
| Protected management | A specific supported policy edit, diagnostic operation or exceptional approval | Require the admitted installed component and current elevated or delegated actor for that verb. Recheck the operation, generation, revision, expiry and any single-use approval at the effect owner. Service lifecycle stays with the designated elevated owner. |
| Private Engine ↔ Broker | A bounded proposal from the intended current Engine | Check the actual component, service identity, generation, sequence and source context. Broker owns expiry, policy and cumulative accounting. Authentication of the Engine cannot establish UTC correctness. |

Use separate Rust request types or equivalent closed dispatch for the three
logical interfaces. Shared framing does not require a common command enum or
three physical pipe names. Map each admitted variant to one handler and one
observable result. Keep [message bounds and duplicate handling](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/windows-time-architecture.md#L705-L713).

### Connect and dispatch

1. **Retain the endpoint.** Devolutions PEDM in Rust couples [specific client rights](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm-shared/src/pipe.rs#L33-L53) to [server creation](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm/src/api/pipe.rs#L33-L77). [OpenInstance and accept_loop](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm/src/api/pipe.rs#L99-L198) keep track of live instances across replacements. PowerToys in C# [keeps the connected instance during replacement](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/src/modules/powerdisplay/PowerDisplay.Ipc/CliPipeServer.cs#L122-L189) and [tests overlap and retry](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/src/modules/powerdisplay/PowerDisplay.Ipc.UnitTests/CliPipeServerTests.cs#L111-L204). Exercise initial acquisition, handoff, failed replacement and loss of the last owned instance. Invalidate readiness on total loss and require fresh admission. Preserve the service SID, local restriction, [specific access rights](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights) and finite listener capacity.
2. **Identify the connected server.** Compare the [Devolutions connector](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm-shared/src/client.rs#L68-L103), [owner and SCM correlation](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm-shared/src/pipe.rs#L60-L95) and [native tests](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm/src/api/pipe.rs#L600-L641). Its client permits impersonation. NevroTick uses identification-level QoS and neither runtime gets broad impersonation privileges. [SCM process information](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-queryservicestatusex) may lag or be invalid during start or stop. Bind the actual connection to current service, process and token evidence with stable handles. If that evidence cannot be established for the intended ordinary caller, report the precise missing observation. A matching PID alone is insufficient.
3. **Bind one request.** Microsoft scopes [pipe impersonation](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-impersonatenamedpipeclient) to the last message read. Trace NevroTick's fixture [CompletedFirstRead](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/tools/windows-service-fixture/src/native_pipe_read.rs#L93-L126) into [token capture and reversion](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/tools/windows-service-fixture/src/native_pipe_identity.rs#L158-L180). Keep the original read and endpoint together. Serialize attribution before further reads, disconnect or reuse. Revert before async suspension or dispatch. [Failed reversion](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/windows-time-architecture.md#L756-L772) is fatal to the process. Check changed identity between fragments and between consecutive requests. Fixture attribution alone leaves installed component admission open.
4. **Construct only an admitted target.** PowerToys [checks before RPC attachment](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/src/modules/MouseWithoutBorders/App/Class/IpcChannel.cs#L93-L130), [inspects the peer](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/src/settings-ui/Settings.UI.Library/Utilities/NamedPipePeerVerification.cs#L104-L195) and [tests refusal and reconnect](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/src/modules/MouseWithoutBorders/MouseWithoutBorders.UnitTests/SettingsIpcIdentityTests.cs#L138-L253). Count zero target constructions for rejected connections and a fresh one on valid reconnect. Preserve the distinction between failure of a protected capability and ordinary permitted status. Its interactive settings process has different session assumptions from a Session 0 service.

## Users, sessions and approval

[Interactive services guidance](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services) separates the GUI from service
execution. [UAC credentials](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works) may identify a different administrator.
Use [profile-separated elevation](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/windows-time-architecture.md#L621-L635) and the
[W11 handoff](../../tasks/windows11-integration.md#configuration-and-elevation-review--24-november-2026).

- **User A requests, administrator B approves, session C stays open.** Keep A's settings and replies with A. Authenticate B for the exact operation. Observe machine policy from the Broker. Repeat with a second session of A. Neither C nor a later connection inherits a pending request or approval. UAC cancellation leaves policy unchanged.
- **Policy changes during review.** Chromium Updater [separates ordinary checks from installation rights](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/docs/updater/design_doc.md#L882-L903) and [checks a method in the server](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/chrome/updater/app/server/win/com_classes.cc#L645-L668). HCSBox, an experimental C++ comparison, [separates inspection and submission](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/GuestFilesystemInventoryRpcClient.cpp#L179-L214), [checks the grant](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/ManagedPowerDelegation.h#L81-L114) and [reserves a sequence and checks again](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/RuntimeService.cpp#L2075-L2110). Adapt its [changed-actor, revision and generation tests](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/Tests/ManagedPowerDelegation.Tests.cpp#L24-L74). Revoke a product grant after admission but before the final check and expect zero protected effects. Compare [live and restarted policy](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/test/windows/wsl/PolicyTests.cpp#L339-L397). A prior approval never survives its invalidation. Keep Broker-measured expiry and the [separate Windows token lifetime question](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/windows-time-architecture.md#L699-L703). A sequence or submitted result alone cannot prove durable settlement.
- **One session ends.** WSL [routes logoff](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/src/windows/service/exe/ServiceMain.cpp#L236-L258) and [detaches the session before shutting it down](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/src/windows/service/exe/LxssUserSessionFactory.cpp#L112-L146). Its [lookup by user SID](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/src/windows/service/exe/LxssUserSessionFactory.cpp#L175-L225) illustrates why the two-session control matters. On logoff, retire that session's UI work and preserve other sessions and unattended synchronization. An RDP disconnect alone does not establish logoff. On [service Stop](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/src/windows/service/exe/LxssUserSessionFactory.cpp#L38-L71), withdraw admission for that service and retire all its outstanding work.

## Status across reconnect and upgrade

[Slint D2](../../tasks/slint-gui-handoff.md#service-readiness-and-reconnection)
owns live behavior. UI-M0 remains fixture-only. Report SCM state, authenticated
IPC availability, snapshot freshness, measurement agreement and last confirmed
correction separately. The following are reusable test schedules.

| Upstream behavior | Adaptation and expected result |
| --- | --- |
| RustWTM [typed requests](https://github.com/RustWTM/RustWTM/blob/ea304658b9038c0a213ca050df2f491d1dd633ea/crates/wtm-ipc/src/lib.rs#L56-L88), [GUI fetch](https://github.com/RustWTM/RustWTM/blob/ea304658b9038c0a213ca050df2f491d1dd633ea/crates/wtm-gui/src/backend.rs#L2682-L2698), [server dispatch](https://github.com/RustWTM/RustWTM/blob/ea304658b9038c0a213ca050df2f491d1dd633ea/crates/wtm-service/src/ipc_server.rs#L279-L319) and [framing tests](https://github.com/RustWTM/RustWTM/blob/ea304658b9038c0a213ca050df2f491d1dd633ea/crates/wtm-ipc/src/lib.rs#L665-L715) | Delay the first snapshot while status is available. Change the service instance between snapshot and events. Keep unavailable or stale fields explicit and reconcile the gap before combining results. Preserve strict parsing and per-effect checks. Its [unverified development mode](https://github.com/RustWTM/RustWTM/blob/ea304658b9038c0a213ca050df2f491d1dd633ea/crates/wtm-ipc/src/lib.rs#L540-L557) cannot admit a production peer. |
| Azure Guest Proxy Agent (Rust) [service](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/proxy_agent/src/service/windows_main.rs#L24-L89) and [extension](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/proxy_agent_extension/src/service_main/windows_main.rs#L23-L70) separate [application and SCM health](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/proxy_agent_extension/src/service_main.rs#L297-L347), label [status origin](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/proxy_agent_shared/src/proxy_agent_aggregate_status.rs#L134-L187) and check [age and version](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/proxy_agent_extension/src/service_main.rs#L871-L919) | Keep a running service with an old snapshot distinct from a fresh response with insufficient agreement. Label any history as historical. Avoid adopting its [Azure HTTP path](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/proxy_agent_extension/src/service_main.rs#L694-L711), file fallback as authority or UTC age calculation. Use the correct [monotonic time domain](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps) and invalidate generations across resume. |
| PowerToys [pauses a read across reset and posts twenty notifications](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/src/settings-ui/Settings.UI.UnitTests/MouseWithoutBordersPairingPresentationTests.cs#L117-L146) | Pause A, reset to B with the same numeric revision, post a burst, release A last. The old value never appears as current. For the single-flight design expect one coalesced replacement read, no overlap and a current B result. Twenty is a test input, independent of the production queue limit. |
| ProtonVPN Windows compares [client, running-service and installed file versions](https://github.com/ProtonVPN/win-app/blob/52b9967ae9b196117adce7a52774dc148672b72c/src/ProcessCommunication/Service/ProtonVPN.ProcessCommunication.Service/NamedPipeAuthorizationMiddleware.cs#L74-L114), [rebuilds channel proxies](https://github.com/ProtonVPN/win-app/blob/52b9967ae9b196117adce7a52774dc148672b72c/src/ProcessCommunication/Client/ProtonVPN.ProcessCommunication.Client/GrpcClient.cs#L63-L97) and [restarts listeners](https://github.com/ProtonVPN/win-app/blob/52b9967ae9b196117adce7a52774dc148672b72c/src/Client/Logic/Services/ProtonVPN.Client.Logic.Services/ClientControllerListener.cs#L56-L105) separately | Record installed and running identities independently for GUI, Engine and Broker. Negotiate supported operations, reacquire a current snapshot and reconcile subscriptions across the gap. Bound the whole reconnect episode. Avoid copying path-based trust, automatic service control or a wall-clock restart window. |

**Update controls.** Pair matching versions with old GUI/new services,
new GUI/old services, mixed Engine/Broker, and installed B with A still running.
For each, vary protocol compatibility independently of release admission.
Compatible public reads may proceed only through an admitted route. An unknown
major yields a compatibility result. A protected effect requires all current
guards and compatible state. Reconnect never resubmits an old mutation.
Firefox [normalizes several historical formats](https://github.com/mozilla-firefox/firefox/blob/9e629cbc757c6d560dd680dfeca2063fea8cc4ea/toolkit/components/maintenanceservice/workmonitor.cpp#L46-L97) in a
[version-aware parser](https://github.com/mozilla-firefox/firefox/blob/9e629cbc757c6d560dd680dfeca2063fea8cc4ea/toolkit/components/maintenanceservice/workmonitor.cpp#L140-L224). Keep explicit protocol versions,
closed schemas and a defined disposition for every supported pair.

## Three different disconnects

Use a controlled observer at the actual consumer. Preserve the first failure,
operation ID, original connection and generation, deadline, ownership of
outstanding work and final resource counts. Redact personal and credential data.
A missing observer, skipped case or zero dispatch leaves that result open.

| Event | Healthy control | Interrupted case and decision |
| --- | --- | --- |
| The GUI goes away | A current snapshot renders for the initiating user. | End only the UI subscription. Unattended service work continues. Reconnect authenticates a new instance and obtains current state. A pending administrative result requires reconciliation. |
| The original Engine–Broker channel disappears before a Core write | An eligible original publishes once. A genuine reissue goes through its own admission. | Keep Broker alive, the original event clear and omit a close acknowledgment. Lose the original after preparation but before publication. A replacement with equal numeric revision cannot renew freshness or add a history row. |
| A Broker effect may have happened before the reply disappeared | One reserved operation reaches a durable outcome and a matching receipt. | Query the same operation identity. Keep the original charge. Never retry a relative step on the strength of a missing acknowledgment. An uncertain outcome stays charged and blocks conflicting effects. |

**OPEN-4.** Follow [the existing publication task](../../tasks/engine-transport-pilot.md#original-channel-loss-at-core-publication)
and [OpenVMM and Mio](windows-rust-ipc-upstream-lessons.md#pipe-lifecycle-comparisons).
Show which mechanism orders withdrawal against the actual Core history and
freshness update. An earlier poll, a handler finishing, a live Broker or a new
connection cannot establish that order. The [prior lab](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/docs/plans/development-plan.md#L1607-L1611)
used an elevated account and a private acknowledgment. Independent loss
observation with intended service tokens remains open.

**Broker outcomes.** Apply [§10.2.1](../windows-time-architecture.md#1021-durable-authority-reservation-and-uncertain-outcomes)
with a controlled effect recorder before any separately authorized native case.

| Pause or interruption | Independent expected observation |
| --- | --- |
| Reservation fails or durability is uncertain before the call | Zero clock calls. No applied receipt. Preserve an unresolved reservation if its persistence is unknown. |
| Authority changes after reservation and before the call | The final guard prevents the effect. Settle only through the defined durable no-effect transition. |
| The call completes but the outcome write fails | The observer may have seen the call. The Broker reports uncertainty and retains the charge. A wall-clock reading cannot identify that operation. |
| Outcome is durable but reply is lost, then client reconnects | Return or reconcile the recorded outcome for that identity. The effect count stays at one. Only the matching acknowledgment can advance the Engine's applied model. |
| A finite slew is interrupted | Distinguish reserved allowance, actual integrated delivery, uncertainty and cancellation. Restart never restores already consumed allowance. |

Chromium's [progress and completion callbacks](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/chrome/updater/app/server/win/updater_idl.template#L81-L87) distinguish stages.
Firefox [cross-checks process exit with persistent update status](https://github.com/mozilla-firefox/firefox/blob/9e629cbc757c6d560dd680dfeca2063fea8cc4ea/toolkit/components/maintenanceservice/workmonitor.cpp#L368-L427).
Its [service test manifest](https://github.com/mozilla-firefox/firefox/blob/9e629cbc757c6d560dd680dfeca2063fea8cc4ea/toolkit/mozapps/update/tests/unit_update_binary/xpcshell_service.toml#L1-L25) skips MSIX. Borrow the independent
observation, keeping the Broker journal as the product authority.

## Shutdown and bounded work

**Reproduce a handler that outlives its connection.** Microsoft's C#
StreamJsonRpc exposes [transport and dispatch completion](https://github.com/microsoft/vs-streamjsonrpc/blob/b49d88f40df2fe5bffcf4fa70ea4cf2e7da4bbea/src/StreamJsonRpc/JsonRpc.cs#L608-L639).
Its [test pauses a handler, disconnects and then releases it](https://github.com/microsoft/vs-streamjsonrpc/blob/b49d88f40df2fe5bffcf4fa70ea4cf2e7da4bbea/test/StreamJsonRpc.Tests/JsonRpcTests.cs#L2419-L2430).
The [dispatch count drops before the reply is sent](https://github.com/microsoft/vs-streamjsonrpc/blob/b49d88f40df2fe5bffcf4fa70ea4cf2e7da4bbea/src/StreamJsonRpc/JsonRpc.cs#L3172-L3205).
[Cancellation tests](https://github.com/microsoft/vs-streamjsonrpc/blob/b49d88f40df2fe5bffcf4fa70ea4cf2e7da4bbea/test/StreamJsonRpc.Tests/JsonRpcTests.cs#L1207-L1252) also allow a result or error to win.
Record transport completion, handler completion, native retirement, durable
outcome and reply delivery separately.

- Pause a public reader, exhaust its admitted work allowance and request a bounded private operation plus Stop. Check independent private/control capacity, bounded public coalescing or refusal, and release of every original permit exactly once. A replacement must not inherit a retired operation's response. Use the existing profile, without adopting upstream queue sizes.
- Pair an ordinary completion with cancellation requested just before completion. [CancelIoEx](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelioex) requests cancellation and can race success. Keep the original operation, buffers and charge through actual terminal completion. On uncertain retirement follow the existing recovery owner. A UI deadline cannot release native storage.
- Compare the [Devolutions shutdown sequence](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/devolutions-agent/src/service.rs#L130-L173) and [ProtonVPN endpoint advertisement](https://github.com/ProtonVPN/win-app/blob/52b9967ae9b196117adce7a52774dc148672b72c/src/ProcessCommunication/Service/ProtonVPN.ProcessCommunication.Service/GrpcServer.cs#L157-L188). Withdraw readiness, stop admissions and account for in-flight work and recovery before the designated owner reports [SERVICE_STOPPED](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-setservicestatus) once. A runtime timeout by itself supplies no cleanup evidence.

## When to evaluate local RPC

[Architecture §5.1](../windows-time-architecture.md#51-transport-requirements)
retains local named pipes first. If the intended caller cannot establish the
connected server's identity, preserve that precise result before evaluating
`ncalrpc`. Apply the same operation matrix and disconnect cases.

- HCSBox [binds a local endpoint and supplies an expected SID](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/GuestFilesystemInventoryRpcClient.cpp#L81-L132). Compare its [typed interface](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/GuestFilesystemInventory.idl#L10-L47), [interface checks](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/GuestFilesystemInventoryRpcServer.cpp#L14-L55) and [per-call admission](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/NanaBox/GuestFilesystemInventoryRpcServer.cpp#L150-L192). A shared LocalSystem SID cannot identify our exact installed Broker. [RPC security QoS](https://learn.microsoft.com/en-us/windows/win32/api/rpcdce/ns-rpcdce-rpc_security_qos_v3_w) limits the local mutual-authentication hint to dynamic endpoints with mutual authentication. Do not count that hint on a fixed endpoint. HCSBox uses static identity tracking. Another call on that binding cannot establish a change of Windows identity or current grant validity. Qualify rebinding and per-operation authorization separately.
- [RpcServerRegisterIf3](https://learn.microsoft.com/en-us/windows/win32/api/rpcdce/nf-rpcdce-rpcserverregisterif3) gives `MaxRpcSize` no effect on `ncalrpc`. For auto-listening interfaces `MaxCalls` is best effort. Keep bounded representations before allocation, independent admission limits and observed resource ceilings. Measure simultaneous outstanding calls and retained bytes under a slow reader.
- [RPC cancellation](https://learn.microsoft.com/en-us/windows/win32/api/rpcasync/nf-rpcasync-rpcasynccancelcall) can race normal completion. Compare [retained call storage](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/GuestTool/GuestFilesystemAsyncRpc.h#L48-L99) and [simulated timeout](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/Tests/GuestFilesystemAsyncRpcLifetime.Tests.cpp#L100-L130) and [late-response tests](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/Tests/GuestFilesystemAsyncRpcLifetime.Tests.cpp#L184-L218). These exercise lifetime logic. Independently qualify native completion, finite retirement and effect reconciliation.

## Reuse and evidence

Prefer the smallest useful test schedule or independently written Rust
implementation. The links pin the inspected revisions. They grant no automatic
approval to copy code. Before a port, record the exact file, symbol, revision,
applicable notices, generated or third-party inputs, target crate and distribution
terms under [development §4](../plans/development-plan.md#4-evaluate-upstream-code-before-reuse-or-replacement).
Check the [workspace](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/Cargo.toml#L4-L10), [Core](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/crates/time-core/Cargo.toml#L1-L9), [Engine](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/crates/nevrotick-engine/Cargo.toml#L1-L9)
and [GUI](https://github.com/DavidOsipov/NevroTick/blob/356b8432bb73e1770483c76a14c378eea9679490/crates/nevrotick-ui/Cargo.toml#L1-L10) separately. Keep comparisons behavioral when rights
or compatibility remain unresolved. This review imports no source or assets.

| Inspected notice or manifest | Projects |
| --- | --- |
| MIT | [Azure Guest Proxy Agent](https://github.com/Azure/GuestProxyAgent/blob/f396f8db36e6a8278d49043e96922ff72c25cc03/LICENSE#L1-L13), [RustWTM](https://github.com/RustWTM/RustWTM/blob/ea304658b9038c0a213ca050df2f491d1dd633ea/LICENSE#L1-L13), [WSL](https://github.com/microsoft/WSL/blob/6c8e231ce3190c63870a374154e271fb818c1bc9/LICENSE#L1-L12), [Windows App SDK](https://github.com/microsoft/WindowsAppSDK/blob/9f298e0e3b74ec82e3565a16538c6d86f4f5b8ca/LICENSE#L1-L12), [WinGet](https://github.com/microsoft/winget-cli/blob/6fbe43b96503c669dbc4640806d6ef0067f65754/LICENSE#L1-L12), [PowerToys](https://github.com/microsoft/PowerToys/blob/ae9b3dc52a8c0d397ecf92a0891e677097d0d7bf/LICENSE#L1-L12), [StreamJsonRpc](https://github.com/microsoft/vs-streamjsonrpc/blob/b49d88f40df2fe5bffcf4fa70ea4cf2e7da4bbea/LICENSE#L1-L14) |
| Component-specific checks | Devolutions [PEDM](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm/Cargo.toml#L1-L8) and [shared crate](https://github.com/Devolutions/devolutions-gateway/blob/2c38ebc60d6d71dddb4af485f9d973cf0d646322/crates/devolutions-pedm-shared/Cargo.toml#L1-L8) declare `MIT/Apache-2.0`. [Chromium](https://github.com/chromium/chromium/blob/06d1b457954bd55c667d2b0a29ced7c099cf2e23/LICENSE#L1-L16) has BSD-style conditions. [OpenSSH](https://github.com/PowerShell/openssh-portable/blob/588d479731d60973ff1a5a4e6b2b18b55667c188/LICENCE#L1-L9) lists multiple notices. [HCSBox](https://github.com/HSOS6Miyabi/HCSBox/blob/fee4cecddfd05272822fd8f105385c4f7b4ec6b7/License.md#L7-L18) distinguishes source, assets and third-party terms. |
| Use as behavioral precedents here | [WiX MS-RL](https://github.com/wixtoolset/wix/blob/2ff75ae8837ddc5957a175ade87df5cd67e7b6f3/LICENSE.TXT#L1-L10), [ProtonVPN GPL-3.0-or-later file header](https://github.com/ProtonVPN/win-app/blob/52b9967ae9b196117adce7a52774dc148672b72c/src/ProcessCommunication/Service/ProtonVPN.ProcessCommunication.Service/NamedPipeAuthorizationMiddleware.cs#L1-L18), [Firefox MPL-2.0 file header](https://github.com/mozilla-firefox/firefox/blob/9e629cbc757c6d560dd680dfeca2063fea8cc4ea/toolkit/components/maintenanceservice/workmonitor.cpp#L1-L3) |

**Handoff to the next agent.** In the existing task, record the NevroTick
revision and consumer, one pinned comparison, the local difference, the healthy
and refused outcomes, what actually ran and the remaining blocker. Distinguish
source review, simulation, native fixture, installed identities and final product
observation. Reuse an existing test if it already makes both outcomes observable.
Record [Windows 11 26H2 x64 and Server 2025 x64 Desktop Experience](../../tasks/windows11-integration.md#432-two-family-windows-qualification-matrix--5-november-2026)
separately. No example here changes a hold or grants Windows execution authority.
