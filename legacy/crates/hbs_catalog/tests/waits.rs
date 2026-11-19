use hbs_catalog::{
    Catalog, Command, CommandKind, CommandRole, ContractId, Evidence, EvidenceKind, KbCard,
    Knowledge, KnowledgeStatus, Lookup, UnverifiedBasis, Versions, WaitBehavior,
};

#[path = "../fixtures/catalog.rs"]
mod catalog_fixture;
#[path = "../fixtures/roles.rs"]
mod roles_fixture;
#[path = "../fixtures/waits.rs"]
mod waits_fixture;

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

fn assert_lookup_and_search(snapshot: &Catalog, expected: &Command) {
    let aliases = expected.aliases.value().into_iter().flatten();
    for query in std::iter::once(&expected.name).chain(aliases) {
        let Lookup::Unique(exact) = snapshot.lookup(&query.to_ascii_lowercase()) else {
            panic!("expected supplied name or alias")
        };
        let searched = snapshot.search(&query.to_ascii_uppercase());
        assert_eq!(searched.len(), 1);
        for found in [exact.command, searched[0].command] {
            assert_eq!(found, expected);
            assert_eq!(found.wait_behavior, expected.wait_behavior);
            assert_eq!(
                found.wait_behavior.status(),
                expected.wait_behavior.status()
            );
            assert_eq!(
                found.wait_behavior.evidence(),
                expected.wait_behavior.evidence()
            );
        }
    }
}

