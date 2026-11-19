#![allow(clippy::unwrap_used, clippy::expect_used)]
// Headless event/fixture pattern: project hbs_ui/text_input_tests.rs; upstream
// zed e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/app/test_context.rs (Apache-2.0). See ../NOTICE.md.
use super::*;
use gpui::{EntityInputHandler, TestAppContext, VisualTestContext, size};
use hbs_ui::{focus_scope, install_text_input_keymap};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};
#[test]
fn settings_range_matches_kit_for_every_boundary_and_default() {
    assert_eq!(FONT_MIN, i32::from(FontSize::MIN.value()));
    assert_eq!(FONT_MAX, i32::from(FontSize::MAX.value()));
    assert_eq!(FontSize::UI_DEFAULT.value(), 16);
    assert_eq!(FontSize::CONTENT_DEFAULT.value(), 15);
    for value in 0..40 {
        assert_eq!(
            FontSize::new(value).is_ok(),
            (FONT_MIN..=FONT_MAX).contains(&value)
        );
    }
}

struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t067-view-tests");
        fs::create_dir_all(&root).unwrap();
        loop {
            let name = format!(
                "{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            );
            let path = std::path::absolute(root.join(name)).unwrap();
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
    fn file(&self) -> PathBuf {
        self.0.join("settings/settings.json")
    }
    fn write(&self, text: &str) {
        fs::create_dir_all(self.file().parent().unwrap()).unwrap();
        fs::write(self.file(), text).unwrap();
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}
struct Root {
    panel: Entity<SettingsPanel>,
    status: Entity<SettingsStatus>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
}
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        focus_scope(
            "test-root",
            &self.focus,
            self.appearance.read(cx).snapshot(),
        )
        .flex()
        .flex_col()
        .size_full()
        .child(div().flex_1().min_h_0().child(self.panel.clone()))
        .child(div().h(px(32.)).child(self.status.clone()))
    }
}
struct Fixture {
    root: Entity<Root>,
    cx: VisualTestContext,
    sandbox: Sandbox,
}
impl Fixture {
    fn new(text: Option<&str>) -> Self {
        Self::with_location_error(text, false)
    }
    fn with_location_error(text: Option<&str>, location_error: bool) -> Self {
        let sandbox = Sandbox::new();
        if let Some(text) = text {
            sandbox.write(text);
        }
        let locations = SettingsLocations {
            settings_directory: if location_error {
                Err(SettingsProblem::location(
                    "FAKE settings location unavailable",
                ))
            } else {
                Ok(sandbox.0.join("settings"))
            },
            local_app_data: Ok(sandbox.0.join("fake-local")),
        };
        let mut app = TestAppContext::single();
        app.update(|cx| {
            install_keymap(cx);
            install_text_input_keymap(cx).unwrap();
        });
        let window = app.open_window(size(px(1000.), px(850.)), |window, cx| {
            let service = cx.new(|cx| SettingsService::new(locations, cx));
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let panel = cx.new(|cx| {
                SettingsPanel::new(service.clone(), appearance.clone(), "설정 시험", window, cx)
            });
            let status = cx.new(|cx| SettingsStatus::new(service, appearance.clone(), cx));
            Root {
                panel,
                status,
                appearance,
                focus: cx.focus_handle(),
            }
        });
        let root = window.root(&mut app).unwrap();
        let cx = VisualTestContext::from_window(window.into(), &app);
        let mut result = Self { root, cx, sandbox };
        // TestPlatform starts inactive; activation is a simulated platform
        // callback, necessary for real focus-in/blur notifications in GPUI.
        result.cx.update(|window, _| window.activate_window());
        result.draw();
        result
    }
    fn panel(&mut self) -> Entity<SettingsPanel> {
        self.cx.update(|_, cx| self.root.read(cx).panel.clone())
    }
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        // GPUI dispatches focus-path changes during paint. Drain the resulting
        // deferred blur commit and background save before observing the model.
        self.cx.run_until_parked();
    }
    fn command(&mut self, command: SettingsCommand) {
        let panel = self.panel();
        self.cx
            .update(|_, cx| panel.update(cx, |panel, cx| panel.request(command, cx)));
        self.draw();
    }
    fn snapshot(&mut self) -> Arc<SettingsSnapshot> {
        let panel = self.panel();
        self.cx
            .update(|_, cx| panel.read(cx).service.read(cx).snapshot().clone())
    }
    fn status(&mut self) -> String {
        self.cx
            .update(|_, cx| self.root.read(cx).status.read(cx).text().into())
    }
    fn focus_navigation(&mut self, category: Category) {
        let panel = self.panel();
        self.cx.update(|window, cx| {
            let index = Category::ALL
                .iter()
                .position(|value| *value == category)
                .unwrap();
            let handle = panel.read(cx).navigation[index].clone();
            window.focus(&handle, cx);
        });
        self.draw();
    }
    fn select_category(&mut self, category: Category) {
        let panel = self.panel();
        let selected = self.cx.update(|_, cx| {
            let panel = panel.read(cx);
            panel.category == category && panel.query.is_empty()
        });
        if !selected {
            self.focus_navigation(category);
            self.key("enter");
        }
    }
    fn focus_theme(&mut self) {
        self.select_category(Category::Appearance);
        let panel = self.panel();
        self.cx.update(|window, cx| {
            let handle = panel.read(cx).theme.read(cx).focus_handle();
            window.focus(&handle, cx);
        });
        self.draw();
    }
    fn choose_theme(&mut self, theme: SettingsTheme) {
        self.focus_theme();
        self.key("enter");
        self.key("home");
        match theme {
            SettingsTheme::System => {}
            SettingsTheme::Light => self.key("down"),
            SettingsTheme::Dark => self.key("end"),
        }
        self.key("enter");
    }
    fn focus_default(&mut self, key: SettingKey) {
        self.select_category(if key.is_path() {
            Category::Integration
        } else {
            Category::Appearance
        });
        let panel = self.panel();
        self.cx.update(|window, cx| {
            let handle = panel.read(cx).defaults[key.index()].clone();
            window.focus(&handle, cx);
        });
        self.draw();
    }
    fn focus_step(&mut self, key: SettingKey, delta: i32) {
        self.select_category(Category::Appearance);
        let font = match key {
            SettingKey::UiFont => 0,
            SettingKey::ContentFont => 1,
            _ => panic!("font step requires a font setting"),
        };
        let step = match delta {
            -1 => 0,
            1 => 1,
            _ => panic!("font step must be one pixel"),
        };
        let panel = self.panel();
        self.cx.update(|window, cx| {
            let handle = panel.read(cx).steps[font * 2 + step].clone();
            window.focus(&handle, cx);
        });
        self.draw();
    }
    fn input(&mut self, index: usize) -> Entity<TextInput> {
        let panel = self.panel();
        self.cx
            .update(|_, cx| panel.read(cx).inputs[index + 2].clone())
    }
    fn focus_input(&mut self, index: usize) {
        self.select_category(Category::Integration);
        let input = self.input(index);
        self.cx
            .update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
        self.draw();
    }
    fn replace(&mut self, index: usize, text: &str) {
        let input = self.input(index);
        self.cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                let length = input.value().encode_utf16().count();
                input.replace_text_in_range(Some(0..length), text, window, cx);
            })
        });
        self.draw();
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
}

