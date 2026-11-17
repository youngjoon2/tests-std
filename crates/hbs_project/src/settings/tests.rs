#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use super::{document::Document, service::Worker};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t067-tests");
        fs::create_dir_all(&root).unwrap();
        loop {
            let name = format!(
                "{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = std::path::absolute(root.join(name)).unwrap();
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("sandbox: {e}"),
            }
        }
    }
    fn locations(&self) -> SettingsLocations {
        SettingsLocations {
            settings_directory: Ok(self.0.join("설정 폴더")),
            local_app_data: Ok(self.0.join("가짜 로컬")),
        }
    }
    fn path(&self) -> PathBuf {
        self.0.join("설정 폴더/settings.json")
    }
    fn write(&self, bytes: &[u8]) {
        fs::create_dir_all(self.path().parent().unwrap()).unwrap();
        fs::write(self.path(), bytes).unwrap();
    }
    fn worker(&self) -> Worker {
        let locations = self.locations();
        Worker {
            snapshot: SettingsSnapshot::loading(&locations),
            locations,
            document: None,
            disk: None,
        }
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}
fn edit(worker: &mut Worker, key: SettingKey, value: Option<SettingValue>) {
    if worker.prepare_edit(key, value.as_ref()) {
        worker.save(key);
    }
}

#[test]
fn bytes_outside_changed_value_survive_bom_crlf_unknown_invalid_and_korean() {
    // T067 decisions 3/6, acceptance 16: handwritten expected bytes.
    let input = "\u{feff}{\r\n \"future\": {\"한글\" : [1, 2]},\r\n \"theme\" : \"Dark\", \"ui_font_size\" : 16\r\n}\r\n";
    let expected = "\u{feff}{\r\n \"future\": {\"한글\" : [1, 2]},\r\n \"theme\" : \"Dark\", \"ui_font_size\" : 17\r\n}\r\n";
    let document = Document::parse(input.as_bytes()).unwrap();
    assert_eq!(
        document
            .edit(SettingKey::UiFont, Some(&SettingValue::Font(17)))
            .unwrap()
            .bytes(),
        expected.as_bytes()
    );
    assert_eq!(document.bytes(), input.as_bytes());
}
#[test]
fn insert_and_remove_preserve_neighbors_and_empty_object_whitespace() {
    // Decision 6: replacement is value-only; deletion consumes one adjacent comma.
    for (input, key, expected) in [
        (
            "{ \"theme\":\"dark\",  \"x\":  9 }",
            SettingKey::Theme,
            "{ \"x\":  9 }",
        ),
        (
            "{ \"x\":  9 , \"theme\":\"dark\" }",
            SettingKey::Theme,
            "{ \"x\":  9 }",
        ),
        (
            "{ \"x\":1, \"theme\":\"dark\",  \"y\":2}",
            SettingKey::Theme,
            "{ \"x\":1, \"y\":2}",
        ),
        ("{ \"theme\": \"dark\"\r\n}", SettingKey::Theme, "{ \r\n}"),
    ] {
        assert_eq!(
            Document::parse(input.as_bytes())
                .unwrap()
                .edit(key, None)
                .unwrap()
                .bytes(),
            expected.as_bytes()
        );
    }
    assert_eq!(
        Document::parse(b"{ \"x\":9\r\n}")
            .unwrap()
            .edit(SettingKey::UiFont, Some(&SettingValue::Font(17)))
            .unwrap()
            .bytes(),
        b"{ \"x\":9,\n  \"ui_font_size\": 17\r\n}"
    );
}

