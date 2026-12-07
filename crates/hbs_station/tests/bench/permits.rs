//! Package UXR-W3I (contract change UXR-C4, `hbs_station.md` "꾸러미 UXR-W3I"): this PC's
//! permits read through the engine and one revoked; only the engine's answer changes the list.
use super::*;
use hbs_engine_client::{ErrorData, ErrorObject, ErrorReason};
use hbs_station::{
    ListedPermit, PERMIT_UNKNOWN, PermitAction, PermitDevice, PermitOperation, PermitReport,
    PermitRequest,
};
use std::sync::Arc;

fn listed(id: &str, expired: Option<bool>) -> ListedPermit {
    ListedPermit {
        permit: id.into(),
        bench: "example_bench".into(),
        profile: "example_profile".into(),
        devices: vec![PermitDevice {
            device: "supply".into(),
            identity: Known::Known(hbs_engine_client::DeviceIdentity::Matched),
        }],
        expires_utc: 2_000_000_000,
        expired,
        test_bundle: None,
        without_watchdog: false,
    }
}

fn report(listed_utc: Option<i64>, ids: &[&str], revoked: Option<&str>) -> PermitReport {
    PermitReport {
        listed_utc,
        permits: ids
            .iter()
            .map(|id| listed(id, listed_utc.map(|_| false)))
            .collect(),
        revoked: revoked.map(str::to_owned),
    }
}

fn permits(station: &gpui::Entity<Station>, cx: &mut TestAppContext) -> hbs_station::PcPermits {
    station.read_with(cx, |s, _| s.snapshot().bench.pc_permits.clone())
}

/// Before any answer the listing is `None`, not an empty list. A list request sends `list`; its
/// answer is the listing with its moment. A revoke sends `revoke` with the id and changes
/// nothing while it waits (the permit stays listed, the request is pending, a second request is
/// refused with its reason). The answer's list replaces the listing and its id is kept as
/// revoked. The bench's armed state is the engine's last observation, untouched. Catches a
/// permit taken off the list when the request was sent, an empty list shown before a read, a
/// second request beside a waiting one, and a revoke that disarms.
#[gpui::test]
fn only_the_engines_answer_changes_the_list_and_a_revoke_disarms_nothing(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    assert_eq!(permits(&station, cx), hbs_station::PcPermits::default());
    // An armed bench, as the engine observed it.
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(_, reply)) = port.next_call() else {
        panic!("expected connect")
    };
    reply.send(Ok(observation(1, BenchPhase::Armed))).unwrap();
    cx.run_until_parked();
    let armed = station.read_with(cx, |s, _| s.snapshot().bench.clone());
    assert_eq!(
        armed.current_observation().map(|r| r.state.clone()),
        Some(Known::Known(BenchPhase::Armed))
    );

    station
        .update(cx, |s, cx| s.request_permits(PermitRequest::List, cx))
        .unwrap();
    let Some(BenchCall::ManagePermit(sent, reply)) = port.next_call() else {
        panic!("expected permit.manage")
    };
    assert_eq!(
        sent,
        PermitAction {
            operation: Known::Known(PermitOperation::List),
            permit: None
        }
    );
    assert_eq!(permits(&station, cx).pending, Some(PermitRequest::List));
    assert_eq!(permits(&station, cx).listing, None);
    reply
        .send(Ok(report(
            Some(1_900_000_000),
            &["a_permit", "b_permit"],
            None,
        )))
        .unwrap();
    cx.run_until_parked();
    let after = permits(&station, cx);
    let listing = after.listing.clone().unwrap();
    assert_eq!(listing.listed_utc, Some(1_900_000_000));
    assert_eq!(listing.permits.len(), 2);
    assert_eq!(after.pending, None);

    station
        .update(cx, |s, cx| {
            s.request_permits(PermitRequest::Revoke(Arc::from("a_permit")), cx)
        })
        .unwrap();
    let Some(BenchCall::ManagePermit(sent, reply)) = port.next_call() else {
        panic!("expected the revoke")
    };
    assert_eq!(sent.operation, Known::Known(PermitOperation::Revoke));
    assert_eq!(sent.permit.as_deref(), Some("a_permit"));
    let waiting = permits(&station, cx);
    assert_eq!(waiting.listing, Some(listing.clone()), "sent is not done");
    assert_eq!(
        waiting.pending,
        Some(PermitRequest::Revoke(Arc::from("a_permit")))
    );
    let busy = station
        .update(cx, |s, cx| s.request_permits(PermitRequest::List, cx))
        .unwrap_err();
    assert_eq!(busy.korean, "엔진 응답 대기");
    assert!(port.next_call().is_none());
    reply
        .send(Ok(report(
            Some(1_900_000_001),
            &["b_permit"],
            Some("a_permit"),
        )))
        .unwrap();
    cx.run_until_parked();
    let done = permits(&station, cx);
    let shown = done.listing.unwrap();
    assert_eq!(shown.listed_utc, Some(1_900_000_001));
    assert_eq!(
        shown
            .permits
            .iter()
            .map(|p| p.permit.as_str())
            .collect::<Vec<_>>(),
        ["b_permit"]
    );
    assert_eq!(done.revoked.as_ref(), [Arc::from("a_permit")]);
    let bench = station.read_with(cx, |s, _| s.snapshot().bench.clone());
    assert_eq!(bench.observation, armed.observation);
    assert_eq!(bench.connection, armed.connection);
    assert_eq!(bench.permits, armed.permits);
    assert_eq!(bench.pending, None);
}

