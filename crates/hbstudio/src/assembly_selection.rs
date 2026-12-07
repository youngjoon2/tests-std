//! Changes of DUT or bench are human decisions, separate from the engine's open connection.
use super::{Assembly, finder::FinderKind};
use crate::NoticeLevel;
use gpui::{App, Context, SharedString};
use hbs_shell::ContextChoice;
use hbs_ui::modal::ModalSpec;
use hbs_workspace::{NavTarget, Target};
use std::{path::Path, sync::Arc};

pub(super) struct WiringChange {
    kind: ContextChoice,
    path: Arc<Path>,
    /// The DUT profile chosen with the bench file in the same change (package UXR-W3H: the
    /// setup wizard's [Choose as bench] chooses both under one confirmation).
    dut: Option<Arc<Path>>,
    generation: u64,
    session: Option<u64>,
    revision: Option<u64>,
}
/// Why the DUT profile, the bench file and the target cannot be chosen now, in both
/// languages; `None` while they can. The status bar's buttons and the palette's commands give
/// the same reason (FR-GAP-17).
pub(super) fn choice_reason(models: &super::Models, cx: &App) -> Option<hbs_ui::UiPhrase> {
    let station = models.station.read(cx).snapshot();
    if models
        .runs
        .read(cx)
        .snapshot()
        .current
        .as_ref()
        .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
    {
        Some(hbs_ui::UiPhrase::new("running", "실행 중"))
    } else if station.bench.stale {
        Some(hbs_ui::UiPhrase::new(
            "the current bench state is unknown",
            "현재 벤치 상태를 확인할 수 없음",
        ))
    } else if station.bench.pending.is_some() {
        Some(hbs_ui::UiPhrase::new(
            "waiting for a bench reply",
            "벤치 요청의 응답을 기다리는 중",
        ))
    } else {
        None
    }
}

