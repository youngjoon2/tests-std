//! FAKE supplier data. Names and role mappings are not installed hilbench facts.
//! The context rows alone are copied from 문서 02 §3 L52~L53.
#![cfg(test)]
use hbs_catalog::{
    Catalog, Command, CommandKind, CommandRole, ContractId, Evidence, Knowledge, Versions,
};

pub const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
pub const CONTEXT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,SetContextValue,key=counter;value=3,0,저장\n",
    "1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,확인\n",
);

pub fn supplied(name: &str, kind: CommandKind, roles: Vec<CommandRole>, key: &str) -> Command {
    let mut command = Command::new(name, Evidence::unverified(contract("HC-159")));
    command.kind = Knowledge::unverified(kind, contract("HC-154"));
    command.roles = Knowledge::unverified(roles, contract("HC-190"));
    command.lifecycle.context_param = Knowledge::unverified(key.into(), contract("HC-159"));
    command
}

pub fn catalog(commands: Vec<Command>) -> Catalog {
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        commands,
    )
}

pub fn snapshot() -> Catalog {
    catalog(vec![
        supplied(
            "FakeBegin",
            CommandKind::Action,
            vec![CommandRole::ResourceStart],
            "token",
        ),
        supplied(
            "FakeEnd",
            CommandKind::Action,
            vec![CommandRole::ResourceStop],
            "token",
        ),
        supplied(
            "SetContextValue",
            CommandKind::Action,
            vec![CommandRole::ContextDefinition],
            "key",
        ),
        supplied(
            "ExpectContextValue",
            CommandKind::Expect,
            vec![CommandRole::ContextReference],
            "contextVar",
        ),
        supplied(
            "FakeAction",
            CommandKind::Action,
            vec![CommandRole::ContextDefinition],
            "key",
        ),
        supplied(
            "FakeExpect",
            CommandKind::Expect,
            vec![CommandRole::ContextReference],
            "key",
        ),
        supplied("Wait", CommandKind::Wait, vec![], ""),
    ])
}

pub fn contract(id: &str) -> ContractId {
    match ContractId::new(id) {
        Ok(value) => value,
        Err(error) => panic!("invalid fixture contract: {error}"),
    }
}
