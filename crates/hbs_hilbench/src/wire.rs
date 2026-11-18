//! Sole wire-contract module (R3/HB-9). Documented rows are still unverified.
//! Field/argument literals below cite the register; fixtures are independent.

use crate::*;
use hbs_catalog::{
    Command, CommandKind, CommandRole, ContractId, Coverage, Evidence, EvidenceKind, KbCard,
    Knowledge, UnverifiedBasis, WaitBehavior,
};
use hbs_rpc::{Environment, LaunchSpec, Output, Termination};
use serde_json::value::RawValue;
use std::{collections::BTreeMap, path::PathBuf};

// HC-124/175/225: document 05 §6 L83. Parameters is not input Params.
const RESULT_COLUMNS: [&str; 9] = [
    "TC#",
    "Sequence",
    "Command",
    "Parameters",
    "WindowTime",
    "Description",
    "Details",
    "Result",
    "ReasonCode",
];

fn result_evidence(header: ResultHeader) -> Result<ResultEvidence, hbs_catalog::InvalidContractId> {
    let documented = [
        "HC-113", "HC-116", "HC-121", "HC-124", "HC-125", "HC-126", "HC-127", "HC-128",
    ];
    let assumed = ["HC-146", "HC-175", "HC-225"];
    let mut contracts = documented
        .into_iter()
        .map(|id| (id, ContractStatus::DocumentedUnverified))
        .chain(
            assumed
                .into_iter()
                .map(|id| (id, ContractStatus::AssumedUnverified)),
        )
        .map(|(id, status)| {
            Ok(ResultContract {
                id: ContractId::new(id)?,
                status,
            })
        })
        .collect::<Result<Vec<_>, hbs_catalog::InvalidContractId>>()?;
    if header == ResultHeader::SourceLocator {
        for row in source_locator_contracts(&[], Some(SourceLocatorPlace::Results)) {
            contracts.push(ResultContract {
                id: ContractId::new(row.id)?,
                status: row.status,
            });
        }
    }
    Ok(ResultEvidence {
        contracts: contracts.into(),
        // T092 decision 2: explicitly proposed, HC-186 applies only to input TC files.
        encoding: ResultEncodingPolicy::Utf8OnlyUnverifiedProposal,
    })
}

pub(crate) fn read_result(
    bytes: &[u8],
    header: ResultHeader,
) -> Result<ResultFile, hbs_catalog::InvalidContractId> {
    use hbs_doc::{CsvLineKind, CsvText, ParseError, Span, Uncertainty};
    let evidence = result_evidence(header)?;
    let mut columns = RESULT_COLUMNS.to_vec();
    if header == ResultHeader::SourceLocator {
        columns.push("SourceLine");
    }
    let mut file = ResultFile {
        source: bytes.to_vec(),
        parts: Vec::new(),
        shape_errors: Vec::new(),
        limitations: vec![
            ResultLimitation::InputCorrespondenceUnknown,
            ResultLimitation::ReportingCompletenessUnknown,
        ],
        evidence,
    };
    let csv = match CsvText::parse(bytes) {
        Ok(csv) => csv,
        Err(ParseError::InvalidUtf8 {
            valid_up_to,
            error_len,
        }) => {
            file.parts.push(ResultPart::Undecoded(Span {
                start: 0,
                end: bytes.len(),
            }));
            file.shape_errors.push(ResultShapeError {
                kind: ResultShapeProblem::InvalidUtf8 {
                    valid_up_to,
                    error_len,
                },
                evidence: file.evidence.clone(),
            });
            file.limitations.push(ResultLimitation::ShapeErrorsPresent);
            return Ok(file);
        }
    };
    if let Some(bom) = csv.bom() {
        file.parts.push(ResultPart::Bom(bom));
    }
    let mut header_seen = false;
    let mut header_valid = false;
    let mut row_seen = false;
    let mut broken = false;
    let mut open_quote = false;
    let mut non_row = false;
    let mut conventions = false;
    for physical in csv.lines() {
        let cells: Vec<_> = physical
            .cells()
            .map(|cell| ResultCell {
                span: cell.span,
                decoded: cell.decoded.ok().map(str::to_owned),
            })
            .collect();
        let mut problems: Vec<_> = physical.issues().map(ResultLineProblem::Csv).collect();
        let mut invalid_cells = false;
        for issue in physical.issues() {
            match issue.reason {
                Uncertainty::LoneCarriageReturn | Uncertainty::MixedLineEndings => {
                    conventions = true
                }
                Uncertainty::QuotedLineBreak | Uncertainty::UnclosedCsvQuote => {
                    open_quote = true;
                    invalid_cells = true;
                }
                _ => invalid_cells = true,
            }
        }
        let non_row_kind = match physical.kind {
            CsvLineKind::Blank => Some(ResultNonRow::Blank),
            CsvLineKind::CommentLike => Some(ResultNonRow::CommentLike),
            CsvLineKind::Unresolved(Uncertainty::WhitespaceOnlyLine) => {
                Some(ResultNonRow::WhitespaceOnly)
            }
            _ => None,
        };
        let kind = if let Some(reason) = non_row_kind {
            non_row = true;
            ResultLineKind::NonRow(reason)
        } else if !header_seen {
            // The first non-blank/non-comment-like physical candidate is the header,
            // even with an unknown first name. Never search later rows for a replacement.
            header_seen = true;
            let differences = (0..cells.len().max(columns.len()))
                .filter_map(|index| {
                    let expected = columns.get(index).copied();
                    let actual = cells.get(index);
                    if expected.is_some()
                        && expected == actual.and_then(|cell| cell.decoded.as_deref())
                    {
                        None
                    } else {
                        Some(ResultHeaderDifference {
                            index,
                            expected,
                            actual_span: actual.map(|cell| cell.span),
                            actual: actual.and_then(|cell| cell.decoded.clone()),
                        })
                    }
                })
                .collect::<Vec<_>>();
            header_valid = differences.is_empty() && !invalid_cells;
            if !header_valid {
                file.shape_errors.push(ResultShapeError {
                    kind: ResultShapeProblem::Header {
                        line: physical.number,
                        span: physical.span,
                        differences,
                        problems: problems.clone(),
                    },
                    evidence: file.evidence.clone(),
                });
                broken |= invalid_cells;
            }
            ResultLineKind::Header
        } else {
            row_seen = true;
            // An unresolved quoted tail is not a new tokenized row with zero columns.
            let continuation = cells.is_empty()
                && matches!(
                    physical.kind,
                    CsvLineKind::Unresolved(Uncertainty::QuotedLineBreak)
                );
            if !continuation && cells.len() != columns.len() {
                problems.push(ResultLineProblem::ColumnCount {
                    expected: columns.len(),
                    actual: cells.len(),
                });
                invalid_cells = true;
            }
            if invalid_cells {
                broken = true;
                ResultLineKind::Broken
            } else if header_valid {
                ResultLineKind::Row
            } else {
                ResultLineKind::Unbound
            }
        };
        let mut source_line = None;
        if kind == ResultLineKind::Row
            && header == ResultHeader::SourceLocator
            && let Some(cell) = cells.get(9)
            && let Some(value) = &cell.decoded
        {
            if positive_decimal(value) {
                source_line = Some(SourceLine(value.clone()));
            } else if !value.is_empty() {
                problems.push(ResultLineProblem::InvalidSourceLine {
                    span: cell.span,
                    evidence: file.evidence.clone(),
                });
                broken = true;
            }
        }
        file.parts.push(ResultPart::Line(ResultLine {
            number: physical.number,
            span: physical.span,
            content: physical.content,
            ending: physical.ending,
            kind,
            cells,
            problems,
            source_line,
        }));
    }
    if !header_seen {
        file.shape_errors.push(ResultShapeError {
            kind: ResultShapeProblem::MissingHeader,
            evidence: file.evidence.clone(),
        });
    }
    for (present, limitation) in [
        (!row_seen, ResultLimitation::NoRows),
        (
            !file.shape_errors.is_empty(),
            ResultLimitation::ShapeErrorsPresent,
        ),
        (broken, ResultLimitation::BrokenLinesPresent),
        (open_quote, ResultLimitation::OpenQuoteAtEnd),
        (non_row, ResultLimitation::NonRowLinesPresent),
        (conventions, ResultLimitation::CsvConventionsUnverified),
    ] {
        if present {
            file.limitations.push(limitation);
        }
    }
    Ok(file)
}

pub(crate) fn result_values(line: &ResultLine) -> Option<ResultValues<'_>> {
    if line.kind != ResultLineKind::Row {
        return None;
    }
    let [
        tc,
        sequence,
        command,
        parameters,
        window_time,
        description,
        details,
        result,
        reason_code,
        ..,
    ] = line.cells.as_slice()
    else {
        return None;
    };
    Some(ResultValues {
        tc: tc.decoded.as_deref()?,
        sequence: sequence.decoded.as_deref()?,
        command: command.decoded.as_deref()?,
        parameters: parameters.decoded.as_deref()?,
        window_time: window_time.decoded.as_deref()?,
        description: description.decoded.as_deref()?,
        details: details.decoded.as_deref()?,
        result: result.decoded.as_deref()?,
        reason_code: reason_code.decoded.as_deref()?,
    })
}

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

// HC-089/090/165/216: exact names, no replacement route.
const START_RUN: &str = "hilbench_start_run";
const GET_JOB: &str = "hilbench_get_job";
const CANCEL_JOB: &str = "hilbench_cancel_job";
const RESULT_SUMMARY: &str = "hilbench_result_summary";

