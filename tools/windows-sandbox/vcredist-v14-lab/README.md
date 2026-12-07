# VC++ v14 x64 Windows Sandbox lab

This source profile prepares a **provisioned** disposable guest. It does not
qualify a clean machine, B1 compiler execution, an installed MSIX, or release.
The canonical template keeps its 4,096 MiB setting. A single experimental
trial privately changed that value to the documented 2,048 MiB Sandbox minimum;
this is a guest maximum, not a host-memory bound or a promise of safe headroom.
The `.wsb.in` file is deliberately not runnable: replace its single
`INPUT_HOST_PATH` with the exact absolute Windows host input directory and save
the result as a private `.wsb` before launching. Do not put environment-variable
syntax such as `%LOCALAPPDATA%` in `HostFolder`; Sandbox expands it at launch,
which can change the mapped directory after a separate path check.

## Prepare one owned run

1. Use an existing, dedicated directory under the current user's C: local
   application data. Put only a copy of `install-vcredist-template.ps1` and the
   official Microsoft x64 installer named `vcredist_v14.x64.exe` inside it. Do
   not map the checkout, Downloads, a profile root, or a writable host output.
2. Verify the direct host directory and its parent components, rejecting an
   unexpected link, junction, reparse point, or owner change. Verify the exact
   two-file roster. The script SHA-256 is
   `633870c06eb7aae769eb53ff3fafcc520046ebc0d8fb892560fa37244c427222`.
   The local `.gitattributes` preserves the tested CRLF source bytes; verify
   the hash after checkout and copying.
   The admitted installer is **14.51.36247.0**, **18,731,856 bytes**, SHA-256
   `843068991daaa1f73ad9f6239bce4d0f6a07a51f18c37ea2a867e9beca71295c`,
   with a valid Microsoft Authenticode signature. The installer binary is not
   stored in this repository.
3. Replace `INPUT_HOST_PATH` with that inspected directory's absolute C: path,
   XML-escaping `&`, `<`, `>`, `"`, and `'` if they occur. Parse the rendered XML,
   compare its `HostFolder` with the inspected directory, and record the exact
   rendered `.wsb` hash. Do not launch the source `.wsb.in` or a rendered file
   whose path, input roster, or hash differs from the admitted run. The
   [Sandbox operating skill](../../../.agents/skills/environment/manage-windows-sandbox/SKILL.md)
   owns run ID, instance ownership, host capacity and native preflight.
4. Open the rendered `.wsb` with Windows Sandbox only for that owned run, or
   pass its exact XML to native `wsb start --config` and capture the returned
   ID. `sandbox-mcp` cannot adopt that native instance. Its sole host share is
   requested read-only; it requests disabled network, vGPU, audio, video,
   printer and clipboard sharing. Check the effective guest policy and mapped
   input before treating those requests as observed isolation.

The LogonCommand starts the exact guest PowerShell script in the Sandbox logon
session; the script refuses unless the Administrators role is active. That
command may begin before `wsb start` returns an instance ID, so this disposable
prerequisite lab supplies no B1 pre-effect ID custody. The script copies the
installer into guest private storage, then checks SHA-256, Microsoft signature
and file version before starting `/install /quiet /norestart`. If a registered
x64 version and two named DLLs already meet the pin, it records
`preexisting-sampled` and exits 3 without an installer run. That sentinel is
insufficient to claim full package integrity or app-specific readiness. It writes
`C:\NevroTickVCStatus\status.json` in the guest;
`state=ready` requires installer exit 0, an installed x64 registry entry and
the two System32 DLL versions. Independently read back that status, component
logs and the runtime from the guest.
The script limits the installer bootstrapper to 600 seconds. A timeout leaves
MSI service state unknown; `reboot-required`, an error, or missing status is
incomplete. Preserve failure evidence before retiring the owned guest. No status
is automatically exported to the host by this profile.

The earlier native trial used a separately rendered literal-path `.wsb` with
SHA-256 `a404d430046d7ba6fa6aa846d078c9541279a7064ab3a69299f45609c970417e`.
Its script had the earlier SHA-256
`5c4b89a46af4ea7c7e56aadd01ddfe13a1d71574827ab5538c1ad899558ee236`.
That result applies to its exact configuration and guest. Rendered bytes and
effective mappings for a later run require their own admission and readback.

## Corrected 2,048 MiB native trial — 7 December 2026

The corrected script ran once in fresh owned Sandbox
`56d65955-b42a-45e7-bbe3-71352a60d9b1` with a private render of the
canonical template that changed only its checked literal host path and
`MemoryInMB` from 4,096 to 2,048 (SHA-256
`774d62ed1b4ccca609821779349cc0a2d268d2eb4fdeb90de5c06108ae2912e1`).
The installer exited 0; the guest status reached `ready`; independent readback
found the installed x64 registry flag, both named DLL versions, zero up network
adapters, matching mapped input hashes and an `UnauthorizedAccessException`
on a fresh write to the read-only input. The main and both component logs
reported success. The guest was stopped by exact ID and immediate inventory
was empty. This is a provisioned VC++ prerequisite result only.

Resource admission remained **incomplete**: Windows available physical memory
was about 4,984 MiB just before launch and fell to about 1,994 MiB before
teardown, 54 MiB below the selected 2,048 MiB host floor. The observed net
drop exceeded the configured guest maximum. A later redundant native inventory
call timed out after an earlier empty post-stop readback. Recheck headroom and
leave a measured margin for host/WSL variation before another launch; this
single result does not make 2,048 MiB generally safe or admit B1 compiler work.
The exact sequence, first probe's string-comparison error and corrected
readback are recorded in the [existing B1 task](../../../tasks/build-optimization.md).
