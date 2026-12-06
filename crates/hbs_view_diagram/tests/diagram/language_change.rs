//! Review I9 (ACC-7.25): what the diagram said at an event follows the window's language.
use super::frame;
use crate::support::Harness;
use gpui::{Entity, TestAppContext};
use hbs_ui::UiAppearance;
use hbs_view_diagram::{DiagramServices, DiagramView, create_diagram};
use hbs_workspace::DerivedState;
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// The document of the diagram closes: the state and the message line say so, and after the
/// window's language changes they say it in the new language. Catches the language observer
/// asking for the analysis again, which turns the closed document into `Searching`, and the
/// closed words kept in the language of the moment the document closed.
#[gpui::test]
fn a_closed_document_is_said_closed_again_in_the_new_language(cx: &mut TestAppContext) {
    let look: Rc<RefCell<Option<Entity<UiAppearance>>>> = Rc::default();
    let kept = look.clone();
    let mut h: Harness<DiagramView> =
        Harness::open(cx, &["tests/suite.hbt"], move |id, s, a, w, c| {
            *kept.borrow_mut() = Some(a.clone());
            create_diagram(
                id,
                DiagramServices::new(s.documents, s.navigator, s.analysis),
                a,
                0,
                w,
                c,
            )
        });
    let Some(look) = look.borrow_mut().take() else {
        panic!("the diagram was made with a look");
    };
    let id = h.ids[0];
    let documents = h.services.documents.clone();
    h.cx.update(|_, cx| documents.update(cx, |d, cx| d.close(id, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    h.draw();
    let closed = frame(&mut h);
    assert_eq!(closed.message.as_deref(), Some("쓸 수 없음(문서가 닫힘)"));
    assert_eq!(
        closed.state,
        DerivedState::Unavailable(Arc::from("문서가 닫힘"))
    );
    h.cx.update(|_, cx| look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::English, cx)));
    h.draw();
    let english = frame(&mut h);
    assert_eq!(
        english.message.as_deref(),
        Some("Unavailable (document closed)")
    );
    assert_eq!(
        english.state,
        DerivedState::Unavailable(Arc::from("Document closed"))
    );
}
