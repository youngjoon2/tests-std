//! What a type file declares, read from the keys of its tree before anything is decoded, so
//! that every name reference resolves against the table keys as written (section 5.1,
//! principle 4) whatever the content of the table it points to.
//!
//! Where the place of a declaration is itself broken (a `verb` that is not a table, an item of
//! `limit_kinds` that is not a string), the set of names there is not known, and a reference
//! into it is not checked: that check would lean on a value that already has its finding
//! (principle 3).
//!
//! The members of a type stand at the root and in the groups (`[group.<g>.verb.<v>]`): both
//! are one name space (`hbs_catalog.md` 16.1), so every member list here holds both.

use hbs_schema::{TreeEntry, TreeKind, TreeTable};
use hbs_script::{Operand, parse_condition};

/// Whether a name is declared at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lookup {
    Declared,
    Undeclared,
    /// The place is broken, so it is not known.
    Unknown,
}

/// The names written at one place, and whether that is all of them.
#[derive(Clone, Debug)]
pub(crate) struct Written<'t> {
    names: Vec<&'t str>,
    complete: bool,
}

impl<'t> Written<'t> {
    pub(crate) fn absent() -> Written<'t> {
        Written {
            names: Vec::new(),
            complete: true,
        }
    }

    pub(crate) fn broken() -> Written<'t> {
        Written {
            names: Vec::new(),
            complete: false,
        }
    }

    /// The keys of an optional table: none when it is absent, unknown when it is not a table.
    pub(crate) fn keys(entry: Option<&'t TreeEntry>) -> Written<'t> {
        match entry.map(|entry| &entry.value.kind) {
            None => Written::absent(),
            Some(TreeKind::Table(table)) => Written {
                names: table
                    .entries
                    .iter()
                    .map(|entry| entry.key.as_str())
                    .collect(),
                complete: true,
            },
            Some(_) => Written::broken(),
        }
    }

    /// The strings of an optional array: none when it is absent, unknown where it is not an
    /// array of strings.
    pub(crate) fn items(entry: Option<&'t TreeEntry>) -> Written<'t> {
        match entry.map(|entry| &entry.value.kind) {
            None => Written::absent(),
            Some(TreeKind::Array(items)) => {
                let mut written = Written::absent();
                for item in items {
                    match &item.kind {
                        TreeKind::Text(text) => written.names.push(text),
                        _ => written.complete = false,
                    }
                }
                written
            }
            Some(_) => Written::broken(),
        }
    }

    pub(crate) fn lookup(&self, name: &str) -> Lookup {
        if self.names.contains(&name) {
            Lookup::Declared
        } else if self.complete {
            Lookup::Undeclared
        } else {
            Lookup::Unknown
        }
    }

    /// The names as written, in order.
    pub(crate) fn names(&self) -> &[&'t str] {
        &self.names
    }

    /// Whether the names are all the names of the place.
    pub(crate) fn is_complete(&self) -> bool {
        self.complete
    }
}

/// The class of a reading as its `class` writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Level,
    Event,
    /// Absent, not a string, or not a class word.
    Unknown,
}

/// What the values of a reading are, by the first of `unit`, `values`, `type` and `field`
/// written in its table: that one is kept and the later ones are conflicts (section 4.2).
#[derive(Clone, Debug)]
pub(crate) enum Shape<'t> {
    /// `unit`, `values` or `type`: one field with the reading's own name.
    Single,
    /// `field`: these fields.
    Fields(Written<'t>),
    /// `from` or `extract`: a reading the engine computes, without fields.
    Derived,
    /// The table is not a table or its values are not declared.
    Unknown,
}

impl Shape<'_> {
    /// Whether `field` is a field of a reading `reading` of this shape.
    pub(crate) fn field(&self, reading: &str, field: &str) -> Lookup {
        match self {
            Shape::Single if field == reading => Lookup::Declared,
            Shape::Single | Shape::Derived => Lookup::Undeclared,
            Shape::Fields(fields) => fields.lookup(field),
            Shape::Unknown => Lookup::Unknown,
        }
    }

    /// The one field of a reading of this shape, when it has exactly one.
    pub(crate) fn only_field<'r>(&'r self, reading: &'r str) -> Option<&'r str> {
        match self {
            Shape::Single => Some(reading),
            Shape::Fields(fields) => match fields.names() {
                [one] if fields.complete => Some(one),
                _ => None,
            },
            Shape::Derived | Shape::Unknown => None,
        }
    }
}

