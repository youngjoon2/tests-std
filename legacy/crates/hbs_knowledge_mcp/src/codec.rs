use crate::{FORMAT_VERSION, Snapshot, SnapshotError, SnapshotErrorKind, Surrogate};
use hbs_catalog::*;
use hbs_rpc::{RawValue, object_fields};
use serde_json::{Map, Value, json};

type Result<T> = std::result::Result<T, SnapshotError>;
fn shape(detail: impl Into<String>) -> SnapshotError {
    SnapshotError::new(SnapshotErrorKind::Shape, detail)
}

// Validate depth with Value's default recursion limit FIRST. RawValue alone
// accepts deep trees. All duplicate detection delegates to I10, never a scanner.
pub(crate) fn unique_json(text: &str) -> std::result::Result<Value, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let raw: &RawValue = serde_json::from_str(text).map_err(|e| e.to_string())?;
    unique_raw(raw)?;
    Ok(value)
}

fn unique_raw(raw: &RawValue) -> std::result::Result<(), String> {
    if raw.get().starts_with('{') {
        for value in object_fields(raw).map_err(|e| format!("{e:?}"))?.values() {
            unique_raw(value)?;
        }
    } else if raw.get().starts_with('[') {
        let values: Vec<&RawValue> = serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
        for value in values {
            unique_raw(value)?;
        }
    }
    Ok(())
}

fn object<'a>(v: &'a Value, keys: &[&str]) -> Result<&'a Map<String, Value>> {
    let map = v.as_object().ok_or_else(|| shape("expected object"))?;
    if map.len() != keys.len() || keys.iter().any(|k| !map.contains_key(*k)) {
        return Err(shape(format!("expected exactly fields {keys:?}")));
    }
    Ok(map)
}
fn field<'a>(v: &'a Value, key: &str) -> Result<&'a Value> {
    v.get(key).ok_or_else(|| shape(format!("missing {key}")))
}
fn string(v: &Value) -> Result<String> {
    v.as_str()
        .map(str::to_owned)
        .ok_or_else(|| shape("expected string"))
}
fn list<T>(v: &Value, read: impl Fn(&Value) -> Result<T>) -> Result<Vec<T>> {
    v.as_array()
        .ok_or_else(|| shape("expected array"))?
        .iter()
        .map(read)
        .collect()
}

pub(crate) fn evidence(e: &Evidence) -> Value {
    match e {
        Evidence::Confirmed => json!({"status":"confirmed"}),
        Evidence::Unverified(basis) => {
            json!({"status":"unverified","contracts":basis.contracts().map(ContractId::as_str).collect::<Vec<_>>()})
        }
    }
}
fn read_evidence(v: &Value) -> Result<Evidence> {
    match field(v, "status")?.as_str() {
        Some("confirmed") => {
            object(v, &["status"])?;
            Ok(Evidence::Confirmed)
        }
        Some("unverified") => {
            object(v, &["status", "contracts"])?;
            let mut ids = list(field(v, "contracts")?, |v| {
                ContractId::new(string(v)?).map_err(|e| shape(e.to_string()))
            })?
            .into_iter();
            let first = ids
                .next()
                .ok_or_else(|| shape("unverified evidence needs at least one HC ID"))?;
            Ok(Evidence::Unverified(UnverifiedBasis::new(
                first,
                ids.collect(),
            )))
        }
        _ => Err(shape("unknown evidence status")),
    }
}
fn knowledge<T>(k: &Knowledge<T>, write: impl Fn(&T) -> Value) -> Value {
    match k {
        Knowledge::NotProvided => json!({"status":"not_provided"}),
        Knowledge::Provided { value, evidence: e } => json!({
            "status": if matches!(e, Evidence::Confirmed) { "known" } else { "unverified" },
            "value":write(value),"evidence":evidence(e)
        }),
    }
}
fn read_knowledge<T>(v: &Value, read: impl Fn(&Value) -> Result<T>) -> Result<Knowledge<T>> {
    let status = field(v, "status")?.as_str();
    if status == Some("not_provided") {
        object(v, &["status"])?;
        return Ok(Knowledge::NotProvided);
    }
    object(v, &["status", "value", "evidence"])?;
    let evidence = read_evidence(field(v, "evidence")?)?;
    let expected = if matches!(evidence, Evidence::Confirmed) {
        "known"
    } else {
        "unverified"
    };
    if status != Some(expected) {
        return Err(shape("knowledge status disagrees with evidence"));
    }
    Ok(Knowledge::Provided {
        value: read(field(v, "value")?)?,
        evidence,
    })
}
fn text(v: &impl AsRef<str>) -> Value {
    Value::String(v.as_ref().to_owned())
}
fn texts(v: &Vec<String>) -> Value {
    json!(v)
}

