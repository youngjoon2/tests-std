use super::*;
use gpui::{Focusable, TestAppContext};
use hbs_station::PackPin;
const KOREAN: hbs_ui::UiLanguage = hbs_ui::UiLanguage::Korean;
const FOLDER: &str = "C:/example/project/packs/example";
fn report() -> PackReport {
    PackReport {
        pin: PackPin {
            id: "example".into(),
            version: "1.0.0".into(),
            digest: format!("sha256:{}", "a".repeat(64)),
        },
        folder: FOLDER.into(),
        place: Known::Known(ReportPlace::Project),
        state: Known::Known(ReportState::Enabled),
        grant: Some(hbs_station::PackGrant {
            pin: PackPin {
                id: "example".into(),
                version: "1.0.0".into(),
                digest: format!("sha256:{}", "a".repeat(64)),
            },
            development: false,
            interpreter: Some("C:/example/runtime.exe".into()),
        }),
        inspection: Some(hbs_station::PackInspection {
            license: "MIT".into(),
            commands: vec![hbs_station::PackArgv {
                program: Some("C:/example/runtime.exe".into()),
                args: vec!["entry.py".into(), "with space".into()],
            }],
            files: vec![hbs_station::PackMember {
                path: "listed notes.bin".into(),
                digest: format!("sha256:{}", "b".repeat(64)),
            }],
            transports: vec![hbs_station::PackTransport {
                driver: "example".into(),
                transport: "loopback".into(),
            }],
            verification: vec![hbs_station::PackVerification {
                driver: "example".into(),
                capability: "base".into(),
                level: Known::Known(VerificationLevel::Declared),
            }],
            digest_exclusions: vec![Known::Known(DigestExclusion::Interpreter)],
            needs_interpreter: true,
            sandbox: false,
        }),
        conflict: None,
        digest_match: None,
        changes: None,
        conformance: None,
    }
}
fn panel_in(cx: &mut TestAppContext) -> (Entity<PacksPanel>, &mut gpui::VisualTestContext) {
    cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look.clone(), 0, cx);
        p.controls = Some(Controls::new(&look, 2, w, cx));
        p
    })
}
fn folder_of(c: &Controls) -> &Entity<TextInput> {
    &c.folder
}
fn interpreter_of(c: &Controls) -> &Entity<TextInput> {
    &c.interpreter
}
fn expected_of(c: &Controls) -> &Entity<TextInput> {
    &c.expected
}
fn type_in(
    panel: &Entity<PacksPanel>,
    w: &mut gpui::VisualTestContext,
    field: fn(&Controls) -> &Entity<TextInput>,
    text: &str,
) {
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            field(p.controls.as_ref().unwrap())
                .update(cx, |v, cx| v.set_value(text, w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
}
fn value(
    panel: &Entity<PacksPanel>,
    w: &mut gpui::VisualTestContext,
    field: fn(&Controls) -> &Entity<TextInput>,
) -> String {
    w.update(|_, cx| {
        field(panel.read(cx).controls.as_ref().unwrap())
            .read(cx)
            .value()
            .to_owned()
    })
}
const ZIP: &str = "C:/example/downloads/example-1.0.0.zip";

/// PKX-G (ADR 0060): the install dialog holds [Browse…] beside the folder, [Browse zip…], and
/// [Browse…] beside the interpreter, the field of the expected digest and the note that a match
/// is no signature; its title says it installs a pack (folder or zip). Catches a button or the
/// field left out of the dialog, and the note lost.
#[gpui::test]
fn the_install_dialog_has_its_browse_buttons_the_digest_field_and_its_note(
    cx: &mut TestAppContext,
) {
    let (panel, w) = panel_in(cx);
    w.update(|w, cx| panel.update(cx, |p, cx| p.open_install(w, cx)));
    w.update(|w, cx| w.draw(cx).clear(cx));
    for words in ["찾아보기…", "zip 찾아보기…", "팩 설치…"] {
        let selector: &'static str = Box::leak(hbs_ui::text_selector(words).into_boxed_str());
        assert!(w.debug_bounds(selector).is_some(), "{words}");
    }
    assert!(
        w.debug_bounds("pack-digest-note").is_some(),
        "the note of the digest"
    );
}

/// PKX-G (a): each [Browse…] opens the system path window the folder opening uses: a folder for
/// the pack, a file for a zip and for the interpreter. The choice fills its own field; a closed
/// window changes nothing; a file that is not a `.zip` from [Browse zip…] is said and not taken.
/// Catches the window asked for files where a folder is meant (or the reverse), the choice put
/// into another field, and a cancelled window that empties a field.
#[gpui::test]
fn each_browse_opens_the_system_path_window_and_fills_its_field(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    for (what, chosen, field, folders) in [
        (Browse::Folder, FOLDER, 0, true),
        (Browse::Archive, ZIP, 0, false),
        (Browse::Interpreter, "C:/example/runtime.exe", 1, false),
    ] {
        w.update(|w, cx| panel.update(cx, |p, cx| p.browse(what, w, cx)));
        assert!(w.did_prompt_for_paths(), "{what:?}");
        w.simulate_path_prompt_response(|options| {
            assert_eq!(
                (options.directories, options.files, options.multiple),
                (folders, !folders, false),
                "{what:?}"
            );
            Some(vec![std::path::PathBuf::from(chosen)])
        });
        w.run_until_parked();
        let read = if field == 0 {
            value(&panel, w, folder_of)
        } else {
            value(&panel, w, interpreter_of)
        };
        assert_eq!(read, chosen, "{what:?}");
    }
    // Closed without a choice: the field keeps its path.
    w.update(|w, cx| panel.update(cx, |p, cx| p.browse(Browse::Folder, w, cx)));
    w.simulate_path_prompt_response(|_| None);
    w.run_until_parked();
    assert_eq!(value(&panel, w, folder_of), ZIP);
    // Not a zip from [Browse zip…].
    w.update(|w, cx| panel.update(cx, |p, cx| p.browse(Browse::Archive, w, cx)));
    w.simulate_path_prompt_response(|_| Some(vec!["C:/example/notes.txt".into()]));
    w.run_until_parked();
    assert_eq!(value(&panel, w, folder_of), ZIP);
    assert_eq!(
        w.update(|_, cx| panel.read(cx).message_in(KOREAN).map(str::to_owned))
            .as_deref(),
        Some(".zip 파일이 아님 · C:/example/notes.txt")
    );
}

/// PKX-G (b), ADR 0060: the stated digest goes with every request of the dialog, in its one text
/// form; a zip without one cannot be inspected or installed (`쓸 수 없음(기대 다이제스트 없음)`,
/// ux 3) and a malformed one is refused before anything is sent. Catches the field not sent, a
/// zip inspected without its digest, and a typed digest that is not one reaching the engine.
#[gpui::test]
fn the_stated_digest_goes_with_the_request_and_a_zip_needs_one(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let digest = format!("sha256:{}", "c".repeat(64));
    type_in(&panel, w, folder_of, ZIP);
    let reasons = w.update(|_, cx| panel.read(cx).reasons.clone());
    let none = hbs_schema::language::StatusWord::UnavailableNoExpectedDigest
        .text(hbs_schema::language::Language::Korean);
    assert_eq!(reasons[0].as_deref(), Some(none), "[Inspect folder]");
    assert_eq!(reasons[1].as_deref(), Some(none), "[Install this version]");
    type_in(&panel, w, expected_of, "sha256:CCCC");
    let refused = w.update(|_, cx| panel.read(cx).action(Op::Inspect, KOREAN, cx).unwrap_err());
    assert_eq!(
        refused,
        "기대 다이제스트가 sha256:와 소문자 16진 64자리가 아님"
    );
    type_in(&panel, w, expected_of, &digest);
    let asked = w.update(|_, cx| panel.read(cx).action(Op::Inspect, KOREAN, cx).unwrap());
    assert_eq!(asked.expected_digest.as_deref(), Some(digest.as_str()));
    assert_eq!(asked.folder, ZIP);
    // A folder takes no digest, or one.
    type_in(&panel, w, expected_of, "");
    type_in(&panel, w, folder_of, FOLDER);
    let asked = w.update(|_, cx| panel.read(cx).action(Op::Inspect, KOREAN, cx).unwrap());
    assert_eq!(asked.expected_digest, None);
}

/// PKX-G (b), the confirmation text (ADR 0060, ux 3): a report whose stated digest matched says
/// `다이제스트 일치`, what was hashed and the value, then that it is no signature, in the detail
/// list and in the install's confirmation, in the window's language. Catches the match left out
/// of what the person approves, the archive's SHA-256 shown as the pack digest, and the meaning
/// sentence lost.
#[gpui::test]
fn a_matched_digest_and_its_meaning_are_in_the_confirmation(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let digest = format!("sha256:{}", "c".repeat(64));
    type_in(&panel, w, folder_of, ZIP);
    type_in(&panel, w, expected_of, &digest);
    let mut inspected = report();
    inspected.folder = ZIP.into();
    inspected.place = Known::Known(ReportPlace::Input);
    inspected.state = Known::Known(ReportState::NotEnabled);
    inspected.grant = None;
    inspected.digest_match = Some(DigestMatch {
        subject: Known::Known(DigestSubject::Archive),
        digest: digest.clone(),
    });
    let matched = format!("다이제스트 일치 · 아카이브 SHA-256 · {digest}");
    let meaning =
        "받은 바이트가 이 값의 바이트라는 뜻이다. 누가 만들었는지는 말하지 않는다. 서명이 아니다.";
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.show_report(inspected.clone(), cx);
            p.request(Op::Install, cx);
            let prompt = p.confirmation.clone().unwrap();
            let text = prompt.text_in(KOREAN);
            assert!(text.contains(&matched), "{text}");
            assert!(text.contains(meaning), "{text}");
            assert_eq!(
                prompt.action.expected_digest.as_deref(),
                Some(digest.as_str())
            );
        })
    });
    let english = report_lines(hbs_ui::UiLanguage::English, &inspected);
    assert!(english.contains(&format!("Digest matches · Archive SHA-256 · {digest}")));
    assert!(english.contains(
        &"The bytes received are the bytes of this value. It does not say who made them. It is not a signature."
            .to_owned()
    ));
    let mut folder = inspected;
    folder.digest_match = Some(DigestMatch {
        subject: Known::Known(DigestSubject::Pack),
        digest: digest.clone(),
    });
    assert!(
        report_lines(hbs_ui::UiLanguage::Korean, &folder)
            .contains(&format!("다이제스트 일치 · 팩 다이제스트 · {digest}"))
    );
}
#[test]
fn known_grant_and_unknown_pack_state_have_separate_labels() {
    let mut inspected = report();
    assert_eq!(
        report_lines(hbs_ui::UiLanguage::Korean, &inspected)[2],
        "명시 허용"
    );
    inspected.state = Known::Unrecognized("EXAMPLE_STATE".into());
    assert_eq!(
        report_lines(hbs_ui::UiLanguage::Korean, &inspected)[2],
        "이 버전이 모르는 값 EXAMPLE_STATE"
    );
}
/// FU-ENG: the conformance result the pack manager shows is the level of each capability the
/// PC store holds for the inspected pack's driver, in the window language: the fixed words
/// `hbs pack test` prints (`Declared` / `선언됨`, `Matches own simulation` / `자기 시뮬레이션과
/// 일치`, ux 3). The failure text of a conformance run reaches no window: only the console of
/// `hbs pack test` prints it (`hbs_cli`'s `tests/fx_conf`).
#[test]
fn the_conformance_levels_of_an_inspected_pack_read_in_the_window_language() {
    // Mutation: a level keeps one language whatever the window's, the two levels trade
    // words, or a level loses its driver and capability.
    let mut inspected = report();
    let checked = inspected.inspection.as_mut().unwrap();
    checked.verification.push(hbs_station::PackVerification {
        driver: "example".into(),
        capability: "safety_eof".into(),
        level: Known::Known(VerificationLevel::SelfSimulation),
    });
    for (lang, declared, simulated, other) in [
        (
            hbs_ui::UiLanguage::English,
            "example.base · Declared",
            "example.safety_eof · Matches own simulation",
            ["선언됨", "자기 시뮬레이션과 일치"],
        ),
        (
            hbs_ui::UiLanguage::Korean,
            "example.base · 선언됨",
            "example.safety_eof · 자기 시뮬레이션과 일치",
            ["Declared", "Matches own simulation"],
        ),
    ] {
        let lines = report_lines(lang, &inspected);
        for level in [declared, simulated] {
            assert!(
                lines.iter().any(|line| line == level),
                "{lang:?}: {lines:?}"
            );
        }
        assert!(
            !lines
                .iter()
                .any(|line| other.iter().any(|word| line.contains(word))),
            "{lang:?}: {lines:?}"
        );
    }
}
#[gpui::test]
fn authorization_requires_the_reviewed_folder_exact_id_and_a_current_confirmation(
    cx: &mut TestAppContext,
) {
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look.clone(), 0, cx);
        p.controls = Some(Controls::new(&look, 2, w, cx));
        p
    });
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let c = p.controls.as_ref().unwrap();
            c.folder
                .update(cx, |v, cx| v.set_value(FOLDER, w, cx))
                .unwrap();
            c.interpreter
                .update(cx, |v, cx| v.set_value("C:/example/runtime.exe", w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            assert!(p.action(Op::Enable, KOREAN, cx).is_err());
            p.show_report(report(), cx);
            p.controls
                .as_ref()
                .unwrap()
                .id
                .update(cx, |v, cx| v.set_value("Example", w, cx))
                .unwrap();
            assert!(p.action(Op::Enable, KOREAN, cx).is_err());
            p.controls
                .as_ref()
                .unwrap()
                .id
                .update(cx, |v, cx| v.set_value("example", w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.request(Op::Enable, cx);
            let first = p.confirmation.clone().unwrap();
            for literal in [
                "sha256:",
                "MIT",
                "runtime.exe",
                "인자 1 · entry.py",
                "인자 2 · with space",
                "다이제스트 범위 · listed notes.bin · sha256:bbbbbbbb",
                "loopback",
                "선언됨",
                "다이제스트 범위 밖",
                "샌드박스 없음",
            ] {
                assert!(first.text_in(KOREAN).contains(literal), "{literal}");
            }
            assert_eq!(first.action.expected, Some(report().pin));
            p.resolve_confirmation(&first, false, cx);
            assert!(p.confirmation.is_none());
            assert!(!p.busy);
            p.request(Op::Develop, cx);
            let stale = p.confirmation.clone().unwrap();
            assert_ne!(first.id(), stale.id());
            assert!(!p.answer_prompt(first.id().as_ref(), 1, cx));
            assert_eq!(p.confirmation.as_ref(), Some(&stale));
            assert!(!p.busy);
            p.invalidate(cx);
            p.resolve_confirmation(&stale, true, cx);
            assert!(p.confirmation.is_none());
            assert!(p.report.is_none());
            assert!(!p.busy);
            let mut conflict = report();
            conflict.conflict = Some(Known::Known(PackConflict::Conflict));
            p.show_report(conflict, cx);
            assert!(p.action(Op::Enable, KOREAN, cx).is_err());
            assert!(p.action(Op::Install, KOREAN, cx).is_ok());
            assert!(p.action(Op::Disable, KOREAN, cx).is_ok());
        })
    });
}

