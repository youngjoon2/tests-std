//! Sole wire-contract module (R3/HB-9). Documented rows are still unverified.
//! Field/argument literals below cite the register; fixtures are independent.

use crate::*;
use hbs_catalog::{Command, ContractId, Coverage, Evidence, KbCard, Knowledge, UnverifiedBasis};
use hbs_rpc::{Environment, LaunchSpec, Output, Termination};
use serde::de::{MapAccess, Visitor};
use serde_json::value::RawValue;
use std::{collections::BTreeMap, fmt, path::PathBuf};

// HC-004: document 04 §1 L10–14, CLI argv (example values are caller inputs).
const CAPABILITIES: &str = "capabilities";
const CATALOG: &str = "catalog";
const KB: &str = "kb";
const STATUS: &str = "status";
const SEARCH: &str = "search";
const GET: &str = "get";
const JSON: &str = "--json";
const KIND: &str = "--kind";
const TOP_K: &str = "--top-k";
// HC-102: document 04 §6 L84; inherit the parent, override this pair only.
const BUSY_POLICY: &str = "HILBENCH_BUSY_POLICY";
const FAIL: &str = "fail";
// HC-197/198: opaque metadata. Not version identifiers.
const SCHEMA: &str = "schema";
const FEATURES: &str = "features";
const TOOL: &str = "tool";
const COMMANDS: &str = "commands";
// HC-199: optional metadata and required name; no semantic classification.
const NAME: &str = "name";
const ALIASES: &str = "aliases";
const ALLOWED_KEYS: &str = "allowed_keys";
const LIFECYCLE: &str = "lifecycle";
const ROLE: &str = "role";
const FAMILY: &str = "family";
const CONTEXT_PARAM: &str = "context_param";
const EFFECT: &str = "effect";
// HC-200 (HC-076/081): KB envelope; only the integer token 1 is accepted.
const SCHEMA_VERSION: &str = "schema_version";
const VERSION: &str = "1";
const OK: &str = "ok";
const DATA: &str = "data";
const ERROR: &str = "error";
const CODE: &str = "code";
const MESSAGE: &str = "message";
// HC-202/203 (HC-011/161): result list, body and opaque continuation.
const RESULTS: &str = "results";
const ID: &str = "id";
const SNIPPET: &str = "snippet";
const BODY: &str = "body";
const SOURCES: &str = "sources";
const NEXT_PART: &str = "next_part";
const NEXT_OFFSET: &str = "next_offset";
// HC-162: opt-in generalization of document 04 §1 L14, not a known ID scheme.
const COMMAND_ID_PREFIX: &str = "cmd:";
// Studio surrogate contract, NOT hilbench facts (register §0, T022 decision f).
// Presence of this object declares a surrogate; scenario is a required string.
const SURROGATE: &str = "hbstudio_surrogate";
const SCENARIO: &str = "scenario";
// HC-204: only code zero AND a valid success shape constitutes query success.
const SUCCESS_EXIT: i64 = 0;

const fn documented(id: &'static str) -> Contract {
    Contract {
        id,
        status: ContractStatus::DocumentedUnverified,
    }
}
const fn assumed(id: &'static str) -> Contract {
    Contract {
        id,
        status: ContractStatus::AssumedUnverified,
    }
}
const REQUEST: Contract = documented("HC-004");

