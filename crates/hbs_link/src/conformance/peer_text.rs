//! Match [sim] request templates and print its declared state; no device value parser.
use super::{peer_frame as frame, peer_register as register};
use crate::conformance::Said;
use hbs_bench::{
    descriptor::{SettingAtom, WordMap},
    template::{RegisterLayout, Template, TemplatePart, ValueFormat},
};
use hbs_schema::Name;

pub(super) type Captures = Vec<(Name, String)>;
pub(super) type State = Vec<(Name, SettingAtom)>;
const MATCH_WORK: usize = 131_072;
const MATCH_STATES: usize = 512;

fn captured_integer() -> Said {
    human!(
        "peer: invalid captured integer",
        "상대: 캡처한 정수가 올바르지 않다"
    )
}

fn literal(text: &str, binary: bool) -> String {
    if binary {
        text.chars()
            .filter(|c| !c.is_ascii_whitespace())
            .map(|c| c.to_ascii_lowercase())
            .collect()
    } else {
        text.into()
    }
}

fn valid(text: &str, format: &ValueFormat) -> bool {
    match format {
        ValueFormat::SlcanAutoId | ValueFormat::SlcanId { .. } => {
            let (len, min, limit) = match (text.as_bytes().first(), format) {
                (
                    Some(b't'),
                    ValueFormat::SlcanAutoId | ValueFormat::SlcanId { extended: false },
                ) => (4, 0, 2047),
                (Some(b'T'), ValueFormat::SlcanAutoId) => (9, 2048, 536870911),
                (Some(b'T'), ValueFormat::SlcanId { extended: true }) => (9, 0, 536870911),
                _ => return false,
            };
            text.len() == len
                && text[1..].bytes().all(|n| n.is_ascii_hexdigit())
                && u32::from_str_radix(&text[1..], 16).is_ok_and(|v| (min..=limit).contains(&v))
        }
        ValueFormat::SlcanDlc => matches!(text.as_bytes(), [b'0'..=b'8']),
        ValueFormat::SlcanOctets => {
            text.len() <= 16
                && text.len().is_multiple_of(2)
                && text.bytes().all(|c| c.is_ascii_hexdigit())
        }
        ValueFormat::SlcanData => text.split_at_checked(1).is_some_and(|(dlc, rest)| {
            valid(dlc, &ValueFormat::SlcanDlc)
                && rest.len() == usize::from(dlc.as_bytes()[0] - b'0') * 2
                && valid(rest, &ValueFormat::SlcanOctets)
        }),
        ValueFormat::Natural => !text.contains(['\r', '\n']),
        ValueFormat::Word => !text.is_empty() && !text.chars().any(char::is_whitespace),
        ValueFormat::Hex { width } => {
            text.len() == usize::from(*width) && text.bytes().all(|c| c.is_ascii_hexdigit())
        }
        ValueFormat::Decimal {
            register: Some(_), ..
        }
        | ValueFormat::Integer { .. } => layout(format).is_some_and(|layout| {
            text.len() == 2 * layout.width.bytes() && text.bytes().all(|c| c.is_ascii_hexdigit())
        }),
        ValueFormat::Decimal { precision, .. } => {
            let unsigned = text.strip_prefix('-').unwrap_or(text);
            let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
            !whole.is_empty()
                && whole.bytes().all(|c| c.is_ascii_digit())
                && fraction.bytes().all(|c| c.is_ascii_digit())
                && fraction.len() == usize::from(*precision)
                && ((*precision == 0 && !unsigned.contains('.'))
                    || (*precision > 0 && unsigned.contains('.')))
        }
    }
}

