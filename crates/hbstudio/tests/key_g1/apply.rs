//! The apply function and the key file (`hbstudio.md` KEY-C 2 and 8): the keys registered with
//! no key file, a key file's rows, a broken key file, and the refusals of a table.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{KeyBinding, TestAppContext};
use hbstudio::fixtures::keys::DEFAULTS;
use hbstudio::{AssemblyEvent, KeysApplied, KeysRefused, NoticeLevel};

use super::{app_bindings, default_table, launch_with, predicate, strokes};
use crate::start::{notices, overlay, shell};
use crate::support::ScratchApp;

/// The gpui action a default of the hand copy runs: the shell's own actions, the views' and the
/// editor's, and `run <id>` for a command.
fn action_of(id: &str) -> String {
    let own = |name: &str| format!("hbs_shell::{name}");
    match id {
        "shell.region.next" => own("NextRegion"),
        "shell.region.previous" => own("PreviousRegion"),
        "shell.menu.toggle" => own("OpenMenu"),
        "shell.palette.toggle" => own("TogglePalette"),
        "shell.tab.save" => own("SaveTab"),
        "shell.tab.close" => own("CloseTab"),
        "shell.tab.next" => own("NextTab"),
        "shell.tab.previous" => own("PreviousTab"),
        "shell.finder.file" => own("ToggleFileFinder"),
        "shell.zoom.in" => own("ZoomIn"),
        "shell.zoom.out" => own("ZoomOut"),
        "shell.zoom.reset" => own("ResetZoom"),
        "review.accept_current" => "hbs_review::AcceptCurrent".into(),
        "review.reject_current" => "hbs_review::RejectCurrent".into(),
        "review.accept_all" => "hbs_review::AcceptAll".into(),
        "review.reject_all" => "hbs_review::RejectAll".into(),
        "review.cancel_confirmation" => "hbs_review::CancelConfirmation".into(),
        "conversation.allow_once" => "hbs_conversation::AllowOnce".into(),
        "conversation.reject_once" => "hbs_conversation::RejectOnce".into(),
        "settings.search.focus" => "hbs_view_settings::FocusSearch".into(),
        "settings.window.close" => "hbs_view_settings::Close".into(),
        "editor.toggle_comment" => "hbs_editor::ToggleComment".into(),
        command => format!("run {command}"),
    }
}

/// ACC-7.19, `hbstudio.md` KEY-C 8: with no key file the app's bindings (all but the kit's
/// `NoAction`) are the 39 lines of the keys before KEY-C (the locked key now the locked binding,
/// a zoom key now one binding per window) and the three default chords: each default of the hand
/// copy of 12.3 once in its context, then the locked binding in `Shell` and in `HbsSettings`,
/// and nothing else. Catches a key lost or added by the registration, a binding in another
/// context, an action built by another owner, and the locked binding missing in a window.
#[gpui::test]
fn with_no_key_file_the_keys_are_those_before_and_the_three_chords(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-no-file");
    let h = launch_with(cx, &scratch, None);
    let mut got = h.cx.read(app_bindings);
    let mut expected: Vec<_> = DEFAULTS
        .iter()
        .map(|(keys, action, context, _)| {
            (
                strokes(keys),
                action_of(action),
                predicate(context).to_owned(),
            )
        })
        .collect();
    for context in ["Shell", "HbsSettings"] {
        expected.push((
            strokes(hbs_keymap::LOCKED_KEYS),
            "hbs_shell::MakeSafe".to_owned(),
            context.to_owned(),
        ));
    }
    let extra: Vec<_> = got.iter().filter(|b| !expected.contains(b)).collect();
    assert_eq!(
        got.len(),
        47,
        "44 app bindings, the editor's chord, the locked two: {extra:?}"
    );
    let key = |b: &(Vec<gpui::Keystroke>, String, String)| format!("{:?}", b);
    got.sort_by_key(key);
    expected.sort_by_key(key);
    assert_eq!(got, expected);
    let registered = h.read(|a, _| a.registered_keys().table.clone());
    assert_eq!(*registered, *default_table());
    drop(h);
    scratch.finish();
}

