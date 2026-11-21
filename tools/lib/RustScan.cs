// Rust source scanner for tools/gate.ps1. Loaded with Add-Type (C# 5, .NET Framework).
// Keep this file ASCII only.
//
// It tokenizes Rust source (comments, strings, chars and lifetimes are recognised, so
// their text never counts as code), expands `use` trees, and checks paths against a
// rule: forbidden paths, forbidden macro names, forbidden identifiers, FFI constructs and
// module path attributes. It also checks where a crate takes its module files from
// (Sources), where fixture code is reached from (FixturePaths) and where wire field names
// stand (WireFields), and finds a crate's test code for the proof-pack scan (TestModules).
// It does not resolve types or expand macros; tools/README.md says what
// it can and cannot see, and which clippy lists back it up. Text is compared ordinally
// (character by character), never by culture.
using System;
using System.Collections.Generic;
using System.Text;

namespace HbsGate
{
    public enum TokKind { Ident, Punct, Str, Char, Num, Lifetime }

    public sealed class Tok
    {
        public TokKind Kind;
        public string Text;   // identifier (raw prefix removed), punctuation, or string content
        public int Line;
        public int Start;     // index of the token's first character in the source
        public int End;       // index just after its last character (closing quotes included)
        public Tok(TokKind kind, string text, int line) { Kind = kind; Text = text; Line = line; }
        public bool Is(string punct) { return Kind == TokKind.Punct && Text == punct; }
        public bool IsIdent(string name) { return Kind == TokKind.Ident && Text == name; }
    }

    public sealed class Finding
    {
        public string File;
        public int Line;
        public string Message;
        public Finding(string file, int line, string message) { File = file; Line = line; Message = message; }
        public override string ToString() { return File + ":" + Line + ": " + Message; }
    }

    public sealed class ApiRule
    {
        public string Name;
        // Paths written as "std::fs" or "std::time::Instant". The first segment of every path
        // is a root: imports that start at a root become aliases (resolve mode).
        public string[] Paths = new string[0];
        // Macro names whose invocation is forbidden (`println` forbids `println!`). Their std
        // and core paths (`std::println`) are forbidden too, so they cannot be imported under
        // another name, and a macro invoked through a metavariable (`$m!`) is refused.
        public string[] Macros = new string[0];
        // Identifiers forbidden anywhere in code.
        public string[] Idents = new string[0];
        // true ("forbid"): importing or naming a module that contains forbidden items is itself
        // a violation, so no alias of such a module can exist; the words std, core and alloc
        // may appear only as the start of a path to an allowed item.
        // false ("resolve"): imports that start at a root are resolved as aliases.
        public bool ForbidModuleImports;
        // Forbid extern blocks and the link attributes (#[link], #[link_name], #[link_ordinal]).
        public bool ForbidFfi;
        // Forbid the path attribute (#[path], also inside cfg_attr) and attribute keys built
        // from macro metavariables.
        public bool ForbidPathAttr;
    }

    public static class RustLex
    {
        static bool IdentStart(char c) { return c == '_' || (c < 128 ? ((c | 32) >= 'a' && (c | 32) <= 'z') : char.IsLetter(c)); }
        static bool IdentChar(char c) { return c == '_' || (c >= '0' && c <= '9') || (c < 128 ? ((c | 32) >= 'a' && (c | 32) <= 'z') : char.IsLetterOrDigit(c)); }

        public static List<Tok> Tokenize(string s)
        {
            var toks = new List<Tok>();
            int i = 0, n = s.Length, line = 1;
            // Each round adds at most one token; the next round (or the end) records where it
            // started and ended.
            int mark = 0, from = 0;
            while (i < n)
            {
                if (toks.Count > mark) { toks[mark].Start = from; toks[mark].End = i; mark = toks.Count; }
                from = i;
                char c = s[i];
                char d = i + 1 < n ? s[i + 1] : '\0';
                if (c == '\n') { line++; i++; continue; }
                if (char.IsWhiteSpace(c)) { i++; continue; }
                if (c == '/' && d == '/')
                {
                    while (i < n && s[i] != '\n') i++;
                    continue;
                }
                if (c == '/' && d == '*')
                {
                    int depth = 1; i += 2;
                    while (i < n && depth > 0)
                    {
                        if (s[i] == '\n') { line++; i++; }
                        else if (s[i] == '/' && i + 1 < n && s[i + 1] == '*') { depth++; i += 2; }
                        else if (s[i] == '*' && i + 1 < n && s[i + 1] == '/') { depth--; i += 2; }
                        else i++;
                    }
                    continue;
                }
                // Raw strings: r"..", r#".."#, br"..", cr"..".
                if (c == 'r' || ((c == 'b' || c == 'c') && d == 'r'))
                {
                    int j = i + (c == 'r' ? 1 : 2);
                    int hashes = 0;
                    while (j < n && s[j] == '#') { hashes++; j++; }
                    if (j < n && s[j] == '"')
                    {
                        int start = j + 1, k = start, startLine = line;
                        string close = "\"" + new string('#', hashes);
                        int end = s.IndexOf(close, start, StringComparison.Ordinal);
                        if (end < 0) end = n;
                        for (k = start; k < end; k++) if (s[k] == '\n') line++;
                        toks.Add(new Tok(TokKind.Str, s.Substring(start, end - start), startLine));
                        i = Math.Min(n, end + close.Length);
                        continue;
                    }
                }
                // Strings: "..", b"..", c"..".
                if (c == '"' || ((c == 'b' || c == 'c') && d == '"'))
                {
                    int start = i + (c == '"' ? 1 : 2), k = start, startLine = line;
                    while (k < n && s[k] != '"')
                    {
                        if (s[k] == '\\' && k + 1 < n) { if (s[k + 1] == '\n') line++; k += 2; continue; }
                        if (s[k] == '\n') line++;
                        k++;
                    }
                    toks.Add(new Tok(TokKind.Str, s.Substring(start, Math.Min(k, n) - start), startLine));
                    i = Math.Min(n, k + 1);
                    continue;
                }
                // Char literals ('a', '\n', b'x') and lifetimes or labels ('a).
                if (c == '\'' || (c == 'b' && d == '\''))
                {
                    int j = i + (c == '\'' ? 1 : 2);
                    if (j < n && s[j] == '\\')
                    {
                        int close = s.IndexOf('\'', j + 2);
                        if (close > 0 && close - j <= 12)
                        {
                            toks.Add(new Tok(TokKind.Char, s.Substring(j, close - j), line));
                            i = close + 1;
                            continue;
                        }
                    }
                    else if (j < n)
                    {
                        int width = char.IsHighSurrogate(s[j]) ? 2 : 1;
                        if (j + width < n && s[j + width] == '\'' && s[j] != '\n')
                        {
                            toks.Add(new Tok(TokKind.Char, s.Substring(j, width), line));
                            i = j + width + 1;
                            continue;
                        }
                        if (c == '\'' && IdentStart(s[j]))
                        {
                            int k = j;
                            while (k < n && IdentChar(s[k])) k++;
                            toks.Add(new Tok(TokKind.Lifetime, s.Substring(j, k - j), line));
                            i = k;
                            continue;
                        }
                    }
                    toks.Add(new Tok(TokKind.Punct, "'", line));
                    i++;
                    continue;
                }
                if (IdentStart(c))
                {
                    int k = i;
                    while (k < n && IdentChar(s[k])) k++;
                    string word = s.Substring(i, k - i);
                    if (word == "r" && k + 1 < n && s[k] == '#' && IdentStart(s[k + 1]))
                    {
                        int m = k + 1;
                        while (m < n && IdentChar(s[m])) m++;
                        word = s.Substring(k + 1, m - k - 1);
                        k = m;
                    }
                    toks.Add(new Tok(TokKind.Ident, word, line));
                    i = k;
                    continue;
                }
                if (c >= '0' && c <= '9')
                {
                    int k = i;
                    while (k < n)
                    {
                        char e = s[k];
                        if (IdentChar(e)) { k++; continue; }
                        if (e == '.' && k + 1 < n && s[k + 1] >= '0' && s[k + 1] <= '9') { k++; continue; }
                        if ((e == '+' || e == '-') && (s[k - 1] == 'e' || s[k - 1] == 'E') && !s.Substring(i, k - i).StartsWith("0x", StringComparison.Ordinal)) { k++; continue; }
                        break;
                    }
                    toks.Add(new Tok(TokKind.Num, s.Substring(i, k - i), line));
                    i = k;
                    continue;
                }
                if (c == ':' && d == ':') { toks.Add(new Tok(TokKind.Punct, "::", line)); i += 2; continue; }
                toks.Add(new Tok(TokKind.Punct, c.ToString(), line));
                i++;
            }
            if (toks.Count > mark) { toks[mark].Start = from; toks[mark].End = Math.Min(i, n); }
            return toks;
        }