// HC-223/224: SUMMARY JSON is assumed; unknown interiors remain opaque.
const RUN: &str = "run";
const TEST_CASES: &str = "test_cases";
const COMMAND_RESULTS: &str = "command_results";
const REPORTING_COMPLETE: &str = "reporting_complete";
const WARNINGS: &str = "warnings";
const FILES: &str = "files";
const EXISTS: &str = "exists";
// HC-169/217: confirmed mock inputs, with no optional defaults.
const SCRIPT: &str = "script";
const MODE: &str = "mode";
const MOCK: &str = "mock";
const BENCH_CONFIG: &str = "bench_config";
const ELF_PATH: &str = "elf_path";
const REPORT: &str = "report";
// HC-218/220: STATUS and ERROR reuse the same wire spellings above.
const JOB_ID: &str = "job_id";
const EXIT_CODE: &str = "exit_code";
// HC-221: SEQUENCE is a record counter, never current slot position.
const PROGRESS: &str = "progress";
const PHASE: &str = "phase";
const CURRENT_TC: &str = "current_tc";
const CURRENT_SEQUENCE: &str = "current_sequence";
// HC-096/220: known job states, not TC verdicts.
const QUEUED: &str = "queued";
const RUNNING: &str = "running";
const CANCELLING: &str = "cancelling";
const PASSED: &str = "passed";
const FAILED: &str = "failed";
const JOB_ERROR: &str = "error";
const CANCELLED: &str = "cancelled";
// HC-103/107/218/220: preserve every other error code without interpretation.
const BUSY: &str = "busy";
const UNKNOWN_JOB: &str = "unknown_job";
const NOT_FOUND: &str = "not_found";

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

pub(crate) fn query_label(query: &Query) -> &'static str {
    match query {
        Query::Capabilities => CAPABILITIES,
        Query::Catalog => CATALOG,
        Query::KbStatus => "KB status",
        Query::KbSearch { .. } => "KB search",
        Query::KbGet { .. } => "KB get",
    }
}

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

// T089: the probe reuses HC-004/162 argv and reads only an unambiguous name.
// A later malformed catalog entry or nonzero exit does not erase that name.
pub(crate) fn probe_first_command(raw: &RawValue) -> Option<String> {
    let fields = hbs_rpc::object_fields(raw).ok()?;
    let commands: Vec<&RawValue> = serde_json::from_str(fields.get(COMMANDS)?.get()).ok()?;
    commands.into_iter().find_map(|command| {
        let fields = hbs_rpc::object_fields(command).ok()?;
        serde_json::from_str(fields.get(NAME)?.get()).ok()
    })
}

pub(crate) fn probe_search(name: String) -> Query {
    Query::KbSearch {
        query: name,
        kind: COMMAND.into(),
        top_k: "1".into(),
    }
}

// Only these MCP value positions may be disclosed (T089 decision 4, HC-163/095).
// Token references identify exact allowed occurrences, not a global value allowlist:
// the same spelling in a description remains private.
pub(crate) fn probe_metadata(raw: &RawValue, initialize: bool) -> (serde_json::Value, Vec<&str>) {
    use serde_json::json;
    let mut tokens = Vec::new();
    // ST-3: schema metadata must not expand a wide remote object into an
    // unbounded report. The generic shape and privacy scans are independent.
    let mut budget = 512_usize;
    let parsed = (|| {
        let outer = hbs_rpc::object_fields(raw).ok()?;
        let result = hbs_rpc::object_fields(outer.get(RESULT)?).ok()?;
        if initialize {
            let token = result.get("protocolVersion")?;
            let name: String = serde_json::from_str(token.get()).ok()?;
            tokens.push(token.get());
            return Some(json!({"protocol": {"remote_name":name}}));
        }
        let tools: Vec<&RawValue> = serde_json::from_str(result.get("tools")?.get()).ok()?;
        let mut reports = Vec::new();
        for tool in tools {
            if budget == 0 {
                reports.push(json!({"omitted":"MetadataNodes"}));
                break;
            }
            budget -= 1;
            let fields = hbs_rpc::object_fields(tool).ok()?;
            let token = fields.get(NAME)?;
            let name: String = serde_json::from_str(token.get()).ok()?;
            tokens.push(token.get());
            let schema = match fields.get(INPUT_SCHEMA) {
                Some(raw) => probe_schema(raw, 0, &mut tokens, &mut budget),
                None => json!({"failure":"Missing"}),
            };
            reports.push(json!({"tool":{"remote_name":name}, "input":schema}));
        }
        Some(json!({"tools":reports}))
    })();
    match parsed {
        Some(value) => (value, tokens),
        None => (json!({"failure":"Shape"}), Vec::new()),
    }
}

fn probe_schema<'a>(
    raw: &'a RawValue,
    depth: usize,
    tokens: &mut Vec<&'a str>,
    budget: &mut usize,
) -> serde_json::Value {
    use serde_json::json;
    // Same human review depth as the generic shape tree; no schema validation.
    if *budget == 0 {
        return json!({"omitted":"MetadataNodes"});
    }
    *budget -= 1;
    if depth >= crate::probe::MAX_SHAPE_DEPTH {
        return json!({"omitted":"Depth"});
    }
    let fields = match hbs_rpc::object_fields(raw) {
        Ok(fields) => fields,
        Err(error) => return probe_object_failure(error),
    };
    let mut report = serde_json::Map::new();
    if let Some(raw) = fields.get(TYPE) {
        let candidates = if raw.get().starts_with('[') {
            match serde_json::from_str::<Vec<&RawValue>>(raw.get()) {
                Ok(values) => values,
                Err(_) => return json!({"failure":"ExpectedArray"}),
            }
        } else {
            vec![*raw]
        };
        let omitted = candidates.len().saturating_sub(*budget);
        let types: Vec<_> = candidates
            .into_iter()
            .take(*budget)
            .map(|raw| match serde_json::from_str::<String>(raw.get()) {
                Ok(name)
                    if matches!(
                        name.as_str(),
                        "null" | "boolean" | "integer" | "number" | "string" | "array" | "object"
                    ) =>
                {
                    tokens.push(raw.get());
                    json!({"remote_name":name})
                }
                _ => json!({"failure":"ExpectedTypeName"}),
            })
            .collect();
        *budget -= types.len();
        report.insert("types".into(), json!(types));
        if omitted > 0 {
            report.insert("omitted_types".into(), json!(omitted));
        }
    }
    if let Some(raw) = fields.get(REQUIRED) {
        let values = serde_json::from_str::<Vec<&RawValue>>(raw.get());
        let required = match values {
            Ok(values) => {
                let omitted = values.len().saturating_sub(*budget);
                let retained: Vec<_> = values
                    .into_iter()
                    .take(*budget)
                    .map(|raw| match serde_json::from_str::<String>(raw.get()) {
                        Ok(name) => {
                            tokens.push(raw.get());
                            json!({"remote_name":name})
                        }
                        Err(_) => json!({"failure":"ExpectedString"}),
                    })
                    .collect();
                *budget -= retained.len();
                if omitted > 0 {
                    report.insert("omitted_required".into(), json!(omitted));
                }
                json!(retained)
            }
            Err(_) => json!({"failure":"ExpectedArray"}),
        };
        report.insert("required".into(), required);
    }
    if let Some(raw) = fields.get(PROPERTIES) {
        let properties = match hbs_rpc::object_fields(raw) {
            Ok(fields) => {
                let mut properties = Vec::new();
                let total = fields.len();
                for (name, raw) in fields {
                    if *budget == 0 {
                        break;
                    }
                    properties.push(json!({"property":{"remote_name":name},"schema":probe_schema(raw,depth+1,tokens,budget)}));
                }
                if properties.len() < total {
                    report.insert("omitted_properties".into(), json!(total - properties.len()));
                }
                json!(properties)
            }
            Err(error) => probe_object_failure(error),
        };
        report.insert("properties".into(), properties);
    }
    // Array element schemas may themselves declare properties/required.
    if let Some(raw) = fields.get("items") {
        report.insert("items".into(), probe_schema(raw, depth + 1, tokens, budget));
    }
    serde_json::Value::Object(report)
}

