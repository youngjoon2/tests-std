use super::read;
use hbs_record::{Capability, CapabilityVerification, EventBody, VerificationLevel, fixtures};
use hbs_runs::{RecordedDetails, RecordedVerdict, RunResults};
use hbs_ui::tree::TreeSource;
use std::{path::Path, sync::Arc};

#[test]
fn tree_rows_name_stimulus_verification_and_the_clock_of_each_recorded_interval() {
    let mut events = fixtures::events_suite().into_iter();
    let EventBody::Header(mut header) = events.next().unwrap().body else {
        panic!("suite reference must start with its header")
    };
    let main = header
        .roles
        .iter_mut()
        .find(|r| r.role.as_str() == "main")
        .unwrap();
    main.verification = vec![
        CapabilityVerification {
            capability: Capability::Base,
            level: VerificationLevel::Declared,
        },
        CapabilityVerification {
            capability: Capability::SafetyEof,
            level: VerificationLevel::SelfSimulated,
        },
    ];
    let verdicts = events
        .filter_map(|e| match e.body {
            EventBody::Verdict(mut judgement) => {
                if e.n == 21 {
                    judgement.evidence.as_mut().unwrap().earliest = None;
                }
                Some(RecordedVerdict {
                    number: e.n,
                    source: e.source,
                    judgement,
                })
            }
            _ => None,
        })
        .collect();
    let record = RunResults::new(
        Arc::new(header),
        Arc::new(fixtures::result_suite()),
        RecordedDetails {
            verdicts,
            ..RecordedDetails::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    let tree = read(Path::new("C:/example/run").into(), &record, 1);
    let labels: Vec<_> = (0..tree.len())
        .map(|i| tree.row(i).unwrap().label.to_string())
        .collect();
    for exact in [
        "main · base · 선언됨",
        "main · safety_eof · 자기 시뮬레이션과 일치",
        "사건 21 · 시뮬레이션 · 값 BOOT OK · 출처 측정 · 기록 · 창 0..3000000000 ns · 가상 · 측정 · 알 수 없음..300000000 ns · 가상 · 표본 1 · 가장 긴 간격 알 수 없음 · 기록 · 장벽 300000000 ns · 가상",
        "사건 27 · 시뮬레이션 · 값 알 수 없음 · 출처 알 수 없음 · 기록 · 창 200000000..1000000000 ns · 가상 · 표본 0 · 가장 긴 간격 알 수 없음 · 기록 · 장벽 1000000000 ns · 가상 · 자극 미확인",
    ] {
        assert!(labels.iter().any(|label| label == exact), "{exact}");
    }
    let hold = labels
        .iter()
        .find(|label| label.starts_with("사건 26 · "))
        .unwrap();
    for field in [
        "기록 · 창 200000000..1000000000 ns · 가상",
        "측정 · 300000000..500000000 ns · 가상",
        "기록 · 가장 긴 간격 100000000 ns · 가상",
        "기록 · 유지 200000000 ns · 가상",
    ] {
        assert!(hold.contains(field), "{field}");
    }
}
