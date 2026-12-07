//! Compose the files of a bench setup without opening equipment (ADR 0072 decision 1,
//! `hbs_bench.md` 「계약 변경 UXR-C4」): a new bench is a DUT profile, the shared layer of
//! schema 2 (the name, each device's driver, the wiring) and this PC's local layer (each
//! device's address and expected identity); a device added to a bench that is there changes
//! only the lines it touches. The same parsers that the engine uses check the final bytes;
//! saving those bytes belongs to Documents ([`crate::SetupWrite`]).
use crate::RegistryReady;
use hbs_files::{PatchError, TomlScalar, basic_string as quote, parse_toml};
use hbs_schema::{BenchLayer, Name, Tree, TreeKind, TypeId, TypeName};
use hbs_text::Patch;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupDevice {
    pub name: Name,
    pub driver: TypeName,
    /// This PC's address of the device, written to the local layer only. `None` until the
    /// wizard's `이 PC 값` step gave one: a file is composed only when every device has one.
    pub address: Option<String>,
    /// The expected identity, written to the local layer only; empty: no `expect` key.
    pub expect: Vec<(Name, String)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupLimits {
    pub kind: Name,
    pub name: Name,
    pub min: Option<String>,
    pub max: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupRail {
    pub name: Name,
    pub nominal: String,
    pub min: String,
    pub max: String,
    pub max_current: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupRole {
    pub role: Name,
    pub kind: TypeId,
    pub device: Name,
    pub route: Vec<String>,
    pub needs: Vec<Name>,
    pub safe: Option<Name>,
    pub limits: Vec<SetupLimits>,
    pub feeds: Option<Name>,
    pub switches: Option<Name>,
    pub rail: Option<SetupRail>,
}
impl SetupRole {
    /// Whether the role writes anything into a DUT profile besides `[role.<name>]` and `type`.
    fn declares_more(&self) -> bool {
        !self.needs.is_empty()
            || self.safe.is_some()
            || !self.limits.is_empty()
            || self.feeds.is_some()
            || self.switches.is_some()
            || self.rail.is_some()
    }
}
#[derive(Clone, Debug)]
pub struct BenchSetup {
    pub dut: Name,
    pub bench: Name,
    pub devices: Vec<SetupDevice>,
    pub roles: Vec<SetupRole>,
}
/// The three files of a new bench: the names and the texts. The texts do not follow the
/// screen language (ADR 0037 A.5): one setup is one set of bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupTexts {
    pub dut_file: String,
    pub dut: String,
    /// The shared layer `<bench>.bench.toml`: schema 2, the name, each device's driver, the
    /// wiring. No address and no expected identity.
    pub bench_file: String,
    pub bench: String,
    /// This PC's local layer `<bench>.bench.local.toml`: each device's address and, when one
    /// was given, its expected identity.
    pub local_file: String,
    pub local: String,
}
impl SetupTexts {
    /// The plan that writes the three texts as new files in `folder`.
    pub fn plan(&self, folder: &Path) -> SetupPlan {
        let new = |name: &str, kind, text: &str| SetupFile {
            path: folder.join(name),
            kind,
            text: text.to_owned(),
            change: SetupFileChange::New,
        };
        SetupPlan {
            files: vec![
                new(&self.dut_file, SetupFileKind::DutProfile, &self.dut),
                new(&self.bench_file, SetupFileKind::Bench, &self.bench),
                new(&self.local_file, SetupFileKind::BenchLocal, &self.local),
            ],
            raised_schema: false,
        }
    }
}
/// What a file of a setup is (`ux.md` 2.3 「쓸 파일」).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupFileKind {
    DutProfile,
    Bench,
    BenchLocal,
}
impl SetupFileKind {
    /// `DUT 프로필`, `벤치 파일`, `벤치 로컬 층` and their English pairs (`ux.md` 3).
    pub fn label_in(self, lang: crate::Language) -> &'static str {
        use hbs_schema::language::StatusWord;
        match self {
            Self::DutProfile => lang.label("DUT profile", "DUT 프로필"),
            Self::Bench => StatusWord::BenchFile.text(lang),
            Self::BenchLocal => StatusWord::BenchLocalLayer.text(lang),
        }
    }
}
/// One line of a line comparison: removed from the text before (its line number there) or
/// added to the text after (its line number there), from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupDiffLine {
    pub removed: bool,
    pub line: usize,
    pub text: String,
}
impl SetupDiffLine {
    /// `- {번호}: {글}` or `+ {번호}: {글}` (`ux.md` 2.3, the review's comparison).
    pub fn display(&self) -> String {
        format!(
            "{} {}: {}",
            if self.removed { '-' } else { '+' },
            self.line,
            self.text
        )
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupFileChange {
    /// A new file: nothing may be at its path.
    New,
    /// A file that is there: `before` is the text the plan was made from; the write refuses a
    /// document whose text is another. `lines` is the comparison of `before` and the new text.
    Changed {
        before: String,
        lines: Vec<SetupDiffLine>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupFile {
    pub path: PathBuf,
    pub kind: SetupFileKind,
    /// The bytes the save writes: the text shown before the save.
    pub text: String,
    pub change: SetupFileChange,
}
/// The files a setup writes, in the order DUT profile, shared layer, local layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupPlan {
    pub files: Vec<SetupFile>,
    /// The shared layer was of schema 1 and the plan raises it to 2 (`ux.md` 2.3: the preview
    /// says so in a line of its own).
    pub raised_schema: bool,
}

fn fmt_error(e: std::fmt::Error) -> String {
    e.to_string()
}
/// The checks of the devices against the registry: each device once, a driver declared once
/// and selectable, the transport of its address declared by the driver, each role of it of a
/// type and groups the driver declares, a type whose version the registry pins.
fn check_devices(
    devices: &[SetupDevice],
    roles: &[SetupRole],
    ready: &RegistryReady,
    lang: crate::Language,
) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for d in devices {
        if !names.insert(&d.name) {
            return Err(hbs_schema::human_format!(
                lang,
                "Duplicate device {}",
                "장비 {} 중복",
                d.name.as_str()
            ));
        }
        let mut drivers = ready
            .bench_drivers()
            .iter()
            .filter(|driver| driver.driver == d.driver);
        let driver = drivers.next().ok_or(lang.label(
            "No selected driver declaration",
            "선택된 드라이버 선언 없음",
        ))?;
        if drivers.next().is_some() {
            return Err(lang
                .label("Multiple driver declarations", "드라이버 선언이 둘 이상")
                .into());
        }
        if !driver.selectable() {
            return Err(hbs_schema::human_format!(
                lang,
                "Unavailable ({})",
                "쓸 수 없음({})",
                driver.description(lang)
            ));
        }
        if let Some(address) = &d.address {
            let (transport, _) = address
                .split_once(':')
                .ok_or(lang.label("Transport and address required", "전송과 주소 필요"))?;
            if !driver.transports.iter().any(|n| n.as_str() == transport) {
                return Err(lang
                    .label(
                        "Transport not declared by the driver",
                        "드라이버에 선언되지 않은 전송",
                    )
                    .into());
            }
        }
        for r in roles.iter().filter(|r| r.device == d.name) {
            if !driver.implements.contains(&r.kind)
                || !r.needs.iter().all(|g| driver.groups.contains(g))
            {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Driver does not declare the type or group of role {}",
                    "{} 역할의 타입 또는 그룹을 드라이버가 선언하지 않음",
                    r.role.as_str()
                ));
            }
            if !matches!(ready.snapshot().registry.lookup(&r.kind.name),hbs_catalog::TypeLookup::Found(found) if found.id==r.kind)
            {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Cannot pin the type version of role {}",
                    "역할 {}의 타입 판을 고정할 수 없음",
                    r.role.as_str()
                ));
            }
        }
    }
    Ok(())
}
/// The wiring target of a role: `<device>` and its endpoint or channel, each part checked.
fn wire_target(role: &SetupRole, lang: crate::Language) -> Result<String, String> {
    let mut target = role.device.as_str().to_owned();
    for part in &role.route {
        if part.is_empty() || part.contains('.') {
            return Err(lang
                .label(
                    "Invalid wiring endpoint or channel",
                    "배선 끝점 또는 채널 형식",
                )
                .into());
        }
        target.push('.');
        target.push_str(part);
    }
    Ok(target)
}
/// The DUT profile's lines of `roles` (each `[role.<name>]` with what it declares), then the
/// rails and the limits they name, each once: the text the wizard writes after the profile's
/// head, and appends to a profile that is there.
fn profile_tables(roles: &[SetupRole], lang: crate::Language) -> Result<String, String> {
    let mut dut = String::new();
    let mut limits = BTreeMap::new();
    let mut rails = BTreeMap::new();
    for role in roles {
        writeln!(
            dut,
            "\n[role.{}]\ntype = {}",
            role.role.as_str(),
            quote(role.kind.name.as_str())
        )
        .map_err(fmt_error)?;
        if !role.needs.is_empty() {
            writeln!(
                dut,
                "needs = [{}]",
                role.needs
                    .iter()
                    .map(|g| quote(g.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
            .map_err(fmt_error)?;
        }
        if let Some(safe) = &role.safe {
            writeln!(dut, "safe = {}", quote(safe.as_str())).map_err(fmt_error)?;
        }
        for (key, value) in [("feeds", &role.feeds), ("switches", &role.switches)] {
            if let Some(name) = value {
                writeln!(dut, "{key} = {}", quote(name.as_str())).map_err(fmt_error)?;
            }
        }
        if let Some(rail) = &role.rail
            && let Some(prior) = rails.insert(&rail.name, rail)
            && prior != rail
        {
            return Err(lang
                .label(
                    "Different values for the same rail",
                    "같은 레일 이름에 다른 값",
                )
                .into());
        }
        if !role.limits.is_empty() {
            writeln!(dut, "[role.{}.limits]", role.role.as_str()).map_err(fmt_error)?;
        }
        for limit in &role.limits {
            if let Some(previous) = limits.insert(&limit.name, (&limit.min, &limit.max))
                && previous != (&limit.min, &limit.max)
            {
                return Err(lang
                    .label(
                        "Different values for the same limit",
                        "같은 한계 이름에 다른 값",
                    )
                    .into());
            }
            writeln!(
                dut,
                "{} = {}",
                limit.kind.as_str(),
                quote(limit.name.as_str())
            )
            .map_err(fmt_error)?;
        }
    }
    for (_, rail) in rails {
        writeln!(dut, "\n[rail.{}]", rail.name.as_str()).map_err(fmt_error)?;
        for (key, value) in [
            ("nominal", &rail.nominal),
            ("min", &rail.min),
            ("max", &rail.max),
            ("max_current", &rail.max_current),
        ] {
            writeln!(dut, "{key} = {}", quote(value)).map_err(fmt_error)?;
        }
    }
    for (name, (min, max)) in limits {
        writeln!(dut, "\n[limit.{}]", name.as_str()).map_err(fmt_error)?;
        if let Some(min) = min {
            writeln!(dut, "min = {}", quote(min)).map_err(fmt_error)?;
        }
        writeln!(dut, "max = {}", quote(max)).map_err(fmt_error)?;
    }
    Ok(dut)
}
/// One device's table in the local layer: `[device.<name>]`, its address and, when given, its
/// expected identity (no `expect` key otherwise: an empty table would clear the shared one,
/// `hbs_bench.md` 33.2).
fn local_table(device: &SetupDevice, address: &str) -> Result<String, String> {
    let mut text = String::new();
    writeln!(
        text,
        "\n[device.{}]\naddress = {}",
        device.name.as_str(),
        quote(address)
    )
    .map_err(fmt_error)?;
    if !device.expect.is_empty() {
        let entries = device
            .expect
            .iter()
            .map(|(k, v)| format!("{} = {}", k.as_str(), quote(v)))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(text, "expect = {{ {entries} }}").map_err(fmt_error)?;
    }
    Ok(text)
}
fn diagnostic_text(diagnostics: &[hbs_schema::Diagnostic], lang: crate::Language) -> String {
    diagnostics
        .iter()
        .map(|d| d.message_in(lang))
        .collect::<Vec<_>>()
        .join("\n")
}
fn parse(text: &str, lang: crate::Language) -> Result<Tree, String> {
    parse_toml(text.as_bytes()).map_err(|e| e.message_in(lang))
}
/// The DUT profile `text` decoded by the engine's decoder, or its findings.
fn check_profile(
    text: &str,
    name: Option<&str>,
    ready: &RegistryReady,
    lang: crate::Language,
) -> Result<(), String> {
    let decoded =
        hbs_bench::decode_dut_profile(&parse(text, lang)?, ready.snapshot().registry.units(), name);
    if decoded.value.is_none() {
        return Err(hbs_schema::human_format!(
            lang,
            "DUT profile · {}",
            "DUT 프로필 · {}",
            diagnostic_text(&decoded.diagnostics, lang)
        ));
    }
    Ok(())
}
/// The shared layer `text` and the local layer `local` decoded and layered as the engine does,
/// and each of `devices` checked: its address and expected identity are the local layer's
/// (never the shared layer's), and its address reads as an address of its transport.
fn check_layers(
    text: &str,
    name: Option<&str>,
    local: Option<&str>,
    devices: &[SetupDevice],
    lang: crate::Language,
) -> Result<hbs_bench::local::LayeredBench, String> {
    let shared = hbs_bench::decode_bench(&parse(text, lang)?, name);
    let shared = shared.value.ok_or_else(|| {
        hbs_schema::human_format!(
            lang,
            "Bench · {}",
            "벤치 · {}",
            diagnostic_text(&shared.diagnostics, lang)
        )
    })?;
    let local = local
        .map(|local| {
            let decoded = hbs_bench::local::decode_bench_local(&parse(local, lang)?, name);
            if !decoded.diagnostics.is_empty() {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Local bench layer · {}",
                    "벤치 로컬 층 · {}",
                    diagnostic_text(&decoded.diagnostics, lang)
                ));
            }
            decoded.value.ok_or_else(|| {
                lang.label("Local bench layer not read", "벤치 로컬 층을 읽지 못함")
                    .to_owned()
            })
        })
        .transpose()?;
    let layered = hbs_bench::local::layer_bench(&shared, local.as_ref());
    if !layered.diagnostics.is_empty() {
        return Err(diagnostic_text(&layered.diagnostics, lang));
    }
    let layered = layered.value.ok_or_else(|| {
        lang.label(
            "The two bench layers do not layer",
            "벤치의 두 층을 합칠 수 없음",
        )
        .to_owned()
    })?;
    for d in devices {
        let in_shared = shared.devices.iter().find(|s| s.name == d.name);
        let position = layered.bench.devices.iter().position(|l| l.name == d.name);
        let (Some(in_shared), Some(position)) = (in_shared, position) else {
            return Err(hbs_schema::human_format!(
                lang,
                "Device {} not written",
                "쓰지 못한 장비 {}",
                d.name.as_str()
            ));
        };
        // ADR 0072 decision 1: the address and the expected identity are this PC's.
        if in_shared.address.is_some() || !in_shared.expect.is_empty() {
            return Err(hbs_schema::human_format!(
                lang,
                "Device {} has an address or an expected identity in the bench file",
                "장비 {}의 주소나 기대 신원이 벤치 파일에 있음",
                d.name.as_str()
            ));
        }
        let layers = &layered.layers[position];
        let device = &layered.bench.devices[position];
        if d.address.is_some() && layers.address != Some(BenchLayer::Local) {
            return Err(hbs_schema::human_format!(
                lang,
                "Device {} address is not in the local bench layer",
                "장비 {}의 주소가 벤치 로컬 층에 없음",
                d.name.as_str()
            ));
        }
        if !d.expect.is_empty() && layers.expect != Some(BenchLayer::Local) {
            return Err(hbs_schema::human_format!(
                lang,
                "Device {} expected identity is not in the local bench layer",
                "장비 {}의 기대 신원이 벤치 로컬 층에 없음",
                d.name.as_str()
            ));
        }
        if let Some(address) = &device.address {
            hbs_bench::TransportAddress::read(&address.value).map_err(|e| {
                hbs_schema::human_format!(
                    lang,
                    "Device address · {}:{} · {}",
                    "장비 주소 · {}:{} · {}",
                    address.value.transport.as_str(),
                    address.value.rest,
                    e.description_in(lang)
                )
            })?;
        }
    }
    Ok(layered)
}
/// `Device {name}: no address of this PC` in `lang`: a device whose `이 PC 값` step was not
/// passed.
fn no_address(device: &Name, lang: crate::Language) -> String {
    hbs_schema::human_format!(
        lang,
        "Unavailable (no address of this PC for device {})",
        "쓸 수 없음(장비 {}의 이 PC 주소 없음)",
        device.as_str()
    )
}
impl BenchSetup {
    /// Checks the setup as far as it goes without this PC's values: the devices against the
    /// registry, the roles, and the DUT profile and the shared layer the setup would write,
    /// decoded. A device without an address passes (the wizard's role step comes before the
    /// `이 PC 값` step).
    pub fn check(&self, ready: &RegistryReady, lang: crate::Language) -> Result<(), String> {
        self.texts(ready, lang).map(|_| ())
    }
    /// The three files of the setup, every device with this PC's address. The shared layer
    /// holds no address and no expected identity; the local layer holds both (ADR 0072
    /// decision 1); the engine's decoders read the three as written.
    pub fn compose(
        &self,
        ready: &RegistryReady,
        lang: crate::Language,
    ) -> Result<SetupTexts, String> {
        if let Some(d) = self.devices.iter().find(|d| d.address.is_none()) {
            return Err(no_address(&d.name, lang));
        }
        self.texts(ready, lang)
    }
    fn texts(&self, ready: &RegistryReady, lang: crate::Language) -> Result<SetupTexts, String> {
        if self.roles.is_empty() {
            return Err(lang
                .label("A DUT role and wiring are required", "DUT 역할과 배선 필요")
                .into());
        }
        check_devices(&self.devices, &self.roles, ready, lang)?;
        let mut dut = format!("schema = 1\nname = {}\n", quote(self.dut.as_str()));
        let mut bench = format!("schema = 2\nname = {}\n", quote(self.bench.as_str()));
        let mut local = format!("schema = 1\nbench = {}\n", quote(self.bench.as_str()));
        let devices: BTreeSet<_> = self.devices.iter().map(|d| &d.name).collect();
        for d in &self.devices {
            writeln!(
                bench,
                "\n[device.{}]\ndriver = {}",
                d.name.as_str(),
                quote(d.driver.as_str()),
            )
            .map_err(fmt_error)?;
            if let Some(address) = &d.address {
                local.push_str(&local_table(d, address)?);
            }
        }
        let mut roles = BTreeSet::new();
        bench.push_str("\n[wiring]\n");
        for role in &self.roles {
            if !roles.insert(&role.role) || !devices.contains(&role.device) {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Duplicate role {} or missing wired device",
                    "{} 역할 중복 또는 배선 장비 없음",
                    role.role.as_str()
                ));
            }
            writeln!(
                bench,
                "{} = {}",
                role.role.as_str(),
                quote(&wire_target(role, lang)?)
            )
            .map_err(fmt_error)?;
        }
        dut.push_str(&profile_tables(&self.roles, lang)?);
        check_profile(&dut, Some(self.dut.as_str()), ready, lang)?;
        let complete = self.devices.iter().all(|d| d.address.is_some());
        check_layers(
            &bench,
            Some(self.bench.as_str()),
            complete.then_some(local.as_str()),
            if complete { &self.devices } else { &[] },
            lang,
        )?;
        Ok(SetupTexts {
            dut_file: format!("{}.dut.toml", self.dut.as_str()),
            dut,
            bench_file: format!("{}.bench.toml", self.bench.as_str()),
            bench,
            local_file: format!("{}{}", self.bench.as_str(), hbs_bench::local::LOCAL_SUFFIX),
            local,
        })
    }
}

