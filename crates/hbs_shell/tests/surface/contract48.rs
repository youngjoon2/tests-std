//! The working functions of contract 48 (S2-CGa row 2; S2-CG plan 6.4; `hbs_shell.md` 48.16):
//! the window-close message, the layout text against a hand-written text, the two keys that
//! run a registrant's command, the notices of the palette's query field, the two reports
//! outside a pending close, the value types, and the probes of plan 9, check 8 (the window's
//! should-close callback answered "no" and the window closed later by the app) and check 9
//! (`deny_unknown_fields` refuses a repeated and an unknown member).
//!
//! Only what stays true when package S2-G4 fills the stubs is tested here (plan G-16). The
//! stubs themselves are seen in the modules `finder`, `window` and `prompt`, which S2-G4
//! rewrites.
//
// Headless GPUI window, close and event APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::{DISPLAY, ShellHarness};
use crate::tabs::{open, tab_id};
use gpui::{
    AnyWindowHandle, App, AppContext, Context, EntityInputHandler, EventEmitter, IntoElement,
    Render, TestAppContext, VisualTestContext, Window, div,
};
use hbs_shell::{
    Availability, CloseCancel, Command, CommandContext, FILE_FINDER, FinderEvent, FinderId,
    FinderItem, LAYOUT_TEXT_EXCERPT_MAX, LayoutState, LayoutTextError, OneLine, PreparedLayout,
    PromptEvent, SETTINGS_OPEN, Shell, ShellError, ShellNotice, ShellOverlay, StateError, TabError,
    TabEvent, WindowEvent, close_window_message_in,
    fixtures::{expected_close_window, layout_text_v2},
    layout_from_text, layout_to_text,
};
use hbs_ui::{InputError, UiLanguage};
use std::{cell::Cell, collections::HashSet, rc::Rc};

fn one_line(text: &'static str) -> OneLine {
    OneLine::new(text).unwrap()
}

fn malformed(text: &str) -> String {
    match layout_from_text(text) {
        Err(LayoutTextError::Malformed { excerpt }) => excerpt.to_string(),
        other => panic!("{text}: {other:?}"),
    }
}

// --- the window-close message -------------------------------------------------------------

#[test]
fn the_close_window_message_names_the_titles_as_the_fixture_does() {
    for (titles, message) in expected_close_window().messages {
        assert_eq!(
            close_window_message_in(&titles, UiLanguage::Korean),
            message,
            "{titles:?}"
        );
    }
}

#[test]
fn the_close_window_message_names_titles_as_given_and_has_an_empty_list_without_one() {
    let korean = |titles: &[&str]| close_window_message_in(titles, UiLanguage::Korean);
    assert_eq!(
        korean(&["a'b", " 빈칸 "]),
        "'a'b', ' 빈칸 '의 변경 내용을 저장할까요?"
    );
    assert_eq!(korean(&[]), "의 변경 내용을 저장할까요?");
    let nine = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    assert_eq!(
        korean(&nine),
        "'1', '2', '3', '4', '5', '6', '7', '8' 외 1개의 변경 내용을 저장할까요?"
    );
}

// --- the layout text --------------------------------------------------------------------

#[test]
fn the_layout_text_round_trips_against_the_hand_written_text() {
    let fixture = layout_text_v2();
    assert_eq!(layout_from_text(fixture.text), Ok(fixture.state.clone()));
    assert_eq!(layout_to_text(&fixture.state), fixture.text);
}

#[test]
fn the_layout_text_of_the_default_state_reads_back_to_it() {
    let state = LayoutState::default();
    assert_eq!(layout_from_text(&layout_to_text(&state)), Ok(state));
}

#[test]
fn members_in_another_order_with_white_space_and_whole_numbers_decode_the_same() {
    // The texts that hold the `version` member are data files: a Rust string literal outside
    // `hbs_wire` may not hold that name as a JSON key (`tools/policy/wire-keys.txt`).
    let text = include_str!("layout_text/reordered.json");
    assert!(text.contains('\n') && !text.contains('\r'));
    let state = layout_text_v2().state;
    assert_eq!(layout_from_text(text), Ok(state.clone()));
    assert_eq!(layout_from_text(&text.replace('\n', "\r\n")), Ok(state));
}

