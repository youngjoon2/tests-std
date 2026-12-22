//! The plan of a test whose lines are not known before it runs (ADR 0076 decision 3): a Python
//! or CSV test asks for one line at a time, and each line it asks for is bound here against the
//! registry and the profile, and put at the end of the test's body.
//!
//! What is bound is the plan's own nodes, so the engine walks, guards and judges them as it does
//! any other. A line that does not bind is refused with why; nothing is guessed or cut to fit.

use hbs_bench::DutProfile;
use hbs_catalog::{DeviceType, Param, Reading, ReadingClass, Registry};
use hbs_schema::language::LocalizedText;
use hbs_schema::{
    Decimal, Diagnostic, DiagnosticData, DiagnosticKind, Digest, Dimension, Layer, Name, Quantity,
    ScopeSeg, Severity, StepRef, Tolerance, Value, ValueType, human_text,
};
use hbs_text::TextDocument;

use crate::node::{
    Invoke, Observation, ObserveMode, ObservedReading, ObservedSource, Observer, PlanLet,
    PlanNode, PlanNodeKind, PlanSlot, PlanStep, PlanTestExpr, PlanValue, PlanWindow, SlotId,
    SlotKind, WindowAnchor, WindowEntry,
};
use super::calls::Finding;
use crate::plan::{FileScope, Plan, PlanParts, PlanTest, RunnablePlan, SourceMap};
use crate::step_slot::{EndRead, PlannedAnchor, SlotEntry, StepSlot};
use crate::{CompareOp, OnFail};

/// The one name every value a test reads is put in. A test keeps its values itself; the run
/// needs one place to hand the last one over.
pub const VALUE: SlotId = SlotId(0);

/// What a plan whose lines are asked for keeps to bind them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Driven {
    /// The source of each line of the test file.
    lines: Vec<SourceMap>,
    /// The other spellings of the roles, as the profile declares them.
    aliases: Vec<(String, Name)>,
    /// The capability groups each role of the profile needs, which are the ones it may use.
    needs: Vec<(Name, Vec<Name>)>,
}

/// One test of the file: its title, the name `--test` may use for it, and its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveTest {
    pub title: String,
    pub id: Option<Name>,
    pub line: usize,
}

/// A value a test gives. A text is read as the declared type of its place (`12 V`, a word).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveValue {
    Int(i128),
    /// A decimal number: no declared type takes one without a unit.
    Number(String),
    Bool(bool),
    Text(String),
    Bytes(Vec<u8>),
}

/// A reading of a role with its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveReading {
    pub role: String,
    pub reading: String,
    pub field: Option<String>,
    pub args: Vec<(String, LiveValue)>,
}

/// The test of an expectation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveCondition {
    /// The event happens.
    Occurs,
    Equals(LiveValue),
    Differs(LiveValue),
    AtLeast(LiveValue),
    AtMost(LiveValue),
    Between(LiveValue, LiveValue),
    Near(LiveValue, LiveValue),
    Contains(LiveValue),
}

/// One line a test asks for. A time is in nanoseconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveLine {
    Do {
        role: String,
        verb: String,
        args: Vec<(String, LiveValue)>,
    },
    Wait(u64),
    /// One read of a level.
    Read(LiveReading),
    /// The first event of the reading within the time.
    Receive(LiveReading, u64),
    Expect {
        mode: ObserveMode,
        reading: LiveReading,
        condition: LiveCondition,
        /// `None` in a slot (its window is the slot's) and for one read of a level.
        within: Option<u64>,
    },
    /// The lines of one command call, titled with the call.
    Call(String),
    /// A slot of this length.
    Slot(String, u64),
}

/// Where a line stands: its line of the file and the scopes around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivePlace {
    pub line: u32,
    pub path: Vec<ScopeSeg>,
}

/// A bound line: a node of the plan, or a line judged by the slot it stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveBound {
    Node(PlanNode),
    Entry(SlotEntry),
}