// Tagged internal variants prevent Other("Action") from becoming Action.
macro_rules! variants {
    ($write:ident, $read:ident, $ty:ident, $($tag:ident),+) => {
        fn $write(v: &$ty) -> Value {
            match v {
                $($ty::$tag => json!({"type":stringify!($tag)}),)+
                $ty::Other(value) => json!({"type":"Other","value":value}),
            }
        }
        fn $read(v: &Value) -> Result<$ty> {
            match field(v, "type")?.as_str() {
                $(Some(stringify!($tag)) => { object(v, &["type"])?; Ok($ty::$tag) },)+
                Some("Other") => { object(v, &["type", "value"])?; Ok($ty::Other(string(field(v, "value")?)?)) },
                _ => Err(shape(concat!("unknown ", stringify!($ty), " tag"))),
            }
        }
    }
}
variants!(kind, read_kind, CommandKind, Action, Expect, Wait);
variants!(
    role,
    read_role,
    CommandRole,
    ResourceStart,
    ResourceStop,
    ContextDefinition,
    ContextReference
);
variants!(
    evidence_kind,
    read_evidence_kind,
    EvidenceKind,
    ReceptionWindow,
    StateCapture,
    StoredResult
);
fn wait(v: &WaitBehavior) -> Value {
    match v {
        WaitBehavior::Direct => json!({"type":"Direct"}),
        WaitBehavior::Conditional { timeout_param } => {
            json!({"type":"Conditional","timeout_param":timeout_param})
        }
        WaitBehavior::Other(value) => json!({"type":"Other","value":value}),
    }
}
fn read_wait(v: &Value) -> Result<WaitBehavior> {
    match field(v, "type")?.as_str() {
        Some("Direct") => {
            object(v, &["type"])?;
            Ok(WaitBehavior::Direct)
        }
        Some("Conditional") => {
            object(v, &["type", "timeout_param"])?;
            Ok(WaitBehavior::Conditional {
                timeout_param: string(field(v, "timeout_param")?)?,
            })
        }
        Some("Other") => {
            object(v, &["type", "value"])?;
            Ok(WaitBehavior::Other(string(field(v, "value")?)?))
        }
        _ => Err(shape("unknown WaitBehavior tag")),
    }
}
fn card(v: &KbCard) -> Value {
    json!({"id":knowledge(&v.id, text),"body":v.body,"sources":knowledge(&v.sources,texts),
        "coverage":knowledge(&v.coverage,|c| json!(match c { Coverage::Complete=>"Complete",Coverage::Partial=>"Partial" }))})
}
fn read_card(v: &Value) -> Result<KbCard> {
    object(v, &["id", "body", "sources", "coverage"])?;
    Ok(KbCard {
        id: read_knowledge(field(v, "id")?, string)?,
        body: string(field(v, "body")?)?,
        sources: read_knowledge(field(v, "sources")?, |v| list(v, string))?,
        coverage: read_knowledge(field(v, "coverage")?, |v| match v.as_str() {
            Some("Complete") => Ok(Coverage::Complete),
            Some("Partial") => Ok(Coverage::Partial),
            _ => Err(shape("unknown coverage")),
        })?,
    })
}
pub(crate) fn command(c: &Command) -> Value {
    json!({"name":c.name,"name_evidence":evidence(&c.name_evidence),
        "aliases":knowledge(&c.aliases,texts),"allowed_params":knowledge(&c.allowed_params,texts),
        "lifecycle":{"role":knowledge(&c.lifecycle.role,text),"family":knowledge(&c.lifecycle.family,text),"context_param":knowledge(&c.lifecycle.context_param,text)},
        "effect":knowledge(&c.effect,text),"kind":knowledge(&c.kind,kind),
        "roles":knowledge(&c.roles,|v| Value::Array(v.iter().map(role).collect())),
        "evidence_kind":knowledge(&c.evidence_kind,evidence_kind),"wait_behavior":knowledge(&c.wait_behavior,wait),
        "kb_cards":knowledge(&c.kb_cards,|v| Value::Array(v.iter().map(card).collect()))})
}
fn read_command(v: &Value) -> Result<Command> {
    object(
        v,
        &[
            "name",
            "name_evidence",
            "aliases",
            "allowed_params",
            "lifecycle",
            "effect",
            "kind",
            "roles",
            "evidence_kind",
            "wait_behavior",
            "kb_cards",
        ],
    )?;
    let l = field(v, "lifecycle")?;
    object(l, &["role", "family", "context_param"])?;
    Ok(Command {
        name: string(field(v, "name")?)?,
        name_evidence: read_evidence(field(v, "name_evidence")?)?,
        aliases: read_knowledge(field(v, "aliases")?, |v| list(v, string))?,
        allowed_params: read_knowledge(field(v, "allowed_params")?, |v| list(v, string))?,
        lifecycle: Lifecycle {
            role: read_knowledge(field(l, "role")?, string)?,
            family: read_knowledge(field(l, "family")?, string)?,
            context_param: read_knowledge(field(l, "context_param")?, string)?,
        },
        effect: read_knowledge(field(v, "effect")?, string)?,
        kind: read_knowledge(field(v, "kind")?, read_kind)?,
        roles: read_knowledge(field(v, "roles")?, |v| list(v, read_role))?,
        evidence_kind: read_knowledge(field(v, "evidence_kind")?, read_evidence_kind)?,
        wait_behavior: read_knowledge(field(v, "wait_behavior")?, read_wait)?,
        kb_cards: read_knowledge(field(v, "kb_cards")?, |v| list(v, read_card))?,
    })
}
pub(crate) fn versions(v: &Versions) -> Value {
    json!({"runner":knowledge(&v.runner,text),"catalog":knowledge(&v.catalog,text),"kb":knowledge(&v.kb,text)})
}
pub(crate) fn surrogate(s: &Surrogate) -> Value {
    match s {
        Surrogate::NotDeclared => json!({"status":"not_declared"}),
        Surrogate::Declared { scenario } => json!({"status":"declared","scenario":scenario}),
    }
}
pub(crate) fn encode(s: &Snapshot) -> Value {
    json!({"format_version":FORMAT_VERSION,"surrogate":surrogate(&s.surrogate),"versions":versions(s.catalog.versions()),
        "commands":s.catalog.commands().iter().map(command).collect::<Vec<_>>()})
}
pub(crate) fn decode(source: &str) -> Result<Snapshot> {
    let root = unique_json(source).map_err(shape)?;
    let version = field(&root, "format_version")?
        .as_u64()
        .ok_or_else(|| shape("format_version must be unsigned integer"))?;
    if version != FORMAT_VERSION {
        return Err(SnapshotError::new(
            SnapshotErrorKind::UnsupportedVersion,
            format!("unsupported format_version {version}; expected {FORMAT_VERSION}"),
        ));
    }
    object(
        &root,
        &["format_version", "surrogate", "versions", "commands"],
    )?;
    let s = field(&root, "surrogate")?;
    let surrogate = match field(s, "status")?.as_str() {
        Some("not_declared") => {
            object(s, &["status"])?;
            Surrogate::NotDeclared
        }
        Some("declared") => {
            object(s, &["status", "scenario"])?;
            Surrogate::Declared {
                scenario: string(field(s, "scenario")?)?,
            }
        }
        _ => return Err(shape("unknown surrogate status")),
    };
    let v = field(&root, "versions")?;
    object(v, &["runner", "catalog", "kb"])?;
    let versions = Versions {
        runner: read_knowledge(field(v, "runner")?, string)?,
        catalog: read_knowledge(field(v, "catalog")?, string)?,
        kb: read_knowledge(field(v, "kb")?, string)?,
    };
    Ok(Snapshot {
        catalog: Catalog::new(versions, list(field(&root, "commands")?, read_command)?),
        surrogate,
    })
}
