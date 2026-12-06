//! The bench run confirmation (contract 59, 4.3; `hbs_view_bench.md` 「AI 조작: 벤치 실행 확인」):
//! the window the person answers for every bench run an AI operation starts on a bench the
//! person armed before. The view only shows the run and gives the person's press as an event;
//! the assembly starts the run on [시작] and ends the operation's card on [취소]. No operation,
//! setting or allowed kind answers it.
use crate::{BenchAction, bench_labels};
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString, Window, div,
    prelude::*,
};
use hbs_station::{Station, StationEvent};
use hbs_ui::{Button, UiAppearance, UiLanguage, UiPhrase, focus_handle};
use std::sync::Arc;

/// The window's title for a bench run an AI operation starts.
pub const BENCH_RUN_TITLE: UiPhrase = UiPhrase::new(
    "Bench run an AI operation starts",
    "AI가 시작하는 벤치 실행",
);
/// The window's title for the person's rerun of the last bench run (judgment J133, contract
/// change KEY-C, `hbs_view_run.md` KEY-C 2; `ux.md` 7.1 「벤치 다시 실행의 확인」).
pub const BENCH_RERUN_TITLE: UiPhrase =
    UiPhrase::new("Run again on the bench", "벤치에서 다시 실행");

/// Who asks for the bench run: an AI operation (its agent and card), or the person's rerun of
/// the last run (the key, the button or the palette).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchRunOrigin {
    /// The conversation's agent, as the conversation names it, and the operation card's number
    /// in its conversation.
    Operation { agent: SharedString, card: u64 },
    /// The last run again on the bench (`shell.run.rerun`).
    Rerun,
}

/// The run the window asks about, as the assembly made it from the operation's arguments and
/// the workspace's choices. The names are those the screen shows; nothing of where a device is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchRunRequest {
    /// The bench file's name.
    pub bench: SharedString,
    /// The DUT profile's name.
    pub profile: SharedString,
    /// The test file, as the operation named it.
    pub file: SharedString,
    /// The test or the tag the run is chosen by, as named; `None` for all the file's tests.
    pub selection: Option<BenchRunSelection>,
    pub debug: bool,
    /// Who asks for the run.
    pub origin: BenchRunOrigin,
    /// The line `실행: 실패한 것만 다시 실행` said before the run (`ux.md` 7 「실패한 것만 다시
    /// 실행」: `다시 돌릴 테스트 {n}개 · 실패 {a} · …`), in both languages, when that command asks
    /// for this rerun. The window shows it above the tests' names; it starts nothing.
    pub rerun_line: Option<hbs_schema::language::LocalizedText>,
}

/// What a bench run is chosen by, besides its file: a test or a tag, by the name the operation
/// gave (the row says which in the window's language: `test …` / `테스트 …`), or the tests a
/// rerun of the failed tests runs again, by their names (package UXR-RUN2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchRunSelection {
    Test(SharedString),
    Tag(SharedString),
    Tests(Arc<[SharedString]>),
}

/// How many names of [`BenchRunSelection::Tests`] the window lists, one row each; the rest are
/// counted on one more row (`외 {n}개`).
pub const RERUN_NAMES_SHOWN: usize = 20;

/// The person's press (the window's only answers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchRunAnswer {
    /// [시작]: the run starts.
    Start,
    /// [취소] or Escape: no run.
    Cancel,
}

pub struct BenchRunConfirmation {
    station: Entity<Station>,
    request: BenchRunRequest,
    look: Entity<UiAppearance>,
    /// The rows in the window's language, made when it opens and when the language or the
    /// bench changes; never while drawing.
    rows: Arc<[SharedString]>,
    /// Why [시작] is off now: the bench is not armed (any more), in the window's language.
    start_reason: Option<SharedString>,
    language: UiLanguage,
    start: FocusHandle,
    cancel: FocusHandle,
}

impl EventEmitter<BenchRunAnswer> for BenchRunConfirmation {}

