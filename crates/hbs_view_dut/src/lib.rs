//! DUT profile form. Each displayed edit belongs to one document and registry revision.
mod comparison;
mod fields;
mod new_project;
use comparison::Comparison;
use fields::FieldKind;
pub use fields::{ProfileField, ProfileFields};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_schema::{Name, Quantity, TypeName, language::LocalizedText};
use hbs_station::{Station, StationEvent};
use hbs_text::{ByteRange, Patch};
use hbs_ui::{
    Button, InputTextStyle, TextInput, TextInputEvent, UiAppearance, focus_handle,
    list::VirtualList,
    tree::{TreeFrame, TreeRowFrame, TreeSource},
};
use hbs_workspace::{
    DocumentEvent, DocumentId, Documents, DutDocumentReader, EditMerge, Registries, RegistryEvent,
    RegistryReady, RegistryState,
};
pub use new_project::{
    NewProjectAct, NewProjectEvent, NewProjectField, NewProjectOffer, NewProjectStep,
    NewProjectWizard,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

#[derive(Clone)]
pub struct DutServices {
    pub documents: Entity<Documents>,
    pub registries: Entity<Registries>,
    pub station: Entity<Station>,
}
#[derive(Clone, Copy, Debug)]
pub enum DutEvent {
    OpenFile(DocumentId),
}
pub struct DutView {
    docked_toolbar: bool,
    services: DutServices,
    id: DocumentId,
    look: Entity<UiAppearance>,
    focus: [FocusHandle; 4],
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Comparison>>,
    revision: u64,
    input: Entity<TextInput>,
    fields: Option<ProfileFields>,
    registry: Option<RegistryReady>,
    selected: Option<usize>,
    epoch: Rc<()>,
    /// What the view says after an event (a refusal, a reason, why an edit or a save failed),
    /// kept in both languages and drawn in the window's language of the moment (review I9,
    /// ACC-7.25). A read of the fields after a change of the document or the registry clears it;
    /// the read again after a change of language or size keeps it.
    message: Option<LocalizedText>,
    /// What the last read of the fields says (the document closed, the registry not ready, why
    /// it could not be read, the saved comparison unavailable), in the language of that read: a
    /// change of language reads again. Shown while no event's message is.
    read_message: Option<SharedString>,
    /// The widest key of the rows shown, measured with them: the key column is at least the
    /// mock's 130 DIP and as wide as that key, within 45% of the row (package FU3-UI: a long
    /// key such as `role.probe.flash_region` was cut while the value column stayed empty).
    key_width: Rc<std::cell::Cell<gpui::Pixels>>,
}
impl EventEmitter<DutEvent> for DutView {}
impl Focusable for DutView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl DutView {
    pub fn new(
        services: DutServices,
        id: DocumentId,
        look: Entity<UiAppearance>,
        tab: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = look.read(cx).snapshot().language;
        let rows = Rc::new(RefCell::new(Comparison::empty()));
        let key_width = Rc::new(std::cell::Cell::new(gpui::px(0.)));
        let key_column = key_width.clone();
        let cells = rows.clone();
        let copies = rows.clone();
        let appearance = look.clone();
        let view = cx.weak_entity();
        let list = cx.new(|cx| {
            let mut list = VirtualList::new(
                0,
                lang.label("No profile fields", "프로필 항목 없음"),
                look.clone(),
                tab,
                move |index, style, _, _| {
                    let Some(field) = cells.borrow().row(index) else {
                        return div().into_any_element();
                    };
                    let edit = view.clone();
                    div()
                        .id(("profile-field", index))
                        .size_full()
                        .flex()
                        .items_center()
                        .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                        .px(style.section_text_inset())
                        .border_b_1()
                        .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
                        .on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
                            if event.click_count == 2 {
                                let _ = edit.update(cx, |v, cx| v.select(index, window, cx));
                                cx.stop_propagation();
                            }
                        })
                        .child(
                            div()
                                .debug_selector(move || format!("profile-key-{index}"))
                                .flex_none()
                                .w(key_column
                                    .get()
                                    .max(style.metrics.key_width(hbs_ui::metrics::KeyWidth::Wide)))
                                .max_w(gpui::relative(0.45))
                                .min_w_0()
                                .child(
                                    hbs_ui::TruncatedLabel::new(
                                        ("profile-key", index),
                                        field.label,
                                        appearance.clone(),
                                    )
                                    .color(hbs_ui::theme::Token::TextMuted),
                                ),
                        )
                        .children(field.detail.map(|value| {
                            hbs_ui::TruncatedLabel::new(
                                ("profile-value", index),
                                value,
                                appearance.clone(),
                            )
                            .content_style(true)
                        }))
                        .into_any_element()
                },
                cx,
            );
            list.set_scrollbar(true, cx);
            list.set_copy_text(move |index, _| {
                let field = copies.borrow().row(index)?;
                Some(match field.detail {
                    Some(value) => format!("{} · {value}", field.label).into(),
                    None => field.label,
                })
            });
            list
        });
        let input =
            cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, tab + 1, window, cx));
        cx.subscribe(&input, |this, _, e: &TextInputEvent, cx| {
            if let TextInputEvent::Confirmed(value) = e {
                this.apply(value.as_str(), cx);
            }
        })
        .detach();
        cx.subscribe(&services.registries, |this, _, _: &RegistryEvent, cx| {
            this.refresh(cx)
        })
        .detach();
        cx.subscribe(&services.station, |_, _, event: &StationEvent, cx| {
            if matches!(event, StationEvent::Changed(_)) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(
            &services.documents,
            move |this, _, e: &DocumentEvent, cx| match e {
                DocumentEvent::Saved { .. } | DocumentEvent::Reloaded { .. } => this.refresh(cx),
                // An edit keeps the chosen field: the user goes on from it (FR-UXA-42).
                DocumentEvent::Changed { id: changed, .. } if *changed == id => {
                    this.refresh_rows(true, cx)
                }
                DocumentEvent::Closed { id: changed } if *changed == id => this.refresh(cx),
                DocumentEvent::SaveFailed {
                    id: changed, error, ..
                } if *changed == id => {
                    let error = error.clone();
                    this.message = Some(said(|lang| {
                        hbs_workspace::document_words::save_cause_system_text_in(
                            model_language(lang),
                            &error,
                        )
                    }));
                    cx.notify();
                }
                _ => (),
            },
        )
        .detach();
        let mut last = (lang, look.read(cx).snapshot().metrics);
        cx.observe(&look, move |view, look, cx| {
            let style = look.read(cx).snapshot();
            let language = style.language;
            if (language, style.metrics) != last {
                last = (language, style.metrics);
                view.list.update(cx, |tree, cx| {
                    tree.set_empty_label(
                        language.label("No profile fields", "프로필 항목 없음"),
                        cx,
                    )
                });
                // What an event said stays, drawn in the new language (review I9).
                view.read_rows(true, cx);
            }
        })
        .detach();
        let mut view = Self {
            services,
            id,
            look,
            focus: std::array::from_fn(|i| focus_handle(tab + 2 + i as isize, cx)),
            list,
            rows,
            revision: 0,
            input,
            fields: None,
            registry: None,
            selected: None,
            docked_toolbar: false,
            epoch: Rc::new(()),
            message: None,
            read_message: None,
            key_width,
        };
        view.refresh(cx);
        view
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refresh_rows(false, cx);
    }
    /// Reads the fields again after a change of the document or the registry: what an event
    /// said before it is cleared.
    fn refresh_rows(&mut self, keep_selection: bool, cx: &mut Context<Self>) {
        self.message = None;
        self.read_rows(keep_selection, cx);
    }
    /// Reads the fields of the document again. The rows shown stay until the new ones are
    /// made: a value written does not empty the list on the way (FR-UXA-42); an edit made
    /// meanwhile is checked against the document's revision.
    fn read_rows(&mut self, keep_selection: bool, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let metrics = self.look.read(cx).snapshot().metrics;
        let fonts = cx.text_system().clone();
        self.epoch = Rc::new(());
        let epoch = self.epoch.clone();
        if !keep_selection {
            self.selected = None;
        }
        let docs = self.services.documents.read(cx);
        let Some(doc) = docs.snapshot(self.id) else {
            self.clear_rows(cx);
            self.read_message = Some(lang.label("Document closed", "문서가 닫힘").into());
            cx.notify();
            return;
        };
        let saved = docs.saved_text(self.id);
        let registry = self.services.registries.read(cx).state();
        let RegistryState::Ready(ready) = registry.as_ref() else {
            self.clear_rows(cx);
            // The words every settings view gives a registry not ready yet (FR-UXA-26).
            self.read_message = Some(registry_not_ready(lang).into());
            cx.notify();
            return;
        };
        let ready = ready.clone();
        self.registry = Some(ready.clone());
        let work = cx.background_spawn(async move {
            let mut reader = DutDocumentReader::default();
            let mut project = |bytes: &[u8]| {
                let (tree, profile) = reader.resolve(
                    &doc.path,
                    bytes,
                    ready.snapshot().registry.units(),
                    lang.select(
                        hbs_workspace::Language::English,
                        hbs_workspace::Language::Korean,
                    ),
                )?;
                Ok::<_, String>(ProfileFields::limits(doc.id, doc.revision, &profile, &tree))
            };
            let current = project(doc.text.as_bytes())?;
            let (rows, issue) = match saved {
                Some(s) if Arc::ptr_eq(&s, &doc.text) => {
                    (Comparison::new(lang, &current, Some(&current)), None)
                }
                Some(s) => match project(s.as_bytes()) {
                    Ok(old) => (Comparison::new(lang, &current, Some(&old)), None),
                    Err(why) => (
                        Comparison::unavailable(lang, &current),
                        Some(hbs_ui::ui_format!(
                            lang,
                            "Saved comparison unavailable ({why})",
                            "저장본 비교를 쓸 수 없음({why})"
                        )),
                    ),
                },
                None => (Comparison::new(lang, &current, None), None),
            };
            let key = rows.widest_key(metrics, fonts);
            Ok::<_, String>((current, rows, key, issue))
        });
        cx.spawn(async move |this, cx| {
            let r = work.await;
            let _ = this.update(cx, |this, cx| {
                if !Rc::ptr_eq(&this.epoch, &epoch) {
                    return;
                }
                match r {
                    Ok((fields, rows, key, issue)) => {
                        this.replace_rows(rows, key, cx);
                        if this.selected.is_some_and(|i| i >= fields.rows.len()) {
                            this.selected = None;
                        }
                        this.fields = Some(fields);
                        this.read_message = issue.map(Into::into);
                    }
                    Err(e) => {
                        this.clear_rows(cx);
                        this.read_message = Some(e.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    /// No rows: the document or the registry cannot be read.
    fn clear_rows(&mut self, cx: &mut Context<Self>) {
        self.fields = None;
        self.registry = None;
        self.selected = None;
        self.replace_rows(Comparison::empty(), gpui::px(0.), cx);
    }
    fn replace_rows(&mut self, rows: Comparison, key: gpui::Pixels, cx: &mut Context<Self>) {
        let count = rows.len();
        *self.rows.borrow_mut() = rows;
        self.key_width.set(key.ceil() + gpui::px(MEASURE_SLACK));
        self.revision += 1;
        self.list.update(cx, |list, cx| list.set_count(count, cx));
    }
    /// Visible fields and their actual painted bounds, as used by the form's host.
    pub fn frame(&self, cx: &App) -> TreeFrame {
        let list = self.list.read(cx);
        let paint = list.frame();
        let fields = self.rows.borrow();
        TreeFrame {
            source_revision: self.revision,
            constructed: paint.constructed,
            viewport: paint.viewport,
            empty: paint.empty,
            rows: paint
                .painted
                .into_iter()
                .filter_map(|(index, bounds)| {
                    let row = fields.row(index)?;
                    Some(TreeRowFrame {
                        index,
                        label: Some(row.label),
                        detail: row.detail,
                        icon: row.icon,
                        bounds,
                        depth: 0,
                        expanded: None,
                        selected: list.selected() == Some(index),
                        marked: false,
                        fault: None,
                    })
                })
                .collect(),
        }
    }
    /// The chosen field (`None` while none is).
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    /// What the view says now in the window's language: a refusal, a reason or an issue of the
    /// read.
    pub fn message(&self, cx: &App) -> Option<&str> {
        self.message_in(self.look.read(cx).snapshot().language)
    }
    /// What the view says in `lang`: what an event said, else what the last read says.
    fn message_in(&self, lang: hbs_ui::UiLanguage) -> Option<&str> {
        self.message
            .as_ref()
            .map(|said| said.text(model_language(lang)))
            .or(self.read_message.as_deref())
    }
    /// Chooses the field `index` (Enter or a double press on its row). A field this file can
    /// change gets its value in the input, with the focus in it; a row that is not this file's
    /// to change (a value inherited from a parent profile, a list shown for reading) says so
    /// instead of doing nothing (FR-UXA-18, FR-UXA-42).
    pub fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = self
            .fields
            .as_ref()
            .filter(|f| index < f.rows.len())
            .map(|_| index);
        if let Some(field) = self.fields.as_ref().and_then(|f| f.rows.get(index)) {
            if field.local_value.is_none() {
                self.message = Some(said(|lang| {
                    lang.label(
                        "Unavailable (this file does not hold this value)",
                        "쓸 수 없음(이 파일이 가진 값이 아님)",
                    )
                    .to_owned()
                }));
                cx.notify();
                return;
            }
            self.message = self
                .input
                .update(cx, |input, cx| input.set_value(&field.value, window, cx))
                .err()
                .map(|e| {
                    said(|lang| {
                        let e = e.message_in(lang);
                        hbs_ui::ui_format!(lang, "Edit input · {e}", "편집 입력 · {e}")
                    })
                });
            if self.writable(cx) {
                window.focus(&self.input.focus_handle(cx), cx);
            }
        }
        cx.notify();
    }
    fn writable(&self, cx: &App) -> bool {
        self.services
            .station
            .read(cx)
            .snapshot()
            .bench
            .safety_editable()
    }
    pub fn apply(&mut self, value: &str, cx: &mut Context<Self>) {
        self.message = self.edit(value, cx).err();
        cx.notify();
    }
    /// Writes `value` into the chosen field; why not, in both languages.
    fn edit(&mut self, value: &str, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        if !self.writable(cx) {
            return Err(said(|lang| {
                lang.label("Safety fields are read-only", "안전 항목 읽기 전용")
                    .to_owned()
            }));
        }
        let data = self
            .fields
            .as_ref()
            .ok_or_else(|| said(|lang| lang.label("Stale document", "문서가 낡음").to_owned()))?;
        let field = self
            .selected
            .and_then(|i| data.rows.get(i))
            .ok_or_else(|| {
                said(|lang| {
                    lang.label("No field to edit", "편집할 항목 없음")
                        .to_owned()
                })
            })?;
        let range = field
            .local_value
            .ok_or_else(|| said(|lang| lang.label("Read-only", "읽기 전용").to_owned()))?;
        let registry = self.registry.as_ref().ok_or_else(|| {
            said(|lang| {
                lang.label("Registry not ready", "레지스트리 준비 안 됨")
                    .to_owned()
            })
        })?;
        if !matches!(self.services.registries.read(cx).state().as_ref(),RegistryState::Ready(now) if now.snapshot().generation==registry.snapshot().generation)
        {
            return Err(said(|lang| {
                lang.label("Stale registry", "레지스트리가 낡음").to_owned()
            }));
        }
        let new = match &field.kind {
            FieldKind::Quantity(q) => {
                let next = Quantity::parse(value, registry.snapshot().registry.units())
                    .map_err(|e| LocalizedText::render(|language| e.message_in(language)))?;
                if q.unit.dimension != next.unit.dimension {
                    return Err(said(|lang| {
                        lang.label("Unit dimension mismatch", "단위 차원이 다름")
                            .to_owned()
                    }));
                }
                next.to_string()
            }
            FieldKind::TypeName if TypeName::new(value).is_some() => value.into(),
            FieldKind::Name if Name::new(value).is_some() => value.into(),
            FieldKind::Display => {
                return Err(said(|lang| lang.label("Read-only", "읽기 전용").to_owned()));
            }
            _ => {
                return Err(said(|lang| {
                    lang.label("Invalid name", "이름 형식 확인 필요").to_owned()
                }));
            }
        };
        let doc = self
            .services
            .documents
            .read(cx)
            .snapshot(self.id)
            .ok_or_else(|| said(|lang| lang.label("Document closed", "문서가 닫힘").to_owned()))?;
        if doc.revision != data.revision {
            return Err(said(|lang| {
                lang.label("Stale document", "문서가 낡음").to_owned()
            }));
        }
        let raw = doc
            .text
            .text(range)
            .ok_or_else(|| {
                said(|lang| {
                    lang.label("Stale source range", "원문 범위가 낡음")
                        .to_owned()
                })
            })?
            .as_bytes();
        if raw.len() < 2
            || !matches!(raw[0], b'"' | b'\'')
            || raw.last() != raw.first()
            || new
                .chars()
                .any(|c| c.is_control() || matches!(c, '"' | '\'' | '\\'))
        {
            return Err(said(|lang| {
                lang.label("Source text range needs review", "원문 범위 확인 필요")
                    .to_owned()
            }));
        }
        self.services
            .documents
            .update(cx, |d, cx| {
                d.edit(
                    self.id,
                    data.revision,
                    &[Patch {
                        range: ByteRange {
                            start: range.start + 1,
                            end: range.end - 1,
                        },
                        text: new,
                    }],
                    EditMerge::NewStep,
                    cx,
                )
            })
            .map(|_| ())
            .map_err(edit_failure_said)
    }
    /// Saves the profile; why not, in both languages.
    pub fn save(&mut self, cx: &mut Context<Self>) -> Result<(), LocalizedText> {
        if !self.writable(cx) {
            return Err(said(|lang| {
                lang.label("Safety fields are read-only", "안전 항목 읽기 전용")
                    .to_owned()
            }));
        }
        self.services
            .documents
            .update(cx, |d, cx| d.save(self.id, cx))
            .map(|_| ())
            .map_err(|e| {
                said(|lang| {
                    hbs_workspace::document_words::save_cause_system_text_in(
                        model_language(lang),
                        &e,
                    )
                })
            })
    }
}
struct DutTools {
    view: Entity<DutView>,
    path: gpui::AnyView,
    _sub: gpui::Subscription,
}
impl Render for DutTools {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view
            .update(cx, |v, cx| v.tools(Some(self.path.clone()), cx))
    }
}
impl DutView {
    /// Mount the path and document actions in the shell's subview toolbar.
    pub fn editor_toolbar(&mut self, path: gpui::AnyView, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_toolbar = true;
        let view = cx.entity();
        cx.notify();
        cx.new(|cx| DutTools {
            _sub: cx.observe(&view, |_, _, cx| cx.notify()),
            view,
            path,
        })
        .into()
    }
    fn tools(&self, path: Option<gpui::AnyView>, cx: &mut Context<Self>) -> gpui::Div {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let writable = self.writable(cx);
        let doc = self.services.documents.read(cx).snapshot(self.id);
        let mut bar = div()
            .flex()
            .w_full()
            .items_center()
            .gap(gpui::px(style.metrics.space()))
            .border_b_1()
            .border_color(style.theme.color(hbs_ui::theme::Token::BorderVariant))
            .px(gpui::px(style.metrics.padding()))
            .when_some(path.clone(), |d, v| {
                d.child(div().flex_1().min_w_0().child(v))
            })
            .when_some(doc.as_ref().filter(|_| path.is_none()), |d, doc| {
                d.child(
                    div().flex_1().min_w_0().child(
                        hbs_ui::TruncatedLabel::new(
                            "dut-path",
                            doc.path
                                .file_name()
                                .unwrap_or(doc.path.as_os_str())
                                .to_string_lossy()
                                .to_string(),
                            self.look.clone(),
                        )
                        .with_tooltip(doc.path.display().to_string()),
                    ),
                )
            });
        // Why each of undo, redo and save cannot act, in both languages: a press keeps what it
        // says and it is drawn in the language of the moment (review I9).
        let [english, korean] = [
            hbs_workspace::Language::English,
            hbs_workspace::Language::Korean,
        ]
        .map(|language| {
            hbs_workspace::document_words::form_reasons_in(language, writable, doc.as_deref())
        });
        let reasons: [Option<(&'static str, &'static str)>; 3] =
            std::array::from_fn(|i| english[i].zip(korean[i]));
        for (i, (name, label, reason)) in [
            ("dut-file", lang.label("Open file", "파일 열기"), None),
            ("dut-undo", lang.label("Undo", "되돌리기"), reasons[0]),
            ("dut-redo", lang.label("Redo", "다시 하기"), reasons[1]),
            ("dut-save", lang.label("Save", "저장"), reasons[2]),
        ]
        .into_iter()
        .enumerate()
        {
            let entity = cx.weak_entity();
            // A button that cannot act is drawn disabled with why; a press says it (FR-UXA-18).
            let unavailable = reason.map(|(english, korean)| {
                let reason = lang.select(english, korean);
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({reason})",
                    "쓸 수 없음({reason})"
                ))
            });
            bar = bar.child(
                Button::new(name, label, &self.focus[i], self.look.clone())
                    .unavailable(unavailable)
                    .on_activate(move |_, cx| {
                        let _ = entity.update(cx, |v, cx| {
                            if i == 0 {
                                cx.emit(DutEvent::OpenFile(v.id));
                                return;
                            }
                            if let Some((english, korean)) = reason {
                                v.message = Some(said(|lang| {
                                    let reason = lang.select(english, korean);
                                    hbs_ui::ui_format!(
                                        lang,
                                        "Unavailable ({reason})",
                                        "쓸 수 없음({reason})"
                                    )
                                }));
                                cx.notify();
                                return;
                            }
                            if !v.writable(cx) {
                                return;
                            }
                            let result = if i == 3 {
                                v.save(cx)
                            } else {
                                v.services
                                    .documents
                                    .update(cx, |d, cx| {
                                        if i == 1 {
                                            d.undo(v.id, cx)
                                        } else {
                                            d.redo(v.id, cx)
                                        }
                                    })
                                    .map(|_| ())
                                    .map_err(edit_failure_said)
                            };
                            v.message = result.err();
                            cx.notify();
                        });
                    }),
            );
        }
        bar
    }
}
impl Render for DutView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let writable = self.writable(cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .when(!self.docked_toolbar, |d| d.child(self.tools(None, cx)))
            .when(!writable, |v| {
                v.child(lang.label("Safety fields are read-only", "안전 항목 읽기 전용"))
            })
            .children(
                self.message_in(lang)
                    .map(|text| hbs_ui::painted_text(SharedString::from(text.to_owned()))),
            )
            .child(
                style
                    .section_with_hint(
                        lang.label("Profile fields", "프로필 항목"),
                        Some(lang.label("Current profile", "현재 프로필").into()),
                    )
                    .flex_1()
                    .min_h_0()
                    .on_key_down(cx.listener(|v, e: &gpui::KeyDownEvent, window, cx| {
                        if e.keystroke.key == "enter"
                            && e.keystroke.modifiers == gpui::Modifiers::default()
                            && let Some(index) = v.list.read(cx).selected()
                        {
                            v.select(index, window, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .child(self.list.clone()),
            )
            .when(
                writable
                    && self
                        .selected
                        .and_then(|i| self.fields.as_ref()?.rows.get(i))
                        .is_some_and(|f| f.local_value.is_some()),
                |v| v.child(self.input.clone()),
            )
    }
}

/// The model's language of the kit's `lang`.
fn model_language(lang: hbs_ui::UiLanguage) -> hbs_schema::language::Language {
    lang.select(
        hbs_schema::language::Language::English,
        hbs_schema::language::Language::Korean,
    )
}
/// A message line in both languages, `make` in each (review I9, ACC-7.25): the view keeps the
/// pair and draws the half of the window's language of the moment.
pub(crate) fn said(make: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    LocalizedText::render(|language| {
        make(match language {
            hbs_schema::language::Language::English => hbs_ui::UiLanguage::English,
            hbs_schema::language::Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}
/// A message line kept from the event that made it (review I9, ACC-7.25).
#[derive(Clone, Debug)]
pub(crate) enum Said {
    /// In both languages: drawn in the window's language of the moment.
    Both(LocalizedText),
    /// Words that come in one language only (a text input's `RenderFailed`): kept as made.
    Once(SharedString),
}
impl Said {
    /// The line in `lang`.
    pub(crate) fn text(&self, lang: hbs_ui::UiLanguage) -> &str {
        match self {
            Self::Both(text) => text.text(model_language(lang)),
            Self::Once(text) => text,
        }
    }
}
/// Why an edit, an undo or a redo was refused, in both languages.
fn edit_failure_said(error: hbs_workspace::EditFailure) -> LocalizedText {
    said(|lang| hbs_workspace::edit_failure_text_in(&error, model_language(lang)).to_owned())
}

/// `쓸 수 없음(레지스트리 준비 중)`'s reason: the words of every view whose rows wait for the
/// registry (FR-UXA-26).
fn registry_not_ready(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label(
        "Unavailable (registry not ready)",
        "쓸 수 없음(레지스트리 준비 중)",
    )
}

/// What a measured key column adds to its text's width so that rounding never cuts a glyph: a
/// tolerance, not a spacing step.
const MEASURE_SLACK: f32 = 1.;

#[cfg(test)]
#[cfg(feature = "fixtures")]
#[path = "../tests/fields/layout.rs"]
mod layout_tests;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_dut_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &[
                // a measured column's rounding slack
                "MEASURE_SLACK",
            ],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