#[test]
fn unknown_large_numbers_are_preserved_and_nesting_is_bounded() {
    let input = b"{\"unknown\":1e999,\"ui_font_size\":16}";
    assert_eq!(
        Document::parse(input)
            .unwrap()
            .edit(SettingKey::UiFont, Some(&SettingValue::Font(17)))
            .unwrap()
            .bytes(),
        b"{\"unknown\":1e999,\"ui_font_size\":17}"
    );
    let nested = format!("{{\"unknown\":{}0{}}}", "[".repeat(129), "]".repeat(129));
    assert!(Document::parse(nested.as_bytes()).is_err());
}
#[test]
fn all_eight_values_and_unknown_values_are_distinct() {
    let document = Document::parse(fixtures::ALL.as_bytes()).unwrap();
    let (items, unknown) = document.states();
    assert!(items.iter().all(|item| matches!(item, ItemState::Value(_))));
    assert!(unknown.is_empty());
    // Decision 4 / WU-7: case is not normalized, decimal notation is not integer.
    for value in ["\"Dark\"", "\"purple\"", "3"] {
        let (items, _) = Document::parse(format!("{{\"theme\":{value}}}").as_bytes())
            .unwrap()
            .states();
        assert!(matches!(&items[0], ItemState::Invalid { raw, .. } if raw.as_ref() == value));
    }
    for value in ["11", "25", "15.5", "16.0", "1.6e1", "\"16\""] {
        let (items, _) = Document::parse(format!("{{\"ui_font_size\":{value}}}").as_bytes())
            .unwrap()
            .states();
        assert!(matches!(&items[1], ItemState::Invalid { .. }));
    }
}
#[test]
fn invalid_paths_never_use_default_file() {
    let sandbox = Sandbox::new();
    let default = sandbox
        .locations()
        .local_app_data
        .unwrap()
        .join("hilbench/bin/hilbench.exe");
    fs::create_dir_all(default.parent().unwrap()).unwrap();
    fs::write(default, b"fake").unwrap();
    for value in [
        r#""""#,
        r#""relative.exe""#,
        r#""\"C:\\FAKE-ONLY\\tool.exe\"""#,
        "3",
        r#""C:\\FAKE-ONLY\\..\\tool.exe""#,
        r#""C:\\FAKE-ONLY\\NUL.exe""#,
        r#""C:\\FAKE-ONLY\\a:stream""#,
    ] {
        sandbox.write(format!("{{\"hilbench_path\":{value}}}").as_bytes());
        let mut worker = sandbox.worker();
        worker.reload();
        assert!(
            matches!(&worker.snapshot.paths[0], PathState::Unavailable { path: None, reason } if reason == "설정 오류")
        );
    }
}
#[test]
fn broken_files_block_every_edit_and_keep_original_bytes() {
    // Decisions 3/4; includes escaped duplicate keys at every object level.
    let sandbox = Sandbox::new();
    for input in [
        vec![0xff],
        vec![],
        b"{\n bad}".to_vec(),
        b"{//comment\n}".to_vec(),
        b"{\"x\":1,}".to_vec(),
        b"[]".to_vec(),
        br#"{"x":1,"\u0078":2}"#.to_vec(),
        br#"{"unknown":[{"x":1,"x":2}]}"#.to_vec(),
        vec![b' '; MAX_SETTINGS_BYTES + 1],
    ] {
        sandbox.write(&input);
        let mut worker = sandbox.worker();
        worker.reload();
        assert!(matches!(worker.snapshot.file, SettingsFileState::Broken(_)));
        assert!(!worker.snapshot.editable());
        assert_eq!(worker.snapshot.theme(), SettingsTheme::System);
        assert!(
            worker
                .snapshot
                .paths
                .iter()
                .all(|state| matches!(state, PathState::Unavailable { path: None, .. }))
        );
        for key in SettingKey::ALL {
            edit(&mut worker, key, None);
        }
        assert_eq!(fs::read(sandbox.path()).unwrap(), input);
    }
    let problem = Document::parse(b"{\n bad}").unwrap_err();
    assert_eq!(problem.line, Some(2));
    assert_eq!(problem.excerpt.as_deref(), Some(" bad}"));
}
#[test]
fn missing_read_does_not_create_and_first_write_contains_only_selected_item() {
    let sandbox = Sandbox::new();
    let mut worker = sandbox.worker();
    assert_eq!(worker.snapshot.file, SettingsFileState::Loading);
    worker.reload();
    assert!(
        worker
            .snapshot
            .items
            .iter()
            .all(|item| *item == ItemState::Empty)
    );
    assert!(!sandbox.path().parent().unwrap().exists());
    edit(
        &mut worker,
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::Dark)),
    );
    assert_eq!(
        fs::read(sandbox.path()).unwrap(),
        b"{\n  \"theme\": \"dark\"\n}\n"
    );
    worker.reload();
    assert_eq!(worker.snapshot.theme(), SettingsTheme::Dark);
    edit(&mut worker, SettingKey::Theme, None);
    worker.reload();
    assert_eq!(worker.snapshot.items[0], ItemState::Empty);
}
#[test]
fn external_edit_is_reloaded_without_overwrite() {
    let sandbox = Sandbox::new();
    sandbox.write(b"{\"theme\":\"dark\"}");
    let mut worker = sandbox.worker();
    worker.reload();
    sandbox.write(b"{\"theme\":\"light\",\"unknown\":true}");
    edit(
        &mut worker,
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::System)),
    );
    assert_eq!(worker.snapshot.save, SaveState::ExternalChange);
    assert_eq!(worker.snapshot.theme(), SettingsTheme::Light);
    assert_eq!(
        fs::read(sandbox.path()).unwrap(),
        b"{\"theme\":\"light\",\"unknown\":true}"
    );
}
#[test]
fn readonly_failure_keeps_applied_value_then_reload_discards_it_without_temp() {
    let sandbox = Sandbox::new();
    sandbox.write(b"{\"ui_font_size\":16}");
    let mut worker = sandbox.worker();
    worker.reload();
    let original_permissions = fs::metadata(sandbox.path()).unwrap().permissions();
    let mut permissions = original_permissions.clone();
    permissions.set_readonly(true);
    fs::set_permissions(sandbox.path(), permissions).unwrap();
    edit(
        &mut worker,
        SettingKey::UiFont,
        Some(SettingValue::Font(17)),
    );
    assert!(matches!(worker.snapshot.save, SaveState::NotSaved(_)));
    assert_eq!(worker.snapshot.font(SettingKey::UiFont), 17);
    assert_eq!(fs::read(sandbox.path()).unwrap(), b"{\"ui_font_size\":16}");
    assert_eq!(
        fs::read_dir(sandbox.path().parent().unwrap())
            .unwrap()
            .count(),
        1
    );
    worker.reload();
    assert_eq!(worker.snapshot.font(SettingKey::UiFont), 16);
    assert_eq!(worker.snapshot.save, SaveState::ReloadDiscarded);
    fs::set_permissions(sandbox.path(), original_permissions).unwrap();
}
#[test]
fn unavailable_directory_and_unknown_location_have_different_edit_policy() {
    let sandbox = Sandbox::new();
    fs::create_dir_all(sandbox.path()).unwrap();
    let mut worker = sandbox.worker();
    worker.reload();
    assert!(matches!(
        worker.snapshot.file,
        SettingsFileState::Unavailable(_)
    ));
    edit(&mut worker, SettingKey::Theme, None);
    assert!(sandbox.path().is_dir());
    worker.snapshot.file_path = Err(SettingsProblem::location("fake known folder failure"));
    worker.reload();
    assert!(worker.snapshot.editable());
    edit(
        &mut worker,
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::Dark)),
    );
    assert_eq!(worker.snapshot.theme(), SettingsTheme::Dark);
    assert!(matches!(worker.snapshot.save, SaveState::NotSaved(_)));
}
#[test]
fn paths_are_observed_only_on_read_or_that_path_change() {
    let sandbox = Sandbox::new();
    let mut worker = sandbox.worker();
    worker.reload();
    let tool = sandbox.0.join("한글 경로.EXE");
    fs::write(&tool, b"not executable").unwrap();
    edit(
        &mut worker,
        SettingKey::Claude,
        Some(SettingValue::Path(tool.to_str().unwrap().into())),
    );
    assert!(worker.snapshot.paths[1].available());
    fs::remove_file(&tool).unwrap();
    edit(
        &mut worker,
        SettingKey::UiFont,
        Some(SettingValue::Font(17)),
    );
    assert!(worker.snapshot.paths[1].available());
    worker.reload();
    assert!(!worker.snapshot.paths[1].available());
    for (name, directory) in [
        ("wrong.cmd", false),
        ("wrong.bat", false),
        ("folder.exe", true),
        ("missing.exe", false),
    ] {
        let path = sandbox.0.join(name);
        if directory {
            fs::create_dir(&path).unwrap();
        } else if name != "missing.exe" {
            fs::write(&path, b"fake").unwrap();
        }
        edit(
            &mut worker,
            SettingKey::Hilbench,
            Some(SettingValue::Path(path.to_str().unwrap().into())),
        );
        assert!(!worker.snapshot.paths[0].available());
    }
}
#[test]
fn codex_requires_both_explicit_paths_and_correct_extensions() {
    let sandbox = Sandbox::new();
    let mut worker = sandbox.worker();
    worker.reload();
    let node = sandbox.0.join("node.exe");
    let entry = sandbox.0.join("entry.js");
    fs::write(&node, b"fake").unwrap();
    fs::write(&entry, b"fake").unwrap();
    edit(
        &mut worker,
        SettingKey::CodexEntry,
        Some(SettingValue::Path(entry.to_str().unwrap().into())),
    );
    assert!(!worker.snapshot.paths[2].available());
    assert!(worker.snapshot.paths[3].available());
    edit(
        &mut worker,
        SettingKey::CodexNode,
        Some(SettingValue::Path(node.to_str().unwrap().into())),
    );
    assert!(worker.snapshot.paths[2].available());
    edit(
        &mut worker,
        SettingKey::CodexEntry,
        Some(SettingValue::Path(node.to_str().unwrap().into())),
    );
    assert!(!worker.snapshot.paths[3].available());
    assert!(
        !std::str::from_utf8(&fs::read(sandbox.path()).unwrap())
            .unwrap()
            .contains("entry.js")
    );
}
#[gpui::test]
async fn fifo_service_publishes_only_in_request_order(cx: &mut gpui::TestAppContext) {
    use gpui::AppContext;
    let sandbox = Sandbox::new();
    let service = cx.new(|cx| SettingsService::new(sandbox.locations(), cx));
    let operation = cx.update(|cx| service.read(cx).submit(SettingsCommand::Reload));
    operation.await.unwrap();
    // Test executor delays worker polling until all three requests are queued.
    let operations: Vec<_> = [16, 17, 18]
        .into_iter()
        .map(|size| {
            cx.update(|cx| {
                service.read(cx).submit(SettingsCommand::Set(
                    SettingKey::UiFont,
                    Some(SettingValue::Font(size)),
                ))
            })
        })
        .collect();
    for (operation, size) in operations.into_iter().zip([16, 17, 18]) {
        let snapshot = operation.await.unwrap();
        assert_eq!(snapshot.font(SettingKey::UiFont), size);
        assert_eq!(snapshot.save, SaveState::Saved);
    }
    assert_eq!(
        fs::read(sandbox.path()).unwrap(),
        b"{\n  \"ui_font_size\": 18\n}\n"
    );
    drop(service);
    cx.run_until_parked();
}

