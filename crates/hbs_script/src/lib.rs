//! Lossless `.hbtc` source and literal CSV generation (ADR 0014).
//! No IO, command knowledge, execution semantics, editing or import.
//!
//! ```
//! use hbs_script::{Document, WindowOrigin, fixtures};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let source = Document::parse(fixtures::SLOT_WINDOW.as_bytes())?;
//! assert_eq!(source.serialize(), fixtures::SLOT_WINDOW.as_bytes());
//! let generated = source.generate()?;
//! assert_eq!(generated.rows[0].window, WindowOrigin::Slot { line: 3 });
//! assert_eq!(generated.map.csv_to_source[0].source_line, None); // header
//! # Ok(())
//! # }
//! ```

mod generate;
mod model;
mod parse;
mod value;

pub mod fixtures;
pub use generate::*;
pub use model::*;
pub use value::quote_value;

/// Immutable source. All structure is derived; serialization copies the source.
#[derive(Clone, Debug)]
pub struct Document {
    source: String,
    bom: bool,
    lines: Vec<Line>,
    diagnostics: Vec<Diagnostic>,
}

impl Document {
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let text = std::str::from_utf8(bytes).map_err(|error| ParseError::InvalidUtf8 {
            valid_up_to: error.valid_up_to(),
            error_len: error.error_len(),
        })?;
        Ok(Self::from_text(text))
    }

    pub fn from_text(source: &str) -> Self {
        parse::parse(source)
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.source.as_bytes()
    }

    pub fn serialize(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }

    pub fn has_bom(&self) -> bool {
        self.bom
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
