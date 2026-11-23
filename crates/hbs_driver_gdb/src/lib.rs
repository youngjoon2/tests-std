//! Bounded GDB Remote Serial Protocol framing. Payloads are independent of the
//! TCP transport. The checksum covers transmitted bytes, including escaping.
pub use hbs_files::debugger_layout as layout;
pub mod session;
pub const MAX_PACKET_BYTES: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameError {
    TooLarge,
    Incomplete,
    InvalidChecksum,
    UnexpectedByte(u8),
    UnsupportedRunLength,
}

/// Encode one request. The caller handles acknowledgments and deadlines.
pub fn encode_packet(payload: &[u8]) -> Result<Vec<u8>, FrameError> {
    if payload.len() > MAX_PACKET_BYTES {
        return Err(FrameError::TooLarge);
    }
    let mut frame = vec![b'$'];
    for &byte in payload {
        if matches!(byte, b'$' | b'#' | b'}' | b'*') {
            frame.extend_from_slice(&[b'}', byte ^ 0x20]);
        } else {
            frame.push(byte);
        }
        if frame.len() - 1 > MAX_PACKET_BYTES {
            return Err(FrameError::TooLarge);
        }
    }
    let sum = checksum(&frame[1..]);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    frame.extend_from_slice(&[b'#', HEX[usize::from(sum >> 4)], HEX[usize::from(sum & 15)]]);
    Ok(frame)
}
fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().copied().fold(0u8, u8::wrapping_add)
}

pub fn decode_packet(bytes: &[u8]) -> Result<Vec<u8>, FrameError> {
    if bytes.first() != Some(&b'$') {
        return Err(FrameError::Incomplete);
    }
    if bytes.len() > MAX_PACKET_BYTES + 4 {
        return Err(FrameError::TooLarge);
    }
    let Some(end) = bytes.iter().position(|b| *b == b'#') else {
        return Err(FrameError::Incomplete);
    };
    if end - 1 > MAX_PACKET_BYTES {
        return Err(FrameError::TooLarge);
    }
    let [hi, lo] = bytes[end + 1..] else {
        return Err(FrameError::InvalidChecksum);
    };
    let digit = |b: u8| {
        char::from(b)
            .to_digit(16)
            .map(|n| n as u8)
            .ok_or(FrameError::InvalidChecksum)
    };
    if checksum(&bytes[1..end]) != ((digit(hi)? << 4) | digit(lo)?) {
        return Err(FrameError::InvalidChecksum);
    }
    let mut payload = Vec::new();
    let mut wire = bytes[1..end].iter().copied();
    while let Some(b) = wire.next() {
        match b {
            b'}' => payload.push(wire.next().ok_or(FrameError::Incomplete)? ^ 0x20),
            b'*' => return Err(FrameError::UnsupportedRunLength),
            b'$' => return Err(FrameError::UnexpectedByte(b)),
            _ => payload.push(b),
        }
    }
    Ok(payload)
}
