//! Contract 35's template syntax. Execution belongs to the
//! descriptor driver. Ranges in parts are UTF-8 offsets into `Template::text`, not offsets
//! into an escaped TOML token. `Template::range` locates that whole token in its file.

use hbs_schema::{Decoded, Name, Spanned, Unit, UnitTable};
use hbs_text::ByteRange;

mod parser;

/// Bounds inside a descriptor, independent of the file byte budget in `hbs_files`.
pub const MAX_TEMPLATES: usize = 256;
pub const MAX_PLACEHOLDERS: usize = 64;
pub const MAX_TEMPLATE_BYTES: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    pub text: String,
    pub range: ByteRange,
    pub parts: Vec<Spanned<TemplatePart>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplatePart {
    Literal(String),
    Placeholder { name: Name, format: ValueFormat },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueFormat {
    /// The member's declared type chooses its canonical spelling. No meaning from names.
    Natural,
    /// `dec(precision,unit)`: exact decimal conversion into a declared unit, no rounding.
    Decimal {
        precision: u8,
        unit: Unit,
    },
    /// `hex(width)`: an unsigned integer, exactly this many hexadecimal digits.
    Hex {
        width: u8,
    },
    /// SLCAN t/T prefix and identifier, followed by the DLC-prefixed payload or separate fields.
    SlcanAutoId,
    SlcanId {
        extended: bool,
    },
    SlcanData,
    SlcanDlc,
    SlcanOctets,
    /// `word`: a declared enum word; an explicit table may translate it.
    Word,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateContext {
    Send,
    Reply,
    SimRequest,
    SimReply,
}

/// Pure parsing, without a device type or IO. The host later binds placeholder names.
pub fn parse_template(
    text: &str,
    range: ByteRange,
    context: TemplateContext,
    units: &UnitTable,
) -> Decoded<Template> {
    parser::parse(text, range, context, units)
}
