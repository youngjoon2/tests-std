//! The names the manual form's pickers offer, and the effect class of what the form would send
//! (FR-UXB-18).
//!
//! A name comes from a declaration or an observation, never from another name:
//!
//! - the roles, the type each role has and the safe word it names: the observation of the current
//!   connection (`role_type` and `safe_position` evidence, the roles of its channels);
//! - the devices of the bench file, their endpoints and channels: what the engine read of the
//!   selected bench files and what it observed of an opened bench (the last preflight and the last
//!   connection's observation);
//! - the members, the effect class each verb declares, the type versions and the safe positions:
//!   the registry.
//!
//! The lists are built when the form is rebuilt (a station event, new inputs, an edited field),
//! never in render.
use gpui::SharedString;
use hbs_catalog::{DeviceType, EffectDecl, ReadingClass, RegistrySnapshot, SafeDecl, Verb};
use hbs_schema::{EffectClass, Name, TypeId, language::StatusWord};
use hbs_station::{
    BenchObservation, BenchSnapshot, EvidenceKind, EvidenceValue, Known, monitor::ManualKind,
};
use hbs_ui::{UiLanguage, combobox::ComboBoxCandidate};

/// One name a picker offers, with what its declaration or observation says beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Offer {
    pub name: SharedString,
    pub detail: Option<SharedString>,
}

fn push(out: &mut Vec<Offer>, name: &str, detail: Option<SharedString>) {
    if !out
        .iter()
        .any(|o| o.name.as_ref() == name && o.detail == detail)
    {
        out.push(Offer {
            name: name.to_owned().into(),
            detail,
        });
    }
}

/// The safe word the observation gives `role` (its `safe_position` evidence): `Some(None)` when
/// the role names none, `Some(Some(word))` when it names `word`, `None` when the observation does
/// not say (no such evidence, a value that could not be had, or a value that is not a name).
pub(super) fn safe_word(obs: &BenchObservation, role: &str) -> Option<Option<Name>> {
    let evidence = obs.evidence.iter().find(|e| {
        e.kind == Known::Known(EvidenceKind::SafePosition)
            && e.subject.role.as_deref() == Some(role)
    })?;
    if evidence.unavailable.is_some() {
        return None;
    }
    match &evidence.requested {
        None => Some(None),
        Some(EvidenceValue::Text(word)) => Name::new(word).map(Some),
        Some(_) => None,
    }
}

/// The effect class `ty` declares for `verb` on a role whose safe word is `safe`
/// ([`DeviceType::effect_of`]). `None` when it is not known: an effect by safe side on a role
/// whose safe word the observation does not give, or a side the type cannot place. Not known is
/// never taken for a safe class.
pub(super) fn effect(
    ty: &DeviceType,
    verb: &Verb,
    safe: Option<&Option<Name>>,
) -> Option<EffectClass> {
    match (verb.effect, safe) {
        (EffectDecl::Always(class), _) => Some(class),
        (EffectDecl::BySafeSide { .. }, Some(word)) => ty.effect_of(&verb.name, word.as_ref()),
        (EffectDecl::BySafeSide { .. }, None) => None,
    }
}

/// The class the guard takes a manual call of a verb declared `declared` as, on a bench (design
/// 3; FX-UI3, FR judgment 96 on the FX-MON request 2): a verb of a type whose pack is not a
/// product pack is taken as `energize` while armed, unless its class already puts power on,
/// cannot be undone or cannot be checked (`energize`, `destructive`, `unguarded`). The rule of
/// the engine's guard for a manual request (`hbs_engine` `guard::bench_effect` with the
/// untrusted flag `!product_type`, `manual.rs`); `hbstudio`'s test
/// `fx_ui3::monitor::the_guard_class_is_the_engines_bench_effect` holds the two together.
pub fn guard_effect(declared: EffectClass, product_type: bool) -> EffectClass {
    let puts_power = matches!(
        declared,
        EffectClass::Energize | EffectClass::Unguarded | EffectClass::Destructive
    );
    if !product_type && !puts_power {
        EffectClass::Energize
    } else {
        declared
    }
}

/// Whether the type `ty` comes from a product pack, as the engine's guard asks the registry
/// (`Registry::pack_of_type`, `PackState::Product`): a type no pack of the registry has is not.
pub(super) fn product_type(reg: &RegistrySnapshot, ty: &DeviceType) -> bool {
    reg.registry
        .pack_of_type(&ty.id)
        .is_some_and(|pack| pack.state == hbs_catalog::PackState::Product)
}

/// The effect class of what the form would send: the class the type declares (`None`: not
/// known), and the class the guard takes it as when that is another (FX-UI3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Effect {
    pub declared: Option<EffectClass>,
    pub guard: Option<EffectClass>,
}

