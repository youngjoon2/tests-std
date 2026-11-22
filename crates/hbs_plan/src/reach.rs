//! The pack group files a plan input reaches (contract 25 widening, description document
//! 18.5): of the command files of the pack groups the registry holds, those the `call` lines
//! of a test file's input reach, and the groups each reached call names. The command line and
//! the app call this one function (S2-CG decisions 32 item 2): the rule is that of the
//! command line's loader of stage 2 (`hbs_cli.md` 20.17 item 3).

use std::collections::{HashMap, HashSet};

use hbs_catalog::{CommandId, CommandKind, CommandLookup, Registry};
use hbs_script::{NodeKind, Script};

/// A command file of the pack groups the caller can give a plan: its script and the ids of the
/// group commands of the registry whose lines are in it.
#[derive(Clone, Copy, Debug)]
pub struct OfferedGroup<'a> {
    pub script: &'a Script,
    pub ids: &'a [CommandId],
}

/// What a plan input reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReachedGroups {
    /// The reached command files, as indexes into the offered files, each once, in the order
    /// first named.
    pub files: Vec<usize>,
    /// Each reached group command, once, with the index of its offered file, in the order
    /// first named: what [`PlanInput::pack_groups`](crate::PlanInput::pack_groups) takes once
    /// the caller has put the reached files into the input's files.
    pub groups: Vec<(CommandId, usize)>,
}

/// Why [`reached_pack_groups`] gives no answer. It has no `Display`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReachError {
    /// Two offered files give this id: which file holds the group is not chosen (FB-8). The
    /// first id in offer order that two files give.
    OfferedTwice { id: CommandId },
}

/// The pack group files the input of one test file reaches (description document 18.5).
/// `scripts` are the files of the input other than pack group files, in this order: the test
/// file, the files of its import closure, the procedure file of the run's profile.
///
/// Offered ids must belong to one file each, even if no input reaches them.
pub fn reached_pack_groups(
    scripts: &[&Script],
    registry: &Registry,
    offered: &[OfferedGroup<'_>],
) -> Result<ReachedGroups, ReachError> {
    let mut owners = HashMap::new();
    let mut duplicate = HashSet::new();
    for (file, group) in offered.iter().enumerate() {
        for id in group.ids {
            if let Some(previous) = owners.insert(id, file)
                && previous != file
            {
                duplicate.insert(id);
            }
        }
    }
    if let Some(id) = offered
        .iter()
        .flat_map(|file| file.ids)
        .find(|id| duplicate.contains(id))
    {
        return Err(ReachError::OfferedTwice { id: id.clone() });
    }
    let mut result = ReachedGroups {
        files: Vec::new(),
        groups: Vec::new(),
    };
    let mut pending = scripts.to_vec();
    let mut next = 0;
    let mut seen_ids = HashSet::new();
    let mut seen_files = HashSet::new();
    while let Some(script) = pending.get(next).copied() {
        next += 1;
        let mut nodes: Vec<_> = script.nodes.iter().rev().collect();
        while let Some(node) = nodes.pop() {
            nodes.extend(node.children.iter().rev());
            let NodeKind::Call(call) = &node.kind else {
                continue;
            };
            let mut segments = call.name.value.as_str().split('.');
            if segments.next() == Some("dut") || segments.next().is_none() {
                continue;
            }
            let CommandLookup::Found(command) = registry.command(&call.name.value) else {
                continue;
            };
            if command.kind != CommandKind::Group || seen_ids.contains(&command.id) {
                continue;
            }
            let Some(&file) = owners.get(&command.id) else {
                continue;
            };
            seen_ids.insert(command.id.clone());
            result.groups.push((command.id.clone(), file));
            if seen_files.insert(file) {
                result.files.push(file);
                pending.push(offered[file].script);
            }
        }
    }
    Ok(result)
}