/// `hbstudio.md` KEY-C 8 and `hbs_shell.md` KEY-C 9: a key file's `bind` row is registered and
/// its key runs its command as the palette does (the About question opens), the palette's row
/// shows it; its `unbind` row takes the default key away: not registered, and the place of the
/// command shows no key. The default chord `Ctrl+K Ctrl+S` waits in the status bar and opens
/// the settings window. Catches rows read but not registered, a key shown apart from the
/// registered table, and a removed default that still runs.
#[gpui::test]
fn a_key_files_rows_are_registered_and_shown(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-rows");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"hbstudio.help.about\"\n\n[[unbind]]\nkey = \"ctrl-shift-m\"\naction = \"shell.problems.show\"\n";
    let mut h = launch_with(cx, &scratch, Some(file));
    let shell = shell(&h);
    let shown = |h: &crate::support::AppHarness, id: &str| {
        h.cx.read(|cx| shell.read(cx).shown_key(id).map(|k| k.to_string()))
    };
    assert_eq!(
        shown(&h, "hbstudio.help.about").as_deref(),
        Some("Ctrl+K Ctrl+R")
    );
    assert_eq!(shown(&h, hbs_shell::PROBLEMS_SHOW), None);
    let bindings = h.cx.read(app_bindings);
    assert!(
        !bindings
            .iter()
            .any(|(keys, _, _)| *keys == strokes("ctrl-shift-m"))
    );
    assert!(bindings.iter().any(|(keys, action, _)| {
        *keys == strokes("ctrl-k ctrl-r") && action == "run hbstudio.help.about"
    }));
    let mut main = h.main_window();
    main.key("ctrl-k");
    let waiting = main.update(|_, cx| {
        shell
            .read(cx)
            .key_wait()
            .text_in(hbs_ui::UiLanguage::English)
    });
    assert_eq!(waiting.as_deref(), Some("Waiting for next key: Ctrl+K"));
    main.key("ctrl-r");
    drop(main);
    h.settle();
    assert!(
        matches!(overlay(&h), Some(hbs_shell::ShellOverlay::Prompt { id }) if id.as_ref() == "hbstudio.help.about"),
        "{:?}",
        overlay(&h)
    );
    let mut main = h.main_window();
    main.key("escape");
    main.key("ctrl-k");
    main.key("ctrl-s");
    drop(main);
    h.settle();
    assert!(
        h.read(|a, _| a.settings_window()).is_some(),
        "Ctrl+K Ctrl+S opens the key editor's window"
    );
    drop(h);
    scratch.finish();
}

/// `hbs_keymap.md` 7.4, `hbstudio.md` KEY-C 8: a key file the parser refuses applies no row: the
/// registered table is the default one, a notice says `쓸 수 없음(키 파일 오류)` with the place,
/// and the file's bytes are as they were. Catches a broken file taken for an empty layer in
/// silence, and a reader that changes the file.
#[gpui::test]
fn a_broken_key_file_is_said_and_its_bytes_stay(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-broken");
    let bytes = include_bytes!("../../../../fixtures/s12/keymap/syntax.keymap.toml");
    let h = launch_with(cx, &scratch, Some(bytes));
    let registered = h.read(|a, _| a.registered_keys().table.clone());
    assert_eq!(*registered, *default_table());
    let said: Vec<_> = notices(&h)
        .into_iter()
        .filter(|(level, text)| *level == NoticeLevel::Error && text.contains("key file error"))
        .collect();
    assert_eq!(said.len(), 1, "{:?}", notices(&h));
    assert_eq!(
        said[0].1,
        "Unavailable (key file error) · Key file error: line 4 column 14 · key = \"ctrl-k"
    );
    let file = h.read(|a, cx| a.models().keymap().read(cx).snapshot().file.clone());
    assert_eq!(
        hbstudio::key_file_problem_in(hbs_ui::UiLanguage::Korean, &file).as_deref(),
        Some("쓸 수 없음(키 파일 오류) · 키 파일 오류: 4줄 14칸 · key = \"ctrl-k")
    );
    let file = scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE);
    assert_eq!(scratch.read(&file).unwrap(), bytes.to_vec());
    drop(h);
    scratch.finish();
}

/// What the main window's shell shows of a few keys.
fn shown_keys(h: &crate::support::AppHarness) -> Vec<Option<String>> {
    let shell = shell(h);
    [
        "shell.run.start",
        "hbstudio.keymap.open",
        "hbstudio.bench.safe",
    ]
    .map(|id| {
        h.cx.read(|cx| shell.read(cx).shown_key(id).map(|k| k.to_string()))
    })
    .to_vec()
}