fn probe_object_failure(error: hbs_rpc::ObjectError) -> serde_json::Value {
    serde_json::json!({"failure":match error {
        hbs_rpc::ObjectError::ExpectedObject => "ExpectedObject",
        hbs_rpc::ObjectError::DuplicateKey {..} => "DuplicateKey",
    }})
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
        Query::Catalog => Reply::Catalog(catalog(&root, basis, output)?),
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

fn catalog(
    root: &Object<'_>,
    evidence: Evidence,
    output: &Output,
) -> Result<CatalogReply, ErrorKind> {
    let schema = owned(root.required(SCHEMA)?);
    let tool = owned(root.required(TOOL)?);
    let path = root.path(COMMANDS);
    let elements = array(root.required(COMMANDS)?, &path)?;
    let commands = elements
        .iter()
        .copied()
        .enumerate()
        .map(|(index, raw)| command(raw, &format!("{path}[{index}]"), &evidence))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CatalogReply {
        schema,
        tool,
        commands,
        evidence,
        source: CatalogSource {
            elements: elements.into_iter().map(owned).collect(),
            diagnostics: Diagnostics {
                stdout: Some(Excerpt::new(&output.stdout)),
                stderr: Some(Excerpt::new(&output.stderr)),
                exit: Some(output.exit),
            },
        },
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
    // HC-226: P11 semantics require capabilities at snapshot construction.
    Ok(command)
}

/// Retain exact command objects until capabilities are available. Commands are
/// read-only outside the crate so the element/index correspondence cannot drift.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CatalogSource {
    elements: Vec<RawJson>,
    diagnostics: Diagnostics,
}

// P11 / HC-226~230: these spellings are proposals, never installed-runner facts.
const CLASSIFICATION: &str = "command_classification";
const COMMAND_KIND: &str = "kind";
const WAIT: &str = "wait";
const TIMEOUT_PARAM: &str = "timeout_param";
const ROLES: &str = "roles";
const ITEMS: &str = "items";
const COMPLETE: &str = "complete";
const EVIDENCE: &str = "evidence";
const UNDETERMINED: &str = "undetermined";

const CLASSIFICATION_CONTRACTS: &[Contract] = &[
    REQUEST,
    documented("HC-075"),
    documented("HC-102"),
    assumed("HC-155"),
    assumed("HC-159"),
    assumed("HC-196"),
    assumed("HC-198"),
    assumed("HC-199"),
    assumed("HC-204"),
    assumed("HC-197"),
    assumed("HC-226"),
    assumed("HC-227"),
    assumed("HC-228"),
    assumed("HC-229"),
    assumed("HC-230"),
];

fn classification_supported(capabilities: &Capabilities) -> bool {
    let Some(value) = capabilities.features.get(CLASSIFICATION) else {
        return false;
    };
    let Ok(raw) = serde_json::from_str::<&RawValue>(value.as_str()) else {
        return false;
    };
    // HC-226 (2): unsupported shape/schema (including duplicates) is not a
    // capabilities error. Keep the original feature bytes, choosing no value.
    let Ok(fields) = hbs_rpc::object_fields(raw) else {
        return false;
    };
    fields
        .get(SCHEMA)
        .is_some_and(|schema| schema.get() == VERSION)
}

fn classification_evidence(row: &'static str) -> Result<Evidence, ErrorKind> {
    let first = ContractId::new(REQUEST.id).map_err(ErrorKind::ContractDefinition)?;
    let rest = contracts(&Query::Catalog)
        .iter()
        .skip(1)
        .map(|row| row.id)
        .chain(["HC-197", "HC-226", row])
        .map(ContractId::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(ErrorKind::ContractDefinition)?;
    Ok(Evidence::Unverified(UnverifiedBasis::new(first, rest)))
}

pub(crate) fn classify_catalog(
    capabilities: &Capabilities,
    catalog: &mut CatalogReply,
) -> Result<(), Error> {
    if !classification_supported(capabilities) {
        return Ok(());
    }
    for (index, (command, element)) in catalog
        .commands
        .iter_mut()
        .zip(&catalog.source.elements)
        .enumerate()
    {
        classify_command(command, element, &format!("$.{COMMANDS}[{index}]")).map_err(
            |mut kind| {
                // Same whole-element diagnostic policy as HC-199, including
                // errors beyond the stdout prefix. No partially filled snapshot.
                if let ErrorKind::Shape { excerpt, .. } = &mut kind {
                    *excerpt = Excerpt::new(element.as_str().as_bytes());
                }
                Error {
                    kind,
                    diagnostics: Box::new(catalog.source.diagnostics.clone()),
                    contracts: CLASSIFICATION_CONTRACTS,
                }
            },
        )?;
    }
    Ok(())
}

fn classify_command(command: &mut Command, element: &RawJson, path: &str) -> Result<(), ErrorKind> {
    let raw: &RawValue =
        serde_json::from_str(element.as_str()).map_err(|error| ErrorKind::InvalidJson {
            detail: error.to_string(),
        })?;
    let item = object(raw, path)?;
    if let Some(raw) = item.optional(COMMAND_KIND)? {
        let value = string(raw, &item.path(COMMAND_KIND))?;
        let kind = match value.as_str() {
            "action" => Some(CommandKind::Action),
            "expect" => Some(CommandKind::Expect),
            "wait" => Some(CommandKind::Wait),
            UNDETERMINED => None,
            _ => Some(CommandKind::Other(value)),
        };
        command.kind = knowledge(kind, &classification_evidence("HC-227")?);
    }
    if let Some(raw) = item.optional(WAIT)? {
        let wait = object(raw, &item.path(WAIT))?;
        let value = wait.string(COMMAND_KIND)?;
        let behavior = match value.as_str() {
            "direct" => Some(WaitBehavior::Direct),
            "conditional" => Some(WaitBehavior::Conditional {
                timeout_param: wait.string(TIMEOUT_PARAM)?,
            }),
            UNDETERMINED => None,
            _ => Some(WaitBehavior::Other(value)),
        };
        command.wait_behavior = knowledge(behavior, &classification_evidence("HC-228")?);
    }
    if let Some(raw) = item.optional(ROLES)? {
        let roles = object(raw, &item.path(ROLES))?;
        // HC-229: shape check only; completeness is not in interface 5.
        boolean(roles.required(COMPLETE)?, &roles.path(COMPLETE))?;
        let values = strings(roles.required(ITEMS)?, &roles.path(ITEMS))?
            .into_iter()
            .map(|value| match value.as_str() {
                "resource_start" => CommandRole::ResourceStart,
                "resource_stop" => CommandRole::ResourceStop,
                "context_define" => CommandRole::ContextDefinition,
                "context_reference" => CommandRole::ContextReference,
                _ => CommandRole::Other(value),
            })
            .collect();
        command.roles = provided(values, &classification_evidence("HC-229")?);
    }
    if let Some(raw) = item.optional(EVIDENCE)? {
        let value = string(raw, &item.path(EVIDENCE))?;
        let kind = match value.as_str() {
            "reception_window" => Some(EvidenceKind::ReceptionWindow),
            "state_capture" => Some(EvidenceKind::StateCapture),
            "stored_result" => Some(EvidenceKind::StoredResult),
            UNDETERMINED => None,
            _ => Some(EvidenceKind::Other(value)),
        };
        command.evidence_kind = knowledge(kind, &classification_evidence("HC-230")?);
    }
    Ok(())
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

// Preparation serves both domains. Keep each operation's existing basis intact.
pub(crate) fn session_contracts() -> &'static [Contract] {
    static ROWS: std::sync::OnceLock<Vec<Contract>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows = inspect_contracts().to_vec();
        rows.extend_from_slice(job_contracts());
        rows.sort_by_key(|row| row.id);
        rows.dedup_by_key(|row| row.id);
        rows
    })
}

// HC-209/216: independently assess each feature on the one list snapshot.
pub(crate) fn feature_tool(
    list: &hbs_rpc::mcp::ToolList,
    feature: Feature,
) -> Result<RawJson, UnavailableReason> {
    let (always, known): (&[&str], &[&str]) = match feature {
        Feature::Inspect => (&[PATH], &[PATH]),
        Feature::Start => (
            &[SCRIPT, MODE],
            &[SCRIPT, MODE, BENCH_CONFIG, ELF_PATH, REPORT],
        ),
        Feature::Get | Feature::Cancel | Feature::Summary => (&[JOB_ID], &[JOB_ID]),
    };
    named_tool(list, tool_name(feature), always, known)
}

fn named_tool(
    list: &hbs_rpc::mcp::ToolList,
    name: &str,
    always: &[&str],
    known: &[&str],
) -> Result<RawJson, UnavailableReason> {
    let parse = || -> Result<_, ErrorKind> {
        let mut matches = Vec::new();
        for (index, raw) in list.tools.iter().enumerate() {
            let tool = object(raw, &format!("$[{index}]"))?;
            if tool.string(NAME)? == name {
                matches.push(tool);
            }
        }
        Ok(matches)
    };
    let mut matches = parse().map_err(UnavailableReason::Shape)?;
    if matches.len() > 1 {
        return Err(UnavailableReason::AmbiguousTool);
    }
    let Some(tool) = matches.pop() else {
        return Err(UnavailableReason::ToolAbsent);
    };
    let (properties, required) = tool_schema(&tool).map_err(UnavailableReason::Shape)?;
    for key in always {
        if !properties.iter().any(|p| p == key) {
            return Err(UnavailableReason::ArgumentAbsent((*key).into()));
        }
    }
    let unknown = required
        .into_iter()
        .filter(|key| !known.contains(&key.as_str()))
        .collect::<Vec<_>>();
    if !unknown.is_empty() {
        return Err(UnavailableReason::UnsupportedRequired(unknown));
    }
    Ok(owned(tool.raw))
}

