# S2 contract plan, part Data: contracts 23, 24, 26, 30

- Author role: planning agent for the lead session (stage 2, N lane). Nothing here was built or run. Statements about the present code come from reading the contract documents, `tools\policy\*`, the manifests and the listed sources at main `b91c248`.
- Input read: design 00 to 05, 06 (6.2 to 6.4, 6.8, 6.11), 07, 11 to 15; `docs\architecture\interfaces.md`, `quality-rules.md`, `dependencies.md`; `tools\policy\layers.json`, `wire-fields.txt`, `wire-keys.txt`, `tools\README.md` (scans, fixture paths, adding a crate); `docs\process\lead.md` 3 to 5, `workflow.md` 4; ADR 0024 to 0027; `docs\interfaces\hbs_bench.md`, `hbs_files.md`, `hbs_catalog.md`, `hbs_sim.md`, `hbs_schema.md`, and the deferral rows of `hbs_record.md`, `hbs_wire.md`, `hbs_cli.md`, `hbs_plan.md`, `hbs_engine.md`; `packs\std\`, `fixtures\`; the stage-1 plans and decisions (`packages\S1-C`, `packages\S1-CG`).
- Output: what contracts 23 (TOML schemas), 24 (type files with twins, twin model), 26 (registry snapshot) and 30 (demo pack, part 1) must fix, the wave packages that implement them, the manifest and policy changes, and the follow-ups.
- Every point the design does not decide is marked **[OD-D-n]** and listed in section D-10 with options, impact, recommendation and what it blocks. The rest of the text assumes the recommendation. Where a recommendation contradicts a sentence of the design, the entry says "design change".
- Sources are cited as [design N], [bench.md n] (= `docs\interfaces\hbs_bench.md` section n), [files.md n], [catalog.md n], [sim.md n], [schema.md n], [S1-C plan n], [S1-C dec n] (= `packages\S1-C\decisions.md` section n), [QR id] (= `quality-rules.md` rule).

## D-0. Conventions

The conventions C-1 to C-7 of [S1-C plan 0] hold unchanged (skeleton rule, fixture rule, scenario ids, data embedding, plain data, gate naming limits, one subset marker). This part adds:

**D-C1 Widening a crate that already works.** The four crates of this part (`hbs_bench`, `hbs_files`, `hbs_catalog`, `hbs_sim`) are implemented for the stage-1 subset. A contract commit of stage 2:

- adds the new types, fields, enum variants and signatures;
- gives every new function a body that returns the stage stub: the error variant `NotInThisStage` for a `Result`, or one diagnostic whose kind is `NotInThisStage` for a `Decoded<T>` (C-1);
- keeps every stage-1 behaviour and every stage-1 test green: a decoder that meets a key which stage 2 adds, and which was `not-supported-yet` in stage 1, answers the stage stub diagnostic for that key until the wave package fills it. So after the contract commit no stage-2 key is decoded with a part ignored, and none is decoded yet;
- removes nothing. The variants `BenchKind::NotSupportedYet` and `CatalogKind::NotSupportedYet` are removed by the wave packages S2-D2 and S2-D1 (C-7: "removed by the contracts that widen the subset"). Their removal has no mechanical check today ([S1-C plan OD-45]); see follow-up F-9.

**D-C2 New fields on plain structs. [OD-D-17]** `DutProfile`, `Role`, `SimModel`, `DeviceType`, `Verb`, `Param`, `Reading`, `ReadingField`, `Twin` and their parts have public fields and are built as struct literals in the fixtures and tests of `hbs_bench`, `hbs_catalog`, `hbs_plan`, `hbs_record`, `hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli`. A new field breaks every such literal. The contract package therefore:

- adds all new fields of contracts 23, 24 and 26 in one step per crate (first unit of each crate), with the "nothing declared" value in every existing literal (empty list, `None`), and has `path` entries for the `src/**` and `tests/**` of the downstream crates for this mechanical edit only;
- adds to `hbs_bench::fixtures` and `hbs_catalog::fixtures` one minimal builder per struct (`fixtures::role(name, type_name)`, `fixtures::verb(name, effect)`, ...) that returns the value with nothing declared. Stage-2 test code builds values by calling the builder and assigning fields, so the next widening breaks no test.

**D-C3 Hand references only where a border is crossed (ADR 0026, decision 3).** The contract writes by hand: the data files other crates read, their digests, the model values downstream crates need (`hbs_bench::fixtures`, `hbs_catalog::fixtures`), and the scenario references of the demo project. Cases that close inside one crate (decode findings, wiring tables, patch properties, image byte cases, twin tables) are written by the wave package as tests from the description document. The description document carries the tables those tests are written from.

**D-C4 Stage-2 data folder.** Everything that exists only for tests of stage 2 lives under `fixtures/s2/`. Product data stays where the product ships it (`packs/std/`). `fixtures/README.md` gets the rows of section D-6 (edited by the contract package).

**D-C5 TOML key names and the wire scan.** A decoder names TOML keys as Rust string literals. `tools\policy\wire-fields.txt` refuses, outside `crates\hbs_wire\`, any literal equal to one of its names (today: `manifest_sha256 deadline_ms delay_ms grace_ms to_ns delivered_through_ns started_utc input_digest sim_model limit_kind endpoints ratings stored refusal below_min exceeded`). So no TOML key of contracts 23 and 24 is one of those words: this plan writes `rating` and `endpoint` (singular). The names bundle B adds to that file (contract 29) must be checked against the keys of this part before either is merged (follow-up F-6). Names in `wire-keys.txt` are refused only as JSON keys and stay free as TOML keys (`driver`, `address`, `settings`, `target`, `groups`, `unit`).

**D-C6 Order between contracts of this part and of the other parts.**

| This part needs merged first | Why |
|---|---|
| contract 22's widening of `hbs_schema` (value types `bytes address path image`, the device-type-name parameter type) and of `hbs_script` (reading arguments, `contains`, `matches`, `$` operands, groups with `param`) | type files declare parameters of those types; `[identify]` conditions carry reading arguments; pack command files are parsed scripts; the demo test uses the full grammar |
| contract 29's event shapes (bundle B) and the record lines for events | only for the demo scenario references of contract 30 (unit row h in D-7) |
| contract 25's plan nodes for group expansion | only for the plan fixture of the demo scenario (row h) |

Contracts 23, 24 and 26 themselves need only contract 22's `hbs_schema` and `hbs_script` skeletons.

## D-1. The data of stage 2

### D-1.1 What must load

Stage 2 must load, check and run in simulation: the scenarios S1, S2, S3 of [design 6.11], the example project of [design 14], and a project that uses a pack the product does not know (ACC-2.2, ACC-2.5, ACC-2.6). From that follows what the data contracts must carry:

| Need | From | Contract |
|---|---|---|
| five std types with twins and a `raw` endpoint: `supply@1` with its groups, `relay@1`, `debugger@1`, `console@1`, `can@1` | [design 3] table, O1 default (ADR 0024 B) | 24 |
| a pack manifest for `std`; the fixed list `types\supply.type.toml` of `hbs_cli` disappears | [S1-C plan OD-7], [catalog.md 8] | 23 (schema), 24 (the std file) |
| DUT profile: every key of [design 14] (`extends features safe_order pause_limit allow_unguarded identify image var`, `[limit.*]`, role keys `switches safe flash_regions target`) | [bench.md 9] | 23 |
| simulation model: `emit` (console line, frame), memory values | [design 7] "콘솔 줄이나 전류 소모나 메모리 값", [bench.md 9] | 24 |
| bench file, wiring, rating intersection, safety fingerprint | [design 2], [design 14], [design 7], [bench.md 9] | 23 |
| project file `hbstudio.toml` (pins) | [design 2], [design 4] "버전" | 23 |
| pack discovery in three places, conflict report | [design 4] "위치", PCK-4 | 23 |
| range patches with edit locality, excerpts on errors, image segment reader | [design 12] stage 2 wave 2, ACC-2.3 | 23 |
| registry snapshot: types, members, commands, packs, units, search, generation | [design 5], [design 11] | 26 |
| a namespaced type with a twin, a pack unit, a group command, outside the product | [design 12] "바깥 팩 fixture", PCK-11 | 30 |

### D-1.2 Files this part writes (data)

Owner = the contract whose unit writes the file. All are LF without BOM unless stated ([fixtures README] rule 5). No file holds a real port, address, serial or user path: addresses are `192.0.2.0/24`, `localhost` or the invented `EXAMPLE0001` forms of [design 14].

| Path (repository) | Owner | Content |
|---|---|---|
| `packs/std/pack.toml` | 24 | manifest of the std pack: six `[[type]]` entries, no driver, no command |
| `packs/std/types/supply.type.toml` | 24 | widened: groups, event `trip`, rating, the keys of D-3 (the file keeps `type = "supply@1"`) |
| `packs/std/types/relay.type.toml`, `debugger.type.toml`, `console.type.toml`, `can.type.toml`, `raw.type.toml` | 24 | new, D-3.3 |
| `fixtures/s2/example/hbstudio.toml` | 23 | project file of the [design 14] example **[OD-D-1]** |
| `fixtures/s2/example/duts/ecu_a.dut.toml`, `ecu_b.dut.toml` | 23 | [design 14] text; `ecu_b` extends `ecu_a` |
| `fixtures/s2/example/duts/ecu_a.sim.toml` | 24 | [design 14] rule (with `emit`) plus the memory rules S2 needs |
| `fixtures/s2/example/benches/desk3.bench.toml` | 23 | [design 14] text |
| `fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml`, `relay8.driver.toml` | 23 | [design 14] text. The descriptor is a listed file whose bytes are digested; its content is contract 35 |
| `fixtures/s2/example/build/ecu_a/app.elf`, `build/ecu_b/app.elf` | 23 | hand-made minimal ELF32 files (bytes written explicitly; they hold NUL bytes, so the gate treats them as binary) |
| `fixtures/s2/demo/**` | 30 | the demo project with the pack `demo` (D-5) |
| `fixtures/s2/digests/data.txt` | 23, 24, 30 | first line `hbs-digests 1`; a line per file above (each owner writes its own lines in its own unit; the file is created by the first unit) |

The test and command files of the example project (`fixtures/s2/example/tests/boot.hbt`, `commands/power.hbt`) and the S1 to S3 files belong to contract 22's corpus. The two parts share the folder `fixtures/s2/example/` with disjoint paths; the lead confirms the folder name with the script part (follow-up F-1).

The bench `desk3` names the drivers `rigol.dp800`, `lauterbach.trace32` and `std.console`. No stage-2 pack declares them. The file is a decode reference; a static wiring check against the stage-2 registry reports those three devices as "driver not in the registry", which is the honest answer and is asserted as such.

## D-2. Contract 23: the full TOML schemas (`hbs_bench`, `hbs_files`)

- **Crates:** `hbs_bench` (pure, tier 3; deps `hbs_text`, `hbs_schema`, grant `hbs_script`; unchanged), `hbs_files` (IO; today `hbs_text`, `hbs_schema`, `toml_edit`, `sha2`; gains `hbs_script`, `hbs_catalog`, `hbs_bench` as normal dependencies for pack loading, D-8).
- **Documents:** `hbs_bench.md` and `hbs_files.md` are widened in place (contract 16 becomes "16 and 23").
- **Covers:** every schema of [design 14] except the descriptor file (contract 35) and the content of a type file (contract 24): DUT profile, bench file, project file, pack manifest. Role resolution, limits, wiring, rating intersection, safety fingerprint. In `hbs_files`: project and pack discovery, pack loading, range patches, excerpts, image segments.

### D-2.1 `hbs_bench`: public surface (sketch)

`S` = stage stub in the skeleton commit. Unmarked functions are plain accessors, real at contract time with a test.

```rust
// ---- DUT profile ([design 2], [design 14]) ----
pub struct DutProfile {
    pub name: Name,
    pub extends: Option<Spanned<Name>>,                 // as written in the leaf file
    pub sim: Option<Spanned<String>>,
    pub procedures: Option<Spanned<String>>,            // [OD-D-4]
    pub features: Vec<Name>,
    pub safe_order: Vec<Name>,                          // role names; empty = not declared
    pub pause_limit: Option<Quantity>, pub idle_limit: Option<Quantity>,   // [OD-D-8]
    pub allow_unguarded: Vec<UnguardedRef>,             // [OD-D-8]
    pub identify: Vec<Condition>,                       // [identify] check = [..]
    pub rails: Vec<Rail>, pub limits: Vec<Limit>, pub roles: Vec<Role>,
    pub images: Vec<Image>, pub vars: Vec<Var>,
    pub inherited: Vec<Inherited>,                      // which top-level items came from an ancestor
}
pub struct Limit { pub name: Name, pub min: Option<Quantity>, pub max: Quantity }           // [limit.<name>]
pub struct Role { pub name: Name, pub type_name: TypeName, pub needs: Vec<Name>, pub feeds: Option<Name>,
    pub switches: Option<Name>, pub limits: Vec<RoleLimit>,                                  // [OD-D-3]
    pub safe: Option<Spanned<Name>>,                    // the role's safe position word (relay: open | closed; debugger: leave | halt | disconnect)
    pub flash_regions: Vec<AddressRange>, pub target: Option<TreeTable> }                   // target: kept as written, checked against the driver's schema
pub struct RoleLimit { pub kind: Name, pub limit: Name }
pub struct AddressRange { pub first: u64, pub last: u64 }                                    // both ends included; + Copy
pub struct UnguardedRef { pub role: Name, pub vendor: Option<Name>, pub verb: Name }
pub struct Image { pub name: Name, pub path: Spanned<String>, pub sha256: Option<Digest>, pub base: Option<u64> }   // [OD-D-5]
pub struct Var { pub name: Name, pub value: Value }                                          // [OD-D-6]
pub struct Inherited { pub path: String, pub from: Name }                                    // "rail.vbat" from "ecu_a"

pub struct DutLayer { /* one profile file as written: every key optional except schema and name */ }
pub fn decode_dut_layer(tree: &Tree, units: &UnitTable, expected_name: Option<&str>) -> Decoded<DutLayer>;       // S
pub fn resolve_profile(leaf_first: &[DutLayer]) -> Decoded<DutProfile>;                                           // S  [OD-D-7]
pub fn decode_dut_profile(tree: &Tree, units: &UnitTable, expected_name: Option<&str>) -> Decoded<DutProfile>;   // kept: a profile without `extends`

pub enum DutValue { Quantity(Quantity), Text(String), Int(i128), Bool(bool), Image(Name), Missing, NotAValue }
impl DutProfile {
    pub fn limit(&self, role: &Name, kind: &Name) -> LimitLookup;        // widened rule, D-2.2
    pub fn value_at(&self, path: &[&str]) -> DutValue;                   // `$dut.<path>` of design 6.3
    pub fn values(&self) -> Vec<(String, DutValue)>;                     // every path `value_at` answers, for completion (D-4.2)
    pub fn source_of(&self, path: &str) -> Option<&Name>;                // the ancestor a top-level item came from
}

// ---- Bench ([design 2], [design 14]) ----
pub struct Bench { pub name: Name, pub devices: Vec<Device>, pub wiring: Vec<Wire>, pub dut_wiring: Vec<DutWiring> }
pub struct Device { pub name: Name, pub driver: Spanned<TypeName>, pub address: Spanned<Address>, pub unit: Option<i128>,   // unit: [OD-D-8]
    pub expect: Vec<(Name, String)>, pub settings: Option<TreeTable> }
