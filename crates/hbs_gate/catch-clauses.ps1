# The PowerShell catch clause rule of the gate's format stage (tools\README.md, "Gate stages",
# PowerShell catch clauses; ADR 0069, decision 7). hbs-gate.exe starts it by argv, in the tree it
# checks, with the tree paths of the scripts to check:
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File <gate tree>\crates\hbs_gate\catch-clauses.ps1 <path>...
#
# It lies beside the crate's sources, a part of the gate that starts it: the tree checked may be
# another one (-Tree), and the rule is always this tree's copy.
#
# Windows PowerShell 5.1 interprets a function for its first 32 calls and then runs a compiled
# form of it, built on another thread. That form runs a wrong clause of a try with three or more
# catch clauses: an earlier one, for an exception that the third or a later clause matches (TOK,
# J117). Two clauses choose rightly, also when one names several types. So no try in a .ps1 file
# under tools\ or ops\ has more than two catch clauses: one clause sorts the exception by its type
# with -is and throws again what it does not know. The clauses of each try are counted in the
# syntax tree PowerShell parses, never in the text: a try inside another, in a catch block, a
# function or a script block is a try of its own, and the words in comments and strings are no
# try. A script that does not parse is a problem too, since its clauses cannot be counted.
# Which files the rule covers is decided in hbs-gate.exe (src\format.rs beside this file).
#
# Output, UTF-8, one line each: "problem<TAB><index of the path><TAB><text>" for each problem, in
# the order of the paths and of the text; then "checked<TAB><number of paths>"; exit code 0. Any
# other end (a script that cannot be read, this script refused by the execution policy) is no
# answer, and the gate says the rule did not run. tools\test-gate.ps1 defines Find-CrowdedTry from
# its text here; it takes every input as an argument.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.
[CmdletBinding()]
param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$Paths
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Find-CrowdedTry([string]$Path, [string]$Text) {
    # The problems of the PowerShell script $Text, the file $Path: each try with more than two
    # catch clauses, with its first line and its count, in the order of the text; or the first
    # parse error, with the number of the others.
    $tokens = $null
    $parseErrors = $null
    $ast = [Management.Automation.Language.Parser]::ParseInput($Text, [ref]$tokens, [ref]$parseErrors)
    $parseErrors = @($parseErrors)
    if ($parseErrors.Count -gt 0) {
        $more = ''
        if ($parseErrors.Count -gt 1) { $more = " and $($parseErrors.Count - 1) more parse error(s)" }
        $first = $parseErrors[0]
        return @("${Path}:$($first.Extent.StartLineNumber): does not parse as PowerShell ($($first.Message.TrimEnd('.'))$more), so the catch clauses of its try statements cannot be counted")
    }
    $problems = @()
    foreach ($try in @($ast.FindAll({ param($node) $node -is [Management.Automation.Language.TryStatementAst] }, $true))) {
        $count = $try.CatchClauses.Count
        if ($count -gt 2) {
            $problems += "${Path}:$($try.Extent.StartLineNumber): try with $count catch clauses, more than two: Windows PowerShell 5.1 runs a wrong one once it has compiled the function (catch once and sort the exception with -is)"
        }
    }
    return $problems
}

# The parser's messages in English whatever console this runs in: PowerShell takes the language
# of its messages from the console's code page (a UTF-8 console falls back to English, the code
# page of a Korean console keeps Korean), so without this the same script would give other lines
# through tools\gate.ps1 and through tools\gate.cmd. The gate's own lines are English too.
[Threading.Thread]::CurrentThread.CurrentUICulture = [Globalization.CultureInfo]::GetCultureInfo('en-US')
$utf8 = New-Object Text.UTF8Encoding($false)
$out = New-Object IO.StreamWriter([Console]::OpenStandardOutput(), $utf8)
$out.NewLine = "`n"
$root = [Environment]::CurrentDirectory
$index = 0
foreach ($path in @($Paths)) {
    $text = $utf8.GetString([IO.File]::ReadAllBytes([IO.Path]::Combine($root, $path)))
    foreach ($problem in @(Find-CrowdedTry $path $text)) {
        # One line each: a line break in a parser message becomes a space.
        $out.WriteLine("problem`t$index`t" + ($problem -replace '[\r\n]+', ' '))
    }
    $index++
}
$out.WriteLine("checked`t$index")
$out.Flush()
exit 0
