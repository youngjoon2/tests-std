//! Sole wire-contract module (R3/HB-9). Documented rows are still unverified.
//! Field/argument literals below cite the register; fixtures are independent.

use crate::*;
use hbs_catalog::{Command, ContractId, Coverage, Evidence, KbCard, Knowledge, UnverifiedBasis};
use hbs_rpc::{Environment, LaunchSpec, Output, Termination};
use serde_json::value::RawValue;
use std::{collections::BTreeMap, path::PathBuf};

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
// HC-102/212: document 04 §6 L84–85; same environment for CLI and MCP.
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
// HC-200/208 (HC-076/081): shared envelope; only integer token 1 is accepted.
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

// HC-005: document 04 §1 L15, argv, never a shell command.
const MCP: &str = "mcp";
const SERVE: &str = "serve";
const WORKSPACE: &str = "--workspace";
// HC-085/095/209/210: exact advertised tool and its sole input argument.
const INSPECT: &str = "hilbench_inspect_script";
const PATH: &str = "path";
const INPUT_SCHEMA: &str = "inputSchema";
const PROPERTIES: &str = "properties";
const REQUIRED: &str = "required";
// HC-207: MCP result carrier. structuredContent is retained in Message only.
const RESULT: &str = "result";
const CONTENT: &str = "content";
const TYPE: &str = "type";
const TEXT: &str = "text";
const IS_ERROR: &str = "isError";
// HC-211: all inspect data/location keys; MESSAGE is shared with HC-200.
const ERRORS: &str = "errors";
const LINE: &str = "line";
const TC: &str = "tc";
const SEQUENCE: &str = "sequence";
const COMMAND: &str = "command";
const COMMAND_SAMPLES: &str = "command_samples";
const TRUNCATED: &str = "truncated";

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
    let fields = hbs_rpc::object_fields(raw).map_err(|error| {
        let problem = match error {
            hbs_rpc::ObjectError::DuplicateKey { key } => ShapeProblem::DuplicateKey { key },
            hbs_rpc::ObjectError::ExpectedObject => ShapeProblem::ExpectedObject,
        };
        shape(path, problem, raw)
    })?;
    Ok(Object {
        fields,
        raw,
        path: path.into(),
    })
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

// Path and shape bases travel together on every inspect outcome, including
// unavailable and local validation failures. All rows remain unverified.
pub(crate) fn inspect_contracts() -> &'static [Contract] {
    const {
        &[
            documented("HC-005"),
            documented("HC-077"),
            documented("HC-082"),
            documented("HC-085"),
            documented("HC-086"),
            documented("HC-087"),
            documented("HC-088"),
            documented("HC-095"),
            documented("HC-102"),
            documented("HC-103"),
            documented("HC-107"),
            documented("HC-109"),
            assumed("HC-163"),
            assumed("HC-164"),
            assumed("HC-166"),
            assumed("HC-167"),
            assumed("HC-192"),
            assumed("HC-193"),
            assumed("HC-196"),
            assumed("HC-200"),
            assumed("HC-207"),
            assumed("HC-208"),
            assumed("HC-209"),
            assumed("HC-210"),
            assumed("HC-211"),
            assumed("HC-212"),
        ]
    }
}

pub(crate) fn inspect_launch(executable: PathBuf, workspace: PathBuf) -> LaunchSpec {
    LaunchSpec {
        executable,
        args: vec![
            MCP.into(),
            SERVE.into(),
            WORKSPACE.into(),
            workspace.as_os_str().to_owned(),
        ],
        cwd: workspace,
        environment: Environment::InheritAndOverride(vec![(BUSY_POLICY.into(), FAIL.into())]),
        termination: Termination::Cooperative,
    }
}