// T022 brief + assumed-query-shapes §3.3, with HC-102 on every route.
pub(crate) fn contracts(query: &Query) -> &'static [Contract] {
    match query {
        Query::Capabilities => {
            const {
                &[
                    REQUEST,
                    documented("HC-102"),
                    assumed("HC-155"),
                    assumed("HC-156"),
                    assumed("HC-157"),
                    assumed("HC-196"),
                    assumed("HC-197"),
                    assumed("HC-204"),
                ]
            }
        }
        Query::Catalog => {
            const {
                &[
                    REQUEST,
                    documented("HC-075"),
                    documented("HC-102"),
                    assumed("HC-155"),
                    assumed("HC-159"),
                    assumed("HC-196"),
                    assumed("HC-198"),
                    assumed("HC-199"),
                    assumed("HC-204"),
                ]
            }
        }
        Query::KbStatus => {
            const {
                &[
                    REQUEST,
                    documented("HC-076"),
                    documented("HC-102"),
                    assumed("HC-155"),
                    assumed("HC-161"),
                    assumed("HC-196"),
                    assumed("HC-200"),
                    assumed("HC-201"),
                    assumed("HC-204"),
                ]
            }
        }
        Query::KbSearch { .. } => {
            const {
                &[
                    REQUEST,
                    documented("HC-076"),
                    documented("HC-102"),
                    assumed("HC-155"),
                    assumed("HC-161"),
                    assumed("HC-196"),
                    assumed("HC-200"),
                    assumed("HC-202"),
                    assumed("HC-204"),
                ]
            }
        }
        Query::KbGet { id } if id.assembled => {
            const {
                &[
                    REQUEST,
                    documented("HC-076"),
                    documented("HC-102"),
                    assumed("HC-155"),
                    documented("HC-011"),
                    assumed("HC-161"),
                    assumed("HC-196"),
                    assumed("HC-200"),
                    assumed("HC-203"),
                    assumed("HC-204"),
                    assumed("HC-162"),
                ]
            }
        }
        Query::KbGet { .. } => {
            const {
                &[
                    REQUEST,
                    documented("HC-076"),
                    documented("HC-102"),
                    assumed("HC-155"),
                    documented("HC-011"),
                    assumed("HC-161"),
                    assumed("HC-196"),
                    assumed("HC-200"),
                    assumed("HC-203"),
                    assumed("HC-204"),
                ]
            }
        }
    }
}

fn evidence(query: &Query) -> Result<Evidence, ErrorKind> {
    let first = ContractId::new(REQUEST.id).map_err(ErrorKind::ContractDefinition)?;
    let rest = contracts(query)
        .iter()
        .skip(1)
        .map(|row| ContractId::new(row.id))
        .collect::<Result<Vec<_>, _>>()
        .map_err(ErrorKind::ContractDefinition)?;
    Ok(Evidence::Unverified(UnverifiedBasis::new(first, rest)))
}

pub(crate) fn command_id(name: &str) -> KbId {
    KbId {
        value: format!("{COMMAND_ID_PREFIX}{name}"),
        assembled: true,
    }
}

pub(crate) fn launch(executable: PathBuf, cwd: PathBuf, query: &Query) -> LaunchSpec {
    let args = match query {
        Query::Capabilities => vec![CAPABILITIES, JSON],
        Query::Catalog => vec![CATALOG, JSON],
        Query::KbStatus => vec![KB, STATUS, JSON],
        Query::KbSearch { query, kind, top_k } => {
            vec![KB, SEARCH, query, KIND, kind, TOP_K, top_k, JSON]
        }
        Query::KbGet { id } => vec![KB, GET, id.as_str(), JSON],
    };
    LaunchSpec {
        executable,
        cwd,
        args: args.into_iter().map(Into::into).collect(),
        environment: Environment::InheritAndOverride(vec![(BUSY_POLICY.into(), FAIL.into())]),
        termination: Termination::Cooperative,
    }
}

pub(crate) fn decode(query: &Query, output: &Output) -> Result<Reply, Error> {
    decode_inner(query, output).map_err(|kind| Error::captured(query, kind, output))
}

