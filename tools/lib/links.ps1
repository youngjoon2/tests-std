# Markdown links: the check of the gate's 'links' stage (tools\gate.ps1; tools\README.md, "Gate
# stages" and "Markdown links"). Dot-sourced by gate.ps1 and by test-gate.ps1.
#
# Every relative link of a Markdown file must name a file or a folder of the tree in the letter
# case the tree has (GitHub compares letter case), and an anchor must be a heading of the Markdown
# file it names, in the form GitHub gives heading anchors. A link with a scheme (https:, mailto:)
# or one that starts with // is external and not followed: the gate uses no network.
#
# The parser (C# 5, class HbsGate.Markdown, compiled by Add-Type) reads what GitHub renders as a
# link: inline links and images, reference definitions, and the href and src attributes of HTML
# tags, outside fenced code blocks, code spans, HTML comments and autolinks. The other forms of
# CommonMark that it does not read (indented code blocks, HTML blocks) are listed in
# tools\README.md.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

$script:MarkdownSource = @'
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using System.Text.RegularExpressions;

namespace HbsGate
{
    // One link destination of a Markdown file as the file writes it, with its backslash escapes
    // and its five common entity references taken out.
    public sealed class MdLink
    {
        public int Line;
        public string Kind;        // link, image, definition, html
        public string Destination;
        public override string ToString() { return Line + ": " + Kind + " " + Destination; }
    }

    public sealed class MdDocument
    {
        public readonly List<MdLink> Links = new List<MdLink>();
        // The anchors of the headings in file order, as GitHub writes them; a repeated anchor
        // gets -1, -2, ... (github-slugger).
        public readonly List<string> Anchors = new List<string>();
        public int Lines;
    }

    public static class Markdown
    {
        // Line kinds.
        const int Blank = 0, Text = 1, Heading = 2, Table = 3, Code = 4, Definition = 5, Underline = 6;

        static readonly Regex FenceOpen = new Regex(@"^(?:[ \t]*>)*[ \t]*(?<f>`{3,}|~{3,})(?<info>.*)$");
        static readonly Regex Atx = new Regex(@"^(?:[ \t]*>)*[ \t]{0,3}(?<h>#{1,6})(?:[ \t]+(?<t>.*?))?[ \t]*$");
        static readonly Regex Closing = new Regex(@"(?:^|[ \t]+)#+$");
        static readonly Regex SetextUnderline = new Regex(@"^[ ]{0,3}(?:=+|-+)[ \t]*$");
        static readonly Regex BlockStart = new Regex(@"^(?:[ \t]*>|[ \t]*(?:[-*+]|\d{1,9}[.)])(?:[ \t]|$)|[ \t]*\||[ \t]*<|[ \t]{0,3}#)");
        static readonly Regex TableRow = new Regex(@"^[ \t]*\|");
        static readonly Regex DefinitionLine = new Regex(@"^[ ]{0,3}\[(?<label>(?:[^\[\]\\]|\\.)+)\]:[ \t]*(?:<(?<a>[^<>\n]*)>|(?<d>[^\s<]\S*))");
        static readonly Regex Autolink = new Regex(@"\G<[A-Za-z][A-Za-z0-9+.\-]{1,31}:[^\s<>]*>");
        static readonly Regex EmailAutolink = new Regex(@"\G<[A-Za-z0-9.!#$%&'*+/=?^_`{|}~\-]+@[A-Za-z0-9](?:[A-Za-z0-9\-]{0,61}[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9\-]{0,61}[A-Za-z0-9])?)*>");
        static readonly Regex OpenTag = new Regex(@"\G<[A-Za-z][A-Za-z0-9\-]*(?:\s+[A-Za-z_:][A-Za-z0-9_.:\-]*(?:\s*=\s*(?:[^\s""'=<>`]+|'[^']*'|""[^""]*""))?)*\s*/?>");
        static readonly Regex CloseTag = new Regex(@"\G</[A-Za-z][A-Za-z0-9\-]*\s*>");
        static readonly Regex Attribute = new Regex(@"\b(?:href|src)\s*=\s*(?:""(?<v>[^""]*)""|'(?<v>[^']*)'|(?<v>[^\s""'=<>`]+))", RegexOptions.IgnoreCase);
        static readonly Regex Escape = new Regex(@"\\([!-/:-@\[-`{-~])");