        // For each (, [ or { the index of its closing bracket and the reverse; -1 when unmatched.
        public static int[] MatchBrackets(List<Tok> toks)
        {
            var match = new int[toks.Count];
            for (int i = 0; i < match.Length; i++) match[i] = -1;
            var stack = new List<int>();
            for (int i = 0; i < toks.Count; i++)
            {
                Tok t = toks[i];
                if (t.Kind != TokKind.Punct) continue;
                if (t.Text == "(" || t.Text == "[" || t.Text == "{") { stack.Add(i); continue; }
                string open = t.Text == ")" ? "(" : t.Text == "]" ? "[" : t.Text == "}" ? "{" : null;
                if (open == null) continue;
                for (int s = stack.Count - 1; s >= 0; s--)
                {
                    if (toks[stack[s]].Text != open) continue;
                    match[stack[s]] = i;
                    match[i] = stack[s];
                    stack.RemoveRange(s, stack.Count - s);
                    break;
                }
            }
            return match;
        }
    }

    // Test code of one .rs file for the proof-pack scan (TestModules).
    public sealed class TestCode
    {
        public string File;
        // Reached from the crate's roots only through module declarations marked as test code.
        public bool WholeFile;
        // [start, end) character ranges of the inline modules marked as test code: from the
        // item's first outer attribute to its closing brace.
        public List<int[]> Ranges = new List<int[]>();
        public bool Covers(int index)
        {
            if (WholeFile) return true;
            foreach (var r in Ranges) if (index >= r[0] && index < r[1]) return true;
            return false;
        }
    }

    sealed class ModDecl
    {
        public string Name;
        public string PathAttr;   // value of its #[path = ".."], or null
        public bool Test;         // marked #[cfg(test)] or #[cfg(all(.., test, ..))]
        public List<ModDecl> Chain = new List<ModDecl>();   // enclosing inline modules, outermost first
    }

    sealed class Import
    {
        public string[] Path;
        public string Name;     // local name, null for globs
        public bool Glob;
        public int Line;
        public string File;
    }

    sealed class CodePath
    {
        public string[] Path;
        public int Line;
        public string File;
        // A lone root word (std, core, alloc) that the code uses as a name: a variable, field,
        // argument or member, not a module path (see ScanFile).
        public bool NameUse;
    }

    public static class RustApi
    {
        static readonly string[] StdRoots = new[] { "std", "core", "alloc" };

        static string Join(string[] p) { return string.Join("::", p); }

        static bool IsPrefix(string[] a, string[] b)
        {
            if (a.Length > b.Length) return false;
            for (int i = 0; i < a.Length; i++) if (a[i] != b[i]) return false;
            return true;
        }

        static string[] Concat(string[] head, string[] tail, int from)
        {
            var list = new List<string>(head);
            for (int k = from; k < tail.Length; k++) list.Add(tail[k]);
            return list.ToArray();
        }

        // Parses one use tree starting at toks[i]; returns the index after it.
        static int ParseUseTree(List<Tok> toks, int i, List<string> prefix, List<Import> output, string file)
        {
            var segs = new List<string>(prefix);
            int line = i < toks.Count ? toks[i].Line : 0;
            if (i < toks.Count && toks[i].Is("::")) i++;
            while (i < toks.Count)
            {
                Tok t = toks[i];
                if (t.Is("{"))
                {
                    i++;
                    while (i < toks.Count && !toks[i].Is("}"))
                    {
                        if (toks[i].Is(",")) { i++; continue; }
                        int before = i;
                        i = ParseUseTree(toks, i, segs, output, file);
                        if (i == before) i++;
                    }
                    return i < toks.Count ? i + 1 : i;
                }
                if (t.Is("*"))
                {
                    output.Add(new Import { Path = segs.ToArray(), Glob = true, Line = t.Line, File = file });
                    return i + 1;
                }
                if (t.Kind == TokKind.Ident && t.Text != "as")
                {
                    segs.Add(t.Text);
                    i++;
                    if (i < toks.Count && toks[i].Is("::")) { i++; continue; }
                    break;
                }
                break;
            }
            string name = null;
            if (i + 1 < toks.Count && toks[i].IsIdent("as"))
            {
                name = toks[i + 1].Kind == TokKind.Ident ? toks[i + 1].Text : "_";
                i += 2;
            }
            if (segs.Count > 0 && segs[segs.Count - 1] == "self") segs.RemoveAt(segs.Count - 1);
            if (segs.Count > 0)
            {
                if (name == null) name = segs[segs.Count - 1];
                output.Add(new Import { Path = segs.ToArray(), Name = name, Line = line, File = file });
            }
            return i;
        }