fn tool_schema(tool: &Object<'_>) -> Result<(Vec<String>, Vec<String>), ErrorKind> {
    let schema = object(tool.required(INPUT_SCHEMA)?, &tool.path(INPUT_SCHEMA))?;
    let properties = schema
        .optional(PROPERTIES)?
        .map(|raw| object(raw, &schema.path(PROPERTIES)))
        .transpose()?
        .map(|p| p.fields.into_keys().collect())
        .unwrap_or_default();
    let required = schema
        .optional(REQUIRED)?
        .map(|raw| strings(raw, &schema.path(REQUIRED)))
        .transpose()?
        .unwrap_or_default();
    Ok((properties, required))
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

pub(crate) fn feature_call(
    client: &mut hbs_rpc::mcp::McpClient,
    feature: Feature,
    args: &RawValue,
) -> Result<McpCall, hbs_rpc::mcp::McpError> {
    client.call_tool(tool_name(feature), args)
}

pub(crate) fn inspect_decode(message: &hbs_rpc::Message) -> InspectOutcome {
    inspect_decode_located(message, &mut LocatorState::disabled())
}
fn inspect_decode_located(
    message: &hbs_rpc::Message,
    locator: &mut LocatorState,
) -> InspectOutcome {
    match tool_result(message, |raw| {
        let value = inspect_data(raw)?;
        locator.read(raw)?;
        Ok(value)
    }) {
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

// HC-207/208/215: one shared carrier and envelope reader for all tools.
fn tool_result<T>(
    message: &hbs_rpc::Message,
    decode: impl FnOnce(&RawValue) -> Result<T, ErrorKind>,
) -> Result<(bool, Result<T, ErrorKind>), ErrorKind> {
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
    Ok((is_error == Some(true), tool_envelope(&result, decode)))
}

fn tool_envelope<T>(
    result: &Object<'_>,
    decode: impl FnOnce(&RawValue) -> Result<T, ErrorKind>,
) -> Result<T, ErrorKind> {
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
    decode(envelope(&root)?)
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

pub(crate) fn summary_contracts() -> &'static [Contract] {
    static ROWS: std::sync::OnceLock<Vec<Contract>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows = job_contracts().to_vec();
        rows.extend([
            documented("HC-091"),
            documented("HC-112"),
            documented("HC-113"),
            documented("HC-114"),
            documented("HC-115"),
            documented("HC-116"),
            documented("HC-117"),
            documented("HC-118"),
            documented("HC-119"),
            documented("HC-120"),
            documented("HC-121"),
            assumed("HC-174"),
            assumed("HC-177"),
            assumed("HC-223"),
            assumed("HC-224"),
        ]);
        rows.sort_by_key(|row| row.id);
        rows.dedup_by_key(|row| row.id);
        rows
    })
}

pub(crate) fn job_contracts() -> &'static [Contract] {
    const {
        &[
            documented("HC-005"),
            documented("HC-077"),
            documented("HC-082"),
            documented("HC-089"),
            documented("HC-090"),
            documented("HC-092"),
            documented("HC-094"),
            documented("HC-095"),
            documented("HC-096"),
            documented("HC-097"),
            documented("HC-098"),
            documented("HC-099"),
            documented("HC-100"),
            documented("HC-101"),
            documented("HC-102"),
            documented("HC-103"),
            documented("HC-107"),
            documented("HC-108"),
            assumed("HC-163"),
            assumed("HC-165"),
            assumed("HC-167"),
            assumed("HC-168"),
            assumed("HC-169"),
            assumed("HC-170"),
            assumed("HC-171"),
            assumed("HC-173"),
            assumed("HC-192"),
            assumed("HC-193"),
            assumed("HC-196"),
            assumed("HC-200"),
            assumed("HC-207"),
            assumed("HC-208"),
            assumed("HC-209"),
            assumed("HC-210"),
            assumed("HC-212"),
            assumed("HC-215"),
            assumed("HC-216"),
            assumed("HC-217"),
            assumed("HC-218"),
            assumed("HC-219"),
            assumed("HC-220"),
            assumed("HC-221"),
            assumed("HC-222"),
        ]
    }
}

fn tool_name(feature: Feature) -> &'static str {
    match feature {
        Feature::Inspect => INSPECT,
        Feature::Start => START_RUN,
        Feature::Get => GET_JOB,
        Feature::Cancel => CANCEL_JOB,
        Feature::Summary => RESULT_SUMMARY,
    }
}

pub(crate) fn is_busy(code: &str) -> bool {
    code == BUSY
}

fn json_arguments(args: &BTreeMap<&str, String>) -> Result<Box<RawValue>, ErrorKind> {
    serde_json::to_string(args)
        .and_then(RawValue::from_string)
        .map_err(|e| ErrorKind::InvalidJson {
            detail: e.to_string(),
        })
}

pub(crate) fn start_arguments(
    input: &MockRun,
    tool: &RawJson,
) -> Result<(String, Box<RawValue>), UnavailableReason> {
    debug_start_arguments(input, tool, None)
}

pub(crate) fn debug_start_arguments(
    input: &MockRun,
    tool: &RawJson,
    debug: Option<&DebugOptions>,
) -> Result<(String, Box<RawValue>), UnavailableReason> {
    let path = |value: &std::path::Path, key: &str| {
        inspect_path::absolute(value)
            .and_then(|_| inspect_path::spelling(value))
            .map(|s| s.replace('\\', "/"))
            .map_err(|problem| UnavailableReason::InputPath {
                argument: key.into(),
                problem,
            })
    };
    let script = path(&input.script, SCRIPT)?;
    let mut args = BTreeMap::from([(SCRIPT, script.clone()), (MODE, MOCK.into())]);
    for (key, value) in [
        (BENCH_CONFIG, &input.bench_config),
        (ELF_PATH, &input.elf_path),
    ] {
        if let Some(value) = value {
            args.insert(key, path(value, key)?);
        }
    }
    if let Some(value) = &input.report {
        args.insert(REPORT, value.clone());
    }
    let validate = || -> Result<_, ErrorKind> {
        let raw: &RawValue =
            serde_json::from_str(tool.as_str()).map_err(|e| ErrorKind::InvalidJson {
                detail: e.to_string(),
            })?;
        tool_schema(&object(raw, "$")?)
    };
    let (properties, required) = validate().map_err(UnavailableReason::Shape)?;
    let keys: Vec<_> = args.keys().copied().chain(debug.map(|_| DEBUG)).collect();
    for key in &keys {
        if !properties.iter().any(|p| p == key) {
            return Err(UnavailableReason::ArgumentAbsent((*key).into()));
        }
    }
    let missing = required
        .into_iter()
        .filter(|key| !keys.contains(&key.as_str()))
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(UnavailableReason::MissingRequired(missing));
    }
    let mut raw = json_arguments(&args).map_err(UnavailableReason::Shape)?;
    if let Some(debug) = debug {
        let base = raw.get();
        raw = raw_json(format!(
            "{},\"{DEBUG}\":{{\"{PAUSE_ON_ENTRY}\":{},\"{BREAKPOINTS}\":{}}}}}",
            &base[..base.len() - 1],
            debug.pause_on_entry,
            breakpoint_arguments(&debug.breakpoints)
        ))
        .map_err(UnavailableReason::Shape)?;
    }
    Ok((script, raw))
}

pub(crate) fn job_arguments(id: &JobId) -> Result<Box<RawValue>, ErrorKind> {
    json_arguments(&BTreeMap::from([(JOB_ID, id.as_str().into())]))
}

fn job_status(raw: String) -> JobStatus {
    let state = match raw.as_str() {
        QUEUED => JobState::Queued,
        RUNNING => JobState::Running,
        CANCELLING => JobState::Cancelling,
        PASSED => JobState::Passed,
        FAILED => JobState::Failed,
        JOB_ERROR => JobState::Error,
        CANCELLED => JobState::Cancelled,
        _ => JobState::Unknown,
    };
    JobStatus { raw, state }
}

// Retain the generic envelope even on isError; a valid ok:false establishes
// NotStarted (HC-219). isError plus ok:true still cannot establish a start.
fn job_envelope(message: &hbs_rpc::Message) -> Result<RawJson, JobFailure> {
    match tool_result(message, |raw| Ok(owned(raw))) {
        Err(e) => Err(JobFailure::Invalid(e)),
        Ok((true, envelope)) => Err(JobFailure::ToolFailure {
            envelope: Box::new(envelope),
        }),
        Ok((false, value)) => value.map_err(JobFailure::Invalid),
    }
}

fn rejection(failure: &JobFailure) -> Option<JobRejection> {
    let error = match failure {
        JobFailure::Invalid(error) => error,
        JobFailure::ToolFailure { envelope } => envelope.as_ref().as_ref().err()?,
        JobFailure::Mcp(_) => return None,
    };
    if let ErrorKind::Envelope { code, message } = error {
        Some(JobRejection {
            code: code.clone(),
            message: message.clone(),
        })
    } else {
        None
    }
}

fn data_object(data: &RawJson) -> Result<Object<'_>, ErrorKind> {
    let raw: &RawValue =
        serde_json::from_str(data.as_str()).map_err(|e| ErrorKind::InvalidJson {
            detail: e.to_string(),
        })?;
    object(raw, &format!("$.{DATA}"))
}

pub(crate) fn start_decode(message: &hbs_rpc::Message) -> StartOutcome {
    let data = match job_envelope(message) {
        Ok(data) => data,
        Err(failure) => {
            return match rejection(&failure) {
                Some(error) => StartOutcome::NotStarted(error),
                None => StartOutcome::Unknown(failure),
            };
        }
    };
    let decode = || -> Result<_, ErrorKind> {
        let object = data_object(&data)?;
        let status = job_status(object.string(STATUS)?);
        optional_debug(&object, &status)?;
        Ok(StartedJob {
            id: JobId::from_saved(object.string(JOB_ID)?),
            status,
            data: data.clone(),
        })
    };
    match decode() {
        Ok(job) => StartOutcome::Started(job),
        Err(error) => StartOutcome::Unknown(JobFailure::Invalid(error)),
    }
}