        // Heading text (the inline content a reader sees).
        static readonly Regex HeadingCode = new Regex(@"(?<!`)(?<o>`+)(?!`)(?<c>.+?)(?<!`)\k<o>(?!`)");
        static readonly Regex HeadingImage = new Regex(@"!\[(?<t>(?:[^\[\]\\]|\\.)*)\]\((?:[^()\\]|\\.|\([^()]*\))*\)");
        static readonly Regex HeadingLink = new Regex(@"\[(?<t>(?:[^\[\]\\]|\\.)*)\]\((?:[^()\\]|\\.|\([^()]*\))*\)");
        static readonly Regex HeadingReference = new Regex(@"\[(?<t>(?:[^\[\]\\]|\\.)*)\]\[(?:[^\[\]\\]|\\.)*\]");
        static readonly Regex HeadingTag = new Regex(@"</?[A-Za-z][A-Za-z0-9\-]*(?:\s[^<>]*)?/?>");
        static readonly Regex HeadingUnderscore = new Regex(@"(?<![\p{L}\p{N}_\\])(?<o>__?)(?![\s_])(?<t>.+?)(?<![\s\\])\k<o>(?![\p{L}\p{N}_])");
        static readonly Regex Placeholder = new Regex("\u0001(\\d+)\u0002");

        public static MdDocument Parse(string text)
        {
            var doc = new MdDocument();
            if (text.Length > 0 && text[0] == '\uFEFF') text = text.Substring(1);
            text = text.Replace("\r\n", "\n").Replace('\r', '\n');
            string[] lines = text.Split('\n');
            int count = lines.Length;
            doc.Lines = text.EndsWith("\n", StringComparison.Ordinal) ? count - 1 : count;
            var work = new string[count];
            var kind = new int[count];

            // Fenced code blocks: their lines are not Markdown.
            bool inFence = false;
            char fenceChar = ' ';
            int fenceLength = 0;
            for (int i = 0; i < count; i++)
            {
                string line = lines[i];
                if (inFence)
                {
                    work[i] = "";
                    kind[i] = Code;
                    if (IsFenceClose(line, fenceChar, fenceLength)) inFence = false;
                    continue;
                }
                Match m = FenceOpen.Match(line);
                if (m.Success && !(m.Groups["f"].Value[0] == '`' && m.Groups["info"].Value.IndexOf('`') >= 0))
                {
                    inFence = true;
                    fenceChar = m.Groups["f"].Value[0];
                    fenceLength = m.Groups["f"].Value.Length;
                    work[i] = "";
                    kind[i] = Code;
                    continue;
                }
                work[i] = line;
                kind[i] = line.Trim().Length == 0 ? Blank : Text;
            }

            // Headings, reference definitions, table rows.
            var seen = new Dictionary<string, int>(StringComparer.Ordinal);
            for (int i = 0; i < count; i++)
            {
                if (kind[i] != Text) continue;
                Match h = Atx.Match(work[i]);
                if (h.Success)
                {
                    kind[i] = Heading;
                    string content = h.Groups["t"].Success ? h.Groups["t"].Value : "";
                    content = Closing.Replace(content, "");
                    AddAnchor(doc, seen, HeadingText(content));
                    continue;
                }
                if (i > 0 && kind[i - 1] == Text && SetextUnderline.IsMatch(work[i]) && !BlockStart.IsMatch(work[i - 1]))
                {
                    kind[i - 1] = Heading;
                    kind[i] = Underline;
                    AddAnchor(doc, seen, HeadingText(work[i - 1].Trim()));
                    continue;
                }
                Match d = DefinitionLine.Match(work[i]);
                if (d.Success && (i == 0 || kind[i - 1] == Blank || kind[i - 1] == Definition || kind[i - 1] == Heading || kind[i - 1] == Code))
                {
                    kind[i] = Definition;
                    string destination = d.Groups["a"].Success ? d.Groups["a"].Value : d.Groups["d"].Value;
                    doc.Links.Add(new MdLink { Line = i + 1, Kind = "definition", Destination = Unescape(destination) });
                    work[i] = "";
                    continue;
                }
                if (TableRow.IsMatch(work[i])) kind[i] = Table;
            }

            // A paragraph line continues on the next line when that one is text and starts no
            // block of its own: links and code spans may run across that line break only.
            var joinNext = new bool[count];
            for (int i = 0; i + 1 < count; i++)
                joinNext[i] = kind[i] == Text && kind[i + 1] == Text && !BlockStart.IsMatch(work[i + 1]);

            ScanInline(string.Join("\n", work), joinNext, doc);
            return doc;
        }

