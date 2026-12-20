# SPDX-License-Identifier: GPL-2.0-only
#Requires -Version 5.1
#Requires -PSEdition Desktop
param([Parameter(Mandatory)][ValidateSet('healthy', 'expired', 'recover', 'writer-release', 'writer-recover',
                                        'writer-owner-incomplete')]
      [string]$Case, [switch]$WriterOwner)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# These two controls run in a fresh private guest directory with the five
# admitted Add-Type sources. Each owner lends its pipes to exactly one job.
function Invoke-WriterOwner([string]$Directory, [bool]$Recover) {
    $parts = @('prestart_actor_token.cs', 'prestart_archive_facts.cs', 'prestart_observer_child.cs',
        'prestart_scm_window.cs', 'prestart_deployment_job.cs')
    $sources = @($parts | ForEach-Object { Join-Path $PSScriptRoot $_ })
    Add-Type -LiteralPath $sources -ReferencedAssemblies @('System.dll','System.Core.dll','System.Security.dll') -WarningAction Stop
    $entry = Join-Path $Directory 'prestart_deployment_relay.ps1'
    $interpreter = Join-Path $PSHOME 'powershell.exe'
    $worker = @'
param([guid]$RunId, [long]$WorkDeadlineTick, [long]$RetirementDeadlineTick, [switch]$Writer)
$ErrorActionPreference = 'Stop'
$source = [Console]::OpenStandardInput()
$sink = [IO.BinaryWriter]::new([Console]::OpenStandardOutput())
if ($Writer) {
    if ($source.ReadByte() -ne 87) { exit 21 }
    $sink.Write([byte]75)
    $sink.Flush()
    if ($source.ReadByte() -ne 76) { exit 22 }
    exit 0
}
if ($RunId -eq [guid]::Empty -or [Diagnostics.Stopwatch]::GetTimestamp() -ge $WorkDeadlineTick -or
    $WorkDeadlineTick -ge $RetirementDeadlineTick) { exit 23 }
$relay = [Diagnostics.Process]::GetCurrentProcess()
$sink.Write([int]$relay.Id)
$sink.Write($relay.StartTime.ToFileTimeUtc())
$sink.Flush()
if ($source.ReadByte() -ne 82) { exit 24 }
$info = [Diagnostics.ProcessStartInfo]::new()
$info.FileName = Join-Path $PSHOME 'powershell.exe'
$info.Arguments = '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' + $PSCommandPath + '" -Writer'
$info.UseShellExecute = $false
$info.CreateNoWindow = $true
# Redirect only stderr. The writer must use the original stdin and stdout
# directly, after the relay and its copy of the output handle have gone away.
$info.RedirectStandardError = $true
$child = [Diagnostics.Process]::Start($info)
$sink.Write([int]$child.Id)
$sink.Write($child.StartTime.ToFileTimeUtc())
$sink.Flush()
$child.Dispose()
exit 0
'@
    $null = New-Item -ItemType Directory -Path $Directory
    $null = New-Item -ItemType Directory -Path (Join-Path $Directory 'prestart-temp')
    [IO.File]::WriteAllText($entry, $worker, [Text.Encoding]::ASCII)
    $wire = [IO.BinaryWriter]::new([Console]::OpenStandardOutput())
    [long]$first = [Diagnostics.Stopwatch]::GetTimestamp()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    [long]$last = [Diagnostics.Stopwatch]::GetTimestamp()
    $wire.Write($first)
    $wire.Write($last)
    $wire.Flush()
    $report = [NevroTick.PrestartObserverChild]::RunDeploymentRelayJob(
        $entry, (Get-Item -LiteralPath $entry).Length, (Get-FileHash -LiteralPath $entry).Hash.ToLowerInvariant(),
        (Get-Item -LiteralPath $interpreter).Length, (Get-FileHash -LiteralPath $interpreter).Hash.ToLowerInvariant(),
        [guid]::NewGuid(), $clock, 8000, 12000)
    if (!$report.Pid -or $report.ExitCode -ne 0 -or !$report.JobEmpty -or $report.TotalProcesses -lt 2 -or
        $report.VerifiedProcessLimit -ne 8 -or $report.TickFrequency -ne [Diagnostics.Stopwatch]::Frequency -or
        $report.Recovered -ne $Recover -or
        $null -ne $report.RecoveryFailure -or $null -ne $report.RecoveryAccountingFailure -or
        $null -ne $report.RecoveryMembersFailure -or !$report.JobEmptyTick) {
        throw 'relay-writer:retirement'
    }
    if ($Recover) {
        if ($null -eq $report.Failure -or $report.Failure.Message -cne 'prestart-deployment-job:job-deadline' -or
            !$report.RecoveryStartTick -or !$report.TerminationAcceptedTick -or !$report.ActiveAtRecovery -or
            !$report.MemberPidsAtRecovery -or $report.MemberPidsAtRecovery.Length -gt 8) {
            throw 'relay-writer:recovery'
        }
    } elseif ($null -ne $report.Failure -or $null -ne $report.RecoveryStartTick -or
              $null -ne $report.TerminationAcceptedTick -or $null -ne $report.MemberPidsAtRecovery) {
        throw 'relay-writer:unexpected-recovery'
    }
    # Fixed little-endian fields followed by at most eight original member IDs.
    $wire.Write([int]$report.Pid)
    $wire.Write([int]$report.ExitCode)
    $wire.Write([int]$report.TotalProcesses)
    $wire.Write([long]$report.JobEmptyTick)
    $wire.Write([long]$report.RecoveryStartTick)
    $wire.Write([long]$report.TerminationAcceptedTick)
    $wire.Write([int]$report.ActiveAtRecovery)
    [int]$count = if ($Recover) { $report.MemberPidsAtRecovery.Length } else { 0 }
    $wire.Write($count)
    foreach ($member in $report.MemberPidsAtRecovery) { $wire.Write([int]$member) }
    $wire.Flush()
}

