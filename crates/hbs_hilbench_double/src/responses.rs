//! Hand-transcribed response table, solely from assumed-contract HC rows.
//! All values named `placeholder` are invented, with no hilbench semantics.
//! No client types, parser, serde or runtime inputs participate in this table.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Query {
    Capabilities,
    Catalog,
    Status,
    Search,
    Get,
}

pub(crate) const SCENARIOS: &[&str] = &[
    "normal",
    "classified",
    "empty-output",
    "non-utf8",
    "two-json",
    "schema-2",
    "schema-string",
    "error-zero",
    "error-nonzero",
    "missing-name",
    "null-values",
    "extra-keys",
    "next-offset",
    "next-part",
    "exit-mismatch",
    "capabilities-envelope",
    "features-array",
    "empty-lists",
    "duplicate-top",
    "duplicate-command",
    "duplicate-opaque",
];

// HC-196(7), HC-198/201: opaque values keep duplicate keys, spacing and bytes.
// This is a deliberately injected placeholder, not observed hilbench output.
const OPAQUE_DUPLICATE: &str = r#"{"placeholder-key":1, "placeholder-key":2}"#;

// HC-197/198 (document 04 section 1 L18-L19, section 2 L26): keys are
// documented; raw schema/tool values and feature names have no defined meaning.
const SCHEMA: &str = "schema";
const FEATURES: &str = "features";
const TOOL: &str = "tool";
const COMMANDS: &str = "commands";

// HC-199: Studio-selected keys and types, except lifecycle and its three keys
// and effect are documented (document 01 section 5 L60; 03 section 5 L66).
const NAME: &str = "name";
const ALIASES: &str = "aliases";
const ALLOWED_KEYS: &str = "allowed_keys";
const LIFECYCLE: &str = "lifecycle";
const ROLE: &str = "role";
const FAMILY: &str = "family";
const CONTEXT_PARAM: &str = "context_param";
const EFFECT: &str = "effect";

// HC-200: envelope names from document 04 section 2 L27, section 5 L67/L71;
// integer version 1 and required/type rules are Studio assumptions.
const SCHEMA_VERSION: &str = "schema_version";
const OK: &str = "ok";
const DATA: &str = "data";
const ERROR: &str = "error";
const CODE: &str = "code";
const MESSAGE: &str = "message";

// HC-202/203: Studio-selected keys except snippet/next_part/next_offset
// (document 01 section 5 L61-L63; document 04 section 1 L13-L14).
const RESULTS: &str = "results";
const ID: &str = "id";
const SNIPPET: &str = "snippet";
const BODY: &str = "body";
const SOURCES: &str = "sources";
const NEXT_PART: &str = "next_part";
const NEXT_OFFSET: &str = "next_offset";

