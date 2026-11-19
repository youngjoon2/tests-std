use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Coverage, Evidence, Knowledge, KnowledgeStatus,
    Lookup, NameSource, UnverifiedBasis, Versions,
};

#[path = "../fixtures/catalog.rs"]
mod fixture;

fn absent_versions() -> Versions {
    Versions {
        runner: Knowledge::NotProvided,
        catalog: Knowledge::NotProvided,
        kb: Knowledge::NotProvided,
    }
}

fn named(name: &str, aliases: &[&str]) -> Command {
    let mut command = Command::new(name, Evidence::unverified(contract_id("HC-159")));
    command.aliases = Knowledge::unverified(
        aliases.iter().map(|text| (*text).into()).collect(),
        contract_id("HC-159"),
    );
    command
}

#[test]
fn snapshot_owns_input_and_versions_without_inventing_compatibility() {
    let mut commands = vec![named("FakeOriginal", &["FakeAlias"])];
    let mut versions = absent_versions();
    versions.runner = Knowledge::unverified("FAKE-Runner-X".into(), contract_id("HC-158"));
    versions.catalog = Knowledge::known("FAKE-Catalog-Y".into());
    let snapshot = Catalog::new(versions.clone(), commands.clone());
    commands[0].name = "FakeChanged".into();
    versions.runner = Knowledge::NotProvided;
    // interfaces §4.5; 문서 01 §5 L66 / HC-007, HC-158: independent identifiers.
    assert_eq!(snapshot.commands()[0].name, "FakeOriginal");
    assert_eq!(
        snapshot.versions().runner.value().map(String::as_str),
        Some("FAKE-Runner-X")
    );
    assert_eq!(
        snapshot.versions().catalog.value().map(String::as_str),
        Some("FAKE-Catalog-Y")
    );
    assert_eq!(snapshot.versions().kb, Knowledge::NotProvided);
    assert_eq!(
        snapshot.versions().runner.evidence(),
        Some(&Evidence::unverified(contract_id("HC-158")))
    );
    let replacement = Catalog::new(versions, commands);
    assert_eq!(replacement.lookup("FakeOriginal"), Lookup::Missing);
    assert!(matches!(snapshot.lookup("FakeOriginal"), Lookup::Unique(_)));
}

#[test]
fn every_field_preserves_known_missing_and_unverified_separately() {
    // interfaces §4.5, CAT-5, FB-5: presence and verification are independent.
    for status in [
        KnowledgeStatus::Known,
        KnowledgeStatus::NotProvided,
        KnowledgeStatus::Unverified,
    ] {
        fn field<T>(value: T, status: KnowledgeStatus, contract: ContractId) -> Knowledge<T> {
            match status {
                KnowledgeStatus::Known => Knowledge::known(value),
                KnowledgeStatus::NotProvided => Knowledge::NotProvided,
                KnowledgeStatus::Unverified => Knowledge::unverified(value, contract),
            }
        }
        let mut command = named("FakeStates", &[]);
        command.aliases = field(vec!["FakeAlias".into()], status, contract_id("HC-159"));
        command.allowed_params = field(Vec::new(), status, contract_id("HC-159"));
        command.lifecycle.role = field("FakeRole".into(), status, contract_id("HC-159"));
        command.lifecycle.family = field("FakeFamily".into(), status, contract_id("HC-159"));
        command.lifecycle.context_param = field("FakeKey".into(), status, contract_id("HC-159"));
        command.effect = field("FakeEffect".into(), status, contract_id("HC-159"));
        command.kind = field(
            CommandKind::Other("FakeKind".into()),
            status,
            contract_id("HC-154"),
        );
        command.kb_cards = field(Vec::new(), status, contract_id("HC-161"));
        let catalog = Catalog::new(absent_versions(), vec![command.clone()]);
        assert_eq!(catalog.commands(), &[command]);
        let command = &catalog.commands()[0];
        for observed in [
            command.aliases.status(),
            command.allowed_params.status(),
            command.lifecycle.role.status(),
            command.lifecycle.family.status(),
            command.lifecycle.context_param.status(),
            command.effect.status(),
            command.kind.status(),
            command.kb_cards.status(),
        ] {
            assert_eq!(observed, status);
        }
        if status != KnowledgeStatus::NotProvided {
            assert_eq!(command.allowed_params.value(), Some(&Vec::new()));
        } else {
            assert_eq!(command.allowed_params.value(), None);
        }
    }
    let basis = UnverifiedBasis::new(
        contract_id("HC-159"),
        vec![contract_id("HC-160"), contract_id("HC-009")],
    );
    assert_eq!(
        basis
            .contracts()
            .map(ContractId::as_str)
            .collect::<Vec<_>>(),
        ["HC-159", "HC-160", "HC-009"]
    );
}