pub struct Address { pub transport: Name, pub rest: String }             // "tcp:192.0.2.10:5555" = transport `tcp`, rest as written
pub struct Wire { pub role: Name, pub target: Spanned<WireTarget> }
pub struct WireTarget { pub device: Name, pub rest: Vec<String> }        // zero, one or two more segments, as written
pub struct DutWiring { pub dut: Name, pub wires: Vec<Wire> }
pub fn decode_bench(tree: &Tree, expected_name: Option<&str>) -> Decoded<Bench>;                                 // S

// ---- Wiring, ratings ([design 2], [design 3]) ----
pub struct Rating { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity }           // [OD-D-10]
pub struct EndpointDecl { pub id: Name, pub type_id: TypeId, pub groups: Vec<Name>, pub channels: Vec<String>, pub rating: Vec<Rating> }
pub struct DeviceDecl { pub device: Name, pub endpoints: Vec<EndpointDecl> }                 // what a host learned at device.open, or a hand-made value
pub struct RoleType { pub role: Name, pub type_id: TypeId }                                  // resolved by the caller with the registry
pub struct ResolvedRole { pub role: Name, pub device: Name, pub endpoint: Name, pub channel: Option<String>,
    pub groups: Vec<Name>, pub rating: Vec<Rating> }
#[non_exhaustive] pub enum WiringProblem { /* one variant per row of D-2.2 "wiring", each with the role and the raw text */ }
pub struct Wiring { pub roles: Vec<ResolvedRole>, pub problems: Vec<WiringProblem> }
pub fn wires_for(bench: &Bench, dut: &Name) -> Vec<Wire>;                                                         // S  common + per-DUT, file order
pub fn resolve_wiring(bench: &Bench, profile: &DutProfile, types: &[RoleType], opened: &[DeviceDecl]) -> Wiring;  // S
pub struct EffectiveLimit { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity, pub max_from: BoundSource,
    pub origin: String, pub min_origin: Option<String> }
pub enum BoundSource { Limit, Rating }                                                        // + Copy
pub enum RatingCheck { Covered(EffectiveLimit), Short { nominal: Quantity, rating_max: Quantity } }
pub fn intersect(binding: &LimitBinding, nominal: Option<&Quantity>, rating: &Rating) -> Result<RatingCheck, QuantityError>;   // S

// ---- Safety fingerprint ([design 7] "무장") ----
pub struct IdentityNote { pub device: Name, pub state: String, pub reported: Option<String> }
pub fn safety_fingerprint_text(profile: &DutProfile, wiring: &[ResolvedRole], identities: &[IdentityNote]) -> String;          // S  [OD-D-11]

// ---- Project file and manifest ([design 2], [design 4]) ----
pub struct Version { pub major: u64, pub minor: u64, pub patch: u64 }                        // + Copy, Ord
pub enum VersionReq { Exact(Version), Caret { major: u64, minor: Option<u64>, patch: Option<u64> } }   // [OD-D-2]
impl Version { pub fn parse(text: &str) -> Option<Version>; }                                // real (note below)
impl VersionReq { pub fn parse(text: &str) -> Option<VersionReq>; pub fn matches(&self, v: &Version) -> bool; }
pub struct Project { pub packs: Vec<PackPin>, pub types: Vec<TypePin> }                      // [OD-D-1]
pub struct PackPin { pub id: TypeName, pub version: Spanned<VersionReq> }
pub struct TypePin { pub name: TypeName, pub major: u32 }
pub fn decode_project(tree: &Tree) -> Decoded<Project>;                                                          // S
pub struct PackManifest { pub id: TypeName, pub version: Version, pub host_api: VersionReq, pub license: String,
    pub files: Vec<Spanned<String>>, pub drivers: Vec<DriverDecl>, pub types: Vec<Spanned<String>>,   // types: file paths [OD-D-12]
    pub commands: Vec<CommandEntry>, pub units: Vec<UnitDecl> }
pub struct DriverDecl { pub id: TypeName, pub implements: Vec<TypeId>, pub groups: Vec<Name>, pub transports: Vec<Name>,
    pub settings: Vec<ParamSchema>, pub target: Vec<ParamSchema>, pub open_effects: Vec<Name>, pub identify: Option<String>,
    pub body: DriverBody }
pub enum DriverBody { Descriptor(Spanned<String>), Run(RunSpec) }
pub enum RunSpec { Program { program: String }, Interpreter { interpreter: Name, args: Vec<String> } }
pub enum CommandEntry { Group { id: Spanned<String>, file: Spanned<String> }, Code(CodeCommandDecl) }   // [OD-D-12], [OD-D-37]
pub struct CodeCommandDecl { pub id: Spanned<String>, pub run: RunSpec, pub params: Vec<ParamSchema>, pub outputs: Vec<OutputSchema>,
    pub roles: Vec<(Name, TypeName)>, pub effects: Vec<EffectClass>, pub sim_host_only: bool }
pub struct ParamSchema { pub name: Name, pub type_word: Spanned<String>, pub range: Option<Spanned<String>>, pub default: Option<Spanned<String>> }
pub struct OutputSchema { pub name: Name, pub unit: Option<String>, pub origin: Origin, pub class: Spanned<String> }
// UnitDecl is hbs_schema's (D-3.4)                                                                        [OD-D-22]
pub fn decode_manifest(tree: &Tree, expected_id: Option<&str>) -> Decoded<PackManifest>;                         // S

// BenchKind: the stage-1 kinds, plus one kind per new finding of D-2.2, plus NotInThisStage until S2-D2
```

Note on `Version::parse` and `VersionReq::parse`: they return `Option`, which has no stub channel. They are small total functions and are real at contract time with a table test (C-1, first row).

### D-2.2 Behaviour the description document must state (`hbs_bench`)

**Profile keys.** Root: `schema` (integer, must be 1), `name`, `extends`, `sim`, `procedures`, `features`, `safe_order`, `pause_limit`, `idle_limit`, `allow_unguarded`, tables `rail`, `limit`, `role`, `identify`, `image`, `var`. Role: `type`, `needs`, `feeds`, `switches`, `safe`, `flash_regions`, sub-tables `limits` and `target`. Every other key is `key-unknown`. The stage-1 rules of [bench.md 4] stay for the stage-1 keys (required rail keys, `rail-order`, `rail-unknown`, a versioned `type` is `name-invalid`).

| Key | Rule the document states | Source |
|---|---|---|
| `features` | array of names; a repeated name is `member-duplicate` | [design 14] |
| `safe_order` | array of role names of the resolved profile; an unknown role is `role-unknown`, a repeated one `member-duplicate`. Whether every role with a safe state must appear is a plan check, because it needs the type (contract 25, follow-up F-3) | [design 7] "안전 순서" |
| `pause_limit`, `idle_limit` | quantity of dimension duration, more than zero. The comparison with the engine constant ("the profile can only shorten") is the engine's | [design 7] "무장", [OD-D-8] |
| `allow_unguarded` | array of strings `<role>.<verb>` or `<role>.<vendor>.<verb>`; the role must exist; no wildcard | [design 3] "unguarded 동작", [OD-D-8] |
| `[identify] check` | array of condition texts read with `hbs_script::parse_condition`; the left side must be `role.reading` (with arguments); other operand forms are `operand-not-allowed` | [design 14], [design 7] |
| `[limit.<n>]` | `max` required, `min` optional, same dimension, `min <= max`; the dimension of the limit is the dimension of `max` | [design 2] "한계" |
| `[image]` | `<name> = '<path>'` or `<name> = { path, sha256, base }` | [design 14], [design 7], [OD-D-5] |
| `[var]` | TOML integer = `Int`, boolean = `Bool`, string = a quantity if `Quantity::parse` reads it, else `Text` | [design 2] "단위 붙은 변수", [OD-D-6] |
| role `switches` | names a rail of the profile (`rail-unknown`); binds no limit; it is part of the fingerprint and of the engine's rail-level end state (stage 3) | [design 14], [design 7] |
| role `safe` | one name; whether the word is a safe position of the role's type is a plan check (the type is not known here) | [design 3] |
| role `flash_regions` | array of strings `<address> .. <address>`, hexadecimal with `0x`, first <= last; overlapping ranges are allowed and not merged | [design 14] |
| role `[..target]` | kept as the ranged table; no key is checked here. It is checked against the `target` schema of the driver the role is wired to, in `resolve_wiring`; a simulated session does not read it | [design 14] "드라이버의 target 스키마로 검사한다" |
| role `[..limits]` | `<limit kind> = "<limit name>"`; the limit must exist (`limit-unknown`); a kind bound here and also by `feeds` (`voltage`, `current`) is `limit-binding-conflict`, not a precedence | [design 2] "역할이 그 종류를 DUT 프로필의 한계에 묶는다", [OD-D-3], [QR FB-8] |

**`limit(role, kind)` widened.** Order: no such role = `NoSuchRole`; an entry of the role's `limits` for `kind` = `Bound { min, max, origin: "limit.<n>.max", min_origin: "limit.<n>.min" when there is a min }`; else the `feeds` rule of [bench.md 3]; else `Unbound`. No default (ADR 0021). `origin` names the TOML path in the resolved profile; `source_of("limit.<n>")` or `source_of("rail.<r>")` tells which ancestor wrote it, so that a refusal can name limit and origin and the arming dialogue can show inherited safety items with their source [design 14].

**`extends`. [OD-D-7]** `extends = "<profile name>"` names the profile `<name>.dut.toml` in the same folder (the file-name rule of [design 14]). `resolve_profile(leaf_first)` takes the decoded layers, the file given by the user first:

- a root scalar key written in a layer replaces the inherited value; a root array (`features`, `safe_order`, `allow_unguarded`) is replaced whole, never appended;
- in `rail`, `limit`, `role` the unit of replacement is the named entry: a layer that writes `[rail.vbat]` replaces the whole inherited rail `vbat` (all four keys are required again) and inherits the other rails; a `[role.<r>]` written in a layer replaces that role with its `limits` and `target`;
- `image`, `var`, `identify` are replaced whole when written ("적은 표는 통째로 바뀐다(합치지 않는다)", [design 14]);
- `name` is the leaf's; `extends` of the resolved profile is the leaf's; `inherited` lists every root key and every named entry that no layer below the ancestor rewrote, with the ancestor's name;
- binding checks (`rail-unknown`, `role-unknown`, `limit-unknown`, `limit-binding-conflict`, `rail-order`) run on the resolved profile. A finding whose key is in the leaf has that key's range. A finding caused only by ancestors has the range of the leaf's `extends` value and the kind `extends-invalid`; the ancestor shows its own findings when it is decoded as a leaf;
- the chain is given by the caller. Its length bound, cycle and missing file are `hbs_files` errors (D-2.3).

**`value_at(path)`.** The values a test may read with `$dut.<path>` are exactly: `rail.<r>.nominal|min|max|max_current`, `limit.<n>.min|max`, `var.<v>`, `image.<i>`. A path of that set that the profile does not hold is `Missing`; any other path is `NotAValue`. Nothing else of the profile is a value (so no test reads a role's type or wiring through `$dut`).

**Bench keys.** Root: `schema` (1), `name` (equals the file name without `.bench.toml` when an expected name is given), tables `device`, `wiring`, `dut`. `[device.<n>]`: `driver` (required, a dotted driver id), `address` (required, `<transport>:<rest>`; the transport must be a name; `rest` is not read: address forms per transport are contract 32), `unit`, `expect` (table of strings), `settings` (kept as the ranged table). `[wiring]`: `<role> = "<target>"`. `[dut.<profile>.wiring]`: the same for one profile. A target is `<device>` plus zero to two segments separated by dots; segments are kept as written (`ch1`, `2`).

**Wiring.** `wires_for(bench, dut)` is the common wires then the wires of that profile, in file order. `resolve_wiring` answers a resolved role or a problem for every role of the profile; it never picks. **[OD-D-9]**

| Situation | Answer |
|---|---|
| role has no wire | problem `Unwired` (O5: a run with a bench has every role wired or does not start) |
| role wired in `[wiring]` and in `[dut.<p>.wiring]`, or twice | problem `Duplicate` (no override) |
| device not in the bench; device not in `opened` | `DeviceUnknown`; `NotOpened` |
| no extra segment | the single endpoint of the role's type id; none = `TypeNotOffered`, several = `Ambiguous`. If that endpoint has channels: `ChannelMissing` (never "the first channel", [design 1] principle 2) |
| one extra segment | an endpoint id of the device, or a channel of the single endpoint of the role's type. Both readings possible = `Ambiguous` ([QR FB-8]) |
| two extra segments | endpoint, then channel; `EndpointUnknown`, `ChannelUnknown` |
| endpoint type id differs from the role's resolved type id | `TypeMismatch` (name or major) |
| a group of the role's `needs` is not in the endpoint's groups | `GroupMissing { group }` for each ([design 3]: no degraded run) |
| two roles resolve to the same device, endpoint and channel | `ChannelShared` on the later role |
| the role has `target` and the driver's `target` schema refuses it | `TargetInvalid { key }`; the schema comes with `DeviceDecl` in stage 3 and is absent in stage 2 table tests unless hand-made |

**Rating intersection. [OD-D-10]** A rating is what an opened endpoint reports for one limit kind. `intersect(binding, nominal, rating)`: the effective maximum is the smaller of `binding.max` and `rating.max`, and `max_from` says which; the effective minimum is the larger of the two minimums where both exist. When `nominal` is given (the rail's `nominal`, kind `voltage` of a role with `feeds`) and `rating.max` is below it, the answer is `Short`: "레일의 정격 값에 닿지 못하는 장비는 사전 점검 오류다" [design 3]. Without a nominal there is no reach check. Comparison errors (`QuantityError`) are returned, not swallowed. The guard compares arguments with the effective limit (engine part); a refusal by the rating names `rating` as the bound's source.

**Safety fingerprint. [OD-D-11]** `safety_fingerprint_text` writes a UTF-8 text: first line `hbs-safety 1`, then one line per item, each ending in LF, sorted by bytes. Items are exactly those of [design 7]: every limit and rail bound a role uses (path, min, max as written), every role (name, type, `needs`, `feeds`, `switches`, `safe`, `limits`, `flash_regions`), `safe_order` in order, `allow_unguarded`, `pause_limit`, `idle_limit`, every resolved wire (role, device, endpoint, channel), every identity note. Not in the text: `var`, `image`, `features`, `sim`, `procedures`, `identify`, `target`, device `settings`. `hbs_files::digest` of that text is the fingerprint (RS-8: the pure crate computes no digest). The document states both lists, so that the table test "changing a variable does not change the text, changing each listed item does" is written from it.

**Manifest keys.** Root: `id`, `version`, `host_api`, `license`, `files` (all required, [design 4]); arrays of tables `driver`, `type`, `command`, `unit`. `[[driver]]`: `id`, `implements` (type ids with major), `groups`, `transports`, `settings`, `target`, `open_effects`, `identify`, and exactly one of `descriptor` or `run` (`key-missing` or `key-conflict`). `[[type]]`: `file`. `[[command]]`: either `id` + `file` (a group of a command file) or the code form of [design 14] (`id run params outputs roles effects sim`). `[[unit]]`: `symbol`, `dimension`, `factor`. **[OD-D-12]** Rules:

- every path in a manifest is relative to the pack folder, uses `/`, and has no `..` segment, no drive, no leading `/` (`path-form`); it must be listed in `files` (`file-not-listed`, [design 4]: "나열되지 않은 파일은 호스트가 읽지 않는다");
- `pack.toml` itself is listed in `files`;
- every id a pack declares (driver, type, command, pack dimension) starts with the first dot segment of the pack id (`id-namespace`); the pack `std` is the one exception and declares bare type names **[OD-D-13]**;
- `version` and `host_api` that the subset of [OD-D-2] cannot read are `version-invalid` with the raw text in the message ([QR FB-2]);
- the manifest has no `schema` key ([design 14] shows none); its format version is the `host_api` range;
- a code command is decoded and listed; nothing runs it before contract 39.

**Project file. [OD-D-1]** `schema` (1), `[pack]` with `<pack id> = "<version requirement>"`, `[type]` with `<type name> = <major>`. Quoted keys carry dotted names (`"demo.fan" = 1`). A repeated name cannot occur (TOML). The file pins; it does not enable.

**Guarantees.** As [bench.md 7], for every decoder: no panic; a file with any error finding gives no value; every finding has a range in the file it was decoded from; no value is invented; equal input gives equal output. In addition: `resolve_profile` never merges a written table with an inherited one; `resolve_wiring` and `limit` never choose between two candidates.

**Callers must not assume.** A role's type, group or safe word exists in the registry (the plan checks). A wire resolves before devices are opened: endpoints, channels and ratings are known only from `DeviceDecl`. `Address::rest` has a checked form. A decoded manifest means the pack is enabled or its files exist. `Project` pins are satisfied by what is installed. The fingerprint covers anything outside its list. `DutValue::Image` gives a readable file. `target` and `settings` were checked by the decoder.

**Left for later.** The descriptor file and its template language (contract 35). Address forms per transport, identity states, `settings` checking at open (contract 32). The trust record and enabling (stage 3, `hbs_machine_store`). The AI allow list of a profile (stage 6).

### D-2.3 `hbs_files`: public surface (sketch) and behaviour

```rust
// kept: parse_toml, read_input, resolve_sibling, profile_name_of, digest, registry_digest, run_input_digest

