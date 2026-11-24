use crate::{WorkspaceError, filesystem};
use hbs_rpc::RawValue;
use std::{ffi::OsString, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
    Copilot,
}

// codex-acp 2.6.0 adapter documentation (reference 4.5); no live agent verification.
const CODEX_PATH: &str = "CODEX_PATH";
// Codex home isolation (quality rules ST-7); verified using the scripted child only.
const CODEX_HOME: &str = "CODEX_HOME";
// GitHub Copilot CLI 1.0.112, reference 4.5. Verified using the scripted child only.
const COPILOT_ACP: &str = "--acp";
// Studio-owned location under Local AppData (contract 42).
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
    CodexCliExtension,
}

#[derive(Clone, Debug)]
pub struct LaunchDetails {
    pub agent: Agent,
    pub agent_name: &'static str,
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
        let (name, executable, args, environment, meta, options, base) = match self {
            Self::Claude => (
                "Claude",
                inputs.claude.map_err(Unavailable::Input)?,
                vec![],
                vec![],
                Some(
                    RawValue::from_string(hbs_wire::acp::CLAUDE_STRICT_META.into())
                        .map_err(|e| Unavailable::InvalidMeta(e.to_string()))?,
                ),
                vec!["strictMcpConfig=true".into()],
                None,
            ),
            Self::Codex => {
                let paths = inputs.codex.map_err(Unavailable::Input)?;
                if !paths
                    .cli
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
                {
                    return Err(Unavailable::CodexCliExtension);
                }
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
                    Some(base),
                )
            }
            Self::Copilot => (
                "Copilot",
                inputs.copilot.map_err(Unavailable::Input)?,
                vec![COPILOT_ACP.into()],
                vec![],
                None,
                vec![],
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codex_cli_requires_an_executable_extension_before_any_launch() {
        let inputs = |name: &str| Inputs::<()> {
            codex: Ok(CodexPaths {
                node: "example-node.exe".into(),
                entry: "example.js".into(),
                cli: PathBuf::from(name),
            }),
            local_app_data: Ok(PathBuf::from(r"C:\EXAMPLE")),
            claude: Err(()),
            copilot: Err(()),
        };
        for rejected in ["sample.cmd", "sample.bat", "sample", "sample.exe.js"] {
            assert!(matches!(
                Agent::Codex.resolve(inputs(rejected)),
                Err(Unavailable::CodexCliExtension)
            ));
        }
        assert!(Agent::Codex.resolve(inputs("sample.EXE")).is_ok());
    }
}
