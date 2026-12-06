//! Panel-local menus are rebuilt when opened, using the same view actions as the body.
use super::{Assembly, WindowParts, panel_tools};
use gpui::{App, WeakEntity};
use hbs_shell::{PanelHeader, PanelMenuItem};
use hbs_ui::{UiPhrase, menu::MenuEntry};

fn item(label: UiPhrase) -> MenuEntry {
    MenuEntry::new(label.korean).with_english(Some(label.english.into()))
}

fn available(entry: MenuEntry, reason: Option<UiPhrase>) -> Option<MenuEntry> {
    match reason {
        Some(reason) => entry.disabled_in(reason.english, reason.korean).ok(),
        None => Some(entry),
    }
}

pub(super) fn run(parts: &WindowParts, cx: &mut App) -> PanelHeader {
    let header = panel_tools(&parts.run, hbs_view_run::RunPanel::header_tools, cx);
    let Some(panel) = parts.run.borrow().clone() else {
        return header;
    };
    header.more(move |cx| {
        let frame = panel.read(cx).frame();
        // The header's Stop and Rerun last, as the Run menu runs them (review L11).
        let mut items: Vec<PanelMenuItem> = [
            (UiPhrase::new("Stop", "정지"), hbs_shell::RUN_STOP),
            (
                UiPhrase::new("Rerun last", "마지막 실행 다시"),
                hbs_shell::RUN_RERUN,
            ),
        ]
        .into_iter()
        .map(|(label, id)| {
            PanelMenuItem::new(item(label), move |_, window, cx| {
                window.dispatch_action(Box::new(hbs_shell::RunCommand { id: id.into() }), cx)
            })
        })
        .collect();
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
