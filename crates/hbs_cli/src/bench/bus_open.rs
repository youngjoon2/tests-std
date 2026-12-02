//! A normal open may enable the bus before any endpoint or recovery plan is known.
use super::{BenchDriver, DriverHost, connection, error, execute::Route, target};
use crate::{CliError, Install, loader::Registered};
use hbs_bench::Device;
use hbs_machine_store::{
    read::{StoreError, StoreRoot},
    write as m,
};
use hbs_schema::Name;
use hbs_wire::device::Body;
use std::{collections::BTreeMap, io::Write};

fn stored(e: StoreError) -> CliError {
    CliError::Machine(Box::new(e))
}
fn open_digest(open: &hbs_wire::device::DeviceOpen) -> Result<hbs_schema::Digest, CliError> {
    Ok(hbs_files::digest(
        open.encode()
            .map_err(|_| {
                error(hbs_schema::human_text!(
                    "Cannot pin the bus-open input bytes",
                    "버스 열기 바이트를 고정할 수 없음"
                ))
            })?
            .get()
            .as_bytes(),
    ))
}
fn type_digest(
    driver: &BenchDriver<'_>,
    registry: &hbs_catalog::Registry,
) -> Result<hbs_schema::Digest, CliError> {
    registry
        .pack_of_type(&driver.declaration.id)
        .map(|p| p.digest.clone())
        .ok_or_else(|| {
            error(hbs_schema::human_text!(
                "Cannot verify pack bytes for the bus device type",
                "버스 장비 타입의 팩 바이트를 확인할 수 없음"
            ))
        })
}
pub(super) fn intend(
    root: &StoreRoot,
    owner: &m::Owner,
    declarations: &super::execute::Declarations<'_>,
    driver: &BenchDriver<'_>,
    roles: Vec<(Name, Option<Name>)>,
    target: &target::Target,
    open: &hbs_wire::device::DeviceOpen,
) -> Result<m::BusOpenIntent, CliError> {
    let d = driver.device;
    let entry = m::BusOpenIntent {
        address: m::DeviceKey::for_device(d)
            .ok_or_else(|| super::connection::no_address(d))?
            .map_err(|e| error(crate::text::address_error(e)))?,
        unit: d.unit,
        device: d.name.clone(),
        bench: declarations.bench.name.clone(),
        driver: d.driver.value.clone(),
        pack_digest: driver.evidence.key.pack_digest.clone(),
        type_pack_digest: type_digest(driver, declarations.registry)?,
        open_digest: open_digest(open)?,
        owner: owner.clone(),
        expected: d.expect.clone(),
        open_target: target.clone(),
        roles,
    };
    m::MachineStore::open_writer(root.clone())
        .map_err(stored)?
        .intend_bus_open(entry.clone())
        .map_err(stored)?;
    Ok(entry)
}

pub(super) struct Pending {
    intent: m::BusOpenIntent,
    channels: BTreeMap<(String, String), bool>,
}
impl Pending {
    pub(super) fn opened(intent: m::BusOpenIntent, facts: &hbs_link::reply::DeviceFacts) -> Self {
        let channels = facts
            .endpoints
            .iter()
            .flat_map(|ep| {
                ep.channels
                    .iter()
                    .map(|ch| ((ep.id.as_str().into(), ch.clone()), false))
            })
            .collect();
        Self { intent, channels }
    }
    pub(super) fn begin_round(&mut self) {
        for confirmed in self.channels.values_mut() {
            *confirmed = false;
        }
    }
    pub(super) fn device(&self) -> &Name {
        &self.intent.device
    }
}
pub(super) fn end_state(
    opens: &mut Vec<Pending>,
    store: &m::MachineStore,
    routes: &[Route],
    end: &hbs_record::EndStateEvent,
) -> Result<(), CliError> {
    let Some(route) = routes.iter().find(|r| r.role == end.role) else {
        return Ok(());
    };
    let Some(index) = opens.iter().position(|p| *p.device() == route.device) else {
        return Ok(());
    };
    let pending = &mut opens[index];
    if let Some(state) = pending
        .channels
        .get_mut(&(route.opened.endpoint.clone(), end.channel.clone()))
    {
        *state = end.state == hbs_record::EndState::Confirmed;
    }
    if !pending.channels.is_empty() && pending.channels.values().all(|ok| *ok) {
        store.settle_bus_open(&pending.intent).map_err(stored)?;
        opens.remove(index);
    }
    Ok(())
}

