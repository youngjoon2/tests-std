//! The sessions of the twins as bundle E serves them (`hbs_wire.md`, "P3-C2"; `hbs_sim.md`,
//! "P3-N2S"): the start, the update, the read and the stop, what a safe plan's session entry
//! does, and the one `device.session_event` of a session that ended by itself.
//!
//! A session is known by the id the host gave its start, until its device is closed. The world
//! keeps its state; the table here only says which handle an id is. None of these calls moves the
//! time or produces an event of the world, so a session ends by itself only at a change instant
//! of `sim.advance`.

use hbs_catalog::session::SessionState;
use hbs_rpc::RawValue;
use hbs_schema::language::LocalizedText;
use hbs_schema::{ClockName, Name, TimeInterval, human_text};
use hbs_sim::session::{SessionError, SessionHandle, TwinSessionReply};
use hbs_sim::{SimError, TwinReply, TwinValue};
use hbs_wire::Known;
use hbs_wire::device::{Body, Outcome, SafeReasonKind, ValueOut};
use hbs_wire::session::{
    SessionEvent, SessionRead, SessionReply, SessionStart, SessionStop, SessionUpdate,
};

use super::{
    ENDPOINT, OpenDevice, Refusal, Session, arguments, check_channel, encode, encode_after_change,
    no_answer, no_artifact_dir, not_open, open_device, out_values, rejected, twin_refuses,
    wrong_endpoint,
};
use crate::safety;
use crate::stream::Outgoing;
use crate::text;

/// A session of an open device: its declared name and the world's handle.
pub struct DeviceSession {
    session: Name,
    handle: SessionHandle,
}

/// A session the host has not seen end: one that may still send its event.
pub struct LiveSession {
    device: String,
    id: String,
    handle: SessionHandle,
}

/// What became of a safe plan's session entry.
pub struct SafeStop {
    /// The stop was carried out now.
    pub commanded: bool,
    /// What is known of the session after the entry; `unknown` for an id no start gave.
    pub state: SessionState,
    /// Why a stop that was tried was not carried out.
    pub reason: Option<(SafeReasonKind, LocalizedText)>,
}

impl Session {
    /// `device.session_start`. The checks in the order of section 22: the device, the endpoint,
    /// the channel and the folder for artifacts (`rejected`), a session the type declares
    /// (`unsupported`), an id this device has no session of and the arguments (`rejected`), and
    /// the world last. `call` and `deadline_ms` are not looked at.
    pub(super) fn session_start(
        &mut self,
        request: SessionStart,
    ) -> Result<Box<RawValue>, Refusal> {
        let Some(device) = self.devices.get_mut(&request.device) else {
            return Err(not_open(&request.device));
        };
        if request.endpoint != ENDPOINT {
            return Err(wrong_endpoint(&request.endpoint));
        }
        check_channel(request.channel.as_deref(), device, &request.device)?;
        no_artifact_dir(request.artifact_dir.as_deref())?;
        let role = &self.roles[device.role];
        let Some(declared) =
            Name::new(&request.session).and_then(|name| role.device_type.session(&name))
        else {
            return Err(Refusal::Unsupported);
        };
        if device.sessions.contains_key(&request.session_id) {
            let (id, device) = (&request.session_id, &request.device);
            return Err(rejected(human_text!(
                "device {device} already has session {id}",
                "장치 {device}에 이미 있는 세션: {id}"
            )));
        }
        let args = arguments(
            ("session", "세션"),
            &declared.name,
            &declared.params,
            &request.args,
            &self.units,
        )?;
        let reply = self.world.session_start(&role.name, &declared.name, &args);
        let (handle, state, values) = carried_out(reply)?;
        device.sessions.insert(
            request.session_id.clone(),
            DeviceSession {
                session: declared.name.clone(),
                handle,
            },
        );
        self.live_sessions.push(LiveSession {
            device: request.device,
            id: request.session_id,
            handle,
        });
        self.session_changed(state, values)
    }

