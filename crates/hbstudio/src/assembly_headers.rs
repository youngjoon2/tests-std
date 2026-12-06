//! Panel-local menus are rebuilt when opened, using the same view actions as the body.
use super::{Assembly, WindowParts, panel_tools};
use gpui::{App, WeakEntity};
use hbs_shell::{PanelHeader, PanelMenuItem};
use hbs_ui::{UiLanguage, UiPhrase, menu::MenuEntry};

fn item(label: UiPhrase) -> MenuEntry {
    MenuEntry::new(label.korean).with_english(Some(label.english.into()))
}

/// The entry, off with its reason in the words of the title menu and the panel's buttons
/// (`쓸 수 없음(이유)`, `ux.md` 1: the menus and the palette use the command's availability and
/// reason) while `reason` is given.
fn available(entry: MenuEntry, reason: Option<UiPhrase>) -> Option<MenuEntry> {
    match reason {
        Some(reason) => {
            let [english, korean] = [UiLanguage::English, UiLanguage::Korean].map(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({})",
                    "쓸 수 없음({})",
                    reason.text(lang)
                )
            });
            entry.disabled_in(english, korean).ok()
        }
        None => Some(entry),
    }
}

/// A run action's entry, off with the words its header button shows (package UXR-VIS fix 1):
/// the panel draws its actions' states in the window's language, so both halves are those words.
fn run_action(entry: MenuEntry, state: Option<&hbs_view_run::ActionState>) -> Option<MenuEntry> {
    let reasons = [UiLanguage::English, UiLanguage::Korean]
        .map(|lang| hbs_view_run::action_reason(lang, state));
    match reasons {
        [Some(english), Some(korean)] => entry.disabled_in(english, korean).ok(),
        _ => Some(entry),
    }
}

pub(super) fn run(parts: &WindowParts, cx: &mut App) -> PanelHeader {
    let header = panel_tools(&parts.run, hbs_view_run::RunPanel::header_tools, cx);
    let Some(panel) = parts.run.borrow().clone() else {
        return header;
    };
    header.more(move |cx| {
        let frame = panel.read(cx).frame();
        // The header's Stop and Rerun last, as the Run menu runs them (review L11), off with the
        // reason their buttons give while they cannot run (fix 1).
        let mut items: Vec<PanelMenuItem> = [
            (
                UiPhrase::new("Stop", "정지"),
                hbs_shell::RUN_STOP,
                frame.stop.as_ref(),
            ),
            (
                UiPhrase::new("Rerun last", "마지막 실행 다시"),
                hbs_shell::RUN_RERUN,
                frame.rerun.as_ref(),
            ),
        ]
        .into_iter()
        .filter_map(|(label, id, state)| {
            let entry = run_action(item(label), state)?;
            Some(PanelMenuItem::new(entry, move |_, window, cx| {
                window.dispatch_action(Box::new(hbs_shell::RunCommand { id: id.into() }), cx)
            }))
        })
        .collect();
        // The direct start's entries (package UXR-RUN): a narrow head hides its buttons first.
        // The menu is built inside the shell's update, where the shell's check cannot be asked:
        // the entry runs the command through that check, and a refusal is the key's notice with
        // the same reason.
        for (label, id) in [
            (
                UiPhrase::new("Run without debugging", "디버그 없이 실행"),
                super::super::direct::RUN_WITHOUT_DEBUGGING,
            ),
            (
                UiPhrase::new("Start debugging", "디버그 시작"),
                super::super::direct::DEBUG_START,
            ),
        ] {
            items.push(PanelMenuItem::new(item(label), move |_, window, cx| {
                window.dispatch_action(Box::new(hbs_shell::RunCommand { id: id.into() }), cx)
            }));
        }
        let reason = (frame.phase != Some(hbs_runs::Phase::Ended))
            .then_some(UiPhrase::new("no finished run", "끝난 실행 없음"));
        if let Some(entry) = available(item(UiPhrase::new("Show results", "결과 보기")), reason)
        {
            let panel = panel.clone();
            items.push(PanelMenuItem::new(entry, move |_, _, cx| {
                panel.update(cx, |view, cx| view.show_results(cx));
            }));
        }
        if !frame.debug.is_some_and(|debug| debug.remaining.is_some())
            && let Some(entry) = available(
                item(UiPhrase::new("Extend pause", "정지 유지")),
                Some(UiPhrase::new(
                    "no timed bench pause",
                    "기한 있는 벤치 일시 정지 없음",
                )),
            )
        {
            items.push(PanelMenuItem::new(entry, |_, _, _| {}));
        }
        items
    })
}

pub(super) fn results(
    parts: &WindowParts,
    host: WeakEntity<Assembly>,
    cx: &mut App,
) -> PanelHeader {
    let header = panel_tools(
        &parts.results,
        hbs_view_results::ResultsView::header_tools,
        cx,
    );
    let Some(panel) = parts.results.borrow().clone() else {
        return header;
    };
    header.more(move |cx| {
        let view = panel.read(cx);
        view.more_actions()
            .into_iter()
            .filter_map(|(action, label)| {
                let entry = available(MenuEntry::new(label), view.action_reason(action))?;
                let panel = panel.clone();
                let host = host.clone();
                Some(PanelMenuItem::new(entry, move |_, _, cx| {
                    if let Err(error) = panel.update(cx, |view, cx| view.perform(action, cx)) {
                        let _ = host.update(cx, |studio, cx| {
                            studio.error_notice(crate::NoticeLevel::Warning, &error, cx);
                        });
                    }
                }))
            })
            .collect()
    })
}

pub(super) fn monitor(parts: &WindowParts, cx: &mut App) -> PanelHeader {
    let header = panel_tools(
        &parts.monitor,
        hbs_view_monitor::MonitorPanel::header_tools,
        cx,
    );
    let Some(panel) = parts.monitor.borrow().clone() else {
        return header;
    };
    header.more(move |cx| {
        let Some(entry) = panel.read(cx).manual_limit_menu(cx) else {
            return Vec::new();
        };
        let panel = panel.clone();
        vec![PanelMenuItem::new(entry, move |_, window, cx| {
            panel.update(cx, |view, cx| view.toggle_manual_limit(window, cx));
        })]
    })
}

pub(super) fn conversation(parts: &WindowParts, cx: &mut App) -> PanelHeader {
    let header = panel_tools(
        &parts.conversation,
        hbs_view_conversation::ConversationPanel::header_tools,
        cx,
    );
    let Some(panel) = parts.conversation.borrow().clone() else {
        return header;
    };
    header.more(move |cx| {
        panel
            .read(cx)
            .more_entries(cx)
            .into_iter()
            .enumerate()
            .map(|(index, entry)| {
                let panel = panel.clone();
                PanelMenuItem::new(entry, move |_, window, cx| {
                    panel.update(cx, |view, cx| view.choose_more(index, window, cx));
                })
            })
            .collect()
    })
}
