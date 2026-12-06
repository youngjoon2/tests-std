//! The machine check that views and the shell write no spacing or height value of their own
//! (package UXR-VIS, review A section 3). Each of those crates runs it on its own sources from a
//! unit test, so the core gate runs it whenever one of its files changes.
//!
//! In the non-test code of a crate (test files, `tests/` and `fixtures/` folders and
//! `#[cfg(test)]` items are skipped) it finds:
//! - a call of `scaled_px(..)` or `rem_pixels(..)` whose argument is not one named constant of the
//!   crate's exception list: spacing and heights come from the kit's named steps
//!   (`UiMetrics::spacing`, `height`, `icon`), a dimension that is no spacing (a column width,
//!   a dialog width) is a named constant the crate lists with its reason;
//! - `px(..)` or `rems(..)` of a number other than zero, or of a constant's name that the
//!   exception list does not hold;
//! - gpui's numbered style helpers (`.p_2()`, `.gap_1()`, `.h_6()`, ...) other than `_0`.
//!
//! A name of the exception list that the sources never use is a finding too, so the list keeps
//! only what the code needs.

use std::path::Path;

/// One place the check refuses: the file relative to the crate, the line, and the words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub text: String,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.text)
    }
}

/// Numbered gpui style helpers: `.<name>_<step>()`.
const HELPERS: &[&str] = &[
    "p", "px", "py", "pt", "pb", "pl", "pr", "m", "mx", "my", "mt", "mb", "ml", "mr", "gap",
    "gap_x", "gap_y", "h", "w", "size", "min_h", "min_w", "max_h", "max_w", "top", "bottom",
    "left", "right", "inset",
];

/// Checks every `.rs` file under `crate_dir/src`. `allowed` are the crate's named dimension
/// constants that may be the argument of `scaled_px` or `rem_pixels`.
pub fn dimension_literals(crate_dir: &Path, allowed: &[&str]) -> Result<Vec<Finding>, String> {
    let src = crate_dir.join("src");
    let mut files = Vec::new();
    collect(&src, &mut files)?;
    files.sort();
    let mut findings = Vec::new();
    let mut used = vec![false; allowed.len()];
    for file in files {
        let relative = file
            .strip_prefix(crate_dir)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        if is_test_file(&relative) {
            continue;
        }
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{relative}: {e}"))?;
        for (line, words) in findings_in(&text, allowed, &mut used) {
            findings.push(Finding {
                file: relative.clone(),
                line,
                text: words,
            });
        }
    }
    for (name, used) in allowed.iter().zip(used) {
        if !used {
            findings.push(Finding {
                file: "src".into(),
                line: 0,
                text: format!("exception `{name}` is not used"),
            });
        }
    }
    Ok(findings)
}

/// [`dimension_literals`] for a crate's unit test: `Err` lists every finding, one per line.
/// `crate_dir` is the crate's `CARGO_MANIFEST_DIR`.
pub fn check_crate(crate_dir: &str, allowed: &[&str]) -> Result<(), String> {
    let findings = dimension_literals(Path::new(crate_dir), allowed)?;
    if findings.is_empty() {
        Ok(())
    } else {
        Err(findings
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(
                "
",
            ))
    }
}

