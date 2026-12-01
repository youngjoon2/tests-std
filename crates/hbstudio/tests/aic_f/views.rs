//! Fix round 2, H1 and H2 (acceptance 2): `get_record` is the record of the history as the results
//! view shows it (its verdict words, its evidence rows, its end states' words) with the test ids
//! the CSV export names; `list_packs` is the pack manager's list, its state words and its
//! registry problems' words. The engine is the installed one with the simulator twin.
use super::{facts, hand, hand_raw, json_text, settled};
use crate::aic_p::{LIMITS, Setup, operated_as, operated_with};
use gpui::TestAppContext;
use hbs_assist::operate::Outcome;

fn supervised(name: &str) -> bool {
    hbs_testkit::supervise(name, LIMITS) == hbs_testkit::Role::Supervisor
}

/// The example's boot test with an id (`boot_check`) runs in the simulation; `get_record` of its
/// record gives the test as the results view shows that record: the view's verdict word (the
/// row of the test the view draws), the evidence rows the view draws under its lines (the view's
/// own `tests_evidence_in`, in both languages), the id the CSV export names, and each channel's
/// end state with the view's word. Catches a verdict word or an evidence row that is not the
/// view's, evidence in one language, an id that is not the export's, and an end state left out.
#[gpui::test]
async fn a_record_is_the_results_views(cx: &mut TestAppContext) {
    if supervised("aic_f::views::a_record_is_the_results_views") {
        return;
    }
    let example = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/s2/example/tests/s1_boot.hbt"),
    )
    .unwrap();
    let boot = example.replace(
        "test Power-on boot check\n",
        "test Power-on boot check\n  id boot_check\n",
    );
    assert_ne!(boot, example, "the id is in the test");
    let mut o = operated_as(
        cx,
        Setup {
            name: "aic-f-record",
            settings: b"language = 'ko'\n",
            script: None,
            extra: &[("s1_boot.hbt", boot.as_bytes())],
            trust: None,
            open: true,
            packs: true,
        },
    )
    .await;
    o.send(&hand("c-start-boot", &[]));
    let outcome = settled(&mut o, 1, true).await;
    assert!(
        matches!(outcome, Some(Outcome::Performed { .. })),
        "{outcome:?}"
    );
    let runs = o.h.read(|a, _| a.models().runs().unwrap().clone());
    runs.condition::<hbs_runs::RunsEvent>(&o.h.cx, |r, _| {
        let s = r.snapshot();
        s.current.as_ref().is_some_and(|run| {
            run.phase == hbs_runs::Phase::Ended
                && run
                    .outcome
                    .as_ref()
                    .is_some_and(|outcome| outcome.results.is_ok())
        }) && matches!(&s.history, hbs_runs::HistoryState::Ready(entries) if !entries.is_empty())
    })
    .await;
    o.h.settle();
    let (id, record) = o.h.read(|a, cx| {
        let s = a.models().runs().unwrap().read(cx).snapshot();
        let run = s.current.clone().unwrap();
        let folder = run.folder.clone().unwrap();
        let results = run.outcome.as_ref().unwrap().results.clone().unwrap();
        (
            folder.file_name().unwrap().to_str().unwrap().to_owned(),
            results,
        )
    });
    // The results view shows this record (the run's own): its test row's word.
    let (word, channels) = o.h.read(|a, cx| {
        let shown = a
            .results_view()
            .unwrap()
            .read(cx)
            .frame()
            .shown
            .expect("the shown record");
        let test = &record.result().tests[0];
        let row = shown
            .rows
            .iter()
            .find(|row| row.step == test.step)
            .expect("the view's row of the test")
            .word
            .to_string();
        (row, shown.channels.clone())
    });
    let test = &record.result().tests[0];
    let [en_evidence, ko_evidence] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
        .map(|lang| hbs_view_results::tests_evidence_in(lang, &record));
    assert!(!ko_evidence[0].is_empty(), "the view draws evidence rows");
    let evidence: Vec<String> = en_evidence[0]
        .iter()
        .zip(&ko_evidence[0])
        .map(|(en, ko)| {
            hand_raw(
                "f-evidence",
                &[("EN", &json_text(en)), ("KO", &json_text(ko))],
            )
        })
        .collect();
    let en_word = hbs_runs::verdict_text_in(hbs_schema::language::Language::English, test.verdict);
    let expected = hand_raw(
        "f-record-test",
        &[
            ("SPELLING", test.verdict.kind().as_str()),
            ("EN", &json_text(&en_word)),
            ("KO", &json_text(&word)),
            ("EVIDENCE", &format!("[{}]", evidence.join(","))),
        ],
    );
    let csv = record.export(hbs_runs::ExportFormat::Csv).unwrap();
    assert!(csv.contains("boot_check"), "the export names the id");
    o.send(&hand("c-record", &[("ID", &id)]));
    let outcome = settled(&mut o, 2, false).await.unwrap();
    let shown = facts(&outcome);
    assert!(shown.contains(&expected), "{shown}\n{expected}");
    for channel in channels.iter() {
        let [en, ko] = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
            .map(|lang| hbs_view_results::end_state_text_in(lang, channel.state));
        let end = hand_raw(
            "f-end-state",
            &[
                ("ROLE", &json_text(&channel.role)),
                ("CHANNEL", &json_text(&channel.channel)),
                ("SPELLING", channel.state.as_str()),
                ("EN", &json_text(en)),
                ("KO", &json_text(ko)),
            ],
        );
        assert!(shown.contains(&end), "{shown}\n{end}");
    }
    o.leave();
}