impl Effect {
    /// The class of a verb declared `declared` on a type of a product pack or not.
    pub(super) fn of_verb(declared: Option<EffectClass>, product_type: bool) -> Effect {
        Effect {
            declared,
            guard: declared
                .map(|class| guard_effect(class, product_type))
                .filter(|guard| Some(*guard) != declared),
        }
    }

    /// The class of a read: `observe`, which the guard does not raise.
    pub(super) fn read() -> Effect {
        Effect {
            declared: Some(EffectClass::Observe),
            guard: None,
        }
    }

    /// The class the call would have: the guard's when it raises the declared one.
    pub(super) fn applied(self) -> Option<EffectClass> {
        self.guard.or(self.declared)
    }
}

/// The words of an effect class: the design's spelling (`energize`), or the fixed word
/// `알 수 없음` / `Unknown` when it is not known; the guard's class beside it when the guard
/// raises it: `setpoint · 가드 energize` / `setpoint · Guard energize` (FX-UI3).
pub(super) fn effect_words(lang: UiLanguage, effect: Effect) -> String {
    let declared = match effect.declared {
        Some(class) => class.as_str(),
        None => StatusWord::Unknown.label_with(lang.labels()),
    };
    match effect.guard {
        Some(guard) => hbs_ui::ui_format!(
            lang,
            "{declared} · Guard {}",
            "{declared} · 가드 {}",
            guard.as_str()
        ),
        None => declared.to_owned(),
    }
}

/// `Effect class · <words>` / `효과 등급 · <words>`.
pub(super) fn effect_label(lang: UiLanguage, effect: Effect) -> String {
    let words = effect_words(lang, effect);
    hbs_ui::ui_format!(lang, "Effect class · {words}", "효과 등급 · {words}")
}

/// Whether the class is shown as a warning before sending: a class that puts power on, cannot be
/// undone or cannot be checked, and a class that is not known. The class the call would have is
/// the guard's when it raises the declared one (FX-UI3).
pub(super) fn effect_warns(effect: Effect) -> bool {
    matches!(
        effect.applied(),
        None | Some(EffectClass::Energize | EffectClass::Destructive | EffectClass::Unguarded)
    )
}

/// The roles of the observation: each role its `role_type` evidence names, with that type, then
/// each other role its channels name.
pub(super) fn roles(lang: UiLanguage, obs: &BenchObservation) -> Vec<Offer> {
    let mut out = Vec::new();
    for e in &obs.evidence {
        if e.kind != Known::Known(EvidenceKind::RoleType) {
            continue;
        }
        let Some(role) = e.subject.role.as_deref() else {
            continue;
        };
        if out.iter().any(|o: &Offer| o.name.as_ref() == role) {
            continue;
        }
        let detail = match &e.requested {
            Some(EvidenceValue::Text(ty)) => {
                Some(hbs_ui::ui_format!(lang, "Type {ty}", "타입 {ty}").into())
            }
            _ => None,
        };
        push(&mut out, role, detail);
    }
    for c in &obs.channels {
        if let Some(role) = c.role.as_deref()
            && !out.iter().any(|o| o.name.as_ref() == role)
        {
            push(&mut out, role, None);
        }
    }
    out
}

/// The members of `ty` the form can send for `kind`, each with its effect class: the level
/// readings that are not derived (`observe`, the class of every read call, `hbs_engine.md`
/// 16.11), or the verbs (the class the type declares for the role's safe word `safe`, and the
/// guard's beside it when it raises it for a type of no product pack, `product_type`).
pub(super) fn members(
    lang: UiLanguage,
    kind: ManualKind,
    ty: &DeviceType,
    safe: Option<&Option<Name>>,
    product_type: bool,
) -> Vec<Offer> {
    match kind {
        ManualKind::Read => ty
            .readings
            .iter()
            .filter(|r| r.class == ReadingClass::Level && r.derived.is_none())
            .map(|r| Offer {
                name: r.name.as_str().to_owned().into(),
                detail: Some(effect_label(lang, Effect::read()).into()),
            })
            .collect(),
        ManualKind::Invoke => ty
            .verbs
            .iter()
            .map(|v| Offer {
                name: v.name.as_str().to_owned().into(),
                detail: Some(
                    effect_label(lang, Effect::of_verb(effect(ty, v, safe), product_type)).into(),
                ),
            })
            .collect(),
    }
}

/// The observations that know the bench file's devices: the last preflight of the selected files,
/// then the last connection's observation.
fn seen(bench: &BenchSnapshot) -> impl Iterator<Item = &BenchObservation> {
    bench
        .preflight
        .iter()
        .chain(bench.observation.iter())
        .map(|o| &**o)
}

