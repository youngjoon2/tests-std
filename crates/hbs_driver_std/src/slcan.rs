//! LAWICEL CANUSB User Manual §§2.4–2.9. Data frames have an explicit format
//! prefix, exact identifier width, one DLC digit and exactly that many octets.
pub fn id_width(first: Option<&u8>) -> Option<usize> {
    match first {
        Some(b't') => Some(4),
        Some(b'T') => Some(9),
        _ => None,
    }
}
pub fn id(raw: &str) -> Result<i128, String> {
    let len = id_width(raw.as_bytes().first()).ok_or("expected SLCAN t or T")?;
    if raw.len() != len || !raw.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) {
        return Err("invalid SLCAN identifier digits".into());
    }
    let value = i128::from_str_radix(&raw[1..], 16).map_err(|_| "invalid SLCAN identifier")?;
    if value > if len == 4 { 0x7ff } else { 0x1fff_ffff } {
        return Err("SLCAN identifier outside declared width".into());
    }
    Ok(value)
}
pub fn write_id(value: i128, extended: bool) -> Result<String, String> {
    match (extended, value) {
        (false, 0..=0x7ff) => Ok(format!("t{value:03X}")),
        (true, 0..=0x1fff_ffff) => Ok(format!("T{value:08X}")),
        _ => Err("SLCAN identifier outside declared width".into()),
    }
}
pub fn dlc(raw: &[u8]) -> Result<usize, String> {
    match raw {
        [n @ b'0'..=b'8'] => Ok(usize::from(n - b'0')),
        _ => Err("invalid SLCAN DLC".into()),
    }
}
pub fn octets(raw: &str) -> Result<Vec<u8>, String> {
    if raw.len() > 16 || !raw.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("invalid SLCAN data digits".into());
    }
    crate::format::unhex(raw)
}
pub fn data(raw: &str) -> Result<Vec<u8>, String> {
    let (count, body) = raw.split_at_checked(1).ok_or("missing SLCAN DLC")?;
    let count = dlc(count.as_bytes())?;
    if body.len() != 2 * count {
        return Err("SLCAN DLC differs from payload length".into());
    }
    octets(body)
}
pub fn validate(raw: &[u8]) -> Result<(), String> {
    let width = id_width(raw.first()).ok_or("expected SLCAN data frame")?;
    let frame = std::str::from_utf8(raw).map_err(|_| "non-ASCII SLCAN frame")?;
    let (head, tail) = frame.split_at_checked(width).ok_or("short SLCAN frame")?;
    id(head)?;
    data(tail)?;
    Ok(())
}

/// A classical received data or remote frame. An RTR carries a requested DLC and no octets.
pub fn bus_frame(body: &[u8]) -> bool {
    matches!(body.first(), Some(b't' | b'T' | b'r' | b'R'))
}

pub fn validate_received(body: &[u8]) -> Result<(), String> {
    match body.first() {
        Some(b'r' | b'R') => {
            let width = if body[0] == b'r' { 4 } else { 9 };
            let (head, count) = body.split_at_checked(width).ok_or("short SLCAN RTR")?;
            let digits = std::str::from_utf8(&head[1..]).map_err(|_| "non-ASCII SLCAN RTR")?;
            let prefix = if body[0] == b'r' { 't' } else { 'T' };
            id(&format!("{prefix}{digits}"))?;
            dlc(count)?;
            Ok(())
        }
        _ => validate(body),
    }
}