        // A `use` keyword that may start a use declaration: not a path segment (`x::use`) and not a
        // field (`x.use`). Precise capturing (`impl Trait + use<'a>`) and a `use` in a macro matcher
        // parse as an empty tree; callers resume right after the parsed tree, never at the next `;`.
        static bool IsUseDeclaration(List<Tok> toks, int i)
        {
            if (!toks[i].IsIdent("use")) return false;
            return !(i > 0 && (toks[i - 1].Is("::") || toks[i - 1].Is(".")));
        }

        sealed class Scan
        {
            public List<Import> Imports = new List<Import>();
            public List<CodePath> Paths = new List<CodePath>();
            public List<Finding> Direct = new List<Finding>();
        }

        // Meta keys of the attribute whose brackets are toks[open] and toks[close]: identifiers
        // followed by `=` or `(` that start the attribute or follow `(` or `,`, so the keys inside
        // cfg_attr(..) and unsafe(..) count too. Calls visit(keyIndex) for each.
        static void ForEachMetaKey(List<Tok> toks, int open, int close, Action<int> visit)
        {
            for (int k = open + 1; k < close; k++)
            {
                bool head = k == open + 1 || toks[k - 1].Is("(") || toks[k - 1].Is(",");
                if (!head) continue;
                if (toks[k].Is("$") && k + 2 < close && toks[k + 1].Kind == TokKind.Ident) { visit(k); continue; }
                if (toks[k].Kind == TokKind.Ident && k + 1 < close && (toks[k + 1].Is("=") || toks[k + 1].Is("("))) visit(k);
            }
        }

        static void CheckAttribute(List<Tok> toks, int open, int close, string file, ApiRule rule, Scan scan)
        {
            if (!rule.ForbidFfi && !rule.ForbidPathAttr) return;
            ForEachMetaKey(toks, open, close, delegate (int k)
            {
                Tok key = toks[k];
                if (key.Is("$"))
                {
                    if (toks[k + 2].Is("=") || toks[k + 2].Is("("))
                        scan.Direct.Add(new Finding(file, key.Line, "[" + rule.Name + "] attribute key $" + toks[k + 1].Text + " comes from a macro metavariable (it could become path or link)"));
                    return;
                }
                if (rule.ForbidPathAttr && key.Text == "path" && toks[k + 1].Is("="))
                    scan.Direct.Add(new Finding(file, key.Line, "[" + rule.Name + "] attribute #[path] (the module file is chosen by an attribute)"));
                if (rule.ForbidFfi && (key.Text == "link" || key.Text == "link_name" || key.Text == "link_ordinal"))
                    scan.Direct.Add(new Finding(file, key.Line, "[" + rule.Name + "] attribute #[" + key.Text + "] (links foreign code)"));
            });
        }

        // `$m!(..)` or `$($m)*!(..)`: a macro whose name comes from a metavariable.
        static bool IsIndirectMacro(List<Tok> toks, int bang, int[] match)
        {
            if (bang < 2) return false;
            Tok prev = toks[bang - 1];
            if (prev.Kind == TokKind.Ident && toks[bang - 2].Is("$")) return true;
            if ((prev.Is("*") || prev.Is("+") || prev.Is("?")) && toks[bang - 2].Is(")"))
            {
                int open = match[bang - 2];
                if (open > 0 && toks[open - 1].Is("$")) return true;
            }
            return false;
        }

        static readonly HashSet<string> Keywords = new HashSet<string>(new[] {
            "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
            "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
            "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
            "use", "where", "while", "yield", "become", "box", "do", "final", "macro", "override", "priv",
            "typeof", "unsized", "virtual", "try" });

        // Marks the tokens inside the delimiters of a macro invocation (`name!(..)`, `$m!(..)`,
        // `$($m)*!(..)`) and of a `macro_rules! name { .. }` body. There the tokens are a token
        // tree, so a lone `std` may be a module path handed to the macro.
        static bool[] MacroTokens(List<Tok> toks, int[] match)
        {
            int n = toks.Count;
            var inside = new bool[n];
            for (int k = 1; k + 1 < n; k++)
            {
                if (!toks[k].Is("!")) continue;
                Tok prev = toks[k - 1];
                bool named = prev.Kind == TokKind.Ident && !Keywords.Contains(prev.Text);
                if (!named && !IsIndirectMacro(toks, k, match)) continue;
                int open = k + 1;
                if (toks[open].Kind == TokKind.Ident && prev.Text == "macro_rules") open++;
                if (open >= n || !(toks[open].Is("(") || toks[open].Is("[") || toks[open].Is("{")) || match[open] < open) continue;
                for (int m = open + 1; m < match[open]; m++) inside[m] = true;
            }
            return inside;
        }

        // A token after which `.word` is a field or method access: the end of an expression.
        static bool EndsExpression(Tok t)
        {
            if (t.Kind == TokKind.Ident) return !Keywords.Contains(t.Text) || t.Text == "self";
            return t.Kind == TokKind.Num || t.Kind == TokKind.Str || t.Kind == TokKind.Char || t.Is(")") || t.Is("]") || t.Is("?");
        }