/// The devices of the bench file, with the driver the file names for each.
pub(super) fn devices(lang: UiLanguage, bench: &BenchSnapshot) -> Vec<Offer> {
    let mut out: Vec<Offer> = Vec::new();
    for obs in seen(bench) {
        for d in &obs.devices {
            if out.iter().any(|o| o.name.as_ref() == d.device) {
                continue;
            }
            let detail = d
                .evidence
                .iter()
                .find(|e| e.kind == Known::Known(EvidenceKind::Driver))
                .and_then(|e| match &e.requested {
                    Some(EvidenceValue::Text(driver)) => Some(
                        hbs_ui::ui_format!(lang, "Driver {driver}", "드라이버 {driver}").into(),
                    ),
                    _ => None,
                });
            push(&mut out, &d.device, detail);
        }
    }
    out
}

/// The endpoints an opened bench showed: those of `device` when it names a device with observed
/// channels, else every one, each with its device.
pub(super) fn endpoints(lang: UiLanguage, bench: &BenchSnapshot, device: &str) -> Vec<Offer> {
    let narrow = seen(bench).any(|o| o.channels.iter().any(|c| c.device == device));
    let mut out = Vec::new();
    for obs in seen(bench) {
        for c in &obs.channels {
            if narrow && c.device != device {
                continue;
            }
            let detail = hbs_ui::ui_format!(lang, "Device {}", "장비 {}", c.device);
            push(&mut out, &c.endpoint, Some(detail.into()));
        }
    }
    out
}

/// The channels an opened bench showed: those of `device` and `endpoint` when they name observed
/// ones, else wider, each with its device, endpoint and the role wired to it.
pub(super) fn channels(
    lang: UiLanguage,
    bench: &BenchSnapshot,
    device: &str,
    endpoint: &str,
) -> Vec<Offer> {
    let by_device = seen(bench).any(|o| o.channels.iter().any(|c| c.device == device));
    let by_endpoint = by_device
        && seen(bench).any(|o| {
            o.channels
                .iter()
                .any(|c| c.device == device && c.endpoint == endpoint)
        });
    let mut out = Vec::new();
    for obs in seen(bench) {
        for c in &obs.channels {
            if (by_device && c.device != device) || (by_endpoint && c.endpoint != endpoint) {
                continue;
            }
            let detail = match c.role.as_deref() {
                Some(role) => hbs_ui::ui_format!(
                    lang,
                    "{}.{} · Role {role}",
                    "{}.{} · 역할 {role}",
                    c.device,
                    c.endpoint
                ),
                None => format!("{}.{}", c.device, c.endpoint),
            };
            push(&mut out, &c.channel, Some(detail.into()));
        }
    }
    out
}

/// The type versions of the registry, in its order.
pub(super) fn types(reg: &RegistrySnapshot) -> Vec<Offer> {
    reg.registry
        .types()
        .iter()
        .map(|t| Offer {
            name: t.id.to_string().into(),
            detail: None,
        })
        .collect()
}

/// The safe positions the type version `type_text` declares, the default marked. None for a type
/// with one fixed safe state or none, and for a text that names no registered version.
pub(super) fn safe_positions(
    lang: UiLanguage,
    reg: &RegistrySnapshot,
    type_text: &str,
) -> Vec<Offer> {
    let Some(ty) = TypeId::parse(type_text).and_then(|id| reg.registry.type_by_id(&id)) else {
        return Vec::new();
    };
    match &ty.safe {
        SafeDecl::ByRole { positions, default } => positions
            .iter()
            .map(|p| Offer {
                name: p.word.as_str().to_owned().into(),
                detail: (default.as_ref() == Some(&p.word))
                    .then(|| lang.label("Default", "기본").into()),
            })
            .collect(),
        SafeDecl::Fixed(_) | SafeDecl::None => Vec::new(),
    }
}

/// The offers whose name holds `text` (ASCII letters in either case), in their order, the found
/// part marked; every offer for an empty text. The kit neither filters nor sorts (`hbs_ui.md`
/// T068): this is the search of the pickers.
pub(super) fn candidates(text: &str, offers: &[Offer]) -> Vec<ComboBoxCandidate> {
    let needle = text.trim().to_ascii_lowercase();
    offers
        .iter()
        .filter_map(|o| {
            let mut c = ComboBoxCandidate::new(o.name.clone(), o.name.clone());
            c.detail = o.detail.clone();
            if !needle.is_empty() {
                let at = o.name.to_ascii_lowercase().find(&needle)?;
                c.matches = std::iter::once(at..at + needle.len()).collect();
            }
            Some(c)
        })
        .collect()
}

#[cfg(test)]
#[path = "../../tests/form/names.rs"]
mod tests;
