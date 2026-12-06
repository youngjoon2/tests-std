//! Bind only the equipment selected by the fitted plan, before giving the engine the session.
use super::{BenchDriver, DriverHost, connection, drive, error, line, target};
use crate::{BenchRunRequest, CliError, Install, loader::Inputs, session::Host};
use hbs_bench::{
    Bench, DeviceDecl, EndpointDecl, IdentityNote, IdentityState, ReportedIdentity, RoleType,
};
use hbs_engine::{
    Engine, OpenedRole, RunConfig, RunTarget, SessionConnection, SessionDescription, SessionDevice,
    SessionPermit, SessionShape,
};
use hbs_link::{DeviceBinding, RestartDevice, RestartPlan, reply};
use hbs_machine_store::read::StoreRoot;
use hbs_record::{
    ArmingHeader, BenchHeader, DeviceIdentity, EventBody, Header, IdentityLabel, IdentityReport,
    JobCheck, PreflightRefusal, RefusalStage, Refused,
};
use hbs_schema::Name;
use std::sync::Arc;

pub(super) struct Route {
    pub role: Name,
    pub device: Name,
    pub opened: reply::Opened,
    pub type_id: hbs_schema::TypeId,
    pub per_channel: bool,
    /// Whether the endpoint protects the hardware of this role: it reports a group its type
    /// declares `protects = "hardware"` and the driver declares (judgment D-26,
    /// [`super::observation::protects_hardware`]). The observation's software-only bound reads it.
    pub hardware: bool,
}

pub(super) struct Bound {
    pub session: SessionDescription,
    pub permit: Option<SessionPermit>,
    pub routes: Vec<Route>,
    pub targets: Vec<(Name, target::Target)>,
    pub handles: Vec<(Name, String)>,
    /// A durable energize intention precedes the call. Only a known end state of
    /// that same role/channel makes discarding its adapter's saved plan safe.
    pub possibly_live: Vec<hbs_engine::SessionChannel>,
}

fn record(host: &mut Host<'_, '_>, body: EventBody) -> Result<(), CliError> {
    host.append(&body).map_err(|e| host.store_failed(e))
}

fn refused(
    host: &mut Host<'_, '_>,
    header: Header,
    kind: &str,
    reason: hbs_schema::language::LocalizedText,
) -> Result<(), CliError> {
    record(host, EventBody::Header(header))?;
    line(
        host.err,
        crate::load_text::refusal_spelling(
            kind,
            reason.text(crate::presentation::language()),
            None,
        ),
    )?;
    record(
        host,
        EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: vec![PreflightRefusal {
                kind: kind.into(),
                subject: reason.korean,
                place: None,
            }],
        }),
    )?;
    host.tail()
}

pub(crate) struct BenchPlan {
    pub commands: Vec<crate::packs::command::Program>,
    pub inputs: Inputs,
    pub plan: hbs_plan::RunnablePlan,
    pub header: Header,
}

