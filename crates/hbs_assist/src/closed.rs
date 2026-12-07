//! The conversations closed in this run of the app (ADR 0072 decision 3, `ux.md` 8.2,
//! `hbs_view_conversation.md` 「계약 변경 UXR-C4」): a read-only copy of what the panel drew, kept
//! in memory only. A copy holds the rows and the operation cards as they were drawn: no
//! operation's facts, no attachment's text, no value before its redaction. Nothing is written to
//! disk; an app started again has none.

use crate::ConversationRow;
use crate::operate::{CardState, Operation, OperationCard, Outcome, Words};
use hbs_wire::operate::Approval;
use std::collections::VecDeque;
use std::sync::Arc;

/// How many closed conversations the model keeps ([출발점], `hbs_view_conversation.md`
/// 「닫은 대화」): the oldest goes first past it, and the count of those gone is kept.
pub const CLOSED_CONVERSATIONS_KEPT: usize = 8;

/// A card of a closed conversation as its lines were drawn: its number, its operation (the
/// arguments the agent gave, as the card showed them) and its state. A performed card keeps its
/// approval and not the facts the operation answered with.
#[derive(Clone, Debug)]
pub struct ClosedCard {
    pub number: u64,
    pub operation: Arc<Operation>,
    pub state: ClosedCardState,
    /// The card's own words of `쓸 수 없음(이유)` when it had them
    /// (`OperationCard::unavailable_clause`).
    pub unavailable_clause: Option<Words>,
}

/// The state a closed card shows.
#[derive(Clone, Debug)]
pub enum ClosedCardState {
    /// `수행함`, with the approval it was performed with.
    Performed(Approval),
    /// Any other state, as the card had it. Never a performed outcome: its facts stay behind.
    Other(CardState),
}

impl ClosedCard {
    /// The card of `card` without what the closed copy does not keep.
    fn of(card: &OperationCard) -> Self {
        let state = match &card.state {
            CardState::Ended(outcome) => match outcome.as_ref() {
                Outcome::Performed { approval, .. } => ClosedCardState::Performed(*approval),
                _ => ClosedCardState::Other(card.state.clone()),
            },
            other => ClosedCardState::Other(other.clone()),
        };
        Self {
            number: card.number,
            operation: card.operation.clone(),
            state,
            unavailable_clause: card.unavailable_clause.clone(),
        }
    }
}

/// One closed conversation: who it was with, when it began, how many requests it had, and what
/// the panel drew of it (its rows and its operation cards, with the counts the bounds dropped).
#[derive(Clone, Debug)]
pub struct ClosedConversation {
    /// The agent of the conversation, as its launch named it.
    pub agent: &'static str,
    /// When its launch was confirmed, in seconds since 1970-01-01 UTC.
    pub started_utc: i64,
    /// The requests it had.
    pub turns: u64,
    pub rows: Arc<VecDeque<ConversationRow>>,
    pub dropped_rows: u64,
    pub cards: Arc<[ClosedCard]>,
    pub dropped_cards: u64,
}

impl ClosedConversation {
    pub(crate) fn new(
        agent: &'static str,
        started_utc: i64,
        conversation: &crate::ConversationSnapshot,
        operations: &crate::operate::OperateSnapshot,
    ) -> Self {
        Self {
            agent,
            started_utc,
            turns: conversation.turns(),
            rows: conversation.rows.clone(),
            dropped_rows: conversation.dropped_rows,
            cards: operations.cards.iter().map(ClosedCard::of).collect(),
            dropped_cards: operations.dropped,
        }
    }
    /// When it began: `YYYY-MM-DD hh:mm:ss` of [`Self::started_utc`] (the panel adds ` UTC`).
    pub fn started_text(&self) -> String {
        utc_text(self.started_utc)
    }
}

/// The closed conversations, newest first, and how many the bound dropped.
#[derive(Clone, Debug, Default)]
pub struct ClosedConversations {
    pub conversations: Arc<[Arc<ClosedConversation>]>,
    pub dropped: u64,
}

/// The list the model keeps.
#[derive(Default)]
pub(crate) struct Kept {
    list: VecDeque<Arc<ClosedConversation>>,
    dropped: u64,
}

impl Kept {
    /// Keeps `closed` as the newest; past the bound the oldest goes and is counted.
    pub(crate) fn keep(&mut self, closed: ClosedConversation) {
        self.list.push_front(Arc::new(closed));
        while self.list.len() > CLOSED_CONVERSATIONS_KEPT {
            self.list.pop_back();
            self.dropped = self.dropped.saturating_add(1);
        }
    }
    pub(crate) fn snapshot(&self) -> ClosedConversations {
        ClosedConversations {
            conversations: self.list.iter().cloned().collect(),
            dropped: self.dropped,
        }
    }
}

/// `seconds` since 1970-01-01 UTC as `YYYY-MM-DD hh:mm:ss` (proleptic Gregorian calendar, by the
/// civil-from-days arithmetic of 400-year eras that start on March 1).
pub fn utc_text(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// The time now in seconds since 1970-01-01 UTC; a clock before 1970 is a negative count.
pub(crate) fn now_utc() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => -i64::try_from(before.duration().as_secs()).unwrap_or(i64::MAX),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hand values (the seconds of each date computed by hand from the days since 1970): the
    /// epoch, a leap day, the last second of a century year that is no leap year, a second
    /// before the epoch. Catches a month or a day off by one, the leap rule of the centuries and
    /// a rounding of the time before 1970.
    #[test]
    fn utc_text_is_the_civil_date_and_time_of_the_seconds() {
        assert_eq!(utc_text(0), "1970-01-01 00:00:00");
        // 2024-02-29 is day 19 782.
        assert_eq!(utc_text(19_782 * 86_400 + 3_723), "2024-02-29 01:02:03");
        // 2100-03-01 is day 47 541; the second before it is 2100-02-28 23:59:59.
        assert_eq!(utc_text(47_541 * 86_400 - 1), "2100-02-28 23:59:59");
        assert_eq!(utc_text(-1), "1969-12-31 23:59:59");
    }

    /// The ninth closed conversation drops the first and counts it; the newest is first.
    /// Catches a list that grows past eight, drops the newest, or forgets the count.
    #[test]
    fn the_ninth_closed_conversation_drops_the_oldest_and_counts_it() {
        let mut kept = Kept::default();
        let conversation = crate::ConversationSnapshot::closed();
        let operations = crate::operate::OperateSnapshot::closed();
        for start in 1..=9 {
            kept.keep(ClosedConversation::new(
                "Example",
                start,
                &conversation,
                &operations,
            ));
        }
        let list = kept.snapshot();
        assert_eq!(list.conversations.len(), CLOSED_CONVERSATIONS_KEPT);
        assert_eq!(list.dropped, 1);
        let starts: Vec<i64> = list.conversations.iter().map(|c| c.started_utc).collect();
        assert_eq!(starts, [9, 8, 7, 6, 5, 4, 3, 2]);
    }
}
