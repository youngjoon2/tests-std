//! The key editor's model (contract change KEY-C, `hbs_view_settings.md` KEY-C 2; `ux.md` 11
//! 「키보드 범주」, 3 「키의 낱말」; ADR 0064, ADR 0065; package KEY-G2): the rows built from what
//! the assembly gives, the filters, what each row's command would write, and the judgment of a
//! recorded key. Pure: no gpui entity, no IO. The view builds the rows and the filtered order on
//! the background executor when an input or a filter changes, and draws them (PF-1).
//!
//! The keys shown are those of the **registered** table (judgment J133 5). The rows of the key
//! file are mapped to its bindings only while the registered table is the one the key file's
//! model built from them; otherwise every edit but [모두 기본값으로] is off with why.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use gpui::SharedString;
use hbs_keymap::{
    ActionId, BindingSource, Catalog, ConflictKind, EffectiveTable, KeyContext, KeyError,
    KeyPolicy, KeySequence, RowKind, RowOutcome, RowReason, RowRef, UserKeymap, effective,
};
use hbs_ui::icons::Icon;
use hbs_ui::{UiLanguage, UiPhrase};
use hbs_workspace::{
    KeymapEdit, KeymapFile, KeymapSnapshot, RowId, SettingsWriteFailure, Stored, WriteRefusal,
    edited_rows, row_action,
};

use crate::text::{no_folder_text_in, unavailable_in};

/// A text in both languages, `[English, Korean]` (ADR 0037 A): the rows are built once and
/// drawn in the window's language.
pub type Words = [SharedString; 2];

/// The text of `words` in `lang`.
pub fn in_language(words: &Words, lang: UiLanguage) -> &SharedString {
    match lang {
        UiLanguage::English => &words[0],
        UiLanguage::Korean => &words[1],
    }
}

fn phrase(phrase: UiPhrase) -> Words {
    [phrase.english.into(), phrase.korean.into()]
}

fn both(text: impl Fn(UiLanguage) -> String) -> Words {
    [UiLanguage::English, UiLanguage::Korean].map(|lang| text(lang).into())
}

/// What the assembly gives the key editor (`hbs_view_settings.md` KEY-C 2).
#[derive(Clone)]
pub struct KeyEditorInput {
    /// The registered table: the one the apply function registered last.
    pub table: Arc<EffectiveTable>,
    pub catalog: Arc<Catalog>,
    /// The actions' titles, the palette's for a command.
    pub titles: Arc<HashMap<ActionId, UiPhrase>>,
    /// The key file's model's snapshot.
    pub file: Arc<KeymapSnapshot>,
    /// The cause of the last table the apply function refused, `[English, Korean]`; `None`
    /// after a table was registered.
    pub refusal: Option<Words>,
    /// The failed write in full (`Keymap::write_failure`): the step and a temporary file left
    /// behind, said as the settings file's (judgment J159 F6).
    pub write_failure: Option<SettingsWriteFailure>,
}

/// The word of a binding's source (`ux.md` 3 `키의 출처`).
pub fn source_word(source: BindingSource) -> UiPhrase {
    match source {
        BindingSource::Default => UiPhrase::new("Default", "기본"),
        BindingSource::User => UiPhrase::new("User", "사용자"),
        BindingSource::Locked => UiPhrase::new("Locked", "잠김"),
        BindingSource::Fixed => UiPhrase::new("Fixed", "고정"),
    }
}

/// The words of a key text's fault (`ux.md` 3 「키의 낱말」, 키 글자의 까닭).
pub fn key_error_why(error: &KeyError) -> Words {
    both(|lang| match error {
        KeyError::Empty => lang.label("empty", "빈 키").to_owned(),
        KeyError::EmptyStroke { .. } => lang.label("empty keystroke", "빈 자리").to_owned(),
        KeyError::TooLong { .. } => lang
            .label("more than two keystrokes", "키가 둘보다 많음")
            .to_owned(),
        KeyError::UnknownModifier { word } => {
            hbs_ui::ui_format!(lang, "modifier not taken {word}", "받지 않는 수식키 {word}")
        }
        KeyError::RepeatedModifier { word } => {
            hbs_ui::ui_format!(lang, "modifier twice {word}", "수식키가 두 번 {word}")
        }
        KeyError::UnknownKey { word } => {
            hbs_ui::ui_format!(lang, "unknown key {word}", "모르는 키 {word}")
        }
        KeyError::UppercaseKey { word } => hbs_ui::ui_format!(
            lang,
            "uppercase key {word}: write shift- and the lowercase letter",
            "대문자 키 {word}: shift-와 소문자로"
        ),
        KeyError::ModifierOnly { .. } => lang.label("modifiers only", "수식키만 있음").to_owned(),
    })
}