/// With no acknowledged plan, recovery may only read the declared safe condition.
pub(super) fn verify(
    entry: &m::BusOpenIntent,
    device: &Device,
    registry: &Registered,
    install: &Install,
    store: &m::MachineStore,
    root: &StoreRoot,
    err: &mut dyn Write,
) -> Result<hbs_record::EndState, CliError> {
    if device.driver.value != entry.driver || device.expect != entry.expected {
        return Err(error(hbs_schema::human_text!(
            "Saved bus-open identity or driver differs",
            "저장된 버스 열기와 신원 단서 또는 드라이버가 다름"
        )));
    }
    let driver = BenchDriver::select(
        device,
        &registry.drivers,
        &registry.packs,
        &registry.snapshot.registry,
        install,
    )?;
    if driver.evidence.key.pack_digest != entry.pack_digest
        || !driver.open_effect_names().contains(&"bus_on")
    {
        return Err(error(hbs_schema::human_text!(
            "Saved bus-open pack bytes differ",
            "저장된 버스 열기와 팩 바이트가 다름"
        )));
    }
    let units = registry.snapshot.registry.units();
    target::saved(&entry.open_target, driver.schema().target, units)?;
    let mut open = driver.open_request(&entry.open_target, units)?;
    if open_digest(&open)? != entry.open_digest
        || type_digest(&driver, &registry.snapshot.registry)? != entry.type_pack_digest
    {
        return Err(error(hbs_schema::human_text!(
            "Saved bus-open settings or device-type pack differs",
            "저장된 버스 열기의 설정 또는 장비 타입 팩이 다름"
        )));
    }
    open.mode = hbs_wire::Known::Known(hbs_wire::device::OpenMode::SafeOnly);
    let mut host = DriverHost::start(
        std::slice::from_ref(&driver),
        root,
        format!("safe:{}", device.name.as_str()),
        err,
    )?;
    let result = (|| {
        if !store.bus_opens().map_err(stored)?.contains(entry) {
            return Err(error(hbs_schema::human_text!(
                "The bus-open record changed while acquiring the lock",
                "잠금을 받는 동안 버스 열기 기록이 바뀜"
            )));
        }
        let facts = host.open(&driver, open, &[], units, err)?;
        if !matches!(
            hbs_bench::identity_state(&entry.expected, &facts.reported),
            hbs_bench::IdentityState::Matched | hbs_bench::IdentityState::NotDeclared
        ) {
            return Err(error(hbs_schema::human_text!(
                "Cannot verify the identity of the device for this bus open",
                "버스 열기의 장비 신원을 확인할 수 없음"
            )));
        }
        let [(role, position)] = entry.roles.as_slice() else {
            return Err(error(hbs_schema::human_text!(
                "Cannot identify a single bus channel and role without the saved plan",
                "저장된 계획 없이 버스 채널과 역할을 하나로 확인할 수 없음"
            )));
        };
        let [endpoint] = facts.endpoints.as_slice() else {
            return Err(error(hbs_schema::human_text!(
                "Cannot identify a single bus endpoint without the saved plan",
                "저장된 계획 없이 버스 끝점을 하나로 확인할 수 없음"
            )));
        };
        let [channel] = endpoint.channels.as_slice() else {
            return Err(error(hbs_schema::human_text!(
                "Cannot identify a single bus channel without the saved plan",
                "저장된 계획 없이 버스 채널을 하나로 확인할 수 없음"
            )));
        };
        let kind = registry
            .snapshot
            .registry
            .type_by_id(&driver.declaration.id)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "Missing device type for bus open",
                    "버스 열기의 장비 타입 없음"
                ))
            })?;
        let confirm = hbs_engine::RecoveryConfirmation::for_open_position(
            role,
            kind,
            position.as_ref(),
            &endpoint.groups,
            units,
        )
        .map_err(CliError::Engine)?
        .ok_or_else(|| {
            error(hbs_schema::human_text!(
                "No declared bus safety readback",
                "선언된 버스 안전 되읽기 없음"
            ))
        })?;
        host.link
            .bind_role(
                &device.name,
                role.clone(),
                hbs_link::reply::Opened {
                    device: facts.device.clone(),
                    endpoint: endpoint.id.as_str().into(),
                    channel: channel.clone(),
                    ratings: endpoint.ratings.clone(),
                    groups: endpoint.groups.clone(),
                },
            )
            .map_err(CliError::Link)?;
        let ticket = host
            .link
            .confirm_recovery(&device.name, &confirm, crate::CALL_DEADLINE_MS)
            .map_err(CliError::Link)?;
        let message = connection::answer(&mut host.link, &device.name, ticket, err)?;
        let answer = hbs_link::reply::invoked(
            &message,
            hbs_engine::CallKind::Reading,
            Some(&crate::link_schema::reading(confirm.reading())),
            units,
        );
        let state = confirm.state(&answer, false);
        if state == hbs_record::EndState::Confirmed {
            store.settle_bus_open(entry).map_err(stored)?;
            connection::close(&mut host.link, &device.name, &facts.device, err)?;
        }
        Ok(state)
    })();
    host.finish(result, err)
}