#[test]
fn wait_variants_preserve_status_and_evidence_in_name_alias_lookup_and_search() {
    // 문서 03 §3 L42~L50 supplies the vocabulary; HC-213 assumes the channel.
    for behavior in [
        WaitBehavior::Direct,
        WaitBehavior::Conditional {
            timeout_param: "FakeTimeout".into(),
        },
        WaitBehavior::Other("가짜 대기🧪".into()),
    ] {
        for evidence in [
            Evidence::Confirmed,
            Evidence::unverified(contract_id("HC-213")),
            Evidence::Unverified(UnverifiedBasis::new(
                contract_id("HC-213"),
                vec![contract_id("HC-057"), contract_id("HC-213")],
            )),
        ] {
            let mut command = Command::new("FakeWaitMatrix", Evidence::Confirmed);
            command.aliases = Knowledge::known(vec!["FakeWaitAlias".into()]);
            command.wait_behavior = Knowledge::Provided {
                value: behavior.clone(),
                evidence: evidence.clone(),
            };
            let snapshot = catalog(vec![command.clone()]);
            assert_lookup_and_search(&snapshot, &command);
            let field = &snapshot.commands()[0].wait_behavior;
            assert_eq!(field.value(), Some(&behavior));
            match &evidence {
                Evidence::Confirmed => assert_eq!(field.status(), KnowledgeStatus::Known),
                Evidence::Unverified(expected) => {
                    assert_eq!(field.status(), KnowledgeStatus::Unverified);
                    let Some(Evidence::Unverified(actual)) = field.evidence() else {
                        panic!("lost unverified evidence")
                    };
                    assert_eq!(
                        actual
                            .contracts()
                            .map(ContractId::as_str)
                            .collect::<Vec<_>>(),
                        expected
                            .contracts()
                            .map(ContractId::as_str)
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}

#[test]
fn timeout_keys_and_unknown_wait_text_remain_byte_exact_without_key_validation() {
    for raw in ["", "timeout", " TimeOut ", " 최대 대기🧪\t\r\n\0e\u{301}𐐀"] {
        for allowed_params in [
            Knowledge::NotProvided,
            Knowledge::known(Vec::new()),
            Knowledge::known(vec!["differentFakeKey".into()]),
            Knowledge::known(vec![raw.into()]),
        ] {
            for behavior in [
                WaitBehavior::Conditional {
                    timeout_param: raw.into(),
                },
                WaitBehavior::Other(raw.into()),
            ] {
                let mut command = Command::new("FakeRawWait", Evidence::Confirmed);
                command.aliases = Knowledge::known(vec!["FakeRawAlias".into()]);
                command.allowed_params = allowed_params.clone();
                command.wait_behavior = Knowledge::unverified(behavior, contract_id("HC-213"));
                let snapshot = catalog(vec![command.clone()]);
                assert_lookup_and_search(&snapshot, &command);
                let text = match snapshot.commands()[0].wait_behavior.value() {
                    Some(WaitBehavior::Conditional { timeout_param }) => timeout_param,
                    Some(WaitBehavior::Other(text)) => text,
                    other => panic!("reclassified raw value: {other:?}"),
                };
                assert_eq!(text.as_bytes(), raw.as_bytes());
            }
        }
    }
}

#[test]
fn suggestive_names_and_metadata_never_supply_wait_behavior() {
    // 문서 03 §3 L51 / HC-059: these names are fake test inputs, not a mapping.
    for name in ["WaitForCanSleep", "Wait", "WaitTime", "WaitForFake"] {
        for kind in [
            Knowledge::NotProvided,
            Knowledge::known(CommandKind::Wait),
            Knowledge::known(CommandKind::Other("Conditional".into())),
        ] {
            let mut command = Command::new(name, Evidence::Confirmed);
            command.aliases = Knowledge::known(vec!["FakeWaitAlias".into()]);
            command.allowed_params = Knowledge::known(vec!["timeout".into(), "waitTime".into()]);
            command.lifecycle.role = Knowledge::known("Conditional".into());
            command.lifecycle.family = Knowledge::known("Wait".into());
            command.lifecycle.context_param = Knowledge::known("timeout".into());
            command.effect = Knowledge::known("Direct wait; conditional timeout".into());
            command.kind = kind;
            command.roles = Knowledge::known(vec![CommandRole::Other("Wait".into())]);
            command.evidence_kind = Knowledge::known(EvidenceKind::StateCapture);
            command.kb_cards = Knowledge::known(vec![KbCard {
                id: Knowledge::known("FakeWaitCard".into()),
                body: "Conditional wait: timeout. 직접 대기 waitTime".into(),
                sources: Knowledge::NotProvided,
                coverage: Knowledge::NotProvided,
            }]);
            let snapshot = catalog(vec![command.clone()]);
            assert_lookup_and_search(&snapshot, &command);
            let field = &snapshot.commands()[0].wait_behavior;
            assert_eq!(field, &Knowledge::NotProvided);
            assert_eq!(field.status(), KnowledgeStatus::NotProvided);
            assert!(field.value().is_none());
            assert!(field.evidence().is_none());
        }
    }
}

#[test]
fn supplied_wait_behavior_and_classification_never_repair_each_other() {
    for kind in [
        Knowledge::NotProvided,
        Knowledge::known(CommandKind::Action),
        Knowledge::known(CommandKind::Expect),
        Knowledge::known(CommandKind::Wait),
        Knowledge::unverified(
            CommandKind::Other("  가짜 분류🚀 ".into()),
            contract_id("HC-154"),
        ),
    ] {
        for behavior in [
            WaitBehavior::Direct,
            WaitBehavior::Conditional {
                timeout_param: "FakeLimit".into(),
            },
            WaitBehavior::Other(" Wait ".into()),
        ] {
            let mut command = Command::new("FakeIndependentWait", Evidence::Confirmed);
            command.aliases = Knowledge::known(vec!["FakeIndependentAlias".into()]);
            command.kind = kind.clone();
            command.wait_behavior = Knowledge::unverified(behavior, contract_id("HC-213"));
            let snapshot = catalog(vec![command.clone()]);
            assert_lookup_and_search(&snapshot, &command);
        }
    }
}

#[test]
fn existing_fixtures_leave_wait_behavior_not_provided() {
    for snapshot in [catalog_fixture::snapshot(), roles_fixture::snapshot()] {
        assert!(!snapshot.commands().is_empty());
        for command in snapshot.commands() {
            assert_eq!(command.wait_behavior, Knowledge::NotProvided);
            let Lookup::Unique(found) = snapshot.lookup(&command.name) else {
                panic!("existing fixture command is missing")
            };
            assert_eq!(found.command.wait_behavior, Knowledge::NotProvided);
            assert!(
                snapshot
                    .search(&command.name)
                    .iter()
                    .all(|found| { found.command.wait_behavior == Knowledge::NotProvided })
            );
        }
    }
}

#[test]
fn shared_wait_fixture_covers_states_variants_and_conflicting_inputs() {
    let snapshot = waits_fixture::snapshot();
    let commands = snapshot.commands();
    assert_eq!(commands.len(), 5);
    assert_eq!(
        commands[0].wait_behavior,
        Knowledge::known(WaitBehavior::Direct)
    );
    assert_eq!(commands[1].wait_behavior, Knowledge::NotProvided);
    assert_eq!(
        commands[2].wait_behavior,
        Knowledge::Provided {
            value: WaitBehavior::Conditional {
                timeout_param: " 최대Timeout🧪 ".into()
            },
            evidence: Evidence::Unverified(UnverifiedBasis::new(
                contract_id("HC-213"),
                vec![contract_id("HC-057"), contract_id("HC-058")],
            )),
        }
    );
    assert_eq!(
        commands[3].wait_behavior,
        Knowledge::unverified(
            WaitBehavior::Other("  가짜 대기🚀\r\n".into()),
            contract_id("HC-213"),
        )
    );
    assert_eq!(commands[4].kind, Knowledge::known(CommandKind::Wait));
    assert_eq!(commands[4].allowed_params, Knowledge::known(Vec::new()));
    assert_eq!(
        commands[4].wait_behavior,
        Knowledge::known(WaitBehavior::Conditional {
            timeout_param: "FakeLimit".into(),
        })
    );
    for command in commands {
        assert_lookup_and_search(&snapshot, command);
    }
}
