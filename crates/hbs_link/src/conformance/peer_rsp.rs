//! The RSP virtual target of the conformance peer (contract change REV-DBG-C, ADR 0068;
//! `conformance.md`, "RSP virtual target"). It answers the GDB Remote Serial Protocol from the
//! pack's `[virtual_target]` alone. Its framing, checksums, escapes, acknowledgments and state
//! are its own computation from the public specification (the GDB manual, appendix "Remote
//! Protocol"): it calls no codec of the driver (`hbs_driver_gdb`) and no target layout reader
//! (`hbs_files::debugger_layout`), and it runs no code (L-CONF-RSP-RUN).
use hbs_bench::descriptor::rsp::{BreakpointKind, ResetServer, VirtualTarget as Declared};

/// At most this many bytes in the body of a received packet.
pub(super) const MAX_BODY: usize = 4096;
/// At most this many bytes an `m` or `M` packet names.
pub(super) const MAX_TRANSFER: u64 = 2048;
/// At most this many inserted breakpoints.
pub(super) const MAX_BREAKPOINTS: usize = 64;
/// At most this many notes of packets outside the list in one vector.
pub(super) const MAX_NOTES: usize = 64;
/// The signal of a stop after an attach, a step or a reset (the virtual target's choice).
const SIGNAL_STOP: u8 = 0x05;
/// The signal of a stop by an interrupt (the virtual target's choice).
const SIGNAL_INTERRUPT: u8 = 0x02;
/// The text of the console output packet of [`VirtualTarget::console`] (the target's choice).
const CONSOLE: &[u8] = b"hbs conformance\n";

/// The run state of the virtual target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RunState {
    Halted,
    Running,
    Detached,
}

impl RunState {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Halted => "halted",
            Self::Running => "running",
            Self::Detached => "detached",
        }
    }

    /// The `debugger@1` state word this run state is compared as (`conformance.md`): a fact
    /// declared by the contract, since the RSP peer answers `debugger@1` alone.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Halted => "halted",
            Self::Running => "running",
            Self::Detached => "disconnected",
        }
    }
}

/// The target's refusal of what the driver wrote: the vector fails with `text`. `word` is the
/// closed cause word of `conformance.md` (`checksum`, `run-length`, `outside`, `running`,
/// `acknowledgment`, `detached`, `bound`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Refused {
    pub(super) word: &'static str,
    pub(super) text: String,
}

struct Block {
    first: u64,
    bytes: Vec<u8>,
    writable: bool,
}

struct Register {
    number: u16,
    bytes: u8,
    value: u64,
    writable: bool,
    expedite: bool,
}

/// Where the reader of the driver's bytes stands.
enum Framing {
    /// Between packets.
    Outside,
    /// After `$`: the transmitted body so far and whether the last byte was the escape `}`.
    Body { body: Vec<u8>, escaped: bool },
    /// After `#`: the transmitted body and the checksum digits so far.
    Checksum { body: Vec<u8>, digits: Vec<u8> },
}

pub(super) struct VirtualTarget {
    memory: Vec<Block>,
    registers: Vec<Register>,
    breakpoint: Option<(BreakpointKind, u8)>,
    reset: Option<ResetServer>,
    inserted: Vec<(u8, u64)>,
    run: RunState,
    last_stop: u8,
    interrupt: bool,
    /// The last packet sent, kept for `-`.
    last_packet: Option<Vec<u8>>,
    /// A reply packet sent and not yet acknowledged.
    unacknowledged: bool,
    framing: Framing,
    /// While set, the target sends no stop reply (the error case `no_stop_reply`).
    withhold_stops: bool,
    notes: Vec<String>,
    noted: usize,
}

