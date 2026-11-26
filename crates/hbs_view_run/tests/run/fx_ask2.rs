//! FX-ASK2 (ADR 0043): the run panel's question while the run's engine asks its person, from
//! hand snapshots of the runs model, in both languages; and the counts of a finished run whose
//! person lines took their answers, from the hand record `fixtures/s9/operator/answered.run.jsonl`.
use super::*;
use hbs_runs::{Known, PersonAsked, PersonLine, PersonReply, PersonWait, RunsSnapshot};
use hbs_schema::{ClockName, Nanos, ScopeSeg, StepRef};
use hbs_ui::UiLanguage::{English, Korean};
use hbs_view_run::{ActionState, PersonFrame, RunPanel};
use std::time::{Duration, Instant};

const RECORD: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");
/// The masked members of the hand record's header (`hbs_wire.md` 8) as a run writes them, by
/// hand.
const READABLE: &str = include_str!("../../../../fixtures/s9/operator/readable.cases");

/// The hand record with its masked members written as `READABLE` gives them.
fn readable() -> String {
    let mut lines = READABLE.lines();
    assert_eq!(lines.next(), Some("hbs-readable-header 1"));
    lines.fold(RECORD.to_owned(), |record, case| {
        let (masked, written) = case
            .split_once('\t')
            .unwrap_or_else(|| panic!("a case of two members: {case}"));
        assert!(record.contains(masked), "{masked}");
        record.replace(masked, written)
    })
}

/// The hand run asking `line` at line 8 of its test file, received at `now` with 60 s of its
/// limit left, an answer `answering` on its way.
fn asking(line: PersonLine, now: Instant, answering: Option<PersonReply>) -> RunsSnapshot {
    let mut snapshot = fixtures::running();
    let run = Arc::make_mut(snapshot.current.as_mut().unwrap());
    run.person = Some(Arc::new(PersonWait {
        asked: Arc::new(PersonAsked {
            run: "example".into(),
            token: 3,
            line: Known::Known(line),
            step: StepRef {
                input: hbs_schema::fixtures::digest('a'),
                line: 8,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
            },
            text: "Is the LED green?".into(),
            limit_ms: 60_000,
            at: (Known::Known(ClockName::Virtual), Nanos(0)),
            until: Nanos(60_000_000_000),
        }),
        received: now,
        deadline: Some(now + Duration::from_secs(60)),
        answering,
    }));
    snapshot
}

fn open_panel(
    cx: &mut TestAppContext,
    lang: hbs_ui::UiLanguage,
) -> (
    VisualTestContext,
    gpui::Entity<RunPanel>,
    hbs_view_run::RunServices,
) {
    crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(lang, c));
        create_run_panel(s, a, 0, w, c)
    })
}

fn shown(
    v: &mut VisualTestContext,
    panel: &gpui::Entity<RunPanel>,
    services: &hbs_view_run::RunServices,
    runs: RunsSnapshot,
) -> Option<PersonFrame> {
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| fixtures::publish(r, runs, cx))
    });
    draw(v);
    v.update(|_, cx| panel.read(cx).person())
}

fn words(frame: &PersonFrame) -> Vec<(String, ActionState)> {
    frame
        .answers
        .iter()
        .map(|(_, words, state)| (words.to_string(), state.clone()))
        .collect()
}

