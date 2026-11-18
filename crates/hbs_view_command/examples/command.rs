//! User-operated specimen. All bytes and paths below its exclusive directory are fake.
//! The developer builds this example but never launches its native window.
use gpui::{prelude::*, *};
use hbs_project::{
    knowledge::{
        CardFuture, CardQuery, KnowledgeBackend, KnowledgeQuery, KnowledgeSource, KnowledgeSupply,
        QueryFuture,
    },
    selection::SelectionTarget,
    settings::{SettingKey, SettingValue, SettingsCommand, SettingsLocations, SettingsService},
    workspace::Workspace,
};
use hbs_shell::{Panel, PreparedLayout, Region, Registry, Shell};
use hbs_ui::UiAppearance;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
#[path = "../fixtures/sample.rs"]
mod sample;

const TITLE: &str = "명령 설명 견본 · 가짜 자료 · 메뉴에서 행 선택";
struct FakeBackend {
    failed: AtomicBool,
}
impl KnowledgeBackend for FakeBackend {
    fn query(&self, _: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        Box::pin(async move {
            let bytes = match query {
                KnowledgeQuery::Capabilities => sample::CAPABILITIES,
                KnowledgeQuery::Catalog => sample::CATALOG,
                KnowledgeQuery::KbStatus => sample::STATUS,
            };
            query.decode(bytes.to_vec(), Vec::new(), Some(0))
        })
    }
    fn card(&self, _: KnowledgeSource, query: CardQuery) -> CardFuture {
        let first_failure =
            query.requested_id() == "cmd:FakeFailure" && !self.failed.swap(true, Ordering::SeqCst);
        Box::pin(async move {
            let bytes = match query.requested_id() {
                "cmd:FakeOffset" => sample::OFFSET.to_vec(),
                "cmd:FakePart" => sample::PART.to_vec(),
                "cmd:FakeFailure" if first_failure => sample::ERROR.to_vec(),
                "cmd:FakeLong" => sample::long_card(),
                _ => sample::COMPLETE.as_bytes().to_vec(),
            };
            query.decode(bytes, Vec::new(), Some(0))
        })
    }
}

