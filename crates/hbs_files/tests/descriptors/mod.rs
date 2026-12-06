use hbs_bench::fixtures::{DESCRIPTOR_CORPUS, TEXT_DIGESTS_DESCRIPTORS};

mod framing;
mod structure;
mod typed;
mod words;

#[test]
fn every_structural_descriptor_diagnostic_matches_the_independent_hand_line() {
    // Mutation: wrong kind/layer/range, a missing error, or an extra cascading diagnosis.
    for case in DESCRIPTOR_CORPUS {
        if case.check_types {
            let tree = hbs_files::parse_toml(case.text.as_bytes()).unwrap();
            let decoded =
                hbs_bench::descriptor::decode_descriptor(&tree, &hbs_schema::UnitTable::product());
            assert!(
                decoded.value.is_some() && decoded.diagnostics.is_empty(),
                "{}: {:?}",
                case.name,
                decoded.diagnostics
            );
            continue;
        }
        let mut expected = case.diagnostics.lines();
        assert_eq!(expected.next(), Some("hbs-diag 1"));
        let expected = expected.collect::<Vec<_>>();
        let actual = match hbs_files::parse_toml(case.text.as_bytes()) {
            Ok(tree) => {
                let decoded = hbs_bench::descriptor::decode_descriptor(
                    &tree,
                    &hbs_schema::UnitTable::product(),
                );
                assert!(decoded.value.is_none(), "{}", case.name);
                decoded
                    .diagnostics
                    .iter()
                    .map(|diagnostic| {
                        let before = &case.text[..diagnostic.range.start];
                        let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
                        let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
                        format!(
                            "{line}:{column} {} {} {} {}..{}",
                            diagnostic.severity.as_str(),
                            diagnostic.layer.as_str(),
                            diagnostic.kind.0,
                            diagnostic.range.start,
                            diagnostic.range.end
                        )
                    })
                    .collect::<Vec<_>>()
            }
            Err(hbs_files::TomlError::Syntax {
                range: Some(range), ..
            }) => {
                let before = &case.text[..range.start];
                let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
                let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
                vec![format!(
                    "{line}:{column} error syntax toml-syntax {}..{}",
                    range.start, range.end
                )]
            }
            Err(error) => panic!("{}: {error:?}", case.name),
        };
        assert_eq!(actual, expected, "{}", case.name);
    }
}

#[test]
fn the_unchanged_design_example_decodes_to_the_hand_descriptor_after_real_toml_parsing() {
    // Mutation: escaped strings, implicit table ranges, or root source ranges differ at the real IO/pure boundary.
    let tree =
        hbs_files::parse_toml(hbs_bench::fixtures::TEXT_DESCRIPTOR_RELAY8.as_bytes()).unwrap();
    let decoded =
        hbs_bench::descriptor::decode_descriptor(&tree, &hbs_schema::UnitTable::product());
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(
        decoded.value,
        Some(hbs_bench::fixtures::descriptor_relay8())
    );
}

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