/// One verb as written.
#[derive(Clone, Debug)]
pub(crate) struct VerbDeclared<'t> {
    pub(crate) name: &'t str,
    /// The keys of its `param` table.
    pub(crate) params: Written<'t>,
    /// Each parameter with the text of its `type`, when that is a string.
    param_types: Vec<(&'t str, Option<&'t str>)>,
    /// `pair` as written: absent, a string, or not known.
    pub(crate) pair: Written<'t>,
    /// The entry of `pair`, for the range of the finding on a pair.
    pub(crate) pair_entry: Option<&'t TreeEntry>,
    pub(crate) requires_fresh: Written<'t>,
    /// `confirmed_by` as written: absent, a string, or not known.
    pub(crate) confirmed_by: Written<'t>,
}

/// One reading as written.
#[derive(Clone, Debug)]
pub(crate) struct ReadingDeclared<'t> {
    pub(crate) name: &'t str,
    pub(crate) class: Class,
    pub(crate) shape: Shape<'t>,
    pub(crate) params: Written<'t>,
    /// `default_field` when it is a string.
    pub(crate) default_field: Option<&'t str>,
    /// Each field with the words of its enumeration (`values`), when it declares one.
    words: Vec<(&'t str, Written<'t>)>,
}

/// The safe state as written, for the rules that look at the safe verbs (16.3, 16.9).
#[derive(Clone, Debug)]
pub(crate) enum SafeForm<'t> {
    /// `safe = "none"`.
    None,
    /// The fixed safe state or the positions: every verb a position sends, the left names of
    /// their confirming conditions (`None` when one does not read as a bare name), and whether
    /// a position sends nothing.
    Positions {
        verbs: Vec<&'t str>,
        confirms: Option<Vec<String>>,
        nothing: bool,
    },
    /// Not readable as written.
    Unknown,
}

/// The names a type file declares.
pub(crate) struct Declared<'t> {
    pub(crate) limit_kinds: Written<'t>,
    /// The verb names of the root and of every group.
    pub(crate) verbs: Written<'t>,
    pub(crate) readings: Written<'t>,
    pub(crate) streams: Written<'t>,
    pub(crate) groups: Written<'t>,
    /// The unit symbols of the root's `unit` table.
    pub(crate) units: Written<'t>,
    pub(crate) state: Written<'t>,
    pub(crate) inputs: Written<'t>,
    pub(crate) tables: Written<'t>,
    pub(crate) safe: SafeForm<'t>,
    verb_list: Vec<VerbDeclared<'t>>,
    reading_list: Vec<ReadingDeclared<'t>>,
}

/// The member entries of one kind (`verb`, `reading`, `stream`) at the root and in every
/// group, and whether that is all of them.
pub(crate) fn members<'t>(root: &'t TreeTable, kind: &str) -> (Vec<&'t TreeEntry>, bool) {
    let mut entries = Vec::new();
    let mut complete = take_members(root, kind, &mut entries);
    match root.get("group").map(|entry| &entry.value.kind) {
        None => {}
        Some(TreeKind::Table(groups)) => {
            for group in &groups.entries {
                match &group.value.kind {
                    TreeKind::Table(group) => complete &= take_members(group, kind, &mut entries),
                    _ => complete = false,
                }
            }
        }
        Some(_) => complete = false,
    }
    (entries, complete)
}

/// The member entries of one kind of one table; `false` when that place is broken.
fn take_members<'t>(table: &'t TreeTable, kind: &str, into: &mut Vec<&'t TreeEntry>) -> bool {
    match table.get(kind).map(|entry| &entry.value.kind) {
        None => true,
        Some(TreeKind::Table(members)) => {
            into.extend(members.entries.iter());
            true
        }
        Some(_) => false,
    }
}

fn names_of<'t>(entries: &[&'t TreeEntry], complete: bool) -> Written<'t> {
    Written {
        names: entries.iter().map(|entry| entry.key.as_str()).collect(),
        complete,
    }
}

