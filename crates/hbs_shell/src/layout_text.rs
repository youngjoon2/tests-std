//! The text form of the version-1 `LayoutState` (contract 48; S2-CG plan 6.2, 6.3 item 11):
//! JSON with the `version` member, decoded into typed structs that refuse unknown and
//! repeated members. Decoding only; a decoded value still goes through
//! `PreparedLayout::prepare`.
