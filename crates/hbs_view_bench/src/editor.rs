//! Schema-driven document controls. Each edit belongs to a published document revision.
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_schema::ValueType;
use hbs_station::{Station, StationEvent};
use hbs_ui::{
    Button, InputTextStyle, TextInput, TextInputEvent, UiAppearance, focus_handle,
    icons::Icon,
    tree::{Tree, TreeEvent, TreeFrame, TreeRow, TreeSource},
};
use hbs_workspace::{
    BenchFieldState, BenchForm, DocumentEvent, DocumentId, Documents, EditMerge, Registries,
    RegistryEvent, RegistryState,
};
use std::{rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug)]
pub enum BenchEditorEvent {
    OpenFile(DocumentId),
}
struct Fields {
    rows: Vec<TreeRow>,
}
impl TreeSource for Fields {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        self.rows.get(i).cloned()
    }
    fn parent(&self, _: usize) -> Option<usize> {
        None
    }
    fn position(&self, id: &str) -> Option<usize> {
        let i: usize = id.parse().ok()?;
        (i < self.len()).then_some(i)
    }
}
fn prepare(lang: hbs_ui::UiLanguage, form: &BenchForm) -> Fields {
    let mut rows: Vec<TreeRow> = form
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let origin = match &f.state {
                BenchFieldState::Written => hbs_schema::language::StatusWord::BenchFile
                    .label_with(lang.labels())
                    .into(),
                BenchFieldState::Default => lang.label("Driver default", "드라이버 기본값").into(),
                BenchFieldState::Missing => hbs_schema::language::StatusWord::Unset
                    .label_with(lang.labels())
                    .into(),
                BenchFieldState::Undeclared => hbs_schema::language::StatusWord::NoDeclaration
                    .label_with(lang.labels())
                    .into(),
                BenchFieldState::Invalid(reason) => {
                    hbs_ui::ui_format!(lang, "Unavailable ({reason})", "쓸 수 없음({reason})")
                }
            };
            let mut detail = match &f.value {
                Some(value) => format!("{value} · {origin}"),
                None => origin,
            };
            if let Some(word) = &f.word {
                detail.push_str(&format!(" · {word}"));
            }
            if let Some(range) = &f.range {
                detail.push_str(&format!(" · {range}"));
            }
            TreeRow {
                id: i.to_string().into(),
                depth: 0,
                label: format!("{} · {}", f.device.as_str(), f.key).into(),
                detail: Some(detail.into()),
                expanded: None,
                icon: Some(
                    if matches!(
                        f.state,
                        BenchFieldState::Invalid(_) | BenchFieldState::Undeclared
                    ) {
                        Icon::Warning
                    } else {
                        Icon::File
                    },
                ),
            }
        })
        .collect();
    for (device, driver) in &form.drivers {
        rows.push(TreeRow {
            id: rows.len().to_string().into(),
            depth: 0,
            label: hbs_ui::ui_format!(lang, "{} · Driver", "{} · 드라이버", device.as_str()).into(),
            detail: Some(driver.clone().into()),
            expanded: None,
            icon: Some(Icon::Info),
        });
    }
    Fields { rows }
}
#[derive(Clone)]
pub struct BenchEditorServices {
    pub documents: Entity<Documents>,
    pub registries: Entity<Registries>,
    pub station: Entity<Station>,
}

