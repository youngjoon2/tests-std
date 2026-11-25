//! Framing and checksums from contract 35. Returned failure keeps the caller's raw frame.
use crate::template;
use hbs_bench::descriptor::{Checksum, Framing, FramingKind};

pub fn binary(framing: &Framing) -> bool {
    matches!(
        framing.kind,
        FramingKind::HexFrame | FramingKind::ModbusRtu | FramingKind::ModbusTcp
    )
}

/// MODBUS Messaging on TCP/IP Implementation Guide V1.0b, 3.1.3: transaction identifier,
/// protocol identifier (0), length of what follows and unit identifier, all big-endian.
pub const MBAP_BYTES: usize = 7;
/// MODBUS Application Protocol V1.1b3, 4.1: a PDU is at most 253 bytes.
pub const MAX_PDU: usize = 253;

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
        FramingKind::ModbusTcp => {
            let unit = unit.ok_or("Modbus TCP needs a declared unit")?;
            if body.is_empty() || body.len() > MAX_PDU {
                return Err("Modbus PDU must be 1..253 bytes".into());
            }
            // The device's IO owner numbers the request just before writing it (`stamp`);
            // until then the transaction identifier is zero.
            let length = u16::try_from(body.len() + 1).map_err(|_| "Modbus PDU length")?;
            let mut frame = Vec::with_capacity(MBAP_BYTES + body.len());
            frame.extend_from_slice(&[0, 0, 0, 0]);
            frame.extend_from_slice(&length.to_be_bytes());
            frame.push(unit);
            frame.append(&mut body);
            body = frame;
        }
    }
    if body.len() > template::MAX_BYTES {
        return Err("framed bytes exceed bound".into());
    }
    Ok(body)
}

/// A Modbus TCP request with its transaction identifier: the bytes `wrap` built, numbered.
pub fn stamp(request: &[u8], transaction: u16) -> Result<Vec<u8>, String> {
    if request.len() <= MBAP_BYTES {
        return Err("request is no Modbus TCP frame".into());
    }
    let mut numbered = request.to_vec();
    numbered[..2].copy_from_slice(&transaction.to_be_bytes());
    Ok(numbered)
}

pub fn trailer(framing: &Framing) -> usize {
    match (framing.kind, framing.checksum) {
        (FramingKind::ModbusTcp, _) => 0,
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

/// The reply to `request`, the bytes as written: RTU compares its function code, Modbus TCP
/// every MBAP field and the function code. Other framings have no request context.
pub fn decode_reply<'a>(
    raw: &'a [u8],
    framing: &Framing,
    unit: Option<u8>,
    request: &[u8],
) -> Result<Response<'a>, String> {
    if framing.kind == FramingKind::ModbusTcp {
        return modbus_tcp(raw, unit, request);
    }
    decode(raw, framing, unit, request.get(1).copied())
}

/// MODBUS Messaging on TCP/IP Implementation Guide V1.0b, 3.1.3: the server copies the
/// transaction, protocol and unit identifiers of the request; the length counts what
/// follows it. An exception reply is the function code with 0x80 and one exception code
/// (MODBUS Application Protocol V1.1b3, 7).
fn modbus_tcp<'a>(raw: &'a [u8], unit: Option<u8>, request: &[u8]) -> Result<Response<'a>, String> {
    let [first, second, _, _, _, _, sent_unit, function, ..] = *request else {
        return Err("request is no Modbus TCP frame".into());
    };
    if raw.len() <= MBAP_BYTES {
        return Err("short Modbus TCP reply".into());
    }
    if raw[..2] != [first, second] {
        return Err("reply transaction identifier differs from the request".into());
    }
    if raw[2..4] != [0, 0] {
        return Err("reply protocol identifier is not 0".into());
    }
    if usize::from(u16::from_be_bytes([raw[4], raw[5]])) != raw.len() - 6 {
        return Err("reply MBAP length differs from its frame".into());
    }
    if unit != Some(raw[6]) || raw[6] != sent_unit {
        return Err("reply unit differs".into());
    }
    let code = raw[MBAP_BYTES];
    if code == (function | 0x80) {
        if raw.len() != MBAP_BYTES + 2 {
            return Err("wrong Modbus exception length".into());
        }
        return Ok(Response::DeviceRefused(raw[MBAP_BYTES + 1]));
    }
    if code != function {
        return Err("reply function differs".into());
    }
    Ok(Response::Body(&raw[MBAP_BYTES..]))
}

pub fn decode<'a>(
    raw: &'a [u8],
    framing: &Framing,
    unit: Option<u8>,
    function: Option<u8>,
) -> Result<Response<'a>, String> {
    if framing.kind == FramingKind::ModbusTcp {
        return Err("a Modbus TCP reply is read against its request".into());
    }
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
        if framing.kind == FramingKind::Slcan && crate::slcan::bus_frame(body) {
            crate::slcan::validate_received(body)?;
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