pub(crate) fn execute(
    host: &mut Host<'_, '_>,
    root: &StoreRoot,
    request: &BenchRunRequest,
    install: &Install,
    loaded: super::layers::LoadedBench,
    prepared: BenchPlan,
) -> Result<(), CliError> {
    let BenchPlan {
        commands,
        inputs,
        plan,
        mut header,
    } = prepared;
    let super::layers::LoadedBench { bench, layers, .. } = loaded;
    // ADR 0057: a device wired for the run's profile that neither bench layer gives an address
    // refuses the run at preflight, before anything is locked or opened; there is no reduced
    // run and no other address (`hbs_cli.md` "P2-C · 로컬 벤치 층").
    let unaddressed = unaddressed(&bench, &inputs.profile.name);
    if !unaddressed.is_empty() {
        return no_address(host, header, &unaddressed);
    }
    if header
        .flags
        .iter()
        .any(|f| f == hbs_record::RunFlag::DevelopmentPack.as_str())
    {
        return refused(
            host,
            header,
            "pack-not-allowed",
            hbs_schema::human_text!(
                "Unattended permits cannot be used with a development pack",
                "개발 중 팩으로 무인 실행 허가 사용 불가"
            ),
        );
    }
    super::before_lock(root, host.err)?;
    let registry = Arc::clone(&inputs.snapshot.registry);
    let fitted =
        hbs_engine::roles_to_open(&plan, &registry, &inputs.profile).map_err(CliError::Engine)?;
    if fitted.is_empty() {
        return refused(
            host,
            header,
            "no-bench-devices",
            hbs_schema::human_text!(
                "No bench devices to open for this selection",
                "이 선택이 벤치에서 열 장비가 없음"
            ),
        );
    }
    let wires = hbs_bench::wires_for(&bench, &inputs.profile.name);
    // DriverHost::start and bind assign one connection per declared device. The
    // fitted wiring therefore already identifies both sides before an open can write.
    let mut routing = Vec::new();
    for role in &fitted {
        let Some(wire) = wires.iter().find(|wire| wire.role == *role) else {
            // The role's name as the test file wrote it.
            return refused(
                host,
                header,
                "role-not-wired",
                hbs_schema::language::LocalizedText::raw(role.as_str().to_owned()),
            );
        };
        let device = wire.target.value.device.as_str();
        routing.push(hbs_engine::SafeOrderBinding {
            role: role.clone(),
            connection: device.to_owned(),
            device: device.to_owned(),
        });
    }
    match crate::session::check_safe_order(
        inputs.profile.safe_order.as_deref().unwrap_or(&[]),
        &routing,
    ) {
        Ok(()) => {}
        Err(hbs_engine::EngineError::SafeOrderRefused(item)) => {
            // The engine's subject of the refusal: its words, the named limit (`ux.md` 13.1).
            return refused(
                host,
                header,
                &item.kind,
                hbs_schema::language::LocalizedText::raw(item.subject),
            );
        }
        Err(error) => return Err(CliError::Engine(error)),
    }
    let declarations = Declarations {
        bench: &bench,
        layers: &layers,
        profile: &inputs.profile,
        registry: &registry,
        drivers: &inputs.drivers,
        packs: &inputs.packs,
        install,
    };
    let opening = match declarations.prepare(&fitted) {
        Ok(values) => values,
        Err(e) => {
            return refused(
                host,
                header,
                "device-configuration",
                hbs_schema::language::LocalizedText::render(|l| crate::text::bench_error_in(l, &e)),
            );
        }
    };
    let store = hbs_machine_store::write::MachineStore::open_writer(root.clone())
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    // A permit id this PC store does not hold refuses the run before a device is opened, and
    // the record names no permit that does not exist (FR-FNB-11).
    if store
        .read_permit(&request.permit)
        .map_err(|e| CliError::Machine(Box::new(e)))?
        .is_none()
    {
        let id = request.permit.as_str();
        return refused(
            host,
            header,
            "permit-missing",
            hbs_schema::human_text!("Permit {id} not found", "허가 {id} 없음"),
        );
    }
    let ConnectedEquipment {
        equipment, bound, ..
    } = match declarations.open(
        opening,
        &fitted,
        OpeningOwner {
            root,
            label: host.store.run().into(),
            permit: Some(&request.permit),
            header: Some(&mut header),
            available: &|| true,
        },
        host.err,
    ) {
        Ok(connected) => connected,
        Err(e) => return open_failed(host, header, e),
    };
    let engine = Engine::new(
        plan,
        registry.clone(),
        Arc::new(inputs.profile),
        RunConfig {
            target: RunTarget::Bench,
            session: SessionShape::SIMULATOR,
            call_deadline_ms: crate::CALL_DEADLINE_MS,
        },
    );
    run_bound(
        host,
        equipment,
        bound,
        header,
        engine,
        BenchContext {
            commands,
            bench: &bench,
            registry: &registry,
            store: &store,
        },
    )
}