/// Every full interpretation is considered. Repeated captures must be identical and two
/// matching interpretations are a failure, even if the first happens to look plausible.
pub(super) fn capture(
    template: &Template,
    text: &str,
    binary: bool,
) -> Result<Option<Captures>, Said> {
    let mut frontier = vec![(0usize, Vec::<(Name, String)>::new())];
    let mut work = 0usize;
    for part in &template.parts {
        let mut next = Vec::new();
        for (at, captured) in frontier {
            match &part.value {
                TemplatePart::Literal(value) => {
                    let value = literal(value, binary);
                    if text[at..].starts_with(&value) {
                        next.push((at + value.len(), captured));
                    }
                }
                TemplatePart::Placeholder { name, format } => {
                    for end in at..=text.len() {
                        work += 1;
                        if work > MATCH_WORK {
                            return Err(human!(
                                "peer: template matching work bound",
                                "상대: 템플릿 맞추기의 작업 상한을 넘었다"
                            ));
                        }
                        if !text.is_char_boundary(end) || !valid(&text[at..end], format) {
                            continue;
                        }
                        if captured
                            .iter()
                            .any(|(key, value)| key == name && value != &text[at..end])
                        {
                            continue;
                        }
                        let mut values = captured.clone();
                        if !values.iter().any(|(key, _)| key == name) {
                            values.push((name.clone(), text[at..end].into()));
                        }
                        next.push((end, values));
                        if next.len() > MATCH_STATES {
                            return Err(human!(
                                "peer: template ambiguity bound",
                                "상대: 템플릿의 동시 후보 상한을 넘었다"
                            ));
                        }
                    }
                }
            }
        }
        frontier = next;
    }
    let mut full = frontier.into_iter().filter(|(at, _)| *at == text.len());
    let result = full.next().map(|(_, values)| values);
    if full.next().is_some() {
        return Err(human!(
            "peer: ambiguous full request",
            "상대: 요청 전체를 둘 이상으로 읽을 수 있다"
        ));
    }
    Ok(result)
}

pub(super) fn atom_text(value: &SettingAtom) -> String {
    match value {
        SettingAtom::Text(value) => value.clone(),
        SettingAtom::Integer(value) => value.to_string(),
        SettingAtom::Bool(value) => value.to_string(),
    }
}

/// The width, sign and orders of a register format: with a step or without.
fn layout(format: &ValueFormat) -> Option<&RegisterLayout> {
    match format {
        ValueFormat::Decimal {
            register: Some(register),
            ..
        } => Some(&register.layout),
        ValueFormat::Integer { layout } => Some(layout),
        _ => None,
    }
}

pub(super) fn integer(template: &Template, name: &Name, raw: &str) -> Result<i128, Said> {
    let format = template.parts.iter().find_map(|part| match &part.value {
        TemplatePart::Placeholder {
            name: field,
            format,
        } if field == name => Some(format),
        _ => None,
    });
    match format {
        Some(ValueFormat::Hex { .. }) => {
            i128::from_str_radix(raw, 16).map_err(|_| captured_integer())
        }
        // The integer an integer register carries; a register with a step is a quantity.
        Some(ValueFormat::Integer { layout }) => register::integer(&frame::unhex(raw)?, layout),
        Some(ValueFormat::Decimal {
            register: Some(_), ..
        }) => Err(human!(
            "peer: a register with a step is a quantity, not an integer",
            "상대: 배율이 있는 레지스터는 정수가 아니라 양이다"
        )),
        _ => raw.parse().map_err(|_| captured_integer()),
    }
}

/// A text state written back into a register: the exact captured token, `2 × width` hex
/// digits. No unit, count or meaning is read from it.
fn token(value: &SettingAtom, layout: &RegisterLayout) -> Result<String, Said> {
    let SettingAtom::Text(text) = value else {
        return Err(human!(
            "peer: a register state is the captured text token",
            "상대: 레지스터의 상태는 캡처한 글 토큰이어야 한다"
        ));
    };
    if text.len() != 2 * layout.width.bytes() || !text.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(human!(
            "peer: register text state has another width",
            "상대: 레지스터의 글 상태가 다른 폭이다"
        ));
    }
    Ok(text.to_ascii_lowercase())
}

fn decimal(raw: &str, precision: u8) -> Result<String, Said> {
    let unsigned = raw.strip_prefix('-').unwrap_or(raw);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || !fraction.bytes().all(|c| c.is_ascii_digit())
    {
        return Err(human!(
            "peer: state is not decimal text",
            "상대: 상태가 십진 글이 아니다"
        ));
    }
    let n = usize::from(precision);
    if fraction
        .get(n..)
        .is_some_and(|tail| tail.bytes().any(|c| c != b'0'))
    {
        return Err(human!(
            "peer: decimal would require rounding",
            "상대: 십진 글이 반올림을 요구한다"
        ));
    }
    let mut result = if raw.starts_with('-') {
        format!("-{whole}")
    } else {
        whole.into()
    };
    if n > 0 {
        result.push('.');
        result.push_str(&fraction[..fraction.len().min(n)]);
        result.extend(std::iter::repeat_n('0', n.saturating_sub(fraction.len())));
    }
    Ok(result)
}

