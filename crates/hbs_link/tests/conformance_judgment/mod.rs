#![cfg(test)]
#![cfg(feature = "fixtures")]
use hbs_link::conformance::*;
use hbs_schema::{Digest, Name, TypeId, TypeName, UnitTable, Value, ValueType};

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}
fn input() -> (ConformanceKey, Vec<Vector>) {
    let manifest = hbs_bench::fixtures::manifest_relay8();
    let key = ConformanceKey {
        pack: manifest.id,
        version: manifest.version,
        pack_digest: Digest::new(&format!("sha256:{}", "0".repeat(64))).unwrap(),
        driver: TypeName::new("example.ascii_relay").unwrap(),
    };
    let case = TypeCase {
        id: TypeId::parse("relay@1").unwrap(),
        per_channel: true,
        groups: vec![name("readback")],
        verbs: Vec::new(),
        readings: Vec::new(),
        streams: Vec::new(),
        safe: Vec::new(),
        twin_roles: Vec::new(),
    };
    let vectors = required_vectors(&[case], &key.driver).unwrap();
    (key, vectors)
}
fn completed(vectors: &[Vector]) -> Vec<VectorResult> {
    vectors
        .iter()
        .map(|vector| VectorResult {
            vector: vector.clone(),
            completed_steps: vector.steps.len(),
            failure: None,
            notes: Vec::new(),
        })
        .collect()
}

#[test]
fn only_every_required_executed_step_grants_its_capability() {
    let (key, vectors) = input();
    assert_eq!(vectors.len(), 8);
    let full = judge(key.clone(), &vectors, completed(&vectors)).unwrap();
    assert_eq!(full.key, key);
    assert_eq!(full.verdict, Verdict::Passed);
    assert_eq!(full.capabilities.len(), 3);
    assert!(
        full.capabilities
            .iter()
            .all(|capability| capability.level == CapabilityLevel::SelfSimulated)
    );
    for index in 0..vectors.len() {
        for prefix in 0..vectors[index].steps.len() {
            let mut results = completed(&vectors);
            results[index].completed_steps = prefix;
            let report = judge(key.clone(), &vectors, results).unwrap();
            assert_eq!(report.verdict, Verdict::Failed);
            assert_eq!(report.failures[0].step, prefix);
            assert_eq!(report.failures[0].detail.kind, "not_executed");
            assert_eq!(
                report
                    .capabilities
                    .iter()
                    .find(|entry| entry.capability == vectors[index].capability)
                    .unwrap()
                    .level,
                CapabilityLevel::Declared
            );
        }
        let mut missing = completed(&vectors);
        missing.remove(index);
        assert_eq!(
            judge(key.clone(), &vectors, missing).unwrap().verdict,
            Verdict::Failed
        );
    }
}

#[test]
fn absent_changed_and_duplicate_vectors_or_results_are_never_passes() {
    let (key, vectors) = input();
    assert!(judge(key.clone(), &[], Vec::new()).is_err());
    assert_eq!(
        judge(key.clone(), &vectors, Vec::new()).unwrap().verdict,
        Verdict::Failed
    );
    for index in 0..7 {
        let mut missing = vectors.clone();
        missing.remove(index);
        assert!(judge(key.clone(), &missing, completed(&missing)).is_err());
    }
    let mut changed = completed(&vectors);
    changed[0].vector.steps.pop();
    assert!(judge(key.clone(), &vectors, changed).is_err());
    let mut doubled = completed(&vectors);
    doubled.push(doubled[0].clone());
    assert!(judge(key, &vectors, doubled).is_err());
}

#[test]
fn raw_failure_is_retained_and_one_type_cannot_hide_another_types_failure() {
    let (key, mut vectors) = input();
    let other = TypeId::parse("example.fan@1").unwrap();
    vectors.extend(builtin_vectors(&other).unwrap());
    let mut results = completed(&vectors);
    let index = results.len() - 1;
    let vector = &vectors[index];
    let failure = StepFailure {
        vector: vector.id.clone(),
        kind: other.clone(),
        capability: vector.capability.clone(),
        step: 2,
        detail: FailureDetail {
            kind: "byte_mismatch".into(),
            text: hbs_schema::language::LocalizedText::raw("Invented expected OFF".into()),
        },
        sent: b"ON\r\n".to_vec(),
        received: b"?\r\n".to_vec(),
    };
    results[index].completed_steps = 2;
    results[index].failure = Some(failure.clone());
    let report = judge(key, &vectors, results).unwrap();
    assert_eq!(report.failures, [failure]);
    assert_eq!(report.verdict, Verdict::Failed);
    assert_eq!(
        report
            .capabilities
            .iter()
            .find(|entry| entry.capability == Capability::SafetyEof)
            .unwrap()
            .level,
        CapabilityLevel::Declared
    );
}

#[test]
fn selected_inputs_have_declared_sources_and_missing_required_values_are_errors() {
    let mut parameter = Parameter {
        name: name("level"),
        value_type: ValueType::Int,
        required: true,
        default: None,
        range: None,
        test_value: None,
    };
    let units = UnitTable::product();
    assert!(select_parameters(&[parameter.clone()], &units).is_err());
    parameter.test_value = Some(Value::Text("1".into()));
    assert!(select_parameters(&[parameter.clone()], &units).is_err());
    parameter.test_value = Some(Value::Int(1));
    let explicit = select_parameters(&[parameter.clone()], &units).unwrap();
    assert_eq!(explicit[0].value, Value::Int(1));
    assert_eq!(explicit[0].source, "explicit host conformance stimulus");
    parameter.range = Some((Value::Int(2), Value::Int(7)));
    assert_eq!(
        select_parameters(&[parameter.clone()], &units).unwrap()[0].value,
        Value::Int(2)
    );
    parameter.default = Some(Value::Int(5));
    let chosen = select_parameters(&[parameter.clone()], &units).unwrap();
    assert_eq!(chosen[0].value, Value::Int(5));
    assert_eq!(chosen[0].source, "declared default");
    parameter.default = Some(Value::Text("5".into()));
    assert!(select_parameters(&[parameter], &units).is_err());
    let words = Parameter {
        name: name("state"),
        value_type: ValueType::Enum(vec![name("second"), name("first")]),
        required: true,
        default: None,
        range: None,
        test_value: None,
    };
    assert_eq!(
        select_parameters(&[words], &units).unwrap()[0].value,
        Value::Word(name("second"))
    );
    let omitted = Parameter {
        name: name("optional"),
        value_type: ValueType::Int,
        required: false,
        default: None,
        range: None,
        test_value: None,
    };
    assert!(
        select_parameters(std::slice::from_ref(&omitted), &units)
            .unwrap()
            .is_empty()
    );
    assert!(
        select_parameters(&[omitted.clone(), omitted], &units)
            .unwrap_err()
            .english
            .contains("duplicate")
    );
}