/// The text of a string value of a table, when it is one.
fn text_of<'t>(table: &'t TreeTable, key: &str) -> Option<&'t str> {
    match table.get(key).map(|entry| &entry.value.kind) {
        Some(TreeKind::Text(text)) => Some(text),
        _ => None,
    }
}

/// An optional string entry as written: absent is none, a string is that one name, any other
/// value is not known.
fn one_text<'t>(table: &'t TreeTable, key: &str) -> Written<'t> {
    match table.get(key).map(|entry| &entry.value.kind) {
        None => Written::absent(),
        Some(TreeKind::Text(text)) => Written {
            names: vec![text],
            complete: true,
        },
        Some(_) => Written::broken(),
    }
}

impl<'t> Declared<'t> {
    pub(crate) fn of(root: &'t TreeTable) -> Declared<'t> {
        let (verb_entries, verbs_complete) = members(root, "verb");
        let (reading_entries, readings_complete) = members(root, "reading");
        let (stream_entries, streams_complete) = members(root, "stream");
        let verb_list = verb_entries.iter().map(|entry| verb_of(entry)).collect();
        let reading_list = reading_entries
            .iter()
            .map(|entry| reading_of(entry))
            .collect();
        let twin = match root.get("twin").map(|entry| &entry.value.kind) {
            Some(TreeKind::Table(twin)) => Some(twin),
            _ => None,
        };
        let twin_keys = |key: &str| match twin {
            Some(twin) => Written::keys(twin.get(key)),
            None => Written::broken(),
        };
        Declared {
            limit_kinds: Written::items(root.get("limit_kinds")),
            verbs: names_of(&verb_entries, verbs_complete),
            readings: names_of(&reading_entries, readings_complete),
            streams: names_of(&stream_entries, streams_complete),
            groups: Written::keys(root.get("group")),
            units: Written::keys(root.get("unit")),
            state: twin_keys("state"),
            inputs: twin_keys("input"),
            tables: twin_keys("table"),
            safe: safe_of(root.get("safe")),
            verb_list,
            reading_list,
        }
    }

    /// Every verb as written, root first.
    pub(crate) fn verb_list(&self) -> &[VerbDeclared<'t>] {
        &self.verb_list
    }

    fn verb(&self, name: &str) -> Option<&VerbDeclared<'t>> {
        self.verb_list.iter().find(|verb| verb.name == name)
    }