fn decode_inner(query: &Query, output: &Output) -> Result<Reply, ErrorKind> {
    // The byte-only entry respects exactly the RPC capture budget too (ST-3).
    if output.stdout.len() > hbs_rpc::MAX_CAPTURE_BYTES
        || output.stderr.len() > hbs_rpc::MAX_CAPTURE_BYTES
    {
        return Err(ErrorKind::CaptureLimit);
    }
    if output.stdout.is_empty()
        || output
            .stdout
            .iter()
            .all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
    {
        return Err(ErrorKind::EmptyStdout);
    }
    let text = std::str::from_utf8(&output.stdout).map_err(|error| ErrorKind::InvalidUtf8 {
        valid_up_to: error.valid_up_to(),
    })?;
    // RawValue validates one complete JSON document, preserving large numbers.
    let raw: &RawValue = serde_json::from_str(text).map_err(|error| ErrorKind::InvalidJson {
        detail: error.to_string(),
    })?;
    let root = object(raw, "$")?;
    let basis = evidence(query)?;
    let reply = match query {
        Query::Capabilities => Reply::Capabilities(capabilities(&root, basis)?),
        Query::Catalog => Reply::Catalog(catalog(&root, basis)?),
        Query::KbStatus => Reply::KbStatus(KbStatus {
            data: owned(envelope(&root)?),
            evidence: basis,
        }),
        Query::KbSearch { top_k, .. } => Reply::KbSearch(search(envelope(&root)?, top_k, basis)?),
        Query::KbGet { .. } => Reply::KbGet(get(envelope(&root)?, basis)?),
    };
    if output.exit.code != Some(SUCCESS_EXIT) {
        return Err(ErrorKind::ExitMismatch);
    }
    Ok(reply)
}

struct Object<'a> {
    fields: BTreeMap<String, &'a RawValue>,
    raw: &'a RawValue,
    path: String,
}

fn shape(path: &str, problem: ShapeProblem, raw: &RawValue) -> ErrorKind {
    ErrorKind::Shape {
        path: path.into(),
        problem,
        excerpt: Excerpt::new(raw.get().as_bytes()),
    }
}

fn nonnull<'a>(raw: &'a RawValue, path: &str) -> Result<&'a RawValue, ErrorKind> {
    if raw.get() == "null" {
        Err(shape(path, ShapeProblem::Null, raw))
    } else {
        Ok(raw)
    }
}

fn object<'a>(raw: &'a RawValue, path: &str) -> Result<Object<'a>, ErrorKind> {
    nonnull(raw, path)?;
    let mut duplicate = None;
    // HC-196(7), unverified: reject duplicate decoded keys only in objects
    // whose fields we read. RawValue keeps opaque interiors untouched.
    // The complete JSON document has already been validated above.
    let fields = serde::Deserializer::deserialize_map(
        &mut serde_json::Deserializer::from_str(raw.get()),
        ObjectVisitor {
            duplicate: &mut duplicate,
        },
    )
    .map_err(|_| {
        let problem = match duplicate {
            Some(key) => ShapeProblem::DuplicateKey { key },
            None => ShapeProblem::ExpectedObject,
        };
        shape(path, problem, raw)
    })?;
    Ok(Object {
        fields,
        raw,
        path: path.into(),
    })
}

struct ObjectVisitor<'a> {
    duplicate: &'a mut Option<String>,
}

impl<'de> Visitor<'de> for ObjectVisitor<'_> {
    type Value = BTreeMap<String, &'de RawValue>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object with unique keys")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut fields = BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            match fields.entry(key) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(map.next_value::<&'de RawValue>()?);
                }
                std::collections::btree_map::Entry::Occupied(entry) => {
                    *self.duplicate = Some(entry.key().clone());
                    return Err(serde::de::Error::custom("duplicate object key"));
                }
            }
        }
        Ok(fields)
    }
}

impl<'a> Object<'a> {
    fn path(&self, key: &str) -> String {
        format!("{}.{}", self.path, key)
    }

