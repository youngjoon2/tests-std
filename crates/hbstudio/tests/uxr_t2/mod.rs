//! Package UXR-T2 in the app: the bench page's [Add device…] (`ux.md` 2.3 「있는 벤치에 더하기」),
//! why this PC's permits could not be read (review UXR-W3I F1), and the focus of the review that
//! the palette opens. No engine, no device and no agent is started.
//!
//! - `revoke`: the places a permit's revoke can start from (review UXR-W3I F2).

mod revoke;

use std::{fs, path::PathBuf, sync::Arc};

use gpui::{Entity, TestAppContext};
use hbs_shell::ShellOverlay;
use hbs_station::{EngineEnd, SessionEnd, SessionState, Station};
use hbs_view_bench::{BenchEditor, BenchEditorEvent, BenchPageChoice, PermitListEvent, SetupMode};
use hbs_workspace::{NavTarget, PackPlaceInputs, Target};
use hbstudio::{EnginePlace, NextAction};

use crate::scenario::{self as editor, run_title};
use crate::support::{AppHarness, ScratchApp};

/// The overlay's dialog, prompt or finder id, or what else it shows.
fn overlay(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| match shell.read(cx).overlay() {
        Some(ShellOverlay::Dialog { id }) => Some(format!("dialog {}", id.as_str())),
        Some(ShellOverlay::Prompt { id }) => Some(format!("prompt {}", id.as_str())),
        Some(ShellOverlay::Finder { id }) => Some(format!("finder {}", id.as_str())),
        Some(_) => Some("other".into()),
        None => None,
    })
}

fn bounds(h: &mut AppHarness, selector: &'static str) -> Option<gpui::Bounds<gpui::Pixels>> {
    let mut main = h.main_window();
    main.draw();
    main.cx.debug_bounds(selector)
}

fn click(h: &mut AppHarness, selector: &'static str) {
    let place = bounds(h, selector).unwrap_or_else(|| panic!("missing {selector}"));
    let mut main = h.main_window();
    main.cx
        .simulate_click(place.center(), gpui::Modifiers::none());
    drop(main);
    h.settle();
}

/// The bench page that the active tab shows.
fn page(h: &AppHarness) -> Entity<BenchEditor> {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        let shell = shell.read(cx);
        let tab = shell.active_tab().unwrap();
        let view = shell.subview_body_for_test(&tab).unwrap();
        view.downcast::<BenchEditor>().ok().unwrap()
    })
}

/// The page's reason and next choice in Korean; `None` while a device can be added.
fn refused(
    h: &AppHarness,
    page: &Entity<BenchEditor>,
) -> Option<(String, Option<BenchPageChoice>)> {
    h.read(|_, cx| {
        let state = page.read(cx).add_device().expect("the page was told");
        let refusal = state.as_ref().err()?;
        Some((refusal.why.korean.clone(), refusal.next))
    })
}

/// Publishes the station's snapshot changed by `change`.
fn publish(
    h: &mut AppHarness,
    station: &Entity<Station>,
    change: impl FnOnce(&mut hbs_station::StationSnapshot),
) {
    station.update(&mut h.cx, |s, cx| {
        let mut snapshot = (*s.snapshot()).clone();
        change(&mut snapshot);
        hbs_station::fixtures::publish(s, snapshot, cx);
    });
    h.settle();
}

