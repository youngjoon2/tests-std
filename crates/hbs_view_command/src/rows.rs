//! Prepared help, metadata and input rows. All document-sized work runs on the executor.
use crate::{CommandTarget, FieldKind, FieldRecord, FieldState, RangeNote};
use gpui::SharedString;
use hbs_plan::{FormAnswer as PlanAnswer, WrittenArgument};
use hbs_workspace::{DocumentAnalysis, FormAnswer};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) enum Row {
    Text(SharedString),
    Status(SharedString, hbs_ui::icons::Icon, hbs_ui::StatusTone),
    Input(usize),
}
pub(crate) fn fields(answer: &FormAnswer) -> (CommandTarget, Arc<[FieldRecord]>, bool) {
    let target = |resolved| CommandTarget::Command {
        document: answer.key.document,
        line: answer.line,
        resolved,
    };
    match &answer.value {
        Ok(PlanAnswer::NotACommand) | Err(_) => (CommandTarget::NotACommand, Arc::from([]), false),
        Ok(PlanAnswer::Unresolved { arguments, .. }) => {
            (target(false), arguments.iter().map(raw).collect(), false)
        }
        Ok(PlanAnswer::Resolved(form)) => {
            let mut fields = form
                .fields
                .iter()
                .map(|field| FieldRecord {
                    name: Some(Arc::from(field.name.as_str())),
                    kind: FieldKind::Typed {
                        value_type: field.value_type.clone(),
                        units: field.units.clone().into(),
                    },
                    range: Some(RangeNote {
                        declared: field.range.clone(),
                        limit: field.limit.clone(),
                    }),
                    required: field.required,
                    default: field.default.clone(),
                    written: field.written.clone(),
                    text: field.written.as_ref().map_or_else(
                        || Arc::from(""),
                        |written| Arc::from(written.value.value.as_str()),
                    ),
                    preview: None,
                    state: if field.written.is_some() {
                        FieldState::Set
                    } else {
                        FieldState::NotSet
                    },
                })
                .collect::<Vec<_>>();
            fields.extend(form.extra.iter().map(raw));
            (target(true), fields.into(), form.vendor_specific)
        }
    }
}
fn raw(written: &WrittenArgument) -> FieldRecord {
    FieldRecord {
        name: written
            .name
            .as_ref()
            .map(|name| Arc::from(name.value.as_str())),
        kind: FieldKind::Raw,
        range: None,
        required: false,
        default: None,
        written: Some(written.clone()),
        text: Arc::from(written.value.value.as_str()),
        preview: None,
        state: FieldState::Set,
    }
}
pub(crate) fn diagnose(fields: &mut [FieldRecord], analysis: Option<&DocumentAnalysis>) {
    for field in fields {
        if matches!(field.state, FieldState::Refused(_)) {
            continue;
        }
        field.state = if field.written.is_some() {
            FieldState::Set
        } else {
            FieldState::NotSet
        };
        if let Some(finding) = analysis
            .into_iter()
            .flat_map(|analysis| analysis.findings.iter())
            .find(|finding| {
                field
                    .written
                    .as_ref()
                    .is_some_and(|written| overlaps(written.value.range, finding.diagnostic.range))
            })
        {
            field.state = FieldState::Diagnosed {
                kind: Arc::from(finding.diagnostic.kind.0),
                severity: finding.diagnostic.severity,
            };
        }
    }
}
fn overlaps(a: hbs_text::ByteRange, b: hbs_text::ByteRange) -> bool {
    a.start < b.end && b.start < a.end
}
pub(crate) fn build(
    answer: &FormAnswer,
    fields: &[FieldRecord],
    analysis: Option<&DocumentAnalysis>,
) -> Arc<[Row]> {
    if matches!(answer.value, Ok(PlanAnswer::NotACommand)) {
        return Arc::from([]);
    }
    let mut rows = Vec::new();
    use hbs_ui::{StatusTone, icons::Icon};
    let metadata = |text: String, available: bool| {
        if available {
            Row::Text(text.into())
        } else {
            Row::Status(text.into(), Icon::Info, StatusTone::Hint)
        }
    };
    rows.push(Row::Text("명령 도움말".into()));
    if let Some(help) = &answer.help {
        for (label, value) in [
            ("제목", help.title.as_deref()),
            ("설명", help.description.as_deref()),
        ] {
            rows.push(metadata(
                format!("{label}: {}", value.unwrap_or("제공 안 됨")),
                value.is_some(),
            ));
        }
        rows.push(Row::Text(
            help.effects
                .as_ref()
                .map_or_else(
                    || "효과 분류 없음".to_owned(),
                    |effects| format!("효과: {}", crate::display::effects(effects)),
                )
                .into(),
        ));
        for param in help.parameters.iter() {
            rows.push(metadata(
                format!(
                    "{} · {} · {}",
                    param.name.as_str(),
                    crate::display::value_type(&param.value_type, &answer.units),
                    param.help.as_deref().unwrap_or("제공 안 됨")
                ),
                param.help.is_some(),
            ));
        }
    } else if let Some(reason) = &answer.help_error {
        rows.push(Row::Status(
            format!("도움말: 쓸 수 없음({reason})").into(),
            Icon::Warning,
            StatusTone::Warning,
        ));
    } else if matches!(answer.value, Ok(PlanAnswer::Resolved(_))) {
        rows.push(Row::Status(
            "도움말 알 수 없음".into(),
            Icon::Warning,
            StatusTone::Warning,
        ));
    }
    let vendor = matches!(&answer.value, Ok(PlanAnswer::Resolved(form)) if form.vendor_specific);
    if vendor {
        rows.push(Row::Status(
            "벤더 고유".into(),
            hbs_ui::icons::Icon::Info,
            hbs_ui::StatusTone::Info,
        ));
    }
    rows.push(Row::Text("인자 폼".into()));
    if matches!(answer.value, Ok(PlanAnswer::Unresolved { .. })) {
        rows.push(Row::Status(
            "풀리지 않음".into(),
            hbs_ui::icons::Icon::Error,
            hbs_ui::StatusTone::Error,
        ));
    }
    for (index, field) in fields.iter().enumerate() {
        let name = field.name.as_deref().unwrap_or("이름 없는 인자");
        if let Some((label, icon, tone)) = state(&field.state) {
            rows.push(Row::Status(format!("{name} · {label}").into(), icon, tone));
        } else {
            rows.push(Row::Text(name.to_owned().into()));
        }
        rows.push(Row::Input(index));
        if let FieldKind::Typed { value_type, units } = &field.kind {
            rows.push(Row::Text(
                format!(
                    "타입: {} · 단위: {}",
                    crate::display::value_type(value_type, &answer.units),
                    if units.is_empty() {
                        "단위 없음".to_owned()
                    } else {
                        units
                            .iter()
                            .map(|unit| unit.symbol.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                )
                .into(),
            ));
            if let Some(range) = &field.range {
                rows.push(Row::Text(
                    format!(
                        "선언 범위: {} · 한계: {}",
                        range.declared.as_ref().map_or_else(
                            || "제공 안 됨".to_owned(),
                            |(low, high)| format!(
                                "{} .. {}",
                                crate::display::value(low),
                                crate::display::value(high)
                            )
                        ),
                        range
                            .limit
                            .as_ref()
                            .map_or_else(|| "묶인 한계 없음".to_owned(), crate::display::limit)
                    )
                    .into(),
                ));
            }
            rows.push(Row::Text(
                format!(
                    "필수: {} · 기본값: {}",
                    if field.required { "예" } else { "아니요" },
                    field
                        .default
                        .as_ref()
                        .map_or_else(|| "제공 안 됨".to_owned(), crate::display::value)
                )
                .into(),
            ));
        }
        if let Some(preview) = &field.preview {
            rows.push(Row::Text(format!("미리보기: {preview}").into()));
        }
        for finding in analysis
            .into_iter()
            .flat_map(|analysis| analysis.findings.iter())
            .filter(|finding| {
                field
                    .written
                    .as_ref()
                    .is_some_and(|written| overlaps(written.value.range, finding.diagnostic.range))
            })
        {
            rows.push(Row::Text(
                format!(
                    "{} · {} · {}",
                    finding.diagnostic.kind.0,
                    crate::display::severity(finding.diagnostic.severity),
                    finding.diagnostic.message
                )
                .into(),
            ));
        }
    }
    rows.into()
}
fn state(state: &FieldState) -> Option<(String, hbs_ui::icons::Icon, hbs_ui::StatusTone)> {
    use hbs_ui::{StatusTone, icons::Icon};
    match state {
        FieldState::Set => None,
        FieldState::NotSet => Some(("설정 안 함".into(), Icon::Info, StatusTone::Hint)),
        FieldState::Refused(reason) => Some((reason.to_string(), Icon::Error, StatusTone::Error)),
        FieldState::Diagnosed { kind, severity } => Some((
            format!("{kind} · {}", crate::display::severity(*severity)),
            Icon::Warning,
            StatusTone::Warning,
        )),
    }
}