        static bool IsFenceClose(string line, char fenceChar, int length)
        {
            string body = line;
            // Block quote markers in front of the fence, as on the opening line.
            body = Regex.Replace(body, @"^(?:[ \t]*>)*[ \t]*", "");
            int run = 0;
            while (run < body.Length && body[run] == fenceChar) run++;
            return run >= length && body.Substring(run).Trim().Length == 0;
        }

        static void AddAnchor(MdDocument doc, Dictionary<string, int> seen, string headingText)
        {
            string first = Slug(headingText);
            string anchor = first;
            while (seen.ContainsKey(anchor))
            {
                seen[first] = seen[first] + 1;
                anchor = first + "-" + seen[first];
            }
            seen[anchor] = 0;
            doc.Anchors.Add(anchor);
        }

        static bool IsPunctuation(char c)
        {
            return (c >= '!' && c <= '/') || (c >= ':' && c <= '@') || (c >= '[' && c <= '`') || (c >= '{' && c <= '~');
        }

        static string Unescape(string destination)
        {
            string s = Escape.Replace(destination, "$1");
            return s.Replace("&lt;", "<").Replace("&gt;", ">").Replace("&quot;", "\"").Replace("&#39;", "'").Replace("&amp;", "&");
        }

        sealed class Opener
        {
            public bool Image;
            public bool Active = true;
        }

        static void ScanInline(string all, bool[] joinNext, MdDocument doc)
        {
            int n = all.Length;
            var lineStart = new List<int>();
            lineStart.Add(0);
            for (int i = 0; i < n; i++) if (all[i] == '\n') lineStart.Add(i + 1);
            var openers = new List<Opener>();
            int line = 0;
            int at = 0;
            while (at < n)
            {
                char c = all[at];
                if (c == '\n')
                {
                    if (!joinNext[line]) openers.Clear();
                    line++;
                    at++;
                    continue;
                }
                if (c == '\\' && at + 1 < n && IsPunctuation(all[at + 1])) { at += 2; continue; }
                if (c == '`')
                {
                    int run = 0;
                    while (at + run < n && all[at + run] == '`') run++;
                    int close = FindCodeClose(all, at + run, run, line, joinNext);
                    if (close < 0) { at += run; continue; }
                    for (int k = at; k < close + run; k++) if (all[k] == '\n') line++;
                    at = close + run;
                    continue;
                }
                if (c == '<')
                {
                    int end = SkipAngle(all, at, LineAt(lineStart, at) + 1, doc);
                    if (end > at)
                    {
                        for (int k = at; k < end; k++) if (all[k] == '\n') line++;
                        at = end;
                        continue;
                    }
                    at++;
                    continue;
                }
                if (c == '!' && at + 1 < n && all[at + 1] == '[')
                {
                    openers.Add(new Opener { Image = true });
                    at += 2;
                    continue;
                }
                if (c == '[')
                {
                    openers.Add(new Opener());
                    at++;
                    continue;
                }
                if (c == ']' && openers.Count > 0)
                {
                    Opener opener = openers[openers.Count - 1];
                    openers.RemoveAt(openers.Count - 1);
                    if (opener.Active && at + 1 < n && all[at + 1] == '(')
                    {
                        string destination;
                        int end;
                        if (TryDestination(all, at + 2, lineStart, joinNext, out destination, out end))
                        {
                            doc.Links.Add(new MdLink { Line = LineAt(lineStart, at + 1) + 1, Kind = opener.Image ? "image" : "link", Destination = Unescape(destination) });
                            if (!opener.Image) foreach (var o in openers) if (!o.Image) o.Active = false;
                            for (int k = at; k < end; k++) if (all[k] == '\n') line++;
                            at = end;
                            continue;
                        }
                    }
                    at++;
                    continue;
                }
                at++;
            }
        }

        static int LineAt(List<int> lineStart, int position)
        {
            int index = lineStart.BinarySearch(position);
            return index >= 0 ? index : ~index - 1;
        }