/// `ux.md` 2.3 「있는 벤치에 더하기」 from the bench page. Nothing chosen: [장비 더하기…] is off with
/// the command's reason and the button beside it opens the bench finder, choosing nothing; with
/// the bench chosen and no DUT profile it opens the DUT finder. The page of the chosen bench opens
/// the wizard's add branch over the chosen files. Once the status bar's choice is another bench,
/// the page's button is off, says which bench is chosen and opens nothing, not even for a press
/// already on its way. A connected bench turns it off without a next action. No file and no
/// choice changes. Catches a page that adds to another bench than its own, an off button without
/// its next action, a next action that chooses, and a page not told of a change.
#[gpui::test]
fn the_bench_pages_add_device_adds_to_the_chosen_bench_only(cx: &mut TestAppContext) {
    const DUT: &[u8] =
        include_bytes!("../../../../fixtures/s16/bench_wizard/add/before/board.dut.toml");
    const BENCH: &[u8] =
        include_bytes!("../../../../fixtures/s16/bench_wizard/add/before/desk.bench.toml");
    const ADD: &str = "bench-page-add-device-label";
    const CHOOSE: &str = "bench-page-choose-label";
    let scratch = ScratchApp::new("uxr-t2-add");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write(
        &scratch.project_path("hbstudio.toml"),
        b"schema = 1\n\n[type]\nsupply = 1\n",
    );
    let [dut, desk, other]: [PathBuf; 3] = [
        ("board.dut.toml", DUT),
        ("desk.bench.toml", BENCH),
        ("other.bench.toml", BENCH),
    ]
    .map(|(name, bytes)| {
        let path = scratch.project_path(name);
        scratch.write(&path, bytes);
        path
    });
    let inputs = scratch
        .inputs()
        .with_pack_places(PackPlaceInputs::new(Arc::from(
            hbs_workspace::fixtures::product_place().as_path(),
        )));
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    h.update(|a, cx| a.open_document(&desk, NavTarget::Start, cx));
    h.settle();
    let page = page(&h);
    let context = h.read(|a, _| a.models().context().clone());
    let choose = |h: &mut AppHarness, dut: Option<&PathBuf>, bench: Option<&PathBuf>| {
        context.update(&mut h.cx, |c, cx| {
            c.set(
                dut.map(|p| Arc::from(p.as_path())),
                bench.map(|p| Arc::from(p.as_path())),
                Some(Target::Bench),
                cx,
            )
        });
        h.settle();
    };
    let chosen = |h: &AppHarness| {
        h.read(|_, cx| {
            let context = context.read(cx).snapshot();
            (
                context.dut.as_deref().map(|p| p.to_path_buf()),
                context.bench.as_deref().map(|p| p.to_path_buf()),
            )
        })
    };
    let unchosen = "벤치 파일과 DUT 프로필을 먼저 고르세요".to_owned();

    assert_eq!(
        refused(&h, &page),
        Some((unchosen.clone(), Some(BenchPageChoice::BenchFile)))
    );
    click(&mut h, ADD);
    assert_eq!(overlay(&h), None);
    let said = |h: &AppHarness| h.read(|_, cx| page.read(cx).message(cx).map(str::to_owned));
    assert_eq!(said(&h), Some(format!("쓸 수 없음({unchosen})")));
    click(&mut h, CHOOSE);
    assert_eq!(overlay(&h).as_deref(), Some("finder hbstudio.pick-bench"));
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(chosen(&h), (None, None), "the next action chooses nothing");

    choose(&mut h, None, Some(&desk));
    assert_eq!(
        refused(&h, &page),
        Some((unchosen, Some(BenchPageChoice::DutProfile)))
    );
    click(&mut h, CHOOSE);
    assert_eq!(
        overlay(&h),
        Some(format!("finder {}", hbstudio::COMMAND_PICK_DUT))
    );
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(chosen(&h), (None, Some(desk.clone())));

    choose(&mut h, Some(&dut), Some(&desk));
    assert_eq!(refused(&h, &page), None);
    assert!(
        said(&h).is_none_or(|text| !text.contains("고르세요")),
        "the old reason is gone: {:?}",
        said(&h)
    );
    assert_eq!(bounds(&mut h, CHOOSE), None);
    click(&mut h, ADD);
    assert_eq!(overlay(&h).as_deref(), Some("dialog hbstudio.setup"));
    let wizard = h.read(|a, _| a.setup_wizard().unwrap());
    assert_eq!(
        h.read(|_, cx| wizard.read(cx).mode().clone()),
        SetupMode::Add {
            dut: Arc::from(dut.as_path()),
            bench: Arc::from(desk.as_path()),
        }
    );
    wizard.update(&mut h.cx, |w, cx| w.request_close(cx));
    h.settle();
    assert_eq!(overlay(&h), None);

    // Another bench chosen: this page adds nothing to it.
    choose(&mut h, Some(&dut), Some(&other));
    assert_eq!(
        refused(&h, &page),
        Some((
            "고른 벤치가 아님 · 고른 벤치 other.bench.toml".to_owned(),
            Some(BenchPageChoice::BenchFile)
        ))
    );
    click(&mut h, ADD);
    page.update(&mut h.cx, |page, cx| {
        cx.emit(BenchEditorEvent::AddDevice(page.document()))
    });
    h.settle();
    assert_eq!(overlay(&h), None);
    assert!(h.read(|a, _| a.setup_wizard()).is_none());
    assert_eq!(
        newest(&h),
        Some((
            "쓸 수 없음(고른 벤치가 아님 · 고른 벤치 other.bench.toml)".to_owned(),
            Some(NextAction::PickBenchFile)
        ))
    );
    assert_eq!(chosen(&h), (Some(dut.clone()), Some(other.clone())));

    // A connected bench: off, and no choice turns it on.
    choose(&mut h, Some(&dut), Some(&desk));
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    publish(&mut h, &station, |s| s.bench.connection = Some(7));
    assert_eq!(
        refused(&h, &page),
        Some(("벤치 연결 또는 실행 중".to_owned(), None))
    );
    assert_eq!(bounds(&mut h, CHOOSE), None);
    publish(&mut h, &station, |s| s.bench.connection = None);
    assert_eq!(refused(&h, &page), None);

    assert_eq!(fs::read(&dut).unwrap(), DUT);
    assert_eq!(fs::read(&desk).unwrap(), BENCH);
    assert_eq!(fs::read(&other).unwrap(), BENCH);
    drop(h);
    scratch.finish();
}

