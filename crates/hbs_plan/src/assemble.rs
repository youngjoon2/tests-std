//! The plan input of one test file, put together the one way both loaders put it together
//! (`hbs_cli.md` 20.4 A6, A8 and A10; FX-GEN-W request 1): the test file and its import
//! closure, the procedure files of every layer of the run's profile with their closures, those
//! of each profile the file's `duts` lines name, and the command files of the pack groups the
//! input reaches; the [`Listed`] entries and the [`ProcedureLayers`] that say where each
//! profile's procedure files stand.
//!
//! Pure: the caller reads the files (the command line from the disk, the app from its saved
//! bytes) and gives them as arguments; nothing here reads, resolves a path or decides what a
//! failed read means beyond the entry it gives.

use hbs_bench::DutProfile;
use hbs_catalog::{CommandId, Registry};
use hbs_schema::Name;
use hbs_schema::language::LocalizedText;
use hbs_script::Script;

use crate::build::build_run_selected;
use crate::closure::listed_profiles;
use crate::input::{DutInput, ImportTarget, Listed, PlanInput, ProcedureLayers, SourceFile};
use crate::plan::Plan;
use crate::preflight::Selection;
use crate::reach::{OfferedGroup, ReachError, reached_pack_groups};

/// The procedure files of one profile as read (judgment D-22): per layer of its chain that
/// writes `procedures`, nearest layer first, the procedure file (index 0) and the files its
/// `import` lines reach, in the order read. The imports of a layer's files count from index 0
/// of that layer, as a closure's do ([`Closure::files`](crate::Closure::files)).
#[derive(Clone, Copy, Debug)]
pub struct ProfileProcedures<'s, 'a> {
    pub profile: &'a DutProfile,
    pub layers: &'s [Vec<SourceFile<'a>>],
}

/// What the caller found for a profile a `duts` line names (`hbs_cli.md` 20.4 A8; judgments
/// D-19, D-21).
#[derive(Clone, Copy, Debug)]
pub enum ListedSource<'s, 'a> {
    /// Read and resolved, with its procedure files.
    Profile(ProfileProcedures<'s, 'a>),
    /// It is there and could not be used: why, in both languages. The plan says
    /// `dut-profile-unreadable` with it.
    Unreadable(&'s LocalizedText),
    /// No profile of that name is there: no entry, so the plan says `dut-profile-unknown`.
    Missing,
}

/// Where a file of an [`Assembly`] comes from, so that the caller can name it (its path, its
/// bytes) without placing the files again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileOrigin {
    /// The file at this index of the closure the caller gave (0: the test file).
    Closure(usize),
    /// A procedure file of the run's profile, or a file its imports reach: the layer (nearest
    /// first) and the file within that layer.
    Run { layer: usize, file: usize },
    /// The same for a profile a `duts` line names: the index of the entry in
    /// [`Assembly::listed`], the layer and the file.
    Listed {
        entry: usize,
        layer: usize,
        file: usize,
    },
    /// The command file of the offered pack group at this index.
    Group(usize),
}

/// The plan input of one test file (`hbs_cli.md` 20.4 A10).
#[derive(Clone, Debug)]
pub struct Assembly<'a> {
    files: Vec<SourceFile<'a>>,
    origins: Vec<FileOrigin>,
    pack_groups: Vec<(CommandId, usize)>,
    registry: &'a Registry,
    dut: Option<DutInput<'a>>,
    /// The farther layers' procedure files of the run's profile, nearest first.
    run_layers: Vec<usize>,
    listed: Vec<Listed<'a>>,
    /// For each entry of `listed`, its farther layers' procedure files.
    listed_layers: Vec<Vec<usize>>,
    /// How many files the pack group reach was looked for from.
    reaching: usize,
}