/// The words of a row's reason (`ux.md` 3 「키의 낱말」, 행의 이유).
pub fn reason_words(reason: &RowReason) -> Words {
    let fixed = |english: &str, korean: &str| -> Words {
        [english.to_owned().into(), korean.to_owned().into()]
    };
    match reason {
        RowReason::UnknownField { .. } => {
            fixed("Entry unknown to this version", "이 버전이 모르는 항목")
        }
        RowReason::KeyMissing => fixed("Key entry missing", "키 항목 없음"),
        RowReason::ActionMissing => fixed("Action entry missing", "동작 항목 없음"),
        RowReason::ValueType { .. } => fixed("Not text", "글이 아님"),
        RowReason::Key(error) => {
            let why = key_error_why(error);
            both(|lang| {
                let why = in_language(&why, lang);
                hbs_ui::ui_format!(lang, "Key not read · {why}", "키를 읽지 못함 · {why}")
            })
        }
        RowReason::UnknownAction => fixed("Unknown command", "모르는 동작"),
        RowReason::UnknownContext => fixed("Unknown context", "모르는 문맥"),
        RowReason::ContextNotDeclared => fixed(
            "Context this command does not reach",
            "이 동작이 닿지 않는 문맥",
        ),
        RowReason::LockedKey => fixed("Locked key", "잠긴 키"),
        RowReason::NoKeyPolicy => fixed(
            "This command cannot have a key",
            "이 동작에는 키를 줄 수 없음",
        ),
        RowReason::FixedKey => fixed("Fixed key", "고정 키"),
        RowReason::SystemKey => fixed("Key held by the system", "시스템이 쥔 키"),
        RowReason::ComponentKey => fixed("Component key", "부품의 키"),
        RowReason::FirstKey => fixed(
            "First key without Ctrl or Alt",
            "첫 키에 Ctrl이나 Alt가 없음",
        ),
        RowReason::NoDefaultToRemove => fixed("No default key to remove", "없앨 기본 키 없음"),
    }
}

/// The word of a conflict on the row of the binding at `place` (`ux.md` 3 `키의 충돌`), or
/// `None` when the conflict gives that row no state word.
fn conflict_word(kind: ConflictKind, place: usize, first: usize, second: usize) -> Option<Words> {
    let word = |english: &str, korean: &str| -> Words {
        [english.to_owned().into(), korean.to_owned().into()]
    };
    match kind {
        ConflictKind::Overridden if place == second => {
            Some(word("Overridden (user key)", "가려짐(사용자 키)"))
        }
        ConflictKind::SameKey if place == first || place == second => {
            Some(word("Key conflict", "키 겹침"))
        }
        ConflictKind::Prefix if place == first || place == second => {
            Some(word("Key conflict (1 s wait)", "키 겹침(대기 1초)"))
        }
        _ => None,
    }
}

/// The info line of a binding shadowed inside the deeper `context` (`ux.md` 3, 키 편집기의 정보 줄).
fn shadowed_words(context: KeyContext) -> Words {
    let name = context.name();
    both(|lang| {
        hbs_ui::ui_format!(
            lang,
            "Inside {name} that context's key comes first",
            "{name} 안에서는 그 문맥의 키가 앞선다"
        )
    })
}

const FIELD_FIRST: UiPhrase = UiPhrase::new(
    "Inside a text field the field's key comes first",
    "글 칸 안에서는 그 칸의 키가 앞선다",
);
const NOT_WHILE_COMPOSING: UiPhrase = UiPhrase::new(
    "This key does not act while composing",
    "조합 중에는 이 키가 돌지 않음",
);
/// The line before a removal that leaves the action without a key (ADR 0065 결정 8).
pub const NO_KEY_LEFT: UiPhrase =
    UiPhrase::new("No key left for this command", "이 동작에 키가 남지 않음");

/// One state of a row: its icon and its words. A conflict state is one of `키의 충돌`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyState {
    pub icon: Icon,
    pub text: Words,
    pub conflict: bool,
}

impl KeyState {
    fn info(text: Words) -> KeyState {
        KeyState {
            icon: Icon::Info,
            text,
            conflict: false,
        }
    }
}

/// What a row is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyRowKind {
    /// A binding of the registered table, at `place`; `user` is the key file's row it comes
    /// from, when the rows map to the table.
    Binding { place: usize, user: Option<RowId> },
    /// An action with no binding: one row, keys empty.
    Keyless,
    /// A row of the key file that is not applied, or has no effect (`row`), or a root entry the
    /// version does not know (`None`): its raw text and its reason, at the end of the list.
    File { row: Option<RowId> },
}

/// One row of the key editor (`ux.md` 11: 동작, 키, 문맥, 출처, 상태).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyRow {
    pub kind: KeyRowKind,
    /// The action, when the row names one the catalog knows.
    pub action: Option<ActionId>,
    /// The action's id as written (the raw text of a file row).
    pub id: SharedString,
    /// The action's title (its id when it has none; the raw entry of a file row).
    pub title: Words,
    pub keys: Option<KeySequence>,
    /// The keys as the reader writes them (`Ctrl+K Ctrl+S`), empty without keys; the raw value
    /// of a file row.
    pub keys_text: SharedString,
    pub context: Option<KeyContext>,
    /// The context's name, the declared contexts of a keyless action, the raw value of a file row.
    pub context_text: SharedString,
    pub source: Option<BindingSource>,
    pub states: Vec<KeyState>,
}

impl KeyRow {
    /// Whether one of the row's states is a conflict (`ux.md` 11: [충돌만]).
    pub fn conflicts(&self) -> bool {
        self.states.iter().any(|state| state.conflict)
    }
}

/// The rows of the key editor and what every edit needs to know.
#[derive(Clone)]
pub struct KeyRows {
    pub rows: Arc<[KeyRow]>,
    /// Why every edit is off now, `None` when edits can be written.
    pub block: Option<Words>,
}