/// The plan of a test file whose lines are asked for: every role of the profile, its tests with
/// empty bodies. The tests go on after a failed expectation, as the rows of a CSV test do
/// (`scenario-csv.md`). An error names the role that does not bind to a type. `findings`, the
/// lines that do not resolve, refuse the plan, each with its text.
pub fn live_plan(
    document: &TextDocument,
    digest: &Digest,
    tests: &[LiveTest],
    findings: &[Finding],
    profile: &DutProfile,
    registry: &Registry,
) -> Result<Plan, LocalizedText> {
    let mut roles = Vec::new();
    for role in &profile.roles {
        roles.push(crate::bench_role(role, registry).ok_or_else(|| {
            human_text!(
                "the role {} does not bind to its type {}",
                "역할 {}이 타입 {}에 묶이지 않음",
                role.name.as_str(),
                role.type_name.as_str()
            )
        })?);
    }
    let lines: Vec<SourceMap> = document
        .lines()
        .iter()
        .map(|line| SourceMap {
            file: 0,
            line: line.id,
            range: line.content,
        })
        .collect();
    let place = |line: usize, path: Vec<ScopeSeg>| -> Result<(StepRef, SourceMap), LocalizedText> {
        let source = line
            .checked_sub(1)
            .and_then(|at| lines.get(at))
            .ok_or_else(|| no_line(line))?;
        Ok((
            StepRef {
                input: digest.clone(),
                line: u32::try_from(line).map_err(|_| no_line(line))?,
                path,
            },
            *source,
        ))
    };
    let mut bound = Vec::new();
    for (at, test) in tests.iter().enumerate() {
        let ordinal = u32::try_from(at + 1).map_err(|_| no_line(test.line))?;
        let (step, source) = place(test.line, vec![ScopeSeg::File, ScopeSeg::Test(ordinal)])?;
        bound.push(PlanTest {
            step,
            source,
            title: test.title.clone(),
            id: test.id.clone(),
            tags: Vec::new(),
            duts: Vec::new(),
            needs: Vec::new(),
            on_fail: OnFail::Continue,
            watches: Vec::new(),
            skip: None,
            setup: Vec::new(),
            body: Vec::new(),
            teardown: Vec::new(),
        });
    }
    let mut slots = Vec::new();
    if let (Some(first), Some(name)) = (bound.first(), Name::new("value")) {
        slots.push(PlanSlot {
            id: VALUE,
            name,
            kind: SlotKind::Let,
            value_type: None,
            step: first.step.clone(),
            source: first.source,
            sensitive: false,
        });
    }
    let mut diagnostics = Vec::new();
    for finding in findings {
        let line = finding
            .line
            .checked_sub(1)
            .and_then(|at| lines.get(at))
            .ok_or_else(|| no_line(finding.line))?;
        let (original, why) = (&finding.original, &finding.why);
        let words = if original.is_empty() {
            why.clone()
        } else {
            human_text!(|lang| "{}: {original}", "{}: {original}", why.text(lang))
        };
        diagnostics.push(Diagnostic::paired(
            Severity::Unresolved,
            Layer::Binding,
            DiagnosticKind("unresolved"),
            line.range,
            words,
            DiagnosticData::None,
        ));
    }
    let aliases = profile
        .roles
        .iter()
        .flat_map(|role| {
            role.aliases
                .iter()
                .map(|alias| (alias.value.clone(), role.name.clone()))
        })
        .collect();
    let mut plan = Plan::new(PlanParts {
        files: vec![digest.clone()],
        profile: Some(profile.name.clone()),
        roles,
        scopes: vec![FileScope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: 0..bound.len(),
        }],
        tests: bound,
        slots,
        diagnostics,
        foreign: Vec::new(),
        suite: None,
        captures: Vec::new(),
    });
    plan.driven = Some(Driven {
        lines,
        aliases,
        needs: profile
            .roles
            .iter()
            .map(|role| (role.name.clone(), role.needs.clone()))
            .collect(),
    });
    Ok(plan)
}