/// What a bench that is there declares, as the add branch of the wizard checks a new device
/// and its roles against it (`ux.md` 2.3 「있는 벤치에 더하기」).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingBench {
    /// The shared layer's `name`.
    pub name: Name,
    /// Its `schema` (1 or 2).
    pub schema: i128,
    /// Its devices, in file order.
    pub devices: Vec<Name>,
    /// The roles its `[wiring]` wires, in file order.
    pub wired: Vec<Name>,
}
/// The shared layer `bench` read as [`ExistingBench`], or why it cannot take a device.
pub fn existing_bench(bench: &str, lang: crate::Language) -> Result<ExistingBench, String> {
    let tree = parse(bench, lang)?;
    let decoded = hbs_bench::decode_bench(&tree, None);
    let value = decoded.value.ok_or_else(|| {
        hbs_schema::human_format!(
            lang,
            "Bench · {}",
            "벤치 · {}",
            diagnostic_text(&decoded.diagnostics, lang)
        )
    })?;
    let schema = match tree.root.entries.iter().find(|e| e.key == "schema") {
        Some(entry) => match entry.value.kind {
            TreeKind::Integer(n) => n,
            _ => 0,
        },
        None => 0,
    };
    Ok(ExistingBench {
        name: value.name,
        schema,
        devices: value.devices.into_iter().map(|d| d.name).collect(),
        wired: value.wiring.into_iter().map(|w| w.role).collect(),
    })
}
/// The names a table of the root of `tree` holds (`role`, `limit`, `rail` of a profile).
fn names_of(tree: &Tree, key: &str) -> Vec<String> {
    tree.root
        .entries
        .iter()
        .find(|e| e.key == key)
        .and_then(|e| match &e.value.kind {
            TreeKind::Table(table) => Some(table.entries.iter().map(|e| e.key.clone()).collect()),
            _ => None,
        })
        .unwrap_or_default()
}
/// The type a profile's `[role.<role>]` names, as written.
fn role_type(tree: &Tree, role: &str) -> Option<String> {
    let roles = tree.root.entries.iter().find(|e| e.key == "role")?;
    let TreeKind::Table(roles) = &roles.value.kind else {
        return None;
    };
    let entry = roles.entries.iter().find(|e| e.key == role)?;
    let TreeKind::Table(table) = &entry.value.kind else {
        return None;
    };
    match &table.entries.iter().find(|e| e.key == "type")?.value.kind {
        TreeKind::Text(text) => Some(text.clone()),
        _ => None,
    }
}
/// The line break the document uses: that of its first line that has one, LF otherwise.
fn line_break(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if at > 0 && text.as_bytes()[at - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}
/// `block` (written with LF) appended to `text` after the line break its last line needs, in
/// the document's line break.
fn appended(text: &str, block: &str) -> String {
    let brk = line_break(text);
    let mut out = text.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(brk);
    }
    out.push_str(&block.replace('\n', brk));
    out
}
/// `patches` (made on one source, not overlapping) applied to `source`.
fn apply(source: &str, mut patches: Vec<Patch>) -> String {
    patches.sort_by_key(|p| std::cmp::Reverse(p.range.start));
    let mut out = source.to_owned();
    for p in patches {
        out.replace_range(p.range.start..p.range.end, &p.text);
    }
    out
}
fn patch_refused(error: PatchError, lang: crate::Language) -> String {
    let what = match error {
        PatchError::NoSuchPath => lang.label("no such key", "그런 키 없음"),
        PatchError::NotAScalar => lang.label("not a single value", "값 하나가 아님"),
        PatchError::KeyExists => lang.label("the key is there", "이미 있는 키"),
        PatchError::NotATable => lang.label("not a table with a header", "머리 있는 표가 아님"),
        PatchError::StaleTree => lang.label("the text changed", "글이 바뀜"),
    };
    hbs_schema::human_format!(
        lang,
        "Unavailable (the bench file cannot be edited here · {})",
        "쓸 수 없음(벤치 파일을 이 자리에서 고칠 수 없음 · {})",
        what
    )
}

