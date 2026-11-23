//! The closed, versioned fault-file grammar of `hbs_sim.md` 28.6.

use hbs_schema::{Name, TreeKind, TreeTable};
use hbs_sim::{Fault, FaultAt, FaultKind, FaultPlan};
use std::num::NonZeroU32;

pub(super) fn plan(bytes: &[u8]) -> Result<FaultPlan, String> {
    let tree = hbs_files::parse_toml(bytes)
        .map_err(|error| format!("the fault plan is not TOML: {error:?}"))?;
    keys(&tree.root, &["schema", "fault"])?;
    if integer(&tree.root, "schema")? != 1 {
        return Err("the fault plan schema is not 1".to_owned());
    }
    let Some(entry) = tree.root.get("fault") else {
        return Ok(FaultPlan { faults: Vec::new() });
    };
    let TreeKind::Array(entries) = &entry.value.kind else {
        return Err("fault must be an array of tables".to_owned());
    };
    let mut faults = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let TreeKind::Table(table) = &entry.kind else {
            return Err(format!("fault {} must be a table", index + 1));
        };
        faults.push(fault(table).map_err(|detail| format!("fault {}: {detail}", index + 1))?);
    }
    Ok(FaultPlan { faults })
}

fn fault(table: &TreeTable) -> Result<Fault, String> {
    let kind = text(table, "kind")?;
    let extra: &[&str] = match kind {
        "reject" => &["detail"],
        "out_of_limit" => &["field", "value"],
        "no_reply" | "late_reply" => &[],
        "exit" => &["code"],
        _ => return Err(format!("unknown fault kind {kind}")),
    };
    let mut allowed = vec!["role", "member", "occurrence", "kind"];
    allowed.extend_from_slice(extra);
    keys(table, &allowed)?;
    let role = name(table, "role")?;
    let member = name(table, "member")?;
    let occurrence = u32::try_from(integer(table, "occurrence")?)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| "occurrence must be an integer in 1..=4294967295".to_owned())?;
    let kind = match kind {
        "reject" => FaultKind::Reject {
            detail: text(table, "detail")?.to_owned(),
        },
        "out_of_limit" => FaultKind::OutOfLimit {
            field: name(table, "field")?,
            value: text(table, "value")?.to_owned(),
        },
        "no_reply" => FaultKind::NoReply,
        "late_reply" => FaultKind::LateReply,
        "exit" => FaultKind::Exit {
            code: u8::try_from(integer(table, "code")?)
                .map_err(|_| "code must be an integer in 0..=255".to_owned())?,
        },
        _ => return Err(format!("unknown fault kind {kind}")),
    };
    Ok(Fault {
        at: FaultAt {
            role,
            member,
            occurrence,
        },
        kind,
    })
}

fn keys(table: &TreeTable, allowed: &[&str]) -> Result<(), String> {
    for entry in &table.entries {
        if !allowed.contains(&entry.key.as_str()) {
            return Err(format!("key {} is not allowed here", entry.key));
        }
    }
    Ok(())
}

fn value<'a>(table: &'a TreeTable, key: &str) -> Result<&'a TreeKind, String> {
    table
        .get(key)
        .map(|entry| &entry.value.kind)
        .ok_or_else(|| format!("missing key {key}"))
}

fn integer(table: &TreeTable, key: &str) -> Result<i128, String> {
    match value(table, key)? {
        TreeKind::Integer(value) => Ok(*value),
        _ => Err(format!("{key} must be an integer")),
    }
}

fn text<'a>(table: &'a TreeTable, key: &str) -> Result<&'a str, String> {
    match value(table, key)? {
        TreeKind::Text(value) => Ok(value),
        _ => Err(format!("{key} must be text")),
    }
}

fn name(table: &TreeTable, key: &str) -> Result<Name, String> {
    Name::new(text(table, key)?).ok_or_else(|| format!("{key} must be a name"))
}
