# Send one prompt line to a Codex developer pane through herdr.
# Procedure and reasons: docs\process\herdr.md.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File ops\dispatch.ps1 -Target dev-a -Line '[dev-a] T001 r1: ...' -ExpectSeq 31
#
# The script checks the pane first and refuses to send when anything is off, because the panes are
# shared with the owner. It never retries and never answers dialogs.
#
# Exit codes: 0 = delivered, 2 = refused before sending (nothing was typed), 3 = sent but delivery not confirmed.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

param(
    [Parameter(Mandatory = $true)][ValidateSet('dev-a', 'dev-b', 'dev-c', 'dev-d')][string]$Target,
    [Parameter(Mandatory = $true)][string]$Line,
    # state_change_seq recorded at the last intake. -1 = first contact, no comparison.
    [int]$ExpectSeq = -1
)

[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

$expected = @{
    'dev-a' = @{ Pane = 'w1:p2'; Cwd = 'D:\hbstudio-wt\dev-a' }
    'dev-b' = @{ Pane = 'w1:p4'; Cwd = 'D:\hbstudio-wt\dev-b' }
    'dev-c' = @{ Pane = 'w1:p7'; Cwd = 'D:\hbstudio-wt\dev-c' }
    'dev-d' = @{ Pane = 'w1:p8'; Cwd = 'D:\hbstudio-wt\dev-d' }
}
$pane = $expected[$Target].Pane
$cwd = $expected[$Target].Cwd

function Get-AgentState([string]$PaneId) {
    $raw = & herdr agent get $PaneId 2>$null
    if ($LASTEXITCODE -ne 0 -or -not $raw) { return $null }
    return ($raw | ConvertFrom-Json).result.agent
}

function Refuse([string]$Reason) {
    Write-Output "REFUSED: $Reason"
    Write-Output "Nothing was sent."
    exit 2
}

# --- 1. the line itself -------------------------------------------------------------------------
if ($Line -match "[\r\n]") { Refuse 'the line contains a line break' }
if (-not $Line.StartsWith("[$Target] ")) { Refuse "the line must start with the tag [$Target]" }
if ($Line -match '["`$/]') { Refuse 'the line contains a double quote, a backtick, a dollar sign or a slash' }

# --- 2. the pane --------------------------------------------------------------------------------
$before = Get-AgentState $pane
if (-not $before) { Refuse "no agent in pane $pane (herdr agent get failed)" }
if ($before.agent -ne 'codex') { Refuse "pane $pane hosts '$($before.agent)', expected codex" }
if ($before.cwd -ne $cwd) { Refuse "pane $pane runs in '$($before.cwd)', expected '$cwd'" }
if ($before.focused) { Refuse "pane $pane is focused: the owner may be using it" }
if (@('idle', 'done') -notcontains $before.agent_status) { Refuse "pane $pane status is '$($before.agent_status)', expected idle or done" }
if ($ExpectSeq -ge 0 -and $before.state_change_seq -ne $ExpectSeq) {
    Refuse "state_change_seq is $($before.state_change_seq) but the board recorded ${ExpectSeq}. Something happened in the pane since the last intake"
}

# --- 3. send (once) -----------------------------------------------------------------------------
$errFile = [System.IO.Path]::GetTempFileName()
$result = & herdr agent prompt $pane $Line --wait --until working --until blocked --timeout 20000 2>$errFile
$promptExit = $LASTEXITCODE
$errText = Get-Content -LiteralPath $errFile -Raw
Remove-Item -LiteralPath $errFile -Force

# --- 4. verify ----------------------------------------------------------------------------------
$after = Get-AgentState $pane
Write-Output "target:        $Target ($pane)"
Write-Output "before:        status=$($before.agent_status) seq=$($before.state_change_seq)"
Write-Output "prompt exit:   $promptExit"
if ($result) { Write-Output "prompt stdout: $result" }
if ($errText) { Write-Output "prompt stderr: $($errText.Trim())" }
if ($after) {
    Write-Output "after:         status=$($after.agent_status) seq=$($after.state_change_seq)"
} else {
    Write-Output "after:         herdr agent get failed"
}
Write-Output '--- pane tail (non-empty lines) ---'
$tail = & herdr agent read $pane --source visible
$tail | Where-Object { $_ -and $_.Trim() -ne '' } | Select-Object -Last 15 | ForEach-Object { Write-Output $_ }
Write-Output '--- end of pane tail ---'

$advanced = $after -and ($after.state_change_seq -ne $before.state_change_seq)
if ($after -and ($after.agent_status -eq 'working' -or $advanced)) {
    Write-Output "DELIVERED. Record seq $($after.state_change_seq) on the board."
    exit 0
}
Write-Output 'NOT CONFIRMED. Read the pane tail above. Do not resend blindly: see docs\process\herdr.md.'
exit 3