pub(super) struct Declarations<'a> {
    /// The bench both layers make (ADR 0057).
    pub bench: &'a Bench,
    /// The layer of each device's values, in the order of `bench.devices`.
    pub layers: &'a [hbs_bench::local::DeviceLayers],
    pub profile: &'a hbs_bench::DutProfile,
    pub registry: &'a hbs_catalog::Registry,
    pub drivers: &'a [hbs_files::LoadedDescriptor],
    pub packs: &'a [crate::loader::PackFiles],
    pub install: &'a Install,
}
pub(super) struct Opening<'a> {
    drivers: Vec<BenchDriver<'a>>,
    targets: Vec<(Name, target::Target)>,
    opens: Vec<hbs_wire::device::DeviceOpen>,
}
/// Data from the one successful physical open. Verifying a subsequent request sends no
/// driver messages and cannot substitute another device for the one that owns the lock.
pub(super) struct OpenEvidence {
    types: Vec<RoleType>,
    devices: Vec<DeviceDecl>,
    identities: Vec<IdentityNote>,
    requests: Vec<hbs_wire::device::DeviceOpen>,
    expected: Vec<(Name, Vec<(Name, String)>)>,
}

impl OpenEvidence {
    pub(super) fn fingerprint(
        &self,
        declarations: &Declarations<'_>,
    ) -> Result<hbs_schema::Digest, CliError> {
        let profile = declarations.profile;
        let roles = profile
            .roles
            .iter()
            .map(|r| r.name.clone())
            .collect::<Vec<_>>();
        let opening = declarations.prepare(&roles)?;
        if self.requests.len() != opening.opens.len()
            || !self
                .requests
                .iter()
                .all(|request| opening.opens.contains(request))
            || !opening.drivers.iter().all(|d| {
                self.expected
                    .iter()
                    .any(|(name, clues)| *name == d.device.name && *clues == d.device.expect)
            })
        {
            return Err(error(hbs_schema::human_text!(
                "Device address, open settings or expected identity changed",
                "장비의 연결 주소·열기 설정·기대 신원이 달라짐"
            )));
        }
        let wiring =
            hbs_bench::resolve_wiring(declarations.bench, profile, &self.types, &self.devices);
        if !wiring.problems.is_empty() {
            return Err(error(hbs_schema::language::LocalizedText::render(|lang| {
                wiring
                    .problems
                    .iter()
                    .map(|p| crate::text::wiring_error_in(lang, p))
                    .collect::<Vec<_>>()
                    .join(" · ")
            })));
        }
        safety_digest(profile, &wiring.roles, &self.identities)
    }
}

fn safety_digest(
    profile: &hbs_bench::DutProfile,
    wiring: &[hbs_bench::ResolvedRole],
    notes: &[IdentityNote],
) -> Result<hbs_schema::Digest, CliError> {
    hbs_bench::safety_fingerprint_text(profile, wiring, notes)
        .map(|s| hbs_files::digest(s.as_bytes()))
        .map_err(|hbs_bench::FingerprintError::ControlCharacter { item }| {
            error(hbs_schema::human_text!(
                "Control character in safety fingerprint component {item}",
                "안전 지문: {item}에 제어 문자"
            ))
        })
}

pub(super) struct ConnectedEquipment {
    pub equipment: DriverHost,
    pub bound: Bound,
    pub facts: Vec<reply::DeviceFacts>,
    pub evidence: OpenEvidence,
}

