use super::*;
use gpui::App;

#[derive(Clone)]
pub(super) struct Notice {
    pub text: SharedString,
    icon: Icon,
}
impl Notice {
    pub fn error(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            icon: Icon::Error,
        }
    }
    fn info(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            icon: Icon::Info,
        }
    }
    pub fn render(
        &self,
        id: impl Into<ElementId>,
        appearance: Entity<UiAppearance>,
    ) -> impl IntoElement {
        let icon = self.icon;
        NoticeElement {
            id: id.into(),
            text: self.text.clone(),
            icon,
            appearance,
        }
    }
}
#[derive(IntoElement)]
struct NoticeElement {
    id: ElementId,
    text: SharedString,
    icon: Icon,
    appearance: Entity<UiAppearance>,
}
impl RenderOnce for NoticeElement {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(style.metrics.space()))
            .child(self.icon.draw(
                style.theme,
                if self.icon == Icon::Error {
                    Token::Error
                } else {
                    Token::Info
                },
                style.metrics,
            ))
            .child(TruncatedLabel::new(self.id, self.text, self.appearance))
    }
}
pub(super) struct Presentation {
    pub editable: bool,
    pub path: SharedString,
    pub file: Notice,
    pub save: Notice,
    pub items: [Notice; SettingKey::ALL.len()],
    pub values: [SharedString; SettingKey::ALL.len()],
    pub paths: [Notice; SettingKey::PATHS.len()],
    pub codex: Notice,
}
fn value_text(item: &ItemState) -> SharedString {
    match item {
        ItemState::Loading => "읽는 중".into(),
        ItemState::Empty => "비었음".into(),
        ItemState::Invalid { raw, .. } => raw.clone().into(),
        ItemState::FileError(problem) => problem.description().into(),
        ItemState::Value(value) => match value {
            SettingValue::Theme(theme) => theme.text().into(),
            SettingValue::Font(size) => format!("{size}px").into(),
            SettingValue::Path(path) => path.clone().into(),
        },
    }
}
fn item_notice(snapshot: &SettingsSnapshot, key: SettingKey) -> Notice {
    let mut text = match snapshot.item(key) {
        ItemState::Loading => "읽는 중".into(),
        ItemState::Empty => {
            if key.is_path() {
                "비었음".into()
            } else {
                "비었음 · 기본값 사용".into()
            }
        }
        ItemState::Value(_) => "설정 값".into(),
        ItemState::Invalid { problem, raw } => format!(
            "{}: {}",
            problem.description(),
            raw.chars().take(200).collect::<String>()
        ),
        ItemState::FileError(problem) => format!("사용 불가(설정 오류): {problem}"),
    };
    let invalid = matches!(
        snapshot.item(key),
        ItemState::Invalid { .. } | ItemState::FileError(_)
    );
    if invalid && !key.is_path() {
        text.push_str(&format!(
            " · 기본값으로 그림({})",
            match key {
                SettingKey::Theme => "system",
                SettingKey::UiFont => "16px",
                _ => "15px",
            }
        ));
    }
    if !matches!(snapshot.item_save[key.index()], SaveState::Unchanged) {
        text.push_str(" · ");
        text.push_str(&save_text(&snapshot.item_save[key.index()]));
    }
    if invalid
        || matches!(
            snapshot.item_save[key.index()],
            SaveState::NotSaved(_) | SaveState::ExternalChange
        )
    {
        Notice::error(text)
    } else {
        Notice::info(text)
    }
}
pub(super) fn save_text(save: &SaveState) -> String {
    match save {
        SaveState::Unchanged => "저장 요청 없음".into(),
        SaveState::Saving => "저장 중".into(),
        SaveState::Saved => "저장됨".into(),
        SaveState::NotSaved(problem) => format!("저장 안 됨: {problem}"),
        SaveState::ExternalChange => "바꾼 것을 저장하지 않았다(파일이 밖에서 바뀜)".into(),
        SaveState::ReloadDiscarded => "저장 안 됨인 변경을 버리고 파일의 값으로 돌아옴".into(),
    }
}
fn path_notice(state: &PathState) -> Notice {
    match state {
        PathState::Checking => Notice::info("읽는 중 · 경로 확인 전"),
        PathState::FilePresent {
            path,
            default_location,
        } => Notice::info(format!(
            "파일 있음 · 실행해 보지 않았다 · {}{}",
            path.display(),
            if *default_location {
                " · 기본 위치 · 연동 미검증"
            } else {
                ""
            }
        )),
        PathState::Unavailable { path, reason } => Notice::error(format!(
            "사용 불가({reason}){}",
            match path {
                Some(path) => format!(" · {}", path.display()),
                None => String::new(),
            }
        )),
    }
}
fn with_default_appearance(text: &str, snapshot: &SettingsSnapshot) -> String {
    let keys = [
        SettingKey::Theme,
        SettingKey::UiFont,
        SettingKey::ContentFont,
    ];
    let defaults: Vec<_> = keys
        .into_iter()
        .filter(|key| matches!(snapshot.item(*key), ItemState::Empty))
        .map(SettingKey::label)
        .collect();
    // Missing/location-error files can still have unsaved values in memory.
    // Describe the snapshot's empty appearance items, not just its file state.
    if defaults.is_empty() {
        text.into()
    } else if defaults.len() == keys.len() {
        format!("{text} · 기본값 사용")
    } else {
        format!("{text} · 기본값 사용({})", defaults.join(", "))
    }
}
pub(super) fn path_help(key: SettingKey) -> &'static str {
    match key {
        SettingKey::Hilbench => {
            "다음 연결부터 · 비었을 때: Local AppData/hilbench/bin/hilbench.exe · 연동 미검증 · 실행해 보지 않았다"
        }
        SettingKey::Claude | SettingKey::Copilot => {
            "다음에 띄우는 에이전트부터 · 진행 중인 대화는 그대로 · 비었을 때 사용 불가, PATH 탐색 없음 · 어댑터/CLI 의미 미정 · 실행해 보지 않았다"
        }
        SettingKey::CodexCli => {
            "다음에 띄우는 에이전트부터 · 진행 중인 대화는 그대로 · 비었을 때 Codex 사용 불가 · PATH/진입 파일 옆/어댑터 패키지/다른 에이전트 탐색 없음 · Codex를 띄울 때 CODEX_PATH로 넘김(연동 미검증) · 실행해 보지 않았다"
        }
        _ => {
            "다음에 띄우는 에이전트부터 · 진행 중인 대화는 그대로 · 비었을 때 Codex 사용 불가 · PATH/옆의 node 탐색 없음 · 실행해 보지 않았다"
        }
    }
}
impl Presentation {
    pub fn new(snapshot: &SettingsSnapshot) -> Self {
        let file = match &snapshot.file {
            SettingsFileState::Loading => Notice::info("읽는 중"),
            SettingsFileState::Missing => Notice::info("설정 파일 없음 · 읽기만으로 만들지 않음"),
            SettingsFileState::Ready => Notice::info("설정 파일 읽음"),
            SettingsFileState::Broken(problem) => Notice::error(format!(
                "깨진 설정 파일 · 변경 불가 · 기본값으로 그림: {problem}"
            )),
            SettingsFileState::Unavailable(problem) => Notice::error(format!(
                "설정 파일 사용 불가 · 변경 불가 · 기본값으로 그림: {problem}"
            )),
            SettingsFileState::LocationUnavailable(problem) => {
                Notice::error(format!("설정 파일 사용 불가(위치를 알 수 없음): {problem}"))
            }
        };
        let codex = match snapshot.codex_availability() {
            CodexAvailability::FilesPresent => {
                Notice::info("Codex 세 파일 있음 · 실행해 보지 않았다")
            }
            CodexAvailability::Unavailable { paths } => Notice::error(format!(
                "Codex 사용 불가 · {}",
                paths
                    .iter()
                    .map(|(key, state)| { format!("{}: {}", key.label(), path_notice(state).text) })
                    .collect::<Vec<_>>()
                    .join(" · ")
            )),
        };
        Self {
            editable: snapshot.editable(),
            path: match &snapshot.file_path {
                Ok(path) => path.display().to_string().into(),
                Err(problem) => format!("설정 파일 경로 사용 불가: {problem}").into(),
            },
            file,
            save: Notice::info(save_text(&snapshot.save)),
            items: std::array::from_fn(|i| item_notice(snapshot, SettingKey::ALL[i])),
            values: std::array::from_fn(|i| value_text(&snapshot.items[i])),
            paths: std::array::from_fn(|i| path_notice(&snapshot.paths[i])),
            codex,
        }
    }
    pub fn status(snapshot: &SettingsSnapshot) -> Notice {
        let presentation = Self::new(snapshot);
        let file = match &snapshot.file {
            SettingsFileState::Missing => Some(Notice::info(with_default_appearance(
                "설정 파일 없음",
                snapshot,
            ))),
            SettingsFileState::LocationUnavailable(_) => Some(Notice::error(
                with_default_appearance(&presentation.file.text, snapshot),
            )),
            SettingsFileState::Broken(_) | SettingsFileState::Unavailable(_) => {
                Some(presentation.file)
            }
            _ => None,
        };
        let mut issues = Vec::new();
        if matches!(
            snapshot.save,
            SaveState::NotSaved(_) | SaveState::ExternalChange | SaveState::ReloadDiscarded
        ) {
            issues.push(save_text(&snapshot.save));
        }
        for key in SettingKey::ALL {
            if matches!(snapshot.item(key), ItemState::Invalid { .. })
                || matches!(
                    snapshot.item_save[key.index()],
                    SaveState::NotSaved(_) | SaveState::ExternalChange
                )
            {
                issues.push(format!(
                    "{}: {}",
                    key.label(),
                    presentation.items[key.index()].text
                ));
            }
        }
        if let Some(mut file) = file {
            if issues.is_empty() {
                if matches!(snapshot.save, SaveState::Saving) {
                    file.text = format!("{} · {}", file.text, save_text(&snapshot.save)).into();
                }
                return file;
            }
            issues.insert(0, file.text.to_string());
        }
        if issues.is_empty() {
            Notice::info(if matches!(snapshot.file, SettingsFileState::Loading) {
                "설정 읽는 중".into()
            } else {
                format!("설정 · {}", save_text(&snapshot.save))
            })
        } else {
            Notice::error(issues.join(" · "))
        }
    }
}