/// A device and its roles added to a bench that is there (`hbs_bench.md` 「있는 벤치에
/// 더하기」): the texts as read, the new device with this PC's values and its roles.
#[derive(Clone, Debug)]
pub struct BenchAddition {
    pub dut_path: PathBuf,
    pub dut_text: String,
    pub bench_path: PathBuf,
    pub bench_text: String,
    pub local_path: PathBuf,
    /// The local layer as read; `None`: there is no file (the plan makes one).
    pub local_text: Option<String>,
    pub device: SetupDevice,
    pub roles: Vec<SetupRole>,
}
/// `Unavailable (device {name} is there)` in `lang` (`ux.md` 2.3).
pub fn device_there(name: &Name, lang: crate::Language) -> String {
    hbs_schema::human_format!(
        lang,
        "Unavailable (device {} is there)",
        "쓸 수 없음(이미 있는 장비 {})",
        name.as_str()
    )
}
/// `Unavailable (role {name} is wired)` in `lang` (`ux.md` 2.3: the wiring has no overwrite).
pub fn role_wired(name: &Name, lang: crate::Language) -> String {
    hbs_schema::human_format!(
        lang,
        "Unavailable (role {} is wired)",
        "쓸 수 없음(이미 배선된 역할 {})",
        name.as_str()
    )
}
impl BenchAddition {
    /// The plan of the addition: only the lines it touches change. The shared layer gets
    /// `[device.<new>]` with its driver before `[wiring]` and each new role's line at the end of
    /// `[wiring]` (and `schema` set to 2 when it was 1); the local layer gets the device's
    /// table at its end, or is made; the DUT profile gets the new roles' tables at its end (a
    /// role it already declares with the same type and nothing more is only wired). A device
    /// or a role that is there, or a limit or rail name the profile has, is refused; nothing is
    /// written either way.
    pub fn plan(&self, ready: &RegistryReady, lang: crate::Language) -> Result<SetupPlan, String> {
        let device = &self.device;
        let Some(address) = &device.address else {
            return Err(no_address(&device.name, lang));
        };
        if self.roles.is_empty() || self.roles.iter().any(|r| r.device != device.name) {
            return Err(lang
                .label("A DUT role and wiring are required", "DUT 역할과 배선 필요")
                .into());
        }
        check_devices(std::slice::from_ref(device), &self.roles, ready, lang)?;
        let existing = existing_bench(&self.bench_text, lang)?;
        if existing.devices.contains(&device.name) {
            return Err(device_there(&device.name, lang));
        }
        let mut seen = BTreeSet::new();
        for role in &self.roles {
            if existing.wired.contains(&role.role) || !seen.insert(&role.role) {
                return Err(role_wired(&role.role, lang));
            }
        }
        // The shared layer.
        let tree = parse(&self.bench_text, lang)?;
        let source = self.bench_text.as_bytes();
        let mut patches = Vec::new();
        let raised_schema = existing.schema == 1;
        if raised_schema {
            patches.push(
                hbs_files::patch_set_value(source, &tree, &["schema"], &TomlScalar::Integer(2))
                    .map_err(|e| patch_refused(e, lang))?,
            );
        }
        let brk = line_break(&self.bench_text);
        let device_block = format!(
            "[device.{}]{brk}driver = {}{brk}{brk}",
            device.name.as_str(),
            quote(device.driver.as_str())
        );
        let wiring = tree.root.entries.iter().find(|e| e.key == "wiring");
        let mut lines = Vec::new();
        for role in &self.roles {
            lines.push((role.role.as_str(), wire_target(role, lang)?));
        }
        let bench = match wiring {
            Some(entry) => {
                let TreeKind::Table(table) = &entry.value.kind else {
                    return Err(patch_refused(PatchError::NotATable, lang));
                };
                let start = table.range.start;
                if source.get(start) != Some(&b'[') {
                    return Err(patch_refused(PatchError::NotATable, lang));
                }
                // The new device's table goes right before the `[wiring]` header line.
                let at = self.bench_text[..start].rfind('\n').map_or(0, |i| i + 1);
                patches.push(Patch {
                    range: hbs_text::ByteRange { start: at, end: at },
                    text: device_block,
                });
                // Each role's line after the last pair of `[wiring]`, in the order given: each
                // is made on the text with the ones before it.
                let mut text = apply(&self.bench_text, patches);
                for (role, target) in &lines {
                    let tree = parse(&text, lang)?;
                    let patch = hbs_files::patch_insert_key(
                        text.as_bytes(),
                        &tree,
                        &["wiring"],
                        role,
                        &TomlScalar::Text(target.clone()),
                    )
                    .map_err(|e| patch_refused(e, lang))?;
                    text = apply(&text, vec![patch]);
                }
                text
            }
            None => {
                let mut block = format!("\n{}", device_block.replace(brk, "\n"));
                block.push_str("[wiring]\n");
                for (role, target) in &lines {
                    writeln!(block, "{role} = {}", quote(target)).map_err(fmt_error)?;
                }
                appended(&apply(&self.bench_text, patches), &block)
            }
        };
        // The local layer.
        let local = match &self.local_text {
            Some(text) => appended(text, &local_table(device, address)?),
            None => format!(
                "schema = 1\nbench = {}\n{}",
                quote(existing.name.as_str()),
                local_table(device, address)?
            ),
        };
        // The DUT profile.
        let profile = parse(&self.dut_text, lang)?;
        let declared_roles = names_of(&profile, "role");
        let mut added = Vec::new();
        for role in &self.roles {
            if declared_roles.iter().any(|r| r == role.role.as_str()) {
                let same = role_type(&profile, role.role.as_str())
                    .is_some_and(|t| t == role.kind.name.as_str());
                if !same || role.declares_more() {
                    return Err(hbs_schema::human_format!(
                        lang,
                        "Unavailable (the DUT profile declares role {})",
                        "쓸 수 없음(DUT 프로필에 이미 있는 역할 {})",
                        role.role.as_str()
                    ));
                }
                continue;
            }
            for limit in &role.limits {
                if names_of(&profile, "limit")
                    .iter()
                    .any(|n| n == limit.name.as_str())
                {
                    return Err(hbs_schema::human_format!(
                        lang,
                        "Unavailable (the DUT profile declares limit {})",
                        "쓸 수 없음(DUT 프로필에 이미 있는 한계 {})",
                        limit.name.as_str()
                    ));
                }
            }
            if let Some(rail) = &role.rail
                && names_of(&profile, "rail")
                    .iter()
                    .any(|n| n == rail.name.as_str())
            {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Unavailable (the DUT profile declares rail {})",
                    "쓸 수 없음(DUT 프로필에 이미 있는 레일 {})",
                    rail.name.as_str()
                ));
            }
            added.push(role.clone());
        }
        let dut = if added.is_empty() {
            self.dut_text.clone()
        } else {
            appended(&self.dut_text, &profile_tables(&added, lang)?)
        };
        // The engine's decoders read the three texts, and the new device's values are this
        // PC's.
        check_profile(&dut, None, ready, lang)?;
        let layered = check_layers(
            &bench,
            None,
            Some(&local),
            std::slice::from_ref(device),
            lang,
        )?;
        if layered.bench.devices.len() != existing.devices.len() + 1
            || layered.bench.wiring.len() != existing.wired.len() + self.roles.len()
        {
            return Err(lang
                .label(
                    "The edited bench file lost a device or a wire",
                    "고친 벤치 파일에서 장비나 배선이 빠짐",
                )
                .into());
        }
        let changed = |path: &Path, kind, before: &str, after: String| SetupFile {
            path: path.to_owned(),
            kind,
            change: SetupFileChange::Changed {
                before: before.to_owned(),
                lines: line_diff(before, &after),
            },
            text: after,
        };
        let mut files = Vec::new();
        if dut != self.dut_text {
            files.push(changed(
                &self.dut_path,
                SetupFileKind::DutProfile,
                &self.dut_text,
                dut,
            ));
        }
        files.push(changed(
            &self.bench_path,
            SetupFileKind::Bench,
            &self.bench_text,
            bench,
        ));
        files.push(match &self.local_text {
            Some(before) => changed(&self.local_path, SetupFileKind::BenchLocal, before, local),
            None => SetupFile {
                path: self.local_path.clone(),
                kind: SetupFileKind::BenchLocal,
                text: local,
                change: SetupFileChange::New,
            },
        });
        Ok(SetupPlan {
            files,
            raised_schema,
        })
    }
}

