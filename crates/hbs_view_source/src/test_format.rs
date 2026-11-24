//! Read-only test source and converted documents. No editor or save command
//! is installed on this view.
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, Render, SharedString,
    Subscription, Task, Window,
};
use gpui::{div, prelude::*};
use hbs_ui::{
    UiAppearance,
    tree::{Tree, TreeRow, TreeSource},
};
use hbs_workspace::{
    DocumentEvent, DocumentId, Documents, Registries, RegistryEvent, RegistryState,
    scenario_file::{Format, convert},
};
use std::{rc::Rc, sync::Arc};

struct Lines {
    rows: Vec<SharedString>,
    numbered: bool,
}
impl TreeSource for Lines {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        let text = self.rows.get(i)?.clone();
        let num: SharedString = (i + 1).to_string().into();
        Some(TreeRow {
            id: num.clone(),
            depth: 0,
            label: if self.numbered { num } else { text.clone() },
            detail: self.numbered.then_some(text),
            icon: None,
            expanded: None,
        })
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i = id.parse::<usize>().ok()?.checked_sub(1)?;
        (i < self.len()).then_some(i)
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
}
pub struct TestFormatView {
    tree: Entity<Tree>,
    documents: Entity<Documents>,
    registries: Option<Entity<Registries>>,
    appearance: Entity<UiAppearance>,
    id: DocumentId,
    source: Format,
    raw: bool,
    pending: bool,
    task: Option<Task<()>>,
    _watch: Vec<Subscription>,
}
impl TestFormatView {
    pub fn new(
        id: DocumentId,
        source: Format,
        raw: bool,
        documents: Entity<Documents>,
        registries: Option<Entity<Registries>>,
        appearance: Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = appearance.read(cx).snapshot().language;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("Empty document", "빈 문서"),
                appearance.clone(),
                0,
                cx,
            )
        });
        let mut watch = vec![
            cx.subscribe(&documents, move |s: &mut Self, _, e: &DocumentEvent, cx| {
                if matches!(e,DocumentEvent::Changed{id:d,..} if *d==id) {
                    s.invalidate(cx)
                }
            }),
            cx.observe(&appearance, |s, _, cx| s.invalidate(cx)),
        ];
        if let Some(r) = &registries {
            watch.push(cx.subscribe(r, |s, _, _: &RegistryEvent, cx| s.invalidate(cx)))
        }
        let mut s = Self {
            tree,
            documents,
            registries,
            appearance,
            id,
            source,
            raw,
            pending: true,
            task: None,
            _watch: watch,
        };
        s.invalidate(cx);
        s
    }
    #[cfg(feature = "fixtures")]
    pub fn painted_lines(&self, cx: &App) -> Vec<hbs_ui::tree::TreeRowFrame> {
        self.tree.read(cx).frame().rows
    }
    fn invalidate(&mut self, cx: &mut Context<Self>) {
        self.task.take();
        self.pending = true;
        let lang = self.appearance.read(cx).snapshot().language;
        self.tree.update(cx, |t, cx| {
            t.set_empty_label(lang.label("Empty document", "빈 문서"), cx);
            t.set_source(
                Rc::new(Lines {
                    rows: vec![lang.label("Loading", "읽는 중").into()],
                    numbered: false,
                }),
                cx,
            )
        });
        cx.notify();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let Some(doc) = self.documents.read(cx).snapshot(self.id) else {
            return;
        };
        let ready = self
            .registries
            .as_ref()
            .and_then(|r| match &*r.read(cx).state() {
                RegistryState::Ready(r) => Some(r.snapshot().clone()),
                _ => None,
            });
        let raw = self.raw;
        let source = self.source;
        let work = cx.background_spawn(async move {
            let text = if raw {
                std::borrow::Cow::Borrowed(doc.text.as_str())
            } else if let Some(r) = ready {
                match convert(&doc.text, source, &r.registry) {
                    Ok(s) => std::borrow::Cow::Owned(s),
                    Err(err) => {
                        return Lines {
                            numbered: false,
                            rows: err
                                .iter()
                                .map(|e| e.label(super::model_language(lang)).into())
                                .collect::<Vec<SharedString>>(),
                        };
                    }
                }
            } else {
                return Lines {
                    numbered: false,
                    rows: vec![
                        lang.label(
                            "Unavailable (registry not ready)",
                            "쓸 수 없음(레지스트리 준비 중)",
                        )
                        .into(),
                    ],
                };
            };
            let rows = text
                .split_inclusive('\n')
                .map(|line| {
                    let (content, ending) = if let Some(s) = line.strip_suffix("\r\n") {
                        (s, "CRLF")
                    } else if let Some(s) = line.strip_suffix('\n') {
                        (s, "LF")
                    } else {
                        (line, "")
                    };
                    if raw && !ending.is_empty() {
                        SharedString::from(format!("{content}  ⟨{ending}⟩"))
                    } else {
                        SharedString::from(Arc::<str>::from(content))
                    }
                })
                .collect();
            Lines {
                rows,
                numbered: true,
            }
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let lines = work.await;
            let _ = this.update(cx, |s, cx| {
                s.tree.update(cx, |t, cx| t.set_source(Rc::new(lines), cx));
                cx.notify();
            });
        }));
    }
}
impl Focusable for TestFormatView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl Render for TestFormatView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Hidden formats do not parse on every keystroke. A visible frame requests
        // the current snapshot after layout; the conversion runs on the background executor.
        if std::mem::take(&mut self.pending) {
            let weak = cx.weak_entity();
            cx.defer(move |cx| {
                let _ = weak.update(cx, |view, cx| view.refresh(cx));
            });
        }
        let lang = self.appearance.read(cx).snapshot().language;
        let badge = lang.label("Read-only", "읽기 전용");
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(move || format!("format-badge-{badge}"))
                    .child(badge),
            )
            .child(div().flex_1().min_h_0().child(self.tree.clone()))
    }
}
