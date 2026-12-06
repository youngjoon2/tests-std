//! One test per function and value of contract row c2 that works now and keeps working
//! (`hbs_view_source.md` 9.2 to 9.9): the tables from the analysis to the widget, the marks
//! and menu rows, the diagnostics strip and its words, the outline rows, the notices of part 2,
//! the frame of a view without the analysis service, and `with_analysis`. Nothing here sees a
//! stage stub (S2-CG decisions 9) or a body of package S2-G9 (plan G-16). The tables' copy
//! and evidence tests are in `fixture/part2.rs`.

use std::path::Path;
use std::sync::Arc;

use crate::support::InKorean;
use crate::support::korean::{
    completion_menu_item, count_text, finding_mark, item_note, layer_name, layer_reason_text,
    outline_rows, pack_note_text, pack_state_word, quick_fix_menu_item, quick_fix_title,
    severity_label, stale_text, strip_items, unavailable_text, unsaved_inputs_text,
};
use gpui::{AppContext, Focusable, TestAppContext};
use hbs_catalog::PackState;
use hbs_schema::Severity;
use hbs_script::FixRefusal;
use hbs_text::Patch;
use hbs_ui::editor::{MarkStyle, MenuItem, TokenKind};
use hbs_view_source::fixtures::scenario::expected_token_table;
use hbs_view_source::{
    CompletionUnavailable, HELP_NOT_GIVEN, ITEM_PACK_UNKNOWN, NO_ANALYSIS, OUTLINE_NO_ANALYSIS,
    OutlineView, SEVERITY_LABELS, STRIP_PENDING, SourceNotice, SourceServices, SourceView,
    StripItem, StripKind, mark_style, offers_fix, token_kind,
};
use hbs_workspace::fixtures::{AnalysisExample, analysis_example};
use hbs_workspace::{
    AnalysisError, CHECK_LAYERS, CandidateKind, ChainError, CheckLayer, CompletionItem, Finding,
    FixState, Freshness, InputError, ItemPack, LayerReason, OutlineKind, PackNote,
    ProcedureProblem, ProfileProblem,
};

use crate::support::{ScenarioHarness, SourceHarness};

const CURRENT: [Freshness; 3] = [Freshness::Current; 3];

fn example() -> AnalysisExample {
    analysis_example()
}

fn item(text: &str, kind: StripKind) -> StripItem {
    StripItem {
        kind,
        text: text.to_owned().into(),
    }
}

/// Catches a table that leaves a colour kind out: the six kinds of `ux.md` 9 are each the
/// colour of some class.
#[test]
fn every_colour_kind_is_the_kind_of_some_class() {
    let mut image: Vec<TokenKind> = expected_token_table()
        .iter()
        .filter_map(|(class, _)| token_kind(class))
        .collect();
    image.sort_by_key(|kind| format!("{kind:?}"));
    image.dedup();
    assert_eq!(image.len(), 6, "{image:?}");
}

/// Catches an unresolved line drawn with another severity icon, or a severity whose
/// word is not the one of `SEVERITY_LABELS`.
#[test]
fn a_severity_has_its_style_and_its_word() {
    assert_eq!(mark_style(Severity::Unresolved), MarkStyle::Unresolved);
    assert_eq!(mark_style(Severity::Hint), MarkStyle::Hint);
    for (severity, word) in SEVERITY_LABELS {
        assert_eq!(severity_label(severity), word.phrase().korean);
    }
}

/// Catches a kind without a row that is dropped or given another kind's title.
#[test]
fn a_fix_title_is_the_tables_or_the_kinds_own_spelling() {
    assert_eq!(
        quick_fix_title("window-not-attached"),
        "창을 한 단계 들여 쓰기"
    );
    assert_eq!(quick_fix_title("empty-block"), "empty-block");
    assert_eq!(quick_fix_title(""), "");
    assert_eq!(
        quick_fix_menu_item("tab-in-line"),
        MenuItem {
            label: "줄 안의 탭을 공백으로 바꾸기".into(),
            detail: None,
            help: None,
            note: None,
        }
    );
    assert_eq!(quick_fix_menu_item("x-unknown").label.as_ref(), "x-unknown");
}

