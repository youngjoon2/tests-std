//! The subviews of a document tab (contract 55; G plan 4.2, appendix V 1.1): other views of
//! the document of one tab, such as 원문 / 단계 / 다이어그램 of a test (`ux.md` 2.1), and the
//! record of the one the render drew.
//!
//! The shell knows a subview as an id the registrant chose, the one-line label of its button
//! in the tab's switch strip, and an opaque focusable view. It does not know what a subview
//! shows or which one is the text (G plan G-23). The rules are `hbs_shell.md` 55.4.

use crate::{OneLine, Rect, TabId};
use gpui::{AnyView, App, Entity, FocusHandle, Focusable, Render, SharedString};
use std::fmt;

/// The id of a subview, chosen by its registrant: not blank, and unique within its tab.
/// Opaque text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SubviewId(SharedString);

impl SubviewId {
    /// `None` when `text` is empty or only white space.
    pub fn new(text: impl Into<SharedString>) -> Option<SubviewId> {
        let text = text.into();
        if text.trim().is_empty() {
            None
        } else {
            Some(SubviewId(text))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SubviewId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One subview to put in a document tab with `DocumentTab::with_subviews`. It keeps the view
/// alive and takes its focus handle now, as `DocumentTab::new` does, so the shell can focus
/// the subview without reading it.
// Row a0 of contract 55 opens no tab with subviews (`Shell::open_tab` answers
// `NotInThisStage`, `hbs_shell.md` 55.9), so the id and the label are read by nobody yet.
#[expect(
    dead_code,
    reason = "contract 55 skeleton: package S3-GS draws the switch strip from these fields"
)]
pub struct Subview {
    pub(crate) id: SubviewId,
    pub(crate) label: OneLine,
    pub(crate) view: AnyView,
    pub(crate) focus: FocusHandle,
}

impl Subview {
    /// The subview `id` whose button in the switch strip says `label` and whose body is
    /// `view`. Building calls nothing.
    pub fn new<V: Render + Focusable>(
        id: SubviewId,
        label: OneLine,
        view: Entity<V>,
        cx: &App,
    ) -> Subview {
        Subview {
            id,
            label,
            focus: view.focus_handle(cx),
            view: view.into(),
        }
    }
}

/// What the render drew for the active document tab when it has subviews (contract 55): the
/// tab, its active subview, and where the subview's body and the tab's switch strip were
/// painted (`None` until they were).
#[derive(Clone, Debug, PartialEq)]
pub struct SubviewFrame {
    pub tab: TabId,
    pub subview: SubviewId,
    pub body: Option<Rect>,
    pub strip: Option<Rect>,
}
