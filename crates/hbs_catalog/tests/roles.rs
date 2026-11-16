use hbs_catalog::{
    Catalog, Command, CommandKind, CommandRole, ContractId, Evidence, EvidenceKind, KbCard,
    Knowledge, KnowledgeStatus, Lookup, UnverifiedBasis, Versions,
};

#[path = "../fixtures/roles.rs"]
mod fixture;

fn catalog(commands: Vec<Command>) -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

fn contract_id(text: &str) -> ContractId {
    match ContractId::new(text) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid test contract: {error}"),
    }
}

fn field<T>(value: T, status: KnowledgeStatus) -> Knowledge<T> {
    match status {
        KnowledgeStatus::Known => Knowledge::known(value),
        KnowledgeStatus::NotProvided => Knowledge::NotProvided,
        KnowledgeStatus::Unverified => Knowledge::Provided {
            value,
            evidence: Evidence::Unverified(UnverifiedBasis::new(
                contract_id("HC-159"),
                vec![contract_id("HC-083"), contract_id("HC-159")],
            )),
        },
    }
}

fn assert_status<T>(field: &Knowledge<T>, status: KnowledgeStatus) {
    assert_eq!(field.status(), status);
    match status {
        KnowledgeStatus::NotProvided => {
            assert!(field.value().is_none());
            assert!(field.evidence().is_none());
        }
        KnowledgeStatus::Known => assert_eq!(field.evidence(), Some(&Evidence::Confirmed)),
        KnowledgeStatus::Unverified => {
            let Some(Evidence::Unverified(basis)) = field.evidence() else {
                panic!("unverified field lost its nonempty evidence")
            };
            assert_eq!(
                basis
                    .contracts()
                    .map(ContractId::as_str)
                    .collect::<Vec<_>>(),
                ["HC-159", "HC-083", "HC-159"]
            );
        }
    }
}

#[test]
fn roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search() {
    // 문서 03 §2 L37, 문서 02 §3 L52~L53: role vocabulary only; no wire mapping.
    let roles = vec![
        CommandRole::ResourceStart,
        CommandRole::ResourceStop,
        CommandRole::ContextDefinition,
        CommandRole::ContextReference,
        CommandRole::Other("가짜 역할🧪".into()),
    ];
    // 문서 03 §4 L55~L59: three evidence kinds; §4 L60 leaves exceptions open.
    for kind in [
        EvidenceKind::ReceptionWindow,
        EvidenceKind::StateCapture,
        EvidenceKind::StoredResult,
        EvidenceKind::Other("가짜 증거🚀".into()),
    ] {
        for role_status in [
            KnowledgeStatus::Known,
            KnowledgeStatus::NotProvided,
            KnowledgeStatus::Unverified,
        ] {
            for evidence_status in [
                KnowledgeStatus::Known,
                KnowledgeStatus::NotProvided,
                KnowledgeStatus::Unverified,
            ] {
                let mut command = Command::new("FakeSemanticMatrix", Evidence::Confirmed);
                command.aliases = Knowledge::known(vec!["FakeSemanticAlias".into()]);
                command.roles = field(roles.clone(), role_status);
                command.evidence_kind = field(kind.clone(), evidence_status);
                let snapshot = catalog(vec![command.clone()]);
                for query in ["fakesemanticmatrix", "FAKESEMANTICALIAS"] {
                    let Lookup::Unique(exact) = snapshot.lookup(query) else {
                        panic!("expected supplied name or alias")
                    };
                    let searched = snapshot.search(query);
                    assert_eq!(searched.len(), 1);
                    for found in [exact, searched[0].clone()] {
                        assert_eq!(found.command, &command);
                        assert_status(&found.command.roles, role_status);
                        assert_status(&found.command.evidence_kind, evidence_status);
                    }
                }
            }
        }
    }
}

