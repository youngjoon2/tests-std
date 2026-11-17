//! MCP response fixtures transcribed from HC-207..211, not from the client.
//! Protocol fields follow MCP 2025-11-25 schema.ts (InitializeResult,
//! Implementation, Tool, ListToolsResult, CallToolResult and TextContent).
//! See README for the official URLs. All placeholder values are invented.

use serde_json::{Value, json};

pub(crate) const SCENARIOS: &[&str] = &[
    "mcp-no-tools",
    "mcp-no-path",
    "mcp-extra-required",
    "mcp-duplicate-properties",
    "mcp-extra-tool",
    "mcp-non-text",
    "mcp-two-content",
    "mcp-tool-error",
    "mcp-tool-error-text",
    "mcp-busy",
    "mcp-unknown-error",
    "mcp-schema-2",
    "mcp-duplicate-envelope",
    "mcp-duplicate-data",
    "mcp-duplicate-result",
    "mcp-duplicate-content",
    "mcp-null",
    "mcp-extra-keys",
    "mcp-no-message",
    "mcp-location-type",
    "mcp-truncated",
    "mcp-no-truncated",
    "mcp-empty-errors",
    "mcp-ping",
    "mcp-silent",
    "mcp-exit",
    "mcp-rpc-error",
    "mcp-init-error",
];

// HC-085/209/210; document 04 section 3 L39. Paths remain opaque in this double.
pub(crate) const INSPECT: &str = "hilbench_inspect_script";
pub(crate) const PATH: &str = "path";

// HC-208 inherits HC-200: integer 1; mutually exclusive data/error by ok.
const SCHEMA_VERSION: &str = "schema_version";
const OK: &str = "ok";
const DATA: &str = "data";
const ERROR: &str = "error";
const CODE: &str = "code";
const MESSAGE: &str = "message";

// HC-211: errors is required; all location keys and samples/truncated optional.
// line has no known indexing convention. tc/sequence may be integer or string.
const ERRORS: &str = "errors";
const LINE: &str = "line";
const TC: &str = "tc";
const SEQUENCE: &str = "sequence";
const COMMAND: &str = "command";
const COMMAND_SAMPLES: &str = "command_samples";
const TRUNCATED: &str = "truncated";

// HC-207, MCP CallToolResult/TextContent. Explicit raw fields retain duplicate
// keys at the result/content layer as well as inside the envelope string.
const CONTENT: &str = "content";
const TYPE: &str = "type";
const TEXT: &str = "text";
const IS_ERROR: &str = "isError";

fn object(fields: &[(&str, &str)]) -> String {
    let fields: Vec<_> = fields
        .iter()
        .map(|(key, raw)| format!("\"{key}\":{raw}"))
        .collect();
    format!("{{{}}}", fields.join(","))
}

pub(crate) fn initialize() -> String {
    // HC-163 + T029 decision 1; MCP InitializeResult/Implementation required
    // fields, tools capability (server/tools). This is NOT hilbench identity.
    json!({
        "protocolVersion": "2025-11-25",
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "placeholder-hbstudio-surrogate", "version": "placeholder-version"}
    })
    .to_string()
}

pub(crate) fn advertises_job(scenario: &str, name: &str) -> bool {
    !scenario.starts_with("mcp-")
        && crate::job::tools(scenario)
            .iter()
            .any(|tool| tool["name"] == name)
}

pub(crate) fn list(scenario: &str) -> String {
    // HC-209 and MCP Tool: name and inputSchema are required. nextCursor is
    // optional (PaginatedResult); absence here means this is the only page.
    if scenario == "mcp-duplicate-properties" {
        // T030 decision 2 / interface 7 section 9.2 / FB-9: properties is read
        // by the inspect client, not the MCP layer. Write both keys directly;
        // serializing a Value object would silently keep only one path.
        return r#"{"tools":[{"name":"hilbench_inspect_script","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"path":{"type":"string"}},"required":["path"]}}]}"#.to_owned();
    }
    let mut properties = json!({PATH: {"type": "string"}});
    let mut required = json!([PATH]);
    if scenario == "mcp-no-path" {
        properties = json!({});
    }
    if scenario == "mcp-extra-required" {
        properties["placeholder-required"] = json!({"type": "string"});
        required = json!([PATH, "placeholder-required"]);
    }
    let tool = json!({
        "name": INSPECT,
        "inputSchema": {"type": "object", "properties": properties, "required": required}
    });
    let mut tools = match scenario {
        "mcp-no-tools" => vec![],
        // T029 decision 2: deliberately unrelated fictional tool, not another
        // hilbench capability whose input contract has not been specified.
        "mcp-extra-tool" => vec![
            json!({"name":"placeholder-unrelated-tool", "inputSchema":{"type":"object"}}),
            tool,
        ],
        _ => vec![tool],
    };
    // T037 decision 1 / HC-216: extend normal and CLI/job scenarios only.
    // Existing mcp-* inspection injections retain their original wire bytes.
    if !scenario.starts_with("mcp-") {
        tools.extend(crate::job::tools(scenario));
        tools.extend(crate::debug::tools(scenario));
    }
    json!({"tools": tools}).to_string()
}

