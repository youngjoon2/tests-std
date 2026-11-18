//! Settings-to-launch bridge. No vendor selection rules or process execution.
use super::LaunchRequest;
use crate::settings::{
    CodexAvailability, ItemState, PathState, SettingKey, SettingsLocations, SettingsProblem,
    SettingsService, SettingsSnapshot,
};
use gpui::{App, AppContext, Context, Entity, Subscription, Task};
use hbs_agent::launch_line::{self, CodexPaths, Inputs, Line};
pub use hbs_agent::launch_line::{Agent, LaunchDetails, LoginContext};
use std::{path::PathBuf, sync::Arc};

#[derive(Clone, Debug)]
pub struct PathProblem {
    pub key: SettingKey,
    pub state: PathState,
    /// Includes the original invalid value and cause, not just "settings error".
    pub item: ItemState,
}
#[derive(Clone, Debug)]
pub enum InputProblem {
    Paths(Vec<PathProblem>),
    Location(SettingsProblem),
    MissingPathState(SettingKey),
}
pub type Unavailable = launch_line::Unavailable<InputProblem>;

impl std::fmt::Display for InputProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Location(error) => error.fmt(f),
            Self::MissingPathState(key) => write!(f, "{}: 경로 판정 제공 안 됨", key.label()),
            Self::Paths(paths) => {
                for (index, problem) in paths.iter().enumerate() {
                    if index > 0 {
                        f.write_str("\n")?;
                    }
                    write!(f, "{}: ", problem.key.label())?;
                    match &problem.state {
                        PathState::Checking => f.write_str("확인 중")?,
                        PathState::FilePresent { path, .. } => {
                            write!(f, "파일 있음 · {}", path.display())?
                        }
                        PathState::Unavailable { path, reason } => {
                            f.write_str(reason)?;
                            if let Some(path) = path {
                                write!(f, " · {}", path.display())?;
                            }
                        }
                    }
                    match &problem.item {
                        ItemState::Invalid { raw, problem } => {
                            write!(f, " · 원문: {raw} · {problem}")?
                        }
                        ItemState::FileError(error) => write!(f, " · {error}")?,
                        _ => {}
                    }
                }
                Ok(())
            }
        }
    }
}

/// The generic Unavailable is owned by the launch-line module.
pub fn unavailable_description(value: &Unavailable) -> String {
    match value {
        Unavailable::Input(error) => format!("사용 불가: {error}"),
        Unavailable::Home(error) => format!("사용 불가(전용 폴더): {error}"),
        Unavailable::InvalidMeta(error) => format!("사용 불가(격리 옵션): {error}"),
        Unavailable::Undetermined { reason, evidence } => {
            format!("{reason} · {} · 연동 미검증", evidence.contract)
        }
    }
}

#[derive(Clone, Debug)]
pub enum Availability {
    Checking,
    Ready(LaunchDetails),
    Unavailable(Unavailable),
}
#[derive(Clone, Debug)]
pub struct AgentStatus {
    pub agent: Agent,
    pub settings_revision: u64,
    pub availability: Availability,
}
#[derive(Clone, Debug)]
pub struct PreparedLaunch {
    pub request: LaunchRequest,
    pub details: LaunchDetails,
    pub settings_revision: u64,
}

/// Retain beside SettingsService; observe this entity for picker updates.
/// Construction and foreground requests do no file IO. No polling or login IO.
pub struct LaunchService {
    settings: Entity<SettingsService>,
    local_app_data: Result<PathBuf, SettingsProblem>,
    statuses: [AgentStatus; 3],
    _observation: Subscription,
    refresh: Option<Task<()>>,
}
impl LaunchService {
    pub fn new(
        settings: Entity<SettingsService>,
        locations: &SettingsLocations,
        cx: &mut Context<Self>,
    ) -> Self {
        let observation = cx.observe(&settings, |this, _, cx| this.refresh(cx));
        let mut this = Self {
            settings,
            local_app_data: locations.local_app_data.clone(),
            statuses: Agent::ALL.map(|agent| AgentStatus {
                agent,
                settings_revision: 0,
                availability: Availability::Checking,
            }),
            _observation: observation,
            refresh: None,
        };
        this.refresh(cx);
        this
    }
    pub fn statuses(&self) -> &[AgentStatus; 3] {
        &self.statuses
    }

