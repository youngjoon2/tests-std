//! Conditions and windows (description document, sections 3.5, 3.6, 4.4, 4.5 and 4.10 items
//! 5 and 6): what a condition reads (a reading of a role with its arguments, or a slot), the
//! class rules of levels and events, the test with its values, and the `within` lines with
//! their judging lines and `let` lines.

use hbs_catalog::extract::{NumberPattern, PATTERN, number_source};
use hbs_catalog::{ReadingClass, ReadingField};
use hbs_schema::{Name, Nanos, Spanned, Tolerance, Value, ValueType};
use hbs_script::{
    Argument, CompareOp, Condition, ConditionTest, Judge, Node, NodeKind, Operand, Reference,
    ValueExpr, WatchMode, Within,
};
use hbs_text::ByteRange;

use crate::action::{defaults, span};
use crate::bind::{Binder, BoundRole, Ctx, Named};
use crate::kind::PlanKind;
use crate::message;
use crate::node::{
    Observation, ObserveMode, ObservedReading, ObservedSource, Observer, PlanTestExpr, PlanValue,
    PlanWindow, WindowAnchor, WindowEntry,
};
use crate::step_slot::SlotEntry;
use crate::value::{self, Known};

/// Where a condition stands: what the class rules of design 6.6 allow there.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Site {
    /// `expect` outside a window: one read of a level (`needs-window` for an event).
    Check,
    /// `wait until`: a level read until it holds (`wait-until-event` for an event).
    WaitUntil,
    /// `watch never` in a test head: levels and events, in the background.
    WatchNever,
    /// `watch always` in a test head: a level only, true through the whole span
    /// (`always-on-event` for an event).
    WatchAlways,
}

/// A bound source: what the plan observes, the type of its value, and its token.
pub(crate) struct Source {
    pub(crate) source: ObservedSource,
    /// The type of the value read. `None`: the type is not known (a derived reading whose
    /// unit is not written), so no test of it binds.
    pub(crate) value_type: Option<ValueType>,
    pub(crate) event: bool,
    /// `ROLE.READING[.FIELD]`, or the `$` token.
    pub(crate) range: ByteRange,
    /// A reading the type declares sensitive (ADR 0062): a `let` of it names a secret.
    pub(crate) sensitive: bool,
    /// `h.state` of a session that ends only by a stop (`session-never-finishes`).
    pub(crate) never_finishes: bool,
}

/// The words of the two judging lines a window takes besides `expect`.
const ALWAYS: &str = "always";
const NEVER: &str = "never";

/// The range of the keyword `word` that starts the node range `range`.
fn keyword(range: ByteRange, word: &str) -> ByteRange {
    ByteRange {
        start: range.start,
        end: range.start.saturating_add(word.len()),
    }
}

impl<'a> Binder<'a> {
    /// Bind a reading, slot, or the single declared output of a code command.
    pub(crate) fn source(
        &mut self,
        ctx: &Ctx,
        operand: &'a Operand,
        line: ByteRange,
    ) -> Option<Source> {
        match operand {
            Operand::Reading {
                role,
                reading,
                field,
                args,
            } => {
                // The first name of a source is a handle when one is in scope (`hbs_plan.md`,
                // "P3-C1"): a handle's name is never a role's (`handle-is-role`).
                if let Some(found) = self.handle_source(ctx, role, reading, field.as_ref(), args) {
                    return found;
                }
                let bound = self.bound_role(ctx, role)?;
                let last = field.as_ref().map_or(reading.range, |field| field.range);
                let token = span(role.range, last);
                let written: Vec<&'a Argument> = args.iter().collect();
                let found =
                    self.reading_source(ctx, bound, reading, field.as_ref(), written, token)?;
                // An aggregate reading and a sensitive one are not run yet (P3-N2, P3-N4).
                let aggregate = bound.kind.resources.aggregate(&reading.value).is_some();
                if aggregate || found.sensitive {
                    self.stage_refuse(ctx);
                }
                Some(found)
            }
            Operand::Bare(name) => {
                self.report(ctx, PlanKind::OperandNotAllowed, name.range);
                None
            }
            Operand::Call(call) => {
                let registry = self.registry;
                let hbs_catalog::CommandLookup::Found(def) = registry.command(&call.name.value)
                else {
                    self.report(ctx, PlanKind::CallOutputUnavailable, line);
                    return None;
                };
                let (hbs_catalog::CommandKind::Code { .. }, [output]) =
                    (&def.kind, def.outputs.as_slice())
                else {
                    self.report(ctx, PlanKind::CallOutputUnavailable, line);
                    return None;
                };
                let (args, roles, names) =
                    self.call_arguments(ctx, call.args.iter().collect(), call, def)?;
                // ADR 0059: a `like` or `like_unit` output has the type the call gives it.
                let Some(value_type) = crate::expand::output_type(output, &names) else {
                    self.report(ctx, PlanKind::ValueType, call.name.range);
                    return None;
                };
                Some(Source {
                    source: ObservedSource::Code {
                        id: def.id.clone(),
                        args,
                        roles,
                        output: output.name.clone(),
                    },
                    value_type: Some(value_type),
                    event: output.class == Some(ReadingClass::Event),
                    range: call.name.range,
                    sensitive: false,
                    never_finishes: false,
                })
            }
            Operand::Reference(reference) => self.slot_source(ctx, reference),
            _ => {
                self.report(ctx, PlanKind::OperandNotAllowed, line);
                None
            }
        }
    }

