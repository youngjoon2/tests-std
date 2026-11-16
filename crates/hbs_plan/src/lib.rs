//! Pure Studio planning: no execution, elapsed-time prediction, IO, or name heuristics.
//! See `docs/interfaces/hbs_plan.md` for the proposed interface and uncertainty policy.

mod calculate;
mod model;
mod row;
mod window;

pub use calculate::calculate;
pub use model::*;
