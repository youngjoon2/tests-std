//! Declarative command spellings used to interchange test documents (`csv-map.toml`, versions 1
//! and 2; `scenario-csv.md`, ADR 0038 and 0056).
use std::collections::{BTreeMap, BTreeSet};

use hbs_schema::language::{Language, LocalizedText};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Severity, Tree, TreeKind, TreeTable,
    TypeId, TypeName,
};

use crate::CommandId;

/// What a CSV command is in `.hbt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CsvKind {
    Wait,
    Action,
    Event,
    LevelEnd,
    /// Version 2 (`kind = "call"`): a group or a code command of a pack, called without a role
    /// (`role = "none"`). The id is the map's `member`, `name@major`.
    Call(CommandId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CsvRole {
    None,
    Fixed(Name),
    Parameter(Name),
}

/// What one key of a command's map gives: the `.hbt` argument a CSV key of `params` reads
/// into, or (version 2 `const`) an argument the map gives one value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvTarget {
    /// The `.hbt` argument, or one of the names of a wait and an expectation (`duration_ms`,
    /// `expected`, `expected_min`, `expected_max`).
    pub name: Name,
    pub source: CsvSource,
}

/// Where the value of a [`CsvTarget`] comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CsvSource {
    /// The CSV key's cell of the row. Version 2 may give it the unit word a bare number takes
    /// in `.hbt` (`unit`) or its spellings and the `.hbt` words they are (`words`, in the order
    /// written); version 1 gives neither.
    Cell {
        unit: Option<String>,
        words: Vec<(String, Name)>,
    },
    /// Version 2 `const`: the value in `.hbt` spelling. The key is the argument's name; the
    /// row has no cell for it.
    Constant(String),
}

impl CsvTarget {
    /// The target of a CSV key without a unit or words: what every key of version 1 is.
    pub fn cell(name: Name) -> CsvTarget {
        CsvTarget {
            name,
            source: CsvSource::Cell {
                unit: None,
                words: Vec::new(),
            },
        }
    }

    /// The name of the argument.
    pub fn as_str(&self) -> &str {
        self.name.as_str()
    }
}

/// One CSV key of a map, as [`CsvCommand::keys`] gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvKey<'a> {
    /// The key as the `Params` cell writes it.
    pub key: &'a str,
    pub name: &'a Name,
    /// Version 2 `unit`.
    pub unit: Option<&'a str>,
    /// Version 2 `words`; empty when the key has no word table.
    pub words: &'a [(String, Name)],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvCommand {
    pub range: hbs_text::ByteRange,
    pub names: Vec<String>,
    pub kind: CsvKind,
    pub device: Option<TypeId>,
    /// The member of the type; for [`CsvKind::Call`] the last name of the command.
    pub member: Name,
    pub role: CsvRole,
    pub omit: BTreeSet<String>,
    /// Each key of the map with its target, in the order written: the CSV keys of `params`,
    /// then the arguments of `const` (version 2), each keyed by its own name.
    pub params: Vec<(String, CsvTarget)>,
}