/// Catches the pack manager's grant problem worded in Korean whatever the window's language
/// (S7-LANG4, ACC-7.5): a registry whose machine store cannot be read (here its root is not
/// absolute) gives the panel the store's error, and the message reads in the panel's
/// language, the store's own words included. A language change then words it again at once
/// (review I9): catches the line kept in the language of the registry's event.
#[gpui::test]
fn the_grant_problem_is_worded_in_the_window_language(cx: &mut TestAppContext) {
    use hbs_workspace::{Documents, PackPlaceInputs, Project, ScanLimits, StoreRoot};
    let product = hbs_testkit::scratch_dir("packs-grant-problem");
    const ENGLISH_GRANT: &str = "Cannot read the grant · Path is not absolute · relative-station";
    const KOREAN_GRANT: &str = "허용 기록을 읽지 못함 · 절대 경로가 아님 · relative-station";
    for (lang, expected) in [
        (hbs_ui::UiLanguage::English, ENGLISH_GRANT),
        (hbs_ui::UiLanguage::Korean, KOREAN_GRANT),
    ] {
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let places = PackPlaceInputs::new(Arc::from(product.as_path()))
            .with_trust_root(StoreRoot::new(PathBuf::from("relative-station")));
        let registries = cx.new(|cx| Registries::new(places, project, documents, cx));
        let station = cx.new(|cx| Station::new(None, cx));
        let (panel, w) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| a.set_language(lang, cx));
            let mut p = PacksPanel::new(look, 0, cx);
            p.bind(station, registries, w, cx);
            p
        });
        w.run_until_parked();
        let message = w.update(|_, cx| panel.read(cx).message_in(lang).map(str::to_owned));
        assert_eq!(message.as_deref(), Some(expected), "{lang:?}");
        // Review I9: a language change words it again at once, before any registry event.
        let (other, words) = match lang {
            hbs_ui::UiLanguage::English => (KOREAN, KOREAN_GRANT),
            hbs_ui::UiLanguage::Korean => (hbs_ui::UiLanguage::English, ENGLISH_GRANT),
        };
        let look = w.update(|_, cx| panel.read(cx).look.clone());
        w.update(|_, cx| look.update(cx, |a, cx| a.set_language(other, cx)));
        w.run_until_parked();
        assert!(painted(w, words), "{words}");
        assert!(!painted(w, expected), "{expected}");
    }
    std::fs::remove_dir_all(product).unwrap_or_else(|error| panic!("{error:?}"));
}
/// Whether `words` were painted in the last frame of `w`, after drawing it.
fn painted(w: &mut gpui::VisualTestContext, words: &str) -> bool {
    w.update(|w, cx| w.draw(cx).clear(cx));
    let selector: &'static str = Box::leak(hbs_ui::text_selector(words).into_boxed_str());
    w.debug_bounds(selector).is_some()
}