impl VirtualTarget {
    /// A new virtual target of the declaration: halted, its last stop reply signal 05.
    pub(super) fn new(declared: &Declared) -> Self {
        Self {
            memory: declared
                .memory
                .iter()
                .map(|block| Block {
                    first: block.first.value,
                    bytes: block.bytes.value.clone(),
                    writable: block.writable.value,
                })
                .collect(),
            registers: declared
                .registers
                .iter()
                .map(|register| Register {
                    number: register.number.value,
                    bytes: register.bytes.value,
                    value: register.value.value,
                    writable: register.writable.value,
                    expedite: register.expedite.value,
                })
                .collect(),
            breakpoint: declared
                .breakpoint
                .as_ref()
                .map(|breakpoint| (breakpoint.kind.value, breakpoint.size.value)),
            reset: declared.reset.as_ref().map(|reset| reset.value),
            inserted: Vec::new(),
            run: RunState::Halted,
            last_stop: SIGNAL_STOP,
            interrupt: false,
            last_packet: None,
            unacknowledged: false,
            framing: Framing::Outside,
            withhold_stops: false,
            notes: Vec::new(),
            noted: 0,
        }
    }

    /// The runner opened the device anew: a new connection. The server halts the target when
    /// it attaches; a waiting interrupt and an expected acknowledgment are dropped; memory,
    /// registers and breakpoints stay.
    pub(super) fn opened(&mut self) {
        self.run = RunState::Halted;
        self.last_stop = SIGNAL_STOP;
        self.interrupt = false;
        self.last_packet = None;
        self.unacknowledged = false;
        self.framing = Framing::Outside;
        self.withhold_stops = false;
    }

    /// The model observation (outside the journal): the run state.
    pub(super) fn run_state(&self) -> RunState {
        self.run
    }

    /// The runner kept the target's last answer from the driver (a held reply, or any reply
    /// after EOF): it never reached the driver, so no acknowledgment of it is due.
    pub(super) fn kept(&mut self) {
        self.unacknowledged = false;
    }

    /// From now until the next open the target sends no stop reply (`no_stop_reply`).
    pub(super) fn withhold_stops(&mut self) {
        self.withhold_stops = true;
    }

    /// One console output packet of a running target (`O` and the hex of the text, GDB manual,
    /// "Stop Reply Packets"), waiting for its acknowledgment like every packet the target
    /// sends. The runner's barrier of a blocked call that writes nothing on a running target:
    /// the driver's `+` for it shows that the call reads the tunnel before EOF. `None` on a
    /// target that does not run.
    pub(super) fn console(&mut self) -> Option<Vec<u8>> {
        if self.run != RunState::Running {
            return None;
        }
        let mut body = b"O".to_vec();
        body.extend(hex(CONSOLE).bytes());
        let mut answer = Vec::new();
        self.send(&body, &mut answer);
        Some(answer)
    }

    /// The notes of packets outside the list since the last call.
    pub(super) fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    /// One write of the driver, in order; the bytes the target answers (none is `None`).
    pub(super) fn receive(&mut self, bytes: &[u8]) -> Result<Option<Vec<u8>>, Refused> {
        let mut answer = Vec::new();
        for &byte in bytes {
            self.byte(byte, &mut answer)?;
        }
        Ok((!answer.is_empty()).then_some(answer))
    }

    fn byte(&mut self, byte: u8, answer: &mut Vec<u8>) -> Result<(), Refused> {
        match std::mem::replace(&mut self.framing, Framing::Outside) {
            Framing::Outside => match byte {
                b'$' => {
                    self.framing = Framing::Body {
                        body: Vec::new(),
                        escaped: false,
                    };
                }
                b'+' => self.unacknowledged = false,
                b'-' => {
                    if let Some(packet) = &self.last_packet {
                        answer.extend_from_slice(packet);
                    }
                }
                3 => self.interrupt_byte(answer),
                other => {
                    return Err(refused(
                        "outside",
                        human!(
                            "peer: byte {:02x} outside an RSP packet",
                            "상대: RSP 패킷 밖의 바이트 {:02x}",
                            other
                        ),
                    ));
                }
            },
            Framing::Body { mut body, escaped } => {
                if byte == b'#' && !escaped {
                    self.framing = Framing::Checksum {
                        body,
                        digits: Vec::new(),
                    };
                } else {
                    body.push(byte);
                    if body.len() > MAX_BODY {
                        return Err(bound(human!(
                            "a packet body over {MAX_BODY} bytes",
                            "{MAX_BODY}바이트를 넘는 패킷 본문"
                        )));
                    }
                    self.framing = Framing::Body {
                        body,
                        escaped: !escaped && byte == b'}',
                    };
                }
            }
            Framing::Checksum { body, mut digits } => {
                digits.push(byte);
                if digits.len() < 2 {
                    self.framing = Framing::Checksum { body, digits };
                } else {
                    self.packet(&body, &digits, answer)?;
                }
            }
        }
        Ok(())
    }