fn collect(dir: &Path, files: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn is_test_file(relative: &str) -> bool {
    let name = relative.rsplit('/').next().unwrap_or(relative);
    name == "tests.rs"
        || name.ends_with("_tests.rs")
        || name == "fixtures.rs"
        || relative.contains("/tests/")
        || relative.contains("/fixtures/")
}

/// The findings of one file's text: line numbers from 1 and the offending words. `used` marks the
/// names of `allowed` that an argument named.
pub fn findings_in(text: &str, allowed: &[&str], used: &mut [bool]) -> Vec<(usize, String)> {
    let mut findings = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut index = 0;
    while index < lines.len() {
        let code = strip_comment(lines[index]);
        if let Some(rest) = code.trim_start().strip_prefix("#[cfg(test)]") {
            index = skip_item(
                &lines,
                if rest.trim().is_empty() {
                    index + 1
                } else {
                    index
                },
            );
            continue;
        }
        for (call, argument) in calls(code, &["scaled_px", "rem_pixels"]) {
            let argument = argument.trim();
            match allowed.iter().position(|name| *name == argument) {
                Some(position) => used[position] = true,
                None => findings.push((index + 1, format!("{call}({argument})"))),
            }
        }
        for (call, argument) in calls(code, &["px", "rems", "rem"]) {
            let argument = argument.trim();
            if is_number(argument) && !is_zero(argument) {
                findings.push((index + 1, format!("{call}({argument})")));
            } else if is_constant(argument) {
                match allowed.iter().position(|name| *name == argument) {
                    Some(position) => used[position] = true,
                    None => findings.push((index + 1, format!("{call}({argument})"))),
                }
            }
        }
        for helper in helpers(code) {
            findings.push((index + 1, helper));
        }
        index += 1;
    }
    findings
}

fn strip_comment(line: &str) -> &str {
    match line.find("//") {
        Some(at) => &line[..at],
        None => line,
    }
}

/// The index of the first line after the item that starts at `start` (an attribute's item):
/// a `;`-ended line, or the lines up to the brace that closes the item's first `{`.
fn skip_item(lines: &[&str], start: usize) -> usize {
    let mut depth = 0usize;
    let mut opened = false;
    let mut index = start;
    while index < lines.len() {
        let code = strip_comment(lines[index]);
        for c in code.chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        index += 1;
        if opened && depth == 0 {
            return index;
        }
        if !opened && code.trim_end().ends_with(';') {
            return index;
        }
    }
    index
}

/// Each call `name(argument)` on the line for the given names, the name standing alone (not the
/// end of a longer identifier). The argument runs to the matching parenthesis on the line.
fn calls<'a>(code: &'a str, names: &[&'static str]) -> Vec<(&'static str, &'a str)> {
    let bytes = code.as_bytes();
    let mut found = Vec::new();
    for &name in names {
        let pattern = format!("{name}(");
        let mut from = 0;
        while let Some(at) = code[from..].find(&pattern) {
            let start = from + at;
            from = start + pattern.len();
            let alone = start == 0 || {
                let before = bytes[start - 1];
                !(before.is_ascii_alphanumeric() || before == b'_')
            };
            if !alone {
                continue;
            }
            let open = start + name.len();
            if let Some(close) = matching(code, open) {
                found.push((name, &code[open + 1..close]));
            }
        }
    }
    found
}

fn matching(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, c) in code[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn is_number(argument: &str) -> bool {
    let digits = argument.strip_prefix('-').unwrap_or(argument);
    let digits = digits.strip_suffix("f32").unwrap_or(digits);
    !digits.is_empty()
        && digits.chars().any(|c| c.is_ascii_digit())
        && digits
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '_')
}

/// A constant's name (`SCREAMING_CASE`): a dimension of the crate's own, so it must be listed.
fn is_constant(argument: &str) -> bool {
    argument.starts_with(|c: char| c.is_ascii_uppercase())
        && argument
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn is_zero(argument: &str) -> bool {
    argument
        .trim_start_matches('-')
        .trim_end_matches("f32")
        .chars()
        .all(|c| c == '0' || c == '.' || c == '_')
}

fn helpers(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    for &name in HELPERS {
        let pattern = format!(".{name}_");
        let mut from = 0;
        while let Some(at) = code[from..].find(&pattern) {
            let start = from + at;
            from = start + pattern.len();
            let rest = &code[from..];
            let Some(close) = rest.find("()") else {
                continue;
            };
            let step = &rest[..close];
            let numbered = step == "px"
                || (!step.is_empty()
                    && step.chars().all(|c| c.is_ascii_digit() || c == 'p')
                    && step.starts_with(|c: char| c.is_ascii_digit()));
            if numbered && step != "0" {
                found.push(format!(".{name}_{step}()"));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str, allowed: &[&str]) -> Vec<(usize, String)> {
        let mut used = vec![false; allowed.len()];
        findings_in(text, allowed, &mut used)
    }

    /// Catches a checker that lets a numbered dimension through, or one that refuses a named
    /// step, a zero, a border helper or test code.
    #[test]
    fn literal_dimensions_are_found_and_names_pass() {
        let text = "fn a(m: M) {\n\
            div().px(m.scaled_px(10.)).gap(m.gap(Space::Gap))\n\
            .h(px(m.rem_pixels(1.9))).w(px(0.)).mt(px(2.))\n\
            .p_2().gap_1().min_w_0().border_1().size_full().h_px()\n\
            .w(m.scaled_px(HISTORY_WIDTH)) // .p_3() in a comment\n\
            }\n\
            #[cfg(test)]\n\
            mod tests {\n\
                fn b() { div().px(px(720.)).p_3(); }\n\
            }\n";
        let found = check(text, &["HISTORY_WIDTH"]);
        assert_eq!(
            found,
            vec![
                (2, "scaled_px(10.)".to_owned()),
                (3, "rem_pixels(1.9)".to_owned()),
                (3, "px(2.)".to_owned()),
                (4, ".p_2()".to_owned()),
                (4, ".gap_1()".to_owned()),
                (4, ".h_px()".to_owned()),
            ]
        );
        assert_eq!(check("x.w(m.scaled_px(OTHER))", &[]).len(), 1);
        assert_eq!(check("x.w(px(WIDTH)).h(px(height))", &[]).len(), 1);
        assert!(check("x.w(px(WIDTH))", &["WIDTH"]).is_empty());
    }
}
