//! The rules stage 3's safety gate puts on what a type declares (`hbs_catalog.md` 26): the
//! rule of safe verbs (gate item I3, ADR 0032 F) and the rule of the release verb (gate item
//! I1, ADR 0032 G).
//!
//! Each rule is one function here, and every place that holds it calls that function: the
//! type decoder and `hbs_engine`'s `Engine::new` the first (plan T-7), the registry's taking of
//! a pack place's type the second (S3-C decisions 4, item 3). Nothing reads a meaning from a
//! name: only the declared effect classes, pairs, groups and parameters count.

use hbs_schema::{EffectClass, Name};

use crate::model::{DeviceType, EffectDecl, SafeDecl, SafeState, Verb};

/// A safe state whose verb breaks the rule of safe verbs: on the role whose safe state sends
/// it, a safe verb acts `de_energize` and takes no parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeVerbFault {
    /// The safe position whose state sends the verb; `None` for the fixed safe state.
    pub position: Option<Name>,
    /// The verb the safe state sends.
    pub verb: Name,
    /// The class the verb has toward safe, when it is not `de_energize`.
    pub effect: Option<EffectClass>,
    /// Every parameter the verb declares, required or not, in declared order; empty when it
    /// declares none.
    pub params: Vec<Name>,
}

/// The safe states of `safe` whose verb breaks the rule of safe verbs, in declared order
/// (the fixed state, or the positions that send a verb, in file order): the class the verb
/// has toward safe (its fixed class, or `toward_safe` of a class by safe side, which is the
/// class on the role whose safe state sends it, `hbs_catalog.md` 16.2) is not `de_energize`,
/// or the verb declares a parameter. The engine sends a safe verb without arguments, to
/// release a holding and from the safe plan it stores, and fills in no declared default
/// (S2-C decisions 49, item 4).
///
/// `verbs` are the verbs the states are held against; a state whose verb is not among them is
/// not looked at (the decoder has its finding). A position that sends nothing and
/// `safe = "none"` send no verb and have no fault.
pub fn safe_verb_faults(safe: &SafeDecl, verbs: &[Verb]) -> Vec<SafeVerbFault> {
    let states: Vec<(Option<&Name>, &SafeState)> = match safe {
        SafeDecl::Fixed(state) => vec![(None, state)],
        SafeDecl::ByRole { positions, .. } => positions
            .iter()
            .filter_map(|position| {
                position
                    .reach
                    .as_ref()
                    .map(|state| (Some(&position.word), state))
            })
            .collect(),
        SafeDecl::None => Vec::new(),
    };
    states
        .into_iter()
        .filter_map(|(position, state)| {
            let verb = verbs.iter().find(|verb| verb.name == state.verb)?;
            let toward_safe = match verb.effect {
                EffectDecl::Always(effect) => effect,
                EffectDecl::BySafeSide { toward_safe, .. } => toward_safe,
            };
            let effect = (toward_safe != EffectClass::DeEnergize).then_some(toward_safe);
            let params: Vec<Name> = verb.params.iter().map(|param| param.name.clone()).collect();
            (effect.is_some() || !params.is_empty()).then(|| SafeVerbFault {
                position: position.cloned(),
                verb: verb.name.clone(),
                effect,
                params,
            })
        })
        .collect()
}

/// A verb of a type that breaks the rule of the release verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseFault {
    /// The verb that declares, or should declare, `released_by`.
    pub verb: Name,
    pub cause: ReleaseCause,
}

/// Why a verb breaks the rule of the release verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseCause {
    /// The verb is `energize` (on some role) and in no state pair, and declares no release
    /// verb: what it turns on would be released by nothing.
    Undeclared,
    /// The verb declares the release verb `release` and is not an `energize` verb outside
    /// every state pair: a verb of a pair is released by the role's safe verb (16.3), and a
    /// verb that is never `energize` turns nothing on.
    NotTaken { release: Name },
    /// The release verb `release` is not a verb of the type in the same group that is
    /// `de_energize` on every role and takes no parameter.
    Unfit { release: Name },
}

/// The verbs of `kind` that break the rule of the release verb, in the order of
/// [`DeviceType::verbs`]: an `energize` verb in no state pair declares, with `released_by`, a
/// verb of the same group (both base verbs, or both of one group) that is `de_energize` on
/// every role (a fixed class, or a class by safe side whose two sides are both `de_energize`)
/// and takes no parameter, and no other verb declares `released_by`. A verb is `energize` when
/// its fixed class is, or either side of its class by safe side is: on some role it turns
/// something on. The engine releases with that verb, without arguments, at the end of the
/// scope and of the run, and stores it in the safe plan (design 7).
pub fn release_faults(kind: &DeviceType) -> Vec<ReleaseFault> {
    kind.verbs
        .iter()
        .filter_map(|verb| {
            let unpaired_energize = energizes(verb.effect) && verb.pair.is_none();
            let cause = match (&verb.released_by, unpaired_energize) {
                (None, false) => return None,
                (None, true) => ReleaseCause::Undeclared,
                (Some(release), false) => ReleaseCause::NotTaken {
                    release: release.clone(),
                },
                (Some(release), true) => {
                    let fit = kind.verb(release).is_some_and(|released| {
                        released.group == verb.group
                            && de_energizes(released.effect)
                            && released.params.is_empty()
                    });
                    if fit {
                        return None;
                    }
                    ReleaseCause::Unfit {
                        release: release.clone(),
                    }
                }
            };
            Some(ReleaseFault {
                verb: verb.name.clone(),
                cause,
            })
        })
        .collect()
}

/// Whether the verb is `energize` on some role.
fn energizes(effect: EffectDecl) -> bool {
    match effect {
        EffectDecl::Always(effect) => effect == EffectClass::Energize,
        EffectDecl::BySafeSide {
            toward_safe,
            otherwise,
        } => toward_safe == EffectClass::Energize || otherwise == EffectClass::Energize,
    }
}

/// Whether the verb is `de_energize` on every role.
fn de_energizes(effect: EffectDecl) -> bool {
    match effect {
        EffectDecl::Always(effect) => effect == EffectClass::DeEnergize,
        EffectDecl::BySafeSide {
            toward_safe,
            otherwise,
        } => toward_safe == EffectClass::DeEnergize && otherwise == EffectClass::DeEnergize,
    }
}
