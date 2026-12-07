//! Strict, versioned storage JSON. Raw values preserve unknown revisions verbatim.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::path::PathBuf;

use hbs_bench::{Address, IdentityGap, IdentityState, ReportedIdentity, Version};
use hbs_catalog::PackPlace;
use hbs_schema::{
    Digest, Name, TypeName, human_text,
    language::{LocalizedText, Phrase},
};
use serde::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::{Value, json, value::RawValue};

use crate::format::{FORMAT_REVISION, FileKind};
use crate::records::*;

pub(crate) enum Data {
    Trust(TrustRecord),
    Conformance(Vec<ConformanceResult>),
    Permits(Vec<Permit>),
    Locks(Vec<DeviceLock>),
    Energize(Vec<Survivor>, Vec<BusOpenIntent>),
}

impl Data {
    pub(crate) fn empty(kind: FileKind) -> Self {
        match kind {
            FileKind::Trust => Self::Trust(TrustRecord {
                entries: Vec::new(),
            }),
            FileKind::Conformance => Self::Conformance(Vec::new()),
            FileKind::Permits => Self::Permits(Vec::new()),
            FileKind::Locks => Self::Locks(Vec::new()),
            FileKind::Energize => Self::Energize(Vec::new(), Vec::new()),
        }
    }
}

pub(crate) enum DecodeError {
    Format {
        detail: LocalizedText,
        offset: usize,
    },
    Version {
        found: String,
        offset: usize,
    },
}

struct Object<'a>(BTreeMap<String, &'a RawValue>);

impl<'de> Deserialize<'de> for Object<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;
        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = Object<'de>;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a storage object without repeated keys")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut entries = BTreeMap::new();
                while let Some((key, value)) = map.next_entry::<String, &'de RawValue>()? {
                    if entries.insert(key.clone(), value).is_some() {
                        return Err(de::Error::custom(format!("repeated member {key}")));
                    }
                }
                Ok(Object(entries))
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}

impl<'a> Object<'a> {
    fn read(raw: &'a RawValue) -> Result<Self, LocalizedText> {
        parse(raw)
    }
    fn take(&mut self, key: &str) -> Result<&'a RawValue, LocalizedText> {
        self.0
            .remove(key)
            .ok_or_else(|| human_text!("missing member {key}", "멤버 없음: {key}"))
    }
    fn get<T: Deserialize<'a>>(&mut self, key: &str) -> Result<T, LocalizedText> {
        parse(self.take(key)?)
            .map_err(|error| human_text!(|lang| "{key}: {}", "{key}: {}", error.text(lang)))
    }
    fn name(&mut self, key: &str) -> Result<Name, LocalizedText> {
        Name::new(&self.get::<String>(key)?)
            .ok_or_else(|| human_text!("invalid Name in {key}", "{key} 안의 이름이 잘못되었다"))
    }
    fn type_name(&mut self, key: &str) -> Result<TypeName, LocalizedText> {
        TypeName::new(&self.get::<String>(key)?).ok_or_else(|| {
            human_text!(
                "invalid TypeName in {key}",
                "{key} 안의 타입 이름이 잘못되었다"
            )
        })
    }
    fn digest(&mut self, key: &str) -> Result<Digest, LocalizedText> {
        Digest::new(&self.get::<String>(key)?).ok_or_else(|| {
            human_text!(
                "invalid digest in {key}",
                "{key} 안의 다이제스트가 잘못되었다"
            )
        })
    }
    fn version(&mut self) -> Result<Version, LocalizedText> {
        Version::parse(&self.get::<String>("pack_version")?)
            .ok_or_else(|| human_text!("invalid pack version", "팩 버전이 잘못되었다"))
    }
    fn finish(self) -> Result<(), LocalizedText> {
        if let Some(key) = self.0.keys().next() {
            Err(human_text!(
                "unknown member {key}",
                "알 수 없는 멤버: {key}"
            ))
        } else {
            Ok(())
        }
    }
}