pub(crate) fn get_job_decode(message: &hbs_rpc::Message, id: &JobId) -> GetJobOutcome {
    get_job_decode_located(message, id, &mut LocatorState::disabled())
}
fn get_job_decode_located(
    message: &hbs_rpc::Message,
    id: &JobId,
    locator: &mut LocatorState,
) -> GetJobOutcome {
    let data = match job_envelope(message) {
        Ok(data) => data,
        Err(failure) => {
            // isError stays a tool failure for observation (HC-207/215).
            if let JobFailure::Invalid(ErrorKind::Envelope { code, message }) = failure {
                let missing = matches!(code.as_str(), UNKNOWN_JOB | NOT_FOUND);
                let error = JobRejection { code, message };
                return if missing {
                    GetJobOutcome::NotFound(error)
                } else {
                    GetJobOutcome::Envelope(error)
                };
            }
            return GetJobOutcome::Failed(failure);
        }
    };
    let mut decode = || -> Result<_, ErrorKind> {
        let object = data_object(&data)?;
        if let Some(returned) = optional_text(&object, JOB_ID)?
            && returned != id.as_str()
        {
            return Err(shape(
                &object.path(JOB_ID),
                ShapeProblem::JobIdMismatch,
                object.required(JOB_ID)?,
            ));
        }
        let progress = object
            .optional(PROGRESS)?
            .map(|raw| {
                if raw.get().starts_with('-')
                    || raw.get().as_bytes().first().is_some_and(u8::is_ascii_digit)
                {
                    Ok(raw.get().to_owned())
                } else {
                    Err(shape(
                        &object.path(PROGRESS),
                        ShapeProblem::ExpectedNumber,
                        raw,
                    ))
                }
            })
            .transpose()?;
        let status = job_status(object.string(STATUS)?);
        let debug = optional_debug(&object, &status)?.map(Box::new);
        let snapshot = JobSnapshot {
            id: id.clone(),
            status,
            debug,
            observed_exit_code: location_number(&object, EXIT_CODE, false)?,
            error: object.optional(ERROR)?.map(owned),
            progress: JobProgress {
                progress,
                phase: optional_text(&object, PHASE)?,
                sequence: object.optional(SEQUENCE)?.map(owned),
                current_tc: location_number(&object, CURRENT_TC, true)?,
                current_sequence: location_number(&object, CURRENT_SEQUENCE, true)?,
            },
            data: data.clone(),
        };
        locator.read(object.raw)?;
        Ok(snapshot)
    };
    match decode() {
        Ok(job) => GetJobOutcome::Snapshot(job),
        Err(error) => GetJobOutcome::Failed(JobFailure::Invalid(error)),
    }
}

fn optional_boolean(item: &Object<'_>, key: &str) -> Result<Option<bool>, ErrorKind> {
    item.optional(key)?
        .map(|raw| boolean(raw, &item.path(key)))
        .transpose()
}

fn optional_raw_array(item: &Object<'_>, key: &str) -> Result<Option<Vec<RawJson>>, ErrorKind> {
    item.optional(key)?
        .map(|raw| {
            array(raw, &item.path(key)).map(|values| values.into_iter().map(owned).collect())
        })
        .transpose()
}

fn summary_data(raw: &RawValue) -> Result<SummaryFacts, ErrorKind> {
    let data = object(raw, &format!("$.{DATA}"))?;
    let run = data
        .optional(RUN)?
        .map(|raw| {
            let run = object(raw, &data.path(RUN))?;
            Ok(SummaryRun {
                passed: optional_boolean(&run, PASSED)?,
                raw: owned(raw),
            })
        })
        .transpose()?;
    let files = data
        .optional(FILES)?
        .map(|raw| {
            let files = object(raw, &data.path(FILES))?;
            files
                .fields
                .iter()
                .map(|(name, raw)| {
                    let file = object(raw, &files.path(name))?;
                    Ok((
                        name.clone(),
                        SummaryFile {
                            exists: optional_boolean(&file, EXISTS)?,
                            raw: owned(raw),
                        },
                    ))
                })
                .collect::<Result<BTreeMap<_, _>, ErrorKind>>()
        })
        .transpose()?;
    Ok(SummaryFacts {
        run,
        test_cases: optional_raw_array(&data, TEST_CASES)?,
        command_results: data.optional(COMMAND_RESULTS)?.map(owned),
        reporting_complete: optional_boolean(&data, REPORTING_COMPLETE)?,
        warnings: optional_raw_array(&data, WARNINGS)?,
        files,
        data: owned(raw),
    })
}

pub(crate) fn summary_decode(message: &hbs_rpc::Message, job: &JobSnapshot) -> SummaryOutcome {
    summary_decode_located(message, job, &mut LocatorState::disabled())
}
fn summary_decode_located(
    message: &hbs_rpc::Message,
    job: &JobSnapshot,
    locator: &mut LocatorState,
) -> SummaryOutcome {
    // Same carrier/envelope and tool-failure precedence as get_job (HC-215).
    let data = match job_envelope(message) {
        Ok(data) => data,
        Err(JobFailure::Invalid(ErrorKind::Envelope { code, message })) => {
            let missing = matches!(code.as_str(), UNKNOWN_JOB | NOT_FOUND);
            let rejection = JobRejection { code, message };
            return if missing {
                SummaryOutcome::NotFound(rejection)
            } else {
                SummaryOutcome::Envelope(rejection)
            };
        }
        Err(error) => return SummaryOutcome::Failed(error),
    };
    let mut decode = || {
        let raw: &RawValue =
            serde_json::from_str(data.as_str()).map_err(|e| ErrorKind::InvalidJson {
                detail: e.to_string(),
            })?;
        let facts = summary_data(raw)?;
        locator.read(raw)?;
        Ok(facts)
    };
    match decode() {
        Ok(facts) => SummaryOutcome::Summary(Box::new(ResultSummary::new(facts, job.clone()))),
        Err(error) => SummaryOutcome::Failed(JobFailure::Invalid(error)),
    }
}

pub(crate) fn cancel_decode(message: &hbs_rpc::Message) -> CancelOutcome {
    match job_envelope(message) {
        Ok(data) => CancelOutcome::Accepted { data },
        Err(failure) => match &failure {
            JobFailure::Invalid(ErrorKind::Envelope { code, message }) => {
                CancelOutcome::Rejected(JobRejection {
                    code: code.clone(),
                    message: message.clone(),
                })
            }
            _ => CancelOutcome::Unknown(failure),
        },
    }
}

// P1 proposal, HC-231..235. These strings are not verified hilbench behavior.
const DEBUG_CONTROL: &str = "debug_control";
const DEBUG: &str = "debug";
const PAUSE_POINTS: &str = "pause_points";
const MODES: &str = "modes";
const SLOT_START: &str = "slot_start";
const MAX_PAUSE_MS: &str = "max_pause_ms";
const PAUSE_ON_ENTRY: &str = "pause_on_entry";
const BREAKPOINTS: &str = "breakpoints";
const PAUSE_SEQ: &str = "pause_seq";
const STATE: &str = "state";
const PAUSED: &str = "paused";
const REASON: &str = "reason";
const NEXT_SLOT: &str = "next_slot";
const PAUSED_MS: &str = "paused_ms";
const PENDING_STOP: &str = "pending_stop";
const VERIFIED: &str = "verified";
const LAST_EVENT_SEQ: &str = "last_event_seq";
const UNIT: &str = "unit";
const SLOT: &str = "slot";
const AFTER_SEQ: &str = "after_seq";
const LIMIT: &str = "limit";
const WAIT_MS: &str = "wait_ms";
const EVENTS: &str = "events";
const LAST_SEQ: &str = "last_seq";
const MORE: &str = "more";
const SEQ: &str = "seq";
const T_MS: &str = "t_ms";
const SOURCE_LINE: &str = "source_line";
const SOURCE_LOCATOR: &str = "source_locator";
const SCRIPT_SHA256: &str = "script_sha256";
const ATTACHED: &str = "attached";

// HC-236..240 / P4: these are proposals, never confirmed integration facts.
fn locator_name(place: SourceLocatorPlace) -> &'static str {
    match place {
        SourceLocatorPlace::Inspect => "inspect",
        SourceLocatorPlace::Progress => "progress",
        SourceLocatorPlace::Events => "events",
        SourceLocatorPlace::Results => "results",
    }
}

pub(crate) fn source_locator_contracts(
    base: &[Contract],
    place: Option<SourceLocatorPlace>,
) -> Vec<Contract> {
    let mut rows = base.to_vec();
    let specific = match place {
        Some(SourceLocatorPlace::Inspect) => Some("HC-237"),
        Some(SourceLocatorPlace::Progress) => Some("HC-238"),
        Some(SourceLocatorPlace::Events) => Some("HC-239"),
        Some(SourceLocatorPlace::Results) => Some("HC-240"),
        None => None,
    };
    for id in [Some("HC-181"), Some("HC-236"), specific]
        .into_iter()
        .flatten()
    {
        rows.retain(|row| row.id != id);
        rows.push(Contract {
            id,
            status: ContractStatus::ProposedUnverified,
        });
    }
    rows.sort_by_key(|row| row.id);
    rows
}

