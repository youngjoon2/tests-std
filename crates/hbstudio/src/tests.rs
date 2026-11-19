use super::*;
use gpui::{Empty, TestAppContext, VisualTestContext, WindowOptions};
use hbs_shell::Region;
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

struct SettingsTree(PathBuf);
impl SettingsTree {
    #[allow(clippy::unwrap_used)]
    fn new() -> Self {
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        for i in 0.. {
            let path = target.join(format!("t103-startup-existing-{nonce}-{i}"));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("test settings tree: {e}"),
            }
        }
        unreachable!("unbounded fixture directory sequence")
    }
}
impl Drop for SettingsTree {
    #[allow(clippy::unwrap_used)]
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

// T103 decision 2: existing app/close tests now use the production startup
// sequence with missing settings under their own target fixture. Reload is
// read-only, so neither settings nor local directories are created.
#[allow(clippy::unwrap_used, clippy::expect_used)]
pub(super) fn start(
    cx: &mut TestAppContext,
    root: &Path,
    workspace: Entity<Workspace>,
    quit: impl FnMut(&mut App) + 'static,
) -> Started {
    let locations = SettingsLocations {
        settings_directory: Ok(root.join("settings")),
        local_app_data: Ok(root.join("local")),
    };
    let result = Rc::new(RefCell::new(None));
    let completed = result.clone();
    cx.update(|cx| {
        let startup = initialize(
            cx,
            async move { locations },
            workspace,
            KnowledgeSupply::new,
            ConnectionService::new,
            create_conversation,
            quit,
        );
        cx.spawn(async move |_| {
            *completed.borrow_mut() = Some(startup.await);
        })
        .detach();
    });
    cx.run_until_parked();
    let completed = result
        .borrow_mut()
        .take()
        .expect("startup must complete after settings Reload");
    completed.expect("main window must open on the test platform")
}

#[allow(clippy::unwrap_used)]
#[gpui::test]
fn explorer_menu_reopens_left_and_bindings_are_installed_before_ime_protection(
    cx: &mut TestAppContext,
) {
    use gpui::{KeyContext, Keystroke};
    let tree = SettingsTree::new();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let (window, _) = start(cx, &tree.0, workspace, |_| {});
    window
        .update(cx, |s, w, cx| s.set_open(Region::Left, false, w, cx))
        .unwrap();
    let visual = &mut VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    visual.simulate_keystrokes("ctrl-alt-m home enter");
    visual.run_until_parked();
    assert!(cx.read(|cx| window.read(cx).unwrap().state().regions[0].open));
    cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && !options.multiple);
        None
    });
    cx.run_until_parked();
    cx.update(|cx| {
        let map = cx.key_bindings();
        let map = map.borrow();
        for (key, context) in hbs_view_explorer::KEYMAP {
            assert!(!hbs_shell::RESERVED_KEYS.contains(key));
            assert!(
                !hbs_shell::KEYMAP
                    .iter()
                    .any(|(reserved, _)| reserved == key)
            );
            let key = [Keystroke::parse(key).unwrap()];
            let normal = [KeyContext::parse(context).unwrap()];
            assert!(!map.bindings_for_input(&key, &normal).0.is_empty());
            let composing = [
                KeyContext::parse(context).unwrap(),
                KeyContext::parse("HbsTextInput composing").unwrap(),
            ];
            assert!(map.bindings_for_input(&key, &composing).0.is_empty());
        }
    });
}