/// The first member of the fixture's text (its `version` member) and the members after it.
fn first_member(text: &str) -> (&str, &str) {
    let comma = text.find(',').unwrap();
    (&text[1..comma], &text[comma + 1..])
}

#[test]
fn probe_check_9_a_repeated_member_is_refused_at_every_level() {
    let fixture = layout_text_v2().text;
    // A member written twice: at the top, inside a region, and the version itself.
    let top = fixture.replacen(
        "\"maximized\":true,",
        "\"maximized\":true,\"maximized\":false,",
        1,
    );
    let nested = fixture.replacen("{\"open\":true,", "{\"open\":true,\"open\":false,", 1);
    let (version_member, rest) = first_member(fixture);
    let version = format!("{{{version_member},{version_member},{rest}");
    let preferred = fixture.replacen(
        "{\"width_rem\":16.5}",
        "{\"width_rem\":16.5,\"width_rem\":17.0}",
        1,
    );
    for (text, member) in [
        (&top, "\"maximized\""),
        (&nested, "\"open\""),
        (&version, version_member.split(':').next().unwrap()),
        (&preferred, "\"width_rem\""),
    ] {
        assert_ne!(text, fixture);
        let excerpt = malformed(text);
        assert!(excerpt.contains(member), "{member}: {excerpt:?}");
        assert!(
            text.contains(&excerpt),
            "{excerpt:?} is a piece of the text"
        );
        assert!(
            !excerpt.ends_with("}}"),
            "the excerpt stops at the place: {excerpt:?}"
        );
    }
}

#[test]
fn probe_check_9_an_unknown_member_is_refused_at_every_level() {
    let fixture = layout_text_v2().text;
    let top = fixture.replacen("\"maximized\":true,", "\"maximized\":true,\"zoom\":2,", 1);
    let region = fixture.replacen("{\"open\":false,", "{\"open\":false,\"pinned\":true,", 1);
    let regions = fixture.replacen("\"regions\":{", "\"regions\":{\"top\":null,", 1);
    let bounds = fixture.replacen("{\"x\":-8.0,", "{\"x\":-8.0,\"z\":0.0,", 1);
    for (text, member) in [
        (&top, "\"zoom\""),
        (&region, "\"pinned\""),
        (&regions, "\"top\""),
        (&bounds, "\"z\""),
    ] {
        assert_ne!(text, fixture);
        let excerpt = malformed(text);
        assert!(excerpt.contains(member), "{member}: {excerpt:?}");
    }
}

#[test]
fn a_missing_member_or_a_wrong_shape_is_malformed() {
    let fixture = layout_text_v2().text;
    for broken in [
        // `active_panel` is written even when it is null.
        fixture.replacen(",\"active_panel\":null}", "}", 1),
        fixture.replacen("\"maximized\":true,", "", 1),
        fixture.replacen("{\"width_rem\":16.5}", "{\"width_rem\":\"16.5\"}", 1),
        fixture.replacen(
            "{\"width_rem\":16.5}",
            "{\"width_rem\":16.5,\"height_rem\":7.0}",
            1,
        ),
        fixture.replacen("\"flexible\"", "\"fixed\"", 1),
        fixture.replacen("\"maximized\":true", "\"maximized\":1", 1),
        fixture.replacen("\"x\":-8.0", "\"x\":null", 1),
        // Package UXR-WORK: `places` is written also when empty; a region is one of the five.
        fixture.replacen(",\"places\":[", ",\"moved\":[", 1),
        // `region` is a wire field name, so not a JSON key of a literal here.
        fixture.replacen(
            &format!("\"{}\":\"right\"", "region"),
            &format!("\"{}\":\"top\"", "region"),
            1,
        ),
        fixture.replacen("{\"panel\":\"개요\",", "{", 1),
        format!("{fixture} {{}}"),
        fixture[..fixture.len() - 1].to_owned(),
        "[]".to_owned(),
        String::new(),
        "{".to_owned(),
    ] {
        assert!(
            matches!(
                layout_from_text(&broken),
                Err(LayoutTextError::Malformed { .. })
            ),
            "{broken}"
        );
    }
}

