use super::{Caption, Language};
use gpui::SharedString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostMessage {
    english: SharedString,
    korean: SharedString,
    pub login: Option<crate::Agent>,
}
impl HostMessage {
    pub fn render(make: impl Fn(Language) -> String) -> Self {
        let [english, korean] = [Language::English, Language::Korean].map(|l| make(l).into());
        Self {
            english,
            korean,
            login: None,
        }
    }
    pub fn with_source(&self, name: &str) -> Self {
        Self::render(|lang| format!("{name} · {}", self.text(lang)))
    }
    pub(crate) fn into_bodies(self) -> (SharedString, Option<SharedString>) {
        let korean = (self.english != self.korean).then_some(self.korean);
        (self.english, korean)
    }
    pub fn new(label: Caption) -> Self {
        Self::detail(label, "")
    }
    pub fn detail(label: Caption, raw: &str) -> Self {
        let join = |s: &'static str| {
            if raw.is_empty() {
                SharedString::from(s)
            } else {
                format!("{s} · {raw}").into()
            }
        };
        Self {
            english: join(label.english),
            korean: join(label.korean),
            login: None,
        }
    }
    pub fn login(agent: crate::Agent, home: Option<&std::path::Path>) -> Self {
        let mut message = Self::detail(
            Caption::new("vendor CLI login required", "벤더 CLI에서 로그인 필요"),
            &home.map(|p| p.display().to_string()).unwrap_or_default(),
        );
        message.login = Some(agent);
        message
    }
    pub fn text(&self, lang: Language) -> &str {
        match lang {
            Language::English => &self.english,
            Language::Korean => &self.korean,
        }
    }
    pub fn joined(reasons: &[Self]) -> Option<Self> {
        let first = reasons.first()?;
        let join = |lang| {
            reasons
                .iter()
                .map(|e| e.text(lang))
                .collect::<Vec<_>>()
                .join(" · ")
                .into()
        };
        let [english, korean] = [Language::English, Language::Korean].map(join);
        Some(Self {
            english,
            korean,
            login: first.login,
        })
    }
    pub fn unavailable(&self, lang: Language) -> String {
        hbs_schema::language::unavailable(lang, self.text(lang))
    }
}
