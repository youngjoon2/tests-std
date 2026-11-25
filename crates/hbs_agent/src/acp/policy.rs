use super::{Denial, Permission, ToolKind};
use std::collections::BTreeMap;
use std::path::{Component, Path, Prefix};

/// Security-relevant fields of one tool call. Absent fields retain their previous
/// values. An explicitly empty list replaces the earlier list.
#[derive(Default, Clone)]
pub(super) struct Scope {
    pub kind: Option<String>,
    pub title: Option<String>,
    pub locations: Option<Vec<String>>,
}
impl Scope {
    fn update(&mut self, delta: Self) {
        if delta.kind.is_some() {
            self.kind = delta.kind;
        }
        if delta.title.is_some() {
            self.title = delta.title;
        }
        if delta.locations.is_some() {
            self.locations = delta.locations;
        }
    }
}
/// The cache dies with the turn. Losing a call's location must never permit it.
#[derive(Default)]
pub(super) struct TurnScopes {
    calls: BTreeMap<String, Scope>,
    unavailable: bool,
}
impl TurnScopes {
    pub fn remember(&mut self, delta: Result<(String, Scope), super::Invalid>) {
        const CALL_LIMIT: usize = 128;
        if self.unavailable {
            return;
        }
        let Ok((id, delta)) = delta else {
            self.unavailable = true;
            return;
        };
        if self.calls.len() >= CALL_LIMIT && !self.calls.contains_key(&id) {
            self.unavailable = true;
            self.calls.clear();
            return;
        }
        self.calls.entry(id).or_default().update(delta);
    }
    pub fn permission(&mut self, p: &mut Permission) -> Option<Denial> {
        self.remember(Ok((
            p.tool_call_id.clone(),
            Scope {
                kind: p.kind.take(),
                title: p.title.take(),
                locations: p.locations.take(),
            },
        )));
        let Some(known) = self
            .calls
            .get(&p.tool_call_id)
            .filter(|_| !self.unavailable)
        else {
            return Some(Denial::ScopeUnavailable);
        };
        p.kind.clone_from(&known.kind);
        p.title.clone_from(&known.title);
        p.locations.clone_from(&known.locations);
        None
    }
    pub fn current_denial(&self, id: &str, workspace: &Path) -> Option<Denial> {
        match self.calls.get(id).filter(|_| !self.unavailable) {
            Some(s) => denied(s.kind.as_deref(), s.locations.as_deref(), workspace),
            None => Some(Denial::ScopeUnavailable),
        }
    }
}
pub(super) fn denial(permission: &Permission, workspace: &Path) -> Option<Denial> {
    denied(
        permission.kind.as_deref(),
        permission.locations.as_deref(),
        workspace,
    )
}
fn denied(kind: Option<&str>, locations: Option<&[String]>, workspace: &Path) -> Option<Denial> {
    let kind = match kind.map(ToolKind::parse) {
        Some(ToolKind::Execute) => return Some(Denial::Execute),
        None | Some(ToolKind::Unknown(_)) => return Some(Denial::UnknownKind),
        Some(kind) => kind,
    };
    if locations.is_some_and(|p| p.iter().any(|path| !inside(Path::new(path), workspace))) {
        return Some(Denial::OutsideWorkspace);
    }
    // A tool that changes files must say where (FR-FNB-29): without a location nothing shows
    // that it stays in the copy folder, so it is not offered.
    if matches!(kind, ToolKind::Edit | ToolKind::Delete | ToolKind::Move)
        && locations.is_none_or(<[String]>::is_empty)
    {
        return Some(Denial::NoLocation);
    }
    None
}

// Lexical scope filtering only: no file IO, canonicalization, symlink traversal
// or sandbox claim. ACP v1 security says permissions are advisory.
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
        // No resolution/sandbox assurance (ACP session-setup 3.1).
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