#[test]
fn panel_loading_defaults_read_values_and_keyboard_theme_save() {
    let mut f = Fixture::new(Some(hbs_project::settings::fixtures::ALL));
    assert!(f.status().contains("읽는 중"));
    f.command(SettingsCommand::Reload);
    f.cx.update(|_, cx| {
        let appearance = f.root.read(cx).appearance.read(cx);
        assert_eq!(appearance.mode(), ThemeMode::Dark);
        assert_eq!(appearance.snapshot().metrics.ui_font().value(), 17);
        assert_eq!(appearance.snapshot().metrics.content_font().value(), 18);
    });
    let original = fs::read(f.sandbox.file()).unwrap();
    // Construction/read/programmatic set_value never count as a user edit.
    f.focus_input(0);
    f.focus_theme();
    assert_eq!(fs::read(f.sandbox.file()).unwrap(), original);
    f.choose_theme(SettingsTheme::System);
    assert_eq!(f.snapshot().theme(), SettingsTheme::System);
    assert_eq!(f.snapshot().save, SaveState::Saved);
    f.command(SettingsCommand::Reload);
    assert_eq!(f.snapshot().theme(), SettingsTheme::System);
}

#[test]
fn committed_path_enter_blur_empty_escape_and_ime_have_distinct_effects() {
    for (index, key) in [(0, SettingKey::Hilbench), (4, SettingKey::CodexCli)] {
        exercise_committed_path(index, key);
    }
}
fn exercise_committed_path(index: usize, key: SettingKey) {
    let mut f = Fixture::new(None);
    f.command(SettingsCommand::Reload);
    f.focus_input(index);
    f.replace(index, "C:\\FAKE-ONLY\\한글 폴더\\tool.exe");
    assert!(!f.sandbox.file().exists());
    f.key("enter");
    let saved = fs::read_to_string(f.sandbox.file()).unwrap();
    assert!(saved.contains("한글 폴더"));
    assert!(!saved.contains("\\u"));
    f.replace(index, "C:\\FAKE-ONLY\\다른 파일.exe");
    let panel = f.panel();
    f.cx.update(|window, cx| {
        let panel = panel.read(cx);
        assert!(panel.dirty[index + 2], "replacement must be a draft");
        assert!(
            panel.inputs[index + 2]
                .read(cx)
                .focus_handle(cx)
                .is_focused(window),
            "input must have focus before blur"
        );
    });
    f.focus_default(key);
    assert!(
        fs::read_to_string(f.sandbox.file())
            .unwrap()
            .contains("다른 파일")
    );
    f.focus_input(index);
    f.replace(index, "C:\\FAKE-ONLY\\취소.exe");
    f.key("escape");
    f.focus_default(key);
    assert!(
        !fs::read_to_string(f.sandbox.file())
            .unwrap()
            .contains("취소")
    );
    f.focus_input(index);
    f.replace(index, "");
    f.key("enter");
    assert_eq!(f.snapshot().item(key), &ItemState::Empty);
    f.replace(index, "C:\\FAKE-ONLY\\");
    let input = f.input(index);
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "한", Some(1..1), window, cx)
        })
    });
    f.key("enter");
    assert_eq!(f.snapshot().item(key), &ItemState::Empty);
    f.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "한.exe", window, cx)
        })
    });
    f.key("enter");
    assert!(
        fs::read_to_string(f.sandbox.file())
            .unwrap()
            .contains("한.exe")
    );
}

