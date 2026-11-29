# GUEST ONLY: one prepared Windows Sandbox, fixed guest profile, one fresh child.
# B1/CHECK-20/26 source recipe; no product, provider or native qualification.
# The selected Cargo target/features identify a prior build. This launcher
# consumes separately pinned PE bytes and cannot qualify their build provenance.
param(
    [Parameter(Mandatory = $true)][string]$RunId,
    [Parameter(Mandatory = $true)][string]$Role,
    [Parameter(Mandatory = $true)][string]$Case,
    [Parameter(Mandatory = $true)][string]$ImageSha256,
    [Parameter(Mandatory = $true)][string]$ControllerSha256
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
[Diagnostics.Stopwatch]$clock = [Diagnostics.Stopwatch]::StartNew()
[Diagnostics.Process]$process = $null
[IO.FileStream]$heldImage = $null
[IO.FileStream]$heldController = $null
[Collections.Generic.List[object]]$captures = [Collections.Generic.List[object]]::new()
[bool]$started = $false
[bool]$cacheCase = $false
[bool]$reaped = $false
[bool]$killed = $false
[string]$failure = 'none'
[Nullable[int]]$exitCode = $null
[string]$recordRole = 'invalid'
[string]$recordCase = 'invalid'
[string]$recordTarget = 'none'
[string]$recordFeatures = 'none'
[hashtable]$selection = @{
    'cng-public-api' = @{ Image = 'nevrotick-crypto-cng-lifecycle.exe';
        CargoTarget = 'nevrotick-crypto-cng-lifecycle'; Features = @();
        Cases = @('healthy', 'peer-short', 'peer-long') }
    'cng-init-probe' = @{ Image = 'nevrotick-cng-init-probe.exe';
        CargoTarget = 'nevrotick-cng-init-probe'; Features = @('init-probe');
        Cases = @('healthy-load', 'open-invalid-once', 'property-invalid-once',
            'cached-property-failure', 'unused-shutdown', 'cached-healthy') }
}

function Check-Deadline {
    if ($clock.ElapsedMilliseconds -ge 20000) { throw 'cng-launch:deadline' }
}

function New-Capture([IO.Stream]$Stream, [string]$Path) {
    [IO.FileStream]$writer = [IO.FileStream]::new($Path, [IO.FileMode]::CreateNew,
        [IO.FileAccess]::Write, [IO.FileShare]::None)
    try {
        [byte[]]$buffer = New-Object byte[] 256
        [IAsyncResult]$pending = $Stream.BeginRead($buffer, 0, $buffer.Length, $null, $null)
        return [pscustomobject]@{ Stream = $Stream; Writer = $writer;
            Buffer = $buffer; Pending = $pending; Bytes = 0; Eof = $false }
    } catch { $writer.Dispose(); throw }
}

function Pump-Capture([psobject]$Capture) {
    for ($attempt = 0; $attempt -lt 8 -and -not $Capture.Eof; $attempt++) {
        if (-not $Capture.Pending.IsCompleted) { return }
        [int]$count = $Capture.Stream.EndRead($Capture.Pending)
        $Capture.Pending = $null
        if ($count -eq 0) { $Capture.Eof = $true; return }
        if ($Capture.Bytes + $count -gt 4096) { throw 'cng-launch:output-limit' }
        $Capture.Writer.Write($Capture.Buffer, 0, $count)
        $Capture.Bytes += $count
        $Capture.Pending = $Capture.Stream.BeginRead(
            $Capture.Buffer, 0, $Capture.Buffer.Length, $null, $null)
    }
}

function File-Digest([IO.Stream]$Stream) {
    [Security.Cryptography.SHA256]$sha = [Security.Cryptography.SHA256]::Create()
    try {
        $Stream.Position = 0
        return ([BitConverter]::ToString($sha.ComputeHash($Stream))).Replace('-', '').ToLowerInvariant()
    } finally { $sha.Dispose(); $Stream.Position = 0 }
}

function Require-Plain([string]$Path, [bool]$Directory) {
    [IO.FileAttributes]$attributes = [IO.File]::GetAttributes($Path)
    if (($attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or
        ([bool](($attributes -band [IO.FileAttributes]::Directory) -ne 0)) -ne $Directory) {
        throw 'cng-launch:path-kind'
    }
}

try {
    if ($RunId -cnotmatch '\A[a-z0-9]{8,32}\z' -or
        $ImageSha256 -cnotmatch '\A[0-9a-f]{64}\z' -or
        $ControllerSha256 -cnotmatch '\A[0-9a-f]{64}\z' -or
        $Role -cnotin @('cng-public-api', 'cng-init-probe') -or
        $Case -cnotin $selection[$Role].Cases) { throw 'cng-launch:arguments' }
    $recordRole = $Role
    $recordCase = $Case
    $cacheCase = $Role -ceq 'cng-init-probe' -and
        $Case -cin @('cached-property-failure', 'unused-shutdown', 'cached-healthy')
    $recordTarget = $selection[$Role].CargoTarget
    $recordFeatures = if ($selection[$Role].Features.Count -eq 0) { 'none' } else { 'init-probe' }
    if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or
        [Environment]::UserName -cne 'WDAGUtilityAccount' -or
        [Environment]::OSVersion.Version.Build -ne 26100 -or
        -not [Environment]::Is64BitProcess) { throw 'cng-launch:guest-profile' }
    [string]$inputRoot = 'C:\NevroTickCngInput_' + $RunId
    [string]$outputRoot = 'C:\NevroTickCngOutput_' + $RunId
    Require-Plain 'C:\' $true
    Require-Plain $inputRoot $true
    Require-Plain $outputRoot $true
    if ($PSCommandPath -cne ($inputRoot + '\cng-lab-launch.ps1')) {
        throw 'cng-launch:controller-path'
    }
    Require-Plain $PSCommandPath $false
    $heldController = [IO.FileStream]::new($PSCommandPath, [IO.FileMode]::Open,
        [IO.FileAccess]::Read, [IO.FileShare]::Read)
    if ($heldController.Length -lt 1 -or $heldController.Length -gt 65536 -or
        (File-Digest $heldController) -cne $ControllerSha256) {
        throw 'cng-launch:controller-identity'
    }
    [hashtable]$recipe = $selection[$Role]
    [string]$imagePath = $inputRoot + '\' + $recipe.Image
    Require-Plain $imagePath $false
    Check-Deadline
    $heldImage = [IO.FileStream]::new($imagePath, [IO.FileMode]::Open,
        [IO.FileAccess]::Read, [IO.FileShare]::Read)
    if ($heldImage.Length -lt 1 -or $heldImage.Length -gt 16777216 -or
        (File-Digest $heldImage) -cne $ImageSha256) { throw 'cng-launch:image-identity' }
    Check-Deadline

    [Diagnostics.ProcessStartInfo]$info = [Diagnostics.ProcessStartInfo]::new()
    $info.FileName = $imagePath
    $info.WorkingDirectory = $inputRoot
    $info.Arguments = '--case ' + $Case
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.RedirectStandardInput = $cacheCase
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $info
    [Text.Encoding]$originalInputEncoding = $null
    if ($cacheCase) { $originalInputEncoding = [Console]::InputEncoding }
    try {
        # Framework creates the stdin writer during Start using this encoding.
        # Its AutoFlush can emit a preamble before the later raw arm write.
        if ($cacheCase) { [Console]::InputEncoding = [Text.UTF8Encoding]::new($false) }
        # A throwing Start may have launched the child. Preserve that uncertainty.
        if (-not $process.Start()) { throw 'cng-launch:start-refused' }
        $started = $true
    } finally {
        if ($cacheCase) { [Console]::InputEncoding = $originalInputEncoding }
    }
    [string]$stdoutPath = $outputRoot + '\' + $Role + '-' + $Case + '.stdout.raw'
    [string]$stderrPath = $outputRoot + '\' + $Role + '-' + $Case + '.stderr.raw'
    $captures.Add((New-Capture $process.StandardOutput.BaseStream $stdoutPath))
    $captures.Add((New-Capture $process.StandardError.BaseStream $stderrPath))
    if ($cacheCase) {
        # The child refuses before provider work unless it receives these exact
        # bytes followed by EOF. Write bytes directly to avoid a BOM or CRLF.
        [byte[]]$arm = [Text.Encoding]::ASCII.GetBytes("NEVROTICK-CACHE-ARM-V1`n")
        try {
            Check-Deadline
            $process.StandardInput.BaseStream.Write($arm, 0, $arm.Length)
        } finally {
            $process.StandardInput.Close()
        }
        Check-Deadline
    }
    while ($true) {
        Check-Deadline
        foreach ($capture in $captures) { Pump-Capture $capture }
        if ($process.WaitForExit(0) -and
            @($captures | Where-Object { -not $_.Eof }).Count -eq 0) {
            $reaped = $true
            $exitCode = $process.ExitCode
            break
        }
        [Threading.Thread]::Sleep(10)
    }
    Require-Plain $imagePath $false
    if ((File-Digest $heldImage) -cne $ImageSha256) { throw 'cng-launch:image-drift' }
    if ((File-Digest $heldController) -cne $ControllerSha256) {
        throw 'cng-launch:controller-drift'
    }
    if ($exitCode -ne 0) { throw 'cng-launch:child-refused' }
    Check-Deadline
} catch {
    $failure = 'incomplete'
} finally {
    if ($null -ne $process) {
        if ($cacheCase -and $started) {
            try { $process.StandardInput.Dispose() } catch { $failure = 'incomplete' }
        }
        if (-not $reaped) {
            try {
                if (-not $process.HasExited) { $process.Kill(); $killed = $true }
            } catch { $failure = 'incomplete' }
            # A child can exit after HasExited and before Kill. A failed Kill
            # must not skip the independent bounded exit/reap observation.
            try {
                $reaped = $process.WaitForExit(2000)
                if ($reaped) { $exitCode = $process.ExitCode }
            } catch { $failure = 'incomplete' }
        }
        foreach ($capture in $captures) {
            try { $capture.Stream.Dispose() } catch { $failure = 'incomplete' }
            try { $capture.Writer.Dispose() } catch { $failure = 'incomplete' }
        }
        $process.Dispose()
    }
    if ($null -ne $heldImage) { $heldImage.Dispose() }
    if ($null -ne $heldController) { $heldController.Dispose() }
}

# An exit-zero observation proves neither build provenance nor native cleanup.
[string]$status = if ($failure -ceq 'none' -and $started -and $reaped -and
    -not $killed -and $exitCode -eq 0) { 'child-exited-zero' } else { 'incomplete' }
Write-Output ('scope=cng-laboratory role=' + $recordRole + ' case=' + $recordCase +
    ' target=' + $recordTarget + ' features=' + $recordFeatures +
    ' status=' + $status + ' started=' + [int]$started + ' reaped=' + [int]$reaped +
    ' killed=' + [int]$killed + ' exit=' + $exitCode)
if ($status -cne 'child-exited-zero') { exit 1 }
