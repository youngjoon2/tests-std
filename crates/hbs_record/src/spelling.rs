//! The spelling tables of the closed labels of the record core.
//!
//! Every label has one spelling. The tables are closed: `parse` knows exactly the spellings
//! `as_str` gives, with the same letter case, and nothing near them. A spelling this version
//! does not know is the reader's to keep as written; no label stands in for it.

/// Gives a fieldless label its spelling table: `as_str` and its inverse `parse`, from one list.
macro_rules! spellings {
    ($label:ident { $($variant:ident => $spelling:literal),+ $(,)? }) => {
        impl $label {
            /// The spelling of this label.
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $spelling,)+
                }
            }

            /// The label with exactly this spelling. `None` for every other text.
            pub fn parse(text: &str) -> Option<Self> {
                match text {
                    $($spelling => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use spellings;
