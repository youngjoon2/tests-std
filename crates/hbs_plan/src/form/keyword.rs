//! The form of a keyword line (package FX-AUTH, FR-UXA-54; `hbs_plan.md` 18.3.1): the values a
//! `within`, `wait`, `wait until`, `expect`, `always`, `never`, `watch`, `repeat`, `test` or
//! `step` line writes, and the text of an `ask` or `operator` line (package FX-ASK2), so that
//! the command panel edits them without typing the line. A field is
//! one written value and its range is that value's bytes: the form edits nothing else of the
//! line. A value the line does not write has no field (a keyword line takes no argument to
//! add).
//!
//! The field types are the grammar's and the planner's (design 6.4 to 6.7): a duration of the
//! engine (`within`, `wait`, `timeout`, the hold `for D`) is a quantity of time; the `repeat`
//! count an integer from 0 to `MAX_REPEAT`; a title the text to the end of the line; the
//! question of `ask` and the instruction of `operator` a text value token. A compared
//! value has the type of the reading field it is compared with, when the role's type declares
//! that field; otherwise (a `call` or `$` source, an undeclared reading, a toleranced value,
//! `contains`, `matches`) it is an argument as written, without a type ([`Form::extra`]).

use hbs_catalog::Reading;
use hbs_schema::{Dimension, Name, Spanned, Value, ValueType};
use hbs_script::{Condition, ConditionTest, Judge, Keyword, Node, NodeKind, Operand, ValueExpr};
use hbs_text::{ByteRange, LineId, TextDocument};

use super::{Form, FormAnswer, FormCommand, FormError, FormField, WrittenArgument, role_type};
use crate::bind::Binder;
use crate::input::PlanInput;
use crate::limits::MAX_REPEAT;

/// The keyword form of `node`, or `NotACommand` for a line without a value the form edits.
pub(super) fn keyword_form<'a>(
    input: &PlanInput<'a>,
    binder: &Binder<'a>,
    file: usize,
    node: &'a Node,
    group: Option<&'a Node>,
) -> Result<FormAnswer, FormError> {
    let Some(source) = input.files.get(file) else {
        return Err(FormError::FileUnknown { file });
    };
    let mut form = Fields {
        input,
        document: source.document,
        line: node.line,
        fields: Vec::new(),
        extra: Vec::new(),
    };
    let reading = |condition: &Condition| match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            ..
        } => role_type(input, binder, file, &role.value, group)
            .and_then(|kind| kind.reading(&reading.value))
            .and_then(|declared| field_type(declared, field.as_ref().map(|f| &f.value))),
        _ => None,
    };
    let keyword = match &node.kind {
        NodeKind::Within(within) => {
            if let Some(delay) = &within.delay {
                form.duration("delay", delay)?;
            }
            form.duration("length", &within.length)?;
            Keyword::Within
        }
        NodeKind::Wait(duration) => {
            form.duration("duration", duration)?;
            Keyword::Wait
        }
        NodeKind::WaitUntil { condition, timeout } => {
            form.condition(condition, reading(condition))?;
            form.duration("timeout", timeout)?;
            Keyword::Wait
        }
        NodeKind::Expect(judge)
        | NodeKind::Always(judge)
        | NodeKind::Never(judge)
        | NodeKind::Then(judge) => {
            let Judge {
                condition, hold, ..
            } = judge;
            form.condition(condition, reading(condition))?;
            if let Some(hold) = hold {
                form.duration("hold", hold)?;
            }
            match &node.kind {
                NodeKind::Expect(_) => Keyword::Expect,
                NodeKind::Always(_) => Keyword::Always,
                NodeKind::Then(_) => Keyword::Then,
                _ => Keyword::Never,
            }
        }
        NodeKind::Slot(slot) => {
            form.duration("length", &slot.length)?;
            Keyword::Slot
        }
        NodeKind::Watch { condition, .. } => {
            form.condition(condition, reading(condition))?;
            Keyword::Watch
        }
        NodeKind::Repeat(count) => {
            form.count(count)?;
            Keyword::Repeat
        }
        NodeKind::Test(title) => {
            form.title(title)?;
            Keyword::Test
        }
        NodeKind::Step(Some(title)) => {
            form.title(title)?;
            Keyword::Step
        }
        NodeKind::Ask(question) => {
            form.text("question", question)?;
            Keyword::Ask
        }
        NodeKind::Operator(instruction) => {
            form.text("instruction", instruction)?;
            Keyword::Operator
        }
        _ => return Ok(FormAnswer::NotACommand),
    };
    if form.fields.is_empty() && form.extra.is_empty() {
        return Ok(FormAnswer::NotACommand);
    }
    Ok(FormAnswer::Resolved(Form {
        line: node.line,
        command: FormCommand::Keyword { keyword },
        vendor_specific: false,
        vendor_sources: Vec::new(),
        fields: form.fields,
        extra: form.extra,
    }))
}

