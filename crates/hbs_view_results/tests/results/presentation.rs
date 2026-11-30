use super::read;
use hbs_record::{Capability, CapabilityVerification, EventBody, VerificationLevel, fixtures};
use hbs_runs::{RecordedDetails, RecordedVerdict, RunResults};
use hbs_ui::tree::TreeSource;
use std::{path::Path, sync::Arc};

fn presented(tree: &super::Items) -> Vec<String> {
    tree.header
        .iter()
        .map(|i| i.label.to_string())
        .chain((0..tree.len()).map(|i| {
            tree.row_tooltip(i)
                .unwrap_or_else(|| tree.row(i).unwrap().label)
                .to_string()
        }))
        .collect()
}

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
                    answer: None,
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
    let tree = read(
        hbs_ui::UiLanguage::Korean,
        Path::new("C:/example/run").into(),
        &record,
        1,
    );
    let labels = presented(&tree);
    let english = read(
        hbs_ui::UiLanguage::English,
        Path::new("C:/example/run").into(),
        &record,
        1,
    );
    let english = presented(&english);
    assert!(
        english.iter().any(|l| l == "main · base · Declared"),
        "{english:?}"
    );
    assert!(
        english
            .iter()
            .any(|l| l.contains("BOOT OK") && l.contains("Event 21"))
    );
    for exact in [
        "main · base · 선언됨",
        "main · safety_eof · 자기 시뮬레이션과 일치",
        "사건 21 · 시뮬레이션 · 값 BOOT OK · 출처 측정 · 기록 · 창 0..3 s · 가상 · 측정 · 알 수 없음..300 ms · 가상 · 표본 1 · 가장 긴 간격 알 수 없음 · 기록 · 장벽 300 ms · 가상",
        "사건 27 · 시뮬레이션 · 값 알 수 없음 · 출처 알 수 없음 · 기록 · 창 0.2..1 s · 가상 · 표본 0 · 가장 긴 간격 알 수 없음 · 기록 · 장벽 1 s · 가상 · 자극 미확인",
    ] {
        assert!(labels.iter().any(|label| label == exact), "{exact}");
    }
    let hold = labels
        .iter()
        .find(|label| label.starts_with("사건 26 · "))
        .unwrap();
    for field in [
        "기록 · 창 0.2..1 s · 가상",
        "측정 · 300..500 ms · 가상",
        "기록 · 가장 긴 간격 100 ms · 가상",
        "기록 · 유지 200 ms · 가상",
    ] {
        assert!(hold.contains(field), "{field}");
    }
}

