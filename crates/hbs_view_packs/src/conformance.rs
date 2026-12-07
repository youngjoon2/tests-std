//! Package UXR-W3O (contract change UXR-C4, ADR 0072 decision 4, `ux.md` 2.4,
//! `hbs_view_packs.md` 「계약 변경 UXR-C4」): the chosen pack's inspection and what goes on from it,
//! the files changed since a pack was allowed, and the conformance test of a pack.
//!
//! Nothing here allows a pack: an allow that inspects first then waits for the pack id the
//! person types and for the confirmation, as any allow does. A conformance test is held against
//! the pack's own simulation; its result always says `실장비 검증 아님`.
use super::*;
use gpui::AnyElement;
use hbs_schema::language::StatusWord;
use hbs_schema::next_step::{self, Pack, Verb};
use hbs_station::{ClientError, PackPin, PackVerification, ReportPlace, ReportState};

type Row = (String, Option<Icon>);

/// A value of a spelling this version does not know.
fn unknown_value(lang: hbs_ui::UiLanguage, raw: &str) -> String {
    format!(
        "{} {raw}",
        StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
    )
}
/// The fixed words that stand with every conformance result.
fn not_on_equipment(lang: hbs_ui::UiLanguage) -> &'static str {
    StatusWord::NotVerifiedOnRealEquipment.label_with(lang.labels())
}
fn is_changed(r: &PackReport) -> bool {
    r.state == Known::Known(ReportState::Changed)
}
/// Why the files changed since the grant are not known, when they are not.
fn files_unknown(lang: hbs_ui::UiLanguage, r: &PackReport) -> Option<String> {
    let why = match &r.changes {
        None => lang.label(
            "this grant holds no digest per file",
            "이 허용 기록에 파일별 다이제스트 없음",
        ),
        // The pack's digest is made of the files': a grant whose files are all the same cannot
        // be another pack's. It is not said that no file changed.
        Some((files, 0)) if files.is_empty() => lang.label(
            "the digests per file of this grant name no change",
            "이 허용 기록의 파일별 다이제스트가 바뀐 파일을 대지 않음",
        ),
        Some(_) => return None,
    };
    let unknown = StatusWord::Unknown.label_with(lang.labels());
    Some(hbs_ui::ui_format!(
        lang,
        "Changed files · {unknown} ({why})",
        "바뀐 파일 · {unknown}({why})"
    ))
}

/// The group `허용 뒤 바뀐 것` of a pack changed since it was allowed, its heading first and the
/// next step (the line of [Allow again…]) last; empty for any other pack.
pub(super) fn changed_rows(lang: hbs_ui::UiLanguage, r: &PackReport) -> Vec<Row> {
    if !is_changed(r) {
        return Vec::new();
    }
    let mut rows = vec![(
        lang.label("Changed since allowed", "허용 뒤 바뀐 것")
            .into(),
        None,
    )];
    if let Some(grant) = &r.grant {
        let (then, now) = (&grant.pin.digest, &r.pin.digest);
        rows.push((
            hbs_ui::ui_format!(
                lang,
                "Pack digest · When allowed {then} · Now {now}",
                "팩 다이제스트 · 허용 때 {then} · 지금 {now}"
            ),
            Some(Icon::Warning),
        ));
    }
    if let Some(unknown) = files_unknown(lang, r) {
        rows.push((unknown, Some(Icon::Warning)));
    } else if let Some((files, omitted)) = &r.changes {
        for file in files {
            let what = match (&file.change, &file.granted, &file.current) {
                (Known::Unrecognized(raw), _, _) => unknown_value(lang, raw),
                (Known::Known(_), Some(_), Some(_)) => lang.label("Modified", "바뀜").into(),
                (Known::Known(_), None, _) => lang.label("Added", "더해짐").into(),
                (Known::Known(_), Some(_), None) => lang.label("Removed", "없어짐").into(),
            };
            let mut line = format!("{} · {what}", file.path);
            if let Some(then) = &file.granted {
                line.push_str(&hbs_ui::ui_format!(
                    lang,
                    " · When allowed {then}",
                    " · 허용 때 {then}"
                ));
            }
            if let Some(now) = &file.current {
                line.push_str(&hbs_ui::ui_format!(lang, " · Now {now}", " · 지금 {now}"));
            }
            rows.push((line, Some(Icon::Warning)));
        }
        if *omitted > 0 {
            let noun = plural(*omitted, "file", "files");
            rows.push((
                hbs_ui::ui_format!(lang, "and {omitted} more {noun}", "외 {omitted}개 파일"),
                Some(Icon::Warning),
            ));
        }
    }
    let id = &r.pin.id;
    rows.push((
        hbs_ui::ui_format!(
            lang,
            "To allow again, type the pack id as shown: {id}",
            "다시 허용하려면 팩 id를 그대로 입력: {id}"
        ),
        None,
    ));
    rows
}
/// The confirmation's line of a pack changed since it was allowed: how many files changed, or
/// that it is not known.
pub(super) fn changed_count(lang: hbs_ui::UiLanguage, r: &PackReport) -> Option<String> {
    if !is_changed(r) {
        return None;
    }
    files_unknown(lang, r).or_else(|| {
        let (files, omitted) = r.changes.as_ref()?;
        let n = files.len() as u64 + omitted;
        let noun = plural(n, "file", "files");
        Some(hbs_ui::ui_format!(
            lang,
            "Changed since allowed · {n} {noun}",
            "허용 뒤 바뀐 파일 · {n}개"
        ))
    })
}
fn plural(n: u64, one: &'static str, many: &'static str) -> &'static str {
    hbs_ui::english_noun(usize::try_from(n).unwrap_or(usize::MAX), one, many)
}