/// The newest notice in Korean and its next action.
fn newest(h: &AppHarness) -> Option<(String, Option<NextAction>)> {
    h.read(|a, _| {
        let (notice, _) = a.notices().notices().last()?;
        let text = notice.text_in(hbs_ui::UiLanguage::Korean).to_string();
        Some((text, notice.action().cloned()))
    })
}

/// `ux.md` 2.3: `벤치: 장비 더하기…` refused by its key says why and offers the missing choice: the
/// bench file first, then the DUT profile; without an open folder the choice itself says why it
/// cannot be made. Catches the command's refusal without its next action, and a next action that
/// does nothing without a word.
#[gpui::test]
fn the_refused_add_command_offers_the_missing_choice(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-t2-next");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let shell = editor::shell(&h);
    let refuse = |h: &mut AppHarness| {
        let mut main = h.main_window();
        let error = main
            .update(|w, cx| {
                shell.update(cx, |s, cx| {
                    s.run_command("hbstudio.bench.add_device", w, cx)
                })
            })
            .unwrap_err();
        drop(main);
        shell.update(&mut h.cx, |_, cx| {
            cx.emit(hbs_shell::ShellNotice::KeyRefused {
                titles: ["Bench: Add device…".into(), "벤치: 장비 더하기…".into()],
                error,
            })
        });
        h.settle();
        newest(h).unwrap()
    };
    let words = "벤치: 장비 더하기…: 쓸 수 없음(벤치 파일과 DUT 프로필을 먼저 고르세요)";
    assert_eq!(
        refuse(&mut h),
        (words.to_owned(), Some(NextAction::PickBenchFile))
    );
    let context = h.read(|a, _| a.models().context().clone());
    let bench = scratch.project_path("desk.bench.toml");
    context.update(&mut h.cx, |c, cx| {
        c.set(None, Some(Arc::from(bench.as_path())), None, cx)
    });
    h.settle();
    assert_eq!(
        refuse(&mut h),
        (words.to_owned(), Some(NextAction::PickDutProfile))
    );
    // No folder is open: neither finder has a file to offer, and that is said.
    for action in [NextAction::PickBenchFile, NextAction::PickDutProfile] {
        h.update(|a, cx| a.next_action(&action, cx));
        h.settle();
        assert_eq!(overlay(&h), None, "{action:?}");
        let (text, _) = newest(&h).unwrap();
        assert!(
            text.ends_with("쓸 수 없음(열린 폴더 없음)"),
            "{action:?}: {text}"
        );
    }
    drop(h);
    scratch.finish();
}

