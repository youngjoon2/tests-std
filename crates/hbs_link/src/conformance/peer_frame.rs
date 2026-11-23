//! Independent framing of the in-memory [sim] peer. No driver/transport implementation is
//! linked here. CRC parameters are MODBUS Serial V1.02 section 6.2.2.
use hbs_bench::descriptor::{Checksum, Framing, FramingKind};

pub(super) const MAX_BYTES: usize = 64 * 1024;
pub(super) const RTU_UNIT: u8 = 1;

pub(super) fn binary(framing: &Framing) -> bool {
    matches!(framing.kind, FramingKind::HexFrame | FramingKind::ModbusRtu)
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn unhex(text: &str) -> Result<Vec<u8>, String> {
    let digits: Vec<_> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if !digits.len().is_multiple_of(2) || digits.len() / 2 > MAX_BYTES {
        return Err("peer: invalid hex length".into());
    }
    digits
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |byte: u8| {
                char::from(byte)
                    .to_digit(16)
                    .ok_or("peer: invalid hex digit")
            };
            Ok((digit(pair[0])? * 16 + digit(pair[1])?) as u8)
        })
        .collect()
}

fn checksum(bytes: &[u8], kind: Checksum) -> Vec<u8> {
    match kind {
        Checksum::Sum8 => vec![bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte))],
        Checksum::Xor8 => vec![bytes.iter().fold(0u8, |sum, byte| sum ^ byte)],
        Checksum::Crc16Modbus => {
            let mut register = 0xffffu16;
            for byte in bytes {
                register ^= u16::from(*byte);
                for _ in 0..8 {
                    register = if register & 1 == 0 {
                        register >> 1
                    } else {
                        (register >> 1) ^ 0xa001
                    };
                }
            }
            register.to_le_bytes().to_vec()
        }
    }
}

fn kind(framing: &Framing) -> Option<Checksum> {
    if framing.kind == FramingKind::ModbusRtu {
        Some(Checksum::Crc16Modbus)
    } else {
        framing.checksum
    }
}

// Parse data-frame boundaries independently of both the driver and [sim] capture rules.
fn slcan_body(body: &[u8], framing: &Framing) -> Result<(), String> {
    if framing.kind != FramingKind::Slcan {
        return Ok(());
    }
    let (width, limit) = match body.first() {
        Some(b't') => (3, 0x7ff),
        Some(b'T') => (8, 0x1fff_ffff),
        _ => return Ok(()),
    };
    let digits = body.get(1..=width).ok_or("peer: short CAN identifier")?;
    if !digits.iter().all(u8::is_ascii_hexdigit) {
        return Err("peer: invalid CAN identifier".into());
    }
    let id = u32::from_str_radix(
        std::str::from_utf8(digits).map_err(|_| "peer: CAN digits")?,
        16,
    )
    .map_err(|_| "peer: invalid CAN identifier")?;
    let count = body
        .get(width + 1)
        .copied()
        .filter(|b| (b'0'..=b'8').contains(b))
        .ok_or("peer: invalid CAN DLC")?
        - b'0';
    let data = &body[width + 2..];
    if id > limit || data.len() != usize::from(count) * 2 || !data.iter().all(u8::is_ascii_hexdigit)
    {
        return Err("peer: out-of-range or malformed CAN data frame".into());
    }
    Ok(())
}

pub(super) fn unpack(bytes: &[u8], framing: &Framing) -> Result<String, String> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err("peer: empty or overlong frame".into());
    }
    if !binary(framing) {
        let ending = framing
            .terminator
            .as_ref()
            .ok_or("peer: missing terminator")?
            .value
            .as_bytes();
        if ending.is_empty() {
            return Err("peer: empty terminator".into());
        }
        let body = bytes
            .strip_suffix(ending)
            .ok_or("peer: missing exact terminator")?;
        if body.windows(ending.len()).any(|part| part == ending)
            || body.contains(&b'\r')
            || body.contains(&b'\n')
        {
            return Err("peer: extra line or embedded terminator".into());
        }
        slcan_body(body, framing)?;
        return String::from_utf8(body.to_vec()).map_err(|_| "peer: non-UTF-8 line".into());
    }
    let mut body = bytes;
    if let Some(kind) = kind(framing) {
        let count = if kind == Checksum::Crc16Modbus { 2 } else { 1 };
        let length = body
            .len()
            .checked_sub(count)
            .ok_or("peer: short checksum")?;
        let (payload, trailer) = body.split_at(length);
        if checksum(payload, kind) != trailer {
            return Err("peer: checksum differs".into());
        }
        body = payload;
    }
    if framing.kind == FramingKind::ModbusRtu {
        if body.first() != Some(&RTU_UNIT) {
            return Err("peer: unit differs from the explicit vector unit 1".into());
        }
        body = &body[1..];
    }
    if body.is_empty() {
        return Err("peer: missing payload".into());
    }
    Ok(hex(body))
}

pub(super) fn pack(text: &str, framing: &Framing) -> Result<Vec<u8>, String> {
    if !binary(framing) {
        let ending = &framing
            .terminator
            .as_ref()
            .ok_or("peer: missing terminator")?
            .value;
        if ending.is_empty() || text.contains(ending) || text.contains(['\r', '\n']) {
            return Err("peer: invalid reply line".into());
        }
        if framing.kind == FramingKind::Slcan && text.as_bytes() == [7] {
            return Ok(vec![7]);
        }
        slcan_body(text.as_bytes(), framing)?;
        let mut bytes = text.as_bytes().to_vec();
        bytes.extend_from_slice(ending.as_bytes());
        if bytes.len() > MAX_BYTES {
            return Err("peer: reply frame bound".into());
        }
        return Ok(bytes);
    }
    let mut body = unhex(text)?;
    if framing.kind == FramingKind::ModbusRtu {
        body.insert(0, RTU_UNIT);
    }
    if let Some(kind) = kind(framing) {
        body.extend(checksum(&body, kind));
    }
    if body.len() > MAX_BYTES {
        return Err("peer: reply frame bound".into());
    }
    Ok(body)
}
