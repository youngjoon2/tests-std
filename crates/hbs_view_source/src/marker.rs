//! The run markers of the `test` lines (package UXR-TEST; contract change UXR-C2, ADR 0071
//! decision 2; `ux.md` 4.8 「실행 표지」).
//!
//! The view finds the `test` lines in its analysis and gives their rows to the widget, which
//! draws a marker in the gutter's own column. A press on a marker runs that test without
//! debugging; the right button opens the marker's menu: `실행`, `디버그`, `결과로 가기`. The view
//! starts nothing: it tells the assembly ([`RunMarkerAction`]), which judges and starts as every
//! direct start does. The items that cannot be used now are off with the assembly's reason.

use std::{collections::HashSet, sync::Arc};

use gpui::{App, Context, SharedString};
use hbs_ui::editor::{ContextItem, RunMarkerPressed};
use hbs_workspace::TestKey;

use super::view::SourceView;
use crate::SourceNotice;

/// What a run marker asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerAction {
    /// `실행`: the direct start of the test without debugging (a press on the marker).
    Run,
    /// `디버그`: the direct start of a debug run of the test.
    Debug,
    /// `결과로 가기`: the test's last record in the results.
    GoToResults,
}

/// A person used a run marker: the test of its line and the action (`ux.md` 4.8). The assembly
/// runs it as the explorer's test row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunMarkerAction {
    pub test: TestKey,
    pub action: MarkerAction,
}

/// The assembly's judgment of a marker's actions: why the direct start of its test cannot start
/// now and why `결과로 가기` cannot, each English then Korean; `None` while it can.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkerJudgment {
    pub start: Option<[SharedString; 2]>,
    pub results: Option<[SharedString; 2]>,
}

/// The assembly's judgment of the markers' actions of the document's tests
/// ([`SourceView::set_marker_judgments`]): a value judged outside any drawing and given again
/// each time something it reads changed (package UXR-W3K, as the run panel's head since
/// UXR-FIN2). The view asks nobody while it draws or while its tooltip's words are asked, so a
/// frame drawn while the run panel or the workspace is in its own update reads nothing of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkerJudgments {
    /// Why the direct start of any test of the document cannot start now (the reasons that are
    /// not of its scope), English then Korean; `None` while it can.
    pub start: Option<[SharedString; 2]>,
    /// The words `결과로 가기` is off with for a test the explorer's marks hold no record of,
    /// English then Korean (`기록 없음`).
    pub no_record: [SharedString; 2],
    /// The tests of the document whose last record the explorer's marks hold.
    pub recorded: Arc<HashSet<TestKey>>,
}

impl MarkerJudgments {
    /// The judgment of `test`'s actions.
    pub fn of(&self, test: &TestKey) -> MarkerJudgment {
        MarkerJudgment {
            start: self.start.clone(),
            results: (!self.recorded.contains(test)).then(|| self.no_record.clone()),
        }
    }
}

/// The items of a marker's menu, in their order.
const ITEMS: [(MarkerAction, &str, &str); 3] = [
    (MarkerAction::Run, "Run", "실행"),
    (MarkerAction::Debug, "Debug", "디버그"),
    (MarkerAction::GoToResults, "Go to results", "결과로 가기"),
];

impl SourceView {
    /// Gives the judgment of the run markers' actions (`ux.md` 4.8: off with the same reason as
    /// every entry of the direct start). Without one every action of the markers is available
    /// to ask for; the assembly judges again before it starts anything. A judgment that differs
    /// from the one held asks the words of an open marker tooltip again (review UXR-RUN2 F2,
    /// package UXR-FIN), after this update: the widget asks this view for them, which it cannot
    /// read while it is updated (package UXR-W3K).
    pub fn set_marker_judgments(&mut self, judgments: MarkerJudgments, cx: &mut Context<Self>) {
        if self.marker_judgments.as_ref() == Some(&judgments) {
            return;
        }
        self.marker_judgments = Some(judgments);
        let editor = self.editor.downgrade();
        cx.defer(move |cx| {
            let _ = editor.update(cx, |editor, cx| editor.refresh_run_mark_tooltip(cx));
        });
    }

    /// The test of the run marker at `row` in the text the widget holds now; `None` for a row
    /// without one.
    pub fn marker_test(&self, row: usize) -> Option<TestKey> {
        let language = self.language.as_ref()?;
        let decorated = language.decorated.as_ref()?;
        decorated.runs.get(&row).cloned()
    }

    /// The rows of the run markers the widget draws now.
    pub fn marker_rows(&self, cx: &App) -> Vec<usize> {
        self.editor.read(cx).run_marks().iter().copied().collect()
    }

    /// The judgment of `test`'s actions, as the assembly last gave it.
    fn judged(&self, test: &TestKey) -> MarkerJudgment {
        self.marker_judgments
            .as_ref()
            .map(|judgments| judgments.of(test))
            .unwrap_or_default()
    }