#[test]
fn cli_row_saves_non_exe_and_exposes_model_unavailability_help_and_reset() {
    let mut f = Fixture::new(None);
    f.command(SettingsCommand::Reload);
    let node = f.sandbox.0.join("node.exe");
    let entry = f.sandbox.0.join("entry.js");
    let cli = f.sandbox.0.join("가짜 CLI.EXE");
    for path in [&node, &entry, &cli] {
        fs::write(path, b"fake; do not execute").unwrap();
    }
    for (key, path) in [
        (SettingKey::CodexNode, &node),
        (SettingKey::CodexEntry, &entry),
    ] {
        f.command(SettingsCommand::Set(
            key,
            Some(SettingValue::Path(path.to_str().unwrap().into())),
        ));
    }
    let panel = f.panel();
    f.cx.update(|_, cx| {
        let text = &panel.read(cx).presentation.codex.text;
        assert!(text.contains("Codex 사용 불가"));
        assert!(text.contains("CLI 실행 파일: 사용 불가(비어 있음)"));
        assert!(!text.contains("node.exe:"));
        assert!(!text.contains("진입 파일:"));
    });
    f.focus_input(4);
    let selectors = [
        "settings-row-codex_node_path",
        "settings-row-codex_entry_path",
        "settings-row-codex_cli_path",
        "settings-row-copilot_path",
    ];
    let positions: Vec<_> = selectors
        .into_iter()
        .map(|selector| f.cx.debug_bounds(selector).unwrap().origin.y)
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    let help = presentation::path_help(SettingKey::CodexCli);
    for expected in [
        "다음에 띄우는 에이전트부터",
        "진행 중인 대화는 그대로",
        "비었을 때 Codex 사용 불가",
        "탐색 없음",
        "CODEX_PATH",
        "연동 미검증",
    ] {
        assert!(help.contains(expected));
    }
    f.replace(4, cli.to_str().unwrap());
    f.key("enter");
    assert_eq!(
        f.snapshot().codex_availability(),
        CodexAvailability::FilesPresent
    );
    f.cx.update(|_, cx| {
        let panel = panel.read(cx);
        assert_eq!(
            panel.presentation.codex.text.as_ref(),
            "Codex 세 파일 있음 · 실행해 보지 않았다"
        );
        assert!(panel.presentation.paths[4].text.contains("파일 있음"));
    });
    let executable_saved = fs::read(f.sandbox.file()).unwrap();
    // T097 decision 4-1 / decision record 48: an absolute non-exe path is
    // persisted like the other executable settings, then shown unavailable.
    f.replace(4, "C:\\FAKE-ONLY\\bad.cmd");
    f.key("enter");
    assert_eq!(
        f.snapshot().item(SettingKey::CodexCli),
        &ItemState::Value(SettingValue::Path("C:\\FAKE-ONLY\\bad.cmd".into()))
    );
    assert_eq!(f.snapshot().save, SaveState::Saved);
    let unavailable = PathState::Unavailable {
        path: Some("C:\\FAKE-ONLY\\bad.cmd".into()),
        reason: ".exe 파일만 허용 · .cmd/.bat 실행 안 함".into(),
    };
    assert_eq!(f.snapshot().path(SettingKey::CodexCli), Some(&unavailable));
    assert_eq!(
        f.snapshot().codex_availability(),
        CodexAvailability::Unavailable {
            paths: vec![(SettingKey::CodexCli, unavailable)],
        }
    );
    f.cx.update(|_, cx| {
        let panel = panel.read(cx);
        assert!(panel.input_error.is_none());
        for text in [
            &panel.presentation.paths[4].text,
            &panel.presentation.codex.text,
        ] {
            assert!(text.contains("사용 불가(.exe 파일만 허용 · .cmd/.bat 실행 안 함)"));
            assert!(text.contains("bad.cmd"));
        }
        assert!(
            !panel.presentation.items[SettingKey::CodexCli.index()]
                .text
                .contains("설정 오류")
        );
    });
    let saved = fs::read(f.sandbox.file()).unwrap();
    assert_ne!(saved, executable_saved);
    assert!(
        String::from_utf8(saved.clone())
            .unwrap()
            .contains("bad.cmd")
    );
    // Escape discards only the uncommitted draft, returning to the saved .cmd.
    f.replace(4, "C:\\FAKE-ONLY\\uncommitted.exe");
    f.key("escape");
    let input = f.input(4);
    f.cx.update(|_, cx| assert_eq!(input.read(cx).value(), "C:\\FAKE-ONLY\\bad.cmd"));
    assert_eq!(fs::read(f.sandbox.file()).unwrap(), saved);
    f.replace(4, "first\nsecond");
    f.cx.update(|_, cx| assert!(panel.read(cx).input_error.is_some()));
    assert_eq!(fs::read(f.sandbox.file()).unwrap(), saved);
    // The sixth path must remain Copilot despite appending CLI to item indices.
    f.focus_input(5);
    f.replace(5, "C:\\FAKE-ONLY\\copilot.exe");
    f.key("enter");
    assert_eq!(
        f.snapshot().item(SettingKey::Copilot),
        &ItemState::Value(SettingValue::Path("C:\\FAKE-ONLY\\copilot.exe".into()))
    );
    f.focus_default(SettingKey::CodexCli);
    f.key("enter");
    assert_eq!(f.snapshot().item(SettingKey::CodexCli), &ItemState::Empty);
    assert!(
        !fs::read_to_string(f.sandbox.file())
            .unwrap()
            .contains("codex_cli_path")
    );
    fs::remove_file(node).unwrap();
    f.command(SettingsCommand::Reload);
    f.cx.update(|_, cx| {
        let text = &panel.read(cx).presentation.codex.text;
        assert!(text.contains("node.exe: 사용 불가(파일 없음)"));
        assert!(text.contains("CLI 실행 파일: 사용 불가(비어 있음)"));
    });
}