/// Catches a mark with the wrong range, style, word or message, and a refused fix that does
/// not reach the view.
#[test]
fn a_finding_gives_its_mark() {
    let example = example();
    let [warning, error] = &example.done.findings[..] else {
        panic!("the example has two findings");
    };
    let mark = finding_mark(warning);
    let range = warning.diagnostic.range;
    assert_eq!(mark.range, range.start..range.end);
    assert_eq!(mark.style, MarkStyle::Warning);
    assert_eq!(mark.label.as_ref(), "경고");
    assert_eq!(
        mark.message.as_ref(),
        warning
            .diagnostic
            .message_in(hbs_schema::language::Language::Korean)
    );
    assert!(mark.has_fix);
    let mark = finding_mark(error);
    assert_eq!(mark.style, MarkStyle::Error);
    assert_eq!(mark.label.as_ref(), "문제");
    assert!(!mark.has_fix, "NoFix offers no fix");
    let with = |fix: FixState| Finding {
        fix,
        ..warning.clone()
    };
    assert!(offers_fix(&with(FixState::Refused(
        FixRefusal::NotOfThisDocument
    ))));
    assert!(!offers_fix(&with(FixState::NoFixFunction)));
    assert!(!offers_fix(&with(FixState::NoFix)));
    assert!(offers_fix(&with(FixState::Fix(Arc::from([Patch {
        range,
        text: String::new(),
    }])))));
}

/// Catches an item without help shown as empty, a pack note left out or a pack that contract
/// 25 does not name shown as allowed.
#[test]
fn a_completion_item_gives_its_menu_row() {
    let item = |help: Option<&str>, pack: ItemPack| CompletionItem {
        label: Arc::from("main"),
        kind: CandidateKind::Role,
        help: help.map(Arc::from),
        pack,
        patches: Arc::from([]),
    };
    let row = completion_menu_item(&item(None, ItemPack::NoPack));
    assert_eq!(row.label.as_ref(), "main");
    assert_eq!(row.detail, None);
    assert_eq!(
        row.help.as_ref().map(|help| help.as_ref()),
        Some(HELP_NOT_GIVEN)
    );
    assert_eq!(row.note, None);
    let row = completion_menu_item(&item(Some("도움"), ItemPack::NotNamed));
    assert_eq!(row.help.as_ref().map(|help| help.as_ref()), Some("도움"));
    assert_eq!(
        row.note.as_ref().map(|note| note.as_ref()),
        Some(ITEM_PACK_UNKNOWN)
    );
    let pack = |state| {
        ItemPack::Pack(PackNote {
            pack: example().pack_note.pack_notes[0].pack.clone(),
            state,
        })
    };
    let row = completion_menu_item(&item(None, pack(PackState::NotEnabled)));
    assert_eq!(
        row.note.as_ref().map(|note| note.as_ref()),
        Some("std: 허용 안 됨")
    );
    assert_eq!(item_note(&pack(PackState::Enabled)), None);
    assert_eq!(item_note(&pack(PackState::Product)), None);
}

/// Catches a pack state shown without its word, or a state that needs none shown with one.
#[test]
fn each_pack_state_has_its_word_or_none() {
    let words = [
        (PackState::Product, Some("제품 자리(확인됨)")),
        (PackState::ProductUnverified, Some("제품 자리(미검증)")),
        (PackState::Enabled, None),
        (PackState::NotEnabled, Some("허용 안 됨")),
        (PackState::Changed, Some("허용 뒤 바뀜")),
        (PackState::Development, Some("개발 중")),
    ];
    for (state, word) in words {
        assert_eq!(pack_state_word(state), word, "{state:?}");
    }
    let note = &example().pack_note.pack_notes[0];
    assert_eq!(
        pack_note_text(note).as_deref(),
        Some("std: 제품 자리(미검증)")
    );
    // B-F4 of the independent review of FU3: the strip's item of a pack and the completion
    // menu's note of the same pack say the same words, made in one place. Catches a strip that
    // words the pack itself and a form that changes on one side only.
    for (state, word) in words {
        let mut analysis = (*example().pack_note).clone();
        let mut notes = analysis.pack_notes.to_vec();
        notes[0].state = state;
        analysis.pack_notes = notes.into();
        let shown: Vec<String> = strip_items(Some(&analysis), [Freshness::Current; 3], &[])
            .into_iter()
            .filter(|item| matches!(item.kind, StripKind::Pack | StripKind::VerifiedPack))
            .map(|item| item.text.to_string())
            .collect();
        let expected = word.map(|word| format!("std: {word}"));
        assert_eq!(shown, expected.clone().into_iter().collect::<Vec<_>>());
        assert_eq!(pack_note_text(&analysis.pack_notes[0]), expected);
        if !matches!(state, PackState::Product | PackState::Enabled) {
            assert_eq!(
                item_note(&ItemPack::Pack(analysis.pack_notes[0].clone())),
                expected,
                "{state:?}"
            );
        }
    }
}

