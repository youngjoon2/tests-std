use super::{Denial, Permission};
use std::path::{Component, Path, Prefix};

pub(super) fn denial(permission: &Permission, workspace: &Path) -> Option<Denial> {
    if permission.kind.as_deref() == Some("execute") {
        return Some(Denial::Execute);
    }
    if let Some(paths) = &permission.locations
        && paths.iter().any(|path| !inside(Path::new(path), workspace))
    {
        return Some(Denial::OutsideWorkspace);
    }
    None
}

// Lexical scope filtering only: no file IO, canonicalization, symlink traversal
// or sandbox claim. T032 decision 4; ACP v1 security says permissions are advisory.
fn components(path: &Path) -> Option<Vec<String>> {
    if !path.is_absolute() {
        return None;
    }
    let mut result = Vec::new();
    for part in path.components() {
        match part {
            Component::Prefix(prefix) => match prefix.kind() {
                Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => {
                    result.push(format!("{}:", char::from(drive.to_ascii_uppercase())))
                }
                Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
                    result.push(format!("//{}/{}", server.to_str()?, share.to_str()?));
                }
                _ => return None,
            },
            Component::RootDir => result.push("/".into()),
            Component::CurDir => {}
            Component::ParentDir => {
                if result.last().is_none_or(|s| s == "/") {
                    return None;
                }
                result.pop();
            }
            Component::Normal(name) => {
                let name = name.to_str()?;
                if name.contains([':', '\0']) || name.ends_with(['.', ' ']) || device_name(name) {
                    return None;
                }
                result.push(name.into());
            }
        }
    }
    Some(result)
}
fn device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}
pub(super) fn inside(path: &Path, workspace: &Path) -> bool {
    match (components(path), components(workspace)) {
        (Some(path), Some(root)) => path.starts_with(&root),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(windows)]
    fn lexical_scope_is_component_based_and_fails_closed() {
        // T032 decision 4. No resolution/sandbox assurance (ACP session-setup 3.1).
        let root = Path::new(r"C:\fictional\workspace");
        for path in [
            r"C:\fictional\workspace\case.csv",
            r"C:\fictional\workspace\a\..\case.csv",
            r"\\?\C:\fictional\workspace\case.csv",
        ] {
            assert!(inside(Path::new(path), root), "{path}");
        }
        for path in [
            r"case.csv",
            r"C:case.csv",
            r"\case.csv",
            r"C:\fictional\workspace-other\case.csv",
            r"C:\fictional\workspace\..\outside.csv",
            r"C:\fictional\workspace\case.csv:stream",
            r"C:\fictional\workspace.\case.csv",
            r"\\.\C:\fictional\workspace\case.csv",
            r"C:\fictional\workspace\NUL",
            r"C:\fictional\workspace\sub\nul",
            r"C:\fictional\workspace\COM1",
            r"C:\fictional\workspace\CON.txt",
            r"C:\fictional\workspace\LPT¹.log",
        ] {
            assert!(!inside(Path::new(path), root), "{path}");
        }
    }
}
