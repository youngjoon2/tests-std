use crate::{
    action::{self, Action},
    format, frame,
    io::{self, Answer, Cancellation, Fault, Inbox, Job, Port, Stream, Work},
    load::Loaded,
    template,
};
use hbs_adapter::{DriverOutput, StreamSample};
use hbs_bench::descriptor::FramingKind;
use hbs_schema::{Name, Value, human_text, language::LocalizedText};
use hbs_transport::TransportErrorKind;
use hbs_wire::{
    Known,
    device::{self, ErrorKind, Outcome},
};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        mpsc::{RecvTimeoutError, TryRecvError},
    },
    time::{Duration, Instant},
};

/// A failure of the OPC confirmation after the main action's bytes were written: a kind that
/// says nothing reached the device (`not_sent`, `rejected`) becomes `outcome_unknown`, since
/// the action did; the cause stays in the detail and the received bytes stay.
fn after_main_sent(mut error: Fault) -> Fault {
    if matches!(error.kind, ErrorKind::NotSent | ErrorKind::Rejected) {
        error.kind = ErrorKind::OutcomeUnknown;
    }
    let cause = error.words();
    error.detail = Some(LocalizedText {
        english: format!(
            "main action sent; OPC confirmation failed: {}",
            cause.english
        ),
        korean: format!("주 동작은 보냄 · OPC 확인 실패: {}", cause.korean),
    });
    error
}

/// A failure with the bytes received so far.
fn received(kind: ErrorKind, detail: LocalizedText, raw: Vec<u8>) -> Fault {
    Fault {
        kind,
        detail: Some(detail),
        received: Some(raw),
    }
}

fn owner_disconnected() -> Fault {
    io::error(
        ErrorKind::Io,
        human_text!("device owner disconnected", "장비 소유 쪽의 연결이 끊김"),
    )
}

/// Only write-only controls may interleave with the active exchange. Keep safety
/// requests in FIFO order for the outer device loop, under their original deadlines.
fn next_control(pending: &mut VecDeque<Job>, inbox: &Inbox) -> Result<Job, TryRecvError> {
    let defers = |job: &Job| job.safety && !matches!(job.work, Work::Kick(_));
    if let Some(at) = pending.iter().position(|job| !defers(job)) {
        return pending.remove(at).ok_or(TryRecvError::Empty);
    }
    while pending.len() < io::DEVICE_QUEUE_MAX {
        let job = inbox.try_recv()?;
        if !defers(&job) {
            return Ok(job);
        }
        pending.push_back(job);
    }
    Err(TryRecvError::Empty)
}

/// Numbers a Modbus TCP request just before `write` puts it on the wire (MBAP, Modbus TCP
/// guide V1.0b 3.1.3) and gives back the last number taken with the written bytes. A write
/// that ended before any byte could reach the device (`not_sent`: a deadline or cancellation
/// while waiting, a withdrawn safe transfer, a refused first byte) takes no number. So the
/// numbers on the wire run 1, 2, 3, … without a gap, 0xFFFF followed by 0.
fn numbered_write(
    last: u16,
    request: &[u8],
    write: impl FnOnce(&[u8]) -> Result<(), Fault>,
) -> (u16, Result<Vec<u8>, Fault>) {
    let number = last.wrapping_add(1);
    let numbered = match frame::stamp(request, number) {
        Ok(numbered) => numbered,
        Err(detail) => return (last, Err(io::rejected(detail))),
    };
    match write(&numbered) {
        Ok(()) => (number, Ok(numbered)),
        Err(error) if error.kind == ErrorKind::NotSent => (last, Err(error)),
        Err(error) => (number, Err(error)),
    }
}