    pub(crate) fn reading(&self, name: &str) -> Option<&ReadingDeclared<'t>> {
        self.reading_list
            .iter()
            .find(|reading| reading.name == name)
    }

    /// The parameters of a verb as its `param` table declares them. Unknown when the verb is
    /// not declared or its table or `param` is broken.
    pub(crate) fn params(&self, verb: &str) -> Written<'t> {
        match self.verb(verb) {
            Some(verb) => verb.params.clone(),
            None => Written::broken(),
        }
    }

    /// Whether `text` is a word of the enumeration a field of a reading declares (`values`).
    pub(crate) fn is_field_word(&self, reading: &str, field: &str, text: &str) -> bool {
        self.reading(reading).is_some_and(|reading| {
            reading
                .words
                .iter()
                .any(|(name, words)| *name == field && words.lookup(text) == Lookup::Declared)
        })
    }

    /// The parameters of a reading. Unknown when the reading is not declared.
    pub(crate) fn reading_params(&self, reading: &str) -> Written<'t> {
        match self.reading(reading) {
            Some(reading) => reading.params.clone(),
            None => Written::broken(),
        }
    }

    /// Whether `param` is a duration parameter of `verb`: a parameter whose `type` is
    /// `duration`.
    pub(crate) fn duration_param(&self, verb: &str, param: &str) -> Lookup {
        let Some(verb) = self.verb(verb) else {
            return Lookup::Unknown;
        };
        match verb.params.lookup(param) {
            Lookup::Declared => {}
            other => return other,
        }
        match verb.param_types.iter().find(|(name, _)| *name == param) {
            Some((_, Some("duration"))) => Lookup::Declared,
            Some((_, Some(_))) => Lookup::Undeclared,
            _ => Lookup::Unknown,
        }
    }

    /// The shape of a reading. Unknown when the reading is not declared.
    pub(crate) fn shape(&self, reading: &str) -> &Shape<'t> {
        match self.reading(reading) {
            Some(reading) => &reading.shape,
            None => &Shape::Unknown,
        }
    }

    /// A reading of the class `class`: undeclared when there is no such reading or it is of
    /// the other class, unknown when its class or the list is not known.
    pub(crate) fn reading_of_class(&self, name: &str, class: Class) -> Lookup {
        match self.readings.lookup(name) {
            Lookup::Declared => match self.reading(name).map(|reading| reading.class) {
                Some(found) if found == class => Lookup::Declared,
                Some(Class::Unknown) | None => Lookup::Unknown,
                Some(_) => Lookup::Undeclared,
            },
            other => other,
        }
    }

    /// A level reading of one value: what a safe state confirms with.
    pub(crate) fn single_level(&self, name: &str) -> Lookup {
        match self.reading_of_class(name, Class::Level) {
            Lookup::Declared => match self.shape(name) {
                Shape::Single => Lookup::Declared,
                Shape::Fields(_) | Shape::Derived => Lookup::Undeclared,
                Shape::Unknown => Lookup::Unknown,
            },
            other => other,
        }
    }

    /// An event reading with fields, not derived: what a twin may emit.
    pub(crate) fn emitted(&self, name: &str) -> Lookup {
        match self.reading_of_class(name, Class::Event) {
            Lookup::Declared => match self.shape(name) {
                Shape::Derived => Lookup::Undeclared,
                Shape::Unknown => Lookup::Unknown,
                Shape::Single | Shape::Fields(_) => Lookup::Declared,
            },
            other => other,
        }
    }

    /// A state variable or an input.
    pub(crate) fn var(&self, name: &str) -> Lookup {
        match (self.state.lookup(name), self.inputs.lookup(name)) {
            (Lookup::Declared, _) | (_, Lookup::Declared) => Lookup::Declared,
            (Lookup::Undeclared, Lookup::Undeclared) => Lookup::Undeclared,
            _ => Lookup::Unknown,
        }
    }
}

fn verb_of(entry: &TreeEntry) -> VerbDeclared<'_> {
    let TreeKind::Table(table) = &entry.value.kind else {
        return VerbDeclared {
            name: &entry.key,
            params: Written::broken(),
            param_types: Vec::new(),
            pair: Written::broken(),
            pair_entry: None,
            requires_fresh: Written::broken(),
            confirmed_by: Written::broken(),
        };
    };
    let param_types = match table.get("param").map(|entry| &entry.value.kind) {
        Some(TreeKind::Table(params)) => params
            .entries
            .iter()
            .map(|param| {
                let written = match &param.value.kind {
                    TreeKind::Table(param) => text_of(param, "type"),
                    _ => None,
                };
                (param.key.as_str(), written)
            })
            .collect(),
        _ => Vec::new(),
    };
    VerbDeclared {
        name: &entry.key,
        params: Written::keys(table.get("param")),
        param_types,
        pair: one_text(table, "pair"),
        pair_entry: table.get("pair"),
        requires_fresh: Written::items(table.get("requires_fresh")),
        confirmed_by: one_text(table, "confirmed_by"),
    }
}

fn reading_of(entry: &TreeEntry) -> ReadingDeclared<'_> {
    let TreeKind::Table(table) = &entry.value.kind else {
        return ReadingDeclared {
            name: &entry.key,
            class: Class::Unknown,
            shape: Shape::Unknown,
            params: Written::broken(),
            default_field: None,
            words: Vec::new(),
        };
    };
    let class = match text_of(table, "class") {
        Some("level") => Class::Level,
        Some("event") => Class::Event,
        _ => Class::Unknown,
    };
    // `from` and `extract` make a derived event; a level does not take them.
    let derived =
        class != Class::Level && (table.get("from").is_some() || table.get("extract").is_some());
    let mut words = Vec::new();
    if table.get("values").is_some() {
        words.push((entry.key.as_str(), Written::items(table.get("values"))));
    }
    if let Some(TreeKind::Table(fields)) = table.get("field").map(|entry| &entry.value.kind) {
        for field in &fields.entries {
            if let TreeKind::Table(field_table) = &field.value.kind
                && field_table.get("values").is_some()
            {
                words.push((
                    field.key.as_str(),
                    Written::items(field_table.get("values")),
                ));
            }
        }
    }
    ReadingDeclared {
        name: &entry.key,
        class,
        shape: if derived {
            Shape::Derived
        } else {
            shape(table)
        },
        params: Written::keys(table.get("param")),
        default_field: text_of(table, "default_field"),
        words,
    }
}