/// Catches a layer reason, a layer name or a strip text other than the contract's.
#[test]
fn the_strip_words_are_the_contracts() {
    let example = example();
    let reasons: Vec<String> = example
        .unavailable
        .iter()
        .flat_map(|analysis| analysis.layers.iter())
        .filter_map(|state| match state {
            hbs_workspace::LayerState::Unavailable(reason) => Some(layer_reason_text(reason)),
            hbs_workspace::LayerState::Done => None,
        })
        .collect();
    assert_eq!(
        reasons,
        [
            "레지스트리를 읽는 중",
            "레지스트리를 읽는 중",
            // The project file's cause goes with the words (FX-GEN-W).
            "프로젝트 파일에 문제가 있음 · C:\\hbs-fixture\\프로젝트 폴더\\hbstudio.toml: 운영체제 원문: 액세스가 거부되었습니다. (os error 5)",
            "프로젝트 파일에 문제가 있음 · C:\\hbs-fixture\\프로젝트 폴더\\hbstudio.toml: 운영체제 원문: 액세스가 거부되었습니다. (os error 5)",
            "DUT 프로필을 고르지 않음",
            // The cause goes with the words (FR-UXA-44).
            "DUT 프로필을 읽지 못함 · C:\\hbs-fixture\\프로젝트 폴더\\duts\\ecu_a.dut.toml · 운영체제 원문: 지정된 파일을 찾을 수 없습니다. (os error 2)",
        ]
    );
    assert_eq!(
        layer_reason_text(&LayerReason::NotThisKind),
        "이 파일 종류에는 없음"
    );
    assert_eq!(layer_reason_text(&LayerReason::NotToml), "TOML로 읽지 못함");
    // Package S2-RF-G: a document whose path is not Unicode and that imports.
    assert_eq!(
        unavailable_text(CheckLayer::Registry, &LayerReason::PathNotUnicode),
        "레지스트리: 쓸 수 없음(들여올 파일을 읽지 못함: 경로가 유니코드가 아님)"
    );
    let names: Vec<&str> = CHECK_LAYERS.into_iter().map(layer_name).collect();
    assert_eq!(names, ["텍스트", "레지스트리", "DUT 프로필과 벤치"]);
    assert_eq!(count_text(Severity::Unresolved, 3), "풀리지 않음 3");
    assert_eq!(
        unavailable_text(CheckLayer::Bench, &LayerReason::NoDutProfile),
        "DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)"
    );
    assert_eq!(stale_text(CheckLayer::Text), "텍스트: 낡음");
    assert_eq!(unsaved_inputs_text(&[]), None);
    let paths: Vec<Arc<Path>> = example
        .with_inputs
        .inputs
        .iter()
        .map(|input| Arc::clone(&input.path))
        .collect();
    assert_eq!(
        unsaved_inputs_text(&paths).as_deref(),
        Some("저장된 내용 기준: ecu_b.dut.toml, ecu_a.dut.toml")
    );
}

