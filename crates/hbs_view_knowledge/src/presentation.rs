use gpui::SharedString;
use hbs_project::knowledge::{KnowledgeState, KnowledgeSupplySnapshot};
use hbs_ui::icons::Icon;

#[derive(Clone, Debug)]
pub struct KnowledgePresentation {
    pub icon: Icon,
    pub summary: SharedString,
    pub details: SharedString,
    pub reload_enabled: bool,
    pub reload_reason: SharedString,
}
impl KnowledgePresentation {
    pub(crate) fn new(snapshot: &KnowledgeSupplySnapshot) -> Self {
        let (icon, mut summary) = match &snapshot.state {
            KnowledgeState::Absent => (
                Icon::Minus,
                if snapshot.has_project {
                    "명령 지식 없음 (조회 전)"
                } else {
                    "명령 지식 없음 (프로젝트 없음)"
                }
                .to_owned(),
            ),
            KnowledgeState::Unavailable { reason, .. } => {
                (Icon::Warning, format!("명령 지식 사용 불가 ({reason})"))
            }
            KnowledgeState::Querying => (
                Icon::Info,
                if snapshot.loaded.is_some() {
                    "명령 지식 다시 불러오는 중"
                } else {
                    "명령 지식 조회 중"
                }
                .to_owned(),
            ),
            KnowledgeState::Loaded => (
                Icon::Info,
                match &snapshot.loaded {
                    Some(loaded) => format!(
                        "명령 지식 불러옴 (명령 {}개)",
                        loaded.catalog.commands().len()
                    ),
                    None => "명령 지식 없음 (불러온 스냅샷 없음)".into(),
                },
            ),
            KnowledgeState::Failed => (
                Icon::Error,
                format!(
                    "명령 지식 실패 ({})",
                    snapshot
                        .failure
                        .as_ref()
                        .map_or("조회 정보 없음", |f| f.query.label())
                ),
            ),
        };
        if let Some(loaded) = &snapshot.loaded {
            if let Some(scenario) = &loaded.surrogate {
                summary.push_str(&format!(" · 대역 {scenario}"));
            }
            if !loaded.contracts.is_empty() {
                summary.push_str(" · 연동 미검증");
            }
        }
        let mut details = summary.clone();
        if let KnowledgeState::Unavailable {
            path: Some(path), ..
        } = &snapshot.state
        {
            details.push_str(&format!("\n설정 경로: {}", path.display()));
        }
        if let Some(flight) = &snapshot.flight {
            // An absolute wall-clock observation, never a timeout or estimate.
            let time = match flight.started_at.duration_since(std::time::UNIX_EPOCH) {
                Ok(time) => format!("Unix UTC {}.{:03}초", time.as_secs(), time.subsec_millis()),
                Err(error) => format!("Unix UTC -{}초", error.duration().as_secs()),
            };
            details.push_str(&format!("\n조회 실행 파일: {}\n조회 시작 시각: {time}\n타임아웃 없음: 프로세스가 끝나지 않으면 조회 중으로 남습니다.", flight.source.executable.display()));
        }
        if let Some(queued) = &snapshot.queued {
            details.push_str(&format!(
                "\n앞 조회 종료 후 조회할 실행 파일: {}",
                queued.executable.display()
            ));
        }
        if let Some(loaded) = &snapshot.loaded {
            details.push_str(&format!(
                "\n불러온 실행 파일: {}\n기본 설치 위치: {}\n프로젝트: {}",
                loaded.source.executable.display(),
                if loaded.source.default_location {
                    "예"
                } else {
                    "아니오 (설정 경로)"
                },
                loaded.source.root.display()
            ));
        }
        if let Some(failure) = &snapshot.failure {
            details.push_str(&format!(
                "\n실패한 조회: {}\n실행 파일: {}\n원인: {}",
                failure.query.label(),
                failure.source.executable.display(),
                failure.description
            ));
        }
        // HC-158 and ADR 0013: these are not decoded from opaque wire values.
        details.push_str(&format!(
            "\nrunner 판: 제공 안 됨\ncatalog 판: 제공 안 됨\nKB 판: 제공 안 됨\n프로필: {}",
            snapshot.profile.description()
        ));
        let reason = if snapshot.flight.is_some() {
            Some("조회 중")
        } else if !snapshot.has_project {
            Some("프로젝트 없음")
        } else if let KnowledgeState::Unavailable { reason, .. } = &snapshot.state {
            Some(reason.as_str())
        } else {
            None
        };
        let reload_reason = reason.map_or_else(
            || "다시 불러오기".into(),
            |reason| format!("다시 불러오기 사용 불가 ({reason})").into(),
        );
        Self {
            icon,
            summary: summary.into(),
            details: details.into(),
            reload_enabled: reason.is_none(),
            reload_reason,
        }
    }
}
