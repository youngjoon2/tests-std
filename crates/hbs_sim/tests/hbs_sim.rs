//! Integration tests of contract 44 (pure part): the world of the reference tables of
//! `docs/interfaces/hbs_sim.md` section 13 (the start, the calls of the scenarios, the timing
//! of the rule, the answers that are not `Done`, the worlds that cannot be built and the times
//! that cannot be settled), behaviours on hand-built types and models that the tables do not
//! show, the bound on settling at one instant, the bound on the change instants one advance
//! passes, the property tests of section 14, the listed traits and public fields of the plain
//! types, the list of the error variants, and the facts of the type and model fixtures that
//! the reference tables are written from.
//!
//! And for contract 24 (sections 13.6 to 13.14 and 14.1): the new surface of the world (the
//! event types, `opened`, the event queue), the world `E` of the five std twins with the
//! example model, the pulse block, the ratings, the tables and the mask, the demo twin, the
//! checks of `World::new` on the new forms, the calls, conditions and model texts of contract
//! 24, the events and their bound, the next change instant, and the facts of the std types and
//! the example model that the reference tables are written from; and the answer of a rating
//! refusal (section 2.2, package S2-C3 row j0).
//!
//! And for contracts 24 and 44 widened (section 28, contract row S3-C1 d): the fault plan as a
//! value, plan validation and per-call faults, no fault ahead in a world `World::new` builds
//! (`faults`), and the exported bound of one advance (`activations`).
//!
//! And for package FX-TWIN (sections 5.6 and 6.5): the model's answer rules, which answer each
//! call of a twin's verb (`answer_rules`), and the further cases of a twin reading, with which a
//! supply twin reads its limit (`reading_cases`). And for package FX-STD7: the supply of the std
//! pack this build ships (0.7.1, whose supply file is the one of 0.7.0), which reads its limit
//! and trips on the current that flows (`shipped_supply`).
//!
//! And for contract change P3-C1 (package P3-N2T): the twin's sessions and aggregate primitives
//! (`sessions`).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod activations;
mod answer_rules;
mod answers;
mod conditions_s2;
mod demo_twin;
mod events;
mod faults;
mod hand_built;
mod model_texts;
mod next_change;
mod premises;
mod premises_s2;
mod properties;
mod pulse;
mod rating_reply;
mod ratings;
mod reading_cases;
mod refusals;
mod s2_surface;
mod scenarios;
mod sessions;
mod settling;
mod shipped_supply;
mod start;
mod support;
mod support_s2;
mod surface;
mod tables;
mod timing;
mod twin_calls;
mod twin_forms;
mod world_e;