fn sample_directory(executable: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let parent = executable.parent().ok_or("견본 실행 파일 폴더 없음")?;
    let parent = parent.join("t100-command-example");
    std::fs::create_dir_all(&parent)?;
    loop {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let root = parent.join(format!("{}-{stamp}", std::process::id()));
        match std::fs::create_dir(&root) {
            Ok(()) => {
                std::fs::write(
                    root.join("FAKE-only.exe"),
                    b"NOT EXECUTABLE; PATH OBSERVATION ONLY",
                )?;
                std::fs::write(root.join("FAKE.csv"), sample::CSV)?;
                return Ok(root);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    }
}

fn choose(workspace: &Entity<Workspace>, index: Option<usize>, cx: &mut App) {
    let work = workspace.read(cx);
    let (Some(project), Some(document)) = (work.project(), work.visible()) else {
        return;
    };
    let selection = project.read(cx).selection().clone();
    let snapshot = document.read(cx).snapshot().clone();
    if let Some(index) = index {
        if let Some(row) = snapshot.document.rows().get(index) {
            let target = SelectionTarget::Row(row.id);
            selection.update(cx, |s, cx| {
                s.select(snapshot.stamp, snapshot.document, target, cx)
            });
        }
    } else {
        selection.update(cx, |s, cx| s.clear(cx));
    }
}

fn main() {
    let root = match std::env::current_exe()
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
        .and_then(|path| sample_directory(&path))
    {
        Ok(root) => root,
        Err(error) => {
            eprintln!("가짜 자료 준비 실패: {error}");
            return;
        }
    };
    gpui_platform::application().run(move |cx| {
        hbs_shell::install_keymap(cx);
        if let Err(error) = hbs_ui::install_text_input_keymap(cx) {
            eprintln!("키 초기화 실패: {error}");
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let prepared = match PreparedLayout::for_app(None, cx) {
            Ok(prepared) => prepared,
            Err(error) => {
                eprintln!("창 배치 실패: {error:?}");
                cx.quit();
                return;
            }
        };
        let workspace = cx.new(|_| Workspace::default());
        let settings = cx.new(|cx| {
            SettingsService::new(
                SettingsLocations {
                    settings_directory: Ok(root.join("settings")),
                    local_app_data: Ok(root.join("local")),
                },
                cx,
            )
        });
        let supply = cx.new(|cx| {
            KnowledgeSupply::with_backend(
                settings.clone(),
                workspace.clone(),
                Arc::new(FakeBackend {
                    failed: AtomicBool::new(false),
                }),
                cx,
            )
        });
        let opened = workspace.clone();
        let reload = settings.read(cx).submit(SettingsCommand::Reload);
        let setup = cx.spawn(async move |cx| {
            if let Err(error) = reload.await {
                eprintln!("견본 설정 준비: {error:?}");
                return;
            }
            let path = root.join("FAKE-only.exe");
            let Some(path) = path.to_str() else {
                eprintln!("견본 경로가 UTF-8이 아님");
                return;
            };
            let set = cx.update(|cx| {
                settings.read(cx).submit(SettingsCommand::Set(
                    SettingKey::Hilbench,
                    Some(SettingValue::Path(path.into())),
                ))
            });
            if let Err(error) = set.await {
                eprintln!("견본 경로 설정: {error:?}");
                return;
            }
            let task = opened.update(cx, |w, cx| w.open_path(root.join("FAKE.csv"), cx));
            if let Err(error) = task.await {
                eprintln!("견본 CSV 열기: {error:?}");
                return;
            }
            cx.update(|cx| choose(&opened, Some(0), cx));
        });
        setup.detach();
        let options = prepared.window_options();
        if let Err(error) = cx.open_window(options, move |window, cx| {
            window.set_window_title(TITLE);
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut registry = Registry::default();
            for (index, label) in [
                "가짜 전체·다른 응답 id",
                "가짜 부분 next_offset",
                "가짜 부분 next_part",
                "가짜 실패·다시 시도",
                "가짜 긴 본문 1만 줄",
                "가짜 모호",
                "가짜 지식에 없음",
                "가짜 빈 명령",
            ]
            .into_iter()
            .enumerate()
            {
                let workspace = workspace.clone();
                if let Err(error) =
                    registry.add_menu(label, move |_, cx| choose(&workspace, Some(index), cx))
                {
                    eprintln!("견본 메뉴: {error}");
                }
            }
            let cleared = workspace.clone();
            if let Err(error) =
                registry.add_menu("선택 해제", move |_, cx| choose(&cleared, None, cx))
            {
                eprintln!("견본 메뉴: {error}");
            }
            let reloaded = supply.clone();
            if let Err(error) =
                registry.add_menu("가짜 지식 다시 불러오기", move |_, cx| {
                    if let Err(error) = reloaded.update(cx, |s, cx| s.reload(cx)) {
                        eprintln!("가짜 지식 재조회: {error}");
                    }
                })
            {
                eprintln!("견본 메뉴: {error}");
            }
            let panel_appearance = appearance.clone();
            if let Err(error) = registry.add_panel(Panel::new(
                "command",
                "명령 설명 · 가짜 자료",
                Region::Right,
                move |window, cx| {
                    hbs_view_command::create(workspace, supply, panel_appearance, window, cx)
                },
            )) {
                eprintln!("견본 패널: {error}");
            }
            cx.new(|cx| Shell::new(registry, appearance, prepared, window, cx))
        }) {
            eprintln!("견본 창: {error}");
            cx.quit();
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn fixture_retains_crlf_and_describes_fake_data() {
        assert!(super::sample::CSV.contains("\r\n"));
        assert!(super::TITLE.contains("가짜 자료"));
        assert!(super::sample::EMPTY.ends_with(b"[]}"));
    }
}
