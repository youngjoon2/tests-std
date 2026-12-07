//! Independent framing of the in-memory [sim] peer. No driver/transport implementation is
//! linked here. CRC parameters are MODBUS Serial V1.02 section 6.2.2; the MBAP header is
//! MODBUS Messaging on TCP/IP Implementation Guide V1.0b 3.1.3 and the PDU bound MODBUS
//! Application Protocol V1.1b3 4.1.
use crate::conformance::Said;
use hbs_bench::descriptor::{Checksum, Framing, FramingKind};

pub(super) const MAX_BYTES: usize = 64 * 1024;
/// The unit the runner opens a Modbus device with, RTU address and MBAP unit identifier
/// alike: the memory test's explicit representative, never a device default.
pub(super) const MODBUS_UNIT: u8 = 1;
/// Transaction (2), protocol identifier 0 (2), length (2), unit identifier (1), big-endian.
pub(super) const MBAP_BYTES: usize = 7;
const MAX_PDU: usize = 253;

fn short_mbap() -> Said {
    human!("peer: short MBAP header", "상대: MBAP 머리가 짧다")
}

fn pdu_bound() -> Said {
    human!(
        "peer: Modbus TCP PDU outside 1..253 bytes",
        "상대: Modbus TCP PDU가 1..253바이트 밖이다"
    )
}

fn no_checksum() -> Said {
    human!(
        "peer: Modbus TCP has no checksum",
        "상대: Modbus TCP에는 체크섬이 없다"
    )
}

fn no_terminator() -> Said {
    human!("peer: missing terminator", "상대: terminator가 없다")
}

fn frame_bound() -> Said {
    human!("peer: reply frame bound", "상대: 답 프레임이 상한을 넘었다")
}

pub(super) fn can_identifier() -> Said {
    human!(
        "peer: invalid CAN identifier",
        "상대: CAN 식별자가 올바르지 않다"
    )
}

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
pub(super) fn transaction(bytes: &[u8], framing: &Framing) -> Result<Option<u16>, Said> {
    if framing.kind != FramingKind::ModbusTcp {
        return Ok(None);
    }
    match bytes {
        [high, low, ..] => Ok(Some(u16::from_be_bytes([*high, *low]))),
        _ => Err(short_mbap()),
    }
}