# All byte transfers are fixed and private. No read or wait renews the
# observer's deadline. The independent job remains live while this side waits.
function Get-WriterWait {
    [long]$left = 23000 - $observation.ElapsedMilliseconds
    if ($left -le 0) { throw 'relay-writer:observer-deadline' }
    return [int]$left
}

function Read-WriterBytes([IO.Stream]$Stream, [int]$Count) {
    if ($Count -lt 1 -or $Count -gt 44) { throw 'relay-writer:extent' }
    [byte[]]$bytes = [byte[]]::new($Count)
    [int]$offset = 0
    while ($offset -lt $Count) {
        $read = $Stream.ReadAsync($bytes, $offset, ($Count - $offset))
        if (!$read.Wait((Get-WriterWait)) -or $read.Result -eq 0) { throw 'relay-writer:missing-bytes' }
        $offset += $read.Result
    }
    return ,$bytes
}

function Open-WriterProcess([IO.Stream]$Stream) {
    [byte[]]$identity = Read-WriterBytes $Stream 12
    $held = [Diagnostics.Process]::GetProcessById([BitConverter]::ToInt32($identity, 0))
    try {
        $null = $held.Handle
        if ($held.HasExited -or $held.StartTime.ToFileTimeUtc() -ne [BitConverter]::ToInt64($identity, 4) -or
            $held.ProcessName -ine 'powershell') { throw 'relay-writer:identity' }
        return $held
    } catch {
        $held.Dispose()
        throw
    }
}