pub(super) struct OpeningOwner<'a> {
    pub root: &'a StoreRoot,
    pub label: String,
    pub permit: Option<&'a Name>,
    pub header: Option<&'a mut Header>,
    pub available: &'a dyn Fn() -> bool,
}
impl<'a> Declarations<'a> {
    pub(super) fn prepare(&self, fitted: &[Name]) -> Result<Opening<'a>, CliError> {
        let bench = self.bench;
        let wires = hbs_bench::wires_for(bench, &self.profile.name);
        let needed = bench.devices.iter().filter(|d| {
            wires
                .iter()
                .any(|w| w.target.value.device == d.name && fitted.contains(&w.role))
        });
        // A device to open that neither bench layer gives an address: nothing is opened and no
        // other address stands in for it (ADR 0057).
        let unaddressed: Vec<&str> = needed
            .clone()
            .filter(|d| d.address.is_none())
            .map(|d| d.name.as_str())
            .collect();
        if !unaddressed.is_empty() {
            return Err(error(hbs_schema::human_text!(
                |lang| "{}",
                "{}",
                unaddressed
                    .iter()
                    .map(|name| format!("{name}: {}", super::layers::no_address_in(lang)))
                    .collect::<Vec<_>>()
                    .join(" · ")
            )));
        }
        super::distinct_ports(needed.clone()).map_err(error)?;
        let mut drivers = Vec::new();
        let mut targets = Vec::new();
        let mut opens = Vec::new();
        for device in needed {
            let driver = BenchDriver::select(
                device,
                self.drivers,
                self.packs,
                self.registry,
                self.install,
            )?;
            let roles = self
                .profile
                .roles
                .iter()
                .filter(|r| {
                    wires
                        .iter()
                        .any(|w| w.role == r.name && w.target.value.device == device.name)
                })
                .collect::<Vec<_>>();
            let effective = driver.target(&roles, self.registry.units())?;
            opens.push(driver.open_request(&effective, self.registry.units())?);
            targets.push((device.name.clone(), effective));
            drivers.push(driver);
        }
        Ok(Opening {
            drivers,
            targets,
            opens,
        })
    }
    pub(super) fn open(
        &self,
        opening: Opening<'a>,
        fitted: &[Name],
        owner: OpeningOwner<'_>,
        err: &mut dyn std::io::Write,
    ) -> Result<ConnectedEquipment, CliError> {
        let OpeningOwner {
            root,
            label,
            permit,
            header,
            available,
        } = owner;
        let Opening {
            drivers,
            targets,
            opens,
        } = opening;
        let wires = hbs_bench::wires_for(self.bench, &self.profile.name);
        let mut equipment = DriverHost::start(&drivers, root, label, err)?;
        let prepared = (|| {
            let mut opened = Vec::new();
            for (driver, open) in drivers.iter().zip(&opens) {
                if !available() {
                    return Err(error(hbs_schema::human_text!(
                        "Control channel closed before opening the device",
                        "장비 열기 전 제어 통로 종료"
                    )));
                }
                let explicit = wires
                    .iter()
                    .filter(|w| w.target.value.device == driver.device.name)
                    .filter_map(|w| match w.target.value.rest.as_slice() {
                        [ep, _] => Some(ep.as_str()),
                        [ep] if !driver.declaration.per_channel => Some(ep.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let intent = if driver.open_effect_names().contains(&"bus_on") {
                    let target = targets
                        .iter()
                        .find(|(d, _)| *d == driver.device.name)
                        .ok_or_else(|| {
                            error(hbs_schema::human_text!(
                                "Open settings missing",
                                "열기 설정을 찾을 수 없음"
                            ))
                        })?;
                    let roles = self
                        .profile
                        .roles
                        .iter()
                        .filter(|role| {
                            fitted.contains(&role.name)
                                && wires.iter().any(|w| {
                                    w.role == role.name
                                        && w.target.value.device == driver.device.name
                                })
                        })
                        .map(|r| (r.name.clone(), r.safe.as_ref().map(|p| p.value.clone())))
                        .collect();
                    Some(super::bus_open::intend(
                        root,
                        &equipment.owner,
                        self,
                        driver,
                        roles,
                        &target.1,
                        open,
                    )?)
                } else {
                    None
                };
                let facts =
                    equipment.open(driver, open.clone(), &explicit, self.registry.units(), err)?;
                if let Some(intent) = intent {
                    equipment
                        .bus_opens
                        .push(super::bus_open::Pending::opened(intent, &facts));
                }
                opened.push(facts);
            }
            bind(
                &mut equipment,
                self,
                fitted,
                OpenEquipment {
                    drivers: &drivers,
                    facts: &opened,
                    opens: &opens,
                    targets,
                },
                (root, permit),
                header,
            )
            .map(|(bound, evidence)| (bound, opened, evidence))
        })();
        match prepared {
            Ok((bound, facts, evidence)) => Ok(ConnectedEquipment {
                equipment,
                bound,
                facts,
                evidence,
            }),
            Err(e) => equipment.finish(Err(e), err),
        }
    }
}
pub(super) struct BenchContext<'a> {
    pub commands: Vec<crate::packs::command::Program>,
    pub bench: &'a Bench,
    pub registry: &'a hbs_catalog::Registry,
    pub store: &'a hbs_machine_store::write::MachineStore,
}

/// The guarded run, record, per-device close decision and confirmed process teardown are shared
/// with an address-free rehearsal after its prepared endpoints have been bound.
pub(super) fn run_bound(
    host: &mut Host<'_, '_>,
    mut equipment: DriverHost,
    mut bound: Bound,
    header: Header,
    engine: Result<Engine, hbs_engine::EngineError>,
    environment: BenchContext<'_>,
) -> Result<(), CliError> {
    let outcome = (|| {
        record(host, EventBody::Header(header))?;
        drive::run(
            host,
            &mut equipment,
            environment,
            &mut bound,
            engine.map_err(CliError::Engine)?,
        )
    })();
    let closed = close_bound(&mut equipment, &bound, host.err, |_| true);
    if let Err(cause) = equipment.finish(outcome.and(closed), host.err) {
        crate::text::say(
            host.err,
            &crate::console_format!(
                "hbs: bench run stopped: {}",
                "hbs: 벤치 실행 중단: {}",
                crate::text::bench_error(&cause)
            ),
        );
        crate::text::say(host.err, &crate::text::incomplete(host.store.folder()));
        return Err(CliError::IncompleteBench(Box::new(cause)));
    }
    host.tail()
}

pub(super) fn close_bound(
    equipment: &mut DriverHost,
    bound: &Bound,
    err: &mut dyn std::io::Write,
    eligible: impl Fn(&Name) -> bool,
) -> Result<(), CliError> {
    let mut closed = Ok(());
    for (device, _) in bound.handles.iter().rev() {
        if equipment
            .bus_opens
            .iter()
            .any(|pending| pending.device() == device)
            || !eligible(device)
            || bound
                .possibly_live
                .iter()
                .any(|channel| channel.device == *device)
        {
            // Closing the device discards its stored safety plan. finish() delivers EOF.
            continue;
        }
        let Some((name, handle)) = equipment.link.open_handle(device) else {
            continue;
        };
        if let Err(e) = connection::close(&mut equipment.link, &name, &handle, err) {
            crate::text::say(
                err,
                &crate::console_format!(
                    "Close device {}: {}",
                    "장비 {} 닫기: {}",
                    name.as_str(),
                    crate::text::bench_error(&e)
                ),
            );
            closed = Err(e);
        }
    }
    closed
}

fn open_failed(host: &mut Host<'_, '_>, header: Header, e: CliError) -> Result<(), CliError> {
    let message =
        hbs_schema::language::LocalizedText::render(|lang| crate::text::bench_error_in(lang, &e));
    let reason = message.text(crate::presentation::language());
    record(host, EventBody::Header(header))?;
    line(
        host.err,
        crate::console_format!(
            "hbs: open device: Unavailable ({reason})",
            "hbs: 장비 열기: 쓸 수 없음({reason})"
        ),
    )?;
    record(
        host,
        EventBody::Fault(hbs_record::FaultEvent {
            kind: hbs_record::FaultKind::OpenFailed,
            detail: Some(hbs_schema::Detail {
                kind: "open_failed".into(),
                text: Some(message.korean),
            }),
            at: None,
            clock: None,
        }),
    )?;
    host.tail()
}

/// The devices of `bench` wired for the profile `dut` (`wires_for`) that neither layer gives an
/// address, in bench order.
fn unaddressed<'b>(bench: &'b Bench, dut: &Name) -> Vec<&'b Name> {
    let wires = hbs_bench::wires_for(bench, dut);
    bench
        .devices
        .iter()
        .filter(|d| d.address.is_none() && wires.iter().any(|w| w.target.value.device == d.name))
        .map(|d| &d.name)
        .collect()
}

