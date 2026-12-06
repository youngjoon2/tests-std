//! The next action of a reason a person can fix (package UXR-FLOW, review U3): each opens the
//! window, the setting or the file where the person fixes the reason, and picks, allows or
//! changes nothing.

use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbs_workspace::SettingKey;
use hbstudio::{NextAction, Notice, NoticeLevel};

use crate::start::{active_title, launch, overlay, shell};
use crate::support::{AppHarness, ScratchApp};

/// A project with exactly one DUT profile: the welcome example.
fn example(h: &mut AppHarness, scratch: &ScratchApp) -> hbs_workspace::ExampleProject {
    let example = hbs_workspace::create_welcome_example(scratch.root()).expect("the example");
    h.update(|assembly, cx| assembly.open_folder(&example.root, cx))
        .unwrap();
    h.settle();
    example
}

fn dut(h: &AppHarness) -> Option<std::sync::Arc<std::path::Path>> {
    h.read(|assembly, cx| assembly.models().context().read(cx).snapshot().dut.clone())
}

/// `DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)` on the problems panel: its Enter
/// (`ProblemsEvent::PickDutProfile`) opens the DUT profile finder, the status bar's, and the
/// project's single profile stays not chosen (PRD-6). Catches a next action that goes nowhere,
/// opens another finder, or picks the only profile for the person.
#[gpui::test]
fn the_layer_without_a_dut_profile_opens_the_finder_and_picks_nothing(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-flow-pick-dut");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    // With the product packs: the analysis and its problems panel.
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    example(&mut h, &scratch);
    assert_eq!(dut(&h), None);
    let problems = h.read(|assembly, _| assembly.problems_view().unwrap());
    h.update(|_, cx| {
        problems.update(cx, |_, cx| {
            cx.emit(hbs_view_problems::ProblemsEvent::PickDutProfile)
        })
    });
    h.settle();
    assert!(
        matches!(
            overlay(&h),
            Some(ShellOverlay::Finder { id }) if id.as_str() == hbstudio::COMMAND_PICK_DUT
        ),
        "{:?}",
        overlay(&h)
    );
    assert_eq!(
        dut(&h),
        None,
        "the only profile is not picked for the person"
    );
    drop(h);
    scratch.finish();
}

/// An empty Claude path: the model's reason names its setting, and [설정 열기]
/// (`ConversationAction::OpenSetting`) opens the settings window at that item (its category,
/// its name in the search field, the item shown) with the value untouched; the line of setting
/// 11 opens setting 11 the same way. Catches a reason without its setting, a window opened at
/// another item, and a value changed by the action.
#[gpui::test]
fn a_path_reason_and_setting_11_open_their_setting(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-flow-setting");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    let (model, panel) =
        h.read(|a, _| (a.models().assist().clone(), a.conversation_panel().unwrap()));
    let setting = model.read_with(&h.cx, |m, _| {
        m.unavailable_agent(hbs_assist::Agent::Claude)
            .and_then(|why| why.setting)
    });
    assert_eq!(
        setting.map(usize::from),
        Some(SettingKey::ClaudePath.index())
    );
    let before = h.read(|a, cx| a.models().settings().read(cx).snapshot());
    for (action, key, label) in [
        (
            hbs_view_conversation::ConversationAction::OpenSetting(
                u8::try_from(SettingKey::ClaudePath.index()).unwrap(),
            ),
            SettingKey::ClaudePath,
            hbs_view_settings::settings_item(SettingKey::ClaudePath).label,
        ),
        (
            hbs_view_conversation::ConversationAction::OpenApprovalSetting,
            SettingKey::AgentOperationsWithoutApproval,
            hbs_view_settings::settings_item(SettingKey::AgentOperationsWithoutApproval).label,
        ),
    ] {
        h.update(|_, cx| panel.update(cx, |_, cx| cx.emit(action.clone())));
        h.settle();
        let view = h
            .read(|a, _| a.settings_view())
            .expect("the settings window");
        let frame = h.read(|_, cx| view.read(cx).frame(cx));
        assert_eq!(frame.query.as_ref(), label);
        assert!(frame.items.iter().any(|item| item.key == key), "{key:?}");
        assert!(
            frame
                .categories
                .iter()
                .any(|c| c.chosen && c.category == hbs_view_settings::settings_item(key).category)
        );
    }
    let after = h.read(|a, cx| a.models().settings().read(cx).snapshot());
    assert_eq!(before.values, after.values, "nothing is changed");
    drop(h);
    scratch.finish();
}

/// A notice whose reason has a next action (the unsaved bench file the preflight names): the
/// list offers it, and its press closes the list and opens that file's tab. Catches an action
/// that does not run from the list and a list left on screen.
#[gpui::test]
fn the_notice_lists_action_opens_the_file(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-flow-open-file");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    let example = example(&mut h, &scratch);
    h.update(|assembly, cx| {
        assembly.push_notice(
            Notice::new(NoticeLevel::Warning, "저장 안 됨 · board.dut.toml")
                .with_action(NextAction::OpenFile(example.profile.clone().into())),
            cx,
        )
    });
    let mut main = h.main_window();
    let shell = shell(&h);
    let ran = main
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("hbstudio.view.notices", w, cx)));
    assert_eq!(ran, Ok(()));
    h.settle();
    let list = h.read(|a, _| a.notice_list()).expect("the list");
    h.update(|_, cx| list.update(cx, |list, cx| list.act(0, cx)));
    h.settle();
    assert_eq!(h.read(|a, _| a.notice_list()), None);
    assert_eq!(overlay(&h), None);
    assert_eq!(active_title(&h).as_deref(), Some("board.dut.toml"));
    drop(main);
    drop(h);
    scratch.finish();
}