    fn required(&self, key: &str) -> Result<&'a RawValue, ErrorKind> {
        let path = self.path(key);
        let raw = self
            .fields
            .get(key)
            .ok_or_else(|| shape(&path, ShapeProblem::Missing, self.raw))?;
        nonnull(raw, &path)
    }

    fn optional(&self, key: &str) -> Result<Option<&'a RawValue>, ErrorKind> {
        self.fields
            .get(key)
            .map(|raw| nonnull(raw, &self.path(key)))
            .transpose()
    }

    fn string(&self, key: &str) -> Result<String, ErrorKind> {
        string(self.required(key)?, &self.path(key))
    }

    fn optional_string(
        &self,
        key: &str,
        evidence: &Evidence,
    ) -> Result<Knowledge<String>, ErrorKind> {
        self.optional(key)?
            .map(|raw| string(raw, &self.path(key)))
            .transpose()
            .map(|value| knowledge(value, evidence))
    }

    fn optional_strings(
        &self,
        key: &str,
        evidence: &Evidence,
    ) -> Result<Knowledge<Vec<String>>, ErrorKind> {
        self.optional(key)?
            .map(|raw| strings(raw, &self.path(key)))
            .transpose()
            .map(|value| knowledge(value, evidence))
    }
}

fn array<'a>(raw: &'a RawValue, path: &str) -> Result<Vec<&'a RawValue>, ErrorKind> {
    nonnull(raw, path)?;
    serde_json::from_str(raw.get()).map_err(|_| shape(path, ShapeProblem::ExpectedArray, raw))
}

fn string(raw: &RawValue, path: &str) -> Result<String, ErrorKind> {
    nonnull(raw, path)?;
    serde_json::from_str(raw.get()).map_err(|_| shape(path, ShapeProblem::ExpectedString, raw))
}

fn strings(raw: &RawValue, path: &str) -> Result<Vec<String>, ErrorKind> {
    array(raw, path)?
        .into_iter()
        .enumerate()
        .map(|(index, value)| string(value, &format!("{path}[{index}]")))
        .collect()
}

fn owned(raw: &RawValue) -> RawJson {
    RawJson(raw.get().into())
}

fn provided<T>(value: T, evidence: &Evidence) -> Knowledge<T> {
    Knowledge::Provided {
        value,
        evidence: evidence.clone(),
    }
}

fn knowledge<T>(value: Option<T>, evidence: &Evidence) -> Knowledge<T> {
    match value {
        Some(value) => provided(value, evidence),
        None => Knowledge::NotProvided,
    }
}

fn capabilities(root: &Object<'_>, evidence: Evidence) -> Result<Capabilities, ErrorKind> {
    let schema = owned(root.required(SCHEMA)?);
    let features = object(root.required(FEATURES)?, &root.path(FEATURES))?
        .fields
        .into_iter()
        .map(|(name, value)| (name, owned(value)))
        .collect();
    let surrogate = match root.optional(SURROGATE)? {
        None => Surrogate::NotDeclared,
        Some(raw) => Surrogate::Declared {
            scenario: object(raw, &root.path(SURROGATE))?.string(SCENARIO)?,
        },
    };
    Ok(Capabilities {
        schema,
        features,
        surrogate,
        evidence,
    })
}

fn catalog(root: &Object<'_>, evidence: Evidence) -> Result<CatalogReply, ErrorKind> {
    let schema = owned(root.required(SCHEMA)?);
    let tool = owned(root.required(TOOL)?);
    let path = root.path(COMMANDS);
    let commands = array(root.required(COMMANDS)?, &path)?
        .into_iter()
        .enumerate()
        .map(|(index, raw)| command(raw, &format!("{path}[{index}]"), &evidence))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CatalogReply {
        schema,
        tool,
        commands,
        evidence,
    })
}

fn command(raw: &RawValue, path: &str, evidence: &Evidence) -> Result<Command, ErrorKind> {
    command_inner(raw, path, evidence).map_err(|mut error| {
        // HC-199: include the offending element even when it is beyond the
        // stdout prefix and the specific bad field is absent or tiny.
        if let ErrorKind::Shape { excerpt, .. } = &mut error {
            *excerpt = Excerpt::new(raw.get().as_bytes());
        }
        error
    })
}