/// For each applied `bind` row of `user`, the places of its bindings in `table` (built from
/// `user`): the user bindings follow the kept defaults, one per row with a context, one per
/// declared context without (`hbs_keymap.md` 9.1).
pub fn row_places(
    catalog: &Catalog,
    table: &EffectiveTable,
    user: &UserKeymap,
) -> HashMap<RowRef, Range<usize>> {
    let mut at = table
        .bindings()
        .iter()
        .take_while(|binding| {
            matches!(
                binding.source,
                BindingSource::Default | BindingSource::Fixed
            )
        })
        .count();
    let mut places = HashMap::new();
    for (row, outcome) in user.rows.iter().zip(table.rows()) {
        let RowOutcome::Applied(applied) = outcome else {
            continue;
        };
        if row.kind != RowKind::Bind {
            continue;
        }
        let count = match row_action(row) {
            Ok((_, Some(_))) => 1,
            Ok((action, None)) => catalog
                .action(action.as_str())
                .map_or(0, |decl| decl.contexts.len()),
            Err(_) => 0,
        };
        places.insert(*applied, at..at + count);
        at += count;
    }
    places
}

/// Why every edit is off now (`ux.md` 11 「파일의 상태」), `None` when edits can be written: the
/// file not read yet, no folder, a file whose user layer is not applied, a write that runs, a
/// file changed on disk, a table the apply function refused (the rows of the file are then not
/// those of the keys shown).
pub fn edit_block(input: &KeyEditorInput) -> Option<Words> {
    let unavailable = |reason: UiPhrase| both(|lang| unavailable_in(lang, reason.text(lang)));
    match &input.file.file {
        KeymapFile::NotRead => return Some(unavailable(UiPhrase::new("Searching", "찾는 중"))),
        KeymapFile::NoFolder(error) => {
            return Some(both(|lang| {
                unavailable_in(lang, &no_folder_text_in(lang, error))
            }));
        }
        KeymapFile::Missing | KeymapFile::Read => {}
        KeymapFile::TooLarge { .. }
        | KeymapFile::Unreadable(_)
        | KeymapFile::Broken(_)
        | KeymapFile::Refused(_) => {
            return Some(unavailable(UiPhrase::new("key file error", "키 파일 오류")));
        }
    }
    if input.file.stored == Stored::Writing {
        return Some(unavailable(UiPhrase::new("saving", "저장 중")));
    }
    if input.file.changed_on_disk {
        return Some(unavailable(UiPhrase::new(
            "the key file changed on disk",
            "디스크의 키 파일이 바뀜",
        )));
    }
    if *input.table != *input.file.table {
        return Some(unavailable(UiPhrase::new(
            "keys not applied",
            "키를 적용하지 못함",
        )));
    }
    None
}

/// The title of `action`: its title, else its id.
fn title_of(input: &KeyEditorInput, action: &ActionId) -> Words {
    match input.titles.get(action) {
        Some(title) => phrase(*title),
        None => [0, 1].map(|_| SharedString::from(action.as_str().to_owned())),
    }
}