impl BenchRunConfirmation {
    /// The window for `request` over the station's bench.
    pub fn new(
        station: Entity<Station>,
        request: BenchRunRequest,
        look: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&station, |this, _, event: &StationEvent, cx| {
            if let StationEvent::Changed(_) = event {
                this.refresh(cx);
            }
        })
        .detach();
        cx.observe(&look, |this, _, cx| this.refresh(cx)).detach();
        let language = look.read(cx).snapshot().language;
        let mut view = Self {
            station,
            request,
            look,
            rows: Arc::from([]),
            start_reason: None,
            language,
            cancel: focus_handle(1, cx),
            start: focus_handle(2, cx),
        };
        view.refresh(cx);
        view
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let snapshot = self.station.read(cx).snapshot();
        let bench = &snapshot.bench;
        let state = bench.status_in(bench_labels(lang));
        self.rows = rows_in(lang, &self.request, &state);
        // A run takes an armed, fresh bench: the reason the panel's armed-only buttons give.
        self.start_reason = BenchAction::Keep
            .unavailable(bench)
            .map(|reason| reason.text(lang).to_owned().into());
        self.language = lang;
        cx.notify();
    }

    /// The rows the window shows, in its language.
    pub fn rows(&self) -> Arc<[SharedString]> {
        self.rows.clone()
    }

    /// Why [시작] is off now; `None` while the bench is armed.
    pub fn start_reason(&self) -> Option<&str> {
        self.start_reason.as_deref()
    }

    /// The run the window asks about.
    pub fn request(&self) -> &BenchRunRequest {
        &self.request
    }

    /// The focus of [시작], to reach it with Tab.
    pub fn start_focus(&self) -> &FocusHandle {
        &self.start
    }

    /// The person pressed `answer`. [시작] is not taken while it is off.
    pub fn answer(&mut self, answer: BenchRunAnswer, cx: &mut Context<Self>) {
        if answer == BenchRunAnswer::Start && self.start_reason.is_some() {
            return;
        }
        cx.emit(answer);
    }

    fn key(&mut self, event: &gpui::KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let mods = event.keystroke.modifiers;
        if mods.alt || mods.platform || mods.control || mods.function {
            return;
        }
        match event.keystroke.key.as_str() {
            "escape" if !mods.shift => {
                if !event.is_held {
                    self.answer(BenchRunAnswer::Cancel, cx);
                }
                cx.stop_propagation();
            }
            "tab" => {
                let next = if self.cancel.is_focused(window) {
                    &self.start
                } else {
                    &self.cancel
                };
                window.focus(next, cx);
                cx.stop_propagation();
            }
            _ => {}
        }
    }
}

/// The rows of `request` in `lang`, the bench's state words `state` beside its name.
fn rows_in(lang: UiLanguage, request: &BenchRunRequest, state: &str) -> Arc<[SharedString]> {
    let selection = match &request.selection {
        None => lang.label("All tests", "모든 테스트").to_owned(),
        Some(BenchRunSelection::Test(name)) => {
            hbs_ui::ui_format!(lang, "test {name}", "테스트 {name}")
        }
        Some(BenchRunSelection::Tag(name)) => hbs_ui::ui_format!(lang, "tag {name}", "태그 {name}"),
        Some(BenchRunSelection::Tests(names)) => {
            let n = names.len();
            let tests = hbs_ui::english_noun(n, "test", "tests");
            hbs_ui::ui_format!(lang, "{n} {tests}", "테스트 {n}개")
        }
    };
    let debug = if request.debug {
        lang.label("Debug · On", "디버그 · 켬")
    } else {
        lang.label("Debug · Off", "디버그 · 끔")
    };
    let mut rows = vec![
        hbs_ui::ui_format!(
            lang,
            "Bench · {} · {state}",
            "벤치 · {} · {state}",
            request.bench
        ),
        hbs_ui::ui_format!(lang, "DUT profile · {}", "DUT 프로필 · {}", request.profile),
        hbs_ui::ui_format!(
            lang,
            "Test file · {} · {selection}",
            "테스트 파일 · {} · {selection}",
            request.file
        ),
    ];
    // A rerun of the failed tests (package UXR-RUN2, `ux.md` 7): its line, then the tests it runs
    // again, one row each. Words only: the window still waits for the person's [시작].
    if let Some(line) = &request.rerun_line {
        rows.push(
            line.text(lang.select(
                hbs_schema::language::Language::English,
                hbs_schema::language::Language::Korean,
            ))
            .to_owned(),
        );
    }
    if let Some(BenchRunSelection::Tests(names)) = &request.selection {
        for name in names.iter().take(RERUN_NAMES_SHOWN) {
            rows.push(hbs_ui::ui_format!(lang, "Test · {name}", "테스트 · {name}"));
        }
        let more = names.len().saturating_sub(RERUN_NAMES_SHOWN);
        if more > 0 {
            rows.push(hbs_ui::ui_format!(lang, "{more} more", "외 {more}개"));
        }
    }
    rows.push(debug.to_owned());
    if let BenchRunOrigin::Operation { agent, card } = &request.origin {
        rows.push(hbs_ui::ui_format!(
            lang,
            "Agent · {} · Operation {}",
            "에이전트 · {} · 조작 {}",
            agent,
            card
        ));
    }
    rows.into_iter().map(SharedString::from).collect()
}