fn no_line(line: usize) -> LocalizedText {
    human_text!("the file has no line {line}", "파일에 {line}줄이 없음")
}

impl Plan {
    /// Whether the tests of the plan ask for their lines as they run ([`live_plan`]).
    pub fn is_live(&self) -> bool {
        self.driven.is_some()
    }

    /// Binds one line a running test asks for. `in_slot`: it stands in a slot, whose window
    /// judges its expectations.
    pub fn bind_live(
        &self,
        registry: &Registry,
        place: LivePlace,
        line: &LiveLine,
        in_slot: bool,
    ) -> Result<LiveBound, LocalizedText> {
        let Some(driven) = &self.driven else {
            return Err(human_text!(
                "this plan takes no line",
                "이 계획은 줄을 받지 않음"
            ));
        };
        let number = usize::try_from(place.line).unwrap_or(usize::MAX);
        let source = *number
            .checked_sub(1)
            .and_then(|at| driven.lines.get(at))
            .ok_or_else(|| no_line(number))?;
        let input = self.files().first().ok_or_else(|| no_line(number))?.clone();
        let step = StepRef {
            input,
            line: place.line,
            path: place.path,
        };
        let binder = Binder {
            plan: self,
            driven,
            registry,
        };
        let node = |kind: PlanNodeKind| {
            Ok(LiveBound::Node(PlanNode {
                step: step.clone(),
                source,
                kind,
            }))
        };
        let window = |length: u64, entry: WindowEntry| -> Result<PlanNodeKind, LocalizedText> {
            Ok(PlanNodeKind::Window(PlanWindow {
                step: step.clone(),
                source,
                anchor: WindowAnchor::Block,
                delay: None,
                length: time(registry, length)?,
                full: false,
                entries: vec![entry],
            }))
        };
        let observer = |mode: ObserveMode, observation: Observation| Observer {
            step: step.clone(),
            source,
            mode,
            observation,
            hold: None,
            stimulus_unconfirmed: false,
        };
        match line {
            LiveLine::Do { role, verb, args } => {
                node(PlanNodeKind::Invoke(binder.invoke(role, verb, args)?))
            }
            LiveLine::Wait(nanos) => node(PlanNodeKind::Wait {
                duration: time(registry, *nanos)?,
            }),
            LiveLine::Read(read) => {
                let (reading, _) = binder.reading(read)?;
                if reading.class == ReadingClass::Event {
                    return Err(human_text!(
                        "{} is an event: receive waits for one",
                        "{}은 사건임: receive로 기다림",
                        read.reading
                    ));
                }
                node(PlanNodeKind::Let {
                    slot: VALUE,
                    reading: ObservedSource::Reading(reading),
                })
            }
            LiveLine::Receive(..) if in_slot => Err(human_text!(
                "receive cannot stand in a slot: a slot's window is judged at its end",
                "슬롯 안에서는 receive를 쓸 수 없음: 슬롯의 창은 끝에서 판정함"
            )),
            LiveLine::Receive(read, within) => {
                let (reading, _) = binder.reading(read)?;
                node(window(
                    *within,
                    WindowEntry::Let(PlanLet {
                        step: step.clone(),
                        source,
                        slot: VALUE,
                        reading: ObservedSource::Reading(reading),
                    }),
                )?)
            }
            LiveLine::Expect {
                mode,
                reading,
                condition,
                within,
            } => {
                let observation = binder.observation(reading, condition)?;
                let level = matches!(&observation.source,
                    ObservedSource::Reading(reading) if reading.class == ReadingClass::Level);
                if in_slot {
                    if within.is_some() {
                        return Err(human_text!(
                            "an expectation in a slot has the slot's window, no time of its own",
                            "슬롯 안의 기대는 슬롯의 창을 쓰고 자기 시간이 없음"
                        ));
                    }
                    return Ok(LiveBound::Entry(
                        if level && *mode == ObserveMode::Expect {
                            SlotEntry::EndRead(EndRead {
                                step: step.clone(),
                                source,
                                observation,
                            })
                        } else if level {
                            return Err(human_text!(
                                "a level in a slot is read once at its end: only expect judges it",
                                "슬롯 안의 수준 읽기는 끝에서 한 번 읽음: expect만 판정함"
                            ));
                        } else {
                            SlotEntry::Observer(observer(*mode, observation))
                        },
                    ));
                }
                match within {
                    Some(within) => {
                        let entry = WindowEntry::Observer(observer(*mode, observation));
                        node(window(*within, entry)?)
                    }
                    None if level && *mode == ObserveMode::Expect => {
                        node(PlanNodeKind::Check(observation))
                    }
                    None => Err(human_text!(
                        "outside a slot this expectation needs within",
                        "슬롯 밖에서 이 기대에는 within이 필요함"
                    )),
                }
            }
            LiveLine::Call(title) => node(PlanNodeKind::Step(PlanStep {
                title: Some(title.clone()),
                slot: None,
                nodes: Vec::new(),
            })),
            LiveLine::Slot(..) if in_slot => Err(human_text!(
                "a slot cannot stand in a slot",
                "슬롯 안에 슬롯을 쓸 수 없음"
            )),
            LiveLine::Slot(title, nanos) => node(PlanNodeKind::Step(PlanStep {
                title: Some(title.clone()),
                slot: Some(StepSlot {
                    step: step.clone(),
                    source,
                    length: time(registry, *nanos)?,
                    anchor: PlannedAnchor::Grid,
                    entries: Vec::new(),
                }),
                nodes: Vec::new(),
            })),
        }
    }
}