#[gpui::test]
async fn delayed_first_save_publishes_applied_value_and_never_overtakes_later_save(
    cx: &mut gpui::TestAppContext,
) {
    use futures::channel::oneshot;
    use gpui::AppContext;
    let sandbox = Sandbox::new();
    sandbox.write(b"{\"ui_font_size\":16}");
    let service = cx.new(|cx| SettingsService::new(sandbox.locations(), cx));
    cx.update(|cx| service.read(cx).submit(SettingsCommand::Reload))
        .await
        .unwrap();
    let (reached, at_write) = oneshot::channel();
    let (release, held) = oneshot::channel();
    let first = cx.update(|cx| {
        service.read(cx).submit_held(
            SettingsCommand::StepFont(SettingKey::UiFont, 1),
            reached,
            held,
        )
    });
    let second = cx.update(|cx| {
        service
            .read(cx)
            .submit(SettingsCommand::StepFont(SettingKey::UiFont, 1))
    });
    at_write.await.unwrap();
    cx.update(|cx| {
        let snapshot = service.read(cx).snapshot();
        assert_eq!(snapshot.font(SettingKey::UiFont), 17);
        assert_eq!(snapshot.save, SaveState::Saving);
    });
    assert_eq!(fs::read(sandbox.path()).unwrap(), b"{\"ui_font_size\":16}");
    release.send(()).unwrap();
    assert_eq!(first.await.unwrap().font(SettingKey::UiFont), 17);
    assert_eq!(second.await.unwrap().font(SettingKey::UiFont), 18);
    assert_eq!(fs::read(sandbox.path()).unwrap(), b"{\"ui_font_size\":18}");
}

