use crate::{WorkspaceError, filesystem};
use hbs_rpc::RawValue;
use std::{ffi::OsString, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
    Copilot,
}

const STRICT_META: &str = r#"{"claudeCode":{"options":{"strictMcpConfig":true}}}"#;
const CODEX_PATH: &str = "CODEX_PATH";
const CODEX_HOME: &str = "CODEX_HOME";
// Studio-owned location policy, T097 decision 4 / ADR 0015 decision 3.
// Persistent across conversations; login data is never read, renamed or removed.
const HOME_PARTS: &[&str] = &["hbstudio", "codex-home"];
/// The model supplies its existing path verdicts; this module does not repeat
/// the settings/filesystem availability checks or discover executables.
pub struct Inputs<E> {
    pub claude: Result<PathBuf, E>,
    pub codex: Result<CodexPaths, E>,
    pub copilot: Result<PathBuf, E>,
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
    InvalidMeta(String),
}

#[derive(Clone, Debug)]
pub struct LaunchDetails {
    pub agent: Agent,
    pub agent_name: &'static str,
    pub cli_rule: Option<&'static str>,
    pub login: LoginContext,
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
        let (name, executable, args, environment, meta, options, cli_rule, base) = match self {
            Self::Claude => (
                "Claude",
                inputs.claude.map_err(Unavailable::Input)?,
                vec![],
                vec![],
                Some(
                    RawValue::from_string(STRICT_META.into())
                        .map_err(|e| Unavailable::InvalidMeta(e.to_string()))?,
                ),
                vec!["strictMcpConfig=true".into()],
                Some(
                    "어댑터는 CLAUDE_CODE_EXECUTABLE, 없으면 같은 폴더의 claude.exe를 사용함. Studio는 해당 변수나 CLI를 조회하지 않음",
                ),
                None,
            ),
            Self::Codex => {
                let paths = inputs.codex.map_err(Unavailable::Input)?;
                let base = inputs.local_app_data.map_err(Unavailable::Input)?;
                let home = HOME_PARTS.iter().fold(base.clone(), |p, name| p.join(name));
                let options = vec![
                    format!("{CODEX_HOME}={}", home.display()),
                    format!("{CODEX_PATH}={}", paths.cli.display()),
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
                    None,
                    Some(base),
                )
            }
            Self::Copilot => (
                "Copilot",
                inputs.copilot.map_err(Unavailable::Input)?,
                vec!["--acp".into()],
                vec![],
                None,
                vec![],
                None,
                None,
            ),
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