impl RunnablePlan {
    /// The same plan with `node` at the end of the block `at` of the body of the test `test`:
    /// `at` are the places of the steps from the outside in. `false`: there is no such block,
    /// and nothing changed.
    pub fn append_live(&mut self, test: usize, at: &[usize], node: PlanNode) -> bool {
        self.live_block(test, at)
            .map(|block| block.push(node))
            .is_some()
    }

    /// Takes back the last node of the block, which [`RunnablePlan::append_live`] put there.
    pub fn take_back_live(&mut self, test: usize, at: &[usize]) {
        if let Some(block) = self.live_block(test, at) {
            block.pop();
        }
    }

    fn live_block(&mut self, test: usize, at: &[usize]) -> Option<&mut Vec<PlanNode>> {
        self.live_tests()?.get_mut(test).and_then(|test| {
            let mut block = &mut test.body;
            for place in at {
                let PlanNodeKind::Step(step) = &mut block.get_mut(*place)?.kind else {
                    return None;
                };
                block = &mut step.nodes;
            }
            Some(block)
        })
    }
}

/// A duration of whole nanoseconds.
fn time(registry: &Registry, nanos: u64) -> Result<PlanValue, LocalizedText> {
    let unit = registry
        .units()
        .lookup("ns")
        .filter(|unit| unit.dimension == Dimension::Duration);
    let value = Decimal::from_parts(i128::from(nanos), 0);
    match (unit, value) {
        (Some(unit), Some(value)) => Ok(PlanValue::Literal(Value::Quantity(Quantity {
            value,
            unit: unit.clone(),
        }))),
        _ => Err(human_text!("no unit ns", "단위 ns가 없음")),
    }
}

struct Binder<'a> {
    plan: &'a Plan,
    driven: &'a Driven,
    registry: &'a Registry,
}

impl<'a> Binder<'a> {
    /// The role of this name or alias, with its type.
    fn role(&self, text: &str) -> Result<(Name, &'a DeviceType), LocalizedText> {
        let name = self
            .driven
            .aliases
            .iter()
            .find(|(alias, _)| alias == text)
            .map(|(_, name)| name.clone())
            .or_else(|| Name::new(text));
        let role = name.and_then(|name| self.plan.roles().iter().find(|role| role.role == name));
        let Some(role) = role else {
            return Err(human_text!(
                "the profile has no role {text}",
                "프로필에 역할 {text}이 없음"
            ));
        };
        match self.registry.type_by_id(&role.type_id) {
            Some(kind) => Ok((role.role.clone(), kind)),
            None => Err(human_text!(
                "Unresolved type {}",
                "풀리지 않은 타입 {}",
                role.type_id.name.as_str()
            )),
        }
    }

