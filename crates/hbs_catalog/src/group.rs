//! Group commands (`hbs_catalog.md` 23.6): the definition of one `group` line of the script
//! language, and the effects derived from its lines.
//!
//! A group's effects are the effect classes of its lines: an action `<role>.<verb>` whose role
//! is a role parameter adds the classes the verb declares on the parameter's type, and a
//! `call` adds the effects of the command it calls. A line that cannot be resolved is not
//! guessed and not dropped: the group's effects are then `NotDerivable` with its line numbers.
//! The groups of one registry are derived once each, without recursion on the call stack, so
//! a chain of calls of any length takes a bounded stack.

use crate::findings::wording;
use hbs_schema::{
    Decimal, Diagnostic, DiagnosticData, DiagnosticKind, EffectClass, Name, Quantity, Severity,
    TypeName, UnitTable, Value, ValueType,
};
use hbs_script::{Node, NodeKind, ParamType, ValueExpr};
use hbs_text::{ByteRange, TextDocument};

use crate::command::{
    CommandDef, CommandId, CommandKind, CommandOrigin, Effects, GroupCommandError, MAX_CALL_DEPTH,
};
use crate::findings::Fail;
use crate::kind::CatalogKind;
use crate::model::{EffectDecl, Param};
use crate::registry::{Registry, TypeLookup};

/// A group line made into a definition, before its effects are derived.
pub(crate) struct Defined {
    pub(crate) def: CommandDef,
    /// The resolvable parts of its lines, in line order.
    pub(crate) items: Vec<Item>,
}

/// What one line of a group adds to its effects.
#[derive(Clone, Debug)]
pub(crate) enum Item {
    /// The classes an action declares.
    Classes(Vec<EffectClass>),
    /// A `call` of this command name, at its line.
    Call { line: u32, name: TypeName },
    /// A line that cannot be resolved.
    Unresolved { line: u32 },
}

/// What a called name answers.
pub(crate) enum Callee {
    /// A command whose effects are known: their classes, or `None` when they are not
    /// derivable.
    Known(Option<Vec<EffectClass>>),
    /// A group being derived in the same registry, by its index.
    Group(usize),
    /// No command, or more than one.
    Unresolved,
}

/// Why a line is no definition: it is not a `group` line, or a `param` line's type word is no
/// type or its range or default has no value of its type (the number of that line, the range
/// in the file and the finding).
pub(crate) enum DefineError {
    NotAGroup,
    Value {
        line: u32,
        range: ByteRange,
        fail: Fail,
    },
}

impl DefineError {
    /// The finding of a `Value` as a diagnostic of this crate's kind and layer, at its range.
    pub(crate) fn diagnostic(range: ByteRange, fail: Fail) -> Diagnostic {
        Diagnostic {
            translation: Some((
                hbs_schema::language::Language::English,
                fail.message.english.into(),
            )),
            severity: Severity::Error,
            layer: fail.kind.layer(),
            kind: DiagnosticKind(fail.kind.as_str()),
            range,
            message: fail.message.korean,
            data: DiagnosticData::None,
        }
    }
}

/// Makes the definition of a `group` line: its parameters, its help, and the resolvable
/// parts of its lines. `number` gives the line number of a node.
pub(crate) fn define(
    id: CommandId,
    group: &Node,
    origin: CommandOrigin,
    registry: &Registry,
    number: &dyn Fn(&Node) -> u32,
) -> Result<Defined, DefineError> {
    let NodeKind::Group(_) = &group.kind else {
        return Err(DefineError::NotAGroup);
    };
    let units = registry.units();
    let mut help = None;
    let mut params = Vec::new();
    let mut roles: Vec<(Name, TypeName)> = Vec::new();
    for child in &group.children {
        match &child.kind {
            NodeKind::About(text) if help.is_none() => help = Some(text.value.clone()),
            NodeKind::Param(line) => {
                let param =
                    group_param(line, units).map_err(|(range, fail)| DefineError::Value {
                        line: number(child),
                        range,
                        fail,
                    })?;
                if let ValueType::Role(type_name) = &param.value_type {
                    roles.push((param.name.clone(), type_name.clone()));
                }
                params.push(param);
            }
            _ => {}
        }
    }
    let mut items = Vec::new();
    for child in &group.children {
        walk(child, &mut |node| {
            if let Some(item) = item(node, &roles, registry, number) {
                items.push(item);
            }
        });
    }
    Ok(Defined {
        def: CommandDef {
            id,
            kind: CommandKind::Group,
            origin,
            title: None,
            help,
            params,
            needs_groups: Vec::new(),
            timing: None,
            typical: None,
            poll_period: None,
            // Replaced by the derived effects.
            effects: Effects::Derived(Vec::new()),
            pair: None,
            outputs: Vec::new(),
        },
        items,
    })
}