/// The preflight refusal of a bench run with wired devices that have no address (ADR 0057,
/// `hbs_cli.md` "P2-C · 로컬 벤치 층"): the header, the line `hbs: [사전 점검] <장비>: 쓸 수
/// 없음(주소 없음)` for each, the `refused` line of stage preflight with kind `no-address` and the
/// device as its subject, the tail. Nothing was locked or opened; the folded code is 2.
fn no_address(host: &mut Host<'_, '_>, header: Header, devices: &[&Name]) -> Result<(), CliError> {
    record(host, EventBody::Header(header))?;
    let lang = crate::presentation::language();
    for device in devices {
        line(
            host.err,
            format!(
                "hbs: [{}] {}: {}",
                lang.label("Preflight", crate::load_text::PREFLIGHT),
                device.as_str(),
                super::layers::no_address_in(lang)
            ),
        )?;
    }
    record(
        host,
        EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: devices
                .iter()
                .map(|device| PreflightRefusal {
                    kind: NO_ADDRESS.into(),
                    subject: device.as_str().into(),
                    place: None,
                })
                .collect(),
        }),
    )?;
    host.tail()
}

/// The kind of the preflight refusal of a device without an address in a record's `refused`
/// line (ADR 0057).
const NO_ADDRESS: &str = "no-address";

