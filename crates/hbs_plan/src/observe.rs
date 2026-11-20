//! Windows and conditions: the `within` under an action and its judging lines, the `expect`
//! outside a window, and a condition read as an observation of a role (description document,
//! sections 4.4 and 4.5).

use hbs_catalog::{DeviceType, ReadingClass, ReadingField};
use hbs_schema::{Name, ScopeSeg, Spanned, Value, ValueType};
use hbs_script::{
    CompareOp, Condition, ConditionTest, Judge, Node, NodeKind, Operand, ValueExpr, Within,
};
use hbs_text::ByteRange;

use crate::build::{ALWAYS, Binder, keyword, literal_duration, source};
use crate::kind::PlanKind;
use crate::node::{
    Observation, ObserveMode, ObservedReading, ObservedSource, Observer, PlanTestExpr, PlanValue,
    PlanWindow, WindowAnchor, WindowEntry,
};
use crate::value;

/// Where the findings about a condition go in the document.
#[derive(Clone, Copy)]
pub(crate) enum Place {
    /// A condition of this document, on the line whose node range this is: a finding on a
    /// token of the condition is on that token, a finding on the condition on the line.
    Line(ByteRange),
    /// A condition of another file (a type's `safe.confirm`): every finding is on this range
    /// of this document.
    All(ByteRange),
}

impl Place {
    /// The document range of a finding on the token at `range` of the condition.
    fn token(self, range: ByteRange) -> ByteRange {
        match self {
            Place::Line(_) => range,
            Place::All(at) => at,
        }
    }

    /// The document range of a finding on the whole line of the condition.
    fn line(self) -> ByteRange {
        match self {
            Place::Line(range) | Place::All(range) => range,
        }
    }
}

impl<'a> Binder<'a> {
    /// The window of a bound action: the first `within` line under it, when that line has
    /// neither delay nor `full`. Every other `within` under the action is `not-supported-yet`
    /// and the lines under it are not bound (several windows, delays and `full` come with
    /// contract 25).
    pub(crate) fn window_of(&mut self, node: &'a Node, path: &[ScopeSeg]) -> Option<PlanWindow> {
        let mut window = None;
        let mut first = true;
        for child in &node.children {
            match &child.kind {
                NodeKind::Within(within) => {
                    let plain = first && within.delay.is_none() && within.full.is_none();
                    first = false;
                    if plain {
                        window = self.window(child, within, path);
                    } else {
                        self.findings.report(PlanKind::NotSupportedYet, child.range);
                    }
                }
                NodeKind::Broken | NodeKind::Uninterpreted => {}
                _ => self.findings.report(PlanKind::NotSupportedYet, child.range),
            }
        }
        window
    }

    /// One plain `within` line under an action: its length and its judging lines.
    ///
    /// A judging line that does not bind is not an observer. A window without any typed
    /// `expect` or `always` line under it is `empty-window`. Each bound `always` has the
    /// warning `window-from-send`: a window without a delay judges from the send instant.
    fn window(&mut self, node: &'a Node, within: &Within, path: &[ScopeSeg]) -> Option<PlanWindow> {
        let step = self.step(node, path);
        let length = self.duration(&within.length);
        let mut entries = Vec::new();
        let mut judging = false;
        for child in &node.children {
            let (mode, condition) = match &child.kind {
                // A hold `for D` is a form of contract 22 that this crate does not plan yet:
                // such a line falls to the arm of the other typed lines.
                NodeKind::Expect(Judge {
                    condition,
                    hold: None,
                }) => (ObserveMode::Expect, condition),
                NodeKind::Always(Judge {
                    condition,
                    hold: None,
                }) => (ObserveMode::Always, condition),
                NodeKind::Broken | NodeKind::Uninterpreted => continue,
                _ => {
                    self.findings.report(PlanKind::NotSupportedYet, child.range);
                    continue;
                }
            };
            judging = true;
            let Some(observation) = self.condition(condition, child.range) else {
                continue;
            };
            let Some(observer_step) = self.step(child, path) else {
                continue;
            };
            if mode == ObserveMode::Always {
                self.findings
                    .report(PlanKind::WindowFromSend, keyword(child.range, ALWAYS));
            }
            entries.push(WindowEntry::Observer(Observer {
                step: observer_step,
                source: source(child),
                mode,
                observation,
                hold: None,
                stimulus_unconfirmed: false,
            }));
        }
        if !judging {
            self.findings.report(PlanKind::EmptyWindow, node.range);
        }
        Some(PlanWindow {
            step: step?,
            source: source(node),
            anchor: WindowAnchor::Action,
            delay: None,
            length: literal_duration(length?),
            full: false,
            entries,
        })
    }

    /// The observation of a condition of an `expect` or `always` line whose node range is
    /// `line`. The left operand is `role.reading[.field]` of a role of the file's `uses`
    /// lines; a bare name is `operand-not-allowed`. A condition of a form this crate does not
    /// plan yet is `not-supported-yet` on the line before anything else (`is_bound_form`).
    pub(crate) fn condition(
        &mut self,
        condition: &Condition,
        line: ByteRange,
    ) -> Option<Observation> {
        if !is_bound_form(condition) {
            self.findings.report(PlanKind::NotSupportedYet, line);
            return None;
        }
        let (role, reading, field) = match &condition.left {
            Operand::Reading {
                role,
                reading,
                field,
                ..
            } => (role, reading, field.as_ref()),
            Operand::Bare(name) => {
                self.findings
                    .report(PlanKind::OperandNotAllowed, name.range);
                return None;
            }
            // Not reached: `is_bound_form` let no other source through.
            _ => {
                self.findings.report(PlanKind::NotSupportedYet, line);
                return None;
            }
        };
        let Some(slot) = self.role(&role.value) else {
            self.findings.report(PlanKind::RoleUnknown, role.range);
            return None;
        };
        // A role whose `uses` line did not bind: that line's finding stands for this one.
        let kind = slot.bound?;
        self.observe(
            &role.value,
            kind,
            reading,
            field,
            &condition.test,
            Place::Line(line),
        )
    }

