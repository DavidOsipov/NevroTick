# SPDX-License-Identifier: GPL-2.0-only
# GUEST ONLY: W11-W10/P6, MD-P4, CHECK-18/20/26/27.
# The host controller owns the identified offline guest and both mapped paths.
[CmdletBinding(PositionalBinding = $false)]
param(
    [Parameter(Mandatory = $true)][string]$InputRoot,
    [Parameter(Mandatory = $true)][string]$OutputRoot,
    [Parameter(Mandatory = $true)][string]$RunId,
    [Parameter(Mandatory = $true)][string]$ScriptSha256
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$manifestPin = 'b3d708377292410937de5d3dd206413885707b4992f7f2de1bd5ffec3d4069e1'
$toolPin = '40e1490d0231915e207d5c091b380ac4396a9a3c1dc110dbc52056e6b9cf9205'
$configPin = 'a02a4b1cd718edd1a7480f0f1388f7770f137db02b829fa1792369d261350935'
$mapName = 'NevroTick.S06.ArtworkLab'
$omittedName = 'Square44x44Logo.targetsize-16_altform-unplated.png'
$utf8 = [Text.UTF8Encoding]::new($false, $true)
$assetNames = @(
    foreach ($stem in 'PackageLogo', 'Square150x150Logo', 'Square44x44Logo') {
        $stem + '.png'
        $stem + '.scale-200.png'
        $stem + '.scale-400.png'
    }
    foreach ($size in 16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256) {
        'Square44x44Logo.targetsize-' + $size + '.png'
        'Square44x44Logo.targetsize-' + $size + '_altform-unplated.png'
        'Square44x44Logo.targetsize-' + $size + '_altform-lightunplated.png'
    }
)
$inputNames = @('priconfig.xml', 'tools/makepri.exe') + @(
    foreach ($name in $assetNames) { 'project/Assets/' + $name }
)
$commands = [Collections.Generic.List[object]]::new()
$files = [ordered]@{}
$report = [ordered]@{
    schema_version = 1
    scope = 'artwork-pri-lab'
    run_id = $RunId
    status = 'incomplete'
    failure = $null
    cleanup_failure = $null
    script_sha256 = $ScriptSha256
    input_set_sha256 = $manifestPin
    guest = $null
    offline_before = $false
    offline_after = $false
    scratch_created = $false
    scratch_removed = $false
    tool = $null
    commands = $commands
    pairs = [ordered]@{}
    artifacts = [ordered]@{}
}

function Require-Plain([string]$Path, [bool]$Directory) {
    $attributes = [IO.File]::GetAttributes($Path)
    if (($attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or
        [bool]($attributes -band [IO.FileAttributes]::Directory) -ne $Directory) {
        throw 'pri:path-kind'
    }
}

function Require-Entries([string]$Path, [AllowEmptyCollection()][string[]]$Names) {
    Require-Plain $Path $true
    [int]$count = 0
    foreach ($entry in [IO.Directory]::EnumerateFileSystemEntries($Path)) {
        if ([IO.Path]::GetFileName($entry) -cnotin $Names) { throw 'pri:directory-contents' }
        $count++
        if ($count -gt $Names.Count) { throw 'pri:directory-contents' }
    }
    if ($count -ne $Names.Count) { throw 'pri:directory-contents' }
}

function New-Blob([AllowEmptyCollection()][byte[]]$Data) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        return [pscustomobject]@{
            Data = $Data
            Sha256 = ([BitConverter]::ToString($sha.ComputeHash($Data))).Replace('-', '').ToLowerInvariant()
        }
    } finally { $sha.Dispose() }
}

function Read-Blob([string]$Path, [int]$Limit, [switch]$AllowEmpty) {
    Require-Plain $Path $false
    $stream = [IO.FileStream]::new($Path, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        if (($stream.Length -eq 0 -and -not $AllowEmpty) -or $stream.Length -gt $Limit) {
            throw 'pri:file-size'
        }
        [byte[]]$data = New-Object byte[] ([int]$stream.Length)
        [int]$read = 0
        while ($read -lt $data.Length) {
            [int]$step = $stream.Read($data, $read, $data.Length - $read)
            if ($step -le 0) { throw 'pri:file-changed' }
            $read += $step
        }
        if ($stream.ReadByte() -ne -1) { throw 'pri:file-changed' }
        Require-Plain $Path $false
        return (New-Blob $data)
    } finally { $stream.Dispose() }
}

