//! FAKE T035 supplier for consumers; no installed hilbench metadata or timing.
#![cfg(test)]

use hbs_catalog::{
    Catalog, Command, ContractId, Evidence, Knowledge, UnverifiedBasis, Versions, WaitBehavior,
};

pub const DOCUMENT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeConditionalT035,FakeLimit=125,900,fake upper bound\n",
    "1,2,FakeConditionalAliasT035,FakeLimit=007,0,fake alias\n",
);

/// No classification supplied: T035 decision 2's primary supported combination.
pub fn snapshot() -> Catalog {
    let mut command = Command::new("FakeConditionalT035", Evidence::Confirmed);
    command.aliases =
        Knowledge::unverified(vec!["FakeConditionalAliasT035".into()], contract("HC-154"));
    // Deliberate disagreement: the supplied key is not filtered against this list.
    command.allowed_params = Knowledge::known(Vec::new());
    command.wait_behavior = Knowledge::Provided {
        value: WaitBehavior::Conditional {
            timeout_param: "FakeLimit".into(),
        },
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            contract("HC-213"),
            vec![contract("HC-057"), contract("HC-058"), contract("HC-213")],
        )),
    };
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![command],
    )
}

fn contract(value: &str) -> ContractId {
    match ContractId::new(value) {
        Ok(id) => id,
        Err(error) => panic!("invalid fixed fixture contract: {error}"),
    }
}