impl CsvCommand {
    /// The CSV keys of the map (`params`), in order.
    pub fn keys(&self) -> impl Iterator<Item = CsvKey<'_>> {
        self.params
            .iter()
            .filter_map(|(key, target)| match &target.source {
                CsvSource::Cell { unit, words } => Some(CsvKey {
                    key,
                    name: &target.name,
                    unit: unit.as_deref(),
                    words,
                }),
                CsvSource::Constant(_) => None,
            })
    }

    /// The map of the CSV key `key`.
    pub fn key(&self, key: &str) -> Option<CsvKey<'_>> {
        self.keys().find(|entry| entry.key == key)
    }

    /// The CSV key whose `.hbt` name is `name`.
    pub fn key_for(&self, name: &str) -> Option<CsvKey<'_>> {
        self.keys().find(|entry| entry.name.as_str() == name)
    }

    /// The constant arguments (version 2 `const`), in order.
    pub fn constants(&self) -> impl Iterator<Item = (&Name, &str)> {
        self.params
            .iter()
            .filter_map(|(_, target)| match &target.source {
                CsvSource::Constant(value) => Some((&target.name, value.as_str())),
                CsvSource::Cell { .. } => None,
            })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvMapFile {
    pub declarations: CsvMap,
    pub text: String,
}

pub type CsvMap = Result<Vec<CsvCommand>, Box<Diagnostic>>;

/// The names of an expectation's range (version 2): the two ends of `in LOW .. HIGH`.
pub const EXPECTED_MIN: &str = "expected_min";
pub const EXPECTED_MAX: &str = "expected_max";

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
    let version = match root.get("version").map(|e| &e.value.kind) {
        Some(TreeKind::Integer(1)) => 1,
        Some(TreeKind::Integer(2)) => 2,
        _ => 0,
    };
    if version == 0
        || root
            .entries
            .iter()
            .any(|e| !matches!(e.key.as_str(), "version" | "command"))
    {
        return Err(csv_diagnostic(
            root.range,
            hbs_schema::human_text!(
                "Expected version 1 or 2 and known root keys",
                "판 1이나 2와 선언된 최상위 키가 필요함"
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
            declaration(t, e.range, version).map_err(|reason| {
                let key = match reason {
                    "kind / type / role" | "params / role" | "call / role" => "role",
                    "names[]" | "names = []" => "names",
                    "params (1:1)" | "expected / range" => "params",
                    "wait / duration_ms" | "call / member" => "member",
                    "kind / observe" => "kind",
                    "omit / params" => "omit",
                    "unit / params" => "unit",
                    "words / params" => "words",
                    "const / params" => "const",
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

/// `name@major` of a version 2 `call`: a qualified name and a major without a leading zero.
fn command_id(text: &str) -> Option<CommandId> {
    let (name, major) = text.split_once('@')?;
    let digits = major.bytes().all(|b| b.is_ascii_digit());
    if !digits || major.is_empty() || (major.len() > 1 && major.starts_with('0')) {
        return None;
    }
    Some(CommandId {
        name: TypeName::new(name)?,
        major: Some(major.parse().ok()?),
    })
}

fn declaration(
    t: &TreeTable,
    range: hbs_text::ByteRange,
    version: u8,
) -> Result<CsvCommand, &'static str> {
    let known = |key: &str| {
        matches!(
            key,
            "names" | "kind" | "type" | "member" | "role" | "params" | "observe" | "omit"
        ) || (version >= 2 && matches!(key, "const" | "words" | "unit"))
    };
    if t.entries.iter().any(|e| !known(&e.key)) {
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
    let call = version >= 2 && string("kind") == Some("call");
    let (kind, member) = if call {
        if field("observe").is_some() {
            return Err("kind / observe");
        }
        let id = string("member")
            .and_then(command_id)
            .ok_or("call / member")?;
        let last = id.name.as_str().rsplit('.').next().unwrap_or_default();
        let member = Name::new(last).ok_or("call / member")?;
        (CsvKind::Call(id), member)
    } else {
        let member = string("member").and_then(Name::new).ok_or("member")?;
        let kind = match (string("kind"), string("observe")) {
            (Some("action"), None) => CsvKind::Action,
            (Some("wait"), None) => CsvKind::Wait,
            (Some("expect"), Some("event")) => CsvKind::Event,
            (Some("expect"), Some("level-end")) => CsvKind::LevelEnd,
            _ => return Err("kind / observe"),
        };
        (kind, member)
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
    // A wait and a call have no role and no type; an action and an expectation have both.
    let roleless = matches!(kind, CsvKind::Wait | CsvKind::Call(_));
    if call && (role != CsvRole::None || device.is_some()) {
        return Err("call / role");
    }
    if roleless != (role == CsvRole::None) || roleless != device.is_none() {
        return Err("kind / type / role");
    }
    let Some(TreeKind::Table(args)) = field("params") else {
        return Err("params");
    };
    let mut members = BTreeSet::new();
    let mut keys = Vec::new();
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
        keys.push(Keyed {
            key: e.key.clone(),
            name: Name::new(s).ok_or("params")?,
            unit: None,
            words: Vec::new(),
        });
    }
    if kind == CsvKind::Wait
        && (member.as_str() != "wait" || keys.len() != 1 || keys[0].name.as_str() != "duration_ms")
    {
        return Err("wait / duration_ms");
    }
    // An expectation's value is one `expected`, or the two ends of a range (version 2 names
    // them; a version 1 map that wrote them never converted).
    if matches!(kind, CsvKind::Event | CsvKind::LevelEnd) {
        let has = |name: &str| keys.iter().any(|k| k.name.as_str() == name);
        let (low, high) = (has(EXPECTED_MIN), has(EXPECTED_MAX));
        if low != high || (low && has("expected")) {
            return Err("expected / range");
        }
    }
    let mut omit = BTreeSet::new();
    if let Some(value) = field("omit") {
        let TreeKind::Array(listed) = value else {
            return Err("omit");
        };
        for k in listed {
            let TreeKind::Text(key) = &k.kind else {
                return Err("omit");
            };
            if kind == CsvKind::Wait
                || !keys.iter().any(|csv| csv.key == *key)
                || !omit.insert(key.clone())
            {
                return Err("omit / params");
            }
        }
    }
    let mut constants: Vec<(String, CsvTarget)> = Vec::new();
    if version >= 2 {
        // `unit`: a CSV key of `params` and one unit word.
        if let Some(value) = field("unit") {
            let TreeKind::Table(table) = value else {
                return Err("unit");
            };
            for e in &table.entries {
                let TreeKind::Text(unit) = &e.value.kind else {
                    return Err("unit");
                };
                let fits = !unit.is_empty() && !unit.contains([' ', '\t', '\r', '\n']);
                let key = keys.iter_mut().find(|k| k.key == e.key);
                match key {
                    Some(key) if fits && kind != CsvKind::Wait => key.unit = Some(unit.clone()),
                    _ => return Err("unit / params"),
                }
            }
        }
        // `words`: a CSV key of `params` and its spellings, each one `.hbt` word.
        if let Some(value) = field("words") {
            let TreeKind::Table(table) = value else {
                return Err("words");
            };
            for e in &table.entries {
                let TreeKind::Table(spellings) = &e.value.kind else {
                    return Err("words");
                };
                let mut words = Vec::new();
                for spelling in &spellings.entries {
                    let TreeKind::Text(word) = &spelling.value.kind else {
                        return Err("words");
                    };
                    words.push((spelling.key.clone(), Name::new(word).ok_or("words")?));
                }
                let key = keys.iter_mut().find(|k| k.key == e.key);
                match key {
                    Some(key)
                        if !words.is_empty() && key.unit.is_none() && kind != CsvKind::Wait =>
                    {
                        key.words = words
                    }
                    _ => return Err("words / params"),
                }
            }
        }
        // `const`: an argument of the member that no CSV key gives, with one `.hbt` value.
        if let Some(value) = field("const") {
            let TreeKind::Table(table) = value else {
                return Err("const");
            };
            for e in &table.entries {
                let TreeKind::Text(text) = &e.value.kind else {
                    return Err("const");
                };
                let name = Name::new(&e.key).ok_or("const")?;
                let reserved = matches!(
                    name.as_str(),
                    "expected" | "duration_ms" | EXPECTED_MIN | EXPECTED_MAX
                );
                let given = keys.iter().any(|k| k.name == name)
                    || constants.iter().any(|(_, c)| c.name == name)
                    || matches!(&role, CsvRole::Parameter(n) if *n == name);
                if kind == CsvKind::Wait
                    || reserved
                    || given
                    || text.trim().is_empty()
                    || text.contains(['\r', '\n'])
                {
                    return Err("const / params");
                }
                constants.push((
                    e.key.clone(),
                    CsvTarget {
                        name,
                        source: CsvSource::Constant(text.clone()),
                    },
                ));
            }
        }
    }
    let mut params: Vec<(String, CsvTarget)> = keys
        .into_iter()
        .map(|k| {
            let target = CsvTarget {
                name: k.name,
                source: CsvSource::Cell {
                    unit: k.unit,
                    words: k.words,
                },
            };
            (k.key, target)
        })
        .collect();
    params.extend(constants);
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

/// A CSV key of `params` while its command is read.
struct Keyed {
    key: String,
    name: Name,
    unit: Option<String>,
    words: Vec<(String, Name)>,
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
    /// The index of `entries`, in their order and without errors, for the hand-made registries
    /// of the fixtures: what [`CsvCommands::from_maps`] gives for one map of these entries whose
    /// types its pack provides.
    #[cfg(feature = "fixtures")]
    pub(crate) fn from_entries(entries: Vec<CsvCommand>) -> Self {
        let mut index = Self::default();
        for command in entries {
            for name in &command.names {
                index
                    .aliases
                    .entry(name.to_lowercase())
                    .or_default()
                    .push(index.entries.len());
            }
            index.entries.push(command);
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