        static void ScanFile(string file, string text, ApiRule rule, Scan scan, HashSet<string> roots)
        {
            List<Tok> toks = RustLex.Tokenize(text);
            int[] match = RustLex.MatchBrackets(toks);
            bool[] inMacro = MacroTokens(toks, match);
            var macros = new HashSet<string>(rule.Macros);
            var idents = new HashSet<string>(rule.Idents);
            var angle = new Stack<List<string[]>>();
            int n = toks.Count;
            foreach (var t in toks)
                if (t.Kind == TokKind.Ident && idents.Contains(t.Text))
                    scan.Direct.Add(new Finding(file, t.Line, "[" + rule.Name + "] forbidden identifier " + t.Text));
            int i = 0;
            while (i < n)
            {
                Tok t = toks[i];
                // use declarations; scanning continues right after the parsed tree, so tokens the
                // tree parser does not understand (`$x`, a macro matcher) are still scanned as code.
                if (IsUseDeclaration(toks, i))
                {
                    int j = ParseUseTree(toks, i + 1, new List<string>(), scan.Imports, file);
                    i = Math.Max(j, i + 1);
                    continue;
                }
                // extern crate X [as Y];  extern "C" { ... }  extern { ... }
                if (t.IsIdent("extern"))
                {
                    if (i + 2 < n && toks[i + 1].IsIdent("crate") && toks[i + 2].Kind == TokKind.Ident)
                    {
                        string crate = toks[i + 2].Text;
                        string name = crate;
                        int j = i + 3;
                        if (j + 1 < n && toks[j].IsIdent("as")) { name = toks[j + 1].Text; j += 2; }
                        scan.Imports.Add(new Import { Path = new[] { crate }, Name = name, Line = t.Line, File = file });
                        i = j;
                        continue;
                    }
                    int k = i + 1;
                    if (k < n && toks[k].Kind == TokKind.Str) k++;
                    if (rule.ForbidFfi && k < n && toks[k].Is("{"))
                        scan.Direct.Add(new Finding(file, t.Line, "[" + rule.Name + "] extern block (foreign functions bypass the forbidden list)"));
                }
                // Attributes. Their tokens are scanned as code as well.
                if (t.Is("#"))
                {
                    int k = i + 1;
                    if (k < n && toks[k].Is("!")) k++;
                    if (k < n && toks[k].Is("[") && match[k] > k) CheckAttribute(toks, k, match[k], file, rule, scan);
                }
                // A forbidden macro may hide behind a metavariable.
                if (t.Is("!") && macros.Count > 0 && !(i + 1 < n && toks[i + 1].Is("=")) && IsIndirectMacro(toks, i, match))
                    scan.Direct.Add(new Finding(file, t.Line, "[" + rule.Name + "] macro invoked through a metavariable (it could be a forbidden macro)"));
                if (t.Is("<")) { angle.Push(new List<string[]>()); i++; continue; }
                if (t.Is(";") || t.Is("{") || t.Is("}")) angle.Clear();
                if (t.Is(">") && angle.Count > 0)
                {
                    List<string[]> inner = angle.Pop();
                    // <T>::item and <T as Trait>::item
                    if (i + 2 < n && toks[i + 1].Is("::") && toks[i + 2].Kind == TokKind.Ident && inner.Count > 0)
                    {
                        int j = i + 1;
                        var tail = new List<string>();
                        while (j + 1 < n && toks[j].Is("::") && toks[j + 1].Kind == TokKind.Ident) { tail.Add(toks[j + 1].Text); j += 2; }
                        var candidates = new List<string[]>();
                        candidates.Add(inner[0]);
                        if (inner.Count > 1) candidates.Add(inner[inner.Count - 1]);
                        foreach (var head in candidates)
                        {
                            var full = new List<string>(head);
                            full.AddRange(tail);
                            scan.Paths.Add(new CodePath { Path = full.ToArray(), Line = t.Line, File = file });
                        }
                        i = j;
                        continue;
                    }
                    i++;
                    continue;
                }
                // Paths: [::] ident (:: ident)*
                bool leading = t.Is("::") && i + 1 < n && toks[i + 1].Kind == TokKind.Ident && !(i > 0 && (toks[i - 1].Kind == TokKind.Ident || toks[i - 1].Is(">")));
                if (t.Kind == TokKind.Ident || leading)
                {
                    // `.x` is a field or method access; `..x` is a range bound, so a path.
                    bool member = i > 0 && toks[i - 1].Is(".") && !(i > 1 && toks[i - 2].Is("."));
                    int j = leading ? i + 1 : i;
                    var segs = new List<string>();
                    segs.Add(toks[j].Text);
                    j++;
                    while (j + 1 < n && toks[j].Is("::") && toks[j + 1].Kind == TokKind.Ident) { segs.Add(toks[j + 1].Text); j += 2; }
                    bool macro = j < n && toks[j].Is("!") && !(j + 1 < n && toks[j + 1].Is("="));
                    if (macro && macros.Contains(segs[segs.Count - 1]))
                        scan.Direct.Add(new Finding(file, t.Line, "[" + rule.Name + "] forbidden macro " + segs[segs.Count - 1] + "!"));
                    // In forbid mode a root word counts wherever it stands (`.std` in a macro call).
                    if (!member || (rule.ForbidModuleImports && roots.Contains(segs[0])))
                    {
                        // A lone root word not followed by `::` is a name where a module path
                        // cannot stand: a member after an expression (`self.core`), or any place
                        // outside a macro's token tree (`core: u8`, `let std = ..`, `f(core)`).
                        // Inside a token tree it may be a module path handed to the macro
                        // (`m!(std)`, `imp!(.std)`), so only the member form counts there.
                        bool lone = !leading && segs.Count == 1 && roots.Contains(segs[0]) && !(j < n && toks[j].Is("::"));
                        bool nameUse = lone && (member ? i > 1 && EndsExpression(toks[i - 2]) : !inMacro[i]);
                        var path = new CodePath { Path = segs.ToArray(), Line = t.Line, File = file, NameUse = nameUse };
                        scan.Paths.Add(path);
                        if (angle.Count > 0) angle.Peek().Add(path.Path);
                    }
                    i = j;
                    continue;
                }
                i++;
            }
        }

        // Follows aliases on the first segment.
        static string[] Resolve(string[] path, Dictionary<string, string[]> aliases, HashSet<string> roots)
        {
            string[] current = path;
            for (int round = 0; round < 8; round++)
            {
                if (current.Length == 0 || roots.Contains(current[0])) return current;
                string[] target;
                if (!aliases.TryGetValue(current[0], out target)) return current;
                current = Concat(target, current, 1);
            }
            return current;
        }