pub(super) fn identity_of(
    name: &str,
    expect: &[(Name, String)],
    observed: &ReportedIdentity,
    layer: Option<&hbs_bench::local::DeviceLayers>,
) -> DeviceIdentity {
    let state = match hbs_bench::identity_state(expect, observed) {
        IdentityState::Matched => IdentityLabel::Matched,
        IdentityState::NotDeclared => IdentityLabel::NotDeclared,
        IdentityState::Unverifiable => IdentityLabel::Unverifiable,
        IdentityState::Mismatched { .. } => IdentityLabel::Mismatched,
    };
    let reported = match observed {
        ReportedIdentity::Fields(f) => IdentityReport::Fields(f.clone()),
        ReportedIdentity::Absent => IdentityReport::Absent,
        ReportedIdentity::NoQuery => IdentityReport::NoQuery,
        ReportedIdentity::Unreadable { raw } => IdentityReport::Unreadable { raw: raw.clone() },
    };
    DeviceIdentity {
        device: name.into(),
        state,
        expected: expect.to_vec(),
        reported,
        layer: layer.map(super::layers::recorded),
    }
}

struct OpenEquipment<'a, 'b> {
    drivers: &'a [BenchDriver<'b>],
    facts: &'a [reply::DeviceFacts],
    opens: &'a [hbs_wire::device::DeviceOpen],
    targets: Vec<(Name, target::Target)>,
}
fn bind(
    equipment: &mut DriverHost,
    declarations: &Declarations<'_>,
    fitted: &[Name],
    opened: OpenEquipment<'_, '_>,
    permission: (&StoreRoot, Option<&Name>),
    mut header: Option<&mut Header>,
) -> Result<(Bound, OpenEvidence), CliError> {
    let (root, permit_id) = permission;
    let OpenEquipment {
        drivers,
        facts,
        opens,
        targets,
    } = opened;
    let bench = declarations.bench;
    let profile = declarations.profile;
    let registry = declarations.registry;
    let mut selected_profile = profile.clone();
    selected_profile.roles.retain(|r| fitted.contains(&r.name));
    let types = selected_profile
        .roles
        .iter()
        .map(|r| match registry.lookup(&r.type_name) {
            hbs_catalog::TypeLookup::Found(kind) => Ok(RoleType {
                role: r.name.clone(),
                type_id: kind.id.clone(),
            }),
            _ => Err(error(hbs_schema::human_text!(
                "Cannot resolve the type of role {}",
                "역할 {} 타입을 풀 수 없음",
                r.name.as_str()
            ))),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let decls = drivers
        .iter()
        .zip(facts)
        .map(|(d, f)| DeviceDecl {
            device: d.device.name.clone(),
            endpoints: f
                .endpoints
                .iter()
                .map(|e| EndpointDecl {
                    id: e.id.clone(),
                    type_id: d.declaration.id.clone(),
                    groups: e.groups.clone(),
                    channels: if d.declaration.per_channel {
                        e.channels.clone()
                    } else {
                        Vec::new()
                    },
                    rating: e.ratings.clone(),
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    let wiring = hbs_bench::resolve_wiring(bench, &selected_profile, &types, &decls);
    if !wiring.problems.is_empty() {
        return Err(error(hbs_schema::human_text!(
            |lang| "Wiring: {}",
            "배선: {}",
            wiring
                .problems
                .iter()
                .map(|p| crate::text::wiring_error_in(lang, p))
                .collect::<Vec<_>>()
                .join(" · ")
        )));
    }
    let jobs = hbs_rpc::containment();
    let mut devices = Vec::new();
    let mut identities = Vec::new();
    let mut notes = Vec::new();
    let mut routes = Vec::new();
    let mut handles = Vec::new();
    let mut connections = Vec::new();
    for (d, f) in drivers.iter().zip(facts) {
        let name = &d.device.name;
        let info = &equipment
            .bounds
            .iter()
            .find(|(n, _)| n == name)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No initialization reply",
                    "연결 초기화 답 없음"
                ))
            })?
            .1;
        let job = JobCheck {
            connection: name.as_str().into(),
            in_job: jobs.in_job.clone().map_err(|e| e.to_string()),
            kill_on_close: jobs.kill_on_close.clone().map_err(|e| e.to_string()),
            breakaway: jobs.breakaway.clone().map_err(|e| e.to_string()),
        };
        connections.push(SessionConnection {
            name: name.clone(),
            request_deadline_ms: crate::CALL_DEADLINE_MS,
            eof_finish_ms: info.eof_deadline_ms,
            latency_bound_ms: info.latency_bound_ms,
            common_counter: false,
            job,
        });
        let id = identity_of(
            d.device.name.as_str(),
            &d.device.expect,
            &f.reported,
            declarations
                .layers
                .iter()
                .find(|layer| layer.device == d.device.name),
        );
        notes.push(IdentityNote {
            device: name.clone(),
            state: id.state.as_str().into(),
            reported: f.identity_text.clone(),
        });
        identities.push(id);
        let mut roles = Vec::new();
        let kind = registry.type_by_id(&d.declaration.id).ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Device type missing",
                "장비 타입 없음"
            ))
        })?;
        let declared = &d.driver.groups;
        for wire in wiring.roles.iter().filter(|w| w.device == *name) {
            let channel = wire
                .channel
                .clone()
                .unwrap_or_else(|| wire.endpoint.as_str().into());
            let opened = reply::Opened {
                device: f.device.clone(),
                endpoint: wire.endpoint.as_str().into(),
                channel: channel.clone(),
                ratings: wire.rating.clone(),
                groups: wire.groups.clone(),
            };
            equipment
                .link
                .bind_role(name, wire.role.clone(), opened.clone())
                .map_err(CliError::Link)?;
            routes.push(Route {
                role: wire.role.clone(),
                device: name.clone(),
                type_id: kind.id.clone(),
                opened,
                per_channel: d.declaration.per_channel,
                hardware: super::observation::protects_hardware(kind, &wire.groups, declared),
            });
            roles.push(OpenedRole {
                endpoint: wire.endpoint.as_str().into(),
                role: wire.role.clone(),
                channels: vec![channel],
                ratings: wire.rating.clone(),
                groups: wire.groups.clone(),
            });
        }
        equipment
            .link
            .bind_device(
                name,
                DeviceBinding {
                    name: name.clone(),
                    handle: f.device.clone(),
                    channels: roles
                        .iter()
                        .flat_map(|r| r.channels.iter().map(|c| (r.endpoint.clone(), c.clone())))
                        .collect(),
                },
            )
            .map_err(CliError::Link)?;
        let readback = super::observation::arming_verbs(kind, declared, |g| {
            roles.iter().any(|r| r.groups.contains(g))
        })
        .all(|v| {
            v.confirmed_by.as_ref().is_some_and(|r| {
                d.descriptor()
                    .is_some_and(|desc| desc.readings.iter().any(|t| t.name.value == *r))
            })
        });
        devices.push(SessionDevice {
            name: name.clone(),
            connection: name.clone(),
            roles,
            expected: d.device.expect.clone(),
            reported: f.reported.clone(),
            declared_groups: declared.clone(),
            pack_state: d.state,
            verification: Vec::new(),
            health_declared: d.descriptor().is_some_and(|desc| desc.health.is_some()),
            protection_readback: readback,
        });
        handles.push((name.clone(), f.device.clone()));
    }
    let fingerprint = safety_digest(profile, &wiring.roles, &notes)?;
    let evidence = OpenEvidence {
        types,
        devices: decls,
        identities: notes,
        requests: opens.to_vec(),
        expected: drivers
            .iter()
            .map(|d| (d.device.name.clone(), d.device.expect.clone()))
            .collect(),
    };
    let mut session = SessionDescription {
        bench: bench.name.clone(),
        profile: profile.name.clone(),
        fingerprint,
        test_bundle: header.as_ref().map(|h| h.input_digest.clone()),
        connections,
        devices,
    };
    let sources = drivers
        .iter()
        .map(|d| d.evidence.clone())
        .collect::<Vec<_>>();
    let permit = crate::session_evidence(root, &mut session, &sources, permit_id)?;
    for ((d, open), description) in drivers.iter().zip(opens).zip(&session.devices) {
        equipment
            .link
            .register_restart(
                &d.device.name,
                RestartPlan {
                    initialize: d.initialize.clone(),
                    units: registry.units().clone(),
                    devices: vec![RestartDevice {
                        open: open.clone(),
                        declaration: d.declaration.clone(),
                        description: description.clone(),
                        identity_query: d.has_identity_query(),
                    }],
                },
            )
            .map_err(CliError::Link)?;
        for role in header.as_deref_mut().into_iter().flat_map(|h| &mut h.roles) {
            if description.roles.iter().any(|r| r.role == role.role) {
                role.driver = Some(d.device.driver.value.as_str().into());
                role.verification = description.verification.clone();
            }
        }
    }
    if let Some(header) = header {
        header.bench = Some(Box::new(BenchHeader {
            devices: identities,
        }));
        header.arming = Some(Box::new(ArmingHeader {
            rehearsal: false,
            permit: permit_id.map(|id| id.as_str().into()),
            fingerprint: session.fingerprint.clone(),
            jobs: session.connections.iter().map(|c| c.job.clone()).collect(),
        }));
    }
    Ok((
        Bound {
            session,
            permit,
            routes,
            targets,
            handles,
            possibly_live: Vec::new(),
        },
        evidence,
    ))
}