#[test]
fn linked_settings_and_uncreatable_parent_are_preserved() {
    let sandbox = Sandbox::new();
    sandbox.write(b"{}");
    let other = sandbox.0.join("hard-link.json");
    fs::hard_link(sandbox.path(), &other).unwrap();
    let mut worker = sandbox.worker();
    worker.reload();
    assert!(matches!(
        worker.snapshot.file,
        SettingsFileState::Unavailable(_)
    ));
    edit(
        &mut worker,
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::Dark)),
    );
    assert_eq!(fs::read(other).unwrap(), b"{}");
    assert_eq!(fs::read(sandbox.path()).unwrap(), b"{}");
    let blocked = sandbox.0.join("parent-file");
    fs::write(&blocked, b"keep").unwrap();
    worker.snapshot.file_path = Ok(blocked.join("settings.json"));
    worker.reload();
    assert!(!worker.snapshot.editable());
    assert_eq!(fs::read(blocked).unwrap(), b"keep");
}

#[test]
fn absent_hilbench_uses_only_explicit_local_base() {
    let sandbox = Sandbox::new();
    let mut worker = sandbox.worker();
    worker.reload();
    assert!(
        matches!(&worker.snapshot.paths[0], PathState::Unavailable { reason, .. } if reason == "기본 위치에 없음")
    );
    let file = sandbox
        .locations()
        .local_app_data
        .unwrap()
        .join("hilbench/bin/hilbench.exe");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"fake-only").unwrap();
    worker.reload();
    assert_eq!(
        worker.snapshot.paths[0],
        PathState::FilePresent {
            path: file,
            default_location: true
        }
    );
    worker.locations.local_app_data =
        Err(SettingsProblem::location("fake unavailable local folder"));
    worker.reload();
    assert!(
        matches!(&worker.snapshot.paths[0], PathState::Unavailable { path: None, reason } if reason.contains("기본 위치를 알 수 없음"))
    );
}