        // Resolve mode: resolves the first segment and every later segment that is an alias, so
        // `crate::process::Command`, `self::process::Command` and `sys::process::Command` (after
        // `mod sys { pub use std::process; }`) all reach std::process::Command. Aliases are
        // crate-wide, so a module of the crate that has the name of an alias is treated as that alias.
        static List<string[]> Candidates(string[] path, Dictionary<string, string[]> aliases, HashSet<string> roots)
        {
            var result = new List<string[]>();
            result.Add(Resolve(path, aliases, roots));
            for (int k = 1; k < path.Length; k++)
            {
                string[] target;
                if (aliases.TryGetValue(path[k], out target)) result.Add(Resolve(Concat(target, path, k + 1), aliases, roots));
            }
            return result;
        }

        sealed class Hit
        {
            public string[] Path;
            public string Forbidden;
            public string AncestorOf;
        }

        static Hit Classify(List<string[]> candidates, List<string[]> forbidden, HashSet<string> roots)
        {
            Hit ancestor = null;
            foreach (var p in candidates)
            {
                if (p.Length == 0 || !roots.Contains(p[0])) continue;
                string ancestorOf = null;
                foreach (var f in forbidden)
                {
                    if (IsPrefix(f, p)) return new Hit { Path = p, Forbidden = Join(f) };
                    if (IsPrefix(p, f) && ancestorOf == null) ancestorOf = Join(f);
                }
                if (ancestorOf != null && ancestor == null) ancestor = new Hit { Path = p, AncestorOf = ancestorOf };
            }
            return ancestor;
        }

        // files[i] is a display path, texts[i] its content. All files of one crate.
        public static List<Finding> Check(string[] files, string[] texts, ApiRule rule)
        {
            var roots = new HashSet<string>(StdRoots);
            var forbidden = new List<string[]>();
            foreach (var p in rule.Paths)
            {
                string[] split = p.Split(new[] { "::" }, StringSplitOptions.None);
                forbidden.Add(split);
                roots.Add(split[0]);
            }
            foreach (var m in rule.Macros)
            {
                forbidden.Add(new[] { "std", m });
                forbidden.Add(new[] { "core", m });
            }
            var scan = new Scan();
            for (int f = 0; f < files.Length; f++) ScanFile(files[f], texts[f], rule, scan, roots);
            bool forbid = rule.ForbidModuleImports;

            // Aliases: local names of root-based imports (and chains of them).
            var aliases = new Dictionary<string, string[]>();
            for (int round = 0; round < 8; round++)
            {
                bool changed = false;
                foreach (var imp in scan.Imports)
                {
                    if (imp.Glob || imp.Name == null || imp.Name == "_") continue;
                    string[] resolved = null;
                    var candidates = forbid ? new List<string[]> { Resolve(imp.Path, aliases, roots) } : Candidates(imp.Path, aliases, roots);
                    foreach (var c in candidates) if (c.Length > 0 && roots.Contains(c[0])) { resolved = c; break; }
                    if (resolved == null) continue;
                    if (resolved.Length == 1 && resolved[0] == imp.Name) continue;
                    string[] old;
                    if (!aliases.TryGetValue(imp.Name, out old) || Join(old) != Join(resolved))
                    {
                        aliases[imp.Name] = resolved;
                        changed = true;
                    }
                }
                if (!changed) break;
            }

            var findings = new List<Finding>(scan.Direct);
            foreach (var imp in scan.Imports)
            {
                var candidates = forbid ? new List<string[]> { Resolve(imp.Path, aliases, roots) } : Candidates(imp.Path, aliases, roots);
                Hit hit = Classify(candidates, forbidden, roots);
                if (hit == null) continue;
                string shown = Join(hit.Path);
                if (imp.Glob)
                {
                    findings.Add(new Finding(imp.File, imp.Line, "[" + rule.Name + "] glob import " + shown + "::* brings forbidden " + (hit.Forbidden ?? hit.AncestorOf) + " into scope"));
                    continue;
                }
                if (hit.Forbidden != null)
                    findings.Add(new Finding(imp.File, imp.Line, "[" + rule.Name + "] imports " + shown + " (forbidden: " + hit.Forbidden + ")"));
                else if (forbid)
                    findings.Add(new Finding(imp.File, imp.Line, "[" + rule.Name + "] imports module " + shown + ", which contains forbidden " + hit.AncestorOf + "; import the needed items instead"));
            }
            foreach (var cp in scan.Paths)
            {
                var candidates = forbid ? new List<string[]> { cp.Path } : Candidates(cp.Path, aliases, roots);
                Hit hit = Classify(candidates, forbidden, roots);
                if (hit == null) continue;
                if (hit.Forbidden != null)
                    findings.Add(new Finding(cp.File, cp.Line, "[" + rule.Name + "] uses " + Join(hit.Path) + " (forbidden: " + hit.Forbidden + ")"));
                else if (forbid && cp.NameUse)
                    findings.Add(new Finding(cp.File, cp.Line, "[" + rule.Name + "] " + Join(hit.Path) + " is used as a name (variable, field, argument or member); " +
                        "in pure crates the word " + Join(hit.Path) + " cannot be a name, because the scan reads it as a module path (this one can reach forbidden " + hit.AncestorOf + "); rename it"));
                else if (forbid)
                    findings.Add(new Finding(cp.File, cp.Line, "[" + rule.Name + "] module path " + Join(hit.Path) + " is not followed by an item and can reach forbidden " + hit.AncestorOf));
            }
            return Sorted(findings);
        }

        // Sorted by file and line, without repeats.
        static List<Finding> Sorted(List<Finding> findings)
        {
            findings.Sort(delegate (Finding a, Finding b)
            {
                int c = string.CompareOrdinal(a.File, b.File);
                return c != 0 ? c : a.Line.CompareTo(b.Line);
            });
            var seen = new HashSet<string>();
            var result = new List<Finding>();
            foreach (var f in findings) if (seen.Add(f.ToString())) result.Add(f);
            return result;
        }

