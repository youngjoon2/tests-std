//! The pack manager's part of the bench setup wizard's driver step (package UXR-W3H,
//! `hbs_view_packs.md` 「템플릿과 벤치 설정 마법사」, `ux.md` 2.3): the request that places a
//! shipped template in the project's pack place (`pack.manage` `template`) and the entry to the
//! allow flow of a pack folder. There is no other way to allow for the wizard: [Allow…] fills
//! this panel's folder, inspects it, and leaves the typed pack id and the confirmation to the
//! person, as the panel's own [Allow] does.
use super::*;
use gpui::EventEmitter;
use hbs_station::SessionState;

/// The engine's answer to a template request of [`PacksPanel::place_template`]: the placed
/// pack's state word, or why nothing was placed, each in both languages.
#[derive(Clone, Debug)]
pub struct TemplateAnswer {
    pub folder: Arc<Path>,
    pub answer: Result<LocalizedText, LocalizedText>,
}
impl EventEmitter<TemplateAnswer> for PacksPanel {}

/// The folder of [`PacksPanel::allow_folder`], or of an [Allow] that inspected first (package
/// UXR-W3O), was inspected: its id field waits for the person (the assembly gives it the focus).
#[derive(Clone, Debug)]
pub struct AllowReady {
    pub folder: Arc<Path>,
}
impl EventEmitter<AllowReady> for PacksPanel {}

fn both(make: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    said(make)
}

impl PacksPanel {
    /// Places the shipped template `folder` in the project's pack place: the engine checks
    /// that the folder is one of its product's templates and places it with the install's
    /// checks, never over a folder that is there (`hbs_wire.md` 「UXR-C4」). Placing is not
    /// allowing. The answer comes as [`TemplateAnswer`]; the registry is read again after a
    /// placed template. `Err` says why nothing was asked.
    pub fn place_template(
        &mut self,
        folder: Arc<Path>,
        cx: &mut Context<Self>,
    ) -> Result<(), LocalizedText> {
        // One pack request at a time: a request that waits for the session (this one or the
        // panel's inspection) is not overwritten, and the answer of one does not end the other.
        if self.busy || self.pending_template.is_some() || self.pending_read.is_some() {
            return Err(both(|lang| {
                lang.label("waiting for request response", "요청 응답 대기 중")
                    .into()
            }));
        }
        let project = self
            .project
            .as_deref()
            .and_then(Path::to_str)
            .map(str::to_owned)
            .ok_or_else(|| both(|lang| lang.label("no open folder", "열린 폴더 없음").into()))?;
        let text = folder.to_str().map(str::to_owned).ok_or_else(|| {
            both(|lang| lang.label("UTF-8 path required", "UTF-8 경로 필요").into())
        })?;
        let station = self
            .station
            .clone()
            .ok_or_else(|| both(|lang| lang.label("no engine", "엔진 없음").into()))?;
        let action = PackAction {
            operation: Known::Known(Op::Template),
            folder: text,
            project: Some(project),
            interpreter: None,
            expected: None,
            confirmation: None,
            revoke: None,
            expected_digest: None,
        };
        if station.read(cx).ready_control().is_none() {
            // No session yet: one is opened, as an inspection opens one, and the request goes
            // when it is ready (`PacksPanel::station_event`).
            if !matches!(
                station.read(cx).snapshot().session,
                SessionState::Idle | SessionState::Starting | SessionState::Ended(_)
            ) {
                return Err(both(|lang| {
                    lang.label("no engine session connection", "엔진 세션 연결 없음")
                        .into()
                }));
            }
            if station.read(cx).snapshot().session != SessionState::Starting {
                station
                    .update(cx, |s, cx| s.start_session(cx))
                    .map_err(|e| both(|lang| e.message_in(model_language(lang))))?;
            }
            self.pending_template = Some((folder, action));
            return Ok(());
        }
        self.send_template(folder, action, cx);
        Ok(())
    }
    /// Sends the template request over the ready session; nothing while none is ready.
    pub(super) fn send_template(
        &mut self,
        folder: Arc<Path>,
        action: PackAction,
        cx: &mut Context<Self>,
    ) {
        let Some((_, control)) = self
            .station
            .as_ref()
            .and_then(|s| s.read(cx).ready_control())
        else {
            return;
        };
        self.busy = true;
        self.refresh_buttons(cx);
        cx.notify();
        let reply = control.borrow().manage_pack(&action);
        cx.spawn(async move |panel, cx| {
            let result = reply.await;
            let _ = panel.update(cx, |v, cx| {
                v.busy = false;
                v.refresh_buttons(cx);
                let answer = match &result {
                    Ok(r) => {
                        if let Some(reg) = &v.registries {
                            reg.update(cx, |r, cx| r.reload(cx));
                        }
                        Ok(both(|lang| manager::reported_state_in(lang, &r.state)))
                    }
                    Err(e) => Err(said(|lang| e.detail_in(model_language(lang)))),
                };
                cx.emit(TemplateAnswer { folder, answer });
                cx.notify();
            });
        })
        .detach();
    }
    /// Opens the allow flow of the pack folder `folder` (the wizard's [Allow…]): the folder in
    /// the panel's field and its inspection asked. Once the inspection is shown, [`AllowReady`]
    /// goes out and the message says to type the pack id; [Allow] and its confirmation are the
    /// panel's own, the person's.
    pub fn allow_folder(&mut self, folder: Arc<Path>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = &self.controls else {
            return;
        };
        let text = folder.display().to_string();
        let set = c
            .folder
            .update(cx, |f, cx| f.set_value(&text, w, cx))
            .and_then(|()| c.interpreter.update(cx, |f, cx| f.set_value("", w, cx)))
            .and_then(|()| c.expected.update(cx, |f, cx| f.set_value("", w, cx)))
            .and_then(|()| c.id.update(cx, |f, cx| f.set_value("", w, cx)));
        if let Err(e) = set {
            self.message = Some(said(|lang| e.message_in(lang)));
            cx.notify();
            return;
        }
        // The fields' changes clear the panel's report when their events come: the inspection
        // is asked after them, or its answer would be taken for a stale one.
        cx.defer_in(w, move |panel, _, cx| {
            panel.allowing = Some(folder);
            panel.request(Op::Inspect, cx);
        });
    }
    /// After a report: the folder of [`PacksPanel::allow_folder`] was inspected.
    pub(super) fn allow_inspected(&mut self, cx: &mut Context<Self>) {
        let (Some(folder), Some(report)) = (self.allowing.clone(), self.report.clone()) else {
            return;
        };
        if Path::new(&report.folder) != folder.as_ref() {
            return;
        }
        self.allowing = None;
        self.await_identity(folder, &report.pin.id, cx);
    }
    /// The inspected pack of `folder` waits for its id: the message says to type it and
    /// [`AllowReady`] goes out.
    pub(super) fn await_identity(&mut self, folder: Arc<Path>, id: &str, cx: &mut Context<Self>) {
        self.message = Some(said(|lang| {
            hbs_ui::ui_format!(
                lang,
                "To allow, type the pack id as shown: {id}",
                "허용하려면 팩 id를 그대로 입력: {id}"
            )
        }));
        cx.emit(AllowReady { folder });
        cx.notify();
    }
    /// Gives the focus to the field of the pack id to allow.
    pub fn focus_identity(&self, w: &mut Window, cx: &mut App) {
        if let Some(c) = &self.controls {
            w.focus(&c.id.focus_handle(cx), cx);
        }
    }
}