impl Assembly {
    fn choice_unavailable(&self, cx: &App) -> Option<&'static str> {
        let lang = self.parts.look().language;
        choice_reason(&self.models, cx).map(|reason| reason.text(lang))
    }
    pub(super) fn refresh_choices(&mut self, cx: &mut Context<Self>) {
        self.refresh_bench_pages(cx);
        let lang = self.parts.look().language;
        let context = self.models.context.read(cx).snapshot();
        let file = |title: &str, path: Option<&Path>| -> SharedString {
            format!(
                "{title} · {}",
                path.and_then(Path::file_name)
                    .map(|s| s.to_string_lossy())
                    .as_deref()
                    .unwrap_or(lang.label("Not selected", "선택 안 됨"))
            )
            .into()
        };
        let target = match context.target {
            None => lang.label("Target · Not selected", "대상 · 선택 안 됨"),
            Some(Target::Bench) => lang.label("Target · Bench", "대상 · 벤치"),
            Some(Target::Simulation) => lang.label("Target · Simulation", "대상 · 시뮬레이션"),
        };
        let labels = [
            file("DUT", context.dut.as_deref()),
            file(lang.label("Bench", "벤치"), context.bench.as_deref()),
            target.into(),
        ];
        let unavailable = self.choice_unavailable(cx);
        let reason = unavailable.map(|reason| {
            hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})").into()
        });
        self.in_main_window(cx, |shell, _, cx| {
            shell.update(cx, |s, cx| s.set_context_choices(labels, reason, cx))
        });
    }
    pub(super) fn pick_context(&mut self, pick: ContextChoice, cx: &mut Context<Self>) {
        if self.choice_unavailable(cx).is_some() {
            return;
        }
        match pick {
            ContextChoice::Dut => self.show_finder(FinderKind::Dut, cx),
            ContextChoice::Bench => self.show_finder(FinderKind::Bench, cx),
            ContextChoice::Target => {
                self.choice_prompt(
                    "hbstudio.choose-target",
                    ["Choose target", "대상 고르기"],
                    [
                        "Choose the target for the next run.",
                        "다음 실행 대상을 고르세요.",
                    ],
                    &[
                        ["Cancel", "취소"],
                        ["Simulation", "시뮬레이션"],
                        ["Bench", "벤치"],
                    ],
                    cx,
                );
            }
        }
    }
    fn choice_prompt(
        &mut self,
        id: &'static str,
        title: [&'static str; 2],
        body: [&'static str; 2],
        choices: &[[&'static str; 2]],
        cx: &mut Context<Self>,
    ) -> bool {
        // A refusal in both languages: the notice follows a language change (review I9).
        let both = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];
        let result = ModalSpec::bilingual(
            title.map(Into::into),
            body.map(Into::into),
            None,
            choices.iter().map(|v| v.map(Into::into)).collect(),
            0,
            0,
        )
        .map_err(|e| both.map(|lang| e.text_in(lang).to_owned()))
        .and_then(|spec| {
            self.in_main_window(cx, |shell, w, cx| {
                shell.update(cx, |s, cx| s.open_prompt(id, spec, w, cx))
            })
            .ok_or_else(|| both.map(|lang| lang.label("No window", "창 없음").to_owned()))?
            .map_err(|e| both.map(|lang| e.text_in(lang)))
        });
        if let Err([english, korean]) = result {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| lang.select(&english, &korean).clone(),
                cx,
            );
            false
        } else {
            true
        }
    }
    pub(super) fn change_wiring(
        &mut self,
        kind: ContextChoice,
        path: Arc<Path>,
        cx: &mut Context<Self>,
    ) {
        if self.choice_unavailable(cx).is_some() {
            // In both languages, so the notice follows the window's (FR-UXA-25).
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Wiring cannot change in the current state",
                        "현재 상태에서 배선을 바꿀 수 없음",
                    )
                },
                cx,
            );
            return;
        }
        let context = self.models.context.read(cx).snapshot();
        let b = &self.models.station.read(cx).snapshot().bench;
        let change = WiringChange {
            kind,
            path,
            dut: None,
            generation: context.generation,
            session: b.connection,
            revision: b.observation.as_ref().and_then(|r| r.revision),
        };
        let old = match kind {
            ContextChoice::Dut => &context.dut,
            ContextChoice::Bench => &context.bench,
            ContextChoice::Target => return,
        };
        if old.as_ref() == Some(&change.path) || b.outgoing_wiring_confirmed() {
            self.apply_wiring(change, cx);
            return;
        }
        if self.choice_prompt(
            "hbstudio.leave-wiring",
            ["Change wiring","배선 변경"],
            ["Some channels on the outgoing wiring are not confirmed safe. Their devices remain connected.","나가는 배선의 모든 채널을 안전 확인하지 못했다. 해당 장비는 현재 연결에 남는다."],
            &[["Cancel","취소"],["Leave on","켜진 채 둠"]],
            cx,
        ) {
            self.bench.change = Some(change);
        }
    }
    /// The DUT profile `dut` and the bench file `bench` chosen together (package UXR-W3H, the
    /// setup wizard's [Choose as bench]): one change under the one confirmation of a wiring
    /// change, as the status bar's choice of the bench file; both are chosen or neither.
    /// `true` when the change was made or its question is open.
    pub(super) fn change_dut_and_bench(
        &mut self,
        dut: Arc<Path>,
        bench: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.choice_unavailable(cx).is_some() {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Wiring cannot change in the current state",
                        "현재 상태에서 배선을 바꿀 수 없음",
                    )
                },
                cx,
            );
            return false;
        }
        let context = self.models.context.read(cx).snapshot();
        let b = &self.models.station.read(cx).snapshot().bench;
        let change = WiringChange {
            kind: ContextChoice::Bench,
            path: bench,
            dut: Some(dut),
            generation: context.generation,
            session: b.connection,
            revision: b.observation.as_ref().and_then(|r| r.revision),
        };
        let same = context.bench.as_ref() == Some(&change.path) && context.dut == change.dut;
        if same || b.outgoing_wiring_confirmed() {
            self.apply_wiring(change, cx);
            return true;
        }
        if self.choice_prompt(
            "hbstudio.leave-wiring",
            ["Change wiring","배선 변경"],
            ["Some channels on the outgoing wiring are not confirmed safe. Their devices remain connected.","나가는 배선의 모든 채널을 안전 확인하지 못했다. 해당 장비는 현재 연결에 남는다."],
            &[["Cancel","취소"],["Leave on","켜진 채 둠"]],
            cx,
        ) {
            self.bench.change = Some(change);
            return true;
        }
        false
    }
    /// Whether a wiring change waits for its question's answer.
    pub(super) fn bench_change_waits(&self) -> bool {
        self.bench.change.is_some()
    }
    fn apply_wiring(&mut self, change: WiringChange, cx: &mut Context<Self>) {
        let context = self.models.context.read(cx).snapshot();
        let b = &self.models.station.read(cx).snapshot().bench;
        if self.choice_unavailable(cx).is_some()
            || context.generation != change.generation
            || change.session != b.connection
            || change.revision != b.observation.as_ref().and_then(|r| r.revision)
        {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Wiring change confirmation is stale",
                        "배선 변경 확인이 낡음",
                    )
                },
                cx,
            );
            return;
        }
        let (dut, bench, target) = match change.kind {
            ContextChoice::Dut => (
                Some(change.path.clone()),
                context.bench.clone(),
                context.target.or(Some(Target::Simulation)),
            ),
            ContextChoice::Bench => (
                change.dut.clone().or_else(|| context.dut.clone()),
                Some(change.path.clone()),
                Some(Target::Bench),
            ),
            ContextChoice::Target => return,
        };
        self.models
            .context
            .update(cx, |s, cx| s.set(dut, bench, target, cx));
        if change.kind == ContextChoice::Bench {
            self.open_document(&change.path, NavTarget::Start, cx);
        }
    }
    /// The target the person's prompt (or the AI operation `choose_target`) chose for the next
    /// run, with the DUT profile and the bench file kept.
    pub(super) fn choose_target(&mut self, next: Target, cx: &mut Context<Self>) {
        let context = self.models.context.read(cx).snapshot();
        self.models.context.update(cx, |s, cx| {
            s.set(context.dut.clone(), context.bench.clone(), Some(next), cx)
        });
    }
    pub(super) fn selection_answer(
        &mut self,
        id: &str,
        choice: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            "hbstudio.leave-wiring" => {
                if let Some(change) = self.bench.change.take()
                    && choice == 1
                {
                    self.apply_wiring(change, cx);
                }
            }
            "hbstudio.choose-target" => {
                if self.choice_unavailable(cx).is_some() {
                    return true;
                }
                let next = match choice {
                    1 => Target::Simulation,
                    2 => Target::Bench,
                    _ => return true,
                };
                if next == Target::Simulation
                    && self
                        .models
                        .station
                        .read(cx)
                        .snapshot()
                        .bench
                        .connection
                        .is_some()
                {
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            lang.label(
                                "Close the bench connection before simulation",
                                "시뮬레이션 전에 벤치 연결을 닫아야 함",
                            )
                        },
                        cx,
                    );
                    return true;
                }
                self.choose_target(next, cx);
            }
            _ => return false,
        }
        true
    }
}
