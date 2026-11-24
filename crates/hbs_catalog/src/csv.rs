//! Declarative command spellings used to interchange test documents.
use std::collections::{BTreeMap, BTreeSet};

use hbs_schema::{Name, Tree, TreeKind, TreeTable, TypeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvKind {
    Wait,
    Action,
    Event,
    LevelEnd,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CsvRole {
    None,
    Fixed(Name),
    Parameter(Name),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvCommand {
    pub names: Vec<String>,
    pub kind: CsvKind,
    pub device: Option<TypeId>,
    pub member: Name,
    pub role: CsvRole,
    pub params: Vec<(String, Name)>,
}

pub type CsvMap = Result<Vec<CsvCommand>, String>;

pub fn decode_csv_map(tree: &Tree) -> CsvMap {
    let root = &tree.root;
    if !matches!(
        root.get("version").map(|e| &e.value.kind),
        Some(TreeKind::Integer(1))
    ) || root
        .entries
        .iter()
        .any(|e| !matches!(e.key.as_str(), "version" | "command"))
    {
        return Err("csv-map.toml: version or root key".into());
    }
    let Some(TreeKind::Array(entries)) = root.get("command").map(|e| &e.value.kind) else {
        return Err("csv-map.toml: command array".into());
    };
    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let TreeKind::Table(t) = &e.kind else {
                return Err(format!("csv-map.toml: command {}", i + 1));
            };
            declaration(t).map_err(|reason| format!("csv-map.toml: command {}: {reason}", i + 1))
        })
        .collect()
}

fn declaration(t: &TreeTable) -> Result<CsvCommand, &'static str> {
    if t.entries.iter().any(|e| {
        !matches!(
            e.key.as_str(),
            "names" | "kind" | "type" | "member" | "role" | "params" | "observe"
        )
    }) {
        return Err("unknown key");
    }
    let field = |s| t.get(s).map(|e| &e.value.kind);
    let string = |s| match field(s) {
        Some(TreeKind::Text(s)) => Some(s.as_str()),
        _ => None,
    };
    let Some(TreeKind::Array(items)) = field("names") else {
        return Err("names");
    };
    let names: Vec<_> = items
        .iter()
        .map(|v| match &v.kind {
            TreeKind::Text(s)
                if !s.trim().is_empty() && s.trim() == s && !s.contains(['\r', '\n']) =>
            {
                Ok(s.clone())
            }
            _ => Err("name"),
        })
        .collect::<Result<_, _>>()?;
    if names.is_empty() {
        return Err("empty names");
    }
    let member = string("member").and_then(Name::new).ok_or("member")?;
    let kind = match (string("kind"), string("observe")) {
        (Some("action"), None) => CsvKind::Action,
        (Some("wait"), None) => CsvKind::Wait,
        (Some("expect"), Some("event")) => CsvKind::Event,
        (Some("expect"), Some("level-end")) => CsvKind::LevelEnd,
        _ => return Err("kind / observe"),
    };
    let device = string("type")
        .map(|s| TypeId::parse(s).ok_or("type"))
        .transpose()?;
    let role = match string("role") {
        Some("none") => CsvRole::None,
        Some(s) if s.starts_with("fixed:") => {
            CsvRole::Fixed(Name::new(&s[6..]).ok_or("fixed role")?)
        }
        Some(s) if s.starts_with("param:") => {
            CsvRole::Parameter(Name::new(&s[6..]).ok_or("role parameter")?)
        }
        _ => return Err("role"),
    };
    if (kind == CsvKind::Wait) != (role == CsvRole::None)
        || (kind == CsvKind::Wait) != device.is_none()
    {
        return Err("inconsistent device or role");
    }
    let Some(TreeKind::Table(args)) = field("params") else {
        return Err("params");
    };
    let mut members = BTreeSet::new();
    let mut params = Vec::new();
    for e in &args.entries {
        if Name::new(&e.key).is_none() || matches!(&role,CsvRole::Parameter(n) if n.as_str()==e.key)
        {
            return Err("parameter key");
        }
        let TreeKind::Text(s) = &e.value.kind else {
            return Err("parameter target");
        };
        if !members.insert(s) {
            return Err("duplicate parameter target");
        }
        params.push((e.key.clone(), Name::new(s).ok_or("parameter target")?));
    }
    if kind == CsvKind::Wait
        && (member.as_str() != "wait" || params.len() != 1 || params[0].1.as_str() != "duration_ms")
    {
        return Err("wait parameters");
    }
    Ok(CsvCommand {
        names,
        kind,
        device,
        member,
        role,
        params,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CsvCommands {
    entries: Vec<CsvCommand>,
    aliases: BTreeMap<String, Vec<usize>>,
    errors: Vec<String>,
}
impl CsvCommands {
    pub(crate) fn from_maps<'a>(maps: impl Iterator<Item = (&'a CsvMap, &'a [TypeId])>) -> Self {
        let mut index = Self::default();
        for (map, provided) in maps {
            match map {
                Ok(entries) => {
                    for command in entries {
                        if command.names.is_empty()
                            || command
                                .device
                                .as_ref()
                                .is_some_and(|id| !provided.contains(id))
                        {
                            index.errors.push(format!(
                                "csv-map.toml: {} · missing provider or spelling",
                                command.member.as_str()
                            ));
                            continue;
                        }
                        for name in &command.names {
                            index
                                .aliases
                                .entry(name.to_lowercase())
                                .or_default()
                                .push(index.entries.len());
                        }
                        index.entries.push(command.clone());
                    }
                }
                Err(reason) => index.errors.push(reason.clone()),
            }
        }
        index
    }
    pub fn errors(&self) -> &[String] {
        &self.errors
    }
    pub fn entries(&self) -> &[CsvCommand] {
        &self.entries
    }
    pub fn named(&self, name: &str) -> Result<&CsvCommand, CsvLookup> {
        match self.aliases.get(&name.to_lowercase()).map(Vec::as_slice) {
            Some([i]) => Ok(&self.entries[*i]),
            None => Err(CsvLookup::Unresolved),
            _ => Err(CsvLookup::Conflict),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvLookup {
    Unresolved,
    Conflict,
}