pub(crate) fn source_locator_availability(
    capabilities: &Capabilities,
) -> SourceLocatorAvailability {
    let raw = capabilities.features.get(SOURCE_LOCATOR).cloned();
    let read = || {
        let raw = raw
            .as_ref()
            .ok_or(SourceLocatorUnavailable::CapabilityAbsent)?;
        if !raw.as_str().starts_with('{') {
            return Err(SourceLocatorUnavailable::NotObject);
        }
        // RawJson was validated by the CLI reader. Preserve it on every branch.
        let parse = || -> Result<_, ErrorKind> {
            let value = serde_json::from_str::<&RawValue>(raw.as_str()).map_err(|e| {
                ErrorKind::InvalidJson {
                    detail: e.to_string(),
                }
            })?;
            let item = object(value, "$.features.source_locator")?;
            let schema = item.required(SCHEMA)?;
            if !integer_token(schema) {
                return Err(shape(
                    &item.path(SCHEMA),
                    ShapeProblem::ExpectedInteger,
                    schema,
                ));
            }
            let attached = strings(item.required(ATTACHED)?, &item.path(ATTACHED))?;
            Ok((owned(schema), SourceLocatorCapability { attached }))
        };
        let (schema, capability) = parse().map_err(|error| match error {
            ErrorKind::Shape {
                path,
                problem: ShapeProblem::Missing,
                ..
            } => SourceLocatorUnavailable::Missing(path),
            ErrorKind::Shape {
                problem: ShapeProblem::DuplicateKey { key },
                ..
            } => SourceLocatorUnavailable::DuplicateKey(key),
            ErrorKind::Shape { path, problem, .. } => {
                SourceLocatorUnavailable::WrongType { path, problem }
            }
            other => SourceLocatorUnavailable::InvalidRaw(other),
        })?;
        if schema.as_str() != VERSION {
            return Err(SourceLocatorUnavailable::UnknownSchema(schema));
        }
        Ok(capability)
    };
    let result = read();
    SourceLocatorAvailability { raw, result }
}

pub(crate) fn source_locator_at(
    availability: &SourceLocatorAvailability,
    place: SourceLocatorPlace,
) -> Result<(), SourceLocatorUnavailable> {
    let capability = availability.result.as_ref().map_err(Clone::clone)?;
    if capability
        .attached
        .iter()
        .any(|name| name == locator_name(place))
    {
        Ok(())
    } else {
        Err(SourceLocatorUnavailable::NotAttached(place))
    }
}

fn positive_decimal(value: &str) -> bool {
    value
        .as_bytes()
        .first()
        .is_some_and(|b| matches!(b, b'1'..=b'9'))
        && value.bytes().all(|b| b.is_ascii_digit())
}

fn source_line(item: &Object<'_>) -> Result<Option<SourceLine>, ErrorKind> {
    item.optional(SOURCE_LINE)?
        .map(|raw| {
            if positive_decimal(raw.get()) {
                Ok(SourceLine(raw.get().into()))
            } else {
                Err(shape(
                    &item.path(SOURCE_LINE),
                    ShapeProblem::ExpectedPositiveInteger,
                    raw,
                ))
            }
        })
        .transpose()
}

fn script_sha256(item: &Object<'_>) -> Result<Option<ScriptSha256>, ErrorKind> {
    item.optional(SCRIPT_SHA256)?
        .map(|raw| {
            let value = string(raw, &item.path(SCRIPT_SHA256))?;
            if value.len() != 64
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
            {
                return Err(shape(
                    &item.path(SCRIPT_SHA256),
                    ShapeProblem::ExpectedSha256,
                    raw,
                ));
            }
            Ok(ScriptSha256 {
                value,
                raw: owned(raw),
            })
        })
        .transpose()
}

struct LocatorState {
    place: Option<SourceLocatorPlace>,
    data: Option<SourceLocatorData>,
}
impl LocatorState {
    fn disabled() -> Self {
        Self {
            place: None,
            data: None,
        }
    }
    fn new(availability: &SourceLocatorAvailability, place: SourceLocatorPlace) -> Self {
        Self {
            place: availability.at(place).is_ok().then_some(place),
            data: None,
        }
    }
    fn read(&mut self, raw: &RawValue) -> Result<(), ErrorKind> {
        let Some(place) = self.place else {
            return Ok(());
        };
        let data = object(raw, "$.data")?;
        let hash = script_sha256(&data)?;
        let mut lines = Vec::new();
        match place {
            SourceLocatorPlace::Inspect | SourceLocatorPlace::Events => {
                let key = if place == SourceLocatorPlace::Inspect {
                    ERRORS
                } else {
                    EVENTS
                };
                for (index, raw) in array(data.required(key)?, &data.path(key))?
                    .into_iter()
                    .enumerate()
                {
                    if place == SourceLocatorPlace::Inspect && raw.get().starts_with('"') {
                        lines.push(None);
                    } else {
                        lines.push(source_line(&object(
                            raw,
                            &format!("{}[{index}]", data.path(key)),
                        )?)?);
                    }
                }
            }
            SourceLocatorPlace::Progress => lines.push(source_line(&data)?),
            SourceLocatorPlace::Results => {}
        }
        self.data = Some(SourceLocatorData {
            script_sha256: hash,
            source_lines: lines,
        });
        Ok(())
    }
    fn finish<T>(
        self,
        message: &hbs_rpc::Message,
        outcome: T,
        base: &[Contract],
        success: bool,
    ) -> SourceLocatorRead<T> {
        let contracts = match self.place {
            Some(place) => source_locator_contracts(base, Some(place)),
            None => base.to_vec(),
        };
        SourceLocatorRead {
            outcome,
            source: if success { self.data } else { None },
            response: message.clone(),
            contracts,
        }
    }
}

pub(crate) fn located_inspection(
    a: &SourceLocatorAvailability,
    m: &hbs_rpc::Message,
) -> SourceLocatorRead<InspectOutcome> {
    let mut state = LocatorState::new(a, SourceLocatorPlace::Inspect);
    let outcome = inspect_decode_located(m, &mut state);
    let success = matches!(outcome, InspectOutcome::Inspection(_));
    let contracts = outcome.contracts();
    state.finish(m, outcome, contracts, success)
}
pub(crate) fn located_progress(
    a: &SourceLocatorAvailability,
    m: &hbs_rpc::Message,
    id: &JobId,
) -> SourceLocatorRead<GetJobOutcome> {
    let mut state = LocatorState::new(a, SourceLocatorPlace::Progress);
    let outcome = get_job_decode_located(m, id, &mut state);
    let success = matches!(outcome, GetJobOutcome::Snapshot(_));
    let contracts = outcome.contracts();
    state.finish(m, outcome, contracts, success)
}
pub(crate) fn located_events(
    a: &SourceLocatorAvailability,
    m: &hbs_rpc::Message,
    after: &DebugNumber,
) -> SourceLocatorRead<DebugEventsOutcome> {
    let mut state = LocatorState::new(a, SourceLocatorPlace::Events);
    let outcome = debug_events_decode_located(m, after, &mut state);
    let success = matches!(outcome, DebugEventsOutcome::Events(_));
    let contracts = outcome.contracts();
    state.finish(m, outcome, contracts, success)
}
pub(crate) fn located_summary(
    a: &SourceLocatorAvailability,
    m: &hbs_rpc::Message,
    job: &JobSnapshot,
) -> SourceLocatorRead<SummaryOutcome> {
    let mut state = LocatorState::new(a, SourceLocatorPlace::Results);
    let outcome = summary_decode_located(m, job, &mut state);
    let success = matches!(outcome, SummaryOutcome::Summary(_));
    let contracts = outcome.contracts();
    state.finish(m, outcome, contracts, success)
}

pub(crate) fn debug_contracts() -> &'static [Contract] {
    static ROWS: std::sync::OnceLock<Vec<Contract>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows = job_contracts().to_vec();
        rows.extend([
            assumed("HC-178"),
            assumed("HC-181"),
            assumed("HC-197"),
            assumed("HC-231"),
            assumed("HC-232"),
            assumed("HC-233"),
            assumed("HC-234"),
            assumed("HC-235"),
        ]);
        rows
    })
}

fn raw_json(value: String) -> Result<Box<RawValue>, ErrorKind> {
    RawValue::from_string(value).map_err(|e| ErrorKind::InvalidJson {
        detail: e.to_string(),
    })
}
pub(crate) fn debug_number(value: &str) -> Result<DebugNumber, ErrorKind> {
    let raw = raw_json(value.into())?;
    unsigned(&raw, "$", false)
}
fn unsigned(raw: &RawValue, path: &str, positive: bool) -> Result<DebugNumber, ErrorKind> {
    nonnull(raw, path)?;
    if !integer_token(raw) || raw.get().starts_with('-') {
        return Err(shape(path, ShapeProblem::ExpectedNonnegativeInteger, raw));
    }
    if positive && raw.get() == "0" {
        return Err(shape(path, ShapeProblem::ExpectedPositiveInteger, raw));
    }
    Ok(DebugNumber(raw.get().into()))
}
fn optional_unsigned(item: &Object<'_>, key: &str) -> Result<Option<DebugNumber>, ErrorKind> {
    item.optional(key)?
        .map(|raw| unsigned(raw, &item.path(key), false))
        .transpose()
}