        // Repository-relative path of `literal` taken relative to directory `dir` (both with '/'),
        // or null when it is absolute or leaves the repository.
        static string ResolveRelative(string dir, string literal)
        {
            if (literal.Length == 0 || literal.StartsWith("/", StringComparison.Ordinal) || literal.StartsWith("\\", StringComparison.Ordinal) || literal.IndexOf(':') >= 0) return null;
            var segs = new List<string>();
            if (dir.Length > 0) segs.AddRange(dir.Split('/'));
            foreach (var part in literal.Split('/', '\\'))
            {
                if (part.Length == 0 || part == ".") continue;
                if (part == "..")
                {
                    if (segs.Count == 0) return null;
                    segs.RemoveAt(segs.Count - 1);
                    continue;
                }
                segs.Add(part);
            }
            return string.Join("/", segs.ToArray());
        }

        static void CheckModuleFile(string file, string dir, string crateDir, Tok literal, string what, List<Finding> findings)
        {
            string target = ResolveRelative(dir, literal.Text);
            bool inside = target != null && (crateDir.Length == 0 || target.StartsWith(crateDir + "/", StringComparison.Ordinal));
            bool rs = target != null && target.EndsWith(".rs", StringComparison.OrdinalIgnoreCase);
            if (inside && rs) return;
            findings.Add(new Finding(file, literal.Line, "[sources] " + what + " names \"" + literal.Text + "\" (" +
                (target == null ? "outside the repository" : target) + "); a module file must be a .rs file inside " +
                (crateDir.Length == 0 ? "the repository" : crateDir + "/")));
        }

        // Where one crate takes its code from. #[path = ".."] values (also inside cfg_attr) and
        // include!("..") arguments must be string literals that name a .rs file inside the crate
        // directory (taken relative to the file's directory; a module inside an inline module
        // block resolves deeper, never higher), so the scans see every file the crate compiles
        // as code. include! is used only under its own name. files[i] is repository-relative.
        public static List<Finding> Sources(string[] files, string[] texts, string crateDir)
        {
            var findings = new List<Finding>();
            crateDir = crateDir.TrimEnd('/');
            for (int f = 0; f < files.Length; f++)
            {
                string file = files[f];
                int slash = file.LastIndexOf('/');
                string dir = slash < 0 ? "" : file.Substring(0, slash);
                List<Tok> toks = RustLex.Tokenize(texts[f]);
                int[] match = RustLex.MatchBrackets(toks);
                int n = toks.Count;
                var imports = new List<Import>();
                for (int i = 0; i < n; i++)
                {
                    Tok t = toks[i];
                    if (IsUseDeclaration(toks, i)) { ParseUseTree(toks, i + 1, new List<string>(), imports, file); continue; }
                    if (t.Is("#"))
                    {
                        int k = i + 1;
                        if (k < n && toks[k].Is("!")) k++;
                        if (!(k < n && toks[k].Is("[") && match[k] > k)) continue;
                        int close = match[k];
                        ForEachMetaKey(toks, k, close, delegate (int key)
                        {
                            if (toks[key].Is("$"))
                            {
                                if (toks[key + 2].Is("="))
                                    findings.Add(new Finding(file, toks[key].Line, "[sources] attribute key $" + toks[key + 1].Text + " comes from a macro metavariable (it could become path)"));
                                return;
                            }
                            if (toks[key].Text != "path" || !toks[key + 1].Is("=")) return;
                            int value = key + 2;
                            bool literal = value < close && toks[value].Kind == TokKind.Str && (value + 1 == close || toks[value + 1].Is(",") || toks[value + 1].Is(")"));
                            if (literal) CheckModuleFile(file, dir, crateDir, toks[value], "#[path]", findings);
                            else findings.Add(new Finding(file, toks[key].Line, "[sources] #[path] value is not a string literal"));
                        });
                        continue;
                    }
                    if (t.IsIdent("include") && i + 2 < n && toks[i + 1].Is("!") && match[i + 2] > i + 2)
                    {
                        int open = i + 2, close = match[i + 2];
                        if (open + 2 == close && toks[open + 1].Kind == TokKind.Str) CheckModuleFile(file, dir, crateDir, toks[open + 1], "include!", findings);
                        else findings.Add(new Finding(file, t.Line, "[sources] include! argument is not a single string literal"));
                    }
                }
                foreach (var imp in imports)
                {
                    if (imp.Glob || imp.Path.Length != 2 || imp.Path[1] != "include") continue;
                    if (imp.Path[0] != "std" && imp.Path[0] != "core") continue;
                    if (imp.Name != "include")
                        findings.Add(new Finding(file, imp.Line, "[sources] imports " + Join(imp.Path) + " as " + imp.Name + "; include! is used only under its own name"));
                }
            }
            return Sorted(findings);
        }

        // Wire-field scan, two lists. names (policy/wire-fields.txt): a string literal whose
        // content is a listed name, or that contains it quoted ("name" or \"name\"). keys
        // (policy/wire-keys.txt): only the JSON key form, so the word itself stays free: a string
        // literal that contains "name" or \"name\" followed by a colon (white space and the
        // escapes \n, \r, \t between them allowed), or a string literal that is the name and is
        // followed by the token ':' (a key in a macro such as serde_json::json!). One finding per
        // literal; a name in both lists is checked as a names entry.
        public static List<Finding> WireFields(string file, string text, string[] names, string[] keys)
        {
            var findings = new List<Finding>();
            if (names.Length == 0 && keys.Length == 0) return findings;
            List<Tok> toks = RustLex.Tokenize(text);
            for (int i = 0; i < toks.Count; i++)
            {
                Tok t = toks[i];
                if (t.Kind != TokKind.Str) continue;
                string message = null;
                foreach (var name in names)
                {
                    if (t.Text == name || t.Text.Contains("\"" + name + "\"") || t.Text.Contains("\\\"" + name + "\\\""))
                    {
                        message = "wire field name \"" + name + "\" in a string literal outside crates/hbs_wire";
                        break;
                    }
                }
                if (message == null)
                {
                    bool colonNext = i + 1 < toks.Count && toks[i + 1].Is(":");
                    foreach (var key in keys)
                    {
                        if (HasJsonKey(t.Text, key))
                        {
                            message = "wire field name \"" + key + "\" as a JSON key in a string literal outside crates/hbs_wire";
                            break;
                        }
                        if (colonNext && t.Text == key)
                        {
                            message = "wire field name \"" + key + "\" as a JSON key (a string literal followed by ':') outside crates/hbs_wire";
                            break;
                        }
                    }
                }
                if (message != null) findings.Add(new Finding(file, t.Line, message));
            }
            return findings;
        }

