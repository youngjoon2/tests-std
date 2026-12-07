use hbs_adapter::*;
use hbs_wire::{Known, RawJson, device as d};
use std::{sync::Arc, time::Instant};

struct Recording {
    calls: Vec<String>,
}
impl Device for Recording {
    fn control(&self) -> Arc<dyn DeviceControl> {
        panic!("plans do not start a control path")
    }
    fn attach(&mut self, _: OutputSender) {
        panic!("plans do not attach output")
    }
    fn open(&mut self, _: &d::DeviceOpen, _: Instant) -> Result<d::DeviceOpened, DeviceError> {
        panic!("plans never open devices")
    }
    fn invoke(&mut self, _: &d::Invoke, _: Instant) -> Result<CallOutput, DeviceError> {
        panic!("plans do not invoke a normal operation")
    }
    fn validate_safe_plan(&self, plan: &d::SafePlan) -> Result<(), DeviceError> {
        if plan
            .plan
            .iter()
            .all(|item| matches!(item.target.as_str(), "off" | "fail"))
        {
            Ok(())
        } else {
            Err(DeviceError {
                kind: d::ErrorKind::Unsupported,
                detail: Some("not in the driver's safe declarations".into()),
                received: None,
            })
        }
    }
    fn safe_item(&mut self, device: &str, item: &d::SafePlanEntry, _: Instant) -> SafeItemOutcome {
        self.calls
            .push(format!("{device}:{}:{}", item.channel, item.target));
        if item.target == "fail" {
            SafeItemOutcome::NotCommanded(d::SafeReason {
                kind: Known::Known(d::SafeReasonKind::DeviceRejected),
                detail: Some("hand refusal".into()),
            })
        } else {
            SafeItemOutcome::Commanded
        }
    }
    fn subscribe(&mut self, _: &d::Subscribe, _: &str, _: Instant) -> Result<(), DeviceError> {
        panic!("plans never subscribe")
    }
    fn close(&mut self, _: &str) -> Result<(), DeviceError> {
        panic!("plans never close or reopen a device")
    }
}

fn opened(device: &str) -> d::DeviceOpened {
    d::DeviceOpened {
        device: device.into(),
        identity: None,
        endpoints: vec![d::Endpoint {
            id: "supply".into(),
            type_id: "std.supply@1".into(),
            groups: Vec::new(),
            channels: vec!["a".into(), "b".into()],
            ratings: RawJson::new(hbs_rpc::RawValue::from_string("{}".into()).unwrap()),
        }],
        sent: Vec::new(),
        received: None,
        control_lines: None,
    }
}
fn item(channel: &str, target: &str, delay_ms: u64) -> d::SafePlanEntry {
    d::SafePlanEntry {
        endpoint: "supply".into(),
        channel: channel.into(),
        target: target.into(),
        delay_ms,
        grace_ms: 0,
        session_id: None,
    }
}
fn plan(device: &str, revision: u64, items: Vec<d::SafePlanEntry>) -> d::SafePlan {
    d::SafePlan {
        device: device.into(),
        revision,
        plan: items,
    }
}
fn kind(result: Result<d::SafePlanStored, AdapterError>, expected: d::ErrorKind) {
    assert!(
        matches!(result, Err(AdapterError::Device(DeviceError { kind, .. })) if kind == expected)
    );
}

#[test]
fn plan_validation_follows_the_hand_cases_and_preserves_previous_plans() {
    let mut lines = include_str!("../../../../fixtures/s3/adapter/plan-validation.cases").lines();
    assert_eq!(lines.next(), Some("hbs-adapter-plan-validation 1"));
    for line in lines.filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let (case, expectation) = line
            .strip_prefix("case ")
            .unwrap()
            .split_once(" expect ")
            .unwrap();
        let mut plans = SavedPlans::new();
        let mut driver = Recording { calls: Vec::new() };
        let original = plan("EXAMPLE1", 5, vec![item("a", "off", 0)]);
        let mut candidate = plan("EXAMPLE1", 6, vec![item("b", "off", 0)]);
        let scope = || SafeScope::Device("EXAMPLE1".into());
        let deadline = || Instant::now() + std::time::Duration::from_secs(1);
        plans.opened(&opened("EXAMPLE1")).unwrap();
        if case == "empty_plan" {
            assert!(plans.execute(scope(), &mut driver, deadline()).is_err());
        } else {
            plans.store(&original, &driver).unwrap();
        }
        match case {
            "unknown_device" => candidate.device = "missing".into(),
            "unknown_endpoint" => candidate.plan[0].endpoint = "missing".into(),
            "unknown_channel" => candidate.plan[0].channel = "missing".into(),
            "undeclared_safe_verb" => candidate.plan[0].target = "undeclared".into(),
            "equal_revision" => candidate.revision = 5,
            "lower_revision" => candidate.revision = 4,
            "item_limit_plus_one" => {
                candidate.plan = vec![item("b", "off", 0); MAX_SAFE_ITEMS_PER_DEVICE + 1]
            }
            "delay_plus_latency_equals_eof" => candidate.plan[0].delay_ms = 4900,
            "grace_plus_latency_equals_eof" => candidate.plan[0].grace_ms = 4900,
            "delay_overflow" => candidate.plan[0].delay_ms = u64::MAX,
            "empty_plan" => candidate.plan.clear(),
            "valid_revision" => {}
            other => panic!("unknown hand case {other}"),
        }
        let stored = plans.store(&candidate, &driver);
        match expectation {
            "stored distinct_from_no_plan" => {
                assert_eq!(stored.unwrap().stored, 6);
                assert!(
                    plans.execute(scope(), &mut driver, deadline()).unwrap()[0]
                        .1
                        .channels
                        .is_empty()
                );
                assert!(driver.calls.is_empty());
            }
            "stored after_all_validation" => {
                assert_eq!(stored.unwrap().stored, 6);
                plans.execute(scope(), &mut driver, deadline()).unwrap();
                assert_eq!(driver.calls, ["EXAMPLE1:b:off"]);
            }
            expected => {
                let reason = match expected {
                    "rejected" => d::ErrorKind::Rejected,
                    "unsupported old_revision_preserved" => d::ErrorKind::Unsupported,
                    "out_of_range" | "out_of_range old_revision_preserved" => {
                        d::ErrorKind::OutOfRange
                    }
                    _ => panic!("unknown expectation {expected}"),
                };
                kind(stored, reason);
                plans.execute(scope(), &mut driver, deadline()).unwrap();
                assert_eq!(driver.calls, ["EXAMPLE1:a:off"], "{case}");
                kind(plans.store(&original, &driver), d::ErrorKind::OutOfRange);
                assert_eq!(
                    plans
                        .store(&plan("EXAMPLE1", 6, vec![]), &driver)
                        .unwrap()
                        .stored,
                    6
                );
            }
        }
    }
}