/// Review I9 (ACC-7.25): the message line of an event follows a language change at once and no
/// line of the language before stays, painted or held: a refusal of the fields, a path the
/// system window chose that is not a zip, and the grant problem of the registry (the last
/// through the registry's own event, in both directions). The open confirmation has its title
/// and details in both languages. Catches the manager keeping the message string of the event's
/// language again (`message: Option<SharedString>`), and a confirmation with one language in
/// both halves.
#[gpui::test]
fn the_message_line_and_the_confirmation_follow_a_language_change(cx: &mut TestAppContext) {
    const ENGLISH: hbs_ui::UiLanguage = hbs_ui::UiLanguage::English;
    let (panel, w) = panel_in(cx);
    let look = w.update(|_, cx| panel.read(cx).look.clone());
    let set = |w: &mut gpui::VisualTestContext, lang| {
        w.update(|_, cx| look.update(cx, |a, cx| a.set_language(lang, cx)));
        w.run_until_parked();
    };
    let shown = |w: &mut gpui::VisualTestContext, lang| {
        w.update(|_, cx| panel.read(cx).message_in(lang).map(str::to_owned))
    };
    // A refusal of the fields: nothing typed, so no absolute folder.
    w.update(|_, cx| panel.update(cx, |p, cx| p.request(Op::Install, cx)));
    let [english, korean] = [ENGLISH, KOREAN]
        .map(|lang| w.update(|_, cx| panel.read(cx).action(Op::Install, lang, cx).unwrap_err()));
    assert_ne!(english, korean);
    assert_eq!(shown(w, KOREAN).as_deref(), Some(korean.as_str()));
    assert!(painted(w, &korean) && !painted(w, &english));
    set(w, ENGLISH);
    assert!(painted(w, &english), "{english}");
    assert!(!painted(w, &korean), "{korean}");
    // A file that is not a zip from [Browse zip…], said in English, then in Korean.
    w.update(|w, cx| panel.update(cx, |p, cx| p.browse(Browse::Archive, w, cx)));
    w.simulate_path_prompt_response(|_| Some(vec!["C:/example/notes.txt".into()]));
    w.run_until_parked();
    let english = "Not a .zip file · C:/example/notes.txt";
    let korean = ".zip 파일이 아님 · C:/example/notes.txt";
    assert!(painted(w, english) && !painted(w, korean));
    set(w, KOREAN);
    assert!(painted(w, korean), "{korean}");
    assert!(!painted(w, english), "{english}");
    assert_eq!(shown(w, ENGLISH).as_deref(), Some(english));
    // The confirmation of an install: both halves, each in its own language.
    type_in(&panel, w, folder_of, FOLDER);
    let mut inspected = report();
    inspected.place = Known::Known(ReportPlace::Input);
    inspected.state = Known::Known(ReportState::NotEnabled);
    inspected.grant = None;
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.show_report(inspected, cx);
            p.request(Op::Install, cx);
            let prompt = p.confirmation.clone().unwrap();
            for lang in [ENGLISH, KOREAN] {
                let title = operations(lang)[1].2;
                assert_eq!(prompt.title_in(lang).as_ref(), title, "{lang:?}");
                let sandbox = hbs_schema::language::StatusWord::NoSandbox.label_with(lang.labels());
                assert!(prompt.text_in(lang).contains(sandbox), "{lang:?}");
            }
            assert_ne!(prompt.title_in(ENGLISH), prompt.title_in(KOREAN));
            assert_ne!(prompt.text_in(ENGLISH), prompt.text_in(KOREAN));
        })
    });
}

/// FR-UXB-23 (1), FR-ALL-21: every operation that is off says its own reason beside its
/// button. Catches the one reason line that, with a folder typed and nothing inspected, gave
/// only [Inspect folder]'s reason (none) and so said nothing of why [Install] was off.
#[gpui::test]
fn each_button_that_is_off_says_its_own_reason(cx: &mut TestAppContext) {
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look.clone(), 0, cx);
        p.controls = Some(Controls::new(&look, 2, w, cx));
        p
    });
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let c = p.controls.as_ref().unwrap();
            c.folder
                .update(cx, |v, cx| v.set_value(FOLDER, w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    let inspect_first = "쓸 수 없음(선택한 폴더의 검사 결과 필요)";
    let reasons = w.update(|_, cx| panel.read(cx).reasons.clone());
    assert_eq!(reasons[0], None, "[Inspect folder] is on");
    for reason in &reasons[1..] {
        assert_eq!(reason.as_deref(), Some(inspect_first));
    }
    w.update(|w, cx| w.draw(cx).clear(cx));
    let selector: &'static str = Box::leak(hbs_ui::text_selector(inspect_first).into_boxed_str());
    assert!(
        w.debug_bounds(selector).is_some(),
        "the reason is not drawn"
    );
    // After the inspection each button has its own reason, or none.
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
    w.run_until_parked();
    let reasons = w.update(|_, cx| panel.read(cx).reasons.clone());
    let typed_id = Some(
        "쓸 수 없음(표시한 팩 id 입력 필요 · 다음 할 일: 팩 id를 그대로 입력: example)".into(),
    );
    // Without an engine session no conformance test runs.
    let no_engine = Some("쓸 수 없음(엔진 세션 연결 없음)".into());
    assert_eq!(
        reasons,
        [None, None, typed_id.clone(), None, typed_id, no_engine],
        "Inspect, Install, Allow, Revoke, Mark as in development, Conformance test"
    );
}

/// FR-UXB-23 (3): the confirmation of a pack of many files keeps what the person approves in
/// reach: `샌드박스 없음` under the pack's state, the run lines, and a bounded count of lines
/// with the files left out counted. Catches a text that grows with the files and puts
/// `샌드박스 없음` last.
#[gpui::test]
fn the_confirmation_of_a_pack_of_many_files_is_bounded_and_says_no_sandbox_first(
    cx: &mut TestAppContext,
) {
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look.clone(), 0, cx);
        p.controls = Some(Controls::new(&look, 2, w, cx));
        p
    });
    let mut many = report();
    let inspection = many.inspection.as_mut().unwrap();
    inspection.files = (0..40)
        .map(|i| hbs_station::PackMember {
            path: format!("file{i:02}.bin"),
            digest: format!("sha256:{}", "c".repeat(64)),
        })
        .collect();
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let c = p.controls.as_ref().unwrap();
            c.folder
                .update(cx, |v, cx| v.set_value(FOLDER, w, cx))
                .unwrap();
            c.interpreter
                .update(cx, |v, cx| v.set_value("C:/example/runtime.exe", w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.show_report(many, cx);
            p.controls
                .as_ref()
                .unwrap()
                .id
                .update(cx, |v, cx| v.set_value("example", w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    w.update(|_, cx| panel.update(cx, |p, cx| p.request(Op::Enable, cx)));
    let text = w.update(|_, cx| {
        panel
            .read(cx)
            .confirmation
            .clone()
            .unwrap()
            .text_in(KOREAN)
            .clone()
    });
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() <= CONFIRM_LINES_MAX, "{}", lines.len());
    assert_eq!(lines[3], "샌드박스 없음", "{lines:?}");
    for literal in [
        "실행 파일 · C:/example/runtime.exe",
        "인자 1 · entry.py",
        "통신 수단 · example · loopback",
        "라이선스 · MIT",
        "인터프리터 · C:/example/runtime.exe",
        "다이제스트 범위 밖 · 인터프리터",
        "다이제스트 범위 · file00.bin",
        "다이제스트 범위 · 외 32개 파일(상세 목록에 있음)",
    ] {
        assert!(text.contains(literal), "{literal}: {text}");
    }
    assert!(!text.contains("file08.bin"), "{text}");
}

/// FR-UXB-23 (2), FR-UXB-10: choosing a pack in the list shows its detail at once, from the
/// registry, and the list and detail rows say a state with an icon. Catches a choice that only
/// fills the folder field and a state drawn as bare words.
#[gpui::test]
fn a_chosen_pack_shows_its_detail_and_its_state_has_an_icon(cx: &mut TestAppContext) {
    use hbs_workspace::{Documents, PackPlaceInputs, Project, ScanLimits};
    let product = hbs_testkit::scratch_dir("packs-choose-detail");
    // One pack in the product place: no confirmation table knows it, so it is
    // `제품 자리(미검증)`.
    std::fs::create_dir_all(product.join("example")).unwrap();
    std::fs::write(
        product.join("example").join("pack.toml"),
        "id='example'
version='1.0.0'
host_api='^1'
license='MIT'
files=['pack.toml','marker.type.toml']
[[type]]
file='marker.type.toml'
",
    )
    .unwrap();
    std::fs::write(
        product.join("example").join("marker.type.toml"),
        "type='example.marker@1'
per_channel=false
safe='none'
[verb.mark]
effect='stimulate'
[twin]
state={}
[twin.verb.mark]
set={}
",
    )
    .unwrap();
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let places = PackPlaceInputs::new(Arc::from(product.as_path()));
    let registries = cx.new(|cx| Registries::new(places, project, documents, cx));
    let station = cx.new(|cx| Station::new(None, cx));
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look, 0, cx);
        p.bind(station, registries, w, cx);
        p
    });
    w.run_until_parked();
    w.update(|w, cx| w.draw(cx).clear(cx));
    let row = w.update(|_, cx| panel.read(cx).rows.borrow()[0].label.clone());
    assert!(row.contains("제품 자리(미검증)"), "{row}");
    let selector: &'static str =
        Box::leak(format!("status:triangle-alert.svg:{row}").into_boxed_str());
    assert!(w.debug_bounds(selector).is_some(), "{row}");
    let list = w.update(|_, cx| panel.read(cx).list.clone());
    w.update(|_, cx| list.update(cx, |l, cx| l.select(0, cx).unwrap()));
    w.run_until_parked();
    let detail: Vec<_> = w.update(|_, cx| {
        panel
            .read(cx)
            .detail
            .borrow()
            .iter()
            .map(|r| (r.text.clone(), r.icon))
            .collect()
    });
    assert!(
        detail
            .iter()
            .any(|(line, icon)| line.as_ref() == "제품 자리(미검증)"
                && *icon == Some(hbs_ui::icons::Icon::Warning)),
        "{detail:?}"
    );
    assert!(
        detail
            .iter()
            .any(|(line, _)| line.as_ref() == "팩 자리 · 제품"),
        "{detail:?}"
    );
    assert!(
        detail
            .iter()
            .any(|(line, _)| line.as_ref() == "example.marker@1"),
        "{detail:?}"
    );
    w.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        w.debug_bounds("status:triangle-alert.svg:제품 자리(미검증)")
            .is_some(),
        "the state line has no icon"
    );
    // FX-UI2d (FR-UXB-13): Ctrl+C copies the chosen row's words, of the pack list and of the
    // detail. Before FX-UI2d neither list took Ctrl+C and the clipboard kept what it had.
    let details = w.update(|_, cx| panel.read(cx).details.clone());
    let place = detail
        .iter()
        .position(|(line, _)| line.as_ref() == "팩 자리 · 제품")
        .unwrap();
    w.update(|_, cx| details.update(cx, |l, cx| l.select(place, cx).unwrap()));
    w.update(|w, cx| w.focus(&details.read(cx).focus_handle(cx), cx));
    w.simulate_keystrokes("ctrl-c");
    assert_eq!(
        w.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("팩 자리 · 제품")
    );
    w.update(|w, cx| w.focus(&list.read(cx).focus_handle(cx), cx));
    w.simulate_keystrokes("ctrl-c");
    assert_eq!(
        w.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(row.as_ref())
    );
    std::fs::remove_dir_all(product).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