    fn interrupt_byte(&mut self, answer: &mut Vec<u8>) {
        match self.run {
            RunState::Halted => self.interrupt = true,
            RunState::Running if self.withhold_stops => {}
            RunState::Running | RunState::Detached => {
                self.run = RunState::Halted;
                self.stop(SIGNAL_INTERRUPT, answer);
            }
        }
    }

    /// A whole packet: its checksum, escapes and run-length checked, then answered.
    fn packet(
        &mut self,
        transmitted: &[u8],
        digits: &[u8],
        answer: &mut Vec<u8>,
    ) -> Result<(), Refused> {
        let sum = checksum(transmitted);
        let written = std::str::from_utf8(digits)
            .ok()
            .filter(|text| text.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .and_then(|text| u8::from_str_radix(text, 16).ok());
        if written != Some(sum) {
            return Err(refused(
                "checksum",
                human!(
                    "peer: RSP packet checksum {} is not {:02x}, the sum of its transmitted bytes",
                    "상대: RSP 패킷의 합계 {}는 보낸 바이트의 합 {:02x}가 아니다",
                    printable(digits),
                    sum
                ),
            ));
        }
        let mut body = Vec::with_capacity(transmitted.len());
        let mut bytes = transmitted.iter();
        while let Some(&byte) = bytes.next() {
            match byte {
                b'}' => match bytes.next() {
                    Some(&escaped) => body.push(escaped ^ 0x20),
                    None => {
                        return Err(refused(
                            "checksum",
                            human!(
                                "peer: RSP packet ends inside an escape",
                                "상대: RSP 패킷이 탈출 안에서 끝났다"
                            ),
                        ));
                    }
                },
                b'*' => {
                    return Err(refused(
                        "run-length",
                        human!(
                            "peer: RSP request with run-length encoding",
                            "상대: RSP 요청에 run-length 부호가 있다"
                        ),
                    ));
                }
                other => body.push(other),
            }
        }
        if self.unacknowledged {
            return Err(refused(
                "acknowledgment",
                human!(
                    "peer: RSP packet before the acknowledgment of the target's reply",
                    "상대: 타깃의 답을 확인 응답하기 전의 RSP 패킷"
                ),
            ));
        }
        match self.run {
            RunState::Running => {
                return Err(refused(
                    "running",
                    human!(
                        "peer: RSP packet while the target runs (all-stop)",
                        "상대: 타깃이 도는 동안의 RSP 패킷(all-stop)"
                    ),
                ));
            }
            RunState::Detached if body != b"?" => {
                return Err(refused(
                    "detached",
                    human!(
                        "peer: RSP packet to a detached target",
                        "상대: 떨어진 타깃에 RSP 패킷"
                    ),
                ));
            }
            _ => {}
        }
        answer.push(b'+');
        self.answer(&body, answer)
    }

    fn answer(&mut self, body: &[u8], answer: &mut Vec<u8>) -> Result<(), Refused> {
        let reply: Vec<u8> = match body {
            b"?" => {
                if self.run == RunState::Detached {
                    self.run = RunState::Halted;
                    self.last_stop = SIGNAL_STOP;
                }
                let signal = self.last_stop;
                self.stop(signal, answer);
                return Ok(());
            }
            b"c" => {
                if self.interrupt {
                    self.interrupt = false;
                    self.stop(SIGNAL_INTERRUPT, answer);
                } else {
                    self.run = RunState::Running;
                }
                return Ok(());
            }
            b"s" => {
                let signal = if std::mem::take(&mut self.interrupt) {
                    SIGNAL_INTERRUPT
                } else {
                    SIGNAL_STOP
                };
                self.stop(signal, answer);
                return Ok(());
            }
            b"D" => {
                self.run = RunState::Detached;
                b"OK".to_vec()
            }
            _ => match body.first() {
                Some(b'm') => self.read_memory(&body[1..])?,
                Some(b'M') => self.write_memory(&body[1..])?,
                Some(b'p') => self.read_register(&body[1..]),
                Some(b'P') => self.write_register(&body[1..]),
                Some(&operation @ (b'Z' | b'z')) => {
                    match self.breakpoint_packet(operation == b'Z', &body[1..])? {
                        Some(reply) => reply,
                        None => self.outside_list(body)?,
                    }
                }
                _ if body == b"qSupported" || body.starts_with(b"qSupported:") => {
                    match self.breakpoint {
                        Some((BreakpointKind::Software, _)) => b"swbreak+".to_vec(),
                        Some((BreakpointKind::Hardware, _)) => b"hwbreak+".to_vec(),
                        None => Vec::new(),
                    }
                }
                _ if body.starts_with(b"qRcmd,") => self.monitor(&body[6..]),
                _ => self.outside_list(body)?,
            },
        };
        self.send(&reply, answer);
        Ok(())
    }

    /// The empty reply of a packet outside the list, and one note.
    fn outside_list(&mut self, body: &[u8]) -> Result<Vec<u8>, Refused> {
        self.noted += 1;
        if self.noted > MAX_NOTES {
            return Err(bound(human!(
                "more than {MAX_NOTES} packets outside the list",
                "목록 밖 패킷이 {MAX_NOTES}개를 넘는다"
            )));
        }
        self.notes.push(human!(
            "RSP packet outside the virtual target's list answered empty: {}",
            "가상 타깃의 목록 밖 RSP 패킷에 빈 답을 했다: {}",
            printable(body)
        ));
        Ok(Vec::new())
    }

    /// A stop reply with `signal`, unless stops are withheld. The target is halted.
    fn stop(&mut self, signal: u8, answer: &mut Vec<u8>) {
        self.last_stop = signal;
        self.run = RunState::Halted;
        if self.withhold_stops {
            return;
        }
        let expedited = self
            .registers
            .iter()
            .filter(|register| register.expedite)
            .collect::<Vec<_>>();
        let reply = if expedited.is_empty() {
            format!("S{signal:02x}")
        } else {
            let mut text = format!("T{signal:02x}");
            for register in expedited {
                text.push_str(&format!(
                    "{:02x}:{};",
                    register.number,
                    hex(&register.value.to_le_bytes()[..usize::from(register.bytes)])
                ));
            }
            text
        };
        self.send(reply.as_bytes(), answer);
    }

    fn send(&mut self, body: &[u8], answer: &mut Vec<u8>) {
        let packet = frame(body);
        answer.extend_from_slice(&packet);
        self.last_packet = Some(packet);
        self.unacknowledged = true;
    }

    /// The bytes of `length` from `address` when all are in one block.
    fn block(&self, address: u64, length: u64) -> Option<(usize, usize)> {
        let last = address.checked_add(length.checked_sub(1)?)?;
        self.memory.iter().enumerate().find_map(|(index, block)| {
            let end = block
                .first
                .checked_add(u64::try_from(block.bytes.len()).ok()?.checked_sub(1)?)?;
            (block.first <= address && last <= end)
                .then(|| Some((index, usize::try_from(address - block.first).ok()?)))
                .flatten()
        })
    }

    fn transfer(&self, length: u64) -> Result<(), Refused> {
        if length > MAX_TRANSFER {
            return Err(bound(human!(
                "an m or M packet of {length} bytes (at most {MAX_TRANSFER})",
                "m이나 M 패킷이 {length}바이트다(많아야 {MAX_TRANSFER})"
            )));
        }
        Ok(())
    }

    fn read_memory(&self, arguments: &[u8]) -> Result<Vec<u8>, Refused> {
        let Some((address, length)) = split_pair(arguments, b',') else {
            return Ok(b"E01".to_vec());
        };
        self.transfer(length)?;
        let Some((index, offset)) = self.block(address, length) else {
            return Ok(b"E01".to_vec());
        };
        let length = usize::try_from(length)
            .map_err(|_| bound(human!("an m packet length", "m 패킷의 길이")))?;
        Ok(hex(&self.memory[index].bytes[offset..offset + length]).into_bytes())
    }

    fn write_memory(&mut self, arguments: &[u8]) -> Result<Vec<u8>, Refused> {
        let Some(colon) = arguments.iter().position(|byte| *byte == b':') else {
            return Ok(b"E01".to_vec());
        };
        let Some((address, length)) = split_pair(&arguments[..colon], b',') else {
            return Ok(b"E01".to_vec());
        };
        self.transfer(length)?;
        let data = &arguments[colon + 1..];
        let (Some((index, offset)), Some(bytes)) = (self.block(address, length), unhex(data))
        else {
            return Ok(b"E01".to_vec());
        };
        if !self.memory[index].writable || u64::try_from(bytes.len()).ok() != Some(length) {
            return Ok(b"E01".to_vec());
        }
        self.memory[index].bytes[offset..offset + bytes.len()].copy_from_slice(&bytes);
        Ok(b"OK".to_vec())
    }

    fn register(&mut self, number: &[u8]) -> Option<&mut Register> {
        let number = u16::try_from(number_of(number)?).ok()?;
        self.registers
            .iter_mut()
            .find(|register| register.number == number)
    }

    fn read_register(&mut self, arguments: &[u8]) -> Vec<u8> {
        match self.register(arguments) {
            Some(register) => {
                hex(&register.value.to_le_bytes()[..usize::from(register.bytes)]).into_bytes()
            }
            None => b"E01".to_vec(),
        }
    }

    fn write_register(&mut self, arguments: &[u8]) -> Vec<u8> {
        let Some(equal) = arguments.iter().position(|byte| *byte == b'=') else {
            return b"E01".to_vec();
        };
        let data = unhex(&arguments[equal + 1..]);
        let Some(register) = self.register(&arguments[..equal]) else {
            return b"E01".to_vec();
        };
        let Some(data) =
            data.filter(|data| register.writable && data.len() == usize::from(register.bytes))
        else {
            return b"E01".to_vec();
        };
        let mut word = [0; 8];
        word[..data.len()].copy_from_slice(&data);
        register.value = u64::from_le_bytes(word);
        b"OK".to_vec()
    }

    /// `Z`/`z` with type 0 or 1; `None` for another type (outside the list).
    fn breakpoint_packet(
        &mut self,
        insert: bool,
        arguments: &[u8],
    ) -> Result<Option<Vec<u8>>, Refused> {
        let fields = arguments.split(|byte| *byte == b',').collect::<Vec<_>>();
        let [kind @ (b"0" | b"1"), address, size] = fields.as_slice() else {
            return Ok(None);
        };
        let declared = match self.breakpoint {
            Some((BreakpointKind::Software, size)) if *kind == b"0" => size,
            Some((BreakpointKind::Hardware, size)) if *kind == b"1" => size,
            _ => return Ok(Some(Vec::new())),
        };
        let (Some(address), Some(written)) = (number_of(address), number_of(size)) else {
            return Ok(Some(b"E01".to_vec()));
        };
        if written != u64::from(declared) {
            return Ok(Some(b"E01".to_vec()));
        }
        let key = (kind[0] - b'0', address);
        if insert {
            if !self.inserted.contains(&key) {
                if self.inserted.len() == MAX_BREAKPOINTS {
                    return Err(bound(human!(
                        "more than {MAX_BREAKPOINTS} inserted breakpoints",
                        "넣어 둔 중단점이 {MAX_BREAKPOINTS}개를 넘는다"
                    )));
                }
                self.inserted.push(key);
            }
            return Ok(Some(b"OK".to_vec()));
        }
        Ok(Some(
            match self.inserted.iter().position(|held| *held == key) {
                Some(index) => {
                    self.inserted.remove(index);
                    b"OK".to_vec()
                }
                None => b"E01".to_vec(),
            },
        ))
    }

    /// `qRcmd,<hex>`: the fixed reset commands of the declared server (L-CONF-RSP-RESET).
    fn monitor(&mut self, command: &[u8]) -> Vec<u8> {
        let Some(server) = self.reset else {
            return Vec::new();
        };
        let Some(text) = unhex(command) else {
            return b"E01".to_vec();
        };
        let halts = match (server, text.as_slice()) {
            (ResetServer::OpenOcd, b"reset halt")
            | (ResetServer::PyOcd, b"reset halt")
            | (ResetServer::JLink, b"reset") => true,
            (ResetServer::OpenOcd, b"reset run") | (ResetServer::PyOcd, b"reset") => false,
            _ => return b"E01".to_vec(),
        };
        if halts {
            self.run = RunState::Halted;
            self.last_stop = SIGNAL_STOP;
        } else {
            self.run = RunState::Running;
        }
        self.interrupt = false;
        b"OK".to_vec()
    }

    /// The bytes the driver writes for the safe verb `verb` of `debugger@1` on this target, by
    /// the RSP rules (`conformance.md`, the table of safety): the interrupt for `halt` on a
    /// running or detached target, the packet `D` for `disconnect` on a halted one, and with
    /// `answered` the acknowledgment of the target's reply packet. No codec of the driver.
    pub(super) fn safe_bytes(&self, verb: &str, answered: bool) -> Result<Vec<u8>, String> {
        let mut bytes = match (verb, self.run) {
            ("halt", RunState::Running | RunState::Detached) => vec![3],
            ("disconnect", RunState::Halted) => frame(b"D"),
            _ => {
                return Err(human!(
                    "no RSP safe bytes for {verb} on a {} virtual target",
                    "{} 가상 타깃에 {verb}의 RSP 안전 바이트가 없다",
                    self.run.as_str()
                ));
            }
        };
        if answered {
            bytes.push(b'+');
        }
        Ok(bytes)
    }
}

fn refused(word: &'static str, text: String) -> Refused {
    Refused { word, text }
}

fn bound(what: String) -> Refused {
    refused(
        "bound",
        human!(
            "peer: RSP bound exceeded: {what}",
            "상대: RSP 상한을 넘었다: {what}"
        ),
    )
}

/// The modulo-256 sum of transmitted bytes.
fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |sum, byte| sum.wrapping_add(*byte))
}

