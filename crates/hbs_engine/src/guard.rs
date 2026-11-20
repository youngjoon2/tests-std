//! The guard: the one module that turns a call the engine wants to make into a [`CheckedCall`].
//!
//! The checks of stage 1 are in the description document (section 6). The guard takes the
//! effect classes, the limit-bound parameters and fields and the `requires_fresh` readings from
//! the registry, and the limits from the DUT profile. It never takes them from the plan node.
//! A refused call makes no `CheckedCall`, so it has no serial and no `Effect::Call`.
//!
//! Skeleton: the type and its one way out. The checks are written by the implementation
//! package, here and nowhere else: no other module of the crate can build a `CheckedCall`,
//! because its field is private to this module.

use crate::call::CallParts;

/// A device call that passed the guard.
///
/// It has no public constructor, no `Clone`, no `Default` and no fixture. One checked call can
/// become one request, once: [`CheckedCall::into_parts`] consumes it.
///
/// Nothing outside the guard builds one:
///
/// ```compile_fail,E0451
/// fn forge(parts: hbs_engine::CallParts) -> hbs_engine::CheckedCall {
///     hbs_engine::CheckedCall { parts }
/// }
/// ```
///
/// It cannot be copied:
///
/// ```compile_fail,E0277
/// fn copy(call: &hbs_engine::CheckedCall) -> hbs_engine::CheckedCall {
///     Clone::clone(call)
/// }
/// ```
///
/// It cannot be made from nothing:
///
/// ```compile_fail,E0277
/// fn empty() -> hbs_engine::CheckedCall {
///     Default::default()
/// }
/// ```
///
/// And it is gone once its parts are taken:
///
/// ```compile_fail,E0382
/// fn twice(call: hbs_engine::CheckedCall) {
///     let _first = call.into_parts();
///     let _second = call.into_parts();
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct CheckedCall {
    parts: CallParts,
}

impl CheckedCall {
    /// The content of the call, for encoding. The call is used up.
    pub fn into_parts(self) -> CallParts {
        self.parts
    }
}