    /// What `role` reads and how it is judged: the reading and field of its type that the
    /// condition names, the reading's poll period, and the condition's test with its values
    /// bound to the field's type as written.
    ///
    /// A reading the type does not have is `unresolved`, a field the reading does not have
    /// `field-unknown`, and so is a reading of several fields named without a field. Stage 1
    /// observes polled levels only: any other reading is `not-supported-yet`.
    pub(crate) fn observe(
        &mut self,
        role: &Name,
        kind: &DeviceType,
        reading: &Spanned<Name>,
        field: Option<&Spanned<Name>>,
        test: &ConditionTest,
        place: Place,
    ) -> Option<Observation> {
        let Some(declared) = kind.reading(&reading.value) else {
            self.findings
                .report(PlanKind::Unresolved, place.token(reading.range));
            return None;
        };
        let poll_period = match (declared.class, declared.poll_period) {
            (ReadingClass::Level, Some(period)) => period,
            _ => {
                self.findings
                    .report(PlanKind::NotSupportedYet, place.line());
                return None;
            }
        };
        let found = match field {
            Some(field) => declared
                .fields
                .iter()
                .find(|candidate| candidate.name == field.value)
                .ok_or(field.range),
            None => match declared.fields.as_slice() {
                [single] if single.name == declared.name => Ok(single),
                _ => Err(reading.range),
            },
        };
        let field = match found {
            Ok(field) => field,
            Err(range) => {
                self.findings
                    .report(PlanKind::FieldUnknown, place.token(range));
                return None;
            }
        };
        let test = self.test_expr(field, test, place)?;
        // The stage-1 binding gives no estimate of the effective period (plan OD-32); the
        // wave package of contract 25 does.
        Some(Observation {
            source: ObservedSource::Reading(ObservedReading {
                role: role.clone(),
                reading: declared.name.clone(),
                field: field.name.clone(),
                args: Vec::new(),
                class: ReadingClass::Level,
                poll_period: Some(poll_period),
                effective_period: None,
            }),
            test,
        })
    }

    /// The test of a condition with its values bound to the type of `field`. Every value and
    /// the operator report; `==` and `!=` on a quantity are `eq-needs-tolerance` (a tolerance
    /// `+-` comes with contract 22).
    fn test_expr(
        &mut self,
        field: &ReadingField,
        test: &ConditionTest,
        place: Place,
    ) -> Option<PlanTestExpr> {
        let declared = &field.value_type;
        match test {
            ConditionTest::Compare { op, value } => {
                let quantity = matches!(declared, ValueType::Quantity(_));
                let equality = matches!(op.value, CompareOp::Eq | CompareOp::Ne);
                let tolerated = !(quantity && equality);
                if !tolerated {
                    self.findings
                        .report(PlanKind::EqNeedsTolerance, place.token(op.range));
                }
                let value = self.operand(value, declared, place);
                Some(PlanTestExpr::Compare {
                    op: op.value,
                    value: PlanValue::Literal(value.filter(|_| tolerated)?),
                })
            }
            ConditionTest::InRange { low, high } => {
                let low = self.operand(low, declared, place);
                let high = self.operand(high, declared, place);
                Some(PlanTestExpr::InRange {
                    low: PlanValue::Literal(low?),
                    high: PlanValue::Literal(high?),
                })
            }
            _ => {
                self.findings
                    .report(PlanKind::NotSupportedYet, place.line());
                None
            }
        }
    }

    /// A value of a condition bound to the declared type, or `None` after its finding.
    fn operand(
        &mut self,
        written: &Spanned<ValueExpr>,
        declared: &ValueType,
        place: Place,
    ) -> Option<Value> {
        match value::bind(written, declared, self.input.registry.units()) {
            Ok(bound) => Some(bound),
            Err(value::NoValue(kind, range)) => {
                self.findings.report(kind, place.token(range));
                None
            }
        }
    }
}

/// Whether a condition is of the forms this crate plans: a left operand `role.reading[.field]`
/// without arguments or a bare name (which has its own finding), and a comparison with, or a
/// range of, values of the bound forms (`value::is_bound_form`). Every other form of the
/// grammar (contract 22: a `call` or `$` source, reading arguments, a source alone,
/// `contains`, `matches`, a string or a tolerance as the value) is `not-supported-yet` here,
/// whatever the parser made of it (plan W-4).
fn is_bound_form(condition: &Condition) -> bool {
    let left = match &condition.left {
        Operand::Reading { args, .. } => args.is_empty(),
        Operand::Bare(_) => true,
        _ => false,
    };
    let values = match &condition.test {
        ConditionTest::Compare { value, .. } => value::is_bound_form(&value.value),
        ConditionTest::InRange { low, high } => {
            value::is_bound_form(&low.value) && value::is_bound_form(&high.value)
        }
        _ => false,
    };
    left && values
}