#[test]
fn bench_stage_keeps_each_recorded_role_and_channel_source_and_verification() {
    use hbs_schema::Source;
    let base = hbs_runs::fixtures::pass_results();
    let mut header = base.header().clone();
    header.target = Source::Bench;
    let main = &mut header.roles[0];
    main.source = Source::Bench;
    main.driver = Some("example.driver".into());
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
    let mut result = base.result().clone();
    result.source = Source::Bench;
    let mut ends = base.end_states().to_vec();
    assert!(!ends.is_empty());
    for end in &mut ends {
        end.source = Source::Bench;
    }
    let record = RunResults::new(
        Arc::new(header),
        Arc::new(result),
        RecordedDetails {
            end_states: ends.clone().into(),
            ..RecordedDetails::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    let tree = read(
        hbs_ui::UiLanguage::Korean,
        Path::new("C:/example/bench-run").into(),
        &record,
        1,
    );
    let shown = tree.shown.as_ref().unwrap();
    assert!(!shown.rows.is_empty());
    assert!(shown.rows.iter().all(|row| row.stage == "벤치 실행"));
    assert_eq!(shown.source, Some("벤치 드라이버"));
    assert_eq!(shown.channels.len(), ends.len());
    for (channel, event) in shown.channels.iter().zip(ends) {
        assert_eq!(
            (channel.number, channel.source, channel.state),
            (event.number, event.source, event.channel.state)
        );
    }
    let labels = presented(&tree);
    for exact in [
        "main · 벤치 드라이버 · example.driver",
        "main · base · 선언됨",
        "main · safety_eof · 자기 시뮬레이션과 일치",
    ] {
        assert!(labels.iter().any(|l| l == exact), "{exact}");
    }
}

/// FX-UI3 (FR judgment 96 on the FX-UI2e request 2): the position word of a verdict's evidence is
/// ux 3's `Measurement` in English, as the `let` rows have it, and `측정` in Korean. Catches the
/// English `Measured` of before FX-UI3.
#[test]
fn the_evidence_position_is_the_fixed_word_measurement() {
    let record = hbs_runs::fixtures::pass_results();
    for (lang, word, value) in [
        (hbs_ui::UiLanguage::English, "Measurement · ", " · Value "),
        (hbs_ui::UiLanguage::Korean, "측정 · ", " · 값 "),
    ] {
        let tree = read(lang, Path::new("C:/example/run").into(), &record, 1);
        let labels = presented(&tree);
        let evidence: Vec<&String> = labels.iter().filter(|l| l.contains(value)).collect();
        assert!(!evidence.is_empty(), "{lang:?}: {labels:#?}");
        assert!(
            evidence.iter().any(|label| label.contains(word)),
            "{lang:?}: {evidence:#?}"
        );
        assert!(
            labels.iter().all(|label| !label.contains("Measured")),
            "{lang:?}: {labels:#?}"
        );
    }
}

#[test]
fn a_record_page_formats_only_its_own_verdicts() {
    let mut events = fixtures::events_suite().into_iter();
    let EventBody::Header(header) = events.next().unwrap().body else {
        panic!("header")
    };
    let verdicts = events
        .filter_map(|e| match e.body {
            EventBody::Verdict(judgement) => Some(RecordedVerdict {
                number: e.n,
                source: e.source,
                judgement,
                answer: None,
            }),
            _ => None,
        })
        .collect();
    let record = RunResults::new(
        Arc::new(header),
        Arc::new(fixtures::result_suite()),
        RecordedDetails {
            verdicts,
            ..Default::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    let all = super::evidence_page(&record, 0..record.result().tests.len(), |e| e.number);
    assert!(all.iter().flatten().count() > 0);
    for start in 0..=all.len() {
        let mut formatted = 0;
        let page = super::evidence_page(&record, start..start + 1, |e| {
            formatted += 1;
            e.number
        });
        assert_eq!(page, all[start..(start + 1).min(all.len())]);
        assert_eq!(formatted, page.iter().flatten().count());
    }
}

/// C-F14 of the independent review of FU3: a step two tests both run (the same `StepRef` in
/// each test's lines, as a group both call) takes one verdict event in each, in record order,
/// and a page of the second test alone skips the first test's event. Catches a page that gives
/// the second test the first test's event, as without the count of the steps before the page.
#[test]
fn a_step_repeated_across_tests_gives_each_page_its_own_verdict() {
    let mut events = fixtures::events_suite().into_iter();
    let EventBody::Header(header) = events.next().unwrap().body else {
        panic!("header")
    };
    let mut result = fixtures::result_suite();
    assert!(result.tests.len() >= 2, "two tests");
    let shared = result.tests[0].lines[0].step.clone();
    for test in result.tests.iter_mut().take(2) {
        test.lines.truncate(1);
        test.lines[0].step = shared.clone();
    }
    result.tests.truncate(2);
    // The record's first two verdicts are the shared step's, by hand; the rest are left out.
    let verdicts: Vec<RecordedVerdict> = events
        .filter_map(|e| match e.body {
            EventBody::Verdict(mut judgement) => {
                judgement.step = shared.clone();
                judgement.unrun = None;
                Some(RecordedVerdict {
                    number: e.n,
                    source: e.source,
                    judgement,
                    answer: None,
                })
            }
            _ => None,
        })
        .take(2)
        .collect();
    let [first, second] = [verdicts[0].number, verdicts[1].number];
    assert!(first < second);
    let record = RunResults::new(
        Arc::new(header),
        Arc::new(result),
        RecordedDetails {
            verdicts: verdicts.into(),
            ..Default::default()
        },
        Arc::from([]),
        Arc::from([]),
    );
    let number = |e: &RecordedVerdict| e.number;
    assert_eq!(
        super::evidence_page(&record, 0..2, number),
        [vec![first], vec![second]]
    );
    assert_eq!(super::evidence_page(&record, 0..1, number), [vec![first]]);
    assert_eq!(super::evidence_page(&record, 1..2, number), [vec![second]]);
}
