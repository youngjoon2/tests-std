//! The all-stop RSP session. ACK is transport evidence. Only a validated stop packet
//! changes the reported target state. A lost or invalid reply never triggers a retry.
use crate::{FrameError, MAX_PACKET_BYTES, decode_packet, encode_packet};
use hbs_transport::{Channel, TransportError};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// The RSP error reply: `E` and exactly two hexadecimal digits (`E NN`). A value reply of `m`
/// or `p` in upper-case hexadecimal may start with `E` too (`E5A0B1C2`) and is no error
/// (FR-FNB-18).
pub fn is_error_reply(body: &[u8]) -> bool {
    matches!(body, [b'E', high, low] if high.is_ascii_hexdigit() && low.is_ascii_hexdigit())
}

#[derive(Debug)]
pub enum Error {
    Transport(TransportError),
    Frame(FrameError),
    Received(Vec<u8>),
    Partial {
        bytes: Vec<u8>,
        cause: Box<Error>,
    },
    /// The stub refused the packet with `-` after it was written.
    Rejected(Vec<u8>),
    /// The stub answered the request with its error reply `E NN` (FR-FNB-17): the device
    /// received the request and refused it.
    Answered(Vec<u8>),
    /// The call was cancelled before any byte of the request was written (FR-FNB-17).
    CancelledUnsent,
    Unsupported,
    Unknown,
    Disconnected,
    Width,
    Address,
    State,
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Halted,
    RunningUnconfirmed,
    Disconnected,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stopped {
    Signal(u8),
    Exited(u8),
    Terminated(u8),
}
pub struct Session {
    channel: Box<dyn Channel>,
    state: State,
    desynchronized: bool,
    peer_closed: bool,
    cancel: Option<Arc<AtomicBool>>,
    halts: u64,
    detaches: u64,
    stop_features: Option<StopFeatures>,
    last_stop: Option<Vec<u8>>,
    /// The response association was lost on a query (`?`, `m`, `p`, `qSupported`) written
    /// while the last confirmed state was halted (`hbs_driver_gdb.md`, "the disconnect after a
    /// lost association"): the stub handles packets in order and the query changes no target
    /// state, so a detach written after it is handled on a halted target.
    lost_query_while_halted: bool,
}
#[derive(Default)]
struct StopFeatures {
    software: bool,
    hardware: bool,
}
impl Session {
    pub fn new(channel: Box<dyn Channel>) -> Self {
        Self {
            channel,
            state: State::Unknown,
            desynchronized: false,
            peer_closed: false,
            cancel: None,
            halts: 0,
            detaches: 0,
            stop_features: None,
            last_stop: None,
            lost_query_while_halted: false,
        }
    }
    pub fn state(&self) -> State {
        if self.peer_closed {
            return State::Disconnected;
        }
        self.state
    }
    pub fn cancellation(&mut self, flag: Option<Arc<AtomicBool>>) {
        self.cancel = flag;
    }
    pub fn issued_halts(&self) -> u64 {
        self.halts
    }
    pub fn issued_detaches(&self) -> u64 {
        self.detaches
    }
    fn cancelled(&self) -> bool {
        self.cancel
            .as_ref()
            .is_some_and(|c| c.load(Ordering::Acquire))
    }
    fn transport(&mut self, error: TransportError) -> Error {
        if error.kind == hbs_transport::TransportErrorKind::Closed {
            self.peer_closed = true;
        }
        Error::Transport(error)
    }
    fn byte(&mut self, deadline: Instant) -> Result<u8, Error> {
        let mut bytes = [0; 1];
        loop {
            if self.cancelled() {
                return Err(Error::Cancelled);
            }
            let slice = if self.cancel.is_some() {
                deadline.min(Instant::now() + Duration::from_millis(20))
            } else {
                deadline
            };
            match self.channel.read_exact(&mut bytes, slice) {
                Ok(()) => return Ok(bytes[0]),
                Err(e)
                    if e.kind == hbs_transport::TransportErrorKind::Timeout
                        && e.transferred == 0
                        && Instant::now() < deadline => {}
                Err(e) => return Err(self.transport(e)),
            }
        }
    }
    fn raw_write(&mut self, bytes: &[u8], end: Instant) -> Result<(), Error> {
        if self.peer_closed {
            return Err(Error::Disconnected);
        }
        if self.cancelled() {
            return Err(Error::CancelledUnsent);
        }
        if self.desynchronized {
            return Err(Error::Unknown);
        }
        if let Err(error) = self.channel.write_all(bytes, end) {
            self.state = State::Unknown;
            self.desynchronized = true;
            return Err(self.transport(error));
        }
        if bytes == [3] {
            self.halts = self.halts.saturating_add(1);
        }
        if bytes == b"$D#44" {
            self.detaches = self.detaches.saturating_add(1);
        }
        Ok(())
    }
    fn ack(&mut self, body: &[u8], end: Instant) -> Result<(), Error> {
        let frame = encode_packet(body).map_err(Error::Frame)?;
        self.raw_write(&frame, end)?;
        match self.byte(end) {
            Ok(b'+') => Ok(()),
            Ok(b'-') => Err(Error::Rejected(vec![b'-'])),
            other => {
                self.desynchronized = true;
                self.state = State::Unknown;
                Err(match other {
                    Ok(byte) => Error::Received(vec![byte]),
                    Err(e) => e,
                })
            }
        }
    }
    fn next_packet(&mut self, end: Instant) -> Result<Vec<u8>, Error> {
        let first = self.byte(end)?;
        self.packet_after(first, end)
    }
    fn packet_after(&mut self, first: u8, end: Instant) -> Result<Vec<u8>, Error> {
        let mut frame = vec![first];
        if frame[0] != b'$' {
            return Err(Error::Received(frame));
        }
        loop {
            let b = match self.byte(end) {
                Ok(b) => b,
                Err(cause) => {
                    self.desynchronized = true;
                    return Err(Error::Partial {
                        bytes: frame,
                        cause: Box::new(cause),
                    });
                }
            };
            frame.push(b);
            if b == b'#' {
                break;
            }
            if frame.len() > MAX_PACKET_BYTES + 1 {
                return Err(Error::Partial {
                    bytes: frame,
                    cause: Box::new(Error::Frame(FrameError::TooLarge)),
                });
            }
        }
        for _ in 0..2 {
            match self.byte(end) {
                Ok(b) => frame.push(b),
                Err(e) => {
                    self.desynchronized = true;
                    return Err(Error::Partial {
                        bytes: frame,
                        cause: Box::new(e),
                    });
                }
            }
        }
        let data = decode_packet(&frame).map_err(|_| Error::Received(frame))?;
        self.raw_write(b"+", end)?;
        Ok(data)
    }
    fn response(&mut self, end: Instant) -> Result<Vec<u8>, Error> {
        let body = match self.next_packet(end) {
            Ok(b) => b,
            Err(e)
                if !self.desynchronized
                    && self.state == State::RunningUnconfirmed
                    && matches!(
                        &e,
                        Error::Cancelled
                            | Error::Transport(TransportError {
                                kind: hbs_transport::TransportErrorKind::Timeout,
                                ..
                            })
                    ) =>
            {
                return Err(e);
            }
            Err(e) => {
                self.desynchronized = true;
                self.state = State::Unknown;
                return Err(e);
            }
        };
        if body.is_empty() {
            return Err(Error::Unsupported);
        }
        if is_error_reply(&body) {
            return Err(Error::Answered(body));
        }
        Ok(body)
    }
    fn ask(&mut self, body: &[u8], end: Instant) -> Result<Vec<u8>, Error> {
        if self.state == State::RunningUnconfirmed {
            return Err(Error::State);
        }
        self.ack(body, end)?;
        self.response(end)
    }
    /// A query that changes no target state (`?`, `m`, `p`, `qSupported`). When it loses the
    /// response association, the session remembers whether the state confirmed before it was
    /// halted (the only input of [`Session::safe_detach`] after a loss).
    fn query(&mut self, body: &[u8], end: Instant) -> Result<Vec<u8>, Error> {
        let halted = self.state == State::Halted;
        let synchronized = !self.desynchronized;
        let result = self.ask(body, end);
        if synchronized && self.desynchronized {
            self.lost_query_while_halted = halted;
        }
        result
    }
    fn observe_stop(&mut self, body: Vec<u8>) -> Result<Stopped, Error> {
        let Some(result) = stop_reply(&body) else {
            self.desynchronized |= self.state == State::RunningUnconfirmed;
            self.state = State::Unknown;
            self.last_stop = None;
            return Err(Error::Received(body));
        };
        self.state = match result {
            Stopped::Signal(_) => State::Halted,
            _ => State::Disconnected,
        };
        self.last_stop = Some(body);
        Ok(result)
    }
    /// Only a numbered register actually expedited in a T stop reply can name the PC.
    pub fn stop_register(&self, number: u16, width: u8, big: bool) -> Option<u64> {
        let fields = self.last_stop.as_deref()?.strip_prefix(b"T")?.get(2..)?;
        let mut found = None;
        for field in fields.split(|b| *b == b';') {
            let Some(mark) = field.iter().position(|b| *b == b':') else {
                continue;
            };
            let key = &field[..mark];
            let value = &field[mark + 1..];
            if !key.is_empty()
                && key.iter().all(u8::is_ascii_hexdigit)
                && u16::from_str_radix(std::str::from_utf8(key).ok()?, 16).ok() == Some(number)
            {
                if found.is_some() {
                    return None;
                }
                found = Some(integer(value, usize::from(width), big)?);
            }
        }
        found
    }
    pub fn negotiate_stop_reasons(&mut self, end: Instant) -> Result<(), Error> {
        if self.stop_features.is_some() {
            return Ok(());
        }
        let features = match self.query(b"qSupported:swbreak+;hwbreak+", end) {
            Ok(body) => {
                let mut support = StopFeatures::default();
                for feature in body.split(|b| *b == b';') {
                    match feature {
                        b"swbreak+" => support.software = true,
                        b"hwbreak+" => support.hardware = true,
                        _ => {}
                    }
                }
                support
            }
            Err(Error::Unsupported) => StopFeatures::default(),
            Err(error) => return Err(error),
        };
        self.stop_features = Some(features);
        Ok(())
    }
    pub fn stopped_at_breakpoint(&self) -> bool {
        let Some(support) = &self.stop_features else {
            return false;
        };
        self.last_stop
            .as_deref()
            .and_then(|b| b.strip_prefix(b"T"))
            .and_then(|b| b.get(2..))
            .is_some_and(|fields| {
                fields.split(|b| *b == b';').any(|f| {
                    (f == b"swbreak:" && support.software) || (f == b"hwbreak:" && support.hardware)
                })
            })
    }
    pub fn query_stop(&mut self, end: Instant) -> Result<Stopped, Error> {
        let body = self.query(b"?", end)?;
        self.observe_stop(body)
    }
    pub fn resume(&mut self, single_step: bool, end: Instant) -> Result<(), Error> {
        if self.state != State::Halted {
            return Err(Error::State);
        }
        self.ack(if single_step { b"s" } else { b"c" }, end)?;
        self.state = State::RunningUnconfirmed;
        Ok(())
    }
    pub fn wait_for_stop(&mut self, end: Instant) -> Result<Stopped, Error> {
        if self.state != State::RunningUnconfirmed {
            return self.query_stop(end);
        }
        loop {
            let body = self.response(end)?;
            if !console_output(&body) {
                return self.observe_stop(body);
            }
        }
    }
    pub fn interrupt(&mut self, end: Instant) -> Result<Stopped, Error> {
        if self.state == State::RunningUnconfirmed {
            self.raw_write(&[3], end)?;
            self.wait_for_stop(end)
        } else {
            self.query_stop(end)
        }
    }
    pub fn poll_stop(&mut self, end: Instant) -> Result<Option<Stopped>, Error> {
        if self.desynchronized {
            return Err(Error::Unknown);
        }
        if self.state != State::RunningUnconfirmed {
            return self.query_stop(end).map(Some);
        }
        let mut one = [0; 1];
        if self
            .channel
            .read_available(&mut one, end)
            .map_err(|e| self.transport(e))?
            == 0
        {
            return Ok(None);
        }
        let body = self.packet_after(one[0], end).inspect_err(|_| {
            self.desynchronized = true;
            self.state = State::Unknown;
        })?;
        if console_output(&body) {
            return Ok(None);
        }
        self.observe_stop(body).map(Some)
    }
    pub fn halt(&mut self, end: Instant) -> Result<Stopped, Error> {
        if self.peer_closed {
            return Err(Error::Disconnected);
        }
        if self.desynchronized {
            // A pending or truncated reply cannot confirm this safety action. The
            // all-stop interrupt is out of band and never consumes or replays that reply.
            self.channel
                .write_all(&[3], end)
                .map_err(Error::Transport)?;
            self.halts = self.halts.saturating_add(1);
            self.state = State::Unknown;
            return Err(Error::Unknown);
        }
        if self.state == State::Halted {
            return self.query_stop(end);
        }
        self.raw_write(&[3], end)?;
        if self.state == State::RunningUnconfirmed {
            return self.wait_for_stop(end);
        }
        let body = self.response(end)?;
        self.observe_stop(body)
    }
    pub fn close(&mut self) -> Result<(), Error> {
        self.channel.close().map_err(Error::Transport)?;
        self.state = State::Disconnected;
        Ok(())
    }
    /// The `disconnect` safety item (`hbs_driver_gdb.md`, "the disconnect after a lost
    /// association"). A session whose response association was lost on a query written while
    /// the confirmed state was halted still writes `$D#44`: it waits for no answer, since none
    /// can be associated, and the item is commanded with the reason `Unknown`. Any other lost
    /// association writes nothing (a detach only after a confirmed stop); a synchronized
    /// session detaches as the verb does.
    pub fn safe_detach(&mut self, end: Instant) -> Result<(), Error> {
        if !self.desynchronized {
            return self.detach(end);
        }
        if self.peer_closed {
            return Err(Error::Disconnected);
        }
        if !self.lost_query_while_halted {
            return Err(Error::Unknown);
        }
        let frame = encode_packet(b"D").map_err(Error::Frame)?;
        if let Err(error) = self.channel.write_all(&frame, end) {
            return Err(self.transport(error));
        }
        self.detaches = self.detaches.saturating_add(1);
        self.state = State::Unknown;
        Err(Error::Unknown)
    }
    pub fn detach(&mut self, end: Instant) -> Result<(), Error> {
        if self.state == State::RunningUnconfirmed {
            self.interrupt(end)?;
        }
        let got = self.ask(b"D", end)?;
        if got != b"OK" {
            return Err(Error::Received(got));
        }
        self.state = State::Disconnected;
        Ok(())
    }
    /// Write one bounded scalar for a prevalidated device data location.
    pub fn write_scalar(
        &mut self,
        location: crate::layout::WritableScalar,
        word: u64,
        end: Instant,
    ) -> Result<(), Error> {
        let (query, width, big) = match location.kind() {
            crate::layout::Scalar::Data {
                address,
                width,
                big,
            } => {
                if address
                    .checked_add(u64::from(width).saturating_sub(1))
                    .is_none()
                {
                    return Err(Error::Address);
                }
                (format!("M{address:x},{width:x}:"), width, big)
            }
            crate::layout::Scalar::Register { number, width, big } => {
                (format!("P{number:x}="), width, big)
            }
        };
        if !matches!(width, 1 | 2 | 4 | 8) || word > u64::MAX >> (64 - u32::from(width) * 8) {
            return Err(Error::Width);
        }
        let encoded = if big {
            hex(&word.to_be_bytes()[8 - usize::from(width)..])
        } else {
            hex(&word.to_le_bytes()[..usize::from(width)])
        };
        self.accepted((query + &encoded).as_bytes(), end)
    }
    fn accepted(&mut self, query: &[u8], end: Instant) -> Result<(), Error> {
        if self.state != State::Halted {
            return Err(Error::State);
        }
        let reply = self.ask(query, end)?;
        if reply == b"OK" {
            Ok(())
        } else {
            Err(Error::Received(reply))
        }
    }
    /// A hardware or software breakpoint with the kind the selected target declared.
    pub fn breakpoint(
        &mut self,
        add: bool,
        hardware: bool,
        address: u64,
        kind: u8,
        end: Instant,
    ) -> Result<(), Error> {
        if kind == 0 || address.checked_add(u64::from(kind) - 1).is_none() {
            return Err(Error::Address);
        }
        let operation = if add { 'Z' } else { 'z' };
        let mechanism = u8::from(hardware);
        self.accepted(
            format!("{operation}{mechanism},{address:x},{kind:x}").as_bytes(),
            end,
        )
    }
    pub fn read_register(
        &mut self,
        number: u16,
        width: u8,
        big: bool,
        end: Instant,
    ) -> Result<u64, Error> {
        if !matches!(width, 1 | 2 | 4 | 8) {
            return Err(Error::Width);
        }
        if self.state != State::Halted {
            return Err(Error::State);
        }
        let got = self.query(format!("p{number:x}").as_bytes(), end)?;
        integer(&got, usize::from(width), big).ok_or(Error::Received(got))
    }
    /// Only fixed target reset commands selected by an explicit driver declaration.
    pub fn reset(&mut self, mode: Reset, end: Instant) -> Result<Vec<Vec<u8>>, Error> {
        let command = match mode {
            Reset::TargetHalt => b"reset".as_slice(),
            Reset::OpenOcdRun => b"reset run",
            Reset::Halt => b"reset halt",
            Reset::PyOcdRun => b"reset",
        };
        if self.state == State::RunningUnconfirmed {
            return Err(Error::State);
        }
        let query = format!("qRcmd,{}", hex(command));
        self.ack(query.as_bytes(), end)?;
        self.state = State::Unknown;
        let mut count = 0;
        let mut output = Vec::new();
        loop {
            let reply = self.response(end)?;
            if reply == b"OK" {
                break;
            }
            if let Some(raw) = reply.strip_prefix(b"O")
                && !raw.is_empty()
                && raw.len().is_multiple_of(2)
                && raw.iter().all(u8::is_ascii_hexdigit)
            {
                count += raw.len() / 2;
                if count <= MAX_PACKET_BYTES && output.len() < 256 {
                    let text = raw
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|hex| pair(hex))
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| Error::Received(reply.clone()))?;
                    output.push(text);
                    continue;
                }
            }
            return Err(Error::Received(reply));
        }
        if matches!(mode, Reset::OpenOcdRun | Reset::PyOcdRun) {
            self.state = State::RunningUnconfirmed;
        }
        Ok(output)
    }
    pub fn read_integer(
        &mut self,
        address: u64,
        width: usize,
        big: bool,
        end: Instant,
    ) -> Result<u64, Error> {
        if !matches!(width, 1 | 2 | 4 | 8) {
            return Err(Error::Width);
        }
        if address.checked_add(width as u64 - 1).is_none() {
            return Err(Error::Address);
        }
        if self.state != State::Halted {
            return Err(Error::State);
        }
        let got = self.query(format!("m{address:x},{width:x}").as_bytes(), end)?;
        let word = integer(&got, width, big).ok_or(Error::Received(got))?;
        Ok(word)
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Reset {
    TargetHalt,
    OpenOcdRun,
    Halt,
    PyOcdRun,
}
fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        text.push(HEX[usize::from(b >> 4)] as char);
        text.push(HEX[usize::from(b & 15)] as char);
    }
    text
}
fn digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}
fn pair(s: &[u8]) -> Option<u8> {
    let [a, b] = s else { return None };
    Some(digit(*a)? * 16 + digit(*b)?)
}
fn console_output(body: &[u8]) -> bool {
    body.strip_prefix(b"O")
        .is_some_and(|hex| hex.len().is_multiple_of(2) && hex.iter().all(u8::is_ascii_hexdigit))
}
fn stop_reply(payload: &[u8]) -> Option<Stopped> {
    let (&kind, tail) = payload.split_first()?;
    let code = pair(tail.get(..2)?)?;
    match kind {
        b'S' if tail.len() == 2 => Some(Stopped::Signal(code)),
        b'T' if tail.len() == 2
            || (tail.ends_with(b";")
                && tail[2..tail.len() - 1]
                    .split(|b| *b == b';')
                    .all(|field| field.iter().position(|b| *b == b':').is_some_and(|n| n > 0))) =>
        {
            Some(Stopped::Signal(code))
        }
        b'W' if tail.len() == 2 => Some(Stopped::Exited(code)),
        b'X' if tail.len() == 2 => Some(Stopped::Terminated(code)),
        _ => None,
    }
}
fn integer(bytes: &[u8], width: usize, big: bool) -> Option<u64> {
    if bytes.len() != width.checked_mul(2)? {
        return None;
    }
    let mut value = 0u64;
    for (i, hex) in bytes.as_chunks::<2>().0.iter().enumerate() {
        let shift = if big { width - i - 1 } else { i };
        value |= u64::from(pair(hex)?) << (shift * 8);
    }
    Some(value)
}
#[cfg(test)]
mod tests {
    use super::*;

