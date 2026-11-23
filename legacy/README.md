# legacy

Pre-pivot code and documents, kept only as salvage source material for the
redesign.

- This folder is outside the Cargo workspace (`exclude = ["legacy"]` in the
  root `Cargo.toml`) and outside the gate. Nothing here is built, tested or
  checked, and nothing outside this folder may refer into it.
- Take what the migration plan names (by copying or `git mv`), then rewrite it
  to the new rules. Do not build on it in place.
- What is left:
  - `crates/hbs_agent`, `crates/hbs_knowledge_mcp`, `crates/hbs_view_conversation`:
    the three crates stage 6 brings back (design appendix A);
  - `docs/interfaces/hbs_agent.md`, `docs/interfaces/hbs_knowledge_mcp.md`:
    their two old contracts;
  - `docs/adr/`: the original pre-pivot ADRs, which the current ADRs point to.
- Everything else was deleted at the end of stage 3 (2026-11-23). Its source is
  tag `pre-pivot` (`c23938e`) at the same path without the `legacy/` prefix.
  One exception: the salvaged supervisor files (`salvage/supervisor/`, already
  rewritten as `crates/hbs_testkit/src/supervisor.rs`) lie in that tag under
  the `tests/` folder of the old runner's double crate. Main's history up to
  `b9fdab0` also holds the deleted copies.
- Salvage still owed, read from the tag (`git show pre-pivot:<path>`):
  - `crates/hbs_project/src/conversation/`: the conversation model, for stage 6
    `hbs_assist` and the conversation view;
  - `crates/hbs_plan/src/impact.rs`, `crates/hbs_plan/tests/impact.rs`,
    `crates/hbs_plan/tests/impact_scope.rs`, `crates/hbs_plan/tests/preview.rs`:
    edit impact, for the stage 6 plan comparison;
  - `crates/hbs_doc/src/csv.rs`, `crates/hbs_doc/tests/csv_text.rs`: `CsvText`,
    for the stage 7 export.
- The rest of this folder is deleted in the last migration stage (stage 7).
- The repository state before the move is tag `pre-pivot`.