fn narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest(cx: &mut TestAppContext) {
    use gpui::{Modifiers, TextRun, px, size};
    use std::time::Duration;

    let digest = format!("sha256:{}", "abcdef0123456789".repeat(4));
    let pack: SharedString =
        format!("example 1.0.0 · Product · Product location (unverified) · MIT · {digest}").into();
    let detail: SharedString = format!("example 1.0.0 · {digest}").into();
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        let panel = PacksPanel::new(look, 0, cx);
        *panel.rows.borrow_mut() = Arc::from([Item {
            columns: None,
            label: pack.clone(),
            icon: Some(Icon::Warning),
            pack: None,
        }]);
        panel.list.update(cx, |list, cx| list.set_count(1, cx));
        *panel.detail.borrow_mut() = Arc::from([DetailLine {
            field: None,
            text: detail.clone(),
            icon: None,
            heading: false,
            button: None,
        }]);
        panel.details.update(cx, |list, cx| list.set_count(1, cx));
        panel
    });
    w.simulate_resize(size(px(520.), px(380.)));
    let (list, details, metrics) = w.update(|_, cx| {
        let panel = panel.read(cx);
        (
            panel.list.clone(),
            panel.details.clone(),
            panel.look.read(cx).snapshot().metrics,
        )
    });
    for (list, words, has_icon) in [(list, pack, true), (details, detail, false)] {
        w.simulate_mouse_move(gpui::point(px(2.), px(350.)), None, Modifiers::none());
        w.run_until_parked();
        w.update(|w, cx| w.draw(cx).clear(cx));
        let row = w.update(|_, cx| list.read(cx).frame().painted[0].1);
        let selector: &'static str = Box::leak(hbs_ui::text_selector(&words).into_boxed_str());
        let label = w.debug_bounds(selector).unwrap();
        let full_width = w.update(|w, _| {
            w.text_system()
                .shape_line(
                    words.clone(),
                    px(metrics.content_font_size()),
                    &[TextRun {
                        len: words.len(),
                        font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                        ..Default::default()
                    }],
                    None,
                )
                .width
        });
        assert!(label.size.width > px(0.) && label.size.width < full_width);
        let inset = px(metrics.padding());
        assert!(
            label.left() >= row.left() + inset && label.right() <= row.right() - inset + px(1.)
        );
        if has_icon {
            assert!(label.left() >= row.left() + inset + px(metrics.icon_size()));
        }
        w.simulate_mouse_move(label.center(), None, Modifiers::none());
        w.run_until_parked();
        w.update(|w, cx| w.draw(cx).clear(cx));
        w.executor().advance_clock(Duration::from_secs(1));
        w.run_until_parked();
        w.update(|w, cx| w.draw(cx).clear(cx));
        let tooltip = w.debug_bounds("tooltip").expect("whole row text on hover");
        let tooltip_words = w.debug_bounds(selector).unwrap();
        assert!(tooltip.contains(&tooltip_words.center()), "{words}");
        w.update(|w, cx| {
            list.update(cx, |list, cx| list.select(0, cx).unwrap());
            w.focus(&list.read(cx).focus_handle(cx), cx);
        });
        w.simulate_keystrokes("ctrl-c");
        assert_eq!(
            w.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(words.as_ref())
        );
    }
}

#[gpui::test]
fn pack_list_details_and_action_labels_fit_at_ui14(cx: &mut TestAppContext) {
    let font = hbs_ui::metrics::FontSize::new(14).unwrap();
    let label_size = gpui::px(hbs_ui::metrics::UiMetrics::new(font, font).ui_font_size());
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let (panel, w) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| {
                a.set_fonts(font, font, cx);
                a.set_language(lang, cx);
            });
            let mut panel = PacksPanel::new(look.clone(), 0, cx);
            panel.controls = Some(Controls::new(&look, 2, w, cx));
            panel
        });
        w.run_until_parked();
        w.update(|w, cx| w.draw(cx).clear(cx));
        let left = w.debug_bounds(lang.label("text:Packs", "text:팩")).unwrap();
        let right = w
            .debug_bounds(lang.label("text:Details", "text:상세"))
            .unwrap();
        assert!(left.right() <= right.left());
        for index in [2, 3, 0, 1] {
            if index == 0 {
                w.update(|window, cx| panel.update(cx, |p, cx| p.open_install(window, cx)));
                w.run_until_parked();
                w.update(|w, cx| w.draw(cx).clear(cx));
            }
            let (_, id, title) = operations(lang)[index];
            let label = w
                .debug_bounds(Box::leak(format!("{id}-label").into_boxed_str()))
                .unwrap();
            let width = w.update(|w, _| {
                w.text_system()
                    .shape_line(
                        title.into(),
                        label_size,
                        &[gpui::TextRun {
                            len: title.len(),
                            font: gpui::font(hbs_ui::metrics::FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!(label.size.width + gpui::px(1.) >= width, "{title}");
        }
    }
}

#[gpui::test]
fn long_pack_list_shows_its_own_vertical_scrollbar(cx: &mut TestAppContext) {
    let (panel, view) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        PacksPanel::new(look, 0, cx)
    });
    view.simulate_resize(gpui::size(gpui::px(860.), gpui::px(370.)));
    for count in [1, 64, 1] {
        view.update(|_, cx| {
            panel.update(cx, |panel, cx| {
                *panel.rows.borrow_mut() = (0..count)
                    .map(|i| Item {
                        columns: Some((
                            format!("example.pack_{i}").into(),
                            "Product".into(),
                            "Verified".into(),
                        )),
                        label: format!("example.pack_{i}").into(),
                        icon: Some(Icon::Info),
                        pack: None,
                    })
                    .collect();
                panel.list.update(cx, |list, cx| list.set_count(count, cx));
            })
        });
        view.run_until_parked();
        let frame = view.update(|window, cx| {
            window.draw(cx).clear(cx);
            let panel = panel.read(cx);
            assert!(panel.details.read(cx).scrollbar_frame().is_none());
            panel.list.read(cx).scrollbar_frame()
        });
        assert_eq!(
            frame.is_some_and(|f| f.content > f.viewport),
            count > 1,
            "count {count}"
        );
    }
}

/// Package FU3-UI (owner check 3, the mock's toolbar `padding: 0 8px 0 12px` and section rows
/// `padding: 4px 10px`): the title `Packs` stands 12 DIP in from the pack manager's side, and a
/// detail line without a key (a type, `No declared drivers`) starts at the key column of the
/// rows above it. At UI 14 and 18. Catches the title against the edge and the key-less lines
/// 10 DIP left of the keys of before.
#[gpui::test]
fn the_title_and_the_key_less_detail_lines_keep_the_mocks_columns(cx: &mut TestAppContext) {
    use hbs_workspace::{Documents, PackPlaceInputs, Project, ScanLimits};
    let product = hbs_testkit::scratch_dir("packs-detail-columns");
    std::fs::create_dir_all(product.join("example")).unwrap();
    std::fs::write(
        product.join("example").join("pack.toml"),
        "id='example'
version='1.0.0'
host_api='^1'
license='MIT'
files=['pack.toml','marker.type.toml']
[[type]]
file='marker.type.toml'
",
    )
    .unwrap();
    std::fs::write(
        product.join("example").join("marker.type.toml"),
        "type='example.marker@1'
per_channel=false
safe='none'
[verb.mark]
effect='stimulate'
[twin]
state={}
[twin.verb.mark]
set={}
",
    )
    .unwrap();
    for base in [14, 18] {
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let places = PackPlaceInputs::new(Arc::from(product.as_path()));
        let registries = cx.new(|cx| Registries::new(places, project, documents, cx));
        let station = cx.new(|cx| Station::new(None, cx));
        let (panel, w) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| {
                let font = hbs_ui::metrics::FontSize::new(base).unwrap();
                a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx);
                a.set_language(hbs_ui::UiLanguage::English, cx);
            });
            let mut p = PacksPanel::new(look, 0, cx);
            p.bind(station, registries, w, cx);
            p
        });
        w.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(900.)));
        w.run_until_parked();
        let list = w.update(|_, cx| panel.read(cx).list.clone());
        w.update(|_, cx| list.update(cx, |l, cx| l.select(0, cx).unwrap()));
        w.run_until_parked();
        w.update(|w, cx| w.draw(cx).clear(cx));
        let scale = base as f32 / 14.;
        let manager = w.debug_bounds("pack-manager").unwrap();
        let title = w.debug_bounds("text:Packs").unwrap();
        assert!(
            (title.left() - manager.left() - gpui::px(12. * scale)).abs() <= gpui::px(0.5),
            "{title:?} in {manager:?}"
        );
        let lines: Vec<_> = w.update(|_, cx| {
            panel
                .read(cx)
                .detail
                .borrow()
                .iter()
                .map(|line| line.text.clone())
                .collect()
        });
        let key = w.debug_bounds("text:Pack location").unwrap();
        for text in ["example.marker@1", "No declared drivers"] {
            let index = lines.iter().position(|line| line.as_ref() == text).unwrap();
            let selector: &'static str =
                Box::leak(format!("pack-detail-line-{index}").into_boxed_str());
            let line = w.debug_bounds(selector).unwrap();
            assert!(
                (line.left() - key.left()).abs() <= gpui::px(0.5),
                "{text}: {line:?} against the key {key:?} at UI {base}"
            );
        }
    }
    std::fs::remove_dir_all(product).unwrap_or_else(|error| panic!("{error:?}"));
}

