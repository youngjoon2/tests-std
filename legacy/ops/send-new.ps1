# Manager helper (ASCII only). Dot-source, then:
#   Send-New <pane> <worktree> <expected seq> <dev name> <one-line order>
# Starts a new Codex conversation in the pane (answers the routine
# "Where should the new conversation run?" dialog with option 1,
# "Use current Git worktree"), then sends the order with ops\dispatch.ps1.
# Nothing is sent when the precheck fails, the pane is focused, or any
# other dialog is on screen.
function Get-Agent($p) { (herdr agent get $p | ConvertFrom-Json).result.agent }
function Get-Visible($p) { @(herdr pane read $p --source visible | Where-Object { $_.Trim() -ne '' }) }
# Narrow panes wrap long lines, so match the dialog text on the joined, whitespace-collapsed screen.
function Get-Flat($lines) { (($lines -join ' ') -replace '\s+', ' ') }
$dialogs = 'Where should the new conversation run|Trust this folder|Switch to|Update available|Sign in|Log in'
function Send-New($pane, $cwd, $expectSeq, $target, $line) {
  $a = Get-Agent $pane
  "[$target] pre: agent=$($a.agent) cwd=$($a.cwd) status=$($a.agent_status) focused=$($a.focused) seq=$($a.state_change_seq) name=[$($a.name)]"
  if ($a.agent -ne 'codex' -or $a.cwd -ne $cwd -or $a.focused -ne $false -or @('idle','done') -notcontains $a.agent_status -or $a.state_change_seq -ne $expectSeq) { "[$target] ABORT: precheck failed, nothing sent"; return }
  $vis = Get-Visible $pane
  if ((Get-Flat $vis) -match $dialogs) { "[$target] ABORT: a dialog seems to be on screen, nothing sent"; return }
  $wtBefore = @(git -C D:\hbstudio worktree list).Count
  "[$target] worktrees before: $wtBefore; branch=$(git -C $cwd symbolic-ref --short -q HEAD) dirty=$(@(git -C $cwd status --porcelain).Count)"
  herdr agent prompt $pane '/new' | Out-Null
  $dlg = $false
  for ($i = 0; $i -lt 12; $i++) { $vis = Get-Visible $pane; if ((Get-Flat $vis) -match 'Where should the new conversation run') { $dlg = $true; break }; Start-Sleep -Milliseconds 700 }
  $vis | Select-Object -Last 4
  if (-not $dlg) { "[$target] STOP: the expected dialog did not appear; nothing more sent"; return }
  $sel1 = @($vis | Where-Object { $_ -match '^\s*\S\s+1\.\s+Use current Git' })
  $plain2 = @($vis | Where-Object { $_ -match '^\s+2\.\s+Create new Git' })
  if ($sel1.Count -ne 1 -or $plain2.Count -ne 1) { "[$target] STOP: cannot confirm option 1 is the selected one; enter not pressed"; return }
  $a = Get-Agent $pane
  if ($a.focused -ne $false) { "[$target] STOP: pane is focused; enter not pressed"; return }
  herdr agent send-keys $pane enter | Out-Null
  "[$target] dialog answered at $(Get-Date -Format 'HH:mm:ss') with option 1 (Use current Git worktree)"
  for ($i = 0; $i -lt 15; $i++) { $vis = Get-Visible $pane; if ((Get-Flat $vis) -notmatch 'Where should the new conversation run') { break }; Start-Sleep -Milliseconds 700 }
  if ((Get-Flat $vis) -match 'Where should the new conversation run') { "[$target] STOP: dialog still on screen"; return }
  "[$target] worktrees after: $(@(git -C D:\hbstudio worktree list).Count) (before $wtBefore)"
  $prev = -1; $stable = 0
  for ($i = 0; $i -lt 14; $i++) { $a = Get-Agent $pane; if ($a.state_change_seq -eq $prev) { $stable++ } else { $stable = 0 }; $prev = $a.state_change_seq; if ($stable -ge 2) { break }; Start-Sleep -Milliseconds 1500 }
  "[$target] new conversation: status=$($a.agent_status) seq=$prev stableReads=$stable focused=$($a.focused)"
  if ($stable -lt 2 -or @('idle','done') -notcontains $a.agent_status -or $a.focused -ne $false) { "[$target] STOP before dispatch: state not settled"; return }
  $vis = Get-Visible $pane
  if ((Get-Flat $vis) -match $dialogs) { "[$target] STOP before dispatch: a dialog seems to be on screen"; return }
  $o = & powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\ops\dispatch.ps1 -Target $target -ExpectSeq $prev -Line $line
  $dx = $LASTEXITCODE
  $o | Where-Object { $_ -match '^(after:|DELIVERED|REFUSED|NOT CONFIRMED)' -or $_ -match '^\s*\u203A \[' }
  "[$target] dispatch exit: $dx at $(Get-Date -Format 'HH:mm:ss')"
  if ($dx -eq 3) { for ($i = 0; $i -lt 10; $i++) { $a = Get-Agent $pane; if ($a.agent_status -eq 'working') { break }; Start-Sleep -Milliseconds 1500 }; "[$target] after not-confirmed: status=$($a.agent_status) seq=$($a.state_change_seq)"; herdr agent read $pane --source recent-unwrapped --lines 12 | Where-Object { $_.Trim() -ne '' } }
  Start-Sleep -Milliseconds 2500
  $a = Get-Agent $pane
  if (-not $a.name) { herdr agent rename $pane $target | Out-Null; $a = Get-Agent $pane }
  "[$target] post: status=$($a.agent_status) seq=$($a.state_change_seq) name=[$($a.name)]"
}
