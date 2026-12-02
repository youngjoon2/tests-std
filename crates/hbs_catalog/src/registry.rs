//! The registry: an immutable set of types with the unit table they were read with, the packs
//! they came from, the commands they make and the problems found on the way (contracts 17 and
//! 26).

use std::collections::BTreeSet;

use hbs_schema::{Dimension, TypeId, TypeName, Unit, UnitDecl, UnitProblem, UnitTable};

use crate::command::{CommandDef, CommandId, CommandKind, CommandLookup, member_commands};
use crate::model::DeviceType;
use crate::pack::{PackEntry, PackPlace};
use crate::parts::{PartProblem, PlaceProblem, RegistryParts};
use crate::rules::ReleaseFault;
use crate::search::{self, Hit};

/// An immutable set of types and the unit table, with the packs, the type pins, the commands
/// and the problems. At most one type per [`TypeId`]. Nothing changes it after it is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry {
    /// In the order given to [`Registry::new`]; by type id from [`Registry::build`].
    types: Vec<DeviceType>,
    units: UnitTable,
    /// The unit declarations of the selected packs, as given to `with_units`.
    pack_units: Vec<(TypeName, UnitDecl)>,
    /// By id, then version.
    packs: Vec<PackEntry>,
    /// `[type]` pins of the project file, in file order.
    pins: Vec<(TypeName, u32)>,
    /// The member commands of every type and the group commands, in id order.
    commands: Vec<CommandDef>,
    problems: Vec<RegistryProblem>,
    /// Validated extensions are separate from base type commands and twins.
    vendors: crate::VendorSet,
    csv: crate::CsvCommands,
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
    /// Loader-supplied vendor declarations failed admission; none of that index is usable.
    Vendor(crate::VendorError),
    /// A place that was not read: the user place when the loader was given none.
    PlaceNotRead { place: PackPlace },
    /// A problem of a place, as the loader found it.
    Place(PlaceProblem),
    /// A problem of one pack folder.
    Pack {
        place: PackPlace,
        folder: String,
        problem: PartProblem,
    },
    /// One id in two places with different bytes, or with bytes that could not all be read,
    /// whether or not a part declares code. Neither is selected.
    PackConflict {
        id: TypeName,
        places: Vec<PackPlace>,
    },
    /// A `[pack]` pin that the found version of the id does not fit, or that names no found
    /// pack.
    PackPinUnsatisfied { id: TypeName, wanted: String },
    /// A `[pack]` pin that two or more versions of the id in the user place fit: their
    /// versions in the parts' order. No part of the id is selected: neither the first nor the
    /// highest is chosen (FB-8, S3-C plan OD-12 (a), contract change S3-CS).
    PackPinAmbiguous { id: TypeName, versions: Vec<String> },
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
    /// A verb of the type breaks the rule of the release verb (stage 3, gate item I1,
    /// `hbs_catalog.md` 26.2): an `energize` verb in no state pair declares no fitting release
    /// verb, or another verb declares one. One per fault, in the order of the type's verbs.
    /// The type is not in the registry.
    ReleaseUnfit {
        id: TypeId,
        pack: TypeName,
        file: String,
        fault: ReleaseFault,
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

    /// Reconstitute the logical declarations of a frozen knowledge snapshot.
    /// It supplies no pack entries, executable paths or access to a device.
    pub fn from_static_declarations(
        types: Vec<DeviceType>,
        units: UnitTable,
        pins: Vec<(TypeName, u32)>,
        commands: Vec<CommandDef>,
        vendors: crate::VendorSet,
    ) -> Result<Self, RegistryError> {
        let mut registry = Self::new(types, units)?;
        registry.pins = pins;
        registry.commands.extend(commands);
        registry.commands.sort_by(|a, b| a.id.cmp(&b.id));
        registry.vendors = vendors;
        Ok(registry)
    }

    /// The registry of what the loader found (`hbs_catalog.md` 23.4): selects the packs,
    /// merges the unit declarations of every selected pack into one table, decodes the type
    /// files with that table, and makes the commands. It never fails: problems are content.
    pub fn build(mut parts: RegistryParts, product_units: UnitTable) -> Registry {
        let declarations = std::mem::take(&mut parts.vendor);
        let (content, csv) = crate::build::build(parts, &product_units);
        let mut registry = Registry::made(content);
        registry.csv = csv;
        match crate::bind_vendor(&registry, &declarations) {
            Ok(vendors) => registry.vendors = vendors,
            Err(error) => registry.problems.push(RegistryProblem::Vendor(error)),
        }
        registry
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

    /// The registry with `csv` as its CSV commands, for the hand-made registries of the draft
    /// fixtures (ADR 0056): `build` makes them of the packs' map files.
    #[cfg(feature = "fixtures")]
    pub(crate) fn with_csv(mut self, csv: crate::CsvCommands) -> Registry {
        self.csv = csv;
        self
    }

    pub(crate) fn made(content: Content) -> Registry {
        let Content {
            types,
            units,
            pack_units,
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
            pack_units,
            packs,
            pins,
            commands,
            problems,
            vendors: crate::VendorSet::default(),
            csv: crate::CsvCommands::default(),
        }
    }

    /// Install the complete descriptor extension index after host validation. This creates
    /// a new immutable registry; base types, commands, units and pack states are untouched.
    pub fn with_vendor(
        mut self,
        declarations: &[crate::VendorDeclaration],
    ) -> Result<Self, crate::VendorError> {
        self.vendors = crate::bind_vendor(&self, declarations)?;
        Ok(self)
    }

    pub fn csv_commands(&self) -> &crate::CsvCommands {
        &self.csv
    }

    /// The CSV map of each selected pack that has one (ADR 0066): its entries and the types of
    /// other packs they name, each with the selected pack that gives it. What the pack list says.
    pub fn csv_maps(&self) -> Vec<crate::CsvMapSummary> {
        self.csv.summaries(&self.packs)
    }

    pub fn vendors(&self) -> &crate::VendorSet {
        &self.vendors
    }

    /// The types, in the order given to [`Registry::new`]; by type id from `build`.
    pub fn types(&self) -> &[DeviceType] {
        &self.types
    }

    /// The unit table the types were read with.
    pub fn units(&self) -> &UnitTable {
        &self.units
    }

    /// The unit declarations of the selected packs, each with the pack that declares it: the
    /// list [`Registry::build`] gives to [`UnitTable::with_units`] (`hbs_catalog.md` 23.4,
    /// step 5), packs in registry order and each pack's declarations in the order of its type
    /// files and their `[unit.<symbol>]` tables. A declaration `with_units` did not take is in
    /// the list too: the problem says why (`RegistryProblem::Unit`). Empty for a registry from
    /// [`Registry::new`] and for a registry whose selected packs declare no unit.
    ///
    /// The record header's `units` is this list, and the simulator gets it as its units input
    /// (contract 50, `hbs_cli.md` 20.8; contract 29e, `hbs_sim.md` 18.1): the product table
    /// with these declarations, given to `with_units` one entry per pack in the order the list
    /// first names it, is [`Registry::units`] (`hbs_catalog.md` 23.13).
    pub fn pack_units(&self) -> &[(TypeName, UnitDecl)] {
        &self.pack_units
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

    /// The packs whose declarations carry the unit `symbol` the table does not have, because it
    /// is declared more than once (judgment D-24, `SymbolTaken`; the declarations may have one
    /// meaning, or be in one pack): the symbol is ambiguous where it is written, not unknown.
    /// `None` for a symbol the table has and for one no such problem names.
    pub fn ambiguous_unit(&self, symbol: &str) -> Option<&[TypeName]> {
        if self.units.lookup(symbol).is_some() {
            return None;
        }
        ambiguous_in(&self.problems, symbol)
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
    pub(crate) pack_units: Vec<(TypeName, UnitDecl)>,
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
            pack_units: Vec::new(),
            packs: Vec::new(),
            pins: Vec::new(),
            groups: Vec::new(),
            problems: Vec::new(),
            dropped: Vec::new(),
        }
    }
}

/// The packs of the `SymbolTaken` problem of `symbol` among `problems` (judgment D-24).
pub(crate) fn ambiguous_in<'p>(
    problems: &'p [RegistryProblem],
    symbol: &str,
) -> Option<&'p [TypeName]> {
    problems.iter().find_map(|problem| match problem {
        RegistryProblem::Unit(hbs_schema::UnitProblem::SymbolTaken {
            symbol: taken,
            packs,
        }) if taken == symbol => Some(packs.as_slice()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Decimal, TypeName, UnitDecl, UnitTable};

    use super::{Content, Registry};
    use crate::parts::RegistryParts;

    fn pack(id: &str) -> TypeName {
        match TypeName::new(id) {
            Some(name) => name,
            None => panic!("{id} is a type name"),
        }
    }

    fn declaration(symbol: &str, dimension: &str) -> UnitDecl {
        let Some(factor) = Decimal::from_parts(1, 0) else {
            panic!("1 is a decimal");
        };
        UnitDecl {
            symbol: symbol.to_owned(),
            dimension: dimension.to_owned(),
            factor,
        }
    }

    /// The registry gives the declarations it was made with, each with its pack, in the order
    /// given; a registry of types alone and a `build` of no parts have none.
    /// Catches: an accessor that drops the pack of a declaration, sorts the list, or gives the
    /// product units.
    #[test]
    fn the_pack_units_are_the_declarations_with_their_packs_in_order() {
        let declared = vec![
            (pack("beta"), declaration("bpm", "beta.rate")),
            (pack("alpha"), declaration("rpm", "alpha.speed")),
            (pack("beta"), declaration("kbpm", "beta.rate")),
        ];
        let registry = Registry::made(Content {
            pack_units: declared.clone(),
            ..Content::plain(Vec::new(), UnitTable::product())
        });
        assert_eq!(registry.pack_units(), declared.as_slice());
        match Registry::new(Vec::new(), UnitTable::product()) {
            Ok(plain) => assert!(plain.pack_units().is_empty()),
            Err(error) => panic!("{error:?}"),
        }
        let parts = RegistryParts {
            packs: Vec::new(),
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        };
        assert!(
            Registry::build(parts, UnitTable::product())
                .pack_units()
                .is_empty()
        );
    }
}