/// Builds the rows (`ux.md` 11 「행」): the actions in the catalog's order, each with one row per
/// binding of the registered table in its order (the beaten ones too, with their state) or one
/// row without keys; then the rows of the key file that are not applied, and its root entries
/// this version does not know, with their raw text and reason.
pub fn key_rows(input: &KeyEditorInput) -> KeyRows {
    let table = &input.table;
    let catalog = &input.catalog;
    let block = edit_block(input);
    // The rows of the file map to the table only while it is the registered one.
    let user = input
        .file
        .user
        .as_deref()
        .filter(|_| *input.table == *input.file.table);
    let mut owner: HashMap<usize, RowId> = HashMap::new();
    if let Some(user) = user {
        for (at, places) in row_places(catalog, table, user) {
            let Some(row) = user
                .rows
                .iter()
                .find(|row| row.kind == at.kind && row.index == at.index)
            else {
                continue;
            };
            for place in places {
                owner.insert(place, RowId::of(row));
            }
        }
    }
    let mut by_action: HashMap<&ActionId, Vec<usize>> = HashMap::new();
    for (place, binding) in table.bindings().iter().enumerate() {
        by_action.entry(&binding.action).or_default().push(place);
    }
    let mut states: Vec<Vec<KeyState>> = vec![Vec::new(); table.bindings().len()];
    for conflict in table.conflicts() {
        for place in [conflict.first, conflict.second] {
            if let Some(text) = conflict_word(conflict.kind, place, conflict.first, conflict.second)
                && let Some(list) = states.get_mut(place)
                // A row in two conflicts of one kind says it once.
                && !list.iter().any(|state| state.text == text)
            {
                list.push(KeyState {
                    icon: Icon::Warning,
                    text,
                    conflict: true,
                });
            }
        }
        if conflict.kind == ConflictKind::SameKey
            && let Some(list) = states.get_mut(conflict.second)
        {
            list.push(KeyState {
                icon: Icon::Warning,
                text: phrase(UiPhrase::new("Overridden", "가려짐")),
                conflict: true,
            });
        }
        if conflict.kind == ConflictKind::Shadowed
            && let (Some(deeper), Some(list)) = (
                table.bindings().get(conflict.first),
                states.get_mut(conflict.second),
            )
        {
            list.push(KeyState::info(shadowed_words(deeper.context)));
        }
    }
    let mut rows = Vec::new();
    for decl in catalog.actions() {
        let title = title_of(input, &decl.id);
        let id = SharedString::from(decl.id.as_str().to_owned());
        let places = by_action.get(&decl.id).cloned().unwrap_or_default();
        if places.is_empty() {
            let mut row_states = Vec::new();
            if decl.policy == KeyPolicy::NoKey {
                row_states.push(KeyState::info(reason_words(&RowReason::NoKeyPolicy)));
            }
            rows.push(KeyRow {
                kind: KeyRowKind::Keyless,
                action: Some(decl.id.clone()),
                id,
                title,
                keys: None,
                keys_text: SharedString::default(),
                context: None,
                context_text: decl
                    .contexts
                    .iter()
                    .map(|context| context.name())
                    .collect::<Vec<_>>()
                    .join(", ")
                    .into(),
                source: None,
                states: row_states,
            });
            continue;
        }
        for place in places {
            let binding = &table.bindings()[place];
            let mut row_states = states[place].clone();
            match binding.source {
                BindingSource::Locked => {
                    row_states.push(KeyState::info(reason_words(&RowReason::LockedKey)))
                }
                BindingSource::Fixed => {
                    row_states.push(KeyState::info(reason_words(&RowReason::FixedKey)))
                }
                BindingSource::Default | BindingSource::User if decl.policy == KeyPolicy::NoKey => {
                    row_states.push(KeyState::info(reason_words(&RowReason::NoKeyPolicy)))
                }
                BindingSource::Default | BindingSource::User => {}
            }
            let canonical = binding.keys.canonical();
            if binding.context == KeyContext::Shell
                && (hbs_ui::EDIT_KEYS.contains(&canonical.as_str())
                    || hbs_ui::AREA_EDIT_KEYS.contains(&canonical.as_str()))
            {
                row_states.push(KeyState::info(phrase(FIELD_FIRST)));
            }
            if decl.passes_composition && binding.keys.strokes().len() > 1 {
                row_states.push(KeyState::info(phrase(NOT_WHILE_COMPOSING)));
            }
            rows.push(KeyRow {
                kind: KeyRowKind::Binding {
                    place,
                    user: owner.get(&place).cloned(),
                },
                action: Some(decl.id.clone()),
                id: id.clone(),
                title: title.clone(),
                keys: Some(binding.keys.clone()),
                keys_text: hbs_ui::key_label(&canonical).into(),
                context: Some(binding.context),
                context_text: binding.context.name().into(),
                source: Some(binding.source),
                states: row_states,
            });
        }
    }
    if let Some(user) = user {
        for (row, outcome) in user.rows.iter().zip(table.rows()) {
            let (reason, icon) = match outcome {
                RowOutcome::Applied(_) => continue,
                RowOutcome::NotApplied { reason, .. } => (reason, Icon::Error),
                RowOutcome::NoEffect { reason, .. } => (reason, Icon::Info),
            };
            let raw = |field: &Option<hbs_keymap::RawField>| -> SharedString {
                field
                    .as_ref()
                    .map(|f| f.raw.clone())
                    .unwrap_or_default()
                    .into()
            };
            let head = format!("[[{}]] {}", row.kind.as_str(), raw(&row.action));
            rows.push(KeyRow {
                kind: KeyRowKind::File {
                    row: Some(RowId::of(row)),
                },
                action: row_action(row).ok().map(|(action, _)| action),
                id: raw(&row.action),
                title: [head.clone().into(), head.into()],
                keys: None,
                keys_text: raw(&row.key),
                context: None,
                context_text: raw(&row.context),
                source: None,
                states: vec![KeyState {
                    icon,
                    text: reason_words(reason),
                    conflict: false,
                }],
            });
        }
        for entry in &user.unknown {
            rows.push(KeyRow {
                kind: KeyRowKind::File { row: None },
                action: None,
                id: entry.key.clone().into(),
                title: [entry.key.clone().into(), entry.key.clone().into()],
                keys: None,
                keys_text: entry.raw.clone().into(),
                context: None,
                context_text: SharedString::default(),
                source: None,
                states: vec![KeyState {
                    icon: Icon::Info,
                    text: reason_words(&RowReason::UnknownField {
                        field: entry.key.clone(),
                    }),
                    conflict: false,
                }],
            });
        }
    }
    KeyRows {
        rows: rows.into(),
        block,
    }
}

/// The filters of the key editor (`ux.md` 11 「찾기」).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyFilter {
    /// The search field's confirmed text: the action's title (both languages) and id match it
    /// with the kit's matching.
    pub query: SharedString,
    /// [키로 찾기]: the keys pressed; the rows whose keys start with them.
    pub keys: Option<KeySequence>,
    /// [충돌만]: the rows with a conflict state.
    pub conflicts_only: bool,
}

/// The places in `rows` of the rows `filter` keeps, in order.
pub fn filtered(rows: &[KeyRow], filter: &KeyFilter) -> Vec<usize> {
    rows.iter()
        .enumerate()
        .filter(|(_, row)| {
            let text = filter.keys.is_some()
                || filter.query.is_empty()
                || [&row.title[0], &row.title[1], &row.id]
                    .iter()
                    .any(|label| hbs_ui::picker::match_label(&filter.query, label).is_some());
            let keys = filter.keys.as_ref().is_none_or(|pressed| {
                row.keys
                    .as_ref()
                    .is_some_and(|keys| keys == pressed || keys.extends(pressed))
            });
            text && keys && (!filter.conflicts_only || row.conflicts())
        })
        .map(|(place, _)| place)
        .collect()
}

/// A command of the selected row (`ux.md` 11 「행의 동작」).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCommand {
    /// [키 바꾸기] (`Enter` on the row): the recording window.
    Change,
    /// [키 더하기]: the recording window.
    Add,
    /// [키 없애기]: an `unbind` row for a default binding, the removal of a user row.
    Remove,
    /// [기본값으로]: the action's `bind` and `unbind` rows go.
    Reset,
}