pub(super) fn render(
    template: &Template,
    state: &State,
    map: &[WordMap],
    binary: bool,
) -> Result<String, Said> {
    let mut output = String::new();
    for part in &template.parts {
        match &part.value {
            TemplatePart::Literal(text) => output.push_str(&literal(text, binary)),
            TemplatePart::Placeholder { name, format } => {
                let value = &state
                    .iter()
                    .find(|(key, _)| key == name)
                    .ok_or_else(|| {
                        human!(
                            "peer: absent state {}",
                            "상대: 상태 {}가 없다",
                            name.as_str()
                        )
                    })?
                    .1;
                let raw = atom_text(value);
                let mapped = if !map.is_empty()
                    && !matches!(
                        format,
                        ValueFormat::Decimal { .. } | ValueFormat::Integer { .. }
                    ) {
                    Some(
                        map.iter()
                            .find(|entry| entry.written.value == raw)
                            .ok_or_else(|| {
                                human!("peer: absent map word", "상대: map에 그 낱말이 없다")
                            })?
                            .value
                            .value
                            .as_str(),
                    )
                } else {
                    None
                };
                let text = match format {
                    ValueFormat::SlcanAutoId | ValueFormat::SlcanId { .. } => {
                        let id = raw.parse::<u32>().map_err(|_| frame::can_identifier())?;
                        let extended = matches!(format, ValueFormat::SlcanId { extended: true })
                            || (*format == ValueFormat::SlcanAutoId && id > 2047);
                        match (extended, id) {
                            (false, 0..=2047) => format!("t{id:03X}"),
                            (true, 0..=536870911) => format!("T{id:08X}"),
                            _ => {
                                return Err(human!(
                                    "peer: CAN identifier out of range",
                                    "상대: CAN 식별자가 범위 밖이다"
                                ));
                            }
                        }
                    }
                    ValueFormat::SlcanDlc => {
                        if !valid(&raw, format) {
                            return Err(human!("peer: invalid DLC", "상대: DLC가 올바르지 않다"));
                        }
                        raw
                    }
                    ValueFormat::SlcanData | ValueFormat::SlcanOctets => {
                        if !valid(&raw, &ValueFormat::SlcanOctets) {
                            return Err(human!(
                                "peer: invalid CAN data",
                                "상대: CAN 데이터가 올바르지 않다"
                            ));
                        }
                        let digits = raw.to_ascii_uppercase();
                        if *format == ValueFormat::SlcanData {
                            format!("{}{digits}", digits.len() / 2)
                        } else {
                            digits
                        }
                    }
                    ValueFormat::Natural | ValueFormat::Word => mapped.unwrap_or(&raw).to_owned(),
                    ValueFormat::Decimal {
                        register: Some(register),
                        ..
                    } => token(value, &register.layout)?,
                    ValueFormat::Integer { layout } => match value {
                        SettingAtom::Integer(number) => {
                            frame::hex(&register::bytes(*number, layout)?)
                        }
                        _ => token(value, layout)?,
                    },
                    ValueFormat::Decimal { precision, .. } => decimal(&raw, *precision)?,
                    ValueFormat::Hex { width } => {
                        let text = match (mapped, value) {
                            (Some(text), _) => text.to_owned(),
                            (None, SettingAtom::Integer(value)) if *value >= 0 => {
                                format!("{value:0width$x}", width = usize::from(*width))
                            }
                            (None, SettingAtom::Text(text)) => text.clone(),
                            _ => {
                                return Err(human!(
                                    "peer: state has no unsigned hex spelling",
                                    "상대: 상태에 부호 없는 16진 철자가 없다"
                                ));
                            }
                        };
                        if !valid(&text, format) {
                            return Err(human!(
                                "peer: hex state has wrong width",
                                "상대: 16진 상태의 폭이 틀렸다"
                            ));
                        }
                        text
                    }
                };
                if text.contains(['\r', '\n']) {
                    return Err(human!(
                        "peer: line break in state",
                        "상대: 상태에 줄바꿈이 있다"
                    ));
                }
                output.push_str(&text);
            }
        }
        if output.len() > super::peer_frame::MAX_BYTES * 2 {
            return Err(human!(
                "peer: reply text bound",
                "상대: 답 글이 상한을 넘었다"
            ));
        }
    }
    Ok(output)
}
