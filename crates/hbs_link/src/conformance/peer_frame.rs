//! Independent framing of the in-memory [sim] peer. No driver/transport implementation is
//! linked here. CRC parameters are MODBUS Serial V1.02 section 6.2.2; the MBAP header is
//! MODBUS Messaging on TCP/IP Implementation Guide V1.0b 3.1.3 and the PDU bound MODBUS
//! Application Protocol V1.1b3 4.1.
use hbs_bench::descriptor::{Checksum, Framing, FramingKind};

pub(super) const MAX_BYTES: usize = 64 * 1024;
/// The unit the runner opens a Modbus device with, RTU address and MBAP unit identifier
/// alike: the memory test's explicit representative, never a device default.
pub(super) const MODBUS_UNIT: u8 = 1;
/// Transaction (2), protocol identifier 0 (2), length (2), unit identifier (1), big-endian.
pub(super) const MBAP_BYTES: usize = 7;
const MAX_PDU: usize = 253;

pub(super) fn binary(framing: &Framing) -> bool {
    matches!(
        framing.kind,
        FramingKind::HexFrame | FramingKind::ModbusRtu | FramingKind::ModbusTcp
    )
}

/// The transaction number a frame of `framing` carries: `number` for Modbus TCP, none for
/// every other framing.
pub(super) fn numbered(framing: &Framing, number: u16) -> Option<u16> {
    (framing.kind == FramingKind::ModbusTcp).then_some(number)
}

/// The transaction number in the MBAP header of a frame [`unpack`] accepted; none outside
/// Modbus TCP.
pub(super) fn transaction(bytes: &[u8], framing: &Framing) -> Result<Option<u16>, String> {
    if framing.kind != FramingKind::ModbusTcp {
        return Ok(None);
    }
    match bytes {
        [high, low, ..] => Ok(Some(u16::from_be_bytes([*high, *low]))),
        _ => Err("peer: short MBAP header".into()),
    }
}

/// The PDU of a Modbus TCP frame whose header is the one the peer and the runner write:
/// protocol 0, the length of the unit and the PDU, the explicit vector unit.
fn mbap(bytes: &[u8]) -> Result<&[u8], String> {
    let (header, pdu) = bytes
        .split_at_checked(MBAP_BYTES)
        .ok_or("peer: short MBAP header")?;
    if header[2..4] != [0, 0] {
        return Err(format!(
            "peer: MBAP protocol identifier {} is not 0",
            hex(&header[2..4])
        ));
    }
    let length = usize::from(u16::from_be_bytes([header[4], header[5]]));
    if length != pdu.len() + 1 {
        return Err(format!(
            "peer: MBAP length {length} differs from the unit and PDU bytes {}",
            pdu.len() + 1
        ));
    }
    if header[6] != MODBUS_UNIT {
        return Err(format!(
            "peer: unit {} differs from the explicit vector unit {MODBUS_UNIT}",
            header[6]
        ));
    }
    if pdu.is_empty() || pdu.len() > MAX_PDU {
        return Err("peer: Modbus TCP PDU outside 1..253 bytes".into());
    }
    Ok(pdu)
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
    if framing.kind == FramingKind::ModbusTcp {
        if framing.checksum.is_some() {
            return Err("peer: Modbus TCP has no checksum".into());
        }
        return Ok(hex(mbap(bytes)?));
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
        if body.first() != Some(&MODBUS_UNIT) {
            return Err("peer: unit differs from the explicit vector unit 1".into());
        }
        body = &body[1..];
    }
    if body.is_empty() {
        return Err("peer: missing payload".into());
    }
    Ok(hex(body))
}

/// The frame of `text` in `framing`. A Modbus TCP frame, and only it, takes the transaction
/// number of its MBAP header ([`numbered`]).
pub(super) fn pack(
    text: &str,
    framing: &Framing,
    transaction: Option<u16>,
) -> Result<Vec<u8>, String> {
    if transaction.is_some() != (framing.kind == FramingKind::ModbusTcp) {
        return Err("peer: a Modbus TCP frame, and no other, takes a transaction number".into());
    }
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
    if let Some(number) = transaction {
        if framing.checksum.is_some() {
            return Err("peer: Modbus TCP has no checksum".into());
        }
        if body.is_empty() || body.len() > MAX_PDU {
            return Err("peer: Modbus TCP PDU outside 1..253 bytes".into());
        }
        let length = u16::try_from(body.len() + 1).map_err(|_| "peer: MBAP length")?;
        let mut frame = Vec::with_capacity(MBAP_BYTES + body.len());
        frame.extend(number.to_be_bytes());
        frame.extend([0, 0]);
        frame.extend(length.to_be_bytes());
        frame.push(MODBUS_UNIT);
        frame.extend(body);
        return Ok(frame);
    }
    if framing.kind == FramingKind::ModbusRtu {
        body.insert(0, MODBUS_UNIT);
    }
    if let Some(kind) = kind(framing) {
        body.extend(checksum(&body, kind));
    }
    if body.len() > MAX_BYTES {
        return Err("peer: reply frame bound".into());
    }
    Ok(body)
}