    /// A member of a capability group needs the group in the role's `needs`.
    fn offered(
        &self,
        role: &Name,
        member: &str,
        group: Option<&Name>,
    ) -> Result<(), LocalizedText> {
        let Some(group) = group else {
            return Ok(());
        };
        let needed = self
            .driven
            .needs
            .iter()
            .any(|(name, groups)| name == role && groups.contains(group));
        if needed {
            return Ok(());
        }
        Err(human_text!(
            "{member} is of the group {}, which the role {} does not need",
            "{member}은 그룹 {}의 것인데 역할 {}의 needs에 없음",
            group.as_str(),
            role.as_str()
        ))
    }

    fn invoke(
        &self,
        role: &str,
        verb: &str,
        args: &[(String, LiveValue)],
    ) -> Result<Invoke, LocalizedText> {
        let (role, kind) = self.role(role)?;
        let declared = Name::new(verb)
            .and_then(|name| kind.verb(&name))
            .ok_or_else(|| {
                human_text!(
                    "{} has no action {verb}",
                    "{}에 동작 {verb}이 없음",
                    kind.id.name.as_str()
                )
            })?;
        self.offered(&role, verb, declared.group.as_ref())?;
        Ok(Invoke {
            role,
            vendor: None,
            verb: declared.name.clone(),
            args: self.arguments(verb, &declared.params, args)?,
            below_min: Vec::new(),
            windows: Vec::new(),
        })
    }

    /// The reading with its field and arguments, and the type of the field's value.
    fn reading(
        &self,
        read: &LiveReading,
    ) -> Result<(ObservedReading, Option<ValueType>), LocalizedText> {
        let (role, kind) = self.role(&read.role)?;
        let declared: &Reading = Name::new(&read.reading)
            .and_then(|name| kind.reading(&name))
            .ok_or_else(|| {
                human_text!(
                    "{} has no reading {}",
                    "{}에 읽기 {}이 없음",
                    kind.id.name.as_str(),
                    read.reading
                )
            })?;
        self.offered(&role, &read.reading, declared.group.as_ref())?;
        if declared.derived.is_some() || kind.resources.is_sensitive(&declared.name) {
            return Err(human_text!(
                "the reading {} cannot be used in a Python or CSV test yet",
                "읽기 {}은 아직 파이썬과 CSV 테스트에서 쓸 수 없음",
                read.reading
            ));
        }
        let wanted = read
            .field
            .as_deref()
            .or(declared.default_field.as_ref().map(Name::as_str));
        let field = match (wanted, declared.fields.as_slice()) {
            (Some(wanted), fields) => fields.iter().find(|field| field.name.as_str() == wanted),
            (None, [single]) => Some(single),
            (None, _) => None,
        };
        let Some(field) = field else {
            let names: Vec<_> = declared.fields.iter().map(|f| f.name.as_str()).collect();
            return Err(human_text!(
                "the reading {} needs one of its fields: {}",
                "읽기 {}의 필드 하나가 필요함: {}",
                read.reading,
                names.join(", ")
            ));
        };
        Ok((
            ObservedReading {
                role,
                reading: declared.name.clone(),
                field: field.name.clone(),
                args: self.arguments(&read.reading, &declared.params, &read.args)?,
                class: declared.class,
                poll_period: match declared.class {
                    ReadingClass::Event => None,
                    ReadingClass::Level => declared.poll_period,
                },
                effective_period: match declared.class {
                    ReadingClass::Event => None,
                    ReadingClass::Level => declared.poll_period,
                },
            },
            Some(field.value_type.clone()),
        ))
    }