/// Review UXR-W3I F1: the permit list that could not be read says why, when it opens and on
/// [새로 고침], for an engine session that ended before it was ready, one that is closing and one
/// whose control channel ended; no session is started while one is still ending. The reason
/// follows the session's end, and a read that waits says `세션 시작 중`. The header never says a
/// count and the list never says there is no permit. Catches a state that shows nothing, a
/// reason that stays after the session went on, and an unread list shown as an empty one.
#[gpui::test]
fn a_permit_list_that_was_not_read_says_why(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-t2-unread");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    // An engine place where no file is: a session for it ends before it is ready.
    let program = scratch.root().join("install").join("hbs.exe");
    let inputs = scratch
        .inputs()
        .with_engine(EnginePlace::new(program.clone()).unwrap());
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let open = |h: &mut AppHarness| {
        run_title(h, "벤치: 무인 실행 허가 목록");
        h.settle();
        assert_eq!(overlay(h).as_deref(), Some("dialog hbstudio.permits"));
    };
    let close = |h: &mut AppHarness| {
        let list = h.read(|a, _| a.permit_list().unwrap());
        list.update(&mut h.cx, |_, cx| cx.emit(PermitListEvent::Close));
        h.settle();
        assert_eq!(overlay(h), None);
    };
    /// The header, the reason line and whether the list says it holds none.
    fn shown(h: &AppHarness) -> (String, Option<String>, bool) {
        h.read(|a, cx| {
            let list = a.permit_list().unwrap();
            let list = list.read(cx);
            (
                list.header().to_owned(),
                list.unread().map(str::to_owned),
                list.says_none(),
            )
        })
    }
    let unread = |why: &str| {
        (
            "이 PC의 무인 실행 허가 · 알 수 없음".to_owned(),
            Some(format!("쓸 수 없음({why})")),
            false,
        )
    };
    // Waits for the session the list asked for, then says that it ended before it was ready.
    let missing = format!("엔진 세션이 끝남: 엔진 파일이 없음: {}", program.display());
    open(&mut h);
    assert_eq!(shown(&h), unread(&missing));
    let refresh = |h: &mut AppHarness| {
        let list = h.read(|a, _| a.permit_list().unwrap());
        list.update(&mut h.cx, |list, cx| list.press_refresh(cx));
    };
    refresh(&mut h);
    assert_eq!(
        shown(&h),
        (
            "이 PC의 무인 실행 허가 · 세션 시작 중".to_owned(),
            None,
            false
        )
    );
    h.settle();
    assert_eq!(shown(&h), unread(&missing));
    close(&mut h);

    // A session still ending is neither waited for nor replaced.
    let transport = EngineEnd::Unknown;
    let lost = format!(
        "제어 통로 끝남: {}",
        transport.detail_in(hbs_schema::language::Language::Korean)
    );
    for (state, why) in [
        (SessionState::Ending, "엔진 세션 닫는 중"),
        (SessionState::ControlEnded(transport), lost.as_str()),
    ] {
        publish(&mut h, &station, |s| s.session = state.clone());
        open(&mut h);
        assert_eq!(shown(&h), unread(why), "{state:?}");
        refresh(&mut h);
        h.settle();
        assert_eq!(shown(&h), unread(why), "{state:?} refreshed");
        assert_eq!(
            h.read(|_, cx| station.read(cx).snapshot().session.clone()),
            state
        );
        publish(&mut h, &station, |s| {
            s.session = SessionState::Ended(SessionEnd::Closed)
        });
        assert_eq!(shown(&h), unread("엔진 세션이 끝남: 닫힘"), "{state:?}");
        close(&mut h);
    }
    // A list that waited for a session which then closes says so too.
    publish(&mut h, &station, |s| s.session = SessionState::Starting);
    open(&mut h);
    assert_eq!(shown(&h).0, "이 PC의 무인 실행 허가 · 세션 시작 중");
    publish(&mut h, &station, |s| s.session = SessionState::Ending);
    assert_eq!(shown(&h), unread("엔진 세션 닫는 중"));
    drop(h);
    scratch.finish();
}