if ($Case -in @('writer-release', 'writer-recover', 'writer-owner-incomplete')) {
    [bool]$recover = $Case -eq 'writer-recover'
    $directory = Join-Path $PSScriptRoot $Case
    if (Test-Path -LiteralPath $directory) { throw 'relay-writer:occupied' }
    if ($WriterOwner) {
        if ($Case -eq 'writer-owner-incomplete') {
            # The observer must refuse this incomplete record and retain the original owner exit.
            [IO.Stream]$partial = [Console]::OpenStandardOutput()
            $partial.WriteByte(0)
            $partial.Flush()
            exit 23
        }
        Invoke-WriterOwner $directory $recover
        exit 0
    }
    $info = [Diagnostics.ProcessStartInfo]::new()
    $info.FileName = Join-Path $PSHOME 'powershell.exe'
    $info.Arguments = '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' + $PSCommandPath +
        '" -WriterOwner -Case ' + $Case
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $relay = $null
    $writer = $null
    $primary = $null
    $cleanup = [Collections.Generic.List[string]]::new()
    [bool]$ownerExitKnown = $false
    [int]$ownerExit = 0
    [string]$ownerExitStage = 'unconfirmed'
    [bool]$ownerStopAttempted = $false
    $observation = [Diagnostics.Stopwatch]::StartNew()
    [Diagnostics.Process]$owner = [Diagnostics.Process]::Start($info)
    try {
        $source = $owner.StandardOutput.BaseStream
        $sink = $owner.StandardInput.BaseStream
        [byte[]]$initial = Read-WriterBytes $source 16
        [long]$first = [BitConverter]::ToInt64($initial, 0)
        [long]$last = [BitConverter]::ToInt64($initial, 8)
        [long]$frequency = [Diagnostics.Stopwatch]::Frequency
        $relay = Open-WriterProcess $source
        $sink.WriteByte(82)
        $sink.Flush()
        $writer = Open-WriterProcess $source
        [int]$relayId = $relay.Id
        [int]$writerId = $writer.Id
        if ($relayId -eq $writerId -or !$relay.WaitForExit((Get-WriterWait))) {
            throw 'relay-writer:original'
        }
        [int]$relayCode = $relay.ExitCode
        if ($relayCode -ne 0) { throw 'relay-writer:original' }
        [long]$originalExit = [Diagnostics.Stopwatch]::GetTimestamp()
        # The job can keep counting an exited process while our handle is open.
        try { $relay.Dispose() } finally { $relay = $null }
        $sink.WriteByte(87)
        $sink.Flush()
        [byte[]]$answer = Read-WriterBytes $source 1
        if ($answer[0] -ne 75 -or $writer.HasExited -or $owner.HasExited) { throw 'relay-writer:challenge' }
        [long]$witness = [Diagnostics.Stopwatch]::GetTimestamp()
        if ($first -gt $last -or $last -gt $originalExit -or $originalExit -gt $witness -or
            $witness -ge $first + 8 * $frequency) { throw 'relay-writer:late-challenge' }
        if (!$recover) {
            $sink.WriteByte(76)
            $sink.Flush()
        }
        [int]$expected = if ($recover) { 1223 } else { 0 }
        if (!$writer.WaitForExit((Get-WriterWait))) { throw 'relay-writer:descendant' }
        [int]$writerCode = $writer.ExitCode
        if ($writerCode -ne $expected) { throw 'relay-writer:descendant' }
        # Reading the report depends on the owner observing zero active processes.
        try { $writer.Dispose() } finally { $writer = $null }
        [byte[]]$result = Read-WriterBytes $source 44
        [int]$total = [BitConverter]::ToInt32($result, 8)
        [long]$empty = [BitConverter]::ToInt64($result, 12)
        [long]$began = [BitConverter]::ToInt64($result, 20)
        [long]$terminated = [BitConverter]::ToInt64($result, 28)
        [int]$active = [BitConverter]::ToInt32($result, 36)
        [int]$count = [BitConverter]::ToInt32($result, 40)
        if ([BitConverter]::ToInt32($result, 0) -ne $relayId -or [BitConverter]::ToInt32($result, 4) -ne $relayCode -or
            $total -lt 2 -or $first + $empty -lt $witness -or $empty -ge 12 * $frequency) {
            throw 'relay-writer:job'
        }
        [int[]]$members = @()
        if ($recover) {
            if ($count -lt 1 -or $count -gt 8 -or $active -lt 1 -or $active -gt 8 -or
                $began -lt 8 * $frequency -or $terminated -lt $began -or $empty -lt $terminated) {
                throw 'relay-writer:accounting'
            }
            for ([int]$i = 0; $i -lt $count; $i++) {
                $members += [BitConverter]::ToInt32((Read-WriterBytes $source 4), 0)
            }
            if ($writerId -notin $members) { throw 'relay-writer:membership' }
        } elseif ($count -ne 0 -or $active -ne 0 -or $began -ne 0 -or $terminated -ne 0 -or
                  $empty -ge 8 * $frequency) { throw 'relay-writer:healthy' }
        if (!$owner.WaitForExit((Get-WriterWait))) { throw 'relay-writer:owner' }
        $ownerExit = $owner.ExitCode
        $ownerExitKnown = $true
        $ownerExitStage = 'before-stop'
        if ($ownerExit -ne 0) { throw 'relay-writer:owner' }
        foreach ($stream in @($source, $owner.StandardError.BaseStream)) {
            $end = $stream.ReadAsync([byte[]]::new(1), 0, 1)
            if (!$end.Wait((Get-WriterWait)) -or $end.Result -ne 0) { throw 'relay-writer:eof' }
        }
        $null = Get-WriterWait
        $receipt = [ordered]@{
            case = $Case; owner = $owner.Id; relay = $relayId; writer = $writerId
            originalExit = $relayCode; writerExit = $writerCode; ownerExit = $ownerExit
            frequency = $frequency; first = $first; last = $last; observed = $originalExit
            challenge = $answer[0]; witness = $witness; total = $total; active = $active
            members = $members; recovery = $began; terminated = $terminated; empty = $empty
            stdoutEof = $true; stderrEof = $true
        }
    } catch {
        $primary = $_
    } finally {
        try {
            if (!$ownerExitKnown) {
                [int]$naturalWait = 0
                if ($null -ne $primary -and $primary.Exception.Message -ceq 'relay-writer:missing-bytes') {
                    # EOF may precede the original process signal. Use only remaining observer time.
                    try { $naturalWait = [Math]::Min(250, (Get-WriterWait)) }
                    catch {
                        if ($_.Exception.Message -cne 'relay-writer:observer-deadline') { throw }
                    }
                }
                if ($owner.HasExited -or ($naturalWait -gt 0 -and $owner.WaitForExit($naturalWait))) {
                    $ownerExit = $owner.ExitCode
                    $ownerExitKnown = $true
                    $ownerExitStage = 'before-stop'
                } else {
                    $ownerStopAttempted = $true
                    $owner.Kill()
                    if (!$owner.WaitForExit(2000)) { $cleanup.Add('owner-wait') }
                }
            }
        } catch { $cleanup.Add('owner-stop') }
        try {
            if (!$ownerExitKnown -and $owner.HasExited) {
                $ownerExit = $owner.ExitCode
                $ownerExitKnown = $true
                $ownerExitStage = if ($ownerStopAttempted) { 'after-stop-attempt' } else { 'before-stop' }
            }
        } catch { $cleanup.Add('owner-exit') }
        foreach ($name in @('StandardInput', 'StandardOutput', 'StandardError')) {
            try { $owner.$name.Dispose() } catch { $cleanup.Add($name) }
        }
        foreach ($held in @($writer, $relay, $owner)) {
            if ($null -ne $held) {
                try { $held.Dispose() } catch { $cleanup.Add('handle') }
            }
        }
    }
    if ($null -ne $primary -or $cleanup.Count) {
        try {
            if ($cleanup.Count) { [Console]::Error.WriteLine('relay-writer:cleanup ' + ($cleanup -join ',')) }
            if ($ownerExitKnown) {
                [Console]::Error.WriteLine('relay-writer:owner-result ' + $ownerExitStage + ' ' +
                    $ownerExit.ToString([Globalization.CultureInfo]::InvariantCulture))
            } else {
                [Console]::Error.WriteLine('relay-writer:owner-result unconfirmed')
            }
        } catch {
            # Failure delivering diagnostics must preserve the original failure or cleanup exit.
        }
    }
    if ($null -ne $primary) { throw $primary }
    if ($cleanup.Count) { exit 25 }
    [IO.File]::Delete((Join-Path $directory 'prestart_deployment_relay.ps1'))
    [IO.Directory]::Delete((Join-Path $directory 'prestart-temp'))
    [IO.Directory]::Delete($directory)
    [Console]::WriteLine(($receipt | ConvertTo-Json -Compress -Depth 3))
    exit 0
}
if ($WriterOwner) { throw 'relay-writer:case' }