pub struct Worker {
    pending: VecDeque<Job>,
    active_call: Option<String>,
    port: Port,
    loaded: Arc<Loaded>,
    unit: Option<u8>,
    target: Vec<(Name, Value)>,
    cancellation: Arc<Mutex<Cancellation>>,
    inbox: Inbox,
    streams: Vec<Stream>,
    last_write: Option<Instant>,
    tainted: bool,
    idle_raw: Vec<u8>,
    unclaimed_can_frames: u64,
    /// The last Modbus TCP transaction identifier taken by a write ([`numbered_write`]).
    transaction: u16,
}
impl Worker {
    pub fn new(
        port: Port,
        loaded: Arc<Loaded>,
        unit: Option<u8>,
        target: Vec<(Name, Value)>,
        cancellation: Arc<Mutex<Cancellation>>,
        inbox: Inbox,
    ) -> Self {
        Self {
            pending: VecDeque::new(),
            active_call: None,
            port,
            loaded,
            unit,
            target,
            cancellation,
            inbox,
            streams: Vec::new(),
            last_write: None,
            tainted: false,
            idle_raw: Vec::new(),
            unclaimed_can_frames: 0,
            transaction: 0,
        }
    }
    pub fn serve(mut self) {
        loop {
            let job = if let Some(job) = self.pending.pop_front() {
                job
            } else if self.streams.is_empty() {
                match self.inbox.recv() {
                    Ok(job) => job,
                    Err(_) => break,
                }
            } else {
                match self.inbox.recv_timeout(io::SLICE) {
                    Ok(job) => job,
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {
                        if let Err(error) = self.idle_stream(None) {
                            self.log(error);
                            self.tainted = true;
                            self.streams.clear();
                        }
                        continue;
                    }
                }
            };
            let closing = matches!(job.work, Work::Close);
            let result = self.job(&job);
            // A requester can have reached its absolute deadline; IO is never repeated.
            if job.reply.send(result).is_err() {
                self.tainted = true;
            }
            if closing {
                break;
            }
        }
        if let Err(e) = self.port.channel.close() {
            self.log(io::transport(e, false, Vec::new()));
        }
    }
    fn job(&mut self, job: &Job) -> Result<Answer, Fault> {
        self.active_call = job.call.clone();
        match &job.work {
            Work::Kick(action) => {
                self.write(&action.bytes, job.deadline, true)?;
                Ok(Answer {
                    outcome: Outcome::Done,
                    values: Vec::new(),
                    raw: Vec::new(),
                    sent: action.bytes.clone(),
                })
            }
            Work::Exchange(action) => self.execute(action, job.deadline, job.safety, None),
            Work::Safe(action, sent) => self.execute(action, job.deadline, true, Some(sent)),
            Work::Start(action, stream) => {
                if self.streams.len() >= hbs_adapter::MAX_STREAMS {
                    return Err(io::rejected(human_text!(
                        "stream bound reached",
                        "스트림 수의 한도에 닿음"
                    )));
                }
                let answer = match action {
                    Some(action) => self.execute(action, job.deadline, false, None)?,
                    None => Answer {
                        outcome: Outcome::Done,
                        values: Vec::new(),
                        raw: Vec::new(),
                        sent: Vec::new(),
                    },
                };
                self.streams.push(Stream {
                    id: stream.id.clone(),
                    reply: stream.reply.clone(),
                    stop: stream.stop.clone(),
                });
                Ok(answer)
            }
            Work::Close => {
                for stop in self
                    .streams
                    .iter()
                    .filter_map(|stream| stream.stop.clone())
                    .collect::<Vec<_>>()
                {
                    self.write(&stop, job.deadline, true)?;
                }
                self.streams.clear();
                self.port
                    .channel
                    .close()
                    .map_err(|e| io::transport(e, false, Vec::new()))?;
                Ok(Answer {
                    outcome: Outcome::Done,
                    values: Vec::new(),
                    raw: Vec::new(),
                    sent: Vec::new(),
                })
            }
        }
    }
    fn log(&self, error: Fault) {
        let received = error
            .received
            .as_deref()
            .map(format::hex)
            .unwrap_or_default();
        let summary = error.summary();
        let text = io::wire_text(LocalizedText {
            english: format!("driver: {}; received_hex={received}", summary.english),
            korean: format!("드라이버: {}; received_hex={received}", summary.korean),
        });
        // A failed output handoff independently ends the adapter; there is no second queue.
        if let Err(error) = self.port.output.try_send(DriverOutput::Log(device::Log {
            level: Known::Known(device::LogLevel::Error),
            text,
        })) {
            // The English half is the adapter error's `Debug` form, as before.
            let korean = Fault::from(error.clone()).summary().korean;
            eprintln!(
                "{}",
                io::wire_text(LocalizedText {
                    english: format!("driver output: {error:?}"),
                    korean: format!("드라이버 출력을 넘기지 못함: {korean}"),
                })
            );
        }
    }
    fn cancelled(&self) -> Result<bool, Fault> {
        self.cancellation
            .lock()
            .map(|state| {
                self.active_call.is_some() && state.call == self.active_call && state.cancelled
            })
            .map_err(|_| {
                io::error(
                    ErrorKind::Io,
                    human_text!("cancellation lock poisoned", "취소 상태의 잠금이 훼손됨"),
                )
            })
    }
    fn controls(&mut self, deadline: Instant, safety: bool, sent: bool) -> Result<(), Fault> {
        let kind = if sent {
            ErrorKind::OutcomeUnknown
        } else {
            ErrorKind::NotSent
        };
        if Instant::now() >= deadline {
            return Err(io::error(
                kind,
                human_text!("absolute exchange deadline", "주고받기의 절대 기한이 지남"),
            ));
        }
        if !safety && self.cancelled()? {
            return Err(io::error(
                kind,
                human_text!("call cancelled", "호출이 취소됨"),
            ));
        }
        // Only a declared write-only control may interleave with a pending reply. A second
        // query cannot safely associate replies on this byte stream.
        for _ in 0..io::DEVICE_QUEUE_MAX {
            match next_control(&mut self.pending, &self.inbox) {
                Ok(job) => {
                    if matches!(job.work, Work::Kick(_))
                        && self
                            .write_ready()
                            .is_some_and(|ready| Instant::now() < ready)
                    {
                        self.pending.push_front(job);
                        break;
                    }
                    let result = match &job.work {
                        Work::Kick(action) => self
                            .port
                            .write(&action.bytes, deadline.min(job.deadline))
                            .map(|()| {
                                self.last_write = Some(Instant::now());
                                Answer {
                                    outcome: Outcome::Done,
                                    values: Vec::new(),
                                    raw: Vec::new(),
                                    sent: action.bytes.clone(),
                                }
                            }),
                        _ => Err(io::rejected(human_text!(
                            "another exchange is awaiting its reply",
                            "다른 주고받기가 응답을 기다리는 중"
                        ))),
                    };
                    if job.reply.send(result).is_err() {
                        self.tainted = true;
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    return Err(owner_disconnected());
                }
            }
        }
        Ok(())
    }
    fn write(&mut self, bytes: &[u8], deadline: Instant, safety: bool) -> Result<(), Fault> {
        self.write_marked(bytes, deadline, safety, None)
    }
    fn write_marked(
        &mut self,
        bytes: &[u8],
        deadline: Instant,
        safety: bool,
        main_sent: Option<&io::SafeWrite>,
    ) -> Result<(), Fault> {
        let interval = self
            .loaded
            .descriptor
            .framing
            .command_interval
            .as_ref()
            .map(|value| Duration::from_nanos(value.value.0));
        loop {
            self.controls(deadline, safety, false)?;
            let ready = self
                .last_write
                .zip(interval)
                .map(|(last, interval)| last + interval);
            if ready.is_none_or(|ready| Instant::now() >= ready) {
                break;
            }
            // Event waiting is bounded by the unchanged absolute deadline. This is product
            // scheduling, not a test's time oracle.
            match self.inbox.recv_timeout(
                ready
                    .map_or(io::SLICE, |ready| {
                        ready
                            .saturating_duration_since(Instant::now())
                            .min(io::SLICE)
                    })
                    .min(deadline.saturating_duration_since(Instant::now())),
            ) {
                Ok(job) => {
                    if self.pending.len() >= io::DEVICE_QUEUE_MAX {
                        return Err(io::error(
                            ErrorKind::Io,
                            human_text!(
                                "pending device controls exceed bound",
                                "기다리는 장비 제어가 한도를 넘음"
                            ),
                        ));
                    }
                    self.pending.push_back(job);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(owner_disconnected());
                }
            }
        }
        if let Err(error) = self.port.write_marked(bytes, deadline, main_sent) {
            if error.kind == ErrorKind::OutcomeUnknown {
                self.tainted = true;
            }
            return Err(error);
        }
        self.last_write = Some(Instant::now());
        Ok(())
    }
    fn write_ready(&self) -> Option<Instant> {
        self.last_write
            .zip(self.loaded.descriptor.framing.command_interval.as_ref())
            .map(|(last, interval)| last + Duration::from_nanos(interval.value.0))
    }
    fn execute(
        &mut self,
        action: &Action,
        absolute: Instant,
        safety: bool,
        main_sent: Option<&io::SafeWrite>,
    ) -> Result<Answer, Fault> {
        if self.tainted && !safety {
            return Err(io::rejected(human_text!(
                "response association was lost; close the device before another normal exchange",
                "응답을 요청과 짝짓지 못하게 되었다. 다른 정상 주고받기 전에 장비를 닫는다"
            )));
        }
        if !safety {
            self.pending_bytes(absolute)?;
        }
        let deadline = absolute.min(
            Instant::now()
                + Duration::from_nanos(self.loaded.descriptor.framing.reply_timeout.value.0),
        );
        self.sequence(action, deadline, safety, main_sent)
    }
    fn sequence(
        &mut self,
        action: &Action,
        deadline: Instant,
        safety: bool,
        main_sent: Option<&io::SafeWrite>,
    ) -> Result<Answer, Fault> {
        if action.auxiliaries
            && let Some(drain) = &self.loaded.descriptor.framing.error_drain
        {
            let drain = action::exchange(
                &self.loaded,
                drain,
                &self.target,
                Vec::new(),
                self.unit,
                hbs_schema::Origin::Acknowledged,
            )
            .map_err(io::rejected)?;
            self.one(&drain, deadline, safety, None)
                .map_err(|mut error| {
                    // The auxiliary query may have been sent, but the requested action has not.
                    error.kind = ErrorKind::Rejected;
                    let cause = error.words();
                    error.detail = Some(LocalizedText {
                        english: format!(
                            "pre-action error check failed; main action not sent: {}",
                            cause.english
                        ),
                        korean: format!(
                            "동작 전 오류 확인 실패 · 주 동작은 보내지 않음: {}",
                            cause.korean
                        ),
                    });
                    error
                })?;
        }
        let answer = self.one(action, deadline, safety, main_sent)?;
        if answer.outcome != Outcome::Done {
            return Ok(answer);
        }
        if action.auxiliaries && self.loaded.descriptor.framing.opc {
            if self.tainted {
                return Err(io::error(
                    ErrorKind::OutcomeUnknown,
                    human_text!(
                        "safe bytes sent; lost response association prevents OPC confirmation",
                        "안전 바이트는 보냄 · 응답을 요청과 짝짓지 못해 OPC로 확인할 수 없음"
                    ),
                ));
            }
            // The main action's bytes are already sent: a failure from here on (cancel,
            // deadline, a write that moved no byte) cannot make them unsent (FR-FNB-1).
            let bytes = frame::wrap(
                b"*OPC?".to_vec(),
                &self.loaded.descriptor.framing,
                self.unit,
            )
            .map_err(io::rejected)
            .map_err(after_main_sent)?;
            self.write(&bytes, deadline, safety)
                .map_err(after_main_sent)?;
            let raw = self
                .receive(None, deadline, safety)
                .map_err(after_main_sent)?;
            match frame::decode(&raw, &self.loaded.descriptor.framing, self.unit, None) {
                Ok(frame::Response::Body(b"1")) => {}
                _ => {
                    return Err(received(
                        ErrorKind::OutcomeUnknown,
                        human_text!("OPC reply is not 1", "OPC 응답이 1이 아님"),
                        raw,
                    ));
                }
            }
        }
        Ok(answer)
    }
    fn one(
        &mut self,
        action: &Action,
        deadline: Instant,
        safety: bool,
        main_sent: Option<&io::SafeWrite>,
    ) -> Result<Answer, Fault> {
        let modbus_tcp = self.loaded.descriptor.framing.kind == FramingKind::ModbusTcp;
        // A reply's frame length and HID fit are checked before any byte is written.
        let length = match &action.reply {
            None => None,
            Some(reply) => {
                let length = if frame::binary(&self.loaded.descriptor.framing) {
                    let address = match self.loaded.descriptor.framing.kind {
                        FramingKind::ModbusRtu => 1,
                        FramingKind::ModbusTcp => frame::MBAP_BYTES,
                        _ => 0,
                    };
                    Some(
                        template::fixed_bytes(&reply.template).map_err(io::rejected)?
                            + frame::trailer(&self.loaded.descriptor.framing)
                            + address,
                    )
                } else {
                    None
                };
                if let Some((input, _)) = self.port.channel.report_layouts()
                    && length != Some(usize::from(input.length.get()) - 1)
                {
                    return Err(io::rejected(human_text!(
                        "declared reply does not fill exactly one HID input report",
                        "선언한 응답이 HID 입력 보고서 하나를 꼭 채우지 않음"
                    )));
                }
                length
            }
        };
        let request = if modbus_tcp {
            let (last, written) = numbered_write(self.transaction, &action.bytes, |bytes| {
                self.write_marked(bytes, deadline, safety, main_sent)
            });
            self.transaction = last;
            written?
        } else {
            self.write_marked(&action.bytes, deadline, safety, main_sent)?;
            action.bytes.clone()
        };
        let Some(reply) = &action.reply else {
            return Ok(Answer {
                outcome: Outcome::Done,
                values: Vec::new(),
                raw: Vec::new(),
                sent: request,
            });
        };
        if self.tainted {
            return Err(io::error(
                ErrorKind::OutcomeUnknown,
                human_text!(
                    "safe bytes sent; lost response association prevents reply confirmation",
                    "안전 바이트는 보냄 · 응답을 요청과 짝짓지 못해 응답으로 확인할 수 없음"
                ),
            ));
        }
        loop {
            let raw = self.receive(length, deadline, safety)?;
            let payload = if self.port.channel.report_layouts().is_some() {
                &raw[1..]
            } else {
                raw.as_slice()
            };
            let decoded = frame::decode_reply(
                payload,
                &self.loaded.descriptor.framing,
                self.unit,
                &request,
            );
            if modbus_tcp && decoded.is_err() && payload.get(..2) != request.get(..2) {
                // The answer to another transaction: this request's own answer may still come.
                self.tainted = true;
            }
            let values = match decoded {
                Ok(frame::Response::SlcanRefused) => {
                    self.log(received(
                        ErrorKind::Rejected,
                        human_text!("SLCAN BEL", "SLCAN의 BEL 응답(거부)"),
                        raw.clone(),
                    ));
                    return Ok(Answer {
                        outcome: Outcome::Rejected,
                        values: Vec::new(),
                        raw,
                        sent: request,
                    });
                }
                Ok(frame::Response::DeviceRefused(code)) => {
                    self.log(received(
                        ErrorKind::Rejected,
                        if modbus_tcp {
                            human_text!(
                                "Modbus TCP exception {code}",
                                "Modbus TCP 예외 응답 {code}"
                            )
                        } else {
                            human_text!("RTU exception {code}", "RTU 예외 응답 {code}")
                        },
                        raw.clone(),
                    ));
                    return Ok(Answer {
                        outcome: Outcome::Rejected,
                        values: Vec::new(),
                        raw,
                        sent: request,
                    });
                }
                Ok(frame::Response::Body(body)) => {
                    if self.receive_can_frame(body, &raw)? {
                        continue;
                    }
                    let value_result = template::reply(
                        &reply.template,
                        body,
                        &reply.fields,
                        &reply.map,
                        &self.loaded.units,
                        frame::binary(&self.loaded.descriptor.framing),
                    );
                    if value_result.is_ok()
                        && self.streams.iter().any(|stream| {
                            template::reply(
                                &stream.reply.template,
                                body,
                                &stream.reply.fields,
                                &stream.reply.map,
                                &self.loaded.units,
                                false,
                            )
                            .is_ok()
                        })
                    {
                        return Err(received(
                            ErrorKind::OutcomeUnknown,
                            human_text!(
                                "line ambiguously matches a response and a stream",
                                "한 줄이 응답과 스트림 둘 다에 맞음"
                            ),
                            raw,
                        ));
                    }
                    if let Some(stream_result) = self.stream(body) {
                        stream_result.map_err(|mut error| {
                            error.received = Some(raw.clone());
                            error
                        })?;
                        continue;
                    }
                    value_result
                }
                Err(detail) => {
                    if self.loaded.descriptor.framing.kind == FramingKind::Slcan {
                        self.tainted = true;
                    }
                    Err(detail)
                }
            }
            .map_err(|detail| received(ErrorKind::OutcomeUnknown, detail, raw.clone()))?;
            return Ok(Answer {
                outcome: Outcome::Done,
                values,
                raw,
                sent: request,
            });
        }
    }
    fn receive(
        &mut self,
        mut length: Option<usize>,
        deadline: Instant,
        safety: bool,
    ) -> Result<Vec<u8>, Fault> {
        if self.port.channel.report_layouts().is_some() {
            loop {
                if let Err(error) = self.controls(deadline, safety, true) {
                    self.tainted = true;
                    return Err(error);
                }
                match self
                    .port
                    .channel
                    .read_report(deadline.min(Instant::now() + io::SLICE), false)
                {
                    Ok(Some(packet)) => return Ok(packet),
                    Err(e) if e.kind == TransportErrorKind::Timeout => continue,
                    Err(e) => {
                        self.tainted = true;
                        return Err(io::transport(e, true, Vec::new()));
                    }
                    Ok(None) => {
                        return Err(io::error(
                            ErrorKind::Io,
                            human_text!(
                                "blocking HID read returned no report",
                                "기다리는 HID 읽기가 보고서 없이 돌아옴"
                            ),
                        ));
                    }
                }
            }
        }
        let mut raw = std::mem::take(&mut self.idle_raw);
        loop {
            if let Err(mut error) = self.controls(deadline, safety, true) {
                self.tainted = true;
                error.received = Some(raw);
                return Err(error);
            }
            if raw.len() >= template::MAX_BYTES {
                return Err(received(
                    ErrorKind::OutcomeUnknown,
                    human_text!("reply exceeds byte bound", "응답이 바이트 한도를 넘음"),
                    raw,
                ));
            }
            let mut byte = [0];
            match self
                .port
                .channel
                .read(&mut byte, deadline.min(Instant::now() + io::SLICE))
            {
                Ok(1) => raw.push(byte[0]),
                Ok(_) => {
                    return Err(io::error(
                        ErrorKind::Io,
                        human_text!(
                            "channel returned an empty successful read",
                            "채널이 빈 읽기를 성공으로 돌려줌"
                        ),
                    ));
                }
                Err(error) if error.kind == TransportErrorKind::Timeout => continue,
                Err(error) => {
                    self.tainted = true;
                    return Err(io::transport(error, true, raw));
                }
            }
            if self.loaded.descriptor.framing.kind == FramingKind::ModbusRtu
                && raw.len() == 2
                && raw[1] & 0x80 != 0
            {
                length = Some(5);
            }
            if self.loaded.descriptor.framing.kind == FramingKind::ModbusTcp && raw.len() == 6 {
                // The MBAP length field frames the reply (an exception reply included): a
                // unit identifier and a PDU of 1..253 bytes.
                let following = usize::from(u16::from_be_bytes([raw[4], raw[5]]));
                if !(2..=frame::MAX_PDU + 1).contains(&following) {
                    self.tainted = true;
                    return Err(received(
                        ErrorKind::OutcomeUnknown,
                        human_text!(
                            "Modbus TCP reply length field is outside 2..254",
                            "Modbus TCP 응답의 길이 필드가 2..254 밖"
                        ),
                        raw,
                    ));
                }
                length = Some(6 + following);
            }
            if self.loaded.descriptor.framing.kind == FramingKind::Slcan && raw.last() == Some(&7) {
                if raw.len() == 1 {
                    return Ok(raw);
                }
                self.tainted = true;
                return Err(received(
                    ErrorKind::OutcomeUnknown,
                    human_text!(
                        "BEL inside partial SLCAN frame",
                        "끝나지 않은 SLCAN 프레임 안의 BEL"
                    ),
                    raw,
                ));
            }
            let complete = if let Some(length) = length {
                raw.len() == length
            } else {
                self.loaded
                    .descriptor
                    .framing
                    .terminator
                    .as_ref()
                    .is_some_and(|end| raw.ends_with(end.value.as_bytes()))
            };
            if complete {
                if length.is_some() {
                    let mut extra = vec![0; template::MAX_BYTES - raw.len()];
                    let count = self
                        .port
                        .channel
                        .read_available(&mut extra, deadline)
                        .map_err(|e| io::transport(e, true, raw.clone()))?;
                    if count != 0 {
                        raw.extend_from_slice(&extra[..count]);
                        self.tainted = true;
                        return Err(received(
                            ErrorKind::OutcomeUnknown,
                            human_text!(
                                "reply is longer than its declared frame",
                                "응답이 선언한 프레임보다 긺"
                            ),
                            raw,
                        ));
                    }
                }
                return Ok(raw);
            }
        }
    }
    /// Called only after the complete frame passed the descriptor's framing checks.
    fn receive_can_frame(&mut self, body: &[u8], raw: &[u8]) -> Result<bool, Fault> {
        if self.loaded.descriptor.framing.kind != FramingKind::Slcan
            || !crate::slcan::bus_frame(body)
        {
            return Ok(false);
        }
        if let Some(result) = self.stream(body) {
            result.map_err(|mut error| {
                error.received = Some(raw.to_vec());
                error
            })?;
        } else {
            self.unclaimed_can_frames = self.unclaimed_can_frames.saturating_add(1);
            let (count, hex) = (self.unclaimed_can_frames, format::hex(raw));
            self.port.output.try_send(DriverOutput::Log(device::Log {
                level: Known::Known(device::LogLevel::Info),
                text: io::wire_text(human_text!(
                    "unclaimed CAN frame {count} received_hex={hex}",
                    "받을 구독이 없는 CAN 프레임, {count}번째 received_hex={hex}"
                )),
            }))?;
        }
        Ok(true)
    }
    fn stream(&self, body: &[u8]) -> Option<Result<(), Fault>> {
        let mut matched = Vec::new();
        for stream in &self.streams {
            if let Ok(values) = template::reply(
                &stream.reply.template,
                body,
                &stream.reply.fields,
                &stream.reply.map,
                &self.loaded.units,
                false,
            ) {
                matched.push((stream, values));
            }
        }
        if matched.is_empty() {
            if self.streams.iter().any(|stream| matches!(stream.reply.template.parts.first().map(|part| &part.value), Some(hbs_bench::template::TemplatePart::Literal(prefix)) if !prefix.is_empty() && body.starts_with(prefix.as_bytes()))) {
                return Some(Err(received(
                    ErrorKind::OutcomeUnknown,
                    human_text!(
                        "malformed declared stream line",
                        "선언한 스트림 줄의 꼴이 맞지 않음"
                    ),
                    body.to_vec(),
                )));
            }
            return None;
        }
        let bus_frame = self.loaded.descriptor.framing.kind == FramingKind::Slcan
            && crate::slcan::bus_frame(body);
        if matched.len() > 1 && !bus_frame {
            return Some(Err(io::rejected(human_text!(
                "stream line matches multiple subscriptions",
                "스트림 줄 하나가 여러 구독에 맞음"
            ))));
        }
        Some((|| -> Result<(), Fault> {
            let arrived = hbs_adapter::stamp().map_err(|e| {
                let words = io::adapter_words(&e);
                io::error(
                    ErrorKind::Io,
                    LocalizedText {
                        english: format!("stream clock: {}", words.english),
                        korean: format!("스트림 시계를 읽지 못함: {}", words.korean),
                    },
                )
            })?;
            for (stream, values) in matched {
                let data = values
                    .iter()
                    .map(|(name, value)| {
                        device::data_to_wire(value)
                            .map(|value| (name.as_str().into(), value))
                            .map_err(|e| {
                                io::rejected(io::wire_words("stream value", "스트림 값", &e))
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                self.port
                    .output
                    .try_send(DriverOutput::Sample(StreamSample {
                        subscription: stream.id.clone(),
                        earliest: None,
                        arrived,
                        origin: stream.reply.origin,
                        data,
                    }))?;
            }
            Ok(())
        })())
    }
    fn idle_stream(&mut self, deadline: Option<Instant>) -> Result<(), Fault> {
        for _ in 0..template::MAX_BYTES {
            let mut byte = [0];
            match self.port.channel.read_available(
                &mut byte,
                deadline.unwrap_or_else(|| Instant::now() + io::SLICE),
            ) {
                Ok(0) => return Ok(()),
                Ok(_) => self.idle_raw.push(byte[0]),
                Err(e)
                    if deadline.is_none()
                        && e.kind == TransportErrorKind::Timeout
                        && e.transferred == 0
                        && !e.header_sent =>
                {
                    return Ok(());
                }
                Err(e) => return Err(io::transport(e, true, std::mem::take(&mut self.idle_raw))),
            }
            if self.loaded.descriptor.framing.kind == FramingKind::Slcan
                && self.idle_raw.last() == Some(&7)
            {
                return Err(received(
                    ErrorKind::OutcomeUnknown,
                    human_text!("unsolicited SLCAN BEL", "요청하지 않은 SLCAN의 BEL"),
                    std::mem::take(&mut self.idle_raw),
                ));
            }
            if self.idle_raw.len() >= template::MAX_BYTES {
                return Err(io::rejected(human_text!(
                    "stream line exceeds byte bound",
                    "스트림 줄이 바이트 한도를 넘음"
                )));
            }
            if self
                .loaded
                .descriptor
                .framing
                .terminator
                .as_ref()
                .is_some_and(|end| self.idle_raw.ends_with(end.value.as_bytes()))
            {
                let raw = std::mem::take(&mut self.idle_raw);
                let frame::Response::Body(body) =
                    frame::decode(&raw, &self.loaded.descriptor.framing, self.unit, None).map_err(
                        |reason| received(ErrorKind::OutcomeUnknown, reason, raw.clone()),
                    )?
                else {
                    return Err(io::rejected(human_text!(
                        "stream has no line body",
                        "스트림에 줄 본문이 없음"
                    )));
                };
                if self.receive_can_frame(body, &raw)? {
                    continue;
                }
                self.stream(body).ok_or_else(|| {
                    received(
                        ErrorKind::OutcomeUnknown,
                        human_text!("unmatched stream line", "맞는 구독이 없는 스트림 줄"),
                        raw.clone(),
                    )
                })??;
            }
        }
        Ok(())
    }
    fn pending_bytes(&mut self, deadline: Instant) -> Result<(), Fault> {
        let can = self.loaded.descriptor.framing.kind == FramingKind::Slcan;
        if can || !self.streams.is_empty() {
            if let Err(mut error) = self.idle_stream(Some(deadline)) {
                self.tainted = true;
                error.kind = ErrorKind::NotSent;
                return Err(error);
            }
            if !self.idle_raw.is_empty() && !(can && crate::slcan::bus_frame(&self.idle_raw)) {
                return Err(received(
                    ErrorKind::NotSent,
                    human_text!(
                        "unfinished stream line before exchange",
                        "주고받기 전에 끝나지 않은 스트림 줄"
                    ),
                    self.idle_raw.clone(),
                ));
            }
            return Ok(());
        }
        if self.port.channel.report_layouts().is_some() {
            if let Some(packet) = self.port.channel.read_report(deadline, true).map_err(|e| {
                self.tainted = true;
                io::transport(e, false, Vec::new())
            })? {
                self.tainted = true;
                return Err(received(
                    ErrorKind::NotSent,
                    human_text!(
                        "unsolicited HID report before exchange",
                        "주고받기 전에 요청하지 않은 HID 보고서"
                    ),
                    packet,
                ));
            }
            return Ok(());
        }
        let mut raw = vec![0; template::MAX_BYTES];
        let count = self
            .port
            .channel
            .read_available(&mut raw, deadline)
            .map_err(|e| io::transport(e, false, Vec::new()))?;
        if count == 0 {
            return Ok(());
        }
        raw.truncate(count);
        self.tainted = true;
        Err(received(
            ErrorKind::NotSent,
            human_text!(
                "unsolicited or late bytes before exchange",
                "주고받기 전에 요청하지 않았거나 늦게 온 바이트"
            ),
            raw,
        ))
    }
}

#[cfg(test)]
mod controls_tests {
    use super::*;
    use std::sync::mpsc;

    /// A2 F11: a health query still owns the stream. Kick can pass the waiting safety
    /// writes; both safety entries stay queued, in their received order, without a rejection.
    #[test]
    fn pending_reply_preserves_safety_exchanges_until_the_main_loop_takes_them() {
        let (tx, rx) = mpsc::sync_channel(io::DEVICE_QUEUE_MAX);
        let mut pending = VecDeque::new();
        let mut responses = Vec::new();
        let action = |byte| Action {
            bytes: vec![byte],
            reply: None,
            auxiliaries: false,
        };
        let sent = Arc::new(crate::io::SafeWrite::default());
        for work in [
            Work::Safe(action(1), Arc::clone(&sent)),
            Work::Exchange(action(2)),
            Work::Kick(action(3)),
        ] {
            let (reply, response) = mpsc::sync_channel(1);
            responses.push(response);
            tx.send(Job {
                call: None,
                work,
                deadline: Instant::now() + Duration::from_secs(1),
                safety: true,
                reply,
            })
            .unwrap();
        }
        assert!(
            matches!(next_control(&mut pending,&rx),Ok(Job{work:Work::Kick(action),..}) if action.bytes==[3])
        );
        assert!(matches!(
            next_control(&mut pending, &rx),
            Err(TryRecvError::Empty)
        ));
        for response in &responses[..2] {
            assert!(matches!(response.try_recv(), Err(TryRecvError::Empty)));
        }
        assert!(matches!(
            pending.pop_front(),
            Some(Job { work: Work::Safe(action, marker), .. })
                if action.bytes == [1] && Arc::ptr_eq(&marker, &sent)
        ));
        assert!(matches!(
            pending.pop_front(),
            Some(Job { work: Work::Exchange(action), .. }) if action.bytes == [2]
        ));
    }
}

#[cfg(test)]
mod numbering_tests {
    use super::*;

    /// FX-FMT F3: only a write that may have reached the device takes a transaction number.
    #[test]
    fn a_request_that_ended_before_its_write_takes_no_transaction_number() {
        // Mutation: the number is taken before the write's outcome is known, a request that
        // was never written uses a number, or a partly written one gives its number back.
        // MBAP of a 04 Read Input Registers request, unit 0xFF, transaction still zero.
        let request = [0, 0, 0, 0, 0, 6, 0xff, 4, 0, 0x10, 0, 1];
        let not_sent = || {
            Err(io::error(
                ErrorKind::NotSent,
                human_text!("absolute exchange deadline", "주고받기의 절대 기한이 지남"),
            ))
        };
        let mut wire = Vec::new();
        let (last, refused) = numbered_write(0, &request, |_| not_sent());
        assert_eq!(last, 0);
        assert_eq!(refused.unwrap_err().kind, ErrorKind::NotSent);
        let (last, written) = numbered_write(last, &request, |bytes| {
            wire.push(bytes.to_vec());
            Ok(())
        });
        assert_eq!(last, 1);
        assert_eq!(written.unwrap()[..2], [0, 1]);
        let (last, partial) = numbered_write(last, &request, |bytes| {
            wire.push(bytes.to_vec());
            Err(io::error(
                ErrorKind::OutcomeUnknown,
                human_text!("partial write", "일부만 씀"),
            ))
        });
        assert_eq!(last, 2);
        assert_eq!(partial.unwrap_err().kind, ErrorKind::OutcomeUnknown);
        assert_eq!(
            wire.iter()
                .map(|bytes| bytes[..2].to_vec())
                .collect::<Vec<_>>(),
            [[0, 1], [0, 2]]
        );
        // After 0xFFFF the next written request is 0; a refused one in between changes nothing.
        let (last, _) = numbered_write(0xffff, &request, |_| not_sent());
        assert_eq!(last, 0xffff);
        let (last, written) = numbered_write(last, &request, |_| Ok(()));
        assert_eq!((last, written.unwrap()[..2].to_vec()), (0, vec![0, 0]));
        // A request too short to hold a header is refused before any write.
        let (last, refused) = numbered_write(5, &request[..7], |_| panic!("written"));
        assert_eq!((last, refused.unwrap_err().kind), (5, ErrorKind::Rejected));
    }
}