/// The shape of a reading's table that is not derived.
fn shape(table: &TreeTable) -> Shape<'_> {
    let kept = ["unit", "values", "type", "field"]
        .into_iter()
        .filter_map(|key| table.get(key))
        .min_by_key(|entry| entry.key_range.start);
    match kept {
        None => Shape::Unknown,
        Some(entry) if entry.key == "field" => match &entry.value.kind {
            TreeKind::Table(fields) if !fields.entries.is_empty() => {
                Shape::Fields(Written::keys(Some(entry)))
            }
            _ => Shape::Unknown,
        },
        Some(_) => Shape::Single,
    }
}

/// The safe state as written.
fn safe_of(entry: Option<&TreeEntry>) -> SafeForm<'_> {
    let Some(entry) = entry else {
        return SafeForm::Unknown;
    };
    let table = match &entry.value.kind {
        TreeKind::Text(text) if text == "none" => return SafeForm::None,
        TreeKind::Table(table) => table,
        _ => return SafeForm::Unknown,
    };
    match safe_shape(table) {
        SafeShape::Fixed => reach(table)
            .map(|(verb, confirm)| SafeForm::Positions {
                verbs: vec![verb],
                confirms: confirm.map(|confirm| vec![confirm]),
                nothing: false,
            })
            .unwrap_or(SafeForm::Unknown),
        SafeShape::ByRole => {
            let Some(TreeKind::Table(positions)) =
                table.get("position").map(|entry| &entry.value.kind)
            else {
                return SafeForm::Unknown;
            };
            let mut verbs = Vec::new();
            let mut confirms = Some(Vec::new());
            let mut nothing = false;
            for position in &positions.entries {
                let TreeKind::Table(position) = &position.value.kind else {
                    return SafeForm::Unknown;
                };
                if position.get("verb").is_none() && position.get("confirm").is_none() {
                    nothing = true;
                    continue;
                }
                let Some((verb, confirm)) = reach(position) else {
                    return SafeForm::Unknown;
                };
                verbs.push(verb);
                confirms = match (confirms, confirm) {
                    (Some(mut all), Some(confirm)) => {
                        all.push(confirm);
                        Some(all)
                    }
                    _ => None,
                };
            }
            SafeForm::Positions {
                verbs,
                confirms,
                nothing,
            }
        }
    }
}

/// The two forms of a safe table (`hbs_catalog.md` 16.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SafeShape {
    /// `{ verb, confirm }`.
    Fixed,
    /// `{ position, default }`.
    ByRole,
}

/// The form of a safe table: the form of the first of `verb`, `confirm`, `position` and
/// `default` written in it. A table with none of them is the fixed form, whose keys it lacks.
pub(crate) fn safe_shape(table: &TreeTable) -> SafeShape {
    let first = table
        .entries
        .iter()
        .filter(|entry| SAFE_KEYS.contains(&entry.key.as_str()))
        .min_by_key(|entry| entry.key_range.start);
    match first.map(|entry| entry.key.as_str()) {
        Some("position" | "default") => SafeShape::ByRole,
        _ => SafeShape::Fixed,
    }
}

/// The keys of the two forms of a safe table.
const SAFE_KEYS: [&str; 4] = ["verb", "confirm", "position", "default"];

/// The verb of a table that reaches a safe state, and the left name of its confirming
/// condition when that reads as a bare name. `None` when the verb is not a string.
fn reach(table: &TreeTable) -> Option<(&str, Option<String>)> {
    let verb = text_of(table, "verb")?;
    let confirm = text_of(table, "confirm").and_then(|text| match parse_condition(text) {
        Ok(condition) => match condition.left {
            Operand::Bare(left) => Some(left.value.as_str().to_owned()),
            _ => None,
        },
        Err(_) => None,
    });
    Some((verb, confirm))
}
