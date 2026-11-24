//! Token grammar belongs to catalog/script; previews are the structural editor's patches.
use crate::{FieldKind, FieldRecord, FieldState};
use hbs_schema::{Name, TreeKind, UnitTable, ValueType};
use hbs_script::{EditOp, NodeKind, ValueExpr};
use hbs_text::{LineId, Patch, TextDocument};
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
    let expression = expression(text).map_err(|()| {
        lang.label("Expected one source value", "원문의 한 값이 아님")
            .to_owned()
    })?;
    if let FieldKind::Typed { value_type, .. } = &field.kind
        && !matches!(expression, ValueExpr::Reference(_))
    {
        match value_type {
            ValueType::Role(_) if matches!(expression, ValueExpr::Word(_)) => {}
            ValueType::Unit if units.lookup(text).is_some() => {}
            _ => {
                hbs_catalog::read_typed_value(&TreeKind::Text(text.to_owned()), value_type, units)
                    .map_err(|kind| match kind {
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
                            "Value unknown to this version · {other:?}",
                            "이 버전이 모르는 값 {other:?}"
                        ),
                    })?;
            }
        }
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
