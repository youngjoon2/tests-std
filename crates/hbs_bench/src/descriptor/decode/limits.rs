//! Find the first excess template by source location before parsing any template grammar.
use crate::template::MAX_TEMPLATES;
use hbs_schema::{TreeKind, TreeTable};
use hbs_text::ByteRange;

pub(super) fn excess(root: &TreeTable) -> Option<ByteRange> {
    let mut first = Vec::new();
    let mut add = |range: ByteRange| {
        // Keep only the earliest MAX+1 ranges, even for an adversarial hand-built tree.
        let position = first
            .partition_point(|held: &ByteRange| (held.start, held.end) <= (range.start, range.end));
        if position <= MAX_TEMPLATES {
            first.insert(position, range);
            first.truncate(MAX_TEMPLATES + 1);
        }
    };
    for entry in &root.entries {
        let TreeKind::Table(table) = &entry.value.kind else {
            continue;
        };
        match entry.key.as_str() {
            "framing" => {
                if let Some(entry) = table.get("error_drain")
                    && let TreeKind::Table(table) = &entry.value.kind
                {
                    fields(table, &["query", "reply"], &mut add);
                }
            }
            "identify" | "health" | "open" => fields(table, &["query", "reply"], &mut add),
            "safe" | "kick" => fields(table, &["send"], &mut add),
            "reading" | "stream" => {
                for entry in &table.entries {
                    if let TreeKind::Table(table) = &entry.value.kind {
                        fields(table, &["query", "start", "stop", "reply"], &mut add);
                    }
                }
            }
            "verb" => {
                for entry in &table.entries {
                    if let TreeKind::Table(table) = &entry.value.kind {
                        if !super::vendor_table(table) {
                            fields(table, &["send", "reply"], &mut add);
                        } else {
                            for action in &table.entries {
                                if let TreeKind::Table(table) = &action.value.kind {
                                    fields(table, &["send", "reply"], &mut add);
                                }
                            }
                        }
                    }
                }
            }
            "sim" => {
                for entry in &table.entries {
                    if !matches!(entry.key.as_str(), "state" | "per_channel") {
                        add(entry.key_range);
                        if let TreeKind::Table(table) = &entry.value.kind {
                            fields(table, &["reply"], &mut add);
                            if let Some(entry) = table.get("reply_cases")
                                && let TreeKind::Table(table) = &entry.value.kind
                                && let Some(entry) = table.get("values")
                                && let TreeKind::Table(table) = &entry.value.kind
                            {
                                for entry in &table.entries {
                                    add(entry.value.range);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    first.get(MAX_TEMPLATES).copied()
}

fn fields(table: &TreeTable, keys: &[&str], add: &mut impl FnMut(ByteRange)) {
    for entry in &table.entries {
        if keys.contains(&entry.key.as_str()) {
            add(entry.value.range);
        }
    }
}