    /// `$name` as a source: the slot of a `let` or a loop variable. A secret (`$secret.<name>`,
    /// a sensitive name, a group's `secret` parameter) is no source: `secret-flow` (ADR 0062).
    fn slot_source(&mut self, ctx: &Ctx, reference: &Spanned<Reference>) -> Option<Source> {
        let range = reference.range;
        let found = match &reference.value {
            Reference::Secret { .. } => Err(PlanKind::SecretFlow),
            Reference::Name { name, field: None } => match self.lookup(ctx, name) {
                None => Err(PlanKind::RefUnknown),
                Some(Named::Slot { id, .. }) if self.is_sensitive(*id) => Err(PlanKind::SecretFlow),
                Some(Named::Value {
                    value_type: hbs_schema::ValueType::Secret,
                    ..
                }) => Err(PlanKind::SecretFlow),
                Some(Named::Slot {
                    id,
                    value_type: Some(value_type),
                    ..
                }) => Ok((*id, value_type.clone())),
                Some(_) => Err(PlanKind::RefType),
            },
            _ => Err(PlanKind::RefType),
        };
        match found {
            Ok((id, value_type)) => Some(Source {
                source: ObservedSource::Slot(id),
                value_type: Some(value_type),
                event: false,
                range,
                sensitive: false,
                never_finishes: false,
            }),
            Err(kind) => {
                self.report(ctx, kind, range);
                None
            }
        }
    }

    /// A reading of a bound role: the reading of its type (`unresolved` on the reading name),
    /// of a group the DUT role needs (`group-missing` on the source token), the field read (as
    /// written, else the reading's default field, else its only field; `field-unknown`), and
    /// its arguments with their declared defaults. A derived reading has no field: its value is
    /// a quantity in the unit its `unit` argument writes.
    pub(crate) fn reading_source(
        &mut self,
        ctx: &Ctx,
        role: BoundRole<'a>,
        reading: &Spanned<Name>,
        field: Option<&Spanned<Name>>,
        written: Vec<&'a Argument>,
        token: ByteRange,
    ) -> Option<Source> {
        let Some(declared) = role.kind.reading(&reading.value) else {
            self.report(ctx, PlanKind::Unresolved, reading.range);
            return None;
        };
        let mut complete = true;
        if let Some(group) = &declared.group
            && !role.offers(group)
        {
            self.report(ctx, PlanKind::GroupMissing, token);
            complete = false;
        }
        let find = |name: &Name| {
            declared
                .fields
                .iter()
                .find(|candidate| candidate.name == *name)
        };
        let chosen: Result<Option<&ReadingField>, ByteRange> = match field {
            Some(field) => find(&field.value).map(Some).ok_or(field.range),
            None => match (&declared.default_field, declared.fields.as_slice()) {
                (Some(default), _) => find(default).map(Some).ok_or(reading.range),
                (None, [single]) => Ok(Some(single)),
                (None, []) if declared.derived.is_some() => Ok(None),
                _ => Err(reading.range),
            },
        };
        let field = match chosen {
            Ok(field) => field,
            Err(range) => {
                self.report(ctx, PlanKind::FieldUnknown, range);
                return None;
            }
        };
        let owner = format!("{}.{}", role.kind.id.name.as_str(), declared.name.as_str());
        let (given, arguments_complete) =
            self.arguments(ctx, &owner, None, &written, &declared.params, token);
        if declared.derived.is_some() && number_source(role.kind, declared).is_some() {
            self.pattern_input(ctx, &given);
        }
        if !(complete && arguments_complete) {
            return None;
        }
        let value_type = match field {
            Some(field) => Some(field.value_type.clone()),
            // A derived reading (`console.number`): the unit its `unit` argument gives.
            None => given
                .iter()
                .find_map(|argument| match &argument.bound.known {
                    Known::One(Value::Unit(unit)) => {
                        Some(ValueType::Quantity(unit.dimension.clone()))
                    }
                    _ => None,
                }),
        };
        let field_name = field.map_or_else(|| declared.name.clone(), |field| field.name.clone());
        let mut args: Vec<(Name, PlanValue)> = Vec::new();
        let filled = defaults(&declared.params, &given);
        args.extend(
            given
                .into_iter()
                .map(|given| (given.name, given.bound.value)),
        );
        args.extend(filled);
        let event = declared.class == ReadingClass::Event;
        let sensitive = role.kind.resources.is_sensitive(&declared.name);
        Some(Source {
            source: ObservedSource::Reading(ObservedReading {
                role: role.name.clone(),
                reading: declared.name.clone(),
                field: field_name,
                args,
                class: declared.class,
                poll_period: if event { None } else { declared.poll_period },
                // The estimate of plan OD-32 (a) is set where the reading is sampled beside
                // others: a window's observer, a `watch`, a `wait until` (section 3.5).
                effective_period: None,
            }),
            value_type,
            event,
            range: token,
            sensitive,
            never_finishes: false,
        })
    }

