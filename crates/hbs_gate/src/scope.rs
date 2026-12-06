//! The scope file of a package (tools\README.md, "Scope file"): UTF-8 text, one entry per line,
//! `#` starts a comment. The entries are `base <40-hex>` (exactly one), `path <glob>`,
//! `protected <exact path of the protected set>` and `crate <name>`; at least one `path` or
//! `protected` entry. Every error is listed, each with its line, as tools\gate.ps1 words it.

/// A scope file without errors. A `path` glob that ends in `/` is stored with `**` after it.
#[derive(Debug, PartialEq, Eq)]
pub struct Scope {
    pub base: String,
    pub paths: Vec<String>,
    pub protected: Vec<String>,
    pub crates: Vec<String>,
}

/// Why a scope file is refused.
#[derive(Debug, PartialEq, Eq)]
pub enum ScopeError {
    /// The bytes are not UTF-8.
    NotUtf8,
    /// The entries' errors, in line order, then those of the whole file.
    Entries(Vec<String>),
}

/// The protected set (tools\README.md, "Scope file"), matched without letter case.
const PROTECTED: [&str; 15] = [
    "**/Cargo.toml",
    "Cargo.lock",
    "deny.toml",
    "rust-toolchain.toml",
    "rustfmt.toml",
    "**/clippy.toml",
    ".cargo/**",
    "tools/**",
    "ops/**",
    "AGENTS.md",
    "CLAUDE.md",
    ".gitattributes",
    "docs/process/**",
    "docs/design/**",
    "docs/adr/**",
];