// These compose hand-written JSON fragments; they are not general serializers.
// Keys and raw values below are fixed source literals. The scenario is selected
// from SCENARIOS, never interpolated from an unchecked executable name.
fn object(fields: &[(&str, &str)], extra: bool) -> String {
    let mut parts: Vec<_> = fields
        .iter()
        .map(|(key, raw)| format!("\"{key}\":{raw}"))
        .collect();
    // HC-196(5): deliberately unknown key, not a proposed hilbench field.
    if extra {
        parts.push(r#""placeholder_extra":{"placeholder_nested":null}"#.into());
    }
    format!("{{{}}}", parts.join(","))
}

fn array(elements: &[String]) -> String {
    format!("[{}]", elements.join(","))
}

fn capabilities(scenario: &str) -> String {
    // hbstudio contract, NOT an HC row: T023 manager decision 1.
    let marker = format!(r#"{{"scenario":"{scenario}"}}"#);
    let features = if scenario == "features-array" {
        "[]"
    } else if crate::debug::enabled(scenario) {
        // HC-231, fixed proposal-only mock support. Not a real capability.
        r#"{"placeholder-feature":{"placeholder-value":"placeholder-supported"},"debug_control":{"schema":1,"pause_points":["slot_start"],"modes":["mock"],"max_pause_ms":600000}}"#
    } else if scenario == "classified" {
        // P11 / HC-226: proposal only; preserve the normal unrelated feature.
        r#"{"placeholder-feature":{"placeholder-value":"placeholder-supported"},"command_classification":{"schema":1}}"#
    } else {
        r#"{"placeholder-feature":{"placeholder-value":"placeholder-supported"}}"#
    };
    let features = if crate::locator::enabled(scenario) {
        format!(
            "{},\"source_locator\":{}}}",
            &features[..features.len() - 1],
            crate::locator::capability(scenario)
        )
    } else {
        features.to_owned()
    };
    let normal = object(
        &[
            (SCHEMA, r#""placeholder-capabilities-schema""#),
            (FEATURES, &features),
            ("hbstudio_surrogate", &marker),
        ],
        scenario == "extra-keys",
    );
    if scenario == "capabilities-envelope" {
        envelope("normal", &normal)
    } else {
        normal
    }
}

fn catalog(scenario: &str) -> String {
    if scenario == "classified" {
        // Hand-written exclusively from HC-198/199 and P11 HC-226~230.
        // No client types or parser are used to construct this response.
        return include_str!("../fixtures/classified.json").into();
    }
    // HC-199: nonempty, empty and absent are three different observations.
    // Names/alias/Params examples: document 03 section 3; 02 section 3;
    // document 01 section 5. No classification, role or evidence-type fields.
    let full_lifecycle = object(
        &[
            (ROLE, r#""placeholder-start""#),
            (FAMILY, r#""placeholder-family""#),
            (CONTEXT_PARAM, r#""placeholder-context""#),
        ],
        false,
    );
    let empty_lifecycle = object(&[(ROLE, r#""""#), (FAMILY, r#""""#)], false);
    let partial_lifecycle = object(&[(CONTEXT_PARAM, r#""""#)], false);
    let aliases = if scenario == "null-values" {
        "null"
    } else {
        r#"["WaitTime","WaitTime"]"#
    };
    let first = object(
        &[
            (NAME, r#""Wait""#),
            (ALIASES, aliases),
            (ALLOWED_KEYS, r#"["waitTime","waitTime"]"#),
            (LIFECYCLE, &full_lifecycle),
            (EFFECT, r#""placeholder-effect""#),
        ],
        false,
    );
    let mut middle = vec![
        (ALIASES, "[]"),
        (ALLOWED_KEYS, "[]"),
        (LIFECYCLE, empty_lifecycle.as_str()),
        (EFFECT, r#""""#),
    ];
    if scenario != "missing-name" {
        middle.insert(0, (NAME, r#""WaitTime""#));
    }
    // HC-196(7), HC-199: commands[1] is a parsed object, so neither name wins.
    if scenario == "duplicate-command" {
        middle.insert(1, (NAME, r#""placeholder-duplicate-name""#));
    }
    let commands = if scenario == "empty-lists" {
        "[]".into()
    } else {
        array(&[
            first,
            object(&middle, false),
            object(&[(NAME, r#""ExpectCanRx""#)], false),
            object(
                &[
                    (NAME, r#""SendCanMsgOnce""#),
                    (LIFECYCLE, &partial_lifecycle),
                ],
                false,
            ),
            object(&[(NAME, r#""SetContextValue""#), (LIFECYCLE, "{}")], false),
        ])
    };
    let (schema, tool) = if scenario == "duplicate-opaque" {
        (OPAQUE_DUPLICATE, OPAQUE_DUPLICATE)
    } else {
        (r#""placeholder-catalog-schema""#, r#""placeholder-tool""#)
    };
    object(
        &[(SCHEMA, schema), (TOOL, tool), (COMMANDS, &commands)],
        scenario == "extra-keys",
    )
}

fn envelope(scenario: &str, data: &str) -> String {
    // HC-196(7), HC-200: escaped spelling is the same key; do not pick true.
    if scenario == "duplicate-top" {
        return object(
            &[
                (SCHEMA_VERSION, "1"),
                (OK, "false"),
                (r"\u006fk", "true"),
                (DATA, data),
            ],
            false,
        );
    }
    let version = match scenario {
        "schema-2" => "2",
        "schema-string" => r#""1""#,
        _ => "1",
    };
    if matches!(scenario, "error-zero" | "error-nonzero") {
        // busy is document 04 section 5 L71; placeholder-error is invented.
        let code = if scenario == "error-zero" {
            r#""busy""#
        } else {
            r#""placeholder-error""#
        };
        let error = object(
            &[(CODE, code), (MESSAGE, r#""placeholder-error-message""#)],
            false,
        );
        object(
            &[(SCHEMA_VERSION, version), (OK, "false"), (ERROR, &error)],
            false,
        )
    } else {
        object(
            &[(SCHEMA_VERSION, version), (OK, "true"), (DATA, data)],
            scenario == "extra-keys",
        )
    }
}

fn search(scenario: &str) -> String {
    // HC-202: at least two entries, preserve order/duplicates; no completeness
    // or requested top-k inference. Only the documented KB id example is used.
    let results = if scenario == "empty-lists" {
        "[]".into()
    } else {
        array(&[
            object(
                &[
                    (ID, r#""cmd:ExpectCanRx""#),
                    (SNIPPET, r#""placeholder-snippet-first""#),
                ],
                false,
            ),
            object(
                &[
                    (ID, r#""cmd:ExpectCanRx""#),
                    (SNIPPET, r#""placeholder-snippet-second""#),
                ],
                false,
            ),
        ])
    };
    object(&[(RESULTS, &results)], false)
}

fn get(scenario: &str) -> String {
    // HC-203: sources are identifiers, not local paths; body is opaque.
    let sources = if scenario == "null-values" {
        "null"
    } else {
        r#"["placeholder-source:1"]"#
    };
    let mut fields = vec![
        (ID, r#""cmd:ExpectCanRx""#),
        (BODY, r#""placeholder 본문\nplaceholder-only""#),
        (SOURCES, sources),
    ];
    match scenario {
        "next-offset" => fields.push((NEXT_OFFSET, "7")),
        "next-part" => fields.push((NEXT_PART, r#""placeholder-part""#)),
        _ => {}
    }
    object(&fields, false)
}

pub(crate) fn response(scenario: &str, query: Query) -> (Vec<u8>, u8) {
    // HC-080 (document 04 section 2 L33), HC-156: explicit bad-byte fixtures.
    if scenario == "empty-output" {
        return (Vec::new(), 0);
    }
    if scenario == "non-utf8" && query == Query::Catalog {
        return (vec![0xff, 0xfe], 0);
    }
    if scenario == "two-json" && query == Query::Capabilities {
        return (b"{}\n{}\n".to_vec(), 0);
    }
    let text = match query {
        Query::Capabilities => capabilities(scenario),
        Query::Catalog => catalog(scenario),
        // HC-201: all status data is unspecified, so use an opaque placeholder.
        Query::Status => envelope(
            scenario,
            if scenario == "duplicate-opaque" {
                OPAQUE_DUPLICATE
            } else {
                r#""placeholder-kb-status""#
            },
        ),
        Query::Search => envelope(scenario, &search(scenario)),
        Query::Get => envelope(scenario, &get(scenario)),
    };
    // HC-204: 17 is deliberately arbitrary, without bench exit-code semantics.
    let nonzero = (scenario == "exit-mismatch" && query == Query::Catalog)
        || (scenario == "error-nonzero"
            && matches!(query, Query::Status | Query::Search | Query::Get));
    (text.into_bytes(), if nonzero { 17 } else { 0 })
}