        // Whether the literal content s holds "key" or \"key\" followed by a colon.
        static bool HasJsonKey(string s, string key)
        {
            foreach (string quoted in new[] { "\"" + key + "\"", "\\\"" + key + "\\\"" })
            {
                int at = s.IndexOf(quoted, StringComparison.Ordinal);
                while (at >= 0)
                {
                    int k = at + quoted.Length;
                    while (k < s.Length)
                    {
                        if (char.IsWhiteSpace(s[k])) { k++; continue; }
                        if (s[k] == '\\' && k + 1 < s.Length && (s[k + 1] == 'n' || s[k + 1] == 'r' || s[k + 1] == 't' || char.IsWhiteSpace(s[k + 1]))) { k += 2; continue; }
                        break;
                    }
                    if (k < s.Length && s[k] == ':') return true;
                    at = s.IndexOf(quoted, at + 1, StringComparison.Ordinal);
                }
            }
            return false;
        }

        const string FixtureModule = "fixtures";

        // Fixture-path scan (S1-C plan OD-24): a crate's fixture module is reached only from its
        // tests/ folder and from inside src/fixtures/; the caller passes every other .rs file of a
        // crate. Counted, wherever the path starts (another crate, crate, self, super, an alias,
        // a metavariable, a name a glob import brought in):
        //   - an import whose path has the segment fixtures (use hbs_plan::fixtures as f;
        //     use hbs_plan::{fixtures::{self}}; use super::fixtures::*;);
        //   - a path in code in which fixtures is a module: followed by `::` and a name
        //     (hbs_plan::fixtures::x, p::fixtures::x, $crate::fixtures::x, fixtures::x);
        //   - inside a macro's token tree, any path joined to fixtures by `::` (it may be a
        //     module path handed to the macro).
        // Not counted: the word alone (a variable, field or argument named fixtures, `mod
        // fixtures;`), and outside macros a path that ends at fixtures (an item of that name,
        // Self::fixtures()). The scan sees no macro expansion: a macro defined in src/fixtures/
        // and invoked elsewhere does not name the module (the feature-free build backs that).
        public static List<Finding> FixturePaths(string[] files, string[] texts)
        {
            var findings = new List<Finding>();
            const string why = " outside tests/ and src/fixtures/; fixture code serves tests only, product code must not reach it";
            for (int f = 0; f < files.Length; f++)
            {
                string file = files[f];
                List<Tok> toks = RustLex.Tokenize(texts[f]);
                int[] match = RustLex.MatchBrackets(toks);
                bool[] inMacro = MacroTokens(toks, match);
                int n = toks.Count;
                int i = 0;
                while (i < n)
                {
                    if (IsUseDeclaration(toks, i))
                    {
                        var imports = new List<Import>();
                        int j = ParseUseTree(toks, i + 1, new List<string>(), imports, file);
                        foreach (var imp in imports)
                        {
                            if (Array.IndexOf(imp.Path, FixtureModule) < 0) continue;
                            findings.Add(new Finding(file, imp.Line, "[fixtures] imports " + Join(imp.Path) + (imp.Glob ? "::*" : "") + why));
                        }
                        i = Math.Max(j, i + 1);
                        continue;
                    }
                    Tok t = toks[i];
                    bool joined = t.IsIdent(FixtureModule) && ((i > 0 && toks[i - 1].Is("::")) || (i + 1 < n && toks[i + 1].Is("::")));
                    bool module = joined && i + 2 < n && toks[i + 1].Is("::") && (toks[i + 2].Kind == TokKind.Ident || toks[i + 2].Is("$"));
                    if (!(module || (joined && inMacro[i]))) { i++; continue; }
                    // The whole path, for the message.
                    int start = i;
                    while (start >= 2 && toks[start - 1].Is("::") && toks[start - 2].Kind == TokKind.Ident) start -= 2;
                    string head = start >= 1 && toks[start - 1].Is("::") ? "::" : start >= 1 && toks[start - 1].Is("$") ? "$" : "";
                    int end = i;
                    while (end + 2 < n && toks[end + 1].Is("::") && toks[end + 2].Kind == TokKind.Ident) end += 2;
                    var segs = new List<string>();
                    for (int k = start; k <= end; k += 2) segs.Add(toks[k].Text);
                    findings.Add(new Finding(file, t.Line, "[fixtures] uses " + head + string.Join("::", segs.ToArray()) + why));
                    i = end + 1;
                }
            }
            return Sorted(findings);
        }

