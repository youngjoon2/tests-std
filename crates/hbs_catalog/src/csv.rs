//! Declarative command spellings used to interchange test documents.
use std::collections::{BTreeMap, BTreeSet};

use hbs_schema::language::{Language, LocalizedText};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity, Tree, TreeKind, TreeTable,
    TypeId,
};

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
    pub range: hbs_text::ByteRange,
    pub names: Vec<String>,
    pub kind: CsvKind,
    pub device: Option<TypeId>,
    pub member: Name,
    pub role: CsvRole,
    pub omit: BTreeSet<String>,
    pub params: Vec<(String, Name)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvMapFile {
    pub declarations: CsvMap,
    pub text: String,
}

pub type CsvMap = Result<Vec<CsvCommand>, Box<Diagnostic>>;

pub fn csv_diagnostic(range: hbs_text::ByteRange, text: LocalizedText) -> Box<Diagnostic> {
    Box::new(Diagnostic {
        range,
        severity: Severity::Error,
        layer: Layer::Binding,
        kind: DiagnosticKind("csv-map"),
        data: DiagnosticData::None,
        message: text.english,
        translation: Some((Language::Korean, text.korean.into())),
    })
}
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
        return Err(csv_diagnostic(
            root.range,
            hbs_schema::human_text!(
                "Expected version 1 and known root keys",
                "판 1과 선언된 최상위 키가 필요함"
            ),
        ));
    }
    let Some(TreeKind::Array(entries)) = root.get("command").map(|e| &e.value.kind) else {
        return Err(csv_diagnostic(
            root.range,
            hbs_schema::human_text!("Expected command array", "command 배열 필요"),
        ));
    };
    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let TreeKind::Table(t) = &e.kind else {
                return Err(csv_diagnostic(
                    e.range,
                    hbs_schema::human_text!(
                        "Expected command table {}",
                        "command {}에 표 필요",
                        i + 1
                    ),
                ));
            };
            declaration(t, e.range).map_err(|reason| {
                let key = match reason {
                    "kind / type / role" | "params / role" => "role",
                    "names[]" | "names = []" => "names",
                    "params (1:1)" => "params",
                    "wait / duration_ms" => "member",
                    "kind / observe" => "kind",
                    "omit / params" => "omit",
                    other => other,
                };
                csv_diagnostic(
                    t.get(key).map_or(e.range, |entry| entry.value.range),
                    hbs_schema::human_text!(
                        "Invalid command {} · {}",
                        "명령 {}의 잘못된 선언 · {}",
                        i + 1,
                        reason
                    ),
                )
            })
        })
        .collect()
}

fn declaration(t: &TreeTable, range: hbs_text::ByteRange) -> Result<CsvCommand, &'static str> {
    if t.entries.iter().any(|e| {
        !matches!(
            e.key.as_str(),
            "names" | "kind" | "type" | "member" | "role" | "params" | "observe" | "omit"
        )
    }) {
        return Err("[[command]]");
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
            _ => Err("names[]"),
        })
        .collect::<Result<_, _>>()?;
    if names.is_empty() {
        return Err("names = []");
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
        Some(s) if s.starts_with("fixed:") => CsvRole::Fixed(Name::new(&s[6..]).ok_or("fixed:")?),
        Some(s) if s.starts_with("param:") => {
            CsvRole::Parameter(Name::new(&s[6..]).ok_or("param:")?)
        }
        _ => return Err("role"),
    };
    if (kind == CsvKind::Wait) != (role == CsvRole::None)
        || (kind == CsvKind::Wait) != device.is_none()
    {
        return Err("kind / type / role");
    }
    let Some(TreeKind::Table(args)) = field("params") else {
        return Err("params");
    };
    let mut members = BTreeSet::new();
    let mut params = Vec::new();
    for e in &args.entries {
        if Name::new(&e.key).is_none() || matches!(&role,CsvRole::Parameter(n) if n.as_str()==e.key)
        {
            return Err("params / role");
        }
        let TreeKind::Text(s) = &e.value.kind else {
            return Err("params");
        };
        if !members.insert(s) {
            return Err("params (1:1)");
        }
        params.push((e.key.clone(), Name::new(s).ok_or("params")?));
    }
    if kind == CsvKind::Wait
        && (member.as_str() != "wait" || params.len() != 1 || params[0].1.as_str() != "duration_ms")
    {
        return Err("wait / duration_ms");
    }
    let mut omit = BTreeSet::new();
    if let Some(value) = field("omit") {
        let TreeKind::Array(keys) = value else {
            return Err("omit");
        };
        for k in keys {
            let TreeKind::Text(key) = &k.kind else {
                return Err("omit");
            };
            if kind == CsvKind::Wait
                || !params.iter().any(|(csv, _)| csv == key)
                || !omit.insert(key.clone())
            {
                return Err("omit / params");
            }
        }
    }
    Ok(CsvCommand {
        range,
        names,
        omit,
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
    errors: Vec<LocalizedText>,
}
impl CsvCommands {
    pub(crate) fn from_maps<'a>(
        maps: impl Iterator<Item = (&'a crate::PackPart, &'a [TypeId])>,
        problems: &mut Vec<crate::RegistryProblem>,
    ) -> Self {
        let mut index = Self::default();
        for (part, provided) in maps {
            let Some(map) = part.manifest.as_ref().and_then(|m| m.csv_map.as_ref()) else {
                continue;
            };
            match &map.declarations {
                Ok(entries) => {
                    for command in entries {
                        if command.names.is_empty()
                            || command
                                .device
                                .as_ref()
                                .is_some_and(|id| !provided.contains(id))
                        {
                            let issue = hbs_schema::human_text!(
                                "csv-map.toml · {} · Missing provider or spelling",
                                "csv-map.toml · {} · 제공자 또는 철자 없음",
                                command.member.as_str()
                            );
                            problems.push(crate::RegistryProblem::Pack {
                                place: part.place,
                                folder: part.folder.clone(),
                                problem: crate::PartProblem::Findings {
                                    file: "csv-map.toml".into(),
                                    diagnostics: vec![*csv_diagnostic(
                                        command.range,
                                        issue.clone(),
                                    )],
                                    text: map.text.clone(),
                                },
                            });
                            index.errors.push(issue);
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
                Err(reason) => index.errors.push(LocalizedText::render(|lang| {
                    format!("csv-map.toml · {}", reason.message_in(lang))
                })),
            }
        }
        index
    }
    pub fn errors(&self) -> &[LocalizedText] {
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