/// Package FU3-UI (U2, BOARD 5): each permission button that is off says its own reason, on
/// the button (its unavailable reason, the tooltip) and in the line under the row; two off
/// buttons with different reasons show two lines, and two with the same reason one line, as
/// `ux.md` 3 says (`같은 이유는 한 번 표시한다`). Catches a line that gives only one button's
/// reason while the other's differs, and a button whose own reason is not on it.
#[gpui::test]
fn each_off_permission_button_says_its_own_reason(cx: &mut TestAppContext) {
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look.clone(), 0, cx);
        p.controls = Some(Controls::new(&look, 2, w, cx));
        p
    });
    w.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(700.)));
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let c = p.controls.as_ref().unwrap();
            c.folder
                .update(cx, |v, cx| v.set_value(FOLDER, w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    w.update(|w, cx| w.draw(cx).clear(cx));
    // The same reason for both: on each button, and one line.
    let first = "쓸 수 없음(선택한 폴더의 검사 결과 필요)";
    for selector in [
        "pack-enable-unavailable:쓸 수 없음(선택한 폴더의 검사 결과 필요)",
        "pack-disable-unavailable:쓸 수 없음(선택한 폴더의 검사 결과 필요)",
        "text:쓸 수 없음(선택한 폴더의 검사 결과 필요)",
    ] {
        assert!(w.debug_bounds(selector).is_some(), "{selector}");
    }
    let reasons = w.update(|_, cx| panel.read(cx).reasons.clone());
    assert_eq!(
        (reasons[2].as_deref(), reasons[3].as_deref()),
        (Some(first), Some(first))
    );
    // One line under the row (C-F12 of the independent review of FU3: the same reason twice
    // passed before, the text's bounds being there either way).
    assert!(w.debug_bounds("pack-permission-reason-0").is_some());
    assert!(
        w.debug_bounds("pack-permission-reason-1").is_none(),
        "the same reason is shown twice"
    );
    // Different reasons: the pack id is not typed for [허용], there is no grant to revoke.
    let mut ungranted = report();
    ungranted.grant = None;
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(ungranted, cx)));
    w.run_until_parked();
    w.update(|w, cx| w.draw(cx).clear(cx));
    for selector in [
        "pack-enable-unavailable:쓸 수 없음(표시한 팩 id 입력 필요 · 다음 할 일: 팩 id를 그대로 입력: example)",
        "pack-disable-unavailable:쓸 수 없음(선택한 폴더의 허용 기록 없음)",
        "text:쓸 수 없음(표시한 팩 id 입력 필요 · 다음 할 일: 팩 id를 그대로 입력: example)",
        "text:쓸 수 없음(선택한 폴더의 허용 기록 없음)",
        "pack-permission-reason-0",
        "pack-permission-reason-1",
    ] {
        assert!(w.debug_bounds(selector).is_some(), "{selector}");
    }
}

/// Package CSVD-G (the pack manager's part of `DRAFT-REV` R-07): a chosen pack with a CSV map
/// says it in its detail, with the commands the map declares and a type an entry names that the
/// pack does not give, with the pack that gives it. A pack without a map has no such line.
/// Catches a map left unsaid, a count of the registry's index (an entry it leaves out is still
/// one of the map) and an outer type without its pack.
#[gpui::test]
fn a_chosen_packs_csv_map_is_said_in_its_detail(cx: &mut TestAppContext) {
    use hbs_workspace::{Documents, PackPlaceInputs, Project, ScanLimits};
    let product = hbs_testkit::scratch_dir("packs-csv-map");
    let pack = product.join("example");
    std::fs::create_dir_all(&pack).unwrap();
    std::fs::write(
        pack.join("pack.toml"),
        "id='example'
version='1.0.0'
host_api='^1'
license='MIT'
files=['pack.toml','marker.type.toml','csv-map.toml']
[[type]]
file='marker.type.toml'
",
    )
    .unwrap();
    std::fs::write(
        pack.join("marker.type.toml"),
        "type='example.marker@1'
per_channel=false
safe='none'
[verb.mark]
effect='stimulate'
[twin]
state={}
[twin.verb.mark]
set={}
",
    )
    .unwrap();
    std::fs::write(
        pack.join("csv-map.toml"),
        "version=1
[[command]]
names=['Mark']
kind='action'
type='example.marker@1'
member='mark'
role='fixed:main'
params={}
[[command]]
names=['Other']
kind='action'
type='other.thing@2'
member='go'
role='fixed:main'
params={}
",
    )
    .unwrap();
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let places = PackPlaceInputs::new(Arc::from(product.as_path()));
    let registries = cx.new(|cx| Registries::new(places, project, documents, cx));
    let station = cx.new(|cx| Station::new(None, cx));
    for (language, line) in [
        (
            hbs_ui::UiLanguage::Korean,
            "대응표: 명령 2개 · 바깥 타입 other.thing@2(선택된 팩 없음)",
        ),
        (
            hbs_ui::UiLanguage::English,
            "CSV map: 2 commands · outer type other.thing@2 (no selected pack)",
        ),
    ] {
        let (panel, w) = cx.add_window_view(|w, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(w, cx));
            look.update(cx, |a, cx| a.set_language(language, cx));
            let mut p = PacksPanel::new(look, 0, cx);
            p.bind(station.clone(), registries.clone(), w, cx);
            p
        });
        w.run_until_parked();
        let list = w.update(|_, cx| panel.read(cx).list.clone());
        let index = w.update(|_, cx| {
            panel
                .read(cx)
                .rows
                .borrow()
                .iter()
                .position(|row| row.label.starts_with("example 1.0.0"))
                .unwrap()
        });
        w.update(|_, cx| list.update(cx, |l, cx| l.select(index, cx).unwrap()));
        w.run_until_parked();
        let detail: Vec<String> = w.update(|_, cx| {
            panel
                .read(cx)
                .detail
                .borrow()
                .iter()
                .map(|r| r.text.to_string())
                .collect()
        });
        assert!(detail.iter().any(|text| text == line), "{detail:?}");
    }
    std::fs::remove_dir_all(product).unwrap_or_else(|error| panic!("{error:?}"));
}

/// The hand-written table of `hbs_schema` (package PKG-HINT-G) that the command line's tests
/// read too: `(name, english step, korean step)`.
fn next_step_table() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut lines = include_str!("../../../hbs_schema/src/next_step/cases.txt")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let mut cases = Vec::new();
    while let Some(name) = lines.next() {
        let name = name.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        let english = lines.next().unwrap().strip_prefix("en: ").unwrap();
        let korean = lines.next().unwrap().strip_prefix("ko: ").unwrap();
        cases.push((name, english, korean));
    }
    cases
}

/// One situation of the table as the pack manager meets it: the operation, the reported place
/// and folder, whether the pack declares an interpreter, the project the requests carry, the
/// user pack place the assembly gave, the typed id and interpreter path, and the reason of the
/// off button in English and Korean.
struct Situation {
    op: Op,
    place: ReportPlace,
    folder: &'static str,
    python: bool,
    project: bool,
    user: bool,
    id: &'static str,
    interpreter: &'static str,
    reason: (&'static str, &'static str),
}

fn situation(name: &str) -> Situation {
    const SOURCE: &str = r"C:\EXAMPLE\source\relay";
    const USER_FOLDER: &str = r"C:\EXAMPLE\user\example.relay\1.2.3";
    const PLACE: (&str, &str) = (
        "user or project pack location required",
        "사용자 또는 프로젝트 팩 자리 필요",
    );
    const DEVELOP: (&str, &str) = (
        "only packs in the current project can be marked as in development",
        "현재 프로젝트의 팩만 개발 중으로 지정할 수 있음",
    );
    const INTERPRETER: (&str, &str) = (
        "explicit path must match the declared interpreter",
        "인터프리터 선언과 명시한 경로가 일치해야 함",
    );
    let base = Situation {
        op: Op::Enable,
        place: ReportPlace::Input,
        folder: SOURCE,
        python: true,
        project: true,
        user: true,
        id: "example.relay",
        interpreter: "",
        reason: PLACE,
    };
    match name {
        "outside-enable" => base,
        "outside-enable-unknown-project" => Situation {
            folder: r"C:\EXAMPLE dir\relay",
            python: false,
            project: false,
            ..base
        },
        "outside-enable-no-user-place" => Situation {
            user: false,
            ..base
        },
        "outside-develop" => Situation {
            op: Op::Develop,
            project: false,
            ..base
        },
        "develop-user" => Situation {
            op: Op::Develop,
            place: ReportPlace::User,
            folder: USER_FOLDER,
            reason: DEVELOP,
            ..base
        },
        "develop-user-unknown-project" => Situation {
            op: Op::Develop,
            place: ReportPlace::User,
            folder: USER_FOLDER,
            python: false,
            project: false,
            reason: DEVELOP,
            ..base
        },
        "interpreter-missing" => Situation {
            place: ReportPlace::User,
            folder: USER_FOLDER,
            reason: INTERPRETER,
            ..base
        },
        "interpreter-extra" => Situation {
            op: Op::Develop,
            place: ReportPlace::Project,
            folder: r"C:\EXAMPLE\project\.hbstudio\packs\example.relay",
            python: false,
            interpreter: r"C:\EXAMPLE\python.exe",
            reason: INTERPRETER,
            ..base
        },
        "confirmation" => Situation {
            place: ReportPlace::User,
            folder: USER_FOLDER,
            python: false,
            id: "other",
            reason: ("enter the displayed pack ID", "표시한 팩 id 입력 필요"),
            ..base
        },
        other => panic!("no situation for the case {other}"),
    }
}