    fn arguments(
        &self,
        owner: &str,
        params: &[Param],
        given: &[(String, LiveValue)],
    ) -> Result<Vec<(Name, PlanValue)>, LocalizedText> {
        let mut args: Vec<(Name, PlanValue)> = Vec::new();
        for (name, value) in given {
            let Some(param) = params.iter().find(|param| param.name.as_str() == name) else {
                return Err(human_text!(
                    "{owner} has no argument {name}",
                    "{owner}에 인자 {name}이 없음"
                ));
            };
            let value = self.value(name, value, &param.value_type)?;
            if let Some((low, high)) = &param.range
                && crate::value::range_fault(&value, low, high).is_some()
            {
                return Err(human_text!(
                    "the argument {name} of {owner} is outside its declared range",
                    "{owner}의 인자 {name}이 선언된 범위 밖임"
                ));
            }
            args.push((param.name.clone(), PlanValue::Literal(value)));
        }
        for param in params {
            if args.iter().any(|(name, _)| *name == param.name) {
                continue;
            }
            match &param.default {
                Some(default) => {
                    args.push((param.name.clone(), PlanValue::Default(default.clone())));
                }
                None if param.required => {
                    return Err(human_text!(
                        "{owner} needs the argument {}",
                        "{owner}에 인자 {}가 필요함",
                        param.name.as_str()
                    ));
                }
                None => {}
            }
        }
        Ok(args)
    }

    /// `given` as a value of the declared type.
    fn value(
        &self,
        place: &str,
        given: &LiveValue,
        declared: &ValueType,
    ) -> Result<Value, LocalizedText> {
        let units = self.registry.units();
        let value = match (declared, given) {
            (ValueType::Quantity(dimension), LiveValue::Text(text)) => {
                return Quantity::parse(text, units)
                    .ok()
                    .filter(|quantity| quantity.unit.dimension == *dimension)
                    .map(Value::Quantity)
                    .ok_or_else(|| {
                        human_text!(
                            "{place} takes a {} with its unit, not \"{text}\"",
                            "{place}에는 단위를 붙인 {} 값이 필요한데 \"{text}\"를 줌",
                            declared.declaration(units)
                        )
                    });
            }
            (ValueType::Quantity(_), LiveValue::Int(_) | LiveValue::Number(_)) => {
                return Err(human_text!(
                    "{place} takes a {} written with its unit, as \"12 V\"",
                    "{place}에는 단위를 붙인 {} 값이 필요함(\"12 V\"처럼 씀)",
                    declared.declaration(units)
                ));
            }
            (ValueType::Int, LiveValue::Int(value)) => Some(Value::Int(*value)),
            (ValueType::Address, LiveValue::Int(value)) => {
                u64::try_from(*value).ok().map(Value::Address)
            }
            (ValueType::Bool, LiveValue::Bool(value)) => Some(Value::Bool(*value)),
            (ValueType::Text, LiveValue::Text(text)) => Some(Value::Text(text.clone())),
            (ValueType::Enum(words), LiveValue::Text(text)) => words
                .iter()
                .find(|word| word.as_str() == text)
                .map(|word| Value::Word(word.clone())),
            (ValueType::Bytes, LiveValue::Bytes(bytes)) => Some(Value::Bytes(bytes.clone())),
            (ValueType::Unit, LiveValue::Text(text)) => {
                units.lookup(text).map(|unit| Value::Unit(unit.clone()))
            }
            _ => None,
        };
        value.ok_or_else(|| {
            human_text!(
                "{place} takes {}, not {}",
                "{place}의 타입은 {}인데 {}를 줌",
                declared.declaration(units),
                shown(given)
            )
        })
    }

    fn observation(
        &self,
        read: &LiveReading,
        condition: &LiveCondition,
    ) -> Result<Observation, LocalizedText> {
        let (reading, value_type) = self.reading(read)?;
        let test = self.condition(&read.reading, &reading, value_type, condition)?;
        Ok(Observation {
            source: ObservedSource::Reading(reading),
            test,
        })
    }