#[test]
fn another_version_is_named_with_its_text_before_any_other_member_is_read() {
    // One text per line of the data file (the order test says why it is a file).
    let texts: Vec<&str> = include_str!("layout_text/other_versions.jsonl")
        .lines()
        .collect();
    // Version 1, the shape before package UXR-WORK, is another version: not read.
    let found = ["1", "1", "\"2\"", "2.0", "null"];
    assert_eq!(texts.len(), found.len());
    for (text, found) in texts.into_iter().zip(found) {
        assert_eq!(
            layout_from_text(text),
            Err(LayoutTextError::Version {
                found: found.into()
            }),
            "{text}"
        );
    }
    // Without a version the text is malformed, not of another version.
    assert!(matches!(
        layout_from_text("{\"maximized\":true}"),
        Err(LayoutTextError::Malformed { .. })
    ));
}

#[test]
fn the_excerpt_is_at_most_the_bound_of_the_failing_line_and_ends_at_the_place() {
    let fixture = layout_text_v2().text;
    // One long line: the unknown member is at the end, far past the bound.
    let long = format!("{}{}", &fixture[..fixture.len() - 1], ",\"extra\":1}");
    let excerpt = malformed(&long);
    assert_eq!(excerpt.chars().count(), LAYOUT_TEXT_EXCERPT_MAX);
    assert!(excerpt.ends_with("\"extra\""), "{excerpt:?}");
    // Several lines: only the failing line, without its CR, counted in scalars.
    let lines = "{\r\n\"maximized\":true,\r\n\"창\":tru\r\n}";
    let excerpt = malformed(lines);
    assert!(excerpt.starts_with("\"창\":tr"), "{excerpt:?}");
    assert!(!excerpt.contains(['\r', '\n']), "{excerpt:?}");
    assert!(!excerpt.contains("maximized"), "{excerpt:?}");
}

#[test]
fn a_decoded_but_invalid_value_is_refused_by_prepare_with_the_decoded_state() {
    let fixture = layout_text_v2();
    let narrow = fixture
        .text
        .replacen("\"width\":1440.0", "\"width\":100.0", 1);
    let decoded = layout_from_text(&narrow).unwrap();
    assert_eq!(decoded.normal_bounds.width, 100.);
    let prepared = PreparedLayout::prepare(Some(decoded.clone()), &[DISPLAY]).unwrap();
    let rejected = prepared.rejected.unwrap();
    assert_eq!(rejected.original, decoded);
    assert_eq!(rejected.reason, StateError::WindowBounds);
}

#[test]
fn a_number_that_is_not_finite_is_written_as_null_and_does_not_read_back() {
    let mut state = layout_text_v2().state;
    state.normal_bounds.x = f32::NAN;
    let text = layout_to_text(&state);
    assert!(text.contains("\"x\":null"), "{text}");
    assert!(matches!(
        layout_from_text(&text),
        Err(LayoutTextError::Malformed { .. })
    ));
}

#[test]
fn the_layout_text_errors_have_their_own_messages() {
    for lang in [UiLanguage::English, UiLanguage::Korean] {
        let malformed = LayoutTextError::Malformed {
            excerpt: "\"zoom\"".into(),
        }
        .text_in(lang);
        let version = LayoutTextError::Version { found: "2".into() }.text_in(lang);
        assert_ne!(malformed, version);
        assert!(malformed.contains("\"zoom\""), "{malformed}");
        assert!(version.contains('2'), "{version}");
    }
}

// --- values and errors --------------------------------------------------------------------

#[test]
fn a_finder_id_is_any_text_that_is_not_blank() {
    for blank in ["", " ", "\t\n", "\u{3000}"] {
        assert_eq!(FinderId::new(blank), None, "{blank:?}");
    }
    let id = FinderId::new(FILE_FINDER).unwrap();
    assert_eq!(id.as_str(), FILE_FINDER);
    assert_eq!(id.to_string(), FILE_FINDER);
    assert_ne!(FinderId::new("a"), FinderId::new("A"));
}

