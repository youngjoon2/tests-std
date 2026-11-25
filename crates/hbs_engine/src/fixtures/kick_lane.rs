//! FX-D26 (review F2): the kick lane of a connection counts a device by the watchdog its
//! role's type declares. A role whose type the engine cannot resolve is no guess either way:
//! the arming is refused with that role and the cause, not as `kick_capacity`. A session
//! reaches that state only by hand: `Engine::new`, `Engine::bench_session` and `Session::new`
//! fit every opened role, so the context here is one that knows a role less than the session.

use std::sync::Arc;

use hbs_bench::{DutProfile, ReportedIdentity};
use hbs_catalog::{PackState, Registry};
use hbs_record::{Capability, CapabilityVerification, JobCheck, VerificationLevel};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{Detail, Name};

use crate::run::Context;
use crate::session::Session;
use crate::{ArmRequest, OpenedRole, SessionConnection, SessionDescription, SessionDevice};

const DEVICES: usize = crate::safety::MAX_KICK_DEVICES_PER_CONNECTION + 1;

fn role(index: usize) -> Name {
    name(&format!("supply{index}"))
}

/// `ecu_a`'s supply role `main` as `supply0` … `supply8`, without a safe order.
fn profile() -> DutProfile {
    let mut dut = hbs_bench::fixtures::dut_ecu_a();
    let template = match dut.roles.iter().find(|r| r.name == name("main")) {
        Some(main) => main.clone(),
        None => panic!("ecu_a has no role main"),
    };
    dut.roles = (0..DEVICES)
        .map(|index| {
            let mut next = template.clone();
            next.name = role(index);
            next
        })
        .collect();
    dut.safe_order = None;
    dut
}

fn context(registry: &Arc<Registry>, dut: DutProfile) -> Context {
    let fitted = match crate::fit::bench(registry, &dut) {
        Ok(fitted) => fitted,
        Err(error) => panic!("fixture fit: {error:?}"),
    };
    Context {
        plan: None,
        fitted,
        registry: registry.clone(),
        dut: Arc::new(dut),
        config: crate::fixtures::rehearsal_config(1000),
    }
}

/// Nine devices on one connection, each opening one supply role that offers the group
/// `watchdog` its driver declares; every safe plan stored.
fn session(cx: &Context) -> Session {
    let devices = (0..DEVICES)
        .map(|index| SessionDevice {
            name: name(&format!("device{index}")),
            connection: name("c1"),
            roles: vec![OpenedRole {
                endpoint: "out".into(),
                role: role(index),
                channels: vec!["1".to_owned()],
                ratings: Vec::new(),
                groups: vec![name("watchdog")],
            }],
            expected: Vec::new(),
            reported: ReportedIdentity::NoQuery,
            declared_groups: vec![name("watchdog")],
            pack_state: PackState::Product,
            verification: vec![CapabilityVerification {
                capability: Capability::SafetyEof,
                level: VerificationLevel::SelfSimulated,
            }],
            health_declared: false,
            protection_readback: true,
        })
        .collect();
    let description = SessionDescription {
        bench: name("example_bench"),
        profile: name("ecu_a"),
        fingerprint: digest('a'),
        test_bundle: None,
        connections: vec![SessionConnection {
            name: name("c1"),
            request_deadline_ms: 1000,
            eof_finish_ms: Some(5000),
            latency_bound_ms: Some(100),
            common_counter: true,
            job: JobCheck {
                connection: "c1".to_owned(),
                in_job: Ok(true),
                kill_on_close: Ok(false),
                breakaway: Ok(false),
            },
        }],
        devices,
    };
    let mut session = match Session::new(cx, description) {
        Ok(session) => session,
        Err(error) => panic!("fixture session: {error:?}"),
    };
    for device in &mut session.devices {
        device.stored = true;
    }
    session
}

fn request() -> ArmRequest {
    ArmRequest {
        human_requested: true,
        permit: None,
        fingerprint: digest('a'),
        utc_seconds: 100,
        approve_unreadable_protection: Vec::new(),
        approve_unverified_safety: Vec::new(),
    }
}

/// With every type resolved, nine declared watchdogs on one connection are `kick_capacity`.
/// With the type of `supply8` not resolved, the refusal names that role and the cause. The
/// mutation caught: an unresolved role counted as a watchdog (or left out) without a word,
/// which gave `kick_capacity <connection>` and hid the cause.
#[test]
fn a_role_whose_type_is_not_resolved_names_itself_not_the_kick_lane() {
    let registry = Arc::new(hbs_catalog::fixtures::std_registry_declared());
    let full = context(&registry, profile());
    let session = session(&full);
    assert_eq!(
        session.check_arm(&full, &request()).map_err(|d| d.kind),
        Err("kick_capacity".to_owned())
    );
    let mut fewer = profile();
    fewer.roles.retain(|r| r.name != role(DEVICES - 1));
    let short = context(&registry, fewer);
    let Err(Detail { kind, text }) = session.check_arm(&short, &request()) else {
        panic!("an unresolved role armed");
    };
    assert_eq!(kind, "protection_unconfirmed");
    let text = text.unwrap_or_default();
    assert!(
        text.starts_with("supply8: the type of the opened role is not known: "),
        "{text}"
    );
}