        // The start of the closing backtick run of a code span whose opening run of `run` ticks
        // ends before `from`, or -1. The span ends inside its block.
        static int FindCodeClose(string all, int from, int run, int line, bool[] joinNext)
        {
            int n = all.Length;
            int at = from;
            while (at < n)
            {
                char c = all[at];
                if (c == '\n')
                {
                    if (!joinNext[line]) return -1;
                    line++;
                    at++;
                    continue;
                }
                if (c == '`')
                {
                    int length = 0;
                    while (at + length < n && all[at + length] == '`') length++;
                    if (length == run) return at;
                    at += length;
                    continue;
                }
                at++;
            }
            return -1;
        }

        // At a '<': the end of an autolink, an HTML comment or an HTML tag (whose href and src
        // attributes are recorded as links), or `at` when it is none of them.
        static int SkipAngle(string all, int at, int lineNumber, MdDocument doc)
        {
            Match m = Autolink.Match(all, at);
            if (m.Success) return at + m.Length;
            m = EmailAutolink.Match(all, at);
            if (m.Success) return at + m.Length;
            if (string.CompareOrdinal(all, at, "<!--", 0, 4) == 0)
            {
                int end = all.IndexOf("-->", at + 4, StringComparison.Ordinal);
                return end < 0 ? at : end + 3;
            }
            m = CloseTag.Match(all, at);
            if (m.Success) return at + m.Length;
            m = OpenTag.Match(all, at);
            if (!m.Success) return at;
            foreach (Match a in Attribute.Matches(m.Value))
            {
                int line = lineNumber;
                for (int k = 0; k < a.Index; k++) if (m.Value[k] == '\n') line++;
                doc.Links.Add(new MdLink { Line = line, Kind = "html", Destination = Unescape(a.Groups["v"].Value) });
            }
            return at + m.Length;
        }

        // Skips spaces and tabs and at most one line break into a continuing line; true when it
        // skipped anything.
        static bool SkipSpace(string all, ref int at, List<int> lineStart, bool[] joinNext)
        {
            int start = at;
            bool broke = false;
            while (at < all.Length)
            {
                char c = all[at];
                if (c == ' ' || c == '\t') { at++; continue; }
                if (c == '\n' && !broke && joinNext[LineAt(lineStart, at)]) { broke = true; at++; continue; }
                break;
            }
            return at > start;
        }

        // An inline link's destination and optional title after its '(' at `from`, and the
        // position after the closing ')'.
        static bool TryDestination(string all, int from, List<int> lineStart, bool[] joinNext, out string destination, out int end)
        {
            destination = null;
            end = from;
            int n = all.Length;
            int at = from;
            SkipSpace(all, ref at, lineStart, joinNext);
            int after;
            if (at < n && all[at] == '<')
            {
                int e = at + 1;
                while (e < n && all[e] != '>' && all[e] != '\n' && all[e] != '<')
                {
                    if (all[e] == '\\' && e + 1 < n) e++;
                    e++;
                }
                if (e >= n || all[e] != '>') return false;
                destination = all.Substring(at + 1, e - at - 1);
                after = e + 1;
            }
            else
            {
                int depth = 0;
                int e = at;
                while (e < n)
                {
                    char c = all[e];
                    if (c == '\\' && e + 1 < n && IsPunctuation(all[e + 1])) { e += 2; continue; }
                    if (c <= ' ' || c == '\u007f') break;
                    if (c == '(') depth++;
                    else if (c == ')')
                    {
                        if (depth == 0) break;
                        depth--;
                    }
                    e++;
                }
                if (depth != 0) return false;
                destination = all.Substring(at, e - at);
                after = e;
            }
            int r = after;
            bool space = SkipSpace(all, ref r, lineStart, joinNext);
            if (r < n && all[r] == ')') { end = r + 1; return true; }
            if (!space || r >= n) return false;
            char open = all[r];
            if (open != '"' && open != '\'' && open != '(') return false;
            char close = open == '(' ? ')' : open;
            int t = r + 1;
            while (t < n && all[t] != close)
            {
                if (all[t] == '\\' && t + 1 < n) { t += 2; continue; }
                if (all[t] == '\n' && !joinNext[LineAt(lineStart, t)]) return false;
                if (open == '(' && all[t] == '(') return false;
                t++;
            }
            if (t >= n) return false;
            r = t + 1;
            SkipSpace(all, ref r, lineStart, joinNext);
            if (r < n && all[r] == ')') { end = r + 1; return true; }
            return false;
        }

