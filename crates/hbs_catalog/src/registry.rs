//! The registry: an immutable set of types with the unit table they were read with, the packs
//! they came from, the commands they make and the problems found on the way (contracts 17 and
//! 26).

use std::collections::BTreeSet;

use hbs_schema::{Dimension, TypeId, TypeName, Unit, UnitProblem, UnitTable};

use crate::command::{CommandDef, CommandId, CommandKind, CommandLookup, member_commands};
use crate::model::DeviceType;
use crate::pack::{PackEntry, PackPlace};
use crate::parts::{PartProblem, PlaceProblem, RegistryParts};
use crate::search::{self, Hit};

/// An immutable set of types and the unit table, with the packs, the type pins, the commands
/// and the problems. At most one type per [`TypeId`]. Nothing changes it after it is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry {
    /// In the order given to [`Registry::new`]; by type id from [`Registry::build`].
    types: Vec<DeviceType>,
    units: UnitTable,
    /// By id, then version.
    packs: Vec<PackEntry>,
    /// `[type]` pins of the project file, in file order.
    pins: Vec<(TypeName, u32)>,
    /// The member commands of every type and the group commands, in id order.
    commands: Vec<CommandDef>,
    problems: Vec<RegistryProblem>,
}

/// Why a set of types is not a registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Two types have this id. They are refused, not merged.
    DuplicateType(TypeId),
}

/// The answer to a lookup by bare type name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeLookup<'a> {
    /// Exactly one type has the name.
    Found(&'a DeviceType),
    /// No type has the name.
    Missing,
    /// Two or more majors have the name: their ids, majors ascending. Never the first match.
    Ambiguous(Vec<TypeId>),
}

/// What [`Registry::build`] found wrong. Problems are content of the registry; nothing is
/// skipped silently and nothing wins silently (`hbs_catalog.md` 23.4).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryProblem {
    /// A place that was not read in this stage (the user place, plan OD-62 (a)).
    PlaceNotRead { place: PackPlace },
    /// A problem of a place, as the loader found it.
    Place(PlaceProblem),
    /// A problem of one pack folder.
    Pack {
        place: PackPlace,
        folder: String,
        problem: PartProblem,
    },
    /// The part declares `run` somewhere: it contributes nothing in stage 2 and is not in
    /// [`Registry::packs`] (plan OD-4 (b)). One per part.
    PackHasCode { id: TypeName, place: PackPlace },
    /// One id in two places with different bytes, or with bytes that could not all be read,
    /// whether or not a part declares code. Neither is selected.
    PackConflict {
        id: TypeName,
        places: Vec<PackPlace>,
    },
    /// A `[pack]` pin that the found version of the id does not fit, or that names no found
    /// pack.
    PackPinUnsatisfied { id: TypeName, wanted: String },
    /// A `[type]` pin whose major no selected pack declares.
    TypePinUnsatisfied { name: TypeName, major: u32 },
    /// A unit declaration of a selected pack that is not in the table.
    Unit(UnitProblem),
    /// A type with `twin = "none"` in a pack that is not in the product place: only a product
    /// pack may declare a type without a twin (annex B D-3.2, `hbs_catalog.md` 16.11). The type
    /// is not in the registry.
    TwinNoneOutsideProduct {
        id: TypeId,
        pack: TypeName,
        file: String,
    },
    /// Two selected packs declare this type id. Neither type is in the registry.
    DuplicateType { id: TypeId, packs: Vec<TypeName> },
    /// The command file of a pack group holds no `group` line, or two or more, named by the
    /// last segment of the id: `lines` are their line numbers (1-based, ascending), empty for
    /// none. No command is made of the file.
    GroupNotDefinedOnce {
        id: CommandId,
        pack: TypeName,
        file: String,
        lines: Vec<u32>,
    },
    /// Two selected packs declare this command id. Neither command is in the registry.
    DuplicateCommand { id: CommandId, packs: Vec<TypeName> },
    /// Groups that call each other, in call order, the first one again at the end.
    GroupRecursion { ids: Vec<CommandId> },
    /// Group calls nest deeper than [`MAX_CALL_DEPTH`](crate::MAX_CALL_DEPTH) from this
    /// group.
    CallTooDeep { id: CommandId, limit: usize },
}

