//! The names of a test file and where they are declared (contract change UXR-C2, ADR 0071
//! decision 3; `ux.md` 4.9 「선언으로 가기」, 「쓰는 곳 찾기」; package UXR-NAV;
//! `hbs_plan.md` 19).
//!
//! [`name_uses`] lists every name of one file of a plan input that a line declares elsewhere:
//! the group a `call` names, a role (of a `uses` line, an action, a source, a `start` line),
//! a `$dut.` value and the file of an `import` line, each with the declaration the binding
//! finds for it. The binding is the plan's own: the name space of a file, the procedure files
//! of the profile's layers, the pack groups of the registry (the binder's lookups). Nothing is
//! found from the look of a name: a name the binding does not resolve is [`Declared::Unknown`],
//! never the declaration of a similar name. [`declared_names`] lists the names of one kind that
//! are declared where the use stands, in the order of their declarations: the candidates a
//! person chooses from (`ux.md` 4.9 「후보 목록」); none is chosen here.
//!
//! The kinds of names that have no declaration to go to (a type, a verb, a reading, a unit, a
//! keyword, a handle) are not listed, and neither is a code command (a command of a pack, not a
//! line of a file). Pure: no IO; the places in a DUT profile are paths of its items, which the
//! caller finds in the profile's files.

use std::collections::HashMap;

use hbs_bench::DutValue;
use hbs_catalog::{CommandKind, CommandLookup, TypeLookup};
use hbs_schema::{Name, TypeName};
use hbs_script::{Call, Node, NodeKind, Operand, ParamType, TokenClass, tokens};
use hbs_text::{ByteRange, LineId};

use crate::bind::Binder;
use crate::expand::Procedure;
use crate::input::{ImportTarget, PlanInput, ProcedureLayers};

/// What kind of name a [`NameUse`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NameKind {
    /// The group a `call` names, or the name of a `group` line.
    Group,
    /// A role: of a `uses` line, an action, a source or a `start` line.
    Role,
    /// A `$dut.` value; the name is its path after `$dut.`.
    DutValue,
    /// The path of an `import` line.
    Import,
}

/// An item of the DUT profile and the keys of the place in it, from the root of the file that
/// wrote the item: the role `probe` is the item `role.probe` at `["role", "probe"]`, the value
/// `$dut.rail.vbat.max` the item `rail.vbat` at `["rail", "vbat", "max"]`. Which file of the
/// profile's chain wrote the item is `DutProfile::source_of(item)` (the leaf's when `None`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProfilePlace {
    pub item: String,
    pub keys: Vec<String>,
}

/// Where the binding finds the declaration of a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Declared {
    /// A line of a file of the input, by its index in [`PlanInput::files`]: a `group` line, or
    /// the `param` line of a role parameter of the group the use stands in. `name` is the name
    /// the line declares: the group's name, or `<group>.<param>` for a parameter.
    Line {
        file: usize,
        line: LineId,
        name: String,
    },
    /// An item of the DUT profile of the input.
    Profile(ProfilePlace),
    /// The file an `import` line reaches, by its index in [`PlanInput::files`].
    File { file: usize },
    /// A role or a `$dut.` value of a file level, and the input has no DUT profile: where it is
    /// declared is not known without one (`ux.md` 4.9: `쓸 수 없음(DUT 프로필을 고르지 않음)`).
    NeedsProfile,
    /// The binding does not resolve the name (`알 수 없음`): nothing is declared under it where
    /// it stands, two declarations share it, or the `import` line's file is not there.
    Unknown,
}

/// One name of a file and its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameUse {
    pub kind: NameKind,
    /// The name as written: `power_up`, `dut.reset`, `acme.adc_read`, `main`, `rail.vbat.max`,
    /// the path of an `import` line as read.
    pub name: String,
    /// The bytes of the name in the file's document: for a `$dut.` value its path after
    /// `$dut.`, for an `import` line the quoted path.
    pub range: ByteRange,
    pub line: LineId,
    /// The line declares the name (`group NAME`): it is not a use of it.
    pub declaration: bool,
    pub declared: Declared,
}

/// One name of a kind that is declared where a use stands: a candidate of `ux.md` 4.9.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredName {
    /// The name as a use would write it (`dut.reset`, `rail.vbat.max`).
    pub name: String,
    pub declared: Declared,
}