/// Every node below a node, the node first, in line order.
fn walk(node: &Node, visit: &mut dyn FnMut(&Node)) {
    visit(node);
    for child in &node.children {
        walk(child, visit);
    }
}

/// What a line adds: an action, a call, or a line that did not read. Other lines (a window, a
/// judging line, a `let`, a loop head) add nothing; their children are walked.
fn item(
    node: &Node,
    roles: &[(Name, TypeName)],
    registry: &Registry,
    number: &dyn Fn(&Node) -> u32,
) -> Option<Item> {
    let line = number(node);
    match &node.kind {
        NodeKind::Action(action) => {
            let classes = action
                .vendor
                .is_none()
                .then(|| {
                    let (_, type_name) =
                        roles.iter().find(|(role, _)| *role == action.role.value)?;
                    let TypeLookup::Found(kind) = registry.lookup(type_name) else {
                        return None;
                    };
                    let verb = kind.verb(&action.verb.value)?;
                    Some(match verb.effect {
                        EffectDecl::Always(class) => vec![class],
                        EffectDecl::BySafeSide {
                            toward_safe,
                            otherwise,
                        } if toward_safe == otherwise => vec![toward_safe],
                        EffectDecl::BySafeSide {
                            toward_safe,
                            otherwise,
                        } => vec![toward_safe, otherwise],
                    })
                })
                .flatten();
            Some(match classes {
                Some(classes) => Item::Classes(classes),
                None => Item::Unresolved { line },
            })
        }
        NodeKind::Call(call) => Some(Item::Call {
            line,
            name: call.name.value.clone(),
        }),
        NodeKind::Broken | NodeKind::Uninterpreted => Some(Item::Unresolved { line }),
        _ => None,
    }
}

/// One `param` line: its name, the value type of its type word, its range and its default.
/// A role parameter has the type `Role` of its type name. A failure is the range of the part
/// that failed and the finding.
fn group_param(line: &hbs_script::Param, units: &UnitTable) -> Result<Param, (ByteRange, Fail)> {
    let value_type = match &line.type_word.value {
        ParamType::Word(word) => word_type(word.as_str(), units).ok_or_else(|| {
            (
                line.type_word.range,
                Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "Unknown type name: {}",
                        "타입 낱말이 아니다: `{}`",
                        word.as_str()
                    ),
                ),
            )
        })?,
        ParamType::TypeName(type_name) => match units.dimension_named(type_name.as_str()) {
            Some(dimension) => ValueType::Quantity(dimension),
            None => ValueType::Role(type_name.clone()),
        },
        ParamType::Enumeration(words) => ValueType::Enum(words.clone()),
        _ => {
            return Err((
                line.type_word.range,
                Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "Unsupported parameter type syntax.",
                        "이 판이 모르는 인자 타입의 꼴이다"
                    ),
                ),
            ));
        }
    };
    // FR-FNA-15: a range end or a default is a value of the declared type (a quantity of its
    // dimension, a word of its enumeration, ...), the range's low end is not above its high
    // end, and the default lies in the range.
    let value = |spanned: &hbs_schema::Spanned<ValueExpr>| {
        let found =
            value_of(&spanned.value, &value_type, units).map_err(|fail| (spanned.range, fail))?;
        if fits(&found, &value_type, units) {
            Ok(found)
        } else {
            Err((
                spanned.range,
                Fail::new(
                    CatalogKind::ValueType,
                    wording!(
                        "The value is not one of the parameter's type.",
                        "인자의 타입의 값이 아니다"
                    ),
                ),
            ))
        }
    };
    let range = match &line.range {
        None => None,
        Some((low, high)) => {
            let ends = (value(low)?, value(high)?);
            if order(&ends.0, &ends.1) == Some(std::cmp::Ordering::Greater) {
                return Err((
                    ByteRange {
                        start: low.range.start,
                        end: high.range.end,
                    },
                    Fail::new(
                        CatalogKind::RangeOrder,
                        wording!(
                            "The lower end of the range is above its upper end.",
                            "범위의 아래 끝이 위 끝보다 크다"
                        ),
                    ),
                ));
            }
            Some(ends)
        }
    };
    let default = match &line.default {
        None => None,
        Some(default) => {
            let found = value(default)?;
            let outside = range.as_ref().is_some_and(|(low, high)| {
                order(low, &found) == Some(std::cmp::Ordering::Greater)
                    || order(&found, high) == Some(std::cmp::Ordering::Greater)
            });
            if outside {
                return Err((
                    default.range,
                    Fail::new(
                        CatalogKind::ValueType,
                        wording!(
                            "The default is outside the parameter's range.",
                            "기본값이 인자의 범위 밖이다"
                        ),
                    ),
                ));
            }
            Some(found)
        }
    };
    Ok(Param {
        name: line.name.value.clone(),
        value_type: value_type.clone(),
        limit: None,
        required: default.is_none(),
        default,
        primary: false,
        range,
        filter: None,
        help: None,
    })
}

