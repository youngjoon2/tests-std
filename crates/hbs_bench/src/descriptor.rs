//! Contract 35: descriptor data and its pure decoding boundary. The decoder never knows a
//! type registry; `hbs_plan` validates these declarations against the selected types.

use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, Name, Nanos, Severity, Spanned,
    Tree, UnitTable,
};
use hbs_text::ByteRange;

use crate::{ParamSchema, template::Template};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub range: ByteRange,
    pub framing: Framing,
    pub channels: Option<Channels>,
    /// Optional transport-specific constants; absence does not select a transport.
    pub transport: Option<TransportSettings>,
    pub settings: Vec<ParamSchema>,
    pub target: Vec<ParamSchema>,
    pub open_effects: Vec<Spanned<OpenEffect>>,
    pub identify: IdentifyDecl,
    pub verbs: Vec<VerbTemplate>,
    pub readings: Vec<ReadingTemplate>,
    /// A consistency assertion only. Safety always executes the type-selected verb.
    pub safe: Option<SafeTemplate>,
    pub kick: Option<Template>,
    pub health: Option<HealthTemplate>,
    pub streams: Vec<StreamTemplate>,
    pub vendor: Vec<VendorVerb>,
    pub sim: Option<SimTable>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Framing {
    pub range: ByteRange,
    pub kind: FramingKind,
    pub terminator: Option<Spanned<String>>,
    pub reply_timeout: Spanned<Nanos>,
    pub command_interval: Option<Spanned<Nanos>>,
    pub opc: bool,
    pub error_drain: Option<Exchange>,
    pub checksum: Option<Checksum>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FramingKind {
    Ascii,
    Scpi,
    HexFrame,
    ModbusRtu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checksum {
    Sum8,
    Xor8,
    Crc16Modbus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Channels {
    pub first: Spanned<u32>,
    pub count: Spanned<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportSettings {
    pub kind: Spanned<Name>,
    /// Explicit constants only; the driver validates the merged transport settings.
    pub values: Vec<(Spanned<Name>, Spanned<SettingAtom>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingAtom {
    Text(String),
    Integer(i128),
    Bool(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenEffect {
    ControlLines,
    Bytes,
    Reset,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentifyDecl {
    None { range: ByteRange },
    Query(Exchange),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exchange {
    pub query: Template,
    pub reply: Template,
    pub map: Vec<WordMap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordMap {
    pub written: Spanned<String>,
    pub value: Spanned<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerbTemplate {
    pub name: Spanned<Name>,
    pub send: Template,
    pub reply: Option<Template>,
    pub map: Vec<WordMap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingTemplate {
    pub name: Spanned<Name>,
    pub exchange: Exchange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeTemplate {
    pub send: Template,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthTemplate {
    pub exchange: Exchange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamTemplate {
    pub name: Spanned<Name>,
    pub start: Template,
    pub stop: Template,
    pub reply: Template,
    pub map: Vec<WordMap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorVerb {
    pub vendor: Spanned<Name>,
    pub action: VerbTemplate,
    pub params: Vec<ParamSchema>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimTable {
    pub per_channel: bool,
    pub state: Vec<(Spanned<Name>, Spanned<SettingAtom>)>,
    pub rules: Vec<SimRule>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimRule {
    pub request: Template,
    pub set: Vec<(Spanned<Name>, Spanned<SettingAtom>)>,
    pub reply: Option<Template>,
    pub map: Vec<WordMap>,
}

/// Closed diagnostic vocabulary for the descriptor decoder, template parser and the host's
/// type check. TOML duplicate keys remain the files layer's existing syntax diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescriptorKind {
    KeyUnknown,
    KeyMissing,
    ValueType,
    WordUnknown,
    ValueOutOfRange,
    KeyConflict,
    TemplateSyntax,
    TemplateLimit,
    TemplateType,
    SafeVerbMissing,
    SafeSendMismatch,
    NotInThisStage,
}

impl DescriptorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::KeyUnknown => "key-unknown",
            Self::KeyMissing => "key-missing",
            Self::ValueType => "value-type",
            Self::WordUnknown => "word-unknown",
            Self::ValueOutOfRange => "value-out-of-range",
            Self::KeyConflict => "key-conflict",
            Self::TemplateSyntax => "template-syntax",
            Self::TemplateLimit => "template-limit",
            Self::TemplateType => "template-type",
            Self::SafeVerbMissing => "safe-verb-missing",
            Self::SafeSendMismatch => "safe-send-mismatch",
            Self::NotInThisStage => "not-in-this-stage",
        }
    }

    pub fn layer(self) -> Layer {
        match self {
            Self::TemplateSyntax => Layer::Syntax,
            Self::TemplateType | Self::SafeVerbMissing | Self::SafeSendMismatch => Layer::Binding,
            _ => Layer::Structure,
        }
    }
}

/// No type lookup and no file read. S3-N5d implements tree and template decoding.
pub fn decode_descriptor(tree: &Tree, units: &UnitTable) -> Decoded<Descriptor> {
    let _ = units;
    stage(tree.root.range)
}

pub(crate) fn stage<T>(range: ByteRange) -> Decoded<T> {
    Decoded {
        value: None,
        diagnostics: vec![Diagnostic {
            severity: Severity::Error,
            layer: Layer::Structure,
            kind: DiagnosticKind(DescriptorKind::NotInThisStage.as_str()),
            range,
            message: "NotInThisStage: descriptor contract body is filled by S3-N5d".into(),
            data: DiagnosticData::None,
        }],
    }
}
