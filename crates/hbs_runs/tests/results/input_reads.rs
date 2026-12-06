//! Hand input references, encoded for the real journal and read from its real input store.
use super::*;
use hbs_record::{InputKind, InputRef};
use hbs_schema::UnitTable;
use std::fs;

#[test]
fn repeated_digests_read_once_but_keep_their_header_positions_and_error_paths() {
    // SHA-256 of b"abc" and of the single byte 0xff, respectively.
    let text =
        Digest::new("sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
            .unwrap();
    let invalid =
        Digest::new("sha256:a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89")
            .unwrap();
    let missing =
        Digest::new("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
            .unwrap();
    let root = hbs_testkit::scratch_dir("result-shared-inputs");
    let folder = root.join("20260101T000000Z-00000001");
    let store = root.join("inputs");
    fs::create_dir(&store).unwrap();
    fs::create_dir(&folder).unwrap();
    fs::write(store.join(text.hex()), b"abc").unwrap();
    fs::write(store.join(invalid.hex()), [0xff]).unwrap();
    let mut first = hbs_record::fixtures::events_pair().remove(0);
    let EventBody::Header(header) = &mut first.body else {
        panic!("pair header")
    };
    let rows = [
        ("tests/first.hbt", &text),
        ("tests/bad1.hbt", &invalid),
        ("tests/missing1.hbt", &missing),
        ("tests/second.hbt", &text),
        ("tests/bad2.hbt", &invalid),
        ("tests/missing2.hbt", &missing),
    ];
    header.inputs = rows
        .iter()
        .map(|&(path, digest)| InputRef {
            kind: InputKind::Test,
            path: path.into(),
            input: digest.clone(),
        })
        .collect();
    let header_line = hbs_wire::record::encode_line(&first, &UnitTable::product()).unwrap();
    fs::write(folder.join("run.jsonl"), format!("{header_line}\n")).unwrap();

    let mut calls = HashMap::new();
    let found = read_record(&folder, |out, digest| {
        *calls.entry(digest.clone()).or_insert(0) += 1;
        hbs_run_store::read_input(out, digest)
    })
    .unwrap();
    assert_eq!(
        calls,
        HashMap::from([
            (text.clone(), 1),
            (invalid.clone(), 1),
            (missing.clone(), 1)
        ])
    );
    assert_eq!(
        found.inputs().iter().map(|i| &i.digest).collect::<Vec<_>>(),
        rows.map(|(_, digest)| digest)
    );
    let first_text = found.inputs()[0].text.as_ref().unwrap();
    assert_eq!(first_text.as_bytes(), b"abc");
    assert!(Arc::ptr_eq(
        first_text,
        found.inputs()[3].text.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(
        first_text,
        &found.input_text(&text).unwrap().unwrap()
    ));
    for i in [1, 4] {
        assert!(
            matches!(&found.inputs()[i].text, Err(ResultsError::Read { path, detail })
            if path.as_ref() == Path::new(rows[i].0) && detail.text(hbs_schema::language::Language::Korean)=="UTF-8 오류 · 바이트 위치 0 · 길이 1")
        );
    }
    assert_eq!(
        found.input_text(&invalid).unwrap_err(),
        *found.inputs()[1].text.as_ref().unwrap_err()
    );
    assert_eq!(found.inputs()[2].text, found.inputs()[5].text);
    assert!(
        matches!(found.input_text(&missing), Err(ResultsError::Read { path, detail })
        if path.as_ref() == root && detail.text(hbs_schema::language::Language::English).contains(missing.hex()))
    );

    // A second open verifies the store again. The retained first result remains immutable.
    fs::write(store.join(text.hex()), b"changed").unwrap();
    let reopened = record(&folder).unwrap();
    assert!(
        matches!(reopened.input_text(&text), Err(ResultsError::Read { detail, .. })
        if detail.text(hbs_schema::language::Language::Korean)==format!("입력 다이제스트가 다름 · {} · sha256:d67e2e944994496c8d8ec76eed0cf9f09679448d584b532bebf941852a37f5ed",text.as_str()))
    );
    assert_eq!(found.input_text(&text).unwrap().unwrap().as_bytes(), b"abc");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn constructed_results_keep_duplicate_values_and_return_the_first_one() {
    let mut header = hbs_record::fixtures::events_pair().remove(0);
    let EventBody::Header(header) = &mut header.body else {
        panic!("pair header")
    };
    let key = header.inputs[0].input.clone();
    let absent = header.inputs[1].input.clone();
    let text = StoredText {
        digest: key.clone(),
        text: Ok(Arc::new(TextDocument::parse(b"hand input").unwrap())),
    };
    let failed = StoredText {
        digest: key.clone(),
        text: Err(ResultsError::Read {
            path: Path::new("tests/first.hbt").into(),
            detail: hbs_schema::language::LocalizedText::same("hand read failure".into()),
        }),
    };
    for rows in [
        [failed.clone(), text.clone()],
        [text.clone(), failed.clone()],
    ] {
        let results = RunResults::new(
            Arc::new(header.clone()),
            Arc::new(hbs_record::fixtures::result_pair()),
            RecordedDetails::default(),
            Arc::from([]),
            Arc::from(rows.clone()),
        );
        assert_eq!(results.inputs(), rows.as_slice());
        assert_eq!(results.input_text(&key), rows[0].text.clone().map(Some));
        assert_eq!(results.input_text(&absent), Ok(None));
    }
}

/// FX-UI2d (FX-UI1b's request 3, the third rule of the one-language device): a record line that
/// is no record line is said in the screen's language. Package FU-LANG: the codec's fault is
/// said by its own words in that language (`WireError::message_in`), not by its `Debug`
/// spelling. Catches the codec's English `Display` put into the Korean words (`3행 · Expected a
/// JSON object`), as before FX-UI2d, and the `Debug` spelling (`3행 · 기록 줄이
/// 아님(NotObject)`), as before FU-LANG, and the words of one fault given to another.
#[test]
fn a_line_that_is_no_record_line_is_said_in_both_languages() {
    use hbs_schema::language::Language::{English, Korean};
    use hbs_wire::WireError as W;
    for (fault, english, korean) in [
        (
            W::NotObject,
            "Line 3 · Not a record line (Expected a JSON object)",
            "3행 · 기록 줄이 아님(JSON 객체가 아니다)",
        ),
        (
            W::DuplicateKey {
                key: "n".to_owned(),
            },
            "Line 3 · Not a record line (Duplicate key: n)",
            "3행 · 기록 줄이 아님(같은 키가 둘이다: n)",
        ),
        (
            W::Missing { field: "step" },
            "Line 3 · Not a record line (Missing member: step)",
            "3행 · 기록 줄이 아님(멤버가 없다: step)",
        ),
        (
            W::WrongType { field: "clock" },
            "Line 3 · Not a record line (Invalid member type: clock)",
            "3행 · 기록 줄이 아님(멤버의 꼴이 다르다: clock)",
        ),
        (
            W::Unencodable {
                detail: "an Int value".to_owned(),
            },
            "Line 3 · Not a record line (Unsupported value: an Int value)",
            "3행 · 기록 줄이 아님(쓸 수 없는 값: an Int value)",
        ),
    ] {
        let reason = store_reason(&hbs_run_store::StoreError::Line {
            number: 3,
            error: fault,
        });
        assert_eq!(reason.text(English), english);
        assert_eq!(reason.text(Korean), korean);
    }
}
