//! Framing and checksums from contract 35. Returned failure keeps the caller's raw frame.
use crate::template;
use hbs_bench::descriptor::{Checksum, Framing, FramingKind};

pub fn binary(framing: &Framing) -> bool {
    matches!(framing.kind, FramingKind::HexFrame | FramingKind::ModbusRtu)
}

pub fn crc(bytes: &[u8]) -> u16 {
    let mut crc = 0xffff_u16;
    for byte in bytes {
        crc ^= u16::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 0 {
                crc >> 1
            } else {
                (crc >> 1) ^ 0xa001
            };
        }
    }
    crc
}

fn checksum(bytes: &[u8], kind: Checksum) -> Vec<u8> {
    match kind {
        Checksum::Sum8 => vec![bytes.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte))],
        Checksum::Xor8 => vec![bytes.iter().fold(0_u8, |sum, byte| sum ^ byte)],
        Checksum::Crc16Modbus => crc(bytes).to_le_bytes().to_vec(),
    }
}

pub fn wrap(mut body: Vec<u8>, framing: &Framing, unit: Option<u8>) -> Result<Vec<u8>, String> {
    match framing.kind {
        FramingKind::Ascii | FramingKind::Scpi | FramingKind::Slcan => {
            let terminator = framing
                .terminator
                .as_ref()
                .ok_or("line frame has no terminator")?;
            if terminator.value.is_empty() {
                return Err("line frame has an empty terminator".into());
            }
            if body.contains(&b'\r')
                || body.contains(&b'\n')
                || body
                    .windows(terminator.value.len())
                    .any(|part| part == terminator.value.as_bytes())
            {
                return Err("line body contains a delimiter".into());
            }
            if framing.kind == FramingKind::Slcan && !body.iter().all(|b| b.is_ascii_graphic()) {
                return Err("non-printable SLCAN request".into());
            }
            if framing.kind == FramingKind::Slcan && crate::slcan::id_width(body.first()).is_some()
            {
                crate::slcan::validate(&body)?;
            }
            body.extend_from_slice(terminator.value.as_bytes());
        }
        FramingKind::HexFrame => {
            if let Some(kind) = framing.checksum {
                body.extend(checksum(&body, kind));
            }
        }
        FramingKind::ModbusRtu => {
            let unit = unit
                .filter(|unit| (1..=247).contains(unit))
                .ok_or("RTU needs a declared unit in 1..247")?;
            body.insert(0, unit);
            body.extend(checksum(&body, Checksum::Crc16Modbus));
        }
    }
    if body.len() > template::MAX_BYTES {
        return Err("framed bytes exceed bound".into());
    }
    Ok(body)
}

pub fn trailer(framing: &Framing) -> usize {
    match (framing.kind, framing.checksum) {
        (FramingKind::ModbusRtu, _) | (_, Some(Checksum::Crc16Modbus)) => 2,
        (_, Some(_)) => 1,
        _ => 0,
    }
}

pub enum Response<'a> {
    Body(&'a [u8]),
    DeviceRefused(u8),
    SlcanRefused,
}

pub fn decode<'a>(
    raw: &'a [u8],
    framing: &Framing,
    unit: Option<u8>,
    function: Option<u8>,
) -> Result<Response<'a>, String> {
    if matches!(
        framing.kind,
        FramingKind::Ascii | FramingKind::Scpi | FramingKind::Slcan
    ) {
        let end = framing
            .terminator
            .as_ref()
            .ok_or("line frame has no terminator")?;
        if framing.kind == FramingKind::Slcan && raw == [7] {
            return Ok(Response::SlcanRefused);
        }
        let body = raw
            .strip_suffix(end.value.as_bytes())
            .ok_or("reply has no declared terminator")?;
        if framing.kind == FramingKind::Slcan && crate::slcan::id_width(body.first()).is_some() {
            crate::slcan::validate(body)?;
        }
        return Ok(Response::Body(body));
    }
    let kind = if framing.kind == FramingKind::ModbusRtu {
        Some(Checksum::Crc16Modbus)
    } else {
        framing.checksum
    };
    let body = if let Some(kind) = kind {
        let end = raw
            .len()
            .checked_sub(trailer(framing))
            .ok_or("short checksum frame")?;
        if raw[end..] != checksum(&raw[..end], kind) {
            return Err("reply checksum mismatch".into());
        }
        &raw[..end]
    } else {
        raw
    };
    if framing.kind == FramingKind::ModbusRtu {
        if body.first().copied() != unit {
            return Err("reply unit differs".into());
        }
        let code = body.get(1).copied().ok_or("short RTU reply")?;
        let expected = function.ok_or("request has no RTU function")?;
        if code == (expected | 0x80) {
            if body.len() != 3 {
                return Err("wrong RTU exception length".into());
            }
            return Ok(Response::DeviceRefused(body[2]));
        }
        if code != expected {
            return Err("reply function differs".into());
        }
        Ok(Response::Body(&body[1..]))
    } else {
        Ok(Response::Body(body))
    }
}