/// The type of the field a condition reads: as written, else the reading's default field,
/// else its only field. `None` for a field the reading does not declare and for a derived
/// reading, whose type its `unit` argument gives at plan time.
fn field_type(declared: &Reading, field: Option<&Name>) -> Option<ValueType> {
    let find = |name: &Name| {
        declared
            .fields
            .iter()
            .find(|candidate| candidate.name == *name)
    };
    let chosen = match field {
        Some(field) => find(field)?,
        None => match (&declared.default_field, declared.fields.as_slice()) {
            (Some(default), _) => find(default)?,
            (None, [single]) => single,
            _ => return None,
        },
    };
    Some(chosen.value_type.clone())
}

/// The fields of one keyword line as they are made.
struct Fields<'i, 'a> {
    input: &'i PlanInput<'a>,
    document: &'a TextDocument,
    line: LineId,
    fields: Vec<FormField>,
    extra: Vec<WrittenArgument>,
}

impl Fields<'_, '_> {
    /// The bytes of `range` as written.
    fn written(&self, range: ByteRange) -> Result<Spanned<String>, FormError> {
        let text = self
            .document
            .text(range)
            .ok_or(FormError::SourceMismatch { line: self.line })?;
        Ok(Spanned {
            value: text.to_owned(),
            range,
        })
    }

    fn typed(
        &mut self,
        name: &str,
        value_type: ValueType,
        range: Option<(Value, Value)>,
        written: ByteRange,
    ) -> Result<(), FormError> {
        let units = match &value_type {
            ValueType::Quantity(dimension) => self
                .input
                .registry
                .units_of(dimension)
                .into_iter()
                .cloned()
                .collect(),
            _ => Vec::new(),
        };
        let value = self.written(written)?;
        self.fields.push(FormField {
            name: fixed_name(name),
            value_type,
            units,
            required: true,
            primary: false,
            default: None,
            range,
            limit: None,
            written: Some(WrittenArgument { name: None, value }),
        });
        Ok(())
    }

    /// A duration of the engine: a quantity of time (design 6.5).
    fn duration(&mut self, name: &str, value: &Spanned<ValueExpr>) -> Result<(), FormError> {
        self.typed(
            name,
            ValueType::Quantity(Dimension::Duration),
            None,
            value.range,
        )
    }

    /// The `repeat` count: a whole number from 0 to `MAX_REPEAT`, the planner's bound.
    fn count(&mut self, value: &Spanned<ValueExpr>) -> Result<(), FormError> {
        let bound = Some((Value::Int(0), Value::Int(i128::from(MAX_REPEAT))));
        self.typed("count", ValueType::Int, bound, value.range)
    }

    /// A title, written to the end of the line: text, not a value token.
    fn title(&mut self, title: &Spanned<String>) -> Result<(), FormError> {
        self.typed("title", ValueType::Text, None, title.range)
    }

    /// The text of a person line (package FX-ASK2): one value token of type text, as the
    /// planner binds it (a quoted text or a `$` name), quotes included as written.
    fn text(&mut self, name: &str, value: &Spanned<ValueExpr>) -> Result<(), FormError> {
        self.typed(name, ValueType::Text, None, value.range)
    }

    /// The values a condition compares the source with: typed by the reading field when
    /// `reading` gives its type and the value is a plain one; else as written.
    fn condition(
        &mut self,
        condition: &Condition,
        reading: Option<ValueType>,
    ) -> Result<(), FormError> {
        let compared: Vec<(&str, &Spanned<ValueExpr>, bool)> = match &condition.test {
            ConditionTest::Compare { value, .. } => vec![("value", value, true)],
            ConditionTest::InRange { low, high } => vec![("low", low, true), ("high", high, true)],
            ConditionTest::Contains(value) => vec![("value", value, false)],
            ConditionTest::Matches(value) => vec![("pattern", value, false)],
            _ => Vec::new(),
        };
        for (name, value, typed) in compared {
            let plain = !matches!(value.value, ValueExpr::Toleranced { .. });
            match &reading {
                Some(value_type) if typed && plain => {
                    self.typed(name, value_type.clone(), None, value.range)?;
                }
                _ => {
                    let written = self.written(value.range)?;
                    self.extra.push(WrittenArgument {
                        // The line has no name token: the form's name, over the value.
                        name: Some(Spanned {
                            value: fixed_name(name),
                            range: value.range,
                        }),
                        value: written,
                    });
                }
            }
        }
        Ok(())
    }
}

/// One of the form's fixed field names, all identifiers.
fn fixed_name(name: &str) -> Name {
    match Name::new(name) {
        Some(name) => name,
        None => unreachable!("a field name of the keyword form is an identifier: {name}"),
    }
}
