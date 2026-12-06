//! Declarative command spellings used to interchange test documents (`csv-map.toml`, versions 1
//! to 4; `scenario-csv.md`, ADR 0038, 0056, 0066 and 0067).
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
    /// Version 4 (`observe = "absent"`, ADR 0067): no event of the reading in the slot's whole
    /// window, `never role.reading filters…` under the slot. The map gives the filter arguments
    /// and the role key only.
    Absent,
    /// Version 2 (`kind = "call"`): a group or a code command of a pack, called without a role
    /// (`role = "none"`). The id is the map's `member`, `name@major`.
    Call(CommandId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CsvRole {
    None,
    Fixed(Name),
    Parameter(Name),
    /// Version 3 (`[roles]`, ADR 0066): `param:KEY` of a map whose file declares spellings of
    /// role names. The key's cell is a spelling of the table (its role) or, when the table has
    /// no such spelling, a role name itself.
    Spelled(Name, CsvRoles),
}

impl CsvRole {
    /// The CSV key whose cell names the role: `param:KEY`, with or without spellings.
    pub fn parameter(&self) -> Option<&Name> {
        match self {
            Self::Parameter(key) | Self::Spelled(key, _) => Some(key),
            Self::None | Self::Fixed(_) => None,
        }
    }

    /// The spellings of role names of the map's file (version 3 `[roles]`), when it has any.
    pub fn spellings(&self) -> Option<&CsvRoles> {
        match self {
            Self::Spelled(_, roles) => Some(roles),
            Self::None | Self::Fixed(_) | Self::Parameter(_) => None,
        }
    }
}

/// The `[roles]` table of a version 3 map (ADR 0066): CSV spellings of channel names outside
/// the name rule, each with the role name it is. One spelling per role, and no spelling is the
/// role of another entry, so the table reads the same both ways. Every command of the file with
/// `param:` shares it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CsvRoles(std::sync::Arc<Vec<(String, Name)>>);

impl CsvRoles {
    /// The table of `entries` (spelling, role) in the order written. The decoder checks the
    /// rules of the table before it makes one.
    pub fn new(entries: Vec<(String, Name)>) -> CsvRoles {
        CsvRoles(std::sync::Arc::new(entries))
    }

    /// The spellings and their roles, in the order written.
    pub fn entries(&self) -> &[(String, Name)] {
        &self.0
    }

    /// The role the CSV spelling `spelling` is (exact letter case).
    pub fn role(&self, spelling: &str) -> Option<&Name> {
        self.0
            .iter()
            .find(|(written, _)| written == spelling)
            .map(|(_, role)| role)
    }

    /// The CSV spelling of the role `role`.
    pub fn spelling(&self, role: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(_, name)| name.as_str() == role)
            .map(|(written, _)| written.as_str())
    }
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
        Some(TreeKind::Integer(3)) => 3,
        Some(TreeKind::Integer(4)) => 4,
        _ => 0,
    };
    if version == 0
        || root.entries.iter().any(|e| {
            !matches!(e.key.as_str(), "version" | "command") && !(version >= 3 && e.key == "roles")
        })
    {
        return Err(csv_diagnostic(
            root.range,
            hbs_schema::human_text!(
                "Expected version 1, 2, 3 or 4 and known root keys",
                "판 1, 2, 3, 4와 선언된 최상위 키가 필요함"
            ),
        ));
    }
    let roles = match root.get("roles") {
        Some(entry) => roles(&entry.value).map_err(|(range, reason)| {
            csv_diagnostic(
                range,
                hbs_schema::human_text!(
                    "Invalid [roles] · {}",
                    "[roles]의 잘못된 선언 · {}",
                    reason
                ),
            )
        })?,
        None => CsvRoles::default(),
    };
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
            declaration(t, e.range, version, &roles).map_err(|reason| {
                let key = match reason {
                    "kind / type / role" | "params / role" | "call / role" => "role",
                    "names[]" | "names = []" => "names",
                    "params (1:1)" | "expected / range" | "absent / expected" => "params",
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

/// The `[roles]` table of a version 3 map: each key a CSV spelling (not empty, no surrounding
/// white space or line break), each value a role name. Two spellings of one role, and a spelling
/// that is the role of another entry (a chain), are `roles (1:1)`; the rest is `roles`.
fn roles(value: &hbs_schema::TreeValue) -> Result<CsvRoles, (hbs_text::ByteRange, &'static str)> {
    let TreeKind::Table(table) = &value.kind else {
        return Err((value.range, "roles"));
    };
    let mut entries: Vec<(String, Name)> = Vec::new();
    for e in &table.entries {
        let spelling = e.key.as_str();
        if spelling.is_empty() || spelling.trim() != spelling || spelling.contains(['\r', '\n']) {
            return Err((e.key_range, "roles"));
        }
        let TreeKind::Text(text) = &e.value.kind else {
            return Err((e.value.range, "roles"));
        };
        let role = Name::new(text).ok_or((e.value.range, "roles"))?;
        if entries.iter().any(|(_, other)| *other == role) {
            return Err((e.value.range, "roles (1:1)"));
        }
        entries.push((spelling.to_owned(), role));
    }
    for (i, e) in table.entries.iter().enumerate() {
        let chained = entries
            .iter()
            .enumerate()
            .any(|(j, (_, role))| i != j && role.as_str() == e.key);
        if chained {
            return Err((e.key_range, "roles (1:1)"));
        }
    }
    Ok(CsvRoles::new(entries))
}

/// `name@major` of a version 2 `call`:a qualified name and a major without a leading zero.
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
    roles: &CsvRoles,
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
            (Some("expect"), Some("absent")) if version >= 4 => CsvKind::Absent,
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
            let key = Name::new(&s[6..]).ok_or("param:")?;
            if roles.entries().is_empty() {
                CsvRole::Parameter(key)
            } else {
                CsvRole::Spelled(key, roles.clone())
            }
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
        if Name::new(&e.key).is_none() || role.parameter().is_some_and(|n| n.as_str() == e.key) {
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
    // An absence (version 4) has no value: its keys are the reading's filters (assumption A7 of
    // `scenario-csv.md`). That the reading is an event the registry says, at conversion.
    if kind == CsvKind::Absent
        && keys
            .iter()
            .any(|k| matches!(k.name.as_str(), "expected" | EXPECTED_MIN | EXPECTED_MAX))
    {
        return Err("absent / expected");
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
                    || role.parameter() == Some(&name);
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

/// The pack whose map declares an entry of the index (ADR 0066): what a conflict between maps
/// and the pack list name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvOrigin {
    pub pack: TypeName,
    /// The manifest's version, `major.minor.patch`.
    pub version: String,
    pub place: crate::PackPlace,
}

impl CsvOrigin {
    /// `<pack> <version>`: how a refusal names the pack.
    pub fn label(&self) -> String {
        format!("{} {}", self.pack.as_str(), self.version)
    }
}

/// The map of one selected pack as the registry has it (ADR 0066): its entries and the types
/// they name that the pack itself does not give, each with the selected pack that gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CsvMapSummary {
    pub origin: CsvOrigin,
    /// The `[[command]]` entries of the map.
    pub commands: usize,
    /// The types of other packs the entries name, in type id order, each with the selected pack
    /// that gives it (`None`: no selected pack gives it; those entries refuse their rows).
    pub outside: Vec<(TypeId, Option<TypeName>)>,
}

/// The CSV commands of the selected packs' maps: every entry with the pack whose map declares
/// it, the aliases of all maps together, and the maps that do not read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CsvCommands {
    entries: Vec<CsvCommand>,
    /// The pack of each entry, in the order of `entries`.
    origins: Vec<CsvOrigin>,
    aliases: BTreeMap<String, Vec<usize>>,
    errors: Vec<LocalizedText>,
}
impl CsvCommands {
    /// The index of the maps of the selected packs `maps`. An entry may name a type of any
    /// selected pack (`provided`, the registry's types; ADR 0066). An entry whose type no
    /// selected pack gives stays in the index, and its pack has a finding: the conversion
    /// refuses only the rows of that entry. A map that does not read refuses every conversion.
    pub(crate) fn from_maps<'a>(
        maps: impl Iterator<Item = (&'a crate::PackPart, &'a crate::PackEntry)>,
        provided: &BTreeSet<TypeId>,
        problems: &mut Vec<crate::RegistryProblem>,
    ) -> Self {
        let mut index = Self::default();
        for (part, entry) in maps {
            let Some(map) = part.manifest.as_ref().and_then(|m| m.csv_map.as_ref()) else {
                continue;
            };
            let origin = CsvOrigin {
                pack: entry.id.clone(),
                version: entry.version.clone(),
                place: part.place,
            };
            match &map.declarations {
                Ok(entries) => {
                    for command in entries {
                        if let Some(id) =
                            command.device.as_ref().filter(|id| !provided.contains(id))
                        {
                            problems.push(crate::RegistryProblem::Pack {
                                place: part.place,
                                folder: part.folder.clone(),
                                problem: crate::PartProblem::Findings {
                                    file: "csv-map.toml".into(),
                                    diagnostics: vec![*csv_diagnostic(
                                        command.range,
                                        csv_unprovided(command, id),
                                    )],
                                    text: map.text.clone(),
                                },
                            });
                        }
                        index.push(command.clone(), origin.clone());
                    }
                }
                Err(reason) => index.errors.push(LocalizedText::render(|lang| {
                    format!("csv-map.toml · {}", reason.message_in(lang))
                })),
            }
        }
        index
    }
    /// The index of `entries` of the map of `origin`, in their order and without errors, for
    /// the hand-made registries of the fixtures: what [`CsvCommands::from_maps`] gives for one
    /// map of these entries.
    #[cfg(feature = "fixtures")]
    pub(crate) fn from_entries(origin: CsvOrigin, entries: Vec<CsvCommand>) -> Self {
        let mut index = Self::default();
        for command in entries {
            index.push(command, origin.clone());
        }
        index
    }
    fn push(&mut self, command: CsvCommand, origin: CsvOrigin) {
        for name in &command.names {
            self.aliases
                .entry(name.to_lowercase())
                .or_default()
                .push(self.entries.len());
        }
        self.entries.push(command);
        self.origins.push(origin);
    }
    pub fn errors(&self) -> &[LocalizedText] {
        &self.errors
    }
    pub fn entries(&self) -> &[CsvCommand] {
        &self.entries
    }
    /// Every entry with the pack whose map declares it, in the order of [`Self::entries`].
    pub fn entries_with_origins(&self) -> impl Iterator<Item = (&CsvCommand, &CsvOrigin)> {
        self.entries.iter().zip(&self.origins)
    }
    /// The packs of the entries that declare the alias `name` (letter case ignored), in the
    /// index's order: two or more is a conflict, and a refusal names them.
    pub fn origins_named(&self, name: &str) -> Vec<&CsvOrigin> {
        self.aliases
            .get(&name.to_lowercase())
            .map(|found| found.iter().filter_map(|i| self.origins.get(*i)).collect())
            .unwrap_or_default()
    }
    /// The maps of the index, one per pack in the order the index read them, with the types of
    /// other packs their entries name and the selected pack of `packs` that gives each.
    pub(crate) fn summaries(&self, packs: &[crate::PackEntry]) -> Vec<CsvMapSummary> {
        let own = |origin: &CsvOrigin| {
            packs
                .iter()
                .find(|p| {
                    p.selected
                        && p.id == origin.pack
                        && p.version == origin.version
                        && p.places.contains(&origin.place)
                })
                .map(|p| p.types.clone())
                .unwrap_or_default()
        };
        let giver = |id: &TypeId| {
            packs
                .iter()
                .find(|p| p.selected && p.types.contains(id))
                .map(|p| p.id.clone())
        };
        let mut maps: Vec<CsvMapSummary> = Vec::new();
        for (command, origin) in self.entries_with_origins() {
            let at = match maps.iter().position(|m| m.origin == *origin) {
                Some(at) => at,
                None => {
                    maps.push(CsvMapSummary {
                        origin: origin.clone(),
                        commands: 0,
                        outside: Vec::new(),
                    });
                    maps.len() - 1
                }
            };
            maps[at].commands += 1;
            let Some(id) = &command.device else {
                continue;
            };
            if !own(origin).contains(id) && !maps[at].outside.iter().any(|(o, _)| o == id) {
                maps[at].outside.push((id.clone(), giver(id)));
            }
        }
        for map in &mut maps {
            map.outside.sort_by(|a, b| a.0.cmp(&b.0));
        }
        maps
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

/// The finding of an entry whose type no selected pack gives (ADR 0066): the entry's first
/// name and the type id. A type that is not installed, or one the project pins to another
/// major, is no type of the registry.
pub fn csv_unprovided(command: &CsvCommand, id: &TypeId) -> LocalizedText {
    let name = command.names.first().map_or("", String::as_str);
    hbs_schema::human_text!(
        "csv-map.toml · {} · No selected pack gives the type {}",
        "csv-map.toml · {} · 타입을 주는 선택된 팩 없음: {}",
        name,
        id
    )
}