    /// FR-FNB-18: an upper-case value reply that starts with `E` is a value; only `E NN` is the
    /// stub's error reply. Before the fix every reply that started with `E` was an error.
    #[test]
    fn only_e_and_two_hex_digits_is_an_error_reply() {
        use std::time::Duration;
        for (body, error) in [
            (b"E01".as_slice(), true),
            (b"Eff", true),
            (b"E5A0B1C2", false),
            (b"E5", false),
            (b"EXX", false),
            (b"e01", false),
        ] {
            assert_eq!(is_error_reply(body), error, "{body:?}");
        }
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        let mut session = Session::new(Box::new(channel));
        peer.write_all(b"+$S05#b8+$E5A0B1C2#d3+$E01#a6", end)
            .unwrap();
        assert_eq!(session.query_stop(end).unwrap(), Stopped::Signal(5));
        assert_eq!(
            session.read_integer(0x2000, 4, true, end).unwrap(),
            0xE5A0_B1C2
        );
        assert!(matches!(
            session.read_integer(0x2000, 1, true, end),
            Err(Error::Answered(body)) if body == b"E01"
        ));
    }

    /// FR-FNB-17: a call cancelled before its request is written is unsent and writes no byte.
    /// Before the fix it was `Cancelled`, which the backend reports as an unknown outcome.
    #[test]
    fn a_cancel_before_the_write_sends_nothing_and_is_unsent() {
        use std::time::Duration;
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        let mut session = Session::new(Box::new(channel));
        session.cancellation(Some(Arc::new(AtomicBool::new(true))));
        assert!(matches!(
            session.query_stop(end),
            Err(Error::CancelledUnsent)
        ));
        let mut bytes = [0; 8];
        assert_eq!(peer.read_available(&mut bytes, end).unwrap(), 0);
    }
    #[test]
    fn stop_status_requires_an_entire_reply_and_memory_uses_target_byte_order() {
        assert_eq!(stop_reply(b"S05"), Some(Stopped::Signal(5)));
        assert_eq!(stop_reply(b"T05thread:1;"), Some(Stopped::Signal(5)));
        assert_eq!(stop_reply(b"W00"), Some(Stopped::Exited(0)));
        for wrong in [b"OK".as_slice(), b"S05?", b"T05thread", b"Szz", b"T05;"] {
            assert_eq!(stop_reply(wrong), None);
        }
        assert_eq!(integer(b"10325476", 4, false), Some(0x76543210));
        assert_eq!(integer(b"10325476", 4, true), Some(0x10325476));
        assert_eq!(integer(b"123", 2, true), None);
        assert_eq!(integer(b"xx", 1, true), None);
    }
    #[test]
    fn hand_packets_distinguish_acknowledgment_from_a_stop() {
        use std::time::Duration;
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        let mut session = Session::new(Box::new(channel));
        peer.write_all(b"+$S05#b8+$1032#c6+$T02#b6", end).unwrap();
        assert_eq!(session.query_stop(end).unwrap(), Stopped::Signal(5));
        assert_eq!(session.read_integer(0x2000, 2, false, end).unwrap(), 0x3210);
        session.resume(false, end).unwrap();
        assert_eq!(session.state(), State::RunningUnconfirmed);
        // A running target is interrupted by the single out-of-band byte before
        // the following stop reply. There is no ACK for that byte.
        assert_eq!(session.interrupt(end).unwrap(), Stopped::Signal(2));
        assert_eq!(session.state(), State::Halted);
        let mut check = [0; 128];
        let n = peer.read_available(&mut check, end).unwrap();
        assert_eq!(&check[..n], b"$?#3f+$m2000,2#8d+$c#63\x03+");
    }
    #[test]
    fn invalid_checksum_preserves_raw_evidence_and_no_new_query_is_written() {
        use std::time::Duration;
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        let mut session = Session::new(Box::new(channel));
        peer.write_all(b"+$S05#00", end).unwrap();
        assert!(matches!(session.query_stop(end),Err(Error::Received(raw)) if raw==b"$S05#00"));
        assert!(matches!(session.query_stop(end), Err(Error::Unknown)));
        let mut bytes = [0; 32];
        let n = peer.read_available(&mut bytes, end).unwrap();
        assert_eq!(&bytes[..n], b"$?#3f");
    }
    #[test]
    fn a_closed_peer_preserves_the_incomplete_stop_reply_as_received() {
        use std::time::Duration;
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        peer.write_all(b"+$T05thr", end).unwrap();
        // Complete the request before closing the peer so its read-side half is observable.
        let ready = std::thread::spawn(move || {
            let mut request = [0; 5];
            peer.read_exact(&mut request, end).unwrap();
            assert_eq!(&request, b"$?#3f");
            peer.close().unwrap();
        });
        let mut session = Session::new(Box::new(channel));
        assert!(
            matches!(session.query_stop(end),Err(Error::Partial{bytes,..}) if bytes==b"$T05thr")
        );
        ready.join().unwrap();
    }
    #[test]
    fn declared_data_registers_and_breakpoint_use_target_width_and_one_acknowledged_exchange() {
        let target = crate::layout::Layout::read(include_bytes!(
            "../../../fixtures/s5/debugger/target-layout.toml"
        ))
        .unwrap();
        let end = Instant::now() + Duration::from_secs(3);
        let (channel, mut peer) = hbs_transport::memory::pair();
        let mut s = Session::new(Box::new(channel));
        peer.write_all(
            b"+$hwbreak+;swbreak+#64+$T05hwbreak:;07:34120000;#78+$1234#ca+$OK#9a+$OK#9a+$OK#9a+$OK#9a",
            end,
        )
        .unwrap();
        s.negotiate_stop_reasons(end).unwrap();
        s.negotiate_stop_reasons(end).unwrap();
        s.query_stop(end).unwrap();
        assert!(s.stopped_at_breakpoint());
        assert_eq!(s.stop_register(7, 4, false), Some(0x1234));
        assert_eq!(s.read_register(2, 2, true, end).unwrap(), 0x1234);
        s.write_scalar(target.register_word("counter", true).unwrap(), 0x3412, end)
            .unwrap();
        s.write_scalar(target.data_word(4096, 2, false).unwrap(), 0x1234, end)
            .unwrap();
        s.breakpoint(true, true, 0x1000, 2, end).unwrap();
        s.breakpoint(false, true, 0x1000, 2, end).unwrap();
        let mut bytes = [0; 192];
        let n = peer.read_available(&mut bytes, end).unwrap();
        assert_eq!(
            &bytes[..n],
            b"$qSupported:swbreak+;hwbreak+#d5+$?#3f+$p2#a2+$P2=3412#89+$M1000,2:3412#70+$Z1,1000,2#d6+$z1,1000,2#f6+"
        );
    }
    #[test]
    fn a_stop_extension_requires_agreement_for_that_exact_kind() {
        for response in [b"+$#00".as_slice(), b"+$swbreak+#1a"] {
            let (channel, mut peer) = hbs_transport::memory::pair();
            let mut session = Session::new(Box::new(channel));
            let end = Instant::now() + Duration::from_secs(3);
            peer.write_all(response, end).unwrap();
            session.negotiate_stop_reasons(end).unwrap();
            peer.write_all(b"+$T05hwbreak:;07:34120000;#78", end)
                .unwrap();
            session.query_stop(end).unwrap();
            assert!(!session.stopped_at_breakpoint());
            assert_eq!(session.stop_register(7, 4, false), Some(0x1234));
        }
    }
    #[test]
    fn an_ack_without_the_write_result_never_replays_memory_register_or_breakpoint() {
        let target = crate::layout::Layout::read(include_bytes!(
            "../../../fixtures/s5/debugger/target-layout.toml"
        ))
        .unwrap();
        for request in [
            b"$M1000,2:3412#70".as_slice(),
            b"$P2=3412#89",
            b"$Z1,1000,2#d6",
        ] {
            let (channel, mut peer) = hbs_transport::memory::pair();
            let mut session = Session::new(Box::new(channel));
            let end = Instant::now() + Duration::from_secs(3);
            peer.write_all(b"+$S05#b8+", end).unwrap();
            session.query_stop(end).unwrap();
            let reply_deadline = Instant::now() + Duration::from_millis(50);
            let result = match request[1] {
                b'M' => session.write_scalar(
                    target.data_word(4096, 2, false).unwrap(),
                    0x1234,
                    reply_deadline,
                ),
                b'P' => session.write_scalar(
                    target.register_word("counter", true).unwrap(),
                    0x3412,
                    reply_deadline,
                ),
                _ => session.breakpoint(true, true, 0x1000, 2, reply_deadline),
            };
            assert!(matches!(
                result,
                Err(Error::Transport(TransportError {
                    kind: hbs_transport::TransportErrorKind::Timeout,
                    ..
                }))
            ));
            assert_eq!(session.state(), State::Unknown);
            assert!(matches!(session.query_stop(end), Err(Error::Unknown)));
            let mut journal = [0; 128];
            let n = peer.read_available(&mut journal, end).unwrap();
            assert_eq!(&journal[..n], [b"$?#3f+".as_slice(), request].concat());
        }
    }
    /// The disconnect safety item after a lost association (`hbs_driver_gdb.md`, contract change
    /// REV-DBG-C): a query lost while halted still detaches, a lost write or a query lost on an
    /// unconfirmed target does not. Catches a session that never detaches after a loss (the
    /// blocked EOF of `disconnect` could not pass), detaches after any loss (a detach without a
    /// confirmed stop), waits for an answer it cannot associate, or reports the detach as
    /// confirmed.
    #[test]
    fn the_safe_detach_after_a_lost_query_runs_only_from_a_confirmed_halt() {
        let target = crate::layout::Layout::read(include_bytes!(
            "../../../fixtures/s5/debugger/target-layout.toml"
        ))
        .unwrap();
        for case in ["query halted", "write halted", "query unconfirmed"] {
            let (channel, mut peer) = hbs_transport::memory::pair();
            let end = Instant::now() + Duration::from_secs(3);
            let mut session = Session::new(Box::new(channel));
            let lost = Instant::now() + Duration::from_millis(50);
            let mut expected = Vec::new();
            if case != "query unconfirmed" {
                peer.write_all(b"+$S05#b8", end).unwrap();
                session.query_stop(end).unwrap();
                expected.extend_from_slice(b"$?#3f+");
            }
            // The stub acknowledges the request and its answer is lost.
            peer.write_all(b"+", end).unwrap();
            if case == "write halted" {
                assert!(
                    session
                        .write_scalar(target.data_word(4096, 2, false).unwrap(), 0x1234, lost)
                        .is_err()
                );
                expected.extend_from_slice(b"$M1000,2:3412#70");
            } else {
                assert!(session.query_stop(lost).is_err());
                expected.extend_from_slice(b"$?#3f");
            }
            let detaches = session.issued_detaches();
            assert!(
                matches!(session.safe_detach(end), Err(Error::Unknown)),
                "{case}"
            );
            if case == "query halted" {
                expected.extend_from_slice(b"$D#44");
                assert_eq!(session.issued_detaches(), detaches + 1, "{case}");
            } else {
                assert_eq!(session.issued_detaches(), detaches, "{case}");
            }
            let mut journal = [0; 64];
            let n = peer.read_available(&mut journal, end).unwrap();
            assert_eq!(&journal[..n], expected.as_slice(), "{case}");
        }
    }
    /// The disconnect safety item after the association is lost while the target runs (review
    /// F3 of REV-DBG-N): after `c`, a stop reply cut short loses the association with no
    /// confirmed stop, so `safe_detach` writes nothing. Catches a session that detaches from a
    /// target it never saw stop (the flag taken from the state before `c`, or set by any loss).
    #[test]
    fn the_safe_detach_after_a_loss_while_running_writes_nothing() {
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        let mut session = Session::new(Box::new(channel));
        peer.write_all(b"+$S05#b8+", end).unwrap();
        session.query_stop(end).unwrap();
        session.resume(false, end).unwrap();
        assert_eq!(session.state(), State::RunningUnconfirmed);
        // The stop reply `$T02#b6` cut before its checksum.
        peer.write_all(b"$T02#b", end).unwrap();
        let lost = Instant::now() + Duration::from_millis(50);
        assert!(matches!(
            session.wait_for_stop(lost),
            Err(Error::Partial { .. })
        ));
        let detaches = session.issued_detaches();
        assert!(matches!(session.safe_detach(end), Err(Error::Unknown)));
        assert_eq!(session.issued_detaches(), detaches);
        let mut journal = [0; 64];
        let n = peer.read_available(&mut journal, end).unwrap();
        assert_eq!(&journal[..n], b"$?#3f+$c#63");
    }
    #[test]
    fn a_reset_console_packet_is_diagnostic_and_the_result_does_not_confirm_target_state() {
        let (channel, mut peer) = hbs_transport::memory::pair();
        let end = Instant::now() + Duration::from_secs(3);
        let mut s = Session::new(Box::new(channel));
        peer.write_all(b"+$O4f4b#7f$OK#9a+$S05#b8", end).unwrap();
        assert_eq!(s.reset(Reset::Halt, end).unwrap(), vec![b"OK".to_vec()]);
        assert_eq!(s.state(), State::Unknown);
        assert_eq!(s.query_stop(end).unwrap(), Stopped::Signal(5));
        let mut raw = [0; 128];
        let n = peer.read_available(&mut raw, end).unwrap();
        assert_eq!(&raw[..n], b"$qRcmd,72657365742068616c74#72++$?#3f+");
    }
}