/// The off reason the panel gives for `s`, in `lang`, after the person typed what `s` says and
/// the engine reported `s`'s pack.
fn off_reason(
    panel: &Entity<PacksPanel>,
    w: &mut gpui::VisualTestContext,
    s: &Situation,
    lang: hbs_ui::UiLanguage,
) -> String {
    w.update(|_, cx| {
        let look = panel.read(cx).look.clone();
        look.update(cx, |a, cx| a.set_language(lang, cx));
    });
    w.run_until_parked();
    // The folder and the interpreter first: a change of either drops the report and the id.
    type_in(panel, w, folder_of, s.folder);
    type_in(panel, w, interpreter_of, s.interpreter);
    let mut r = report();
    r.pin.id = "example.relay".into();
    r.pin.version = "1.2.3".into();
    r.folder = s.folder.into();
    r.place = Known::Known(s.place);
    r.state = Known::Known(ReportState::NotEnabled);
    r.grant = None;
    r.inspection.as_mut().unwrap().needs_interpreter = s.python;
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.project = s.project.then(|| PathBuf::from(r"C:\EXAMPLE\project"));
            p.set_user_pack_place(
                s.user
                    .then(|| Arc::from(std::path::Path::new(r"C:\EXAMPLE\user"))),
                cx,
            );
            p.show_report(r, cx);
        })
    });
    w.run_until_parked();
    type_in(panel, w, id_of, s.id);
    w.update(|_, cx| panel.read(cx).action(s.op, lang, cx).unwrap_err())
}

fn id_of(c: &Controls) -> &Entity<TextInput> {
    &c.id
}

/// Package PKG-HINT-G (R-11, J172): each off reason the person can fix carries the next step,
/// and that step is the one the command line and the engine name for the same refusal: the
/// table `hbs_cli`'s test holds the command line's words to, in both languages. The cases cover
/// a folder in no place (with and without a project, without a user place, for development),
/// development of a user-place pack (with and without a project), both interpreter mismatches and
/// a wrong id; the reason before the step is the panel's own and stays. Catches a step the panel
/// words itself, another project place or version folder than the engine's, the user place
/// offered to `dev`, the declared interpreter left out, and a reason replaced by its step.
#[gpui::test]
fn each_off_reason_a_person_can_fix_names_the_command_line_s_next_step(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let cases = next_step_table();
    assert_eq!(cases.len(), 9, "the table's cases");
    for (name, english, korean) in cases {
        let s = situation(name);
        for (lang, mark, reason, step) in [
            (
                hbs_ui::UiLanguage::English,
                " · Next step: ",
                s.reason.0,
                english,
            ),
            (
                hbs_ui::UiLanguage::Korean,
                " · 다음 할 일: ",
                s.reason.1,
                korean,
            ),
        ] {
            let text = off_reason(&panel, w, &s, lang);
            assert_eq!(
                text.split_once(mark),
                Some((reason, step)),
                "{name} {lang:?}"
            );
        }
    }
    // The button carries it as its unavailable reason (the button and the line under it).
    let reasons = w.update(|_, cx| panel.read(cx).reasons.clone());
    assert_eq!(
        reasons[2].as_deref(),
        Some("쓸 수 없음(표시한 팩 id 입력 필요 · 다음 할 일: 팩 id를 그대로 입력: example.relay)")
    );
}

/// Package PKG-HINT-G: an off reason nothing in a next step can fix stands alone, as the
/// engine's refusal does: a disable in no place (nothing to revoke there), an archive (installed
/// before it is permitted), a product pack, and a report without an inspection (what the pack
/// declares is not known). Catches a step invented for them.
#[gpui::test]
fn an_off_reason_with_nothing_to_do_next_has_no_step(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let place = "사용자 또는 프로젝트 팩 자리 필요";
    let mut disable = situation("outside-enable");
    disable.op = Op::Disable;
    assert_eq!(
        off_reason(&panel, w, &disable, hbs_ui::UiLanguage::Korean),
        place
    );
    let mut archive = situation("outside-enable");
    archive.folder = r"C:\EXAMPLE\relay.zip";
    assert_eq!(
        off_reason(&panel, w, &archive, hbs_ui::UiLanguage::Korean),
        place
    );
    let mut product = situation("outside-enable");
    product.place = ReportPlace::Product;
    assert_eq!(
        off_reason(&panel, w, &product, hbs_ui::UiLanguage::Korean),
        place
    );
    // Without an inspection: the same place refusal, from the report the panel shows.
    type_in(&panel, w, folder_of, r"C:\EXAMPLE\source\relay");
    let mut unread = report();
    unread.folder = r"C:\EXAMPLE\source\relay".into();
    unread.place = Known::Known(ReportPlace::Input);
    unread.inspection = None;
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(unread, cx)));
    w.run_until_parked();
    assert_eq!(
        w.update(|_, cx| panel.read(cx).action(Op::Enable, KOREAN, cx).unwrap_err()),
        place
    );
}

/// Package UXR-TEST (`ux.md` 2.1.3 「행의 동작과 문맥 메뉴」, ACC-7.38): a pack row's context menu
/// holds the detail's [허용] and [허용 해제] and the More menu's three, each off with its button's own
/// reason; choosing an item that is off does nothing, and [허용 해제] on asks the same
/// confirmation as its button. Catches a menu item on while its button is off, a reason other
/// than the button's, and an item that skips the confirmation.
#[gpui::test]
fn a_pack_rows_menu_holds_the_detail_and_more_actions_with_their_reasons(cx: &mut TestAppContext) {
    let (panel, w) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        let mut p = PacksPanel::new(look.clone(), 0, cx);
        p.controls = Some(Controls::new(&look, 2, w, cx));
        p
    });
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            let c = p.controls.as_ref().unwrap();
            c.folder
                .update(cx, |v, cx| v.set_value(FOLDER, w, cx))
                .unwrap();
        })
    });
    w.run_until_parked();
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
    w.run_until_parked();
    let labels = w.update(|_, cx| panel.read(cx).row_menu_labels(cx));
    let reasons = w.update(|_, cx| panel.read(cx).reasons.clone());
    let typed_id = reasons[2].clone();
    assert!(typed_id.is_some());
    assert_eq!(
        labels,
        [
            ("허용".into(), typed_id.clone()),
            ("허용 해제".into(), None),
            ("개발 중으로 지정".into(), typed_id),
            ("적합성 시험".into(), reasons[5].clone()),
            ("새로 고침".into(), None),
        ]
    );
    let confirmations: Rc<RefCell<Vec<PackConfirmation>>> = Rc::default();
    let sink = confirmations.clone();
    w.update(|_, cx| {
        cx.subscribe(&panel, move |_, c: &PackConfirmation, _| {
            sink.borrow_mut().push(c.clone())
        })
        .detach()
    });
    w.update(|_, cx| panel.update(cx, |p, cx| p.row_menu_chosen(0, cx)));
    w.run_until_parked();
    assert!(
        confirmations.borrow().is_empty(),
        "an off item does nothing"
    );
    w.update(|_, cx| panel.update(cx, |p, cx| p.row_menu_chosen(1, cx)));
    w.run_until_parked();
    assert_eq!(confirmations.borrow().len(), 1, "[허용 해제] asks first");
}

/// Package UXR-W3H (`hbs_view_packs.md` 「템플릿과 벤치 설정 마법사」, ACC-7.41): the wizard's
/// [Allow…] fills the panel's folder, empties its id field, asks only an inspection, and once
/// that folder's report is shown says to type the pack id and reports [`AllowReady`]; no allow
/// is asked and no confirmation opens until the person types the id and presses [Allow]. A
/// template request without an open project or while a request waits asks nothing and says
/// why. Catches an allow entry that fills the id or opens the confirmation itself, an allow
/// ready for another folder's report, and a template request without a project.
#[gpui::test]
fn the_wizards_allow_entry_waits_for_the_typed_id_and_its_confirmation(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let ready = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = ready.clone();
    w.update(|_, cx| {
        cx.subscribe(&panel, move |_, e: &crate::AllowReady, _| {
            sink.borrow_mut().push(e.folder.clone())
        })
        .detach();
    });
    let folder: Arc<Path> = Arc::from(Path::new(FOLDER));
    w.update(|w, cx| {
        panel.update(cx, |p, cx| {
            p.controls
                .as_ref()
                .unwrap()
                .id
                .update(cx, |v, cx| v.set_value("typed before", w, cx))
                .unwrap();
            p.allow_folder(folder.clone(), w, cx);
        })
    });
    w.run_until_parked();
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            let c = p.controls.as_ref().unwrap();
            assert_eq!(c.folder.read(cx).value(), FOLDER);
            assert_eq!(c.id.read(cx).value(), "");
            assert!(p.confirmation.is_none());
            assert!(!p.busy, "no engine here: nothing was sent");
            // Another folder's report: not the allow's.
            let mut other = report();
            other.folder = "C:/example/project/packs/other".into();
            p.show_report(other, cx);
        })
    });
    w.run_until_parked();
    assert!(ready.borrow().is_empty());
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
    w.run_until_parked();
    assert_eq!(ready.borrow().as_slice(), std::slice::from_ref(&folder));
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            assert_eq!(
                p.message_in(KOREAN),
                Some("허용하려면 팩 id를 그대로 입력: example")
            );
            assert!(p.confirmation.is_none());
            // The id typed is the person's: until then [Allow] says why.
            assert!(p.action(Op::Enable, KOREAN, cx).is_err());
        })
    });
    // A template request with no open project asks nothing.
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            let refused = p
                .place_template(Arc::from(Path::new("C:/example/templates/scpi_supply")), cx)
                .unwrap_err();
            assert_eq!(refused.korean, "열린 폴더 없음");
            p.project = Some(PathBuf::from("C:/example/project"));
            p.busy = true;
            let refused = p
                .place_template(Arc::from(Path::new("C:/example/templates/scpi_supply")), cx)
                .unwrap_err();
            assert_eq!(refused.korean, "요청 응답 대기 중");
            // Fix round 1, F3: a template request that waits for the session is not
            // overwritten by a second one, and the panel's own requests wait for it too.
            p.busy = false;
            p.pending_template = Some((
                Arc::from(Path::new("C:/example/templates/scpi_supply")),
                PackAction {
                    operation: Known::Known(Op::Template),
                    folder: "C:/example/templates/scpi_supply".into(),
                    project: Some("C:/example/project".into()),
                    interpreter: None,
                    expected: None,
                    confirmation: None,
                    revoke: None,
                    expected_digest: None,
                },
            ));
            let refused = p
                .place_template(Arc::from(Path::new("C:/example/templates/scpi_serial")), cx)
                .unwrap_err();
            assert_eq!(refused.korean, "요청 응답 대기 중");
            assert_eq!(
                p.pending_template.as_ref().map(|(f, _)| f.to_path_buf()),
                Some(PathBuf::from("C:/example/templates/scpi_supply"))
            );
            assert_eq!(
                p.action(Op::Inspect, KOREAN, cx).unwrap_err(),
                "요청 응답 대기 중"
            );
        })
    });
}