$null = [Reflection.Assembly]::LoadFrom((Join-Path $PSScriptRoot 'relay-test.dll'))
$root = Join-Path $PSScriptRoot ('relay job ' + $Case)
$null = [IO.Directory]::CreateDirectory((Join-Path $root 'prestart-temp'))
$entry = Join-Path $root 'prestart_deployment_relay.ps1'
$interpreter = Join-Path $PSHOME 'powershell.exe'
$run = [guid]'3201d337-8836-4bf1-af6d-4a198ef5e44b'
$worker = @'
param([guid]$RunId, [long]$WorkDeadlineTick, [long]$RetirementDeadlineTick)
$ErrorActionPreference = 'Stop'
$now = [Diagnostics.Stopwatch]::GetTimestamp()
if ($now -ge $WorkDeadlineTick -or $RetirementDeadlineTick -le $WorkDeadlineTick) { exit 11 }
[Console]::Out.WriteLine('relay ' + $RunId.ToString('D') + ' ' + $WorkDeadlineTick + ' ' + $RetirementDeadlineTick)
if ([Console]::In.Read() -ne 82 -or [Console]::In.Read() -ne -1) { exit 12 }
exit 0
'@
[IO.File]::WriteAllText($entry, $worker, [Text.Encoding]::ASCII)
$clock = [Diagnostics.Stopwatch]::StartNew()
$latestStart = [Diagnostics.Stopwatch]::GetTimestamp()
if ($Case -ceq 'expired') { [Threading.Thread]::Sleep(80) }
if ($Case -ceq 'healthy') { [Threading.Thread]::Sleep(200) }
$work = if ($Case -ceq 'expired') { 40 } elseif ($Case -ceq 'recover') { 3000 } else { 8000 }
$retirement = $work + 4000
$report = [NevroTick.PrestartObserverChild]::RunDeploymentRelayJob(
    $entry, (Get-Item -LiteralPath $entry).Length, (Get-FileHash -LiteralPath $entry).Hash.ToLowerInvariant(),
    (Get-Item -LiteralPath $interpreter).Length, (Get-FileHash -LiteralPath $interpreter).Hash.ToLowerInvariant(),
    $run, $clock, $work, $retirement)