// ---- excerpts ----
pub struct Excerpt { pub line: u32, pub column: u32, pub text: String, pub cut_head: bool, pub cut_tail: bool }
pub fn excerpt(bytes: &[u8], at: ByteRange) -> Excerpt;                                    // real
pub enum TomlError { InvalidUtf8 { valid_up_to: usize }, Syntax { range: Option<ByteRange>, detail: String, excerpt: Option<Excerpt> } }

// ---- profiles with extends ----
pub struct ProfileChain { pub files: Vec<InputFile> }                                      // leaf first
pub enum ChainError { Input(InputError), Toml { path: PathBuf, error: TomlError }, Cycle { names: Vec<String> },
    TooDeep { limit: usize }, ExtendsForm { path: PathBuf, text: String }, NotInThisStage }
pub fn read_profile_chain(leaf: &Path, expected: &[Digest]) -> Result<ProfileChain, ChainError>;     // S
pub fn registry_content_digest(packs: &[(String, String, Digest)], pins: &[(String, u32)]) -> Digest;   // real, contract 26, D-4.4

// ---- project and packs ----
pub fn find_project(start: &Path) -> Result<Option<PathBuf>, InputError>;                  // S: nearest ancestor folder holding hbstudio.toml
pub struct PackPlaces { pub product: Option<PathBuf>, pub user: Option<PathBuf>, pub project: Option<PathBuf> }   // given by the caller
pub struct FoundPack { pub place: PackPlace, pub folder: PathBuf, pub manifest: InputFile }
pub enum DiscoveryProblem { Unreadable { path: PathBuf, detail: String }, FolderName { folder: PathBuf, id: String },
    Conflict { id: String, folders: Vec<PathBuf> }, TooMany { limit: usize } }
pub struct Discovery { pub packs: Vec<FoundPack>, pub problems: Vec<DiscoveryProblem> }
pub fn discover_packs(places: &PackPlaces) -> Result<Discovery, InputError>;               // S
pub struct LoadedPack { pub found: FoundPack, pub manifest: Decoded<PackManifest>, pub files: Vec<InputFile>,
    pub types: Vec<LoadedType>, pub commands: Vec<LoadedCommandFile>, pub digest: Digest, pub problems: Vec<LoadProblem> }
pub fn load_pack(found: &FoundPack, units: &UnitTable) -> LoadedPack;                      // S
pub fn pack_digest(files: &[(String, Digest)]) -> Digest;                                  // real
pub fn load_registry(places: &PackPlaces, project: Option<&Project>, states: &[(String, PackState)]) -> RegistryParts;   // S, D-4

// ---- range patches (edit locality) ----
pub enum TomlScalar { Text(String), Integer(i128), Bool(bool) }
pub enum PatchError { NoSuchPath, NotAScalar, KeyExists, NotATable, StaleTree, NotInThisStage }
pub fn patch_set_value(source: &[u8], tree: &Tree, path: &[&str], value: &TomlScalar) -> Result<Patch, PatchError>;      // S
pub fn patch_insert_key(source: &[u8], tree: &Tree, table: &[&str], key: &str, value: &TomlScalar) -> Result<Patch, PatchError>;   // S
pub fn patch_remove_key(source: &[u8], tree: &Tree, path: &[&str]) -> Result<Patch, PatchError>;                        // S
pub fn patch_append_table(source: &[u8], tree: &Tree, header: &[&str], entries: &[(String, TomlScalar)]) -> Result<Patch, PatchError>;   // S

// ---- image segments ----
pub struct Segment { pub address: u64, pub length: u64 }                                   // + Copy
pub enum ImageFormat { Elf, IntelHex, Binary }                                             // + Copy
pub struct ImageSegments { pub format: ImageFormat, pub segments: Vec<Segment> }
pub enum ImageError { Unrecognized, Malformed { format: ImageFormat, at: u64, detail: String }, BaseMissing, TooLarge { limit: u64 }, NotInThisStage }
pub fn image_segments(bytes: &[u8], base: Option<u64>) -> Result<ImageSegments, ImageError>;                             // S
```

`Patch` is the patch type of `hbs_text` (byte range plus replacement text), so that a document service applies it with the existing edit path; the unit confirms the exact type name against `hbs_text.md` and reports if none fits.

Behaviour the document must state:

- **Excerpt.** `excerpt(bytes, at)` gives the 1-based line and column of `at.start` and the text of that line without its line break, cut to a code-constant number of bytes on character boundaries around the position, with flags for what was cut. Line and column follow the rule `hbs_cli.md` already uses for diagnostics (the unit copies that rule's sentence and cites it). Bytes that are not UTF-8 are shown by the rule of that document. Every `hbs_files` error about the content of a text file carries the excerpt (ACC-2.3 "오류에 발췌가 붙는다").
- **Profile chain.** `read_profile_chain(leaf, expected)` reads the leaf, parses it only far enough to read `extends` (a root string that is a name; anything else is `ExtendsForm`), resolves `<name>.dut.toml` beside the leaf, and repeats. Bounds: a code constant for the chain length (`TooDeep`); a name seen twice is `Cycle` with the names in order. `expected`, when not empty, gives the digest of each file leaf first (HB-20). All files of the chain are run inputs: the run input digest holds one `dut` line per file, leaf first, and the record's `inputs` hold one entry of kind `dut` per file (no new member). The simulator receives one `--input dut` per file **[OD-D-33]** (follow-up F-4 for the hosts).
- **Project root.** `find_project` walks from the folder of `start` towards the root and returns the first folder that holds a file named `hbstudio.toml`; the walk is bounded by the path's own length. `None` is a value: there is no project, so there is no project pack place and no pin. It reads no environment.
- **Discovery.** Places are given by the caller: product `<install>\packs\`, user `<local app data>\hbstudio\packs\`, project `<project>\.hbstudio\packs\` [design 4]. Layout: product and project `<place>\<pack id>\pack.toml`; user `<place>\<pack id>\<version>\pack.toml`. A folder without `pack.toml` is not a pack and is not reported. A manifest that cannot be read or parsed is a pack with problems, not a missing pack. The folder name must equal the manifest's `id` (and `version` in the user place), else `FolderName`. The same id in two places with different pack digests is `Conflict` and neither is offered as found without the conflict mark; with equal digests it is one pack and every place is named. Two versions of one id in the user place are both found; choosing is the pin's work (D-4). Bounds (packs per place, bytes per manifest) are code constants (AGENTS 11); exceeding one is a reported problem, not a silent cut. No process is started; nothing is written.
- **Loading.** `load_pack` reads exactly the files the manifest lists, digests each, and computes the pack digest: SHA-256 of the lines `file <path as written> <file digest>` plus LF, sorted by bytes. A listed file that is missing, a declared file that is not listed, and a path that leaves the folder are `LoadProblem`s. Each `[[type]]` file is parsed and decoded with `hbs_catalog::decode_type`; each command file is read as bytes and parsed with `hbs_script::parse`. Units declared by the pack are added to the unit table the types are decoded with (D-3.4). Decode findings stay attached to their file with its bytes, so a view can show the excerpt.
- **Patches.** Each function returns one patch whose range lies inside `source`. Applying it changes no byte outside the range. The document states for each operation exactly which bytes the range covers: `set_value` = the value token of that key (quotes included), nothing else on the line; `insert_key` = an empty range at the end of the last line of that table's body, with a replacement that is one line break of the file's kind plus `key = value`; `remove_key` = the whole line or lines of that entry including one line break; `append_table` = an empty range at the end of the file. A value is written as a basic string with the escapes TOML requires, an integer in decimal, a boolean as `true` or `false`. A tree that does not belong to `source` (a range outside the bytes, or bytes at a key range that are not the key) is `StaleTree`. A key that is defined by a dotted key or inside an inline table is patched by the same rules where the token exists; where the operation would need to rewrite a different construct (inserting into an inline table) the answer is `NotAScalar` or `NotATable` and the caller shows "cannot be edited here": the product never reformats a file to make an edit possible. **[OD-D-14]**
- **Locality property (ACC-2.3).** For every schema of this contract and every reachable scalar path: after applying the patch, `parse_toml` of the result gives a tree that equals the old tree except at the target, with every range after the patch moved by exactly the length difference; BOM and every line break outside the patch keep their bytes.
- **Image segments. [OD-D-15]** Recognition by content only, never by file name: bytes starting `7F 45 4C 46` are ELF; a text whose first non-blank byte is `:` is Intel HEX; anything else is a binary and needs `base` (`BaseMissing` without it; a `base` given for ELF or HEX is ignored and that is stated). ELF: 32 and 64 bit, both byte orders; a segment per program header of type load with a file size above zero, address = the physical address field, length = the file size. Intel HEX: record types 00, 01, 02, 04 (03 and 05 are read and ignored), every checksum checked, consecutive data joined into one segment, a missing end record is `Malformed`. Binary: one segment `[base, base + length)`. Segments are sorted by address; overlapping segments are `Malformed`. A file above the code-constant size is `TooLarge`. Formats it cannot read are refused, never guessed [design 7].

**Guarantees.** The stage-1 guarantees of [files.md 7] hold. No function reads the environment, a setting or a registry key, and none writes. Discovery and loading read only the three given places and only listed files. A problem is a value in the result, never a skipped pack.

**Callers must not assume.** A found pack is enabled or trusted. The pack digest covers files that are not listed (interpreter packages, vendor libraries: [design 4]). A patch keeps the document valid for the schema (the caller decodes again). `image_segments` proves the image fits the target (the plan compares with `flash_regions`). `find_project` returning a folder means the project file decodes.

### D-2.4 Fixtures and tests of the contract package (contract 23)

**Data (hand-written, D-1.2).** For each file the document's fixture table gives byte length, line count and SHA-256, computed with `Get-FileHash` and `sha256sum` independently ([fixtures README] rule 2). The two ELF files are 100 bytes each: a 52-byte ELF32 little-endian header, one 32-byte program header of type load, 16 data bytes; `ecu_a` loads at `0x08000000`, `ecu_b` at `0x08000000` with other data bytes. The document prints the bytes as a hex listing; the unit writes them with explicit byte values and a self-test checks length, magic and digest.

**Code (`hbs_bench::fixtures`, struct literals, no decoder called).** `TEXT_*` constants for the six TOML files; `dut_ecu_a()`, `layer_ecu_b()`, `dut_ecu_b()` (the resolved profile with its `inherited` list), `bench_desk3()`, `manifest_relay8()`, `project_example()`, `digest_*()` for each; the builders of D-C2; hand-made `DeviceDecl` sets for the wiring tables (`opened_desk3()`: a two-channel supply endpoint, an eight-channel relay endpoint with `readback`, a debugger endpoint with `flash` and `symbols`, a console endpoint). No tree fixtures for the stage-2 files **[OD-D-16]**: the wave package S2-D2 declares the trees it needs in its tests with `hbs_schema::fixtures::TreeBuilder` (the builder checks them against the embedded text), and S2-D3 asserts `decode(parse_toml(file bytes)) == fixture` for every file.

**Tests of the unit.** The skeleton compiles and every stage-1 test passes; every fixture returns a value; `Version::parse`, `VersionReq::parse`, `VersionReq::matches`, `excerpt`, `pack_digest` have table tests with hand-computed expectations; a self-test per data file (LF, no BOM, length, digest equals `data.txt`); `NotInThisStage` appears only at the places marked `S`.

### D-2.5 What the wave packages close (contract 23)

- **S2-D2 (`hbs_bench`)**, ACC-2.2 (bench part): the six files decode to the fixtures; `resolve_profile([layer_ecu_b, layer_ecu_a]) == dut_ecu_b()`; a table test per row of the `extends`, wiring, rating and fingerprint tables of D-2.2; one case per finding kind with kind, layer and range; the properties of [bench.md 12] for the new decoders.
- **S2-D3 (`hbs_files`)**, ACC-2.3: the locality property as a property test over generated documents of every schema of this part (profile, bench, manifest, project, simulation model, type file); the byte cases of the three image formats and their refusals; excerpts on `Syntax`, on chain errors and on load problems; discovery over scratch folders with a path that holds Hangul and spaces (WU-4): three places, a conflict, a folder-name mismatch, two user versions; `decode(parse_toml(bytes))` equality for every data file of D-1.2; the digests of `data.txt`.

## D-3. Contract 24: all type files with twins; the twin model (`hbs_catalog`, `hbs_sim`, `hbs_schema`, std pack)

- **Crates:** `hbs_catalog` (type model and decoder), `hbs_sim` (twin interpreter), `hbs_schema` (unit table and dimensions: contract 24 widens contract 14 for units, [S1-C plan OD-42]), `hbs_bench` (the simulation model's new rule effects).
- **Documents:** `hbs_catalog.md` (widened, 17 becomes "17 and 24"), `hbs_sim.md` sections 1 to 16 (pure part), `hbs_schema.md` 4 (units), `hbs_bench.md` 5 (model).
- **O1.** The type set is the default five (ADR 0024 B). An owner answer can still change it until this contract is merged; the lead asks before the merge (D-11).

### D-3.1 The type model, widened (sketch)

```rust
pub struct DeviceType { pub id: TypeId, pub title: Option<String>, pub help: Option<String>,
    pub per_channel: bool, pub safe: SafeDecl, pub limit_kinds: Vec<Name>, pub groups: Vec<Name>,
    pub verbs: Vec<Verb>, pub readings: Vec<Reading>, pub streams: Vec<Stream>, pub units: Vec<UnitDecl>,
    pub twin: Option<Twin> }                                           // None only with an explicit `twin = "none"`
pub enum SafeDecl { Fixed(SafeState), ByRole { positions: Vec<SafePosition>, default: Option<Name> }, None }   // [OD-D-19]
pub struct SafePosition { pub word: Name, pub reach: Option<SafeState> }       // None: nothing is sent (debugger `leave`)
pub struct Verb { pub name: Name, pub group: Option<Name>, pub effect: EffectDecl, pub params: Vec<Param>,
    pub outputs: Vec<ReadingField>, pub requires_fresh: Vec<Name>, pub timing: Option<Timing>,
    pub title: Option<String>, pub help: Option<String> }