/// Catches a procedure file that cannot be used read as the profile's own failure (S2-CG
/// decisions 32; package S2-GD): the context's profile reads by its cause. Its chain and its
/// layers are `DUT 프로필을 읽지 못함`; each cause of the procedure file (a read that failed, a
/// path the rule refuses, bytes that are not UTF-8) is `DUT 절차 파일을 읽지 못함`, in the strip
/// and in the completion's refusal alike.
#[test]
fn a_profile_that_cannot_be_used_reads_by_its_cause() {
    let path: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\리그\절차.hbt"));
    let read = InputError::Read {
        path: path.to_path_buf(),
        detail: "지정된 파일을 찾을 수 없습니다. (os error 2)".to_owned(),
    };
    let profile = LayerReason::DutProfileNotLoaded;
    let procedures = |problem| profile(ProfileProblem::Procedures(problem));
    let chain = profile(ProfileProblem::Chain(ChainError::Input(read.clone())));
    let findings = profile(ProfileProblem::Findings(Arc::from([])));
    let unreadable = procedures(ProcedureProblem::Input(read));
    let path_form = procedures(ProcedureProblem::Input(InputError::PathForm {
        text: "../절차.hbt".to_owned(),
    }));
    let not_text = procedures(ProcedureProblem::NotText {
        path,
        valid_up_to: 6,
        excerpt: None,
    });
    // Each reason carries its cause after ` · ` (FR-UXA-44); a profile with no error finding
    // to name has none.
    let read_cause = r"C:\hbs-fixture\리그\절차.hbt · 운영체제 원문: 지정된 파일을 찾을 수 없습니다. (os error 2)";
    assert_eq!(
        layer_reason_text(&chain),
        format!("DUT 프로필을 읽지 못함 · {read_cause}")
    );
    assert_eq!(layer_reason_text(&findings), "DUT 프로필을 읽지 못함");
    assert_eq!(
        layer_reason_text(&unreadable),
        format!("DUT 절차 파일을 읽지 못함 · {read_cause}")
    );
    assert_eq!(
        layer_reason_text(&path_form),
        "DUT 절차 파일을 읽지 못함 · 잘못된 경로 · ../절차.hbt"
    );
    assert_eq!(
        layer_reason_text(&not_text),
        r"DUT 절차 파일을 읽지 못함 · C:\hbs-fixture\리그\절차.hbt: 6바이트에서 올바르지 않은 UTF-8"
    );
    assert_eq!(
        unavailable_text(CheckLayer::Bench, &unreadable),
        format!("DUT 프로필과 벤치: 쓸 수 없음(DUT 절차 파일을 읽지 못함 · {read_cause})")
    );
    assert_eq!(
        unavailable_text(CheckLayer::Bench, &chain),
        format!("DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 읽지 못함 · {read_cause})")
    );
    let refused = |reason| {
        SourceNotice::CompletionUnavailable(CompletionUnavailable::Refused(
            AnalysisError::Unavailable(reason),
        ))
        .korean()
    };
    assert_eq!(
        refused(not_text),
        r"완성: 쓸 수 없음(DUT 절차 파일을 읽지 못함 · C:\hbs-fixture\리그\절차.hbt: 6바이트에서 올바르지 않은 UTF-8)"
    );
    assert_eq!(
        refused(chain),
        format!("완성: 쓸 수 없음(DUT 프로필을 읽지 못함 · {read_cause})")
    );
}

