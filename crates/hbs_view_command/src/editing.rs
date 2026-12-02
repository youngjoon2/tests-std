//! Token grammar belongs to catalog/script; previews are the structural editor's patches.
use crate::{FieldKind, FieldRecord, FieldState, RangeNote};
use hbs_plan::FieldLimit;
use hbs_schema::{
    DecimalError, Dimension, Name, Quantity, QuantityError, QuantityParseError, TreeKind,
    UnitTable, Value, ValueType,
};
use hbs_script::{EditOp, NodeKind, ValueExpr};
use hbs_text::{LineId, Patch, TextDocument};
use std::cmp::Ordering;
use std::sync::Arc;

pub(crate) fn preview(
    lang: hbs_ui::UiLanguage,
    field: &mut FieldRecord,
    text: &str,
    document: &TextDocument,
    line: LineId,
    units: &UnitTable,
) -> Result<Arc<[Patch]>, String> {
    field.text = Arc::from(text);
    field.preview = None;
    let result = prepare(lang, field, text, document, line, units);
    match result {
        Ok(patches) => {
            let patch = &patches[0];
            field.preview = Some(Arc::from(patch.text.as_str()));
            field.state = if field.written.is_some() {
                FieldState::Set
            } else {
                FieldState::NotSet
            };
            Ok(patches.into())
        }
        Err(reason) => {
            field.state = FieldState::Refused(Arc::from(reason.as_str()));
            Err(reason)
        }
    }
}
fn prepare(
    lang: hbs_ui::UiLanguage,
    field: &FieldRecord,
    text: &str,
    document: &TextDocument,
    line: LineId,
    units: &UnitTable,
) -> Result<Vec<Patch>, String> {
    if field.kind == FieldKind::Title {
        // A title is the rest of the line: the parser must read back that same title
        // (FX-AUTH, 4.1), not cut at a comment or lose its spaces.
        if !title_reads_back(text) {
            return Err(lang
                .label(
                    "The line would read another title",
                    "줄이 다른 제목으로 읽힘",
                )
                .to_owned());
        }
    } else {
        check_value(lang, field, text, units)?;
    }
    let operation = if let Some(written) = &field.written {
        if document.text(written.value.range) != Some(written.value.value.as_str()) {
            return Err(lang
                .label(
                    "Current text analysis required",
                    "현재 텍스트 분석이 필요함",
                )
                .to_owned());
        }
        EditOp::ReplaceToken {
            range: written.value.range,
            text: text.to_owned(),
        }
    } else {
        let name = field.name.as_deref().and_then(Name::new).ok_or_else(|| {
            lang.label("Argument name missing", "인자 이름이 없음")
                .to_owned()
        })?;
        EditOp::AddArgument {
            line,
            name,
            value: text.to_owned(),
        }
    };
    let script = hbs_script::parse(document);
    let plan = hbs_script::edit(document, &script, &operation).map_err(|error| {
        hbs_ui::ui_format!(
            lang,
            "Structural edit · {}",
            "구조 편집 · {}",
            hbs_workspace::structural_edit_text_in(error, crate::model_language(lang))
        )
    })?;
    if plan.patches.len() != 1 {
        return Err(lang
            .label(
                "Structural edit: Expected one token patch",
                "구조 편집: 한 토큰의 패치가 아님",
            )
            .to_owned());
    }
    Ok(plan.patches)
}

/// The value checks of a field that is no title: one source value of the grammar; for a typed
/// field the declared type, its range and limit; for a duration of the engine a quantity of
/// time that is a whole number of nanoseconds and not below zero, read by the same function as
/// the planner (`Quantity::to_nanos`, FX-AUTH). A `$` reference is left to the analysis.
fn check_value(
    lang: hbs_ui::UiLanguage,
    field: &FieldRecord,
    text: &str,
    units: &UnitTable,
) -> Result<(), String> {
    let expression = expression(text).map_err(|()| {
        lang.label("Expected one source value", "원문의 한 값이 아님")
            .to_owned()
    })?;
    if matches!(expression, ValueExpr::Reference(_)) {
        return Ok(());
    }
    let duration = ValueType::Quantity(Dimension::Duration);
    let value_type = match &field.kind {
        FieldKind::Typed { value_type, .. } => value_type,
        FieldKind::Duration { .. } => &duration,
        FieldKind::Raw | FieldKind::Title => return Ok(()),
    };
    match value_type {
        ValueType::Role(_) if matches!(expression, ValueExpr::Word(_)) => Ok(()),
        ValueType::Unit if units.lookup(text).is_some() => Ok(()),
        // A quantity whose dimension is the written value's (`quantity`) or another argument's
        // (`like:<a>`; package CALC-G): one quantity of the table. Whether its dimension is the
        // followed argument's is the analysis's finding (`dimension-mismatch`), as for a `$`
        // reference.
        ValueType::AnyQuantity | ValueType::Like(_) => {
            Quantity::parse(text, units).map(|_| ()).map_err(|error| {
                refusal_of(
                    lang,
                    match error {
                        QuantityParseError::UnitMissing => hbs_catalog::CatalogKind::UnitMissing,
                        QuantityParseError::UnitUnknown { .. } => {
                            hbs_catalog::CatalogKind::UnitUnknown
                        }
                        _ => hbs_catalog::CatalogKind::ValueType,
                    },
                )
            })
        }
        _ => {
            let value =
                hbs_catalog::read_typed_value(&TreeKind::Text(text.to_owned()), value_type, units)
                    .map_err(|kind| refusal_of(lang, kind))?;
            if let Some(reason) = out_of_range(&value, field.range.as_ref()) {
                return Err(reason.text(lang).to_owned());
            }
            if let (FieldKind::Duration { .. }, Value::Quantity(time)) = (&field.kind, &value) {
                time.to_nanos().map_err(|error| match error {
                    QuantityError::Number(DecimalError::Inexact) => lang
                        .label(
                            "Duration is not a whole number of nanoseconds",
                            "시간이 ns의 정수배가 아님",
                        )
                        .to_owned(),
                    _ => refusal_of(lang, hbs_catalog::CatalogKind::ValueType),
                })?;
            }
            Ok(())
        }
    }
}