/// Package P3-N3W: a plan that stops a session (`session_id`, bundle E) is refused whole by a
/// runtime that holds no session, wherever the entry stands and also when its target is the name
/// of a declared safety verb; the plan stored before stays and is what runs. Catches the entry
/// executed as a verb, the entry left out of a plan that is then stored, and a refused plan that
/// takes the revision.
#[test]
fn a_plan_that_stops_a_session_is_refused_and_the_stored_plan_runs() {
    let session = |channel: &str, target: &str| d::SafePlanEntry {
        session_id: Some("r1".into()),
        ..item(channel, target, 0)
    };
    for items in [
        vec![session("b", "off")],
        vec![session("b", "profile"), item("b", "off", 0)],
        vec![item("b", "off", 0), session("b", "off")],
    ] {
        let mut plans = SavedPlans::new();
        let mut driver = Recording { calls: Vec::new() };
        plans.opened(&opened("EXAMPLE1")).unwrap();
        let refused = plans.store(&plan("EXAMPLE1", 1, items.clone()), &driver);
        kind(refused, d::ErrorKind::Unsupported);
        let scope = || SafeScope::Device("EXAMPLE1".into());
        let deadline = || Instant::now() + std::time::Duration::from_secs(1);
        // Nothing was stored in place of the refused plan.
        assert!(plans.execute(scope(), &mut driver, deadline()).is_err());
        plans
            .store(&plan("EXAMPLE1", 1, vec![item("a", "off", 0)]), &driver)
            .unwrap();
        let refused = plans.store(&plan("EXAMPLE1", 2, items), &driver);
        kind(refused, d::ErrorKind::Unsupported);
        let done = plans.execute(scope(), &mut driver, deadline()).unwrap();
        assert_eq!(driver.calls, ["EXAMPLE1:a:off"]);
        assert_eq!((done[0].1.channels.len(), &done[0].1.sessions), (1, &None));
        plans
            .store(&plan("EXAMPLE1", 2, vec![item("a", "off", 0)]), &driver)
            .unwrap();
    }
}

#[test]
fn reopening_discards_the_saved_plan_and_its_revision() {
    let mut plans = SavedPlans::new();
    let driver = Recording { calls: Vec::new() };
    plans.opened(&opened("EXAMPLE1")).unwrap();
    plans.store(&plan("EXAMPLE1", 5, vec![]), &driver).unwrap();
    assert!(plans.opened(&opened("EXAMPLE1")).is_err());
    plans.closed("EXAMPLE1").unwrap();
    assert!(plans.closed("EXAMPLE1").is_err());
    plans.opened(&opened("EXAMPLE1")).unwrap();
    plans.store(&plan("EXAMPLE1", 0, vec![]), &driver).unwrap();
}

#[test]
fn same_executor_keeps_open_order_continues_after_refusal_and_never_calls_after_deadline() {
    let mut plans = SavedPlans::new();
    let mut driver = Recording { calls: Vec::new() };
    plans.opened(&opened("EXAMPLE2")).unwrap();
    plans.opened(&opened("EXAMPLE1")).unwrap();
    plans
        .store(
            &plan(
                "EXAMPLE2",
                1,
                vec![item("b", "fail", 0), item("a", "off", 0)],
            ),
            &driver,
        )
        .unwrap();
    plans
        .store(&plan("EXAMPLE1", 1, vec![item("a", "off", 0)]), &driver)
        .unwrap();
    let results = plans
        .execute(
            SafeScope::AllOpened,
            &mut driver,
            Instant::now() + std::time::Duration::from_secs(1),
        )
        .unwrap();
    assert_eq!(
        driver.calls,
        ["EXAMPLE2:b:fail", "EXAMPLE2:a:off", "EXAMPLE1:a:off"]
    );
    assert!(!results[0].1.channels[0].commanded);
    assert_eq!(
        results[0].1.channels[0].reason.as_ref().unwrap().kind,
        Known::Known(d::SafeReasonKind::DeviceRejected)
    );
    assert!(results[0].1.channels[1].commanded && results[1].1.channels[0].commanded);
    driver.calls.clear();
    let results = plans
        .execute(SafeScope::AllOpened, &mut driver, Instant::now())
        .unwrap();
    assert!(driver.calls.is_empty());
    assert!(
        results
            .iter()
            .flat_map(|(_, done)| &done.channels)
            .all(|channel| !channel.commanded && channel.reason.is_some())
    );
}