#[test]
fn the_contract_48_values_are_plain_values() {
    let item = FinderItem {
        id: "tests/boot.hbt".into(),
        label: one_line("boot.hbt"),
        detail: Some(one_line("tests")),
    };
    assert_eq!(item.clone(), item);
    let id = FinderId::new(FILE_FINDER).unwrap();
    let overlays = [
        ShellOverlay::Finder { id: id.clone() },
        ShellOverlay::CloseWindowConfirm,
        ShellOverlay::Prompt {
            id: "disk-changed".into(),
        },
    ];
    let distinct: HashSet<_> = overlays.iter().map(|o| format!("{o:?}")).collect();
    assert_eq!(distinct.len(), 3);
    let events = [
        WindowEvent::CloseRequested,
        WindowEvent::CloseConfirmed,
        WindowEvent::CloseCancelled {
            reason: CloseCancel::Answered,
        },
        WindowEvent::CloseCancelled {
            reason: CloseCancel::SaveFailed {
                tab: tab_id("doc-1"),
            },
        },
        WindowEvent::CloseCancelled {
            reason: CloseCancel::Edited {
                tab: tab_id("doc-1"),
            },
        },
    ];
    for (i, a) in events.iter().enumerate() {
        for (j, b) in events.iter().enumerate() {
            assert_eq!(i == j, a == b);
        }
    }
    assert_ne!(
        FinderEvent::Confirmed {
            finder: id.clone(),
            item: "a".into()
        },
        FinderEvent::Dismissed { finder: id }
    );
    assert_eq!(
        PromptEvent::Answered {
            id: "q".into(),
            choice: 2
        },
        PromptEvent::Answered {
            id: "q".into(),
            choice: 2
        }
    );
}

#[test]
fn every_new_shell_error_has_its_own_message() {
    // The stage marker is left out: package S2-G4 removes it (`finder`, `window`, `prompt`
    // see it).
    let errors = [
        ShellError::OverlayOpen,
        ShellError::UnknownCommand("doc.reload".into()),
        ShellError::Unavailable {
            id: "doc.reload".into(),
            reason: one_line("읽을 파일 없음"),
        },
        ShellError::ClosePending,
        ShellError::FinderNotShown(FinderId::new(FILE_FINDER).unwrap()),
    ];
    for lang in [UiLanguage::English, UiLanguage::Korean] {
        let texts = errors.clone().map(|error| error.text_in(lang));
        let distinct: HashSet<_> = texts.iter().collect();
        assert_eq!(distinct.len(), texts.len(), "{texts:?}");
        assert!(texts[4].contains(FILE_FINDER), "{}", texts[4]);
    }
    let korean = errors.map(|error| error.text_in(UiLanguage::Korean));
    // `OverlayOpen` no longer names only the unsaved-changes confirmation.
    assert!(!korean[0].contains("닫기 확인"), "{}", korean[0]);
    assert!(
        !TabError::OverlayOpen
            .text_in(UiLanguage::Korean)
            .contains("팔레트")
    );
}

// --- the two keys that run a registrant's command ------------------------------------------

/// A shell with the registrant's commands `FILE_FINDER` and `SETTINGS_OPEN`, each counting its
/// runs; `available` decides their checks.
fn with_commands(
    cx: &mut TestAppContext,
    available: bool,
) -> (ShellHarness, Rc<Cell<usize>>, Rc<Cell<usize>>) {
    let finder_runs = Rc::new(Cell::new(0));
    let settings_runs = Rc::new(Cell::new(0));
    let (f, s) = (finder_runs.clone(), settings_runs.clone());
    let h = ShellHarness::new(cx, None, move |registry, _| {
        let check = move |_: &CommandContext, _: &App| {
            if available {
                Availability::Available
            } else {
                Availability::Unavailable(one_line("열린 폴더 없음"))
            }
        };
        registry
            .add_command(
                Command::new(FILE_FINDER, "파일: 파일 찾기", move |_, _, _| {
                    f.set(f.get() + 1)
                })
                .available_when(check),
            )
            .unwrap();
        registry
            .add_command(
                Command::new(SETTINGS_OPEN, "설정: 설정 열기", move |_, _, _| {
                    s.set(s.get() + 1)
                })
                .available_when(check),
            )
            .unwrap();
    });
    (h, finder_runs, settings_runs)
}

#[gpui::test]
fn ctrl_p_and_ctrl_comma_run_the_registrants_commands(cx: &mut TestAppContext) {
    let (mut h, finder, settings) = with_commands(cx, true);
    assert!(!h.key("ctrl-p"));
    assert_eq!((finder.get(), settings.get()), (1, 0));
    assert!(!h.key("ctrl-,"));
    assert_eq!((finder.get(), settings.get()), (1, 1));
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
}

#[gpui::test]
fn the_keys_run_nothing_while_their_command_cannot_run(cx: &mut TestAppContext) {
    let (mut h, finder, settings) = with_commands(cx, false);
    assert!(!h.key("ctrl-p"));
    assert!(!h.key("ctrl-,"));
    assert_eq!((finder.get(), settings.get()), (0, 0));
}