/// `hbstudio.md` KEY-C 2 and 8 (ADR 0065 decision 1, judgment J133 2): the apply function
/// refuses a table with an id no owner builds, a registration whose passing keys leave out the
/// locked key (the kit's protection then hides it as `NoAction` while a field composes), and one
/// with a binding of a deeper context on the locked key; after each the bindings before are
/// registered again whole (the locked check holds), the keys shown are the table before, and a
/// notice says why. Catches a refused table left registered, a check that does not read the
/// kit's protection, and keys shown from a table that was refused.
#[gpui::test]
fn a_refused_table_leaves_the_keys_before(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-refused");
    let mut h = launch_with(cx, &scratch, None);
    let before = h.cx.read(app_bindings);
    let shown = shown_keys(&h);
    // An id no owner builds.
    let keys = hbstudio::key_catalog().unwrap();
    let mut actions = keys.catalog.actions().to_vec();
    actions.push(hbs_keymap::ActionDecl {
        id: hbs_keymap::ActionId::new("test.unbuildable.run").unwrap(),
        contexts: vec![hbs_keymap::KeyContext::Shell],
        policy: hbs_keymap::KeyPolicy::Free,
        passes_composition: false,
        shows_key_of: None,
    });
    let mut defaults: Vec<hbs_keymap::DefaultDecl> = keys
        .catalog
        .defaults()
        .iter()
        .map(|b| hbs_keymap::DefaultDecl {
            keys: b.keys.canonical(),
            action: b.action.clone(),
            context: b.context,
            fixed: b.source == hbs_keymap::BindingSource::Fixed,
        })
        .collect();
    defaults.push(hbs_keymap::DefaultDecl {
        keys: "ctrl-alt-q".into(),
        action: hbs_keymap::ActionId::new("test.unbuildable.run").unwrap(),
        context: hbs_keymap::KeyContext::Shell,
        fixed: false,
    });
    let wider = hbs_keymap::Catalog::new(actions, defaults).unwrap();
    let table = Arc::new(hbs_keymap::effective(&wider, None));
    let refused = h.update(|a, cx| a.apply_keys(table, cx));
    assert!(
        matches!(refused, Err(KeysRefused::Unbuildable { ref id, .. }) if id == "test.unbuildable.run"),
        "{refused:?}"
    );
    // Passing keys without the locked key.
    let refuse = |h: &mut crate::support::AppHarness,
                  change: &dyn Fn(&mut hbstudio::KeyRegistration)| {
        h.update(|a, cx| {
            let previous = a.registered_keys().clone();
            let mut new = a.key_catalog().registration(default_table(), cx).unwrap();
            change(&mut new);
            a.apply_registration_over(new, previous, cx)
        })
    };
    let refused = refuse(&mut h, &|new| {
        new.passing.retain(|key| key != hbs_keymap::LOCKED_KEYS)
    });
    assert!(
        matches!(refused, Err(KeysRefused::LockedKey(ref d)) if d.contains("NoAction")),
        "{refused:?}"
    );
    // A binding of a deeper context on the locked key.
    let refused = refuse(&mut h, &|new| {
        new.bindings.push(KeyBinding::new(
            "ctrl-shift-f12",
            hbs_shell::RunCommand {
                id: "hbstudio.help.about".into(),
            },
            Some("HbsEditor"),
        ))
    });
    assert!(
        matches!(refused, Err(KeysRefused::LockedKey(ref d)) if d.contains("RunCommand")),
        "{refused:?}"
    );
    h.settle();
    assert_eq!(h.cx.read(app_bindings), before);
    assert!(h.cx.read(hbstudio::locked_key_check).is_ok());
    assert_eq!(shown_keys(&h), shown);
    let said = notices(&h)
        .into_iter()
        .filter(|(level, text)| *level == NoticeLevel::Error && text.contains("Keys not applied"))
        .count();
    assert_eq!(said, 3);
    assert!(h.read(|a, _| a.key_refusal().is_some()));
    drop(h);
    scratch.finish();
}