    /// The `pattern` input of a derived reading the extractor reads
    /// (`hbs_catalog::extract::number_source`): a value known when the plan is made (written, a
    /// `$dut.` value, each value of a `for each`) that `NumberPattern::parse` takes, the function
    /// the engine reads the reading's items with. `pattern-invalid` on the argument's value
    /// otherwise (FX-ENG3, section 4.4.2). A pattern argument that did not bind has its own
    /// finding.
    fn pattern_input(&mut self, ctx: &Ctx, given: &[crate::action::Given<'_>]) {
        let Some(pattern) = given.iter().find(|given| given.name.as_str() == PATTERN) else {
            return;
        };
        let reads = |value: &Value| matches!(value, Value::Text(text) if NumberPattern::parse(text).is_ok());
        let fits = match &pattern.bound.known {
            Known::One(value) => reads(value),
            Known::Each(values) => values.iter().all(|located| reads(&located.value)),
            Known::Unknown => false,
        };
        if !fits {
            self.report(ctx, PlanKind::PatternInvalid, pattern.bound.range);
        }
    }

    /// Whether `source` can be read over time, as a line of a window, a `wait until` and a
    /// `watch` read theirs: a reading of a role. A `$name` (one value for the run) and a `call`
    /// (a code command's output, which has no sample instants) are `source-not-sampled` on
    /// their token (FR judgment D-4: design 6.4 to 6.6 give such a line no meaning).
    pub(crate) fn sampled(&mut self, ctx: &Ctx, source: &Source) -> bool {
        match source.source {
            // A handle read is a level of the session (contract change P3-C1).
            ObservedSource::Reading(_) | ObservedSource::Handle(_) => true,
            _ => {
                self.report(ctx, PlanKind::SourceNotSampled, source.range);
                false
            }
        }
    }

    /// The observation of a condition of a line whose node range is `line`, at `site`: the
    /// class rules of design 6.6 first (`needs-window`, `wait-until-event`, `always-on-event`),
    /// then the test. A `wait until` and a `watch` read their source over time
    /// ([`Binder::sampled`]).
    pub(crate) fn observation(
        &mut self,
        ctx: &Ctx,
        condition: &'a Condition,
        line: ByteRange,
        site: Site,
    ) -> Option<Observation> {
        let outer = self.current.replace(line);
        let found = self.observation_here(ctx, condition, line, site);
        self.current = outer;
        found
    }

    fn observation_here(
        &mut self,
        ctx: &Ctx,
        condition: &'a Condition,
        line: ByteRange,
        site: Site,
    ) -> Option<Observation> {
        let source = self.source(ctx, &condition.left, line)?;
        if site != Site::Check && !self.sampled(ctx, &source) {
            return None;
        }
        if source.event {
            let refused = match site {
                Site::Check => Some(PlanKind::NeedsWindow),
                Site::WaitUntil => Some(PlanKind::WaitUntilEvent),
                Site::WatchAlways => Some(PlanKind::AlwaysOnEvent),
                Site::WatchNever => None,
            };
            if let Some(kind) = refused {
                self.report(ctx, kind, source.range);
                return None;
            }
        }
        let test = self.test(ctx, &source, &condition.test)?;
        Some(Observation {
            source: source.source,
            test,
        })
    }

    /// The test of a condition with its values bound to the type of the source's value.
    ///
    /// `==` and `!=` on a quantity need a tolerance `+-` (`eq-needs-tolerance` on the
    /// operator), which binds as `Near` and is checked with `hbs_schema::Tolerance`. A source
    /// alone ("it occurs") reads an event (`occurs-needs-event` on the source token).
    /// `contains` takes a text or bytes, `matches` a text. An order (`<`, `<=`, `>`, `>=`) or a
    /// range on a value other than a quantity, an integer or an address (a word, a text, a
    /// `bool`, bytes, a path, a role, a unit) is `order-on-word` on the operator or on `in`, and
    /// the line has no node (4.13.1).
    pub(crate) fn test(
        &mut self,
        ctx: &Ctx,
        source: &Source,
        test: &'a ConditionTest,
    ) -> Option<PlanTestExpr> {
        if let ConditionTest::Occurs = test {
            if source.event {
                return Some(PlanTestExpr::Occurs);
            }
            self.report(ctx, PlanKind::OccursNeedsEvent, source.range);
            return None;
        }
        let Some(declared) = source.value_type.clone() else {
            let written = match test {
                ConditionTest::Compare { value, .. }
                | ConditionTest::Contains(value)
                | ConditionTest::Matches(value) => value.range,
                ConditionTest::InRange { low, .. } => low.range,
                _ => source.range,
            };
            self.report(ctx, PlanKind::ValueType, written);
            return None;
        };
        let quantity = matches!(declared, ValueType::Quantity(_));
        // Only quantities, integers and addresses have an order the engine judges (design 6.4,
        // `hbs_engine.md` 5.3, FR judgment D-5); an order or a range on any other value (a word,
        // a text, a `bool`, bytes, a path, a role, a unit) is `order-on-word`.
        let word = !matches!(
            declared,
            ValueType::Quantity(_) | ValueType::Int | ValueType::Address
        );
        match test {
            ConditionTest::Compare { op, value } => {
                let ordered = matches!(
                    op.value,
                    CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge
                );
                if ordered && word {
                    self.report(ctx, PlanKind::OrderOnWord, op.range);
                    return None;
                }
                let equality = !ordered;
                if let ValueExpr::Toleranced { center, tolerance } = &value.value {
                    if !(quantity && equality) {
                        self.report(ctx, PlanKind::ValueType, value.range);
                        return None;
                    }
                    return self.near(ctx, op.value, center, tolerance, &declared);
                }
                // `h.state == finished` of a session that ends only by a stop can never hold.
                let finished = matches!(&value.value, ValueExpr::Word(word) if word.as_str() == hbs_catalog::session::SessionState::Finished.as_str());
                if source.never_finishes && op.value == CompareOp::Eq && finished {
                    self.report(ctx, PlanKind::SessionNeverFinishes, value.range);
                    return None;
                }
                let mut fits = true;
                if equality && quantity {
                    self.report(ctx, PlanKind::EqNeedsTolerance, op.range);
                    fits = false;
                }
                let bound = self.value(ctx, value, &declared);
                Some(PlanTestExpr::Compare {
                    op: op.value,
                    value: bound.filter(|_| fits)?.value,
                })
            }
            ConditionTest::InRange { low, high } => {
                if word {
                    let keyword = self.in_keyword(ctx.file, source.range, low.range);
                    self.report(ctx, PlanKind::OrderOnWord, keyword);
                    return None;
                }
                let low = self.value(ctx, low, &declared);
                let high = self.value(ctx, high, &declared);
                let (low, high) = (low?, high?);
                Some(PlanTestExpr::InRange {
                    low: low.value,
                    high: high.value,
                })
            }
            ConditionTest::Contains(value) => {
                if !matches!(declared, ValueType::Text | ValueType::Bytes) {
                    self.report(ctx, PlanKind::ValueType, value.range);
                    return None;
                }
                let bound = self.value(ctx, value, &declared)?;
                Some(PlanTestExpr::Contains(bound.value))
            }
            ConditionTest::Matches(value) => {
                if declared != ValueType::Text {
                    self.report(ctx, PlanKind::ValueType, value.range);
                    return None;
                }
                let bound = self.value(ctx, value, &declared)?;
                Some(PlanTestExpr::Matches(bound.value))
            }
            _ => {
                self.report(ctx, PlanKind::ValueType, source.range);
                None
            }
        }
    }

    /// `== center +- tolerance` (or `!=`) on a quantity: the centre of the field's type, the
    /// tolerance of the centre's dimension or a ratio (`dimension-mismatch` on the tolerance),
    /// and, when both are known, the bounds `hbs_schema::Tolerance` gives (its errors on the
    /// tolerance: `tolerance-below-zero`, `ratio-of-temperature`, …).
    fn near(
        &mut self,
        ctx: &Ctx,
        op: CompareOp,
        center: &'a Spanned<ValueExpr>,
        tolerance: &'a Spanned<ValueExpr>,
        declared: &ValueType,
    ) -> Option<PlanTestExpr> {
        let centre = self.value(ctx, center, declared);
        let tolerated = match &tolerance.value {
            ValueExpr::Quantity { number, unit } => match self.registry.units().lookup(&unit.value)
            {
                None => {
                    self.report(ctx, PlanKind::UnitUnknown, unit.range);
                    None
                }
                Some(found) => {
                    let same = matches!(declared, ValueType::Quantity(dimension) if *dimension == found.dimension);
                    if same || found.dimension == hbs_schema::Dimension::Ratio {
                        Some(hbs_schema::Quantity {
                            value: *number,
                            unit: found.clone(),
                        })
                    } else {
                        self.report(ctx, PlanKind::DimensionMismatch, tolerance.range);
                        None
                    }
                }
            },
            ValueExpr::Number(_) => {
                self.report(ctx, PlanKind::UnitMissing, tolerance.range);
                None
            }
            _ => {
                self.report(ctx, PlanKind::ValueType, tolerance.range);
                None
            }
        };
        let (centre, tolerated) = (centre?, tolerated?);
        if let Known::One(Value::Quantity(at)) = &centre.known {
            let bounds = Tolerance {
                center: at.clone(),
                tolerance: tolerated.clone(),
            }
            .bounds();
            if let Err(error) = bounds {
                let kind = value::quantity_fault(&error, PlanKind::ValueType);
                self.report(ctx, kind, tolerance.range);
                return None;
            }
        }
        Some(PlanTestExpr::Near {
            op,
            center: centre.value,
            tolerance: PlanValue::Literal(Value::Quantity(tolerated)),
        })
    }

    /// The range of the keyword `in` of a range test: between the source token and the low
    /// value. The whole gap when the document does not hold it.
    fn in_keyword(&self, file: usize, source: ByteRange, low: ByteRange) -> ByteRange {
        let gap = ByteRange {
            start: source.end,
            end: low.start,
        };
        let found = self.written(file, gap).and_then(|text| {
            let at = text.find("in")?;
            let start = gap.start.checked_add(at)?;
            Some(ByteRange {
                start,
                end: start.checked_add(2)?,
            })
        });
        found.unwrap_or(gap)
    }

    /// The windows under a line (an action, a `start`, a `call`), in line order. A `within`
    /// whose length or delay does not bind is no window; its judging lines are still bound and
    /// say what they find. `typical` is the typical latency the line's verb declares.
    pub(crate) fn windows_under(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        anchor: WindowAnchor,
        unconfirmed: bool,
        typical: Option<Nanos>,
    ) -> Vec<PlanWindow> {
        let mut windows = Vec::new();
        for child in &node.children {
            if let NodeKind::Within(within) = &child.kind {
                windows.extend(self.window(ctx, child, within, anchor, unconfirmed));
            }
        }
        self.estimate(ctx, &mut windows, typical);
        windows
    }

    /// The windows of one line once they are all bound (sections 3.5 and 4.13.1): each polled
    /// level observer's effective period (its declared period times the polled level observers
    /// of its role in these windows and in the test's `watch` lines), the words of the
    /// windows' `needs-hold` findings, which name that period, and `window-too-short` on a
    /// window shorter than `typical` or than the effective period of one of its observers.
    pub(crate) fn estimate(
        &mut self,
        ctx: &Ctx,
        windows: &mut [PlanWindow],
        typical: Option<Nanos>,
    ) {
        let sources = windows
            .iter()
            .flat_map(|window| window.entries.iter())
            .filter_map(|entry| match entry {
                WindowEntry::Observer(observer) => Some(&observer.observation.source),
                // The lines of an ordered expectation read an event: nothing is polled.
                WindowEntry::Let(_) | WindowEntry::Ordered(_) => None,
            });
        let counts = crate::head::polled(sources);
        self.note_line(&counts);
        let count_of = |role: &Name| {
            counts
                .iter()
                .find(|(name, _)| name == role)
                .map_or(0, |(_, count)| *count)
        };
        let mut periods: Vec<(Name, Nanos)> = Vec::new();
        for window in windows.iter_mut() {
            for entry in &mut window.entries {
                let WindowEntry::Observer(observer) = entry else {
                    continue;
                };
                let ObservedSource::Reading(reading) = &mut observer.observation.source else {
                    continue;
                };
                let Some(poll) = reading.poll_period else {
                    continue;
                };
                let count = count_of(&reading.role).saturating_add(self.watch_count(&reading.role));
                let period = Nanos(poll.0.saturating_mul(count.max(1)));
                reading.effective_period = Some(period);
                if !periods.iter().any(|(name, _)| *name == reading.role) {
                    periods.push((reading.role.clone(), period));
                }
            }
        }
        for (mark, role, poll, written) in std::mem::take(&mut self.holds) {
            let period = periods
                .iter()
                .find(|(name, _)| *name == role)
                .map_or(poll, |(_, period)| *period);
            self.findings
                .reword(mark, message::needs_hold(&written, period));
        }
        for window in windows.iter() {
            self.reversed(ctx, window);
            self.too_short(ctx, window, typical);
        }
    }

    /// `window-reversed` on the `within` line of `window` (once) when its delay `D` can be
    /// later than its length `T` (`within 2 s .. 1 s`): the interval `[d + D, d + T]` would
    /// end before it starts (design 6.5). Each pair of the values a `for each` lists is looked
    /// at; what a run fills in is not.
    fn reversed(&mut self, ctx: &Ctx, window: &PlanWindow) {
        let Some(delay) = &window.delay else {
            return;
        };
        let delays = self.durations_of(delay);
        let lengths = self.durations_of(&window.length);
        let reversed = delays
            .iter()
            .any(|delay| lengths.iter().any(|length| delay.0 > length.0));
        if reversed {
            self.report(ctx, PlanKind::WindowReversed, window.source.range);
        }
    }

    /// `window-too-short` on the `within` line of `window` (once) when one length it can have
    /// (`T`, or `T - D` with a delay) is shorter than the typical latency of the verb it is
    /// attached to or than the effective period of one of its polled level observers. Equal
    /// is enough; what is not declared, or a length a run fills in, is not compared (OD-31,
    /// OD-32).
    fn too_short(&mut self, ctx: &Ctx, window: &PlanWindow, typical: Option<Nanos>) {
        let mut shortest_needed: Option<Nanos> = typical;
        for entry in &window.entries {
            if let WindowEntry::Observer(observer) = entry
                && let ObservedSource::Reading(reading) = &observer.observation.source
                && let Some(period) = reading.effective_period
            {
                shortest_needed = Some(shortest_needed.map_or(period, |needed| needed.max(period)));
            }
        }
        let Some(needed) = shortest_needed else {
            return;
        };
        let lengths = self.durations_of(&window.length);
        let delays = match &window.delay {
            None => vec![Nanos(0)],
            Some(delay) => self.durations_of(delay),
        };
        let short = lengths.iter().any(|length| {
            delays.iter().any(|delay| {
                length
                    .0
                    .checked_sub(delay.0)
                    .is_some_and(|open| open < needed.0)
            })
        });
        if short {
            self.report(ctx, PlanKind::WindowTooShort, window.source.range);
        }
    }

    /// The durations a plan value can have when the plan is built: written, read from the
    /// profile, declared by default, or listed by a `for each`. A `let` slot's is not known.
    fn durations_of(&self, value: &PlanValue) -> Vec<Nanos> {
        let values: Vec<Value> = match value {
            PlanValue::Literal(value)
            | PlanValue::Default(value)
            | PlanValue::Dut { value, .. } => {
                vec![value.clone()]
            }
            // A secret is no time.
            PlanValue::Secret(_) => Vec::new(),
            PlanValue::Slot(slot) => self
                .names
                .iter()
                .rev()
                .find_map(|entry| match &entry.named {
                    Named::Slot { id, known, .. } if id == slot => Some(known.clone()),
                    _ => None,
                })
                .map_or_else(Vec::new, |known| match known {
                    Known::One(value) => vec![value],
                    Known::Each(located) => located.into_iter().map(|at| at.value).collect(),
                    Known::Unknown => Vec::new(),
                }),
        };
        values
            .iter()
            .filter_map(|value| match value {
                Value::Quantity(time) => time.to_nanos().ok(),
                _ => None,
            })
            .collect()
    }

    /// One `within` line: its delay, length and `full` as written, and its entries in line
    /// order. `unconfirmed` says whether the line the window is attached to is a stimulus the
    /// declarations cannot confirm (section 3.6).
    pub(crate) fn window(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        within: &'a Within,
        anchor: WindowAnchor,
        unconfirmed: bool,
    ) -> Option<PlanWindow> {
        let delay = within.delay.as_ref().map(|delay| self.duration(ctx, delay));
        let length = self.duration(ctx, &within.length);
        let delayed = within.delay.is_some();
        let mut entries = Vec::new();
        for entry in self.entries(ctx, node, Some(anchor), delayed, unconfirmed) {
            match entry {
                SlotEntry::Observer(observer) => entries.push(WindowEntry::Observer(observer)),
                SlotEntry::Let(bound) => entries.push(WindowEntry::Let(bound)),
                SlotEntry::Ordered(ordered) => entries.push(WindowEntry::Ordered(ordered)),
                // A window has no end read: the script refuses one there
                // (`at-end-needs-slot`).
                SlotEntry::EndRead(_) => {}
            }
        }
        let (step, source) = self.place(ctx.file, node, &ctx.path)?;
        let delay = match delay {
            None => None,
            Some(Some(bound)) => Some(bound.value),
            Some(None) => return None,
        };
        Some(PlanWindow {
            step,
            source,
            anchor,
            delay,
            length: length?.value,
            full: within.full.is_some(),
            entries,
        })
    }

    /// The judging lines and `let` lines of a window (`anchor`) or of a slot (`None`): an
    /// `expect` with `then` lines under it is an ordered expectation, an `expect … at end` an
    /// end read (ADR 0067). A judging line that does not bind is no entry. A held `always` or
    /// `never` carries the script's finding (`hold-not-allowed`). The warning
    /// `window-from-send` goes on the keyword of a bound `always` or `never` in a window without
    /// a delay under an action (section 4.13).
    pub(crate) fn entries(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        anchor: Option<WindowAnchor>,
        delayed: bool,
        unconfirmed: bool,
    ) -> Vec<SlotEntry> {
        let mut entries = Vec::new();
        for child in &node.children {
            self.visits = self.visits.saturating_add(1);
            let ordered = child
                .children
                .iter()
                .any(|line| matches!(line.kind, NodeKind::Then(_)));
            let (mode, condition, hold) = match &child.kind {
                NodeKind::Expect(Judge {
                    condition,
                    at_end: Some(_),
                    ..
                }) => {
                    entries.extend(self.end_read(ctx, child, condition).map(SlotEntry::EndRead));
                    continue;
                }
                NodeKind::Expect(Judge {
                    condition,
                    hold: None,
                    at_end: None,
                }) if ordered => {
                    entries.extend(self.ordered(ctx, child, condition).map(SlotEntry::Ordered));
                    continue;
                }
                NodeKind::Expect(Judge {
                    condition, hold, ..
                }) => (ObserveMode::Expect, condition, hold.as_ref()),
                NodeKind::Always(Judge {
                    condition,
                    hold: None,
                    ..
                }) => (ObserveMode::Always, condition, None),
                NodeKind::Never(Judge {
                    condition,
                    hold: None,
                    ..
                }) => (ObserveMode::Never, condition, None),
                NodeKind::Let { name, source } => {
                    entries.extend(
                        self.window_let(ctx, child, name, source)
                            .map(SlotEntry::Let),
                    );
                    continue;
                }
                _ => continue,
            };
            let Some((observer, token)) = self.observer(ctx, child, mode, condition, hold) else {
                continue;
            };
            let from_send = anchor == Some(WindowAnchor::Action) && !delayed;
            match mode {
                ObserveMode::Always if from_send => {
                    self.report(ctx, PlanKind::WindowFromSend, keyword(child.range, ALWAYS));
                }
                ObserveMode::Never if from_send => {
                    self.report(ctx, PlanKind::WindowFromSend, keyword(child.range, NEVER));
                }
                _ => {}
            }
            self.needs_hold(ctx, child, &observer, token);
            let stimulus = mode == ObserveMode::Never
                && unconfirmed
                && matches!(anchor, Some(WindowAnchor::Action | WindowAnchor::Call));
            if stimulus {
                self.report(
                    ctx,
                    PlanKind::StimulusUnconfirmed,
                    keyword(child.range, NEVER),
                );
            }
            entries.push(SlotEntry::Observer(Observer {
                stimulus_unconfirmed: stimulus,
                ..observer
            }));
        }
        entries
    }

    /// `needs-hold` on the line `node` of the window observer `observer` (design 6.9): an
    /// `expect` without `for` that holds a polled level against a range or an order passes
    /// when the level touches it once. Its words name the source as written at `token` and a
    /// hold of the effective period, given once the line's windows are bound.
    pub(crate) fn needs_hold(
        &mut self,
        ctx: &Ctx,
        node: &Node,
        observer: &Observer,
        token: ByteRange,
    ) {
        if observer.mode != ObserveMode::Expect || observer.hold.is_some() {
            return;
        }
        // A handle's field is a polled level too (contract change P3-C1); its state is not polled.
        let (role, poll) = match &observer.observation.source {
            ObservedSource::Reading(reading) => (&reading.role, reading.poll_period),
            ObservedSource::Handle(read) => (&read.role, read.poll_period),
            _ => return,
        };
        let Some(poll) = poll else {
            return;
        };
        let by_range = match &observer.observation.test {
            PlanTestExpr::InRange { .. } => true,
            PlanTestExpr::Compare { op, .. } => matches!(
                op,
                CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge
            ),
            _ => false,
        };
        if !by_range {
            return;
        }
        let written = match ctx.at {
            None => self.written(ctx.file, token),
            Some(_) => None,
        };
        let mark = self.findings.mark();
        self.report(ctx, PlanKind::NeedsHold, node.range);
        if let Some(written) = written {
            let count = 1 + self.watch_count(role);
            self.findings.reword(
                mark,
                message::needs_hold(written, Nanos(poll.0.saturating_mul(count))),
            );
            self.holds
                .push((mark, role.clone(), poll, written.to_owned()));
        }
    }

    /// One judging line of a window with its hold `for D` (a level only: `hold-on-event` on
    /// the time), and the range of its source as written. An `always` reads a level only: on
    /// an event it is `always-on-event` on the source token, before its test (design 6.6, the
    /// class rule first as at the other places).
    pub(crate) fn observer(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        mode: ObserveMode,
        condition: &'a Condition,
        hold: Option<&'a Spanned<ValueExpr>>,
    ) -> Option<(Observer, ByteRange)> {
        let outer = self.current.replace(node.range);
        let found = self.observer_here(ctx, node, mode, condition, hold);
        self.current = outer;
        found
    }

    fn observer_here(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        mode: ObserveMode,
        condition: &'a Condition,
        hold: Option<&'a Spanned<ValueExpr>>,
    ) -> Option<(Observer, ByteRange)> {
        let source = self.source(ctx, &condition.left, node.range)?;
        if !self.sampled(ctx, &source) {
            return None;
        }
        if source.event && mode == ObserveMode::Always {
            self.report(ctx, PlanKind::AlwaysOnEvent, source.range);
            return None;
        }
        let test = self.test(ctx, &source, &condition.test);
        let hold = match hold {
            None => None,
            Some(_) if source.event => {
                if let Some(held) = hold {
                    self.report(ctx, PlanKind::HoldOnEvent, held.range);
                }
                return None;
            }
            Some(held) => Some(self.duration(ctx, held)?.value),
        };
        let test = test?;
        let (step, source_map) = self.place(ctx.file, node, &ctx.path)?;
        Some((
            Observer {
                step,
                source: source_map,
                mode,
                observation: Observation {
                    source: source.source,
                    test,
                },
                hold,
                stimulus_unconfirmed: false,
            },
            source.range,
        ))
    }

    /// A `watch always C` or `watch never C` line of a test head: an observer at the test's
    /// path, without a hold and without a stimulus. `watch always` reads a level only.
    pub(crate) fn watch(
        &mut self,
        ctx: &Ctx,
        node: &'a Node,
        mode: WatchMode,
        condition: &'a Condition,
    ) -> Option<Observer> {
        let (mode, site) = match mode {
            WatchMode::Always => (ObserveMode::Always, Site::WatchAlways),
            WatchMode::Never => (ObserveMode::Never, Site::WatchNever),
        };
        let observation = self.observation(ctx, condition, node.range, site)?;
        let (step, source) = self.place(ctx.file, node, &ctx.path)?;
        Some(Observer {
            step,
            source,
            mode,
            observation,
            hold: None,
            stimulus_unconfirmed: false,
        })
    }
}