#[gpui::test]
fn the_keys_do_nothing_while_the_palette_is_shown(cx: &mut TestAppContext) {
    let (mut h, finder, settings) = with_commands(cx, true);
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    h.key("ctrl-p");
    h.key("ctrl-,");
    assert_eq!((finder.get(), settings.get()), (0, 0));
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Palette)
    );
}

// --- notices --------------------------------------------------------------------------------

#[gpui::test]
fn a_refused_query_of_the_palette_is_a_notice(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let notices = h.record::<Shell, ShellNotice>(&shell);
    h.update(|shell, window, cx| shell.toggle_palette(window, cx))
        .unwrap();
    h.draw();
    let picker = h.read(|shell, _| shell.palette()).unwrap();
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "줄\n바꿈", window, cx)
        })
    });
    h.draw();
    assert_eq!(
        notices.take(),
        [ShellNotice::QueryRejected(InputError::Multiline)]
    );
    // The palette stays, with its query unchanged.
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Palette)
    );
    assert_eq!(h.cx.update(|_, cx| input.read(cx).value().to_owned()), "");
}

// --- the two reports outside a pending close -----------------------------------------------

#[gpui::test]
fn the_reports_change_nothing_outside_a_pending_close(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-a", "가.hbt", true);
    let shell = h.shell.clone();
    let tabs = h.record::<Shell, TabEvent>(&shell);
    let windows = h.record::<Shell, WindowEvent>(&shell);
    assert_eq!(
        h.update(|shell, _, cx| shell.report_saved(&doc.id, cx)),
        Ok(())
    );
    assert_eq!(
        h.update(|shell, _, cx| shell.report_save_failed(&doc.id, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(tabs.take(), []);
    assert_eq!(windows.take(), []);
    assert!(h.read(|shell, _| shell.tabs()[0].dirty));
    let unknown = tab_id("doc-unknown");
    assert_eq!(
        h.update(|shell, _, cx| shell.report_saved(&unknown, cx)),
        Err(TabError::UnknownTab(unknown.clone()))
    );
    assert_eq!(
        h.update(|shell, _, cx| shell.report_save_failed(&unknown, cx)),
        Err(TabError::UnknownTab(unknown))
    );
}

// --- probe of plan 9, check 8 ---------------------------------------------------------------

/// A view with nothing in it.
struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// What the probe's callback reports: a close was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Asked(usize);

/// An entity the callback updates, as the shell's callback will update the shell.
struct Owner {
    asked: usize,
}

impl EventEmitter<Asked> for Owner {}

#[gpui::test]
fn probe_check_8_the_should_close_callback_answers_no_and_the_app_closes_the_window_later(
    cx: &mut TestAppContext,
) {
    let window: AnyWindowHandle = cx.add_window(|_, _| Blank).into();
    let id = window.window_id();
    let mut visual = VisualTestContext::from_window(window, cx);
    let owner = visual.update(|_, cx| cx.new(|_| Owner { asked: 0 }));
    let events = Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = events.clone();
    let _subscription = visual.update(|_, cx| {
        cx.subscribe(&owner, move |_, event: &Asked, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    let callback_owner = owner.clone();
    visual.update(|window, cx| {
        window.on_window_should_close(cx, move |_, cx| {
            callback_owner.update(cx, |owner, cx| {
                owner.asked += 1;
                cx.emit(Asked(owner.asked));
            });
            false
        })
    });
    // The close button or the system asks: the callback answers no and the window stays.
    assert!(!visual.simulate_close());
    visual.run_until_parked();
    assert!(cx.windows().iter().any(|w| w.window_id() == id));
    assert_eq!(*events.borrow(), [Asked(1)]);
    // A second request asks the same callback again.
    assert!(!visual.simulate_close());
    visual.run_until_parked();
    assert_eq!(*events.borrow(), [Asked(1), Asked(2)]);
    assert!(cx.windows().iter().any(|w| w.window_id() == id));
    // Later the app closes the window itself, without asking the callback.
    visual.update(|window, _| window.remove_window());
    visual.run_until_parked();
    assert!(!cx.windows().iter().any(|w| w.window_id() == id));
    assert_eq!(events.borrow().len(), 2);
}