pub enum EffectDecl { Always(EffectClass), BySafeSide { toward_safe: EffectClass, otherwise: EffectClass } }   // [OD-D-19]
pub struct Param { pub name: Name, pub value_type: ValueType, pub limit: Option<Name>, pub required: bool,
    pub default: Option<Value>, pub primary: bool, pub range: Option<(Value, Value)>, pub filter: Option<Name>, pub help: Option<String> }
pub enum Timing { Immediate, Blocks { by: Name }, DeviceTimed { by: Option<Name> }, Uninterruptible }    // + typical delay as Option<Nanos> beside it
pub struct Reading { pub name: Name, pub group: Option<Name>, pub class: ReadingClass, pub origin: Origin,
    pub fields: Vec<ReadingField>, pub default_field: Option<Name>, pub params: Vec<Param>,
    pub poll_period: Option<Nanos>, pub derived: Option<Derived>, pub title: Option<String>, pub help: Option<String> }
pub struct Derived { pub from: Name, pub extract: Name }                       // computed by the engine from an event reading [OD-D-28]
pub struct ReadingField { pub name: Name, pub value_type: ValueType, pub unit: Option<Unit>, pub limit: Option<Name>,
    pub not_known: Vec<Name> }                                         // [OD-D-20]
pub struct Stream { pub name: Name, pub group: Option<Name>, pub records: Option<Name>, pub params: Vec<Param> }   // a started form
impl DeviceType {
    pub fn verb(&self, name: &Name) -> Option<&Verb>; pub fn reading(&self, name: &Name) -> Option<&Reading>;     // kept
    pub fn stream(&self, name: &Name) -> Option<&Stream>;
    pub fn effect_of(&self, verb: &Name, safe_word: Option<&Name>) -> Option<EffectClass>;    // S
    pub fn safe_for(&self, safe_word: Option<&Name>) -> SafeLookup<'_>;                       // S: Reach(&SafeState) | Nothing | NoneDeclared | WordUnknown | WordMissing
}
// Twin: D-3.5.  CatalogKind: the stage-1 kinds, the new finding kinds, NotInThisStage until S2-D1.
```

### D-3.2 The type file, full schema: what the document must state

The stage-1 keys of [catalog.md 4.2] keep their meaning. New keys, with the spelling this plan recommends; the unit fixes the final spelling in the document as contract 17 did ([S1-C plan OD-27]), and the lead confirms **[OD-D-18]**:

| Construct ([design] source) | Recommended form | Rule |
|---|---|---|
| capability group [design 2], [design 3] | `[group.<g>.verb.<v>]`, `[group.<g>.reading.<r>]`, `[group.<g>.stream.<s>]`, same shapes as at the root | base and group members share one name space per type (a test writes `main.set_ovp`, [design 5]); a name used twice is `member-duplicate`. `groups` of the model lists the declared groups in file order |
| event [design 2], [design 6.4] | `class = "event"`, fields in `field` tables, `default_field = "<field>"`, no `poll_period` | an event with one field needs no `default_field`; with several it is required ("안 고르면 타입이 정한 기본 필드다") |
| field types beyond quantity and word | field key `type = "<type word>"` instead of `unit` or `values` | exactly one of `unit`, `values`, `type` |
| reading arguments [design 6.4] | `[reading.<r>.param.<p>]`, the verb parameter shape | on a level they are query arguments; on an event each parameter has `filter = "<field>"` and narrows by equality on that field ("어느 쪽인지는 타입 정의가 적고") |
| started forms and streams [design 3] | `[stream.<s>]` with optional `records = "<event reading>"` and `param` tables | `capture`, `log`, `telemetry`, `trace`. What a started stream leaves in the record is the engine and record part's (follow-up F-3) |
| parameter default, primary, range [design 5] | `default = "<literal>"`, `primary = true`, `range = "<lo> .. <hi>"` | `required` is false exactly when a default exists; at most one primary per member, and only if no other parameter of that member has the same value type |
| type words [design 6.8] | `voltage current power resistance frequency duration temperature ratio int bool text bytes address path image`, an enumeration written `(a` bar `b)` as in design 6.8, a pack dimension name | the words that were `not-supported-yet` in [catalog.md 4.3] become types; the word table moves to `hbs_schema` (D-3.4) |
| timing [design 5] | `timing` = one of `"immediate"`, `"blocks"`, `"device_timed"`, `"uninterruptible"`; `timed_by = "<param>"`, `typical = "<duration>"` | absent = not provided ("제공 안 됨"), never read as immediate |
| help [design 5] | `title`, `help` on the type, a member, a parameter | absent = not provided |
| verb outputs (for `raw.query`) | `[verb.<v>.output.<o>]`, the field shape | **[OD-D-24]** |
| role-dependent effect, safe positions, no safe state [design 3] | `effect = { toward_safe = "de_energize", otherwise = "energize" }`; `[safe.position.<word>]` with optional `verb` and `confirm`, `safe.default = "<word>"`; `safe = "none"` | **[OD-D-19]**. `effect_of(verb, word)`: `toward_safe` when `verb` is the `verb` of the role's position, else `otherwise` |
| the word that means "not known" | field key `not_known = ["unknown"]` | **[OD-D-20]**; the words must be among `values` |
| engine-derived reading (`console.number`) | `from = "<event reading>"`, `extract = "number"` | **[OD-D-28]** |
| units a type brings [design 3] | `[unit.<symbol>]` with `dimension`, `factor` | D-3.4 |
| no twin | `twin = "none"` | only the product pack may write it **[OD-D-24]**; a pack type without `[twin]` is `key-missing` ("쌍둥이를 선언해야 한다", [design 3]) |
| twin rating | `[twin.rating.<kind>]` with `min`, `max` | **[OD-D-21]** |

Decode rules the document adds: every reference from a new key to a name (group, field, parameter, event reading, limit kind, safe word, stream) is checked and has its own finding kind; unknown spellings show the raw text ([QR FB-2]); `per_channel` stays a required boolean; a file is still never decoded with a part ignored.

### D-3.3 The six std files: content the document fixes

Derived from the table of [design 3]. "twin" says what the std twin models in stage 2; members without a twin entry answer `Unsupported`, and a test that uses them is refused at preflight as "시뮬레이션할 수 없음" (the check is contract 25's). **[OD-D-29]**

| Type | Base verbs (effect; limit-bound parameters) | Readings | Groups | Safe | Twin |
|---|---|---|---|---|---|
| `supply@1`, per channel | `set(voltage, limit)` setpoint, both limit-bound; `on` energize, `requires_fresh = ["setpoint"]`; `off` de_energize | levels `voltage`, `current` (measured), `setpoint{voltage, limit}` (setpoint_readback), `output` (`on off tripped unknown`, `not_known = ["unknown"]`) | `protection`: `set_ovp(voltage)`, `set_ocp(current)` setpoint, `clear_trip` energize, event `trip`. `watchdog`: `arm(period)`, `kick`. `remote_sense`: `sense(mode)` with the words `local`, `remote`. `ramp`: `ramp(voltage, time)` device-timed. `telemetry`: stream | fixed: `off`, confirm `output == off` | base as stage 1; `protection` with a twin rule: output on and current above the OCP value sets `output = tripped` and emits `trip`; ratings; `watchdog` and `remote_sense` set state only; `ramp` and `telemetry` have no twin entry |
| `relay@1`, per channel | `close`, `open`: effect by safe side | level `state` (`closed open unknown`, `not_known = ["unknown"]`), ceiling `setpoint_readback`; a device without the group `readback` reports `commanded_unconfirmed` (an adapter may only lower, HB-25) **[OD-D-18]** | `readback`, `pulse`: `pulse(width)` device-timed, `metering` | by role: positions `open`, `closed`, each with its verb and `state == <word>`; no default (the role must write `safe`) | `close`, `open`, `state`; `pulse` as a delayed effect (D-3.5); `metering` none |
| `debugger@1` | `connect`, `disconnect`, `reset(mode)` with the words `halt`, `run`, `halt`, `go`, `step`, `wait_halt(timeout)`: stimulate. `write8..64(addr, value)`, `write_reg(name, value)`: destructive. `break_set(addr)`, `break_clear(addr)` | level `state` (`running halted disconnected unknown`), `read8..64(addr, mask)`, `reg(name, mask)`; event `halted{reason, pc}` | `flash`: `load(image, verify)` destructive, uninterruptible. `symbols`: reading `var(name)`. `script`: `run(text)` unguarded. `trace`: stream. `target_power` | by role: `leave` (default, nothing sent), `halt`, `disconnect` | state machine of `state`; memory and symbol tables set by the DUT model (D-3.6); `load` sets `image = loaded`; `halted` emitted by `halt`; `wait_halt`, `step`, registers, breakpoints, `script`, `trace`, `target_power`: no twin entry **[OD-D-27]** |
| `console@1` | `send(text)`, `send_line(text)`, `send_bytes(data)`: stimulate | event `line{text}`; `number(pattern, unit)` derived from `line`; stream `capture` | `control_lines`: `set_dtr(level)`, `set_rts(level)`, `send_break` | fixed: `close`, confirm `state == closed` (the type gets a level `state` (`open closed`) for it **[OD-D-18]**) | `line` events from the DUT model's `emit`; sends are counted in a state variable and cause nothing **[OD-D-29]**; `capture` |
| `can@1` | `send(id, data)` stimulate | event `frame{id, data, dlc}` with filter `id`; stream `log` | `fd`, `error_frames` (event `error_frame`) | fixed: `bus_off`, confirm `state == off` (level `state` (`on off`) **[OD-D-18]**) | `frame` events from the DUT model's `emit`; `log`; sends counted |
| `raw@1` (endpoint) | `send(data)`, `query(data)` with output `reply: bytes`: unguarded | none | none | `safe = "none"` | `twin = "none"` **[OD-D-24]** |

- The supply file keeps every stage-1 line; the new tables are added after them, so that the stage-1 content stays readable as a prefix. Its digest changes; what that does to the stage-1 references is **[OD-D-31]**.
- `packs/std/pack.toml`: `id = "std"`, `version`, `host_api`, `license`, `files` (itself and the six type files), six `[[type]]` entries. The std pack has no enabling step; how its files are verified ("설치 목록의 해시", [design 4]) is **[OD-D-32]**.
- The design's safe-state column says for `console` "닫기" and for `can` "버스에서 내려온다" but names no reading to confirm with; the two `state` levels above are this plan's proposal and are part of [OD-D-18].

### D-3.4 Units and dimensions (`hbs_schema`, widening contract 14)

```rust
#[non_exhaustive] pub enum Dimension { Voltage, Current, Power, Resistance, Frequency, Duration, Ratio,
    Temperature, Data, DataRate, Pack(DimensionId) }                           // stays Copy + Hash  [OD-D-22]
pub struct DimensionId(pub u32);                                               // an index into the table that made it
pub struct UnitDecl { pub symbol: String, pub dimension: String, pub factor: Decimal }       // used by the manifest model of hbs_bench and by type files
pub enum UnitTableError { SymbolTaken { symbol: String }, DimensionUnknown { text: String }, FactorNotPositive { symbol: String }, NotInThisStage }
impl UnitTable {
    pub fn product() -> UnitTable;                                             // gains degC K bit byte kB MB bps kbps Mbps  [OD-D-23]
    pub fn with_units(&self, owner: &str, units: &[UnitDecl]) -> Result<UnitTable, UnitTableError>;   // S
    pub fn dimension_named(&self, word: &str) -> Option<Dimension>;            // S: `voltage`, .., or a pack dimension name
    pub fn dimension_name(&self, d: Dimension) -> Option<&str>;                // S
}
```

The document states: a pack unit has a symbol (ASCII, the name rule plus `%`-free), a dimension (a product dimension word, or a new name that starts with the pack's name space) and an exact factor to the dimension's base unit, more than zero ([design 3]). A new dimension's base unit is the unit with factor 1; a dimension without one is refused. A symbol that the product table or another loaded pack already has is `SymbolTaken`: no unit of that declaration set is added and the registry shows the problem ([QR FB-8]). `DimensionId` values are meaningful only inside one table; wire and record lines carry unit symbols, never ids. `degC` and `K`: both are temperature units; a quantity in `degC` and one in `K` are not compared or converted (`QuantityError` gets a variant for it) until a consumer needs offsets **[OD-D-23]**. Lexing still needs no unit table ([design 3]).

A pack declares units in the type file that uses them (`[unit.<symbol>]`, [design 3]) or in `[[unit]]` of the manifest ([design 4]); the shape and the rules are the same and a symbol declared twice is a conflict **[OD-D-22]**. The simulator receives type files only (contract 44), so a twin can use product units and the units of type files.

### D-3.5 The twin, widened (`[twin]` data in `hbs_catalog`, interpreter in `hbs_sim`)

What the stage-2 scenarios need from twins: events (console lines, frames, `halted`, `trip`), tables keyed by an address or a name (memory, symbols), a mask on a read value, effects after a delay known from an argument (`pulse`), reactions inside one twin (trip), ratings, groups, and reading arguments. The design gives the principle ("상태 변수, 동작의 효과, 읽기의 원천, 기본값", one interpreter for std and pack types, [design 3]) and one model example ([design 14]); the forms below are this plan's minimal proposal **[OD-D-26]**.

```rust
pub struct Twin { pub state: Vec<TwinVar>, pub inputs: Vec<TwinVar>, pub tables: Vec<TwinTable>, pub groups: Vec<Name>,
    pub rating: Vec<TwinRating>, pub verbs: Vec<TwinVerb>, pub readings: Vec<TwinReading>, pub rules: Vec<TwinRule>,
    pub streams: Vec<Name> }
pub struct TwinTable { pub name: Name, pub key: ValueType, pub value: ValueType }             // starts empty
pub struct TwinRating { pub kind: Name, pub min: Option<Quantity>, pub max: Quantity }
pub struct TwinVerb { pub verb: Name, pub set: Vec<(Name, TwinExpr)>, pub put: Vec<TwinPut>, pub emit: Vec<TwinEmit>, pub later: Vec<TwinLater> }
pub struct TwinPut { pub table: Name, pub key: TwinExpr, pub value: TwinExpr }
pub struct TwinEmit { pub reading: Name, pub fields: Vec<(Name, TwinExpr)> }
pub struct TwinLater { pub after: TwinExpr, pub set: Vec<(Name, TwinExpr)>, pub emit: Vec<TwinEmit> }
pub struct TwinRule { pub when: Vec<Condition>, pub set: Vec<(Name, TwinExpr)>, pub emit: Vec<TwinEmit> }   // instant, inside one twin
#[non_exhaustive] pub enum TwinExpr { Param(Name), Var(Name), Literal(Value), Lookup { table: Name, key: Box<TwinExpr> },
    Masked { value: Box<TwinExpr>, mask: Box<TwinExpr> } }

