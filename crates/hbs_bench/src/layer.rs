//! A DUT profile that `extends` another: each file decoded as one layer, and the chain of
//! layers resolved into one profile (design 14: "적은 표는 통째로 바뀐다(합치지 않는다)",
//! `hbs_bench.md` 17).
//!
//! Resolving puts the layers over each other, the leaf on top, and then holds every value
//! against the other tables of the resolved profile: the rails a role feeds or switches, the
//! limits it binds, the roles that `safe_order`, `allow_unguarded` and `[identify]` name, and
//! the order of each rail and limit. A finding whose key the leaf writes goes on that key or
//! value; one that only the ancestors' keys cause goes on the leaf's `extends` value as
//! `extends-invalid`.

use std::cmp::Ordering;

use hbs_schema::{Decoded, Name, Quantity, Spanned, Tree, UnitTable};
use hbs_script::Operand;
use hbs_text::ByteRange;

use crate::dut_file::{
    DutFile, Item, LIMIT, LimitEntry, Part, RAIL, ROLE, RailEntry, RoleBody, RoleEntry,
    read_dut_file,
};
use crate::kind::BenchKind;
use crate::profile::{DutProfile, Inherited, Limit, Rail, Role, RoleLimit};
use crate::read::{Findings, element_of, place_of};

/// The limit kinds that `feeds` binds (`hbs_bench.md` 3): a role with `feeds` binds them
/// through its rail, never also through `limits`.
const FEEDS_KINDS: [&str; 2] = ["voltage", "current"];

/// One profile file as written: every key optional except `schema` and `name`, each checked
/// by itself. Only [`decode_dut_layer`] makes one, and only for a file without an error
/// finding; [`resolve_profile`] puts layers together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutLayer {
    name: Name,
    extends: Option<Spanned<Name>>,
    file: DutFile,
}

impl DutLayer {
    /// The profile's `name`.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The profile this layer extends, with the range of the value in its file.
    pub fn extends(&self) -> Option<&Spanned<Name>> {
        self.extends.as_ref()
    }

    /// The `procedures` this layer writes, with the range of the value in its file; `None`
    /// when it writes none. The procedure files of a chain merge by group name, the nearer
    /// layer's first (judgment D-22): a caller reads each layer's.
    pub fn procedures(&self) -> Option<&Spanned<String>> {
        self.file.items.iter().find_map(|item| match &item.part {
            Part::Procedures(Some(procedures)) => Some(procedures),
            _ => None,
        })
    }
}

/// Decodes one profile file of a chain as a layer: the keys of the file, each checked by
/// itself. The checks that hold a value against another table (`rail-unknown`,
/// `role-unknown`, `limit-unknown`, `limit-binding-conflict`), the order of rails and limits,
/// and the missing model wait for [`resolve_profile`], because an ancestor may hold the other
/// table. `expected_name` as for [`decode_dut_profile`](crate::decode_dut_profile).
pub fn decode_dut_layer(
    tree: &Tree,
    units: &UnitTable,
    expected_name: Option<&str>,
) -> Decoded<DutLayer> {
    let mut found = Findings::new();
    let file = read_dut_file(&mut found, tree, units, expected_name);
    let layer = match (&file.name, &file.extends) {
        (Some(name), None) => Some((name.clone(), None)),
        (Some(name), Some(extends)) => extends
            .value
            .clone()
            .map(|extends| (name.clone(), Some(extends))),
        (None, _) => None,
    };
    let layer = layer.map(|(name, extends)| DutLayer {
        name,
        extends,
        file,
    });
    found.finish(layer)
}

/// Resolves a chain of layers, the leaf (the file the user gave) first and each next one the
/// profile the one before it extends, into one profile with `inherited` filled
/// (`hbs_bench.md` 17). Its findings have ranges in the leaf's file.
///
/// The empty chain has no file: its answer is no value and one finding `chain-empty` at
/// `0..0`. A chain whose links do not hold (a layer's `extends` does not name the next layer,
/// or the last layer extends one more) is not the leaf's whole chain: its answer is no value
/// and one finding `extends-needs-chain` on the leaf's `extends` key (on the leaf's root
/// table when the leaf has none).
pub fn resolve_profile(leaf_first: &[DutLayer]) -> Decoded<DutProfile> {
    let mut found = Findings::new();
    let Some(leaf) = leaf_first.first() else {
        found.add(
            BenchKind::ChainEmpty,
            ByteRange { start: 0, end: 0 },
            "extends",
        );
        return found.finish(None);
    };
    if !links_hold(leaf_first) {
        let at = leaf
            .file
            .extends
            .as_ref()
            .map_or(leaf.file.root, |extends| extends.key);
        found.add(BenchKind::ExtendsNeedsChain, at, "extends");
        return found.finish(None);
    }
    let files: Vec<&DutFile> = leaf_first.iter().map(|layer| &layer.file).collect();
    let profile = resolve(&mut found, &files);
    found.finish(profile)
}