pub(crate) fn inspect_tool(
    list: &hbs_rpc::mcp::ToolList,
) -> Result<RawJson, InspectUnavailableReason> {
    let parse = || -> Result<_, ErrorKind> {
        let mut matches = Vec::new();
        for (index, raw) in list.tools.iter().enumerate() {
            let tool = object(raw, &format!("$[{index}]"))?;
            if tool.string(NAME)? == INSPECT {
                matches.push(tool);
            }
        }
        Ok(matches)
    };
    let mut matches = parse().map_err(InspectUnavailableReason::Shape)?;
    if matches.len() > 1 {
        return Err(InspectUnavailableReason::AmbiguousTool);
    }
    let Some(tool) = matches.pop() else {
        return Err(InspectUnavailableReason::ToolAbsent);
    };
    let check = || -> Result<_, ErrorKind> {
        let schema = object(tool.required(INPUT_SCHEMA)?, &tool.path(INPUT_SCHEMA))?;
        // MCP validates the schema object but leaves properties' keys opaque.
        let properties = schema
            .optional(PROPERTIES)?
            .map(|raw| object(raw, &schema.path(PROPERTIES)))
            .transpose()?;
        let has_path = properties.is_some_and(|p| p.fields.contains_key(PATH));
        let required = schema
            .optional(REQUIRED)?
            .map(|raw| strings(raw, &schema.path(REQUIRED)))
            .transpose()?;
        let unknown = required
            .into_iter()
            .flatten()
            .filter(|key| key != PATH)
            .collect::<Vec<_>>();
        Ok((has_path, unknown))
    };
    let (has_path, unknown) = check().map_err(InspectUnavailableReason::Shape)?;
    if !has_path {
        return Err(InspectUnavailableReason::PathArgumentAbsent);
    }
    if !unknown.is_empty() {
        return Err(InspectUnavailableReason::UnsupportedRequired(unknown));
    }
    Ok(owned(tool.raw))
}

pub(crate) fn inspect_arguments(path: &str) -> Result<(String, Box<RawValue>), ErrorKind> {
    // Validated before this function; no lossy path coercion or normalization.
    let sent = path.replace('\\', "/");
    let args = serde_json::to_string(&BTreeMap::from([(PATH, &sent)])).map_err(|e| {
        ErrorKind::InvalidJson {
            detail: e.to_string(),
        }
    })?;
    let raw = RawValue::from_string(args).map_err(|e| ErrorKind::InvalidJson {
        detail: e.to_string(),
    })?;
    Ok((sent, raw))
}

type McpCall = std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<hbs_rpc::Message, hbs_rpc::mcp::McpError>> + Send>,
>;

pub(crate) fn inspect_call(
    client: &mut hbs_rpc::mcp::McpClient,
    args: &RawValue,
) -> Result<McpCall, hbs_rpc::mcp::McpError> {
    client.call_tool(INSPECT, args)
}

pub(crate) fn inspect_decode(message: &hbs_rpc::Message) -> InspectOutcome {
    let decode = || -> Result<_, ErrorKind> {
        let message_raw: &RawValue =
            serde_json::from_str(message.raw()).map_err(|e| ErrorKind::InvalidJson {
                detail: e.to_string(),
            })?;
        let root = object(message_raw, "$")?;
        let result = object(root.required(RESULT)?, &root.path(RESULT))?;
        let is_error = result
            .optional(IS_ERROR)?
            .map(|raw| boolean(raw, &result.path(IS_ERROR)))
            .transpose()?;
        let envelope = inspect_envelope(&result);
        Ok((is_error == Some(true), envelope))
    };
    match decode() {
        Err(error) => InspectOutcome::Invalid(error),
        Ok((true, envelope)) => InspectOutcome::ToolFailure {
            envelope: Box::new(envelope),
        },
        Ok((false, Ok(inspection))) => InspectOutcome::Inspection(inspection),
        Ok((false, Err(ErrorKind::Envelope { code, message }))) => {
            InspectOutcome::Envelope { code, message }
        }
        Ok((false, Err(error))) => InspectOutcome::Invalid(error),
    }
}

fn boolean(raw: &RawValue, path: &str) -> Result<bool, ErrorKind> {
    nonnull(raw, path)?;
    serde_json::from_str(raw.get()).map_err(|_| shape(path, ShapeProblem::ExpectedBoolean, raw))
}