/// The words of a refused typed value (`hbs_view_command.md` 4 item 5).
fn refusal_of(lang: hbs_ui::UiLanguage, kind: hbs_catalog::CatalogKind) -> String {
    match kind {
        hbs_catalog::CatalogKind::UnitMissing => lang
            .label("Quantity has no unit", "단위가 없는 양")
            .to_owned(),
        hbs_catalog::CatalogKind::UnitUnknown => lang
            .label(
                "Spelling missing from the unit table",
                "단위 표에 없는 철자",
            )
            .to_owned(),
        hbs_catalog::CatalogKind::ValueType => lang
            .label(
                "Value does not match the declared type",
                "선언된 타입의 값이 아님",
            )
            .to_owned(),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    }
}

/// Whether `text` is read back as exactly the title of a `test` line, with no finding: the
/// parser's own reading (FX-AUTH, 4.1).
fn title_reads_back(text: &str) -> bool {
    let input = format!(
        "test {text}
"
    );
    let Ok(document) = TextDocument::parse(input.as_bytes()) else {
        return false;
    };
    let script = hbs_script::parse(&document);
    script.diagnostics.is_empty()
        && matches!(
            script.nodes.as_slice(),
            [node] if matches!(&node.kind, NodeKind::Test(title) if title.value == text)
        )
}
fn expression(text: &str) -> Result<ValueExpr, ()> {
    const PREFIX: &str = "test Form\n  role.command value=";
    let input = format!("{PREFIX}{text}\n");
    let document = TextDocument::parse(input.as_bytes()).map_err(|_| ())?;
    let script = hbs_script::parse(&document);
    let expression = script
        .nodes
        .first()
        .and_then(|test| test.children.first())
        .and_then(|node| match &node.kind {
            NodeKind::Action(action) if action.primary.is_none() && action.args.len() == 1 => {
                Some(&action.args[0].value)
            }
            _ => None,
        })
        .filter(|value| {
            value.range.start == PREFIX.len() && value.range.end == PREFIX.len() + text.len()
        });
    match expression {
        Some(value) if script.diagnostics.is_empty() => Ok(value.value.clone()),
        _ => Err(()),
    }
}

/// Why a typed value is outside what the form allows (judgment 96 D-14, `ux.md` 5): the
/// declared range narrowed by the DUT limit the field is bound to. The words are those the
/// structural editor refuses the same value with (`AuthorIssue`): above the limit's maximum,
/// outside the declared range, and a quantity below zero against a limit whose minimum is not
/// written below zero (the planner's `limit-negative`, judgment D-25: the planner and the guard
/// take a value below zero only when the limit's `min` is below zero; package FX-GEN-W2). A
/// value below the limit's minimum is allowed, as the planner allows it. Two values that cannot
/// be compared are left to the analysis.
fn out_of_range(value: &Value, range: Option<&RangeNote>) -> Option<hbs_ui::UiPhrase> {
    let range = range?;
    if let Some((low, high)) = &range.declared
        && (order(value, low) == Some(Ordering::Less)
            || order(value, high) == Some(Ordering::Greater))
    {
        return Some(hbs_ui::UiPhrase::new(
            "Value outside the declared range",
            "값이 선언 범위를 벗어남",
        ));
    }
    if let (Some(FieldLimit::Bound(limit)), Value::Quantity(got)) = (&range.limit, value) {
        if got.compare(&limit.max) == Ok(Ordering::Greater) {
            return Some(hbs_ui::UiPhrase::new(
                "Value exceeds the DUT limit",
                "값이 DUT 한계를 넘음",
            ));
        }
        let takes_negative = limit
            .min
            .as_ref()
            .is_some_and(|min| min.value.mantissa() < 0);
        if got.value.mantissa() < 0 && !takes_negative {
            return Some(hbs_ui::UiPhrase::new(
                "Invalid declaration or argument",
                "선언 또는 인자가 올바르지 않음",
            ));
        }
    }
    None
}

/// The order of two values of one kind; `None` for values that do not compare.
fn order(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Quantity(a), Value::Quantity(b)) => a.compare(b).ok(),
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        (Value::Address(a), Value::Address(b)) => Some(a.cmp(b)),
        _ => None,
    }
}