/// The greatest number of lines [`line_diff`] compares by their longest common part, and the
/// greatest number of edits it looks for; a pair of texts beyond either is compared as all of
/// `before` removed and all of `after` added (a bench file is far below both).
const DIFF_LINES_MAX: usize = 8_000;
const DIFF_EDITS_MAX: usize = 2_000;
/// The line comparison of `before` and `after` (Myers' shortest edit script): removed lines
/// with their numbers in `before`, added lines with theirs in `after`, in text order.
pub fn line_diff(before: &str, after: &str) -> Vec<SetupDiffLine> {
    let a: Vec<&str> = before.lines().collect();
    let b: Vec<&str> = after.lines().collect();
    let removed = |i: usize| SetupDiffLine {
        removed: true,
        line: i + 1,
        text: a[i].to_owned(),
    };
    let added = |j: usize| SetupDiffLine {
        removed: false,
        line: j + 1,
        text: b[j].to_owned(),
    };
    let whole = || {
        (0..a.len())
            .map(removed)
            .chain((0..b.len()).map(added))
            .collect::<Vec<_>>()
    };
    if a.len() + b.len() > DIFF_LINES_MAX {
        return whole();
    }
    let (n, m) = (a.len() as isize, b.len() as isize);
    let limit = (a.len() + b.len()).min(DIFF_EDITS_MAX) as isize;
    // `v[k]` for the diagonals `-limit - 1 ..= limit + 1`; `trace[d]` keeps the diagonals
    // `-d ..= d` of `v` as it was before the step `d` (what the walk back reads).
    let offset = limit + 1;
    let mut v = vec![0isize; (2 * offset + 1) as usize];
    let at = |k: isize| (k + offset) as usize;
    let mut trace: Vec<Vec<isize>> = Vec::new();
    let mut done = false;
    'outer: for d in 0..=limit {
        trace.push(v[at(-d)..=at(d)].to_vec());
        let mut k = -d;
        while k <= d {
            let mut x = if k == -d || (k != d && v[at(k - 1)] < v[at(k + 1)]) {
                v[at(k + 1)]
            } else {
                v[at(k - 1)] + 1
            };
            let mut y = x - k;
            while x < n && y < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[at(k)] = x;
            if x >= n && y >= m {
                done = true;
                break 'outer;
            }
            k += 2;
        }
    }
    if !done {
        return whole();
    }
    let mut edits = Vec::new();
    let (mut x, mut y) = (n, m);
    for (d, kept) in trace.iter().enumerate().rev() {
        let d = d as isize;
        if d == 0 {
            break;
        }
        // `kept[i]` is `v[k]` for `k = i - d`.
        let read = |k: isize| kept[(k + d) as usize];
        let k = x - y;
        let prev_k = if k == -d || (k != d && read(k - 1) < read(k + 1)) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = read(prev_k);
        let prev_y = prev_x - prev_k;
        // A move down the edit graph puts in a line of `after`; a move across takes out one of
        // `before`. The equal lines after it are no edit.
        if prev_k == k + 1 {
            edits.push(added(prev_y as usize));
        } else {
            edits.push(removed(prev_x as usize));
        }
        x = prev_x;
        y = prev_y;
    }
    edits.reverse();
    edits
}