/// Catches a strip that says "no problems" before the first analysis, a zero count for a
/// layer that did not run, a reason or a stale layer left out, or items out of order.
#[test]
fn the_strip_shows_its_items_in_order() {
    let example = example();
    assert_eq!(
        strip_items(None, CURRENT, &[]),
        [item(STRIP_PENDING, StripKind::Pending)]
    );
    let counts = [
        item("문제 1", StripKind::Count(Severity::Error)),
        item("경고 1", StripKind::Count(Severity::Warning)),
    ];
    assert_eq!(strip_items(Some(&example.done), CURRENT, &[]), counts);
    let stale = [Freshness::Current, Freshness::Stale, Freshness::Stale];
    let mut expected = counts.to_vec();
    expected.push(item(
        "레지스트리: 낡음",
        StripKind::Stale(CheckLayer::Registry),
    ));
    expected.push(item(
        "DUT 프로필과 벤치: 낡음",
        StripKind::Stale(CheckLayer::Bench),
    ));
    assert_eq!(strip_items(Some(&example.done), stale, &[]), expected);
    // Two layers did not run: their reasons, and no zero count.
    assert_eq!(
        strip_items(Some(&example.unavailable[0]), CURRENT, &[]),
        [
            item("문제 1", StripKind::Count(Severity::Error)),
            item("경고 1", StripKind::Count(Severity::Warning)),
            item(
                "레지스트리: 쓸 수 없음(레지스트리를 읽는 중)",
                StripKind::Unavailable(CheckLayer::Registry)
            ),
            item(
                "DUT 프로필과 벤치: 쓸 수 없음(레지스트리를 읽는 중)",
                StripKind::Unavailable(CheckLayer::Bench)
            ),
        ]
    );
    let mut expected = counts.to_vec();
    expected.push(item("std: 제품 자리(미검증)", StripKind::Pack));
    assert_eq!(
        strip_items(Some(&example.pack_note), CURRENT, &[]),
        expected
    );
    let paths: Vec<Arc<Path>> = example
        .with_inputs
        .inputs
        .iter()
        .map(|input| Arc::clone(&input.path))
        .collect();
    let mut expected = counts.to_vec();
    expected.push(item(
        "저장된 내용 기준: ecu_b.dut.toml, ecu_a.dut.toml",
        StripKind::UnsavedInputs,
    ));
    assert_eq!(
        strip_items(Some(&example.with_inputs), CURRENT, &paths),
        expected
    );
    // No layer applies (a file of no kind): no count at all and one item that says so, not the
    // same reason three times (FR-UXA-30: before FX-UI1b three `쓸 수 없음(이 파일 종류에는
    // 없음)` items stood side by side).
    let mut none = (*example.done).clone();
    none.findings = Arc::from([]);
    none.layers =
        [0, 1, 2].map(|_| hbs_workspace::LayerState::Unavailable(LayerReason::NotThisKind));
    let items = strip_items(Some(&none), CURRENT, &[]);
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].text.as_ref(),
        "검사: 쓸 수 없음(이 파일 종류에는 없음)"
    );
    assert!(matches!(items[0].kind, StripKind::Unavailable(_)));
}

/// The note of a verified product pack (`Product`, contract change S3-CS) is the strip item
/// `StripKind::VerifiedPack` with its word, every other state with a word `StripKind::Pack`, so
/// the strip draws the verified pack as no warning (S3-C decisions 20, review C2). Catches the
/// verified pack given the warning's kind, or another state given the verified one's.
#[test]
fn the_verified_product_pack_has_its_own_strip_kind() {
    let example = example();
    let note = &example.pack_note.pack_notes[0];
    let counts_only = strip_items(Some(&example.done), CURRENT, &[]);
    for (state, kind) in [
        (PackState::Product, StripKind::VerifiedPack),
        (PackState::ProductUnverified, StripKind::Pack),
        (PackState::NotEnabled, StripKind::Pack),
        (PackState::Changed, StripKind::Pack),
        (PackState::Development, StripKind::Pack),
    ] {
        let mut analysis = (*example.pack_note).clone();
        analysis.pack_notes = Arc::from([PackNote {
            pack: note.pack.clone(),
            state,
        }]);
        let mut expected = counts_only.clone();
        expected.push(StripItem {
            kind,
            text: format!("std: {}", pack_state_word(state).unwrap_or("")).into(),
        });
        assert_eq!(
            strip_items(Some(&analysis), CURRENT, &[]),
            expected,
            "{state:?}"
        );
    }
}

/// Catches outline rows out of order, with another label, depth or line, or an untitled
/// entry shown with an empty label.
#[test]
fn the_outline_rows_are_the_entries_with_their_labels() {
    let example = example();
    let rows = outline_rows(&example.done.outline);
    let shown: Vec<(usize, u32, &str)> = rows
        .iter()
        .map(|row| (row.entry, row.depth, row.label.as_ref()))
        .collect();
    assert_eq!(shown, [(0, 0, "전원 켜기"), (1, 1, "끝")]);
    for (row, entry) in rows.iter().zip(example.done.outline.iter()) {
        assert_eq!(row.line, entry.line);
        assert_eq!(row.kind, entry.kind);
    }
    let untitled: Vec<_> = [
        (hbs_script::OutlineKind::Setup, "setup"),
        (hbs_script::OutlineKind::Teardown, "teardown"),
        (hbs_script::OutlineKind::Step, "step"),
    ]
    .into_iter()
    .map(|(kind, label)| {
        let mut entry = example.done.outline[1].clone();
        entry.kind = OutlineKind::Script(kind);
        entry.title = None;
        (entry, label)
    })
    .collect();
    for (entry, label) in untitled {
        let rows = outline_rows(std::slice::from_ref(&entry));
        assert_eq!(rows[0].label.as_ref(), label);
    }
    assert!(outline_rows(&[]).is_empty());
    assert_eq!(OUTLINE_NO_ANALYSIS, format!("쓸 수 없음({NO_ANALYSIS})"));
}

