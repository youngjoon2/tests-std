//! Package UXR-W3O (contract change UXR-C4, ADR 0072 decision 4, `ux.md` 2.4): the pack
//! manager's part of the assembly that the packages before it do not have.
//!
//! - `팩: 고른 팩의 적합성 시험` shows the pack manager and asks the chosen pack's conformance
//!   test as its button does. It allows nothing, opens no device and has no AI operation.
//! - The pack manager learns whether a run is in progress (a conformance test is off then).
//! - The focus goes to the id field of an allow that inspected first only while the pack manager
//!   is what the center shows: a field that is not drawn takes no focus.
use super::Assembly;
use super::register::{Fixed, WindowParts};
use gpui::{App, Context};
use hbs_shell::{Availability, OneLine, Region};
use hbs_ui::UiPhrase;

/// `팩: 고른 팩의 적합성 시험`.
pub(super) const TEST: &str = "hbstudio.packs.test";
/// The commands of this file, registered after those of package UXR-W3I.
pub(super) const COMMANDS: [(&str, UiPhrase); 1] = [(
    TEST,
    UiPhrase::new(
        "Packs: Conformance test of the chosen pack",
        "팩: 고른 팩의 적합성 시험",
    ),
)];

/// Whether a command of this file can run now, with the pack manager's reason; `None` for
/// another id.
pub(super) fn availability(
    id: &str,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    if id != TEST {
        return None;
    }
    let packs = parts.packs.borrow();
    let Some(panel) = packs.as_ref() else {
        return Some(Availability::Unavailable(fixed.no_packs.clone()));
    };
    Some(match panel.read(cx).conformance_reason(cx) {
        None => Availability::Available,
        Some(why) => Availability::Unavailable(
            OneLine::bilingual_shared(why.english.into(), why.korean.into())
                .unwrap_or_else(|| fixed.pending.clone()),
        ),
    })
}

impl Assembly {
    /// Runs a command of this file; `false` for another id.
    pub(super) fn w3o_command(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if id != TEST {
            return false;
        }
        // The command runs inside the main window's update: the panel is shown right after it.
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| {
                this.show_packs(cx);
                if let Some(panel) = this.packs_panel() {
                    panel.update(cx, |p, cx| p.test_chosen(cx));
                }
            });
        })
        .detach();
        true
    }

    /// The pack manager learns whether a run is in progress.
    pub(super) fn packs_run(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.packs_panel() else {
            return;
        };
        let active = self
            .models
            .runs
            .read(cx)
            .snapshot()
            .current
            .as_ref()
            .is_some_and(|run| run.phase != hbs_runs::Phase::Ended);
        panel.update(cx, |p, cx| p.set_run_active(active, cx));
    }

    /// Whether the pack manager is what the center shows, with no window over it.
    pub(super) fn packs_shown(&self, cx: &App) -> bool {
        let Some(shell) = &self.shell else {
            return false;
        };
        let shell = shell.read(cx);
        let center = &shell.state().regions[Region::Center.index()];
        shell.overlay().is_none()
            && shell.active_tab().is_none()
            && center.active_panel.as_deref() == Some(super::stage5::PACKS)
    }
}
