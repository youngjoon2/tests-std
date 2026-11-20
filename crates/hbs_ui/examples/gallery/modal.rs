//! Gallery page `확인 창` (S1-CG plan 1.4): a button that opens a `Modal`; the chosen
//! answer as text.
//!
//! The entry interface is fixed by contract 46: `TITLE`, and `build`, which `main.rs`
//! calls once when the gallery is created. The page may use the hundred tab indices that
//! start at `tab_base`. The event tests of this page belong in a `#[cfg(test)]` module of
//! this file; `main.rs` draws every page at three font sizes in both themes.

use gpui::{AnyView, App, Context, Entity, SharedString, Window, div, prelude::*};
use hbs_ui::{
    UiAppearance,
    modal::{Modal, ModalSpec},
};

pub(crate) const TITLE: &str = "확인 창";

// Contract 46 skeleton: the page shows the box, which draws the text of
// `ModalError::NotInThisStage` until package S1-G1b fills the box and this page (the
// button that opens it in the overlay layer, the chosen answer). The stage-end check finds
// the marker in this comment while the skeleton is left.
pub(crate) fn build(
    appearance: Entity<UiAppearance>,
    _tab_base: isize,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let spec = ModalSpec::new(
        "견본 확인".into(),
        "견본 질문입니다. 어느 답을 고를까요?".into(),
        Some("이 창은 견본이며 아무것도 바꾸지 않습니다.".into()),
        vec!["첫째".into(), "둘째".into(), "취소".into()],
        2,
        2,
    );
    match spec {
        Ok(spec) => cx.new(|cx| Modal::new(spec, appearance, window, cx)).into(),
        Err(error) => cx.new(|_| Refused(error.to_string().into())).into(),
    }
}

/// The page when the content is refused: the reason.
struct Refused(SharedString);

impl Render for Refused {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0.clone())
    }
}