fn parse<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Result<T, LocalizedText> {
    serde_json::from_str(raw.get()).map_err(parser)
}

/// A message of the JSON parser, after the raw marker (`ux.md` 13.1).
fn parser(error: serde_json::Error) -> LocalizedText {
    LocalizedText::raw_marked(hbs_schema::language::RawSource::Parser, &error.to_string())
}

fn list<'a, T>(
    raw: &'a RawValue,
    read: impl Fn(&'a RawValue) -> Result<T, LocalizedText>,
) -> Result<Vec<T>, LocalizedText> {
    let values: Vec<&RawValue> = parse(raw)?;
    values.into_iter().map(read).collect()
}

fn unique<T, K: std::hash::Hash + Eq>(
    items: &[T],
    key: impl Fn(&T) -> K,
    label: Phrase,
) -> Result<(), LocalizedText> {
    let mut keys = HashSet::new();
    for item in items {
        if !keys.insert(key(item)) {
            return Err(human_text!(
                |lang| "repeated {}",
                "중복된 {}",
                lang.text(label)
            ));
        }
    }
    Ok(())
}

pub(crate) fn decode(kind: FileKind, bytes: &[u8]) -> Result<Data, DecodeError> {
    let mut root: Object<'_> = serde_json::from_slice(bytes).map_err(|error| {
        let offset = bytes
            .split(|byte| *byte == b'\n')
            .take(error.line().saturating_sub(1))
            .map(|line| line.len() + 1)
            .sum::<usize>()
            + error.column().saturating_sub(1);
        DecodeError::Format {
            detail: parser(error),
            offset: offset.min(bytes.len()),
        }
    })?;
    let revision = root
        .take("store_revision")
        .map_err(|detail| DecodeError::Format { detail, offset: 0 })?;
    if parse::<u32>(revision) != Ok(FORMAT_REVISION) {
        return Err(DecodeError::Version {
            found: revision.get().to_owned(),
            offset: revision.get().as_ptr() as usize - bytes.as_ptr() as usize,
        });
    }
    let result = (|| {
        let data = match kind {
            FileKind::Trust => {
                let entries = list(root.take("admissions")?, trust)?;
                unique(
                    &entries,
                    |entry| {
                        (
                            entry.pack.clone(),
                            entry.version,
                            place_text(entry.place),
                            entry.development_folder.clone(),
                        )
                    },
                    Phrase::new("trust key", "허용 키"),
                )?;
                Data::Trust(TrustRecord { entries })
            }
            FileKind::Conformance => {
                let entries = list(root.take("reports")?, conformance)?;
                unique(
                    &entries,
                    |entry| {
                        (
                            entry.key.pack.clone(),
                            entry.key.version,
                            entry.key.driver.clone(),
                        )
                    },
                    Phrase::new("conformance key", "적합성 키"),
                )?;
                Data::Conformance(entries)
            }
            FileKind::Permits => {
                let entries = list(root.take("grants")?, permit)?;
                unique(
                    &entries,
                    |entry| entry.id.clone(),
                    Phrase::new("permit id", "허가 id"),
                )?;
                Data::Permits(entries)
            }
            FileKind::Locks => {
                let entries = list(root.take("owners")?, device_lock)?;
                unique(
                    &entries,
                    |entry| entry.key.clone(),
                    Phrase::new("device key", "장비 키"),
                )?;
                Data::Locks(entries)
            }
            FileKind::Energize => {
                let entries = list(root.take("intentions")?, survivor)?;
                unique(
                    &entries,
                    |entry| (channel_key(&entry.channel), intent_text(entry.intent)),
                    Phrase::new("channel intention", "채널 의도"),
                )?;
                let opens = root
                    .0
                    .remove("bus_opens")
                    .map(|raw| list(raw, bus_open))
                    .transpose()?
                    .unwrap_or_default();
                unique(
                    &opens,
                    |entry| (entry.address.clone(), entry.unit),
                    Phrase::new("bus open intention", "버스 열기 의도"),
                )?;
                Data::Energize(entries, opens)
            }
        };
        root.finish()?;
        Ok(data)
    })();
    result.map_err(|detail| DecodeError::Format { detail, offset: 0 })
}