#[test]
fn missing_status_tracks_defaults_and_successful_save() {
    let mut f = Fixture::new(None);
    f.command(SettingsCommand::Reload);
    // T103 fix-r2: no file is an informational default state, not a saved file.
    assert_eq!(f.snapshot().file, SettingsFileState::Missing);
    assert_eq!(f.status(), "설정 파일 없음 · 기본값 사용");
    assert!(!f.sandbox.file().exists());
    let saving = Rc::new(RefCell::new(Vec::new()));
    let observed = saving.clone();
    let panel = f.panel();
    let _subscription = f.cx.update(|_, cx| {
        let service = panel.read(cx).service.clone();
        cx.observe(&service, move |service, cx| {
            let snapshot = service.read(cx).snapshot();
            if snapshot.save == SaveState::Saving {
                observed
                    .borrow_mut()
                    .push(Presentation::status(snapshot).text.to_string());
            }
        })
    });
    f.command(SettingsCommand::Set(
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::Dark)),
    ));
    assert_eq!(
        *saving.borrow(),
        ["설정 파일 없음 · 기본값 사용(UI 글꼴 크기, 내용 글꼴 크기) · 저장 중"]
    );
    assert_eq!(f.snapshot().file, SettingsFileState::Ready);
    assert_eq!(f.snapshot().theme(), SettingsTheme::Dark);
    assert_eq!(f.status(), "설정 · 저장됨");
    fs::remove_file(f.sandbox.file()).unwrap();
    f.command(SettingsCommand::Reload);
    assert_eq!(f.status(), "설정 파일 없음 · 기본값 사용");
    assert!(!f.sandbox.file().exists());
}