/// `$`, the body with `$ # } *` escaped, `#` and the two lowercase digits of the checksum of
/// the transmitted bytes.
pub(super) fn frame(body: &[u8]) -> Vec<u8> {
    let mut transmitted = Vec::with_capacity(body.len());
    for &byte in body {
        if matches!(byte, b'$' | b'#' | b'}' | b'*') {
            transmitted.extend([b'}', byte ^ 0x20]);
        } else {
            transmitted.push(byte);
        }
    }
    let mut packet = vec![b'$'];
    packet.extend_from_slice(&transmitted);
    packet.extend(format!("#{:02x}", checksum(&transmitted)).bytes());
    packet
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &[u8]) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    text.chunks(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .filter(|pair| pair.bytes().all(|byte| byte.is_ascii_hexdigit()))
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}

/// A hexadecimal number of 1 to 16 digits.
fn number_of(text: &[u8]) -> Option<u64> {
    if text.is_empty() || text.len() > 16 || !text.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    u64::from_str_radix(std::str::from_utf8(text).ok()?, 16).ok()
}

fn split_pair(text: &[u8], separator: u8) -> Option<(u64, u64)> {
    let at = text.iter().position(|byte| *byte == separator)?;
    Some((number_of(&text[..at])?, number_of(&text[at + 1..])?))
}

/// The bytes as written: printable ASCII as it is, any other byte `\xNN`.
pub(super) fn printable(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| {
            if (0x20..0x7f).contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("\\x{byte:02x}")
            }
        })
        .collect()
}

#[cfg(all(test, feature = "fixtures"))]
#[path = "../../tests/conformance_rsp/mod.rs"]
mod tests;
