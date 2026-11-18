//! ST-7 launch rules. Vendor selection lives here, never in the ACP client or
//! conversation coordinator. HC-241..244 remain assumptions, not isolation proof.
use crate::{WorkspaceError, filesystem};
use hbs_rpc::RawValue;
use std::{ffi::OsString, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
    Copilot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub contract: &'static str,
    pub version: &'static str,
    pub source: &'static str,
}

// HC-241: T003 §1 observed this argv. CLI selection is source evidence only.
const CLAUDE_LINE: Evidence = Evidence {
    contract: "HC-241",
    version: "claude-agent-acp 0.107.2",
    source: "T003 report §1; zed-reference §3.4, §4.4; claude-agent-acp v0.107.2 src/claude-cli.ts, src/binary-entry.ts",
};
// HC-242: source-inspected SDK option spreading, not execution verification.
const CLAUDE_META: Evidence = Evidence {
    contract: "HC-242",
    version: "claude-agent-acp 0.107.2",
    source: "zed-reference §4.5; claude-agent-acp v0.107.2; https://code.claude.com/docs/en/agent-sdk/typescript; ADR 0012 decision 3",
};
const STRICT_META: &str = r#"{"claudeCode":{"options":{"strictMcpConfig":true}}}"#;
// HC-243: distribution source. CLI version compatibility and isolation unknown.
const CODEX_LINE: Evidence = Evidence {
    contract: "HC-243",
    version: "codex-acp 2.6.0 (@openai/codex ^0.166.0)",
    source: "T003 report §1; codex-acp 2.6.0 README.md L44-47,L60-66,L72-77; dist/index.js L28132-28141,L55715-55741,L51317-51335,L26448-26450; package.json L72; ADR 0015 decisions 2-3",
};
const CODEX_PATH: &str = "CODEX_PATH";
const CODEX_HOME: &str = "CODEX_HOME";
// Studio-owned location policy, T097 decision 4 / ADR 0015 decision 3.
// Persistent across conversations; login data is never read, renamed or removed.
const HOME_PARTS: &[&str] = &["hbstudio", "codex-home"];
const COPILOT_LINE: Evidence = Evidence {
    contract: "HC-244",
    version: "ACP Registry snapshot in zed-reference §4.4 (@github/copilot 1.0.112)",
    source: "zed-reference §4.4; T003 report §3 (installation not observed)",
};

/// The model supplies its existing path verdicts; this module does not repeat
/// the settings/filesystem availability checks or discover executables.
pub struct Inputs<E> {
    pub claude: Result<PathBuf, E>,
    pub codex: Result<CodexPaths, E>,
    pub local_app_data: Result<PathBuf, E>,
}
pub struct CodexPaths {
    pub node: PathBuf,
    pub entry: PathBuf,
    pub cli: PathBuf,
}

#[derive(Clone, Debug)]
pub enum Unavailable<E> {
    Input(E),
    Home(WorkspaceError),
    Undetermined {
        reason: &'static str,
        evidence: Evidence,
    },
    InvalidMeta(String),
}

#[derive(Clone, Debug)]
pub struct LaunchDetails {
    pub agent: Agent,
    pub agent_name: &'static str,
    pub evidence: Vec<Evidence>,
    pub cli_rule: Option<&'static str>,
    pub login: LoginContext,
}
impl LaunchDetails {
    pub fn verification(&self) -> &'static str {
        "연동 미검증"
    }
}

/// Display context, not a prediction of authentication state. The model exposes
/// it as a requirement only after an authentication-required opening error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoginContext {
    pub agent_name: &'static str,
    pub dedicated_home: Option<PathBuf>,
    pub separate_login: bool,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub environment: Vec<(OsString, OsString)>,
    pub meta: Option<Box<RawValue>>,
    pub isolation_options: Vec<String>,
    pub details: LaunchDetails,
    home_base: Option<PathBuf>,
}
impl Line {
    /// Worker-only. A probe never creates directories. Preparation preserves
    /// all existing contents and never gives the home to conversation cleanup.
    pub fn check_home(&self, create: bool) -> Result<(), WorkspaceError> {
        if let Some(base) = &self.home_base {
            filesystem::persistent_directory(base, HOME_PARTS, create)?;
        }
        Ok(())
    }
}
impl Agent {
    pub const ALL: [Self; 3] = [Self::Claude, Self::Codex, Self::Copilot];

    pub fn resolve<E>(self, inputs: Inputs<E>) -> Result<Line, Unavailable<E>> {
        let (name, executable, args, environment, meta, options, evidence, cli_rule, base) =
            match self {
                Self::Claude => (
                    "Claude",
                    inputs.claude.map_err(Unavailable::Input)?,
                    vec![],
                    vec![],
                    Some(
                        RawValue::from_string(STRICT_META.into())
                            .map_err(|e| Unavailable::InvalidMeta(e.to_string()))?,
                    ),
                    vec!["strictMcpConfig=true · 연동 미검증 (HC-242)".into()],
                    vec![CLAUDE_LINE, CLAUDE_META],
                    Some(
                        "어댑터는 CLAUDE_CODE_EXECUTABLE, 없으면 같은 폴더의 claude.exe를 사용함 · 연동 미검증 (HC-241). Studio는 해당 변수나 CLI를 조회하지 않음",
                    ),
                    None,
                ),
                Self::Codex => {
                    let paths = inputs.codex.map_err(Unavailable::Input)?;
                    let base = inputs.local_app_data.map_err(Unavailable::Input)?;
                    let home = HOME_PARTS.iter().fold(base.clone(), |p, name| p.join(name));
                    let options = vec![
                        format!("{CODEX_HOME}={} · 연동 미검증 (HC-243)", home.display()),
                        format!(
                            "{CODEX_PATH}={} · 연동 미검증 (HC-243)",
                            paths.cli.display()
                        ),
                    ];
                    (
                        "Codex",
                        paths.node,
                        vec![paths.entry.into_os_string()],
                        vec![
                            (CODEX_PATH.into(), paths.cli.into_os_string()),
                            (CODEX_HOME.into(), home.into_os_string()),
                        ],
                        None,
                        options,
                        vec![CODEX_LINE],
                        None,
                        Some(base),
                    )
                }
                Self::Copilot => {
                    return Err(Unavailable::Undetermined {
                        reason: "사용 불가(실행 줄 미정: 설치 형태를 관측하지 않았다)",
                        evidence: COPILOT_LINE,
                    });
                }
            };
        let home = base
            .as_ref()
            .map(|base| HOME_PARTS.iter().fold(base.clone(), |p, name| p.join(name)));
        Ok(Line {
            executable,
            args,
            environment,
            meta,
            isolation_options: options,
            details: LaunchDetails {
                agent: self,
                agent_name: name,
                evidence,
                cli_rule,
                login: LoginContext {
                    agent_name: name,
                    separate_login: home.is_some(),
                    dedicated_home: home,
                },
            },
            home_base: base,
        })
    }
}