        // The text a reader sees of a heading's inline content: code spans keep their content,
        // links their text, images and HTML tags nothing; emphasis markers go.
        public static string HeadingText(string raw)
        {
            var codes = new List<string>();
            string s = HeadingCode.Replace(raw, delegate (Match m)
            {
                string c = m.Groups["c"].Value;
                if (c.Length >= 2 && c[0] == ' ' && c[c.Length - 1] == ' ' && c.Trim().Length > 0) c = c.Substring(1, c.Length - 2);
                codes.Add(c);
                return "\u0001" + (codes.Count - 1).ToString(CultureInfo.InvariantCulture) + "\u0002";
            });
            s = HeadingImage.Replace(s, "");
            s = HeadingLink.Replace(s, "${t}");
            s = HeadingReference.Replace(s, "${t}");
            s = HeadingTag.Replace(s, "");
            string before;
            do
            {
                before = s;
                s = HeadingUnderscore.Replace(s, "${t}");
            } while (!string.Equals(before, s, StringComparison.Ordinal));
            s = Unescape(s);
            s = Placeholder.Replace(s, delegate (Match m) { return codes[int.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture)]; });
            return s.Trim();
        }

        // github-slugger: lower case; every character but letters, marks, decimal and letter
        // numbers, connector punctuation (_), '-' and ' ' removed; each space a '-'.
        public static string Slug(string text)
        {
            string lower = text.ToLowerInvariant();
            var sb = new StringBuilder(lower.Length);
            for (int i = 0; i < lower.Length; i++)
            {
                char c = lower[i];
                if (c == ' ') { sb.Append('-'); continue; }
                if (c == '-') { sb.Append(c); continue; }
                if (char.IsHighSurrogate(c) && i + 1 < lower.Length && char.IsLowSurrogate(lower[i + 1]))
                {
                    if (Kept(CharUnicodeInfo.GetUnicodeCategory(lower, i))) { sb.Append(c); sb.Append(lower[i + 1]); }
                    i++;
                    continue;
                }
                if (Kept(CharUnicodeInfo.GetUnicodeCategory(c))) sb.Append(c);
            }
            return sb.ToString();
        }

        static bool Kept(UnicodeCategory category)
        {
            switch (category)
            {
                case UnicodeCategory.UppercaseLetter:
                case UnicodeCategory.LowercaseLetter:
                case UnicodeCategory.TitlecaseLetter:
                case UnicodeCategory.ModifierLetter:
                case UnicodeCategory.OtherLetter:
                case UnicodeCategory.NonSpacingMark:
                case UnicodeCategory.SpacingCombiningMark:
                case UnicodeCategory.EnclosingMark:
                case UnicodeCategory.DecimalDigitNumber:
                case UnicodeCategory.LetterNumber:
                case UnicodeCategory.ConnectorPunctuation:
                    return true;
                default:
                    return false;
            }
        }
    }
}
'@

function Initialize-MarkdownLinks {
    if (-not ('HbsGate.Markdown' -as [type])) { Add-Type -TypeDefinition $script:MarkdownSource -Language CSharp }
}

function Resolve-LinkPath([string]$Dir, [string]$Path) {
    # $Path taken from the repository-relative folder $Dir (a leading '/' from the repository's
    # root, as GitHub takes it), as a repository-relative path without '.' and '..' segments: ''
    # for the root, $null when it leaves the repository.
    $segments = New-Object 'Collections.Generic.List[string]'
    if (-not $Path.StartsWith('/', [StringComparison]::Ordinal) -and $Dir.Length -gt 0) { $segments.AddRange([string[]]$Dir.Split([char]'/')) }
    foreach ($part in $Path.Split([char]'/')) {
        if ($part.Length -eq 0 -or [string]::Equals($part, '.', [StringComparison]::Ordinal)) { continue }
        if ([string]::Equals($part, '..', [StringComparison]::Ordinal)) {
            if ($segments.Count -eq 0) { return $null }
            $segments.RemoveAt($segments.Count - 1)
            continue
        }
        $segments.Add($part)
    }
    return [string]::Join('/', $segments.ToArray())
}

