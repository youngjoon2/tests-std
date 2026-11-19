use super::*;

fn preview(f: &Fixture, name: &str) -> Result<Arc<ImportPreview>, ImportError> {
    let task = f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.preview_import(name.into(), cx))
    });
    ready(&f.cx, task)
}
fn apply(f: &Fixture, preview: Arc<ImportPreview>) -> Result<ImportResult, ImportError> {
    let task =
        f.cx.update(|cx| f.project.update(cx, |p, cx| p.apply_import(preview, cx)));
    ready(&f.cx, task)
}

#[test]
fn document_02_example_import_creates_source_and_preserves_cell_values_and_order() {
    // Document 02 section 1, lines 9-11. Expected source is calculated from script section 6.
    let original = format!(
        "{HEADER}1,1,SendCanMsgOnce,network=A;id=0x123;data=01 02,300,송신\n1,1,ExpectCanRx,network=B;id=0x123;data=01 02,0,수신\n"
    );
    let expected = "tc 1\n  slot 1\n    SendCanMsgOnce @300 network=A;id=0x123;data=01 02 | 송신\n    ExpectCanRx @0 network=B;id=0x123;data=01 02 | 수신\n";
    let f = Fixture::new(SOURCE, None);
    f.tree.write("routing.csv", original.as_bytes());
    let preview = preview(&f, "routing.csv").unwrap();
    assert_eq!(preview.imported().source, expected);
    assert_eq!(preview.generated().bytes, original.as_bytes());
    assert!(!f.tree.path("routing.hbtc").exists());
    let result = apply(&f, preview).unwrap();
    assert!(result.csv.is_ok());
    assert_eq!(
        fs::read(f.tree.path("routing.hbtc")).unwrap(),
        expected.as_bytes()
    );
    assert_eq!(
        fs::read(f.tree.path("routing.csv")).unwrap(),
        original.as_bytes()
    );
    assert!(matches!(result.artifact.state, ArtifactState::Matches));
    let before = Document::from_text(&original);
    let after = crate::open_file(&f.tree.path("routing.csv"))
        .unwrap()
        .document;
    for (a, b) in before.rows().iter().zip(after.rows()) {
        for column in hbs_script::COLUMNS {
            assert_eq!(
                a.cell(column).unwrap().decoded(),
                b.cell(column).unwrap().decoded()
            );
        }
    }
    // Import does not implicitly open a second authoring document.
    assert_eq!(
        f.cx.read(|cx| f.project.read(cx).authoring_documents().len()),
        1
    );
}

#[test]
fn import_preview_exposes_preamble_raw_bom_crlf_quoting_and_comment_indentation() {
    let f = Fixture::new(SOURCE, None);
    let original = format!(
        "\u{feff}  # fake\r\n\r\n \r\n{}\r\n\"1\",1,Fake,\"a,b\",300,\"description\"\r\n",
        HEADER.trim_end()
    );
    let expected = format!("{HEADER}# fake\n\n \r\n1,1,Fake,\"a,b\",300,description\n");
    f.tree.write("preamble.csv", original.as_bytes());
    let preview = preview(&f, "preamble.csv").unwrap();
    assert_eq!(preview.diff().before().unwrap(), original.as_bytes());
    assert_eq!(preview.diff().after(), expected.as_bytes());
    assert_eq!(preview.imported().raw.len(), 1);
    assert_eq!(preview.imported().raw[0].csv_line, 3);
    assert!(!preview.imported().raw[0].reasons.is_empty());
    assert!(preview.changes().contains(&ImportChange::BomRemoved));
    assert!(
        preview
            .changes()
            .contains(&ImportChange::HeaderMoved { from: 4 })
    );
    assert!(
        preview
            .changes()
            .contains(&ImportChange::LineEndingsToLf(vec![1, 2, 4, 5]))
    );
    assert!(preview.changes().contains(&ImportChange::Quoting(vec![5])));
    assert!(
        preview
            .changes()
            .contains(&ImportChange::CommentIndentRemoved(vec![1]))
    );
    assert_eq!(preview.diff().changes()[0].part, hbs_doc::ChangePart::Bom);
    let change = &preview.diff().changes()[1];
    assert_eq!(change.before.lines, 1..6);
    assert_eq!(change.after.lines, 1..6);
    assert_eq!(
        &preview.diff().after()[change.after.bytes.clone()],
        expected.as_bytes()
    );
    assert!(apply(&f, preview).unwrap().csv.is_ok());
    assert_eq!(
        fs::read(f.tree.path("preamble.csv")).unwrap(),
        expected.as_bytes()
    );
}