#[test]
fn location_error_status_tracks_only_defaults_still_applied_in_memory() {
    let mut f = Fixture::with_location_error(None, true);
    f.command(SettingsCommand::Reload);
    // Settings interface: location failure still allows unsaved memory edits.
    let cause = "설정 파일 사용 불가(위치를 알 수 없음): FAKE settings location unavailable";
    assert_eq!(f.status(), format!("{cause} · 기본값 사용"));
    f.command(SettingsCommand::Set(
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::Dark)),
    ));
    assert_eq!(f.snapshot().theme(), SettingsTheme::Dark);
    assert!(f.status().contains(cause));
    assert!(f.status().contains("저장 안 됨"));
    assert!(
        f.status()
            .contains("기본값 사용(UI 글꼴 크기, 내용 글꼴 크기)")
    );
    for (key, size) in [(SettingKey::UiFont, 20), (SettingKey::ContentFont, 19)] {
        f.command(SettingsCommand::Set(key, Some(SettingValue::Font(size))));
        assert_eq!(f.snapshot().font(key), size);
    }
    assert!(matches!(
        f.snapshot().file,
        SettingsFileState::LocationUnavailable(_)
    ));
    assert!(f.status().contains(cause));
    assert!(f.status().contains("저장 안 됨"));
    assert!(!f.status().contains("기본값 사용"));
    assert!(!f.sandbox.file().exists());
    f.command(SettingsCommand::Reload);
    assert!(f.status().contains(&format!("{cause} · 기본값 사용")));
    assert!(f.status().contains("파일의 값으로 돌아옴"));
}

#[test]
fn status_item_exposes_invalid_broken_conflict_unavailable_and_unsaved() {
    let mut f = Fixture::new(Some("{\"theme\":\"Dark\",\"ui_font_size\":11}"));
    f.command(SettingsCommand::Reload);
    assert!(f.status().contains("이 버전이 모르는 값"));
    assert!(f.status().contains("Dark"));
    assert!(f.status().contains("기본값으로 그림"));
    f.sandbox.write("{bad");
    f.command(SettingsCommand::Reload);
    assert!(f.status().contains("깨진 설정 파일"));
    f.focus_default(SettingKey::Theme);
    f.key("enter");
    assert_eq!(fs::read_to_string(f.sandbox.file()).unwrap(), "{bad");
    f.sandbox.write("{\"theme\":\"light\"}");
    f.command(SettingsCommand::Reload);
    f.sandbox.write("{\"theme\":\"dark\"}");
    f.choose_theme(SettingsTheme::System);
    assert!(f.status().contains("파일이 밖에서 바뀜"));
    assert_eq!(f.snapshot().theme(), SettingsTheme::Dark);
    let permissions = fs::metadata(f.sandbox.file()).unwrap().permissions();
    let mut readonly = permissions.clone();
    readonly.set_readonly(true);
    fs::set_permissions(f.sandbox.file(), readonly).unwrap();
    f.choose_theme(SettingsTheme::Light);
    assert!(f.status().contains("저장 안 됨"));
    assert_eq!(f.snapshot().theme(), SettingsTheme::Light);
    fs::set_permissions(f.sandbox.file(), permissions).unwrap();
    f.command(SettingsCommand::Reload);
    assert!(f.status().contains("파일의 값으로 돌아옴"));
    fs::remove_file(f.sandbox.file()).unwrap();
    fs::create_dir(f.sandbox.file()).unwrap();
    f.command(SettingsCommand::Reload);
    assert!(f.status().contains("설정 파일 사용 불가"));
}