/// The review opened from the palette hears its keys at once: [모두 거절]'s key asks its question,
/// and opening it answers nothing. It takes no focus while another overlay is on screen, and a
/// review whose tab is not the shown one takes none when its proposals change. Catches a review
/// that opens with the focus in the area around it, one that steals the focus of an overlay or of
/// the document in front, and an opening that accepts or rejects.
#[gpui::test]
fn the_review_opened_from_the_palette_hears_its_keys(cx: &mut TestAppContext) {
    const OPEN: &str = "Review: Open changes";
    let (scratch, mut h) = crate::uix::boot(cx, "uxr-t2-review");
    let shell = editor::shell(&h);
    let hears = |h: &mut AppHarness| {
        let mut main = h.main_window();
        main.draw();
        main.update(|w, cx| w.is_action_available(&hbs_view_review::RejectAll, cx))
    };
    // Nothing proposed yet: the panel itself has the focus.
    assert!(!hears(&mut h));
    run_title(&mut h, OPEN);
    h.settle();
    assert!(hears(&mut h));
    let document = h.read(|a, cx| {
        let id = a.models().documents().read(cx).ids()[0];
        a.tab_of(id).unwrap()
    });
    let to_document = |h: &mut AppHarness| {
        let mut main = h.main_window();
        main.update(|w, cx| shell.update(cx, |s, cx| s.activate_tab(&document, w, cx)))
            .unwrap();
        drop(main);
        h.settle();
    };
    to_document(&mut h);
    assert!(!hears(&mut h));
    h.cx.update(|cx| crate::uix::simulation::conversation(&h.assembly, scratch.project_root(), cx))
        .unwrap();
    h.settle();
    assert!(!hears(&mut h), "a review not shown takes no focus");
    let rows = |h: &AppHarness| h.read(|a, cx| a.models().assist().read(cx).review().rows.len());
    assert_eq!(rows(&h), 1);

    // Another overlay on screen: refused, and its focus stays.
    let mut main = h.main_window();
    main.update(|w, cx| shell.update(cx, |s, cx| s.toggle_palette(w, cx)))
        .unwrap();
    drop(main);
    h.settle();
    h.main_window().draw();
    let focused = h.main_window().update(|w, cx| w.focused(cx));
    assert!(focused.is_some());
    let _refused = h
        .main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("hbstudio.panel.review", w, cx)));
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some("other"), "the palette stays");
    assert!(!hears(&mut h));
    assert_eq!(h.main_window().update(|w, cx| w.focused(cx)), focused);
    editor::press(&mut h, "escape");
    h.settle();

    run_title(&mut h, OPEN);
    h.settle();
    assert!(hears(&mut h));
    assert_eq!(
        (rows(&h), overlay(&h)),
        (1, None),
        "opening answers nothing"
    );
    editor::press(&mut h, "shift-alt-z");
    h.settle();
    assert!(
        overlay(&h).is_some_and(|id| id.starts_with("prompt hbstudio.review.reject_all.")),
        "{:?}",
        overlay(&h)
    );
    editor::press(&mut h, "escape");
    h.settle();
    assert_eq!(rows(&h), 1);
    assert!(hears(&mut h), "the question gives the focus back");
    drop(h);
    scratch.finish();
}
