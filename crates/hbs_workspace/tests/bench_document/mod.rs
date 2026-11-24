use super::*;
use hbs_schema::Spanned;
use hbs_text::TextBuffer;
fn schema(key: &str, word: &str, range: Option<&str>, default: Option<&str>) -> ParamSchema {
    let span = |word: &str| Spanned {
        value: word.to_owned(),
        range: ByteRange { start: 0, end: 0 },
    };
    ParamSchema {
        name: hbs_schema::fixtures::name(key),
        type_word: span(word),
        range: range.map(span),
        default: default.map(span),
    }
}
fn driver() -> BenchDriverFields {
    BenchDriverFields {
        pack: hbs_schema::fixtures::type_name("example"),
        state: PackState::NotEnabled,
        unverified_template: true,
        driver: hbs_schema::fixtures::type_name("example.probe"),
        implements: vec![],
        groups: vec![],
        transports: vec![],
        settings: vec![
            schema("gain", "int", Some("1 .. 9"), None),
            schema("active", "bool", None, Some("false")),
            schema("label", "text", None, None),
        ],
        target: vec![],
    }
}
#[test]
fn written_default_missing_and_unknown_remain_separate_and_only_one_token_changes() {
    let bytes = include_str!("../../../../fixtures/s4/bench/settings.bench.toml");
    let doc = crate::fixtures::snapshot_lf(bytes);
    let drivers = [driver()];
    let form = BenchForm::from_schemas(
        crate::Language::Korean,
        doc.clone(),
        hbs_catalog::Generation(5),
        &drivers,
        &UnitTable::product(),
    )
    .unwrap();
    assert_eq!(form.drivers.len(), 1);
    assert!(
        form.drivers[0].1.contains("허용 안 됨") && form.drivers[0].1.contains("템플릿(미검증)")
    );
    let fields = &form.fields;
    assert_eq!(fields.len(), 4);
    assert_eq!(
        (&fields[0].state, fields[0].value.as_deref()),
        (&BenchFieldState::Written, Some("2"))
    );
    assert_eq!(
        (&fields[1].state, fields[1].value.as_deref()),
        (&BenchFieldState::Default, Some("false"))
    );
    assert_eq!(
        (&fields[2].state, fields[2].value.as_deref()),
        (&BenchFieldState::Missing, None)
    );
    assert_eq!(
        (&fields[3].state, fields[3].value.as_deref()),
        (&BenchFieldState::Undeclared, Some("'원문'"))
    );
    assert!(form.edit(0, "2 V").is_err() && form.edit(3, "new").is_err());
    assert_eq!(
        form.edit(0, "10").unwrap_err(),
        "설정 값 거부 · 10 · 범위 밖 · 1 .. 9"
    );
    // The same form in English: its refusal is worded in English, and the bytes an edit writes
    // into the bench file are the same in both languages (ADR 0037 A.5, S7-LANG3).
    let english = BenchForm::from_schemas(
        crate::Language::English,
        doc.clone(),
        hbs_catalog::Generation(5),
        &drivers,
        &UnitTable::product(),
    )
    .unwrap();
    assert_eq!(
        english.edit(0, "10").unwrap_err(),
        "Setting rejected · 10 · Outside range · 1 .. 9"
    );
    for (index, value, expected) in [
        (0, "7", bytes.replace("gain = 2", "gain = 7")),
        (
            1,
            "true",
            bytes.replace("extra = '원문'", "extra = '원문'\nactive = true"),
        ),
    ] {
        let patch = form.edit(index, value).unwrap();
        assert_eq!(english.edit(index, value).unwrap(), patch, "{value}");
        let mut text = TextBuffer::new((*doc.text).clone());
        text.apply(&[patch]).unwrap();
        assert_eq!(text.snapshot().as_bytes(), expected.as_bytes());
        text.undo().unwrap();
        assert_eq!(text.snapshot().as_bytes(), bytes.as_bytes());
    }
    let unresolved = BenchForm::from_schemas(
        crate::Language::Korean,
        doc,
        hbs_catalog::Generation(6),
        &[],
        &UnitTable::product(),
    )
    .unwrap();
    assert_eq!(unresolved.issues.len(), 1);
    assert!(
        unresolved
            .fields
            .iter()
            .all(|f| f.kind.is_none() && f.state == BenchFieldState::Undeclared)
    );
}

#[test]
fn selecting_a_driver_requires_a_product_or_an_exact_machine_approval() {
    for (state, enabled, word) in [
        (PackState::Product, true, "제품 자리(확인됨)"),
        (PackState::Enabled, true, "명시 허용"),
        (PackState::ProductUnverified, false, "제품 자리(미검증)"),
        (PackState::NotEnabled, false, "허용 안 됨"),
        (PackState::Development, true, "개발 중"),
        (PackState::Changed, false, "허용 뒤 바뀜"),
    ] {
        let mut d = driver();
        d.state = state;
        assert_eq!(d.selectable(), enabled);
        assert_eq!(d.pack_status(crate::Language::Korean), word);
        assert!(
            d.description(crate::Language::Korean)
                .contains("템플릿(미검증)")
        );
        d.unverified_template = false;
        assert!(
            !d.description(crate::Language::Korean)
                .contains("템플릿(미검증)")
        );
    }
}