pub(crate) fn debug_tool(
    list: &hbs_rpc::mcp::ToolList,
    feature: DebugFeature,
) -> Result<RawJson, UnavailableReason> {
    let (always, known): (&[&str], &[&str]) = match feature {
        DebugFeature::Start => (
            &[SCRIPT, MODE, DEBUG],
            &[SCRIPT, MODE, DEBUG, BENCH_CONFIG, ELF_PATH, REPORT],
        ),
        DebugFeature::Continue => (&[JOB_ID, PAUSE_SEQ], &[JOB_ID, PAUSE_SEQ]),
        DebugFeature::Step => (&[JOB_ID, PAUSE_SEQ, UNIT], &[JOB_ID, PAUSE_SEQ, UNIT]),
        DebugFeature::Pause => (&[JOB_ID], &[JOB_ID]),
        DebugFeature::SetBreakpoints => (&[JOB_ID, BREAKPOINTS], &[JOB_ID, BREAKPOINTS]),
        DebugFeature::Events => (&[JOB_ID, AFTER_SEQ], &[JOB_ID, AFTER_SEQ, LIMIT, WAIT_MS]),
    };
    named_tool(list, debug_tool_name(feature), always, known)
}
fn debug_tool_name(feature: DebugFeature) -> &'static str {
    match feature {
        DebugFeature::Start => START_RUN,
        DebugFeature::Continue => "hilbench_debug_continue",
        DebugFeature::Step => "hilbench_debug_step",
        DebugFeature::Pause => "hilbench_debug_pause",
        DebugFeature::SetBreakpoints => "hilbench_debug_set_breakpoints",
        DebugFeature::Events => "hilbench_get_job_events",
    }
}
pub(crate) fn debug_call(
    client: &mut hbs_rpc::mcp::McpClient,
    feature: DebugFeature,
    args: &RawValue,
) -> Result<McpCall, hbs_rpc::mcp::McpError> {
    client.call_tool(debug_tool_name(feature), args)
}
pub(crate) fn debug_record_call(
    client: &mut hbs_rpc::mcp::McpClient,
    record: &DebugRecord,
) -> Result<McpCall, hbs_rpc::mcp::McpError> {
    // RawJson was made from a validated RawValue above. A maintenance error
    // remains an explicit local MCP failure, with no call or default arguments.
    let raw = serde_json::from_str::<&RawValue>(record.arguments.as_str());
    match raw {
        Ok(args) => debug_call(client, record.feature, args),
        Err(_) => Err(hbs_rpc::mcp::McpError::InvalidArguments {
            excerpt: record
                .arguments
                .as_str()
                .as_bytes()
                .iter()
                .take(512)
                .copied()
                .collect(),
        }),
    }
}
pub(crate) fn debug_availability(
    capabilities: &Capabilities,
    tools: Option<&hbs_rpc::mcp::ToolList>,
) -> DebugAvailability {
    let raw = capabilities.features.get(DEBUG_CONTROL).cloned();
    let parse = || -> Result<DebugCapability, DebugUnavailableReason> {
        let raw = raw
            .as_ref()
            .ok_or(DebugUnavailableReason::CapabilityAbsent)?;
        let read = || -> Result<_, ErrorKind> {
            let value: &RawValue =
                serde_json::from_str(raw.as_str()).map_err(|e| ErrorKind::InvalidJson {
                    detail: e.to_string(),
                })?;
            let item = object(value, "$.features.debug_control")?;
            let schema = item.required(SCHEMA)?;
            if !integer_token(schema) {
                return Err(shape(
                    &item.path(SCHEMA),
                    ShapeProblem::ExpectedInteger,
                    schema,
                ));
            }
            Ok((
                owned(schema),
                DebugCapability {
                    pause_points: strings(item.required(PAUSE_POINTS)?, &item.path(PAUSE_POINTS))?,
                    modes: strings(item.required(MODES)?, &item.path(MODES))?,
                    max_pause_ms: optional_unsigned(&item, MAX_PAUSE_MS)?,
                },
            ))
        };
        let (schema, capability) = read().map_err(DebugUnavailableReason::Shape)?;
        if schema.as_str() != VERSION {
            return Err(DebugUnavailableReason::UnknownSchema(schema));
        }
        if !capability.pause_points.iter().any(|p| p == SLOT_START) {
            return Err(DebugUnavailableReason::SlotStartAbsent);
        }
        if !capability.modes.iter().any(|m| m == MOCK) {
            return Err(DebugUnavailableReason::MockAbsent);
        }
        let tools = tools.ok_or_else(|| {
            DebugUnavailableReason::Request(Box::new(UnavailableReason::NotPrepared))
        })?;
        for feature in [
            DebugFeature::Start,
            DebugFeature::Continue,
            DebugFeature::Step,
            DebugFeature::Pause,
            DebugFeature::SetBreakpoints,
            DebugFeature::Events,
        ] {
            debug_tool(tools, feature).map_err(|reason| DebugUnavailableReason::Tool {
                feature,
                reason: Box::new(reason),
            })?;
        }
        Ok(capability)
    };
    let result = parse();
    DebugAvailability {
        raw,
        result,
        contracts: debug_contracts(),
    }
}

fn debug_slot(raw: &RawValue, path: &str) -> Result<DebugSlot, ErrorKind> {
    let item = object(raw, path)?;
    let integer = |key| {
        let raw = item.required(key)?;
        if !integer_token(raw) {
            return Err(shape(&item.path(key), ShapeProblem::ExpectedInteger, raw));
        }
        Ok(raw.get().into())
    };
    Ok(DebugSlot {
        tc: integer(TC)?,
        sequence: integer(SEQUENCE)?,
    })
}
fn debug_snapshot(
    raw: &RawValue,
    path: &str,
    status: &JobStatus,
) -> Result<DebugSnapshot, ErrorKind> {
    let item = object(raw, path)?;
    let state = if status.is_terminal() {
        optional_text(&item, STATE)?
    } else {
        Some(item.string(STATE)?)
    };
    Ok(DebugSnapshot {
        schema: location_number(&item, SCHEMA, false)?,
        state: state.map(|s| match s.as_str() {
            RUNNING => DebugState::Running,
            PAUSED => DebugState::Paused,
            _ => DebugState::Other(s),
        }),
        pause_seq: unsigned(item.required(PAUSE_SEQ)?, &item.path(PAUSE_SEQ), false)?,
        reason: optional_text(&item, REASON)?.map(|s| match s.as_str() {
            "entry" => DebugReason::Entry,
            "breakpoint" => DebugReason::Breakpoint,
            "step" => DebugReason::Step,
            "pause_request" => DebugReason::PauseRequest,
            _ => DebugReason::Other(s),
        }),
        next_slot: item
            .optional(NEXT_SLOT)?
            .map(|r| debug_slot(r, &item.path(NEXT_SLOT)))
            .transpose()?,
        paused_ms: optional_unsigned(&item, PAUSED_MS)?,
        max_pause_ms: optional_unsigned(&item, MAX_PAUSE_MS)?,
        pending_stop: optional_text(&item, PENDING_STOP)?.map(|s| match s.as_str() {
            "none" => DebugStop::None,
            SLOT => DebugStop::Slot,
            TC => DebugStop::Tc,
            _ => DebugStop::Other(s),
        }),
        breakpoints: item
            .optional(BREAKPOINTS)?
            .map(|r| {
                array(r, &item.path(BREAKPOINTS))?
                    .into_iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let path = format!("{}[{i}]", item.path(BREAKPOINTS));
                        let bp = object(r, &path)?;
                        Ok(VerifiedBreakpoint {
                            slot: debug_slot(r, &path)?,
                            verified: boolean(bp.required(VERIFIED)?, &bp.path(VERIFIED))?,
                        })
                    })
                    .collect::<Result<Vec<_>, ErrorKind>>()
            })
            .transpose()?,
        last_event_seq: optional_unsigned(&item, LAST_EVENT_SEQ)?,
        raw: owned(raw),
    })
}
fn optional_debug(
    item: &Object<'_>,
    status: &JobStatus,
) -> Result<Option<DebugSnapshot>, ErrorKind> {
    item.optional(DEBUG)?
        .map(|r| debug_snapshot(r, &item.path(DEBUG), status))
        .transpose()
}
pub(crate) fn debug_from_data(
    data: &RawJson,
    status: &JobStatus,
) -> Result<Option<DebugSnapshot>, ErrorKind> {
    optional_debug(&data_object(data)?, status)
}