/// The commands in the order of the toolbar.
pub const KEY_COMMANDS: [KeyCommand; 4] = [
    KeyCommand::Change,
    KeyCommand::Add,
    KeyCommand::Remove,
    KeyCommand::Reset,
];

/// What a recorded key becomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordTarget {
    /// A new `bind` row for `action`, in `context` (`None`: every declared context).
    Add {
        action: ActionId,
        context: Option<KeyContext>,
    },
    /// The keys of the default binding of `keys` in `context` change: one `unbind` row for it
    /// and one `bind` row of the new keys in the same context, in one write.
    Default {
        keys: KeySequence,
        action: ActionId,
        context: KeyContext,
    },
    /// The `key` of a user `bind` row changes in place (the row keeps its place, so the same
    /// rows win as before; `hbs_workspace.md` KEY-C 7).
    User {
        row: RowId,
        action: ActionId,
        context: Option<KeyContext>,
    },
}

impl RecordTarget {
    /// The action the keys are for.
    pub fn action(&self) -> &ActionId {
        match self {
            RecordTarget::Add { action, .. }
            | RecordTarget::Default { action, .. }
            | RecordTarget::User { action, .. } => action,
        }
    }

    /// The edits that write `keys` for this target.
    pub fn edits(&self, keys: KeySequence) -> Vec<KeymapEdit> {
        match self {
            RecordTarget::Add { action, context } => vec![KeymapEdit::Bind {
                keys,
                action: action.clone(),
                context: *context,
            }],
            RecordTarget::Default {
                keys: old,
                action,
                context,
            } => vec![
                KeymapEdit::Unbind {
                    keys: old.clone(),
                    action: action.clone(),
                    context: Some(*context),
                },
                KeymapEdit::Bind {
                    keys,
                    action: action.clone(),
                    context: Some(*context),
                },
            ],
            RecordTarget::User { row, .. } => vec![KeymapEdit::SetRowKey {
                row: row.clone(),
                keys,
            }],
        }
    }
}

/// What a command of `row` does now: the edits it writes (a removal, a reset), the target of a
/// recording (a change, an addition), or why it cannot (`ux.md` 11: `잠긴 키`, `고정 키`,
/// `이 동작에는 키를 줄 수 없음`, and the file's state).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandUse {
    Record(RecordTarget),
    Write(Vec<KeymapEdit>),
    Off(Words),
}

/// The use of `command` on `row` (`ux.md` 11 「행의 동작」).
pub fn command_use(
    input: &KeyEditorInput,
    rows: &KeyRows,
    row: &KeyRow,
    command: KeyCommand,
) -> CommandUse {
    let unavailable =
        |reason: UiPhrase| CommandUse::Off(both(|lang| unavailable_in(lang, reason.text(lang))));
    if let Some(block) = &rows.block {
        return CommandUse::Off(block.clone());
    }
    if let KeyRowKind::File { row: Some(at) } = &row.kind
        && command == KeyCommand::Remove
    {
        return CommandUse::Write(vec![KeymapEdit::RemoveRow(at.clone())]);
    }
    let Some(action) = &row.action else {
        return unavailable(UiPhrase::new("not applied", "적용하지 않은 행"));
    };
    if matches!(row.kind, KeyRowKind::File { .. }) {
        return unavailable(UiPhrase::new("not applied", "적용하지 않은 행"));
    }
    match row.source {
        Some(BindingSource::Locked) => return CommandUse::Off(reason_words(&RowReason::LockedKey)),
        Some(BindingSource::Fixed) => return CommandUse::Off(reason_words(&RowReason::FixedKey)),
        _ => {}
    }
    let policy = input
        .catalog
        .action(action.as_str())
        .map(|decl| decl.policy);
    if policy == Some(KeyPolicy::NoKey) && command != KeyCommand::Reset {
        return CommandUse::Off(reason_words(&RowReason::NoKeyPolicy));
    }
    let user_row = match &row.kind {
        KeyRowKind::Binding { user, .. } => user.clone(),
        _ => None,
    };
    match (command, &row.keys, row.source) {
        (KeyCommand::Reset, _, _) => {
            let has_rows = input.file.user.as_deref().is_some_and(|user| {
                user.rows.iter().any(|r| {
                    r.action.as_ref().and_then(|f| f.text.as_deref()) == Some(action.as_str())
                })
            });
            if has_rows {
                CommandUse::Write(vec![KeymapEdit::ResetAction(action.clone())])
            } else {
                unavailable(UiPhrase::new("already the default", "기본값임"))
            }
        }
        (KeyCommand::Add, _, _) | (KeyCommand::Change, None, _) => {
            CommandUse::Record(RecordTarget::Add {
                action: action.clone(),
                context: row.context,
            })
        }
        (KeyCommand::Change, Some(keys), Some(BindingSource::Default)) => match row.context {
            Some(context) => CommandUse::Record(RecordTarget::Default {
                keys: keys.clone(),
                action: action.clone(),
                context,
            }),
            None => unavailable(UiPhrase::new("no context", "문맥 없음")),
        },
        (KeyCommand::Change, Some(_), _) => match (user_row, input.file.user.as_deref()) {
            (Some(at), Some(user)) => {
                let context = user
                    .rows
                    .iter()
                    .find(|r| at.matches(r))
                    .and_then(|r| row_action(r).ok())
                    .and_then(|(_, context)| context);
                CommandUse::Record(RecordTarget::User {
                    row: at,
                    action: action.clone(),
                    context,
                })
            }
            _ => unavailable(UiPhrase::new("not applied", "적용하지 않은 행")),
        },
        (KeyCommand::Remove, None, _) => unavailable(UiPhrase::new("no key", "키 없음")),
        (KeyCommand::Remove, Some(keys), Some(BindingSource::Default)) => match row.context {
            Some(context) => CommandUse::Write(vec![KeymapEdit::Unbind {
                keys: keys.clone(),
                action: action.clone(),
                context: Some(context),
            }]),
            None => unavailable(UiPhrase::new("no context", "문맥 없음")),
        },
        (KeyCommand::Remove, Some(_), _) => match user_row {
            Some(at) => CommandUse::Write(vec![KeymapEdit::RemoveRow(at)]),
            None => unavailable(UiPhrase::new("not applied", "적용하지 않은 행")),
        },
    }
}