/// The PDU of a Modbus TCP frame whose header is the one the peer and the runner write:
/// protocol 0, the length of the unit and the PDU, the explicit vector unit.
fn mbap(bytes: &[u8]) -> Result<&[u8], Said> {
    let (header, pdu) = bytes.split_at_checked(MBAP_BYTES).ok_or_else(short_mbap)?;
    if header[2..4] != [0, 0] {
        return Err(human!(
            "peer: MBAP protocol identifier {} is not 0",
            "상대: MBAP 프로토콜 번호 {}가 0이 아니다",
            hex(&header[2..4])
        ));
    }
    let length = usize::from(u16::from_be_bytes([header[4], header[5]]));
    if length != pdu.len() + 1 {
        return Err(human!(
            "peer: MBAP length {length} differs from the unit and PDU bytes {}",
            "상대: MBAP 길이 {length}가 유닛과 PDU의 바이트 수 {}와 다르다",
            pdu.len() + 1
        ));
    }
    if header[6] != MODBUS_UNIT {
        return Err(human!(
            "peer: unit {} differs from the explicit vector unit {MODBUS_UNIT}",
            "상대: 유닛 {}가 벡터가 명시한 유닛 {MODBUS_UNIT}과 다르다",
            header[6]
        ));
    }
    if pdu.is_empty() || pdu.len() > MAX_PDU {
        return Err(pdu_bound());
    }
    Ok(pdu)
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn unhex(text: &str) -> Result<Vec<u8>, Said> {
    let digits: Vec<_> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if !digits.len().is_multiple_of(2) || digits.len() / 2 > MAX_BYTES {
        return Err(human!(
            "peer: invalid hex length",
            "상대: 16진 글의 길이가 올바르지 않다"
        ));
    }
    digits
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |byte: u8| {
                char::from(byte)
                    .to_digit(16)
                    .ok_or_else(|| human!("peer: invalid hex digit", "상대: 16진 숫자가 아니다"))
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
fn slcan_body(body: &[u8], framing: &Framing) -> Result<(), Said> {
    if framing.kind != FramingKind::Slcan {
        return Ok(());
    }
    let (width, limit) = match body.first() {
        Some(b't') => (3, 0x7ff),
        Some(b'T') => (8, 0x1fff_ffff),
        _ => return Ok(()),
    };
    let digits = body
        .get(1..=width)
        .ok_or_else(|| human!("peer: short CAN identifier", "상대: CAN 식별자가 짧다"))?;
    if !digits.iter().all(u8::is_ascii_hexdigit) {
        return Err(can_identifier());
    }
    let id = u32::from_str_radix(
        std::str::from_utf8(digits)
            .map_err(|_| human!("peer: CAN digits", "상대: CAN 숫자를 읽지 못했다"))?,
        16,
    )
    .map_err(|_| can_identifier())?;
    let count = body
        .get(width + 1)
        .copied()
        .filter(|b| (b'0'..=b'8').contains(b))
        .ok_or_else(|| human!("peer: invalid CAN DLC", "상대: CAN DLC가 올바르지 않다"))?
        - b'0';
    let data = &body[width + 2..];
    if id > limit || data.len() != usize::from(count) * 2 || !data.iter().all(u8::is_ascii_hexdigit)
    {
        return Err(human!(
            "peer: out-of-range or malformed CAN data frame",
            "상대: CAN 데이터 프레임이 범위 밖이거나 꼴이 틀렸다"
        ));
    }
    Ok(())
}

pub(super) fn unpack(bytes: &[u8], framing: &Framing) -> Result<String, Said> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(human!(
            "peer: empty or overlong frame",
            "상대: 프레임이 비었거나 너무 길다"
        ));
    }
    if !binary(framing) {
        let ending = framing
            .terminator
            .as_ref()
            .ok_or_else(no_terminator)?
            .value
            .as_bytes();
        if ending.is_empty() {
            return Err(human!(
                "peer: empty terminator",
                "상대: terminator가 비었다"
            ));
        }
        let body = bytes.strip_suffix(ending).ok_or_else(|| {
            human!(
                "peer: missing exact terminator",
                "상대: 정확한 terminator가 없다"
            )
        })?;
        if body.windows(ending.len()).any(|part| part == ending)
            || body.contains(&b'\r')
            || body.contains(&b'\n')
        {
            return Err(human!(
                "peer: extra line or embedded terminator",
                "상대: 줄이 더 있거나 terminator가 안에 들었다"
            ));
        }
        slcan_body(body, framing)?;
        return String::from_utf8(body.to_vec())
            .map_err(|_| human!("peer: non-UTF-8 line", "상대: 줄이 UTF-8이 아니다"));
    }
    if framing.kind == FramingKind::ModbusTcp {
        if framing.checksum.is_some() {
            return Err(no_checksum());
        }
        return Ok(hex(mbap(bytes)?));
    }
    let mut body = bytes;
    if let Some(kind) = kind(framing) {
        let count = if kind == Checksum::Crc16Modbus { 2 } else { 1 };
        let length = body
            .len()
            .checked_sub(count)
            .ok_or_else(|| human!("peer: short checksum", "상대: 체크섬이 짧다"))?;
        let (payload, trailer) = body.split_at(length);
        if checksum(payload, kind) != trailer {
            return Err(human!("peer: checksum differs", "상대: 체크섬이 다르다"));
        }
        body = payload;
    }
    if framing.kind == FramingKind::ModbusRtu {
        if body.first() != Some(&MODBUS_UNIT) {
            return Err(human!(
                "peer: unit differs from the explicit vector unit 1",
                "상대: 유닛이 벡터가 명시한 유닛 1과 다르다"
            ));
        }
        body = &body[1..];
    }
    if body.is_empty() {
        return Err(human!("peer: missing payload", "상대: 몸이 없다"));
    }
    Ok(hex(body))
}

/// The frame of `text` in `framing`. A Modbus TCP frame, and only it, takes the transaction
/// number of its MBAP header ([`numbered`]).
pub(super) fn pack(
    text: &str,
    framing: &Framing,
    transaction: Option<u16>,
) -> Result<Vec<u8>, Said> {
    if transaction.is_some() != (framing.kind == FramingKind::ModbusTcp) {
        return Err(human!(
            "peer: a Modbus TCP frame, and no other, takes a transaction number",
            "상대: 트랜잭션 번호는 Modbus TCP 프레임만 가진다"
        ));
    }
    if !binary(framing) {
        let ending = &framing.terminator.as_ref().ok_or_else(no_terminator)?.value;
        if ending.is_empty() || text.contains(ending) || text.contains(['\r', '\n']) {
            return Err(human!(
                "peer: invalid reply line",
                "상대: 답 줄이 올바르지 않다"
            ));
        }
        if framing.kind == FramingKind::Slcan && text.as_bytes() == [7] {
            return Ok(vec![7]);
        }
        slcan_body(text.as_bytes(), framing)?;
        let mut bytes = text.as_bytes().to_vec();
        bytes.extend_from_slice(ending.as_bytes());
        if bytes.len() > MAX_BYTES {
            return Err(frame_bound());
        }
        return Ok(bytes);
    }
    let mut body = unhex(text)?;
    if let Some(number) = transaction {
        if framing.checksum.is_some() {
            return Err(no_checksum());
        }
        if body.is_empty() || body.len() > MAX_PDU {
            return Err(pdu_bound());
        }
        let length = u16::try_from(body.len() + 1)
            .map_err(|_| human!("peer: MBAP length", "상대: MBAP 길이를 짓지 못했다"))?;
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
        return Err(frame_bound());
    }
    Ok(body)
}
