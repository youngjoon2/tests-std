//! Compose two new ordinary documents without opening equipment. The same parsers that the
//! engine uses check their final bytes; saving those bytes belongs to Documents.
use crate::RegistryReady;
use hbs_files::basic_string as quote;
use hbs_schema::{Name, TypeId, TypeName};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupDevice {
    pub name: Name,
    pub driver: TypeName,
    pub address: String,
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
#[derive(Clone, Debug)]
pub struct BenchSetup {
    pub dut: Name,
    pub bench: Name,
    pub devices: Vec<SetupDevice>,
    pub roles: Vec<SetupRole>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupTexts {
    pub dut_file: String,
    pub dut: String,
    pub bench_file: String,
    pub bench: String,
}
impl BenchSetup {
    pub fn compose(
        &self,
        ready: &RegistryReady,
        lang: crate::Language,
    ) -> Result<SetupTexts, String> {
        if self.roles.is_empty() {
            return Err(lang
                .label("A DUT role and wiring are required", "DUT 역할과 배선 필요")
                .into());
        }
        let mut dut = format!("schema = 1\nname = {}\n", quote(self.dut.as_str()));
        let mut bench = format!("schema = 1\nname = {}\n", quote(self.bench.as_str()));
        let mut devices = BTreeSet::new();
        for d in &self.devices {
            if !devices.insert(&d.name) {
                return Err(hbs_schema::human_format!(
                    lang,
                    "Duplicate device {}",
                    "장비 {} 중복",
                    d.name.as_str()
                ));
            }
            let (transport, _) = d
                .address
                .split_once(':')
                .ok_or(lang.label("Transport and address required", "전송과 주소 필요"))?;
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
            if !driver.transports.iter().any(|n| n.as_str() == transport) {
                return Err(lang
                    .label(
                        "Transport not declared by the driver",
                        "드라이버에 선언되지 않은 전송",
                    )
                    .into());
            }
            for r in self.roles.iter().filter(|r| r.device == d.name) {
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
            writeln!(
                bench,
                "\n[device.{}]\ndriver = {}\naddress = {}",
                d.name.as_str(),
                quote(d.driver.as_str()),
                quote(&d.address)
            )
            .map_err(|e| e.to_string())?;
            if !d.expect.is_empty() {
                let entries = d
                    .expect
                    .iter()
                    .map(|(k, v)| format!("{} = {}", k.as_str(), quote(v)))
                    .collect::<Vec<_>>()
                    .join(", ");
                writeln!(bench, "expect = {{ {entries} }}").map_err(|e| e.to_string())?;
            }
        }
        let mut limits = BTreeMap::new();
        let mut rails = BTreeMap::new();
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
            writeln!(bench, "{} = {}", role.role.as_str(), quote(&target))
                .map_err(|e| e.to_string())?;
            writeln!(
                dut,
                "\n[role.{}]\ntype = {}",
                role.role.as_str(),
                quote(role.kind.name.as_str())
            )
            .map_err(|e| e.to_string())?;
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
                .map_err(|e| e.to_string())?;
            }
            if let Some(safe) = &role.safe {
                writeln!(dut, "safe = {}", quote(safe.as_str())).map_err(|e| e.to_string())?;
            }
            for (key, value) in [("feeds", &role.feeds), ("switches", &role.switches)] {
                if let Some(name) = value {
                    writeln!(dut, "{key} = {}", quote(name.as_str())).map_err(|e| e.to_string())?;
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
                writeln!(dut, "[role.{}.limits]", role.role.as_str()).map_err(|e| e.to_string())?;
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
                .map_err(|e| e.to_string())?;
            }
        }
        for (_, rail) in rails {
            writeln!(dut, "\n[rail.{}]", rail.name.as_str()).map_err(|e| e.to_string())?;
            for (key, value) in [
                ("nominal", &rail.nominal),
                ("min", &rail.min),
                ("max", &rail.max),
                ("max_current", &rail.max_current),
            ] {
                writeln!(dut, "{key} = {}", quote(value)).map_err(|e| e.to_string())?;
            }
        }
        for (name, (min, max)) in limits {
            writeln!(dut, "\n[limit.{}]", name.as_str()).map_err(|e| e.to_string())?;
            if let Some(min) = min {
                writeln!(dut, "min = {}", quote(min)).map_err(|e| e.to_string())?;
            }
            writeln!(dut, "max = {}", quote(max)).map_err(|e| e.to_string())?;
        }
        let parse = |s: &str| hbs_files::parse_toml(s.as_bytes()).map_err(|e| e.message_in(lang));
        let diagnostic_text = |diagnostics: &[hbs_schema::Diagnostic]| {
            diagnostics
                .iter()
                .map(|d| d.message_in(lang))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let a = hbs_bench::decode_dut_profile(
            &parse(&dut)?,
            ready.snapshot().registry.units(),
            Some(self.dut.as_str()),
        );
        if a.value.is_none() {
            return Err(hbs_schema::human_format!(
                lang,
                "DUT profile · {}",
                "DUT 프로필 · {}",
                diagnostic_text(&a.diagnostics)
            ));
        }
        let b = hbs_bench::decode_bench(&parse(&bench)?, Some(self.bench.as_str()));
        let value = b.value.ok_or_else(|| {
            hbs_schema::human_format!(
                lang,
                "Bench · {}",
                "벤치 · {}",
                diagnostic_text(&b.diagnostics)
            )
        })?;
        // The wizard writes a bench of schema 1: every device has its address.
        for address in value.devices.iter().filter_map(|dev| dev.address.as_ref()) {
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
        Ok(SetupTexts {
            dut_file: format!("{}.dut.toml", self.dut.as_str()),
            dut,
            bench_file: format!("{}.bench.toml", self.bench.as_str()),
            bench,
        })
    }
}