fn trust(raw: &RawValue) -> Result<TrustEntry, LocalizedText> {
    let mut object = Object::read(raw)?;
    let entry = TrustEntry {
        pack: object.type_name("pack_name")?,
        version: object.version()?,
        place: match object.get::<String>("pack_place")?.as_str() {
            "product" => PackPlace::Product,
            "user" => PackPlace::User,
            "project" => PackPlace::Project,
            other => {
                return Err(human_text!(
                    "unknown pack location {other}",
                    "알 수 없는 팩 자리: {other}"
                ));
            }
        },
        digest: object.digest("listed_digest")?,
        development_folder: object
            .0
            .remove("development_folder")
            .map(parse::<String>)
            .transpose()?
            .map(PathBuf::from),
        listed_files: object
            .0
            .remove("file_digests")
            .map(file_digests)
            .transpose()?,
        interpreter: object
            .get::<Option<String>>("interpreter_path")?
            .map(PathBuf::from),
    };
    if let Some(path) = &entry.development_folder
        && (entry.place != PackPlace::Project
            || !path.is_absolute()
            || path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            || path.file_name().and_then(|s| s.to_str()) != Some(entry.pack.as_str()))
    {
        return Err(human_text!(
            "development admission needs an absolute project pack directory",
            "개발 허용에는 프로젝트 팩의 절대 경로 폴더가 필요하다"
        ));
    }
    if entry
        .interpreter
        .as_ref()
        .is_some_and(|path| !path.is_absolute())
    {
        return Err(human_text!(
            "interpreter path is not absolute",
            "인터프리터 경로가 절대 경로가 아니다"
        ));
    }
    object.finish()?;
    Ok(entry)
}

/// The digests of an admission's listed files (package UXR-W3O): an object whose member names are
/// the files' paths, each once.
fn file_digests(raw: &RawValue) -> Result<BTreeMap<String, Digest>, LocalizedText> {
    let mut object = Object::read(raw)?;
    let paths = object.0.keys().cloned().collect::<Vec<_>>();
    paths
        .into_iter()
        .map(|path| {
            let digest = object.digest(&path)?;
            Ok((path, digest))
        })
        .collect()
}

fn conformance(raw: &RawValue) -> Result<ConformanceResult, LocalizedText> {
    let mut object = Object::read(raw)?;
    let key = ConformanceKey {
        pack: object.type_name("pack_name")?,
        version: object.version()?,
        pack_digest: object.digest("listed_digest")?,
        driver: object.type_name("driver_name")?,
    };
    let capabilities = list(object.take("abilities")?, |raw| {
        let mut ability = Object::read(raw)?;
        let capability = ability.name("capability_name")?;
        let level = match ability.get::<String>("conformance_level")?.as_str() {
            "declared" => ConformanceLevel::Declared,
            "self_simulation" => ConformanceLevel::SelfSimulation,
            other => {
                return Err(human_text!(
                    "unknown conformance level {other}",
                    "알 수 없는 적합성 수준: {other}"
                ));
            }
        };
        ability.finish()?;
        Ok(CapabilityLevel { capability, level })
    })?;
    unique(
        &capabilities,
        |entry| entry.capability.clone(),
        Phrase::new("capability", "능력"),
    )?;
    object.finish()?;
    Ok(ConformanceResult { key, capabilities })
}