/// Whether removing the key of `row` leaves its action with no binding that runs (ADR 0065
/// 결정 8: the editor says so before the write).
pub fn leaves_no_key(input: &KeyEditorInput, row: &KeyRow) -> bool {
    let (KeyRowKind::Binding { place, .. }, Some(action)) = (&row.kind, &row.action) else {
        return false;
    };
    let beaten: Vec<usize> = input
        .table
        .conflicts()
        .iter()
        .filter(|c| matches!(c.kind, ConflictKind::Overridden | ConflictKind::SameKey))
        .map(|c| c.second)
        .collect();
    !input
        .table
        .bindings()
        .iter()
        .enumerate()
        .any(|(at, binding)| at != *place && binding.action == *action && !beaten.contains(&at))
}

/// The judgment of a recorded key (`ux.md` 11 「녹화」; `hbs_keymap.md` 9.5): what the field
/// shows, why [받기] is off, the rows a conflict names, and the info lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// The keys, when they are a key sequence.
    pub keys: Option<KeySequence>,
    /// What the recording field shows.
    pub shown: Words,
    /// Why the keys cannot be written; `None` when [받기] is on.
    pub refused: Option<Words>,
    /// The rows the new binding conflicts with: the conflict's word, the action, the context,
    /// the source. Non-empty: [받기] says `그래도 묶기`.
    pub conflicts: Vec<Words>,
    /// Info lines (`ux.md` 3, 키 편집기의 정보 줄).
    pub lines: Vec<KeyState>,
}

/// The gpui keystroke `stroke` as a key text (`ctrl`, `shift`, `alt` in this grammar's order; a
/// Windows key `win-` and a function modifier `fn-`, which the grammar refuses by name).
pub fn stroke_text(
    control: bool,
    shift: bool,
    alt: bool,
    platform: bool,
    function: bool,
    key: &str,
) -> String {
    let mut text = String::new();
    for (on, word) in [
        (control, "ctrl-"),
        (shift, "shift-"),
        (alt, "alt-"),
        (platform, "win-"),
        (function, "fn-"),
    ] {
        if on {
            text.push_str(word);
        }
    }
    text.push_str(key);
    text
}

