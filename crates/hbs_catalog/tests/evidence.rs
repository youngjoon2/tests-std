use hbs_catalog::{
    Catalog, Command, ContractId, Evidence, InvalidContractId, Knowledge, KnowledgeStatus, Lookup,
    UnverifiedBasis, Versions,
};

fn snapshot(command: Command) -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![command],
    )
}

fn ids(evidence: &Evidence) -> Vec<&str> {
    let Evidence::Unverified(basis) = evidence else {
        panic!("supplied evidence must stay unverified")
    };
    basis.contracts().map(ContractId::as_str).collect()
}

#[test]
fn route_rows_survive_lookup_with_order_and_duplicates() -> Result<(), InvalidContractId> {
    // assumed-contract §17: documented rows also count until verified. These
    // rows describe CLI/MCP routes (문서 04 §1–3); no wire response is invented.
    let evidence = Evidence::Unverified(UnverifiedBasis::new(
        ContractId::new("HC-084")?,
        ["HC-004", "HC-076", "HC-083", "HC-075", "HC-004"]
            .into_iter()
            .map(ContractId::new)
            .collect::<Result<_, _>>()?,
    ));
    let mut command = Command::new("FakeRoutes", evidence.clone());
    command.aliases = Knowledge::Provided {
        value: vec!["FakeRouteAlias".into()],
        evidence: evidence.clone(),
    };
    let catalog = snapshot(command);
    for query in ["fakeroutes", "fakeroutealias"] {
        let Lookup::Unique(found) = catalog.lookup(query) else {
            panic!("missing supplied command")
        };
        assert_eq!(
            ids(found.names[0].evidence),
            ["HC-084", "HC-004", "HC-076", "HC-083", "HC-075", "HC-004"]
        );
        assert_eq!(found.command.name_evidence, evidence);
        assert_eq!(found.command.aliases.status(), KnowledgeStatus::Unverified);
        assert_eq!(ids(&found.matching_evidence), ["HC-188"]);
    }
    Ok(())
}

#[test]
fn provider_example_combines_route_and_value_contracts() -> Result<(), InvalidContractId> {
    // docs/interfaces/hbs_catalog.md §4 example: fictional, already decoded
    // memory input. Route HC-083 and metadata HC-159 are both still unverified.
    let keys = Knowledge::Provided {
        value: vec!["FakeKey".to_owned()],
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            ContractId::new("HC-083")?,
            vec![ContractId::new("HC-159")?],
        )),
    };
    let mut command = Command::new(
        "FakeProvider",
        Evidence::Unverified(UnverifiedBasis::new(
            ContractId::new("HC-083")?,
            vec![ContractId::new("HC-159")?],
        )),
    );
    command.allowed_params = keys;
    let catalog = snapshot(command);
    let Lookup::Unique(found) = catalog.lookup("fakeprovider") else {
        panic!("missing supplied command")
    };
    let supplied = &found.command.allowed_params;
    assert_eq!(supplied.value(), Some(&vec!["FakeKey".to_owned()]));
    assert_eq!(supplied.status(), KnowledgeStatus::Unverified);
    assert_eq!(ids(supplied.evidence().unwrap()), ["HC-083", "HC-159"]);
    Ok(())
}

#[test]
fn every_t008_id_retains_its_spelling_and_status() -> Result<(), InvalidContractId> {
    for spelling in [
        "HC-007", "HC-008", "HC-009", "HC-010", "HC-011", "HC-012", "HC-154", "HC-157", "HC-158",
        "HC-159", "HC-160", "HC-161", "HC-162", "HC-188",
    ] {
        let catalog = snapshot(Command::new(
            "FakePriorContract",
            Evidence::unverified(ContractId::new(spelling)?),
        ));
        let Lookup::Unique(found) = catalog.lookup("fakepriorcontract") else {
            panic!("missing supplied command")
        };
        assert_eq!(ids(found.names[0].evidence), [spelling]);
        assert_eq!(ids(&found.command.name_evidence), [spelling]);
    }
    Ok(())
}

#[test]
fn valid_id_spelling_is_opaque_and_not_bounded_by_register_or_integer_size()
-> Result<(), InvalidContractId> {
    // Syntax probes, not claims that these rows exist. The last suffix exceeds
    // u128, so parsing a number or imposing a current register maximum fails.
    for spelling in [
        "HC-000",
        "HC-001",
        "HC-0004",
        "HC-1000",
        "HC-99999999999999999999999999999999999999999999999999",
    ] {
        let mut input = spelling.to_owned();
        let contract = ContractId::new(input.clone())?;
        input.clear();
        assert_eq!(contract.as_str(), spelling);
        let catalog = snapshot(Command::new("FakeOpenId", Evidence::unverified(contract)));
        let Lookup::Unique(found) = catalog.lookup("fakeopenid") else {
            panic!("missing supplied command")
        };
        assert_eq!(ids(found.names[0].evidence), [spelling]);
    }
    assert_ne!(ContractId::new("HC-004")?, ContractId::new("HC-0004")?);
    Ok(())
}

#[test]
fn malformed_ids_return_errors_with_the_exact_input() {
    for input in [
        "",
        "HC-",
        "HC-4",
        "HC-04",
        "hc-004",
        "Hc-004",
        "HC004",
        "HC_004",
        "HC-+004",
        "HC--004",
        "HC-0.04",
        "HC-004x",
        " HC-004",
        "HC-004 ",
        "HC-004\n",
        "HC-0\t04",
        "HC-004\0",
        "HC-００４",
        "HC-٠٠٤",
        "ＨＣ-004",
        "HC−004",
        "HC-가나다",
        "\u{feff}HC-004",
    ] {
        let error = ContractId::new(input).expect_err(input);
        assert_eq!(error.as_str().as_bytes(), input.as_bytes());
        assert!(error.to_string().contains("expected HC-"));
        assert!(std::error::Error::source(&error).is_none());
    }
}