/// Catches a part-2 notice whose text is not the contract's.
#[test]
fn the_part2_notices_have_their_text() {
    let unavailable = |why| SourceNotice::CompletionUnavailable(why).korean();
    assert_eq!(
        unavailable(CompletionUnavailable::NoAnalysis),
        "완성: 쓸 수 없음(분석이 이어지지 않음)"
    );
    assert_eq!(
        unavailable(CompletionUnavailable::Refused(AnalysisError::Unavailable(
            LayerReason::RegistryLoading
        ))),
        "완성: 쓸 수 없음(레지스트리를 읽는 중)"
    );
    let example = example();
    let revision = example.done.key.revision;
    assert_eq!(
        unavailable(CompletionUnavailable::Refused(AnalysisError::StaleBase {
            base: revision,
            current: revision,
        })),
        "완성: 쓸 수 없음(글이 바뀜)"
    );
    assert_eq!(
        unavailable(CompletionUnavailable::Refused(
            AnalysisError::UnknownDocument
        )),
        "완성: 쓸 수 없음(문서가 열려 있지 않음)"
    );
    assert_eq!(
        SourceNotice::FixRefused(FixRefusal::NotOfThisDocument).korean(),
        "빠른 수정: 쓸 수 없음(이 문서의 진단이 아님)"
    );
    assert_eq!(
        SourceNotice::FixRefused(FixRefusal::NoFix).korean(),
        "빠른 수정: 쓸 수 없음(수정 없음)"
    );
    assert_eq!(
        SourceNotice::FixStale.korean(),
        "빠른 수정: 쓸 수 없음(분석이 낡음)"
    );
}

/// Catches a part-2 record that a view without the analysis service fills: it draws no strip
/// and shows no analysis.
#[gpui::test]
fn a_view_without_the_analysis_service_records_no_analysis(cx: &mut TestAppContext) {
    let mut harness = SourceHarness::open(cx, "vs-surface-p2-none", b"uses supply main\n");
    harness.ui.draw();
    let frame = harness.frame();
    assert!(frame.strip().is_empty());
    assert_eq!(frame.analysis(), None);
    assert_eq!(frame.freshness(), None);
    assert_eq!(frame.pending_reveal(), None);
    harness.finish();
}

/// Catches `with_analysis` breaking the part-1 view: a view over services with the analysis
/// service shows its document, and an outline panel over them takes focus.
#[gpui::test]
fn services_with_the_analysis_build_both_views(cx: &mut TestAppContext) {
    use hbs_view_source::fixtures::scenario::{BOOT_PATH, scenario_project_files};
    use hbs_workspace::NavTarget;

    let mut harness = ScenarioHarness::new(cx, "vs-surface-p2-with");
    let id = harness.open(BOOT_PATH, NavTarget::Start);
    let frame = harness.frame();
    assert_eq!(frame.document(), id);
    assert_eq!(
        frame.text().map(|text| text.as_bytes()),
        Some(scenario_project_files()[0].bytes)
    );
    let services = harness.services.source_services();
    let again = services
        .clone()
        .with_analysis(harness.services.analysis.clone());
    let view = harness.ui.cx.update(|window, cx| {
        let appearance = cx.new(|cx| hbs_ui::UiAppearance::defaults(window, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        cx.new(|cx| SourceView::new(again, id, appearance, 0, window, cx))
    });
    assert_eq!(harness.ui.cx.update(|_, cx| view.read(cx).document()), id);
    let outline = harness.ui.cx.update(|window, cx| {
        let appearance = cx.new(|cx| hbs_ui::UiAppearance::defaults(window, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        cx.new(|cx| OutlineView::new(SourceServices::clone(&services), appearance, 2, window, cx))
    });
    let handle = harness
        .ui
        .cx
        .update(|_, cx| outline.read(cx).focus_handle(cx));
    harness.ui.focus(&handle);
    assert!(harness.ui.is_focused(&handle));
    harness.finish();
}