impl Focusable for BenchRunConfirmation {
    /// The first focus is [취소] (`ux.md` 8.1).
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.cancel.clone()
    }
}

impl Render for BenchRunConfirmation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.language;
        let cancel = cx.weak_entity();
        let start = cx.weak_entity();
        div()
            .on_key_down(cx.listener(Self::key))
            .flex()
            .flex_col()
            .child(match self.request.origin {
                BenchRunOrigin::Operation { .. } => BENCH_RUN_TITLE.text(lang),
                BenchRunOrigin::Rerun => BENCH_RERUN_TITLE.text(lang),
            })
            .children(self.rows.iter().cloned().map(hbs_ui::painted_text))
            .child(
                div()
                    .flex()
                    .child(
                        Button::new(
                            "bench-run-cancel",
                            lang.label("Cancel", "취소"),
                            &self.cancel,
                            self.look.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = cancel.update(cx, |v, cx| v.answer(BenchRunAnswer::Cancel, cx));
                        }),
                    )
                    .child(
                        Button::new(
                            "bench-run-start",
                            lang.label("Start", "시작"),
                            &self.start,
                            self.look.clone(),
                        )
                        .disabled(self.start_reason.is_some())
                        .unavailable(self.start_reason.clone().map(|reason| {
                            hbs_ui::ui_format!(
                                lang,
                                "Unavailable ({reason})",
                                "쓸 수 없음({reason})"
                            )
                            .into()
                        }))
                        .on_activate(move |_, cx| {
                            let _ = start.update(cx, |v, cx| v.answer(BenchRunAnswer::Start, cx));
                        }),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, TestAppContext};

    fn request() -> BenchRunRequest {
        BenchRunRequest {
            bench: "desk1".into(),
            profile: "board".into(),
            file: "welcome.hbt".into(),
            selection: None,
            debug: false,
            origin: BenchRunOrigin::Operation {
                agent: "Claude".into(),
                card: 2,
            },
            rerun_line: None,
        }
    }

    /// The rows in both languages (the bench and its state words, the DUT profile, the file and
    /// its tests, the debug mode, the agent and the card), [시작] off while the bench is not
    /// armed, the first focus [취소], and the presses as events: Escape and [취소] cancel, [시작]
    /// gives nothing while it is off. Catches a row left out or in the other language, a start
    /// taken from a bench that is not armed, and a first focus on [시작].
    #[gpui::test]
    fn the_confirmation_shows_the_run_and_gives_only_the_persons_presses(cx: &mut TestAppContext) {
        let station = cx.new(|cx| Station::new(None, cx));
        let (view, visual) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
            BenchRunConfirmation::new(station.clone(), request(), look, cx)
        });
        let answers: std::rc::Rc<std::cell::RefCell<Vec<BenchRunAnswer>>> = Default::default();
        let sink = answers.clone();
        visual.update(|_, cx| {
            cx.subscribe(&view, move |_, answer: &BenchRunAnswer, _| {
                sink.borrow_mut().push(*answer)
            })
            .detach()
        });
        visual.run_until_parked();
        visual.update(|w, cx| {
            w.draw(cx).clear(cx);
            let v = view.read(cx);
            let rows: Vec<String> = v.rows().iter().map(|r| r.to_string()).collect();
            assert_eq!(
                rows,
                [
                    "벤치 · desk1 · 연결 안 됨",
                    "DUT 프로필 · board",
                    "테스트 파일 · welcome.hbt · 모든 테스트",
                    "디버그 · 끔",
                    "에이전트 · Claude · 조작 2",
                ]
            );
            assert_eq!(v.start_reason(), Some("연결 안 됨"));
            assert!(v.focus_handle(cx) == v.cancel);
        });
        visual.update(|_, cx| view.update(cx, |v, cx| v.answer(BenchRunAnswer::Start, cx)));
        visual.run_until_parked();
        assert!(
            answers.borrow().is_empty(),
            "no start from a bench that is not armed"
        );
        visual.update(|w, cx| {
            let focus = view.read(cx).cancel.clone();
            w.focus(&focus, cx);
        });
        visual.simulate_keystrokes("escape");
        visual.run_until_parked();
        assert_eq!(*answers.borrow(), [BenchRunAnswer::Cancel]);
        let english = rows_in(UiLanguage::English, &request(), "Armed");
        assert_eq!(english[0].as_ref(), "Bench · desk1 · Armed");
        assert_eq!(english[2].as_ref(), "Test file · welcome.hbt · All tests");
        assert_eq!(english[4].as_ref(), "Agent · Claude · Operation 2");
        let chosen = BenchRunRequest {
            selection: Some(BenchRunSelection::Test("Power on".into())),
            debug: true,
            ..request()
        };
        let korean = rows_in(UiLanguage::Korean, &chosen, "무장됨");
        assert_eq!(
            korean[2].as_ref(),
            "테스트 파일 · welcome.hbt · 테스트 Power on"
        );
        assert_eq!(korean[3].as_ref(), "디버그 · 켬");
    }
    /// Judgment J133 (`hbs_view_run.md` KEY-C 2, `ux.md` 7.1): the person's rerun on the bench
    /// shows the four rows of the run and no agent's row. Catches the window of a rerun that
    /// names an agent or leaves a row of the run out.
    #[test]
    fn a_rerun_shows_the_run_without_an_agent() {
        let rerun = BenchRunRequest {
            origin: BenchRunOrigin::Rerun,
            ..request()
        };
        let rows = rows_in(UiLanguage::Korean, &rerun, "무장됨");
        assert_eq!(
            rows.iter().map(|row| row.as_ref()).collect::<Vec<_>>(),
            [
                "벤치 · desk1 · 무장됨",
                "DUT 프로필 · board",
                "테스트 파일 · welcome.hbt · 모든 테스트",
                "디버그 · 끔",
            ]
        );
        assert_eq!(
            BENCH_RERUN_TITLE.text(UiLanguage::Korean),
            "벤치에서 다시 실행"
        );
    }

    /// Package UXR-RUN2 (`ux.md` 7 「실패한 것만 다시 실행」, 7.1): the bench rerun of the failed
    /// tests shows the line the command said, in the window's language, and the names of the
    /// tests it runs again, one row each, the ones past [`RERUN_NAMES_SHOWN`] counted on one row;
    /// a rerun of tests without the command's line lists the names alone. The new rows start
    /// nothing: with a bench that is not armed [시작] is off as before, a press of it gives no
    /// answer, and only the person's [취소] (Escape) does. Catches a line or a name left out, a
    /// list cut without its count, the line in the other language, and a window whose new rows
    /// answer [시작] on their own.
    #[gpui::test]
    fn a_rerun_of_the_failed_tests_shows_its_line_and_names_and_still_waits(
        cx: &mut TestAppContext,
    ) {
        let names: Arc<[SharedString]> = ["Fails", "Undecided", "Errs"]
            .into_iter()
            .map(SharedString::from)
            .collect();
        let line = hbs_schema::language::LocalizedText {
            english: "3 tests to run again · Failed 1 · Indeterminate 1 · Error 1".into(),
            korean: "다시 돌릴 테스트 3개 · 실패 1 · 판정 불가 1 · 오류 1".into(),
        };
        let failed = BenchRunRequest {
            selection: Some(BenchRunSelection::Tests(names.clone())),
            origin: BenchRunOrigin::Rerun,
            rerun_line: Some(line.clone()),
            ..request()
        };
        let rows = |lang, request: &BenchRunRequest| -> Vec<String> {
            rows_in(lang, request, "무장됨")
                .iter()
                .map(|row| row.to_string())
                .collect()
        };
        assert_eq!(
            rows(UiLanguage::Korean, &failed),
            [
                "벤치 · desk1 · 무장됨",
                "DUT 프로필 · board",
                "테스트 파일 · welcome.hbt · 테스트 3개",
                "다시 돌릴 테스트 3개 · 실패 1 · 판정 불가 1 · 오류 1",
                "테스트 · Fails",
                "테스트 · Undecided",
                "테스트 · Errs",
                "디버그 · 끔",
            ]
        );
        let english = rows(UiLanguage::English, &failed);
        assert_eq!(english[2], "Test file · welcome.hbt · 3 tests");
        assert_eq!(english[3], line.english);
        assert_eq!(english[4], "Test · Fails");
        // Many names: the first ones and the count of the rest.
        let many: Arc<[SharedString]> = (1..=RERUN_NAMES_SHOWN + 3)
            .map(|i| SharedString::from(format!("t{i}")))
            .collect();
        let long = BenchRunRequest {
            selection: Some(BenchRunSelection::Tests(many)),
            rerun_line: None,
            ..failed.clone()
        };
        let long = rows(UiLanguage::Korean, &long);
        assert_eq!(long[3], "테스트 · t1");
        assert_eq!(
            long[2 + RERUN_NAMES_SHOWN],
            format!("테스트 · t{RERUN_NAMES_SHOWN}")
        );
        assert_eq!(long[3 + RERUN_NAMES_SHOWN], "외 3개");
        assert_eq!(long.len(), 3 + RERUN_NAMES_SHOWN + 2);
        // The window over a bench that is not armed: [시작] off, nothing but [취소] answers.
        let station = cx.new(|cx| Station::new(None, cx));
        let (view, visual) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| a.set_language(UiLanguage::Korean, cx));
            BenchRunConfirmation::new(station.clone(), failed.clone(), look, cx)
        });
        let answers: std::rc::Rc<std::cell::RefCell<Vec<BenchRunAnswer>>> = Default::default();
        let sink = answers.clone();
        visual.update(|_, cx| {
            cx.subscribe(&view, move |_, answer: &BenchRunAnswer, _| {
                sink.borrow_mut().push(*answer)
            })
            .detach()
        });
        visual.run_until_parked();
        visual.update(|w, cx| {
            w.draw(cx).clear(cx);
            let v = view.read(cx);
            assert_eq!(v.rows()[3].as_ref(), line.korean);
            assert_eq!(v.start_reason(), Some("연결 안 됨"));
        });
        assert!(
            answers.borrow().is_empty(),
            "the window answers nothing by itself"
        );
        visual.update(|_, cx| view.update(cx, |v, cx| v.answer(BenchRunAnswer::Start, cx)));
        visual.run_until_parked();
        assert!(
            answers.borrow().is_empty(),
            "no start from a bench that is not armed"
        );
        visual.update(|w, cx| {
            let focus = view.read(cx).cancel.clone();
            w.focus(&focus, cx);
        });
        visual.simulate_keystrokes("escape");
        visual.run_until_parked();
        assert_eq!(*answers.borrow(), [BenchRunAnswer::Cancel]);
    }
}
