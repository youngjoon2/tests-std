//! FX-MRG2 (GEN-R-18): a record of version 2 writes an input under the project root as its names
//! from that root. Its rows link to the open file of the record's project and Enter asks for
//! that file; without a known project such a path names no file, as before. A version 1 record
//! keeps the path the run received, and its absolute path links as written.
use super::*;

const OLD: &str = "제목\r\n준비\r\n한글 검사\r\n끝\r\n";

/// The hand pass record as a record of version `version` whose header writes its test input
/// as `written`, with the bytes [`OLD`].
fn written_as(version: u32, written: &str) -> RunResults {
    let p = fixtures::pass_results();
    let step = &p.result().tests[0].step;
    let mut h = p.header().clone();
    h.record = version;
    h.inputs
        .iter_mut()
        .find(|i| i.input == step.input)
        .unwrap_or_else(|| panic!("hand record does not declare its test input"))
        .path = written.into();
    let old = TextDocument::parse(OLD.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    RunResults::new(
        Arc::new(h),
        Arc::new(p.result().clone()),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([StoredText {
            digest: step.input.clone(),
            text: Ok(Arc::new(old)),
        }]),
    )
}
/// The first result row of the shown record: the test of the hand input.
fn head(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
) -> hbs_view_results::ResultRowRecord {
    let shown = v.update(|_, cx| view.read(cx).frame().shown);
    shown.unwrap_or_else(|| panic!("no record shown")).rows[0].clone()
}
/// A project folder with the test file `tests/boot.hbt` holding [`OLD`].
fn project(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = hbs_testkit::scratch_dir(name);
    let file = root.join("tests").join("boot.hbt");
    fs::create_dir_all(root.join("tests")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(&file, OLD).unwrap_or_else(|e| panic!("{e}"));
    (root, file)
}

/// Acceptance 2, the relative record: a version 2 record of the project read from its run
/// folder place links its row to the open file under the project, and Enter asks the navigator
/// for that file by its absolute path. Catches the comparison of the header text with the
/// document path as written (main `3efe2ca`: `tests/boot.hbt` was never the open
/// `…\tests\boot.hbt`, so the row stayed `문서가 열려 있지 않음`) and the Enter that refused the
/// relative path.
#[gpui::test]
fn a_version_2_path_from_the_root_links_to_the_open_file_of_the_records_project(
    cx: &mut TestAppContext,
) {
    let (root, file) = project("results-from-root");
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    let record = fixtures::in_project(written_as(2, "tests/boot.hbt"), &root);
    show(&mut v, &view, record);
    let row = head(&mut v, &view);
    assert_eq!(row.link, LinkState::NotOpen);
    assert_eq!(row.file.as_deref(), Some("boot.hbt"));
    v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let requests = probe.requests.borrow().clone();
    assert_eq!(requests.len(), 1, "Enter asked for no line");
    assert_eq!(requests[0].path.as_os_str(), file.as_os_str());
    assert_eq!(requests[0].recorded.as_bytes(), OLD.as_bytes());
    assert_eq!(requests[0].line, 3);
    v.update(|_, cx| svc.documents().update(cx, |d, cx| d.open(&file, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let link = head(&mut v, &view).link;
    assert!(matches!(link, LinkState::Same(_)), "{link:?}");
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// A path from the root names no file when the record's project is not known, and a relative
/// path of a version 1 record is the path that run received, not one from the root, even when
/// the project is known: both rows stay `문서가 열려 있지 않음` with the file open, and Enter
/// says the path is relative, as before. Catches a root guessed from elsewhere (the open
/// documents, the current folder) and the root applied to a version 1 path.
#[gpui::test]
fn a_path_from_the_root_without_a_known_project_and_a_relative_version_1_path_name_no_file(
    cx: &mut TestAppContext,
) {
    let (root, file) = project("results-no-root");
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    v.update(|_, cx| svc.documents().update(cx, |d, cx| d.open(&file, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    for record in [
        written_as(2, "tests/boot.hbt"),
        fixtures::in_project(written_as(1, "tests/boot.hbt"), &root),
    ] {
        show(&mut v, &view, record);
        assert_eq!(head(&mut v, &view).link, LinkState::NotOpen);
        let refused = v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)));
        assert_eq!(
            refused.map_err(|e| e.text_in(hbs_ui::UiLanguage::Korean)),
            Err("쓸 수 없음(기록의 입력 경로가 절대 경로가 아님)".to_owned())
        );
    }
    assert!(probe.requests.borrow().is_empty());
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 2, the absolute record: a version 1 record that wrote the absolute path it
/// received links its row to that open file, with or without a known project, and so does an
/// absolute path of a version 2 record (an input outside the root). Catches a resolution that
/// takes only paths from the root and drops the absolute ones.
#[gpui::test]
fn an_absolute_path_links_to_its_open_file_as_written(cx: &mut TestAppContext) {
    let (root, file) = project("results-absolute");
    let absolute = file.to_string_lossy().into_owned();
    let (mut v, view, svc) = crate::support::open(cx);
    let probe = Probe::new(svc.navigator(), &mut v);
    v.update(|_, cx| svc.documents().update(cx, |d, cx| d.open(&file, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let elsewhere = root.join("elsewhere");
    for record in [
        written_as(1, &absolute),
        fixtures::in_project(written_as(1, &absolute), &elsewhere),
        fixtures::in_project(written_as(2, &absolute), &elsewhere),
    ] {
        show(&mut v, &view, record);
        let link = head(&mut v, &view).link;
        assert!(matches!(link, LinkState::Same(_)), "{link:?}");
        v.update(|w, cx| view.update(cx, |r, cx| r.go_to(0, w, cx)))
            .unwrap_or_else(|e| panic!("{e:?}"));
        let request = probe
            .requests
            .borrow()
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("Enter asked for no line"));
        assert_eq!(request.path.as_ref(), file.as_path());
    }
    assert_eq!(probe.requests.borrow().len(), 3);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