    /// `device.session_update`: the arguments the session's declaration updates. A session that
    /// has ended, also by itself before the request came, is answered `done` with its end state
    /// (`hbs_cli.md`, "P3-C2").
    pub(super) fn session_update(
        &mut self,
        request: SessionUpdate,
    ) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        let known = known_session(device, &request.device, &request.session_id)?;
        let handle = known.handle;
        let Some(declared) = self.roles[device.role].device_type.session(&known.session) else {
            return Err(Refusal::Unsupported);
        };
        for (name, _) in &request.args {
            if !declared.update.iter().any(|known| known.as_str() == name) {
                let session = declared.name.as_str();
                return Err(rejected(human_text!(
                    "argument {name} cannot be updated in session {session}",
                    "세션 {session}의 갱신이 바꾸지 않는 인자: {name}"
                )));
            }
        }
        let args = arguments(
            ("session", "세션"),
            &declared.name,
            &declared.params,
            &request.args,
            &self.units,
        )?;
        if let Some(state) = self.world.session_state(handle)
            && state != SessionState::Running
        {
            return encode(&answer(state, Vec::new()));
        }
        let (_, state, values) = carried_out(self.world.session_update(handle, &args))?;
        self.session_changed(state, values)
    }

    /// `device.session_read`: the state, and the fields of a session that runs.
    pub(super) fn session_read(&self, request: SessionRead) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        let known = known_session(device, &request.device, &request.session_id)?;
        let (_, state, values) = carried_out(self.world.session_read(known.handle))?;
        let values = out_values(values, self.world.now()).map_err(Refusal::Rejected)?;
        encode(&answer(state, values))
    }

    /// `device.session_stop`: a session that has ended already answers its end state.
    pub(super) fn session_stop(&mut self, request: SessionStop) -> Result<Box<RawValue>, Refusal> {
        let device = open_device(&self.devices, &request.device)?;
        let known = known_session(device, &request.device, &request.session_id)?;
        let (_, state, values) = carried_out(self.world.session_stop(known.handle))?;
        self.session_changed(state, values)
    }

    /// The session entry of a safe plan: stops the session `id` of `device` when it runs. One
    /// that has ended is left as it ended, and an id no start gave is not known.
    pub(super) fn safe_stop(&mut self, device: &str, id: &str) -> SafeStop {
        let handle = self
            .devices
            .get(device)
            .and_then(|device| device.sessions.get(id))
            .map(|known| known.handle);
        let state_of = |world: &hbs_sim::World| {
            handle
                .and_then(|handle| world.session_state(handle))
                .unwrap_or(SessionState::Unknown)
        };
        let before = state_of(&self.world);
        let Some(handle) = handle.filter(|_| before == SessionState::Running) else {
            return SafeStop {
                commanded: false,
                state: before,
                reason: None,
            };
        };
        let reason = safety::reason(&as_call(self.world.session_stop(handle)));
        SafeStop {
            commanded: reason.is_none(),
            state: state_of(&self.world),
            reason,
        }
    }

    /// Stops the sessions of `device`, which is being closed: nothing is told of them any more.
    pub(super) fn end_sessions(&mut self, device: &str) -> Result<(), Refusal> {
        for live in self
            .live_sessions
            .extract_if(.., |live| live.device == device)
        {
            carried_out(self.world.session_stop(live.handle))?;
        }
        Ok(())
    }

    /// Whether a session ended by itself at the instant the world stands at (V8): its event is
    /// not sent yet.
    pub(super) fn a_session_finished(&self) -> bool {
        self.live_sessions
            .iter()
            .any(|live| self.world.session_state(live.handle) == Some(SessionState::Finished))
    }

    /// The events of the sessions that ended by themselves at the instant the world stands at, in
    /// the order the sessions were started (V7). A `sim.advance` stops at such an instant (V8), so
    /// they ended now. An end a request made has no event.
    pub(super) fn session_events(&mut self) -> Result<Vec<Outgoing>, LocalizedText> {
        let now = self.world.now();
        let world = &self.world;
        let mut events = Vec::new();
        let ended = self.live_sessions.extract_if(.., |live| {
            world.session_state(live.handle) != Some(SessionState::Running)
        });
        for live in ended {
            if world.session_state(live.handle) != Some(SessionState::Finished) {
                continue;
            }
            let event = SessionEvent {
                device: live.device,
                session_id: live.id,
                // A session has one event (`hbs_link.md`, "P3-C2A", SE1).
                seq: 1,
                state: Known::Known(SessionState::Finished),
                t: TimeInterval {
                    earliest: Some(now),
                    latest: now,
                },
                clock: Known::Known(ClockName::Virtual),
                detail: None,
            };
            let params = event.encode().map_err(|error| {
                human_text!(
                    |lang| "the event of session {} cannot be written: {}",
                    "세션 {}의 사건을 쓸 수 없음: {}",
                    event.session_id,
                    text::wire_error(&error).text(lang)
                )
            })?;
            events.push(Outgoing::Session { params });
        }
        Ok(events)
    }

    /// The answer of a call that changed the world (H51).
    fn session_changed(
        &self,
        state: SessionState,
        values: Vec<TwinValue>,
    ) -> Result<Box<RawValue>, Refusal> {
        let values = out_values(values, self.world.now()).map_err(Refusal::Broken)?;
        encode_after_change(&answer(state, values))
    }
}

/// The session `id` of an open device.
fn known_session<'a>(
    device: &'a OpenDevice,
    device_id: &str,
    id: &str,
) -> Result<&'a DeviceSession, Refusal> {
    device.sessions.get(id).ok_or_else(|| {
        rejected(human_text!(
            "session {id} of device {device_id} is not known",
            "장치 {device_id}의 모르는 세션: {id}"
        ))
    })
}

/// What a call of a session the world carried out gave, or why the request is refused. Nothing
/// changed then.
fn carried_out(
    reply: Result<TwinSessionReply, SessionError>,
) -> Result<(SessionHandle, SessionState, Vec<TwinValue>), Refusal> {
    match reply {
        Ok(TwinSessionReply::Done {
            handle,
            state,
            values,
        }) => Ok((handle, state, values)),
        Ok(TwinSessionReply::Unsupported) => Err(Refusal::Unsupported),
        Ok(TwinSessionReply::Rejected { detail }) => Err(twin_refuses(&detail)),
        Err(SessionError::Sim(error)) => Err(no_answer(&error)),
    }
}

/// The answer of a session's stop as that of a verb, for the reason of a safe plan's entry.
fn as_call(reply: Result<TwinSessionReply, SessionError>) -> Result<TwinReply, SimError> {
    match reply {
        Ok(TwinSessionReply::Done { values, .. }) => Ok(TwinReply::Done { values }),
        Ok(TwinSessionReply::Unsupported) => Ok(TwinReply::Unsupported),
        Ok(TwinSessionReply::Rejected { detail }) => Ok(TwinReply::Rejected { detail }),
        Err(SessionError::Sim(error)) => Err(error),
    }
}

/// The result body of a call that was carried out. A reply without a field has no `values`.
fn answer(state: SessionState, values: Vec<(String, ValueOut)>) -> SessionReply {
    SessionReply {
        outcome: Known::Known(Outcome::Done),
        state: Known::Known(state),
        values: (!values.is_empty()).then_some(values),
        artifacts: None,
    }
}