#[test]
fn lookup_preserves_original_name_alias_and_evidence() {
    let catalog = fixture::snapshot();
    // 문서 02 §1 L18, L29: all spellings resolve to the one supplied command.
    for (query, source, spelling) in [
        ("Wait", NameSource::Name, "Wait"),
        ("wait", NameSource::Name, "Wait"),
        ("WAIT", NameSource::Name, "Wait"),
        ("WaitTime", NameSource::Alias(0), "WaitTime"),
        ("waittime", NameSource::Alias(0), "WaitTime"),
        ("wAiTtImE", NameSource::Alias(0), "WaitTime"),
    ] {
        let Lookup::Unique(found) = catalog.lookup(query) else {
            panic!("expected one command for {query}")
        };
        assert_eq!(found.command.name, "Wait");
        assert_eq!(found.names.len(), 1);
        assert_eq!(found.names[0].source, source);
        assert_eq!(found.names[0].spelling, spelling);
        assert_eq!(
            found.names[0].evidence,
            &Evidence::unverified(contract_id("HC-159"))
        );
        assert_eq!(
            found.matching_evidence,
            Evidence::unverified(contract_id("HC-188"))
        );
    }
    assert_eq!(catalog.lookup("FakeMissing"), Lookup::Missing);
    assert_eq!(catalog.lookup(" Wait"), Lookup::Missing);
}

#[test]
fn collisions_return_every_record_without_choosing_a_winner() {
    let catalog = Catalog::new(
        absent_versions(),
        vec![
            named("FakeCase", &["FAKECASE", "fakecase"]),
            named("fakecase", &[]),
            named("FakeOther", &["FaKeCaSe"]),
            named("FakeUnrelated", &[]),
        ],
    );
    // overview §7.8 / FB-8: no first-match choice, including alias/name collision.
    let Lookup::Ambiguous(candidates) = catalog.lookup("fAkEcAsE") else {
        panic!("expected ambiguity")
    };
    assert_eq!(
        candidates
            .iter()
            .map(|c| c.command_index)
            .collect::<Vec<_>>(),
        [0, 1, 2]
    );
    assert_eq!(
        candidates[0]
            .names
            .iter()
            .map(|n| n.source)
            .collect::<Vec<_>>(),
        [NameSource::Name, NameSource::Alias(0), NameSource::Alias(1)]
    );
    assert_eq!(candidates[2].names[0].spelling, "FaKeCaSe");
    let one = Catalog::new(
        absent_versions(),
        vec![named("FakeCase", &["fakecase", "FAKECASE"])],
    );
    let Lookup::Unique(found) = one.lookup("fakecase") else {
        panic!("one record is unique")
    };
    assert_eq!(found.names.len(), 3);
}

#[test]
fn ascii_policy_does_not_fold_non_ascii_or_normalize_unicode() {
    let catalog = Catalog::new(
        absent_versions(),
        vec![named("FakeÄ가🧪", &["FakeÉ", "Fakee\u{301}"])],
    );
    // HC-188: ASCII only; non-ASCII case and composed/decomposed forms differ.
    assert!(matches!(catalog.lookup("fAKEÄ가🧪"), Lookup::Unique(_)));
    assert_eq!(catalog.lookup("fakeä가🧪"), Lookup::Missing);
    assert_eq!(catalog.lookup("Fakeé"), Lookup::Missing);
    assert!(catalog.search("ä").is_empty());
    assert!(catalog.search("é").is_empty());
    assert_eq!(
        catalog.search("가🧪")[0].names[0].locations[0].characters,
        5..7
    );
    assert_eq!(
        catalog.matching_evidence(),
        Evidence::unverified(contract_id("HC-188"))
    );
}

#[test]
fn no_semantic_inference_or_metadata_normalization() {
    let catalog = fixture::snapshot();
    // 문서 03 §3 L51 / HC-059, HC-154, I4: prefixes are not semantic evidence.
    for name in ["ExpectCanRx", "SendCanMsgOnce", "WaitForFake"] {
        let Lookup::Unique(found) = catalog.lookup(name) else {
            panic!("missing fixture command")
        };
        assert_eq!(found.command.kind, Knowledge::NotProvided);
    }
    // 문서 01 §5 L60, L64, 문서 03 §5 L66~L67 / HC-159: opaque values and keys.
    let command = &catalog.commands()[1];
    assert_eq!(
        command.allowed_params.value(),
        Some(&vec![
            "FakeKeyZ".into(),
            "fakeKeyA".into(),
            "FakeKeyZ".into()
        ])
    );
    assert_eq!(
        command.lifecycle.role.value().map(String::as_str),
        Some("FakeRoleX")
    );
    assert_eq!(
        command.lifecycle.family.value().map(String::as_str),
        Some("FakeFamily가")
    );
    assert_eq!(
        command.lifecycle.context_param.value().map(String::as_str),
        Some("FakeContextKey")
    );
    assert_eq!(
        command.effect.value().map(String::as_str),
        Some("FakeEffect🧪X")
    );
    assert!(catalog.search("FakeKeyZ").is_empty());
    assert_eq!(catalog.commands()[0].allowed_params.value(), Some(&vec![]));
    assert_eq!(catalog.commands()[2].allowed_params, Knowledge::NotProvided);
}

