//! A single safe-only reopening attempt, on its own thread. Plans and safe commands
//! remain engine effects after Restarted; this code cannot issue a device invocation.
use std::io::{self, Write};

use hbs_bench::ReportedIdentity;
use hbs_engine::SessionDevice;
use hbs_schema::{Name, UnitTable};
use hbs_wire::{
    Known,
    device::{Body, DeviceOpen, Initialize, Method, OpenMode},
};

use crate::{DeviceBinding, EndpointLaunch, LinkError, LinkErrorKind, TypeDeclaration};
use crate::{
    host::failure,
    reply::{self, Opened},
    session::{Answer, Exchange, Link},
};

#[derive(Clone, Debug)]
pub struct RestartDevice {
    pub open: DeviceOpen,
    pub declaration: TypeDeclaration,
    pub description: SessionDevice,
    pub identity_query: bool,
}

#[derive(Clone, Debug)]
pub struct RestartPlan {
    pub initialize: Initialize,
    pub devices: Vec<RestartDevice>,
    pub units: UnitTable,
}

pub(crate) struct Restarted {
    pub link: Link,
    pub devices: Vec<DeviceBinding>,
    pub descriptions: Vec<SessionDevice>,
}

pub(crate) struct Attempt {
    pub outcome: Result<Restarted, LinkError>,
    pub diagnostics: Vec<u8>,
}

#[derive(Default)]
struct Capture {
    bytes: Vec<u8>,
    exceeded: bool,
}

impl Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.bytes.len().saturating_add(bytes.len()) > hbs_rpc::MAX_CAPTURE_BYTES {
            self.exceeded = true;
            return Err(io::Error::other("restart diagnostic capture limit"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn answer(
    link: &mut Link,
    started: Result<Exchange, Answer>,
    capture: &mut Capture,
) -> Result<hbs_rpc::Message, LinkError> {
    let answer = link.wait_for(started, capture);
    if capture.exceeded {
        return Err(failure(
            LinkErrorKind::Transport,
            "restart diagnostic capture limit",
        ));
    }
    match answer {
        Answer::Reply(message) => Ok(message),
        Answer::NotWritten(why) | Answer::Lost(why) => Err(failure(
            LinkErrorKind::Transport,
            format!("{:?}", why.detail()),
        )),
        Answer::Elapsed => Err(failure(
            LinkErrorKind::Deadline,
            "safe-only reopen reply deadline",
        )),
    }
}

pub(crate) fn run(
    launch: EndpointLaunch,
    plan: RestartPlan,
    roles: Vec<(Name, Opened)>,
) -> Attempt {
    let mut capture = Capture::default();
    let outcome = reopen(launch, plan, roles, &mut capture);
    Attempt {
        outcome,
        diagnostics: capture.bytes,
    }
}

fn reopen(
    launch: EndpointLaunch,
    plan: RestartPlan,
    roles: Vec<(Name, Opened)>,
    capture: &mut Capture,
) -> Result<Restarted, LinkError> {
    crate::host::admit(&launch.role)?;
    let mut link = Link::launch_endpoint(&launch, std::time::Duration::from_secs(10))
        .map_err(|why| failure(LinkErrorKind::Launch, format!("{:?}", why.detail())))?;
    let started = link.send(Method::Initialize, plan.initialize.encode());
    let message = answer(&mut link, started, capture)?;
    reply::initialized(&message, &plan.initialize.manifest_sha256)
        .map_err(|why| failure(LinkErrorKind::Protocol, format!("{:?}", why.detail())))?;
    let mut descriptions = Vec::new();
    let mut devices = Vec::new();
    for mut device in plan.devices {
        device.open.mode = Known::Known(OpenMode::SafeOnly);
        let started = link.send(Method::DeviceOpen, device.open.encode());
        let message = answer(&mut link, started, capture)?;
        let facts = reply::opened_device(
            &message,
            &device.description.name,
            &device
                .description
                .roles
                .iter()
                .map(|r| r.endpoint.as_str())
                .collect::<Vec<_>>(),
            &device.declaration,
            &plan.units,
        )
        .map_err(|why| failure(LinkErrorKind::Protocol, format!("{:?}", why.detail())))?;
        let before = &device.description;
        if before.roles.iter().any(|role| {
            !facts
                .endpoints
                .iter()
                .find(|e| e.id.as_str() == role.endpoint)
                .is_some_and(|e| {
                    role.groups == e.groups
                        && role.ratings == e.ratings
                        && role.channels.iter().all(|c| e.channels.contains(c))
                })
        }) {
            return Err(failure(
                LinkErrorKind::Protocol,
                "safe-only reopen changed endpoint, channels, ratings or groups",
            ));
        }
        let reported = if !device.identity_query && facts.reported == ReportedIdentity::Absent {
            ReportedIdentity::NoQuery
        } else {
            facts.reported
        };
        if reported != before.reported {
            return Err(failure(
                LinkErrorKind::Protocol,
                "safe-only reopen reported another identity",
            ));
        }
        let mut channels = Vec::new();
        for (role, opened) in &roles {
            if before.roles.iter().any(|bound| bound.role == *role) {
                let mut opened = opened.clone();
                opened.device = facts.device.clone();
                channels.push((opened.endpoint.clone(), opened.channel.clone()));
                link.keep(role.clone(), opened);
            }
        }
        if channels.is_empty() {
            return Err(failure(
                LinkErrorKind::Protocol,
                "reopened device has no bound role",
            ));
        }
        devices.push(DeviceBinding {
            name: before.name.clone(),
            handle: facts.device,
            channels,
        });
        device.description.reported = reported;
        descriptions.push(device.description);
    }
    Ok(Restarted {
        link,
        devices,
        descriptions,
    })
}