#[test]
fn multiple_roles_keep_order_duplicates_and_do_not_imply_complete_knowledge() {
    // 문서 01~05 do not define role exclusivity. Preserve the supplied list,
    // including a deliberate duplicate; do not silently deduplicate or reorder.
    let roles = vec![
        CommandRole::ContextReference,
        CommandRole::ResourceStop,
        CommandRole::Other("가짜 역할".into()),
        CommandRole::ContextReference,
        CommandRole::ResourceStart,
    ];
    let mut command = Command::new("FakeMultiple", Evidence::Confirmed);
    command.roles = Knowledge::unverified(roles.clone(), contract_id("HC-068"));
    let snapshot = catalog(vec![command]);
    let Lookup::Unique(found) = snapshot.lookup("FakeMultiple") else {
        panic!("missing supplied command")
    };
    assert_eq!(found.command.roles.value(), Some(&roles));
    assert_eq!(found.command.roles.status(), KnowledgeStatus::Unverified);
    let Some(Evidence::Unverified(basis)) = found.command.roles.evidence() else {
        panic!("lost single contract")
    };
    assert_eq!(
        basis
            .contracts()
            .map(ContractId::as_str)
            .collect::<Vec<_>>(),
        ["HC-068"]
    );
    assert_eq!(found.command.evidence_kind, Knowledge::NotProvided);
}

#[test]
fn absent_roles_and_explicit_empty_roles_stay_distinct() {
    let missing = Command::new("FakeMissingRoles", Evidence::Confirmed);
    let mut empty = Command::new("FakeEmptyRoles", Evidence::Confirmed);
    empty.roles = Knowledge::known(Vec::new());
    let snapshot = catalog(vec![missing, empty]);
    assert_eq!(snapshot.commands()[0].roles, Knowledge::NotProvided);
    assert_eq!(snapshot.commands()[1].roles, Knowledge::known(Vec::new()));
    assert_ne!(snapshot.commands()[0].roles, snapshot.commands()[1].roles);
}

#[test]
fn uninterpreted_role_and_evidence_text_remains_byte_exact() {
    for raw in [
        "",
        " Start/Stop ",
        "가짜 역할🧪\r\n\0e\u{301}🚀",
        "상태 확보𐐀",
    ] {
        let mut command = Command::new("FakeOpaque", Evidence::Confirmed);
        command.roles = Knowledge::known(vec![CommandRole::Other(raw.into())]);
        command.evidence_kind =
            Knowledge::unverified(EvidenceKind::Other(raw.into()), contract_id("HC-065"));
        let snapshot = catalog(vec![command]);
        let Lookup::Unique(exact) = snapshot.lookup("fakeopaque") else {
            panic!("missing opaque command")
        };
        let searched = snapshot.search("OPAQUE");
        assert_eq!(searched.len(), 1);
        for found in [exact, searched[0].clone()] {
            let Some(roles) = found.command.roles.value() else {
                panic!("missing uninterpreted role")
            };
            let [CommandRole::Other(role)] = roles.as_slice() else {
                panic!("uninterpreted role was reclassified")
            };
            let Some(EvidenceKind::Other(kind)) = found.command.evidence_kind.value() else {
                panic!("uninterpreted evidence was reclassified")
            };
            assert_eq!(role.as_bytes(), raw.as_bytes());
            assert_eq!(kind.as_bytes(), raw.as_bytes());
            // Other is a value category, independent of verification status.
            assert_eq!(found.command.roles.status(), KnowledgeStatus::Known);
            assert_eq!(
                found.command.evidence_kind.status(),
                KnowledgeStatus::Unverified
            );
        }
    }
}

