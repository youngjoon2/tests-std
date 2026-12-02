//! Acceptance 5 (judgment AIC-P fix round, request 1): a bench operation's card ends, and
//! answers, however the person's path ends the press: the files of `bench_connect` that cannot be
//! read, the person's cancel of the connection review, a `bench_close` the engine refuses, a
//! `bench_discover` whose engine session does not start; each with the words the person's notice
//! or the bench panel shows. And acceptance 4's cases of a connected bench: `bench_discover`,
//! `new_project` and `open_example` give their commands' reason. The engine is the replay peer
//! of a hand script of this folder; nothing opens a device.
use super::{hand, same_reason, script, settled};
use crate::aic_p::bench::{connect, overlay};
use crate::aic_p::runs::journal;
use crate::aic_p::{LIMITS, Operated, Setup, could_not_ko, lines, operated, operated_as};
use gpui::TestAppContext;
use hbs_assist::operate::Outcome;
use hbs_workspace::Target;
use std::fs;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// The status bar's notice line, in the window's language.
fn notice(o: &Operated) -> String {
    o.h.status()
        .message
        .map(|line| line.tooltip.to_string())
        .unwrap_or_default()
}

/// The DUT profile `board`, the bench `desk1` and the bench target chosen, as the status bar
/// chooses them, with no session.
fn choose_bench(o: &mut Operated) -> std::path::PathBuf {
    let bench = o.project.join("desk1.bench.toml");
    fs::write(&bench, b"schema = 1\nname = \"desk1\"\n").unwrap();
    let board = o.project.join("board.dut.toml");
    let context = o.h.read(|a, _| a.models().context().clone());
    context.update(&mut o.h.cx, |c, cx| {
        c.set(
            Some(board.as_path().into()),
            Some(bench.as_path().into()),
            Some(Target::Bench),
            cx,
        )
    });
    o.h.settle();
    bench
}