/// Puts together the plan input of the test file whose closure is `closure` (the test file at
/// index 0, then the files its imports reach, [`Closure::files`](crate::Closure::files)):
///
/// 1. the closure;
/// 2. the procedure files of `run`, each layer after the other, nearest first, each with its
///    closure (A6, judgment D-22); the nearest layer's procedure file is
///    [`DutInput::procedures`], the others are [`ProcedureLayers::run`];
/// 3. for each profile the test file's `duts` lines name ([`listed_profiles`]), in that order,
///    but `run`'s own name, what `listed` gives for the name (A8, judgments D-19, D-21): a
///    profile read is a [`Listed::Profile`] with its procedure files placed as in 2; one that
///    could not be used is a [`Listed::NotLoaded`] with no file and its reason in both
///    languages; one that is not there has no entry;
/// 4. the command files of the pack groups the `call` lines of 1 and 2 reach (not those of 3:
///    a listed profile's procedure files are only checked), each once
///    ([`reached_pack_groups`]): `group_file` gives the file of an offered group by its index.
///
/// The imports of every placed file count from where its own closure stands. Without `run`
/// there is no profile: no procedure file and no listed entry (plan OD-70 (a)).
pub fn assemble<'s, 'a>(
    closure: &[SourceFile<'a>],
    run: Option<ProfileProcedures<'s, 'a>>,
    listed: impl Fn(&Name) -> ListedSource<'s, 'a>,
    registry: &'a Registry,
    offered: &[OfferedGroup<'a>],
    group_file: impl Fn(usize) -> SourceFile<'a>,
) -> Result<Assembly<'a>, ReachError> {
    let mut files: Vec<SourceFile<'a>> = closure.to_vec();
    let mut origins: Vec<FileOrigin> = (0..closure.len()).map(FileOrigin::Closure).collect();
    let run_roots = match run {
        Some(run) => place(&mut files, &mut origins, run.layers, |layer, file| {
            FileOrigin::Run { layer, file }
        }),
        None => Vec::new(),
    };
    let reaching = files.len();
    let mut entries: Vec<Listed<'a>> = Vec::new();
    let mut listed_layers: Vec<Vec<usize>> = Vec::new();
    if let (Some(run), Some(test)) = (run, closure.first()) {
        for name in listed_profiles(test.script) {
            if name == run.profile.name {
                continue;
            }
            match listed(&name) {
                ListedSource::Profile(found) => {
                    let entry = entries.len();
                    let roots = place(&mut files, &mut origins, found.layers, |layer, file| {
                        FileOrigin::Listed { entry, layer, file }
                    });
                    entries.push(Listed::Profile(DutInput {
                        profile: found.profile,
                        procedures: roots.first().copied(),
                    }));
                    listed_layers.push(roots.iter().skip(1).copied().collect());
                }
                ListedSource::Unreadable(reason) => {
                    entries.push(Listed::NotLoaded {
                        name,
                        reason: reason.clone(),
                    });
                    listed_layers.push(Vec::new());
                }
                ListedSource::Missing => {}
            }
        }
    }
    let scripts: Vec<&Script> = files[..reaching].iter().map(|file| file.script).collect();
    let reached = reached_pack_groups(&scripts, registry, offered)?;
    let first = files.len();
    for &offer in &reached.files {
        files.push(group_file(offer));
        origins.push(FileOrigin::Group(offer));
    }
    let pack_groups = reached
        .groups
        .into_iter()
        .filter_map(|(id, offer)| {
            let at = reached.files.iter().position(|reached| *reached == offer)?;
            Some((id, first + at))
        })
        .collect();
    Ok(Assembly {
        files,
        origins,
        pack_groups,
        registry,
        dut: run.map(|run| DutInput {
            profile: run.profile,
            procedures: run_roots.first().copied(),
        }),
        run_layers: run_roots.iter().skip(1).copied().collect(),
        listed: entries,
        listed_layers,
        reaching,
    })
}

/// Appends each layer of `layers` (each a procedure file and its closure) to `files`, the
/// imports of its files counted from where the layer's procedure file stands; answers where
/// each layer's procedure file stands, nearest first.
fn place<'a>(
    files: &mut Vec<SourceFile<'a>>,
    origins: &mut Vec<FileOrigin>,
    layers: &[Vec<SourceFile<'a>>],
    origin: impl Fn(usize, usize) -> FileOrigin,
) -> Vec<usize> {
    let mut roots = Vec::with_capacity(layers.len());
    for (layer, sources) in layers.iter().enumerate() {
        let base = files.len();
        roots.push(base);
        for (index, source) in sources.iter().enumerate() {
            files.push(rebased(source, base));
            origins.push(origin(layer, index));
        }
    }
    roots
}

/// `source` with its imports counted from `base`.
fn rebased<'a>(source: &SourceFile<'a>, base: usize) -> SourceFile<'a> {
    SourceFile {
        imports: source
            .imports
            .iter()
            .map(|(line, target)| {
                let target = match target {
                    ImportTarget::File(index) => ImportTarget::File(index + base),
                    other => other.clone(),
                };
                (*line, target)
            })
            .collect(),
        ..source.clone()
    }
}

