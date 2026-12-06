use super::*;
use gpui::TestAppContext;
use hbs_runs::ResultsError;
use hbs_workspace::Navigator;

struct Host(Entity<ResultsView>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

fn history(folder: &str) -> HistoryState {
    let folder: Arc<Path> = Path::new(folder).into();
    HistoryState::Ready(Arc::from([RunEntry {
        owned_bytes: Err(hbs_schema::human_text!(
            "Record size unavailable",
            "기록 크기 없음"
        )),
        started_utc: Some("20260101T000000Z".into()),
        target: None,
        refusal: None,
        source: None,
        header: None,
        verdicts: None,
        tests: Arc::from([]),
        state: EntryState::Unreadable(ResultsError::Read {
            path: folder.clone(),
            detail: hbs_schema::human_text!("Could not read record", "기록을 읽지 못함"),
        }),
        folder,
    }]))
}

#[gpui::test]
fn clicking_the_visible_history_row_while_its_replacement_is_being_built_opens_its_folder(
    cx: &mut TestAppContext,
) {
    let a = "C:/example/history-a";
    let b = "C:/example/history-b";
    let (host, visual) = cx.add_window_view(|w, cx| {
        let services = ResultsServices::new(
            cx.new(Runs::new),
            cx.new(Documents::new),
            cx.new(Navigator::new),
        );
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        Host(create_results(services, appearance, 0, w, cx))
    });
    let view = visual.update(|_, cx| host.read(cx).0.clone());
    visual.update(|_, cx| view.update(cx, |v, cx| v.set_history(history(a), cx)));
    visual.run_until_parked();
    let old = visual.update(|w, cx| {
        view.update(cx, |v, cx| {
            let old = TreeEvent::Selected {
                id: v.history_rows.row(0).unwrap().id,
            };
            let tree = v.history.clone();
            v.set_history(history(b), cx);
            // The replacement's foreground installation cannot run inside this update.
            v.history_event(&tree, &old, w, cx);
            assert_eq!(v.wanted.as_deref(), Some(Path::new(a)));
            old
        })
    });
    visual.run_until_parked();
    visual.update(|w, cx| {
        view.update(cx, |v, cx| {
            let tree = v.history.clone();
            v.history_event(&tree, &old, w, cx);
            assert_eq!(v.wanted.as_deref(), Some(Path::new(a)));
            let current = TreeEvent::Selected {
                id: v.history_rows.row(0).unwrap().id,
            };
            v.history_event(&tree, &current, w, cx);
            assert_eq!(v.wanted.as_deref(), Some(Path::new(b)));
            let refused = v.ask_removal(cx).unwrap_err();
            assert_eq!(
                [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                    .map(|lang| refused.text_in(lang)),
                [
                    "Unavailable (reading run history)",
                    "쓸 수 없음(실행 이력을 읽는 중)"
                ]
            );
        });
    });
}

#[gpui::test]
fn walking_reaches_only_a_recorded_tail_and_a_replacement_discards_pending_motion(
    cx: &mut TestAppContext,
) {
    use hbs_runs::debug::{
        DebugCommand, RecordedPlace, RecordedPoint, RecordedPosition, RecordedWalk,
    };
    use hbs_schema::{ClockName, Nanos, Source};
    let (host, visual) = cx.add_window_view(|w, cx| {
        let services = ResultsServices::new(
            cx.new(Runs::new),
            cx.new(Documents::new),
            cx.new(Navigator::new),
        );
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        Host(create_results(services, look, 0, w, cx))
    });
    let view = visual.update(|_, cx| host.read(cx).0.clone());
    let cursor = RecordedWalk::new(
        Source::Simulated,
        ClockName::Virtual,
        vec![
            RecordedPoint {
                place: RecordedPlace::Line,
                number: 7,
                position: RecordedPosition::Frames(Arc::from([])),
                step: None,
                time: Some(Nanos(12)),
                clock: Some(ClockName::Virtual),
            },
            RecordedPoint {
                place: RecordedPlace::End,
                number: 13,
                position: RecordedPosition::End,
                step: None,
                time: None,
                clock: None,
            },
        ]
        .into(),
    )
    .unwrap();
    let start = |v: &mut ResultsView, cx: &mut Context<ResultsView>| {
        v.replace_record(Some(Arc::new(hbs_runs::fixtures::pass_results())), cx);
        v.cursor = Some(cursor.clone());
        v.update_position();
        v.record_command(DebugCommand::Stop, cx).unwrap();
    };
    visual.update(|_, cx| {
        view.update(cx, |v, cx| {
            start(v, cx);
            assert!(v.moving);
            assert_eq!(v.frame().position.unwrap().number, 7);
            v.show_unavailable("기록 없음".into(), cx);
        })
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        view.update(cx, |v, cx| {
            assert!(v.frame().position.is_none());
            start(v, cx);
        })
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        view.update(cx, |v, _| {
            let point = v.frame().position.unwrap();
            assert_eq!(
                (point.number, point.position, point.time),
                (13, RecordedPosition::End, None)
            );
            assert!(
                v.frame
                    .position_words
                    .as_deref()
                    .unwrap()
                    .contains("기록 끝")
            );
            assert!(!v.moving);
        })
    });
}

/// Package FU3-UI (G7 2 of UIX, the mock's history rows: `padding-left: 10px`, no chevron): a
/// history row's words start at the row's padding, with no record shown beside it. Catches the
/// empty chevron slot of before (the time began 26 DIP in at UI 14).
#[gpui::test]
fn a_history_row_starts_at_its_padding(cx: &mut TestAppContext) {
    let (host, visual) = cx.add_window_view(|w, cx| {
        let services = ResultsServices::new(
            cx.new(Runs::new),
            cx.new(Documents::new),
            cx.new(Navigator::new),
        );
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        Host(create_results(services, appearance, 0, w, cx))
    });
    let view = visual.update(|_, cx| host.read(cx).0.clone());
    visual
        .update(|_, cx| view.update(cx, |v, cx| v.set_history(history("C:/example/history"), cx)));
    visual.run_until_parked();
    visual.update(|w, cx| w.draw(cx).clear(cx));
    let (row, padding) = visual.update(|_, cx| {
        let v = view.read(cx);
        let frame = v.history.read(cx).frame();
        let row = frame.rows.first().map(|row| row.bounds).unwrap();
        // A flat list starts on the region's start line (review L25).
        (
            row,
            f32::from(v.appearance.read(cx).snapshot().metrics.start_line()),
        )
    });
    let label = visual.debug_bounds("tree-label-0").unwrap();
    assert!(
        (label.left() - row.left() - gpui::px(padding)).abs() <= gpui::px(0.5),
        "{label:?} in {row:?}"
    );
}