/// Every layer but the last extends the next one, by name, and the last extends none.
fn links_hold(leaf_first: &[DutLayer]) -> bool {
    let mut layers = leaf_first.iter().peekable();
    while let Some(layer) = layers.next() {
        let next = layers.peek().map(|next| &next.name);
        let extends = layer.extends.as_ref().map(|extends| &extends.value);
        if extends != next {
            return false;
        }
    }
    true
}

/// Puts the files of a chain over each other (the leaf first in `files`), holds the resolved
/// profile against itself, and gives it when every part of it was read. The findings of the
/// checks go into `found`.
pub(crate) fn resolve(found: &mut Findings, files: &[&DutFile]) -> Option<DutProfile> {
    let leaf = files.first()?;
    let chosen = chosen_items(files);
    check(found, files, &chosen);
    features_dropped(found, files, &chosen);
    if !chosen
        .iter()
        .any(|(_, item)| matches!(item.part, Part::Sim(_)))
    {
        found.add(BenchKind::SimModelMissing, leaf.root, "sim");
    }
    let mut inherited: Vec<&(usize, &Item)> = chosen.iter().filter(|(by, _)| *by > 0).collect();
    inherited.sort_by_key(|(by, item)| (*by, item.at));
    let inherited = inherited
        .into_iter()
        .map(|(by, item)| {
            Some(Inherited {
                path: item.part.path(),
                from: files[*by].name.clone()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let extends = match &leaf.extends {
        None => None,
        Some(extends) => Some(extends.value.clone()?),
    };
    let mut profile = DutProfile {
        name: leaf.name.clone()?,
        extends,
        sim: None,
        procedures: None,
        features: Vec::new(),
        safe_order: None,
        pause_limit: None,
        idle_limit: None,
        allow_unguarded: Vec::new(),
        command_sets: Vec::new(),
        identify: Vec::new(),
        rails: Vec::new(),
        limits: Vec::new(),
        roles: Vec::new(),
        images: Vec::new(),
        vars: Vec::new(),
        inherited,
    };
    for (_, item) in &chosen {
        fill(&mut profile, &item.part)?;
    }
    Some(profile)
}

/// The items of the resolved profile, each with the index of the file that wrote it: a root
/// key from the nearest file that writes it, a named entry likewise. Named entries keep the
/// order of the farthest file that writes them, and a nearer file's new entries follow in its
/// order (a replaced entry stays at its place).
fn chosen_items<'f>(files: &[&'f DutFile]) -> Vec<(usize, &'f Item)> {
    let mut chosen: Vec<(String, usize, &Item)> = Vec::new();
    for (index, file) in files.iter().enumerate().rev() {
        for item in &file.items {
            let path = item.part.path();
            match chosen.iter().position(|(earlier, _, _)| *earlier == path) {
                Some(at) => chosen[at] = (path, index, item),
                None => chosen.push((path, index, item)),
            }
        }
    }
    chosen
        .into_iter()
        .map(|(_, index, item)| (index, item))
        .collect()
}

/// Judgment D-27: `features` is replaced as a whole, so a layer that writes it may leave out
/// a feature the layer it replaces declares. The features lost that way are named in one hint
/// `features-dropped`: on the leaf's `features` value when the leaf wrote the features the
/// profile has, else on the leaf's `extends` value (an ancestor's key caused it).
fn features_dropped(found: &mut Findings, files: &[&DutFile], chosen: &[(usize, &Item)]) {
    let Some((by, range, kept)) = chosen.iter().find_map(|(by, item)| match &item.part {
        Part::Features(Some(features), range) => Some((*by, *range, features)),
        _ => None,
    }) else {
        return;
    };
    // The features the chosen layer replaces: those of the next farther layer that writes
    // `features`.
    let replaced = files.iter().skip(by + 1).find_map(|file| {
        file.items.iter().find_map(|item| match &item.part {
            Part::Features(Some(features), _) => Some((features, file.name.as_ref())),
            _ => None,
        })
    });
    let mut lost: Vec<(&Name, Option<&Name>)> = Vec::new();
    if let Some((features, from)) = replaced {
        for feature in features {
            if !kept.contains(feature) {
                lost.push((feature, from));
            }
        }
    }
    if lost.is_empty() {
        return;
    }
    let at = if by == 0 {
        range
    } else {
        let Some(leaf) = files.first() else {
            return;
        };
        leaf.extends.as_ref().map_or(leaf.root, |extends| {
            extends
                .value
                .as_ref()
                .map_or(extends.key, |value| value.range)
        })
    };
    let names: Vec<String> = lost
        .iter()
        .map(|(feature, from)| match from {
            Some(from) => format!("{} ({})", feature.as_str(), from.as_str()),
            None => feature.as_str().to_owned(),
        })
        .collect();
    let names = names.join(", ");
    found.add_words(
        BenchKind::FeaturesDropped,
        at,
        format!(
            "features: these inherited features are not in this profile's features: {names}. A layer's features replace the inherited ones."
        ),
        format!(
            "features: 물려받은 기능 가운데 이 프로필의 features에 없는 것: {names}. 층의 features는 물려받은 것을 통째로 바꾼다"
        ),
    );
}

/// Puts one item into the profile. `None` when the item has a finding.
fn fill(profile: &mut DutProfile, part: &Part) -> Option<()> {
    match part {
        Part::Sim(sim) => profile.sim = Some(sim.clone()?),
        Part::Procedures(procedures) => profile.procedures = Some(procedures.clone()?),
        Part::Features(features, _) => profile.features = features.clone()?,
        Part::SafeOrder(order) => {
            let names = order
                .as_ref()?
                .iter()
                .map(|name| name.as_ref().map(|name| name.value.clone()))
                .collect::<Option<Vec<_>>>()?;
            profile.safe_order = Some(names);
        }
        Part::PauseLimit(limit) => profile.pause_limit = Some(limit.clone()?),
        Part::IdleLimit(limit) => profile.idle_limit = Some(limit.clone()?),
        Part::AllowUnguarded(allowed) => {
            profile.allow_unguarded = allowed
                .as_ref()?
                .iter()
                .map(|allowed| allowed.as_ref().map(|allowed| allowed.value.clone()))
                .collect::<Option<Vec<_>>>()?;
        }
        Part::CommandSets(sets) => profile.command_sets = sets.clone()?,
        Part::Identify(checks) => {
            profile.identify = checks
                .as_ref()?
                .iter()
                .map(|check| check.as_ref().map(|check| check.value.clone()))
                .collect::<Option<Vec<_>>>()?;
        }
        Part::Images(images) => profile.images = images.clone()?,
        Part::Var(_, var) => profile.vars.push(var.clone()?),
        Part::Rail(rail) => profile.rails.push(rail_of(rail)?),
        Part::Limit(limit) => profile.limits.push(limit_of(limit)?),
        Part::Role(role) => profile.roles.push(role_of(role)?),
    }
    Some(())
}

fn rail_of(entry: &RailEntry) -> Option<Rail> {
    let [nominal, min, max, max_current] = entry.values.clone()?;
    Some(Rail {
        name: entry.name.clone()?,
        nominal,
        min,
        max,
        max_current,
    })
}

fn limit_of(entry: &LimitEntry) -> Option<Limit> {
    let (min, max) = entry.bounds.clone()?;
    Some(Limit {
        name: entry.name.clone()?,
        min,
        max,
    })
}

fn role_of(entry: &RoleEntry) -> Option<Role> {
    let body = entry.body.as_ref()?;
    let limits = match body.limits.optional()? {
        None => Vec::new(),
        Some(limits) => limits
            .iter()
            .map(|entry| {
                Some(RoleLimit {
                    kind: entry.kind.clone()?,
                    limit: entry.limit.as_ref()?.value.clone(),
                })
            })
            .collect::<Option<Vec<_>>>()?,
    };
    Some(Role {
        name: entry.name.clone()?,
        type_name: body.type_name.clone()?,
        needs: body.needs.clone()?,
        feeds: body.feeds.optional()?.map(|feeds| feeds.value.clone()),
        switches: body.switches.optional()?.map(|rail| rail.value.clone()),
        limits,
        safe: body.safe.optional()?.cloned(),
        flash_regions: body.flash_regions.clone()?,
        target: body.target.optional()?.cloned(),
        aliases: body.aliases.clone()?,
    })
}

/// The checks of the resolved profile against itself (`hbs_bench.md` 16 "결합", 17). A
/// finding whose item the leaf (file 0) wrote goes on its key or value; the findings that only
/// an ancestor's items cause become one `extends-invalid` on the leaf's `extends` value, which
/// names each of them in its message.
fn check(found: &mut Findings, files: &[&DutFile], chosen: &[(usize, &Item)]) {
    let names = Names::of(files, chosen);
    let mut faults = Faults {
        files,
        found,
        inherited: Vec::new(),
    };
    let mut aliases = Vec::new();
    for (by, item) in chosen {
        let by = *by;
        match &item.part {
            Part::SafeOrder(Some(order)) => {
                for (index, name) in order.iter().enumerate() {
                    if let Some(name) = name {
                        let place = element_of("safe_order", index);
                        names.role(&mut faults, by, name, &place);
                    }
                }
            }
            Part::AllowUnguarded(Some(allowed)) => {
                for (index, allowed) in allowed.iter().enumerate() {
                    if let Some(allowed) = allowed {
                        let role = Spanned {
                            value: allowed.value.role.clone(),
                            range: allowed.range,
                        };
                        let place = element_of("allow_unguarded", index);
                        names.role(&mut faults, by, &role, &place);
                    }
                }
            }
            Part::Identify(Some(checks)) => {
                for (index, check) in checks.iter().enumerate() {
                    if let Some(check) = check
                        && let Operand::Reading { role, .. } = &check.value.left
                    {
                        let role = Spanned {
                            value: role.value.clone(),
                            range: check.range,
                        };
                        let place = element_of("identify.check", index);
                        names.role(&mut faults, by, &role, &place);
                    }
                }
            }
            Part::Rail(rail) => {
                if let Some([nominal, min, max, _]) = &rail.values
                    && !(at_most(min, nominal) && at_most(nominal, max))
                {
                    let place = place_of("rail", &rail.key);
                    faults.add(by, BenchKind::RailOrder, rail.table, &place);
                }
            }
            Part::Limit(limit) => {
                if let Some((Some(min), max)) = &limit.bounds
                    && !at_most(min, max)
                {
                    let place = place_of("limit", &limit.key);
                    faults.add(by, BenchKind::LimitOrder, limit.table, &place);
                }
            }
            Part::Role(role) => {
                if let Some(body) = &role.body {
                    names.role_bindings(&mut faults, by, &role.key, body);
                    names.role_aliases(&mut faults, by, &role.key, body, &mut aliases);
                }
            }
            _ => {}
        }
    }
    faults.finish();
}

/// The names of the resolved profile that its values are held against: the keys of its
/// tables `rail`, `limit` and `role`, or `None` for a table whose keys are not known (a value
/// that is not a table has its own finding).
struct Names {
    rails: Option<Vec<String>>,
    limits: Option<Vec<String>>,
    roles: Option<Vec<String>>,
}

impl Names {
    fn of(files: &[&DutFile], chosen: &[(usize, &Item)]) -> Names {
        let keys = |table: usize, key: fn(&Part) -> Option<&String>| {
            files.iter().all(|file| file.tables_known[table]).then(|| {
                chosen
                    .iter()
                    .filter_map(|(_, item)| key(&item.part).cloned())
                    .collect()
            })
        };
        Names {
            rails: keys(RAIL, |part| match part {
                Part::Rail(rail) => Some(&rail.key),
                _ => None,
            }),
            limits: keys(LIMIT, |part| match part {
                Part::Limit(limit) => Some(&limit.key),
                _ => None,
            }),
            roles: keys(ROLE, |part| match part {
                Part::Role(role) => Some(&role.key),
                _ => None,
            }),
        }
    }

    /// Whether `name` is not a key of a table whose keys are known.
    fn misses(keys: &Option<Vec<String>>, name: &Name) -> bool {
        keys.as_ref()
            .is_some_and(|keys| !keys.iter().any(|key| key == name.as_str()))
    }

    /// A role name written at `name`: `role-unknown` when the profile has no such role.
    fn role(&self, faults: &mut Faults, by: usize, name: &Spanned<Name>, place: &str) {
        if Names::misses(&self.roles, &name.value) {
            faults.add(by, BenchKind::RoleUnknown, name.range, place);
        }
    }

    /// An alias names one role (ADR 0076): `member-duplicate` for one that is a role's name or
    /// an alias of a role before it (`taken`).
    fn role_aliases(
        &self,
        faults: &mut Faults,
        by: usize,
        key: &str,
        body: &RoleBody,
        taken: &mut Vec<String>,
    ) {
        for (index, alias) in body.aliases.iter().flatten().enumerate() {
            let known = self.roles.iter().flatten().any(|role| *role == alias.value);
            if known || taken.contains(&alias.value) {
                let at = element_of(&place_of(&place_of("role", key), "aliases"), index);
                faults.add(by, BenchKind::MemberDuplicate, alias.range, &at);
            } else {
                taken.push(alias.value.clone());
            }
        }
    }

    /// The rails a role feeds and switches, and the limits it binds.
    fn role_bindings(&self, faults: &mut Faults, by: usize, key: &str, body: &RoleBody) {
        let place = place_of("role", key);
        // `feeds` binds when it names a rail of the profile; a `feeds` with a finding binds
        // nothing, and nothing is held against it.
        let mut feeds_binds = false;
        if let Some(feeds) = body.feeds.read() {
            if Names::misses(&self.rails, &feeds.value) {
                let at = place_of(&place, "feeds");
                faults.add(by, BenchKind::RailUnknown, feeds.range, &at);
            } else {
                feeds_binds = true;
            }
        }
        if let Some(switches) = body.switches.read()
            && Names::misses(&self.rails, &switches.value)
        {
            let at = place_of(&place, "switches");
            faults.add(by, BenchKind::RailUnknown, switches.range, &at);
        }
        let limits = place_of(&place, "limits");
        for entry in body.limits.read().into_iter().flatten() {
            let Some(limit) = &entry.limit else {
                continue;
            };
            let at = place_of(&limits, entry.kind.as_ref().map_or("?", Name::as_str));
            if Names::misses(&self.limits, &limit.value) {
                faults.add(by, BenchKind::LimitUnknown, limit.range, &at);
            } else if feeds_binds
                && entry
                    .kind
                    .as_ref()
                    .is_some_and(|kind| FEEDS_KINDS.contains(&kind.as_str()))
            {
                // Bound twice is refused, never given a precedence (FB-8).
                faults.add(by, BenchKind::LimitBindingConflict, limit.range, &at);
            }
        }
    }
}

/// The findings of the checks: on the leaf's own keys, or collected for the leaf's `extends`.
struct Faults<'a, 'f> {
    files: &'a [&'a DutFile],
    found: &'f mut Findings,
    /// `<place> (<ancestor>: <kind>)` for each finding an ancestor's item causes.
    inherited: Vec<String>,
}

impl Faults<'_, '_> {
    fn add(&mut self, by: usize, kind: BenchKind, range: ByteRange, place: &str) {
        if by == 0 {
            self.found.add(kind, range, place);
        } else {
            let ancestor = self.files[by]
                .name
                .as_ref()
                .map_or("?", |name| name.as_str());
            self.inherited
                .push(format!("{place} ({ancestor}: {})", kind.as_str()));
        }
    }

    /// One `extends-invalid` on the leaf's `extends` value when an ancestor's item caused a
    /// finding. A resolved chain of more than one file has a leaf whose `extends` was read.
    fn finish(self) {
        if self.inherited.is_empty() {
            return;
        }
        let extends = self.files[0]
            .extends
            .as_ref()
            .and_then(|extends| extends.value.as_ref());
        let range = extends.map_or(self.files[0].root, |extends| extends.range);
        let place = format!("extends: {}", self.inherited.join(", "));
        self.found.add(BenchKind::ExtendsInvalid, range, &place);
    }
}

/// `low <= high` as quantities. Two quantities whose order cannot be computed exactly are
/// not in order: the order is not shown.
fn at_most(low: &Quantity, high: &Quantity) -> bool {
    matches!(low.compare(high), Ok(Ordering::Less | Ordering::Equal))
}
