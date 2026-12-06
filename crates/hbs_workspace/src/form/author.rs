//! Typed values of a structural edit. Only the chosen declaration supplies command syntax.
use super::*;
use hbs_catalog::{CommandDef, CommandKind, CommandOrigin, PackState, Param, TypeLookup};
use hbs_schema::language::{Language, Phrase, StatusWord};
use hbs_schema::{Dimension, Name, TreeKind, TypeName, ValueType};
use hbs_script::{EditOp, EditPlan, Keyword, NodeKind, WritePlace};
use hbs_text::LineId;
#[derive(Clone, Debug)]
pub struct AuthorIssue(Vec<(Phrase, String)>);
impl AuthorIssue {
    fn at(reason: Phrase, original: impl Into<String>) -> Self {
        Self(vec![(reason, original.into())])
    }
    /// The source texts the refusal quotes, one per reason, in order; empty for a reason that
    /// quotes none. The structural editor finds the field a refusal is about with them.
    pub fn originals(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|(_, raw)| raw.as_str())
    }
    /// Fixed refusal words as a clause. Quoted source and pack identifiers follow the words.
    pub fn unavailable_reason_in(&self, language: Language) -> String {
        let mut text = self.text(language);
        if language == Language::English
            && let Some(first) = text.get_mut(..1)
        {
            first.make_ascii_lowercase();
        }
        text
    }
    pub fn text(&self, language: Language) -> String {
        self.0
            .iter()
            .map(|(reason, raw)| {
                let label = language.text(*reason);
                if raw.is_empty() {
                    label.to_owned()
                } else {
                    format!("{label} · {raw}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
fn issue(en: &'static str, ko: &'static str) -> AuthorIssue {
    AuthorIssue::at(Phrase::new(en, ko), "")
}
impl From<hbs_script::EditRefusal> for AuthorIssue {
    fn from(e: hbs_script::EditRefusal) -> Self {
        use hbs_script::EditRefusal::*;
        match e {
            UnknownLine => issue("Line is no longer present", "줄이 사라짐"),
            NotANode => issue("Select a statement", "문장을 고르세요"),
            PlaceNotAllowed => issue(
                "This position does not accept the declaration",
                "이 위치에 넣을 수 없음",
            ),
            BrokenContext => issue(
                "The surrounding statement is unresolved",
                "주변 문장이 풀리지 않음",
            ),
            NotOneLine => issue("A single line is required", "한 줄만 쓸 수 있음"),
        }
    }
}

use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug)]
pub enum AuthorLimit {
    Bound(String),
    Unbound,
    MissingRole,
    NoProfile,
    Group,
}
#[derive(Clone, Debug)]
pub struct AuthorField {
    pub name: String,
    pub choices: Vec<String>,
    pub required: bool,
    pub declared_name: bool,
    pub kind: AuthorValue,
    pub units: Option<String>,
    /// The declared range, as values: the view writes them in its language.
    pub range: Option<(hbs_schema::Value, hbs_schema::Value)>,
    pub limit: Option<(String, AuthorLimit)>,
    pub help: Option<String>,
    prefix: String,
    suffix: String,
}
#[derive(Clone, Debug)]
pub enum AuthorValue {
    Name,
    Names,
    Title,
    Literal,
    Choice,
    Typed(ValueType),
    Quantity,
    Path,
}
#[derive(Clone, Debug)]
pub struct AuthorChoice {
    pub label: String,
    pub fields: Vec<AuthorField>,
    pub disabled: Option<AuthorIssue>,
    /// What is to be known of a choice that can be made: the state of the pack a declarative
    /// group comes from when that pack is not allowed (GEN-X-07: such a group starts no pack
    /// process, so it is not disabled, and it is not shown as an allowed pack's either).
    pub note: Option<AuthorIssue>,
    head: String,
    syntax: Option<Keyword>,
    uses: Option<(TypeName, Name)>,
    /// An end read `expect … at end` (ADR 0067): it stands directly under a `slot` line only
    /// (`at-end-needs-slot`), which the place's rules of its keyword `expect` do not say.
    end_read: bool,
}
fn field(label: &str, prefix: &str, kind: AuthorValue) -> AuthorField {
    AuthorField {
        name: label.into(),
        prefix: prefix.into(),
        suffix: String::new(),
        units: None,
        range: None,
        limit: None,
        help: None,
        declared_name: false,
        required: true,
        choices: vec![],
        kind,
    }
}
fn list(label: &str, prefix: &str, options: impl IntoIterator<Item = String>) -> AuthorField {
    AuthorField {
        choices: options.into_iter().collect(),
        ..field(label, prefix, AuthorValue::Choice)
    }
}
fn words(label: &str, options: &[&str]) -> AuthorField {
    list(label, " ", options.iter().map(|s| (*s).into()))
}
fn recipe(head: &str, word: Option<Keyword>, fields: Vec<AuthorField>) -> AuthorChoice {
    AuthorChoice {
        label: head.into(),
        head: head.into(),
        syntax: word,
        uses: None,
        end_read: false,
        fields,
        disabled: None,
        note: None,
    }
}
/// Whether `place` is directly under a `slot` line of `script`: an `expect … at end` may stand
/// there only (ADR 0067, `hbs_script.md` 32).
fn under_slot(script: &hbs_script::Script, place: WritePlace) -> bool {
    fn parent_of<'a>(
        nodes: &'a [hbs_script::Node],
        parent: Option<&'a hbs_script::Node>,
        line: LineId,
    ) -> Option<Option<&'a hbs_script::Node>> {
        for node in nodes {
            if node.line == line {
                return Some(parent);
            }
            if let Some(found) = parent_of(&node.children, Some(node), line) {
                return Some(found);
            }
        }
        None
    }
    let parent = match place {
        WritePlace::Root => None,
        WritePlace::Inside(line) => {
            fn find(nodes: &[hbs_script::Node], line: LineId) -> Option<&hbs_script::Node> {
                nodes.iter().find_map(|node| {
                    if node.line == line {
                        Some(node)
                    } else {
                        find(&node.children, line)
                    }
                })
            }
            find(&script.nodes, line)
        }
        WritePlace::Before(line) | WritePlace::After(line) => {
            parent_of(&script.nodes, None, line).flatten()
        }
    };
    parent.is_some_and(|node| matches!(node.kind, NodeKind::Slot(_)))
}
impl AuthorField {
    pub fn validate(&self, raw: &str, units: &hbs_schema::UnitTable) -> Result<(), AuthorIssue> {
        self.encode(raw, units).map(|_| ())
    }
    fn encode(&self, raw: &str, units: &hbs_schema::UnitTable) -> Result<String, AuthorIssue> {
        if raw.is_empty() {
            return if self.required {
                Err(issue("A value is required", "값을 입력하세요"))
            } else {
                Ok(String::new())
            };
        }
        if raw.contains(['\n', '\r', '\0']) {
            return Err(issue("A single line is required", "한 줄만 쓸 수 있음"));
        }
        if !self.choices.is_empty() && !self.choices.iter().any(|s| s == raw) {
            return Err(issue("Unknown choice", "목록에 없는 선택지"));
        }
        let encoded = match &self.kind {
            AuthorValue::Choice if self.choices.is_empty() => {
                return Err(issue("No choices available", "선택지가 없음"));
            }
            AuthorValue::Name if Name::new(raw).is_none() => {
                return Err(issue("Invalid name", "올바른 이름이 아님"));
            }
            AuthorValue::Names if !raw.split(' ').all(|w| Name::new(w).is_some()) => {
                return Err(issue("Invalid name", "올바른 이름이 아님"));
            }
            AuthorValue::Path | AuthorValue::Typed(ValueType::Path | ValueType::Image) => {
                format!("'{}'", raw.replace('\'', "''"))
            }
            AuthorValue::Typed(ValueType::Text) => {
                format!("\"{}\"", raw.replace('\\', "\\\\").replace('"', "\\\""))
            }
            AuthorValue::Title if raw.trim().is_empty() => {
                return Err(issue("A value is required", "값을 입력하세요"));
            }
            _ => raw.into(),
        };
        if let AuthorValue::Typed(ty) = &self.kind {
            match ty {
                ValueType::Role(_) if self.choices.contains(&encoded) => {}
                ValueType::Unit if units.lookup(raw).is_some() => {}
                _ => {
                    hbs_catalog::read_typed_value(&TreeKind::Text(encoded.clone()), ty, units)
                        .map_err(|_| {
                            AuthorIssue::at(
                                Phrase::new(
                                    "Value does not match the declared type or unit",
                                    "선언한 값 종류 또는 단위와 맞지 않음",
                                ),
                                raw,
                            )
                        })?;
                }
            }
        }
        if matches!(self.kind, AuthorValue::Quantity) {
            hbs_schema::Quantity::parse(raw, units).map_err(|_| {
                AuthorIssue::at(
                    Phrase::new("Invalid quantity or unit", "양 또는 단위가 올바르지 않음"),
                    raw,
                )
            })?;
        }
        Ok(format!("{}{encoded}{}", self.prefix, self.suffix))
    }
}
#[derive(Clone)]
pub struct AuthorSource {
    pub key: crate::AnalysisKey,
    pub(super) sources: Arc<FormSources>,
}
#[derive(Clone, Copy, Debug)]
pub enum AuthorOp {
    Insert(WritePlace),
    Duplicate(LineId),
    Remove(LineId),
    Move { line: LineId, up: bool },
}
impl AuthorSource {
    pub(crate) fn new(key: crate::AnalysisKey, sources: Arc<FormSources>) -> Self {
        Self { key, sources }
    }
    pub fn duplicate_fields(&self, line: LineId) -> Option<AuthorChoice> {
        let file = self.sources.files.first()?;
        let definition = file.script.nodes.iter().find(|n| n.line == line)?;
        let mut fields = match &definition.kind {
            NodeKind::Group(_) => vec![field("Name", "", AuthorValue::Name)],
            NodeKind::Test(_) => vec![field("Title", "", AuthorValue::Title)],
            _ => return None,
        };
        if definition
            .children
            .iter()
            .any(|n| matches!(n.kind, NodeKind::Id(_)))
        {
            fields.push(field("id", "", AuthorValue::Name));
        }
        Some(recipe("Duplicate", None, fields))
    }
    pub fn units(&self) -> &hbs_schema::UnitTable {
        &self.sources.units
    }
    pub fn choices(&self, place: WritePlace) -> Result<Vec<AuthorChoice>, AuthorIssue> {
        let s = &self.sources;
        let file = s
            .files
            .first()
            .ok_or_else(|| issue("No current document", "현재 문서가 없음"))?;
        let rules = hbs_script::insertion_rules(&file.text, &file.script, place)
            .map_err(AuthorIssue::from)?;
        let mut roles = BTreeMap::<Name, TypeName>::new();
        for n in &file.script.nodes {
            if let NodeKind::Uses(u) = &n.kind {
                roles.insert(u.role.value.clone(), u.type_name.value.clone());
            }
        }
        let mut extra = HashSet::new();
        if let Some((dut, _)) = &s.profile {
            for role in &dut.roles {
                if !roles.contains_key(&role.name) {
                    roles.insert(role.name.clone(), role.type_name.clone());
                    extra.insert(role.name.clone());
                }
            }
        }
        // Inside a group, the callable roles are that group's typed parameters.
        let selected = match place {
            WritePlace::Root => None,
            WritePlace::Before(l) | WritePlace::After(l) | WritePlace::Inside(l) => Some(l),
        };
        let group = selected.and_then(|line| {
            file.script.nodes.iter().find(|root| {
                if !matches!(root.kind, NodeKind::Group(_)) {
                    return false;
                }
                if root.line == line {
                    return matches!(place, WritePlace::Inside(_));
                }
                let mut children: Vec<_> = root.children.iter().collect();
                while let Some(n) = children.pop() {
                    if n.line == line {
                        return true;
                    }
                    children.extend(n.children.iter());
                }
                false
            })
        });
        if let Some(group) = group {
            roles.clear();
            extra.clear();
            for node in &group.children {
                if let NodeKind::Param(p) = &node.kind {
                    let ty = match &p.type_word.value {
                        hbs_script::ParamType::Word(w) => TypeName::new(w.as_str()),
                        hbs_script::ParamType::TypeName(t) => Some(t.clone()),
                        _ => None,
                    };
                    if let Some(ty) = ty
                        && matches!(s.registry.lookup(&ty), TypeLookup::Found(_))
                    {
                        roles.insert(p.name.value.clone(), ty);
                    }
                }
            }
        }
        let mut declared = Declared {
            roles,
            extra,
            in_group: group.is_some(),
            rows: vec![],
            sources: s,
        };
        declared.add_members();
        declared.add_groups();
        declared.keywords();
        let slot = under_slot(&file.script, place);
        for item in &mut declared.rows {
            if !rules.accepts(item.syntax) || (item.end_read && !slot) {
                item.disabled = Some(issue("Invalid position", "이 위치에 넣을 수 없음"));
            } else if item.fields.iter().any(|f| {
                f.required
                    && matches!(
                        f.kind,
                        AuthorValue::Choice | AuthorValue::Typed(ValueType::Role(_))
                    )
                    && f.choices.is_empty()
            }) {
                item.disabled = Some(issue("No declared choices", "선언된 선택지가 없음"));
            }
        }
        Ok(declared.rows)
    }
    /// Bounded before/after excerpts from the exact snapshot used to plan the edit, in both
    /// languages: a cut excerpt names the bytes it leaves out (`ux.md` 13.2).
    pub fn preview(
        &self,
        plan: &EditPlan,
    ) -> Result<hbs_schema::language::LocalizedText, AuthorIssue> {
        let file = self
            .sources
            .files
            .first()
            .ok_or_else(|| issue("No current document", "현재 문서가 없음"))?;
        let bytes = file.text.as_bytes();
        let mut rows = Vec::with_capacity(plan.patches.len());
        for patch in &plan.patches {
            let original = bytes
                .get(patch.range.start..patch.range.end)
                .ok_or_else(|| issue("Invalid source range", "원문 범위를 찾을 수 없음"))?;
            let original = std::str::from_utf8(original)
                .map_err(|_| issue("Invalid source text", "원문을 해석할 수 없음"))?;
            // The place by line and column, as the problems panel names one (FR-UXA-55): the
            // byte offsets of a long file say nothing to the reader.
            let at = |offset: usize| place_of(&file.text, offset);
            let place = if patch.range.start == patch.range.end {
                at(patch.range.start)
            } else {
                format!("{}–{}", at(patch.range.start), at(patch.range.end))
            };
            rows.push((place, original, patch.text.as_str()));
        }
        let [english, korean] = [Language::English, Language::Korean].map(|language| {
            rows.iter()
                .map(|(place, original, new)| {
                    format!(
                        "[{place}]\n− {}\n+ {}",
                        excerpt(original, language),
                        excerpt(new, language)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        });
        Ok(hbs_schema::language::LocalizedText { english, korean })
    }
    pub fn prepare(
        &self,
        op: AuthorOp,
        choice: Option<&AuthorChoice>,
        values: &[String],
    ) -> Result<EditPlan, AuthorIssue> {
        let s = &self.sources;
        let file = s
            .files
            .first()
            .ok_or_else(|| issue("No current document", "현재 문서가 없음"))?;
        let (text, script) = (&*file.text, &*file.script);
        let plan = match op {
            AuthorOp::Insert(place) => {
                let c =
                    choice.ok_or_else(|| AuthorIssue::at(StatusWord::NoSelection.phrase(), ""))?;
                if let Some(why) = &c.disabled {
                    return Err(why.clone());
                }
                if values.len() != c.fields.len() {
                    return Err(issue("Missing fields", "입력할 항목이 빠짐"));
                }
                let mut source = c.head.clone();
                for (f, v) in c.fields.iter().zip(values) {
                    source.push_str(&f.encode(v, &s.units)?);
                }
                let edit = hbs_script::insert_at(text, script, place, source);
                match (&c.uses, edit) {
                    (Some((ty, role)), Ok(mut inserted)) => {
                        let uses = hbs_script::edit(
                            text,
                            script,
                            &EditOp::InsertUses {
                                type_name: ty.clone(),
                                role: role.clone(),
                            },
                        )
                        .map_err(AuthorIssue::from)?;
                        let mut patches = uses.patches;
                        patches.append(&mut inserted.patches);
                        patches.sort_by_key(|p| p.range.start);
                        inserted.patches = patches;
                        Ok(inserted)
                    }
                    (_, e) => e,
                }
            }
            AuthorOp::Duplicate(node) => {
                let op = if self.duplicate_fields(node).is_some() {
                    let name = values
                        .first()
                        .ok_or_else(|| issue("Name required", "이름을 입력하세요"))?
                        .to_owned();
                    let id = values
                        .get(1)
                        .map(|raw| {
                            Name::new(raw)
                                .ok_or_else(|| issue("Invalid id", "올바른 식별자가 아님"))
                        })
                        .transpose()?;
                    EditOp::DuplicateNamed { node, name, id }
                } else {
                    EditOp::DuplicateBlock { node }
                };
                hbs_script::edit(text, script, &op)
            }
            AuthorOp::Remove(node) => hbs_script::edit(text, script, &EditOp::RemoveBlock { node }),
            AuthorOp::Move { line, up } => hbs_script::move_sibling(text, script, line, up),
        }
        .map_err(AuthorIssue::from)?;
        if matches!(op, AuthorOp::Insert(_)) {
            s.check_insertion(&plan)?;
        }
        Ok(plan)
    }
}

fn excerpt(raw: &str, language: Language) -> String {
    let end = raw.char_indices().nth(256).map_or(raw.len(), |(i, _)| i);
    if end == raw.len() {
        raw.to_owned()
    } else {
        let left = hbs_schema::byte_size(language, (raw.len() - end) as u64);
        format!("{} … (+{left})", &raw[..end])
    }
}

struct Declared<'a> {
    roles: BTreeMap<Name, TypeName>,
    extra: HashSet<Name>,
    in_group: bool,
    rows: Vec<AuthorChoice>,
    sources: &'a FormSources,
}
impl Declared<'_> {
    fn typed_field(&self, label: &str, prefix: &str, ty: &ValueType) -> AuthorField {
        let choices = match ty {
            ValueType::Bool => vec!["true".into(), "false".into()],
            ValueType::Enum(names) => names.iter().map(|n| n.as_str().into()).collect(),
            ValueType::Role(kind) => self
                .roles
                .iter()
                .filter(|(_, t)| *t == kind)
                .map(|(r, _)| r.as_str().into())
                .collect(),
            ValueType::Unit => self
                .sources
                .units
                .units()
                .iter()
                .map(|u| u.symbol.clone())
                .collect(),
            _ => vec![],
        };
        let units = match ty {
            ValueType::Quantity(dim) => Some(
                self.sources
                    .units
                    .units()
                    .iter()
                    .filter(|u| &u.dimension == dim)
                    .map(|u| u.symbol.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            _ => None,
        };
        AuthorField {
            choices,
            units,
            ..field(label, prefix, AuthorValue::Typed(ty.clone()))
        }
    }

    fn args(&self, params: &[Param], role: Option<&Name>) -> Vec<AuthorField> {
        params
            .iter()
            .map(|p| {
                let limit = p.limit.as_ref().map(|kind| {
                    let maximum = if self.in_group {
                        AuthorLimit::Group
                    } else if let Some((profile, _)) = self.sources.profile.as_ref() {
                        match role.map(|r| profile.limit(r, kind)) {
                            Some(hbs_bench::LimitLookup::Bound(b)) => {
                                AuthorLimit::Bound(format!("{} ({})", b.max, b.origin))
                            }
                            Some(hbs_bench::LimitLookup::Unbound) => AuthorLimit::Unbound,
                            _ => AuthorLimit::MissingRole,
                        }
                    } else {
                        AuthorLimit::NoProfile
                    };
                    (kind.as_str().into(), maximum)
                });
                AuthorField {
                    declared_name: true,
                    required: p.required,
                    help: p.help.clone(),
                    limit,
                    range: p.range.clone(),
                    ..self.typed_field(
                        p.name.as_str(),
                        &format!(" {}=", p.name.as_str()),
                        &p.value_type,
                    )
                }
            })
            .collect()
    }
    fn reading_choices(
        &self,
        read: &str,
        ty: Option<&ValueType>,
        reading: &hbs_catalog::Reading,
        role: &Name,
    ) -> Vec<AuthorChoice> {
        let mut rows = Vec::new();
        let args = self.args(&reading.params, Some(role));
        let quantity = ty.is_none_or(|t| matches!(t, ValueType::Quantity(_)));
        let operators: &[&str] = match ty {
            Some(ValueType::Bool | ValueType::Enum(_)) => &["==", "!="],
            Some(ValueType::Text) => &["==", "!=", "contains", "matches"],
            Some(ValueType::Bytes) => &["==", "!=", "contains"],
            _ if quantity => &["<", "<=", ">", ">="],
            _ => &["==", "!=", "<", "<=", ">", ">="],
        };
        for (k, head) in [
            (Keyword::Expect, "expect"),
            (Keyword::Always, "always"),
            (Keyword::Never, "never"),
            (Keyword::Watch, "watch always"),
            (Keyword::Watch, "watch never"),
            (Keyword::Wait, "wait until"),
        ] {
            let make = |mut fields: Vec<AuthorField>, suffix: &str| {
                if k == Keyword::Wait {
                    fields.push(self.typed_field(
                        "Timeout",
                        " timeout ",
                        &ValueType::Quantity(Dimension::Duration),
                    ));
                }
                let mut row = recipe(&format!("{head} {read}"), Some(k), fields);
                row.label.push_str(suffix);
                row
            };
            let value = ty.map_or_else(
                || field("Value", " ", AuthorValue::Quantity),
                |ty| self.typed_field("Value", " ", ty),
            );
            let mut comparison = args.clone();
            comparison.extend([words("Operator", operators), value.clone()]);
            rows.push(make(comparison, ""));
            if quantity {
                let mut near = args.clone();
                near.extend([
                    words("Operator", &["==", "!="]),
                    value,
                    field("Tolerance", " +- ", AuthorValue::Quantity),
                ]);
                rows.push(make(near, " · ±"));
            }
            if reading.class == hbs_catalog::ReadingClass::Event {
                rows.push(make(args.clone(), " · occurs"));
            }
        }
        // An ordered expectation's line (ADR 0067): events only, as an `expect` of a window.
        if reading.class == hbs_catalog::ReadingClass::Event {
            let value = ty.map_or_else(
                || field("Value", " ", AuthorValue::Quantity),
                |ty| self.typed_field("Value", " ", ty),
            );
            let mut comparison = args.clone();
            comparison.extend([words("Operator", operators), value]);
            rows.push(recipe(
                &format!("then {read}"),
                Some(Keyword::Then),
                comparison,
            ));
            let mut occurs = recipe(&format!("then {read}"), Some(Keyword::Then), args.clone());
            occurs.label.push_str(" · occurs");
            rows.push(occurs);
        } else {
            // An end read (ADR 0067): a level read once at the slot's end, `expect C at end`.
            let value = ty.map_or_else(
                || field("Value", " ", AuthorValue::Quantity),
                |ty| self.typed_field("Value", " ", ty),
            );
            let mut comparison = args.clone();
            comparison.extend([
                words("Operator", operators),
                AuthorField {
                    suffix: " at end".into(),
                    ..value
                },
            ]);
            let mut end = recipe(&format!("expect {read}"), Some(Keyword::Expect), comparison);
            end.label.push_str(" · at end");
            end.end_read = true;
            rows.push(end);
        }
        let mut fields = vec![AuthorField {
            suffix: format!(" = {read}"),
            ..field("Name", " ", AuthorValue::Name)
        }];
        fields.extend(args);
        let mut bind = recipe("let", Some(Keyword::Let), fields);
        bind.label = format!("let · {read}");
        rows.push(bind);
        rows
    }
    fn add_members(&mut self) {
        let reg = &self.sources.registry;
        for (role, ty) in &self.roles {
            let start = self.rows.len();
            let TypeLookup::Found(t) = reg.lookup(ty) else {
                let mut r = recipe(role.as_str(), None, vec![]);
                r.disabled = Some(AuthorIssue::at(
                    StatusWord::Unresolved.phrase(),
                    ty.as_str(),
                ));
                self.rows.push(r);
                continue;
            };
            let profile = sources_role(self.sources, role).filter(|_| !self.in_group);
            let unavailable = |group: &Option<Name>| {
                group.as_ref().and_then(|g| {
                    profile.filter(|r| !r.needs.contains(g)).map(|_| {
                        AuthorIssue::at(
                            Phrase::new("Capability unavailable", "능력을 쓸 수 없음"),
                            g.as_str(),
                        )
                    })
                })
            };
            for v in &t.verbs {
                let name = format!("{}.{}", role.as_str(), v.name.as_str());
                let mut item = recipe(&name, None, self.args(&v.params, Some(role)));
                item.disabled = unavailable(&v.group);
                self.rows.push(item);
            }
            for r in &t.readings {
                let first = self.rows.len();
                let src = format!("{}.{}", role.as_str(), r.name.as_str());
                for output in &r.fields {
                    let read = if r.fields.len() > 1 {
                        format!("{src}.{}", output.name.as_str())
                    } else {
                        src.clone()
                    };
                    self.rows.extend(self.reading_choices(
                        &read,
                        Some(&output.value_type),
                        r,
                        role,
                    ));
                }
                if r.fields.is_empty() && r.derived.is_some() {
                    self.rows.extend(self.reading_choices(&src, None, r, role));
                }
                for row in &mut self.rows[first..] {
                    row.disabled = unavailable(&r.group);
                }
            }
            for stream in &t.streams {
                let head = format!("start {}.{}", role.as_str(), stream.name.as_str());
                let mut args = self.args(&stream.params, Some(role));
                args.push(field("Handle", " as ", AuthorValue::Name));
                let mut item = recipe(&head, Some(Keyword::Start), args);
                item.disabled = unavailable(&stream.group);
                self.rows.push(item);
            }
            // Contract change P3-C1: a session starts as a stream does, and its `update` writes
            // the arguments the session declares in `update` after a handle.
            for session in &t.resources.sessions {
                let head = format!("start {}.{}", role.as_str(), session.name.as_str());
                let mut args = self.args(&session.params, Some(role));
                args.push(field("Handle", " as ", AuthorValue::Name));
                let mut item = recipe(&head, Some(Keyword::Start), args);
                item.disabled = unavailable(&session.group);
                self.rows.push(item);
                if session.update.is_empty() {
                    continue;
                }
                let updated: Vec<hbs_catalog::Param> = session
                    .params
                    .iter()
                    .filter(|param| session.update.contains(&param.name))
                    .cloned()
                    .collect();
                let mut fields = vec![field("Handle", " ", AuthorValue::Name)];
                fields.extend(self.args(&updated, Some(role)));
                let mut update = recipe("update", Some(Keyword::Update), fields);
                update.label = format!("update · {}.{}", role.as_str(), session.name.as_str());
                update.disabled = unavailable(&session.group);
                self.rows.push(update);
            }
            for vendor in reg
                .vendors()
                .actions
                .iter()
                .filter(|v| v.device_type == t.id)
            {
                let head = format!(
                    "{}.{}.{}",
                    role.as_str(),
                    vendor.vendor.as_str(),
                    vendor.action.as_str()
                );
                let mut row = recipe(&head, None, self.args(&vendor.params, Some(role)));
                row.disabled = pack_reason(reg, &vendor.pack);
                self.rows.push(row);
            }
            if self.extra.contains(role) {
                for row in &mut self.rows[start..] {
                    row.uses = Some((ty.clone(), role.clone()));
                }
            }
        }
    }
    fn command(&self, c: &CommandDef) -> AuthorChoice {
        let mut args = self.args(&c.params, None);
        if let CommandKind::Code { roles, .. } = &c.kind {
            for (role, ty) in roles {
                args.push(list(
                    role.as_str(),
                    &format!(" {}=", role.as_str()),
                    self.roles
                        .iter()
                        .filter(|(_, t)| *t == ty)
                        .map(|(name, _)| name.as_str().into()),
                ));
            }
        }
        let mut row = recipe(
            &format!("call {}", c.id.name.as_str()),
            Some(Keyword::Call),
            args,
        );
        // A pack's code command runs the pack's process, which only a pack that may start it
        // may run: allowed, in development or a product pack, as the pre-check and the host
        // take it (`packs::command::selected`; FX-DOC1 request 6d, package FX-GEN-W2). Its
        // declarative group is the pack's declarations, which a run of any state uses (`ux.md` 3
        // "허용되지 않은 팩"; GEN-X-07). Either can be chosen when it can run, with the pack's
        // state noted.
        if let CommandOrigin::Pack(pack) = &c.origin {
            let reason = pack_reason(&self.sources.registry, pack);
            if matches!(c.kind, CommandKind::Code { .. })
                && !runs_code(&self.sources.registry, pack)
            {
                row.disabled = reason;
            } else {
                row.note = reason;
            }
        }
        row
    }
    fn add_groups(&mut self) {
        let s = self.sources;
        for c in s.registry.commands() {
            if matches!(c.kind, CommandKind::Group | CommandKind::Code { .. }) {
                self.rows.push(self.command(c));
            }
        }
        let mut files = vec![(0, "")];
        let mut seen = HashSet::new();
        for (_, link) in &s.files[0].imports {
            if let hbs_plan::ImportTarget::File(i) = link {
                files.push((*i, ""));
            }
        }
        // The procedures the binding finds (judgment D-22; package FX-GEN-W2): of each layer's
        // procedure file, nearest layer first, its own groups and those its imports give, each
        // `dut.` name once (the nearer layer's group of a name stands for the farther one's).
        let nearest = s.profile.as_ref().and_then(|(_, procedures)| *procedures);
        for i in nearest.iter().chain(&s.farther) {
            files.push((*i, "dut."));
            if let Some(f) = s.files.get(*i) {
                for (_, link) in &f.imports {
                    if let hbs_plan::ImportTarget::File(j) = link {
                        files.push((*j, "dut."));
                    }
                }
            }
        }
        let mut procedures = HashSet::new();
        for (i, prefix) in files {
            if !seen.insert((i, prefix)) {
                continue;
            }
            let Some(f) = s.files.get(i) else {
                continue;
            };
            for node in &f.script.nodes {
                let NodeKind::Group(name) = &node.kind else {
                    continue;
                };
                let label = format!("{prefix}{}", name.value.as_str());
                if !prefix.is_empty() && !procedures.insert(label.clone()) {
                    continue;
                }
                let Some(name) = TypeName::new(&label) else {
                    continue;
                };
                let id = hbs_catalog::CommandId { name, major: None };
                let origin = if prefix.is_empty() {
                    CommandOrigin::ProjectFile
                } else {
                    CommandOrigin::DutProcedure
                };
                match hbs_catalog::group_command(id, node, &f.text, origin, &s.registry) {
                    Ok(c) => self.rows.push(self.command(&c)),
                    Err(_) => {
                        let mut r = recipe(&format!("call {label}"), Some(Keyword::Call), vec![]);
                        r.disabled = Some(AuthorIssue::at(
                            Phrase::new("Invalid group declaration", "그룹 선언 오류"),
                            &label,
                        ));
                        self.rows.push(r);
                    }
                }
            }
        }
    }
}
fn sources_role<'a>(sources: &'a FormSources, role: &Name) -> Option<&'a hbs_bench::Role> {
    sources
        .profile
        .as_ref()?
        .0
        .roles
        .iter()
        .find(|r| r.name == *role)
}
/// Whether the selected pack `id` may run its code commands: its state is one the host starts a
/// code command of (`Enabled`, `Development`, `Product`; `hbs_cli` `packs::command::selected`).
fn runs_code(reg: &hbs_catalog::Registry, id: &TypeName) -> bool {
    reg.packs().iter().any(|p| {
        p.selected
            && &p.id == id
            && matches!(
                p.state,
                PackState::Enabled | PackState::Development | PackState::Product
            )
    })
}
fn pack_reason(reg: &hbs_catalog::Registry, id: &TypeName) -> Option<AuthorIssue> {
    let pack = reg.packs().iter().find(|p| p.selected && &p.id == id);
    match pack {
        Some(p) if matches!(p.state, PackState::Enabled | PackState::Product) => None,
        Some(p) => {
            let state = match p.state {
                PackState::NotEnabled => StatusWord::NotPermitted,
                PackState::Changed => StatusWord::ChangedSinceApproval,
                PackState::Development => StatusWord::InDevelopment,
                PackState::ProductUnverified => StatusWord::ProductLocationUnverified,
                PackState::Enabled | PackState::Product => return None,
            };
            Some(AuthorIssue::at(state.phrase(), id.as_str()))
        }
        None => Some(issue("No selected pack", "선택한 팩이 없음")),
    }
}

impl Declared<'_> {
    fn keywords(&mut self) {
        use AuthorValue::{Literal, Name as NameField, Names, Title, Typed};
        use Keyword::*;
        let duration = || Typed(ValueType::Quantity(Dimension::Duration));
        let types: Vec<_> = self
            .sources
            .registry
            .types()
            .iter()
            .map(|d| d.id.name.as_str().to_string())
            .collect();
        for entry in hbs_catalog::KEYWORD_ENTRIES {
            let k = entry.keyword;
            let root = k.as_str();
            let fields = match k {
                Hbt => {
                    self.rows.push(recipe("hbt 1", Some(k), vec![]));
                    continue;
                }
                Uses => vec![
                    list("Type", " ", types.clone()),
                    field("Role", " ", NameField),
                ],
                Import => vec![field("Path", " ", AuthorValue::Path)],
                Test | About | Step => vec![AuthorField {
                    required: k != Step,
                    ..field("Title", " ", Title)
                }],
                Group | Id => vec![field("Name", " ", NameField)],
                Tags | Duts | Needs => vec![field("Names", " ", Names)],
                On => {
                    self.rows.push(recipe(
                        "on fail",
                        Some(k),
                        vec![words("Action", &["stop", "continue"])],
                    ));
                    continue;
                }
                Setup | Teardown => vec![],
                Wait | Within | Slot => vec![field("Duration", " ", duration())],
                Repeat => vec![field("Count", " ", Typed(ValueType::Int))],
                For => {
                    self.rows.push(recipe(
                        "for each",
                        Some(k),
                        vec![
                            field("Variable", " ", NameField),
                            field("Values", " in ", Literal),
                        ],
                    ));
                    continue;
                }
                In => vec![field("Values", " ", Literal)],
                Param => {
                    let mut choices = vec![
                        "bool".into(),
                        "int".into(),
                        "text".into(),
                        "bytes".into(),
                        "address".into(),
                        "path".into(),
                        "image".into(),
                    ];
                    for u in self.sources.units.units() {
                        if let Some(name) = self.sources.units.dimension_name(&u.dimension)
                            && !choices.iter().any(|s| s == name)
                        {
                            choices.push(name.to_owned());
                        }
                    }
                    choices.extend(types.iter().cloned());
                    vec![field("Name", " ", NameField), list("Type", " ", choices)]
                }
                Stop | Attach => vec![field("Handle", " ", NameField)],
                // The person lines (FX-ASK2): a quoted question or instruction (design 6.6).
                Ask => vec![field("Question", " ", Typed(ValueType::Text))],
                Operator => vec![field("Instruction", " ", Typed(ValueType::Text))],
                Expect | Then | Always | Never | Watch | Let | Start | Update | Call => {
                    if !self.rows.iter().any(|r| r.syntax == Some(k)) {
                        let mut row = recipe(root, Some(k), vec![]);
                        row.disabled = Some(issue("No matching declarations", "맞는 선언 없음"));
                        self.rows.push(row);
                    }
                    continue;
                }
            };
            self.rows.push(recipe(root, Some(k), fields));
        }
    }
}
impl FormSources {
    /// Check a proposed insertion with the normal binder, retaining diagnostics from
    /// unchanged bytes. A pre-existing error elsewhere cannot suppress a new error here.
    fn check_insertion(&self, edit: &EditPlan) -> Result<(), AuthorIssue> {
        let file = self
            .files
            .first()
            .ok_or_else(|| issue("No current document", "현재 문서가 없음"))?;
        let mut buffer = hbs_text::TextBuffer::new((*file.text).clone());
        buffer
            .apply(&edit.patches)
            .map_err(|_| issue("Source text ranges changed", "원문 범위가 바뀜"))?;
        let doc = buffer.snapshot();
        let script = hbs_script::parse(&doc);
        let digest = hbs_files::digest(doc.as_bytes());
        // The analysis's input put together again around the edited document by the one
        // function (`hbs_plan::assemble`, package FX-GEN-W2): its farther layers' procedure files
        // (judgment D-22), every listed profile's own procedure files (judgment D-19), and the
        // pack group files the edited document's calls reach.
        let result = self
            .with_assembled((&doc, &script, &digest), crate::derived::plan_of)
            .map_err(|hbs_plan::ReachError::OfferedTwice { id }| {
                AuthorIssue::at(
                    Phrase::new(
                        "Multiple files declare the same pack group",
                        "둘 이상의 파일이 같은 팩 그룹을 선언함",
                    ),
                    id.as_text(),
                )
            })?;
        // Root structural insertion is one patch. Boundaries can touch an
        // adjacent unchanged line; compare the original physical line identity.
        let spans = hbs_text::changed_lines(&file.text, &doc)
            .map_err(|_| issue("Comparison limit exceeded", "비교 한도를 넘음"))?;
        let introduced = result
            .diagnostics()
            .iter()
            // Contract change P3-C1 (package P3-N1): the stage refusal `not-in-this-stage` refuses
            // to run a plan with a session, an aggregate or a secret; writing the line is allowed,
            // and the problem list shows the refusal (the exception SLOT-N1 had for slots).
            .filter(|d| {
                !matches!(
                    d.kind.0,
                    "empty-block" | "empty-window" | "not-in-this-stage"
                )
            })
            .filter(|d| {
                matches!(
                    d.severity,
                    hbs_schema::Severity::Error | hbs_schema::Severity::Unresolved
                )
            })
            .filter(|d| {
                spans.iter().any(|change| {
                    change.after.start < d.range.end && d.range.start < change.after.end
                })
            })
            .map(|d| {
                let reason = match d.kind.0 {
                    "limit-exceeded" => {
                        Phrase::new("Value exceeds the DUT limit", "값이 DUT 한계를 넘음")
                    }
                    "range-exceeded" => Phrase::new(
                        "Value outside the declared range",
                        "값이 선언 범위를 벗어남",
                    ),
                    "dimension-mismatch" => {
                        Phrase::new("Unit dimension does not match", "단위 차원이 맞지 않음")
                    }
                    _ if d.severity == hbs_schema::Severity::Unresolved => {
                        StatusWord::Unresolved.phrase()
                    }
                    _ => Phrase::new(
                        "Invalid declaration or argument",
                        "선언 또는 인자가 올바르지 않음",
                    ),
                };
                (reason, doc.text(d.range).unwrap_or("").to_owned())
            })
            .collect::<Vec<_>>();
        if introduced.is_empty() {
            Ok(())
        } else {
            Err(AuthorIssue(introduced))
        }
    }
}

/// `line:column` of the byte `offset` of `text`, both 1-based, the column in Unicode scalars
/// from the line's start; an offset at the end of the text is after its last line.
fn place_of(text: &hbs_text::TextDocument, offset: usize) -> String {
    let lines = text.lines();
    let index = lines
        .partition_point(|line| line.range.end <= offset)
        .min(lines.len().saturating_sub(1));
    match lines.get(index) {
        Some(line) if offset >= line.range.start && offset < line.range.end => {
            let column = text
                .as_str()
                .get(line.range.start..offset)
                .map_or(0, |head| head.chars().count());
            format!("{}:{}", line.number, column + 1)
        }
        _ => format!("{}:1", lines.len() + 1),
    }
}