type Seen<T> = Rc<RefCell<Vec<T>>>;
/// The pack of `folder` chosen in the list (its row's event sets this), or none.
fn choose(panel: &Entity<PacksPanel>, w: &mut gpui::VisualTestContext, folder: Option<&str>) {
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.chosen = folder.map(str::to_owned);
            p.refresh_buttons(cx);
        })
    });
}
fn allow_events(
    panel: &Entity<PacksPanel>,
    w: &mut gpui::VisualTestContext,
) -> (Seen<Arc<Path>>, Seen<PackConfirmation>) {
    let (ready, asked) = (Rc::<RefCell<_>>::default(), Rc::<RefCell<_>>::default());
    let (r, a): (Rc<RefCell<Vec<_>>>, Rc<RefCell<Vec<_>>>) = (ready.clone(), asked.clone());
    w.update(|_, cx| {
        cx.subscribe(panel, move |_, e: &crate::AllowReady, _| {
            r.borrow_mut().push(e.folder.clone())
        })
        .detach();
        cx.subscribe(panel, move |_, c: &PackConfirmation, _| {
            a.borrow_mut().push(c.clone())
        })
        .detach();
    });
    (ready, asked)
}

/// Package UXR-W3O (ACC-7.50, `ux.md` 2.4): [Allow] without an inspection asks the inspection
/// and nothing else. With its answer shown the id field waits ([`AllowReady`], the message);
/// nothing is confirmed or sent, even with the id typed before, until the person presses [Allow]
/// and confirms. An inspection that says the pack cannot be allowed ends there with its reason,
/// and another choice in between ends the flow. Catches an allow that goes on by itself (the
/// confirmation opened by the answer), an allow request made without the inspection, and a flow
/// that another folder's answer carries on.
#[gpui::test]
fn an_allow_without_an_inspection_inspects_first_and_then_waits_for_the_person(
    cx: &mut TestAppContext,
) {
    let (panel, w) = panel_in(cx);
    let (ready, asked) = allow_events(&panel, w);
    type_in(&panel, w, folder_of, FOLDER);
    type_in(&panel, w, interpreter_of, "C:/example/runtime.exe");
    type_in(&panel, w, id_of, "example");
    choose(&panel, w, Some(FOLDER));
    let press = |w: &mut gpui::VisualTestContext, op: Op| {
        w.update(|_, cx| panel.update(cx, |p, cx| p.request(op, cx)));
        w.run_until_parked();
    };
    for op in [Op::Enable, Op::Develop] {
        press(w, op);
        w.update(|_, cx| {
            assert_eq!(panel.read(cx).flow, Some(op));
            assert!(panel.read(cx).confirmation.is_none());
        });
        w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
        w.run_until_parked();
        assert_eq!(ready.borrow().as_slice(), [Arc::from(Path::new(FOLDER))]);
        assert!(asked.borrow().is_empty(), "{op:?} confirmed by the answer");
        w.update(|_, cx| {
            let p = panel.read(cx);
            assert_eq!(
                p.message_in(KOREAN),
                Some("허용하려면 팩 id를 그대로 입력: example")
            );
            assert!(p.confirmation.is_none() && p.flow.is_none() && !p.busy);
        });
        // The report shown again (a language change) is no second answer.
        w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
        w.run_until_parked();
        assert_eq!(ready.borrow_mut().drain(..).count(), 1);
        w.update(|_, cx| panel.update(cx, |p, cx| p.invalidate(cx)));
    }
    // The person's press now opens the confirmation.
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
    press(w, Op::Enable);
    assert_eq!(asked.borrow_mut().drain(..).count(), 1);
    // A pack in no place: its reason, and no id to type.
    w.update(|_, cx| panel.update(cx, |p, cx| p.invalidate(cx)));
    press(w, Op::Enable);
    let mut outside = report();
    outside.place = Known::Known(ReportPlace::Input);
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(outside, cx)));
    w.run_until_parked();
    w.update(|_, cx| {
        let p = panel.read(cx);
        assert!(
            p.message_in(KOREAN)
                .is_some_and(|m| m.starts_with("사용자 또는 프로젝트 팩 자리 필요")),
            "{:?}",
            p.message_in(KOREAN)
        );
    });
    assert!(ready.borrow().is_empty() && asked.borrow().is_empty());
    // Another choice in between: the flow is over.
    w.update(|_, cx| panel.update(cx, |p, cx| p.invalidate(cx)));
    press(w, Op::Enable);
    w.update(|_, cx| panel.update(cx, |p, cx| p.invalidate(cx)));
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
    w.run_until_parked();
    assert!(ready.borrow().is_empty() && asked.borrow().is_empty());
}

/// Package UXR-W3O (ACC-7.50): a pack changed since it was allowed whose grant holds no digest
/// per file says both pack digests and that the changed files are unknown, in both languages,
/// never that none changed; the confirmation says it too, and [Allow again…] is [Allow]: off with
/// its reason until the id is typed, and then the same confirmation. A pack in another state has
/// no such group. Catches the missing list drawn as "no file changed" or left out, an [Allow
/// again…] that skips the typed id, and a confirmation that does not say the pack changed.
#[gpui::test]
fn a_changed_pack_without_file_digests_says_unknown_and_is_allowed_again_as_any(
    cx: &mut TestAppContext,
) {
    let (panel, w) = panel_in(cx);
    let (_, asked) = allow_events(&panel, w);
    type_in(&panel, w, folder_of, FOLDER);
    type_in(&panel, w, interpreter_of, "C:/example/runtime.exe");
    let mut changed = report();
    changed.state = Known::Known(ReportState::Changed);
    changed.pin.digest = format!("sha256:{}", "c".repeat(64));
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(changed.clone(), cx)));
    w.run_until_parked();
    let (then, now) = ("a".repeat(64), "c".repeat(64));
    let lines = w.update(|_, cx| {
        let detail = panel.read(cx).detail.borrow().clone();
        detail
            .iter()
            .map(|line| line.text.clone())
            .collect::<Vec<_>>()
    });
    let at = lines.iter().position(|l| l == "허용 뒤 바뀐 것").unwrap();
    assert_eq!(lines[at - 1], "허용 뒤 바뀜", "right under the state");
    assert_eq!(
        lines[at + 1..at + 4],
        [
            format!("팩 다이제스트 · 허용 때 sha256:{then} · 지금 sha256:{now}"),
            "바뀐 파일 · 알 수 없음(이 허용 기록에 파일별 다이제스트 없음)".to_owned(),
            "다시 허용하려면 팩 id를 그대로 입력: example".to_owned(),
        ]
    );
    let english = report_rows(
        hbs_ui::UiLanguage::English,
        &changed,
        Some(&mut Layout::default()),
    );
    for line in [
        "Changed since allowed".to_owned(),
        format!("Pack digest · When allowed sha256:{then} · Now sha256:{now}"),
        "Changed files · Unknown (this grant holds no digest per file)".to_owned(),
        "To allow again, type the pack id as shown: example".to_owned(),
    ] {
        assert!(english.iter().any(|(l, _)| *l == line), "{line}");
    }
    // The button of the group's last line is off with [Allow]'s reason.
    w.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(700.)));
    w.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        w.debug_bounds(
            "pack-allow-again-unavailable:쓸 수 없음(표시한 팩 id 입력 필요 · 다음 할 일: 팩 id를 그대로 입력: example)"
        )
        .is_some()
    );
    type_in(&panel, w, id_of, "example");
    w.update(|w, cx| w.draw(cx).clear(cx));
    let button = w.debug_bounds("pack-allow-again-label").unwrap();
    w.simulate_click(button.center(), gpui::Modifiers::none());
    w.run_until_parked();
    let confirmation = asked.borrow_mut().pop().expect("the confirmation");
    assert_eq!(
        confirmation.action.operation,
        Known::Known(Op::Enable),
        "the allow's own request"
    );
    let text = confirmation.text_in(KOREAN);
    let line = |words: &str| text.lines().position(|l| l.starts_with(words));
    assert!(
        line("바뀐 파일 · 알 수 없음(") < line("라이선스 · "),
        "{text}"
    );
    assert!(line("바뀐 파일 · 알 수 없음(").is_some(), "{text}");
    w.update(|_, cx| assert!(!panel.read(cx).busy, "nothing sent before the answer"));
    // A list without a file beside a pack digest that differs names nothing: unknown too.
    let mut empty = changed.clone();
    empty.changes = Some((Vec::new(), 0));
    let names_none =
        "바뀐 파일 · 알 수 없음(이 허용 기록의 파일별 다이제스트가 바뀐 파일을 대지 않음)";
    assert!(
        report_rows(KOREAN, &empty, Some(&mut Layout::default()))
            .iter()
            .any(|(line, _)| line == names_none)
    );
    assert!(confirmation_text(KOREAN, &empty, None).contains(names_none));
    // A pack still as allowed has no such group and no such line.
    let same = report_rows(KOREAN, &report(), Some(&mut Layout::default()));
    assert!(same.iter().all(|(l, _)| !l.contains("허용 뒤 바뀐")));
    assert!(!confirmation_text(KOREAN, &report(), None).contains("바뀐 파일"));
}