/// Every name of file `file` of `input` that has a declaration to go to, in the order of the
/// file's bytes, with the declaration the binding finds for it (`ux.md` 4.9). `layers` are the
/// procedure files of the farther layers of the input's profiles, as [`form`](crate::form)
/// takes them. A file that is not in `input` has none.
pub fn name_uses<'a>(
    input: &PlanInput<'a>,
    layers: ProcedureLayers<'_>,
    file: usize,
) -> Vec<NameUse> {
    let Some(source) = input.files.get(file) else {
        return Vec::new();
    };
    let script: &'a hbs_script::Script = source.script;
    let document: &'a hbs_text::TextDocument = source.document;
    let Some(map) = identity_map(input) else {
        return Vec::new();
    };
    let mut binder = Binder::with_layers(input, layers, &map, 0);
    binder.role_file = file;
    let mut found = Vec::new();
    // The enclosing group of each line, for its roles.
    let mut groups: Vec<(LineId, Option<&Node>)> = Vec::new();
    walk(&script.nodes, None, &mut |node, group| {
        groups.push((node.line, group));
        match &node.kind {
            NodeKind::Import(path) => {
                let declared = match source
                    .imports
                    .iter()
                    .find(|(line, _)| *line == node.line)
                    .map(|(_, target)| target)
                {
                    Some(ImportTarget::File(index)) if *index < input.files.len() => {
                        Declared::File { file: *index }
                    }
                    _ => Declared::Unknown,
                };
                found.push(NameUse {
                    kind: NameKind::Import,
                    name: path.value.clone(),
                    range: path.range,
                    line: node.line,
                    declaration: false,
                    declared,
                });
            }
            NodeKind::Group(name) if group.is_none() => found.push(NameUse {
                kind: NameKind::Group,
                name: name.value.as_str().to_owned(),
                range: name.range,
                line: node.line,
                declaration: true,
                declared: Declared::Line {
                    file,
                    line: node.line,
                    name: name.value.as_str().to_owned(),
                },
            }),
            _ => {
                for call in calls_of(node) {
                    if let Some(declared) = call_declared(input, &mut binder, file, call) {
                        found.push(NameUse {
                            kind: NameKind::Group,
                            name: call.name.value.as_str().to_owned(),
                            range: call.name.range,
                            line: node.line,
                            declaration: false,
                            declared,
                        });
                    }
                }
            }
        }
    });
    let groups: HashMap<LineId, Option<&Node>> = groups.into_iter().collect();
    let lines = document.lines();
    for token in tokens(document, script) {
        let Some(text) = document.text(token.range) else {
            continue;
        };
        // The line whose content holds the token: the last that starts at or before it.
        let at = lines.partition_point(|line| line.content.start <= token.range.start);
        let Some(line) = at
            .checked_sub(1)
            .and_then(|at| lines.get(at))
            .map(|line| line.id)
        else {
            continue;
        };
        let group = groups.get(&line).copied().flatten();
        match token.class {
            TokenClass::Role => {
                let Some(role) = Name::new(text) else {
                    continue;
                };
                found.push(NameUse {
                    kind: NameKind::Role,
                    name: text.to_owned(),
                    range: token.range,
                    line,
                    declaration: false,
                    declared: role_declared(input, file, group, &role),
                });
            }
            TokenClass::Reference => {
                let Some(path) = text.strip_prefix("$dut.") else {
                    continue;
                };
                let start = token.range.start + "$dut.".len();
                found.push(NameUse {
                    kind: NameKind::DutValue,
                    name: path.to_owned(),
                    range: ByteRange {
                        start,
                        end: token.range.end,
                    },
                    line,
                    declaration: false,
                    declared: dut_declared(input, path),
                });
            }
            _ => {}
        }
    }
    found.sort_by_key(|found| (found.range.start, found.range.end));
    found
}

