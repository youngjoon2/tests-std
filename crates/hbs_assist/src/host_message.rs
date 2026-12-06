use super::{Caption, Language};
use gpui::SharedString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostMessage {
    english: SharedString,
    korean: SharedString,
    pub login: Option<crate::Agent>,
    /// The index (`SettingKey::index`) of the setting a person changes to fix the reason
    /// (package UXR-FLOW: an agent path that is empty, missing or not a file); `None` when no
    /// setting fixes it.
    pub setting: Option<u8>,
}
impl HostMessage {
    pub fn render(make: impl Fn(Language) -> String) -> Self {
        let [english, korean] = [Language::English, Language::Korean].map(|l| make(l).into());
        Self {
            english,
            korean,
            login: None,
            setting: None,
        }
    }
    /// The message with the setting at `index` that fixes its reason.
    pub fn with_setting(mut self, index: u8) -> Self {
        self.setting = Some(index);
        self
    }
    pub fn with_source(&self, name: &str) -> Self {
        Self::render(|lang| format!("{name} · {}", self.text(lang)))
    }
    /// The words in `lang`, as held.
    pub(crate) fn shared(&self, lang: Language) -> &SharedString {
        match lang {
            Language::English => &self.english,
            Language::Korean => &self.korean,
        }
    }
    /// The bytes the words hold: the two languages, once when they are the same words.
    pub(crate) fn bytes(&self) -> usize {
        let korean = if self.korean == self.english {
            0
        } else {
            self.korean.len()
        };
        self.english.len() + korean
    }
    /// A fault of the agent's transport under `label`: the caption's words in both languages,
    /// then the fault in `hbs_rpc`'s words of it (`Error::said`: its operation, detail, path and
    /// the bytes it kept, an excerpt that is not UTF-8 in hex), the words the engine's console
    /// and the conformance give the same fault (package FU3-KIT K6), after the engine's raw
    /// marker (`ux.md` 13.1: `hbs_rpc` is a crate of the named limit, its words are one English
    /// text). The transport's own `Display` puts English words around them and is not used.
    pub fn transport(label: Caption, fault: &crate::acp::TransportError) -> Self {
        Self::detail_in(label, |lang| Self::rpc_said(lang, fault))
    }
    /// The fault of the agent's transport alone, after the engine's raw marker (the row's
    /// caption names it).
    pub fn transport_fault(fault: &crate::acp::TransportError) -> Self {
        Self::render(|lang| Self::rpc_said(lang, fault))
    }
    fn rpc_said(lang: Language, fault: &crate::acp::TransportError) -> String {
        hbs_schema::language::RawSource::Engine.marked_in(lang, &fault.said())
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
            setting: None,
        }
    }
    /// [`Self::detail`] with the raw words `raw` gives in each language: a raw text that holds a
    /// fixed word of its own (`시스템의 글 없음`, [`io_cause_in`]).
    pub(crate) fn detail_in(label: Caption, raw: impl Fn(Language) -> String) -> Self {
        Self::render(|lang| {
            let raw = raw(lang);
            let label = lang.text(label);
            if raw.is_empty() {
                label.to_owned()
            } else {
                format!("{label} · {raw}")
            }
        })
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
            setting: first.setting,
        })
    }
    pub fn unavailable(&self, lang: Language) -> String {
        hbs_schema::language::unavailable(lang, self.text(lang))
    }
}

/// The cause a failed file step is said with in `lang` (judgment J85, `ux.md` 3): with the
/// system's error code, the system's text without the white space around it (`시스템 오류
/// {code}` when it is empty), the same in both languages; without a code the error is no
/// system's (the standard library's or this app's own English), and the cause is `시스템의 글
/// 없음`, never those words nor the kind's spelling. The system's text stands after the
/// operating system's raw marker (`ux.md` 13.1, package UXR-L3). The rule of `hbs_workspace`'s
/// `document_words::system_text_in`.
pub(crate) fn io_cause_in(lang: Language, failure: &hbs_agent::IoFailure) -> String {
    let Some(code) = failure.raw_os_error else {
        return lang.label("No system text", "시스템의 글 없음").to_owned();
    };
    let message = failure.message.trim();
    if message.is_empty() {
        hbs_schema::human_format!(lang, "System error {code}", "시스템 오류 {code}")
    } else {
        hbs_schema::language::RawSource::Os.marked_in(lang, message)
    }
}