#[allow(clippy::unwrap_used)]
#[gpui::test]
fn title_connector_tracks_folder_file_switch_and_closed_document(cx: &mut TestAppContext) {
    use std::{
        cell::RefCell,
        fs,
        path::Path,
        time::{SystemTime, UNIX_EPOCH},
    };
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()
        .unwrap();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = (0..)
        .find_map(|i| {
            let path = target.join(format!("t065-title-{nonce}-{i}"));
            match fs::create_dir(&path) {
                Ok(()) => Some(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(e) => panic!("fixture: {e}"),
            }
        })
        .unwrap();
    fs::write(root.join("가짜 하나.csv"), hbs_project::fixtures::PLAIN_TC).unwrap();
    fs::write(root.join("가짜 둘.csv"), hbs_project::fixtures::PLAIN_TC).unwrap();
    let names = Rc::new(RefCell::new(Vec::new()));
    let record = names.clone();
    let workspace = cx.update(|cx| {
        let workspace = cx.new(|_| Workspace::default());
        connect_title(&workspace, cx, move |folder, file, _| {
            record.borrow_mut().push((folder, file))
        })
        .detach();
        workspace
    });
    workspace
        .update(cx, |w, cx| w.prepare_folder(root.clone(), cx))
        .detach();
    cx.run_until_parked();
    assert_eq!(
        names.borrow().last().unwrap().0.as_deref(),
        root.file_name().unwrap().to_str()
    );
    assert!(names.borrow().last().unwrap().1.is_none());
    for name in ["가짜 하나.csv", "가짜 둘.csv"] {
        workspace
            .update(cx, |w, cx| w.open_path(root.join(name), cx))
            .detach();
        cx.run_until_parked();
        assert_eq!(names.borrow().last().unwrap().1.as_deref(), Some(name));
    }
    let (project, doc) = workspace.read_with(cx, |w, _| {
        (w.project().unwrap().clone(), w.visible().unwrap().clone())
    });
    project.update(cx, |p, cx| p.close(&doc, cx));
    cx.run_until_parked();
    assert!(names.borrow().last().unwrap().1.is_none());
    workspace.update(cx, |w, cx| w.set_project(None, cx));
    cx.run_until_parked();
    assert_eq!(names.borrow().last().unwrap(), &(None, None));
    fs::remove_dir_all(root).unwrap();
}

#[allow(clippy::unwrap_used)]
#[gpui::test]
fn startup_protects_shell_bindings_only_while_input_is_composing(cx: &mut TestAppContext) {
    use gpui::{KeyContext, Keystroke};
    let tree = SettingsTree::new();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let _started = start(cx, &tree.0, workspace, |_| {});
    cx.update(|cx| {
        let map = cx.key_bindings();
        let map = map.borrow();
        for (key, _) in hbs_shell::KEYMAP {
            let key = [Keystroke::parse(key).unwrap()];
            let normal = [
                KeyContext::parse("Shell").unwrap(),
                KeyContext::parse("HbsTextInput").unwrap(),
            ];
            let composing = [
                KeyContext::parse("Shell").unwrap(),
                KeyContext::parse("HbsTextInput composing").unwrap(),
            ];
            let (normal_actions, pending) = map.bindings_for_input(&key, &normal);
            assert_eq!(normal_actions.len(), 1);
            assert!(!pending);
            let (ime_actions, pending) = map.bindings_for_input(&key, &composing);
            assert!(
                ime_actions.is_empty(),
                "app initialization must install protection after {key:?}"
            );
            assert!(!pending);
        }
    });
}

// These expectations are test assertions; production errors remain Results.
#[allow(clippy::expect_used)]
#[gpui::test]
fn opens_one_named_window_and_requests_quit_after_close(cx: &mut TestAppContext) {
    let quit_requests = Rc::new(Cell::new(0));
    let observed_requests = quit_requests.clone();
    let tree = SettingsTree::new();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let (window, _) = start(cx, &tree.0, workspace, move |_| {
        observed_requests.set(observed_requests.get() + 1);
    });

    assert_eq!(cx.windows(), vec![window.into()]);
    assert_eq!(
        VisualTestContext::from_window(window.into(), cx).window_title(),
        Some("hbstudio".to_owned())
    );
    assert_eq!(quit_requests.get(), 0);

    window
        .update(cx, |_, window, _| window.remove_window())
        .expect("the main window must still be open");
    cx.run_until_parked();

    assert!(cx.windows().is_empty());
    assert_eq!(quit_requests.get(), 1);
}

// These expectations are test assertions; production errors remain Results.
#[allow(clippy::expect_used)]
#[gpui::test]
fn closing_a_window_keeps_the_app_running_while_another_is_open(cx: &mut TestAppContext) {
    let quit_requests = Rc::new(Cell::new(0));
    let observed_requests = quit_requests.clone();
    let tree = SettingsTree::new();
    let workspace = cx.update(|cx| cx.new(|_| Workspace::default()));
    let (first, _) = start(cx, &tree.0, workspace, move |_| {
        observed_requests.set(observed_requests.get() + 1);
    });
    let second = cx
        .update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty)))
        .expect("second test window must open");

    first
        .update(cx, |_, window, _| window.remove_window())
        .expect("first test window must still be open");
    cx.run_until_parked();
    assert_eq!(cx.windows(), vec![second.into()]);
    assert_eq!(quit_requests.get(), 0);

    second
        .update(cx, |_, window, _| window.remove_window())
        .expect("second test window must still be open");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
    assert_eq!(quit_requests.get(), 1);
}
