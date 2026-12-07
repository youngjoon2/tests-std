//! The `쓸 파일` step's preview (`ux.md` 2.3 「쓸 파일」): per file its path, kind and whether it
//! is new or changed, then its whole text (a new file) or the line comparison (a changed one),
//! the line that says a bench's schema is raised, and the warning of a `.gitignore` without the
//! local layer's line. Made once when the plan is made, in both languages; render only draws.
use gpui::SharedString;
use hbs_schema::language::LocalizedText;
use hbs_ui::UiLanguage;
use hbs_workspace::{SetupFileChange, SetupFileKind, SetupPlan};

/// The words `make` gives in each window language, English first.
fn both(make: impl Fn(UiLanguage) -> String) -> [SharedString; 2] {
    let text = crate::editor::said(make);
    [text.english.into(), text.korean.into()]
}

pub(super) enum PreviewRow {
    /// A file's head, in English and Korean.
    Head([SharedString; 2]),
    /// A note in English and Korean; `true`: a warning.
    Note([SharedString; 2], bool),
    /// A line of a file's text or of its comparison: the same in both languages.
    Line(SharedString),
}

#[derive(Default)]
pub(super) struct Preview {
    pub rows: Vec<PreviewRow>,
}
impl Preview {
    pub fn of(plan: &SetupPlan, ignore: &Result<bool, LocalizedText>) -> Self {
        let mut rows = Vec::new();
        match ignore {
            Ok(true) => {}
            Ok(false) => rows.push(PreviewRow::Note(
                [
                    ".gitignore has no *.bench.local.toml line · the local bench layer may be committed".into(),
                    ".gitignore에 *.bench.local.toml 줄 없음 · 벤치 로컬 층이 커밋될 수 있음".into(),
                ],
                true,
            )),
            Err(why) => rows.push(PreviewRow::Note(
                both(|lang| {
                    hbs_ui::ui_format!(
                        lang,
                        ".gitignore not read ({}) · the local bench layer may be committed",
                        ".gitignore를 읽지 못함({}) · 벤치 로컬 층이 커밋될 수 있음",
                        why.text(crate::model_language(lang))
                    )
                }),
                true,
            )),
        }
        for file in &plan.files {
            let head = |lang: UiLanguage| {
                let lang = crate::model_language(lang);
                let change = match file.change {
                    SetupFileChange::New => lang.label("New file", "새 파일"),
                    SetupFileChange::Changed { .. } => lang.label("Changed file", "고치는 파일"),
                };
                format!(
                    "{} · {} · {change}",
                    file.path.display(),
                    file.kind.label_in(lang)
                )
            };
            rows.push(PreviewRow::Head(both(head)));
            if file.kind == SetupFileKind::Bench && plan.raised_schema {
                rows.push(PreviewRow::Note(
                    [
                        "This bench is schema = 1 · raised to schema = 2 so the new device's address goes to the local bench layer".into(),
                        "이 벤치는 schema = 1 · 새 장비의 주소를 벤치 로컬 층에 쓰려고 schema = 2로 올림".into(),
                    ],
                    false,
                ));
            }
            match &file.change {
                SetupFileChange::New => rows.extend(
                    file.text
                        .lines()
                        .map(|line| PreviewRow::Line(line.to_owned().into())),
                ),
                SetupFileChange::Changed { lines, .. } => rows.extend(
                    lines
                        .iter()
                        .map(|line| PreviewRow::Line(line.display().into())),
                ),
            }
        }
        Self { rows }
    }
    /// The rows' texts in `lang`, in order.
    pub fn lines(&self, lang: UiLanguage) -> Vec<String> {
        self.rows
            .iter()
            .map(|row| match row {
                PreviewRow::Head(t) | PreviewRow::Note(t, _) => {
                    lang.select(&t[0], &t[1]).to_string()
                }
                PreviewRow::Line(t) => t.to_string(),
            })
            .collect()
    }
}