/// `bench_connect` of a bench file that cannot be read (gone from the disk after it was chosen):
/// the panel's [연결] reads the saved files and stops with the notice that says why; the card
/// does not perform, with the same words but for the file, which the notice names by its path
/// and the card by its path from the open project (contract 59, 7; review FU3 A-F1), and the
/// engine received nothing. Catches a card that waits forever for a connection that was never
/// asked, one that ends at once with `연결 안 됨` before the read ended, and the bench file's
/// absolute path in the card's words.
#[gpui::test]
async fn a_connect_whose_files_cannot_be_read_ends_with_the_notices_words(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::a_connect_whose_files_cannot_be_read_ends_with_the_notices_words")
    {
        return;
    }
    let engine = script("review.script");
    let mut o = operated(cx, "aic-f-unread", b"language = 'ko'\n", Some(&engine)).await;
    let bench = choose_bench(&mut o);
    fs::remove_file(&bench).unwrap();
    o.send(&hand("c-connect", &[("N", "2")]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    let reason = could_not_ko(&outcome);
    assert!(reason.starts_with("desk1.bench.toml · "), "{reason}");
    let shown = bench.display().to_string();
    assert_eq!(
        reason,
        notice(&o).replacen(&shown, "desk1.bench.toml", 1),
        "the notice's words"
    );
    assert!(!reason.contains(&shown), "{reason}");
    assert!(journal(&o.engine).is_empty(), "nothing went to the engine");
    o.finish();
}

/// `bench_connect` whose connection review the person cancels: the card performs while the
/// review is open (no waiting state of its own, judgment C3), the review is the panel's after the
/// engine's preflight, and the person's Escape ends the card `수행하지 못함(연결 검토 취소)` with no
/// connection sent. Catches a card ended before the review opened, a cancel told as `연결 안 됨`,
/// and a connection made without the person.
#[gpui::test]
async fn a_cancelled_connection_review_ends_the_connect(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::a_cancelled_connection_review_ends_the_connect") {
        return;
    }
    let engine = script("review.script");
    let mut o = operated(cx, "aic-f-review", b"language = 'ko'\n", Some(&engine)).await;
    choose_bench(&mut o);
    o.send(&hand("c-connect", &[("N", "2")]));
    o.until(1, |s| {
        matches!(s, hbs_assist::operate::CardState::AwaitingApproval)
    })
    .await;
    o.answer(1, hbs_assist::operate::CardAnswer::Allow);
    let station = o.h.read(|a, _| a.models().station().unwrap().clone());
    station
        .condition::<hbs_station::StationEvent>(&o.h.cx, |s, _| {
            s.snapshot().bench.preflight.is_some() && s.snapshot().bench.pending.is_none()
        })
        .await;
    o.h.settle();
    o.h.main_window().draw();
    assert!(
        matches!(
            o.card(1),
            Some(hbs_assist::operate::CardState::Performing(_))
        ),
        "{:?}",
        o.card(1)
    );
    let review =
        o.h.read(|a, cx| a.shell().unwrap().read(cx).overlay().is_some());
    assert!(review, "the connection review is open: {:?}", overlay(&o));
    crate::scenario::press(&mut o.h, "escape");
    o.h.settle();
    let (outcome, _) = o.ended(1).await;
    assert_eq!(could_not_ko(&outcome), "연결 검토 취소");
    let expected = lines(&engine, "> ");
    assert_eq!(journal(&o.engine).len(), expected.len(), "no connection");
    o.leave();
}

/// `bench_close` the engine refuses: the bench stays connected and the station's fault is the
/// card's reason, as the bench panel's detail line says it. Before it, on the connected bench,
/// `bench_discover`, `new_project` and `open_example` give their commands' reason (acceptance 4:
/// the welcome page's example has no palette command; it is judged by the same `welcome_busy` as
/// `hbstudio.project.new_project`). Catches a refused close answered as closed, a card that
/// waits for a close that will not come, and an operation judged by a judgment of its own.
#[gpui::test]
async fn a_refused_close_ends_with_the_stations_words(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::a_refused_close_ends_with_the_stations_words") {
        return;
    }
    let engine = script("close-refused.script");
    let mut o = operated(cx, "aic-f-close", b"language = 'ko'\n", Some(&engine)).await;
    connect(&mut o, false).await;
    let folder = o.scratch.root().display().to_string();
    same_reason(
        &mut o,
        1,
        &hand("s-discover", &[("N", "10")]),
        hbstudio::COMMAND_BENCH_DISCOVER,
    )
    .await;
    same_reason(
        &mut o,
        2,
        &hand("s-new-project", &[("N", "11"), ("FOLDER", &folder)]),
        "hbstudio.project.new_project",
    )
    .await;
    same_reason(
        &mut o,
        3,
        &hand("s-open-example", &[("N", "12"), ("FOLDER", &folder)]),
        "hbstudio.project.new_project",
    )
    .await;
    o.send(&hand("c-close", &[]));
    let outcome = settled(&mut o, 4, true).await.unwrap();
    let reason = could_not_ko(&outcome);
    let fault = o.h.read(|a, cx| {
        let s = a.models().station().unwrap().read(cx).snapshot();
        assert!(s.bench.connection.is_some(), "still connected");
        s.bench
            .error
            .as_ref()
            .map(|f| f.description_in(hbs_schema::language::Language::Korean))
    });
    assert_eq!(Some(reason), fault);
    o.leave();
}