/// The value type of a type word of one name: a type word of the type file (`hbs_catalog.md`
/// 4.3, 16.4), a dimension word, else the name of a device type. `None` for a word that is no
/// type name (the script grammar gives names, which always are).
fn word_type(word: &str, units: &UnitTable) -> Option<ValueType> {
    let fixed = match word {
        "int" => ValueType::Int,
        "bool" => ValueType::Bool,
        "text" => ValueType::Text,
        "bytes" => ValueType::Bytes,
        "address" => ValueType::Address,
        "path" => ValueType::Path,
        "image" => ValueType::Image,
        "unit" => ValueType::Unit,
        // ADR 0062: a group's `param NAME secret` takes a secret reference only.
        crate::session_decl::SECRET_WORD => ValueType::Secret,
        _ => {
            return match units.dimension_named(word) {
                Some(dimension) => Some(ValueType::Quantity(dimension)),
                None => TypeName::new(word).map(ValueType::Role),
            };
        }
    };
    Some(fixed)
}

/// The value a written value has for a parameter of `value_type`. A quantity takes its unit
/// from the registry's table; the forms whose meaning the type chooses (`true` of a boolean,
/// an integer of an address) are read with the type. A value with no `Value` (a reference, a
/// tolerance, a number without a unit where no integer is meant) is a finding.
fn value_of(expr: &ValueExpr, value_type: &ValueType, units: &UnitTable) -> Result<Value, Fail> {
    let no_value = || {
        Fail::new(
            CatalogKind::ValueType,
            wording!(
                "Invalid range or default for this parameter.",
                "이 인자의 범위나 기본값으로 쓸 수 있는 값이 아니다"
            ),
        )
    };
    let whole = |number: &Decimal| (number.scale() == 0).then_some(number.mantissa());
    Ok(match expr {
        ValueExpr::Quantity { number, unit } => match units.lookup(&unit.value) {
            Some(unit) => Value::Quantity(Quantity {
                value: *number,
                unit: unit.clone(),
            }),
            None => {
                return Err(Fail::new(
                    CatalogKind::UnitUnknown,
                    wording!(
                        "Unknown unit: {}",
                        "단위 표에 없는 철자다: `{}`",
                        unit.value
                    ),
                ));
            }
        },
        ValueExpr::Number(number) => match value_type {
            ValueType::Int => Value::Int(whole(number).ok_or_else(no_value)?),
            ValueType::Address => whole(number)
                .and_then(|number| u64::try_from(number).ok())
                .map(Value::Address)
                .ok_or_else(no_value)?,
            _ => return Err(no_value()),
        },
        ValueExpr::Integer { value, .. } => match value_type {
            ValueType::Address => u64::try_from(*value)
                .map(Value::Address)
                .map_err(|_| no_value())?,
            _ => Value::Int(*value),
        },
        ValueExpr::Word(word) => match (value_type, word.as_str()) {
            (ValueType::Bool, "true") => Value::Bool(true),
            (ValueType::Bool, "false") => Value::Bool(false),
            _ => Value::Word(word.clone()),
        },
        ValueExpr::Text(text) => Value::Text(text.clone()),
        ValueExpr::Raw(path) => Value::Path(path.clone()),
        ValueExpr::Bytes(bytes) => Value::Bytes(bytes.clone()),
        _ => return Err(no_value()),
    })
}

