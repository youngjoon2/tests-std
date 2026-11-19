//! Native settings window, with the existing panel as its unwrapped root.
use crate::assembly::Studio;
use gpui::{
    App, AppContext, Focusable, KeyBinding, PromptButton, PromptLevel, WindowOptions, actions,
};
use hbs_project::settings::SettingsCommand;
use hbs_ui::UiAppearance;
use hbs_view_settings::SettingsPanel;

actions!(hbstudio, [OpenSettings]);

pub(super) fn install_keymap(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("ctrl-,", OpenSettings, Some("Shell"))]);
    cx.on_action(|_: &OpenSettings, cx| {
        if let Err(error) = open(cx)
            && let Some(main) = cx.global::<Studio>().main
        {
            // The originating Shell window can still be borrowed by action
            // dispatch. Show the error after that dispatch has returned.
            cx.defer(move |cx| {
                let _ = main.update(cx, |_, window, cx| {
                    window.prompt(
                        PromptLevel::Critical,
                        "설정 창을 열 수 없음",
                        Some(&error),
                        &[PromptButton::Ok("확인".into())],
                        cx,
                    )
                });
            });
        }
    });
}

pub(super) fn open(cx: &mut App) -> Result<(), String> {
    let studio = cx.global::<Studio>();
    if studio.main.is_none() {
        return Ok(());
    }
    let service = studio.settings.clone();
    let existing = studio.settings_window;
    // Exactly one Reload for each open/bring-forward request. SettingsService
    // owns this request even after its response receiver is dropped.
    drop(service.read(cx).submit(SettingsCommand::Reload));
    if let Some(handle) = existing {
        return handle
            .update(cx, |panel, window, cx| {
                window.activate_window();
                window.focus(&panel.focus_handle(cx), cx);
            })
            .map_err(|e| format!("설정 창에 포커스를 옮길 수 없음: {e:#}"));
    }
    let handle = cx
        .open_window(WindowOptions::default(), move |window, cx| {
            window.set_window_title("hbstudio 설정");
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            // SettingsPanel owns its own SettingsAppearance connection. One
            // appearance per native window lets each follow its OS appearance.
            let panel = cx.new(|cx| SettingsPanel::new(service, appearance, "설정", window, cx));
            window.activate_window();
            window.focus(&panel.read(cx).focus_handle(cx), cx);
            panel
        })
        .map_err(|e| format!("설정 창을 열 수 없음: {e:#}"))?;
    cx.global_mut::<Studio>().settings_window = Some(handle);
    Ok(())
}
