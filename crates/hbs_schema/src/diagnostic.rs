//! The shape of a finding on a document, and the two carriers every decoder uses.

use hbs_text::ByteRange;

use crate::label::spellings;
use crate::name::Name;
use crate::note::LimitNote;
use crate::step::Digest;

/// How much a finding weighs. `Unresolved` is a severity of its own: the line stays as it is
/// and the plan that holds it is refused. A `Hint` points at something worth knowing (a
/// vendor action, design 5) and, like a warning, never stops a plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Unresolved,
    Hint,
}

spellings!(Severity {
    Error => "error",
    Warning => "warning",
    Unresolved => "unresolved",
    Hint => "hint",
});

/// Which check found it: the text alone, the block structure, or the binding to the
/// registry and the DUT profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Syntax,
    Structure,
    Binding,
}

spellings!(Layer {
    Syntax => "syntax",
    Structure => "structure",
    Binding => "binding",
});

/// The fixed name of a kind of finding (`unit-missing`). The crate that reports a kind owns
/// its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiagnosticKind(pub &'static str);

/// Typed data of a finding, for the kinds that carry some.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticData {
    None,
    Limit(LimitNote),
    /// The finding was found against this DUT profile (one a `duts` line lists, or the run's),
    /// with the limit note when the finding is about a limit.
    Profile {
        profile: Name,
        limit: Option<LimitNote>,
    },
    /// The finding is about the `safe_order` of this DUT profile and one role name: the name
    /// the order holds that is no role of the profile, or the role the order leaves out.
    SafeOrder {
        profile: Name,
        role: Name,
    },
    /// The finding names another file of the same input by its digest: the file whose
    /// declaration stands where the finding's own file declares otherwise.
    File {
        input: Digest,
    },
}

/// One finding on one byte range of one document.
///
/// `==` compares severity, layer, kind, range and data. It does not compare `message`: the
/// wording is for people, and tests and reference plans never depend on it.
///
/// The words of a finding are always in both languages (`ux.md` 13.1, package UXR-L3): product
/// code makes a finding only by [`Diagnostic::paired`] and changes its words only by
/// [`Diagnostic::reword`], so `message` is the English and `translation` the Korean. A text from
/// outside the product in a finding (a third-party parser's message, a word a pack wrote) is
/// carried by the type of its words: [`LocalizedText::raw`](crate::language::LocalizedText::raw)
/// or, after its sender's raw marker, [`LocalizedText::raw_marked`](crate::language::LocalizedText::raw_marked).
/// No product code writes the fields: a finding with one text for both languages (`translation:
/// None`) is only ever made by hand in a test (`hbs_cli`'s `tests/language_sources/` holds
/// product code to it). The fields stay public for those tests.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub layer: Layer,
    pub kind: DiagnosticKind,
    pub range: ByteRange,
    /// The English words ([`Diagnostic::paired`]).
    pub message: String,
    /// The Korean words ([`Diagnostic::paired`]). A finding made by hand in a test may hold
    /// another language here, or none.
    pub translation: Option<(crate::language::Language, std::borrow::Cow<'static, str>)>,
    pub data: DiagnosticData,
}

impl Diagnostic {
    /// A finding: its words in both languages (`ux.md` 13.1, UXR-L1, UXR-L3). Every finding a
    /// product crate makes is made here; a text from outside the product is in `text` as
    /// `LocalizedText::raw` or `LocalizedText::raw_marked` makes it.
    pub fn paired(
        severity: Severity,
        layer: Layer,
        kind: DiagnosticKind,
        range: ByteRange,
        text: crate::language::LocalizedText,
        data: DiagnosticData,
    ) -> Diagnostic {
        Diagnostic {
            severity,
            layer,
            kind,
            range,
            message: text.english,
            translation: Some((
                crate::language::Language::Korean,
                std::borrow::Cow::Owned(text.korean),
            )),
            data,
        }
    }

    /// Puts `text` in place of the finding's words, in both languages.
    pub fn reword(&mut self, text: crate::language::LocalizedText) {
        self.message = text.english;
        self.translation = Some((
            crate::language::Language::Korean,
            std::borrow::Cow::Owned(text.korean),
        ));
    }

    /// The words in `language`: the translation when it is in that language, else `message`.
    pub fn message_in(&self, language: crate::language::Language) -> &str {
        match &self.translation {
            Some((for_language, text)) if *for_language == language => text,
            _ => &self.message,
        }
    }
}

impl PartialEq for Diagnostic {
    fn eq(&self, other: &Diagnostic) -> bool {
        // Every field is named, so a field added later cannot be left out unnoticed.
        let Diagnostic {
            translation: _,
            severity,
            layer,
            kind,
            range,
            message: _,
            data,
        } = self;
        *severity == other.severity
            && *layer == other.layer
            && *kind == other.kind
            && *range == other.range
            && *data == other.data
    }
}

impl Eq for Diagnostic {}

/// The result of decoding a [`Tree`](crate::Tree) into a typed model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded<T> {
    pub value: Option<T>,
    pub diagnostics: Vec<Diagnostic>,
}

/// A value with the byte range it was read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spanned<T> {
    pub value: T,
    pub range: ByteRange,
}
