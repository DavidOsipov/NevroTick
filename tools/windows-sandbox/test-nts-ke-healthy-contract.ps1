# Inert PEER-01 controls. Evaluate only the named functions from the reviewed
# controller bytes. No controller preamble, guest role, file write or OS query.
param(
    [Parameter(Mandatory = $true)][string]$ControllerPath,
    [Parameter(Mandatory = $true)][string]$ControllerSha256
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($ControllerSha256 -cnotmatch '\A[0-9a-f]{64}\z' -or
    [IO.Path]::GetFileName($ControllerPath) -cne 'nts-ke-healthy-peer.ps1' -or
    ([IO.File]::GetAttributes($ControllerPath) -band
        ([IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint)) -ne 0) {
    throw 'control:source'
}
$reader = [IO.FileStream]::new($ControllerPath, [IO.FileMode]::Open,
    [IO.FileAccess]::Read, [IO.FileShare]::Read)
try {
    [long]$length = $reader.Length
    if ($length -lt 1 -or $length -gt 65536) { throw 'control:source-bound' }
    [byte[]]$bytes = New-Object byte[] ([int]$length)
    [int]$offset = 0
    while ($offset -lt $bytes.Length) {
        [int]$count = $reader.Read($bytes, $offset, $bytes.Length - $offset)
        if ($count -eq 0) { throw 'control:source-short' }
        $offset += $count
    }
    if ($reader.ReadByte() -ne -1) { throw 'control:source-growth' }
} finally { $reader.Dispose() }
$sha = [Security.Cryptography.SHA256]::Create()
try { $actual = ([BitConverter]::ToString($sha.ComputeHash($bytes))).Replace('-', '').ToLowerInvariant() }
finally { $sha.Dispose() }
if ($actual -cne $ControllerSha256) { throw 'control:identity' }
$tokens = $null
$errors = $null
$text = [Text.UTF8Encoding]::new($false, $true).GetString($bytes)
$ast = [Management.Automation.Language.Parser]::ParseInput($text, [ref]$tokens, [ref]$errors)
if ($errors.Count -ne 0) { throw 'control:parse' }
foreach ($name in @('Assert-TrialProfile', 'Read-EndpointPorts', 'Get-ProtectedEndpoints',
    'Assert-LivePeer', 'Assert-EndpointOwner', 'Get-ClientExitMarker', 'Read-ProtectedWitness')) {
    $definitions = @($ast.EndBlock.Statements | Where-Object {
        $_ -is [Management.Automation.Language.FunctionDefinitionAst] -and $_.Name -ceq $name })
    if ($definitions.Count -ne 1) { throw 'control:definition' }
    . ([scriptblock]::Create($definitions[0].Extent.Text))
}

# Count only refusals at the named guard. A setup or unrelated error must fail.
$refusals = [Collections.Generic.List[string]]::new()
function Expect-Refusal([string]$Reason, [scriptblock]$Action) {
    try { $null = & $Action } catch {
        if ($_.Exception.Message -cne ('ke-controller:' + $Reason)) { throw }
        $refusals.Add($Reason)
        return
    }
    throw ('control:missed-' + $Reason)
}
function Read-Ports([string]$Record, [bool]$Dual) {
    $stream = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes($Record))
    try { return Read-EndpointPorts $stream $Dual } finally { $stream.Dispose() }
}

# The opt-in must select the three exact C582 files and the facade certificate name.
$identity = 'ke-a7e40ec4eade477dbaba6ca9e9f975a4.invalid'
$probe = 'dd0f51378960a0cc2ca496b84e4ea913c1297f294e2bfc3282bf0ce1cab83b2f'
$peerPin = 'cf7d05873400b44edc87606bc3b9a68f89cf4551575c6f836760b1b111219b76'
$facade = 'faa97832908da420e6eafee8b995f487a3b657eb8ff3a877bea48e2a74af5a4e'
$oldProbe = '1baea41f1d979bb5cf44dd3e3906d8cbd22b9745d3fed1d6af46bb5e9d44db47'
$oldPeer = '28c1597133beeb1c7ce9d66e3189d0b2346d1d0ec467b296a8a2a9b12a22c35e'
Assert-TrialProfile $false $identity $oldProbe $oldPeer ''
Assert-TrialProfile $true $identity $probe $peerPin $facade
Expect-Refusal 'guest-profile' { Assert-TrialProfile $false $identity $probe $peerPin '' }
Expect-Refusal 'guest-profile' { Assert-TrialProfile $false $identity $oldProbe $oldPeer $facade }
Expect-Refusal 'protected-profile' { Assert-TrialProfile $true $identity $oldProbe $peerPin $facade }
Expect-Refusal 'protected-profile' { Assert-TrialProfile $true $identity $probe $oldPeer $facade }
Expect-Refusal 'protected-profile' { Assert-TrialProfile $true $identity $probe $peerPin '' }
Expect-Refusal 'protected-profile' { Assert-TrialProfile $true $identity $probe $peerPin $probe }
Expect-Refusal 'protected-profile' { Assert-TrialProfile $true ($identity.Replace('a7e4','a7e5')) $probe $peerPin $facade }

# Exercise both grammars and unequal endpoints at the actual environment projection.
$legacy = Read-Ports "port=1`n" $false
if ($legacy.Tcp -ne 1 -or $null -ne $legacy.Udp) { throw 'control:legacy' }
$minimum = Read-Ports "port=1 udp_port=2`n" $true
if ($minimum.Tcp -ne 1 -or $minimum.Udp -ne 2) { throw 'control:minimum' }
$ports = Read-Ports "port=65535 udp_port=65534`n" $true
$fields = Get-ProtectedEndpoints $ports
if ($fields.Count -ne 2 -or $fields.NV_NTS_SUCCESSOR_KE_PEER -cne '127.0.0.1:65535' -or
    $fields.NV_NTS_SUCCESSOR_UDP_PEER -cne '127.0.0.1:65534') { throw 'control:endpoints' }
Expect-Refusal 'ready-port' { Get-ProtectedEndpoints $legacy }
Expect-Refusal 'ready-bound' { Read-Ports "port=12345`n" $true }
Expect-Refusal 'ready-bound' { Read-Ports "port=1 udp_port=2`n" $false }
Expect-Refusal 'ready-bound' { Read-Ports "port=12345 udp_port=12345`nX" $true }
Expect-Refusal 'ready-port' { Read-Ports "port=65536 udp_port=123`n" $true }
Expect-Refusal 'ready-port' { Read-Ports "port=123 udp_port=65536`n" $true }
Expect-Refusal 'ready-ascii' { Read-Ports ("port=1 udp_port=" + [char]233 + "`n") $true }
foreach ($invalid in @("port=0 udp_port=1`n", "port=1 udp_port=0`n", "port=01 udp_port=2`n",
    "port=1 udp_port=02`n", "port=1 udp_port=2`r`n", "port=1 udp_port=2`nX")) {
    Expect-Refusal 'ready-syntax' { Read-Ports $invalid $true }
}
$listener = @{ LocalAddress = '127.0.0.1'; LocalPort = 65534; OwningProcess = 17 }
Assert-EndpointOwner @($listener) $ports.Udp 17
Expect-Refusal 'listener-owner' { Assert-EndpointOwner @($listener) $ports.Udp 19 }
Expect-Refusal 'listener-owner' { Assert-EndpointOwner @($listener) $ports.Tcp 17 }
Expect-Refusal 'listener-owner' { Assert-EndpointOwner @($listener, $listener) $ports.Udp 17 }
Expect-Refusal 'listener-owner' { Assert-EndpointOwner @() $ports.Udp 17 }

# A signalled process alone does not mean Poll-Children has reaped it. The
# original handles, launch acknowledgement and live peer all remain necessary.
$start = [DateTime]::new(12345678, [DateTimeKind]::Utc)
$peer = @{ Role = 'peer'; Case = 'protected-single'; LaunchState = 'started'; Acknowledged = $true
    Reaped = $false; Killed = $false; PidValue = 17; StartTicks = $start.Ticks
    Process = @{ Id = 17; HasExited = $false; StartTime = $start } }
$client = @{ Role = 'client'; Case = 'protected-single'; LaunchState = 'started'; Acknowledged = $true
    Reaped = $false; Killed = $false; PidValue = 19; ExitCode = 0
    Process = @{ Id = 19; HasExited = $true; ExitCode = 0 } }
$children = @($peer, $client)
Expect-Refusal 'client-exit' { Get-ClientExitMarker $client $peer $false $children }
$client.Reaped = $true
$client.Acknowledged = $false
Expect-Refusal 'client-exit' { Get-ClientExitMarker $client $peer $false $children }
$client.Acknowledged = $true
$client.Process.ExitCode = 1
Expect-Refusal 'client-exit' { Get-ClientExitMarker $client $peer $false $children }
$client.Process.ExitCode = 0
$other = $client.Clone()
$other.Process = $client.Process.Clone()
Expect-Refusal 'client-exit-owner' { Get-ClientExitMarker $other $peer $false $children }
$peer.Process.HasExited = $true
Expect-Refusal 'ready-peer-state' { Get-ClientExitMarker $client $peer $false $children }
$peer.Process.HasExited = $false
$marker = Get-ClientExitMarker $client $peer $false $children
if ([BitConverter]::ToString($marker) -cne '63-6C-69-65-6E-74-2D-65-78-69-74-65-64-3D-31-0A') {
    throw 'control:marker-bytes'
}
Expect-Refusal 'client-exit' { Get-ClientExitMarker $client $peer $true $children }

# Verify whole records on their actual channels, preserving the unavailable case.
$peerLine = "scope=laboratory-ke-peer-protected-initial-ordinary-observe-exit completed=1 offer_bytes=16 response_bytes=38 exporters=2 peer_close=1 udp_received=1 udp_sent=1 client_exited=1 extra_udp_received=0`n"
$clientLine = "scope=managed-protected-single-native attempted_sends=1 fully_submitted_sends=1 original_native=complete measurement=mapping-unavailable history_rows=0 eligible=0 fresh_sync=0 observer_close_error=none`n"
$raw = @{ 'client-stdout' = @{ Text = '' }; 'client-stderr' = @{ Text = $clientLine }
    'peer-stdout' = @{ Text = $peerLine }; 'peer-stderr' = @{ Text = '' } }
if ((Read-ProtectedWitness $raw 0 0 $true) -cne 'complete') { throw 'control:complete' }
Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 0 0 $false }
Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 1 0 $true }
Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 0 1 $true }
Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 0 $null $true }
foreach ($bad in @($peerLine.Replace('extra_udp_received=0','extra_udp_received=1'),
    $peerLine.Replace('response_bytes=38','response_bytes=32'), $peerLine.Replace('client_exited=1','client_exited=0'),
    ($peerLine + "`n"), $peerLine.TrimEnd())) {
    $raw['peer-stdout'].Text = $bad
    Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 0 0 $true }
}
$raw['peer-stdout'].Text = $peerLine
foreach ($bad in @($clientLine.Replace('history_rows=0','history_rows=1'),
    $clientLine.Replace('fresh_sync=0','fresh_sync=1'), $clientLine.Replace('observer_close_error=none','observer_close_error=lost'),
    ($clientLine + [char]0), $clientLine.TrimEnd())) {
    $raw['client-stderr'].Text = $bad
    Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 0 0 $true }
}
$raw['client-stderr'].Text = $clientLine.Replace('original_native=complete','original_native=unavailable')
foreach ($key in @('client-stdout', 'peer-stderr')) {
    $raw[$key].Text = [string][char]0
    Expect-Refusal 'protected-output' { Read-ProtectedWitness $raw 0 0 $true }
    $raw[$key].Text = ''
}
if ((Read-ProtectedWitness $raw 0 0 $true) -cne 'unavailable') { throw 'control:unavailable' }
Write-Output ("controller_sha256=$actual inert_refusals=" + $refusals.Count + ' guest_runs=0')