/// Parses the bytes of a scope file.
pub fn parse(bytes: &[u8]) -> Result<Scope, ScopeError> {
    let text = std::str::from_utf8(bytes).map_err(|_| ScopeError::NotUtf8)?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let mut base: Option<String> = None;
    let mut paths = Vec::new();
    let mut protected = Vec::new();
    let mut crates = Vec::new();
    let mut errors = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (index, raw) in text.split('\n').enumerate() {
        let line = raw.trim_end_matches('\r');
        let line = match line.find('#') {
            Some(hash) => &line[..hash],
            None => line,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let at = format!("scope line {}", index + 1);
        let parts: Vec<&str> = line.split_whitespace().collect();
        let [keyword, value] = parts[..] else {
            errors.push(format!("{at}: expected '<keyword> <value>', got '{line}'"));
            continue;
        };
        let key = format!("{keyword} {value}");
        if !seen.insert(key.clone()) {
            errors.push(format!("{at}: duplicate entry '{key}'"));
            continue;
        }
        match keyword {
            "base" => {
                if !is_commit_id(value) {
                    errors.push(format!(
                        "{at}: base must be a full 40-digit lowercase commit id, got '{value}'"
                    ));
                } else if base.is_some() {
                    errors.push(format!("{at}: more than one base entry"));
                } else {
                    base = Some(value.to_string());
                }
            }
            "path" => match glob_problem(value) {
                Some(problem) => errors.push(format!("{at}: path '{value}': {problem}")),
                None if value.ends_with('/') => paths.push(format!("{value}**")),
                None => paths.push(value.to_string()),
            },
            "protected" => {
                if value.contains(['*', '?']) {
                    errors.push(format!(
                        "{at}: protected '{value}' must be an exact path, not a glob"
                    ));
                } else if let Some(problem) = glob_problem(value) {
                    errors.push(format!("{at}: protected '{value}': {problem}"));
                } else if value.ends_with('/') {
                    errors.push(format!("{at}: protected '{value}' must name a file"));
                } else if !is_protected(value) {
                    errors.push(format!(
                        "{at}: '{value}' is not in the protected set; use a 'path' entry"
                    ));
                } else {
                    protected.push(value.to_string());
                }
            }
            "crate" => {
                if value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                {
                    crates.push(value.to_string());
                } else {
                    errors.push(format!("{at}: invalid crate name '{value}'"));
                }
            }
            _ => errors.push(format!(
                "{at}: unknown keyword '{keyword}'; expected base, path, protected or crate"
            )),
        }
    }
    if base.is_none() {
        errors.push(
            "scope has no base entry; exactly one \"base <40-hex commit>\" is required".to_string(),
        );
    }
    if paths.is_empty() && protected.is_empty() {
        errors.push("scope authorizes no paths (no path or protected entry)".to_string());
    }
    match base {
        Some(base) if errors.is_empty() => Ok(Scope {
            base,
            paths,
            protected,
            crates,
        }),
        _ => Err(ScopeError::Entries(errors)),
    }
}

/// A full commit id: 40 lowercase hexadecimal digits.
fn is_commit_id(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// What is wrong with a scope glob or path, if anything.
fn glob_problem(value: &str) -> Option<&'static str> {
    if value.contains('\\') {
        return Some("use forward slashes");
    }
    if value.starts_with('/') {
        return Some("must be repository-relative (no leading slash)");
    }
    if value.contains(':') {
        return Some("must be repository-relative (no drive or colon)");
    }
    if value
        .chars()
        .any(|c| c <= ' ' || matches!(c, '[' | ']' | '{' | '}'))
    {
        return Some("contains whitespace, brackets or braces");
    }
    if value.contains("//") {
        return Some("contains an empty segment");
    }
    if value.contains("***") {
        return Some("contains '***'");
    }
    if value
        .trim_end_matches('/')
        .split('/')
        .any(|segment| segment == "." || segment == "..")
    {
        return Some("contains a '.' or '..' segment");
    }
    None
}

/// Whether `path` is in the protected set, compared without letter case.
pub fn is_protected(path: &str) -> bool {
    let path: Vec<char> = path.chars().flat_map(char::to_lowercase).collect();
    PROTECTED.iter().any(|pattern| {
        let pattern: Vec<char> = pattern.chars().flat_map(char::to_lowercase).collect();
        glob_matches(&pattern, &path)
    })
}

/// Whether the glob `pattern` matches all of `path`: `*` is any characters inside one segment,
/// `**/` any number of whole segments, `**` elsewhere any characters, `?` one character other
/// than `/`; every other character stands for itself.
pub fn glob_matches(pattern: &[char], path: &[char]) -> bool {
    match pattern {
        [] => path.is_empty(),
        ['*', '*', '/', rest @ ..] => {
            glob_matches(rest, path)
                || path
                    .iter()
                    .enumerate()
                    .any(|(i, c)| *c == '/' && glob_matches(rest, &path[i + 1..]))
        }
        ['*', '*', rest @ ..] => (0..=path.len()).any(|i| glob_matches(rest, &path[i..])),
        ['*', rest @ ..] => {
            let segment = path.iter().position(|c| *c == '/').unwrap_or(path.len());
            (0..=segment).any(|i| glob_matches(rest, &path[i..]))
        }
        ['?', rest @ ..] => match path {
            [first, tail @ ..] if *first != '/' => glob_matches(rest, tail),
            _ => false,
        },
        [literal, rest @ ..] => match path {
            [first, tail @ ..] if first == literal => glob_matches(rest, tail),
            _ => false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

    fn errors(text: &str) -> Vec<String> {
        match parse(text.as_bytes()) {
            Err(ScopeError::Entries(errors)) => errors,
            other => panic!("expected entry errors, got {other:?}"),
        }
    }

    #[test]
    fn the_example_of_the_readme() {
        let text = format!(
            "# Package S1-1 (hbs_text)\nbase {BASE}\npath crates/hbs_text/**\n\
             path docs/interfaces/hbs_text.md\nprotected crates/hbs_text/Cargo.toml\n\
             crate hbs_schema\n"
        );
        assert_eq!(
            parse(text.as_bytes()),
            Ok(Scope {
                base: BASE.to_string(),
                paths: vec![
                    "crates/hbs_text/**".to_string(),
                    "docs/interfaces/hbs_text.md".to_string()
                ],
                protected: vec!["crates/hbs_text/Cargo.toml".to_string()],
                crates: vec!["hbs_schema".to_string()],
            })
        );
    }

    #[test]
    fn a_byte_order_mark_crlf_comments_and_a_folder_glob() {
        let text = format!("\u{FEFF}base {BASE} # the base\r\n  path docs/  \r\n\r\n#\r\n");
        assert_eq!(
            parse(text.as_bytes()).map(|scope| scope.paths),
            Ok(vec!["docs/**".to_string()])
        );
    }

    #[test]
    fn bytes_that_are_not_utf8() {
        assert_eq!(parse(b"base \xff\n"), Err(ScopeError::NotUtf8));
    }

    #[test]
    fn every_entry_error_with_its_line() {
        let text = format!(
            "base {BASE}\npath a b\nbass x\npath a\\b\npath /a\npath c:x\npath a{{b\n\
             path a//b\npath a/***\npath a/../b\npath ./a\nprotected tools/*.ps1\n\
             protected tools/\nprotected crates/hbs_text/src/lib.rs\nprotected ops/./x\n\
             crate hbs text\ncrate hbs.text\npath docs/**\npath docs/**\n\
             base {}\nbase 0123\nbase {BASE}x\n",
            BASE.replace('0', "1")
        );
        assert_eq!(
            errors(&text),
            [
                "scope line 2: expected '<keyword> <value>', got 'path a b'",
                "scope line 3: unknown keyword 'bass'; expected base, path, protected or crate",
                "scope line 4: path 'a\\b': use forward slashes",
                "scope line 5: path '/a': must be repository-relative (no leading slash)",
                "scope line 6: path 'c:x': must be repository-relative (no drive or colon)",
                "scope line 7: path 'a{b': contains whitespace, brackets or braces",
                "scope line 8: path 'a//b': contains an empty segment",
                "scope line 9: path 'a/***': contains '***'",
                "scope line 10: path 'a/../b': contains a '.' or '..' segment",
                "scope line 11: path './a': contains a '.' or '..' segment",
                "scope line 12: protected 'tools/*.ps1' must be an exact path, not a glob",
                "scope line 13: protected 'tools/' must name a file",
                "scope line 14: 'crates/hbs_text/src/lib.rs' is not in the protected set; use a 'path' entry",
                "scope line 15: protected 'ops/./x': contains a '.' or '..' segment",
                "scope line 16: expected '<keyword> <value>', got 'crate hbs text'",
                "scope line 17: invalid crate name 'hbs.text'",
                "scope line 19: duplicate entry 'path docs/**'",
                "scope line 20: more than one base entry",
                "scope line 21: base must be a full 40-digit lowercase commit id, got '0123'",
                format!(
                    "scope line 22: base must be a full 40-digit lowercase commit id, got '{BASE}x'"
                )
                .as_str(),
            ]
        );
    }

    #[test]
    fn an_uppercase_base_is_refused() {
        let upper = BASE.to_uppercase();
        assert_eq!(
            errors(&format!("base {upper}\npath a\n")),
            [
                format!(
                    "scope line 1: base must be a full 40-digit lowercase commit id, got '{upper}'"
                ),
                "scope has no base entry; exactly one \"base <40-hex commit>\" is required"
                    .to_string(),
            ]
        );
    }

    #[test]
    fn no_base_and_no_paths() {
        assert_eq!(
            errors("crate hbs_text\n"),
            [
                "scope has no base entry; exactly one \"base <40-hex commit>\" is required",
                "scope authorizes no paths (no path or protected entry)",
            ]
        );
    }

    #[test]
    fn a_protected_entry_alone_authorizes_paths() {
        let text = format!("base {BASE}\nprotected Cargo.lock\n");
        assert_eq!(
            parse(text.as_bytes()).map(|scope| scope.protected),
            Ok(vec!["Cargo.lock".to_string()])
        );
    }

    #[test]
    fn the_protected_set_without_letter_case() {
        for path in [
            "Cargo.toml",
            "crates/hbs_gate/Cargo.toml",
            "CARGO.LOCK",
            "crates/hbs_rpc/Clippy.toml",
            ".cargo/config.toml",
            "tools/gate.cmd",
            "tools/policy/layers.json",
            "Ops/env.cmd",
            "AGENTS.md",
            "docs/adr/0069-native-gate-for-allsigned-pcs.md",
            "docs/Design/11-modules.md",
            ".gitattributes",
        ] {
            assert!(is_protected(path), "{path} must be protected");
        }
        for path in [
            "crates/hbs_gate/src/main.rs",
            "Cargo.toml.bak",
            "docs/architecture/dependencies.md",
            "docs/adrs/x.md",
            "xtools/gate.cmd",
            "README.md",
            "vendor/x-1.0.0/Cargo.toml.orig",
        ] {
            assert!(!is_protected(path), "{path} must not be protected");
        }
    }

    #[test]
    fn globs_by_their_rules() {
        let check = |pattern: &str, path: &str| {
            let pattern: Vec<char> = pattern.chars().collect();
            let path: Vec<char> = path.chars().collect();
            glob_matches(&pattern, &path)
        };
        assert!(check("a/*.rs", "a/b.rs"));
        assert!(!check("a/*.rs", "a/b/c.rs"));
        assert!(check("a/**/c.rs", "a/c.rs"));
        assert!(check("a/**/c.rs", "a/b/x/c.rs"));
        assert!(!check("a/**/c.rs", "a/bc.rs"));
        assert!(check("a/**", "a/b/c"));
        assert!(check("a/b?", "a/bc"));
        assert!(!check("a?b", "a/b"));
        assert!(!check("a", "ab"));
    }
}
