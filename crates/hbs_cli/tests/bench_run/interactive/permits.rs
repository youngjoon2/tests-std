//! Package UXR-W3I (contract change UXR-C4, ADR 0072 decision 1, ACC-7.43): `permit.manage`
//! over the real stdio owner with a scratch machine store.
use super::*;

fn list() -> c::PermitAction {
    c::PermitAction {
        operation: Known::Known(c::PermitOperation::List),
        permit: None,
    }
}

fn revoke(id: &str) -> c::PermitAction {
    c::PermitAction {
        operation: Known::Known(c::PermitOperation::Revoke),
        permit: Some(id.into()),
    }
}

/// The engine lists the permit this PC's store holds and revokes it on a connection with no
/// open bench; the store no longer holds it, an id it does not hold is refused with
/// `permit_unknown` and its reason, and the unattended bench run that names the revoked permit is
/// refused at preflight (`permit-missing`) before any device is opened. Catches a revoke that
/// leaves the permit in the store (the run would go on to open the devices), a `permit.manage`
/// that a connection without a bench refuses, and an unknown id answered as revoked.
#[test]
fn a_revoked_permit_no_longer_starts_an_unattended_run() {
    if support::supervised(
        "bench_run::interactive::permits::a_revoked_permit_no_longer_starts_an_unattended_run",
    ) {
        return;
    }
    let folder = support::case_folder();
    let case = Case::new(&folder);
    case.permit();
    let mut client = Client::open(&case.folder);
    let listed: c::PermitReport = client.ok(c::Method::PermitManage, &list());
    assert!(listed.listed_utc.is_some());
    assert_eq!(listed.revoked, None);
    assert_eq!(
        listed
            .permits
            .iter()
            .map(|p| (p.permit.as_str(), p.bench.as_str(), p.expired))
            .collect::<Vec<_>>(),
        [("example_permit", "example", Some(false))]
    );
    let refused = client.refused(c::Method::PermitManage, &revoke("absent_permit"));
    assert_eq!(
        refused.data.kind,
        Known::Known(c::ErrorKind::InvalidRequest)
    );
    assert_eq!(refused.data.detail.as_deref(), Some(c::PERMIT_UNKNOWN));
    assert_eq!(
        refused.data.reason.as_deref().map(|r| r.korean.as_str()),
        Some("허가 absent_permit 없음")
    );
    let revoked: c::PermitReport = client.ok(c::Method::PermitManage, &revoke("example_permit"));
    assert_eq!(revoked.revoked.as_deref(), Some("example_permit"));
    assert!(revoked.permits.is_empty(), "{revoked:?}");
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert_eq!(store.read_permit(&name("example_permit")).unwrap(), None);
    let req = case.request(1, START, "runs");
    let (_, err) = case.run(&req, ExitCode::Errored);
    assert!(
        err.contains("hbs: [사전 점검] permit-missing: 허가 example_permit 없음"),
        "{err}"
    );
    assert!(store.device_locks().unwrap().is_empty());
}