if ($Case -ceq 'healthy') {
    if (!$report.Pid -or $report.ExitCode -ne 0 -or !$report.JobEmpty -or $report.Recovered -or
        $report.VerifiedProcessLimit -ne 8 -or $null -ne $report.Failure -or $null -ne $report.RecoveryFailure) {
        throw ('healthy relay refused: ' + $report.Failure + ' ' + $report.RecoveryFailure)
    }
} elseif ($Case -ceq 'expired') {
    if ($report.Pid -or $report.JobEmpty -or $report.Recovered -or
        $report.Failure.Message -cne 'prestart-deployment-job:work-deadline' -or $null -ne $report.RecoveryFailure) {
        throw 'expired relay created or failed at the wrong boundary'
    }
} elseif (!$report.Pid -or !$report.JobEmpty -or !$report.Recovered -or $report.ExitCode -ne 1223 -or
    $report.VerifiedProcessLimit -ne 8 -or !$report.RecoveryStartTick -or !$report.JobEmptyTick -or
    $report.TerminationAcceptedTick -lt $report.RecoveryStartTick -or
    $report.JobEmptyTick -lt $report.TerminationAcceptedTick -or
    $report.JobEmptyTick -ge [Diagnostics.Stopwatch]::Frequency * 7 -or
    $report.Failure.Message -cne 'prestart-deployment-job:exit-deadline' -or
    $null -ne $report.RecoveryFailure) {
    throw ('blocked relay did not retire: ' + $report.Failure + ' ' + $report.RecoveryFailure)
}
[IO.Directory]::Delete($root, $true)
if ($Case -ceq 'healthy') {
    [Console]::Error.WriteLine('relay-control healthy ' + ($latestStart + [Diagnostics.Stopwatch]::Frequency * 8))
} else {
    [Console]::Error.WriteLine('relay-control ' + $Case)
}