#[test]
fn suggestive_text_and_classification_never_populate_semantics() {
    for text in [
        "FakeStartStopResource",
        "FakeSetContextValueExpectContextValue",
        "FakeReceptionWindowStateCaptureStoredResult",
        "시작 종료 정의 참조 수신 상태 저장🧪",
    ] {
        let mut command = Command::new(text, Evidence::Confirmed);
        command.aliases = Knowledge::known(vec![text.into()]);
        command.allowed_params = Knowledge::known(vec![text.into()]);
        command.lifecycle.role = Knowledge::known(text.into());
        command.lifecycle.family = Knowledge::known(text.into());
        command.lifecycle.context_param = Knowledge::known(text.into());
        command.effect = Knowledge::known(text.into());
        command.kind = Knowledge::known(CommandKind::Expect);
        command.kb_cards = Knowledge::known(vec![KbCard {
            id: Knowledge::known(text.into()),
            body: text.into(),
            sources: Knowledge::NotProvided,
            coverage: Knowledge::NotProvided,
        }]);
        let snapshot = catalog(vec![command.clone()]);
        let Lookup::Unique(exact) = snapshot.lookup(text) else {
            panic!("missing supplied command")
        };
        let searched = snapshot.search(text);
        assert_eq!(searched.len(), 1);
        for found in [exact, searched[0].clone()] {
            assert_eq!(found.command, &command);
            assert_eq!(found.command.roles, Knowledge::NotProvided);
            assert_eq!(found.command.evidence_kind, Knowledge::NotProvided);
        }
    }
}

#[test]
fn supplied_semantics_do_not_replace_raw_metadata_or_classification() {
    let mut command = Command::new("FakeStopStoredResult", Evidence::Confirmed);
    command.lifecycle.role = Knowledge::known("  stop🧪\r\n".into());
    command.lifecycle.family = Knowledge::known("FakeFamily".into());
    command.lifecycle.context_param = Knowledge::known("FakeContext".into());
    command.effect = Knowledge::known("stored result".into());
    command.roles = Knowledge::known(vec![CommandRole::ResourceStart]);
    command.evidence_kind = Knowledge::known(EvidenceKind::ReceptionWindow);
    let snapshot = catalog(vec![command.clone()]);
    let Lookup::Unique(found) = snapshot.lookup("FakeStopStoredResult") else {
        panic!("missing supplied command")
    };
    // Conflicting-looking text is still opaque, not grounds for correction.
    assert_eq!(found.command, &command);
    assert_eq!(found.command.kind, Knowledge::NotProvided);
}

#[test]
fn shared_semantic_fixture_covers_all_states_and_documented_kinds() {
    let snapshot = fixture::snapshot();
    let commands = snapshot.commands();
    assert_eq!(commands.len(), 5);
    assert_eq!(
        commands[0].roles.value(),
        Some(&vec![
            CommandRole::ResourceStart,
            CommandRole::ContextDefinition,
            CommandRole::ContextReference,
        ])
    );
    assert_eq!(commands[0].roles.status(), KnowledgeStatus::Known);
    assert_eq!(
        commands[0].evidence_kind,
        Knowledge::known(EvidenceKind::ReceptionWindow)
    );
    assert_eq!(commands[1].roles, Knowledge::NotProvided);
    assert_eq!(commands[1].evidence_kind, Knowledge::NotProvided);
    assert_eq!(
        commands[2].roles.value(),
        Some(&vec![
            CommandRole::ResourceStop,
            CommandRole::ContextReference,
        ])
    );
    assert_eq!(commands[2].roles.status(), KnowledgeStatus::Unverified);
    assert_eq!(
        commands[2].evidence_kind,
        Knowledge::unverified(EvidenceKind::StateCapture, contract_id("HC-062"))
    );
    assert_eq!(
        commands[3].roles,
        Knowledge::unverified(
            vec![CommandRole::Other("  가짜 역할🧪\r\n".into())],
            contract_id("HC-159"),
        )
    );
    assert_eq!(
        commands[3].evidence_kind,
        Knowledge::unverified(
            EvidenceKind::Other("  가짜 증거🚀\r\n".into()),
            contract_id("HC-065"),
        )
    );
    assert_eq!(
        commands[4].evidence_kind,
        Knowledge::unverified(EvidenceKind::StoredResult, contract_id("HC-064"))
    );
    for command in commands {
        let Lookup::Unique(exact) = snapshot.lookup(&command.name) else {
            panic!("fixture is not available through public lookup")
        };
        assert_eq!(exact.command, command);
        assert_eq!(snapshot.search(&command.name)[0].command, command);
    }
}