#[test]
fn import_refuses_occupied_target_stale_csv_legacy_headers_and_paths_outside_project() {
    let f = Fixture::new(SOURCE, None);
    f.tree.write("routing.csv", csv());
    f.tree.write("routing.hbtc", "# keep existing\n");
    let occupied = preview(&f, "routing.csv").unwrap();
    assert!(matches!(
        occupied.target().as_ref().unwrap().state(),
        DiskState::File { .. }
    ));
    assert!(matches!(
        apply(&f, occupied),
        Err(ImportError::TargetExists(_))
    ));
    assert_eq!(
        fs::read(f.tree.path("routing.hbtc")).unwrap(),
        b"# keep existing\n"
    );
    fs::remove_file(f.tree.path("routing.hbtc")).unwrap();
    let stale = preview(&f, "routing.csv").unwrap();
    f.tree.write("routing.csv", b"# externally changed\n");
    assert!(matches!(
        apply(&f, stale),
        Err(ImportError::Save(SaveError::Conflict { .. }))
    ));
    assert!(!f.tree.path("routing.hbtc").exists());
    f.tree
        .write("legacy.csv", csv().replace("WindowTime", "Timeout"));
    assert!(matches!(
        preview(&f, "legacy.csv"),
        Err(ImportError::Csv(hbs_script::ImportError::Header(
            hbs_doc::HeaderStatus::LegacyTimeout
        )))
    ));
    f.tree.write("invalid.csv", [0xff]);
    assert!(matches!(
        preview(&f, "invalid.csv"),
        Err(ImportError::Csv(hbs_script::ImportError::Csv(_)))
    ));
    f.tree.write("missing-header.csv", b"# no header\n");
    assert!(matches!(
        preview(&f, "missing-header.csv"),
        Err(ImportError::Csv(hbs_script::ImportError::MissingHeader))
    ));
    assert!(matches!(
        preview(&f, "../routing.csv"),
        Err(ImportError::File(_))
    ));
    assert!(matches!(
        preview(&f, "routing.hbtc"),
        Err(ImportError::File(_))
    ));
}

#[test]
fn import_csv_write_failure_keeps_verified_new_source_and_original_csv() {
    let f = Fixture::new(SOURCE, None);
    let original = csv().replace('\n', "\r\n");
    f.tree.write("readonly.csv", &original);
    let preview = preview(&f, "readonly.csv").unwrap();
    let expected_source = preview.imported().source.clone();
    readonly(&f.tree.path("readonly.csv"), true);
    let result = apply(&f, preview).unwrap();
    readonly(&f.tree.path("readonly.csv"), false);
    assert!(
        matches!(result.csv, Err(SaveError::Failed { ref cause, .. }) if cause.kind == FileErrorKind::ReadOnly)
    );
    assert_eq!(
        fs::read(f.tree.path("readonly.csv")).unwrap(),
        original.as_bytes()
    );
    assert_eq!(
        fs::read(f.tree.path("readonly.hbtc")).unwrap(),
        expected_source.as_bytes()
    );
    assert!(matches!(result.artifact.state, ArtifactState::Differs(_)));
}

#[test]
fn import_is_scoped_to_its_project_and_existing_csv_observes_the_explicit_conversion() {
    let f = Fixture::new(SOURCE, None);
    f.tree.write("routing.csv", csv().replace('\n', "\r\n"));
    let task = f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.open("routing.csv".into(), cx))
    });
    let document = ready(&f.cx, task).unwrap();
    let prepared = preview(&f, "routing.csv").unwrap();
    let other =
        f.cx.update(|cx| cx.new(|cx| Project::new(f.tree.root.clone(), cx)));
    let task =
        f.cx.update(|cx| other.update(cx, |p, cx| p.apply_import(prepared.clone(), cx)));
    assert!(matches!(ready(&f.cx, task), Err(ImportError::WrongProject)));
    assert!(!f.tree.path("routing.hbtc").exists());
    assert!(apply(&f, prepared).unwrap().csv.is_ok());
    let operation =
        f.cx.read(|cx| document.read(cx).submit(DocumentCommand::DetectChange));
    assert!(matches!(
        ready(&f.cx, operation).unwrap().result,
        crate::service::OperationResult::Detected(Detection::Changed(_))
    ));
}

#[test]
fn measure_t082_import_preview_10000_rows() {
    let f = Fixture::new(SOURCE, None);
    let mut original = String::from(HEADER);
    for row in 1..=10_000 {
        original.push_str(&format!("1,{row},Fake,,300,\n"));
    }
    f.tree.write("measure.csv", &original);
    let start = Instant::now();
    let preview = preview(&f, "measure.csv").unwrap();
    let elapsed = start.elapsed();
    assert_eq!(preview.generated().rows.len(), 10_000);
    assert_eq!(preview.diff().after(), original.as_bytes());
    println!(
        "T082 import preview: rows=10000 csv_bytes={} elapsed_ms={:.3}",
        original.len(),
        elapsed.as_secs_f64() * 1000.0
    );
}