    /// A press on a marker: the left button runs its test when it can; the right button opens
    /// its menu.
    pub(super) fn marker_pressed(&mut self, pressed: &RunMarkerPressed, cx: &mut Context<Self>) {
        if pressed.generation != self.editor.read(cx).generation() {
            return;
        }
        let Some(test) = self.marker_test(pressed.row) else {
            return;
        };
        if pressed.menu {
            self.marker_menu(pressed.generation, pressed.row, test, cx);
            return;
        }
        if self.judged(&test).start.is_none() {
            cx.emit(RunMarkerAction {
                test,
                action: MarkerAction::Run,
            });
        }
    }

    /// The words of the tooltip of the run marker of `row` in the window's language (package
    /// UXR-RUN2, `ux.md` 4.8: the action's name and why it is off): `실행` while a press runs its
    /// test, `실행 · 쓸 수 없음({이유})` while it cannot. `None` for a row without a marker.
    pub fn marker_tooltip(&self, row: usize, cx: &App) -> Option<SharedString> {
        let test = self.marker_test(row)?;
        let language = self.appearance.read(cx).snapshot().language;
        let (english, korean) = (ITEMS[0].1, ITEMS[0].2);
        let name = language.label(english, korean);
        Some(match self.judged(&test).start {
            None => name.into(),
            Some(reason) => {
                let reason = &reason[usize::from(language == hbs_ui::UiLanguage::Korean)];
                hbs_ui::ui_format!(
                    language,
                    "{name} · Unavailable ({reason})",
                    "{name} · 쓸 수 없음({reason})"
                )
                .into()
            }
        })
    }

    /// The labels of the menu of the marker of `test` in the window's language, with the reason
    /// of each item that is off: what the menu opened there lists.
    pub fn marker_menu_labels(
        &self,
        test: &TestKey,
        cx: &App,
    ) -> Vec<(SharedString, Option<SharedString>)> {
        let language = self.appearance.read(cx).snapshot().language;
        let judged = self.judged(test);
        ITEMS
            .iter()
            .map(|(action, english, korean)| {
                let reason = match action {
                    MarkerAction::Run | MarkerAction::Debug => judged.start.as_ref(),
                    MarkerAction::GoToResults => judged.results.as_ref(),
                };
                (
                    SharedString::from(language.label(english, korean)),
                    reason.map(|r| r[usize::from(language == hbs_ui::UiLanguage::Korean)].clone()),
                )
            })
            .collect()
    }

    /// Opens the menu of the marker of `row`, anchored at the start of its line.
    fn marker_menu(&mut self, generation: u64, row: usize, test: TestKey, cx: &mut Context<Self>) {
        let Some(offset) = self
            .services
            .documents()
            .read(cx)
            .snapshot(self.document)
            .and_then(|doc| doc.text.lines().get(row).map(|line| line.range.start))
        else {
            return;
        };
        let items = self
            .marker_menu_labels(&test, cx)
            .into_iter()
            .map(|(label, unavailable)| ContextItem {
                label,
                detail: None,
                unavailable,
            })
            .collect();
        let shown = self.editor.update(cx, |editor, cx| {
            editor.show_context_menu(generation, offset, items, cx)
        });
        match shown {
            Ok(true) => {
                self.context = None;
                self.marker_menu = Some((generation, test));
                if let Some(language) = &mut self.language {
                    language.menu = None;
                }
            }
            Ok(false) => {}
            Err(error) => self.notice(SourceNotice::Rejected(error), cx),
        }
    }

    /// The item `index` of a marker's menu was accepted: its action, when it is not off now.
    /// `false` when the menu accepted was not a marker's.
    pub(super) fn marker_accepted(
        &mut self,
        generation: u64,
        index: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((shown, test)) = self.marker_menu.take() else {
            return false;
        };
        if shown != generation {
            return true;
        }
        self.choose_marker_item(test, index, cx);
        true
    }

    /// Chooses the item `index` of the menu of the marker of `test` as a press on it does: an
    /// item that is off does nothing.
    pub fn choose_marker_item(&mut self, test: TestKey, index: usize, cx: &mut Context<Self>) {
        let Some((action, _, _)) = ITEMS.get(index) else {
            return;
        };
        let judged = self.judged(&test);
        let off = match action {
            MarkerAction::Run | MarkerAction::Debug => judged.start.is_some(),
            MarkerAction::GoToResults => judged.results.is_some(),
        };
        if !off {
            cx.emit(RunMarkerAction {
                test,
                action: *action,
            });
        }
    }
}

impl SourceView {
    /// Presses the run marker of `row` of the text the widget holds now, as a press of the left
    /// button (`menu` false) or the right one on it does; `false` when the row has no marker.
    pub fn press_marker(&mut self, row: usize, menu: bool, cx: &mut Context<Self>) -> bool {
        self.editor.update(cx, |editor, cx| {
            let generation = editor.generation();
            editor.press_run_marker(generation, row, menu, cx)
        })
    }
}