/// Goals 1 and 2, the panel's share: while the run asks, the panel shows that it awaits a
/// person's answer, the question as the run shows it, its file and line, the time left in real
/// time, and the answers the line takes (`예`, `아니오` to an `ask`, `확인` to an `operator`); an
/// answer on its way turns the answers off until the engine replies; the time left goes down on
/// the model's clock. The same in English. The slips: an `operator` offered yes and no, the time
/// left on the virtual clock (the run's 0 ns) or not refreshed, a second answer pressable while
/// one is on its way, a question shown after the asking ended.
#[gpui::test]
fn the_question_shows_its_text_place_time_left_and_answers_in_both_languages(
    cx: &mut TestAppContext,
) {
    for (lang, expected) in [
        (
            Korean,
            [
                "사람의 답을 기다림 · 질문",
                "example.hbt · 줄 8",
                "남은 시간 약 60초 · 엔진 시계",
                "사람의 답을 기다림 · 지시",
                "남은 시간 약 30초 · 엔진 시계",
            ],
        ),
        (
            English,
            [
                "Awaiting operator answer · Question",
                "example.hbt · Line 8",
                "About 60 s left · Engine clock",
                "Awaiting operator answer · Instruction",
                "About 30 s left · Engine clock",
            ],
        ),
    ] {
        let (mut v, panel, services) = open_panel(cx, lang);
        let now = v.executor().now();
        let ask = shown(
            &mut v,
            &panel,
            &services,
            asking(PersonLine::Ask, now, None),
        )
        .unwrap_or_else(|| panic!("{lang:?}: no question"));
        assert_eq!(ask.heading.as_ref(), expected[0]);
        assert_eq!(ask.text.as_ref(), "Is the LED green?");
        assert_eq!(ask.place.as_ref(), expected[1]);
        assert_eq!(ask.remaining.as_ref(), expected[2]);
        assert_eq!(ask.token, 3);
        let (yes, no, confirm) = match lang {
            Korean => ("예", "아니오", "확인"),
            English => ("Yes", "No", "Confirm"),
        };
        assert_eq!(
            words(&ask),
            [
                (yes.to_owned(), ActionState::Enabled),
                (no.to_owned(), ActionState::Enabled)
            ]
        );
        let operator = shown(
            &mut v,
            &panel,
            &services,
            asking(PersonLine::Operator, now, None),
        )
        .unwrap_or_else(|| panic!("{lang:?}: no instruction"));
        assert_eq!(operator.heading.as_ref(), expected[3]);
        assert_eq!(
            words(&operator),
            [(confirm.to_owned(), ActionState::Enabled)]
        );
        // Half the limit later on the model's clock, the time left the panel shows is half.
        v.executor().advance_clock(Duration::from_secs(30));
        draw(&mut v);
        let later = v.update(|_, cx| panel.read(cx).person());
        assert_eq!(
            later.map(|p| p.remaining.to_string()).as_deref(),
            Some(expected[4])
        );
        let waiting = shown(
            &mut v,
            &panel,
            &services,
            asking(PersonLine::Ask, now, Some(PersonReply::Yes)),
        )
        .unwrap_or_else(|| panic!("{lang:?}: no question"));
        let off = ActionState::Unavailable(
            match lang {
                Korean => "엔진 응답 대기",
                English => "Awaiting engine response",
            }
            .into(),
        );
        assert_eq!(
            words(&waiting),
            [(yes.to_owned(), off.clone()), (no.to_owned(), off)]
        );
        let refused =
            v.update(|_, cx| panel.update(cx, |p, cx| p.answer_person(PersonReply::Yes, cx)));
        assert!(refused.is_err(), "an answer while one is on its way");
        assert_eq!(
            shown(&mut v, &panel, &services, fixtures::running()),
            None,
            "a question after the asking ended"
        );
    }
}

/// Acceptance 4, the panel's share: the counts under a finished run's status name the new
/// reason in ux 3's fixed words, in both languages. The slip: `이 버전이 모르는 값
/// operator_timeout` in the counts (before the package).
#[gpui::test]
fn the_counts_of_a_finished_run_name_the_new_reason_in_both_languages(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("run-person-counts");
    let folder = root.join("20260101T000000Z-00000001");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("run.jsonl"), readable()).unwrap();
    let results = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    for (lang, expected) in [
        (
            Korean,
            "판정 · 통과 1 · 실패 1 · 판정 불가(운영자 응답 시간 넘김) 1",
        ),
        (
            English,
            "Verdicts · Passed 1 · Failed 1 · Indeterminate (Operator did not answer in time) 1",
        ),
    ] {
        let (mut v, panel, services) = open_panel(cx, lang);
        let _ = shown(
            &mut v,
            &panel,
            &services,
            fixtures::finished(&folder, results.clone()),
        );
        let summary = v.update(|_, cx| panel.read(cx).end_summary());
        assert_eq!(
            summary.map(|(text, _)| text.to_string()).as_deref(),
            Some(expected),
            "{lang:?}"
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