#[test]
fn font_boundaries_invalid_steps_tab_cycle_and_unknown_virtualization() {
    let mut f = Fixture::new(Some("{\"ui_font_size\":12,\"buffer_font_size\":24}"));
    f.command(SettingsCommand::Reload);
    let initial = fs::read(f.sandbox.file()).unwrap();
    f.focus_step(SettingKey::UiFont, -1);
    f.key("enter");
    f.focus_step(SettingKey::ContentFont, 1);
    f.key("enter");
    assert_eq!(fs::read(f.sandbox.file()).unwrap(), initial);
    f.focus_step(SettingKey::UiFont, 1);
    f.key("enter");
    assert_eq!(f.snapshot().font(SettingKey::UiFont), 13);
    f.sandbox.write("{\"ui_font_size\":11}");
    f.command(SettingsCommand::Reload);
    f.focus_step(SettingKey::UiFont, 1);
    f.key("enter");
    assert_eq!(
        fs::read_to_string(f.sandbox.file()).unwrap(),
        "{\"ui_font_size\":11}"
    );
    f.focus_default(SettingKey::UiFont);
    f.key("enter");
    assert_eq!(f.snapshot().font(SettingKey::UiFont), 16);
    let text = format!(
        "{{{}}}",
        (0..4000)
            .map(|i| format!("\"unknown{i}\":\"한글{i}\""))
            .collect::<Vec<_>>()
            .join(",")
    );
    f.sandbox.write(&text);
    f.command(SettingsCommand::Reload);
    f.select_category(Category::File);
    let panel = f.panel();
    f.cx.update(|_, cx| {
        let panel = panel.read(cx);
        assert_eq!(panel.unknown.read(cx).count(), 4000);
        let constructed = panel.unknown.read(cx).frame().constructed;
        assert!(constructed > 0 && constructed < 40);
    });
    // File category: search, three category buttons, reload, virtual list.
    assert_tab_cycle(&mut f, 6, &[]);
    f.select_category(Category::Integration);
    // Integration: search, three category buttons, six inputs and six resets.
    assert_tab_cycle(&mut f, 16, &SettingKey::PATHS);
}

fn assert_tab_cycle(f: &mut Fixture, count: usize, expected_paths: &[SettingKey]) {
    let panel = f.panel();
    f.cx.update(|window, cx| {
        window.focus(&panel.read(cx).search.read(cx).focus_handle(cx), cx);
    });
    f.draw();
    let header = f.cx.debug_bounds("settings-header").unwrap();
    let mut seen = std::collections::HashSet::new();
    let mut input_order = Vec::new();
    for _ in 0..count {
        f.cx.update(|window, cx| {
            let panel = panel.read(cx);
            if panel.search.read(cx).focus_handle(cx).is_focused(window) {
                seen.insert(0);
            }
            for (i, handle) in panel.navigation.iter().enumerate() {
                if handle.is_focused(window) {
                    seen.insert(1 + i);
                }
            }
            for (i, handle) in panel.defaults.iter().enumerate() {
                if handle.is_focused(window) {
                    seen.insert(10 + i);
                }
            }
            for (i, input) in panel.inputs.iter().enumerate() {
                if input.read(cx).focus_handle(cx).is_focused(window) {
                    seen.insert(30 + i);
                    input_order.push(INPUT_KEYS[i]);
                }
            }
            if panel.reload.is_focused(window) {
                seen.insert(50);
            }
            if panel.unknown.read(cx).focus_handle(cx).is_focused(window) {
                seen.insert(51);
            }
        });
        f.key("tab");
    }
    assert_eq!(seen.len(), count);
    assert_eq!(input_order, expected_paths);
    assert_eq!(f.cx.debug_bounds("settings-header").unwrap(), header);
    f.cx.update(|window, cx| {
        assert!(
            panel
                .read(cx)
                .search
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    });
}

#[path = "window_tests.rs"]
mod window_tests;