    fn condition(
        &self,
        place: &str,
        reading: &ObservedReading,
        value_type: Option<ValueType>,
        condition: &LiveCondition,
    ) -> Result<PlanTestExpr, LocalizedText> {
        let refused = |why: LocalizedText| Err(why);
        if let LiveCondition::Occurs = condition {
            return match reading.class {
                ReadingClass::Event => Ok(PlanTestExpr::Occurs),
                ReadingClass::Level => refused(human_text!(
                    "{place} is a level: the expectation needs a condition",
                    "{place}은 수준 읽기임: 기대에 조건이 필요함"
                )),
            };
        }
        let Some(declared) = value_type else {
            return refused(human_text!("{place} has no value", "{place}에 값이 없음"));
        };
        let quantity = matches!(declared, ValueType::Quantity(_));
        let ordered = quantity || matches!(declared, ValueType::Int | ValueType::Address);
        let one = |given: &LiveValue| self.value(place, given, &declared).map(PlanValue::Literal);
        let compare = |op: CompareOp, given: &LiveValue| {
            Ok(PlanTestExpr::Compare {
                op,
                value: one(given)?,
            })
        };
        match condition {
            LiveCondition::Equals(_) | LiveCondition::Differs(_) if quantity => {
                refused(human_text!(
                    "{place} is measured: compare it with a tolerance or a range",
                    "{place}은 물리량임: 허용 오차나 범위로 견줌"
                ))
            }
            LiveCondition::AtLeast(_) | LiveCondition::AtMost(_) | LiveCondition::Between(..)
                if !ordered =>
            {
                refused(human_text!(
                    "the values of {place} have no order",
                    "{place}의 값에는 크고 작음이 없음"
                ))
            }
            LiveCondition::Equals(given) => compare(CompareOp::Eq, given),
            LiveCondition::Differs(given) => compare(CompareOp::Ne, given),
            LiveCondition::AtLeast(given) => compare(CompareOp::Ge, given),
            LiveCondition::AtMost(given) => compare(CompareOp::Le, given),
            LiveCondition::Between(low, high) => Ok(PlanTestExpr::InRange {
                low: one(low)?,
                high: one(high)?,
            }),
            LiveCondition::Contains(given)
                if matches!(declared, ValueType::Text | ValueType::Bytes) =>
            {
                Ok(PlanTestExpr::Contains(one(given)?))
            }
            LiveCondition::Near(center, tolerance) if quantity => {
                let Value::Quantity(center) = self.value(place, center, &declared)? else {
                    return refused(human_text!("{place} has no value", "{place}에 값이 없음"));
                };
                let tolerance = match tolerance {
                    LiveValue::Text(text) => Quantity::parse(text, self.registry.units()).ok(),
                    _ => None,
                };
                let bounded = tolerance.filter(|tolerance| {
                    Tolerance {
                        center: center.clone(),
                        tolerance: tolerance.clone(),
                    }
                    .bounds()
                    .is_ok()
                });
                match bounded {
                    Some(tolerance) => Ok(PlanTestExpr::Near {
                        op: CompareOp::Eq,
                        center: PlanValue::Literal(Value::Quantity(center)),
                        tolerance: PlanValue::Literal(Value::Quantity(tolerance)),
                    }),
                    None => refused(human_text!(
                        "the tolerance of {place} is no amount of its kind with a unit",
                        "{place}의 허용 오차가 단위를 붙인 같은 종류의 값이 아님"
                    )),
                }
            }
            _ => refused(human_text!(
                "this condition does not fit the values of {place}",
                "이 조건은 {place}의 값에 맞지 않음"
            )),
        }
    }
}

/// A given value as a refusal shows it.
fn shown(value: &LiveValue) -> String {
    match value {
        LiveValue::Int(value) => value.to_string(),
        LiveValue::Number(text) => text.clone(),
        LiveValue::Bool(value) => value.to_string(),
        LiveValue::Text(text) => format!("\"{text}\""),
        LiveValue::Bytes(bytes) => {
            let digits: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            format!("bytes {digits}")
        }
    }
}