fn permit(raw: &RawValue) -> Result<Permit, LocalizedText> {
    let mut object = Object::read(raw)?;
    let id = object.name("permit_name")?;
    let safety_digest = object.digest("safety_fingerprint")?;
    let bench = object.name("bench_name")?;
    let profile = object.name("profile_name")?;
    let identities = list(object.take("identity_snapshot")?, |raw| {
        let mut identity = Object::read(raw)?;
        let device = identity.name("device_name")?;
        let state = identity_state(identity.take("identity_check")?)?;
        let reported = identity_report(identity.take("identity_report")?)?;
        identity.finish()?;
        Ok(PermitIdentity {
            device,
            state,
            reported,
        })
    })?;
    unique(
        &identities,
        |entry| entry.device.clone(),
        Phrase::new("permit device", "허가 장비"),
    )?;
    let test_bundle = object
        .get::<Option<String>>("test_bundle_digest")?
        .map(|text| {
            Digest::new(&text).ok_or_else(|| {
                human_text!(
                    "invalid test bundle digest",
                    "테스트 묶음 다이제스트가 잘못되었다"
                )
            })
        })
        .transpose()?;
    let expires_utc = object.get("expires_utc_seconds")?;
    let without_watchdog = object.get("allow_without_watchdog")?;
    object.finish()?;
    Ok(Permit {
        id,
        binding: PermitBinding {
            safety_digest,
            bench,
            profile,
            identities,
            test_bundle,
        },
        expires_utc,
        without_watchdog,
    })
}

fn identity_state(raw: &RawValue) -> Result<IdentityState, LocalizedText> {
    let mut object = Object::read(raw)?;
    let state = match object.get::<String>("identity_variant")?.as_str() {
        "matched" => IdentityState::Matched,
        "not_declared" => IdentityState::NotDeclared,
        "unverifiable" => IdentityState::Unverifiable,
        "mismatched" => {
            let gaps = list(object.take("gaps")?, |raw| {
                let mut gap = Object::read(raw)?;
                let kind = gap.get::<String>("identity_variant")?;
                let key = gap.name("clue_name")?;
                let expected = gap.get("expected_text")?;
                let result = match kind.as_str() {
                    "missing" => IdentityGap::Missing { key, expected },
                    "repeated" => IdentityGap::Repeated {
                        key,
                        expected,
                        reported: gap.get("reported_texts")?,
                    },
                    "differs" => IdentityGap::Differs {
                        key,
                        expected,
                        reported: gap.get("reported_text")?,
                    },
                    other => {
                        return Err(human_text!(
                            "unknown identity gap {other}",
                            "알 수 없는 신원 차이: {other}"
                        ));
                    }
                };
                gap.finish()?;
                Ok(result)
            })?;
            unique(
                &gaps,
                |gap| match gap {
                    IdentityGap::Missing { key, .. }
                    | IdentityGap::Repeated { key, .. }
                    | IdentityGap::Differs { key, .. } => key.clone(),
                },
                Phrase::new("identity clue", "신원 단서"),
            )?;
            IdentityState::Mismatched { gaps }
        }
        other => {
            return Err(human_text!(
                "unknown identity state {other}",
                "알 수 없는 신원 상태: {other}"
            ));
        }
    };
    object.finish()?;
    Ok(state)
}

fn identity_report(raw: &RawValue) -> Result<ReportedIdentity, LocalizedText> {
    let mut object = Object::read(raw)?;
    let report = match object.get::<String>("identity_variant")?.as_str() {
        "no_query" => ReportedIdentity::NoQuery,
        "absent" => ReportedIdentity::Absent,
        "unreadable" => ReportedIdentity::Unreadable {
            raw: object.get("written_text")?,
        },
        "fields" => ReportedIdentity::Fields(object.get("pairs")?),
        other => {
            return Err(human_text!(
                "unknown identity report {other}",
                "알 수 없는 신원 보고: {other}"
            ));
        }
    };
    object.finish()?;
    Ok(report)
}

fn process(object: &mut Object<'_>) -> Result<ProcessIdentity, LocalizedText> {
    Ok(ProcessIdentity {
        pid: object.get("process_number")?,
        created: object.get("birth_marker")?,
    })
}