/// The texts an addition starts from, read from the disk: the DUT profile, the shared layer and
/// this PC's local layer beside it (`None`: no such file).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdditionTexts {
    pub dut: String,
    pub bench: String,
    pub local_path: PathBuf,
    pub local: Option<String>,
}
/// Reads the files of an addition to the bench `bench` for the DUT profile `dut` within the
/// input limits of their kinds. A text an open document holds is the caller's to take instead
/// (`given`: path and text). Blocking: it reads the disk.
pub fn read_addition_texts(
    dut: &Path,
    bench: &Path,
    given: &[(PathBuf, String)],
) -> Result<AdditionTexts, hbs_schema::language::LocalizedText> {
    use hbs_files::InputClass;
    use hbs_schema::language::LocalizedText;
    let read = |path: &Path, class: InputClass| -> Result<Option<String>, LocalizedText> {
        if let Some((_, text)) = given.iter().find(|(p, _)| p == path) {
            return Ok(Some(text.clone()));
        }
        match std::fs::symlink_metadata(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            _ => {}
        }
        let file = hbs_files::read_input_limited(path, None, class.limits()).map_err(|e| {
            LocalizedText::render(|lang| format!("{} · {}", path.display(), e.message_in(lang)))
        })?;
        String::from_utf8(file.bytes).map(Some).map_err(|_| {
            hbs_schema::human_text!(
                "{} · not UTF-8 text",
                "{} · UTF-8 글이 아님",
                path.display()
            )
        })
    };
    let missing = |path: &Path| {
        hbs_schema::human_text!("{} · no such file", "{} · 파일 없음", path.display())
    };
    let local_path = hbs_files::bench_layers::bench_local_beside(bench).map_err(|_| {
        hbs_schema::human_text!(
            "{} · not a bench file name",
            "{} · 벤치 파일 이름이 아님",
            bench.display()
        )
    })?;
    Ok(AdditionTexts {
        dut: read(dut, InputClass::DutLayer)?.ok_or_else(|| missing(dut))?,
        bench: read(bench, InputClass::Bench)?.ok_or_else(|| missing(bench))?,
        local: read(&local_path, InputClass::BenchLocal)?,
        local_path,
    })
}