    /// Also callable on picker reopen to recheck the persistent home. Settings
    /// paths remain the existing snapshot observations; this is not a reload.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let snapshot = self.settings.read(cx).snapshot().clone();
        let base = self.local_app_data.clone();
        let revision = snapshot.revision;
        self.statuses = Agent::ALL.map(|agent| AgentStatus {
            agent,
            settings_revision: revision,
            availability: Availability::Checking,
        });
        cx.notify();
        let work = cx.background_spawn(async move {
            Agent::ALL.map(|agent| AgentStatus {
                agent,
                settings_revision: revision,
                availability: match resolve(agent, &snapshot, &base).and_then(|line| {
                    line.check_home(false).map_err(Unavailable::Home)?;
                    Ok(line.details)
                }) {
                    Ok(details) => Availability::Ready(details),
                    Err(error) => Availability::Unavailable(error),
                },
            })
        });
        self.refresh = Some(cx.spawn(async move |entity, cx| {
            let statuses = work.await;
            let _ = entity.update(cx, |this, cx| {
                if this.settings.read(cx).snapshot().revision == revision {
                    this.statuses = statuses;
                    cx.notify();
                }
            });
        }));
    }

    /// Reads the current published settings snapshot, never cached picker data.
    /// Await before showing confirmation; does not launch or confirm anything.
    /// knowledge_executable remains the assembly caller's explicit choice.
    pub fn prepare(
        &self,
        agent: Agent,
        knowledge_executable: PathBuf,
        cx: &App,
    ) -> Task<Result<PreparedLaunch, Unavailable>> {
        let snapshot = self.settings.read(cx).snapshot().clone();
        let base = self.local_app_data.clone();
        cx.background_executor().spawn(async move {
            let line = resolve(agent, &snapshot, &base)?;
            line.check_home(true).map_err(Unavailable::Home)?;
            Ok(PreparedLaunch {
                settings_revision: snapshot.revision,
                request: LaunchRequest {
                    agent_name: line.details.agent_name.into(),
                    executable: line.executable,
                    args: line.args,
                    environment: line.environment,
                    meta: line.meta,
                    isolation_options: line.isolation_options,
                    knowledge_executable,
                },
                details: line.details,
            })
        })
    }
}

fn problem(snapshot: &SettingsSnapshot, key: SettingKey, state: PathState) -> PathProblem {
    PathProblem {
        key,
        state,
        item: snapshot.item(key).clone(),
    }
}
fn present(snapshot: &SettingsSnapshot, key: SettingKey) -> Result<PathBuf, InputProblem> {
    match snapshot.path(key) {
        Some(PathState::FilePresent { path, .. }) => Ok(path.clone()),
        Some(state) => Err(InputProblem::Paths(vec![problem(
            snapshot,
            key,
            state.clone(),
        )])),
        None => Err(InputProblem::MissingPathState(key)),
    }
}
fn resolve(
    agent: Agent,
    snapshot: &Arc<SettingsSnapshot>,
    base: &Result<PathBuf, SettingsProblem>,
) -> Result<Line, Unavailable> {
    // T096 is the sole three-path availability verdict. Do not infer readiness
    // from filename, authentication files or the adapter package layout.
    let codex = match snapshot.codex_availability() {
        CodexAvailability::Unavailable { paths } => Err(InputProblem::Paths(
            paths
                .into_iter()
                .map(|(key, state)| problem(snapshot, key, state))
                .collect(),
        )),
        CodexAvailability::FilesPresent => (|| {
            Ok(CodexPaths {
                node: present(snapshot, SettingKey::CodexNode)?,
                entry: present(snapshot, SettingKey::CodexEntry)?,
                cli: present(snapshot, SettingKey::CodexCli)?,
            })
        })(),
    };
    agent.resolve(Inputs {
        claude: present(snapshot, SettingKey::Claude),
        codex,
        local_app_data: base.clone().map_err(InputProblem::Location),
    })
}
