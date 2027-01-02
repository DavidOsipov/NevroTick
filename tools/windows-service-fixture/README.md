# S0.2 Windows service source fixture

This standalone experimental workspace prepares real SCM entry points and their
shared owner for W11-W05/S0.2/S3.1, CHECK-27. It is outside the product workspace
and implements no production service, account provisioning or clock authority.
The existing Windows task owns the source card, scoped Windows execution,
and installation holds.

The two executable compositions select only these laboratory identities:

| Executable | Fixed laboratory SCM identity |
| --- | --- |
| `nevrotick-lab-s02-engine` | `NevroTick-Lab-S02-Engine` |
| `nevrotick-lab-s02-broker` | `NevroTick-Lab-S02-Broker` |

Final product technical names and supported MSIX account/provisioning remain
pending in the existing metadata/task owners. No account is selected here.
There is no public raw service-name, handle, callback or dispatcher API.
GNU entry points return the typed `WindowsOnly` error and exit unsuccessfully;
they provide no console service fallback.

## Prepare the disabled-service MSIX pack inputs from WSL

Supply the guarded fixed two-role linker receipt and its expected digest.
Keep the matching service PE/PDB pairs, both maps and `service-entry.obj`
in its export directory. Guarded ScmFixture and ArtworkLab staging and
archive checks require both complete service rows from the role-aware
linker. They compare PE declarations, symbol identities and startup facts
with the held files, and match the source roles and selected entry owner
to the laboratory policy. Earlier records without source roles remain
historical evidence. Use a current guarded export for fresh staging.

Supply the admitted Inert build's `Inert.exe`,
its independently selected build-receipt digest and the previously admitted
MakeAppx input directory. Keep `receipt.json`, `Inert.exe` and `Inert.pdb`
together in the private build directory. Use a fresh output path under an
owned external parent.

```sh
python3 -I -B tools/windows-service-fixture/msix/prepare_payload.py \
  --receipt "$role_link_receipt" --receipt-sha256 "$role_link_sha256" \
  --inert "$inert_launcher" --inert-sha256 "$inert_sha256" \
  --inert-receipt-sha256 "$inert_build_receipt_sha256" \
  --sdk-source "$makeappx_inputs" --output "$pack_input_output"
```