/// A refusal (`permit_unknown` with the engine's words) is kept with its request and the
/// listing stays; a lost answer is kept as lost and nothing is sent again; a later answer clears
/// the failure; without a session nothing is sent. Catches a refused revoke shown as revoked or
/// the listing emptied by it, a lost revoke sent again, and a request sent with no session.
#[gpui::test]
fn a_refusal_or_a_lost_answer_is_kept_and_nothing_is_sent_again(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    let none = station
        .update(cx, |s, cx| s.request_permits(PermitRequest::List, cx))
        .unwrap_err();
    assert_eq!(none.english, "no open engine session");
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    station
        .update(cx, |s, cx| s.request_permits(PermitRequest::List, cx))
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected permit.manage")
    };
    reply.send(Ok(report(None, &["a_permit"], None))).unwrap();
    cx.run_until_parked();
    let listing = permits(&station, cx).listing.unwrap();
    assert_eq!(listing.listed_utc, None);
    assert_eq!(listing.permits[0].expired, None);

    let gone = PermitRequest::Revoke(Arc::from("gone_permit"));
    station
        .update(cx, |s, cx| s.request_permits(gone.clone(), cx))
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the revoke")
    };
    let refusal = ClientError::Remote(ErrorObject {
        code: 106,
        message: "invalid_request".into(),
        data: ErrorData {
            kind: Known::Known(hbs_engine_client::ControlErrorKind::InvalidRequest),
            detail: Some(PERMIT_UNKNOWN.into()),
            reason: Some(Box::new(ErrorReason {
                english: "Permit gone_permit not found".into(),
                korean: "허가 gone_permit 없음".into(),
            })),
        },
    });
    reply.send(Err(refusal.clone())).unwrap();
    cx.run_until_parked();
    let refused = permits(&station, cx);
    assert_eq!(refused.listing, Some(listing.clone()));
    assert!(refused.revoked.is_empty());
    let failure = refused.failure.unwrap();
    assert_eq!((&failure.request, &failure.error), (&gone, &refusal));

    station
        .update(cx, |s, cx| {
            s.request_permits(PermitRequest::Revoke(Arc::from("a_permit")), cx)
        })
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected the revoke")
    };
    drop(reply);
    cx.run_until_parked();
    let lost = permits(&station, cx);
    assert_eq!(lost.pending, None);
    assert!(matches!(
        lost.failure.as_deref().map(|f| &f.error),
        Some(ClientError::Ended(EngineEnd::Unknown))
    ));
    assert_eq!(lost.listing, Some(listing));
    assert!(
        port.next_call().is_none(),
        "a lost revoke is not sent again"
    );

    station
        .update(cx, |s, cx| s.request_permits(PermitRequest::List, cx))
        .unwrap();
    let Some(BenchCall::ManagePermit(_, reply)) = port.next_call() else {
        panic!("expected permit.manage")
    };
    reply.send(Ok(report(Some(5), &[], None))).unwrap();
    cx.run_until_parked();
    let read = permits(&station, cx);
    assert_eq!(read.failure, None);
    assert!(read.listing.unwrap().permits.is_empty());
}