impl<'a> Assembly<'a> {
    /// The files of the input, in the order of [`assemble`].
    pub fn files(&self) -> &[SourceFile<'a>] {
        &self.files
    }

    /// Where each file of [`Assembly::files`] comes from, in the same order.
    pub fn origins(&self) -> &[FileOrigin] {
        &self.origins
    }

    /// The entries of the profiles the `duts` lines name, in the order of [`assemble`].
    pub fn listed(&self) -> &[Listed<'a>] {
        &self.listed
    }

    /// How many of the first files the pack group reach was looked for from: the closure and
    /// the run's procedure files.
    pub fn reaching(&self) -> usize {
        self.reaching
    }

    /// The plan input and its procedure layers, given to `use_input`.
    pub fn with_input<T>(
        &self,
        use_input: impl FnOnce(&PlanInput<'_>, ProcedureLayers<'_>) -> T,
    ) -> T {
        let views: Vec<&[usize]> = self.listed_layers.iter().map(Vec::as_slice).collect();
        let input = self.input();
        use_input(
            &input,
            ProcedureLayers {
                run: &self.run_layers,
                listed: &views,
            },
        )
    }

    fn input(&self) -> PlanInput<'_> {
        PlanInput {
            files: &self.files,
            pack_groups: &self.pack_groups,
            registry: self.registry,
            dut: self.dut,
            listed: &self.listed,
        }
    }
}

/// The run-level plan of the test files whose inputs are `assemblies`, in that order, for a run
/// that selects `selection` ([`build_run_selected`](crate::build_run_selected)), each listed
/// profile that could not be used said with its reason in each language (its
/// [`Listed::NotLoaded`] entry holds both).
pub fn build_assembled(assemblies: &[Assembly<'_>], selection: &Selection) -> Plan {
    let (inputs, views) = inputs_of(assemblies);
    let layers = layers_of(assemblies, &views);
    build_run_selected(&inputs, &layers, selection)
}

/// The plan of the run suite `suite` whose scope file's input is `scope` (when the suite names
/// one) and whose entries' inputs are `entries`, in entry order
/// ([`build_suite`](crate::build_suite), ADR 0058).
pub fn build_suite_assembled(
    suite: &hbs_bench::suite::Suite,
    scope: Option<&Assembly<'_>>,
    entries: &[Assembly<'_>],
) -> Plan {
    let (inputs, views) = inputs_of(entries);
    let layers = layers_of(entries, &views);
    let scope_views: Vec<&[usize]> = scope
        .map(|scope| scope.listed_layers.iter().map(Vec::as_slice).collect())
        .unwrap_or_default();
    let scope = scope.map(|scope| {
        (
            scope.input(),
            ProcedureLayers {
                run: &scope.run_layers,
                listed: &scope_views,
            },
        )
    });
    crate::build_suite(
        suite,
        scope.as_ref().map(|(input, layers)| (input, *layers)),
        &inputs,
        &layers,
    )
}

/// The plan input of each assembly, and the farther layers of its listed profiles.
fn inputs_of<'s, 'a>(
    assemblies: &'s [Assembly<'a>],
) -> (Vec<PlanInput<'s>>, Vec<Vec<&'s [usize]>>) {
    let views = assemblies
        .iter()
        .map(|assembly| assembly.listed_layers.iter().map(Vec::as_slice).collect())
        .collect();
    (assemblies.iter().map(Assembly::input).collect(), views)
}

/// The procedure layers of each assembly, with the views of its listed profiles' layers.
fn layers_of<'s>(
    assemblies: &'s [Assembly<'_>],
    views: &'s [Vec<&'s [usize]>],
) -> Vec<ProcedureLayers<'s>> {
    assemblies
        .iter()
        .zip(views)
        .map(|(assembly, listed)| ProcedureLayers {
            run: &assembly.run_layers,
            listed,
        })
        .collect()
}
