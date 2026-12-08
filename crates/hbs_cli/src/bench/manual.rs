//! Durable evidence for one explicit request on the resident connection.
use super::{
    error,
    execute::Bound,
    interactive::{Live, refused},
    selection::Selection,
    service::Response,
};
use crate::CliError;
use hbs_record::{
    ArmingHeader, BenchHeader, BenchRefusalKind, DutRef, EventBody, Header, InputKind, InputRef,
    LineOutcome, ManualEvent, ManualMember, ManualOutcome, PackUnit, PathKind, ReadCause, RoleRef,
    RunFlag, Tool,
};
use hbs_rpc::Id;
use hbs_run_store::RunStore;
use hbs_schema::{ClockName, Name, Nanos, Source};
use hbs_wire::{Known, control as c};
use std::{path::Path, time::SystemTime};

/// Facts captured at equipment opening, reused for authored and manual run headers.
pub(super) struct Binding {
    roles: Vec<RoleRef>,
    bench: BenchHeader,
    arming: ArmingHeader,
}
impl Binding {
    pub fn from_opened(selection: &Selection, bound: &Bound) -> Result<Self, CliError> {
        let session = &bound.session;
        let mut identities = Vec::new();
        let mut roles = Vec::new();
        for device in &session.devices {
            identities.push(super::execute::identity_of(
                device.name.as_str(),
                &device.expected,
                &device.reported,
                selection
                    .layers
                    .iter()
                    .find(|layer| layer.device == device.name),
            ));
            let driver = selection
                .bench
                .devices
                .iter()
                .find(|d| d.name == device.name)
                .ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "No driver declaration of the opened device",
                        "열린 장비의 드라이버 선언 없음"
                    ))
                })?;
            for route in bound.routes.iter().filter(|r| r.device == device.name) {
                roles.push(RoleRef {
                    role: route.role.clone(),
                    type_id: route.type_id.clone(),
                    source: Source::Bench,
                    driver: Some(driver.driver.value.as_str().into()),
                    verification: device.verification.clone(),
                });
            }
        }
        Ok(Self {
            roles,
            bench: BenchHeader {
                devices: identities,
            },
            arming: ArmingHeader {
                rehearsal: false,
                permit: None,
                fingerprint: session.fingerprint.clone(),
                jobs: session.connections.iter().map(|c| c.job.clone()).collect(),
            },
        })
    }
    pub fn stamp(self, header: &mut Header) {
        for role in self.roles {
            if let Some(old) = header.roles.iter_mut().find(|r| r.role == role.role) {
                *old = role;
            } else {
                header.roles.push(role);
            }
        }
        header.bench = Some(Box::new(self.bench));
        header.arming = Some(Box::new(self.arming));
    }
}
pub(super) struct Active {
    pub id: Id,
    pub directory: String,
    pub store: Option<RunStore>,
    pub result: Option<c::ManualResult>,
    /// UXR-C4: the request asked for the values it reads.
    pub values: bool,
    /// The values of the `read` event this request recorded, as they go on the wire: filled
    /// when the event is recorded, so the answer holds what the record holds.
    pub readings: Vec<c::MonitorReading>,
}
impl Active {
    /// Keeps what a `read` event of this request recorded (`cause=manual`, outside a step), when
    /// the request asked for it.
    pub fn recorded(&mut self, body: &EventBody) {
        if let EventBody::Read(read) = body
            && self.values
            && read.cause == ReadCause::Manual
            && read.step.is_none()
        {
            self.readings = read
                .values
                .iter()
                .map(|field| {
                    crate::monitor::observed(&read.role, &read.reading, field, Source::Bench)
                })
                .collect();
        }
    }
    /// The answer of this request, from its end's event `number` of the record. The values it
    /// read are on a completed read's answer alone; an answer of any other outcome has none.
    pub fn complete(&mut self, event: &ManualEvent, number: u64) -> Result<(), CliError> {
        let mut answer = result(event, &self.directory, number)?;
        if self.values && answer.outcome == Known::Known(c::ManualCompletion::Done) {
            answer.readings = Some(std::mem::take(&mut self.readings));
        }
        self.result = Some(answer);
        Ok(())
    }
}
struct Idle {
    store: RunStore,
    header: Header,
}
pub(super) struct Prepared {
    pub request: c::ManualRequest,
    pub call: hbs_engine::manual::Request,
    idle: Option<Idle>,
}
impl Prepared {
    pub fn new(
        request: c::ManualRequest,
        selection: &Selection,
        binding: Binding,
        version: &str,
    ) -> Result<Self, CliError> {
        let role = match (&request.target, selection.files.manual.as_deref()) {
            (c::ManualTarget::Role(raw), None) => Name::new(raw).ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "The manual role is not a name",
                    "수동 역할의 이름 오류"
                ))
            })?,
            (target, Some(scope)) if target == &scope.target => {
                Name::new(&scope.role).ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "The role of the manual session is not a name",
                        "수동 세션 역할 이름 오류"
                    ))
                })?
            }
            _ => {
                return Err(error(hbs_schema::human_text!(
                    "The endpoint or limits chosen differ from the manual session approved at the connection",
                    "직접 선택한 끝점 또는 한계가 연결 때 승인한 수동 세션과 다름",
                )));
            }
        };
        let bound = binding
            .roles
            .iter()
            .find(|r| r.role == role)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "The opened wiring has no manual role",
                    "열린 배선에 수동 역할 없음"
                ))
            })?;
        let registry = &selection.registry.snapshot.registry;
        let kind = registry.type_by_id(&bound.type_id).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "No type declaration of the chosen role",
                "선택한 역할의 타입 선언 없음"
            ))
        })?;
        let name = Name::new(&request.member).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "The manual member is not a name",
                "수동 멤버 이름 오류"
            ))
        })?;
        let member = match &request.kind {
            Known::Known(op) => op.member(name),
            Known::Unrecognized(raw) => return Err(error(crate::text::value_unknown(raw))),
        };
        let params = match &member {
            ManualMember::Read(n) => {
                &kind
                    .reading(n)
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "No declared reading",
                            "선언된 읽기 없음"
                        ))
                    })?
                    .params
            }
            ManualMember::Verb(n) => {
                &kind
                    .verb(n)
                    .ok_or_else(|| {
                        error(hbs_schema::human_text!(
                            "No declared verb",
                            "선언된 동사 없음"
                        ))
                    })?
                    .params
            }
        };
        let mut args = Vec::new();
        for (raw, val) in &request.args {
            let param = params
                .iter()
                .find(|p| p.name.as_str() == raw)
                .ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "Undeclared manual argument · {raw}",
                        "선언되지 않은 수동 인자 · {raw}"
                    ))
                })?;
            let typed = hbs_wire::device::arg_from_wire(val, &param.value_type, registry.units())
                .map_err(|why| {
                error(hbs_schema::human_text!(
                    |lang| "Manual argument {raw} · {}",
                    "수동 인자 {raw} · {}",
                    crate::text::value_fault_in(lang, &why)
                ))
            })?;
            args.push((param.name.clone(), typed));
        }
        let (halted_token, idle) = match &request.at {
            c::ManualAt::Idle { output_parent } => {
                let root = Path::new(output_parent);
                if !root.is_absolute() {
                    return Err(error(hbs_schema::human_text!(
                        "The manual record output needs an absolute path",
                        "수동 기록 출력의 절대 경로 필요"
                    )));
                }
                (
                    None,
                    Some(Idle::prepare(root, selection, binding, version)?),
                )
            }
            c::ManualAt::Halted { token, .. } => (Some(*token), None),
        };
        let call = hbs_engine::manual::Request {
            session: request.session,
            revision: request.revision,
            halted_token,
            role,
            member,
            args,
            now: Nanos(0),
        };
        Ok(Self {
            request,
            call,
            idle,
        })
    }
    pub fn attach(
        mut self,
        live: &mut Live<'_>,
        id: Id,
        intervention: bool,
    ) -> Result<(), CliError> {
        let store = if let Some(mut idle) = self.idle.take() {
            if intervention {
                idle.header
                    .flags
                    .push(RunFlag::ManualIntervention.as_str().into());
            }
            idle.store
                .append(&EventBody::Header(idle.header))
                .map_err(CliError::Store)?;
            for event in live.manual_history() {
                idle.store.append(event).map_err(CliError::Store)?;
            }
            Some(idle.store)
        } else {
            None
        };
        let dir = store
            .as_ref()
            .or_else(|| live.running.as_ref().map(|r| &r.store))
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No record folder of the manual operation",
                    "수동 조작의 기록 폴더 없음"
                ))
            })?
            .folder();
        let directory = dir
            .to_str()
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "The manual record path cannot be sent on the control channel",
                    "수동 기록 경로를 제어 통로에 보낼 수 없음"
                ))
            })?
            .to_owned();
        live.manual = Some(Active {
            id,
            directory,
            store,
            result: None,
            values: self.request.values == Some(true),
            readings: Vec::new(),
        });
        Ok(())
    }
    /// Ends a prepared idle manual record with the refusal `kind`. The record keeps the Korean
    /// form of `reason`: a record carries no language ([`super::interactive::recorded`]).
    pub fn cancel(
        self,
        kind: BenchRefusalKind,
        reason: &hbs_schema::language::LocalizedText,
    ) -> Result<(), CliError> {
        if let Some(mut idle) = self.idle {
            for event in [
                EventBody::Header(idle.header),
                refused(kind, reason.korean.clone()),
                EventBody::Tail,
            ] {
                idle.store.append(&event).map_err(CliError::Store)?;
            }
        }
        Ok(())
    }
}
impl Idle {
    fn prepare(
        root: &Path,
        selection: &Selection,
        binding: Binding,
        version: &str,
    ) -> Result<Self, CliError> {
        let leaf = selection.chain.files.first().ok_or_else(|| {
            error(hbs_schema::human_text!(
                "No DUT input of the manual record",
                "수동 기록의 DUT 입력 없음"
            ))
        })?;
        let registry = &selection.registry.snapshot.registry;
        let started_utc = crate::utc::started_utc(SystemTime::now());
        let mut store = crate::run::create_folder(root, &started_utc, Source::Bench)
            .map_err(|(e, _, _)| CliError::Store(e))?;
        let mut inputs = Vec::new();
        let mut add = |file: &hbs_files::InputFile, kind| -> Result<(), CliError> {
            let path = file
                .path
                .to_str()
                .ok_or_else(|| {
                    error(hbs_schema::human_text!(
                        "The path of a manual record input cannot be kept",
                        "수동 기록 입력의 경로를 보존할 수 없음"
                    ))
                })?
                .into();
            store
                .store_input(&file.bytes, &file.digest)
                .map_err(CliError::Store)?;
            inputs.push(InputRef {
                kind,
                path,
                input: file.digest.clone(),
            });
            Ok(())
        };
        for file in &selection.chain.files {
            add(file, InputKind::Dut)?;
        }
        // The header says each device value's layer: its inputs hold the bytes of both layers
        // after the profile chain, as a bench run's (record version 5, judgment J131). The
        // request was refused when they are not the connection's.
        add(&selection.shared, InputKind::Bench)?;
        if let Some(local) = &selection.local {
            add(local, InputKind::BenchLocal)?;
        }
        let mut types = Vec::new();
        for role in &binding.roles {
            if !types.contains(&role.type_id) {
                types.push(role.type_id.clone());
                let file = crate::run_inputs::type_file(
                    registry,
                    &selection.registry.packs,
                    &role.type_id,
                );
                add(&file, InputKind::Type)?;
            }
        }
        let scope = selection
            .files
            .manual
            .as_deref()
            .map(super::manual_scope::scope_file)
            .transpose()?;
        if let Some(file) = &scope {
            add(file, InputKind::ManualSession)?;
        }
        let dut = selection
            .chain
            .files
            .iter()
            .map(|f| f.digest.clone())
            .collect::<Vec<_>>();
        let content = &selection.registry.snapshot.content;
        let input_digest = hbs_files::run_inputs_digest(&hbs_files::RunInputs {
            tests: &[],
            dut: &dut,
            sim: None,
            imports: &[],
            procedure: None,
            listed: &[],
            registry: content,
        });
        let input_digest = scope.as_ref().map_or(input_digest.clone(), |s| {
            hbs_files::digest(
                format!(
                    "base {}\\nmanual_session {}\\n",
                    input_digest.as_str(),
                    s.digest.as_str()
                )
                .as_bytes(),
            )
        });
        let mut header = Header {
            arming: None,
            bench: None,
            // A manual session's record is no run a start asked for.
            started_by: None,
            record: hbs_record::RECORD_VERSION,
            protocol: hbs_wire::PROTOCOL,
            tool: Tool {
                name: crate::run::TOOL_NAME.into(),
                version: version.into(),
            },
            run: store.run().into(),
            started_utc,
            target: Source::Bench,
            clock: ClockName::Engine,
            checked: vec!["bench".into()],
            dut: DutRef {
                name: selection.dut.name.clone(),
                input: leaf.digest.clone(),
            },
            sim_model: None,
            registry: content.clone(),
            input_digest,
            // The paths of a manual record are the texts the bench selection was given: every
            // input says so (record version 3, FX-CLI5).
            path_kinds: vec![Some(PathKind::AsReceived); inputs.len()],
            inputs,
            roles: Vec::new(),
            flags: crate::run_inputs::pack_flags(registry),
            packs: crate::run_inputs::packs(registry),
            units: registry
                .pack_units()
                .iter()
                .map(|(pack, unit)| PackUnit {
                    pack: pack.clone(),
                    unit: unit.clone(),
                })
                .collect(),
            selection: Default::default(),
            images: Vec::new(),
            suite: None,
            secrets: None,
        };
        binding.stamp(&mut header);
        Ok(Self { store, header })
    }
}
impl Live<'_> {
    pub fn manual_position(&self, req: &c::ManualRequest) -> Result<(), CliError> {
        if req.session != self.report.session
            || self.report.revision != Some(req.revision)
            || self.report.closed
            || self.report.fingerprint.is_none()
        {
            return Err(error(hbs_schema::human_text!(
                "The bench generation or the observation revision of the manual operation changed",
                "수동 조작의 벤치 세대 또는 관찰 판이 달라짐"
            )));
        }
        let phase = &self.report.state;
        match &req.at {
            c::ManualAt::Idle { .. }
                if self.running.is_none()
                    && matches!(
                        phase,
                        Known::Known(
                            c::BenchPhase::Armed
                                | c::BenchPhase::Disarmed
                                | c::BenchPhase::SafeConfirmed
                        )
                    ) =>
            {
                Ok(())
            }
            c::ManualAt::Halted { run, .. }
                if self.running.as_ref().is_some_and(|r| r.store.run() == run)
                    && *phase == Known::Known(c::BenchPhase::Paused) =>
            {
                Ok(())
            }
            _ => Err(error(hbs_schema::human_text!(
                "The run position of the manual operation changed",
                "수동 조작의 실행 위치가 달라짐"
            ))),
        }
    }
    pub fn finish_manual(&mut self, ended: bool) -> Result<(), CliError> {
        if !ended && self.report.state == Known::Known(c::BenchPhase::MakingSafe) {
            return Ok(());
        }
        if !self
            .manual
            .as_ref()
            .is_some_and(|m| m.result.is_some() || ended)
        {
            return Ok(());
        }
        let Some(mut active) = self.manual.take() else {
            return Ok(());
        };
        let Some(result) = active.result.take() else {
            self.env.mail.reject(
                active.id,
                error(hbs_schema::human_text!(
                    "The completion of the manual operation cannot be confirmed",
                    "수동 조작 완료를 확인할 수 없음"
                )),
            );
            return Ok(());
        };
        if let Some(store) = &mut active.store
            && let Err(e) = store.append(&EventBody::Tail)
        {
            let reason = CliError::Store(e);
            self.env
                .mail
                .reject(active.id, error(super::localized(&reason)));
            return Err(reason);
        }
        self.env.mail.reply(active.id, Response::Manual(result));
        Ok(())
    }
}
fn result(event: &ManualEvent, directory: &str, number: u64) -> Result<c::ManualResult, CliError> {
    use c::ManualCompletion as M;
    let (outcome, detail) = match &event.outcome {
        ManualOutcome::Requested => {
            return Err(error(hbs_schema::human_text!(
                "The manual request has no result yet",
                "수동 요청에 아직 결과가 없음"
            )));
        }
        ManualOutcome::Refused(r) => (
            M::GuardRefused,
            Some(hbs_schema::Detail {
                kind: r.as_str().into(),
                text: None,
            }),
        ),
        ManualOutcome::Issued { outcome, detail } => (
            match outcome {
                LineOutcome::Done => M::Done,
                LineOutcome::NotSent => M::NotSent,
                LineOutcome::DeviceRejected => M::DeviceRejected,
                LineOutcome::AdapterRejected => M::AdapterRejected,
                LineOutcome::Failed => M::Failed,
                LineOutcome::Unknown => M::Unknown,
            },
            detail.clone(),
        ),
    };
    Ok(c::ManualResult {
        session: event.session,
        directory: directory.into(),
        number,
        outcome: Known::Known(outcome),
        detail,
        readings: None,
    })
}