/// Judgment J91 (the same shape as review FU3 lens A re-review R-F2): a `bench_close` the engine
/// refuses with its host's reason naming the bench file the connection sent (by its absolute
/// path) ends with that reason naming the file by its path from the open project, in both
/// languages; the bench panel's fault keeps the engine's words as written. Catches the engine's
/// reason given to the agent with the bench file's absolute path, and the person's words changed.
#[gpui::test]
async fn a_refused_close_names_the_engines_host_locations_by_their_places(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::a_refused_close_names_the_engines_host_locations_by_their_places")
    {
        return;
    }
    let engine = script("close-refused-placed.script");
    let mut o = operated(
        cx,
        "aic-f-close-placed",
        b"language = 'ko'\n",
        Some(&engine),
    )
    .await;
    connect(&mut o, false).await;
    o.send(&hand("c-close", &[]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    let Outcome::CouldNotPerform { reason, .. } = &outcome else {
        panic!("not refused: {outcome:?}");
    };
    assert_eq!(
        reason.ko,
        "코드 106 · 요청이 올바르지 않음 · 엔진 세부 원문 · bench_request_refused · 이유 · hbs: desk1.bench.toml: EXAMPLE 시스템 글"
    );
    assert_eq!(
        reason.en,
        "Code 106 · Invalid request · Engine detail · bench_request_refused · Reason · hbs: desk1.bench.toml: EXAMPLE system text"
    );
    let bench = o.project.join("desk1.bench.toml").display().to_string();
    let fault = o.h.read(|a, cx| {
        let s = a.models().station().unwrap().read(cx).snapshot();
        s.bench
            .error
            .as_ref()
            .map(|f| f.description_in(hbs_schema::language::Language::Korean))
    });
    assert_eq!(
        fault,
        Some(format!(
            "코드 106 · 요청이 올바르지 않음 · 엔진 세부 원문 · bench_request_refused · 이유 · hbs: {bench}: EXAMPLE 시스템 글"
        ))
    );
    o.leave();
}

/// `bench_discover` whose engine session does not start (the engine ends before it answers): the
/// discovery waits for the session it started, and its end is the notice `탐색의 엔진 세션이
/// 끝남`, the card's reason too. Catches a card ended at once with `결과 불명` while the session
/// starts, and one that waits forever.
#[gpui::test]
async fn a_discovery_whose_session_does_not_start_ends_with_the_notices_words(
    cx: &mut TestAppContext,
) {
    if supervised(
        "aic_f::bench::a_discovery_whose_session_does_not_start_ends_with_the_notices_words",
    ) {
        return;
    }
    let engine = script("no-session.script");
    let demo = |name: &str| {
        fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/s3/demo")
                .join(name),
        )
        .unwrap()
    };
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("hbstudio.toml", demo("hbstudio.toml")),
        (
            ".hbstudio/packs/demo/pack.toml",
            demo(".hbstudio/packs/demo/pack.toml"),
        ),
        (
            ".hbstudio/packs/demo/fan.driver.toml",
            demo(".hbstudio/packs/demo/fan.driver.toml"),
        ),
        (
            ".hbstudio/packs/demo/types/fan.type.toml",
            demo(".hbstudio/packs/demo/types/fan.type.toml"),
        ),
        (
            ".hbstudio/packs/demo/commands/fan.hbt",
            demo(".hbstudio/packs/demo/commands/fan.hbt"),
        ),
    ];
    let extra: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (*p, b.as_slice())).collect();
    let trust = demo("store/trust.json");
    let mut o = operated_as(
        cx,
        Setup {
            name: "aic-f-no-session",
            settings: b"language = 'ko'\n",
            script: Some(&engine),
            extra: &extra,
            trust: Some(&trust),
            open: true,
            packs: true,
        },
    )
    .await;
    o.send(&hand("c-discover", &[]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    assert!(
        matches!(outcome, Outcome::CouldNotPerform { .. }),
        "{outcome:?}"
    );
    assert_eq!(could_not_ko(&outcome), "탐색의 엔진 세션이 끝남");
    assert_eq!(could_not_ko(&outcome), notice(&o));
    o.leave();
}

/// Fix round 1, G5: `bench_preflight` runs the bench panel's [사전 점검] (its files read, a session
/// started, the preflight sent) and answers the rows the panel shows of that preflight whose icon
/// is a warning or an error: here the channel the engine answered failed, by its kind, the name it
/// points at and the panel's words of it; the confirmed channel, the device and the connection
/// are no problem. Catches a card that ends before the engine's answer, a problem of a row the
/// panel does not warn of, words that are not the panel's, and a preflight's problems of another
/// answer.
#[gpui::test]
async fn a_preflights_problems_are_the_panels_warned_rows(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::a_preflights_problems_are_the_panels_warned_rows") {
        return;
    }
    let engine = script("preflight.script");
    let mut o = operated(cx, "aic-f-preflight", b"language = 'ko'\n", Some(&engine)).await;
    choose_bench(&mut o);
    o.send(&hand("c-preflight", &[]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    let rows = o.h.read(|a, cx| {
        let s = a.models().station().unwrap().read(cx).snapshot();
        let report = s.bench.preflight.clone().expect("the panel's preflight");
        [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| hbs_view_bench::observed_rows(lang, &report))
    });
    let [en, ko] = rows;
    let warned: Vec<usize> = en
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            matches!(
                r.icon,
                hbs_ui::icons::Icon::Warning | hbs_ui::icons::Icon::Error
            )
        })
        .map(|(i, _)| i)
        .collect();
    assert_eq!(warned.len(), 1, "one warned row: {en:?}");
    let at = warned[0];
    let expected = super::hand_raw(
        "f-problems",
        &[
            ("EN", &super::json_text(&en[at].detail)),
            ("KO", &super::json_text(&ko[at].detail)),
        ],
    );
    assert_eq!(super::facts(&outcome), expected);
    assert_eq!(
        journal(&o.engine).len(),
        lines(&engine, "> ").len(),
        "the session's start and the preflight"
    );
    o.leave();
}