/// Package UXR-W3O: each reason a conformance test is off, in the panel's words: a waiting
/// request, a run in progress (also before any inspection), a zip, files that cannot be read, a
/// declared interpreter without a path (with the next step), and no engine session. A pack that
/// is not allowed is no reason, nor is the pack id. Catches a test on in one of those states, one
/// off for want of a permission, and the run that goes unseen without an inspection.
#[gpui::test]
fn a_conformance_test_that_is_off_says_why(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let reason = |w: &mut gpui::VisualTestContext| {
        w.update(|_, cx| {
            panel.update(cx, |p, cx| p.refresh_buttons(cx));
            panel.read(cx).reasons[5].as_ref().map(|r| r.to_string())
        })
    };
    let show = |w: &mut gpui::VisualTestContext, r: PackReport| {
        w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(r, cx)));
        w.run_until_parked();
    };
    type_in(&panel, w, folder_of, FOLDER);
    assert_eq!(
        reason(w).as_deref(),
        Some("쓸 수 없음(선택한 폴더의 검사 결과 필요)"),
        "a typed folder is inspected by the dialog alone"
    );
    choose(&panel, w, Some(FOLDER));
    assert_eq!(reason(w), None, "the inspection comes first");
    w.update(|_, cx| panel.update(cx, |p, cx| p.set_run_active(true, cx)));
    assert_eq!(
        reason(w).as_deref(),
        Some("쓸 수 없음(다른 실행이 진행 중임)")
    );
    let words = w
        .update(|_, cx| panel.read(cx).conformance_reason(cx))
        .unwrap();
    assert_eq!(words.english, "another run is in progress");
    show(w, report());
    assert_eq!(
        reason(w).as_deref(),
        Some("쓸 수 없음(다른 실행이 진행 중임)")
    );
    w.update(|_, cx| panel.update(cx, |p, cx| p.set_run_active(false, cx)));
    let mut not_allowed = report();
    not_allowed.state = Known::Known(ReportState::NotEnabled);
    not_allowed.grant = None;
    not_allowed.inspection.as_mut().unwrap().needs_interpreter = false;
    show(w, not_allowed.clone());
    assert_eq!(
        reason(w).as_deref(),
        Some("쓸 수 없음(엔진 세션 연결 없음)")
    );
    let mut no_path = not_allowed.clone();
    no_path.inspection.as_mut().unwrap().needs_interpreter = true;
    show(w, no_path);
    let said = reason(w).unwrap();
    assert!(
        said.starts_with("쓸 수 없음(선언한 인터프리터의 경로 없음 · 다음 할 일: 이 팩이 선언한 인터프리터: python."),
        "{said}"
    );
    let mut unreadable = report();
    unreadable.inspection = None;
    show(w, unreadable);
    assert_eq!(
        reason(w).as_deref(),
        Some("쓸 수 없음(팩 파일을 읽을 수 없음)")
    );
    w.update(|_, cx| panel.update(cx, |p, _| p.busy = true));
    assert_eq!(reason(w).as_deref(), Some("쓸 수 없음(요청 응답 대기 중)"));
    w.update(|_, cx| panel.update(cx, |p, _| p.busy = false));
    choose(&panel, w, None);
    type_in(&panel, w, folder_of, ZIP);
    type_in(
        &panel,
        w,
        expected_of,
        &format!("sha256:{}", "a".repeat(64)),
    );
    let mut zip = not_allowed;
    zip.folder = ZIP.into();
    zip.place = Known::Known(ReportPlace::Input);
    show(w, zip);
    assert_eq!(
        reason(w).as_deref(),
        Some("쓸 수 없음(zip은 설치한 뒤에 시험함)")
    );
}

/// Package UXR-W3O: the message of a conformance test that runs stays over another choice in the
/// panel, and one whose answer was lost is an unknown outcome, never a failed test. Catches a
/// lost answer worded as a failure, and a running test that a chosen pack hides.
#[gpui::test]
fn a_running_conformance_test_stays_said_and_a_lost_answer_is_unknown(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let pin = report().pin;
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.testing = Some(crate::conformance::running(Some(&pin)));
            p.invalidate(cx);
            assert_eq!(p.message_in(KOREAN), Some("적합성 시험 중 · example 1.0.0"));
            assert_eq!(
                p.message_in(hbs_ui::UiLanguage::English),
                Some("Conformance test running · example 1.0.0")
            );
        })
    });
    let lost = crate::conformance::ended(Some(&pin), &Err(hbs_station::ClientError::NotReady));
    assert!(
        lost.korean
            .starts_with("적합성 시험 · example 1.0.0 · 결과 불명 · "),
        "{}",
        lost.korean
    );
    assert!(
        lost.english
            .starts_with("Conformance test · example 1.0.0 · Outcome unknown · "),
        "{}",
        lost.english
    );
}

const OTHER: &str = "C:/example/downloads/other";

/// Fix round 1, F1: with pack A chosen in the list and another folder B left in the install
/// dialog's field, everything of the details is A's: [Allow], the marking as in development and
/// the conformance test inspect A first, [Inspect folder] at the head inspects A without the
/// digest typed for B, and a relative path or a zip left there turns none of them off. The
/// dialog's own two buttons stay B's. B inspected there ends the choice of A, so that the
/// details and their buttons are never of two packs; B left uninspected with no pack chosen is
/// asked nothing by them. Catches an operation under A's name that goes to B (a program started,
/// a level recorded, an id asked of another pack), and a chosen pack hindered by what was typed.
#[gpui::test]
fn the_details_operations_are_the_chosen_packs_whatever_the_dialog_holds(cx: &mut TestAppContext) {
    let (panel, w) = panel_in(cx);
    let asked = |w: &mut gpui::VisualTestContext, op: Op| {
        w.update(|_, cx| {
            panel
                .read(cx)
                .action(op, KOREAN, cx)
                .map(|a| (a.operation, a.folder, a.expected_digest))
        })
    };
    let head = |w: &mut gpui::VisualTestContext| {
        w.update(|_, cx| {
            panel
                .read(cx)
                .inspect_chosen_action(KOREAN, cx)
                .map(|a| (a.operation, a.folder, a.expected_digest))
        })
    };
    let inspects_a = Ok((Known::Known(Op::Inspect), FOLDER.to_owned(), None));
    for typed in [OTHER, "relative/other", ZIP, FOLDER] {
        type_in(&panel, w, folder_of, typed);
        type_in(&panel, w, expected_of, "not a digest");
        choose(&panel, w, Some(FOLDER));
        for op in [Op::Enable, Op::Develop, Op::Test] {
            assert_eq!(asked(w, op), inspects_a, "{op:?} with {typed}");
        }
        assert_eq!(head(w), inspects_a, "{typed}");
        w.update(|_, cx| {
            let p = panel.read(cx);
            assert_eq!(p.header_reason, None, "{typed}");
            assert_eq!(p.reasons[5], None, "{typed}");
            assert_eq!(p.conformance_reason(cx), None, "{typed}");
        });
        type_in(&panel, w, expected_of, "");
    }
    // Inspected, A's report carries A's operations on with B in the field.
    type_in(&panel, w, folder_of, OTHER);
    type_in(&panel, w, interpreter_of, "C:/example/runtime.exe");
    choose(&panel, w, Some(FOLDER));
    w.update(|_, cx| panel.update(cx, |p, cx| p.show_report(report(), cx)));
    type_in(&panel, w, id_of, "example");
    assert_eq!(
        asked(w, Op::Enable),
        Ok((Known::Known(Op::Enable), FOLDER.to_owned(), None))
    );
    // The dialog's own buttons are B's, and B inspected ends the choice of A.
    assert_eq!(asked(w, Op::Inspect).map(|a| a.1), Ok(OTHER.to_owned()));
    assert!(asked(w, Op::Install).is_err(), "A's report is not B's");
    w.update(|_, cx| panel.update(cx, |p, cx| p.request(Op::Inspect, cx)));
    w.run_until_parked();
    w.update(|_, cx| {
        panel.update(cx, |p, cx| {
            assert_eq!(p.chosen, None);
            p.invalidate(cx);
        })
    });
    // Nothing chosen and nothing inspected: B is asked nothing by the details.
    for op in [Op::Enable, Op::Develop, Op::Test] {
        assert_eq!(
            asked(w, op).unwrap_err(),
            "선택한 폴더의 검사 결과 필요",
            "{op:?}"
        );
    }
    assert_eq!(head(w).unwrap_err(), "고른 팩 없음");
    let words = w
        .update(|_, cx| panel.read(cx).conformance_reason(cx))
        .unwrap();
    assert_eq!(
        (words.english.as_str(), words.korean.as_str()),
        ("no pack chosen", "고른 팩 없음")
    );
}
