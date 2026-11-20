# S2-C decisions (lead, 2026-11-21)

Answers to the open decisions of `plan.md` section 10 (N lane, stage 2). Where this file and the plan differ, this file is right. The plan was written against main `b91c248`; Step 0 of the plan (re-check the `hbs_cli` pins and the adaptation lists) runs on the base of the first contract package, which is main after S1-15, S1-D3, S1-F2, the stage-wide review fixes and the bundle-A freeze.

## 1. Accepted as recommended

OD-1 (a), OD-2 (a), OD-3 (a), OD-5 (a, simulated target only; the guard rules are contract text with process-free cases), OD-6 (a), OD-8 (a), OD-9 (a), OD-10 to OD-19 as recommended, OD-20 (b), OD-21 to OD-33 as recommended, OD-34 (a), OD-35 (a), OD-36 (a), OD-37 (a, named still open), OD-38 as listed, OD-39, OD-40 (a), OD-41 (a) and (i), OD-42 (a), OD-43 as listed, OD-44 (c, still open), OD-45 as listed, OD-46 (a, a precondition of the stage-3 gate), OD-47 (a), OD-48 (b), OD-49 (a), OD-50 as listed, OD-51 (a), OD-52 (a), OD-53 (a), OD-54 (a), OD-55 (a), OD-56 (a, the risk is named at the freeze of bundle B), OD-57 as listed, OD-58 as listed, OD-59 (b, still open), OD-60 (a), OD-61 (the cut of 7.2), OD-62 (a: user pack place not read in stage 2), OD-63 (a), OD-64 (a), OD-65 (a), OD-66 (a), OD-67 (a), OD-68 (b), OD-69 (a), OD-70 (a), OD-71 (a).

## 2. Decided differently or with a condition

- **OD-4 (packs that are not enabled).** (b): in stage 2 a pack whose manifest declares no `run` anywhere contributes its listed files (types, units, group commands) to the catalogue, the static check and a simulated run, whatever its state; the state is carried in the header and shown. A pack with code contributes nothing and is one registry problem with the reason. The design-6.9 sentence "허용된 팩 가운데 …" becomes "쓸 수 있는 팩 가운데 …" and design 4 gains the stage-2 reading; both by ADR 0028. This is a lead decision (design wording, simulated runs only, no code of a pack runs); the owner is informed, not asked. The G lane follows this answer (S2-CG OD-35, OD-39).
- **OD-7 (contract numbers).** 48 is the shell's stage-2 contract and 49 the first runnable app (the G plan's working numbers stay). The command-line and host contract of this plan is **50**. Every brief and document uses these numbers.
- **OD-9.** The rule "a frozen bundle's messages and lines do not change; a later bundle adds methods, lines and optional members; the table argument of the line functions is Rust surface, not bytes" goes into `interfaces.md` 5 by the stage-2 document package and into ADR 0028.

## 3. Owner

- **O1.** The type set is fixed when contract 24 (row d2) merges. Default: five types (supply, relay, debugger, console, can). The lead tells the owner before row d2 starts; the answer only changes the set if the owner asks for another one.
- Nothing else in this plan needs the owner.

## 4. Follow-ups the lead takes before the first contract package

- ADR 0028 (stage-2 contract decisions): OD-4 and 6.9 wording, OD-6 (amends ADR 0027 C4), OD-9, OD-62 (staged delivery of the user pack place), OD-67 (narrows design 7), OD-2 and OD-68 and OD-63 (design 14), design 12's stage-2 table (OD-60, the G plan's OD-1), the new contract numbers 48 to 50.
- A stage-2 document package before the contracts: design 4, 6.9, 7, 12, 14 by ADR 0028; `ux.md` 3 new words (see S2-CG decisions); `interfaces.md` rows 48 to 50 and section 5; the Zed reference sections of the G plan 12 item 1.

## 5. Inputs from the stage-1 stage-wide review (`packages\S1-R\decisions.md`)

- safety-4: the order in which the host's abort path safes the opened roles (it does not know the energize order). Contract 50 states who gives the order (the engine's power order, or reverse open order as the stated fallback-free rule) and tests it.
- arch-3: a run's record has no code-constant bound on its lines and the CLI reads the whole record into memory to fold it. Contract 25 (a bound on samples per window or per run, refused as a diagnostic) or contract 50 (a fold that reads line by line) closes it; the plan names which.
- safety-1 (rejected for stage 1, kept for the gate): the decoder checks only that the type's safe verb exists. Before the stage-3 safety gate a contract states and tests that a safe verb is `de_energize` (or the declared toward-safe class) and takes no arguments.

## 6. Annexes and Step 0 (2026-11-21)

- The annexes `part-lang.md` (A), `part-data.md` (B), `part-proto.md` (C) are in this folder; `part-g.md` is in `..\S2-CG\`. They were rebuilt byte for byte (same sizes) from the planning agents' transcripts after the planning worktree was removed.
- Step 0 (7.1) was done on main `f75f328` by a read-only agent; its report is `step0.md` in this folder. The briefs of S2-C1 to S2-C3 cite it. The plan's "contract 48" for the command line reads "contract 50" everywhere (decision 2, OD-7).

## 7. S2-D1 accepted (2026-11-21)

- ADR 0028 is accepted ("승인" at the merge).
- The design amendments of plan L-1 that S2-D1 did not carry (design 3 safe verbs of `console` and `can`, the end state of a position that sends nothing; design 4 manifest shapes, `program` separator, no manifest `[[unit]]` in stage 2, the not-verified product pack state, the message sketch; design 5 the severity `hint`; design 6.9 corpus positions; design 7 the early stop of `sim.advance` and roles left out of `safe_order`; design 11 line 11 bounded depth; design 14 the type excerpt's groups and events, `hbstudio.toml`, `[role.<r>.limits]`, the image table, `value` and `as`) follow the merged contracts at stage-2 end in one document pass, as ADR 0027 did for stage 1. The contract documents are the norm until then.
- `hbs_record.md` lines 182 and 340 (the spelling of `Int`, `Bool`, `Text` given to contract 24) are corrected by row d3 (S2-C2), which owns `hbs_record` and writes the `as` member of OD-6.
- Design 10 line 31 and `interfaces.md` 3.3 and 3.5 on the timing of the reference sections, and the S2 rows of the `requirements.md` mapping table, go to the stage-2 end document pass.
- The bench `desk3` of design 14 has no `bus` wiring: contract 23 (row d1) decides whether the example bench wires it; until then S3 runs only simulated.
- Separate reviews follow the crate list of ADR 0026: the packages of `hbs_cli`, `hbs_engine`, `hbs_wire`, `hbs_rpc`, `hbs_simhost` get one; `hbs_files` (S2-N8) does not.

## 8. Contract packages: separate reviews and one adaptation (2026-11-21)

- As in stage 1 (`S1-C\decisions.md` 107), a contract package that holds a crate of the ADR 0026 list gets one review of the whole package after its last row, one fix round for accepted defects, no re-review: S2-C1 (`hbs_rpc` 29a), S2-C2 (`hbs_wire` 29b), S2-C3 (engine, simulator host, command line).
- Step 0 item 7.8: if row e2 changes the signatures of `decode_line` and `encode_line`, row e2 also adapts the five calls in `hbs_cli` tests (W-3); S2-C2's scope lists `hbs_cli`.