/// Whether the project's `.gitignore` at `root` has the line `*.bench.local.toml` exactly
/// (`ux.md` 2.3: no other line is read for what it leaves out). `Ok(false)` when there is no
/// `.gitignore`; the read's failure otherwise. Blocking: it reads the disk.
pub fn gitignore_lists_local_layer(
    root: &Path,
) -> Result<bool, hbs_schema::language::LocalizedText> {
    let path = root.join(".gitignore");
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        _ => {}
    }
    let file = hbs_files::read_input_limited(&path, None, hbs_files::InputClass::Project.limits())
        .map_err(|e| hbs_schema::language::LocalizedText::render(|lang| e.message_in(lang)))?;
    Ok(String::from_utf8_lossy(&file.bytes)
        .split('\n')
        .any(|line| line.strip_suffix('\r').unwrap_or(line) == "*.bench.local.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The comparison of a text with two lines put in and one changed: each changed line once,
    /// with its number in its own text. Catches a comparison that marks the unchanged lines,
    /// numbers an added line by the text before, or loses the last line.
    #[test]
    fn the_line_comparison_names_each_changed_line_once() {
        let before = "a\nschema = 1\nc\n[w]\nx = 1\n";
        let after = "a\nschema = 2\nc\n[d]\n[w]\nx = 1\ny = 2\n";
        let shown: Vec<String> = line_diff(before, after)
            .iter()
            .map(SetupDiffLine::display)
            .collect();
        assert_eq!(
            shown,
            [
                "- 2: schema = 1",
                "+ 2: schema = 2",
                "+ 4: [d]",
                "+ 7: y = 2"
            ]
        );
        assert!(line_diff("same\n", "same\n").is_empty());
    }
}