pub(crate) fn data_has_debug(data: &RawJson) -> bool {
    data_object(data).is_ok_and(|item| item.fields.contains_key(DEBUG))
}
pub(crate) fn failure_has_debug(failure: &JobFailure) -> bool {
    let error_has_debug = |error: &ErrorKind| match error {
        ErrorKind::Shape { path, problem, .. } => {
            let prefix = format!("$.{DATA}.{DEBUG}");
            path == &prefix
                || path.starts_with(&format!("{prefix}."))
                || (path == &format!("$.{DATA}")
                    && matches!(problem, ShapeProblem::DuplicateKey {key} if key == DEBUG))
        }
        _ => false,
    };
    match failure {
        JobFailure::Invalid(error) => error_has_debug(error),
        JobFailure::ToolFailure { envelope } => match envelope.as_ref() {
            Ok(data) => data_has_debug(data),
            Err(error) => error_has_debug(error),
        },
        JobFailure::Mcp(_) => false,
    }
}
fn breakpoint_arguments(points: &[DebugBreakpoint]) -> String {
    format!(
        "[{}]",
        points
            .iter()
            .map(|b| format!(
                "{{\"{TC}\":{},\"{SEQUENCE}\":{}}}",
                b.tc.as_str(),
                b.sequence.as_str()
            ))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn debug_validate_arguments(tool: &RawJson, args: &RawValue) -> Result<(), UnavailableReason> {
    let parse = || -> Result<_, ErrorKind> {
        let tool_raw: &RawValue =
            serde_json::from_str(tool.as_str()).map_err(|e| ErrorKind::InvalidJson {
                detail: e.to_string(),
            })?;
        Ok((tool_schema(&object(tool_raw, "$")?)?, object(args, "$")?))
    };
    let ((properties, required), args) = parse().map_err(UnavailableReason::Shape)?;
    for key in args.fields.keys() {
        if !properties.contains(key) {
            return Err(UnavailableReason::ArgumentAbsent(key.clone()));
        }
    }
    let missing: Vec<_> = required
        .into_iter()
        .filter(|k| !args.fields.contains_key(k))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(UnavailableReason::MissingRequired(missing))
    }
}
pub(crate) fn debug_control_arguments(
    id: &JobId,
    control: &DebugControl,
    tool: &RawJson,
) -> Result<Box<RawValue>, UnavailableReason> {
    let base = job_arguments(id).map_err(UnavailableReason::Shape)?;
    let extra = match control {
        DebugControl::Continue { pause_seq } => format!(",\"{PAUSE_SEQ}\":{}", pause_seq.as_str()),
        DebugControl::Step { pause_seq, unit } => format!(
            ",\"{PAUSE_SEQ}\":{},\"{UNIT}\":\"{}\"",
            pause_seq.as_str(),
            match unit {
                DebugStep::Slot => SLOT,
                DebugStep::Tc => TC,
            }
        ),
        DebugControl::Pause => String::new(),
        DebugControl::SetBreakpoints(points) => {
            format!(",\"{BREAKPOINTS}\":{}", breakpoint_arguments(points))
        }
    };
    let raw = raw_json(format!("{}{extra}}}", &base.get()[..base.get().len() - 1]))
        .map_err(UnavailableReason::Shape)?;
    debug_validate_arguments(tool, &raw)?;
    Ok(raw)
}
pub(crate) fn debug_events_arguments(
    id: &JobId,
    input: &DebugEventsRequest,
    tool: &RawJson,
) -> Result<Box<RawValue>, UnavailableReason> {
    let base = job_arguments(id).map_err(UnavailableReason::Shape)?;
    let mut extra = format!(",\"{AFTER_SEQ}\":{}", input.after_seq.as_str());
    if let Some(limit) = &input.limit {
        let raw = raw_json(limit.0.clone()).map_err(UnavailableReason::Shape)?;
        unsigned(&raw, "$.limit", true).map_err(UnavailableReason::Shape)?;
        extra.push_str(&format!(",\"{LIMIT}\":{}", limit.as_str()));
    }
    if let Some(wait) = &input.wait_ms {
        extra.push_str(&format!(",\"{WAIT_MS}\":{}", wait.as_str()));
    }
    let raw = raw_json(format!("{}{extra}}}", &base.get()[..base.get().len() - 1]))
        .map_err(UnavailableReason::Shape)?;
    debug_validate_arguments(tool, &raw)?;
    Ok(raw)
}
pub(crate) fn debug_control_decode(message: &hbs_rpc::Message, id: &JobId) -> DebugControlOutcome {
    let data = match job_envelope(message) {
        Ok(data) => data,
        Err(failure) => {
            return match rejection(&failure) {
                Some(r) => DebugControlOutcome::Rejected(DebugRejection {
                    kind: match r.code.as_str() {
                        "stale_pause" => DebugRejectionKind::StalePause,
                        "not_paused" => DebugRejectionKind::NotPaused,
                        "debug_not_enabled" => DebugRejectionKind::NotEnabled,
                        "debug_unsupported_mode" => DebugRejectionKind::UnsupportedMode,
                        _ => DebugRejectionKind::Other,
                    },
                    code: r.code,
                    message: r.message,
                }),
                None => DebugControlOutcome::Unknown(failure),
            };
        }
    };
    let read = || -> Result<_, ErrorKind> {
        let item = data_object(&data)?;
        if let Some(returned) = optional_text(&item, JOB_ID)?
            && returned != id.as_str()
        {
            return Err(shape(
                &item.path(JOB_ID),
                ShapeProblem::JobIdMismatch,
                item.required(JOB_ID)?,
            ));
        }
        let status = job_status(item.string(STATUS)?);
        let debug = debug_snapshot(item.required(DEBUG)?, &item.path(DEBUG), &status)?;
        Ok(DebugAccepted {
            status,
            debug,
            data: data.clone(),
        })
    };
    match read() {
        Ok(value) => DebugControlOutcome::Accepted(Box::new(value)),
        Err(e) => DebugControlOutcome::Unknown(JobFailure::Invalid(e)),
    }
}
// Increment decimal tokens directly: no rounding, overflow or u64 wire limit.
fn successor(number: &DebugNumber) -> String {
    let mut digits = number.as_str().as_bytes().to_vec();
    for digit in digits.iter_mut().rev() {
        if *digit < b'9' {
            *digit += 1;
            return digits.into_iter().map(char::from).collect();
        }
        *digit = b'0';
    }
    digits.insert(0, b'1');
    digits.into_iter().map(char::from).collect()
}
fn debug_event_kind(s: String) -> DebugEventKind {
    match s.as_str() {
        "slot_started" => DebugEventKind::SlotStarted,
        "slot_finished" => DebugEventKind::SlotFinished,
        "command_started" => DebugEventKind::CommandStarted,
        "command_finished" => DebugEventKind::CommandFinished,
        "evidence_captured" => DebugEventKind::EvidenceCaptured,
        "resource_started" => DebugEventKind::ResourceStarted,
        "resource_stopped" => DebugEventKind::ResourceStopped,
        PAUSED => DebugEventKind::Paused,
        "resumed" => DebugEventKind::Resumed,
        _ => DebugEventKind::Other(s),
    }
}
pub(crate) fn debug_event_slot(
    event: &DebugEvent,
) -> Result<DebugEventSlot, DebugEventSlotUnavailable> {
    use DebugEventSlotUnavailable::{BothAbsent, InvalidNumber, Missing};
    use DebugSlotComponent::{Sequence, Tc};
    let (tc, sequence) = match (event.fields.get(TC), event.fields.get(SEQUENCE)) {
        (None, None) => return Err(BothAbsent),
        (None, Some(_)) => return Err(Missing(Tc)),
        (Some(_), None) => return Err(Missing(Sequence)),
        (Some(tc), Some(sequence)) => (tc, sequence),
    };
    let number = |raw: &RawJson, component| {
        debug_number(raw.as_str()).map_err(|_| InvalidNumber {
            component,
            raw: raw.clone(),
        })
    };
    Ok(DebugEventSlot {
        tc: number(tc, Tc)?,
        sequence: number(sequence, Sequence)?,
    })
}

pub(crate) fn debug_events_decode(
    message: &hbs_rpc::Message,
    after: &DebugNumber,
) -> DebugEventsOutcome {
    debug_events_decode_located(message, after, &mut LocatorState::disabled())
}
fn debug_events_decode_located(
    message: &hbs_rpc::Message,
    after: &DebugNumber,
    locator: &mut LocatorState,
) -> DebugEventsOutcome {
    let data = match job_envelope(message) {
        Ok(data) => data,
        Err(JobFailure::Invalid(ErrorKind::Envelope { code, message })) => {
            return DebugEventsOutcome::Rejected(JobRejection { code, message });
        }
        Err(failure) => return DebugEventsOutcome::Failed(failure),
    };
    let mut read = || -> Result<_, ErrorKind> {
        let item = data_object(&data)?;
        let mut previous = after.clone();
        let mut events = Vec::new();
        for (index, raw) in array(item.required(EVENTS)?, &item.path(EVENTS))?
            .into_iter()
            .enumerate()
        {
            let event = object(raw, &format!("{}[{index}]", item.path(EVENTS)))?;
            let seq = unsigned(event.required(SEQ)?, &event.path(SEQ), true)?;
            if seq.as_str() != successor(&previous) {
                return Err(shape(
                    &event.path(SEQ),
                    ShapeProblem::EventSequenceGap,
                    event.required(SEQ)?,
                ));
            }
            previous = seq.clone();
            let mut fields = BTreeMap::new();
            for key in [
                TC,
                SEQUENCE,
                COMMAND,
                "evidence_kind",
                "resource",
                PAUSE_SEQ,
                REASON,
                NEXT_SLOT,
                PAUSED_MS,
            ] {
                if let Some(value) = event.optional(key)? {
                    fields.insert(key.into(), owned(value));
                }
            }
            events.push(DebugEvent {
                seq,
                t_ms: unsigned(event.required(T_MS)?, &event.path(T_MS), false)?,
                kind: debug_event_kind(event.string(COMMAND_KIND)?),
                fields,
                // HC-235: keep the opaque value independently of gated P4 validation.
                source_line: event.fields.get(SOURCE_LINE).map(|r| owned(r)),
                raw: owned(raw),
            });
        }
        let page = DebugEvents {
            events,
            last_seq: unsigned(item.required(LAST_SEQ)?, &item.path(LAST_SEQ), false)?,
            more: boolean(item.required(MORE)?, &item.path(MORE))?,
            data: data.clone(),
        };
        locator.read(item.raw)?;
        Ok(page)
    };
    match read() {
        Ok(value) => DebugEventsOutcome::Events(value),
        Err(e) => DebugEventsOutcome::Failed(JobFailure::Invalid(e)),
    }
}