// hbs_sim
pub struct TwinOpened { pub groups: Vec<Name>, pub channels: Vec<String>, pub rating: Vec<TwinRating> }
pub struct TwinEvent { pub role: Name, pub reading: Name, pub at: Nanos, pub fields: Vec<TwinValue> }
impl World {
    pub fn opened(&self, role: &Name) -> Result<TwinOpened, SimError>;         // S: what a simulated `device.open` reports
    pub fn take_events(&mut self, max: usize) -> Vec<TwinEvent>;               // S: oldest first
    pub fn pending_events(&self) -> usize;                                     // S
    // new, now, advance, invoke: signatures unchanged; `invoke` takes reading arguments
}
// SimError gains: EventOverflow { limit }, NoTwin(Name); TwinReply stays (Done, Unsupported, Rejected)
```

Semantics the document fixes, in addition to [sim.md 3 to 9]:

1. **Variables** may also be integers, booleans and texts (their kind still comes from the first value). A table maps keys of one type to values of one type and starts empty.
2. **A verb** computes all its expressions on the state before the verb, then applies `set` and `put`, queues its `emit` events with time `now`, schedules each `later` block at `now + after` (the delay must be a duration parameter or literal), then settles ([sim.md 6.2]). A later block applies its `set` and `emit` at its instant like a rule activation, in `advance`. A second call of the same verb before the block's instant replaces the pending block of that verb.
3. **A rated parameter**: when the twin has a rating for the limit kind of a parameter and the argument is above `max` or below `min`, the answer is `Rejected` and nothing changes. The host maps it to the device's refusal (outcome word `device_rejected` of the record). The guard has already compared the argument with the effective limit; this is the instrument's own answer, which a twin of stage 1 could not give ([sim.md 10]).
4. **A reading with arguments**: arguments are checked like verb arguments ([sim.md 5.2]). `Lookup` of a key the table does not hold gives no value for that field: the answer is `Done` without the field (never zero), and the engine records the missing field ([sim.md 5.4]). `Masked` needs integers and is a bitwise and.
5. **Twin rules** are evaluated in the same settling loop as the DUT model's rules, with bare names on the left (state and inputs of the same twin), no delay, and they stay subject to the settle bound (`Unsettled`).
6. **Events** are produced whether or not anyone listens, in the order: time, then the order of production. The queue has a code-constant bound; exceeding it is `SimError::EventOverflow` for the call that would exceed it, and that call changes nothing (no silent drop). Subscriptions, credit, the barrier and the watermark are the host's (contract 29, `hbs_simhost`); the world only hands out events with `take_events`.
7. **An event reading** is never answered by `invoke` (`Unsupported`, as today). A derived reading (`number`) is not a twin member at all.
8. **`opened(role)`**: the twin's `groups` (declared list, not inferred from entries), one channel named `1` for a per-channel type and none otherwise, and the twin's ratings. A role whose type has no twin makes `World::new` fail with `NoTwin(role)`; preflight refuses such a run before (SIM-5).
9. **Determinism, no wall clock, no randomness, no partial application** ([sim.md 9]) hold for all of the above. `advance` split in two calls still equals one call, events included.

### D-3.6 The simulation model, widened (`hbs_bench`)

```rust
#[non_exhaustive] pub enum RuleEffect {
    Draw { role: Name, input: Name, value: Quantity },                                      // stage 1
    Emit { role: Name, reading: Name, fields: Vec<(Option<Name>, Spanned<String>)> },       // S2
    Put { role: Name, table: Name, key: Spanned<String>, value: Spanned<String> },          // S2: memory and symbol values
}
```

- `emit = { role = "uart", line = "BOOT OK" }` ([design 14]): besides `role`, one key that names an event reading of the role's type; its value is a string (the default field) or a table of fields. The event is produced once, at the instant the rule becomes active; a rule that stays active produces nothing more; it produces again after its conditions went false and true again.
- `put = { role = "probe", table = "symbol", key = "boot_state", value = "3" }`: at activation the entry is written; it stays when the rule goes idle (a memory value does not vanish). **[OD-D-26]**
- A rule may carry any of `draw`, `emit`, `put`; none at all is `effect-missing` as today. Field and key texts are typed by `hbs_sim` against the role's type (the decoder knows no type, [bench.md 5]).
- Conditions may use reading arguments once contract 22 has them (`probe.read32 addr=0x20000000 == 1`); events are not allowed on the left of a model condition (`operand-not-allowed`): a rule is a level condition [design 7].
- `ecu_a.sim.toml` holds the rule of [design 14] and the rules that make S2 and the second test of [design 14] pass for a reason: after `probe.go` with the image loaded, `symbol boot_state = 3` and `memory 0x20000000 = 0xCAFE0001` after a delay.
- The model has no per-role rating or group override in stage 2; the twin's are the type's.

### D-3.7 Guarantees, non-assumptions, left for later (contract 24)

**Guarantees.** Std types and pack types go through one decoder and one interpreter; the product has no member that a pack type cannot declare except `twin = "none"` (I14). A type is known only as declared: effect by safe side, safe positions, the "not known" word, timing and help are data, and an absent optional key is "not provided". Twins answer only what the file says.

**Callers must not assume.** A twin entry exists for every member of a std type (D-3.3 lists the ones without). A twin reacts to what a test sends on a console or a bus. A twin models current limiting, a watchdog expiry, noise, or a fault. The simulated ratings are those of any real instrument. `DimensionId` values compare across registries. A group listed by a type is present on a device (the opened endpoint says).

**Left for later, named.** Injected fault modes of twins and of the simulator host (no reply, late reply, exit, refusal at every action position): the stage-3 safety gate, written by another agent from the contract text (TS-19, [design 12]); no stage-2 contract carries them. The observable for "the twin became safe after the control channel closed" ([S1-C plan] contract 44 "Not verified in stage 1"): contract 31. Device-timed waiting verbs in simulation: **[OD-D-27]**. Current limiting: open, no consumer. Real-time pacing: a UI state, never in these crates.

### D-3.8 Fixtures and tests of the contract package (contract 24)

- **Data:** the std pack files and `ecu_a.sim.toml` (D-1.2), their lines in `data.txt`, the rewritten `fixtures/s1/digests/types.txt` if [OD-D-31] (a) is chosen.
- **Code (`hbs_catalog::fixtures`):** `TEXT_*` for the seven std files; `supply_v1()` widened; `relay_v1()`, `debugger_v1()`, `console_v1()`, `can_v1()`, `raw_v1()` as struct literals written from D-3.3; `registry_std()` with all six and the widened product unit table; the stage-1 `registry_two_majors()` and `registry_with_destructive()` kept. `hbs_bench::fixtures::sim_ecu_a()`. `hbs_schema::fixtures`: helpers for the new units (`celsius`, `rpm` is the demo pack's, D-5).
- **Reference tables in `hbs_sim.md` 13** (the wave package writes its table tests from them, D-C3): per std twin, a call sequence with the expected replies and events at each virtual time; the trip rule; the pulse timing; a lookup of an unset key; a rated refusal; the event order at one instant.
- **Tests of the unit:** as D-2.4; plus `UnitTable::product()` equals the document's table row by row.

### D-3.9 What the wave packages close (contract 24)

- **S2-D0 (`hbs_schema`, units half):** the product table; `with_units` (symbol taken, unknown dimension, new dimension with and without base unit); temperature refusal; `dimension_named` round trip.
- **S2-D1 (`hbs_catalog`)**, ACC-2.2 (type part): the six std files decode to their fixtures; one case per new finding kind; `effect_of` and `safe_for` tables for relay and debugger; no input produces `not-supported-yet` any more.
- **S2-D4 (`hbs_sim`)**, ACC-2.5 (twin part: "DUT 규칙이 든 쌍둥이 다섯"): the reference tables of `hbs_sim.md` 13 for the five twins with `sim_ecu_a()`; the nine guarantees of D-3.5; `World::new` refusals for each new name and type mismatch; determinism and split-advance with events.

## D-4. Contract 26: the registry snapshot (`hbs_catalog`, loader in `hbs_files`)

- **Crates:** `hbs_catalog` (pure; deps unchanged: `hbs_text`, `hbs_schema`, grant `hbs_script`), `hbs_files` (the loader that turns discovered packs into registry parts).
- **Document:** `hbs_catalog.md` gains the registry part (sections "레지스트리", "명령", "검색", "스냅샷"); `hbs_files.md` gains "레지스트리 적재".
- **Covers** [design 5]: one immutable snapshot with a generation id from which catalogue search, completion, help cards, typed forms, the AI snapshot and the static checks are all made; the one shape of a command definition; the four kinds of commands; [design 11]: "타입, 동작, 명령, 팩, 단위의 타입 있는 모델과 검색. 세대 id".

### D-4.1 Public surface (sketch)

```rust
pub struct Generation(pub u64);                                                 // + Copy, Ord
pub struct RegistrySnapshot { pub generation: Generation, pub content: Digest, pub registry: std::sync::Arc<Registry> }   // Clone copies a pointer
pub enum PackPlace { Product, User, Project }                                   // + Copy
pub enum PackState { Product, Enabled, NotEnabled, Changed, Development }       // + Copy  [OD-D-34]
pub struct PackEntry { pub id: TypeName, pub version: String, pub place: PackPlace, pub state: PackState, pub digest: Digest,
    pub license: Option<String>, pub has_code: bool, pub drivers: Vec<DriverSummary> }
pub struct DriverSummary { pub id: TypeName, pub implements: Vec<TypeId>, pub groups: Vec<Name>, pub transports: Vec<Name>, pub has_code: bool }

pub struct CommandId { pub name: TypeName, pub major: Option<u32> }             // `supply.on`, `demo.spin_up` + 1
pub enum CommandKind { Member { type_id: TypeId, reading: bool, vendor: Option<Name> }, Keyword, Group, Code }
pub enum CommandOrigin { Type(TypeId), Product, Pack(TypeName), ProjectFile, DutProcedure }
pub struct CommandParam { pub name: Name, pub kind: ParamKind, pub required: bool, pub default: Option<Value>, pub primary: bool,
    pub range: Option<(Value, Value)>, pub limit: Option<Name>, pub help: Option<String> }
pub enum ParamKind { Value(ValueType), Role(TypeName) }
pub enum Effects { Declared(Vec<EffectClass>), Derived(Vec<EffectClass>), NotDerivable { lines: Vec<u32> } }
pub struct Output { pub name: Name, pub value_type: ValueType, pub unit: Option<Unit>, pub origin: Option<Origin>, pub class: Option<ReadingClass> }
pub enum SimSupport { Twin, HostOnly, None }                                    // + Copy
pub struct CommandDef { pub id: CommandId, pub kind: CommandKind, pub origin: CommandOrigin,
    pub title: Option<String>, pub help: Option<String>, pub examples: Vec<String>,
    pub params: Vec<CommandParam>, pub needs_groups: Vec<Name>, pub needs_features: Vec<Name>,
    pub timing: Option<Timing>, pub effects: Effects, pub outputs: Vec<Output>, pub sim: SimSupport }

pub struct RegistryParts { pub packs: Vec<PackPart>, pub pins: Vec<(TypeName, u32)> }          // plain data, made by hbs_files::load_registry
pub struct PackPart { pub entry: PackEntry, pub selected: bool, pub types: Vec<DeviceType>, pub units: Vec<UnitDecl>,
    pub groups: Vec<GroupPart>, pub code: Vec<CodePart>, pub problems: Vec<PartProblem> }
pub struct GroupPart { pub id: CommandId, pub group: hbs_script::Group }       // the parsed group, under the name contract 22 gives the type
pub struct CodePart { /* the declared shape of a code command, in catalog types */ }
pub struct PartProblem { pub file: String, pub diagnostics: Vec<Diagnostic>, pub note: Option<String> }
#[non_exhaustive] pub enum RegistryProblem { DuplicateType { id: TypeId, packs: Vec<TypeName> }, DuplicateCommand { id: CommandId, packs: Vec<TypeName> },
    UnitConflict { symbol: String, packs: Vec<TypeName> }, PackConflict { id: TypeName }, PackAmbiguous { id: TypeName, versions: Vec<String> },
    PinUnsatisfied { name: String, wanted: String }, PackInvalid { pack: TypeName }, GroupRecursion { ids: Vec<CommandId> } }
pub enum CommandLookup<'a> { Found(&'a CommandDef), Missing, Ambiguous(Vec<CommandId>) }
pub struct Hit<'a> { pub command: &'a CommandDef, pub matched: HitField }
pub enum HitField { Id, Title, Help }                                           // + Copy

