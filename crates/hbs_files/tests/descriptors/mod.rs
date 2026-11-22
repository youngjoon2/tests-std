use hbs_bench::fixtures::{DESCRIPTOR_CORPUS, TEXT_DIGESTS_DESCRIPTORS};

#[test]
fn descriptor_corpus_hashes_cover_every_exact_source_and_expected_diagnostic() {
    // Mutation: stale SHA, missing/extra file, edited expected diagnostic, or changed LF.
    let mut lines = TEXT_DIGESTS_DESCRIPTORS.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let mut actual = Vec::new();
    for line in lines {
        let (hash, path) = line.split_once("  ").unwrap();
        let name = path.strip_prefix("descriptors/corpus/").unwrap();
        let (base, source) = if let Some(base) = name.strip_suffix(".driver.toml") {
            (base, true)
        } else {
            (name.strip_suffix(".diag").unwrap(), false)
        };
        let case = DESCRIPTOR_CORPUS
            .iter()
            .find(|case| case.name == base)
            .unwrap();
        let bytes = if source {
            case.text.as_bytes()
        } else {
            case.diagnostics.as_bytes()
        };
        assert_eq!(hbs_files::digest(bytes).as_str(), hash, "{path}");
        actual.push(name.to_owned());
    }
    actual.sort();
    let mut expected = DESCRIPTOR_CORPUS
        .iter()
        .flat_map(|case| {
            [
                format!("{}.driver.toml", case.name),
                format!("{}.diag", case.name),
            ]
        })
        .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(actual, expected);
}

#[test]
fn structural_corpus_is_valid_toml_except_the_explicit_duplicate_case() {
    // Mutation: an accidental TOML error masks the intended decoder/type diagnostic.
    for case in DESCRIPTOR_CORPUS {
        let result = hbs_files::parse_toml(case.text.as_bytes());
        if case.name == "toml-syntax" {
            assert!(
                matches!(result, Err(hbs_files::TomlError::Syntax { range: Some(range), .. })
                if range.start == 37 && range.end == 38),
                "{result:?}"
            );
        } else {
            assert!(result.is_ok(), "{}: {result:?}", case.name);
        }
    }
}
