//! Reading a document into nodes.

use hbs_text::TextDocument;

use crate::kind::stage_stub;
use crate::node::Script;

/// Reads a document. It has no failure: a line that cannot be read is a node with a
/// diagnostic.
///
/// The skeleton reads nothing: it answers with no node and the one diagnostic of the stage
/// kind, which is an error, so nothing downstream takes the result for a readable script.
pub fn parse(_document: &TextDocument) -> Script {
    Script {
        nodes: Vec::new(),
        diagnostics: vec![stage_stub("hbs_script::parse")],
        indent_unit: None,
    }
}
