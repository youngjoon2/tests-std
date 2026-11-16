//! Lexical Windows containment only: no filesystem reads or canonicalization.
use crate::InspectPathProblem;
use std::path::Path;

#[derive(Debug)]
pub(crate) struct AbsolutePath {
    root: String,
    components: Vec<String>,
}

pub(crate) fn spelling(path: &Path) -> Result<&str, InspectPathProblem> {
    let value = path.to_str().ok_or(InspectPathProblem::NonUnicode)?;
    if value.is_empty() {
        return Err(InspectPathProblem::Empty);
    }
    Ok(value)
}

fn ordinary(component: &str) -> Result<String, InspectPathProblem> {
    // Reject Win32 spellings that can be interpreted differently from lexical
    // components. Do not silently trim them or rewrite the transmitted path.
    if component.ends_with(['.', ' '])
        || component
            .chars()
            .any(|c| c < ' ' || matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
    {
        return Err(InspectPathProblem::AmbiguousComponent);
    }
    let lower = component.to_ascii_lowercase();
    // Microsoft Naming Files, Paths, and Namespaces: reserved device names
    // also reserve extensions. Conservatively reject whitespace before a dot.
    let stem = lower.split('.').next().unwrap_or("").trim_end_matches(' ');
    let port = stem
        .strip_prefix("com")
        .or_else(|| stem.strip_prefix("lpt"));
    if matches!(stem, "con" | "prn" | "aux" | "nul")
        || port.is_some_and(|n| {
            matches!(
                n,
                "1" | "2"
                    | "3"
                    | "4"
                    | "5"
                    | "6"
                    | "7"
                    | "8"
                    | "9"
                    | "\u{b9}"
                    | "\u{b2}"
                    | "\u{b3}"
            )
        })
    {
        return Err(InspectPathProblem::DevicePath);
    }
    Ok(lower)
}

pub(crate) fn absolute(path: &Path) -> Result<AbsolutePath, InspectPathProblem> {
    let text = spelling(path)?.replace('\\', "/");
    let bytes = text.as_bytes();
    let (root, rest) = if text.starts_with("//?/") || text.starts_with("//./") {
        return Err(InspectPathProblem::DevicePath);
    } else if let Some(unc) = text.strip_prefix("//") {
        let mut parts = unc.splitn(3, '/');
        let server = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or(InspectPathProblem::Relative)?;
        let share = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or(InspectPathProblem::Relative)?;
        (
            format!("//{}/{}", ordinary(server)?, ordinary(share)?),
            parts.next().unwrap_or(""),
        )
    } else if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && &bytes[1..3] == b":/" {
        (text[..2].to_ascii_lowercase(), &text[3..])
    } else {
        return Err(InspectPathProblem::Relative);
    };
    let mut components = Vec::new();
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if components.pop().is_none() {
                    return Err(InspectPathProblem::EscapesRoot);
                }
            }
            _ => components.push(ordinary(part)?),
        }
    }
    Ok(AbsolutePath { root, components })
}

pub(crate) fn contained(workspace: &Path, path: &Path) -> Result<(), InspectPathProblem> {
    let base = absolute(workspace)?;
    let candidate = absolute(path)?;
    if candidate.root != base.root || !candidate.components.starts_with(&base.components) {
        return Err(InspectPathProblem::OutsideWorkspace);
    }
    if candidate.components.len() == base.components.len() {
        return Err(InspectPathProblem::WorkspaceItself);
    }
    Ok(())
}