function Write-Blob([string]$Path, [psobject]$Blob) {
    $stream = [IO.FileStream]::new($Path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try {
        $stream.Write($Blob.Data, 0, $Blob.Data.Length)
        $stream.Flush()
    } finally { $stream.Dispose() }
}

function Require-Offline {
    foreach ($route in (NetTCPIP\Get-NetRoute -PolicyStore ActiveStore -IncludeAllCompartments -ErrorAction Stop)) {
        if ($route.DestinationPrefix -cin @('0.0.0.0/0', '::/0')) { throw 'pri:default-route' }
    }
}

function Read-InputTree {
    Require-Entries $InputRoot @('artwork-pri-lab.ps1', 'input-set.json', 'priconfig.xml', 'project', 'tools')
    Require-Entries (Join-Path $InputRoot 'tools') @('makepri.exe')
    Require-Entries (Join-Path $InputRoot 'project') @('Assets')
    Require-Entries (Join-Path $InputRoot 'project\Assets') $assetNames
    $scriptBlob = Read-Blob $PSCommandPath 65536
    $manifestBlob = Read-Blob (Join-Path $InputRoot 'input-set.json') 16384
    if ($scriptBlob.Sha256 -cne $ScriptSha256 -or $manifestBlob.Sha256 -cne $manifestPin) {
        throw 'pri:control-pin'
    }
    $document = ConvertFrom-Json -InputObject ($utf8.GetString($manifestBlob.Data))
    $rows = @($document.files.PSObject.Properties)
    if ($rows.Count -ne 53) { throw 'pri:manifest-rows' }
    $inputs = @{}
    foreach ($row in $rows) {
        if ($row.Name -cnotin $inputNames -or $inputs.ContainsKey($row.Name)) { throw 'pri:manifest-member' }
        [int]$limit = if ($row.Name -ceq 'tools/makepri.exe') { 928240 } else { 262144 }
        $blob = Read-Blob (Join-Path $InputRoot $row.Name.Replace('/', '\')) $limit
        if ($blob.Data.Length -ne $row.Value.bytes -or $blob.Sha256 -cne $row.Value.sha256) {
            throw 'pri:input-pin'
        }
        $inputs.Add($row.Name, $blob)
    }
    if ($inputs['tools/makepri.exe'].Sha256 -cne $toolPin -or
        $inputs['priconfig.xml'].Sha256 -cne $configPin) { throw 'pri:fixed-input-pin' }
    return $inputs
}

function New-Capture([IO.Stream]$Stream) {
    $buffer = New-Object byte[] 4096
    $pending = $Stream.BeginRead($buffer, 0, $buffer.Length, $null, $null)
    return [pscustomobject]@{
        Stream = $Stream
        Buffer = $buffer
        Pending = $pending
        Data = [IO.MemoryStream]::new()
        Eof = $false
        Overflow = $false
    }
}

function Pump-Capture([psobject]$Capture) {
    if ($Capture.Eof -or $null -eq $Capture.Pending -or -not $Capture.Pending.IsCompleted) { return }
    $pending = $Capture.Pending
    $Capture.Pending = $null
    [int]$count = $Capture.Stream.EndRead($pending)
    if ($count -eq 0) {
        $Capture.Eof = $true
        return
    }
    [int]$recorded = [Math]::Min($count, [int](96000 - $Capture.Data.Length))
    if ($recorded -lt $count) { $Capture.Overflow = $true }
    $Capture.Data.Write($Capture.Buffer, 0, $recorded)
    $Capture.Pending = $Capture.Stream.BeginRead($Capture.Buffer, 0, $Capture.Buffer.Length, $null, $null)
}

function Invoke-MakePri([string]$Label, [string]$Arguments) {
    $row = [ordered]@{
        label = $Label
        started = $false
        pid = $null
        reaped = $false
        killed = $false
        exit_code = $null
        stdout_bytes = 0
        stderr_bytes = 0
        failure = $null
    }
    $commands.Add($row)
    $process = [Diagnostics.Process]::new()
    $stdout = $null
    $stderr = $null
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $childPhase = 'pri:child-start'
    try {
        $info = [Diagnostics.ProcessStartInfo]::new()
        $info.FileName = $privateTool
        $info.Arguments = $Arguments
        $info.WorkingDirectory = $scratch
        $info.EnvironmentVariables['TEMP'] = $temporary
        $info.EnvironmentVariables['TMP'] = $temporary
        $info.EnvironmentVariables['PATH'] = [Environment]::SystemDirectory
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.RedirectStandardOutput = $true
        $info.RedirectStandardError = $true
        $process.StartInfo = $info
        if (-not $process.Start()) { throw 'pri:child-start' }
        $row.started = $true
        $row.pid = $process.Id
        $childPhase = 'pri:child-capture'
        $stdout = New-Capture $process.StandardOutput.BaseStream
        $stderr = New-Capture $process.StandardError.BaseStream
        while ($true) {
            if ($clock.ElapsedMilliseconds -ge 15000) { throw 'pri:child-deadline' }
            Pump-Capture $stdout
            Pump-Capture $stderr
            if ($stdout.Overflow -or $stderr.Overflow) { throw 'pri:child-output-limit' }
            if ($process.WaitForExit(0) -and $stdout.Eof -and $stderr.Eof) {
                $row.reaped = $true
                $row.exit_code = $process.ExitCode
                break
            }
            [Threading.Thread]::Sleep(10)
        }
        if ($clock.ElapsedMilliseconds -ge 15000) { throw 'pri:child-deadline' }
        if ($row.exit_code -ne 0) { throw 'pri:child-exit' }
    } catch {
        if ($_.Exception.Message -cin @('pri:child-output-limit', 'pri:child-deadline', 'pri:child-exit')) {
            $row.failure = $_.Exception.Message
        } else { $row.failure = $childPhase }
    } finally {
        $cleanupClock = [Diagnostics.Stopwatch]::StartNew()
        if (-not $row.reaped) {
            # Start may throw after creating the child. Preserve uncertainty if
            # neither the process object nor the host owner can establish exit.
            try {
                if (-not $process.HasExited) {
                    $process.Kill()
                    $row.killed = $true
                }
            } catch { }
            try {
                [int]$remaining = [Math]::Max(0, [int](2000 - $cleanupClock.ElapsedMilliseconds))
                $row.reaped = $process.WaitForExit($remaining)
                if ($row.reaped) { $row.exit_code = $process.ExitCode }
            } catch { $row.reaped = $false }
        }
        # Drain only the available tail within the same retirement allowance.
        # An overflow remains a failure, and its retained prefix stays bounded.
        if ($row.reaped -and $null -ne $stdout -and $null -ne $stderr) {
            try {
                while ((-not $stdout.Eof -or -not $stderr.Eof) -and $cleanupClock.ElapsedMilliseconds -lt 2000) {
                    Pump-Capture $stdout
                    Pump-Capture $stderr
                    if (-not $stdout.Eof -or -not $stderr.Eof) { [Threading.Thread]::Sleep(10) }
                }
            } catch {
                if ($null -eq $row.failure) { $row.failure = 'pri:child-capture' }
            }
        }
        if ($row.started -and ($null -eq $stdout -or $null -eq $stderr -or
            -not $stdout.Eof -or -not $stderr.Eof)) {
            $script:uncertainStreams = $true
        }
        try {
            if ($null -ne $stdout) {
                $files.Add(($Label + '.stdout'), (New-Blob ($stdout.Data.ToArray())))
                $row.stdout_bytes = [int]$stdout.Data.Length
            }
            if ($null -ne $stderr) {
                $files.Add(($Label + '.stderr'), (New-Blob ($stderr.Data.ToArray())))
                $row.stderr_bytes = [int]$stderr.Data.Length
            }
        } catch {
            if ($null -eq $row.failure) { $row.failure = 'pri:child-capture' }
        } finally {
            if ($null -ne $stdout) { $stdout.Data.Dispose() }
            if ($null -ne $stderr) { $stderr.Data.Dispose() }
            $process.Dispose()
        }
    }
    if ($null -ne $row.failure) { throw $row.failure }
}

function Require-Project([string]$Project, [string[]]$Names) {
    Require-Entries $Project @('Assets')
    $assets = Join-Path $Project 'Assets'
    Require-Entries $assets $Names
    foreach ($name in $Names) {
        $blob = Read-Blob (Join-Path $assets $name) 262144
        if ($blob.Sha256 -cne $inputs['project/Assets/' + $name].Sha256) { throw 'pri:project-pin' }
    }
}

function Invoke-Pair([string]$Prefix, [string]$Project, [string[]]$Names) {
    Require-Project $Project $Names
    Require-Offline
    $pri = Join-Path $workOutputs ($Prefix + '.pri')
    $index = Join-Path $workOutputs ($Prefix + '.index.xml')
    $dump = Join-Path $workOutputs ($Prefix + '.xml')
    # All paths are absolute, use no quote or trailing backslash, and are
    # interpolated into fixed Windows argv with each path in its own quotes.
    $newArgs = 'new /pr "' + $Project + '" /cf "' + $privateConfig + '" /in ' + $mapName +
        ' /of "' + $pri + '" /il "' + $index + '"'
    Invoke-MakePri ($Prefix + '-new') $newArgs
    $indexBlob = Read-Blob $index (4 * 1024 * 1024)
    $dumpArgs = 'dump /if "' + $pri + '" /of "' + $dump + '" /dt Detailed'
    Require-Plain $pri $false
    $heldPri = [IO.FileStream]::new($pri, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        $before = Read-Blob $pri 65536
        Invoke-MakePri ($Prefix + '-dump') $dumpArgs
        $after = Read-Blob $pri 65536
    } finally { $heldPri.Dispose() }
    $dumpBlob = Read-Blob $dump 65536
    if ($after.Sha256 -cne $before.Sha256) { throw 'pri:changed-during-dump' }
    Require-Project $Project $Names
    $files.Add(($Prefix + '.pri'), $after)
    $files.Add(($Prefix + '.index.xml'), $indexBlob)
    $files.Add(($Prefix + '.xml'), $dumpBlob)
    $report.pairs.Add($Prefix, [ordered]@{
        source_count = $Names.Count
        pri_before_sha256 = $before.Sha256
        pri_after_sha256 = $after.Sha256
        dump_sha256 = $dumpBlob.Sha256
    })
}

function Remove-OwnedTree([string]$Path, [int]$Depth, [ref]$Remaining) {
    Require-Plain $Path $true
    if ($Depth -gt 5) { throw 'pri:scratch-depth' }
    foreach ($entry in [IO.Directory]::EnumerateFileSystemEntries($Path)) {
        $Remaining.Value--
        if ($Remaining.Value -lt 0) { throw 'pri:scratch-count' }
        $attributes = [IO.File]::GetAttributes($entry)
        if (($attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw 'pri:scratch-link' }
        if (($attributes -band [IO.FileAttributes]::Directory) -ne 0) {
            Remove-OwnedTree $entry ($Depth + 1) $Remaining
        } else { [IO.File]::Delete($entry) }
    }
    [IO.Directory]::Delete($Path, $false)
}

$phase = 'pri:arguments'
$outputAdmitted = $false
$scratch = $null
$heldTool = $null
$uncertainStreams = $false
try {
    if ($RunId -cnotmatch '\A[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\z' -or
        $RunId -ceq '00000000-0000-0000-0000-000000000000' -or
        $ScriptSha256 -cnotmatch '\A[0-9a-f]{64}\z' -or
        $InputRoot -cnotmatch '\AC:\\[a-zA-Z0-9_-]{1,96}\z' -or
        $OutputRoot -cnotmatch '\AC:\\[a-zA-Z0-9_-]{1,96}\z' -or $InputRoot -ieq $OutputRoot -or
        $PSCommandPath -cne ($InputRoot + '\artwork-pri-lab.ps1')) { throw 'pri:arguments' }

    $phase = 'pri:guest-profile'
    if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or
        [Environment]::OSVersion.Version.Build -ne 26100 -or
        [Environment]::UserName -cne 'WDAGUtilityAccount' -or
        -not [Environment]::Is64BitProcess -or $PSVersionTable.PSEdition -cne 'Desktop' -or
        $PSVersionTable.PSVersion.Major -ne 5 -or $PSVersionTable.PSVersion.Minor -ne 1) { throw $phase }
    $processors = @(CimCmdlets\Get-CimInstance -ClassName Win32_Processor -OperationTimeoutSec 5)
    if ($processors.Count -eq 0 -or @($processors | Where-Object Architecture -NE 9).Count -ne 0) {
        throw $phase
    }
    $report.guest = [ordered]@{ build = 26100; architecture = 'AMD64'; account = 'WDAGUtilityAccount' }
    $phase = 'pri:offline-before'
    Require-Offline
    $report.offline_before = $true

    $phase = 'pri:mapping'
    Require-Plain 'C:\' $true
    Require-Plain $InputRoot $true
    Require-Entries $OutputRoot @()
    $outputAdmitted = $true

    $phase = 'pri:input-admission'
    $inputs = Read-InputTree

    $phase = 'pri:scratch'
    $local = [Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)
    if ($local -cnotmatch '\AC:\\[a-zA-Z0-9_(). -]+(?:\\[a-zA-Z0-9_(). -]+)*\z' -or
        [IO.Path]::GetFullPath($local) -cne $local) { throw $phase }
    for ($parent = [IO.DirectoryInfo]::new($local); $null -ne $parent; $parent = $parent.Parent) {
        Require-Plain $parent.FullName $true
    }
    $scratch = Join-Path $local ('NevroTickArtworkPri-' + $RunId)
    if (Test-Path -LiteralPath $scratch) { throw $phase }
    $null = New-Item -ItemType Directory -Path $scratch
    $report.scratch_created = $true
    Require-Plain $scratch $true
    $complete = Join-Path $scratch 'complete'
    $omitted = Join-Path $scratch 'omitted'
    $privateTools = Join-Path $scratch 'tools'
    $temporary = Join-Path $scratch 'temp'
    $workOutputs = Join-Path $scratch 'outputs'
    foreach ($path in $complete, $omitted, $privateTools, $temporary, $workOutputs,
        (Join-Path $complete 'Assets'), (Join-Path $omitted 'Assets')) {
        $null = New-Item -ItemType Directory -Path $path
    }
    $privateTool = Join-Path $privateTools 'makepri.exe'
    $privateConfig = Join-Path $scratch 'priconfig.xml'
    Write-Blob $privateTool ($inputs['tools/makepri.exe'])
    Write-Blob $privateConfig ($inputs['priconfig.xml'])
    $omittedNames = @($assetNames | Where-Object { $_ -cne $omittedName })
    foreach ($name in $assetNames) {
        $image = $inputs['project/Assets/' + $name]
        Write-Blob (Join-Path $complete ('Assets\' + $name)) $image
        if ($name -cne $omittedName) { Write-Blob (Join-Path $omitted ('Assets\' + $name)) $image }
    }
    if ($assetNames.Count -ne 51 -or $omittedNames.Count -ne 50 -or
        (Read-Blob $privateTool 928240).Sha256 -cne $toolPin -or
        (Read-Blob $privateConfig 4096).Sha256 -cne $configPin) { throw 'pri:private-input-pin' }
    $phase = 'pri:signature'
    $heldTool = [IO.FileStream]::new($privateTool, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    if ((Read-Blob $privateTool 928240).Sha256 -cne $toolPin) { throw $phase }
    $signature = Microsoft.PowerShell.Security\Get-AuthenticodeSignature -LiteralPath $privateTool
    if ($signature.Status.ToString() -cne 'Valid' -or $signature.SignatureType.ToString() -cne 'Authenticode' -or
        $null -eq $signature.SignerCertificate -or
        $signature.SignerCertificate.Subject -cnotmatch '(^|, )O=Microsoft Corporation(,|$)' -or
        $null -eq $signature.TimeStamperCertificate) { throw $phase }
    $fileVersion = [Diagnostics.FileVersionInfo]::GetVersionInfo($privateTool).FileVersion
    if ($fileVersion -cne '10.0.28000.2705 (WinBuild.160101.0800)') { throw 'pri:tool-version' }
    $report.tool = [ordered]@{
        sha256 = $toolPin
        signature_type = 'Authenticode'
        timestamped = $true
        signer_subject = $signature.SignerCertificate.Subject
        file_version = $fileVersion
    }

    $phase = 'pri:complete'
    Invoke-Pair 'complete' $complete $assetNames
    $phase = 'pri:omitted'
    Invoke-Pair 'omitted' $omitted $omittedNames
    $phase = 'pri:output-bookend'
    Require-Entries $workOutputs @('complete.pri', 'complete.index.xml', 'complete.xml',
        'omitted.pri', 'omitted.index.xml', 'omitted.xml')
    foreach ($name in [IO.Directory]::EnumerateFiles($workOutputs)) {
        $leaf = [IO.Path]::GetFileName($name)
        if ((Read-Blob $name (4 * 1024 * 1024)).Sha256 -cne $files[$leaf].Sha256) {
            throw 'pri:output-bookend'
        }
    }
    $phase = 'pri:input-bookend'
    $null = Read-InputTree
    Require-Project $complete $assetNames
    Require-Project $omitted $omittedNames
    if ((Read-Blob $privateTool 928240).Sha256 -cne $toolPin -or
        (Read-Blob $privateConfig 4096).Sha256 -cne $configPin) { throw $phase }
    $phase = 'pri:offline-after'
    Require-Offline
    $report.offline_after = $true
} catch {
    $report.failure = $phase
} finally {
    try {
        if ($null -ne $heldTool) { $heldTool.Dispose() }
        if ($report.scratch_created) {
            if ($uncertainStreams) { throw 'pri:retirement-unconfirmed' }
            foreach ($command in $commands) {
                if (-not $command.reaped) { throw 'pri:retirement-unconfirmed' }
            }
            [int]$remaining = 256
            Remove-OwnedTree $scratch 0 ([ref]$remaining)
            if (Test-Path -LiteralPath $scratch) { throw 'pri:scratch-remains' }
            $report.scratch_removed = $true
        }
    } catch {
        $report.cleanup_failure = 'pri:scratch-cleanup'
    }
}

if (-not $outputAdmitted) { exit 1 }
try {
    Require-Entries $OutputRoot @()
    foreach ($name in $files.Keys) {
        $blob = $files[$name]
        $path = Join-Path $OutputRoot $name
        Write-Blob $path $blob
        if ((Read-Blob $path ([Math]::Max(1, $blob.Data.Length)) -AllowEmpty).Sha256 -cne $blob.Sha256) {
            throw 'pri:export'
        }
        $report.artifacts.Add($name, [ordered]@{ bytes = $blob.Data.Length; sha256 = $blob.Sha256 })
    }
    Require-Entries $OutputRoot @($report.artifacts.Keys)
} catch {
    if ($null -eq $report.failure) { $report.failure = 'pri:export' }
}
if ($null -eq $report.failure -and $null -eq $report.cleanup_failure -and $report.scratch_removed -and
    $report.offline_before -and $report.offline_after -and $commands.Count -eq 4 -and
    $report.pairs.Count -eq 2 -and $report.artifacts.Count -eq 14) { $report.status = 'passed' }

try {
    Require-Entries $OutputRoot @($report.artifacts.Keys)
    $receipt = ConvertTo-Json -InputObject $report -Depth 6 -Compress
    $terminal = New-Blob ($utf8.GetBytes($receipt + "`n"))
    if ($terminal.Data.Length -gt 16384) { exit 1 }
    $pendingReceipt = Join-Path $OutputRoot 'guest.json.pending'
    Write-Blob $pendingReceipt $terminal
    if ((Read-Blob $pendingReceipt 16384).Sha256 -cne $terminal.Sha256) { exit 1 }
    [IO.File]::Move($pendingReceipt, (Join-Path $OutputRoot 'guest.json'))
} catch { exit 1 }
if ($report.status -cne 'passed') { exit 1 }
exit 0