/// The verdict of a conformance test in its own words (never those of a test's verdict alone) and
/// its icon; nothing for a report without one.
fn verdict(lang: hbs_ui::UiLanguage, r: &PackReport) -> Option<Row> {
    let found = r.conformance.as_ref()?;
    Some(match &found.verdict {
        Known::Known(v) if v.passed() => (
            lang.label("Conformance passed", "적합성 통과").into(),
            Some(Icon::Success),
        ),
        Known::Known(_) => (
            lang.label("Conformance failed", "적합성 실패").into(),
            Some(Icon::Error),
        ),
        Known::Unrecognized(raw) => (unknown_value(lang, raw), Some(Icon::Warning)),
    })
}
/// The group `적합성 시험` of a report with a conformance result, its heading first: the fixed
/// words `실장비 검증 아님` whatever the result, the verdict, each failure with its bytes, and the
/// notes of what has no capability line of its own (a code command). Empty for any other report.
pub(super) fn result_rows(lang: hbs_ui::UiLanguage, r: &PackReport) -> Vec<Row> {
    let (Some(found), Some(verdict)) = (&r.conformance, verdict(lang, r)) else {
        return Vec::new();
    };
    let language = model_language(lang);
    let mut rows = vec![
        (lang.label("Conformance test", "적합성 시험").into(), None),
        (not_on_equipment(lang).into(), Some(Icon::Info)),
        verdict,
    ];
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    for f in &found.failures {
        let (vector, step) = (&f.vector, f.step);
        let at = hbs_ui::ui_format!(
            lang,
            "vector {vector} · step {step}",
            "벡터 {vector} · 단계 {step}"
        );
        rows.push((
            format!(
                "{} · {} · {} · {at} · {} · {}",
                f.driver,
                f.device_type,
                f.capability,
                f.detail.kind,
                f.detail.text.text(language)
            ),
            Some(Icon::Error),
        ));
        if let Some(bytes) = &f.sent {
            let bytes = hex(bytes);
            rows.push((
                hbs_ui::ui_format!(lang, "Sent bytes {bytes}", "보낸 바이트 {bytes}"),
                None,
            ));
        }
        if let Some(bytes) = &f.received {
            let bytes = hex(bytes);
            rows.push((
                hbs_ui::ui_format!(lang, "Received bytes {bytes}", "받은 바이트 {bytes}"),
                None,
            ));
        }
    }
    let omitted = found.failures_omitted;
    if omitted > 0 {
        let noun = plural(omitted, "failure", "failures");
        rows.push((
            hbs_ui::ui_format!(lang, "and {omitted} more {noun}", "외 {omitted}건"),
            Some(Icon::Error),
        ));
    }
    let levels = r.inspection.iter().flat_map(|d| &d.verification);
    rows.extend(
        found
            .notes
            .iter()
            .filter(|note| {
                !levels
                    .clone()
                    .any(|v| v.driver == note.driver && v.capability == note.capability)
            })
            .map(|note| (note.text.text(language).to_owned(), None)),
    );
    rows
}
/// The conformance test's notes of the capability `v`, under its level.
pub(super) fn note_rows(
    lang: hbs_ui::UiLanguage,
    r: &PackReport,
    v: &PackVerification,
) -> Vec<Row> {
    let language = model_language(lang);
    r.conformance
        .iter()
        .flat_map(|found| &found.notes)
        .filter(|note| v.driver == note.driver && v.capability == note.capability)
        .map(|note| (note.text.text(language).to_owned(), None))
        .collect()
}
/// `<id> <version>` of the tested pack.
fn tested(pin: Option<&PackPin>) -> String {
    pin.map_or_else(String::new, |pin| format!(" · {} {}", pin.id, pin.version))
}
/// The message line while a conformance test runs.
pub(super) fn running(pin: Option<&PackPin>) -> LocalizedText {
    let pack = tested(pin);
    said(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Conformance test running{pack}",
            "적합성 시험 중{pack}"
        )
    })
}
/// The message line of a conformance test that ended: its verdict with `실장비 검증 아님`, the
/// engine's refusal, or, when its answer was lost, that the outcome is unknown (never a failed
/// test).
pub(super) fn ended(
    pin: Option<&PackPin>,
    result: &Result<PackReport, ClientError>,
) -> LocalizedText {
    let pack = tested(pin);
    said(|lang| {
        let language = model_language(lang);
        let what = lang.label("Conformance test", "적합성 시험");
        match result {
            Ok(r) => match verdict(lang, r) {
                Some((words, _)) => {
                    format!("{what}{pack} · {words} · {}", not_on_equipment(lang))
                }
                // An answer without a result: what the test found is not known.
                None => format!(
                    "{what}{pack} · {}",
                    StatusWord::OutcomeUnknown.label_with(lang.labels())
                ),
            },
            Err(e @ ClientError::Remote(_)) => hbs_ui::ui_format!(
                lang,
                "Pack operation failed · {}",
                "팩 작업 실패 · {}",
                e.detail_in(language)
            ),
            Err(e) => format!(
                "{what}{pack} · {} · {}",
                StatusWord::OutcomeUnknown.label_with(lang.labels()),
                e.detail_in(language)
            ),
        }
    })
}