impl Registry {
    /// A registry of these types, in this order, with this unit table: no pack, no pin, no
    /// problem, and the member commands of the types. Looked at from the front, the first type
    /// whose id an earlier type has is `Err(RegistryError::DuplicateType(id))`: neither is
    /// chosen and nothing is merged. The types are not checked again; they come from
    /// [`decode_type`](crate::decode_type).
    pub fn new(types: Vec<DeviceType>, units: UnitTable) -> Result<Registry, RegistryError> {
        let mut ids = BTreeSet::new();
        for kind in &types {
            if !ids.insert(&kind.id) {
                return Err(RegistryError::DuplicateType(kind.id.clone()));
            }
        }
        Ok(Registry::made(Content::plain(types, units)))
    }

    /// The registry of what the loader found (`hbs_catalog.md` 23.4): selects the packs,
    /// merges the unit declarations of every selected pack into one table, decodes the type
    /// files with that table, and makes the commands. It never fails: problems are content.
    pub fn build(parts: RegistryParts, product_units: UnitTable) -> Registry {
        Registry::made(crate::build::build(parts, &product_units))
    }

    /// The registry of these parts as they are, without the check of [`Registry::new`], for
    /// the hand-made registries of the fixtures. Every fixture registry is one that `new`
    /// accepts.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble(types: Vec<DeviceType>, units: UnitTable) -> Registry {
        Registry::made(Content::plain(types, units))
    }

    /// The registry of these parts as they are, for the hand-made registries of contract 26:
    /// the commands are the member commands of the types and the given group commands, in id
    /// order.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble_with(content: Content) -> Registry {
        Registry::made(content)
    }

    pub(crate) fn made(content: Content) -> Registry {
        let Content {
            types,
            units,
            packs,
            pins,
            groups,
            problems,
            dropped,
        } = content;
        let mut commands: Vec<CommandDef> = types
            .iter()
            .flat_map(member_commands)
            .filter(|command| !dropped.contains(&command.id))
            .collect();
        commands.extend(groups);
        commands.sort_by(|left, right| left.id.cmp(&right.id));
        Registry {
            types,
            units,
            packs,
            pins,
            commands,
            problems,
        }
    }

    /// The types, in the order given to [`Registry::new`]; by type id from `build`.
    pub fn types(&self) -> &[DeviceType] {
        &self.types
    }

    /// The unit table the types were read with.
    pub fn units(&self) -> &UnitTable {
        &self.units
    }

    /// The packs, by id and then version. Empty for a registry from [`Registry::new`].
    pub fn packs(&self) -> &[PackEntry] {
        &self.packs
    }

    /// The `[type]` pins, in the project file's order.
    pub fn pins(&self) -> &[(TypeName, u32)] {
        &self.pins
    }

    /// Every problem, in the order of `hbs_catalog.md` 23.4.
    pub fn problems(&self) -> &[RegistryProblem] {
        &self.problems
    }

    /// The type with this bare name. A pinned name answers its pinned major only: `Found`
    /// when a type has that id, else `Missing`. An unpinned name: `Found` when exactly one
    /// major has it, `Missing` when none has, `Ambiguous` with every such id when two or more
    /// have.
    pub fn lookup(&self, name: &TypeName) -> TypeLookup<'_> {
        if let Some(major) = self.pinned(name) {
            return match self
                .types
                .iter()
                .find(|kind| kind.id.name == *name && kind.id.major == major)
            {
                Some(kind) => TypeLookup::Found(kind),
                None => TypeLookup::Missing,
            };
        }
        let mut found = self.types.iter().filter(|kind| kind.id.name == *name);
        let Some(first) = found.next() else {
            return TypeLookup::Missing;
        };
        let rest: Vec<&DeviceType> = found.collect();
        if rest.is_empty() {
            return TypeLookup::Found(first);
        }
        let mut ids: Vec<TypeId> = std::iter::once(first)
            .chain(rest)
            .map(|kind| kind.id.clone())
            .collect();
        ids.sort();
        TypeLookup::Ambiguous(ids)
    }

    /// The type with exactly this id.
    pub fn type_by_id(&self, id: &TypeId) -> Option<&DeviceType> {
        self.types.iter().find(|kind| kind.id == *id)
    }

    /// The pack that contributed the type with this id. `None` for a type of a registry from
    /// [`Registry::new`] and for an id the registry does not hold.
    pub fn pack_of_type(&self, id: &TypeId) -> Option<&PackEntry> {
        self.packs.iter().find(|pack| pack.types.contains(id))
    }

    /// Every command, in id order.
    pub fn commands(&self) -> &[CommandDef] {
        &self.commands
    }

    /// The command with this qualified name. The member commands of a pinned type answer for
    /// its pinned major only. Two or more commands left with the name are `Ambiguous` with
    /// their ids in id order.
    pub fn command(&self, name: &TypeName) -> CommandLookup<'_> {
        match self.named(name).as_slice() {
            [] => CommandLookup::Missing,
            [one] => CommandLookup::Found(one),
            many => CommandLookup::Ambiguous(many.iter().map(|one| one.id.clone()).collect()),
        }
    }

    /// The commands [`Registry::command`] looks at for this name, in id order.
    pub(crate) fn named(&self, name: &TypeName) -> Vec<&CommandDef> {
        self.commands
            .iter()
            .filter(|command| command.id.name == *name && self.pin_allows(command))
            .collect()
    }

    /// The member commands of the type with this id, in id order. Empty when the registry
    /// holds no such type.
    pub fn members_of(&self, id: &TypeId) -> Vec<&CommandDef> {
        self.commands
            .iter()
            .filter(|command| {
                matches!(&command.kind, CommandKind::Member { type_id, .. } if type_id == id)
            })
            .collect()
    }

    /// The units of the table with this dimension, in table order.
    pub fn units_of(&self, dimension: &Dimension) -> Vec<&Unit> {
        self.units
            .units()
            .iter()
            .filter(|unit| unit.dimension == *dimension)
            .collect()
    }

    /// The commands that match `query`, ranked, at most `limit` (`hbs_catalog.md` 23.7).
    pub fn search(&self, query: &str, limit: usize) -> Vec<Hit<'_>> {
        search::search(&self.commands, query, limit)
    }

    fn pinned(&self, name: &TypeName) -> Option<u32> {
        self.pins
            .iter()
            .find(|(pinned, _)| pinned == name)
            .map(|(_, major)| *major)
    }

    fn pin_allows(&self, command: &CommandDef) -> bool {
        match &command.kind {
            CommandKind::Member { type_id, .. } => self
                .pinned(&type_id.name)
                .is_none_or(|major| major == type_id.major),
            _ => true,
        }
    }
}

/// What a registry is made of, before its commands are made.
pub(crate) struct Content {
    pub(crate) types: Vec<DeviceType>,
    pub(crate) units: UnitTable,
    pub(crate) packs: Vec<PackEntry>,
    pub(crate) pins: Vec<(TypeName, u32)>,
    pub(crate) groups: Vec<CommandDef>,
    pub(crate) problems: Vec<RegistryProblem>,
    /// Member commands that are not in the registry: another command has their id
    /// (`RegistryProblem::DuplicateCommand`).
    pub(crate) dropped: Vec<CommandId>,
}

impl Content {
    /// These types and units, and nothing else.
    pub(crate) fn plain(types: Vec<DeviceType>, units: UnitTable) -> Content {
        Content {
            types,
            units,
            packs: Vec::new(),
            pins: Vec::new(),
            groups: Vec::new(),
            problems: Vec::new(),
            dropped: Vec::new(),
        }
    }
}