function Test-MarkdownLinks {
    # The links of the Markdown files of the tree ($Files: repository-relative paths of the tracked
    # and untracked, not ignored files below $Root). With -All every link of every Markdown file
    # is checked. Otherwise every link of the changed Markdown files among $Changed, and in every
    # other Markdown file the links to a changed path (the path itself, or a folder that holds
    # it): what a change can break. Errors name the file, the line, the link as written and what
    # is wrong.
    param([string]$Root, [string[]]$Files, [string[]]$Changed = @(), [switch]$All)
    Initialize-MarkdownLinks
    $ordinal = [StringComparer]::Ordinal
    $ignoreCase = [StringComparer]::OrdinalIgnoreCase
    $tree = New-Object 'Collections.Generic.HashSet[string]' $ordinal
    $treeCase = New-Object 'Collections.Generic.Dictionary[string,string]' $ignoreCase
    $folders = New-Object 'Collections.Generic.HashSet[string]' $ordinal
    $folderCase = New-Object 'Collections.Generic.Dictionary[string,string]' $ignoreCase
    [void]$folders.Add('')
    foreach ($file in $Files) {
        [void]$tree.Add($file)
        if (-not $treeCase.ContainsKey($file)) { $treeCase[$file] = $file }
        $slash = $file.LastIndexOf([char]'/')
        while ($slash -gt 0) {
            $folder = $file.Substring(0, $slash)
            if (-not $folders.Add($folder)) { break }
            if (-not $folderCase.ContainsKey($folder)) { $folderCase[$folder] = $folder }
            $slash = $folder.LastIndexOf([char]'/')
        }
    }
    $documents = @($Files | Where-Object { $_.EndsWith('.md', [StringComparison]::OrdinalIgnoreCase) })
    $parsed = New-Object 'Collections.Generic.Dictionary[string,object]' $ordinal
    $readDocument = {
        param([string]$Path)
        if (-not $parsed.ContainsKey($Path)) { $parsed[$Path] = [HbsGate.Markdown]::Parse([IO.File]::ReadAllText((Join-Path $Root $Path))) }
        return $parsed[$Path]
    }
    $changedSet = New-Object 'Collections.Generic.HashSet[string]' $ignoreCase
    foreach ($path in @($Changed)) { if ($path) { [void]$changedSet.Add($path) } }
    $external = '^(?:[A-Za-z][A-Za-z0-9+.\-]*:|//)'

    # Each Markdown file's links to check, resolved: Link, External, Path (the repository-relative
    # path it names; $null when it leaves the repository), Fragment, Folder (written with a
    # trailing '/').
    $selected = New-Object 'Collections.Generic.List[object]'
    $changedDocs = 0; $linkingDocs = 0
    foreach ($document in $documents) {
        $dir = ''
        $slash = $document.LastIndexOf([char]'/')
        if ($slash -ge 0) { $dir = $document.Substring(0, $slash) }
        $items = New-Object 'Collections.Generic.List[object]'
        $into = New-Object 'Collections.Generic.List[object]'
        foreach ($link in (& $readDocument $document).Links) {
            $destination = [string]$link.Destination
            if ($destination -match $external) { $items.Add([pscustomobject]@{ Link = $link; External = $true; Path = $null; Fragment = $null; Folder = $false }); continue }
            $fragment = $null
            $hash = $destination.IndexOf([char]'#')
            $pathPart = $destination
            if ($hash -ge 0) { $fragment = $destination.Substring($hash + 1); $pathPart = $destination.Substring(0, $hash) }
            $query = $pathPart.IndexOf([char]'?')
            if ($query -ge 0) { $pathPart = $pathPart.Substring(0, $query) }
            $pathPart = [Uri]::UnescapeDataString($pathPart)
            if ($pathPart.Length -eq 0) { $path = $document; $folder = $false }
            else {
                $path = Resolve-LinkPath $dir $pathPart
                $folder = $pathPart.EndsWith('/', [StringComparison]::Ordinal)
            }
            $item = [pscustomobject]@{ Link = $link; External = $false; Path = $path; Fragment = $fragment; Folder = $folder }
            $items.Add($item)
            if ($All -or $null -eq $path) { continue }
            $hit = $changedSet.Contains($path)
            if (-not $hit) { foreach ($changedPath in $changedSet) { if ($path.Length -eq 0 -or $changedPath.StartsWith($path + '/', [StringComparison]::OrdinalIgnoreCase)) { $hit = $true; break } } }
            if ($hit) { $into.Add($item) }
        }
        if ($All) { $selected.Add([pscustomobject]@{ Document = $document; Items = $items }); continue }
        if ($changedSet.Contains($document)) { $selected.Add([pscustomobject]@{ Document = $document; Items = $items }); $changedDocs++ }
        elseif ($into.Count -gt 0) { $selected.Add([pscustomobject]@{ Document = $document; Items = $into }); $linkingDocs++ }
    }

    $errors = New-Object 'Collections.Generic.List[string]'
    $brokenDocs = New-Object 'Collections.Generic.HashSet[string]' $ordinal
    $checked = 0; $anchors = 0; $externalCount = 0
    foreach ($entry in $selected) {
        $document = $entry.Document
        foreach ($item in $entry.Items) {
            if ($item.External) { $externalCount++; continue }
            $checked++
            $where = "${document}:$($item.Link.Line): '$($item.Link.Destination)'"
            if ($null -eq $item.Path) { $errors.Add("${where}: leaves the repository"); [void]$brokenDocs.Add($document); continue }
            $path = [string]$item.Path
            $isFile = -not $item.Folder -and $tree.Contains($path)
            $isFolder = -not $isFile -and $folders.Contains($path)
            if (-not $isFile -and -not $isFolder) {
                $other = $null
                if ((-not $item.Folder -and $treeCase.TryGetValue($path, [ref]$other)) -or $folderCase.TryGetValue($path, [ref]$other)) {
                    $errors.Add("${where}: names $path, which the tree has as $other (GitHub compares letter case)")
                } else {
                    $kindWord = 'file or folder'
                    if ($item.Folder) { $kindWord = 'folder' }
                    $errors.Add("${where}: no $kindWord $path in the tree (tracked and untracked, not ignored)")
                }
                [void]$brokenDocs.Add($document)
                continue
            }
            if ($null -eq $item.Fragment -or $item.Fragment.Length -eq 0) { continue }
            $anchors++
            $fragment = [Uri]::UnescapeDataString([string]$item.Fragment)
            $self = 'this file'
            if (-not [string]::Equals($path, $document, [StringComparison]::Ordinal)) { $self = $path }
            if ($isFolder) { $errors.Add("${where}: an anchor into a folder cannot be checked"); [void]$brokenDocs.Add($document); continue }
            if ($path.EndsWith('.md', [StringComparison]::OrdinalIgnoreCase)) {
                $headings = (& $readDocument $path).Anchors
                if ($headings.Contains($fragment)) { continue }
                $near = @($headings | Where-Object { [string]::Equals($_, $fragment, [StringComparison]::OrdinalIgnoreCase) })
                $hint = ''
                if ($near.Count -gt 0) { $hint = " (#$($near[0]) differs only in letter case)" }
                $errors.Add("${where}: no heading #$fragment in $self$hint")
                [void]$brokenDocs.Add($document)
                continue
            }
            $lines = [regex]::Match($fragment, '^L(\d+)(?:-L(\d+))?$')
            if ($lines.Success) {
                $count = [HbsGate.Markdown]::Parse([IO.File]::ReadAllText((Join-Path $Root $path))).Lines
                $last = [int64]$lines.Groups[1].Value
                if ($lines.Groups[2].Success) { $last = [Math]::Max($last, [int64]$lines.Groups[2].Value) }
                if ($last -ge 1 -and $last -le $count) { continue }
                $errors.Add("${where}: $path has $count line(s)")
                [void]$brokenDocs.Add($document)
                continue
            }
            $errors.Add("${where}: an anchor into a file that is not Markdown; the gate checks the headings of .md files and the line anchors (#L12, #L12-L20) of other files")
            [void]$brokenDocs.Add($document)
        }
    }
    return [pscustomobject]@{ Errors = $errors.ToArray(); Documents = $documents.Count; Checked = $selected.Count; Changed = $changedDocs; Linking = $linkingDocs
        Links = $checked; Anchors = $anchors; External = $externalCount; Broken = $brokenDocs.Count }
}