#[test]
fn kb_body_sources_and_completion_are_independent() {
    let catalog = fixture::snapshot();
    let Some(cards) = catalog.commands()[0].kb_cards.value() else {
        panic!("fixture card missing")
    };
    // 문서 01 §5 L61~L63 / HC-012, HC-161: exact text and opaque identifiers.
    assert_eq!(
        cards[0].body.as_bytes(),
        "가짜 KB 본문 🧪\r\n  원문 보존\r\n".as_bytes()
    );
    assert_eq!(
        cards[0].id.value().map(String::as_str),
        Some("FakeCard:Wait")
    );
    assert_eq!(
        cards[0].sources.value(),
        Some(&vec!["FakeSource:17".into()])
    );
    assert_eq!(cards[0].coverage.value(), Some(&Coverage::Complete));
    assert_eq!(cards[0].coverage.status(), KnowledgeStatus::Unverified);
    let Some(cards) = catalog.commands()[1].kb_cards.value() else {
        panic!("fixture cards missing")
    };
    assert_eq!(cards[0].coverage.value(), Some(&Coverage::Partial));
    assert_eq!(cards[1].coverage, Knowledge::NotProvided);
    assert_eq!(cards[0].body, "가짜 부분 본문\r\n");
    assert_eq!(cards[0].sources, Knowledge::NotProvided);
    assert_eq!(cards[1].sources.value(), Some(&vec![]));
}

#[test]
fn search_reports_all_overlaps_in_scalar_positions_and_input_order() {
    let catalog = Catalog::new(
        absent_versions(),
        vec![
            named("FakeZAbA", &["Fake한글🧪AbAba", "FakeABA"]),
            named("FakeAaba", &["Fake🧪aBa"]),
        ],
    );
    // WU-7 / HC-188: Fake=4, 한글=2, 🧪=1 scalar; AbAba matches 7..10, 9..12.
    let results = catalog.search("aBa");
    assert_eq!(
        results.iter().map(|r| r.command_index).collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(
        results[0]
            .names
            .iter()
            .map(|n| n.source)
            .collect::<Vec<_>>(),
        [NameSource::Name, NameSource::Alias(0), NameSource::Alias(1)]
    );
    assert_eq!(results[0].names[0].locations[0].characters, 5..8);
    assert_eq!(
        results[0].names[1]
            .locations
            .iter()
            .map(|l| l.characters.clone())
            .collect::<Vec<_>>(),
        [7..10, 9..12]
    );
    assert_eq!(results[1].names[1].locations[0].characters, 5..8);
    assert_eq!(
        catalog.search("글🧪A")[0].names[0].locations[0].characters,
        5..8
    );
    assert_eq!(catalog.search("aBa"), results);
    assert!(catalog.search("").is_empty());
    assert!(catalog.search("FakeAbsent").is_empty());
}

#[test]
fn empty_snapshot_has_no_fallback_and_empty_names_are_preserved() {
    let empty = Catalog::new(absent_versions(), vec![]);
    // CAT-1 / 문서 01 §7 L96, I6: built-in or fixture fallback is forbidden.
    assert_eq!(empty.lookup("Wait"), Lookup::Missing);
    assert!(empty.search("Wait").is_empty());
    assert!(empty.commands().is_empty());
    let supplied = Catalog::new(absent_versions(), vec![named("", &[""])]);
    let Lookup::Unique(found) = supplied.lookup("") else {
        panic!("explicit empty values survive")
    };
    assert_eq!(found.names.len(), 2);
    assert_eq!(found.names[0].locations[0].characters, 0..0);
    assert!(supplied.search("").is_empty());
}

#[test]
fn fixture_versions_are_explicitly_fake() {
    let catalog = fixture::snapshot();
    // FX-1/2 / CAT-1: this fixture cannot be mistaken for observed installation data.
    assert_eq!(
        catalog.versions().runner.value().map(String::as_str),
        Some("FAKE-RUNNER-T008")
    );
    assert_eq!(
        catalog.versions().catalog.value().map(String::as_str),
        Some("FAKE-CATALOG-T008")
    );
    assert_eq!(
        catalog.versions().kb.value().map(String::as_str),
        Some("FAKE-KB-T008")
    );
    assert_eq!(catalog.versions().kb.status(), KnowledgeStatus::Unverified);
}

#[test]
fn shared_fixture_rejects_private_looking_values() {
    fn private_looking(text: &str) -> bool {
        let lower = text.to_ascii_lowercase();
        if lower.contains(":\\") || lower.contains("/users/") || lower.contains("/home/") {
            return true;
        }
        lower
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
            .any(|token| {
                if let Some(number) = token.strip_prefix("com")
                    && !number.is_empty()
                    && number.chars().all(|c| c.is_ascii_digit())
                {
                    return true;
                }
                let parts: Vec<_> = token.split('.').collect();
                parts.len() == 4 && parts.iter().all(|part| part.parse::<u8>().is_ok())
            })
    }
    // FX-1/2/5: examples here are deliberately fabricated guard probes.
    assert!(private_looking("COM999"));
    assert!(private_looking("192.0.2.42"));
    assert!(private_looking(r"C:\Users\FakeUser\FakeFile"));
    assert!(!private_looking(include_str!("../fixtures/catalog.rs")));
}

fn contract_id(text: &str) -> ContractId {
    match ContractId::new(text) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid test contract: {error}"),
    }
}