fn owner(raw: &RawValue) -> Result<Owner, LocalizedText> {
    let mut object = Object::read(raw)?;
    let session = object.get("session_label")?;
    let mut engine = Object::read(object.take("engine_process")?)?;
    let engine_process = process(&mut engine)?;
    engine.finish()?;
    let adapters = list(object.take("adapter_processes")?, |raw| {
        let mut adapter = Object::read(raw)?;
        let process = process(&mut adapter)?;
        let eof_finish_millis = adapter.get("eof_bound_millis")?;
        adapter.finish()?;
        Ok(AdapterOwner {
            process,
            eof_finish_millis,
        })
    })?;
    unique(
        &adapters,
        |entry| entry.process,
        Phrase::new("adapter process", "어댑터 프로세스"),
    )?;
    object.finish()?;
    Ok(Owner {
        session,
        engine: engine_process,
        adapters,
    })
}

fn normalized_key(text: String) -> Result<DeviceKey, LocalizedText> {
    let (transport, rest) = text
        .split_once(':')
        .ok_or_else(|| human_text!("invalid lock address", "잠금 주소가 잘못되었다"))?;
    let transport = Name::new(transport)
        .ok_or_else(|| human_text!("invalid lock transport", "잠금 전송이 잘못되었다"))?;
    let key = DeviceKey::for_address(&Address {
        transport,
        rest: rest.to_owned(),
    })
    .map_err(|error| {
        human_text!(
            |lang| "lock address: {}",
            "잠금 주소: {}",
            error.description_in(lang)
        )
    })?;
    if key.as_str() != text {
        return Err(human_text!(
            "lock address is not normalized",
            "잠금 주소가 정규형이 아니다"
        ));
    }
    Ok(key)
}

fn device_lock(raw: &RawValue) -> Result<DeviceLock, LocalizedText> {
    let mut object = Object::read(raw)?;
    let key = normalized_key(object.get("lock_address")?)?;
    let owner = owner(object.take("owner")?)?;
    object.finish()?;
    Ok(DeviceLock { key, owner })
}

fn recovery_plan(raw: &RawValue) -> Result<RecoveryPlan, LocalizedText> {
    let mut object = Object::read(raw)?;
    let expected = list(object.take("expected_clues")?, |raw| {
        let mut pair = Object::read(raw)?;
        let value = (pair.name("clue_name")?, pair.get("expected_text")?);
        pair.finish()?;
        Ok(value)
    })?;
    unique(
        &expected,
        |(name, _)| name.clone(),
        Phrase::new("identity clue", "신원 단서"),
    )?;
    let actions = list(object.take("safety_actions")?, |raw| {
        let mut item = Object::read(raw)?;
        let action = RecoveryAction {
            order: item.get("sequence_number")?,
            target: item.name("target_verb")?,
            delay_ms: item.get("start_delay_millis")?,
            grace_ms: item.get("grace_millis")?,
        };
        item.finish()?;
        Ok(action)
    })?;
    unique(
        &actions,
        |action| action.order,
        Phrase::new("safety sequence number", "안전 순서 번호"),
    )?;
    let open_target = list(object.take("open_target_values")?, |raw| {
        let mut pair = Object::read(raw)?;
        let value = (
            pair.name("setting_name")?,
            pair.get::<String>("setting_value")?,
        );
        pair.finish()?;
        Ok(value)
    })?;
    unique(
        &open_target,
        |(key, _)| key.clone(),
        Phrase::new("open target key", "열기 대상 키"),
    )?;
    let type_id = hbs_schema::TypeId::parse(&object.get::<String>("device_type_id")?)
        .ok_or_else(|| human_text!("invalid recovery type", "복구 타입이 잘못되었다"))?;
    let position = object
        .get::<Option<String>>("role_safe_position")?
        .map(|p| {
            Name::new(&p)
                .ok_or_else(|| human_text!("invalid safe position", "안전 위치가 잘못되었다"))
        })
        .transpose()?;
    let plan = RecoveryPlan {
        type_id,
        position,
        open_target,
        address: normalized_key(object.get("lock_address")?)?,
        unit: object.get("bus_unit")?,
        driver: object.type_name("driver_name")?,
        profile: object.name("profile_name")?,
        revision: object.get("plan_revision")?,
        expected,
        actions,
    };
    object.finish()?;
    if plan.revision == 0 {
        return Err(human_text!(
            "zero safety plan revision",
            "안전 계획의 개정 번호가 0이다"
        ));
    }
    Ok(plan)
}