/// The state of one group while the groups of a registry are derived.
#[derive(Clone)]
enum State {
    Fresh,
    Open,
    Done {
        /// The classes, or `None` when the effects are not derivable.
        classes: Option<Vec<EffectClass>>,
        /// How deep its calls of groups nest.
        depth: usize,
    },
}

/// What deriving the groups of one registry found besides their effects.
#[derive(Default)]
pub(crate) struct Derivation {
    /// Groups that call each other: the ids in call order, the first one again at the end.
    pub(crate) recursions: Vec<Vec<CommandId>>,
    /// Groups from which calls nest deeper than [`MAX_CALL_DEPTH`], in derivation order.
    pub(crate) too_deep: Vec<CommandId>,
}

/// One group on the derivation stack: where it is in its items and what it has so far.
struct Frame {
    group: usize,
    next: usize,
    classes: Vec<EffectClass>,
    unresolved: Vec<u32>,
    /// Call lines whose callee nests too deep.
    deep: Vec<u32>,
    depth: usize,
    /// The line of the call that is being derived below this frame.
    waiting: Option<u32>,
}

impl Frame {
    fn new(group: usize) -> Frame {
        Frame {
            group,
            next: 0,
            classes: Vec::new(),
            unresolved: Vec::new(),
            deep: Vec::new(),
            depth: 0,
            waiting: None,
        }
    }

    fn add(&mut self, classes: &[EffectClass]) {
        for class in classes {
            if !self.classes.contains(class) {
                self.classes.push(*class);
            }
        }
    }

    /// The result of a called group, at the call's line.
    fn called(&mut self, line: u32, classes: Option<&[EffectClass]>, depth: usize) {
        match classes {
            Some(classes) if depth < MAX_CALL_DEPTH => {
                self.add(classes);
                self.depth = self.depth.max(depth + 1);
            }
            Some(_) => self.deep.push(line),
            None => self.unresolved.push(line),
        }
    }
}

/// Derives the effects of `groups` (each defined, with its items), resolving a call by
/// `resolve`. Each group's effects are derived once; groups that call each other are recursion
/// and not derivable; a group from which calls nest deeper than [`MAX_CALL_DEPTH`] is too deep
/// and not derivable. The effects are written into the definitions.
pub(crate) fn derive(groups: &mut [Defined], resolve: &dyn Fn(&TypeName) -> Callee) -> Derivation {
    let mut state = vec![State::Fresh; groups.len()];
    let mut found = Derivation::default();
    for root in 0..groups.len() {
        if !matches!(state[root], State::Fresh) {
            continue;
        }
        state[root] = State::Open;
        let mut stack = vec![Frame::new(root)];
        while let Some(frame) = stack.last_mut() {
            let items = &groups[frame.group].items;
            if let Some(item) = items.get(frame.next).cloned() {
                frame.next += 1;
                match item {
                    Item::Classes(classes) => frame.add(&classes),
                    Item::Unresolved { line } => frame.unresolved.push(line),
                    Item::Call { line, name } => match resolve(&name) {
                        Callee::Known(classes) => frame.called(line, classes.as_deref(), 0),
                        Callee::Unresolved => frame.unresolved.push(line),
                        Callee::Group(callee) => match &state[callee] {
                            State::Done { classes, depth } => {
                                frame.called(line, classes.as_deref(), *depth);
                            }
                            State::Open => {
                                frame.unresolved.push(line);
                                let from = stack
                                    .iter()
                                    .position(|open| open.group == callee)
                                    .unwrap_or(0);
                                let mut ids: Vec<CommandId> = stack[from..]
                                    .iter()
                                    .map(|open| groups[open.group].def.id.clone())
                                    .collect();
                                ids.push(groups[callee].def.id.clone());
                                if !found.recursions.contains(&ids) {
                                    found.recursions.push(ids);
                                }
                            }
                            State::Fresh => {
                                frame.waiting = Some(line);
                                state[callee] = State::Open;
                                stack.push(Frame::new(callee));
                            }
                        },
                    },
                }
                continue;
            }
            // Every item of the group is seen: its effects are known.
            let Some(done) = stack.pop() else {
                break;
            };
            if !done.deep.is_empty() {
                found.too_deep.push(groups[done.group].def.id.clone());
            }
            let mut lines: Vec<u32> = done.unresolved.iter().chain(&done.deep).copied().collect();
            lines.sort_unstable();
            lines.dedup();
            let classes = lines.is_empty().then_some(done.classes);
            groups[done.group].def.effects = match &classes {
                Some(classes) => Effects::Derived(classes.clone()),
                None => Effects::NotDerivable { lines },
            };
            state[done.group] = State::Done {
                classes: classes.clone(),
                depth: done.depth,
            };
            if let Some(parent) = stack.last_mut()
                && let Some(line) = parent.waiting.take()
            {
                parent.called(line, classes.as_deref(), done.depth);
            }
        }
    }
    found
}

