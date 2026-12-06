Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$privateDir = 'C:\NevroTickVCSetup'
$statusDir = 'C:\NevroTickVCStatus'
$source = 'C:\NevroTickSetupInput\vcredist_v14.x64.exe'
$installer = Join-Path $privateDir 'vcredist_v14.x64.exe'
$expectedHash = '843068991DAAA1F73AD9F6239BCE4D0F6A07A51F18C37EA2A867E9BECA71295C'
$minimumVersion = [version]'14.51.36247.0'
New-Item -ItemType Directory -Path $privateDir, $statusDir -Force | Out-Null
$status = [ordered]@{
    schema = 1
    runId = [guid]::NewGuid().ToString()
    startedUtc = [DateTime]::UtcNow.ToString('o')
    state = 'started'
    cleanMachine = $false
    profile = 'requested-offline-vcredist-v14-provisioned-lab'
    expectedInstallerSha256 = $expectedHash
    installerExecuted = $false
    installerExitCode = $null
    registryVersion = $null
    vcruntimeVersion = $null
    msvcpVersion = $null
    reason = $null
}
function Write-Status {
    $status['updatedUtc'] = [DateTime]::UtcNow.ToString('o')
    $tmp = Join-Path $statusDir 'status.tmp'
    $target = Join-Path $statusDir 'status.json'
    $status | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $tmp -Encoding UTF8
    Move-Item -LiteralPath $tmp -Destination $target -Force
}
function Read-Runtime {
    $reg = Get-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64' -ErrorAction SilentlyContinue
    $registryVersion = $null
    if ($reg -and $reg.Version) {
        try { $registryVersion = [version]([string]$reg.Version).TrimStart('v') } catch { }
    }
    $vcVersion = $null
    $msvcpVersion = $null
    $vc = Get-Item -LiteralPath 'C:\Windows\System32\vcruntime140.dll' -ErrorAction SilentlyContinue
    $msvcp = Get-Item -LiteralPath 'C:\Windows\System32\msvcp140.dll' -ErrorAction SilentlyContinue
    if ($vc) { try { $vcVersion = [version]$vc.VersionInfo.FileVersion } catch { } }
    if ($msvcp) { try { $msvcpVersion = [version]$msvcp.VersionInfo.FileVersion } catch { } }
    [pscustomobject]@{
        ready = [bool]($reg -and $reg.Installed -eq 1 -and $registryVersion -and $registryVersion -ge $minimumVersion -and $vcVersion -and $vcVersion -ge $minimumVersion -and $msvcpVersion -and $msvcpVersion -ge $minimumVersion)
        registryVersion = $registryVersion
        vcVersion = $vcVersion
        msvcpVersion = $msvcpVersion
    }
}
function Copy-RuntimeFacts($facts) {
    $status['registryVersion'] = $(if ($facts.registryVersion) { [string]$facts.registryVersion } else { $null })
    $status['vcruntimeVersion'] = $(if ($facts.vcVersion) { [string]$facts.vcVersion } else { $null })
    $status['msvcpVersion'] = $(if ($facts.msvcpVersion) { [string]$facts.msvcpVersion } else { $null })
}
Write-Status
try {
    $principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'guest-admin-token-unavailable' }
    $before = Read-Runtime
    Copy-RuntimeFacts $before
    if ($before.ready) {
        $status['state'] = 'preexisting-sampled'
        $status['reason'] = 'registry-and-two-dll-sentinel; no-installer-run'
        Write-Status
        exit 3
    }
    if ($before.registryVersion -and $before.registryVersion -gt $minimumVersion) { throw 'newer-runtime-incomplete-refuse-older-installer' }
    $status['state'] = 'checking-installer'
    Write-Status
    Copy-Item -LiteralPath $source -Destination $installer -ErrorAction Stop
    $actualHash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash
    if ($actualHash -ne $expectedHash) { throw 'installer-sha256-mismatch' }
    $signature = Get-AuthenticodeSignature -LiteralPath $installer
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch '(^|,\s*)O=Microsoft Corporation(,|$)') {
        throw 'installer-microsoft-signature-invalid'
    }
    $version = [version]([Diagnostics.FileVersionInfo]::GetVersionInfo($installer).FileVersion)
    if ($version -ne $minimumVersion) { throw 'installer-file-version-mismatch' }
    $status['state'] = 'installing'
    Write-Status
    $log = Join-Path $privateDir 'vcredist-install.log'
    $arguments = '/install /quiet /norestart /log "' + $log + '"'
    $process = Start-Process -FilePath $installer -ArgumentList $arguments -PassThru
    $status['installerExecuted'] = $true
    Write-Status
    if (-not $process.WaitForExit(600000)) {
        try { Stop-Process -Id $process.Id -Force -ErrorAction Stop } catch { }
        $status['state'] = 'incomplete-timeout'
        $status['reason'] = 'installer-bootstrapper-exceeded-600-seconds; MSI-service-state-needs-inspection'
        Write-Status
        exit 124
    }
    $status['installerExitCode'] = [int]$process.ExitCode
    if ($process.ExitCode -eq 3010) {
        $status['state'] = 'reboot-required'
        Write-Status
        exit 3010
    }
    if ($process.ExitCode -ne 0) { throw ('installer-exit-' + $process.ExitCode) }
    $after = Read-Runtime
    Copy-RuntimeFacts $after
    if (-not $after.ready) { throw 'runtime-state-incomplete-after-installer-exit-zero' }
    $status['state'] = 'ready'
    Write-Status
    exit 0
} catch {
    $status['state'] = 'incomplete-error'
    $status['reason'] = [string]$_.Exception.Message
    if ($status['reason'].Length -gt 240) { $status['reason'] = $status['reason'].Substring(0,240) }
    Write-Status
    exit 1
}