fn named_pairs(raw: &RawValue) -> Result<Vec<(Name, String)>, LocalizedText> {
    let pairs: Vec<(String, String)> = parse(raw)?;
    let pairs = pairs
        .into_iter()
        .map(|(key, value)| {
            Name::new(&key).map(|name| (name, value)).ok_or_else(|| {
                human_text!("invalid name in bus open", "버스 열기의 이름이 잘못되었다")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    unique(
        &pairs,
        |(name, _)| name.clone(),
        Phrase::new("bus open property", "버스 열기 속성"),
    )?;
    Ok(pairs)
}
fn bus_open(raw: &RawValue) -> Result<BusOpenIntent, LocalizedText> {
    let mut o = Object::read(raw)?;
    let roles: Vec<(String, Option<String>)> = o.get("bound_positions")?;
    let name = |s: &str| {
        Name::new(s).ok_or_else(|| {
            human_text!(
                "invalid role or position in bus open",
                "버스 열기의 역할이나 위치가 잘못되었다"
            )
        })
    };
    let roles = roles
        .into_iter()
        .map(|(r, p)| Ok((name(&r)?, p.as_deref().map(name).transpose()?)))
        .collect::<Result<Vec<_>, LocalizedText>>()?;
    unique(
        &roles,
        |(role, _)| role.clone(),
        Phrase::new("bound role", "묶인 역할"),
    )?;
    let entry = BusOpenIntent {
        address: normalized_key(o.get("lock_address")?)?,
        unit: o.get("bus_unit")?,
        device: o.name("device_name")?,
        bench: o.name("bench_name")?,
        driver: o.type_name("driver_name")?,
        pack_digest: o.digest("listed_digest")?,
        type_pack_digest: o.digest("type_source_digest")?,
        open_digest: o.digest("open_digest")?,
        owner: owner(o.take("owner")?)?,
        expected: named_pairs(o.take("expected_clues")?)?,
        open_target: named_pairs(o.take("open_target_values")?)?,
        roles,
    };
    o.finish()?;
    Ok(entry)
}
fn bus_open_value(entry: &BusOpenIntent) -> Value {
    let pairs = |list: &[(Name, String)]| {
        list.iter()
            .map(|(n, v)| json!([n.as_str(), v]))
            .collect::<Vec<_>>()
    };
    json!({"lock_address":entry.address.as_str(),"bus_unit":entry.unit,"bench_name":entry.bench.as_str(),"device_name":entry.device.as_str(),"driver_name":entry.driver.as_str(),"listed_digest":entry.pack_digest.as_str(),"type_source_digest":entry.type_pack_digest.as_str(),"open_digest":entry.open_digest.as_str(),"owner":owner_value(&entry.owner),"expected_clues":pairs(&entry.expected),"open_target_values":pairs(&entry.open_target),"bound_positions":entry.roles.iter().map(|(r,p)|json!([r.as_str(),p.as_ref().map(Name::as_str)])).collect::<Vec<_>>()})
}
fn survivor(raw: &RawValue) -> Result<Survivor, LocalizedText> {
    let mut object = Object::read(raw)?;
    let channel = ChannelKey {
        bench: object.name("bench_name")?,
        device: object.name("device_name")?,
        endpoint: object.name("endpoint_name")?,
        channel: object.get("channel_name")?,
        role: object.name("role_name")?,
    };
    let intent = match object.get::<String>("intent_kind")?.as_str() {
        "energize" => IntentKind::Energize,
        "image_change" => IntentKind::ImageChange,
        other => {
            return Err(human_text!(
                "unknown intention {other}",
                "알 수 없는 의도: {other}"
            ));
        }
    };
    let owner = owner(object.take("owner")?)?;
    let recovery = match intent {
        IntentKind::Energize => Some(recovery_plan(object.take("recovery_plan")?)?),
        IntentKind::ImageChange => None,
    };
    object.finish()?;
    Ok(Survivor {
        channel,
        owner,
        intent,
        recovery,
    })
}

fn channel_key(channel: &ChannelKey) -> (Name, Name, Name, String, Name) {
    (
        channel.bench.clone(),
        channel.device.clone(),
        channel.endpoint.clone(),
        channel.channel.clone(),
        channel.role.clone(),
    )
}

pub(crate) fn place_text(place: PackPlace) -> &'static str {
    match place {
        PackPlace::Product => "product",
        PackPlace::User => "user",
        PackPlace::Project => "project",
    }
}

fn intent_text(intent: IntentKind) -> &'static str {
    match intent {
        IntentKind::Energize => "energize",
        IntentKind::ImageChange => "image_change",
    }
}

fn version_text(version: Version) -> String {
    format!("{}.{}.{}", version.major, version.minor, version.patch)
}

fn owner_value(owner: &Owner) -> Value {
    json!({"session_label":owner.session, "engine_process":{"process_number":owner.engine.pid,"birth_marker":owner.engine.created},
        "adapter_processes":owner.adapters.iter().map(|entry| json!({"process_number":entry.process.pid,"birth_marker":entry.process.created,"eof_bound_millis":entry.eof_finish_millis})).collect::<Vec<_>>()})
}

fn identity_value(identity: &PermitIdentity) -> Value {
    let state = match &identity.state {
        IdentityState::Matched => json!({"identity_variant":"matched"}),
        IdentityState::NotDeclared => json!({"identity_variant":"not_declared"}),
        IdentityState::Unverifiable => json!({"identity_variant":"unverifiable"}),
        IdentityState::Mismatched { gaps } => {
            json!({"identity_variant":"mismatched","gaps":gaps.iter().map(|gap| match gap {
            IdentityGap::Missing { key, expected } => json!({"identity_variant":"missing","clue_name":key.as_str(),"expected_text":expected}),
            IdentityGap::Repeated { key, expected, reported } => json!({"identity_variant":"repeated","clue_name":key.as_str(),"expected_text":expected,"reported_texts":reported}),
            IdentityGap::Differs { key, expected, reported } => json!({"identity_variant":"differs","clue_name":key.as_str(),"expected_text":expected,"reported_text":reported}),
        }).collect::<Vec<_>>()})
        }
    };
    let report = match &identity.reported {
        ReportedIdentity::NoQuery => json!({"identity_variant":"no_query"}),
        ReportedIdentity::Absent => json!({"identity_variant":"absent"}),
        ReportedIdentity::Unreadable { raw } => {
            json!({"identity_variant":"unreadable","written_text":raw})
        }
        ReportedIdentity::Fields(fields) => json!({"identity_variant":"fields","pairs":fields}),
    };
    json!({"device_name":identity.device.as_str(),"identity_check":state,"identity_report":report})
}

fn survivor_value(entry: &Survivor) -> Value {
    let mut value = json!({"bench_name":entry.channel.bench.as_str(),"device_name":entry.channel.device.as_str(),
        "endpoint_name":entry.channel.endpoint.as_str(),"channel_name":entry.channel.channel,"role_name":entry.channel.role.as_str(),
        "intent_kind":intent_text(entry.intent),"owner":owner_value(&entry.owner)});
    if let Some(plan) = &entry.recovery {
        value["recovery_plan"] = json!({"device_type_id":plan.type_id.to_string(),"role_safe_position":plan.position.as_ref().map(Name::as_str),"lock_address":plan.address.as_str(),"bus_unit":plan.unit,
            "driver_name":plan.driver.as_str(),"profile_name":plan.profile.as_str(),"plan_revision":plan.revision,
            "expected_clues":plan.expected.iter().map(|(key,value)| json!({"clue_name":key.as_str(),"expected_text":value})).collect::<Vec<_>>(),
            "safety_actions":plan.actions.iter().map(|a| json!({"sequence_number":a.order,"target_verb":a.target.as_str(),
                "start_delay_millis":a.delay_ms,"grace_millis":a.grace_ms})).collect::<Vec<_>>()});
        value["recovery_plan"]["open_target_values"] = json!(
            plan.open_target
                .iter()
                .map(|(key, value)| json!({"setting_name":key.as_str(),"setting_value":value}))
                .collect::<Vec<_>>()
        );
    }
    value
}

pub(crate) fn encode(data: &Data) -> Result<Vec<u8>, LocalizedText> {
    let value = match data {
        Data::Trust(record) => {
            let entries: Result<Vec<_>, LocalizedText> = record.entries.iter().map(|entry| {
                let interpreter = entry.interpreter.as_ref().map(|path| path.to_str().ok_or_else(|| human_text!("interpreter path is not UTF-8", "인터프리터 경로가 UTF-8이 아니다"))).transpose()?;
                let mut value=json!({"pack_name":entry.pack.as_str(),"pack_version":version_text(entry.version),"pack_place":place_text(entry.place),"listed_digest":entry.digest.as_str(),"interpreter_path":interpreter});
                if let Some(path)=&entry.development_folder{
                    value["development_folder"]=json!(path.to_str().ok_or_else(|| human_text!("development folder is not UTF-8", "개발 폴더가 UTF-8이 아니다"))?);
                }
                if let Some(files) = &entry.listed_files {
                    value["file_digests"] = files
                        .iter()
                        .map(|(path, digest)| (path.clone(), json!(digest.as_str())))
                        .collect::<serde_json::Map<_, _>>()
                        .into();
                }
                Ok(value)
            }).collect();
            json!({"store_revision":FORMAT_REVISION,"admissions":entries?})
        }
        Data::Conformance(entries) => {
            json!({"store_revision":FORMAT_REVISION,"reports":entries.iter().map(|entry| json!({
            "pack_name":entry.key.pack.as_str(),"pack_version":version_text(entry.key.version),"listed_digest":entry.key.pack_digest.as_str(),"driver_name":entry.key.driver.as_str(),
            "abilities":entry.capabilities.iter().map(|ability| json!({"capability_name":ability.capability.as_str(),"conformance_level":match ability.level { ConformanceLevel::Declared => "declared", ConformanceLevel::SelfSimulation => "self_simulation" }})).collect::<Vec<_>>()
        })).collect::<Vec<_>>()})
        }
        Data::Permits(entries) => {
            json!({"store_revision":FORMAT_REVISION,"grants":entries.iter().map(|entry| json!({
            "permit_name":entry.id.as_str(),"safety_fingerprint":entry.binding.safety_digest.as_str(),"bench_name":entry.binding.bench.as_str(),"profile_name":entry.binding.profile.as_str(),
            "identity_snapshot":entry.binding.identities.iter().map(identity_value).collect::<Vec<_>>(),"test_bundle_digest":entry.binding.test_bundle.as_ref().map(Digest::as_str),
            "expires_utc_seconds":entry.expires_utc,"allow_without_watchdog":entry.without_watchdog
        })).collect::<Vec<_>>()})
        }
        Data::Locks(entries) => {
            json!({"store_revision":FORMAT_REVISION,"owners":entries.iter().map(|entry| json!({"lock_address":entry.key.as_str(),"owner":owner_value(&entry.owner)})).collect::<Vec<_>>()})
        }
        Data::Energize(entries, opens) => {
            let mut value = json!({"store_revision":FORMAT_REVISION,"intentions":entries.iter().map(survivor_value).collect::<Vec<_>>()});
            if !opens.is_empty() {
                value["bus_opens"] = json!(opens.iter().map(bus_open_value).collect::<Vec<_>>());
            }
            value
        }
    };
    let mut bytes = serde_json::to_vec_pretty(&value).map_err(|error| {
        let raw = hbs_schema::language::RawSource::Unnamed;
        human_text!(
            |lang| "JSON could not be written · {}",
            "JSON 글을 쓰지 못함 · {}",
            raw.marked_in(lang, &error.to_string())
        )
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}
