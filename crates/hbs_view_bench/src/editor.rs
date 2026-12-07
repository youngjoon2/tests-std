//! Schema-driven document controls. Each edit belongs to a published document revision.
use crate::{BenchAction, found};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_schema::{ValueType, language::LocalizedText};
use hbs_station::{Station, StationEvent};
use hbs_ui::{
    Button, InputTextStyle, TextInput, TextInputEvent, UiAppearance,
    combobox::{ComboBox, ComboBoxCandidate, ComboBoxEvent},
    focus_handle,
    icons::Icon,
    tree::{Tree, TreeEvent, TreeFrame, TreeRow, TreeSource},
};
use hbs_workspace::{
    BenchFieldState, BenchForm, DocumentEvent, DocumentId, DocumentSnapshot, Documents, EditMerge,
    LocalKey, LocalLayerState, LocalSection, Registries, RegistryEvent, RegistryState,
};
use std::{collections::HashMap, path::Path, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug)]
pub enum BenchEditorEvent {
    OpenFile(DocumentId),
    /// The 「이 PC」 section wrote this PC's local layer of the bench (ADR 0057): what reads
    /// the bench's values (the bench panel) reads them again.
    LocalLayerWritten,
    /// [Add device…] of the bench file of this document (package UXR-T2, `ux.md` 2.3): the
    /// setup wizard's add branch, when that file is the bench the status bar chose.
    AddDevice(DocumentId),
    /// The next action beside an [Add device…] that is off: the choice's window opens.
    Choose(BenchPageChoice),
}
/// What the person chooses before a device can be added to the page's bench.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchPageChoice {
    BenchFile,
    DutProfile,
}
/// Why the bench page's [Add device…] is off, and the choice that fixes it when one does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddDeviceRefusal {
    pub why: LocalizedText,
    pub next: Option<BenchPageChoice>,
}
/// A press of the bench page's [Discover], [Identity check] or [Connect] (FX-WIZ, FR-UXA-46):
/// the bench panel's own action, asked for the bench file of `document`. Whoever assembles the
/// window does it the way it does the panel's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchPageAction {
    pub action: BenchAction,
    pub document: DocumentId,
}
/// The bench page's actions: the panel's action each one is, its id and its label.
fn page_actions(lang: hbs_ui::UiLanguage) -> [(BenchAction, &'static str, &'static str); 3] {
    [
        (
            BenchAction::Discover,
            "bench-page-discover",
            lang.label("Discover", "탐색"),
        ),
        // The preflight of the saved files: the identity it shows is the declaration's until the
        // device is opened (ux.md 2.1, the identity's two steps).
        (
            BenchAction::Preflight,
            "bench-page-identify",
            lang.label("Identity check", "신원 확인"),
        ),
        (
            BenchAction::Connect,
            "bench-page-connect",
            lang.label("Connect", "연결"),
        ),
    ]
}
/// The id prefix of a row of the 「이 PC」 section: `local:<row of the section>`.
const LOCAL_ROW: &str = "local:";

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
/// The half of `text` in `lang`.
pub(crate) fn said_in(text: &LocalizedText, lang: hbs_ui::UiLanguage) -> &str {
    text.text(crate::model_language(lang))
}
/// `쓸 수 없음(<why>)` in both languages, `why` in each.
fn unavailable_said(why: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    said(|lang| {
        let why = why(lang);
        hbs_ui::ui_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})")
    })
}
/// `step` in the language `first`, and only when it refuses in the other one too: a pure step of
/// a model that words its refusal in one language gives it in both (review I9). The value is the
/// one of `first`, the window's language of the moment.
pub(crate) fn in_both<T>(
    first: hbs_schema::language::Language,
    step: impl Fn(hbs_schema::language::Language) -> Result<T, String>,
) -> Result<T, LocalizedText> {
    use hbs_schema::language::Language;
    // The language that is not `first`: `ALL` holds the two.
    let other = Language::ALL
        .into_iter()
        .find(|language| *language != first)
        .unwrap_or(first);
    let refused = match step(first) {
        Ok(value) => return Ok(value),
        Err(refused) => refused,
    };
    match step(other) {
        Ok(value) => Ok(value),
        Err(again) => Err(LocalizedText::render(|language| {
            if language == first {
                refused.clone()
            } else {
                again.clone()
            }
        })),
    }
}
/// A message line kept from the event that made it (review I9, ACC-7.25).
#[derive(Clone, Debug)]
pub(crate) enum Said {
    /// In both languages: drawn in the window's language of the moment.
    Both(LocalizedText),
    /// Words that come in one language only (the refusal of `BenchForm::edit`, the cause of
    /// `LocalSection::write`, a text input's `RenderFailed`): kept as they were made.
    Once(SharedString),
}
impl Said {
    pub(crate) fn text(&self, lang: hbs_ui::UiLanguage) -> &str {
        match self {
            Self::Both(text) => said_in(text, lang),
            Self::Once(text) => text,
        }
    }
}