/// The 1-based number of a node's line in `document`, `None` when the line is not one of the
/// document's.
pub(crate) fn line_number(document: &TextDocument, node: &Node) -> Option<u32> {
    document
        .line(node.line)
        .map(|line| u32::try_from(line.number).unwrap_or(u32::MAX))
}

/// The definition of a group of a project command file or of a DUT procedure file, with the
/// registry as its only context (`hbs_catalog.md` 23.6). A `call` follows a command of the
/// registry; a group of the same file is not one, so a call of it is not resolved. The line
/// numbers are those of `document`, the document the node was parsed from.
pub(crate) fn group_command(
    id: CommandId,
    group: &Node,
    document: &TextDocument,
    origin: CommandOrigin,
    registry: &Registry,
) -> Result<CommandDef, GroupCommandError> {
    if !matches!(group.kind, NodeKind::Group(_)) {
        return Err(GroupCommandError::NotAGroup);
    }
    let mut foreign = false;
    walk(group, &mut |node| {
        foreign |= line_number(document, node).is_none();
    });
    if foreign {
        return Err(GroupCommandError::NotInDocument);
    }
    // Every line of the group is one of the document's (seen above): no number is made up.
    let number = |node: &Node| line_number(document, node).unwrap_or(0);
    let defined = match define(id, group, origin, registry, &number) {
        Ok(defined) => defined,
        Err(DefineError::NotAGroup) => return Err(GroupCommandError::NotAGroup),
        Err(DefineError::Value { line, range, fail }) => {
            return Err(GroupCommandError::Param {
                line,
                diagnostic: Box::new(DefineError::diagnostic(range, fail)),
            });
        }
    };
    let mut groups = [defined];
    derive(&mut groups, &|name| match registry.command(name) {
        crate::command::CommandLookup::Found(command) => Callee::Known(match &command.effects {
            Effects::Declared(classes) | Effects::Derived(classes) => Some(classes.clone()),
            Effects::NotDerivable { .. } => None,
        }),
        _ => Callee::Unresolved,
    });
    let [defined] = groups;
    Ok(defined.def)
}

/// Whether `value` is a value of the parameter type `value_type` (FR-FNA-15): a quantity of its
/// dimension, a word of its enumeration, a unit of the table for `unit`, the value of its kind
/// for the rest. A raw text is a text too, and a word is a role's name.
fn fits(value: &Value, value_type: &ValueType, units: &UnitTable) -> bool {
    match (value_type, value) {
        (ValueType::Quantity(dimension), Value::Quantity(quantity)) => {
            quantity.unit.dimension == *dimension
        }
        (ValueType::Enum(words), Value::Word(word)) => words.contains(word),
        (ValueType::Unit, Value::Word(word)) => units.lookup(word.as_str()).is_some(),
        (ValueType::Role(_), Value::Word(_))
        | (ValueType::Int, Value::Int(_))
        | (ValueType::Address, Value::Address(_))
        | (ValueType::Bool, Value::Bool(_))
        | (ValueType::Bytes, Value::Bytes(_))
        | (ValueType::Text, Value::Text(_) | Value::Path(_))
        | (ValueType::Path | ValueType::Image, Value::Path(_)) => true,
        _ => false,
    }
}

/// The order of two values of an ordered type; `None` for values that are not ordered.
fn order(low: &Value, high: &Value) -> Option<std::cmp::Ordering> {
    match (low, high) {
        (Value::Quantity(low), Value::Quantity(high)) => low.compare(high).ok(),
        (Value::Int(low), Value::Int(high)) => Some(low.cmp(high)),
        (Value::Address(low), Value::Address(high)) => Some(low.cmp(high)),
        _ => None,
    }
}