fn inspect_envelope(result: &Object<'_>) -> Result<Inspection, ErrorKind> {
    let content_raw = result.required(CONTENT)?;
    let content_path = result.path(CONTENT);
    let content = array(content_raw, &content_path)?;
    let [item] = content.as_slice() else {
        return Err(shape(
            &content_path,
            ShapeProblem::ExpectedSingleText,
            content_raw,
        ));
    };
    let item = object(item, &format!("{content_path}[0]"))?;
    if item.string(TYPE)? != TEXT {
        return Err(shape(
            &item.path(TYPE),
            ShapeProblem::ExpectedSingleText,
            item.raw,
        ));
    }
    let text = item.string(TEXT)?;
    let raw: &RawValue = serde_json::from_str(&text).map_err(|e| ErrorKind::InvalidJson {
        detail: e.to_string(),
    })?;
    // Same duplicate-aware reader and envelope rules as CLI queries.
    let root = object(raw, "$")?;
    inspect_data(envelope(&root)?)
}

fn inspect_data(raw: &RawValue) -> Result<Inspection, ErrorKind> {
    let data = object(raw, &format!("$.{DATA}"))?;
    let errors_path = data.path(ERRORS);
    let errors = array(data.required(ERRORS)?, &errors_path)?
        .into_iter()
        .enumerate()
        .map(|(index, raw)| inspect_diagnostic(raw, &format!("{errors_path}[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let truncation = match data
        .optional(TRUNCATED)?
        .map(|r| boolean(r, &data.path(TRUNCATED)))
        .transpose()?
    {
        Some(true) => InspectTruncation::Truncated,
        Some(false) => InspectTruncation::NotTruncated,
        None => InspectTruncation::Unknown,
    };
    Ok(Inspection {
        errors,
        truncation,
        command_samples: data.optional(COMMAND_SAMPLES)?.map(owned),
        scope: InspectionScope::LimitedStatic,
        build: BuildInspection::NotProvided,
    })
}

fn optional_text(item: &Object<'_>, key: &str) -> Result<Option<String>, ErrorKind> {
    item.optional(key)?
        .map(|raw| string(raw, &item.path(key)))
        .transpose()
}

fn integer_token(raw: &RawValue) -> bool {
    let digits = raw.get().strip_prefix('-').unwrap_or(raw.get());
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn location_number(
    item: &Object<'_>,
    key: &str,
    allow_string: bool,
) -> Result<Option<String>, ErrorKind> {
    item.optional(key)?
        .map(|raw| {
            if integer_token(raw) {
                Ok(raw.get().into())
            } else if allow_string && raw.get().starts_with('"') {
                string(raw, &item.path(key))
            } else {
                Err(shape(
                    &item.path(key),
                    if allow_string {
                        ShapeProblem::ExpectedStringOrInteger
                    } else {
                        ShapeProblem::ExpectedInteger
                    },
                    raw,
                ))
            }
        })
        .transpose()
}

fn inspect_diagnostic(raw: &RawValue, path: &str) -> Result<InspectDiagnostic, ErrorKind> {
    let decode = || {
        if raw.get().starts_with('"') {
            return Ok(InspectDiagnostic::Text(string(raw, path)?));
        }
        if !raw.get().starts_with('{') {
            return Err(shape(path, ShapeProblem::ExpectedStringOrObject, raw));
        }
        let item = object(raw, path)?;
        Ok(InspectDiagnostic::Location(InspectLocation {
            raw: owned(raw),
            message: optional_text(&item, MESSAGE)?,
            line: location_number(&item, LINE, false)?,
            tc: location_number(&item, TC, true)?,
            sequence: location_number(&item, SEQUENCE, true)?,
            command: optional_text(&item, COMMAND)?,
        }))
    };
    decode().map_err(|mut error| {
        if let ErrorKind::Shape { excerpt, .. } = &mut error {
            *excerpt = Excerpt::new(raw.get().as_bytes());
        }
        error
    })
}
