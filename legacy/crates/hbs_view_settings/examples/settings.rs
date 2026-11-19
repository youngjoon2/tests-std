// Uses the project's hbs_ui gallery startup pattern. GPUI public APIs:
// zed e8bc16acee5ae1937600d571d441c4b5d7b0d288 (Apache-2.0).
// Built by developers; opened only by the user. Never uses known_folders.
use gpui::{prelude::*, *};
use hbs_project::settings::{SettingsCommand, SettingsLocations, SettingsService};
use hbs_ui::{UiAppearance, focus_scope, install_text_input_keymap};
use hbs_view_settings::{SettingsPanel, SettingsStatus, install_keymap};
use std::path::{Path, PathBuf};
const TITLE: &str = "개발용 견본 — 실제 설정 파일이 아님";
fn roots(executable: &Path) -> Result<(PathBuf, SettingsLocations), &'static str> {
    let parent = executable.parent().ok_or("견본 실행 파일의 폴더가 없음")?;
    let base = parent.join("t067-settings-example");
    Ok((
        base.clone(),
        SettingsLocations {
            settings_directory: Ok(base.join("settings")),
            local_app_data: Ok(base.join("local")),
        },
    ))
}
struct Example {
    appearance: Entity<UiAppearance>,
    panel: Entity<SettingsPanel>,
    status: Entity<SettingsStatus>,
    focus: FocusHandle,
}
impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        focus_scope("settings-example", &self.focus, style)
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().child(self.panel.clone()))
            .child(
                div()
                    .w_full()
                    .h(px(style.metrics.row_height()))
                    .child(self.status.clone()),
            )
    }
}
fn main() {
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("견본 위치 사용 불가: {error}");
            return;
        }
    };
    let (base, locations) = match roots(&executable) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };
    let banner = format!("{TITLE} · {}", base.display());
    gpui_platform::application().run(move |cx| {
        install_keymap(cx);
        if let Err(error) = install_text_input_keymap(cx) {
            eprintln!("입력 초기화: {error}");
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let service = cx.new(|cx| SettingsService::new(locations, cx));
        let reload = service.read(cx).submit(SettingsCommand::Reload);
        cx.spawn(async move |_| {
            if let Err(error) = reload.await {
                eprintln!("설정 읽기: {error}");
            }
        })
        .detach();
        if let Err(error) = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(960.), px(800.)),
                    cx,
                ))),
                ..Default::default()
            },
            move |window, cx| {
                window.set_window_title(&banner);
                cx.new(|cx| {
                    let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                    cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
                    let panel = cx.new(|cx| {
                        SettingsPanel::new(service.clone(), appearance.clone(), banner, window, cx)
                    });
                    let status = cx.new(|cx| SettingsStatus::new(service, appearance.clone(), cx));
                    let focus = cx.focus_handle();
                    window.focus(&panel.read(cx).focus_handle(cx), cx);
                    Example {
                        appearance,
                        panel,
                        status,
                        focus,
                    }
                })
            },
        ) {
            eprintln!("견본 창: {error}");
            cx.quit();
        }
    });
}
#[cfg(test)]
// Assertions in this headless fixture intentionally fail on a broken contract.
#[allow(clippy::expect_used)]
mod tests {
    #[test]
    fn example_roots_are_below_executable_and_title_discloses_isolation() {
        let (base, locations) =
            super::roots(std::path::Path::new("C:\\FAKE-ONLY\\bin\\settings.exe"))
                .expect("fake absolute executable");
        assert_eq!(
            base,
            std::path::PathBuf::from("C:\\FAKE-ONLY\\bin\\t067-settings-example")
        );
        assert!(
            locations
                .settings_directory
                .expect("explicit settings directory")
                .starts_with(&base)
        );
        assert!(
            locations
                .local_app_data
                .expect("explicit local directory")
                .starts_with(&base)
        );
        assert!(super::TITLE.contains("실제 설정 파일이 아님"));
    }
}