/// Package LB-G (ADR 0057): the panel's preflight reads this PC's local layer beside the bench
/// and sends it to the engine as `bench_local`, right after the bench file, by its path and the
/// digest of its bytes (by hand: `sha256` of the 27 bytes written here); and a local layer that
/// is there and cannot be read stops the press with its cause and sends nothing. Catches the
/// local layer left out (the engine then refuses the bench with `bench_local_mismatch`), sent
/// with another digest or in another place of the body, and an unreadable layer taken as
/// absent (the bench sent with its shared layer alone).
#[gpui::test]
async fn a_preflight_sends_the_local_layer_read_beside_the_bench(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::a_preflight_sends_the_local_layer_read_beside_the_bench") {
        return;
    }
    let engine = script("preflight.script");
    let mut o = operated(cx, "aic-f-local", b"language = 'ko'\n", Some(&engine)).await;
    let bench = choose_bench(&mut o);
    let local = bench.with_file_name("desk1.bench.local.toml");
    fs::write(&local, b"schema = 1\nbench = \"desk1\"\n").unwrap();
    o.send(&hand("c-preflight", &[]));
    settled(&mut o, 1, true).await.unwrap();
    let sent = journal(&o.engine);
    let method = hbs_station::ControlMethod::Inspect.as_str();
    let preflight = sent
        .iter()
        .find(|line| line.contains(method))
        .unwrap_or_else(|| panic!("no preflight: {sent:?}"));
    // The hand piece of the body: the end of `bench`, the local layer by its masked path and
    // its digest, the start of the profile chain (`lines.txt`, `j-bench-local`).
    let piece = super::hand_raw("j-bench-local", &[]);
    assert!(preflight.contains(&piece), "{preflight}");
    o.leave();
}

/// Package LB-G (ADR 0057): a local layer that is there and cannot be read (a folder at its
/// place) stops the panel's preflight before the engine: the card cannot perform, with the
/// notice's words that name the local layer, and nothing went to the engine. Catches an
/// unreadable layer taken as absent and the bench sent with its shared layer alone.
#[gpui::test]
async fn an_unreadable_local_layer_stops_the_preflight_before_the_engine(cx: &mut TestAppContext) {
    if supervised("aic_f::bench::an_unreadable_local_layer_stops_the_preflight_before_the_engine") {
        return;
    }
    let engine = script("review.script");
    let mut o = operated(cx, "aic-f-local-dir", b"language = 'ko'\n", Some(&engine)).await;
    let bench = choose_bench(&mut o);
    fs::create_dir(bench.with_file_name("desk1.bench.local.toml")).unwrap();
    o.send(&hand("c-preflight", &[]));
    let outcome = settled(&mut o, 1, true).await.unwrap();
    let reason = could_not_ko(&outcome);
    assert!(
        reason.starts_with("벤치 로컬 층 · desk1.bench.local.toml · "),
        "{reason}"
    );
    assert!(notice(&o).starts_with("벤치 로컬 층 · "), "{}", notice(&o));
    assert!(journal(&o.engine).is_empty(), "nothing went to the engine");
    o.finish();
}