fn data(scenario: &str) -> String {
    // HC-211. Fake coordinates deliberately mix preserved string/integer types.
    let mut location = vec![
        (LINE, "7"),
        (
            TC,
            if scenario == "mcp-location-type" {
                "true"
            } else {
                r#""007""#
            },
        ),
        (SEQUENCE, "3"),
        (COMMAND, r#""placeholder-command""#),
    ];
    if scenario != "mcp-no-message" {
        location.insert(0, (MESSAGE, r#""placeholder-location-error""#));
    }
    let locator_line = crate::locator::line(scenario, 5).to_string();
    if crate::locator::enabled(scenario) {
        location.push(("source_line", &locator_line));
    }
    let errors = if scenario == "mcp-empty-errors" {
        "[]".to_owned()
    } else {
        format!(r#"["placeholder-string-error",{}]"#, object(&location))
    };
    let mut fields = vec![
        (ERRORS, errors.as_str()),
        (
            COMMAND_SAMPLES,
            r#"{"placeholder-sample":"placeholder-only"}"#,
        ),
    ];
    let locator_hash = crate::locator::hash(scenario).to_string();
    if crate::locator::enabled(scenario) {
        fields.push(("script_sha256", &locator_hash));
    }
    if scenario != "mcp-no-truncated" {
        fields.push((
            TRUNCATED,
            match scenario {
                "mcp-null" => "null", // HC-196(4): optional is not nullable.
                "mcp-truncated" => "true",
                _ => "false",
            },
        ));
    }
    if scenario == "mcp-duplicate-data" {
        fields.push((ERRORS, "[]")); // HC-208/196(7): never choose either value.
    }
    if scenario == "mcp-extra-keys" {
        fields.push(("placeholder-extra", "null")); // HC-196(5): opaque extension.
    }
    object(&fields)
}

fn envelope(scenario: &str) -> String {
    let version = if scenario == "mcp-schema-2" { "2" } else { "1" };
    if matches!(
        scenario,
        "mcp-busy" | "mcp-unknown-error" | "mcp-tool-error"
    ) {
        // HC-208/200; busy is documented (04 section 5 L71), unknown is fake.
        let code = if scenario == "mcp-unknown-error" {
            r#""placeholder-error-code""#
        } else {
            r#""busy""#
        };
        let error = object(&[(CODE, code), (MESSAGE, r#""placeholder-error-message""#)]);
        return object(&[(SCHEMA_VERSION, version), (OK, "false"), (ERROR, &error)]);
    }
    let data = data(scenario);
    let mut fields = vec![
        (SCHEMA_VERSION, version),
        (OK, "true"),
        (DATA, data.as_str()),
    ];
    if scenario == "mcp-duplicate-envelope" {
        fields.insert(1, (OK, "false")); // HC-208/196(7): raw duplicate, false then true.
    }
    if scenario == "mcp-extra-keys" {
        fields.push(("placeholder-extra", r#"{"placeholder-nested":null}"#));
    }
    object(&fields)
}

pub(crate) fn call(scenario: &str) -> String {
    // Value::String serializes the entire envelope into one JSON string;
    // it does not parse or normalize the intentionally duplicated inner keys.
    let text = Value::String(if scenario == "mcp-tool-error-text" {
        "placeholder-tool-error-without-envelope".into()
    } else {
        envelope(scenario)
    })
    .to_string();
    let mut element = vec![(TYPE, r#""text""#), (TEXT, text.as_str())];
    if scenario == "mcp-duplicate-content" {
        element.push((TEXT, text.as_str())); // HC-207; interfaces 4.10 rejects it.
    }
    let element = if scenario == "mcp-non-text" {
        // MCP ImageContent fields; fake bytes, never an actual image source.
        r#"{"type":"image","data":"AA==","mimeType":"image/png"}"#.to_owned()
    } else {
        object(&element)
    };
    let content = if scenario == "mcp-two-content" {
        format!("[{element},{element}]")
    } else {
        format!("[{element}]")
    };
    let mut fields = vec![(CONTENT, content.as_str())];
    if matches!(scenario, "mcp-tool-error" | "mcp-tool-error-text") {
        fields.push((IS_ERROR, "true"));
    } else if scenario == "mcp-duplicate-result" {
        fields.push((IS_ERROR, "true"));
        fields.push((IS_ERROR, "false"));
    } else {
        fields.push((IS_ERROR, "false"));
    }
    object(&fields)
}
