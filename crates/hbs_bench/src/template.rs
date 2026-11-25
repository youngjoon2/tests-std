//! Contract 35's template syntax. Execution belongs to the
//! descriptor driver. Ranges in parts are UTF-8 offsets into `Template::text`, not offsets
//! into an escaped TOML token. `Template::range` locates that whole token in its file.

use hbs_schema::{Decimal, Decoded, Name, Spanned, Unit, UnitTable};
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
    /// With `register`, the quantity is one fixed-width binary integer of a binary frame
    /// instead of decimal text: `reg(type,[byte order,][word order,]step)`. Then `unit` is
    /// the step's unit and `precision` the step's scale, the scale of every value read.
    Decimal {
        precision: u8,
        unit: Unit,
        register: Option<Register>,
    },
    /// `hex(width)`: an unsigned integer, exactly this many hexadecimal digits.
    Hex {
        width: u8,
    },
    /// `reg(type,[byte order,][word order])`, a register without a step: an integer as one
    /// fixed-width binary integer of a binary frame, signed or not, in the declared orders
    /// (32.3.1). The integer is the count itself; there is no scale and no unit.
    Integer {
        layout: RegisterLayout,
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

/// A quantity carried as one binary integer (contract 35, 32.3.1). A count `n` is the
/// quantity `n × step` in the format's unit, exactly. A value that is no whole count, or a
/// count outside the width, is refused before any byte is sent; nothing is rounded or cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Register {
    /// The width, sign and orders of the count on the wire.
    pub layout: RegisterLayout,
    /// One count in the format's unit. Above zero.
    pub step: Decimal,
}

/// One binary integer of a register on the wire (32.3.1): its width, its sign and the orders
/// of its bytes and 16-bit words. The integer is written most significant byte first, then
/// a least significant word first reverses the words and a least significant byte first
/// swaps the two bytes of every word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterLayout {
    pub width: RegisterWidth,
    /// Two's complement when set, otherwise unsigned.
    pub signed: bool,
    /// The order of the two bytes of each 16-bit word. `None` exactly for 8 bits.
    pub byte_order: Option<Order>,
    /// The order of the 16-bit words. `Some` exactly for 32 and 64 bits.
    pub word_order: Option<Order>,
}

impl RegisterLayout {
    /// The orders the width needs and no other: a byte order from 16 bits, a word order from
    /// 32 bits. A layout built by hand is not valid because it exists.
    pub fn consistent(&self) -> bool {
        let words = matches!(self.width, RegisterWidth::Bits32 | RegisterWidth::Bits64);
        self.byte_order.is_some() == (self.width != RegisterWidth::Bits8)
            && self.word_order.is_some() == words
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterWidth {
    Bits8,
    Bits16,
    Bits32,
    Bits64,
}

impl RegisterWidth {
    pub fn bytes(self) -> usize {
        match self {
            Self::Bits8 => 1,
            Self::Bits16 => 2,
            Self::Bits32 => 4,
            Self::Bits64 => 8,
        }
    }
}

/// Which part comes first on the wire: the more significant or the less significant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    MostSignificantFirst,
    LeastSignificantFirst,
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