#[cfg(windows)]
#[test]
fn replacement_lock_failure_removes_temp_and_keeps_original() {
    use std::os::windows::fs::OpenOptionsExt;
    let sandbox = Sandbox::new();
    sandbox.write(b"{\"theme\":\"light\"}");
    let mut worker = sandbox.worker();
    worker.reload();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(sandbox.path())
        .unwrap();
    edit(
        &mut worker,
        SettingKey::Theme,
        Some(SettingValue::Theme(SettingsTheme::Dark)),
    );
    assert_eq!(worker.snapshot.theme(), SettingsTheme::Dark);
    assert!(matches!(worker.snapshot.save, SaveState::NotSaved(_)));
    assert_eq!(fs::read(sandbox.path()).unwrap(), b"{\"theme\":\"light\"}");
    assert_eq!(
        fs::read_dir(sandbox.path().parent().unwrap())
            .unwrap()
            .count(),
        1
    );
    drop(lock);
}

#[test]
fn parent_creation_failure_retains_applied_value_without_a_file() {
    let sandbox = Sandbox::new();
    let mut worker = sandbox.worker();
    worker.reload();
    let parent = sandbox.locations().settings_directory.unwrap();
    fs::write(&parent, b"external parent file").unwrap();
    edit(
        &mut worker,
        SettingKey::UiFont,
        Some(SettingValue::Font(18)),
    );
    assert_eq!(worker.snapshot.font(SettingKey::UiFont), 18);
    assert!(matches!(worker.snapshot.save, SaveState::NotSaved(_)));
    assert_eq!(fs::read(parent).unwrap(), b"external parent file");
    assert!(!sandbox.path().exists());
}
