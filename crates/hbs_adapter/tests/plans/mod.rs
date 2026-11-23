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
fn plan_validation_is_atomic_and_uses_open_metadata_and_declared_safe_verbs() {
    let mut plans = SavedPlans::new();
    let mut driver = Recording { calls: Vec::new() };
    let original = plan("EXAMPLE1", 5, vec![item("a", "off", 0)]);
    kind(plans.store(&original, &driver), d::ErrorKind::Rejected);
    plans.opened(&opened("EXAMPLE1")).unwrap();
    assert_eq!(plans.store(&original, &driver).unwrap().stored, 5);
    kind(plans.store(&original, &driver), d::ErrorKind::OutOfRange);
    kind(
        plans.store(&plan("EXAMPLE1", 4, Vec::new()), &driver),
        d::ErrorKind::OutOfRange,
    );
    let mut wrong = plan("EXAMPLE1", 6, vec![item("a", "off", 0)]);
    wrong.plan[0].endpoint = "missing".into();
    kind(plans.store(&wrong, &driver), d::ErrorKind::Rejected);
    wrong.plan[0].endpoint = "supply".into();
    wrong.plan[0].channel = "missing".into();
    kind(plans.store(&wrong, &driver), d::ErrorKind::Rejected);
    wrong.plan[0].channel = "a".into();
    wrong.plan[0].target = "undeclared".into();
    kind(plans.store(&wrong, &driver), d::ErrorKind::Unsupported);
    let due = Instant::now() + std::time::Duration::from_secs(1);
    assert!(
        plans
            .execute(SafeScope::AllOpened, &mut driver, due)
            .unwrap()[0]
            .1
            .channels[0]
            .commanded
    );
    assert_eq!(driver.calls, ["EXAMPLE1:a:off"]);
    // All failures left revision 5; a valid revision 6 can still be installed.
    assert_eq!(
        plans
            .store(&plan("EXAMPLE1", 6, Vec::new()), &driver)
            .unwrap()
            .stored,
        6
    );
}

#[test]
fn plan_limits_leave_the_old_plan_and_empty_is_distinct_from_unstored() {
    let mut plans = SavedPlans::new();
    let mut driver = Recording { calls: Vec::new() };
    plans.opened(&opened("EXAMPLE1")).unwrap();
    assert!(matches!(
        plans.execute(
            SafeScope::Device("EXAMPLE1".into()),
            &mut driver,
            Instant::now()
        ),
        Err(AdapterError::Device(_))
    ));
    for (delay, grace) in [(4900, 0), (0, 4900), (u64::MAX, 0)] {
        let mut entry = item("a", "off", delay);
        entry.grace_ms = grace;
        kind(
            plans.store(&plan("EXAMPLE1", 1, vec![entry]), &driver),
            d::ErrorKind::OutOfRange,
        );
    }
    kind(
        plans.store(
            &plan(
                "EXAMPLE1",
                1,
                vec![item("a", "off", 0); MAX_SAFE_ITEMS_PER_DEVICE + 1],
            ),
            &driver,
        ),
        d::ErrorKind::OutOfRange,
    );
    plans
        .store(&plan("EXAMPLE1", 1, Vec::new()), &driver)
        .unwrap();
    let result = plans
        .execute(
            SafeScope::Device("EXAMPLE1".into()),
            &mut driver,
            Instant::now(),
        )
        .unwrap();
    assert!(result[0].1.channels.is_empty());
    assert!(driver.calls.is_empty());
    assert!(plans.opened(&opened("EXAMPLE1")).is_err());
    plans.closed("EXAMPLE1").unwrap();
    assert!(plans.closed("EXAMPLE1").is_err());
    plans.opened(&opened("EXAMPLE1")).unwrap();
    // Reopening does not carry the old safety plan or its revision.
    plans
        .store(&plan("EXAMPLE1", 0, Vec::new()), &driver)
        .unwrap();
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