#[derive(Default)]
struct Fields {
    rows: Vec<TreeRow>,
    parents: Vec<Option<usize>>,
    /// The rows whose id is not their index: the 「이 PC」 section's.
    named: HashMap<SharedString, usize>,
    tips: HashMap<usize, SharedString>,
}
impl TreeSource for Fields {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row(&self, i: usize) -> Option<TreeRow> {
        self.rows.get(i).cloned()
    }
    fn parent(&self, i: usize) -> Option<usize> {
        self.parents.get(i).copied().flatten()
    }
    fn position(&self, id: &str) -> Option<usize> {
        if let Some(&i) = self.named.get(id) {
            return Some(i);
        }
        let i: usize = id.parse().ok()?;
        (i < self.len() && self.rows[i].id.as_ref() == id).then_some(i)
    }
    fn row_tooltip(&self, index: usize) -> Option<SharedString> {
        self.tips.get(&index).cloned()
    }
}
impl Fields {
    fn push(&mut self, parent: Option<usize>, label: String, detail: String, icon: Icon) -> usize {
        let index = self.rows.len();
        self.push_named(parent, index.to_string().into(), label, detail, icon)
    }
    /// A row with the id `id`.
    fn push_named(
        &mut self,
        parent: Option<usize>,
        id: SharedString,
        label: String,
        detail: String,
        icon: Icon,
    ) -> usize {
        let index = self.rows.len();
        if id.as_ref() != index.to_string() {
            self.named.insert(id.clone(), index);
        }
        self.rows.push(TreeRow {
            id,
            depth: u16::from(parent.is_some()),
            label: label.into(),
            detail: Some(detail.into()),
            expanded: None,
            icon: Some(icon),
        });
        self.parents.push(parent);
        index
    }
    /// The 「이 PC」 / `This PC` section (ADR 0057; `hbs_view_bench.md` "P2-C"): its head with
    /// the line that says the values are this PC's and not committed, and under it each key of
    /// each device with the value both layers make and the layer that wrote it, or why the local
    /// layer cannot be used. The head's tooltip is the local layer's place.
    fn add_local(&mut self, lang: hbs_ui::UiLanguage, section: &LocalSection) {
        use hbs_schema::{BenchLayer, language::StatusWord};
        let head = self.push_named(
            None,
            "local".into(),
            lang.label("This PC", "이 PC").into(),
            lang.label(
                "Values of this PC only · not committed (*.bench.local.toml)",
                "이 PC만의 값 · 커밋하지 않음(*.bench.local.toml)",
            )
            .into(),
            Icon::Info,
        );
        if let Some(path) = &section.path {
            self.tips.insert(head, path.display().to_string().into());
        }
        if let LocalLayerState::Unavailable(why) = &section.state {
            let why = why.text(crate::model_language(lang));
            self.push_named(
                Some(head),
                "local-unavailable".into(),
                StatusWord::BenchLocalLayer.label_with(lang.labels()).into(),
                hbs_ui::ui_format!(lang, "Unavailable ({why})", "쓸 수 없음({why})"),
                Icon::Warning,
            );
            return;
        }
        let model = crate::model_language(lang);
        for (i, row) in section.rows.iter().enumerate() {
            let label = format!("{} · {}", row.device.as_str(), row.key.label(model));
            let (detail, icon) = match (&row.value, row.layer) {
                (Some(value), layer) => {
                    let layer = match layer {
                        Some(BenchLayer::Local) => {
                            StatusWord::BenchLocalLayer.label_with(lang.labels())
                        }
                        Some(BenchLayer::Shared) => StatusWord::BenchFile.label_with(lang.labels()),
                        None => StatusWord::Unknown.label_with(lang.labels()),
                    };
                    (format!("{value} · {layer}"), Icon::File)
                }
                (None, _) if row.key == LocalKey::Address => (
                    super::evidence::no_address_words(lang).to_owned(),
                    Icon::Warning,
                ),
                (None, _) => (
                    StatusWord::Unset.label_with(lang.labels()).to_owned(),
                    Icon::File,
                ),
            };
            self.push_named(
                Some(head),
                format!("{LOCAL_ROW}{i}").into(),
                label,
                detail,
                icon,
            );
        }
    }
    /// After the file's rows: what the shown observation says of each device's identity, and
    /// the last discovery with the addresses it found (FX-WIZ). The row ids stay their indices:
    /// a row past the fields chooses no field.
    fn add_seen(&mut self, lang: hbs_ui::UiLanguage, seen: &found::Seen) {
        for (label, detail) in seen.identities(lang) {
            self.push(None, label, detail, Icon::Info);
        }
        let (Some(label), Some((state, icon, _))) = (seen.label(lang), seen.state(lang)) else {
            return;
        };
        let root = self.push(None, label, state, icon);
        for c in seen.candidates() {
            self.push(
                Some(root),
                c.address.clone(),
                found::clue(lang, c),
                Icon::Link,
            );
        }
    }
}
fn prepare(
    lang: hbs_ui::UiLanguage,
    form: &BenchForm,
    local: Option<&LocalSection>,
    seen: &found::Seen,
) -> Fields {
    let rows: Vec<TreeRow> = form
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
    let parents = vec![None; rows.len()];
    let mut fields = Fields {
        rows,
        parents,
        ..Fields::default()
    };
    for (device, driver) in &form.drivers {
        fields.push(
            None,
            hbs_ui::ui_format!(lang, "{} · Driver", "{} · 드라이버", device.as_str()),
            driver.clone(),
            Icon::Info,
        );
    }
    // The file's rows, then this PC's layer of it, then what the observation and the last
    // discovery say.
    if let Some(local) = local {
        fields.add_local(lang, local);
    }
    fields.add_seen(lang, seen);
    fields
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
    /// The window's appearance (its language); tests change it as the settings do.
    pub(crate) look: Entity<UiAppearance>,
    tree: Entity<Tree>,
    input: Entity<TextInput>,
    /// The address of the chosen row of the 「이 PC」 section: a combo box whose candidates are
    /// the last discovery's answer for the device's driver (package UXR-W3H, `ux.md` 2.3 「「이
    /// PC」 구역의 주소」). It asks for no discovery itself.
    address: Entity<ComboBox>,
    /// What [`BenchEditor::offer_addresses`] gave the address field last.
    address_offered: Vec<ComboBoxCandidate>,
    focus: [FocusHandle; 9],
    /// Whether [Add device…] adds to this page's file now, as the owner of the status bar's
    /// choices said last ([`BenchEditor::set_add_device`]). `None` before it said so: the page
    /// knows no choice itself and draws no button.
    add_device: Option<Result<(), AddDeviceRefusal>>,
    form: Option<Arc<BenchForm>>,
    selected: Option<usize>,
    /// This PC's local layer of the bench as last read (ADR 0057): the 「이 PC」 section.
    local: Option<Arc<LocalSection>>,
    /// The chosen row of the 「이 PC」 section; never with `selected`.
    local_selected: Option<usize>,
    /// What the 「이 PC」 section says after an event: a refusal, a write's cause or that it was
    /// saved, kept as said and drawn in the window's language of the moment (review I9).
    local_message: Option<Said>,
    epoch: Rc<()>,
    /// The latest rows asked for after a bench change; an older answer is not shown.
    projection: Rc<()>,
    /// What the station's bench snapshot says of the identities and the last discovery.
    seen: found::Seen,
    /// What the editor says after an event (a refusal, a reason, why an edit or a save failed),
    /// kept as said and drawn in the window's language of the moment (review I9, ACC-7.25). A
    /// read of the form after a change of the document or the registry clears it; the read
    /// again after a change of language keeps it.
    message: Option<Said>,
    /// What the last read of the form says (the document closed, the registry not ready, the
    /// form's issues, why it could not be read), in the language of that read: a change of
    /// language reads again. Shown while no event's message is.
    read_message: Option<SharedString>,
    menu: Option<Entity<hbs_ui::menu::Menu>>,
    menu_tab: isize,
}
impl EventEmitter<BenchEditorEvent> for BenchEditor {}
impl EventEmitter<BenchPageAction> for BenchEditor {}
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
            cx.new(|cx| TextInput::new(look.clone(), InputTextStyle::Ui, tab + 1, window, cx));
        let address =
            cx.new(|cx| ComboBox::new(look.clone(), InputTextStyle::Ui, tab + 1, window, cx));
        cx.subscribe_in(
            &address,
            window,
            |this, combo, e: &ComboBoxEvent, w, cx| match e {
                ComboBoxEvent::Changed(_) => this.offer_addresses(cx),
                ComboBoxEvent::Selected { id, .. } => {
                    let input = combo.read(cx).input();
                    if let Err(e) = input.update(cx, |i, cx| i.set_value(id, w, cx)) {
                        this.local_message = Some(Said::Both(input_said(e)));
                    }
                    combo.update(cx, |c, cx| c.close(cx));
                    cx.notify();
                }
                ComboBoxEvent::Confirmed(value) if this.local_selected.is_some() => {
                    this.apply_local(value.to_string(), cx)
                }
                _ => {}
            },
        )
        .detach();
        cx.subscribe_in(&tree, window, |this, _, e: &TreeEvent, w, cx| {
            if let TreeEvent::Activated { id } = e {
                // A row of the 「이 PC」 section, or a field of the bench file.
                if let Some(n) = id.strip_prefix(LOCAL_ROW).and_then(|n| n.parse().ok()) {
                    this.select_local(n, w, cx)
                } else if let Ok(n) = id.parse() {
                    this.select(n, w, cx)
                }
            }
        })
        .detach();
        cx.subscribe(&input, |this, _, e: &TextInputEvent, cx| {
            if let TextInputEvent::Confirmed(value) = e {
                if this.local_selected.is_some() {
                    this.apply_local(value.to_string(), cx)
                } else {
                    this.apply(value.to_string(), cx)
                }
            }
        })
        .detach();
        cx.subscribe(
            &documents,
            move |this, docs, e: &DocumentEvent, cx| match e {
                DocumentEvent::Saved { id: changed, .. }
                | DocumentEvent::Changed { id: changed, .. }
                | DocumentEvent::Closed { id: changed }
                    if *changed == id =>
                {
                    this.refresh(cx)
                }
                // This PC's local layer saved or read again in its own document (ADR 0057).
                DocumentEvent::Saved { id: changed, .. }
                | DocumentEvent::Reloaded { id: changed }
                    if this
                        .local
                        .as_ref()
                        .and_then(|l| l.path.as_deref())
                        .is_some_and(|path| {
                            docs.read(cx)
                                .snapshot(*changed)
                                .is_some_and(|d| d.path.as_ref() == path)
                        }) =>
                {
                    this.refresh(cx)
                }
                DocumentEvent::SaveFailed {
                    id: changed, error, ..
                } if *changed == id => {
                    let error = error.clone();
                    this.message = Some(Said::Both(said(|lang| {
                        hbs_workspace::document_words::save_cause_system_text_in(
                            crate::model_language(lang),
                            &error,
                        )
                    })));
                    cx.notify();
                }
                _ => {}
            },
        )
        .detach();
        cx.subscribe(&registries, |this, _, _: &RegistryEvent, cx| {
            this.refresh(cx)
        })
        .detach();
        cx.subscribe(&station, |this, _, e: &StationEvent, cx| {
            if let StationEvent::Changed(snapshot) = e {
                let seen = found::Seen::of(&snapshot.bench);
                if seen != this.seen {
                    this.seen = seen;
                    this.reproject(cx);
                    this.offer_addresses(cx);
                }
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
                // its issues) are read in the window's language: read it again (FR-UXA-25). What
                // an event said stays, drawn in the new language (review I9).
                editor.read_form(cx);
            }
        })
        .detach();
        let seen = found::Seen::of(&station.read(cx).snapshot().bench);
        let mut editor = Self {
            documents,
            id,
            registries,
            station,
            look,
            tree,
            input,
            address,
            address_offered: Vec::new(),
            focus: std::array::from_fn(|i| focus_handle(tab + 2 + i as isize, cx)),
            add_device: None,
            form: None,
            selected: None,
            local: None,
            local_selected: None,
            local_message: None,
            epoch: Rc::new(()),
            projection: Rc::new(()),
            seen,
            message: None,
            read_message: None,
            menu: None,
            menu_tab: tab + 11,
        };
        editor.refresh(cx);
        editor
    }
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.local_selected = None;
        self.form = None;
        self.menu = None;
        self.tree
            .update(cx, |t, cx| t.set_source(Rc::new(Fields::default()), cx));
    }
    /// The rows again for the form read last, after the bench's identities or discovery
    /// changed: made on the background, the latest asked for shown.
    fn reproject(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.form.clone() else {
            return;
        };
        let lang = self.look.read(cx).snapshot().language;
        let seen = self.seen.clone();
        let local = self.local.clone();
        let stamp = Rc::new(());
        self.projection = stamp.clone();
        let work =
            cx.background_spawn(async move { prepare(lang, &form, local.as_deref(), &seen) });
        cx.spawn(async move |this, cx| {
            let rows = work.await;
            let _ = this.update(cx, |this, cx| {
                if Rc::ptr_eq(&stamp, &this.projection) {
                    this.tree
                        .update(cx, |t, cx| t.set_source(Rc::new(rows), cx));
                }
            });
        })
        .detach();
    }
    /// Reads the form again after a change of the document or the registry: what an event said
    /// before it is cleared.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.message = None;
        self.read_form(cx);
    }
    /// Reads the form again. The rows and the chosen field stay until the new form is read: a
    /// value written does not empty the list or drop the choice (FR-UXA-42).
    fn read_form(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let epoch = Rc::new(());
        self.epoch = epoch.clone();
        let Some(doc) = self.documents.read(cx).snapshot(self.id) else {
            self.clear(cx);
            self.read_message = Some(lang.label("Document closed", "문서가 닫힘").into());
            cx.notify();
            return;
        };
        let state = self.registries.read(cx).state();
        let RegistryState::Ready(ready) = state.as_ref() else {
            self.clear(cx);
            // The words every settings view gives a registry not ready yet (FR-UXA-26).
            self.read_message = Some(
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
        let seen = self.seen.clone();
        let work = cx.background_spawn(async move {
            // This PC's local layer beside the bench, layered on the page's text (ADR 0057).
            let local = Arc::new(LocalSection::read(&doc.path, doc.text.as_bytes()));
            BenchForm::read(
                doc,
                &ready,
                lang.select(
                    hbs_workspace::Language::English,
                    hbs_workspace::Language::Korean,
                ),
            )
            .map(|form| {
                let rows = prepare(lang, &form, Some(&local), &seen);
                (form, local, rows, seen)
            })
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                if !Rc::ptr_eq(&this.epoch, &epoch) {
                    return;
                }
                match result {
                    Ok((form, local, rows, seen)) => {
                        this.read_message =
                            (!form.issues.is_empty()).then(|| form.issues.join("\n").into());
                        let form = Arc::new(form);
                        this.form = Some(form.clone());
                        // The chosen row of the section stays while the section has it.
                        this.local_selected = this
                            .local_selected
                            .filter(|&i| i < local.rows.len() && local.editable());
                        this.local = Some(local);
                        this.tree
                            .update(cx, |t, cx| t.set_source(Rc::new(rows), cx));
                        // Rows asked for with the form before this one are not shown; a bench
                        // change while this form was read is shown again with it.
                        this.projection = Rc::new(());
                        if seen != this.seen {
                            this.reproject(cx);
                        }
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
                        this.read_message = Some(e.into());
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
    /// The document the page shows.
    pub fn document(&self) -> DocumentId {
        self.id
    }
    /// Whether [Add device…] adds to this page's file now (package UXR-T2): the owner of the
    /// status bar's choices says it when the page is made and after every change.
    pub fn set_add_device(&mut self, state: Result<(), AddDeviceRefusal>, cx: &mut Context<Self>) {
        let state = Some(state);
        if self.add_device != state {
            // What a press said of the state before this one is no longer so.
            if let (Some(Err(old)), Some(Said::Both(said))) = (&self.add_device, &self.message)
                && *said == refused_said(old)
            {
                self.message = None;
            }
            self.add_device = state;
            cx.notify();
        }
    }
    /// What [Add device…] shows now: `None` while it is not drawn.
    pub fn add_device(&self) -> Option<&Result<(), AddDeviceRefusal>> {
        self.add_device.as_ref()
    }
    /// A press of [Add device…]: asked for, or why not.
    fn press_add_device(&mut self, cx: &mut Context<Self>) {
        match &self.add_device {
            Some(Ok(())) => cx.emit(BenchEditorEvent::AddDevice(self.id)),
            Some(Err(refusal)) => {
                self.message = Some(Said::Both(refused_said(refusal)));
                cx.notify();
            }
            None => {}
        }
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    /// The chosen field (`None` while none is).
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    /// What the editor says now in the window's language: a refusal, a reason or an issue of
    /// the read.
    pub fn message(&self, cx: &App) -> Option<&str> {
        self.message_in(self.look.read(cx).snapshot().language)
    }
    /// What the editor says in `lang`: what an event said, else what the last read says.
    fn message_in(&self, lang: hbs_ui::UiLanguage) -> Option<&str> {
        self.message
            .as_ref()
            .map(|said| said.text(lang))
            .or(self.read_message.as_deref())
    }
    /// This PC's local layer of the bench as last read: the 「이 PC」 section (ADR 0057).
    pub fn local_section(&self) -> Option<&LocalSection> {
        self.local.as_deref()
    }
    /// The chosen row of the 「이 PC」 section (`None` while none is).
    pub fn local_selected(&self) -> Option<usize> {
        self.local_selected
    }
    /// What the 「이 PC」 section says now in the window's language: a refusal, why a write
    /// failed, or that it was saved.
    pub fn local_message(&self, cx: &App) -> Option<&str> {
        let lang = self.look.read(cx).snapshot().language;
        self.local_message.as_ref().map(|said| said.text(lang))
    }
    /// Chooses the row `index` of the 「이 PC」 section (Enter or a double press on its row):
    /// the value both layers make goes into the input, with the focus there while the section
    /// can be written. A local layer that cannot be used offers no row.
    pub fn select_local(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(section) = self.local.clone() else {
            return;
        };
        let Some(row) = section.rows.get(index).filter(|_| section.editable()) else {
            return;
        };
        self.selected = None;
        self.menu = None;
        self.local_selected = Some(index);
        // The address picks from the last discovery's answer; the other keys are typed.
        let field = if row.key == LocalKey::Address {
            self.address.read(cx).input()
        } else {
            self.input.clone()
        };
        let result = field.update(cx, |input, cx| {
            input.set_value(row.value.as_deref().unwrap_or(""), window, cx)
        });
        self.local_message = result.err().map(|e| Said::Both(input_said(e)));
        self.offer_addresses(cx);
        if self.writable(cx) {
            window.focus(&field.focus_handle(cx), cx);
        }
        cx.notify();
    }
    /// The address candidates of the chosen row of the 「이 PC」 section: the addresses the
    /// station's last discovery found for the device's driver, with the clues the system gave
    /// (`ux.md` 2.3). None while another row is chosen, the driver is not known, or no discovery
    /// of that driver was made: the field asks for none.
    fn offer_addresses(&mut self, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let driver = self.local.as_ref().and_then(|local| {
            let row = local.rows.get(self.local_selected?)?;
            (row.key == LocalKey::Address)
                .then(|| local.driver_of(&row.device).cloned())
                .flatten()
        });
        let snapshot = self.station.read(cx).snapshot();
        let bench = &snapshot.bench;
        let found = match (driver, bench.discovery.as_ref(), bench.candidates.as_ref()) {
            (Some(driver), Some(query), Some(found)) if query.driver == driver.as_str() => {
                found.clone()
            }
            _ => Arc::from([]),
        };
        let text = self.address.read(cx).input().read(cx).value().to_owned();
        let list: Vec<ComboBoxCandidate> = found
            .iter()
            .map(|c| {
                let mut candidate = ComboBoxCandidate::new(c.address.clone(), c.address.clone());
                candidate.detail = Some(found::clue(lang, c).into());
                candidate
            })
            .collect();
        self.address_offered = list.clone();
        if let Err(error) = self
            .address
            .update(cx, |c, cx| c.set_candidates(text, list, cx))
        {
            self.local_message = Some(Said::Both(said(|lang| {
                hbs_ui::ui_format!(
                    lang,
                    "List of addresses not shown · Candidate {} · {}",
                    "주소 목록을 보일 수 없음 · 후보 {} · {}",
                    error.index,
                    error.kind.message_in(lang)
                )
            })));
        }
    }
    /// The candidates the address field of the 「이 PC」 section offers now (package UXR-W3H).
    pub fn address_candidates(&self) -> Vec<(String, Option<String>)> {
        self.address_offered
            .iter()
            .map(|c| (c.id.to_string(), c.detail.as_ref().map(|d| d.to_string())))
            .collect()
    }
    /// The document of this PC's local layer when one is open (a source tab of it).
    fn local_document(&self, path: &Path, cx: &App) -> Option<Arc<DocumentSnapshot>> {
        let documents = self.documents.read(cx);
        documents
            .ids()
            .into_iter()
            .filter_map(|id| documents.snapshot(id))
            .find(|d| d.path.as_ref() == path)
    }
    /// Why the 「이 PC」 section writes nothing now: the safety fields are read-only (the bench
    /// file's rule, FR-UXA-2), or the local layer's own document has unsaved edits (a write
    /// would pass them by).
    fn local_unwritable(&self, path: &Path, cx: &App) -> Option<Said> {
        let why = if !self.writable(cx) {
            unavailable_said(|lang| {
                lang.label("Safety fields are read-only", "안전 항목 읽기 전용")
                    .to_owned()
            })
        } else if self.local_document(path, cx).is_some_and(|d| d.dirty) {
            use hbs_schema::language::StatusWord;
            unavailable_said(|lang| {
                format!(
                    "{} · {}",
                    StatusWord::Unsaved.label_with(lang.labels()),
                    StatusWord::BenchLocalLayer.label_with(lang.labels())
                )
            })
        } else {
            return None;
        };
        Some(Said::Both(why))
    }
    /// Writes `value` as the chosen row's key into this PC's local layer (ADR 0057): an empty
    /// value removes the key (the bench file's value stays). The edit is made and checked on
    /// the background executor (`LocalSection::edit`: decoded and layered as the engine does);
    /// then, while the section can still be written, the file is written there
    /// (`LocalSection::write`: created when absent, replaced only while its bytes are the ones
    /// read). A clean open document of the layer reads it again; the section is read again and
    /// [`BenchEditorEvent::LocalLayerWritten`] goes out. A refused edit writes nothing and says
    /// why.
    pub fn apply_local(&mut self, value: String, cx: &mut Context<Self>) {
        let lang = self.look.read(cx).snapshot().language;
        let model = crate::model_language(lang);
        let Some((section, index)) = self.local.clone().zip(self.local_selected) else {
            return;
        };
        let Some(path) = section.path.clone() else {
            return;
        };
        if let Some(why) = self.local_unwritable(&path, cx) {
            self.local_message = Some(why);
            cx.notify();
            return;
        }
        let read = section.clone();
        // The edit writes nothing: a refusal is made in both languages, kept and drawn in the
        // window's language of the moment (review I9).
        let edit = cx.background_spawn(async move {
            in_both(model, |language| read.edit(index, &value, language))
        });
        cx.spawn(async move |this, cx| {
            let edited = edit.await;
            let _ = this.update(cx, |this, cx| {
                let bytes = match edited {
                    Ok(Some(bytes)) => bytes,
                    Ok(None) => {
                        this.local_message = Some(Said::Both(said(|lang| {
                            lang.label("No change", "바뀐 것 없음").to_owned()
                        })));
                        cx.notify();
                        return;
                    }
                    Err(refused) => {
                        this.local_message = Some(Said::Both(refused));
                        cx.notify();
                        return;
                    }
                };
                // The bench may have been armed, or the layer's document edited, meanwhile.
                if let Some(why) = this.local_unwritable(&path, cx) {
                    this.local_message = Some(why);
                    cx.notify();
                    return;
                }
                let write = cx.background_spawn(async move { section.write(&bytes, model) });
                cx.spawn(async move |this, cx| {
                    let written = write.await;
                    let _ = this.update(cx, |this, cx| {
                        this.local_written(&path, written, cx);
                    });
                })
                .detach();
            });
        })
        .detach();
    }
    /// After a write of the 「이 PC」 section: its words, the open document of the layer read
    /// again, the section read again and the event.
    fn local_written(&mut self, path: &Path, written: Result<(), String>, cx: &mut Context<Self>) {
        use hbs_schema::language::StatusWord;
        match written {
            Ok(()) => {
                // Refused only while the document is being saved (or already closed): its tab
                // then shows the bytes it holds, and its own save compares the disk.
                let unread = self.local_document(path, cx).is_some_and(|document| {
                    self.documents
                        .update(cx, |d, cx| d.reload(document.id, cx))
                        .is_err()
                });
                self.local_message = Some(Said::Both(said(|lang| {
                    let mut said = format!(
                        "{} · {}",
                        StatusWord::BenchLocalLayer.label_with(lang.labels()),
                        StatusWord::Saved.label_with(lang.labels())
                    );
                    if unread {
                        said.push_str(lang.label(
                            " · Open document not read again",
                            " · 열린 문서를 다시 읽지 못함",
                        ));
                    }
                    said
                })));
                cx.emit(BenchEditorEvent::LocalLayerWritten);
                self.refresh(cx);
            }
            // `LocalSection::write` gives its cause in one language only: kept as made.
            Err(why) => self.local_message = Some(Said::Once(why.into())),
        }
        cx.notify();
    }
    /// Chooses the field `index` (Enter or a double press on its row): its value goes into
    /// the input, or its words into a list, with the focus there; a row without a value of its
    /// own says so instead of doing nothing (FR-UXA-18, FR-UXA-42).
    pub fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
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
        self.local_selected = None;
        if f.kind.is_none() {
            self.menu = None;
            self.message = Some(Said::Both(said(|lang| {
                lang.label(
                    "Unavailable (this row holds no value to change)",
                    "쓸 수 없음(고칠 값이 없는 행)",
                )
                .to_owned()
            })));
            cx.notify();
            return;
        }
        self.menu = self.menu_for(index, cx);
        let result = self.input.update(cx, |input, cx| {
            input.set_value(f.value.as_deref().unwrap_or(""), window, cx)
        });
        self.message = result.err().map(|e| Said::Both(input_said(e)));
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
        let Some((form, index)) = self.form.clone().zip(self.selected) else {
            return;
        };
        if !self.writable(cx) || !self.current(&form, cx) {
            self.message = Some(Said::Both(said(|lang| {
                lang.label(
                    "Unavailable (safety fields are read-only or the document is stale)",
                    "쓸 수 없음(안전 항목 읽기 전용 또는 문서가 낡음)",
                )
                .to_owned()
            })));
            cx.notify();
            return;
        }
        let source = form.clone();
        let work = cx.background_spawn(async move { source.edit(index, &value) });
        cx.spawn(async move |this, cx| {
            let patch = work.await;
            let _ = this.update(cx, |this, cx| {
                if !this.writable(cx) || !this.current(&form, cx) {
                    this.message = Some(Said::Both(said(|lang| {
                        lang.label(
                            "Unavailable (the edited bench or document changed)",
                            "쓸 수 없음(편집 중 벤치 또는 문서가 바뀜)",
                        )
                        .to_owned()
                    })));
                    cx.notify();
                    return;
                }
                // `BenchForm::edit` refuses in the form's one language: kept as made.
                let result = patch.map_err(|why| Said::Once(why.into())).and_then(|p| {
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
                        .map_err(|e| Said::Both(edit_failure_said(e)))
                });
                this.message = result.err();
                cx.notify();
            });
        })
        .detach();
    }
}
/// `쓸 수 없음(<why>)` of an [Add device…] that is off, in both languages.
fn refused_said(refusal: &AddDeviceRefusal) -> LocalizedText {
    unavailable_said(|lang| said_in(&refusal.why, lang).to_owned())
}
/// `편집 입력 · <why>` of an input that refused a value, in both languages.
fn input_said(error: hbs_ui::InputError) -> LocalizedText {
    said(|lang| {
        let e = error.message_in(lang);
        hbs_ui::ui_format!(lang, "Edit input · {e}", "편집 입력 · {e}")
    })
}
/// Why an edit, an undo or a redo was refused, in both languages.
fn edit_failure_said(error: hbs_workspace::EditFailure) -> LocalizedText {
    said(|lang| hbs_workspace::edit_failure_text_in(&error, crate::model_language(lang)).to_owned())
}
impl Render for BenchEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.look.read(cx).snapshot().language;
        let writable = self.writable(cx);
        let doc = self.documents.read(cx).snapshot(self.id);
        let mut controls = div().flex().flex_wrap();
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
            let unavailable = reason.map(|(english, korean)| {
                let reason = lang.select(english, korean);
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({reason})",
                    "쓸 수 없음({reason})"
                ))
            });
            controls = controls.child(
                Button::new(id, label, &self.focus[i], self.look.clone())
                    .unavailable(unavailable)
                    .on_activate(move |_, cx| {
                        let _ = entity.update(cx, |this, cx| {
                            if i == 0 {
                                cx.emit(BenchEditorEvent::OpenFile(this.id));
                                return;
                            }
                            if let Some((english, korean)) = reason {
                                this.message = Some(Said::Both(unavailable_said(|lang| {
                                    lang.select(english, korean).to_owned()
                                })));
                                cx.notify();
                                return;
                            }
                            if !this.writable(cx) {
                                return;
                            }
                            let result = this.documents.update(cx, |d, cx| match i {
                                1 => d.undo(this.id, cx).map(|_| ()).map_err(edit_failure_said),
                                2 => d.redo(this.id, cx).map(|_| ()).map_err(edit_failure_said),
                                _ => d.save(this.id, cx).map(|_| ()).map_err(|e| {
                                    said(|lang| {
                                        hbs_workspace::document_words::save_cause_system_text_in(
                                            crate::model_language(lang),
                                            &e,
                                        )
                                    })
                                }),
                            });
                            this.message = result.err().map(Said::Both);
                            cx.notify();
                        });
                    }),
            );
        }
        // The bench panel's discovery, preflight and connection for this file, off for the
        // reason the panel's button is (FX-WIZ, FR-UXA-46).
        let bench = self.station.read(cx).snapshot();
        for (i, (action, id, label)) in page_actions(lang).into_iter().enumerate() {
            let entity = cx.weak_entity();
            let why = action.unavailable(&bench.bench);
            let unavailable = why.as_ref().map(|reason| {
                let reason = reason.text(lang);
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({reason})",
                    "쓸 수 없음({reason})"
                ))
            });
            controls = controls.child(
                Button::new(id, label, &self.focus[4 + i], self.look.clone())
                    .unavailable(unavailable)
                    .on_activate(move |_, cx| {
                        let why = why.clone();
                        let _ = entity.update(cx, |this, cx| {
                            if let Some(reason) = why {
                                this.message = Some(Said::Both(unavailable_said(|lang| {
                                    reason.text(lang).to_owned()
                                })));
                                cx.notify();
                                return;
                            }
                            cx.emit(BenchPageAction {
                                action,
                                document: this.id,
                            });
                        });
                    }),
            );
        }
        // A device added to this file, and beside an off button the choice that turns it on
        // (package UXR-T2, `ux.md` 2.3).
        if let Some(state) = &self.add_device {
            let refusal = state.as_ref().err();
            let unavailable = refusal.map(|refusal| {
                let why = said_in(&refusal.why, lang);
                SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({why})",
                    "쓸 수 없음({why})"
                ))
            });
            let entity = cx.weak_entity();
            controls = controls.child(
                Button::new(
                    "bench-page-add-device",
                    lang.label("Add device…", "장비 더하기…"),
                    &self.focus[7],
                    self.look.clone(),
                )
                .unavailable(unavailable)
                .on_activate(move |_, cx| {
                    let _ = entity.update(cx, |this, cx| this.press_add_device(cx));
                }),
            );
            if let Some(choice) = refusal.and_then(|refusal| refusal.next) {
                let entity = cx.weak_entity();
                let label = match choice {
                    BenchPageChoice::BenchFile => {
                        lang.label("Choose bench file…", "벤치 파일 고르기…")
                    }
                    BenchPageChoice::DutProfile => {
                        lang.label("Choose DUT profile…", "DUT 프로필 고르기…")
                    }
                };
                controls = controls.child(
                    Button::new(
                        "bench-page-choose",
                        label,
                        &self.focus[8],
                        self.look.clone(),
                    )
                    .on_activate(move |_, cx| {
                        let _ =
                            entity.update(cx, |_, cx| cx.emit(BenchEditorEvent::Choose(choice)));
                    }),
                );
            }
        }
        let mut root =
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(controls)
                // As the DUT profile's view says it (FR-UXA-18).
                .when(!writable, |v| {
                    v.child(lang.label("Safety fields are read-only", "안전 항목 읽기 전용"))
                })
                .children(
                    self.message_in(lang)
                        .map(|text| hbs_ui::painted_text(SharedString::from(text.to_owned()))),
                )
                .child(div().flex_1().min_h_0().child(self.tree.clone()))
                .children(self.local_message.as_ref().map(|said| {
                    hbs_ui::painted_text(SharedString::from(said.text(lang).to_owned()))
                }));
        // The chosen row of the 「이 PC」 section: its input and what the input takes.
        if let Some(row) = self
            .local
            .as_ref()
            .and_then(|local| local.rows.get(self.local_selected?))
        {
            root = if writable {
                let field = if row.key == LocalKey::Address {
                    self.address.clone().into_any_element()
                } else {
                    self.input.clone().into_any_element()
                };
                root.child(field)
                    .child(row.key.input_hint(crate::model_language(lang)).to_owned())
            } else {
                root.child(lang.label("Read-only", "읽기 전용"))
            };
        }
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