impl PacksPanel {
    /// A run is in progress, or none: a conformance test is off while one is.
    pub fn set_run_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.run_active != active {
            self.run_active = active;
            self.refresh_buttons(cx);
            cx.notify();
        }
    }
    /// Why the chosen pack's conformance test cannot be asked now, in both languages; `None`
    /// when it can (its folder is inspected first when it was not).
    pub fn conformance_reason(&self, cx: &App) -> Option<LocalizedText> {
        if self
            .controls
            .as_ref()
            .is_none_or(|c| c.folder.read(cx).value().is_empty())
        {
            return Some(said(|lang| {
                lang.label("no pack chosen", "고른 팩 없음").into()
            }));
        }
        let both = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];
        match both.map(|lang| self.action(Op::Test, lang, cx).err()) {
            [Some(english), Some(korean)] => Some(LocalizedText { english, korean }),
            _ => None,
        }
    }
    /// Asks the chosen pack's conformance test, as its button does.
    pub fn test_chosen(&mut self, cx: &mut Context<Self>) {
        self.request(Op::Test, cx);
    }
    /// Why the inspected pack `r` cannot be tested, in `lang`.
    pub(super) fn testable(
        &self,
        r: &PackReport,
        pack: Option<&Pack>,
        a: &PackAction,
        lang: hbs_ui::UiLanguage,
        cx: &App,
    ) -> Result<(), String> {
        if r.place == Known::Known(ReportPlace::Input) && manager::zip_path(&a.folder) {
            return Err(lang
                .label(
                    "a zip is tested after it is installed",
                    "zip은 설치한 뒤에 시험함",
                )
                .into());
        }
        let granted = r.grant.as_ref().and_then(|g| g.interpreter.as_ref());
        if r.inspection.as_ref().is_some_and(|d| d.needs_interpreter)
            && a.interpreter.is_none()
            && granted.is_none()
        {
            let reason = hbs_schema::human_text!(
                "no path of the declared interpreter",
                "선언한 인터프리터의 경로 없음"
            );
            let text = match pack {
                Some(pack) => next_step::interpreter(reason, pack, Verb::Enable),
                None => reason,
            };
            return Err(text.text(model_language(lang)).into());
        }
        if self
            .station
            .as_ref()
            .is_none_or(|s| s.read(cx).ready_control().is_none())
        {
            return Err(lang
                .label("no engine session connection", "엔진 세션 연결 없음")
                .into());
        }
        Ok(())
    }
    /// What an operation that inspected its folder first does with the inspection's answer, now
    /// shown: a conformance test goes on. An allow (or a marking as in development) goes on to
    /// the person: the id field waits for the pack id ([`AllowReady`]), [Allow] and its
    /// confirmation are then theirs. A pack that cannot be allowed says why instead.
    pub(super) fn go_on(&mut self, cx: &mut Context<Self>) {
        let (Some(op), Some(r)) = (self.flow.take(), self.report.clone()) else {
            return;
        };
        if op == Op::Test {
            // Only of the folder that was asked: an answer of another one would be inspected
            // again and again.
            let another = self
                .action(Op::Test, hbs_ui::UiLanguage::English, cx)
                .is_ok_and(|a| a.operation == Known::Known(Op::Inspect));
            if !another {
                self.request(Op::Test, cx);
            }
            return;
        }
        let placed = match &r.place {
            Known::Known(ReportPlace::User) => op == Op::Enable,
            Known::Known(ReportPlace::Project) => true,
            _ => false,
        };
        if !placed || r.inspection.is_none() || r.conflict.is_some() {
            // No confirmation comes of it: each of these refuses the operation.
            self.request(op, cx);
            return;
        }
        self.await_identity(Arc::from(Path::new(&r.folder)), &r.pin.id, cx);
    }
    /// The folder of the pack chosen in the list, as the registry read it.
    fn chosen_folder(&self, cx: &App) -> Option<PathBuf> {
        let (index, place) = self
            .rows
            .borrow()
            .get(self.list.read(cx).selected()?)?
            .pack?;
        let pack = self.registry.as_ref()?.registry.packs().get(index)?;
        self.registries.as_ref()?.read(cx).pack_folder(pack, place)
    }
    /// [Inspect folder] at the head of the details: the chosen pack's folder, without the digest
    /// stated for another input.
    pub(super) fn inspect_chosen(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.chosen_folder(cx);
        let (Some(c), Some(folder)) = (&self.controls, chosen.as_deref().and_then(Path::to_str))
        else {
            self.request(Op::Inspect, cx);
            return;
        };
        if c.folder.read(cx).value() == folder && c.expected.read(cx).value().is_empty() {
            self.request(Op::Inspect, cx);
            return;
        }
        let set = c
            .folder
            .update(cx, |f, cx| f.set_value(folder, w, cx))
            .and_then(|()| c.expected.update(cx, |f, cx| f.set_value("", w, cx)));
        if let Err(e) = set {
            self.message = Some(said(|lang| e.message_in(lang)));
            cx.notify();
            return;
        }
        // After the fields' changes, which clear the last report.
        cx.defer_in(w, |p, _, cx| p.request(Op::Inspect, cx));
    }
    pub(super) fn inspect_chosen_button(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.controls.as_ref()?;
        let lang = self.look.read(cx).snapshot().language;
        let view = cx.weak_entity();
        Some(
            Button::new(
                "pack-inspect-chosen",
                lang.label("Inspect folder", "폴더 검사"),
                &c.inspect_chosen,
                self.look.clone(),
            )
            .compact_padding()
            .disabled_reason(self.reasons[0].clone())
            .on_activate(move |w, cx| {
                let _ = view.update(cx, |p, cx| p.inspect_chosen(w, cx));
            })
            .into_any_element(),
        )
    }
}