pub struct BenchEditor {
    documents: Entity<Documents>,
    id: DocumentId,
    registries: Entity<Registries>,
    station: Entity<Station>,
    look: Entity<UiAppearance>,
    tree: Entity<Tree>,
    input: Entity<TextInput>,
    focus: [FocusHandle; 4],
    form: Option<Arc<BenchForm>>,
    selected: Option<usize>,
    epoch: Rc<()>,
    message: Option<SharedString>,
    menu: Option<Entity<hbs_ui::menu::Menu>>,
    menu_tab: isize,
}
impl EventEmitter<BenchEditorEvent> for BenchEditor {}
impl Focusable for BenchEditor {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl BenchEditor {
    pub fn new(
        services: BenchEditorServices,
        id: DocumentId,
        look: Entity<UiAppearance>,
        tab: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        let BenchEditorServices {
            documents,
            registries,
            station,
        } = services;
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No settings", "설정 항목 없음"),
                look.clone(),
                tab,
                cx,
            )
        });
        let input =
            cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Content, tab + 1, window, cx));
        cx.subscribe_in(&tree, window, |this, _, e: &TreeEvent, w, cx| {
            if let TreeEvent::Activated { id } = e
                && let Ok(n) = id.parse()
            {
                this.select(n, w, cx)
            }
        })
        .detach();
        cx.subscribe(&input, |this, _, e: &TextInputEvent, cx| {
            if let TextInputEvent::Confirmed(value) = e {
                this.apply(value.to_string(), cx)
            }
        })
        .detach();
        cx.subscribe(&documents, move |this, _, e: &DocumentEvent, cx| match e {
            DocumentEvent::Saved { id: changed, .. }
            | DocumentEvent::Changed { id: changed, .. }
            | DocumentEvent::Closed { id: changed }
                if *changed == id =>
            {
                this.refresh(cx)
            }
            DocumentEvent::SaveFailed {
                id: changed, error, ..
            } if *changed == id => {
                let lang = crate::model_language(this.look.read(cx).snapshot().language);
                this.message =
                    Some(hbs_workspace::document_words::save_cause_text_in(lang, error).into());
                cx.notify();
            }
            _ => {}
        })
        .detach();
        cx.subscribe(&registries, |this, _, _: &RegistryEvent, cx| {
            this.refresh(cx)
        })
        .detach();
        cx.subscribe(&station, |_, _, e: &StationEvent, cx| {
            if matches!(e, StationEvent::Changed(_)) {
                cx.notify()
            }
        })
        .detach();
        let mut last = look.read(cx).snapshot().language;
        cx.observe(&look, move |editor, look, cx| {
            let lang = look.read(cx).snapshot().language;
            if lang != last {
                last = lang;
                editor.tree.update(cx, |t, cx| {
                    t.set_empty_label(lang.label("No settings", "설정 항목 없음"), cx)
                });
                // The form's words (the drivers' pack states, the reasons of invalid values,
                // its issues) are read in the window's language: read it again (FR-UXA-25).
                editor.refresh(cx);
            }
        })
        .detach();
        let mut editor = Self {
            documents,
            id,
            registries,
            station,
            look,
            tree,
            input,
            focus: std::array::from_fn(|i| focus_handle(tab + 2 + i as isize, cx)),
            form: None,
            selected: None,
            epoch: Rc::new(()),
            message: None,
            menu: None,
            menu_tab: tab + 6,
        };
        editor.refresh(cx);
        editor
    }
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.form = None;
        self.menu = None;
        self.tree.update(cx, |t, cx| {
            t.set_source(Rc::new(Fields { rows: Vec::new() }), cx)
        });
    }
    /// Reads the form again. The rows and the chosen field stay until the new form is read: a
    /// value written does not empty the list or drop the choice (FR-UXA-42).
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let epoch = Rc::new(());
        self.epoch = epoch.clone();
        let Some(doc) = self.documents.read(cx).snapshot(self.id) else {
            self.clear(cx);
            self.message = Some(lang.label("Document closed", "문서가 닫힘").into());
            cx.notify();
            return;
        };
        let state = self.registries.read(cx).state();
        let RegistryState::Ready(ready) = state.as_ref() else {
            self.clear(cx);
            // The words every settings view gives a registry not ready yet (FR-UXA-26).
            self.message = Some(
                lang.label(
                    "Unavailable (registry not ready)",
                    "쓸 수 없음(레지스트리 준비 중)",
                )
                .into(),
            );
            cx.notify();
            return;
        };
        let ready = ready.clone();
        let work = cx.background_spawn(async move {
            BenchForm::read(
                doc,
                &ready,
                lang.select(
                    hbs_workspace::Language::English,
                    hbs_workspace::Language::Korean,
                ),
            )
            .map(|form| {
                let rows = prepare(lang, &form);
                (form, rows)
            })
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                if !Rc::ptr_eq(&this.epoch, &epoch) {
                    return;
                }
                match result {
                    Ok((form, rows)) => {
                        this.message =
                            (!form.issues.is_empty()).then(|| form.issues.join("\n").into());
                        let form = Arc::new(form);
                        this.form = Some(form.clone());
                        this.tree
                            .update(cx, |t, cx| t.set_source(Rc::new(rows), cx));
                        // The chosen field stays chosen, its list of values made anew for this
                        // form.
                        match this.selected.filter(|&i| i < form.fields.len()) {
                            Some(index) => this.menu = this.menu_for(index, cx),
                            None => {
                                this.selected = None;
                                this.menu = None;
                            }
                        }
                    }
                    Err(e) => {
                        this.clear(cx);
                        this.message = Some(e.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn writable(&self, cx: &App) -> bool {
        self.station.read(cx).snapshot().bench.safety_editable()
    }
    fn current(&self, form: &BenchForm, cx: &App) -> bool {
        self.documents
            .read(cx)
            .snapshot(self.id)
            .is_some_and(|d| d.revision == form.document.revision)
            && matches!(self.registries.read(cx).state().as_ref(),RegistryState::Ready(r) if r.snapshot().generation==form.generation)
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    /// The chosen field (`None` while none is).
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    /// What the editor says now: a refusal, a reason or an issue of the read.
    pub fn message(&self) -> Option<&SharedString> {
        self.message.as_ref()
    }
    /// Chooses the field `index` (Enter or a double press on its row): its value goes into
    /// the input, or its words into a list, with the focus there; a row without a value of its
    /// own says so instead of doing nothing (FR-UXA-18, FR-UXA-42).
    pub fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let Some(form) = self.form.clone() else {
            return;
        };
        if !self.current(&form, cx) {
            return;
        }
        let Some(f) = form.fields.get(index) else {
            return;
        };
        self.selected = Some(index);
        if f.kind.is_none() {
            self.menu = None;
            self.message = Some(
                lang.label(
                    "Unavailable (this row holds no value to change)",
                    "쓸 수 없음(고칠 값이 없는 행)",
                )
                .into(),
            );
            cx.notify();
            return;
        }
        self.menu = self.menu_for(index, cx);
        let result = self.input.update(cx, |input, cx| {
            input.set_value(f.value.as_deref().unwrap_or(""), window, cx)
        });
        self.message = result.err().map(|e| {
            let e = e.message_in(lang);
            hbs_ui::ui_format!(lang, "Edit input · {e}", "편집 입력 · {e}").into()
        });
        if self.writable(cx) {
            match &self.menu {
                Some(menu) => window.focus(&menu.read(cx).focus_handle(), cx),
                None => window.focus(&self.input.focus_handle(cx), cx),
            }
        }
        cx.notify();
    }
    /// The list of the field `index`'s words (a boolean, an enumeration); `None` for a field
    /// typed in.
    fn menu_for(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<Entity<hbs_ui::menu::Menu>> {
        let lang = self.look.read(cx).snapshot().language;
        let form = self.form.clone()?;
        let f = form.fields.get(index)?;
        let choices: Vec<String> = match &f.kind {
            Some(ValueType::Bool) => vec!["true".into(), "false".into()],
            Some(ValueType::Enum(words)) => words.iter().map(|n| n.as_str().to_owned()).collect(),
            _ => vec![],
        };
        if choices.is_empty() {
            None
        } else {
            let entries = choices
                .iter()
                .cloned()
                .map(hbs_ui::menu::MenuEntry::new)
                .collect();
            let menu = cx.new(|cx| {
                hbs_ui::menu::Menu::new(
                    f.value
                        .clone()
                        .unwrap_or_else(|| lang.label("Select value", "값 선택").into()),
                    entries,
                    self.look.clone(),
                    self.menu_tab,
                    cx,
                )
            });
            let epoch = self.epoch.clone();
            cx.subscribe(&menu, move |this, _, e: &hbs_ui::menu::MenuSelected, cx| {
                if Rc::ptr_eq(&epoch, &this.epoch)
                    && this.selected == Some(index)
                    && let Some(choice) = choices.get(e.index)
                {
                    this.apply(choice.clone(), cx);
                }
            })
            .detach();
            Some(menu)
        }
    }
    pub fn apply(&mut self, value: String, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let Some((form, index)) = self.form.clone().zip(self.selected) else {
            return;
        };
        if !self.writable(cx) || !self.current(&form, cx) {
            self.message = Some(
                lang.label(
                    "Unavailable (safety fields are read-only or the document is stale)",
                    "쓸 수 없음(안전 항목 읽기 전용 또는 문서가 낡음)",
                )
                .into(),
            );
            cx.notify();
            return;
        }
        let source = form.clone();
        let work = cx.background_spawn(async move { source.edit(index, &value) });
        cx.spawn(async move |this, cx| {
            let patch = work.await;
            let _ = this.update(cx, |this, cx| {
                if !this.writable(cx) || !this.current(&form, cx) {
                    this.message = Some(
                        lang.label(
                            "Unavailable (the edited bench or document changed)",
                            "쓸 수 없음(편집 중 벤치 또는 문서가 바뀜)",
                        )
                        .into(),
                    );
                    cx.notify();
                    return;
                }
                let result = patch.and_then(|p| {
                    this.documents
                        .update(cx, |d, cx| {
                            d.edit(
                                this.id,
                                form.document.revision,
                                &[p],
                                EditMerge::NewStep,
                                cx,
                            )
                        })
                        .map(|_| ())
                        .map_err(|e| {
                            hbs_workspace::edit_failure_text_in(
                                &e,
                                lang.select(
                                    hbs_workspace::Language::English,
                                    hbs_workspace::Language::Korean,
                                ),
                            )
                            .to_owned()
                        })
                });
                this.message = result.err().map(Into::into);
                cx.notify();
            });
        })
        .detach();
    }
}
impl Render for BenchEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.look.read(cx).snapshot().language;
        let writable = self.writable(cx);
        let doc = self.documents.read(cx).snapshot(self.id);
        let mut controls = div().flex().flex_wrap();
        let reasons = hbs_workspace::document_words::form_reasons_in(
            crate::model_language(lang),
            writable,
            doc.as_deref(),
        );
        for (i, (id, label, reason)) in [
            ("bench-file", lang.label("Open file", "파일 열기"), None),
            ("bench-undo", lang.label("Undo", "되돌리기"), reasons[0]),
            ("bench-redo", lang.label("Redo", "다시 하기"), reasons[1]),
            ("bench-save", lang.label("Save", "저장"), reasons[2]),
        ]
        .into_iter()
        .enumerate()
        {
            let entity = cx.weak_entity();
            // A button that cannot act is drawn disabled with why; a press says it (FR-UXA-18).
            let unavailable = reason.map(|reason| {
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({reason})",
                    "쓸 수 없음({reason})"
                ))
            });
            controls = controls.child(
                Button::new(id, label, &self.focus[i], self.look.clone())
                    .unavailable(unavailable.clone())
                    .on_activate(move |_, cx| {
                        let unavailable = unavailable.clone();
                        let _ = entity.update(cx, |this, cx| {
                            if i == 0 {
                                cx.emit(BenchEditorEvent::OpenFile(this.id));
                                return;
                            }
                            if let Some(reason) = unavailable {
                                this.message = Some(reason);
                                cx.notify();
                                return;
                            }
                            if !this.writable(cx) {
                                return;
                            }
                            let result = this.documents.update(cx, |d, cx| match i {
                                1 => d.undo(this.id, cx).map(|_| ()).map_err(|e| {
                                    hbs_workspace::edit_failure_text_in(
                                        &e,
                                        lang.select(
                                            hbs_workspace::Language::English,
                                            hbs_workspace::Language::Korean,
                                        ),
                                    )
                                    .to_owned()
                                }),
                                2 => d.redo(this.id, cx).map(|_| ()).map_err(|e| {
                                    hbs_workspace::edit_failure_text_in(
                                        &e,
                                        lang.select(
                                            hbs_workspace::Language::English,
                                            hbs_workspace::Language::Korean,
                                        ),
                                    )
                                    .to_owned()
                                }),
                                _ => d.save(this.id, cx).map(|_| ()).map_err(|e| {
                                    hbs_workspace::document_words::save_cause_text_in(
                                        crate::model_language(lang),
                                        &e,
                                    )
                                }),
                            });
                            this.message = result.err().map(Into::into);
                            cx.notify();
                        });
                    }),
            );
        }
        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .child(controls)
            // As the DUT profile's view says it (FR-UXA-18).
            .when(!writable, |v| {
                v.child(lang.label("Safety fields are read-only", "안전 항목 읽기 전용"))
            })
            .children(self.message.clone())
            .child(div().flex_1().min_h_0().child(self.tree.clone()));
        if let Some(f) = self
            .form
            .as_ref()
            .and_then(|form| form.fields.get(self.selected?))
        {
            if writable && f.kind.is_some() {
                root = if let Some(menu) = &self.menu {
                    root.child(menu.clone())
                } else {
                    root.child(self.input.clone())
                };
            } else {
                root = root.child(lang.label("Read-only", "읽기 전용"));
            }
        }
        root
    }
}