impl Registry {
    pub fn new(types: Vec<DeviceType>, units: UnitTable) -> Result<Registry, RegistryError>;   // kept: a registry without packs (the simulator's)
    pub fn build(parts: RegistryParts, product_units: UnitTable) -> Registry;                  // S: never fails; problems are content
    pub fn packs(&self) -> &[PackEntry];
    pub fn problems(&self) -> &[RegistryProblem];
    pub fn types(&self) -> &[DeviceType];  pub fn units(&self) -> &UnitTable;                  // kept
    pub fn lookup(&self, name: &TypeName) -> TypeLookup<'_>;                                   // widened: honours pins
    pub fn type_by_id(&self, id: &TypeId) -> Option<&DeviceType>;
    pub fn pack_of_type(&self, id: &TypeId) -> Option<&PackEntry>;
    pub fn commands(&self) -> &[CommandDef];                                                   // every kind, in the order of D-4.2
    pub fn command(&self, name: &TypeName) -> CommandLookup<'_>;                               // group and code commands by qualified name
    pub fn members_of(&self, id: &TypeId) -> Vec<&CommandDef>;                                 // the generated member commands of one type
    pub fn units_of(&self, dimension: Dimension) -> Vec<&Unit>;
    pub fn search(&self, query: &str, limit: usize) -> Vec<Hit<'_>>;                           // S  [OD-D-38]
}
pub fn group_command(id: CommandId, group: &hbs_script::Group, origin: CommandOrigin, registry: &Registry) -> CommandDef;   // S
```

`hbs_files::load_registry(places, project, states) -> RegistryParts` (D-2.3) does the IO: discovery, loading, pin selection of pack versions, and the mapping of `hbs_bench::PackManifest` to `PackEntry`. `hbs_catalog` never sees a manifest type: `hbs_catalog` and `hbs_bench` are in one tier and do not depend on each other ([S1-C plan 6]: "`hbs_bench` does not depend on `hbs_catalog`"). **[OD-D-35]**

### D-4.2 Behaviour the document must state

**What a registry holds.** The packs that were discovered (every one, also those with problems), the types, the unit table (product units plus pack units), the commands, the problems. It is immutable; nothing after `build` changes it.

**Which packs contribute.** A pack contributes its declarations when it is selected (one version of its id fits the pins or is the only one) and its manifest decoded. Its `state` is carried, not interpreted here. **[OD-D-34]**: types, units and group commands are static data and are in the registry for every selected pack, whatever its state; drivers and code commands are listed with the state, and whether they may be used (a process start, bytes to a device, lines of the pack on an armed bench) is decided by the enabling rule at the place that starts a process or arms a bench (stage 3). A simulated session starts no pack process [design 7].

**Selection and pins.** Without a project file: an id found in one version is selected; an id with two versions is `PackAmbiguous` and none is selected. With `[pack]` pins: the requirement must fit exactly one found version, else `PinUnsatisfied` or `PackAmbiguous`; a found pack the project does not pin is selected by the first rule. A pack in conflict (D-2.3) is never selected. `lookup(name)`: a pinned type name answers the pinned major or `Missing` (and the problem list holds `PinUnsatisfied`); an unpinned name answers as in stage 1: `Found` for one major, `Ambiguous` for two ([S1-C plan OD-25]).

**Nothing wins silently.** Two selected packs that declare the same type id, the same command id or the same unit symbol: neither declaration is in the registry and the problem names both packs ([QR FB-8]). The rest of both packs stays.

**Commands, one shape [design 5].**

| Kind | Made from | Id | Notes |
|---|---|---|---|
| member of a type | every verb and every reading of every type, groups included | `<type name>.<member>`, major of the type | generated at `build`; never declared twice [design 3]. `needs_groups` holds the member's group. `effects`: `Declared`; a by-safe-side effect lists both classes. A reading has `reading: true` and the effect `observe` |
| vendor member | **[OD-D-25]** | `<type name>.<vendor>.<member>` | flagged, so that the layers that show it can write "벤더 고유" |
| engine keyword | a constant table of this crate keyed by `hbs_script::Keyword` | the keyword | title and help only; no parameters are modelled (the grammar is contract 22). **[OD-D-39]** |
| group | a pack's `[[command]]` group entries; `group_command` for a project command file or a DUT procedure file | pack groups: the manifest's id with its major; project groups: the bare name; DUT procedures: `dut.<name>` | parameters from the `param` lines (role parameters are `ParamKind::Role`), help from `about`. Effects are derived from the inner lines: each `role.verb` whose role is a role parameter is looked up in the registry by the parameter's type; nested `call`s are followed; recursion is `GroupRecursion`; a line that cannot be resolved makes the result `NotDerivable` with the line numbers (it is not guessed and not dropped) |
| code command | a pack's `[[command]]` code entries | the manifest's id | effects `Declared`; `sim` is `HostOnly` only when declared, else `None`; nothing runs it before contract 39 |

Project command files and DUT procedure files are not part of the snapshot: they are documents of the workspace, chosen by a test's `import` and by the profile. `group_command` gives them the same definition shape, with the registry as the only context. **[OD-D-37]**

**Order.** `commands()` is sorted by id bytes; `types()` by type id; `packs()` by id then version. The stage-1 sentence "the order is the order given to `new`" stays true for `new` only.

**Search. [OD-D-38]** `search(query, limit)`: case-insensitive for ASCII letters, otherwise bytes; the query's characters must appear in order (a subsequence) in the id, else in the title, else in the help. Rank: id before title before help; inside a field an exact match, then a prefix, then a match at a segment start (after `.` or `_`), then any; ties by id bytes. An empty query answers every command in `commands()` order. `limit` cuts after ranking. The properties the wave package tests: every hit matches by the rule; no command that matches is missing when `limit` allows; the order is total and equal for equal inputs; a query equal to an id puts that command first.

**Optional metadata.** `title`, `help`, `timing`, a parameter's `help`, an output's `origin` and `class` are `None` when the source did not write them: "제공 안 됨" [design 5]. No default text is made from a name.

**Snapshot and generation.** `RegistrySnapshot` is the value handed around ("세대 id가 붙은 `Arc`"). `generation` is given by the supplier of snapshots (the workspace service of contract 27, or `hbs_cli` for one run): it rises whenever the supplier builds a snapshot from changed inputs (enabling, disabling, a changed pack file, a changed project file) [design 4]. Two snapshots with equal `generation` from one supplier have equal content; `content` is what two processes compare. **[OD-D-36]**

**For completion** [design 5] the snapshot answers: the members of a role's type (`members_of`), the missing required parameters (`CommandParam::required`), the units of a parameter's dimension (`units_of`), the words of an enumeration (`ValueType::Enum`). The `$dut.` values of a matching type come from the profile: `DutProfile::values()` of contract 23 lists every path of `value_at` with its value. The order of the completion list is contract 28's.

### D-4.3 Callers must not assume

- A registry without problems. A pack in `packs()` contributed anything.
- A driver or a code command listed in the registry may be started.
- `Effects::Derived` of a group equals what a plan will send: the plan expands the group for one call with its arguments (contract 25); the derived list is the union over the lines.
- Generations compare across suppliers or processes. A greater generation means "newer than" only for one supplier.
- `search` ranks by meaning or by use. The rule is textual.
- A command of kind `Member` exists on a device: the opened endpoint's groups decide [design 3].
- The cost of `build`, `search` and the lookups. `build` is not for a render path (PF-1); a view keeps the snapshot.

### D-4.4 Digests of the registry (`hbs_files`)

- **Type set digest.** The stage-1 rule and function stay ([files.md 6]: lines `type <type id> <file digest>`, sorted). It is what both ends of a simulated session compare as `manifest_sha256` (contract 18, [sim.md 27] H4): the simulator receives type files only and can compute nothing else.
- **Registry content digest.** New, `registry_content_digest`: SHA-256 of the lines `pack <id> <version> <pack digest>` for every selected pack and `pin <type name> <major>` for every type pin, each plus LF, sorted by bytes. A pack digest covers the manifest and every listed file (D-2.3), so types, units and command files are covered through it. This digest is `RegistrySnapshot::content` and the `registry` line of the run input digest.
- **Run input digest.** This part fixes two of its lines: one `dut` line per file of the profile chain, leaf first, and `registry <registry content digest>`. The lines for imported command files, the DUT procedure file and the bench file belong to the widening of contract 21 by the host part (follow-up F-4).

### D-4.5 Fixtures, tests, what the wave closes (contract 26)

- **Code (`hbs_catalog::fixtures`):** `parts_std()`, `registry_std()` (now with the pack `std`, its six types and their member commands), `snapshot_std()` (generation 1; its content digest is computed by hand and shown in `data.txt` with the text that was hashed), `registry_conflict()` (two hand-made packs that declare one type id), `parts_pinned()` (a type with two majors and a pin).
- **Document tables:** the member commands of `supply@1` and `relay@1` written out (id, kind, effects, parameters); a search table (query, expected ids in order) over `registry_std()`.
- **Unit tests:** as D-2.4; `registry_content_digest` with a hand-computed expectation.
- **S2-D1 closes** (with the type part, ACC-2.2 "검색 속성"): `Registry::build(parts_std(), ..) == registry_std()`; the selection, pin and conflict tables; the generated members of the six std types against the document table; the group rows with groups written in the test (derived effects, a nested call, recursion, an unresolvable line); the search properties and the search table.
- **S2-D3 closes:** `load_registry` over the repository's `packs/` and the example project gives `parts_std()` plus the pack `acme.relay8` with its driver summary; the content digest of `data.txt`.

## D-5. Contract 30: the demo pack, part 1 (pack files, no crate)

- **What it is.** A pack the product source does not know [design 12]: a namespaced type with its twin, a pack unit of a pack dimension, a limit kind that binds to a `[limit.*]` of the DUT profile, an event, and a group command. Part 2 (stage 3) adds a descriptor driver with `[sim]`; part 3 (stage 5) adds a code command. The folder is not `hbs_testkit`'s (ADR 0024 F).
- **Where. [OD-D-40]** `fixtures/s2/demo/` is a project; the pack lies where a project pack lies: `fixtures/s2/demo/.hbstudio/packs/demo/`. So discovery, the project place and the pins are exercised by the same files.
- **Document:** `docs/interfaces/demo-pack.md`: the files and their bytes, what each stage adds, the rule below, the scenario ids.

**The rule that makes it a proof.** No file under `crates/*/src/` outside `src/fixtures/`, and no file under `packs/`, names the pack, its type, its unit or its command. Tests and fixtures may. The unit's report shows the search command and its empty result; a mechanical check is follow-up F-9.

### D-5.1 Files (hand-written)

| File under `fixtures/s2/demo/` | Content the document fixes |
|---|---|
| `hbstudio.toml` | `schema = 1`, `[pack]` with `demo = "=0.1.0"`, `[type]` with `"demo.fan" = 1` |
| `.hbstudio/packs/demo/pack.toml` | `id = "demo"`, `version = "0.1.0"`, `host_api = "^1"`, `license`, `files` (three), one `[[type]]`, one `[[command]]` with `id = "demo.spin_up@1"` and `file = "commands/fan.hbt"`; no driver |
| `.hbstudio/packs/demo/types/fan.type.toml` | `type = "demo.fan@1"`, `per_channel = false`, `limit_kinds = ["speed"]`; `[unit.rpm]` with `dimension = "demo.rotation"`, `factor = "1"`; verbs `set_speed(speed)` setpoint with `limit = "speed"`, `start` energize, `stop` de_energize; levels `speed` (unit `rpm`, measured) and `state` (`stopped`, `running`); event `alarm` with fields `code` (int) and `text` (text), `default_field = "code"`; fixed safe state `stop` confirmed by `state == stopped`; twin: state `target` and `state`, reading `speed` = `target` while running, else `0 rpm`; rating `speed` with max `5000 rpm` |
| `.hbstudio/packs/demo/commands/fan.hbt` | `group spin_up` with `about`, `param fan demo.fan`, `param speed` of the pack dimension with a range and a default, the lines `fan.set_speed speed=$speed` and `fan.start` |
| `duts/rig_a.dut.toml` | `[limit.fan_speed]` with `max = "3000 rpm"`; `[rail.vbat]`; role `cooler` of type `demo.fan` with `[role.cooler.limits]` `speed = "fan_speed"`; role `main` of type `supply` feeding `vbat` (a std role beside a pack role); `sim = "rig_a.sim.toml"`; `safe_order = ["cooler", "main"]` |
| `duts/rig_a.sim.toml` | one rule: `cooler.state == running` and `cooler.speed >= 2800 rpm`, after 200 ms, `emit` the event `alarm` with code 7 on role `cooler` |
| `tests/fan.hbt` (scenario `demo_fan`) | test 1: `call demo.spin_up fan=cooler speed=1200rpm`, a window that expects `cooler.speed` in a range and `never cooler.alarm`; test 2: spin to 2900 rpm, a window that expects `cooler.alarm.code == 7`; teardown `cooler.stop` |
| `tests/fan_limit.hbt` (scenario `demo_fan_limit`) | one action `cooler.set_speed speed=3500rpm`: refused before anything runs; the refusal names `limit.fan_speed.max` |
| `runs/demo_fan.run.jsonl`, `runs/demo_fan_limit.run.jsonl`, `transcripts/demo_fan.transcript` | reference records and session, written by hand from the record core, bundle A and bundle B documents (unit row h, after contracts 25 and 29) |

The texts of the two test files and of `commands/fan.hbt` are written from contract 22's grammar by this unit. They are not part of contract 22's corpus; the lead adds them to its lossless property set (follow-up F-1).

### D-5.2 Rust fixtures and what the packages close

- `hbs_catalog::fixtures`: `TEXT_DEMO_FAN`, `demo_fan_v1()`, `parts_demo()` (std and demo), `registry_demo()`. `hbs_bench::fixtures`: `manifest_demo()`, `project_demo()`, `dut_rig_a()`, `sim_rig_a()`. Digest lines in `data.txt`.
- **S2-D1, S2-D2, S2-D3** assert the equalities for the demo files as for the std and example files, and `load_registry` over the demo project gives `parts_demo()` with place `Project`.
- **S2-D4** runs the demo twin table of `hbs_sim.md` 13: spin, read, the alarm rule at exactly 200 ms, the rated refusal at 6000 rpm.
- **ACC-2.6 ("바깥 팩의 타입과 그룹이 창 없이 적재, 검사, 실행, 기록된다")** is closed in two places that are not packages of this part: the engine package of wave 4 runs the plan of `demo_fan` against `World` (process-free) and compares with the hand-written events; a stage-2 host package runs `hbs run` on the demo project with the real `hbs-sim.exe` and compares with `demo_fan.run.jsonl` and `demo_fan.transcript`. Design 12's stage-2 table has no package for `hbs_cli` and `hbs_simhost`. **[OD-D-41]**

## D-6. Fixture and reference-file table (rows to add to `fixtures/README.md`)

| Files | Owner | Version field | How compared | Who reads |
|---|---|---|---|---|
| `packs/std/pack.toml` | 24 | `host_api` | loaded, equals the pack part `std` of `parts_std()` | `hbs_files`, `hbs_cli` |
| `packs/std/types/*.type.toml` (six) | 24 | the major in `type` | decoded, equals the `hbs_catalog::fixtures` value of that type | `hbs_files`, `hbs_catalog`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/**/*.toml` | 23 (the model file: 24) | `schema = 1` where the schema has it | decoded, equals the `hbs_bench::fixtures` value | `hbs_files`, `hbs_bench`, `hbs_plan`, `hbs_cli` |
| `fixtures/s2/example/build/**/app.elf` | 23 | none (bytes) | `image_segments` equals the document's segment table; digest | `hbs_files` |
| `fixtures/s2/demo/**` (pack, project, tests) | 30 | as the kinds above | as the kinds above | `hbs_files`, `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/demo/runs/*.run.jsonl`, `transcripts/*.transcript` | 30 | `record` in the header; the transcript's first line | as the stage-1 rows of the same kinds | `hbs_wire`, `hbs_run_store`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/digests/data.txt` | 23, 24, 30 | first line `hbs-digests 1` | `hbs_files::digest` of each file; the pack digests and registry content digests with the text that was hashed | `hbs_files` |

The rules 1 to 8 of the README stay. Rule 6 gets one sentence: stage-2 files hold addresses only of the forms of [design 14] (`192.0.2.0/24`, `localhost`, `EXAMPLE` serials).

## D-7. The work cut of this part

### D-7.1 Contract units (inside the N-lane contract package of stage 2)

Units of one row touch disjoint paths. "Needs" names what must be merged into the package branch before the unit starts.

| Row | Unit | Needs | Paths (besides the description documents named in D-2 to D-5) |
|---|---|---|---|
| a | data scaffold: the new fields of D-2.1, D-3.1, D-3.5, D-4.1 with empty values, the builders of D-C2, the literal fixes downstream, the manifests of D-8 | the `hbs_schema` and `hbs_script` skeleton rows of contract 22 | `crates/hbs_bench/**`, `crates/hbs_catalog/**`, `crates/hbs_sim/**`, `crates/hbs_files/**`; `src/**` and `tests/**` of `hbs_plan`, `hbs_record`, `hbs_engine`, `hbs_simhost`, `hbs_cli` (literals only); protected: `crates/hbs_files/Cargo.toml`, `Cargo.lock` |
| b | contract 24, units (`hbs_schema`) | a | `crates/hbs_schema/**` |
| c | contract 23 (`hbs_bench`, `hbs_files`) with the example data | b | `crates/hbs_bench/**`, `crates/hbs_files/**`, `fixtures/s2/example/**` except `duts/ecu_a.sim.toml`, `fixtures/s2/digests/data.txt`, `fixtures/README.md` |
| c | contract 24, type model and std pack (`hbs_catalog`) | b | `crates/hbs_catalog/**`, `packs/std/**` |
| d | contract 24, twin model (`hbs_sim`), model effects (the model files of `hbs_bench`), `ecu_a.sim.toml` | both units of row c | `crates/hbs_sim/**`, the model source and model fixture files of `crates/hbs_bench/`, `fixtures/s2/example/duts/ecu_a.sim.toml` |
| e | contract 26 (`hbs_catalog` registry part, `hbs_files` loader signatures) | d | `crates/hbs_catalog/**`, `crates/hbs_files/**` |
| f | contract 30, files and model fixtures | e | `fixtures/s2/demo/**` except `runs/` and `transcripts/`, the demo fixture files of `hbs_catalog` and `hbs_bench`, `docs/interfaces/demo-pack.md` |
| g | re-issue of the stage-1 references **[OD-D-31]** | c (catalog), e, and the host part's record and transcript rows | `fixtures/s1/**`, the digest fixtures of `hbs_catalog` and `hbs_record` |
| h | contract 30, scenario references | f, contract 25 (plan fixtures), contract 29 (bundle B) | `fixtures/s2/demo/runs/**`, `fixtures/s2/demo/transcripts/**`, the demo plan and event fixtures in the owning crates |

Each unit's acceptance is the list of [S1-C plan 7.1]: the skeleton compiles, fixtures return values, every "real" function has its test, a self-test per data file, the core gate passes, the stage stub appears only where the plan says. In addition for this stage: every stage-1 test still passes. After the last row the lead runs the full gate and sets contracts 23, 24, 26, 30 to "골격 병합".

### D-7.2 Wave packages

Scope of every package, for its crate only, as in [S1-C plan 7.2]: `path crates/<crate>/src/*.rs`, `path crates/<crate>/src/<dir>/**` for each implementation directory the brief grants (never `src/fixtures/`), `path crates/<crate>/tests/**`. No `protected` entry. `base` is the main commit that holds the contracts and the previous wave.

| Id | Wave (design 12) | Lane | Crate | Extra `crate` entries | Documents it reads | Acceptance |
|---|---|---|---|---|---|---|
| S2-D0 | 1 (not in the design's table) | N | `hbs_schema`: units and dimensions. One package together with the value-type half of contract 22 (follow-up F-2) | `hbs_script`, `hbs_catalog`, `hbs_bench` | `hbs_schema.md` | D-3.9, first item |
| S2-D1 | 2 | N | `hbs_catalog` | `hbs_plan`, `hbs_sim`, `hbs_files` | `hbs_catalog.md`, `hbs_schema.md`, `hbs_script.md`, `demo-pack.md` | ACC-2.2 type and search part: D-3.9 second item, D-4.5, D-5.2 |
| S2-D2 | 2 | N | `hbs_bench` | `hbs_plan`, `hbs_sim`, `hbs_files` | `hbs_bench.md`, `hbs_schema.md`, `hbs_script.md`, `demo-pack.md` | ACC-2.2 bench part: D-2.5 first item, D-5.2 |
| S2-D3 | 2, after S2-D1 and S2-D2 | N | `hbs_files` | `hbs_run_store`, `hbs_simhost`, `hbs_cli` | `hbs_files.md`, `hbs_bench.md`, `hbs_catalog.md`, `demo-pack.md` | ACC-2.3: D-2.5 second item; D-4.5 last item; D-5.2 |
| S2-D4 | 3 (design 12 puts it in wave 4 with the engine) | N | `hbs_sim` | `hbs_engine`, `hbs_simhost` | `hbs_sim.md` 1 to 16, `hbs_catalog.md`, `hbs_bench.md`, `demo-pack.md` | ACC-2.5 twin part: D-3.9 third item, D-5.2 |

- S2-D1 and S2-D2 start when the full `hbs_script` of wave 1 is merged: both parse conditions with reading arguments and S2-D1 reads parsed groups.
- S2-D3 runs after S2-D1 and S2-D2 in the same wave: it calls both decoders when it loads a pack, and its acceptance is the decoded value of every data file. This is the stage-1 inner order of wave 2 turned around ([S1-C plan 7.2]); with two build slots it costs no time.
- S2-D4 is pulled to wave 3: the twin depends only on `hbs_catalog` and `hbs_bench`, and the engine's wave-4 tests use `World` as their port (dev-dependency). In wave 3 the N lane has one other package (`hbs_plan`), so a slot is free. The lead decides with the wave table of the whole stage.
- The last package of each crate removes that crate's `NotInThisStage` and, for `hbs_bench` and `hbs_catalog`, the `NotSupportedYet` kind.
- Review (ADR 0026): the five packages are pure data crates and one IO crate without device or protocol contact; none is on the list of crates with a separate review. `hbs_files` decides which files of a pack folder are read; the lead may want a review of S2-D3 for the path rules.

## D-8. Manifest and policy changes

Made by the contract package, row a (`protected` entries exact):

| File | Change | Why |
|---|---|---|
| `crates/hbs_files/Cargo.toml` | normal dependencies `hbs_script`, `hbs_catalog`, `hbs_bench` (today dev-dependencies only); dev-dependency `proptest` | pack loading calls the two decoders and the script parser; the locality property is a property test (AGENTS 12). `tools\policy\layers.json` already allows `hbs_files` the set `@pure_data` |
| `Cargo.lock` | regenerated | the new edges; no new external package |
| root `Cargo.toml` | none | `proptest` is already a workspace dependency; no new crate enters in this part |
| `tools/policy/layers.json` | none with the recommendations. If [OD-D-35] is answered with option (a): `crates.hbs_catalog.extraDeps` gains `hbs_bench` | |
| `tools/policy/wire-fields.txt`, `wire-keys.txt` | none from this part; D-C5 is a constraint on key names that the `scans` stage enforces | |
| the manifests of `hbs_bench`, `hbs_catalog`, `hbs_sim`, `hbs_schema` | none | the `fixtures` features and their forwarding stay as they are |

For the lead's ledger (`dependencies.md`): `proptest` gains `hbs_files` as a user; the uses the `sha2` row already names (pack trust hash, manifest hash, image hash) become real. No external crate is requested: version requirements are read by hand ([OD-D-2]) and the three image formats are read by hand ([OD-D-15]).

No new setting, environment variable or command-line option comes from this part: the pack places are given by the caller, the project root is found from the test path, and pins are a project document (ST-2, ST-8). Where the user place comes from (the known-folder call, ST-6) is the host part's.

## D-9. Where every deferred item of stage 1 lands

Items the stage-1 plans, decisions and contract documents deferred to stage 2 or to contracts 22 to 30, as far as they concern data. "Open" = no stage-2 contract of this part carries it; the row says who must.

| Deferred item | Source | Lands in |
|---|---|---|
| the subset marker `NotSupportedYet` in `hbs_bench` and `hbs_catalog` | [S1-C plan 0] C-7 | contracts 23 and 24; removed by S2-D2 and S2-D1 (D-C1). The mechanical end check is open: F-9 |
| std pack manifest; the fixed list `types\supply.type.toml` | [S1-C plan OD-7], [catalog.md 8], `hbs_cli.md` 15 | `packs/std/pack.toml` (24), manifest schema and discovery (23), loader (26). Removing the constant in `hbs_cli` is open: host part, F-4 |
| all other DUT keys, `extends`, `[limit.*]` | [bench.md 9], [S1-C plan] contract 16 | 23, D-2.2 |
| benches, wiring, rating intersection, safety fingerprint, manifest model | [bench.md 9] | 23, D-2.1 and D-2.2 |
| the descriptor file model | [bench.md 9] "기술 파일의 모델" | open by design: contract 35 (stage 3). Contract 23 digests the file and decodes only the manifest's pointer to it |
| `hbstudio.toml`, version pins, bare type names | [S1-C plan OD-25], [catalog.md 7] | 23 (file, [OD-D-1]), 26 (`lookup` with pins) |
| range patches, excerpts, pack discovery | [files.md 9] | 23, D-2.3 |
| image segment reader | [files.md 9] ("뒤의 계약"), [design 12] stage 2 wave 2 | 23, D-2.3; the lead registers it under contract 23 (F-7) |
| the test that compares `runs.txt` with `registry_digest` and `run_input_digest` | [files.md 11] | S2-D3 with the re-issued digest files of row g |
| the other four types and `raw` | [catalog.md 11] | 24, D-3.3 ([OD-D-24] for `raw`) |
| groups, events, streams, ratings, pack units, primary parameter, help | [catalog.md 11] | 24, D-3.2 |
| vendor verbs | [catalog.md 11], TYP-11 | id form and flag in 26; the declaration form is open ([OD-D-25]): contract 34 or 35 |
| commands, search, generation id, snapshot | [catalog.md 11], [S1-C plan] contract 17 | 26 |
| spelling functions for the reading class and the type words | [catalog.md 11], [schema.md 12] ("`Dimension`의 철자") | type and dimension words move to `hbs_schema` with `dimension_named` (24, D-3.4); a spelling function for the reading class stays open until a consumer asks |
| temperature and data units; `kB` factor; `degC` arithmetic | [S1-C plan OD-20], [schema.md 12] | 24, [OD-D-23] |
| units added by packs | [S1-C plan OD-42], [schema.md 12] | 24, D-3.4, [OD-D-22] |
| the word `unknown` | [S1-C plan OD-44], `hbs_engine.md` 13 | declaration in 24 ([OD-D-20]); the judging rule is the engine part's (F-3) |
| the other four twins, events and `emit`, console lines, memory values | [sim.md 11], [S1-C plan] contract 44 | 24, D-3.5 and D-3.6 |
| streams with credit | [S1-C plan] contract 44 | the world hands out events (24, D-3.5 item 6); subscription, credit, barrier, watermark: contract 29 and the simulator host |
| trip, protection, ratings of twins | [sim.md 11] | 24 (twin rule, rating) |
| current limiting, noise | [sim.md 11] | open, no consumer; noise never (determinism) |
| fault modes of twins | [sim.md 11], TS-19 | open by design: the stage-3 safety gate; no stage-2 contract |
| the observable for the safe plan at end of input | [S1-C plan] contract 44 "Not verified in stage 1", [sim.md 27] | open: contract 31 (stage 3) |
| reading arguments and other condition forms in models and twins | [sim.md 11] | grammar: contract 22; use in twins and models: 24 |
| real-time pacing | [sim.md 11] | never in these crates (a UI state, [design 7]) |
| content of the opaque members `settings`, `target`, `ratings`; who makes `groups` | [S1-C plan OD-41], `hbs_wire.md` 12 | `settings` and `target`: schema in the manifest (23), carried as written; `ratings`: the shape of [OD-D-10], written into `hbs_wire.md` by the wire part (F-5); `groups` and `ratings` of a simulated open: `World::opened` (24). `identity`, `unit`, `sent`, `mode: safe_only`: open, contracts 31 and 32 |
| record and wire spelling of `Int`, `Bool`, `Text` values | `hbs_record.md` 4.5 and 10, `hbs_wire.md` 12 | decision in this part ([OD-D-30]); the text is the wire and record part's (F-5) |
| reading record lines that carry pack units | `hbs_wire.md` 12 | open: F-5 |
| the plan does not read a role's `needs`; ordered comparison on word fields | [S1-C dec 12] | contract 25; this part gives the data (`needs`, opened groups, field types) |
| the safe-plan word for "leave as it is" | [S1-C plan OD-33] | 24: a role position without a verb contributes no safe-plan entry ([OD-D-19]); the end state such a role gets is the engine part's (F-3) |
| CLI subcommands and options | [S1-C plan OD-42] | open: no listed contract; [OD-D-41] |
| the catalogue matcher behind the picker | [S1-CG plan] picker "the matcher is the catalog search of stage 2" | 26, `search` ([OD-D-38]) |

## D-10. Open decisions

"Blocks" names what cannot be written without an answer. "Can wait" = the recommendation is safe to build on and can change by a small contract change before its first real consumer.

| # | Question | Options | Recommendation, reason, impact | Blocks |
|---|---|---|---|---|
| OD-D-1 | Shape of `hbstudio.toml`. The design says it pins packs and type versions and shows no example | (a) `schema`, `[pack]` id = requirement, `[type]` name = major; (b) arrays of tables with `id` and `version`; (c) type pins only | (a). One line per pin, so a pin is one diff line (design 1, principle 1). The lead adds the example to design 14 | 23 (project part), 26 (pins), the example and demo projects |
| OD-D-2 | How versions and requirements are read (`version`, `host_api`, pins) | (a) by hand in `hbs_bench`: `x.y.z`, `=x.y.z`, `^x[.y[.z]]`; other forms are a finding with the raw text; (b) request the `semver` crate (a ledger change; a pure crate cannot use it, so reading moves to `hbs_files`); (c) versions are opaque strings, equality only | (a). The design shows `0.1.0` and `^1` only; pre-release and build tags are refused visibly until someone needs them | 23 |
| OD-D-3 | How a role binds a limit kind to a `[limit.*]` when it is not a rail | (a) `[role.<r>.limits]` kind = limit name; bound twice (also by `feeds`) is an error; (b) role keys `limit_<kind>`; (c) the limit names its roles | (a). Design 2: the role binds the kind. No precedence between two bindings (FB-8) | 23, the demo profile, guard tests for types that are not supplies |
| OD-D-4 | The key that links a DUT procedure file (`call dut.<name>`, design 6.8) | (a) `procedures = '<path>'`, one file; (b) an array; (c) a file-name convention beside the profile | (a). A convention is an implicit choice (design 1, principle 7). No stage-2 scenario uses it | can wait; 25 needs it for `dut.` calls |
| OD-D-5 | Shape of an `[image]` entry: design 14 shows a path string; design 7 needs a `sha256` pin, and a raw binary needs a base address | (a) a string, or a table `{ path, sha256, base }`; (b) table only (design 14's example changes); (c) parallel tables | (a). Keeps the design's text valid | 23 |
| OD-D-6 | Types of `[var]` values ("단위 붙은 변수") | (a) by TOML type; a string that `Quantity::parse` reads is a quantity, else text; (b) strings are text, quantities are `{ quantity = ".." }`; (c) two tables | (a). The same literal rule as `[initial]` and twin values. Cost: a text such as `12 V` cannot be a text variable; a wrong reading shows as a type finding where the variable is used | 23; `$dut.var` typing in 25 |
| OD-D-7 | `extends`: what a layer replaces; arrays; depth; where ancestor findings show | (a) as D-2.2: named entries of `rail`, `limit`, `role` and whole `image`, `var`, `identify`; arrays replaced; depth bound 8; `extends-invalid` at the leaf; (b) the whole top-level table (`[rail.vbat]` drops other rails); (c) key-level merge | (a). Design 14: "적은 표는 통째로 바뀐다(합치지 않는다)", and its example writes `[rail.vbat]`. (c) contradicts it | 23 (`resolve_profile`, `dut_ecu_b()`) |
| OD-D-8 | Keys the design names without spelling: an idle limit the profile may shorten (design 7), the station number of an instance (`unit` in the `device.open` sketch), the form of an `allow_unguarded` entry | as D-2.2; or leave them out until stage 3 | Decode them now: the contract is "TOML 스키마 전체" and the fingerprint lists limit times and the allow list | can wait |
| OD-D-9 | Wiring rules where the design says only `instance[.endpoint][.channel]` | (a) the table of D-2.2: no first channel, a wire in both tables is a problem, a shared channel is a problem, two readings are `Ambiguous`; (b) per-DUT wiring overrides common wiring; shared channels allowed | (a). Design 1 principles 2 and 7. A legitimate shared channel has no case in the design; if one appears it is a contract change | 23 (`resolve_wiring`); first real consumer is stage 3 |
| OD-D-10 | Shape of a rating and the reach rule | (a) one rating per limit kind and endpoint `{ kind, min?, max }`; reach is checked only against a rail's `nominal`; (b) per channel; (c) opaque | (a). It is what "DUT 한계와 교집합" needs. The `ratings` member of bundle A is opaque today ([S1-C plan OD-41]); this fixes its content | 23, 24 (twin rating), `hbs_wire.md` (F-5) |
| OD-D-11 | Form of the safety fingerprint | (a) sorted text lines with values as written; (b) values normalised to base units; (c) a hash of the model in declaration order | (a). No normalisation rule to get wrong; a re-spelled limit disarms, which costs one re-arm of a session | 23; consumer stage 3 |
| OD-D-12 | Manifest shapes the design does not show (`[[type]]`, group `[[command]]`, `[[unit]]`, the `settings` and `target` schemas), two contradictions: design 4 puts `open_effects` and `identify` in `[[driver]]` while design 14 writes them in the descriptor; design 4's `program = "bin\\adapter.exe"` against design 6.3's `/` rule | (a) as D-2.2: manifest keys per design 4, `/` only, schemas in the parameter shape of design 14's code command; (b) follow design 14 for the two keys | (a). "매니페스트가 유일한 원천" (design 4). Whether a descriptor may also carry the two keys is contract 35's. Design change (small): the lead corrects the `program` example | 23, 30 |
| OD-D-13 | What ties a declared id to its pack | (a) every declared id starts with the first segment of the pack id; `std` declares bare names; (b) the pack id is the name space (one segment); (c) no rule, conflicts only | (a). Design 14: pack `acme.relay8`, driver `acme.relay8`, command `acme.adc_read` | 23, 26, 30 |
| OD-D-14 | The set of TOML patch operations | (a) set value, insert key, remove key, append table; (b) set value only; (c) more (rename, reorder) | (a): what the bench setup flow of design 10 writes. The consumer is stage 4 | 23 (`hbs_files`); can change before stage 4 |
| OD-D-15 | Image reading details the design leaves: which ELF address, which HEX records, size bound | (a) as D-2.3 (program headers, physical address, file size; HEX 00 01 02 04); (b) virtual address; (c) sections | (a). Design 7 names program headers. The document says this was derived from the formats and not checked against a tool chain on this PC | can wait until 25 compares with `flash_regions` |
| OD-D-16 | Hand-made tree fixtures for the stage-2 files | (a) none: wave tests declare trees with `TreeBuilder`, S2-D3 closes file equality; (b) one per file as in stage 1 | (a). ADR 0026 decision 3; about fifteen files otherwise | unit c |
| OD-D-17 | How the plain structs grow | (a) add fields, fix every literal once in row a, add builders; (b) side structs looked up by name; (c) constructors and private fields | (a). Cost: mechanical edits in the tests of eight crates, once | row a |
| OD-D-18 | Spellings of the type-file keys of D-3.2, and three additions the design does not name: a `state` level for `console` and for `can` (to confirm their safe states), and the rule that relay `state` declares the ceiling `setpoint_readback` and a device without `readback` lowers it | the table of D-3.2; or the author's alternative per row | The table. The unit fixes the final spelling in the document and the lead confirms it, as in stage 1. The lead re-aligns design 14's excerpt afterwards (ADR 0027 C) | 24 (type model, the six files) |
| OD-D-19 | Relay: "역할의 `safe` 위치 반대쪽이 energize다". Debugger: the role writes the safe state. `raw`: none | (a) `effect = { toward_safe, otherwise }`, `[safe.position.<word>]`, `safe = "none"`; (b) both relay verbs `energize` (opening needs arming: against design 1 principle 6); (c) the profile declares each verb's effect | (a). Declared in the type, selected by the role's word, nothing read from a verb's name | 24; effect lookup in 25 and the guard |
| OD-D-20 | The word that means "not known" ([S1-C plan OD-44]) | (a) field key `not_known`; a condition over such a value is 판정 불가; (b) no declaration (stage 1: an ordinary word); (c) a fixed product word | (a). (c) reads meaning from a name. The judging rule belongs to the engine part | 24 (files); F-3 |
| OD-D-21 | Ratings of twins | (a) `[twin.rating.<kind>]` in the type file; (b) plus a per-role override in the model; (c) none in stage 2 | (a). The values are the twin's and are documented as no instrument's. (b) when a scenario needs a device that falls short | 24 |
| OD-D-22 | Pack units: where they are declared (design 3: the type file; design 4: `[[unit]]`), and how a pack dimension fits `Dimension`, which is `Copy` | (a) both places, one shape; `Dimension::Pack(DimensionId)`; the dimension words in `hbs_schema`; (b) `Dimension::Named(String)` (not `Copy`: every crate that copies a dimension changes); (c) pack units only in product dimensions (no `rpm`) | (a). Design 3 names `rpm`, `Pa`, `dBm`, which have no product dimension. A logarithmic unit is its own dimension | 24 row b, the demo pack, F-5 |
| OD-D-23 | `kB` and `MB`; `degC` ([S1-C plan OD-20]) | (a) factors of 1000; `degC` and `K` exist, comparing or converting between them is a typed error; (b) 1024; full offset arithmetic; (c) leave both families out again | (a). No first-release type uses temperature (design 13), but the type word exists in design 6.8 | can wait |
| OD-D-24 | `raw`: a type file, and how `query` returns bytes | (a) `raw@1` with unguarded `send` and `query`, a declared output on `query`, `safe = "none"`, `twin = "none"`; a condition cannot read it (a verb is not a source in design 6.4); (b) `query` as a reading with an effect class; (c) define `raw` in stage 3 | (a). Adds verb outputs and "no twin" to the model. A `raw` role is not simulated. Cutting to (c) touches no other file | 24 (`raw` file only) |
| OD-D-25 | Where vendor verbs are declared (design 3 gives the call form `역할.벤더.동작` and no declaration) | (a) in the manifest's `[[driver]]`; (b) in a type file of the pack; (c) decide with the first driver in stage 3 | (c), with the id form and the flag fixed now (26). No stage-2 pack has a driver | open: contract 34 or 35 |
| OD-D-26 | The twin forms beyond stage 1 | (a) the set of D-3.5 and D-3.6: tables, `put`, `emit`, `later`, twin rules, lookup, mask; (b) no tables; (c) a general expression language | (a). Each form is needed by a named line: `probe.var` and `probe.read32 .. mask` (S2), `emit` (design 14), `pulse` and `trip` (design 3). (c) is the growth design 13 warns about | 24 row d, the std twins |
| OD-D-27 | Verbs whose time the instrument counts, in simulation | (a) effects of a known length as `later` blocks with an immediate reply; no twin entry for `wait_halt`; (b) the simulator answers when virtual time reaches the end (changes rules 4 to 6 of the virtual time rule, contract 18); (c) no such twin entries | (a). Tests wait with `wait until probe.state == halted timeout ..`. What the engine does with the `timing` of a verb that answered at once is the engine part's | 24 (relay, debugger twins) |
| OD-D-28 | `console.number(pattern, unit)`: computed by the engine from `line` (design 3) | (a) the type declares `from` and `extract`; extractors are a closed engine list; `unit` is a parameter of a new type word; (b) a form of the language, not a member; (c) the adapter computes it | (a). Keeps "읽기는 전부 조건에 쓸 수 있다". Needs the type word in contract 22 and the pattern syntax from the engine part | 24 (console file); F-2, F-3 |
| OD-D-29 | Which members of the std types get a twin entry in stage 2 | (a) the last column of D-3.3; (b) all of design 3; (c) only what S1 to S3 and design 14 call | (a) = (c) plus trip and pulse, which exercise the forms pack types need. Members without an entry are refused as "시뮬레이션할 수 없음" | 24 row d; ACC-2.5 |
| OD-D-30 | Spelling of values that are neither quantity nor word in record lines, and of a `Bool` argument on the wire (`hbs_record.md` 4.5) | (a) the value object gains a member that names the kind, absent for quantity and word, so stage-1 lines keep their bytes; boolean arguments as the strings `true` and `false`; (b) a member name per kind; (c) no kind in the record | (a). (c) makes a record unreadable without the registry of that day. An added member of a frozen line is a contract change ([S1-C plan OD-41]): the lead decides with the wire and record part | row h and every reference with a console, bus or debugger value |
| OD-D-31 | The stage-1 references cite the type set digest (nine record headers, eight transcripts, `types.txt`, `runs.txt`, `digest_texts`, Rust digest fixtures). Contract 24 changes the supply file, adds five types, and gives the supply twin groups and a rating, so `device.open` replies change too | (a) rewrite them by hand in row g (content only; version lines stay); (b) keep a frozen stage-1 std pack under `fixtures/s1/` and run the stage-1 scenarios against it; (c) retire them for stage-2 references | (a). Bundle A stays proven by the same scenarios under the stage-2 loader. Between the std change and row g the full gate is red on the package branch, so rows c to g reach main in one merge | the merge of the contract package |
| OD-D-32 | Verification of the std pack ("설치 목록의 해시", design 4). No installer exists | (a) stage 2: the pack in the product place has state `Product` and its digest is recorded; the install list comes with packaging; (b) a digest built into the executable; (c) treat it like any pack | (a). Until then a changed std file is visible only by its digest | open, named: packaging (stage 5 or 7) |
| OD-D-33 | What the simulator must receive now | (a) one `--input dut` per chain file, leaf first; pack units inside type files; the type set digest as handshake; (b) the host resolves `extends` and passes one resolved file | (a). (b) makes the simulator read bytes that are not the user's | the host package (F-4) |
| OD-D-34 | May a discovered pack that is not enabled on this PC contribute types, units and group commands to the catalogue, the static check and a simulated run? Stage 2 has no trust record (`hbs_machine_store` and `hbs pack enable` are stage 3) | (a) yes: enabling gates process start, bytes to a device, and the pack's lines on an armed bench; the state is shown; (b) only enabled packs are in the registry (stage 2 then needs a switch or stage-3 work pulled forward); (c) everything counts as enabled until stage 3 | (a). A simulated session starts no pack process (design 7). Design 4 does not say it: a clarification by ADR. Touches the trust wording | 26, 30, the host package |
| OD-D-35 | `hbs_catalog` holds packs, `hbs_bench` holds the manifest model, and they are one tier | (a) grant `hbs_catalog` the edge to `hbs_bench`; (b) plain `RegistryParts`, mapped by `hbs_files::load_registry`; (c) move the manifest model (design 11 change) | (b). No policy change; `build` is testable from hand-made parts | 26 row e, D-8 |
| OD-D-36 | Generation id and digests | (a) a counter owned by the supplier plus a content digest; the type set digest stays the simulator handshake; (b) the digest alone; (c) a counter inside `hbs_catalog` | (a). "낡음" needs an order, two processes need content; (c) is hidden state in a pure crate | 26; contract 27; the host package |
| OD-D-37 | Ids of group commands, and whether project and DUT-procedure groups are in the snapshot | (a) pack groups are named with their major in the manifest; project and procedure groups stay documents and get the same shape through `group_command`; (b) every group of a listed file is exported; project files inside the snapshot | (a). The manifest is the one static source (design 4); a project file edit must not make a new registry generation | 26, 30; call resolution in 25 |
| OD-D-38 | The search rule ("검색 속성" has no rule in the design) | (a) the subsequence rule of D-4.2; (b) substring; (c) a ranking by use | (a) | can wait |
| OD-D-39 | Engine keywords as catalogue entries | (a) a constant table in `hbs_catalog` with Korean title and help (O7), written from design 6.6; (b) not registry content | (a). Design 5 lists them as a kind of command | can wait until contract 28 |
| OD-D-40 | Place, id and content of the demo pack | (a) project `fixtures/s2/demo/` with the project pack `demo` and the type `demo.fan@1`; (b) a pack folder outside any project; (c) design 2's `acme.chamber` | (a). `chamber` is a later std type name (design 3); `rpm` is design 3's own example | 30 |
| OD-D-41 | ACC-2.6 and the freeze of bundle B need `hbs.exe` and `hbs-sim.exe` to load packs and serve events, but design 12's stage-2 table has no package and no contract for them ([S1-C plan OD-42]) | (a) a stage-2 host contract (widening 21 and the host part of 44) and a last-wave package for `hbs_simhost` then `hbs_cli`; (b) close ACC-2.6 process-free in stage 2 and through processes in stage 3; (c) fold it into the engine package | (a). PCK-11 says "창 없이 적재, 검사, 실행, 기록까지". Design change: the stage-2 wave table | the lead; row h's transcript has no consumer otherwise |

## D-11. Follow-ups for the lead

**F-1 With the script part (contract 22).** Confirm the shared folder `fixtures/s2/example/` and the split of paths (D-1.2). Add the three demo `.hbt` files to the lossless set. Give the new finding kind names of contracts 23 and 24 (D-2.2, D-3.2) to the error corpus, as [S1-C plan OD-27] did.

**F-2 `hbs_schema` in stage 2.** One wave-1 package for both halves (value types of contract 22, units of contract 24), and the order of their contract rows. Contract 22's type words must include what the type files use: `bytes address path image`, the device-type parameter, and the type word for a unit symbol ([OD-D-28]).

**F-3 With the plan and engine part (contract 25, the engine).** This part supplies data; these rules are theirs and must exist before wave 3: the effect of a verb for a role (`effect_of` with the role's `safe` word) and the safe state of a role (`safe_for`), with the plan findings for an unknown or missing safe word; completeness of `safe_order`; a role's `needs` against a type's groups (static) and an opened endpoint's groups (preflight); the 판정 불가 rule for a declared "not known" word; "시뮬레이션할 수 없음" for a member without a twin entry and for a type with `twin = "none"`; what a started stream leaves in the record; the end state of a role whose position sends nothing; the effective limit (limit and rating) in the guard and the rating in `OpenedRole`; typing of `$dut.<path>` through `value_at`; image segments against `flash_regions`; a code command before stage 5; refusing lines of a pack that is not enabled on an armed bench ([OD-D-34]).

**F-4 The host part (`hbs_cli`, `hbs_simhost`).** [OD-D-41] first. Then: `STD_TYPE_FILES` goes; the three pack places (the user place needs the known-folder call, ST-6) and `find_project`; one `--input dut` per chain file and `--input type` for every type of the registry; the run input digest lines of D-4.4 and the lines for imports, procedures and bench; the record header's pack ids, versions and digests ([design 7] "기록") and new input kinds, which touch the frozen record core; where a project's run folder is (`hbs_run_store.md` 11).

**F-5 With the wire and record part (contract 29).** The content of `ratings` ([OD-D-10]) and who writes `groups`; [OD-D-30]; how a record with pack-unit quantities is read without that day's registry (this part's proposal: the header lists the declarations of every non-product unit the run used).

**F-6 Wire scan.** Before contract 29 lists bundle B's names in `wire-fields.txt`, compare them with the TOML keys of D-2.2, D-3.2 and D-3.6 (`stream`, `emit`, `credit` and the like). A generic word goes into `wire-keys.txt`, not `wire-fields.txt`, or the decoders of this part cannot name their keys.

**F-7 Design and register amendments (after the merge, by ADR as in 0027).** Design 14: the type excerpt with a group and an event, `hbstudio.toml`, `[role.<r>.limits]`, the image table form, the pack `[[type]]` and group `[[command]]` entries. Design 4: the `program` example's separator, the shapes of `[[type]]`, `[[command]]`, `[[unit]]`, the trust clarification of [OD-D-34], the std verification of [OD-D-32]. Design 12: S2-D0, S2-D4 in wave 3, the inner order of wave 2, the host package. `interfaces.md`: contract 24 also widens 14 (units); contract 23 holds the image reader and the project file; states. `requirements.md`: ACC-2.2, ACC-2.3, ACC-2.5, ACC-2.6 rows when closed.

**F-8 The contract package's merge.** Rows c to g change the std pack and every stage-1 reference together ([OD-D-31]); they reach main in one merge with a green full gate.

**F-9 Tools.** A stage-end count for `NotSupportedYet` ([S1-C plan OD-45]): after stage 2 it must be gone from `hbs_bench` and `hbs_catalog`. A scan that fails when product source or `packs/` names the demo pack (D-5). Both are gate changes by the lead, not part of a contract package.

**F-10 Owner.**

- O1: the type set is fixed by merging contract 24. The lead asks the owner once more before that merge whether the five default types stand (ADR 0024 B). The device list is still not needed (stage 3 wave 4).
- [OD-D-34] changes what "허용" covers in design 4. The lead decides whether it is a design clarification it may record itself or a question for the owner.
- O4 (parse-only `toml_edit`), O5 (no mixed runs: every role is wired or the bench run does not start), O6 (bench files in the project: the example's `benches\`) and O7 (Korean help text of keyword entries) are used as decided; no new question. O2, O3, O8, O9 are not touched by this part.