        // Test code of one crate for the proof-pack scan (tools/README.md, Scans). files[i] is
        // repository-relative with '/', texts[i] its content; roots are the crate's target source
        // files (lib, bins, tests, ...). A module item counts as test code when one of its outer
        // attributes is exactly #[cfg(test)], or #[cfg(all(..))] with `test` as one of its own
        // arguments (both compile only under test). Then:
        //   - an inline module (`mod tests { .. }`) is a test range of its file, in every file;
        //   - a file is test code as a whole (WholeFile) when the walk from the roots reaches it
        //     only through such declarations (`#[cfg(test)] mod cases;`, and every module
        //     declared below one), resolving `mod name;` as rustc does: name.rs or name/mod.rs
        //     beside a mod-rs file (a root, a mod.rs, a #[path] file), in a folder named after
        //     a non-mod-rs file, below the folders of enclosing inline modules, or the #[path]
        //     value (taken from the file's folder, or from the inline module's folder). A file
        //     that both forms or neither name is not reached from that declaration.
        // Nothing else is test code: a file no root reaches, a #[cfg(test)] function or impl,
        // #[cfg(any(test, ..))] or a module inside a macro's token tree. Letter case: an exact
        // path first, then the one file that differs only in letter case (Windows opens it).
        public static Dictionary<string, TestCode> TestModules(string[] files, string[] texts, string[] roots)
        {
            var result = new Dictionary<string, TestCode>(StringComparer.Ordinal);
            var exact = new Dictionary<string, int>(StringComparer.Ordinal);
            var folded = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase);
            var decls = new List<ModDecl>[files.Length];
            for (int f = 0; f < files.Length; f++)
            {
                exact[files[f]] = f;
                int other;
                folded[files[f]] = folded.TryGetValue(files[f], out other) ? -1 : f;
                var code = new TestCode { File = files[f] };
                decls[f] = new List<ModDecl>();
                ModuleItems(texts[f], code.Ranges, decls[f]);
                result[files[f]] = code;
            }
            Func<string, int> find = delegate (string path)
            {
                if (path == null) return -1;
                int at;
                if (exact.TryGetValue(path, out at)) return at;
                if (folded.TryGetValue(path, out at)) return at;
                return -1;
            };
            var product = new bool[files.Length];
            var test = new bool[files.Length];
            var seen = new HashSet<string>(StringComparer.Ordinal);
            // A visit: file, its module folder, the folder of a non-mod-rs file (or null), test.
            var queue = new Queue<object[]>();
            Action<int, string, string, bool> visit = delegate (int f, string dir, string relative, bool isTest)
            {
                if (f < 0) return;
                if (seen.Add(f + "|" + dir + "|" + relative + "|" + isTest)) queue.Enqueue(new object[] { f, dir, relative, isTest });
            };
            foreach (var root in roots) visit(find(root), DirOf(root), null, false);
            while (queue.Count > 0)
            {
                object[] v = queue.Dequeue();
                int f = (int)v[0];
                bool isTest = (bool)v[3];
                if (isTest) test[f] = true; else product[f] = true;
                foreach (var decl in decls[f])
                {
                    string dir = (string)v[1];
                    string relative = (string)v[2];
                    bool childTest = isTest || decl.Test;
                    foreach (var inline in decl.Chain)
                    {
                        dir = inline.PathAttr != null ? ResolveRelative(dir, inline.PathAttr) : ResolveRelative(dir, (relative == null ? "" : relative + "/") + inline.Name);
                        relative = null;
                        childTest = childTest || inline.Test;
                        if (dir == null) break;
                    }
                    if (dir == null) continue;
                    if (decl.PathAttr != null)
                    {
                        int target = find(ResolveRelative(dir, decl.PathAttr));
                        if (target >= 0) visit(target, DirOf(files[target]), null, childTest);
                        continue;
                    }
                    string prefix = relative == null ? "" : relative + "/";
                    int single = find(ResolveRelative(dir, prefix + decl.Name + ".rs"));
                    int nested = find(ResolveRelative(dir, prefix + decl.Name + "/mod.rs"));
                    if (single >= 0 && nested < 0) visit(single, DirOf(files[single]), decl.Name, childTest);
                    else if (nested >= 0 && single < 0) visit(nested, DirOf(files[nested]), null, childTest);
                }
            }
            for (int f = 0; f < files.Length; f++) result[files[f]].WholeFile = test[f] && !product[f];
            return result;
        }

        static string DirOf(string path)
        {
            if (path == null) return "";
            int slash = path.LastIndexOf('/');
            return slash < 0 ? "" : path.Substring(0, slash);
        }

        // The module items of one file: the test ranges of its inline modules, and every
        // out-of-line declaration (`mod name;`) with the inline modules around it.
        static void ModuleItems(string text, List<int[]> ranges, List<ModDecl> output)
        {
            List<Tok> toks = RustLex.Tokenize(text);
            int[] match = RustLex.MatchBrackets(toks);
            bool[] inMacro = MacroTokens(toks, match);
            ModuleItems(toks, match, inMacro, 0, toks.Count, new List<ModDecl>(), ranges, output);
        }

        static void ModuleItems(List<Tok> toks, int[] match, bool[] inMacro, int from, int to, List<ModDecl> chain, List<int[]> ranges, List<ModDecl> output)
        {
            for (int i = from; i < to; i++)
            {
                if (!toks[i].IsIdent("mod") || inMacro[i]) continue;
                if (i > 0 && (toks[i - 1].Is("::") || toks[i - 1].Is("."))) continue;
                if (i + 2 >= to || toks[i + 1].Kind != TokKind.Ident) continue;
                bool inline = toks[i + 2].Is("{") && match[i + 2] > i + 2 && match[i + 2] < to;
                if (!inline && !toks[i + 2].Is(";")) continue;
                var decl = new ModDecl { Name = toks[i + 1].Text, Chain = new List<ModDecl>(chain) };
                int start = i;
                // Visibility (pub, pub(..)), then the outer attributes, nearest first.
                int k = i - 1;
                if (k >= 0 && toks[k].Is(")") && match[k] > 0 && toks[match[k] - 1].IsIdent("pub")) k = match[k] - 2;
                else if (k >= 0 && toks[k].IsIdent("pub")) k--;
                while (k >= 1 && toks[k].Is("]") && match[k] > 0 && toks[match[k] - 1].Is("#"))
                {
                    int open = match[k];
                    if (IsCfgTest(toks, match, open, k)) decl.Test = true;
                    ForEachMetaKey(toks, open, k, delegate (int key)
                    {
                        if (toks[key].Text == "path" && toks[key + 1].Is("=") && key + 2 < k && toks[key + 2].Kind == TokKind.Str) decl.PathAttr = toks[key + 2].Text;
                    });
                    start = open - 1;
                    k = open - 2;
                }
                if (!inline)
                {
                    output.Add(decl);
                    i += 2;
                    continue;
                }
                int close = match[i + 2];
                if (decl.Test) ranges.Add(new[] { toks[start].Start, toks[close].End });
                var inner = new List<ModDecl>(chain);
                inner.Add(decl);
                ModuleItems(toks, match, inMacro, i + 3, close, inner, ranges, output);
                i = close;
            }
        }

        // Whether the attribute in toks[open] .. toks[close] (its brackets) is cfg(test), or
        // cfg(all(..)) with `test` as one of the arguments of all.
        static bool IsCfgTest(List<Tok> toks, int[] match, int open, int close)
        {
            int k = open + 1;
            if (!(k + 3 < close && toks[k].IsIdent("cfg") && toks[k + 1].Is("(") && match[k + 1] == close - 1)) return false;
            int inner = k + 2;
            if (toks[inner].IsIdent("test") && inner + 1 == close - 1) return true;
            if (!(toks[inner].IsIdent("all") && toks[inner + 1].Is("(") && match[inner + 1] == close - 2)) return false;
            int end = close - 2;
            int argStart = inner + 2;
            for (int a = argStart; a <= end; a++)
            {
                if (a < end && !toks[a].Is(",")) { if (match[a] > a) a = match[a]; continue; }
                if (a - argStart == 1 && toks[argStart].IsIdent("test")) return true;
                argStart = a + 1;
            }
            return false;
        }
    }
}
