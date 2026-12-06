//! `Registry::build` (`hbs_catalog.md` 23.4): the registry of what the loader found. The
//! packs are grouped by id and selected, the unit declarations of the selected packs are
//! merged into one table, the type files are decoded with that table, and the commands are
//! made. Nothing fails: every problem is content of the registry, and nothing wins silently.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use hbs_schema::{Decimal, Severity, TreeKind, TreeTable, TypeId, TypeName, UnitDecl, UnitTable};
use hbs_script::{Node, NodeKind, parse};
use hbs_text::{TextDocument, TextError};

use crate::command::{
    CommandDef, CommandId, CommandOrigin, Effects, MAX_CALL_DEPTH, member_commands,
};
use crate::decode::decode_type_of_pack;
use crate::group::{Callee, DefineError, Defined, define, derive, line_number};
use crate::model::DeviceType;
use crate::pack::{PackEntry, PackPlace};
use crate::parts::{PackPart, PartProblem, PinFit, PlaceProblem, RegistryParts};
use crate::registry::{Content, Registry, RegistryProblem};
use crate::rules::release_faults;

/// A pack that has an entry in the registry: its entry and the part whose files it gives.
struct Chosen<'p> {
    entry: PackEntry,
    part: &'p PackPart,
}

/// The registry content of what the loader found.
pub(crate) fn build(
    parts: RegistryParts,
    product_units: &UnitTable,
) -> (Content, crate::CsvCommands) {
    let RegistryParts {
        packs,
        type_pins,
        vendor: _,
        unmatched_pins,
        not_read,
        problems: place_problems,
    } = parts;
    // The pins whose fit the loader could not judge (`PlaceProblem::PinFitUnknown`): step 2
    // selects no part of their ids. The problems themselves are shown as the place's.
    let fit_unknown: BTreeSet<TypeName> = place_problems
        .iter()
        .filter_map(|problem| match problem {
            PlaceProblem::PinFitUnknown { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    let mut problems: Vec<RegistryProblem> = not_read
        .into_iter()
        .map(|place| RegistryProblem::PlaceNotRead { place })
        .collect();
    problems.extend(place_problems.into_iter().map(RegistryProblem::Place));

    // 1. A part without a manifest has no id: its problems, in the loader's order.
    for part in packs.iter().filter(|part| part.manifest.is_none()) {
        problems.extend(part_problems(part));
    }

    // 2 to 4. By id, in byte order; an id that only a pin names takes its place too.
    let ids: BTreeSet<&TypeName> = packs
        .iter()
        .filter_map(|part| part.manifest.as_ref().map(|manifest| &manifest.id))
        .chain(unmatched_pins.iter().map(|(id, _)| id))
        .collect();
    let mut chosen: Vec<Chosen<'_>> = Vec::new();
    for id in ids {
        let mut parts: Vec<&PackPart> = packs
            .iter()
            .filter(|part| {
                part.manifest
                    .as_ref()
                    .is_some_and(|manifest| manifest.id == *id)
            })
            .collect();
        parts.sort_by_key(|part| part.place);
        let unknown = fit_unknown.contains(id);
        chosen.extend(choose(id, &parts, &unmatched_pins, unknown, &mut problems));
    }
    chosen.sort_by(|left, right| {
        left.entry
            .id
            .cmp(&right.entry.id)
            .then_with(|| version_order(&left.entry.version, &right.entry.version))
            .then_with(|| left.entry.places.cmp(&right.entry.places))
    });

    // 5. The unit declarations of the selected packs, all in one call.
    let declared: Vec<(&TypeName, Vec<UnitDecl>)> = chosen
        .iter()
        .filter(|pack| pack.entry.selected)
        .map(|pack| {
            let declarations = pack
                .part
                .types
                .iter()
                .flat_map(|file| unit_declarations(&file.tree.root))
                .collect();
            (&pack.entry.id, declarations)
        })
        .collect();
    let given: Vec<(&TypeName, &[UnitDecl])> = declared
        .iter()
        .map(|(id, declarations)| (*id, declarations.as_slice()))
        .collect();
    let (units, unit_problems) = product_units.with_units(&given);
    problems.extend(unit_problems.into_iter().map(RegistryProblem::Unit));
    // The same declarations, each with its pack, in the order given: `Registry::pack_units`
    // (`hbs_catalog.md` 23.13), the taken and the refused alike.
    let pack_units: Vec<(TypeName, UnitDecl)> = declared
        .iter()
        .flat_map(|(id, declarations)| {
            declarations
                .iter()
                .map(|declaration| ((*id).clone(), declaration.clone()))
        })
        .collect();

    // 6. The type files of the selected packs. A unit one type file of a pack declares is
    // the pack's in its every type file (judgment D-24).
    let mut decoded: Vec<(DeviceType, TypeName)> = Vec::new();
    for pack in chosen.iter().filter(|pack| pack.entry.selected) {
        let pack_units: Vec<String> = pack
            .part
            .types
            .iter()
            .flat_map(|file| unit_declarations(&file.tree.root))
            .map(|declaration| declaration.symbol)
            .collect();
        for file in &pack.part.types {
            let result = decode_type_of_pack(&file.tree, &units, Some(&pack_units), &problems);
            let Some(kind) = result.value else {
                problems.push(RegistryProblem::Pack {
                    place: pack.part.place,
                    folder: pack.part.folder.clone(),
                    problem: PartProblem::Findings {
                        file: file.file.clone(),
                        diagnostics: result.diagnostics,
                        text: file.text.clone(),
                    },
                });
                continue;
            };
            // GEN-R-15: a type id is of its pack's name space as every other id of the pack
            // is (`hbs_bench.md` 24); the one exception is the pack whose id is exactly `std`.
            if let Some(diagnostic) = outside_name_space(&pack.entry.id, &kind.id, file) {
                problems.push(RegistryProblem::Pack {
                    place: pack.part.place,
                    folder: pack.part.folder.clone(),
                    problem: PartProblem::Findings {
                        file: file.file.clone(),
                        diagnostics: vec![diagnostic],
                        text: file.text.clone(),
                    },
                });
                continue;
            }
            if kind.twin.is_none() && !pack.entry.places.contains(&PackPlace::Product) {
                problems.push(RegistryProblem::TwinNoneOutsideProduct {
                    id: kind.id.clone(),
                    pack: pack.entry.id.clone(),
                    file: file.file.clone(),
                });
                continue;
            }
            // The rule of the release verb (`hbs_catalog.md` 26.2), held where a pack place's
            // type is taken, not by the decoder (S3-C decisions 4, item 3).
            let faults = release_faults(&kind);
            if !faults.is_empty() {
                problems.extend(
                    faults
                        .into_iter()
                        .map(|fault| RegistryProblem::ReleaseUnfit {
                            id: kind.id.clone(),
                            pack: pack.entry.id.clone(),
                            file: file.file.clone(),
                            fault,
                        }),
                );
                continue;
            }
            decoded.push((kind, pack.entry.id.clone()));
        }
    }
    let twice = repeated(decoded.iter().map(|(kind, pack)| (&kind.id, pack)));
    for (id, packs) in &twice {
        problems.push(RegistryProblem::DuplicateType {
            id: (*id).clone(),
            packs: packs.clone(),
        });
    }
    let doubled: Vec<TypeId> = twice.into_iter().map(|(id, _)| id.clone()).collect();
    decoded.retain(|(kind, _)| !doubled.contains(&kind.id));
    decoded.sort_by(|left, right| left.0.id.cmp(&right.0.id));
    for pack in &mut chosen {
        pack.entry.types = decoded
            .iter()
            .filter(|(_, from)| *from == pack.entry.id)
            .map(|(kind, _)| kind.id.clone())
            .collect();
    }
    let types: Vec<DeviceType> = decoded.iter().map(|(kind, _)| kind.clone()).collect();
    let packs_of_types: Vec<(TypeId, TypeName)> = decoded
        .into_iter()
        .map(|(kind, pack)| (kind.id, pack))
        .collect();

    // 7. The commands: the member commands of the types, and the groups of the selected packs.
    let base = Registry::made(Content {
        pins: type_pins.clone(),
        ..Content::plain(types.clone(), units.clone())
    });
    let mut groups: Vec<(Defined, TypeName)> = Vec::new();
    for pack in chosen.iter().filter(|pack| pack.entry.selected) {
        for file in &pack.part.groups {
            if let Some(defined) = pack_group(pack, file, &base, &mut problems) {
                groups.push((defined, pack.entry.id.clone()));
            }
        }
    }
    let mut code = Vec::new();
    for pack in chosen.iter().filter(|p| p.entry.selected) {
        if let Some(manifest) = &pack.part.manifest {
            for decl in &manifest.code_commands {
                match decl.bind(&pack.entry.id, &units) {
                    Ok(def) => code.push((def, pack.entry.id.clone())),
                    Err(diagnostic) => problems.push(RegistryProblem::Pack {
                        place: pack.part.place,
                        folder: pack.part.folder.clone(),
                        problem: PartProblem::Manifest {
                            diagnostics: vec![*diagnostic],
                            text: decl.source.to_string(),
                        },
                    }),
                }
            }
        }
    }
    let member_ids: Vec<(CommandId, TypeName)> = types
        .iter()
        .zip(&packs_of_types)
        .flat_map(|(kind, (_, pack))| {
            member_commands(kind)
                .into_iter()
                .map(move |command| (command.id, pack.clone()))
        })
        .collect();
    let all: Vec<(&CommandId, TypeName)> = member_ids
        .iter()
        .map(|(id, pack)| (id, pack.clone()))
        .chain(code.iter().map(|(def, pack)| (&def.id, pack.clone())))
        .chain(
            groups
                .iter()
                .map(|(defined, pack)| (&defined.def.id, pack.clone())),
        )
        .collect();
    let twice = repeated(all.iter().map(|(id, pack)| (*id, pack)));
    let dropped: Vec<CommandId> = twice.iter().map(|(id, _)| (*id).clone()).collect();
    for (id, packs) in twice {
        problems.push(RegistryProblem::DuplicateCommand {
            id: id.clone(),
            packs,
        });
    }
    let mut defined: Vec<Defined> = groups
        .into_iter()
        .map(|(defined, _)| defined)
        .filter(|defined| !dropped.contains(&defined.def.id))
        .collect();
    let names: Vec<CommandId> = defined.iter().map(|group| group.def.id.clone()).collect();
    let derivation = derive(&mut defined, &|name| {
        let in_groups: Vec<usize> = names
            .iter()
            .enumerate()
            .filter(|(_, id)| id.name == *name)
            .map(|(index, _)| index)
            .collect();
        let members: Vec<&CommandDef> = base
            .named(name)
            .into_iter()
            .chain(
                code.iter()
                    .filter(|(def, _)| def.id.name == *name)
                    .map(|(def, _)| def),
            )
            .filter(|command| !dropped.contains(&command.id))
            .collect();
        match (members.as_slice(), in_groups.as_slice()) {
            ([command], []) => Callee::Known(match &command.effects {
                Effects::Declared(classes) | Effects::Derived(classes) => Some(classes.clone()),
                Effects::NotDerivable { .. } => None,
            }),
            ([], [index]) => Callee::Group(*index),
            _ => Callee::Unresolved,
        }
    });
    problems.extend(
        derivation
            .recursions
            .into_iter()
            .map(|ids| RegistryProblem::GroupRecursion { ids }),
    );
    problems.extend(
        derivation
            .too_deep
            .into_iter()
            .map(|id| RegistryProblem::CallTooDeep {
                id,
                limit: MAX_CALL_DEPTH,
            }),
    );

    // 8. The type pins.
    for (name, major) in &type_pins {
        let id = TypeId {
            name: name.clone(),
            major: *major,
        };
        if !types.iter().any(|kind| kind.id == id) {
            problems.push(RegistryProblem::TypePinUnsatisfied {
                name: name.clone(),
                major: *major,
            });
        }
    }

    // 9. The CSV maps of the selected packs: an entry may name a type of any selected pack
    // (ADR 0066), so the types it may name are the registry's.
    let provided: BTreeSet<TypeId> = types.iter().map(|kind| kind.id.clone()).collect();
    let maps = crate::CsvCommands::from_maps(
        chosen
            .iter()
            .filter(|p| p.entry.selected)
            .map(|p| (p.part, &p.entry)),
        &provided,
        &mut problems,
    );
    (
        Content {
            types,
            units,
            pack_units,
            packs: chosen.into_iter().map(|pack| pack.entry).collect(),
            pins: type_pins,
            groups: defined
                .into_iter()
                .map(|defined| defined.def)
                .chain(
                    code.into_iter()
                        .filter(|(def, _)| !dropped.contains(&def.id))
                        .map(|(def, _)| def),
                )
                .collect(),
            problems,
            dropped,
        },
        maps,
    )
}

/// The packs of one id (2 to 4): one pack for parts of equal digests, else a conflict and no
/// selection; parts without a digest have no entry; a pin the version
/// does not fit leaves the pack unselected. In the user place the pin chooses the version
/// (stage 3, `hbs_catalog.md` 23.4 step 2): only a user part the pin fits is considered with
/// the parts of the other places, the other versions are unselected entries, and a pin two
/// user versions fit selects no part of the id. A pin whose fit is not known (`fit_unknown`:
/// the loader's `PlaceProblem::PinFitUnknown` names the id) selects no part of the id either,
/// and the id has no other pin problem: that place problem says it. The problems of the id come
/// in the order of `hbs_catalog.md` 23.4.
fn choose<'p>(
    id: &TypeName,
    parts: &[&'p PackPart],
    unmatched_pins: &[(TypeName, String)],
    fit_unknown: bool,
    problems: &mut Vec<RegistryProblem>,
) -> Vec<Chosen<'p>> {
    let user_fits = |part: &PackPart| part.place == PackPlace::User && part.pin == PinFit::Fits;
    let fitting: Vec<&PackPart> = parts
        .iter()
        .copied()
        .filter(|part| user_fits(part))
        .collect();
    let ambiguous = fitting.len() > 1;
    let blocked = ambiguous || fit_unknown;
    let (considered, left): (Vec<&'p PackPart>, Vec<&'p PackPart>) = parts
        .iter()
        .copied()
        .partition(|part| !blocked && (part.place != PackPlace::User || part.pin == PinFit::Fits));
    let one_bytes = considered
        .windows(2)
        .all(|pair| pair[0].digest.is_some() && pair[0].digest == pair[1].digest);
    let conflict = considered.len() > 1 && !one_bytes;
    if conflict {
        problems.push(RegistryProblem::PackConflict {
            id: id.clone(),
            places: considered.iter().map(|part| part.place).collect(),
        });
    }
    let mut chosen = Vec::new();
    if conflict {
        for part in &considered {
            if let Some(entry) = entry_of(&[part], false) {
                chosen.push(Chosen { entry, part });
            }
        }
    } else if let Some(first) = considered.first()
        && let Some(mut entry) = entry_of(&considered, true)
    {
        if let PinFit::Unfit { wanted } = &first.pin {
            entry.selected = false;
            problems.push(RegistryProblem::PackPinUnsatisfied {
                id: id.clone(),
                wanted: wanted.clone(),
            });
        }
        chosen.push(Chosen { entry, part: first });
    }
    // A pin whose fit is not known has no pin problem here: the place problem `PinFitUnknown`
    // says it once.
    if ambiguous && !fit_unknown {
        problems.push(RegistryProblem::PackPinAmbiguous {
            id: id.clone(),
            versions: fitting
                .iter()
                .filter_map(|part| part.manifest.as_ref())
                .map(|manifest| manifest.version.clone())
                .collect(),
        });
    } else if !blocked
        && considered.is_empty()
        && let Some(PinFit::Unfit { wanted }) = left.first().map(|part| &part.pin)
    {
        problems.push(RegistryProblem::PackPinUnsatisfied {
            id: id.clone(),
            wanted: wanted.clone(),
        });
    }
    for part in left {
        if let Some(entry) = entry_of(&[part], false) {
            chosen.push(Chosen { entry, part });
        }
    }
    for (pinned, wanted) in unmatched_pins {
        // A pin whose fit is not known says so once (`PinFitUnknown`), not also that no pack
        // fits it: that is not known.
        if pinned == id && !fit_unknown {
            problems.push(RegistryProblem::PackPinUnsatisfied {
                id: id.clone(),
                wanted: wanted.clone(),
            });
        }
    }
    for part in parts {
        problems.extend(part_problems(part));
    }
    chosen
}

/// The entry of a pack of these parts (one bytes, place order): the places of all, the rest
/// of the first. `None` for a part without a digest.
fn entry_of(parts: &[&PackPart], selected: bool) -> Option<PackEntry> {
    let first = parts.first()?;
    let manifest = first.manifest.as_ref()?;
    let digest = first.digest.clone()?;
    Some(PackEntry {
        id: manifest.id.clone(),
        version: manifest.version.clone(),
        places: parts.iter().map(|part| part.place).collect(),
        state: first.state,
        digest,
        license: manifest.license.clone(),
        selected,
        drivers: manifest.drivers.clone(),
        types: Vec::new(),
    })
}

/// The problems of a part, as registry problems.
fn part_problems(part: &PackPart) -> impl Iterator<Item = RegistryProblem> + '_ {
    part.problems.iter().map(|problem| RegistryProblem::Pack {
        place: part.place,
        folder: part.folder.clone(),
        problem: problem.clone(),
    })
}

/// The order of two versions: by number when both are `major.minor.patch`, else by bytes.
fn version_order(left: &str, right: &str) -> Ordering {
    let parse = |text: &str| -> Option<Vec<u64>> {
        text.split('.').map(|part| part.parse().ok()).collect()
    };
    match (parse(left), parse(right)) {
        (Some(left), Some(right)) => left.cmp(&right),
        _ => left.cmp(right),
    }
}

/// The declarations of a type file's `[unit.<symbol>]` that have the form of a declaration:
/// two keys `dimension` and `factor`, both strings, the factor a decimal (`hbs_catalog.md`
/// 23.4, step 5). A declaration of another form is a finding of the decoder and is not given.
/// The finding `type-id-invalid` on the `type` value of a type file whose id is not of its
/// pack's name space: the id's name starts with the first segment of the pack id and a dot
/// (`lab` gives `lab.dmm`), unless the pack's id is exactly `std` (GEN-R-15). `None` for an id
/// inside it.
fn outside_name_space(
    pack: &TypeName,
    id: &TypeId,
    file: &crate::parts::TypeFilePart,
) -> Option<hbs_schema::Diagnostic> {
    if pack.as_str() == "std" {
        return None;
    }
    let space = pack.as_str().split('.').next().unwrap_or(pack.as_str());
    let inside = id
        .name
        .as_str()
        .strip_prefix(space)
        .is_some_and(|rest| rest.starts_with('.'));
    if inside {
        return None;
    }
    let range = file
        .tree
        .root
        .get("type")
        .map_or(hbs_text::ByteRange { start: 0, end: 0 }, |entry| {
            entry.value.range
        });
    let mut found = crate::findings::Findings::default();
    found.report(
        crate::kind::CatalogKind::TypeIdInvalid,
        range,
        crate::findings::wording!(
            "Type {} is outside the name space of pack {}: its id must start with {}.",
            "`{}` 타입이 팩 `{}`의 이름공간 밖이다: id는 `{}.` 꼴로 시작해야 한다",
            id.name.as_str(),
            pack.as_str(),
            space
        ),
    );
    found.into_diagnostics().into_iter().next()
}

pub(crate) fn unit_declarations(root: &TreeTable) -> Vec<UnitDecl> {
    let Some(TreeKind::Table(units)) = root.get("unit").map(|entry| &entry.value.kind) else {
        return Vec::new();
    };
    units
        .entries
        .iter()
        .filter_map(|entry| {
            let TreeKind::Table(table) = &entry.value.kind else {
                return None;
            };
            if table.entries.len() != 2 {
                return None;
            }
            let text = |key: &str| match table.get(key).map(|entry| &entry.value.kind) {
                Some(TreeKind::Text(text)) => Some(text.as_str()),
                _ => None,
            };
            Some(UnitDecl {
                symbol: entry.key.clone(),
                dimension: text("dimension")?.to_owned(),
                factor: Decimal::parse(text("factor")?).ok()?,
            })
        })
        .collect()
}

/// Each key that two or more entries have, with the packs of those entries in order, each
/// once; the keys in the order of their first entry.
fn repeated<'k, K: PartialEq + 'k>(
    entries: impl Iterator<Item = (&'k K, &'k TypeName)>,
) -> Vec<(&'k K, Vec<TypeName>)> {
    let entries: Vec<(&K, &TypeName)> = entries.collect();
    let mut twice: Vec<(&K, Vec<TypeName>)> = Vec::new();
    for (index, (key, _)) in entries.iter().enumerate() {
        let count = entries.iter().filter(|(other, _)| other == key).count();
        if count < 2 || entries[..index].iter().any(|(other, _)| other == key) {
            continue;
        }
        let mut packs: Vec<TypeName> = Vec::new();
        for (other, pack) in &entries {
            if other == key && !packs.contains(pack) {
                packs.push((*pack).clone());
            }
        }
        twice.push((*key, packs));
    }
    twice
}

/// The group a pack's `[[command]]` names (step 7): its file is read with the script grammar;
/// its findings are one problem, and with an error in them no command is made. The `group`
/// line whose name is the last segment of the id must be there exactly once.
fn pack_group(
    pack: &Chosen<'_>,
    file: &crate::parts::GroupFilePart,
    registry: &Registry,
    problems: &mut Vec<RegistryProblem>,
) -> Option<Defined> {
    // The part's text is a `String`, so it is UTF-8 and a document; were it not, the file is
    // said not to be text.
    let document = match TextDocument::parse(file.text.as_bytes()) {
        Ok(document) => document,
        Err(TextError::InvalidUtf8 { valid_up_to, .. }) => {
            problems.push(RegistryProblem::Pack {
                place: pack.part.place,
                folder: pack.part.folder.clone(),
                problem: PartProblem::NotText {
                    file: file.file.clone(),
                    valid_up_to,
                    bytes: file.text.as_bytes().to_vec(),
                },
            });
            return None;
        }
    };
    let script = parse(&document);
    let mut diagnostics = script.diagnostics.clone();
    let has_error = diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error);
    // The nodes are the parse of this document, so every line is one of its lines.
    let number = |node: &Node| line_number(&document, node).unwrap_or(0);
    let mut defined = None;
    let mut not_once = None;
    if !has_error {
        let last = file.id.name.as_str().rsplit('.').next().unwrap_or_default();
        let named: Vec<&Node> = script
            .nodes
            .iter()
            .filter(
                |node| matches!(&node.kind, NodeKind::Group(name) if name.value.as_str() == last),
            )
            .collect();
        match named.as_slice() {
            [group] => {
                match define(
                    file.id.clone(),
                    group,
                    CommandOrigin::Pack(pack.entry.id.clone()),
                    registry,
                    &number,
                ) {
                    Ok(group) => defined = Some(group),
                    Err(DefineError::Value { range, fail, .. }) => {
                        diagnostics.push(DefineError::diagnostic(range, fail));
                    }
                    Err(DefineError::NotAGroup) => {}
                }
            }
            lines => {
                let mut lines: Vec<u32> = lines.iter().map(|node| number(node)).collect();
                lines.sort_unstable();
                not_once = Some(lines);
            }
        }
    }
    if !diagnostics.is_empty() {
        problems.push(RegistryProblem::Pack {
            place: pack.part.place,
            folder: pack.part.folder.clone(),
            problem: PartProblem::Findings {
                file: file.file.clone(),
                diagnostics,
                text: file.text.clone(),
            },
        });
    }
    if let Some(lines) = not_once {
        problems.push(RegistryProblem::GroupNotDefinedOnce {
            id: file.id.clone(),
            pack: pack.entry.id.clone(),
            file: file.file.clone(),
            lines,
        });
    }
    defined
}