fn command_inner(raw: &RawValue, path: &str, evidence: &Evidence) -> Result<Command, ErrorKind> {
    let item = object(raw, path)?;
    let mut command = Command::new(item.string(NAME)?, evidence.clone());
    command.aliases = item.optional_strings(ALIASES, evidence)?;
    command.allowed_params = item.optional_strings(ALLOWED_KEYS, evidence)?;
    command.effect = item.optional_string(EFFECT, evidence)?;
    if let Some(raw) = item.optional(LIFECYCLE)? {
        let lifecycle = object(raw, &item.path(LIFECYCLE))?;
        command.lifecycle.role = lifecycle.optional_string(ROLE, evidence)?;
        command.lifecycle.family = lifecycle.optional_string(FAMILY, evidence)?;
        command.lifecycle.context_param = lifecycle.optional_string(CONTEXT_PARAM, evidence)?;
    }
    // HC-154/190: no known fields for classification, roles or evidence kind.
    Ok(command)
}

fn envelope<'a>(root: &Object<'a>) -> Result<&'a RawValue, ErrorKind> {
    let version = root.required(SCHEMA_VERSION)?;
    if version.get() != VERSION {
        return Err(ErrorKind::UnknownSchema {
            excerpt: Excerpt::new(version.get().as_bytes()),
        });
    }
    let ok = root.required(OK)?;
    let ok: bool = serde_json::from_str(ok.get())
        .map_err(|_| shape(&root.path(OK), ShapeProblem::ExpectedBoolean, ok))?;
    let (required, forbidden) = if ok { (DATA, ERROR) } else { (ERROR, DATA) };
    if let Some(raw) = root.fields.get(forbidden) {
        return Err(shape(
            &root.path(forbidden),
            ShapeProblem::ForbiddenField,
            raw,
        ));
    }
    let payload = root.required(required)?;
    if ok {
        Ok(payload)
    } else {
        let error = object(payload, &root.path(ERROR))?;
        Err(ErrorKind::Envelope {
            code: error.string(CODE)?,
            message: error.string(MESSAGE)?,
        })
    }
}

fn search(raw: &RawValue, top_k: &str, evidence: Evidence) -> Result<KbSearch, ErrorKind> {
    let data = object(raw, &format!("$.{DATA}"))?;
    let path = data.path(RESULTS);
    let results = array(data.required(RESULTS)?, &path)?
        .into_iter()
        .enumerate()
        .map(|(index, raw)| {
            let hit = object(raw, &format!("{path}[{index}]"))?;
            Ok(SearchHit {
                id: hit.string(ID)?,
                snippet: hit.string(SNIPPET)?,
            })
        })
        .collect::<Result<Vec<_>, ErrorKind>>()?;
    Ok(KbSearch {
        results,
        requested_top_k: top_k.into(),
        coverage: SearchCoverage::MoreUnknown,
        evidence,
    })
}

fn get(raw: &RawValue, evidence: Evidence) -> Result<KbGet, ErrorKind> {
    let data = object(raw, &format!("$.{DATA}"))?;
    let continuation = Continuation {
        next_part: data.optional(NEXT_PART)?.map(owned),
        next_offset: data.optional(NEXT_OFFSET)?.map(owned),
    };
    let coverage = if continuation.next_part.is_some() || continuation.next_offset.is_some() {
        Coverage::Partial
    } else {
        Coverage::Complete
    };
    let card = KbCard {
        id: data.optional_string(ID, &evidence)?,
        body: data.string(BODY)?,
        sources: data.optional_strings(SOURCES, &evidence)?,
        coverage: provided(coverage, &evidence),
    };
    Ok(KbGet {
        evidence,
        card,
        continuation,
    })
}