The output has `payload/`, `sdk/` and `input-set.json`. The JSON printed by
the command includes the inventory digest consumed by the existing offline
packer. Omitting `--sdk-source` emits just the payload tree and its file
digests. Exit 3 means rename completed with unconfirmed durability, path
or descriptor cleanup. Reconcile the retained tree before attempting
another output.
The Inert receipt digest must be selected from the admitted build evidence,
independently of the files being staged. A freshly fabricated receipt and its
matching caller-supplied digest do not prove source provenance. Before
publication, the stager checks the held PE/PDB pair, source and recipe pins,
recorded tool and library pins, exact command vectors, declared build limits,
and the static System32-only image profile. Package membership, installed
activation, runtime modules, effective native policy and signing remain open.
The [S0.6 task](../../tasks/windows11-integration.md#publish-the-disabled-service-pack-inputs-as-one-tree--22-november-2026)
records the pinned inputs, independent archive controls and Windows gates.

### Read back a freshly packed unsigned guarded ScmFixture

Select the original build receipts and their digests independently of the
payload and archive. Use the input-set digest retained at staging and the
package digest retained by the admitted pack run.

```sh
python3 -I -B tools/windows-service-fixture/msix/check_package.py \
  --guarded-build --payload "$pack_input_output/payload" \
  --input-set "$pack_input_output/input-set.json" --input-set-sha256 "$input_set_sha256" \
  --package "$scmfixture_msix" --package-sha256 "$pack_output_sha256" \
  --guarded-service-receipt "$role_link_receipt" \
  --guarded-service-receipt-sha256 "$role_link_sha256" \
  --guarded-inert "$inert_launcher" --guarded-inert-receipt-sha256 "$inert_build_receipt_sha256"
```

Success has status `unsigned-guarded-scmfixture-package-checked` and records
both original receipt digests. The reader requires the admitted MakeAppx
SDK digests in the inventory, and compares the three exact archive member
bytes with their separately admitted static builds.

For the unsigned fixture with event messages, also pass
`--include-event-resource --guarded-event-resource-sha256 "$event_dll_sha256"`.
Take the DLL’s `sha256` from the independently admitted event build receipt
used at staging. A digest from the packing inventory cannot establish that
identity. The reader checks the fourth member and its resource-only PE
structure before returning `unsigned-guarded-scmfixture-event-package-checked`.
Keep signed-fixture inspection separate. Signing, installed activation and
native startup need their own evidence.

Run the payload publication and unsigned package reader regressions with
`python3 -I -B -m unittest discover -s tools/windows-service-fixture/msix`.
The reader tests build inert archives and check the CLI's digest, payload, ZIP,
block-map and XML decisions without installing a package.
The successful readback includes `payload_sha256` over the verified authored
manifest and files. Sort the exact ASCII names with `/` separators and hash
the concatenated `name<TAB>decimal-length<TAB>sha256<LF>` rows. The package
carrier digest stays separate. Keep the independent payload pin from the
approved final inner files, including any signatures added before packing.
The `signing_inventory` records the format and required signature for each
reconciled authored member, keyed by its name in `members`. The generated
package footprint entries keep their separate structural checks. The selected
AMD64 PE32+ executables and optional checked resource-only event DLL require
embedded Authenticode. The checked manifest, three PNG assets and outer MSIX
require package-signature coverage. The event-resource profile uses the
repository's resource-only PE reader for the unsigned fixture. The signed
laboratory profile retains its separate signing-part checks. The inventory
reports `verification: not-run` for every profile.

### Confirm a private staging result

For [pack inputs](msix/prepare_payload.py), the [ArtworkLab payload](msix/prepare_artwork_payload.py)
and [MakePRI inputs](msix/prepare_artwork_pri.py), require both exit 0
and a complete report. Check the original pins and staged inventory
before using the output. A refused operation exits 1 and invalid
arguments exit 2. A failed diagnostic write preserves those exits.
After a rename, exit 3 means durability, pathname or cleanup remains
unconfirmed. Exit 4 means staging was acknowledged but delivery of
the report failed.

On exit 3 or 4, a partial report or an unexpected stop, preserve the
directory and original evidence. Reconcile the files and hashes
independently. Keep a lost acknowledgement recorded even if the
visible files match. Do not automatically repeat staging, delete
the tree or use it for packaging. Use a fresh path for any later
authorized retry.

### Read the combined unsigned ArtworkLab archive

For a future admitted fresh offline PRI run, stage the fixed input tree using the verified
recipe directory and the admitted SDK directory. Supply the independent pin
for the [guest payload](../windows-sandbox/artwork-pri-lab.ps1).

```sh
python3 -I -B tools/windows-service-fixture/msix/prepare_artwork_pri.py \
  --handoff "$handoff" --handoff-receipt-sha256 "$handoff_pin" \
  --recipe "$held_recipe" --sdk-source "$admitted_sdk" \
  --guest-script tools/windows-sandbox/artwork-pri-lab.ps1 \
  --guest-script-sha256 "$guest_script_pin" --output "$fresh_read_only_inputs"
```

The [Sandbox owner](../../.agents/skills/environment/manage-windows-sandbox/references/operations.md#an-owned-session-lifecycle)
must admit the guest and the controller before dispatch. Map the staged
input read-only and an empty, bounded result directory writable as distinct
direct children of guest `C:\`. The guest-only Windows PowerShell 5.1
entry accepts the mapped paths as `-InputRoot` and `-OutputRoot`, the
recorded lowercase GUID as `-RunId`, and the independent script digest
as `-ScriptSha256`. An admitted native controller must record the CLI-reported
guest exit, owned-instance stop and output custody. Retain a report digest from
the owned native result before invoking the portable lab reader.

The source-prepared [WSL host controller](../windows-sandbox/artwork_pri_controller.py)
uses the fixed [offline Sandbox template](../windows-sandbox/artwork-pri-offline.wsb).
Its prepared sequence would start a **fresh** UUID-owned instance only after an
empty native inventory;
an existing prepared guest must retain its own owner and is never adopted or
stopped by this route. Stage the exact 55 files into a new directory on a
mounted Windows `C:` or `D:` drive using the stager above. Prepare a separate,
empty mounted output directory and a new private WSL receipt directory whose
existing nonlinked parent is outside both shares, the checkout and `/mnt`. Mapped paths must
use unambiguous Windows components and a single direct C: or D: DrvFS mount
with no covering nested mount. The portable admission check does not establish
which native objects Sandbox ultimately maps; observe those objects before
writable guest work in the admitted Windows qualification.
The controller refuses a same-named CLI outside the mounted
`C:\Users\<account>\AppData\Local\Microsoft\WindowsApps\wsb.exe` alias
location or through a link. This source path check does not prove native
registration or defend against a caller controlling the same account.
The current controller refuses `wsb.exe` before spawning it with
`windows-descendant-custody-unavailable`. Its WSL process-group cleanup can
signal a known local child group but cannot establish retirement of Windows
CLI descendants. The held output-directory readback checks identity and
bounded regular files after execution; it does not impose a Windows write
quota. The following command shape is retained for a later admitted native
controller, not as an executable qualification step now. First establish an
aggregate Windows job owner and bounded output mapping, then independently
recheck host memory, installed CLI registration/version, and the current
Sandbox execution hold:

```sh
python3 -I -B tools/windows-sandbox/artwork_pri_controller.py \
  --wsb-cli "$registered_windowsapps_alias" --host-input "$mounted_staged_inputs" \
  --host-output "$empty_mounted_output" --receipt-dir "$new_private_receipt" \
  --run-id "$new_lowercase_guid"
```

The prepared sequence requests offline networking and a 3072 MB guest, binds and
bookends every staged input, requests a guest PowerShell policy/parser
preflight before running the payload, and retains bounded raw host streams
for completed CLI calls. When local cleanup fails after a child exits,
the call record still carries the exit and the two stream hashes.
A nonzero exit stays the primary failure with a separate cleanup warning.
For a local cleanup failure, the affected call in the incomplete
`host.json` also contains `cleanup_failures`. It lists the operations
whose completion the controller could not confirm, in attempt order.
The possible entries are `group-signal`, `child-wait`, `selector-close`,
`stdout-close` and `stderr-close`, each at most once. For example, a
failed Stop can have its own selector warning even if Start returned
the same exit and bytes. Check each call separately. Older incomplete
reports can lack this detail. A group signal alone cannot establish
that the process tree has retired.
A short or failed raw write marks that call with
`capture_failure: control-capture-unconfirmed` in the incomplete host
report. Its hashes describe captured bytes. Check the actual files
before relying on them, including for older reports without this field.
Each later cleanup call has a separate ordinal.
A zero exit with failed cleanup cannot authorize dispatch, confirm
retirement or publish an export.

In the local controller, a timeout, output overflow or collection
error after spawn leaves an interrupted call at its original ordinal.
The incomplete schema-1 record includes `interruption` and separate
`stdout_eof` and `stderr_eof` observations. Only a zero-byte read
counts as EOF. The signed `exit_code` is the original child's wait
result, including a signal during cleanup, or `null` if unconfirmed.
The two hashes cover only the prefixes collected before interruption,
at most 65,536 bytes per stream. `overflow_stream` identifies the
pipe that exceeded this bound. The extra detection byte is discarded.
Check both raw files and any `capture_failure` independently.
Neither an interrupted call nor its prefixes can confirm a successful
operation, even with exit zero. Older incomplete reports may have no
record for a failed call. Keep them incomplete.
The local invoker requires normal waitable children and sole
ownership of their wait status. It refuses a non-default
`SIGCHLD` disposition before spawn. Do not run it with a competing
reaper or an operating-system policy that discards child status.

The controller reserves the last 30 seconds of a 240-second dispatch
window for retirement. Each CLI call must return before its own limit
and before its phase ends. Raw capture must also finish within that
phase. A late completed call retains the exit and hashes with
`deadline_failure` set to `control-deadline` or `whole-run-deadline`.
An existing exit or cleanup failure keeps its original meaning. If
Start never reaches the invoker, the controller claims no instance.
Once it tries Start, even a timeout requires a bounded stop and final
inventory. After an overrun these may use a separate 30-second cleanup
allowance. That allowance cannot renew dispatch eligibility. Blocked
host filesystem calls still lack a hard wall-clock watchdog.

The controller treats the host CLI exit and guest
`ExitCode` separately. It stops only the requested owned ID. The final
list must contain an empty `WindowsSandboxEnvironments` array. An unwrapped
array or duplicate JSON keys in the inventory, start response or guest
exit record leave dispatch incomplete. The controller collects all 15
output files before stopping the guest and compares them byte for byte
after stop and the final inventory. Once the held share closes successfully,
the controller publishes those bytes in `guest-output/` under the private
receipt directory. This preserves even empty captures without relying on mapped
directory permissions during later inspection. Private publication
must start and finish before the original 240-second cutoff for dispatch
credit. If it finishes at or after the cutoff, preserve the confirmed
tree for diagnosis. The controller records `guest-output-published-late`,
status `incomplete` and exit 1. An uncertain rename outcome or a lost
host record after publication requires reconciliation and exit 3.
Preserve those bytes too. Never retry into the same directory.

Require controller exit zero, a retained `host.json` for this run with
`native-dispatch-observed`, and the independent guest report and script
digests before continuing. The controller's stdout summary is optional.
A guest report hash in an incomplete host record is diagnostic only.
Dispatch evidence alone cannot qualify the PRI.
A timeout, unknown CLI output, unexpected guest, incomplete
stop or missing output leaves an incomplete host receipt. Host CLI reaping
does not prove aggregate Windows descendant custody, and source path shape
does not prove native alias registration. The source route is preparatory;
native dispatch admission remains held on those checks. Actual Windows
PowerShell parsing, mapping effectiveness and MakePRI behavior remain open
until an admitted native run supplies those observations.

```sh
python3 -I -B tools/windows-service-fixture/msix/check_artwork_pri_lab.py \
  --handoff "$handoff" --handoff-receipt-sha256 "$handoff_pin" \
  --guest-output "$new_private_receipt/guest-output" --run-id "$run_id" \
  --guest-report-sha256 "$guest_report_pin" --guest-script-sha256 "$guest_script_pin" \
  --output "$pri_dir"
```

This reader checks the complete map and the precise one-asset omission,
the paired raw files, and the recorded successful child and cleanup
observations. Choose a new `$pri_dir` in a private WSL parent outside the
checkout, handoff and guest export. The reader publishes only the checked
`complete.pri`, Detailed `complete.xml` and `readback.json` together. Omitting
`--output` keeps the read-only check. After exit zero, independently retain
the SHA-256 of stdout including the final newline. These bytes must match
`readback.json`. Pass the directory and digest to the stager as
`--pri-dir "$pri_dir" --pri-receipt-sha256 "$pri_receipt_pin"` and to the
archive reader as described below. Keep the omission artifacts private.

Both publishers refuse an occupied directory. The lab reader requires
stdout and refuses a missing or closed stream before publication. Exit 3
indicates uncertain publication or lost acknowledgement after rename,
including an incomplete lab receipt write or flush. Preserve the visible
files for reconciliation, withhold the handoff and avoid retrying into
that directory.
If the controller also reports `guest-output-cleanup-unconfirmed`, check the
private receipt directory for unfinished cleanup even when no export appeared.

For a separately retained original pair, place `complete.pri` and Detailed
`complete.xml` together. Run the
[PRI reader](msix/check_artwork_pri.py) against that pair, the original
artwork handoff and all three pins from their evidence owners.

```sh
python3 -I -B tools/windows-service-fixture/msix/check_artwork_pri.py \
  --handoff "$handoff" --handoff-receipt-sha256 "$handoff_pin" \
  --pri-dir "$pri_dir" --pri-sha256 "$pri_pin" --dump-sha256 "$dump_pin"
```

The reader writes the accepted receipt to stdout. The caller must retain
that output after exit zero, publish it as `readback.json` alongside the
pair and keep its digest for staging. The native record must establish
that the Detailed dump came from the exact pinned PRI.

To stage the guarded combination with [prepare_artwork_payload.py](msix/prepare_artwork_payload.py),
keep the complete artwork handoff and native PRI selection. Supply the
guarded role-link receipt with its independent digest and add
`--guarded-ui-export`, `--guarded-ui-receipt-sha256`, and `--guarded-ui-link-map`.
Use the exact private UI PE/PDB export and pass its `nevrotick-ui-entry.map`
as the raw linker map. For earlier exports, use the independently retained
original map. The stager checks the same metadata generation and embedded
resource bytes before substituting the guarded UI. The two pinned UI
receipts must select the same dependency profile and source digests. A
guarded receipt can add the baseline entry and its control source when the
original handoff did not record them. Both UI receipts must independently
match the [current resource tool and command requirements](../../TOOLING.md#windows-metadata-and-resource-verification).
The archive reader repeats this check on the guarded UI receipt. Keep
the original external digests even when the records agree.
The stager separately checks both
service image pairs, the retained baseline object and role maps.
The staging receipt retains both original handoff pins.
An export built with the baseline entry, complete artwork and private
authoring can supply both UI selections using the same receipt digest.
When that receipt declares `object_artifact`, retain the original
`nevrotick-ui-entry.obj` beside `verification.json`. The stager checks its
pinned bytes and the executable entry against the selected linker map.
The object-backed check also verifies the CRT's original call to the
security-cookie initializer and its jump to the local CRT continuation.
Loader relocation writes must be disjoint from the two checked startup
bodies. The object remains a private build input outside `payload/`.

For the guarded MakeAppx handoff, add `--sdk-source "$makeappx_inputs"`
to stage `payload/`, `sdk/` and `input-set.json` together. Use the
returned inventory digest and the original independent member pins.
Pass the staged `payload/` directory and the complete inventory pair
`--input-set "$pack_inputs/input-set.json" --input-set-sha256 "$pack_input_sha256"`
to the archive reader below. The reader compares every frozen payload
digest, including the authored manifest, with the independent pins before
checking the archive. It also matches the SDK digest map to the admitted
MakeAppx build. A successful receipt includes `input_set_sha256` for this
selection. Verify the actual SDK files and MakeAppx invocation separately.

For current PRI provenance, also pass
`--pri-readback "$pri_readback_dir" --pri-receipt-sha256 "$pri_receipt_sha256"`.
Use the complete run's directory with its original `readback.json`,
`complete.pri` and Detailed `complete.xml`. Retain the receipt digest
independently of the archive and its member pins. The reader checks the
51 archived images against the receipt, revalidates the Detailed XML
and compares the original PRI byte for byte with the archived member.
Successful readback records `pri_readback_sha256`. Historical archive
checks may omit the pair and report only their structural and byte checks.

Run the [combined reader](msix/check_artwork_package.py) with the complete
authored directory, the original unsigned MakeAppx archive, the independent
55-member digest map and the independently pinned authored manifest.

```sh
python3 -I -B tools/windows-service-fixture/msix/check_artwork_package.py \
  --payload "$combined_payload" --package "$unsigned_artwork_package" \
  --package-sha256 "$unsigned_artwork_sha256" \
  --pins "$combined_member_pins" --pins-sha256 "$combined_member_pins_sha256" \
  --manifest-sha256 "$combined_manifest_sha256" \
  --pri-readback "$pri_readback_dir" --pri-receipt-sha256 "$pri_receipt_sha256"
```

The reader checks the fixed ArtworkLab 1.0.1.0 profile, including the
51 artwork files, PRI, UI, two disabled LocalService declarations and
original authored manifest. It verifies both package metadata parts and
returns the carrier and independently checked authored-payload digests.
The `signing_inventory` lists the format and signature requirement for
each authored member, keyed by the same name used in `members`. It checks
the selected PNG and PRI headers, the AMD64 PE32+ declarations and the
manifest structure before assigning coverage. The three image rows require
embedded Authenticode. The data rows and outer MSIX require package-signature
coverage. Signature verification is recorded as `not-run`.
Keep the expected pins from the original authoring and link inputs.
This unsigned profile has separate installed and signing gates.

For the [retained main package feasibility input](../../tasks/windows11-integration.md#artworklab-dependency-target-preparation--30-november-2026),
add `--recovery-dependency-target` to both the guarded stager and guarded
reader commands. Retain independent pins for the resulting manifest and
archive. The option declares the dependency target on the inert combined
profile. It preserves the existing build floor and gated launch evidence
requirements. The reader refuses a profile mismatch.

For guarded startup readback, also pass `--guarded-ui-receipt`,
`--guarded-ui-sha256`, `--guarded-ui-link-map`, `--guarded-role-receipt`,
`--guarded-role-sha256` and `--guarded-ui-source-sha256`. Retain the last
digest from the original qualified UI build independently of the receipt
provided for readback. It is the SHA-256 of the original `source_sha256`
object serialized as UTF-8 JSON with sorted keys, compact separators and
ASCII escaping. The reader checks the complete UI source map against that
pin before comparing shared source hashes with the service receipt. The
separately owned UI readers and service-only inputs keep their own scope.
A receipt that declares the compiler object requires the same private
sibling object during archive readback. The startup inventory records
`ui_entry_object_verified` after the object-backed PE and map check.
Map-only receipts retain their original report fields when all five tool
records and both command results are present and valid.

### Build a static Inert laboratory image in WSL

Run `python3 -I -B tools/windows-service-fixture/msix/build_inert.py --output
ABSOLUTE_PRIVATE_PATH` from the repository root with a fresh output name in a
private Linux directory. The recipe pins its selected inputs, builds the
baseline and v3 C objects separately, and retains an unsigned PE/PDB and
static readback receipt. It links with `/WX` and `0x800` and checks that exact
load profile beside the sole `kernel32.dll` direct import. Supply the exact
type-server companion at
`~/.local/share/nevrotick/inert-crt-symbols/libcmt.amd64.pdb`. The recipe
verifies its pin and places it beside the privately copied `libcmt.lib`
for linking. Complete runtime module closure, package, native execution and
effective mitigations retain separate evidence. See the
[warning-fatal link checkpoint](../../tasks/build-optimization.md#inert-warning-fatal-link-with-the-original-type-server-pdb--6-december-2026).
The selected xwin splat and inventory are pinned local inputs under `/mnt/c`;
reacquire and readmit them if the Windows installation changes.

### Inspect the ScmFixture archive before native pre-start

The Windows [archive reader](msix/prestart_archive_facts.cs) measures the
package full name and the lengths and SHA-256 digests of both fixed service
members. Supply bounded bytes from the admitted pack or signed-artifact
readback and its independently expected archive digest. Inspect checks a
private snapshot and gives those same bytes to the Windows Appx reader.
The [native controls](msix/test_prestart_archive_facts.ps1) use two previously
checked unsigned packages with the same manifest identity and different
service bytes. Signature and signer verification remain separate from
these archive observations.
The fixed deployment owner uses `Open-PrestartArchive -ExpectedPayloadSha256`
with the checked carrier length and digest. This requires the original
manifest footprint and exactly six authored files in the base ScmFixture.
Supply the independent pin as `expected_payload_sha256` when rendering the
fixed deployment entry. The original SCM window requires the payload-bound
lease before attempting its signature check and identity launch. Use that
window for the installed pre-start sequence.

For the held §7.5 pre-start probe, the
[installed identity entry](msix/observe_installed_identity.ps1) uses the
[companion module](msix/installed_identity.psm1) for the two fixed laboratory
roles. The window owner must hold the 64-bit Windows PowerShell interpreter,
entry script and companion module under the admitted deployment user. It supplies
`RunId`, `ExpectedUserSid`, `PackageFullName`, `SignedPackageSha256`
and each role's `Bytes` and `Sha256` values using the `Engine` and
`Broker` parameter prefixes. Derive them from independent inspection
of the exact final signed lab artifact. The entry writes one bounded
BOM-free UTF-8 schema-2 line to raw stdout after both role and registration
checks and both image handles have been released. Retain native errors
privately. [Identity controls](msix/test_installed_identity.ps1)

The fixed SCM path may quote the package identity's spelling while Appx
reports a lowercase installed directory. The checker opens only the
alternate derived from the admitted identity and requires that handle to
resolve to the exact registered member. It retains the original member
handles through digest and registration readback.

For owned capture, `Invoke-PrestartIdentity` in
[the child module](msix/prestart_child.psm1) uses the same suspended process,
token, deadline, job, and retirement checks as the fixed observers. Open the
archive with `Open-PrestartArchive` using its independently admitted length
and SHA-256. Pass the returned `Archive` lease, the original clock and timeout,
and the independently admitted carrier digest as `ExpectedArchiveSha256`.
The launcher derives both role arguments and the child identity from the
held archive. For the signature-gated lab capture, also supply
`ExpectedSignerSha256`, the independently admitted SHA-256 of the signer's
DER certificate. This selects Windows signature verification with the held
archive handle and path, no interactive UI and cache-only URL retrieval.
The ScmFixture lab profile requires Windows package trust, an observed zero
secondary count, and a single CMS signer in the original archive's bounded
signature footprint. It rejects unsigned attributes. The CMS certificate,
Windows-verified leaf, and independent signer pin must agree before the
held lease can admit an observer. This profile permits an unavailable
Windows signature index only with that independent signer evidence.
The verification and child launch share the original actor, lease and
deadline. The archive retains the time remaining at admission on a private
monotonic clock. Use the unreset original clock and keep the lease through
collection and actual retirement. The owning process must bound the
synchronous verifier and retire on unconfirmed verifier cleanup. Early disposal revokes the capture
and the child retains the file until retirement. After release, the
collector rechecks the original archive under the same lock as
withdrawal before publishing the capture. Omitting the signer pin
selects archive observation for inert controls. The installed window owner
still owns role authorization, continuous quiescence and installed admission.
Precompile
[`prestart_image_path.cs`](msix/prestart_image_path.cs) as the x64 .NET
Framework library `prestart_image_path.dll` before launching the identity
child. Supply the approved original System32 PowerShell path and the lengths
and hashes for the interpreter and all three files in the owned staging
directory. The entry imports the required cmdlets from the interpreter's
Windows module directory. Capture preserves both raw streams, original PID,
and observed exit code. Owned identity and observer captures also report the
two SHA-256 observations of the held companion module or observer executable,
respectively. They leave actor and run admission to the window owner.

The [pre-start coordinator](msix/prestart_supervisor.py) supplies the fixed
observation sequence through `supervise_prestart`. Its Windows window owner
must admit the independent signed package and role members, keep the original
deployment window current and bind each capture to the retained child process
and its independently observed effective token. The deployment context
supplies identity and the two-role observation. The proposed provisioning
actor and standard user supply their own access captures. The coordinator
validates each receipt before the next selector can start. Before either
access capture, it checks the observation's raw SCM types against the
ordered Engine and Broker baseline supplied by the original window. An invalid child
receipt retains precedence over a later window refusal. After the last
currentness check, the coordinator returns the observation only when the
owner confirms retirement of that run. It preserves the first failure
and any independent retirement failure. The native window owner must
still be wired before the installed probe can execute.

The standard-user probe keeps the Engine and Broker status handles
through the two configuration denials and final status reads. After
both closes and the final identity check, each success row includes
`status-type=<decimal DWORD>` immediately after the role name.
Compare each value with that role's final observed status type.
For example, both configured types can be 528 while Engine reports
528 and Broker reports 16. A Broker row claiming 528 then fails.
The live path also requires the original window's opening observations.
Offline readback retains both raw samples even if they differ.
Rebuild the observer and update the reader together. Mixed versions
refuse the transcript. These comparisons cannot establish continuous
inhibition or grant permission to start either service.

The deployment and pre-start results keep `configured_sid_types`
in Engine, Broker order. Each value is the original unsigned DWORD
from the observer's `sid-type` field, including zero or an unknown
value. The provisioning probe must repeat both rows exactly before
the standard-user probe runs. The opening window samples service
types only. Compare configured SID types with the approved profile
at the later configuration check. Effective token membership needs
its own observation after activation.

Each `scm-prestart` row binds `privilege-units` and `privilege-profile`
to one returned SCM list. The [formatter](src/scm_prestart_row.rs)
reports `absent` for null, `empty` for the lone terminator, `match` for
the exact [role names](../../docs/windows-time-architecture.md#411-service-privilege-profiles)
and `mismatch` for any other complete list. The UTF-16 count includes
the final empty element. A match requires 25 units for Engine or 47
for Broker, with either Broker order. A list of the same size can
still differ. Only the comparison and length leave the observer.
The untouched installation may have any of these four outcomes.
The access capture must repeat the complete rows in order. Agreement
does not establish continuous protection, equality of unreported
names, effective token state or permission to provision or start.

Update and roll back the private reader and Rust observer together.
Re-admit the rebuilt lab libtest image and pin its size and digest
for every actor before dispatch. Older captures with no profile
remain historical. Mixing reader and writer versions fails the join.

Use `supervise_deployment` for the two deployment captures alone. Its
window supplies the original run and opening SCM sample without supplying
access actors. The coordinator checks run identity before each dispatch
and after receipt validation, and returns only after confirmed retirement.
The full pre-start result still requires both access captures. The native
adapter must keep the original window live through the final currentness
check and settle the same attempt at retirement.

The deployment owner can use `Open-PrestartScmWindow` to hold the two fixed
lab service objects in one Windows process across point checks. Supply the
retained `Actor`, the independently admitted canonical `ExpectedDeploymentSid`
and the original running clock and timeout. The owner verifies that actor
before each SCM operation and before returning a point sample. `Initial`
retains the opening samples. `Check()` reads both original handles and
permanently refuses the window after actor withdrawal or any failed observation.
Inspect the result of `Retire()` before accepting the enclosing operation.
It preserves an earlier failure and attaches later close errors. Complete
native owner retirement before package cleanup if close is unconfirmed.
The samples supplement the separate signed-artifact, actor and continuous
quiescence evidence. [Paired SCM controls](msix/test_prestart_scm_window.ps1)

Use `Invoke-PrestartIdentity -Window` with the original SCM window, held
payload-checked archive and independent archive and signer pins. The window
supplies its actor, SID and clock, verifies the signature, and keeps the
original lease and pins for the fixed observation. After the coordinator
validates that identity receipt, use `Invoke-PrestartVerifiedScmObservation` with the same
window and the independently pinned observer image. The window permits
one attempt for each child and requires a successfully released identity
capture before the second. The enclosing deployment owner supplies
continuous quiescence, separate actor admissions and retirement of the
full attempt, including children whose cleanup is unconfirmed.

After validating both receipts, call `ConfirmDeployment()` on the original
window before `Retire()`. Confirmation requires the original two successful
child captures. It samples the same SCM handles and rechecks the archive
and actor with the retained deadlines. The enclosing owner holds the window
and archive through this check and explicitly confirms retirement before
returning the joined result.

For the paired private-pipe route, use
[`supervise_deployment_session`](msix/prestart_deployment_session.py) with the
admitted run and the original process owner's pipe ends. The dedicated
Windows process invokes
[`Invoke-PrestartDeploymentSession`](msix/prestart_deployment_session.psm1)
as its final action with the original window, archive, actor and deadlines.
The session requests native confirmation after both receipt checks. It
returns only after a clean retirement reply, pipe EOF and independently
observed process and job retirement. The outer launcher must supply that
process and job custody and enforce its recovery deadline.

The [Windows guardian](msix/prestart_deployment_guardian.ps1) launches the
admitted `prestart_deployment_owner.ps1` inside its private job. Keep the
entry and its transitive inputs in the admitted local staging directory.
Provide its owned `prestart-temp` directory and load the pinned x64
`prestart_deployment_helpers.dll` with `Import-PrestartDeploymentHelpers`
before opening the actor or window. The guardian's first cutoff covers the
entire cooperative owner lifetime, including wire retirement. Its second
cutoff bounds forced recovery. The WSL caller supplies private stdin and
stdout, retains separate diagnostics and observes the original guardian
through `GuardedDeploymentProcess`.

The [helper build contract](msix/prestart_helper_build.py) pins the four C#
sources needed by this deployment child, fixes the Framework64 C# compiler
arguments, and reads back only a separately pinned candidate DLL from the
output directory supplied by the build owner. It does not launch the compiler.
The command selects `/nostdlib+` and absolute Framework64 paths for
`mscorlib.dll`, `System.dll`, `System.Core.dll` and `System.Security.dll`.
The later Windows build owner must admit the actual compiler and each selected
assembly byte identity, retain its process/job and scratch lifetime, and
independently pin and inspect the emitted DLL before use. The fifth
`prestart_deployment_job.cs` source belongs to the guardian's separate
in-memory assembly and is outside this DLL plan. Source
binding here does not qualify CLR type meaning, installed load or native
mitigation state.

For an independent cutoff, build the x64
[`prestart_deployment_watchdog.exe`](msix/prestart_deployment_watchdog.cs)
from its entry source and the same five C# sources used by the guardian.
The watchdog holds the original guardian in an outer Windows job and
owns its work and retirement cutoffs. From WSL, call
`launch_deployment_watchdog` with the independently pinned executable,
guardian, interpreter and owner, then pass the original process through
`GuardedDeploymentProcess` to the receipt supervisor. Keep the local
staging paths and transitive inputs protected through use and direct
diagnostics to a separate owned regular file. On expiry the watchdog
requests termination and checks original exit and job accounting. An
unconfirmed recovery withholds the result and requires the lab owner to
retain recovery authority.

Both pre-start launchers require the default `SIGCHLD` disposition on
the WSL host. They refuse another disposition before spawning and leave
the caller's policy unchanged. The owner must keep the original child
waitable through retirement and exclude competing reapers. Apply this
to externally supplied processes from their launch too. Python's signal
query cannot establish either exclusive ownership or the absence of
native flags that discard status. A complete reply alone is insufficient.

Render the fixed `prestart_deployment_owner.ps1` with
[`render_deployment_owner`](msix/prestart_deployment_owner.py) from the
pinned [entry template](msix/prestart_deployment_owner.ps1.in) and the
independent expected payload digest. Stage the returned bytes under that
filename and give their returned pin to
`launch_deployment_watchdog`. Stage the pinned archive as
`prestart_fixture.msix`. Keep the three installed-identity inputs in
`identity/` and the two modules, deployment helper and observer beside
the entry. Use the SID and launch token for the same independently
admitted deployment context represented in the supervisor's run. Protect
the staging namespace through retirement.

The owner keeps the checked modules open, loads the pinned helper, and
opens the actor, archive and original SCM window under one clock. It
passes them to the existing typed session for both captures and cleanup.
Signed-archive admission, continuous quiescence and the separate access
actors remain prerequisites of the installed probe.

For the full handle-only sequence, first use
[`render_prestart_access_owner`](msix/prestart_deployment_owner.py) with
the base `DeploymentRun` to render each fixed role entry. Stage each
as `prestart_deployment_owner.ps1` in its own protected directory with
the four pinned inputs and private `prestart-temp`. Use the existing
watchdog from each independently admitted primary-token context. The
native role entry checks the expected SID before the observer starts.
The standard-user path also requires the standard token profile.

Use [`launch_prestart_session`](msix/prestart_deployment_session.py) with
the independently admitted deployment run, three fixed role launch attempts
and a fresh private `PrestartCaptures` instance. The coordinator starts the
two access owners and puts their original process references in the full
`Run` for the deployment launcher with `full_prestart=True`. It checks all six pipe
ends and the work cutoff before handing off to the existing receipt
supervisor. If acquisition or admission fails, it signals every
attempted owner before checking settlement with the original retirement
cutoff.

For a rendered full-mode entry, call
[`launch_rendered_prestart_session`](msix/prestart_deployment_owner.py).
Supply the absolute local `signed_archive` path in `DeploymentOwnerInputs`
along with the independently checked archive, authored payload and role
pins. The launcher reads the pinned archive and compares its payload and
both role images before attempting to start either access owner. It
retains the admitted pin snapshot for rendering.
The renderer receives the coordinator's full `Run` after both access
owners are retained. The deployment guest attempt receives that exact run,
the rendered entry bytes and their pin, and both original host cutoffs.
The guest attempt must own protected staging and pass the pin to the
watchdog. Native held-file signature and identity checks still apply. The
guest attempt remains responsible for the original attempt if activation
raises before returning its pipes. See the
[S0.6 integration checkpoint](../../tasks/windows11-integration.md#bind-the-signed-archive-before-launching-pre-start-actors).

The [activation publisher](msix/prestart_deployment_activation.py) writes
the rendered bytes to the admitted mapping and exclusively commits them.
Use the [guest receiver](msix/prestart_deployment_activation.psm1) after
readiness to check the original run and stage the exact committed entry.
Keep the returned read lease and feed its local path, length and digest
to the fixed watchdog. The enclosing transaction owns the mapping,
staging, original deadlines, lease release and native settlement. The
[activation checkpoint](../../tasks/windows11-integration.md#stage-the-committed-activation-at-the-fixed-guest-local-owner-path)
records the portable and guest-local controls.

The same module's `Start-PrestartDeploymentActivation` stages and passes
the exact pin directly to the fixed watchdog. Give it a fresh process
object and a custody table owned by the transaction before the call.
Keep the original process and both leases through stream and job
settlement. An enclosing native owner must enforce the original
absolute deadlines and account for a partial process start even if
managed pipe setup fails before the process object receives its handle.

The [mapped deployment attempt](msix/prestart_mapped_deployment.py)
accepts dedicated input and fresh output mappings and the original
guest relay owner. Pass the attempt to
`launch_rendered_prestart_session`. The attempt retains the local
host before opening its pipes and starting its worker. Only after
that worker is admitted and signalled may the attempt prepare the
original guest relay and commit the exact rendered entry. The
guest owner supplies independent relay and
watchdog settlement before any wait for final package cleanup.
If activation fails before handoff, the attempt stops the local
bridge and observes native settlement under the original cutoff.
The guest owner handles either outcome of the commit marker.
The host retains each returned pipe pair and caller stream before
further acquisition. Both worker ends and caller streams require
confirmed retirement, including interruption before creating a
thread. Lost acquisition or stream-transfer identity leaves
retirement unconfirmed. The owner does not close a descriptor
that may already have been consumed or reused. A reported close
failure withholds the joined observation even after EOF and a
matching guest result. The host keeps earlier refusals and the
original captures, records failed releases in reply then request
order and never retries an endpoint release. Before worker admission
the caller retains the pipes. If readiness notification is interrupted,
the attempt cancels forwarding and wakes the worker for shutdown.
It observes even a launch whose acknowledgement was lost. Missing
thread identity or a live worker leaves retirement unconfirmed.
After admission the host reclaims untouched ends only after the
worker has stopped. These operations keep the original cutoffs.
The existing access endpoints keep their own pipes, actor identities
and retirement observations. See the
[mapped host checkpoint](../../tasks/windows11-integration.md#drive-the-full-supervisor-through-the-mapped-deployment-pipe).

The [guest relay](msix/prestart_deployment_relay.psm1) is called from the
fixed, pinned relay entry inside `RunDeploymentRelayJob`. It consumes the
original guest QPC cutoffs and a protected launch profile. It uses the
staged activation and fixed watchdog to forward the deployment commands
and emit their committed replies. The relay job owns containment if the
watchdog cannot be observed or file I/O stalls. The guest relay does not
multiplex the access owners.

Each independently admitted launcher retains its actual context, process,
job and private diagnostics from before activation through confirmed
retirement. This includes an attempt that raised before returning a
process. The caller supplies the original absolute deadlines before the
first launch, and the external custodians enforce them across launch and
idle waiting. The watchdogs' own relative clocks start at their process
entries.

The deployment window checks its original SCM objects before each access
probe. Each role accepts its one fixed command followed by input EOF. The
supervisor checks the resulting receipt and the original role's EOF and
retirement before progressing. Final confirmation follows both valid
captures. A refusal prevents later captures, closes the access pipes and
settles the original deployment owner. The default paired path retains
its two captures and final confirmation. The full installed run requires
the actual eligible role processes, signed artifact and continuous
quiescence.

The lab owner retains `PrestartCaptures` for the attempt and examines its
private `records` after success or refusal. Each decoded original frame is
bound to its probe and original pipe owner. Preserve the exact bounded
stdout and stderr as local diagnostic evidence, including the access
target, mask, stage and raw error on a refused probe. The joined result
still requires receipt validation and retirement. Worker refusal frames,
undecodable data and replies drained solely for retirement supply no capture.

When rendering an access entry with `private_capture_diagnostics=True`,
the launcher retains its original distinct private regular stderr file.
If the child captured both streams and exit but native cleanup or reply
delivery fails, the opted-in entry can add one bounded
`nevrotick-prestart-access-capture` line after the redacted failure. Preserve
the file under the original role and process through readback. After the
custodian confirms that its writers have settled, call
[`read_private_access_diagnostic`](msix/prestart_deployment_session.py) with
the original retained file, admitted run and fixed probe. It checks the run,
role, observer pin and bounded streams without reopening a path. Input
digests can be absent if confirmation refused. A complete diagnostic
records historical bytes even after a failed native exit. Receipt admission
and retirement still follow the original process and protocol.

A launcher that retains the full native watchdog exit status can select
`observe_access_settlement=True` with a fresh private read/write file.
The watchdog reports exit `3` only for an original nonzero guardian exit
followed by observed empty outer-job accounting, with no outer recovery
attempt or recorded outer cleanup failure. This settled refusal permits
private diagnostic readback after independent writer settlement. The
ordinary receipt supervisor still requires success. A WSL `Popen`
return code can lose the high bits of a Windows status and is insufficient
to establish the native exit `3`.

[`PrestartAccessAttempt`](msix/prestart_access_process.py) implements the
existing pre-start launch interface for one independently admitted access
actor. Render the role with `render_prestart_access_owner` from the original
run, admitted SID and intended protected stage. Stage its exact `contents`
at the returned `path`, and supply that same rendered owner to the attempt.
The coordinator checks both roles before either starts. Each attempt repeats
the checks immediately before launch. Both require an unused attempt, the
original run and role, pinned parent, watchdog, guardian and rendered entry,
and a held, empty read-only diagnostic file. The host checks the PowerShell
pin's format and size limit. Windows checks the actual interpreter. The lab
owner supplies trusted renderer inputs and protects staging throughout use.

Build [`prestart_access_parent.exe`](msix/prestart_access_parent.cs)
with the same shared x64 sources as the deployment watchdog and select
`NevroTick.PrestartAccessParent` as its entry. The access attempt selects
the fixed supervision mode and supplies the pinned parent image and the
independently admitted subject SID. The outer process compares that SID
with its retained primary token and checks the ordinary-user profile for
the standard role before starting any child. It creates the original inner
parent suspended in its own job and then
verifies the held image, job membership, x64 process and actor before
resume. The inner parent runs the pinned watchdog in the same primary-token
context and passes through the original protocol pipes. The watchdog
writes diagnostics to the original staged `prestart-access-diagnostics.log`.
The fixed PowerShell access owner acquires its query-only primary-token
reference before reading the request. It lends that same actor to the native
observer for currentness and role checks at launch. It disposes the actor
before a capture or refusal frame, including cleanup after unused EOF or
malformed input.
The host owner holds the empty file on a read-only descriptor from before
launch and independently admits its staging directory and transitive inputs.
The provider checks the descriptor's OS access mode. The native parent owns
the writer and opens the file with read sharing.

The outer owner keeps the inner exit record on a private pipe until the
original inner process has exited zero, the outer job is empty and the
private stream reaches EOF. It reserves time to terminate and observe its
job when the inner parent stalls. Failed or forced retirement withholds
the native record. The host checks the original relay exit, full watchdog
exit and matching diagnostic bytes. A settled watchdog exit `3` preserves
refusal and permits `private_diagnostic()` after retirement. Only watchdog
exit `0` can complete a successful access capture.

If the supervisor fails to collect the capture, cleanup can still
establish the native outcome separately. The supervisor signals all
original owners before waiting again. The access provider drains the
bounded output remainder and collects the original status. A timed read
can resume at its saved prefix within the remaining retirement time.
In these two provider paths, a failed read, excess data, an interruption
or a failed reader close permanently withholds the native witness.
The host keeps that refusal and any separate failure to collect the same
relay's exit. A relay still live at the cutoff stays with the launch owner.
The relay timeout report omits command arguments.
The [live WSL fixture](../../tasks/windows11-integration.md#settle-the-original-access-relay-through-wsl)
exercises native settlement under the current actor with inert receipts.
Cross-context actor launch and signed installed execution remain open.

If the private pipe fails before retirement can be acknowledged, the fixed
owner exits unsuccessfully and reports the first operation refusal, transport
failure and cleanup codes on its separate diagnostic stream. The
[PowerShell controls](msix/test_prestart_deployment_session.ps1) exercise the
session with closed streams and controlled retirement outcomes.

The [Windows child collector](msix/prestart_child.psm1) reads bounded raw
stdout and stderr from the launch owner's original `Process`. It requires
both EOFs and observed exit under the supplied monotonic deadline. The owner
retains process containment and must settle any outstanding reads attached
to the caught exception. The control script exercises this component with
fixed inert children in 64-bit Windows PowerShell. It performs no package
installation or service operation. [Native controls](msix/test_prestart_child.ps1)

On refusal the owned collector records a termination request error separately
from the primary collection error. It observes the original process, job and
pending reads before disposal. A failed observation or a refusal before release
begins retains the original child for recovery in this process. The
`PrestartObserverChild` exception entry is a one-element reference array.
`DisposalStarted` describes entry into release and does not confirm release.
The [controlled retirement cases](msix/test_prestart_retirement.ps1) use the
real collector with controlled streams and child state.

The collector also supplies `Invoke-PrestartObserver` for the three fixed
SCM observers. Use a dedicated 64-bit Windows PowerShell process with
serialized child launches and an exclusively owned local input directory.
Each native observer launch captures its remaining time from the original
clock. Job creation, suspended process creation, resume and capture
publication after retirement each recheck that cutoff. Keep the original
clock running and retain the enclosing window deadline across launches.
Use `Open-PrestartObserverActor` to retain the launcher primary token and
pass that actor as `-Actor`. Dispose the actor when its owner finishes
observing that context. Role eligibility remains a separate input to the
installed window.
Supply the approved `nevrotick-prestart-observer.exe`, its exact length and
SHA-256, the selector, and the original running Stopwatch and deadline.
For the provisioning access selector, supply `-ExpectedProvisioningUserSid`
from the window owner's independent account admission. Before creating a job
or process, the launcher requires an exact match with the current primary
token's user SID.
For the standard-user denial selector, also supply `-ExpectedStandardUserSid`
from the window owner's independent account admission. Before creating a job
or process, the launcher requires that SID to match the current primary token,
with default elevation type, no elevation, and no Administrators SID in the
token groups, including deny-only membership.
The launcher retains the executable and observes the original suspended
process in its one-child job before resuming it. It compares the observed
primary-token attributes at that boundary and keeps the query-only child
token through capture. Its result contains raw
streams and the original PID and exit code after verified retirement and
input readback. A failed capture can carry the still-owned child for
recovery. This is the same-actor launch primitive for the future installed
window owner. [Native controls](msix/test_prestart_observer.ps1)

For readback of already owned captures, use `join_prestart` in
[the receipt reader](msix/prestart_receipts.py). Both paths apply the same
joined checks and preserve the raw service types, configured SID types
and privilege observations in Engine, Broker order.
The [fixture task](../../tasks/windows11-integration.md#bind-disabled-scm-roles-to-their-installed-msix-images)
records the companion's path and file controls and the held setup.

### B1 diagnostic compiler owner and Sandbox transfer

The standalone diagnostic [`prestart-compiler-owner`](src/bin/prestart_compiler_owner.rs)
is a third binary, separate from the two fixed SCM hosts above. Its source
accepts one canonical nonzero run UUID and implements an ordinary-user check,
fixed Framework64 four-source compilation in a bounded private job, and an
`OutputObservedOnly` receipt. It selects only `prestart_deployment_helpers.dll`
and `receipt.json` for the guest output share; the receipt is not an independent
expected DLL pin.

The separate [`prestart-link` lane](../../scripts/cross-link-service-fixture.py)
selects only this diagnostic Cargo binary and binds the checked source role at
the root and in the copied build source. It accepts one release Cargo artifact,
one matching linker output, and one statically checked PE/PDB pair before an
atomic artifact-directory export. The receipt is written separately; a late
receipt-write failure leaves any exported pair unqualified and requires a new
label after owned cleanup. The two SCM-host `link` lane remains separate. This lane
produces cross-built image evidence only; it neither runs the image nor grants
native actor, mapped-share, module-load or package qualification. A current
six-command graph and twelve-command `privilege-checkpoint` for the exact source
and index epoch are prerequisites before the configured link command.
When Cargo's linker writes an intermediate EXE/PDB under its exact package
build-output directory, the lane requires that pair to match Cargo's final
EXE/PDB bytes and retains both paths through the prepublication bookends. The
export contains only Cargo's final pair.

The WSL [`share_plan`](../windows-sandbox/prestart_helper_mapping.py) reader
prepares fixed read-only input and writable output `wsb share` arguments from
the pinned source roster and an empty, separate output directory. It does not
apply the mappings. The WSL [`admit_owner_output`](msix/prestart_helper_build.py)
reader accepts exactly the DLL and receipt together, checks their shared byte
identity, and requires independently selected run, DLL, compiler and reference
pins. It reads both leaves through one held, checked directory descriptor.
Supply the reference hashes in the fixed order `mscorlib.dll`,
`System.dll`, `System.Core.dll`, `System.Security.dll`. Collect the tool pins
from admitted inputs outside the output transfer. A real Sandbox run still needs an
admitted ordinary-user actor, effective share and protected-work identity,
compiler/reference byte admission, host/job custody, independent DLL pinning,
and held transfer readback. No native B1, installed-load, production-service
or package qualification follows from this source preparation.

The inert [diagnostic image handoff](../windows-sandbox/prestart_compiler_image.py)
checks a selected current-index cross-link receipt and its private EXE/PDB pair
against a separately prepared, exact one-EXE host directory. It returns a third
read-only image share and the fixed guest executable with its single-use
Sandbox/run UUID argument. The launch owner must admit the ordinary-user actor,
recheck current source and mappings, retain protected bytes through launch,
and observe the terminal child and output. The planner performs no native effects.

## Fixture contracts and execution

Both roles use the explicit laboratory card limits: pending wait hint 1,000 ms,
startup/stop allowance 10,000 ms and maximum Running interval 60,000 ms. These are
not product defaults or measured Windows latency guarantees. The Running deadline
is anchored to the Ready observation, before control-loop work admission, and is
never renewed. Pending/Running deadlines cannot interrupt an arbitrary native
call. One startup permit owns synchronous self-token observation through explicit
cleanup attempts; unknown capture/cleanup refuses Ready in either role. Both roles
compare the complete present privilege set before worker preparation: Engine
requires only ChangeNotify; Broker requires ChangeNotify plus disabled Systemtime.
Missing or extra privileges, including unknown or disabled extras, refuse startup.
ChangeNotify may be enabled or disabled. These are checked representation facts,
not a native token or installed-identity qualification. A later sequential permit
owns the actual control loop and the broker's read-only observations and
completes before terminal reporting. These permits do not overlap or enlarge the
one-slot capacity.

The [8 November source handoff](../../tasks/windows11-integration.md#4358-service-source-handoff-and-integration-prerequisites--8-november-2026)
owns reuse for bounded S3.1 integration preparation. The
[9 November portable privilege checkpoint](../../tasks/windows11-integration.md#portable-service-privilege-checkpoint-final-qualification--9-november-2026)
closes the selected platform/caller ordinary and per-file coverage/mutation gates
on its recorded Linux candidate. Product worker/composition adoption, supported
identities/provisioning and native Windows evidence remain open; this fixture is
not a completed production service.

The source path is fixed executable → one dispatcher attempt → role-specific
`ServiceMain` → fixed handler registration → private non-cloneable status token →
the existing portable `ServiceLifecycle` and `ScmStatus` → checked native report.
Argument zero is ignored SCM metadata. Counts above one are rejected without
reading the vector or strings. The process command line selects no role, path,
endpoint, policy or control privilege.

Running acknowledges the admitted control loop. The Engine advertises Stop.
The broker also advertises time-change and power notices through its bound
static handler. `HandlerEx` ignores event and context pointers. Stop closes the broker
mailbox, publishes the existing sticky bit and wakes the owner. A delivered
time-change notice advances the live revision and wakes the same thread. A
delivered suspend blocks capture until the broker observes automatic resume,
which opens a fresh revision. The owner rechecks Stop and the original
monotonic deadline after every wake.

When the connection worker observes Stop, a reversed clock, the service
deadline, a failed wake or an unrepresentable connection cutoff, it closes
the original broker mailbox before returning the terminal decision. A new
time-change notice can no longer issue a revision or request a wake. A
callback already admitted can finish. Expiry of the five-second connection
alone retires that accept and leaves the service mailbox live. If a
Running endpoint poll reports an operation or cleanup failure, including
a failed cancellation at that cutoff, the worker withdraws the reader
before returning the error. The test-only first reply has the same rule.
Submission failure, a short inline write, an unconfirmed inline result
or failed cancellation during submission closes the reader before the
host receives the error. The host fences admission independently and
retains the original work permit until the worker finishes cleanup.
A successful write, an unarmed reservation and a connection-only refusal
leave a live service reader available.

A failed native control signal retains the first Win32 code, including
zero, and closes the original broker mailbox before the fallback thread
notification. A later resume cannot reopen it. The owner checks the same
failure before admitting work and choosing the terminal status, even
when Stop completes without another wait. Earlier primary failures keep
precedence. A pending OS wait may still run to its finite timeout. This
does not synchronize callbacks arriving after the terminal decision or
establish continuity with a separate Engine process.

Under its original permit the broker can retain a checked raw QPC/FILETIME read
for the initial revision and for later notices. A one-second lab cadence also
observes consecutive brackets during quiet periods. A changed frequency,
counter regression, or backward FILETIME retires the original revision.
A final revision check orders reads and sampled invalidations against
concurrent notices. `retained_broker_clock_read` exposes the final historical
attempt, and `retained_broker_clock_break` preserves the latest sampled cause
after recovery. Physical delivery, UTC mapping
and installed service qualification have separate exits. See the
[SCM time-change checkpoint](../../tasks/windows11-integration.md#broker-scm-time-change-and-renewable-raw-observation--22-november-2026).

The owner thread handle and notification have process-lifetime static custody,
without reset or callback-context deallocation. Each report initializes all seven
numeric fields. The registration token is not a `CloseHandle` resource. Its only
owner removes it before the terminal attempt, including failure, and never retries
that context. All required loop cleanup precedes that attempt. The original native
error is captured immediately on its failing thread, before formatting or cleanup.

Only an immutable owner-result receipt is published after the owner returns; it
does not perform more operational work or use the terminal status context. Success
cannot precede actual status acknowledgement. If the dispatcher returns before
that receipt is available, the entry fails with `OutcomeUnavailable`. That honest
conservative race outcome remains part of future native qualification.
An actual dispatcher failure has its own immutable custody and takes precedence
over any owner receipt, including success; it never overwrites that receipt.

Expected failures are fallible and produce nonzero service-specific terminal code
1 where status reporting remains possible. The original typed cause is separately
retained in the result. Unexpected Rust panic in `ServiceMain` aborts this inert
process without unwinding across its ABI or resuming work. This chooses no shipping
privileged-process fault/recovery policy and promises no destructor on abort.
Both native entries use the same private Rust guard exercised by isolated GNU
child-process tests. Its captured panic payload remains owned until abort. The
Rust panic hook runs before the guard can catch an unwinding panic; this guard
establishes neither bounded/redacted hook behavior nor native-fault recovery.
The selected child-test runner must impose a finite deadline and disable core
dumps. GNU child outcomes establish no Windows ABI or native execution result.

The approved tool-only negative cleanup rule is narrower than normal time use.
If a monotonic observation reverses, the fixture retains the last trusted
observation solely for failed-stop bookkeeping. It ends ordinary work, clock
reads and deadline calculations. It still owns outstanding permits through
physical retirement. Only the bounded relative cleanup waits described below
remain available. The historical observation does not assert current time,
restored clock validity or timely cleanup. `ClockReversed` remains the result
when it is the first failure; an earlier original cause retains priority.
Terminal status must be Failed in either case. This inert fixture exception is
neither product clock recovery nor an adopted native fault policy.

The private S3.1 worker interface additionally distinguishes unmarked Pending,
a terminal return marker awaiting physical thread exit/join, and actual Finished.
Finished carries separate optional operation and cleanup facts; health carries
the same tagged kinds and never acknowledges completion. Stop fences admission
before cancellation and captures both Finished facts even when health was never
observed. The first cause retains priority; one distinct later operation and one
later cleanup fact occupy fixed slots beside the existing status failures.
`ServiceFailure::operation()` exposes the secondary operation fact;
`completion()` continues to expose cleanup. Required event 9 reports each retained
operation slot with ERROR severity and fixed worker cause codes. Event IDs 1–8,
nine-byte records and each sixteen-record route retain their meanings and limits.

The v2 diagnostic catalogue adds required ERROR/High event 10 for the first
native cleanup failure observed while an earlier primary error and unresolved
worker custody are both present. Event 5 retains its separate actual-completion
meaning. The live host can route the pending observation before a terminal receipt.
The fixed laboratory ServiceMain exposes its portable snapshot only after a receipt,
so an unresolved invocation still has no externally available native delivery.
The 128-byte v2 layout and IDs 1–9 retain their meanings. An older strict reader
refuses the new ID. The first route attempt per ID remains reserved within the
existing 32-attempt window (ten first-ID credits and 22 shared repeat credits).

For the test-only real-thread composition, a current terminal marker permits a
distinct join-tail wait through the owner's existing wait primitive. Its requested
duration is at most 20 ms, clamped to the original remaining phase deadline before
expiry. Exact expiry first records failure; subsequent marker-gated waits observe
only actual exit/join and grant no new allowance, work, progress or Clean outcome.
The request is neither a minimum polling interval nor a measured rate/latency
guarantee: spurious/early wakes remain possible. Unmarked Pending stays event
driven after expiry. On sticky clock reversal the host discards its phase deadline
and performs no further Clock reads or fallback deadline arithmetic. Shared
`ServiceLifecycle` failed-stop bookkeeping still consumes the historical last
trusted observation; it supplies no trusted host allowance. The marked join tail and
an outstanding native drain may each request a 20 ms relative cleanup wait
after reversal. The drain observes the original operation until retirement.
Neither path renews a budget or establishes timely cleanup. The default
inert Engine worker completes without these waits.

The native Broker acquires one local laboratory named-pipe reservation. This
default reservation is unarmed for request reads and replies. The private
status exchange is test-only. The default executables do not install or
replace a service, change accounts, tokens, privileges, protected files,
policy or the Windows clock, or initiate network, DNS or persistent writes.
They have no installer, shell command execution, wrapper, automatic restart,
elevation or additional runtime.

The [fixture manifest](Cargo.toml) admits `windows-platform` and, on Windows,
`windows-platform-native` for the Broker clock reads. Its direct Windows
binding is `windows-sys` 0.61.2 with defaults off and `Win32_Foundation`,
`Win32_Security`, `Win32_Security_Cryptography`, `Win32_Storage_FileSystem`,
`Win32_System_IO`, `Win32_System_JobObjects`, `Win32_System_Pipes`,
`Win32_System_Services` and `Win32_System_Threading`. The Windows test edge
adds `Win32_Security_Authorization`, `Win32_System_Diagnostics_Etw` and
`Win32_System_Time`. The private managed loopback composition adds the local
Engine as a dev-dependency with defaults disabled and exercises owned
loopback UDP and one joined thread.
The lock preserves admitted registry identities. The retained
graph/ordinary-check receipts cover their frozen candidate; changed source or
features require refreshed admission before dependent checks.

Build with the [repository toolchain](../../rust-toolchain.toml). The
standalone manifest declares Rust 1.100. Its workspace path dependencies
now require Rust 1.101.0. See [the compiler checkpoint](../../tasks/build-optimization.md#c424-update-the-admitted-compiler-and-product-dependencies--28-december-2026)
for the admitted inputs and limits.

The historical Rust 1.99.1 source inspection selected the futex parker on the
standard Windows target.
In that inspected source, `Thread::unpark` uses its existing parker, a Release
atomic swap and, when needed,
`WakeByAddressSingle`; the inspected path has no allocator, Rust mutex, waiting,
formatting or user callback. `OnceLock::get` is nonblocking. Thread/TLS initialization
occurs in `ServiceMain` before handler registration, never in HandlerEx. This is
source evidence, not a universal latency guarantee or a native pass.

Primary references:

- [Rust Thread::unpark](https://doc.rust-lang.org/std/thread/struct.Thread.html#method.unpark)
  and [park_timeout](https://doc.rust-lang.org/std/thread/fn.park_timeout.html).
- Pinned local `rust-src`: `std/src/thread/thread.rs`,
  `std/src/sys/sync/thread_parking/{mod,futex}.rs`,
  `std/src/sys/sync/futex/windows.rs` and `std/src/sync/once_lock.rs`.
- [SCM dispatcher](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-startservicectrldispatcherw),
  [handler registration](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-registerservicectrlhandlerexw),
  [HandlerEx](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nc-winsvc-lphandler_function_ex)
  and [status reporting](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-setservicestatus).

Host tests exercise the actual private hosting core with injected registration,
status, monotonic observations and finite waits, plus both real GNU executable
entries. They establish no Windows API failure, callback delivery, token, native
latency, MSIX, installed-service or product qualification result. Compiler/lint,
coverage/mutation, graph and actual native/package evidence remain separate.

`qualification.py privilege-checkpoint` batches the existing twelve format,
Clippy, debug/release test, doctest and rustdoc checks under one admission. The
fixture metric consumer accepts a current single-command `fixture-test`
receipt or the ordinary fixture test result from the full checked
`privilege-checkpoint`. `metrics.py coverage` selects host, error, diagnostics,
the private Engine worker and the portable threaded writer. The writer's unit
controls live in a separate source file so they have no writer line credit.
The metric reader's `metric_test_output.py` separately accounts for the exact
serial journal process parents, their seven nested worker observations and the
one source-owned ignored worker. Only successful ordinary tests, including the
completed parents, enter the roster. An interrupted transcript does not independently prove a
kill; parent assertions retain exit-status and cleanup ownership. The intentional
child error supplies no ordinary failure or mutation kill. Source receipts must
also bind the captured serial environment; other roles, skips, filters, unknown
histories and incomplete parents refuse. Complete unrelated outer assertions have
separate buffered/nocapture admission and attribution, with child regions excluded
from the attribution view while the received evidence digest is retained.
The dedicated `llvm-cov-target` path family preserves the same library role and
hash checks. Receiving controls do not qualify a genuine instrumented launch,
Linux custody/limits, coverage or mutation campaign; exact current producer and
source/roster/graph/tool admission remain prerequisites. No journal subject or
campaign is selected by this reader preparation.
The prepared registration adds `journal-coverage`, `journal-codec-*` and
`journal-storage-*` only for the two private fixture files.
The pure journal has separate compiler and
metric roles. [C407](../../tasks/development-backlog.md#c401-to-c407-recover-delivered-rate-and-settle-the-original-request--28-december-2026)
records the exact candidate and line evidence. The campaign remains closed
in `policy/service-journal-analysis.json`. These roles cannot supply fixture
or diagnostics scores. The fixture reader still needs a genuine instrumented
launch under the shared-role checks.

A distinct receiving child now
prepares completed nocapture parent assertions after source-reachable child
prefixes. Checked passed/failed outcomes, exact two-heading failure tails,
command-selected Cargo101 footers, actual failed-name/source ownership and the
source receipt's separate library partition are required. The raw digest is
retained while child regions are excluded from attribution. One-heading authored
nocapture fixtures are corrected to the pinned formatter's two headings; they
were never genuine failed-parent observations. Buffered parent failures,
incomplete output and teardown warnings refuse. No OS termination, Rust mutation
kill or campaign result follows from authored receiving controls. Follow the
owning backlog checkpoints and their separate incomplete statuses before admission.
The new failed-parent receiving seam passed 38 selected Windows-Python controls
on its frozen sources, including nineteen new methods. This supplies no genuine
Rust-parent failure or current campaign result and does not requalify the earlier
registration correction; combined working files remain unstaged.
`enumerate`/`mutation` retain the existing
three native cargo-mutants owners. Native execution uses the pinned supported
`--in-place` mode in a complete private derivative, with one mutation thread
and only the selected file writable through both aliases. Manifests, tests,
dependencies and the original base remain read-only; full restoration is checked
after each owner. The worker is omitted by ordinary discovery;
`worker-enumerate` admits its separate complete direct-file inventory, and
`worker-replay-pilot`/`worker-replay` require an independently reviewed current
inventory. They retain raw direct identities and actual Build/Test results, never
native cargo-mutants outcomes. A pilot earns no full-file score. Full replay
retains exact worker overlays, complete reconstruction identities and command
links while retiring only checked private derivatives. Independently verify all
archived overlays after the last subprocess before accepting qualification.
`writer-enumerate`, `writer-replay-pilot` and `writer-replay` use the same
bounded direct replay with the exact `src/diagnostics_thread.rs` owner, a
separate schema and a separate overlay archive. Writer behavioral credit
requires the named queue or host writer control at its corresponding test
file. The roster, complete enumeration and review bind the exact candidate.

The runner keeps a 4-GiB disk and 1-GiB available-memory reserve during commands;
metric exports explicitly preserve 4 GiB before and during copying. Original inputs stay read-only; explicit private native mutation outputs are
confined to the selected file at both namespace aliases. Each replay
starts from an absent/empty private target, then requires successful package-only
Cargo cleaning and fresh fixture libtest artifacts for variants and restoration.

For `graph`, `fixture-test` and `privilege-checkpoint`, `--scratch-root` can select an existing
private, user-owned directory outside the checkout and read-only inputs. For
example, create a private child of the WSL tmpfs with
`mktemp -d /mnt/wsl/nevrotick-service.XXXXXXXX` and pass its absolute path.
The runner creates a new label directory there and checks the 4-GiB reserve
on both filesystems. Raw receipts stay in the existing main-repository
directory, and the shared cache lock still serializes writers. Retire the
owned derived work only after process exit and receipt inspection. Metrics
and Windows cross-link retain their existing storage routes.
Platform-only measurements do not qualify these callers. The existing W11 task
retains the exact candidates, first failures and native/production limits.

When changing a collector, start with its own selection. Run the fixture
reader controls with `python3 -IB -m unittest discover -s tools/windows-service-fixture`
and the shared service reader with
`python3 -IB -m unittest discover -s scripts/tests -p test_verify_service_analysis.py`.
Use the raw Build and Test logs from an admitted run to check the revised
reader before scheduling another build. A worker replay pilot exercises
direct-file generation and restoration. The three ordinary cargo-mutants
owners instead use the pinned tool's in-place Build/Test output. Every viable
variant, including a reviewed equivalent, must show a new build of each role
containing the mutation and a launch of the corresponding test executable.
On GNU, host and diagnostics affect the libtest. The common error module also
feeds the normal library and its dependents. Cargo can reuse unaffected
artifacts. An abort without a selected assertion still needs its separate
supervised observation.

For a changed producer or environment, check tool discovery, the admitted
graph, formatting and Clippy before an expensive cohort. Follow a real
healthy/fault/restored selection through the intended reader and export.
Reuse a matching receipt when those inputs and consumers still match.

For a fixture metric stage on WSL, run the existing `metrics.py` lane with
`--durable-stage <stage-id> --deadline-monotonic <absolute-deadline>` on the
distro disk. Supply the existing graph, test, and any required inventory
receipts as usual. Use a fresh output label for each attempt and the same
stage ID and deadline for retries. The first attempt binds the deadline and
Linux boot ID under `durable-metric-stages/`. After a reboot or authorized
budget amendment, record the prior usage and remaining allowance before
starting the named successor. This route requires 6 GiB free at launch,
keeps the 4-GiB execution/export reserve, and leaves the original disk
workspace accessible after an interruption or incomplete export. A child
may still have output in its own buffers when interrupted. An incomplete
receipt cannot establish a passing score.

The configured Linux runner admits the observed core collector before abort
controls. File collectors use process RLIMIT_CORE 0; pipe collectors use the
Linux sentinel 1 that refuses before launching the collector. Both soft and hard
limits are checked. Socket collectors remain unadmitted. This changes no host
core_pattern, trust or protection setting. The matching WSL kernel source is
[Microsoft coredump_pipe](https://github.com/microsoft/WSL2-Linux-Kernel/blob/linux-msft-wsl-6.18.58.1/fs/coredump.c#L917-L942);
child native signal/core observations remain execution evidence, not a universal
crash-handler qualification.
