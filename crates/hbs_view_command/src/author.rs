//! A keyboard-accessible structural editor shared by the source, cards and command palette.
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Subscription,
    Window, div, prelude::*,
};
use hbs_script::{EditPlan, WritePlace};
use hbs_text::LineId;
use hbs_ui::{
    Button, InputTextStyle, TextInput, TextInputEvent, UiAppearance, UiLanguage, focus_handle,
    picker::{Picker, PickerEvent, PickerItem, match_label},
};
use hbs_workspace::{
    Analysis, AuthorChoice, AuthorIssue, AuthorLimit, AuthorOp, AuthorSource, Documents, EditMerge,
};
use std::sync::Arc;

pub struct AuthorClosed;
pub struct AuthorDialog {
    source: AuthorSource,
    docs: Entity<Documents>,
    analysis: Entity<Analysis>,
    look: Entity<UiAppearance>,
    line: Option<LineId>,
    op: Option<AuthorOp>,
    choices: Arc<[AuthorChoice]>,
    selected: Option<usize>,
    values: Vec<String>,
    field_index: usize,
    screen: Screen,
    picker: Option<Entity<Picker>>,
    translating: bool,
    input: Option<Entity<TextInput>>,
    rows: Vec<Row>,
    visible: Vec<usize>,
    plan: Option<EditPlan>,
    /// The preview in both languages: drawn in the dialog's language.
    preview: Option<hbs_schema::language::LocalizedText>,
    /// What went wrong last in the dialog's language, as `error()` hands it out.
    error: Option<String>,
    /// The cause of `error`, so that a language change writes it again (FR-UXA-10).
    cause: Option<DialogError>,
    /// The row of the operation list the user picked last, highlighted again when the list
    /// comes back (FR-UXA-7).
    op_row: Option<usize>,
    /// The dialog was handed to the shell: before that it takes no focus, so the layer
    /// remembers the place it opened from (FR-UXA-8).
    opened: bool,
    focus: [FocusHandle; 3],
    subscription: Option<Subscription>,
}
/// Why the dialog shows an error, in no language yet.
#[derive(Clone)]
enum DialogError {
    Issue(AuthorIssue),
    Input(hbs_ui::InputError),
    Words(&'static str, &'static str),
    Picker(hbs_ui::picker::PickerError),
    Raw(String),
}
impl DialogError {
    fn text(&self, lang: UiLanguage) -> String {
        match self {
            Self::Issue(issue) => author_reason(issue, lang),
            Self::Input(error) => input_reason(lang, error),
            Self::Words(english, korean) => lang.label(english, korean).into(),
            Self::Picker(error) => error.text_in(lang),
            Self::Raw(text) => text.clone(),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Operations,
    Declarations,
    Field,
    Preparing,
    Preview,
}
struct Row {
    label: String,
    reason: Option<String>,
}
impl EventEmitter<AuthorClosed> for AuthorDialog {}
impl Focusable for AuthorDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if let Some(p) = &self.picker {
            return p.focus_handle(cx);
        }
        if let Some(i) = &self.input {
            return i.focus_handle(cx);
        }
        self.focus[0].clone()
    }
}
impl AuthorDialog {
    /// Currently offered presentation rows, also used by keyboard conformance tests.
    pub fn offered(&self) -> impl Iterator<Item = &str> {
        self.visible.iter().map(|&i| self.rows[i].label.as_str())
    }
    pub fn picker(&self) -> Option<Entity<Picker>> {
        self.picker.clone()
    }
    pub fn preview(&self) -> Option<&hbs_schema::language::LocalizedText> {
        self.preview
            .as_ref()
            .filter(|_| self.screen == Screen::Preview)
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    /// The line the dialog was opened on (its target for every operation but the first).
    pub fn line(&self) -> Option<LineId> {
        self.line
    }
    /// The focus handles of the buttons, in the Tab order after the list or field: [다음] or
    /// [적용], [이전], [취소] (a button the screen does not show takes no focus). For keyboard
    /// conformance tests.
    pub fn buttons(&self) -> [FocusHandle; 3] {
        self.focus.clone()
    }
    /// Shows the error of `cause`, or none, in the dialog's language.
    fn set_error(&mut self, cause: Option<DialogError>, cx: &App) {
        let lang = self.lang(cx);
        self.error = cause.as_ref().map(|cause| cause.text(lang));
        self.cause = cause;
    }
    pub fn new(
        source: AuthorSource,
        line: Option<LineId>,
        docs: Entity<Documents>,
        analysis: Entity<Analysis>,
        look: Entity<UiAppearance>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut dialog = Self {
            source,
            line,
            docs,
            analysis,
            look: look.clone(),
            op: None,
            choices: Arc::default(),
            selected: None,
            values: vec![],
            field_index: 0,
            screen: Screen::Operations,
            picker: None,
            translating: false,
            input: None,
            rows: vec![],
            visible: vec![],
            plan: None,
            preview: None,
            error: None,
            cause: None,
            op_row: None,
            opened: false,
            focus: std::array::from_fn(|i| focus_handle(4 + i as isize, cx)),
            subscription: None,
        };
        dialog.operations(w, cx);
        dialog.opened = true;
        let mut language = dialog.lang(cx);
        cx.observe_in(&look, w, move |s, _, w, cx| {
            let next = s.lang(cx);
            if next != language {
                language = next;
                s.translating = true;
                match s.screen {
                    Screen::Operations => s.operations(w, cx),
                    Screen::Declarations => s.declarations(w, cx),
                    _ => (),
                }
                s.translating = false;
                s.error = s.cause.as_ref().map(|cause| cause.text(next));
            }
            cx.notify();
        })
        .detach();
        dialog
    }
    fn lang(&self, cx: &App) -> UiLanguage {
        self.look.read(cx).snapshot().language
    }
    fn operations(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.screen = Screen::Operations;
        let lang = self.lang(cx);
        let words = [
            ("Add at file level", "파일에 추가"),
            ("Insert before", "앞에 추가"),
            ("Insert after", "뒤에 추가"),
            ("Insert inside", "블록 안에 추가"),
            ("Duplicate", "복제"),
            ("Delete", "삭제"),
            ("Move up", "위로 이동"),
            ("Move down", "아래로 이동"),
        ];
        let rows = words
            .iter()
            .enumerate()
            .map(|(i, (en, ko))| Row {
                label: lang.label(en, ko).into(),
                // The reason in the availability's form, as the declarations' (FR-UXA-26).
                reason: (i > 0 && self.line.is_none()).then(|| {
                    hbs_schema::language::unavailable(
                        crate::model_language(lang),
                        lang.label("no selected line", "선택한 줄 없음"),
                    )
                }),
            })
            .collect();
        self.show_picker(rows, self.op_row, w, cx);
    }
    fn declarations(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.screen = Screen::Declarations;
        let lang = self.lang(cx);
        let rows = self
            .choices
            .iter()
            .map(|c| Row {
                // A note is part of what is chosen: a group of a pack that is not allowed
                // says so (GEN-X-07).
                label: match &c.note {
                    Some(note) => format!("{} · {}", c.label, author_reason(note, lang)),
                    None => c.label.clone(),
                },
                reason: c.disabled.as_ref().map(|why| {
                    hbs_schema::language::unavailable(
                        crate::model_language(lang),
                        &why.unavailable_reason_in(crate::model_language(lang)),
                    )
                }),
            })
            .collect();
        self.show_picker(rows, self.selected, w, cx);
    }
    /// Shows `rows` in a new list, the row `active` highlighted when it is shown and enabled
    /// (the choice made before, FR-UXA-7), else the first enabled row.
    fn show_picker(
        &mut self,
        rows: Vec<Row>,
        active: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lang = self.lang(cx);
        if self.translating
            && let Some(p) = self.picker.clone()
        {
            let q = p.read(cx).input().read(cx).value().to_owned();
            let active = p
                .read(cx)
                .active_index()
                .and_then(|i| self.visible.get(i))
                .copied();
            p.update(cx, |p, cx| {
                p.set_labels(
                    lang.label("Choose", "선택"),
                    lang.label("No matches", "일치 없음"),
                    w,
                    cx,
                )
            });
            self.rows = rows;
            self.filter(&q, cx);
            if let Some(index) = active.and_then(|old| self.visible.iter().position(|i| *i == old))
            {
                p.update(cx, |p, cx| p.activate_index(index, cx));
            }
            return;
        }
        let look = self.look.clone();
        let picker = cx.new(|cx| {
            let mut picker = Picker::new(
                look,
                lang.label("Choose", "선택"),
                lang.label("No matches", "일치 없음"),
                0,
                w,
                cx,
            );
            // The dialog's Tab order goes on to its buttons (FR-UXA-6).
            picker.set_tab_passes(true);
            picker
        });
        self.rows = rows;
        self.input = None;
        self.picker = Some(picker.clone());
        self.subscription = Some(cx.subscribe_in(&picker, w, |s, _, e, w, cx| match e {
            PickerEvent::QueryChanged(q) => s.filter(q, cx),
            PickerEvent::Confirmed { index, .. } => {
                if let Some(i) = s.visible.get(*index).copied() {
                    s.pick(i, w, cx);
                }
            }
            PickerEvent::Dismissed => cx.emit(AuthorClosed),
            PickerEvent::Rejected(e) => {
                s.set_error(Some(DialogError::Input(*e)), cx);
                cx.notify();
            }
            PickerEvent::RenderFailed(e) => {
                s.set_error(Some(DialogError::Raw(e.to_string())), cx);
                cx.notify();
            }
        }));
        self.filter("", cx);
        if let Some(index) = active.and_then(|row| self.visible.iter().position(|i| *i == row)) {
            picker.update(cx, |p, cx| p.activate_index(index, cx));
        }
        if self.opened {
            picker.focus_handle(cx).focus(w, cx);
        }
        cx.notify();
    }
    fn filter(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(p) = &self.picker else {
            return;
        };
        let mut visible = Vec::new();
        let items = self
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                let m = match_label(query, &row.label)?;
                visible.push(i);
                Some(PickerItem {
                    id: i.to_string().into(),
                    label: row.label.clone().into(),
                    detail: None,
                    hint: None,
                    matches: m.ranges,
                    disabled_reason: row.reason.clone().map(Into::into),
                })
            })
            .collect();
        match p.update(cx, |p, cx| p.set_items(query, items, cx)) {
            Ok(true) => self.visible = visible,
            Ok(false) => {}
            Err(e) => {
                self.error = Some(e.text_in(self.lang(cx)));
                self.cause = Some(DialogError::Picker(e));
                self.visible.clear();
            }
        }
    }
    fn pick(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.rows.get(i).is_none_or(|r| r.reason.is_some()) {
            return;
        }
        self.set_error(None, cx);
        match self.screen {
            Screen::Operations => {
                self.op_row = Some(i);
                let op = match (i, self.line) {
                    (0, _) => AuthorOp::Insert(WritePlace::Root),
                    (1, Some(l)) => AuthorOp::Insert(WritePlace::Before(l)),
                    (2, Some(l)) => AuthorOp::Insert(WritePlace::After(l)),
                    (3, Some(l)) => AuthorOp::Insert(WritePlace::Inside(l)),
                    (4, Some(l)) => AuthorOp::Duplicate(l),
                    (5, Some(l)) => AuthorOp::Remove(l),
                    (6 | 7, Some(line)) => AuthorOp::Move { line, up: i == 6 },
                    _ => return,
                };
                self.op = Some(op);
                self.selected = None;
                self.values.clear();
                if let AuthorOp::Insert(place) = op {
                    self.waiting(cx);
                    let src = self.source.clone();
                    let work = cx.background_spawn(async move { src.choices(place) });
                    cx.spawn_in(w, async move |this, cx| {
                        let res = work.await;
                        let _ = this.update_in(cx, |s, w, cx| match res {
                            Ok(rows) => {
                                s.choices = rows.into();
                                s.declarations(w, cx);
                            }
                            Err(e) => {
                                s.operations(w, cx);
                                s.set_error(Some(DialogError::Issue(e)), cx);
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                } else if let AuthorOp::Duplicate(node) = op
                    && let Some(choice) = self.source.duplicate_fields(node)
                {
                    self.values = vec![String::new(); choice.fields.len()];
                    self.selected = Some(0);
                    self.choices = vec![choice].into();
                    self.field_index = 0;
                    self.field(w, cx);
                } else {
                    self.prepare(w, cx);
                }
            }
            Screen::Declarations => {
                self.selected = Some(i);
                self.field_index = 0;
                self.values = vec![String::new(); self.choices[i].fields.len()];
                self.field(w, cx);
            }
            Screen::Field => {
                self.values[self.field_index] = self.rows[i].label.clone();
                self.advance(w, cx);
            }
            _ => {}
        }
    }
    fn waiting(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Preparing;
        self.input = None;
        self.picker = None;
        self.subscription = None;
        cx.notify();
    }
    fn field(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(choice) = self.selected.and_then(|i| self.choices.get(i)) else {
            return;
        };
        let Some(f) = choice.fields.get(self.field_index) else {
            self.prepare(w, cx);
            return;
        };
        self.screen = Screen::Field;
        if !f.choices.is_empty() {
            let value = &self.values[self.field_index];
            let chosen = f.choices.iter().position(|choice| choice == value);
            let rows = f
                .choices
                .iter()
                .map(|v| Row {
                    label: v.clone(),
                    reason: None,
                })
                .collect();
            self.show_picker(rows, chosen, w, cx);
        } else {
            let look = self.look.clone();
            let input = cx.new(|cx| TextInput::new(look, InputTextStyle::Ui, 0, w, cx));
            if let Err(error) = input.update(cx, |i, cx| {
                i.set_value(&self.values[self.field_index], w, cx)
            }) {
                self.set_error(Some(DialogError::Input(error)), cx);
            }
            self.picker = None;
            self.input = Some(input.clone());
            self.subscription = Some(cx.subscribe_in(&input, w, |s, _, e, w, cx| match e {
                TextInputEvent::Changed(v) => {
                    s.values[s.field_index] = v.to_string();
                }
                TextInputEvent::Confirmed(v) => {
                    s.values[s.field_index] = v.to_string();
                    s.advance(w, cx);
                }
                TextInputEvent::Cancelled => cx.emit(AuthorClosed),
                TextInputEvent::Rejected(e) => {
                    s.set_error(Some(DialogError::Input(*e)), cx);
                    cx.notify();
                }
                TextInputEvent::RenderFailed(e) => {
                    s.set_error(Some(DialogError::Raw(e.to_string())), cx);
                    cx.notify();
                }
            }));
            if self.opened {
                input.focus_handle(cx).focus(w, cx);
            }
            cx.notify();
        }
    }
    /// [다음] on a field: a list field takes the item it highlights, as Enter does, before
    /// the value is checked (FR-UXA-21); a text field goes on with what it holds.
    fn next(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(picker) = &self.picker
            && let Some(row) = picker
                .read(cx)
                .active_index()
                .and_then(|index| self.visible.get(index))
                .and_then(|&row| self.rows.get(row))
            && row.reason.is_none()
            && let Some(value) = self.values.get_mut(self.field_index)
        {
            *value = row.label.clone();
        }
        self.advance(w, cx);
    }
    fn advance(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self
            .selected
            .and_then(|i| self.choices.get(i))
            .and_then(|c| c.fields.get(self.field_index))
        else {
            return;
        };
        if let Err(e) = f.validate(&self.values[self.field_index], self.source.units()) {
            self.set_error(Some(DialogError::Issue(e)), cx);
            cx.notify();
            return;
        }
        self.set_error(None, cx);
        self.field_index += 1;
        self.field(w, cx);
    }
    fn prepare(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(op) = self.op else {
            return;
        };
        self.waiting(cx);
        let source = self.source.clone();
        let all = self.choices.clone();
        let selected = self.selected;
        let vals = self.values.clone();
        let work = cx.background_spawn(async move {
            let plan = source.prepare(op, selected.and_then(|i| all.get(i)), &vals)?;
            let preview = source.preview(&plan)?;
            Ok::<_, AuthorIssue>((plan, preview))
        });
        cx.spawn_in(w, async move |this, cx| {
            let answer = work.await;
            let _ = this.update_in(cx, |s, w, cx| {
                match answer {
                    Ok((plan, preview)) => {
                        s.preview = Some(preview);
                        s.plan = Some(plan);
                        s.screen = Screen::Preview;
                        s.focus[0].focus(w, cx);
                    }
                    Err(e) => {
                        if !s.values.is_empty() {
                            // The field whose value the refusal names, else the last one
                            // (FR-UXA-7): not the first field.
                            s.field_index = s.field_of(&e);
                            s.field(w, cx);
                        } else if s.selected.is_some() {
                            s.declarations(w, cx);
                        } else {
                            s.operations(w, cx);
                        }
                        s.set_error(Some(DialogError::Issue(e)), cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn commit(&mut self, cx: &mut Context<Self>) {
        let Some(plan) = self.plan.as_ref() else {
            return;
        };
        let key = self.source.key;
        if !self
            .analysis
            .read(cx)
            .author_source(key.document)
            .is_ok_and(|s| s.key == key)
        {
            self.set_error(
                Some(DialogError::Words(
                    "Source text or context changed. Reopen the editor.",
                    "원문 또는 문맥이 바뀜. 다시 열어 주세요.",
                )),
                cx,
            );
            cx.notify();
            return;
        }
        match self.docs.update(cx, |d, cx| {
            d.edit(
                key.document,
                key.revision,
                &plan.patches,
                EditMerge::NewStep,
                cx,
            )
        }) {
            Ok(_) => cx.emit(AuthorClosed),
            Err(_) => {
                self.set_error(
                    Some(DialogError::Words(
                        "Could not apply this edit",
                        "편집을 반영할 수 없음",
                    )),
                    cx,
                );
                cx.notify();
            }
        }
    }
    /// The field a refusal of the prepared edit belongs to: the first whose value the
    /// refusal quotes as written, then the last whose value is in a quoted text (a quote of a
    /// whole line holds every value; the later field is the one entered later); else the last
    /// field, the one entered last.
    fn field_of(&self, issue: &AuthorIssue) -> usize {
        let quoted: Vec<&str> = issue.originals().filter(|text| !text.is_empty()).collect();
        let filled = || {
            self.values
                .iter()
                .enumerate()
                .filter(|(_, value)| !value.trim().is_empty())
        };
        filled()
            .find(|(_, value)| quoted.iter().any(|text| text.trim() == value.trim()))
            .or_else(|| {
                filled().rfind(|(_, value)| quoted.iter().any(|text| text.contains(value.trim())))
            })
            .map_or(self.values.len().saturating_sub(1), |(index, _)| index)
    }
    fn back(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.set_error(None, cx);
        match self.screen {
            Screen::Field if self.field_index > 0 => {
                self.field_index -= 1;
                self.field(w, cx);
            }
            Screen::Field if matches!(self.op, Some(AuthorOp::Duplicate(_))) => {
                self.operations(w, cx)
            }
            Screen::Field => self.declarations(w, cx),
            Screen::Preview if !self.values.is_empty() => {
                self.field_index = self.values.len() - 1;
                self.field(w, cx);
            }
            Screen::Preview if self.selected.is_some() => self.declarations(w, cx),
            Screen::Preview | Screen::Declarations => self.operations(w, cx),
            _ => {}
        }
    }
}
impl Render for AuthorDialog {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang(cx);
        let style = self.look.read(cx).snapshot();
        let mut ui = div()
            .id("author-dialog")
            .flex()
            .flex_col()
            .min_h_0()
            .p(style.metrics.gap(hbs_ui::metrics::Space::Inset))
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
            .child(lang.label("Edit scenario structure", "시나리오 구조 편집"));
        if let Some(c) = self.selected.and_then(|i| self.choices.get(i)) {
            ui = ui.child(c.label.clone());
            if self.screen == Screen::Field
                && let Some(f) = c.fields.get(self.field_index)
            {
                let title = if f.declared_name {
                    f.name.clone()
                } else {
                    field_name(&f.name, lang)
                };
                ui = ui.child(if f.required {
                    title
                } else {
                    format!("{title} ({})", lang.label("optional", "선택"))
                });
                if let hbs_workspace::AuthorValue::Typed(ty) = &f.kind {
                    ui = ui.child(ty.declaration(self.source.units()));
                }
                let range = f.range.as_ref().map(|(lo, hi)| {
                    let model = crate::model_language(lang);
                    format!(
                        "{} … {}",
                        hbs_workspace::value_text_in(lo, model),
                        hbs_workspace::value_text_in(hi, model)
                    )
                });
                for (label, value) in [
                    (lang.label("Units", "단위"), f.units.as_ref()),
                    (lang.label("Range", "범위"), range.as_ref()),
                ] {
                    if let Some(value) = value {
                        ui = ui.child(format!("{label} · {value}"));
                    }
                }
                if let Some((kind, max)) = &f.limit {
                    ui = ui.child(format!(
                        "{} · {kind} · {}",
                        lang.label("DUT limit", "DUT 한계"),
                        match max {
                            AuthorLimit::Bound(max) => max.as_str(),
                            AuthorLimit::Unbound =>
                                lang.label("No declared limit", "선언된 한계 없음"),
                            AuthorLimit::MissingRole =>
                                lang.label("Role absent from profile", "프로필에 역할 없음"),
                            AuthorLimit::NoProfile =>
                                lang.label("No selected profile", "선택한 프로필 없음"),
                            AuthorLimit::Group =>
                                lang.label("Depends on the calling role", "호출 역할에 따라 정함"),
                        }
                    ));
                }
                if let Some(help) = &f.help {
                    ui = ui.child(help.clone());
                }
            }
        }
        ui = ui
            .children(self.picker.clone())
            .children(self.input.clone());
        if self.screen == Screen::Preparing {
            ui = ui.child(lang.label("Checking", "검사 중"));
        }
        if let Some(preview) = self.preview().map(|p| p.text(model_language(lang))) {
            ui = ui.child(preview.to_owned());
        }
        if let Some(e) = &self.error {
            ui = ui.child(e.clone());
        }
        let mut buttons = div()
            .flex()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap));
        if self.screen == Screen::Preview || self.screen == Screen::Field {
            let weak = cx.weak_entity();
            let label = if self.screen == Screen::Preview {
                lang.label("Apply", "적용")
            } else {
                lang.label("Next", "다음")
            };
            buttons = buttons.child(
                Button::new("author-next", label, &self.focus[0], self.look.clone()).on_activate(
                    move |w, cx| {
                        let _ = weak.update(cx, |s, cx| {
                            if s.screen == Screen::Preview {
                                s.commit(cx);
                            } else {
                                s.next(w, cx);
                            }
                        });
                    },
                ),
            );
        }
        if matches!(
            self.screen,
            Screen::Field | Screen::Preview | Screen::Declarations
        ) {
            let weak = cx.weak_entity();
            buttons = buttons.child(
                Button::new(
                    "author-back",
                    lang.label("Back", "이전"),
                    &self.focus[1],
                    self.look.clone(),
                )
                .on_activate(move |w, cx| {
                    let _ = weak.update(cx, |s, cx| s.back(w, cx));
                }),
            );
        }
        let weak = cx.weak_entity();
        ui.child(
            buttons.child(
                Button::new(
                    "author-cancel",
                    lang.label("Cancel", "취소"),
                    &self.focus[2],
                    self.look.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = weak.update(cx, |_, cx| cx.emit(AuthorClosed));
                }),
            ),
        )
        .on_key_down(
            cx.listener(|dialog, event: &gpui::KeyDownEvent, window, cx| {
                let keystroke = &event.keystroke;
                if keystroke.key == "escape" && keystroke.modifiers == gpui::Modifiers::default() {
                    cx.emit(AuthorClosed);
                    cx.stop_propagation();
                } else if keystroke.key == "tab" {
                    dialog.traverse(keystroke.modifiers, window, cx);
                }
            }),
        )
    }
}
impl AuthorDialog {
    /// Tab and Shift+Tab go round the dialog's own stops in the order of the manual: the list
    /// or field, then [다음] or [적용], [이전], [취소], each when the screen shows it (FR-UXA-6).
    /// The layer the dialog stands in shares its tab indices with the regions under it, so the
    /// window's order would leave the dialog. A field that composes keeps focus: its Tab only
    /// ends the composition (`ux.md` 4.5). Tab with Ctrl, Alt or the platform key is not taken.
    fn traverse(
        &mut self,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
            return;
        }
        cx.stop_propagation();
        let field = match (&self.picker, &self.input) {
            (Some(picker), _) => Some(picker.focus_handle(cx)),
            (None, Some(input)) => {
                if input.read(cx).composition().is_some() {
                    return;
                }
                Some(input.focus_handle(cx))
            }
            (None, None) => None,
        };
        let mut order: Vec<FocusHandle> = field.into_iter().collect();
        if matches!(self.screen, Screen::Field | Screen::Preview) {
            order.push(self.focus[0].clone());
        }
        if matches!(
            self.screen,
            Screen::Field | Screen::Preview | Screen::Declarations
        ) {
            order.push(self.focus[1].clone());
        }
        order.push(self.focus[2].clone());
        let next = match order.iter().position(|handle| handle.is_focused(window)) {
            Some(at) if modifiers.shift => (at + order.len() - 1) % order.len(),
            Some(at) => (at + 1) % order.len(),
            None if modifiers.shift => order.len() - 1,
            None => 0,
        };
        window.focus(&order[next], cx);
    }
}
fn input_reason(lang: UiLanguage, e: &hbs_ui::InputError) -> String {
    use hbs_ui::InputError::*;
    match e {
        Multiline => lang.label("A single line is required", "한 줄만 쓸 수 있음"),
        Disabled => lang.label("Input is disabled", "입력할 수 없음"),
        Composing => lang.label(
            "Finish composing the current text",
            "입력 조합을 먼저 마치세요",
        ),
        CompositionRange => lang.label("Invalid composition range", "조합 중인 글의 범위가 잘못됨"),
        InvalidRange | SplitSurrogate | NotCharBoundary => {
            lang.label("Invalid text boundary", "문자 경계가 잘못됨")
        }
        TooLarge { limit } => {
            return format!(
                "{} · {limit}",
                lang.label("Input size limit", "입력 크기 한도")
            );
        }
    }
    .into()
}
fn model_language(lang: UiLanguage) -> hbs_workspace::Language {
    match lang {
        UiLanguage::English => hbs_workspace::Language::English,
        UiLanguage::Korean => hbs_workspace::Language::Korean,
    }
}
fn author_reason(issue: &AuthorIssue, lang: UiLanguage) -> String {
    issue.text(model_language(lang))
}
fn field_name(raw: &str, lang: UiLanguage) -> String {
    match raw {
        "Name" => lang.label("Name", "이름"),
        "Names" => lang.label("Names", "이름 목록"),
        "Role" => lang.label("Role", "역할"),
        "Title" => lang.label("Title", "제목"),
        "Duration" => lang.label("Duration", "시간"),
        "Count" => lang.label("Count", "횟수"),
        "Variable" => lang.label("Variable", "변수"),
        "Values" => lang.label("Values", "값 목록"),
        "Value" => lang.label("Value", "값"),
        "Action" => lang.label("Action", "동작"),
        "Type" => lang.label("Type", "타입"),
        "Operator" => lang.label("Operator", "비교 연산자"),
        "Tolerance" => lang.label("Tolerance", "허용 오차"),
        "Timeout" => lang.label("Timeout", "시간 한계"),
        "Handle" => lang.label("Handle", "핸들"),
        "Path" => lang.label("Path", "경로"),
        // The person lines (FX-ASK2).
        "Question" => lang.label("Question", "질문"),
        "Instruction" => lang.label("Instruction", "지시"),
        other => other,
    }
    .to_owned()
}