/// `hbstudio.md` KEY-C 2 and 8: when the table before cannot be registered again either, the app
/// ends with the cause (`AssemblyEvent::KeysLost`, as a start error's text); a first
/// application with nothing before to go back to is lost as well (the start's
/// `StartError::Keymap`). Catches an app that runs on without keys or without the safety key.
#[gpui::test]
fn a_refusal_that_cannot_be_undone_ends_the_app(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-lost");
    let mut h = launch_with(cx, &scratch, None);
    let events: Rc<RefCell<Vec<AssemblyEvent>>> = Rc::default();
    let sink = events.clone();
    let assembly = h.assembly.clone();
    let _watch = h.cx.update(|cx| {
        cx.subscribe(&assembly, move |_, event: &AssemblyEvent, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    let (bad, applied) = h.update(|a, cx| {
        let mut bad = a.key_catalog().registration(default_table(), cx).unwrap();
        bad.passing.clear();
        let applied = hbstudio::apply_registration(cx, &bad, None);
        let _ = a.apply_registration_over(bad.clone(), bad.clone(), cx);
        (bad, applied)
    });
    assert!(bad.passing.is_empty());
    assert!(
        matches!(applied, KeysApplied::Lost { again: None, .. }),
        "{applied:?}"
    );
    h.settle();
    assert!(
        events
            .borrow()
            .iter()
            .any(|e| matches!(e, AssemblyEvent::KeysLost(hbstudio::StartError::Keymap(_)))),
        "{:?}",
        events.borrow()
    );
    drop(h);
    scratch.finish();
}

/// Judgment J149 on review KEY-G1 F3 and F6: until KEY-G3 a key file that binds an editor action
/// (other than the comment toggle) is refused whole, its valid rows too: the default table stays
/// registered, and the notice says that editor keys cannot be changed in this version with the
/// row's id, keys and context. When the file builds the table in force again, the refusal is
/// gone. Catches an editor row refused with a cause that hides why, a valid row of the refused
/// file applied, and a refusal left standing after the file was put right.
#[gpui::test]
fn a_key_file_that_binds_an_editor_key_is_refused_whole_and_said(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-editor-key");
    let file = b"version = 1\n\n[[bind]]\nkey = \"ctrl-alt-a\"\naction = \"editor.select_all\"\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n";
    let mut h = launch_with(cx, &scratch, Some(file));
    let refused = h.read(|a, _| a.key_refusal().cloned());
    assert_eq!(
        refused,
        Some(KeysRefused::EditorKeyFixed {
            id: "editor.select_all".into(),
            keys: "ctrl-alt-a".into(),
            context: "Editor",
        })
    );
    assert_eq!(
        refused.unwrap().text_in(hbs_ui::UiLanguage::Korean),
        "이 판에서는 편집기 키를 바꿀 수 없음 · editor.select_all · ctrl-alt-a · Editor"
    );
    let said = notices(&h);
    assert!(
        said.iter().any(|(level, text)| *level == NoticeLevel::Error
            && text == "Keys not applied: editor keys cannot be changed in this version · editor.select_all · ctrl-alt-a · Editor"),
        "{said:?}"
    );
    let registered = h.read(|a, _| a.registered_keys().table.clone());
    assert!(
        *registered == *default_table(),
        "the file's other rows are not applied either"
    );
    // The file put right: the table it builds is the one in force, and no refusal stands.
    scratch.write(
        &scratch.folders().roaming.join(hbs_keymap::KEYMAP_FILE),
        b"version = 1\n",
    );
    h.update(|a, cx| a.models().keymap().update(cx, |k, cx| k.reload(cx)));
    h.settle();
    assert!(h.read(|a, _| a.key_refusal().is_none()));
    drop(h);
    scratch.finish();
}

/// Review KEY-G1 F4 (judgment J149 4): the start's first application that is refused (here its
/// passing keys leave out the locked key, so the kit's protection hides it) is the start error
/// `Keymap` with the cause, never a start with keys that cannot be trusted; the default
/// registration applies. Catches a first failure taken for a success.
#[gpui::test]
fn a_refused_first_application_is_the_start_error(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let keys = hbstudio::key_catalog().unwrap();
        let good = keys.registration(default_table(), cx).unwrap();
        let mut bad = good.clone();
        bad.passing.clear();
        match hbstudio::first_keys(cx, &bad) {
            Err(hbstudio::StartError::Keymap(text)) => assert!(
                text.starts_with("the locked key Ctrl+Shift+F12 is not the safety key alone"),
                "{text}"
            ),
            other => panic!("{other:?}"),
        }
        assert!(hbstudio::first_keys(cx, &good).is_ok());
        assert!(hbstudio::locked_key_check(cx).is_ok());
    });
}
