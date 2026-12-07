//! The source a run ran (package UXR-T1; `ux.md` 7.2 「멈춘 까닭」): the text of each test and group
//! file among a run's inputs, held by its digest. A text is the run's only when its bytes have the
//! digest the run started with: a document edited since, or a file written since, gives none.

use crate::disk::read_document;
use crate::{DocumentId, Documents, kind_of};
use hbs_files::FileKind;
use hbs_schema::{Digest, StepRef};
use hbs_text::TextDocument;
use std::path::Path;
use std::sync::Arc;

/// Where the texts of a run's inputs may be, taken on the foreground when the run is first seen
/// ([`RunTextSources::capture`]): the inputs, and the texts of the documents open then.
pub struct RunTextSources {
    inputs: Vec<(Arc<Path>, Digest)>,
    open: Vec<Arc<TextDocument>>,
}

impl RunTextSources {
    /// Takes the test and group files of `inputs` and the texts of the open ones. Nothing is
    /// read and no text is copied.
    pub fn capture(
        documents: &Documents,
        inputs: impl IntoIterator<Item = (Arc<Path>, Digest)>,
    ) -> RunTextSources {
        let mut kept: Vec<(Arc<Path>, Digest)> = Vec::new();
        for (path, digest) in inputs {
            if kind_of(&path) == FileKind::Test && !kept.iter().any(|(_, held)| *held == digest) {
                kept.push((path, digest));
            }
        }
        let text = |id: DocumentId| {
            let document = documents.snapshot(id)?;
            (kind_of(&document.path) == FileKind::Test).then(|| document.text.clone())
        };
        RunTextSources {
            open: documents.ids().into_iter().filter_map(text).collect(),
            inputs: kept,
        }
    }

    /// Blocking: the texts with the run's bytes, an open document's first, else the file's as
    /// it is on disk now. Run it on the background executor.
    pub fn read(self) -> RunTexts {
        let open: Vec<(Digest, Arc<TextDocument>)> = self
            .open
            .into_iter()
            .map(|text| (hbs_files::digest(text.as_bytes()), text))
            .collect();
        let texts = self
            .inputs
            .into_iter()
            .filter_map(|(path, digest)| {
                if let Some((_, text)) = open.iter().find(|(held, _)| *held == digest) {
                    return Some((digest, text.clone()));
                }
                // A file that cannot be read now has no text of the run: its lines say so.
                let text = read_document(&path).ok()?;
                (hbs_files::digest(text.as_bytes()) == digest).then(|| (digest, Arc::new(text)))
            })
            .collect();
        RunTexts { texts }
    }
}

/// The texts of a run's test and group files whose bytes are the run's.
#[derive(Clone, Debug, Default)]
pub struct RunTexts {
    texts: Vec<(Digest, Arc<TextDocument>)>,
}

impl RunTexts {
    /// The text of the run's input `digest`; `None` when no file had those bytes.
    pub fn text(&self, digest: &Digest) -> Option<&Arc<TextDocument>> {
        self.texts
            .iter()
            .find(|(held, _)| held == digest)
            .map(|(_, text)| text)
    }

    /// The source of the line of `step` as the run read it, without its indent; `None` when its
    /// text is not held or has no such line.
    pub fn line(&self, step: &StepRef) -> Option<&str> {
        let text = self.text(&step.input)?;
        let row = usize::try_from(step.line).ok()?.checked_sub(1)?;
        text.text(text.lines().get(row)?.content).map(str::trim)
    }
}