/// The judgment of the recorded `strokes` (each a key text of [`stroke_text`]) for `target`
/// against the key file's rows and the catalog: the keys are read by the grammar (`KeySequence::
/// parse`), the edits are applied to the rows ([`edited_rows`]) and the table built from them,
/// and the row written is judged there (the judgment of `hbs_keymap.md` 8.1, the conflicts of
/// 10) as the file would be after the write.
pub fn verdict(input: &KeyEditorInput, target: &RecordTarget, strokes: &[String]) -> Verdict {
    let text = strokes.join(" ");
    let keys = match KeySequence::parse(&text) {
        Ok(keys) => keys,
        Err(error) => {
            return Verdict {
                keys: None,
                shown: [text.clone().into(), text.into()],
                refused: Some(reason_words(&RowReason::Key(error))),
                conflicts: Vec::new(),
                lines: Vec::new(),
            };
        }
    };
    let label: SharedString = hbs_ui::key_label(&keys.canonical()).into();
    let mut verdict = Verdict {
        keys: Some(keys.clone()),
        shown: [label.clone(), label],
        refused: None,
        conflicts: Vec::new(),
        lines: Vec::new(),
    };
    let edits = target.edits(keys.clone());
    let user = input.file.user.as_deref();
    let Ok(rows) = edited_rows(user, &edits) else {
        verdict.refused = Some(phrase(UiPhrase::new("Row not found", "행을 찾지 못함")));
        return verdict;
    };
    let table: EffectiveTable = effective(&input.catalog, Some(&rows));
    // The row the keys are written in: the changed row, or the last `bind` row.
    let written = match target {
        RecordTarget::User { row, .. } => row.row,
        RecordTarget::Add { .. } | RecordTarget::Default { .. } => RowRef {
            kind: RowKind::Bind,
            index: rows
                .rows
                .iter()
                .filter(|r| r.kind == RowKind::Bind)
                .count()
                .saturating_sub(1),
        },
    };
    let mut ours: Vec<usize> = Vec::new();
    let places = row_places(&input.catalog, &table, &rows);
    for (row, outcome) in rows.rows.iter().zip(table.rows()) {
        let at = RowRef {
            kind: row.kind,
            index: row.index,
        };
        let is_new_unbind = matches!(target, RecordTarget::Default { .. })
            && row.kind == RowKind::Unbind
            && row.index + 1
                == rows
                    .rows
                    .iter()
                    .filter(|r| r.kind == RowKind::Unbind)
                    .count();
        if at != written && !is_new_unbind {
            continue;
        }
        match outcome {
            RowOutcome::NotApplied { reason, .. } | RowOutcome::NoEffect { reason, .. } => {
                verdict.refused = Some(reason_words(reason));
                return verdict;
            }
            RowOutcome::Applied(_) => {}
        }
        if at == written {
            ours = places
                .get(&written)
                .cloned()
                .map(Iterator::collect)
                .unwrap_or_default();
        }
    }
    for conflict in table.conflicts() {
        let other = match (
            ours.contains(&conflict.first),
            ours.contains(&conflict.second),
        ) {
            (true, false) => conflict.second,
            (false, true) => conflict.first,
            _ => continue,
        };
        let Some(binding) = table.bindings().get(other) else {
            continue;
        };
        let word: Words = match conflict.kind {
            ConflictKind::Overridden => {
                phrase(UiPhrase::new("Overridden (user key)", "가려짐(사용자 키)"))
            }
            ConflictKind::SameKey => phrase(UiPhrase::new("Key conflict", "키 겹침")),
            ConflictKind::Prefix => phrase(UiPhrase::new(
                "Key conflict (1 s wait)",
                "키 겹침(대기 1초)",
            )),
            ConflictKind::Shadowed => shadowed_words(table.bindings()[conflict.first].context),
        };
        let title = title_of(input, &binding.action);
        let source = source_word(binding.source);
        let keys = hbs_ui::key_label(&binding.keys.canonical());
        let context = binding.context.name();
        verdict.conflicts.push(both(|lang| {
            format!(
                "{} · {} · {keys} · {context} · {}",
                in_language(&word, lang),
                in_language(&title, lang),
                source.text(lang)
            )
        }));
    }
    let decl = input.catalog.action(target.action().as_str());
    if decl.is_some_and(|decl| decl.passes_composition) && keys.strokes().len() > 1 {
        verdict
            .lines
            .push(KeyState::info(phrase(NOT_WHILE_COMPOSING)));
    }
    let canonical = keys.canonical();
    let in_shell = ours.iter().any(|at| {
        table
            .bindings()
            .get(*at)
            .is_some_and(|b| b.context == KeyContext::Shell)
    });
    if in_shell
        && (hbs_ui::EDIT_KEYS.contains(&canonical.as_str())
            || hbs_ui::AREA_EDIT_KEYS.contains(&canonical.as_str()))
    {
        verdict.lines.push(KeyState::info(phrase(FIELD_FIRST)));
    }
    verdict
}

/// The words of the key file's state when its user layer is not applied (`ux.md` 3 「키의
/// 낱말」, 파일); `None` when it is (a file read, no file, not read yet) or when the folders are
/// not known (that has its own words).
pub fn key_file_problem_in(lang: UiLanguage, file: &KeymapFile) -> Option<String> {
    let reason = match file {
        KeymapFile::NotRead | KeymapFile::Missing | KeymapFile::Read | KeymapFile::NoFolder(_) => {
            return None;
        }
        KeymapFile::Broken(broken) => match broken.excerpt() {
            Some(excerpt) => hbs_ui::ui_format!(
                lang,
                "Key file error: line {} column {} · {}",
                "키 파일 오류: {}줄 {}칸 · {}",
                excerpt.line,
                excerpt.column,
                excerpt.text
            ),
            None => hbs_ui::ui_format!(
                lang,
                "Key file error: {}",
                "키 파일 오류: {}",
                broken.detail()
            ),
        },
        KeymapFile::Unreadable(failure) => hbs_ui::ui_format!(
            lang,
            "Key file not read: {}",
            "키 파일을 읽지 못함: {}",
            crate::text::system_text_in(lang, failure)
        ),
        KeymapFile::TooLarge { size, limit } => hbs_ui::ui_format!(
            lang,
            "Key file too large: {size} bytes, limit {limit} bytes",
            "키 파일이 너무 큼: {size}바이트, 한도 {limit}바이트"
        ),
        KeymapFile::Refused(hbs_keymap::KeymapFileError::VersionMissing) => {
            lang.label("No version", "판 없음").to_owned()
        }
        KeymapFile::Refused(hbs_keymap::KeymapFileError::VersionUnknown { raw, .. }) => {
            hbs_ui::ui_format!(
                lang,
                "Value unknown to this version {raw}",
                "이 버전이 모르는 값 {raw}"
            )
        }
        KeymapFile::Refused(hbs_keymap::KeymapFileError::NotRows { kind, .. }) => {
            hbs_ui::ui_format!(lang, "Not rows: {}", "행의 꼴이 아님: {}", kind.as_str())
        }
        KeymapFile::Refused(hbs_keymap::KeymapFileError::TooManyRows { count, limit }) => {
            hbs_ui::ui_format!(
                lang,
                "Too many rows: {count}, limit {limit}",
                "행이 너무 많음: {count}개, 한도 {limit}개"
            )
        }
    };
    Some(hbs_ui::ui_format!(
        lang,
        "Unavailable (key file error) · {reason}",
        "쓸 수 없음(키 파일 오류) · {reason}"
    ))
}

