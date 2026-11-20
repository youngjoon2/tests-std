//! The two numbers the service hands out: documents and open requests.

/// One open document of one [`Documents`](crate::Documents).
///
/// The service chooses the value; there is no public constructor. An id is never reused in
/// one `Documents`, also not after its document was closed. Ids of two `Documents` values mean
/// nothing to each other.
///
/// ```compile_fail
/// let id = hbs_workspace::DocumentId(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocumentId(u64);

impl DocumentId {
    /// The id with this raw value.
    ///
    /// Inside the crate only: the service numbers its documents, and the fixtures build the id
    /// of a snapshot that no service holds. `src/fixtures/` calls it, so the implementation
    /// package keeps this name and signature.
    #[cfg_attr(
        not(feature = "fixtures"),
        expect(
            dead_code,
            reason = "until open is filled in, only the fixtures build document ids"
        )
    )]
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }
}

/// The number [`Documents::open`](crate::Documents::open) answers with. The one
/// `DocumentEvent::Opened` or `DocumentEvent::OpenFailed` that ends the request carries it.
///
/// There is no public constructor. A number is never reused in one `Documents`.
///
/// ```compile_fail
/// let request = hbs_workspace::OpenRequest(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpenRequest(u64);
