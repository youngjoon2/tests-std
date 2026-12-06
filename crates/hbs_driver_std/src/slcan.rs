//! LAWICEL CANUSB User Manual §§2.4–2.9. Data frames have an explicit format
//! prefix, exact identifier width, one DLC digit and exactly that many octets.
use hbs_schema::{human_text, language::LocalizedText};

fn outside_width() -> LocalizedText {
    human_text!(
        "SLCAN identifier outside declared width",
        "SLCAN 식별자가 선언한 폭 밖"
    )
}

pub fn id_width(first: Option<&u8>) -> Option<usize> {
    match first {
        Some(b't') => Some(4),
        Some(b'T') => Some(9),
        _ => None,
    }
}
pub fn id(raw: &str) -> Result<i128, LocalizedText> {
    let len = id_width(raw.as_bytes().first()).ok_or_else(|| {
        human_text!(
            "expected SLCAN t or T",
            "SLCAN 프레임은 `t`, `T` 글자로 시작해야 함"
        )
    })?;
    if raw.len() != len || !raw.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) {
        return Err(human_text!(
            "invalid SLCAN identifier digits",
            "SLCAN 식별자의 숫자가 맞지 않음"
        ));
    }
    let value = i128::from_str_radix(&raw[1..], 16)
        .map_err(|_| human_text!("invalid SLCAN identifier", "SLCAN 식별자의 꼴이 아님"))?;
    if value > if len == 4 { 0x7ff } else { 0x1fff_ffff } {
        return Err(outside_width());
    }
    Ok(value)
}
pub fn write_id(value: i128, extended: bool) -> Result<String, LocalizedText> {
    match (extended, value) {
        (false, 0..=0x7ff) => Ok(format!("t{value:03X}")),
        (true, 0..=0x1fff_ffff) => Ok(format!("T{value:08X}")),
        _ => Err(outside_width()),
    }
}
pub fn dlc(raw: &[u8]) -> Result<usize, LocalizedText> {
    match raw {
        [n @ b'0'..=b'8'] => Ok(usize::from(n - b'0')),
        _ => Err(human_text!("invalid SLCAN DLC", "SLCAN의 DLC 꼴이 아님")),
    }
}
pub fn octets(raw: &str) -> Result<Vec<u8>, LocalizedText> {
    if raw.len() > 16 || !raw.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(human_text!(
            "invalid SLCAN data digits",
            "SLCAN 데이터의 숫자가 맞지 않음"
        ));
    }
    crate::format::unhex(raw)
}
pub fn data(raw: &str) -> Result<Vec<u8>, LocalizedText> {
    let (count, body) = raw
        .split_at_checked(1)
        .ok_or_else(|| human_text!("missing SLCAN DLC", "SLCAN의 DLC 없음"))?;
    let count = dlc(count.as_bytes())?;
    if body.len() != 2 * count {
        return Err(human_text!(
            "SLCAN DLC differs from payload length",
            "SLCAN의 DLC와 페이로드 길이가 다름"
        ));
    }
    octets(body)
}
pub fn validate(raw: &[u8]) -> Result<(), LocalizedText> {
    let width = id_width(raw.first())
        .ok_or_else(|| human_text!("expected SLCAN data frame", "SLCAN 데이터 프레임이 필요함"))?;
    let frame = std::str::from_utf8(raw)
        .map_err(|_| human_text!("non-ASCII SLCAN frame", "ASCII가 아닌 SLCAN 프레임"))?;
    let (head, tail) = frame
        .split_at_checked(width)
        .ok_or_else(|| human_text!("short SLCAN frame", "짧은 SLCAN 프레임"))?;
    id(head)?;
    data(tail)?;
    Ok(())
}

/// A classical received data or remote frame. An RTR carries a requested DLC and no octets.
pub fn bus_frame(body: &[u8]) -> bool {
    matches!(body.first(), Some(b't' | b'T' | b'r' | b'R'))
}

pub fn validate_received(body: &[u8]) -> Result<(), LocalizedText> {
    match body.first() {
        Some(b'r' | b'R') => {
            let width = if body[0] == b'r' { 4 } else { 9 };
            let (head, count) = body
                .split_at_checked(width)
                .ok_or_else(|| human_text!("short SLCAN RTR", "짧은 SLCAN의 RTR"))?;
            let digits = std::str::from_utf8(&head[1..])
                .map_err(|_| human_text!("non-ASCII SLCAN RTR", "ASCII가 아닌 SLCAN의 RTR"))?;
            let prefix = if body[0] == b'r' { 't' } else { 'T' };
            id(&format!("{prefix}{digits}"))?;
            dlc(count)?;
            Ok(())
        }
        _ => validate(body),
    }
}
