//! What the kit knows of the system clipboard's text, for the availability of a paste
//! (BB3-UI F11).
//!
//! A clipboard read is an OS call on the UI thread that copies the whole clipboard and decodes an
//! image on it (gpui's Windows platform reads every text, image and file format it finds). The
//! menus, the palette and a tab switch ask whether a paste can run each time they are shown, so
//! they ask this module instead of the clipboard:
//!
//! - the kit's own writes say at once whether the clipboard holds text ([`write_text`]);
//! - an explicit paste reads the clipboard and notes what it found ([`paste_text`]);
//! - when a window of the app becomes active again another program may have written it: the
//!   kit forgets what it knew ([`forget`]), and the first ask after that reads the clipboard once
//!   ([`holds_text`]).
//!
//! While the app's window stays active nothing else writes the clipboard in the usual way of
//! working (copying in another program activates that program first). A program that writes it
//! without being activated is seen at the next activation or the next paste.
use gpui::{App, ClipboardItem, Global};
use std::cell::Cell;

/// `Some(holds text)` once known, `None` until the next read.
#[derive(Default)]
struct ClipboardText(Cell<Option<bool>>);
impl Global for ClipboardText {}

/// Keeps what the kit knows of the clipboard from now on. The document editor installs it; a
/// caller without one reads the clipboard at every ask.
pub fn install(cx: &mut App) {
    cx.default_global::<ClipboardText>();
}

/// Whether the clipboard holds text, as the kit last knew it. Not known since the window became
/// active again (or never read): the clipboard is read once, here, and the answer kept.
pub fn holds_text(cx: &App) -> bool {
    let known = cx.try_global::<ClipboardText>();
    if let Some(holds) = known.and_then(|known| known.0.get()) {
        return holds;
    }
    #[cfg(test)]
    tests::READS.set(tests::READS.get() + 1);
    let holds = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .is_some();
    if let Some(known) = known {
        known.0.set(Some(holds));
    }
    holds
}

/// Writes `text` to the clipboard; the clipboard then holds text unless `text` is empty.
pub fn write_text(text: String, cx: &mut App) {
    let holds = !text.is_empty();
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    cx.default_global::<ClipboardText>().0.set(Some(holds));
}

/// The clipboard's text for a paste the person asked for: a read of the clipboard, whose answer
/// the kit keeps.
pub fn paste_text(cx: &mut App) -> Option<String> {
    let text = cx.read_from_clipboard().and_then(|item| item.text());
    cx.default_global::<ClipboardText>()
        .0
        .set(Some(text.is_some()));
    text
}

/// Forgets what the kit knew: another program may have written the clipboard since (a window of
/// the app became active again).
pub fn forget(cx: &mut App) {
    cx.default_global::<ClipboardText>().0.set(None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    thread_local! {pub(super) static READS: Cell<usize> = const { Cell::new(0) }; }

    /// BB3-UI F11: asks for a paste's availability read the clipboard once until the kit forgets,
    /// and the kit's own writes and pastes say what the clipboard holds without another read.
    /// Catches an availability that reads the clipboard at every ask (one read per menu, palette
    /// and tab switch before), a write of the kit that leaves the old answer, and a forgotten
    /// answer that is never read again.
    #[gpui::test]
    fn the_kit_reads_the_clipboard_once_until_it_forgets(cx: &mut TestAppContext) {
        cx.update(|cx| {
            install(cx);
            READS.set(0);
            cx.write_to_clipboard(ClipboardItem::new_string("from another program".into()));
            for _ in 0..5 {
                assert!(holds_text(cx));
            }
            assert_eq!(READS.get(), 1);
            // Another program empties it while the window stays active: not seen until the
            // kit forgets.
            cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
            assert!(holds_text(cx));
            forget(cx);
            assert!(!holds_text(cx));
            assert_eq!(READS.get(), 2);
            write_text("copied in the app".into(), cx);
            assert!(holds_text(cx));
            write_text(String::new(), cx);
            assert!(!holds_text(cx));
            assert_eq!(READS.get(), 2);
            cx.write_to_clipboard(ClipboardItem::new_string("pasted".into()));
            assert_eq!(paste_text(cx).as_deref(), Some("pasted"));
            assert!(holds_text(cx));
            assert_eq!(READS.get(), 2);
        });
    }
}