/// The names of the kind of `name` that are declared where `name` stands in file `file` of
/// `input`, in the order of their declarations (`ux.md` 4.9 「후보 목록」): for a group every
/// group the file can call (its own, those of its imports in the order of the `import` lines,
/// the `dut.` procedures of the profile's layers nearest first, the pack groups of the
/// registry); for a role in a group the group's role parameters, at a file level the roles of
/// the DUT profile; for a `$dut.` value the values of the DUT profile. None is chosen or
/// ordered by its likeness to `name`. An `import` line has no candidates.
pub fn declared_names(
    input: &PlanInput<'_>,
    layers: ProcedureLayers<'_>,
    file: usize,
    name: &NameUse,
) -> Vec<DeclaredName> {
    let Some(source) = input.files.get(file) else {
        return Vec::new();
    };
    match name.kind {
        NameKind::Group => groups_of(input, layers, file),
        NameKind::Role => {
            let mut group = None;
            walk(&source.script.nodes, None, &mut |node, enclosing| {
                if node.line == name.line {
                    group = enclosing;
                }
            });
            match group {
                Some(group) => role_params(input, group)
                    .into_iter()
                    .map(|(param, line)| DeclaredName {
                        name: param.to_owned(),
                        declared: Declared::Line {
                            file,
                            line,
                            name: param_name(group, param),
                        },
                    })
                    .collect(),
                None => input
                    .dut
                    .map(|dut| {
                        dut.profile
                            .roles
                            .iter()
                            .map(|role| DeclaredName {
                                name: role.name.as_str().to_owned(),
                                declared: Declared::Profile(role_place(role.name.as_str())),
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            }
        }
        NameKind::DutValue => input
            .dut
            .map(|dut| {
                dut.profile
                    .values()
                    .into_iter()
                    .filter_map(|(path, _)| {
                        let declared = dut_declared(input, &path);
                        matches!(declared, Declared::Profile(_)).then_some(DeclaredName {
                            name: path,
                            declared,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        NameKind::Import => Vec::new(),
    }
}

/// The identity map of the input's files, as `form` makes it; `None` past `u32`.
fn identity_map(input: &PlanInput<'_>) -> Option<Vec<u32>> {
    (0..input.files.len())
        .map(|index| u32::try_from(index).ok())
        .collect()
}

/// Calls `visit` on every node of `nodes` and under them, in line order, with the `group`
/// node of a file level that holds it.
fn walk<'n>(
    nodes: &'n [Node],
    group: Option<&'n Node>,
    visit: &mut impl FnMut(&'n Node, Option<&'n Node>),
) {
    for node in nodes {
        visit(node, group);
        let inner = match (&node.kind, group) {
            (NodeKind::Group(_), None) => Some(node),
            _ => group,
        };
        walk(&node.children, inner, visit);
    }
}

/// The calls a line writes: a `call` line, and a `call` as the source of a `let`, a
/// condition of an `expect`, `always`, `never`, `watch` or `wait until`.
fn calls_of(node: &Node) -> Vec<&Call> {
    fn operand(operand: &Operand) -> Option<&Call> {
        match operand {
            Operand::Call(call) => Some(call),
            _ => None,
        }
    }
    match &node.kind {
        NodeKind::Call(call) => vec![call],
        NodeKind::Let { source, .. } => operand(source).into_iter().collect(),
        NodeKind::Expect(judge) | NodeKind::Always(judge) | NodeKind::Never(judge) => {
            operand(&judge.condition.left).into_iter().collect()
        }
        NodeKind::Watch { condition, .. } | NodeKind::WaitUntil { condition, .. } => {
            operand(&condition.left).into_iter().collect()
        }
        _ => Vec::new(),
    }
}

/// The declaration of the group `call` names in file `file`, as the binder resolves it; `None`
/// for a code command, which has no line to go to.
fn call_declared<'a>(
    input: &PlanInput<'a>,
    binder: &mut Binder<'a>,
    file: usize,
    call: &'a Call,
) -> Option<Declared> {
    if let CommandLookup::Found(def) = input.registry.command(&call.name.value)
        && matches!(def.kind, CommandKind::Code { .. })
    {
        return None;
    }
    let written = call.name.value.as_str();
    let found = match written.strip_prefix("dut.") {
        Some(procedure) => {
            if input.dut.is_none() {
                return Some(Declared::NeedsProfile);
            }
            let Some(name) = Name::new(procedure) else {
                return Some(Declared::Unknown);
            };
            let files = binder.procedures.clone();
            match binder.procedure_group(&files, &name) {
                Procedure::Found(group) => Some(group),
                Procedure::Ambiguous | Procedure::Missing => None,
            }
        }
        None => binder.named_group(file, call),
    };
    Some(match found {
        Some(group) => match &group.node.kind {
            NodeKind::Group(name) => Declared::Line {
                file: group.file,
                line: group.node.line,
                name: name.value.as_str().to_owned(),
            },
            _ => Declared::Unknown,
        },
        None => Declared::Unknown,
    })
}

/// The declaration of the role `role` of a line of file `file`: in a group, the group's role
/// parameter of that name; at a file level, the role of the DUT profile.
fn role_declared(
    input: &PlanInput<'_>,
    file: usize,
    group: Option<&Node>,
    role: &Name,
) -> Declared {
    if let Some(group) = group {
        return match role_params(input, group)
            .into_iter()
            .find(|(param, _)| *param == role.as_str())
        {
            Some((param, line)) => Declared::Line {
                file,
                line,
                name: param_name(group, param),
            },
            None => Declared::Unknown,
        };
    }
    let Some(dut) = input.dut else {
        return Declared::NeedsProfile;
    };
    if dut.profile.roles.iter().any(|found| found.name == *role) {
        Declared::Profile(role_place(role.as_str()))
    } else {
        Declared::Unknown
    }
}

/// The role parameters of `group`, in its order: the `param` lines whose type word names a
/// device type of the registry.
fn role_params<'n>(input: &PlanInput<'_>, group: &'n Node) -> Vec<(&'n str, LineId)> {
    group
        .children
        .iter()
        .filter_map(|child| match &child.kind {
            NodeKind::Param(param) => {
                let type_name = match &param.type_word.value {
                    ParamType::Word(word) => TypeName::new(word.as_str()),
                    ParamType::TypeName(name) => Some(name.clone()),
                    _ => None,
                }?;
                matches!(input.registry.lookup(&type_name), TypeLookup::Found(_))
                    .then_some((param.name.value.as_str(), child.line))
            }
            _ => None,
        })
        .collect()
}

/// `<group>.<param>`: the name a role parameter's declaration has.
fn param_name(group: &Node, param: &str) -> String {
    match &group.kind {
        NodeKind::Group(name) => format!("{}.{param}", name.value.as_str()),
        _ => param.to_owned(),
    }
}

fn role_place(role: &str) -> ProfilePlace {
    ProfilePlace {
        item: format!("role.{role}"),
        keys: vec!["role".to_owned(), role.to_owned()],
    }
}

/// The declaration of `$dut.<path>`: the place of the value in the DUT profile when the
/// profile answers the path with a value (`DutProfile::value_at`); a role's rail value is the
/// rail the role feeds.
fn dut_declared(input: &PlanInput<'_>, path: &str) -> Declared {
    let Some(dut) = input.dut else {
        return Declared::NeedsProfile;
    };
    let segments: Vec<&str> = path.split('.').collect();
    if matches!(
        dut.profile.value_at(&segments),
        DutValue::Missing | DutValue::NotAValue
    ) {
        return Declared::Unknown;
    }
    let keys = |item: &[&str], more: &[&str]| -> Declared {
        Declared::Profile(ProfilePlace {
            item: item.join("."),
            keys: item
                .iter()
                .chain(more)
                .map(|key| (*key).to_owned())
                .collect(),
        })
    };
    match segments.as_slice() {
        ["rail", rail, field] => keys(&["rail", rail], &[field]),
        ["limit", limit, field] => keys(&["limit", limit], &[field]),
        ["var", var] => keys(&["var", var], &[]),
        ["image", image] => Declared::Profile(ProfilePlace {
            item: "image".to_owned(),
            keys: vec!["image".to_owned(), (*image).to_owned()],
        }),
        ["role", role, "rail", field] => {
            let feeds = dut
                .profile
                .roles
                .iter()
                .find(|found| found.name.as_str() == *role)
                .and_then(|found| found.feeds.as_ref());
            match feeds {
                Some(rail) => keys(&["rail", rail.as_str()], &[field]),
                None => Declared::Unknown,
            }
        }
        _ => Declared::Unknown,
    }
}

/// Every group file `file` can call, as a use writes it, in the order of `ux.md` 4.9.
fn groups_of(input: &PlanInput<'_>, layers: ProcedureLayers<'_>, file: usize) -> Vec<DeclaredName> {
    let mut found: Vec<DeclaredName> = Vec::new();
    let own = |index: usize, prefix: &str, found: &mut Vec<DeclaredName>| {
        let Some(source) = input.files.get(index) else {
            return;
        };
        for node in &source.script.nodes {
            if let NodeKind::Group(name) = &node.kind {
                let written = format!("{prefix}{}", name.value.as_str());
                if found.iter().any(|seen| seen.name == written) {
                    continue;
                }
                found.push(DeclaredName {
                    name: written,
                    declared: Declared::Line {
                        file: index,
                        line: node.line,
                        name: name.value.as_str().to_owned(),
                    },
                });
            }
        }
    };
    let imports = |index: usize| -> Vec<usize> {
        input
            .files
            .get(index)
            .map(|source| {
                source
                    .imports
                    .iter()
                    .filter_map(|(_, target)| match target {
                        ImportTarget::File(imported) => Some(*imported),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    own(file, "", &mut found);
    for imported in imports(file) {
        own(imported, "", &mut found);
    }
    if let Some(dut) = input.dut {
        for layer in dut.procedures.iter().chain(layers.run) {
            own(*layer, "dut.", &mut found);
            for imported in imports(*layer) {
                own(imported, "dut.", &mut found);
            }
        }
    }
    for command in input.registry.commands() {
        if command.kind != CommandKind::Group {
            continue;
        }
        let Some((_, index)) = input.pack_groups.iter().find(|(id, _)| *id == command.id) else {
            continue;
        };
        let Some(last) = command.id.name.as_str().rsplit('.').next() else {
            continue;
        };
        let line = input.files.get(*index).and_then(|source| {
            source
                .script
                .nodes
                .iter()
                .find_map(|node| match &node.kind {
                    NodeKind::Group(name) if name.value.as_str() == last => Some(node.line),
                    _ => None,
                })
        });
        if let Some(line) = line {
            found.push(DeclaredName {
                name: command.id.name.as_str().to_owned(),
                declared: Declared::Line {
                    file: *index,
                    line,
                    name: last.to_owned(),
                },
            });
        }
    }
    found
}
