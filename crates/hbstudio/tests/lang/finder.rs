//! The file finder and the two pickers of the workspace: their placeholders, the empty list,
//! and the last row of a long list with its reason, in both languages and across a change of
//! language while the finder is open.

use gpui::{Entity, EntityInputHandler, TestAppContext};
use hbs_shell::ContextChoice;
use hbs_ui::picker::Picker;
use hbs_workspace::Language;

use super::{assert_painted, painted, set_language};
use crate::scenario::{shell, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// The finder on screen.
fn finder(h: &mut AppHarness) -> Entity<Picker> {
    let shell = shell(h);
    h.cx.read(|cx| shell.read(cx).finder())
        .expect("a finder is shown")
}

/// Replaces the finder's query with `query` and draws after the answer.
fn query(h: &mut AppHarness, query: &str) {
    let picker = finder(h);
    let input = h.cx.read(|cx| picker.read(cx).input());
    let len =
        h.cx.read(|cx| input.read(cx).value().encode_utf16().count());
    let mut main = h.main_window();
    main.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(Some(0..len), query, window, cx)
        })
    });
    h.settle();
    h.main_window().draw();
}

/// Scrolls the finder's list to its end, where the disabled last row is.
fn to_the_end(h: &mut AppHarness) {
    let picker = finder(h);
    let viewport =
        h.cx.read(|cx| picker.read(cx).frame().viewport)
            .expect("the list was painted");
    let mut main = h.main_window();
    main.cx.simulate_event(gpui::ScrollEvent {
        position: viewport.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-1_000_000.))),
        ..Default::default()
    });
    main.draw();
}

/// Catches a word of the file finder drawn in Korean only (the placeholder, the empty list,
/// the last row of a long list and its count), and an open finder that keeps the old words
/// after a change of language.
#[gpui::test]
fn the_file_finder_is_drawn_in_the_window_language_and_follows_a_change(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-finder");
    // More files than the finder lists: its last row says how many more match.
    for index in 0..230 {
        scratch.write(
            &scratch.project_path(&format!("notes/qzx{index:03}.txt")),
            b"x",
        );
    }
    let mut h = start_scenario(cx, &scratch, None);
    let mut main = h.main_window();
    main.draw();
    main.key("ctrl-p");
    drop(main);
    h.settle();
    h.main_window().draw();
    let placeholder = ["Find file", "파일 찾기"];
    let empty = ["No matching files", "일치하는 파일 없음"];
    let last_row = ["More", "더 있음"];
    let mut main = h.main_window();
    assert_painted(&mut main, &[placeholder[0]], &[placeholder[1]]);
    drop(main);
    query(&mut h, "qzx");
    to_the_end(&mut h);
    let mut main = h.main_window();
    assert_painted(
        &mut main,
        &[last_row[0], "30 more"],
        &[last_row[1], "외 30개"],
    );
    drop(main);
    query(&mut h, "zq-none");
    let mut main = h.main_window();
    assert_painted(&mut main, &[empty[0]], &[empty[1]]);
    drop(main);
    // The finder stays open: the change reaches its empty line and, with the query cleared,
    // its placeholder; the rows come again in the new language.
    set_language(&mut h, Language::Korean);
    h.main_window().draw();
    let mut main = h.main_window();
    assert_painted(&mut main, &[empty[1]], &[empty[0]]);
    drop(main);
    query(&mut h, "");
    let mut main = h.main_window();
    assert_painted(&mut main, &[placeholder[1]], &[placeholder[0]]);
    drop(main);
    query(&mut h, "qzx");
    to_the_end(&mut h);
    let mut main = h.main_window();
    assert_painted(
        &mut main,
        &[last_row[1], "외 30개"],
        &[last_row[0], "30 more"],
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches the placeholder of the DUT profile picker or the bench file picker drawn in Korean
/// only.
#[gpui::test]
fn the_workspace_pickers_are_drawn_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-pickers");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    let words = [
        ["Choose DUT profile", "Choose bench file"],
        ["DUT 프로필 고르기", "벤치 파일 고르기"],
    ];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        for (choice, word) in [ContextChoice::Dut, ContextChoice::Bench]
            .into_iter()
            .zip(0..)
        {
            let shell = shell(&h);
            shell.update(&mut h.cx, |_, cx| cx.emit(choice));
            h.settle();
            let mut main = h.main_window();
            main.draw();
            assert!(
                painted(&mut main, words[index][word]),
                "{}",
                words[index][word]
            );
            assert!(!painted(&mut main, words[1 - index][word]));
            main.key("escape");
        }
    }
    drop(h);
    scratch.finish();
}
