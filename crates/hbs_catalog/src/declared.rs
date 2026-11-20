//! What a type file declares, read from the keys of its tree before anything is decoded, so
//! that every name reference resolves against the table keys as written (section 5.1,
//! principle 4) whatever the content of the table it points to.
//!
//! Where the place of a declaration is itself broken (a `verb` that is not a table, an item of
//! `limit_kinds` that is not a string), the set of names there is not known, and a reference
//! into it is not checked: that check would lean on a value that already has its finding
//! (principle 3).

use hbs_schema::{TreeEntry, TreeKind, TreeTable};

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
    fn absent() -> Written<'t> {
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
    fn keys(entry: Option<&'t TreeEntry>) -> Written<'t> {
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
    fn items(entry: Option<&'t TreeEntry>) -> Written<'t> {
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
}

/// What the values of a reading are, by the first of `unit`, `values` and `field` written in
/// its table: that one is kept and the later ones are conflicts (section 4.2).
#[derive(Clone, Debug)]
pub(crate) enum Shape<'t> {
    /// `unit` or `values`: one field with the reading's own name.
    Single,
    /// `field`: these fields.
    Fields(Written<'t>),
    /// The table is not read (not a table, an event) or its values are not declared.
    Unknown,
}

/// The names a type file declares.
pub(crate) struct Declared<'t> {
    pub(crate) limit_kinds: Written<'t>,
    pub(crate) verbs: Written<'t>,
    pub(crate) readings: Written<'t>,
    pub(crate) state: Written<'t>,
    pub(crate) inputs: Written<'t>,
    /// Each verb and the tree value of its table.
    verb_tables: Vec<(&'t str, &'t TreeKind)>,
    /// Each reading and its shape.
    shapes: Vec<(&'t str, Shape<'t>)>,
}

impl<'t> Declared<'t> {
    pub(crate) fn of(root: &'t TreeTable) -> Declared<'t> {
        let members = |key: &str| match root.get(key).map(|entry| &entry.value.kind) {
            Some(TreeKind::Table(table)) => table.entries.iter().collect(),
            _ => Vec::new(),
        };
        let verb_tables = members("verb")
            .into_iter()
            .map(|entry: &TreeEntry| (entry.key.as_str(), &entry.value.kind))
            .collect();
        let shapes = members("reading")
            .into_iter()
            .map(|entry: &TreeEntry| (entry.key.as_str(), shape(&entry.value.kind)))
            .collect();
        let (state, inputs) = match root.get("twin").map(|entry| &entry.value.kind) {
            Some(TreeKind::Table(twin)) => (
                Written::keys(twin.get("state")),
                Written::keys(twin.get("input")),
            ),
            _ => (Written::broken(), Written::broken()),
        };
        Declared {
            limit_kinds: Written::items(root.get("limit_kinds")),
            verbs: Written::keys(root.get("verb")),
            readings: Written::keys(root.get("reading")),
            state,
            inputs,
            verb_tables,
            shapes,
        }
    }

    /// The parameters of a verb as its `param` table declares them. Unknown when the verb is
    /// not declared or its table or `param` is broken.
    pub(crate) fn params(&self, verb: &str) -> Written<'t> {
        match self.verb_tables.iter().find(|(key, _)| *key == verb) {
            Some((_, TreeKind::Table(table))) => Written::keys(table.get("param")),
            _ => Written::broken(),
        }
    }

    /// The shape of a reading. Unknown when the reading is not declared.
    pub(crate) fn shape(&self, reading: &str) -> &Shape<'t> {
        match self.shapes.iter().find(|(key, _)| *key == reading) {
            Some((_, shape)) => shape,
            None => &Shape::Unknown,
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

/// The shape of a reading's tree value.
fn shape(kind: &TreeKind) -> Shape<'_> {
    let TreeKind::Table(table) = kind else {
        return Shape::Unknown;
    };
    if let Some(TreeKind::Text(class)) = table.get("class").map(|entry| &entry.value.kind)
        && class == "event"
    {
        return Shape::Unknown;
    }
    let kept = ["unit", "values", "field"]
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
