//! Prepared help, metadata and input rows. All document-sized work runs on the executor.
use crate::{CommandTarget, FieldKind, FieldRecord, FieldState, RangeNote};
use gpui::SharedString;
use hbs_plan::{FormAnswer as PlanAnswer, WrittenArgument};
use hbs_workspace::{DocumentAnalysis, FormAnswer};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) enum Row {
    Section(SharedString),
    Source(SharedString),
    Text(SharedString),
    Status(SharedString, hbs_ui::icons::Icon, hbs_ui::StatusTone),
    Input(usize),
    Heading(SharedString, SharedString, Option<usize>),
    Pair(SharedString, SharedString),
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
            let keyword = match &form.command {
                hbs_plan::FormCommand::Keyword { keyword } => Some(*keyword),
                _ => None,
            };
            let mut fields = form
                .fields
                .iter()
                .map(|field| FieldRecord {
                    name: Some(Arc::from(field.name.as_str())),
                    kind: kind_of(keyword, field),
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
/// The kind of a field of the form: on a keyword line (FX-AUTH, 4.1) the title of `test` and
/// `step` and the engine's durations have their own kinds; every other field is typed (the
/// text of `ask` and `operator`, FX-ASK2, is a typed text value token).
fn kind_of(keyword: Option<hbs_script::Keyword>, field: &hbs_plan::FormField) -> FieldKind {
    use hbs_script::Keyword;
    match (keyword, &field.value_type) {
        (Some(Keyword::Test | Keyword::Step), _) => FieldKind::Title,
        (Some(_), hbs_schema::ValueType::Quantity(hbs_schema::Dimension::Duration)) => {
            FieldKind::Duration {
                units: field.units.clone().into(),
            }
        }
        _ => FieldKind::Typed {
            value_type: field.value_type.clone(),
            units: field.units.clone().into(),
        },
    }
}

/// The label of a field of a keyword form (FX-AUTH, 4.1): the form's names in the window's
/// language. A name the table does not have is shown as it is.
pub(crate) fn keyword_field_label(lang: hbs_ui::UiLanguage, name: &str) -> &str {
    match name {
        "delay" => lang.label("Start delay", "시작 지연"),
        "length" | "duration" => lang.label("Duration", "시간"),
        "timeout" => lang.label("Timeout", "시간 한계"),
        "hold" => lang.label("Hold", "유지 시간"),
        "value" => lang.label("Value", "값"),
        "low" => lang.label("Low end", "아래 끝"),
        "high" => lang.label("High end", "위 끝"),
        "pattern" => lang.label("Pattern", "패턴"),
        "count" => lang.label("Count", "횟수"),
        "title" => lang.label("Title", "제목"),
        // FX-ASK2: the text of a person line, the words of the author form's fields.
        "question" => lang.label("Question", "질문"),
        "instruction" => lang.label("Instruction", "지시"),
        other => other,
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
#[derive(Default)]
pub(crate) struct Pages {
    pub summary: Arc<[Row]>,
    pub editor: Arc<[Row]>,
}

pub(crate) fn build(
    lang: hbs_ui::UiLanguage,
    answer: &FormAnswer,
    fields: &[FieldRecord],
    analysis: Option<&DocumentAnalysis>,
    document: Option<&hbs_workspace::DocumentSnapshot>,
) -> Pages {
    let editor = edit_rows(lang, answer, fields, analysis, document);
    let doc = document.filter(|d| d.revision == answer.key.revision);
    let line = doc.and_then(|d| d.text.line(answer.line));
    let raw = line.and_then(|l| doc?.text.text(l.content));
    let mut rows = Vec::new();
    let mut help = None;
    if let Ok(PlanAnswer::Resolved(form)) = &answer.value {
        use hbs_plan::FormCommand;
        let (title, kind) = match &form.command {
            FormCommand::Keyword { keyword } => {
                help = hbs_catalog::KEYWORD_ENTRIES
                    .iter()
                    .find(|k| k.keyword == *keyword)
                    .map(|k| k.words_in(crate::model_language(lang)).1);
                (keyword.as_str().to_owned(), lang.label("keyword", "키워드"))
            }
            FormCommand::Action {
                role, verb, vendor, ..
            } => {
                let vendor = vendor
                    .as_ref()
                    .map(|v| format!("{}.", v.as_str()))
                    .unwrap_or_default();
                (
                    format!("{}.{vendor}{}", role.as_str(), verb.as_str()),
                    lang.label("command", "명령"),
                )
            }
            FormCommand::Call {
                name,
                origin: hbs_plan::CallOrigin::Code { .. },
            } => (
                name.as_str().to_owned(),
                lang.label("code command", "코드 명령"),
            ),
            FormCommand::Call { name, .. } => {
                (name.as_str().to_owned(), lang.label("group", "그룹"))
            }
            FormCommand::Start { role, stream, .. } => (
                format!("{}.{}", role.as_str(), stream.as_str()),
                lang.label("stream", "스트림"),
            ),
        };
        rows.push(Row::Heading(
            title.into(),
            kind.into(),
            line.map(|l| l.number),
        ));
        if form.vendor_specific {
            rows.push(Row::Status(
                hbs_schema::language::StatusWord::VendorSpecific
                    .label_with(lang.labels())
                    .into(),
                hbs_ui::icons::Icon::Info,
                hbs_ui::StatusTone::Info,
            ));
        }
    } else if matches!(answer.value, Ok(PlanAnswer::Unresolved { .. })) {
        rows.push(Row::Status(
            hbs_schema::language::StatusWord::Unresolved
                .label_with(lang.labels())
                .into(),
            hbs_ui::icons::DiagnosticKind::Unresolved.icon(),
            hbs_ui::StatusTone::Error,
        ));
        if let Some(raw) = raw {
            rows.push(Row::Source(raw.to_owned().into()));
        }
    }
    if let Some(help) = help.or(answer.help.as_ref().and_then(|h| h.description.as_deref())) {
        rows.push(Row::Text(help.to_owned().into()));
    }
    if let Some(help) = &answer.help {
        let absent = hbs_schema::language::StatusWord::NotProvided.label_with(lang.labels());
        rows.push(Row::Section(lang.label("Form", "형식").into()));
        rows.push(Row::Pair(
            lang.label("Title", "제목").into(),
            help.title.as_deref().unwrap_or(absent).to_owned().into(),
        ));
        if help.description.is_none() {
            rows.push(Row::Pair(
                lang.label("Description", "설명").into(),
                absent.into(),
            ));
        }
        rows.push(Row::Pair(
            lang.label("Effects", "효과").into(),
            help.effects
                .as_ref()
                .map_or_else(|| absent.to_owned(), |e| crate::display::effects(lang, e))
                .into(),
        ));
        for p in help.parameters.iter() {
            rows.push(Row::Pair(
                p.name.as_str().to_owned().into(),
                format!(
                    "{} · {}",
                    crate::display::value_type(&p.value_type, &answer.units),
                    p.help.as_deref().unwrap_or(absent)
                )
                .into(),
            ));
        }
        // The declared outputs: a code command's type and origin (package CALC-G).
        if !help.outputs.is_empty() {
            rows.push(Row::Section(lang.label("Outputs", "출력").into()));
        }
        for output in help.outputs.iter() {
            let words = crate::display::output(lang, output, &answer.units);
            let value = words
                .split_once(" · ")
                .map_or_else(|| words.clone(), |(_, rest)| rest.to_owned());
            rows.push(Row::Pair(
                output.name.as_str().to_owned().into(),
                value.into(),
            ));
        }
    }
    if let Some(reason) = &answer.help_error {
        rows.push(Row::Status(
            hbs_schema::language::unavailable(
                crate::model_language(lang),
                reason.text(crate::model_language(lang)),
            )
            .into(),
            hbs_ui::icons::Icon::Warning,
            hbs_ui::StatusTone::Warning,
        ));
    }
    if !fields.is_empty() {
        rows.push(Row::Section(lang.label("Arguments", "인자").into()));
    }
    if let Some(script) = analysis.and_then(|a| a.script.as_ref()) {
        let mut stack: Vec<_> = script.nodes.iter().collect();
        while let Some(node) = stack.pop() {
            if node.line != answer.line {
                stack.extend(&node.children);
                continue;
            }
            let cond = match &node.kind {
                hbs_script::NodeKind::Expect(j)
                | hbs_script::NodeKind::Always(j)
                | hbs_script::NodeKind::Never(j) => Some(&j.condition),
                hbs_script::NodeKind::WaitUntil { condition, .. } => Some(condition),
                _ => None,
            };
            if let Some(c) = cond {
                if let hbs_script::Operand::Reading {
                    role,
                    reading,
                    field,
                    ..
                } = &c.left
                {
                    let path = field.as_ref().map_or_else(
                        || format!("{}.{}", role.value.as_str(), reading.value.as_str()),
                        |f| {
                            format!(
                                "{}.{}.{}",
                                role.value.as_str(),
                                reading.value.as_str(),
                                f.value.as_str()
                            )
                        },
                    );
                    rows.push(Row::Pair(lang.label("Reading", "읽기").into(), path.into()));
                }
                let op = match &c.test {
                    hbs_script::ConditionTest::Compare { op, .. } => Some(op.value.as_str()),
                    hbs_script::ConditionTest::Contains(_) => Some("contains"),
                    hbs_script::ConditionTest::Matches(_) => Some("matches"),
                    hbs_script::ConditionTest::InRange { .. } => Some("in"),
                    _ => None,
                };
                if let Some(op) = op {
                    rows.push(Row::Pair(
                        lang.label("Comparison", "비교").into(),
                        op.into(),
                    ));
                }
            }
            break;
        }
    }
    for field in fields {
        let key = field.name.as_deref().unwrap_or(lang.label("Value", "값"));
        let value = field
            .written
            .as_ref()
            .map(|w| w.value.value.as_str())
            .unwrap_or(hbs_schema::language::StatusWord::Unset.label_with(lang.labels()));
        let keyword = matches!(&answer.value,Ok(PlanAnswer::Resolved(f)) if matches!(f.command,hbs_plan::FormCommand::Keyword{..}));
        let name = if keyword {
            keyword_field_label(lang, key)
        } else {
            key
        };
        rows.push(Row::Pair(name.to_owned().into(), value.to_owned().into()));
        if let Some(range) = field.range.as_ref().filter(|_| !keyword) {
            let absent = hbs_schema::language::StatusWord::NotProvided.label_with(lang.labels());
            let declared = range.declared.as_ref().map_or_else(
                || absent.to_owned(),
                |(low, high)| {
                    format!(
                        "{} .. {}",
                        crate::display::value(lang, low),
                        crate::display::value(lang, high)
                    )
                },
            );
            rows.push(Row::Pair(
                lang.label("Declared range", "선언 범위").into(),
                declared.into(),
            ));
            rows.push(Row::Pair(
                lang.label("Limit", "한계").into(),
                range
                    .limit
                    .as_ref()
                    .map_or_else(|| absent.to_owned(), |l| crate::display::limit(lang, l))
                    .into(),
            ));
        }
    }
    Pages {
        summary: rows.into(),
        editor,
    }
}
fn edit_rows(
    lang: hbs_ui::UiLanguage,
    answer: &FormAnswer,
    fields: &[FieldRecord],
    analysis: Option<&DocumentAnalysis>,
    document: Option<&hbs_workspace::DocumentSnapshot>,
) -> Arc<[Row]> {
    if matches!(answer.value, Ok(PlanAnswer::NotACommand)) {
        return Arc::from([]);
    }
    let keyword = match &answer.value {
        Ok(PlanAnswer::Resolved(hbs_plan::Form {
            command: hbs_plan::FormCommand::Keyword { keyword },
            ..
        })) => Some(*keyword),
        _ => None,
    };
    let mut rows = Vec::new();
    if let Some(snapshot) = document.filter(|doc| doc.revision == answer.key.revision)
        && let Some(line) = snapshot.text.line(answer.line)
        && let Some(raw) = snapshot.text.text(line.content)
    {
        rows.push(Row::Source(raw.to_owned().into()));
    }
    use hbs_ui::{StatusTone, icons::Icon};
    if let Some(keyword) = keyword {
        // A keyword line has no declaration and no help (FX-AUTH, 4.1): the line's keyword, then
        // the values it writes.
        rows.push(Row::Text(
            hbs_ui::ui_format!(
                lang,
                "Keyword line · {}",
                "키워드 줄 · {}",
                keyword.as_str()
            )
            .into(),
        ));
        rows.push(Row::Section(lang.label("Value form", "값 폼").into()));
        field_rows(lang, answer, fields, analysis, Some(keyword), &mut rows);
        return rows.into();
    }
    let metadata = |text: String, available: bool| {
        if available {
            Row::Text(text.into())
        } else {
            Row::Status(text.into(), Icon::Info, StatusTone::Hint)
        }
    };
    rows.push(Row::Section(
        lang.label("Command help", "명령 도움말").into(),
    ));
    if let Some(help) = &answer.help {
        for (label, value) in [
            (lang.label("Title", "제목"), help.title.as_deref()),
            (
                lang.label("Description", "설명"),
                help.description.as_deref(),
            ),
        ] {
            rows.push(metadata(
                format!(
                    "{label}: {}",
                    value.unwrap_or(
                        hbs_schema::language::StatusWord::NotProvided.label_with(lang.labels())
                    )
                ),
                value.is_some(),
            ));
        }
        rows.push(Row::Text(
            help.effects
                .as_ref()
                .map_or_else(
                    || {
                        lang.label("No effect classification", "효과 분류 없음")
                            .to_owned()
                    },
                    |effects| {
                        hbs_ui::ui_format!(
                            lang,
                            "Effects: {}",
                            "효과: {}",
                            crate::display::effects(lang, effects)
                        )
                    },
                )
                .into(),
        ));
        if !help.parameters.is_empty() {
            rows.push(Row::Section(lang.label("Parameters", "매개변수").into()));
        }
        for param in help.parameters.iter() {
            rows.push(metadata(
                format!(
                    "{} · {} · {}",
                    param.name.as_str(),
                    crate::display::value_type(&param.value_type, &answer.units),
                    param.help.as_deref().unwrap_or(
                        hbs_schema::language::StatusWord::NotProvided.label_with(lang.labels())
                    )
                ),
                param.help.is_some(),
            ));
        }
        // The declared outputs: a code command's type and origin (package CALC-G).
        if !help.outputs.is_empty() {
            rows.push(Row::Section(lang.label("Outputs", "출력").into()));
        }
        for output in help.outputs.iter() {
            rows.push(Row::Text(
                crate::display::output(lang, output, &answer.units).into(),
            ));
        }
    } else if let Some(reason) = &answer.help_error {
        let reason = hbs_schema::language::unavailable(
            crate::model_language(lang),
            reason.text(crate::model_language(lang)),
        );
        rows.push(Row::Status(
            hbs_ui::ui_format!(lang, "Help: {reason}", "도움말: {reason}").into(),
            Icon::Warning,
            StatusTone::Warning,
        ));
    } else if matches!(answer.value, Ok(PlanAnswer::Resolved(_))) {
        rows.push(Row::Status(
            lang.label("Help unknown", "도움말 알 수 없음").into(),
            Icon::Warning,
            StatusTone::Warning,
        ));
    }
    let vendor = matches!(&answer.value, Ok(PlanAnswer::Resolved(form)) if form.vendor_specific);
    if vendor {
        rows.push(Row::Status(
            hbs_schema::language::StatusWord::VendorSpecific
                .label_with(lang.labels())
                .into(),
            hbs_ui::icons::Icon::Info,
            hbs_ui::StatusTone::Info,
        ));
    }
    rows.push(Row::Section(lang.label("Argument form", "인자 폼").into()));
    if matches!(answer.value, Ok(PlanAnswer::Unresolved { .. })) {
        rows.push(Row::Status(
            hbs_schema::language::StatusWord::Unresolved
                .label_with(lang.labels())
                .into(),
            hbs_ui::icons::DiagnosticKind::Unresolved.icon(),
            hbs_ui::StatusTone::Error,
        ));
    }
    field_rows(lang, answer, fields, analysis, None, &mut rows);
    rows.into()
}

/// The rows of the fields: name and state, input, type, range, required and default, preview,
/// findings. The names of a keyword form's fields are its labels (FX-AUTH).
fn field_rows(
    lang: hbs_ui::UiLanguage,
    answer: &FormAnswer,
    fields: &[FieldRecord],
    analysis: Option<&DocumentAnalysis>,
    keyword: Option<hbs_script::Keyword>,
    rows: &mut Vec<Row>,
) {
    for (index, field) in fields.iter().enumerate() {
        let name = match (keyword, field.name.as_deref()) {
            (Some(_), Some(name)) => keyword_field_label(lang, name),
            (None, Some(name)) => name,
            (_, None) => lang.label("Unnamed argument", "이름 없는 인자"),
        };
        if let Some((label, icon, tone)) = state(lang, &field.state) {
            rows.push(Row::Status(format!("{name} · {label}").into(), icon, tone));
        } else {
            rows.push(Row::Text(name.to_owned().into()));
        }
        rows.push(Row::Input(index));
        let units_text = |units: &[hbs_schema::Unit]| {
            if units.is_empty() {
                lang.label("No unit", "단위 없음").to_owned()
            } else {
                units
                    .iter()
                    .map(|unit| unit.symbol.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        };
        if let FieldKind::Duration { units } = &field.kind {
            rows.push(Row::Text(
                hbs_ui::ui_format!(
                    lang,
                    "Type: duration · Unit: {}",
                    "타입: 시간 · 단위: {}",
                    units_text(units)
                )
                .into(),
            ));
        }
        if let FieldKind::Typed { value_type, units } = &field.kind {
            let declared = crate::display::value_type(value_type, &answer.units);
            rows.push(Row::Text(
                if crate::display::follows(value_type) {
                    // The unit is the written value's (`quantity`) or follows another
                    // argument's (`like:<a>`): no list of units is named (package CALC-G).
                    hbs_ui::ui_format!(lang, "Type: {declared}", "타입: {declared}")
                } else {
                    hbs_ui::ui_format!(
                        lang,
                        "Type: {declared} · Unit: {}",
                        "타입: {declared} · 단위: {}",
                        units_text(units)
                    )
                }
                .into(),
            ));
            // A keyword line's value has no declaration and no limit: only a range the
            // grammar sets (the `repeat` count) is shown (FX-AUTH).
            if let Some(range) = field
                .range
                .as_ref()
                .filter(|range| keyword.is_none() || range.declared.is_some())
            {
                rows.push(Row::Text(
                    hbs_ui::ui_format!(
                        lang,
                        "Declared range: {} · Limit: {}",
                        "선언 범위: {} · 한계: {}",
                        range.declared.as_ref().map_or_else(
                            || hbs_schema::language::StatusWord::NotProvided
                                .label_with(lang.labels())
                                .to_owned(),
                            |(low, high)| format!(
                                "{} .. {}",
                                crate::display::value(lang, low),
                                crate::display::value(lang, high)
                            )
                        ),
                        range.limit.as_ref().map_or_else(
                            || lang.label("No bound limit", "묶인 한계 없음").to_owned(),
                            |v| crate::display::limit(lang, v)
                        )
                    )
                    .into(),
                ));
            }
        }
        if let (FieldKind::Typed { .. }, None) = (&field.kind, keyword) {
            rows.push(Row::Text(
                hbs_ui::ui_format!(
                    lang,
                    "Required: {} · Default: {}",
                    "필수: {} · 기본값: {}",
                    if field.required {
                        lang.label("Yes", "예")
                    } else {
                        lang.label("No", "아니요")
                    },
                    field.default.as_ref().map_or_else(
                        || hbs_schema::language::StatusWord::NotProvided
                            .label_with(lang.labels())
                            .to_owned(),
                        |v| crate::display::value(lang, v)
                    )
                )
                .into(),
            ));
        }
        if let Some(preview) = &field.preview {
            rows.push(Row::Text(
                hbs_ui::ui_format!(lang, "Preview: {preview}", "미리보기: {preview}").into(),
            ));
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
                    crate::display::severity(lang, finding.diagnostic.severity),
                    finding.diagnostic.message_in(crate::model_language(lang))
                )
                .into(),
            ));
        }
    }
}
fn state(
    lang: hbs_ui::UiLanguage,
    state: &FieldState,
) -> Option<(String, hbs_ui::icons::Icon, hbs_ui::StatusTone)> {
    use hbs_ui::{StatusTone, icons::Icon};
    match state {
        FieldState::Set => None,
        FieldState::NotSet => Some((
            hbs_schema::language::StatusWord::Unset
                .label_with(lang.labels())
                .into(),
            Icon::Info,
            StatusTone::Hint,
        )),
        FieldState::Refused(reason) => Some((reason.to_string(), Icon::Error, StatusTone::Error)),
        FieldState::Diagnosed { kind, severity } => Some((
            format!("{kind} · {}", crate::display::severity(lang, *severity)),
            Icon::Warning,
            StatusTone::Warning,
        )),
    }
}

#[cfg(all(test, feature = "fixtures"))]
#[path = "../tests/form/source_revision.rs"]
mod source_revision;
