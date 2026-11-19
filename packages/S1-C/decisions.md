# S1-C: lead decisions on the stage-1 contract plan

- Decided by the lead session on 2026-11-19, after reading `plan.md` (final, after four critiques).
- `plan.md` marks every point the design does not decide as **[OD-n]** and assumes its recommendation in the rest of the text. This file settles them. Where this file and `plan.md` differ, this file wins. Where `plan.md` and the design differ on a point not listed here, stop and report.

## 1. Accepted as recommended

All open decisions of `plan.md` section 8 are accepted with the recommended option:

OD-1 (b), OD-2 (a), OD-3 (section 1.2), OD-4 (a), OD-5 (3.8), OD-6 (a), OD-7 (a), OD-8 (a), OD-9 (a), OD-10 (a now, the scan change before the freeze), OD-11 (contract 19), OD-12 (2.3), OD-13 (3.10), OD-14 (3.7), OD-15, OD-16, OD-17, OD-18 (a), OD-19, OD-20, OD-21, OD-22 (a), OD-23 (a), OD-24 (b), OD-25, OD-26, OD-27, OD-29, OD-31 (a), OD-32 (a), OD-33 (3.8), OD-34 (a), OD-35 (a), OD-36 (a), OD-37 (a), OD-38 (a), OD-39 (the TOML 1.0 line if it is in the Windows graph; otherwise report before choosing), OD-40, OD-41 (unknown field: (a); freeze scope as listed), OD-42, OD-43 (a), OD-44, OD-45.

OD-30 is left to the G-lane contract package.

## 2. Notes that bind the contract authors

1. **OD-14, cleanup failure.** The verdict and the exit code do not change. The failure must still be visible without opening the record: the stdout line of a test whose `cleanup_failed` is true carries the fixed words `정리 실패` after the verdict word (contract 21 states the exact form, and a test asserts it exactly).
2. **OD-18, simulator termination.** `Cooperative` in stage 1. The description document of contract 44 states that a simulator host has no device to protect and that contract 31 (`SafeOnEof`, stage 3) decides whether a host that does not exit is ended after the real-time limit. Nothing in stage 1 kills it.
3. **OD-13, design example.** The record line shapes of `plan.md` 3.10 are the norm. The lead amends the printed verdict line of design chapter 14 when the contracts are merged; contract authors do not edit `docs\design\`.
4. **OD-23, wave order.** The wave table of `plan.md` 7.2 replaces the stage-1 wave table of design chapter 12. The lead amends the design when the contracts are merged.
5. **OD-32, scaffold first.** The scaffold is step one of this package, not a package of its own. All of S1-C is one package on one branch (`pkg/S1-C`), worked row by row (plan 7.1), with one commit per row.
6. **OD-37.** The device-connection intake rule is written into `docs\interfaces\hbs_rpc.md` by the contract-20 unit. The lead amends `docs\architecture\interfaces.md` section 4.10.
7. **OD-24 and OD-10, tools.** The gate rule for fixture paths, the feature-free build step and the wire-field scan change are tools packages by the lead; they are not part of S1-C. S1-C only adds the feature, its forwarding and the 16 names.
8. **Contract 47.** `hbs_testkit` is delivered working by its unit (bounded supervisor from the salvaged source, replay peer), with its tests. It is carried code, not a skeleton: the process tests of the stage-1 packages run under it.

## 3. Gate facts decided after the plan was written

The text scan of the gate (package S0-4b, merged before S1-C starts) reads every file outside `legacy\` this way:

- A file with a byte order mark is text in that encoding. If it cannot be decoded, the `scans` stage fails and names the file.
- A file without a byte order mark that holds a NUL byte is binary. It is not read.
- A file with neither must be valid UTF-8, or the `scans` stage fails and names the file. There is no exemption list.

So a fixture file under `fixtures\` is valid UTF-8 (with or without BOM, any line ends), or it holds a NUL byte. A case that needs bytes that are not UTF-8 is written as a byte literal in test code (`AGENTS.md` section 7), not as a file.

## 4. What the lead does around this package (not the agents)

- Policy and ledger follow-ups listed in `plan.md` section 6 under "Document follow-ups for the lead".
- Design amendments: chapter 12 (stage-1 wave table, contract list), chapter 14 (verdict line, the type-file and simulation-model keys of OD-3 and OD-4), and a decision record for them.
- `docs\architecture\interfaces.md`: contract states and the widening rows of OD-42.

## 5. OD-39 settled after the scaffold measured both versions (2026-11-19)

Neither version of `toml_edit` is in the Windows graph today: the lock holds both only for other targets or build paths.

- Decision: the TOML 1.0 line. `toml_edit = { version = "=0.22.27", default-features = false, features = ["parse"] }` in the root `[workspace.dependencies]`, used by `hbs_files` only.
- Reason: hbstudio's TOML files (DUT profiles, simulation models, type files, pack manifests) are also read by pack authors' own tools, and the standard-library readers they use accept TOML 1.0. A file that hbstudio accepts must be readable there. TOML 1.1 is a superset of 1.0, so moving to it later breaks no file; moving back would. The owner default O4 approves `toml_edit` as a parse-only dependency, so the `display` feature is not enabled; editing is done by range patches on the text (design 11, `hbs_files`).
- Cost accepted: three or four packages new to the Windows graph (`toml_edit` 0.22.27, `toml_datetime` 0.6.11, `winnow` 0.7.15, and `toml_write` 0.1.2 only if `parse` alone still pulls it), licences MIT or MIT OR Apache-2.0.
- If `features = ["parse"]` alone does not give the parser with spans that contract 16 needs, do not widen the features silently: report what is missing.