/// The words of a pack state of the pack manager's rows (`ux.md` 3), by its record spelling,
/// written by hand (review BB3-FN F16).
fn pack_state_words(spelling: &str) -> [&'static str; 2] {
    match spelling {
        "product" => ["Product location (verified)", "제품 자리(확인됨)"],
        "product_unverified" => ["Product location (unverified)", "제품 자리(미검증)"],
        "enabled" => ["Explicitly permitted", "명시 허용"],
        "not_enabled" => ["Not permitted", "허용 안 됨"],
        "changed" => ["Changed since approval", "허용 뒤 바뀜"],
        "development" => ["In development", "개발 중"],
        other => panic!("a pack state without words here: {other}"),
    }
}

/// `list_packs` is the pack manager's list: a pack row for each pack and place whose state words
/// are the ones the manager's row shows, and its registry problems with the manager's words: the
/// project pins a pack no place has (`nowhere = "=0.1.0"`), `nowhere · 고정한 판 =0.1.0 없음`.
/// The words are written by hand (review BB3-FN F16). Catches a state word or a problem text that
/// is not the manager's, a problem left out, and a pack at a place left out.
#[gpui::test]
async fn the_packs_are_the_pack_managers(cx: &mut TestAppContext) {
    if supervised("aic_f::views::the_packs_are_the_pack_managers") {
        return;
    }
    let pinned: &[u8] = b"schema = 1\n\n[pack]\nnowhere = \"=0.1.0\"\n";
    let mut o = operated_with(
        cx,
        "aic-f-packs",
        b"language = 'ko'\n",
        None,
        &[("hbstudio.toml", pinned)],
        None,
    )
    .await;
    super::command(&mut o, "hbstudio.panel.packs").unwrap();
    o.h.main_window().draw();
    o.h.settle();
    let (rows, packs) = o.h.read(|a, cx| {
        let panel = a.packs_panel().expect("the pack manager");
        let rows = hbs_view_packs::fixtures::rows(panel.read(cx));
        let state = a.models().registries().unwrap().read(cx).state();
        let hbs_workspace::RegistryState::Ready(ready) = &*state else {
            panic!("the registry is not ready");
        };
        let registry = &ready.snapshot().registry;
        let packs: Vec<_> = registry
            .packs()
            .iter()
            .flat_map(|p| {
                p.places.iter().map(move |place| {
                    (
                        p.id.as_str().to_owned(),
                        p.version.clone(),
                        place.as_str(),
                        p.state.as_str(),
                        pack_state_words(p.state.as_str()),
                    )
                })
            })
            .collect();
        (rows, packs)
    });
    let problems = [(
        "nowhere · 고정한 판 =0.1.0 없음",
        [
            "nowhere · Pinned version =0.1.0 is missing",
            "nowhere · 고정한 판 =0.1.0 없음",
        ],
    )];
    assert!(!packs.is_empty(), "the product packs are listed");
    o.send(&hand("c-packs", &[]));
    let outcome = settled(&mut o, 1, false).await.unwrap();
    let shown = facts(&outcome);
    for (id, version, place, spelling, [en, ko]) in &packs {
        // The manager's row of the pack at that place says that state word.
        assert!(
            rows.iter()
                .any(|r| r.starts_with(&format!("{id} {version} · ")) && r.contains(*ko)),
            "{rows:?}"
        );
        let expected = hand_raw(
            "f-pack",
            &[
                ("ID", &json_text(id)),
                ("VERSION", &json_text(version)),
                ("PLACE", place),
                ("SPELLING", spelling),
                ("EN", &json_text(en)),
                ("KO", &json_text(ko)),
            ],
        );
        assert!(shown.contains(&expected), "{shown}\n{expected}");
    }
    assert!(
        !shown.contains(&json_text(&o.scratch.root().display().to_string())),
        "{shown}"
    );
    for (local, [en, ko]) in &problems {
        assert!(rows.iter().any(|r| r.ends_with(local)), "{rows:?}");
        let expected = hand_raw(
            "f-evidence",
            &[("EN", &json_text(en)), ("KO", &json_text(ko))],
        );
        assert!(shown.contains(&expected), "{shown}");
    }
    o.finish();
}