/// The cause of a write of the key file that did not store its rows (`ux.md` 11: `저장하지 못함:
/// {원인}`): the system's text, `디스크의 키 파일이 바뀜`, or `여기서는 고칠 수 없음` for a row the
/// row patches cannot change (`hbs_files.md` 42, review KEY-N1 F3).
pub fn key_not_stored_in(lang: UiLanguage, refusal: &WriteRefusal) -> String {
    let cause = match refusal {
        WriteRefusal::Io(failure) => crate::text::system_text_in(lang, failure),
        WriteRefusal::ChangedOnDisk => lang
            .label("The key file changed on disk", "디스크의 키 파일이 바뀜")
            .to_owned(),
        WriteRefusal::Patch(error) => patch_words(lang, error),
        WriteRefusal::TooLarge { size, limit } => hbs_ui::ui_format!(
            lang,
            "Key file too large: {size} bytes, limit {limit} bytes",
            "키 파일이 너무 큼: {size}바이트, 한도 {limit}바이트"
        ),
        other => hbs_ui::ui_format!(
            lang,
            "Value unknown to this version {other:?}",
            "이 버전이 모르는 값 {other:?}"
        ),
    };
    hbs_ui::ui_format!(lang, "Could not save: {cause}", "저장하지 못함: {cause}")
}

/// Why the key file's model refused a write at once, as `저장하지 못함: {원인}` (`ux.md` 11).
pub fn write_error_in(lang: UiLanguage, error: &hbs_workspace::KeymapWriteError) -> String {
    use hbs_workspace::KeymapWriteError as E;
    let cause: String = match error {
        E::NotRead => lang.label("Searching", "찾는 중").to_owned(),
        E::Writing => lang.label("saving", "저장 중").to_owned(),
        E::FileNotUsable => lang.label("key file error", "키 파일 오류").to_owned(),
        E::ChangedOnDisk => lang
            .label("The key file changed on disk", "디스크의 키 파일이 바뀜")
            .to_owned(),
        E::NoSuchRow { .. } => lang.label("Row not found", "행을 찾지 못함").to_owned(),
        E::RowChanged { .. } => lang
            .label(
                "The row changed: choose it again",
                "행이 바뀌어 다시 고르기",
            )
            .to_owned(),
        E::TooManyRows { count, limit } => hbs_ui::ui_format!(
            lang,
            "Too many rows: {count}, limit {limit}",
            "행이 너무 많음: {count}개, 한도 {limit}개"
        ),
        E::Refused { reason, .. } => in_language(&reason_words(reason), lang).to_string(),
    };
    hbs_ui::ui_format!(lang, "Could not save: {cause}", "저장하지 못함: {cause}")
}

/// The words of a row patch's refusal (judgment J159 F6): `여기서는 고칠 수 없음` for a row the
/// patches cannot change in place (`hbs_files.md` 21, 42), and [ours] for the others, which a
/// write of the key editor meets only when the file is not what it read.
fn patch_words(lang: UiLanguage, error: &hbs_workspace::PatchError) -> String {
    use hbs_workspace::PatchError as P;
    match error {
        P::NotAScalar | P::NotATable => {
            lang.label("Cannot be edited here", "여기서는 고칠 수 없음")
        }
        P::NoSuchPath => lang.label("Row not found", "행을 찾지 못함"),
        P::KeyExists => lang.label("Entry already there", "항목이 이미 있음"),
        P::StaleTree => lang.label("The bytes are not those read", "읽은 내용과 맞지 않음"),
    }
    .to_owned()
}

/// The words of the key file's failed write (`ux.md` 11: `저장하지 못함: {원인}`), with its step and
/// a temporary file left behind in the form of the settings file's (judgment J159 F6) when the
/// model keeps the failure in full.
pub fn key_write_failed_in(
    lang: UiLanguage,
    refusal: &WriteRefusal,
    failure: Option<&SettingsWriteFailure>,
) -> String {
    match (refusal, failure) {
        (WriteRefusal::Io(io), Some(full)) if full.failure == *io => {
            crate::text::write_failure_text_in(lang, full)
        }
        _ => key_not_stored_in(lang, refusal),
    }
}

/// Whether `row` is still the file's row it was built from: its key file row, by place and
/// content (judgment J159 F2). A row of no file row is always.
pub fn row_still_there(input: &KeyEditorInput, row: &KeyRow) -> bool {
    let id = match &row.kind {
        KeyRowKind::Binding { user: Some(id), .. } | KeyRowKind::File { row: Some(id) } => id,
        _ => return true,
    };
    input
        .file
        .user
        .as_deref()
        .is_some_and(|user| user.rows.iter().any(|r| id.matches(r)))
}

/// The line before [키 없애기] of a user row with no `context` (judgment J159): the row binds the
/// key in every context its action declares, and the whole row goes.
pub fn whole_row_words(input: &KeyEditorInput, row: &KeyRow) -> Option<Words> {
    let KeyRowKind::Binding { user: Some(id), .. } = &row.kind else {
        return None;
    };
    if id.context.is_some() {
        return None;
    }
    let contexts = input
        .catalog
        .action(row.action.as_ref()?.as_str())?
        .contexts
        .iter()
        .map(|c| c.name())
        .collect::<Vec<_>>();
    if contexts.len() < 2 {
        return None;
    }
    let contexts = contexts.join(", ");
    Some(both(|lang| {
        hbs_ui::ui_format!(
            lang,
            "The whole row goes: its key in every context ({contexts})",
            "행 전체가 지워짐: 모든 문맥({contexts})의 키"
        )
    }))
}
