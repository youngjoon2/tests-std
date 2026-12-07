//! The subscriptions of a session and the `device.event` messages they get (`hbs_sim.md` 21.2,
//! contract 29e; the meaning is `hbs_wire.md` 17.2, B1 to B17 and V1 to V6).
//!
//! A subscription is `u<k>`, `k` counting the subscriptions of the session from 1 in the order
//! they were opened; an ended one keeps its number, so no id is given twice (B2, H22). Each
//! one has its remaining credit and the `seq` of the last message made for it (0 before the
//! first, B10).
//!
//! The world's events reach this table through [`Streams::route`]: an event goes, as one item,
//! to every live subscription of its role that receives its reading (the event reading itself,
//! or the reading a produced stream `records`, H41), and is dropped when there is none (B5).
//! Items wait as pending items until the request that produced them is answered: before the
//! answer, [`Streams::messages`] makes them into messages, one per subscription and instant,
//! split at `EVENT_ITEMS_MAX` items, in the order (instant, subscription open order, emission
//! order) (V2). Only the last message of an instant carries the watermark (B15, H27). Each
//! message costs one credit of its subscription when it is sent ([`Streams::take_credit`]); the
//! serving loop waits for credit (V4). So between two requests nothing is pending.

use hbs_rpc::RawValue;
use hbs_schema::language::LocalizedText;
use hbs_schema::{ClockName, Name, Nanos, Origin, TimeInterval, human_text};
use hbs_sim::TwinEvent;
use hbs_wire::Known;
use hbs_wire::device::{Body, EVENT_ITEMS_MAX, Event, EventItem, Through, data_to_wire};

use crate::text;

/// One subscription (`hbs_sim.md` 21.2, "세션의 상태").
struct Subscription {
    /// `u<k>`.
    id: String,
    /// The device id it was opened on.
    device: String,
    /// The role of that device.
    role: Name,
    /// The stream as `device.subscribe` named it: an event reading or a produced stream.
    stream: Name,
    /// The event reading whose events it gets and the origin that reading declares. `None`
    /// for a stream that records no reading: it gets no item (H41).
    receives: Option<(Name, Origin)>,
    credit: u64,
    /// The `seq` of the last message made for it; 0 before the first.
    last_seq: u64,
    /// False once its device is closed (B3).
    live: bool,
}

/// One item that waits for its message: the subscription (its index, which is its open
/// order), the instant, and the item.
struct Pending {
    subscription: usize,
    at: Nanos,
    item: EventItem,
}

/// One message to send before the answer of the request that produced it, with the `params` of
/// the notification.
pub enum Outgoing {
    /// A `device.session_event`. It costs no credit.
    Session { params: Box<RawValue> },
    /// A `device.event`.
    Stream {
        /// The index of its subscription, whose credit it costs.
        subscription: usize,
        params: Box<RawValue>,
    },
}

/// What a new subscription is: the device and role it is opened on, the stream it names, and
/// the reading whose events it gets with that reading's origin.
pub struct NewSubscription {
    pub device: String,
    pub role: Name,
    pub stream: Name,
    pub receives: Option<(Name, Origin)>,
    pub credit: u64,
}

/// The subscriptions of one session and the items that wait for their messages.
pub struct Streams {
    /// In open order: the subscription at index `i` is `u<i + 1>`.
    subscriptions: Vec<Subscription>,
    /// The items produced by the request being answered, in the order they were produced.
    pending: Vec<Pending>,
}

impl Streams {
    pub fn new() -> Streams {
        Streams {
            subscriptions: Vec::new(),
            pending: Vec::new(),
        }
    }

    /// The live subscription with this id.
    fn live(&self, id: &str) -> Option<&Subscription> {
        self.subscriptions
            .iter()
            .find(|subscription| subscription.live && subscription.id == id)
    }

    /// The `seq` of the last message made for the live subscription `id`; `None` when no live
    /// subscription has that id.
    pub fn last_seq(&self, id: &str) -> Option<u64> {
        self.live(id).map(|subscription| subscription.last_seq)
    }

    /// The id of the live subscription of `stream` on `device`, if there is one (B4).
    pub fn live_on(&self, device: &str, stream: &Name) -> Option<&str> {
        self.subscriptions
            .iter()
            .find(|subscription| {
                subscription.live && subscription.device == device && subscription.stream == *stream
            })
            .map(|subscription| subscription.id.as_str())
    }

    /// The id the next subscription gets, without opening it; `None` when no number is left.
    pub fn next_id(&self) -> Option<String> {
        let opened = u64::try_from(self.subscriptions.len()).ok()?;
        Some(format!("u{}", opened.checked_add(1)?))
    }

    /// Opens a subscription with the id [`Streams::next_id`] gives. Nothing that came before
    /// reaches it (B5): pending items are only ever those of the request being answered, and
    /// `device.subscribe` produces none.
    pub fn open(&mut self, id: String, new: NewSubscription) {
        self.subscriptions.push(Subscription {
            id,
            device: new.device,
            role: new.role,
            stream: new.stream,
            receives: new.receives,
            credit: new.credit,
            last_seq: 0,
            live: true,
        });
    }

    /// Ends every subscription of `device` (B3, OD-P-3). Their ids are not given again.
    pub fn end_device(&mut self, device: &str) {
        for subscription in &mut self.subscriptions {
            if subscription.device == device {
                subscription.live = false;
            }
        }
    }

    /// Adds `credit` to the live subscription `id` (B7). A subscription that is not live and a
    /// sum above `u64` change nothing: the text says why (H25).
    pub fn add_credit(&mut self, id: &str, credit: u64) -> Result<(), LocalizedText> {
        let Some(subscription) = self
            .subscriptions
            .iter_mut()
            .find(|subscription| subscription.live && subscription.id == id)
        else {
            return Err(human_text!(
                "subscription {id} is not live",
                "살아 있지 않은 구독: {id}"
            ));
        };
        let Some(sum) = subscription.credit.checked_add(credit) else {
            let (has, most) = (subscription.credit, u64::MAX);
            return Err(human_text!(
                "credit {credit} more for subscription {id}, which has {has}, is above the largest \
                 credit {most}",
                "구독 {id}: credit {has}에 {credit}만큼 더하면 가장 큰 credit {most}보다 큼"
            ));
        };
        subscription.credit = sum;
        Ok(())
    }

    /// Takes one credit of the subscription at `index` for a message (B6). False when it has
    /// none: the message waits (V4).
    pub fn take_credit(&mut self, index: usize) -> bool {
        match self.subscriptions.get_mut(index) {
            Some(subscription) if subscription.credit > 0 => {
                subscription.credit -= 1;
                true
            }
            _ => false,
        }
    }

    /// Puts each event, as one item, on every live subscription that receives its reading;
    /// an event no live subscription receives is dropped (B5, H30). The item is
    /// `[at, at]` on clock `virtual` (V1), with the origin the reading declares and the fields
    /// the world gave, in its order. `Err` when a field has no wire form (H32): the world has
    /// changed already, and leaving the item out would remove evidence without a word.
    pub fn route(&mut self, events: Vec<TwinEvent>) -> Result<(), LocalizedText> {
        for event in events {
            let mut receivers = self
                .subscriptions
                .iter()
                .enumerate()
                .filter_map(|(index, subscription)| {
                    let (reading, origin) = subscription.receives.as_ref()?;
                    (subscription.live
                        && subscription.role == event.role
                        && *reading == event.reading)
                        .then_some((index, *origin))
                })
                .peekable();
            // Every receiver gets the item of one reading, so they share its origin.
            let Some(&(_, origin)) = receivers.peek() else {
                continue;
            };
            let item = event_item(&event, origin)?;
            for (index, _) in receivers {
                self.pending.push(Pending {
                    subscription: index,
                    at: event.at,
                    item: item.clone(),
                });
            }
        }
        Ok(())
    }

    /// Whether the request being answered produced an item for a live subscription.
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Forgets the pending items: the call that produced them is undone (a refused
    /// `sim.advance`, whose world is put back as it was).
    pub fn discard_pending(&mut self) {
        self.pending.clear();
    }

    /// The pending items as messages, in the order (instant, subscription open order, emission
    /// order) (V2): one message per subscription and instant, split at [`EVENT_ITEMS_MAX`]
    /// items, each with the next `seq` of its subscription (B10). The last message of an
    /// instant carries `through_ns` = that instant on clock `virtual` (B15); the messages
    /// before it in a split instant carry none (H27). Nothing is pending afterwards. `Err` when
    /// a message has no wire form; the session cannot go on.
    pub fn messages(&mut self) -> Result<Vec<Outgoing>, LocalizedText> {
        let mut pending = std::mem::take(&mut self.pending);
        // A stable sort: the items of one subscription and instant keep the order they were
        // produced in.
        pending.sort_by_key(|item| (item.at, item.subscription));
        let mut messages = Vec::new();
        let mut rest = pending.as_slice();
        while let Some(first) = rest.first() {
            let group = rest
                .iter()
                .take_while(|item| item.at == first.at && item.subscription == first.subscription)
                .count();
            let (instant, after) = rest.split_at(group);
            rest = after;
            let mut chunks = instant.chunks(EVENT_ITEMS_MAX).peekable();
            while let Some(chunk) = chunks.next() {
                let last = chunks.peek().is_none();
                messages.push(self.message(first.subscription, first.at, chunk, last)?);
            }
        }
        Ok(messages)
    }

    /// One message of the subscription at `index` with the items of `chunk`, all of the instant
    /// `at`; the watermark when it is the last message of that instant.
    fn message(
        &mut self,
        index: usize,
        at: Nanos,
        chunk: &[Pending],
        last: bool,
    ) -> Result<Outgoing, LocalizedText> {
        let Some(subscription) = self.subscriptions.get_mut(index) else {
            return Err(human_text!(
                "an item names subscription number {index}, which is not open",
                "열리지 않은 구독 번호를 가리키는 항목: {index}"
            ));
        };
        let Some(seq) = subscription.last_seq.checked_add(1) else {
            let (id, most) = (&subscription.id, u64::MAX);
            return Err(human_text!(
                "subscription {id} has no seq left after {most}",
                "구독 {id}: {most} 뒤에 남은 seq 없음"
            ));
        };
        let event = Event {
            subscription: subscription.id.clone(),
            seq,
            items: chunk.iter().map(|pending| pending.item.clone()).collect(),
            through: last.then_some(Through {
                ns: at.0,
                clock: Known::Known(ClockName::Virtual),
            }),
        };
        let params = event.encode().map_err(|error| {
            human_text!(
                |lang| "message {} of subscription {} cannot be written: {}",
                "구독 {1}의 {0}번째 메시지를 쓸 수 없음: {2}",
                seq,
                subscription.id,
                text::wire_error(&error).text(lang)
            )
        })?;
        subscription.last_seq = seq;
        Ok(Outgoing::Stream {
            subscription: index,
            params,
        })
    }
}

/// The item of one event: `[at, at]` on clock `virtual`, the declared origin, and the fields
/// as `data`.
fn event_item(event: &TwinEvent, origin: Origin) -> Result<EventItem, LocalizedText> {
    let mut data = Vec::with_capacity(event.fields.len());
    for field in &event.fields {
        let value = data_to_wire(&field.value).map_err(|error| {
            human_text!(
                |lang| "the value of field {} of event {}.{} at {} ns cannot be written: {}",
                "{3} ns의 사건 {1}.{2}에서 필드 {0}의 값을 쓸 수 없음: {4}",
                field.name.as_str(),
                event.role.as_str(),
                event.reading.as_str(),
                event.at.0,
                text::wire_error(&error).text(lang)
            )
        })?;
        data.push((field.name.as_str().to_owned(), value));
    }
    Ok(EventItem {
        t: TimeInterval {
            earliest: Some(event.at),
            latest: event.at,
        },
        clock: Known::Known(ClockName::Virtual),
        origin: Known::Known(origin),
        data,
    })
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Name, Nanos, Origin, Value};
    use hbs_sim::{TwinEvent, TwinValue};
    use hbs_wire::Known;
    use hbs_wire::device::{Body, EVENT_ITEMS_MAX, Event};

    use super::{NewSubscription, Outgoing, Streams};

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// A line of console `uart` at `at` ns with the text `text`.
    fn line(at: u64, text: &str) -> TwinEvent {
        TwinEvent {
            role: name("uart"),
            reading: name("line"),
            at: Nanos(at),
            fields: vec![TwinValue {
                name: name("text"),
                value: Value::Text(text.to_owned()),
                origin: Origin::Measured,
            }],
        }
    }

    /// Opens a subscription of `uart.<stream>` on `d1` that receives `uart.line`.
    fn open(streams: &mut Streams, stream: &str, credit: u64) -> String {
        let id = streams.next_id().unwrap();
        streams.open(
            id.clone(),
            NewSubscription {
                device: "d1".to_owned(),
                role: name("uart"),
                stream: name(stream),
                receives: Some((name("line"), Origin::Measured)),
                credit,
            },
        );
        id
    }

    /// The messages as (subscription, seq, texts of the items, watermark).
    fn read(streams: &mut Streams) -> Vec<(String, u64, Vec<String>, Option<u64>)> {
        streams
            .messages()
            .unwrap()
            .into_iter()
            .map(|outgoing| {
                let Outgoing::Stream { params, .. } = outgoing else {
                    panic!("a message of no subscription");
                };
                let event = Event::decode(&params).unwrap();
                assert!(event.unknown_fields.is_empty());
                let event = event.value;
                let texts = event
                    .items
                    .iter()
                    .map(|item| item.data[0].1.value.get().to_owned())
                    .collect();
                (
                    event.subscription,
                    event.seq,
                    texts,
                    event.through.map(|through| {
                        assert_eq!(through.clock, Known::Known(hbs_schema::ClockName::Virtual));
                        through.ns
                    }),
                )
            })
            .collect()
    }

    /// One instant with more items than one message holds is split in the order they were
    /// produced, and only its last message carries the watermark (H27); each message takes the
    /// next `seq`. The slips: a watermark on a message that does not hold the instant's last
    /// item (B15: "holds nothing back" would be false), a message over the item bound, items
    /// out of their order, a `seq` that is not the next one.
    #[test]
    fn an_instant_with_more_items_than_a_message_holds_is_split_and_only_its_last_message_carries_the_watermark()
     {
        let mut streams = Streams::new();
        let id = open(&mut streams, "line", 3);
        let count = EVENT_ITEMS_MAX * 2 + 1;
        let events: Vec<TwinEvent> = (0..count).map(|i| line(5, &i.to_string())).collect();
        streams.route(events).unwrap();
        let messages = read(&mut streams);
        let quoted = |i: usize| format!("\"{i}\"");
        assert_eq!(
            messages,
            vec![
                (
                    id.clone(),
                    1,
                    (0..EVENT_ITEMS_MAX).map(quoted).collect(),
                    None
                ),
                (
                    id.clone(),
                    2,
                    (EVENT_ITEMS_MAX..2 * EVENT_ITEMS_MAX).map(quoted).collect(),
                    None
                ),
                (id, 3, vec![quoted(2 * EVENT_ITEMS_MAX)], Some(5)),
            ]
        );
        assert!(!streams.has_pending());
    }

    /// The order is (instant, subscription open order, emission order), one message per
    /// subscription and instant (V2), whatever order the items were routed in; two
    /// subscriptions that receive one reading each get the item (H41). The slips: messages in
    /// routing order, one subscription's items of two instants in one message, an item given
    /// to one subscription only.
    #[test]
    fn messages_go_by_instant_then_subscription_open_order_then_emission_order() {
        let mut streams = Streams::new();
        let first = open(&mut streams, "line", 9);
        let second = open(&mut streams, "capture", 9);
        streams
            .route(vec![line(7, "a"), line(7, "b"), line(9, "c")])
            .unwrap();
        // Items routed later of an earlier instant still come first.
        streams.route(vec![line(3, "z")]).unwrap();
        let shown = |text: &str| vec![format!("\"{text}\"")];
        let both = |a: &str, b: &str| vec![format!("\"{a}\""), format!("\"{b}\"")];
        assert_eq!(
            read(&mut streams),
            vec![
                (first.clone(), 1, shown("z"), Some(3)),
                (second.clone(), 1, shown("z"), Some(3)),
                (first.clone(), 2, both("a", "b"), Some(7)),
                (second.clone(), 2, both("a", "b"), Some(7)),
                (first, 3, shown("c"), Some(9)),
                (second, 3, shown("c"), Some(9)),
            ]
        );
    }

    /// An ended subscription and a stream that records no reading get nothing, and an event of
    /// another reading or role goes nowhere (B5, H41). The slips: an item for a closed
    /// device's subscription, or for a stream without `records`.
    #[test]
    fn an_ended_subscription_and_a_stream_that_records_nothing_get_no_item() {
        let mut streams = Streams::new();
        let ended = open(&mut streams, "line", 1);
        streams.end_device("d1");
        let id = streams.next_id().unwrap();
        streams.open(
            id,
            NewSubscription {
                device: "d2".to_owned(),
                role: name("uart"),
                stream: name("silent"),
                receives: None,
                credit: 1,
            },
        );
        let mut other = line(1, "x");
        other.reading = name("number");
        let mut elsewhere = line(1, "y");
        elsewhere.role = name("bus");
        streams.route(vec![line(1, "a"), other, elsewhere]).unwrap();
        assert!(!streams.has_pending());
        assert!(streams.messages().unwrap().is_empty());
        assert_eq!(streams.last_seq(&ended), None, "not live");
        assert_eq!(streams.last_seq("u2"), Some(0), "the other one is live");
    }

    /// A credit that is not taken says why in both languages; the English is the text the stderr
    /// line carried before (`hbs_sim.md` 21.2, H25). The slips: a Korean template left as the
    /// English sentence, an English text changed on its way to the pair.
    #[test]
    fn a_refused_credit_says_why_in_both_languages() {
        let mut streams = Streams::new();
        let id = open(&mut streams, "line", 1);
        let above = streams.add_credit(&id, u64::MAX).unwrap_err();
        assert_eq!(
            above.english,
            format!(
                "credit {} more for subscription u1, which has 1, is above the largest credit {}",
                u64::MAX,
                u64::MAX
            )
        );
        let absent = streams.add_credit("u9", 1).unwrap_err();
        assert_eq!(absent.english, "subscription u9 is not live");
        for text in [above, absent] {
            crate::text::check::no_english_prose(&text.korean);
        }
    }

    /// Credit is taken one per message and only while there is some; a sum above `u64` and a
    /// subscription that is not live change nothing (H25). The ids count on after an ended
    /// subscription (B2). The slips: credit that goes below zero or wraps, a refused sum that
    /// still changes the credit, an id given twice.
    #[test]
    fn credit_is_taken_one_per_message_and_a_refused_credit_changes_nothing() {
        let mut streams = Streams::new();
        let id = open(&mut streams, "line", 0);
        assert_eq!(id, "u1");
        assert!(!streams.take_credit(0));
        streams.add_credit(&id, 1).unwrap();
        assert!(streams.add_credit(&id, u64::MAX).is_err());
        assert!(streams.add_credit("u2", 1).is_err());
        assert!(streams.take_credit(0));
        assert!(!streams.take_credit(0), "the refused sum added nothing");
        streams.end_device("d1");
        assert!(streams.add_credit(&id, 1).is_err(), "an ended subscription");
        assert_eq!(streams.next_id().as_deref(), Some("u2"));
        assert_eq!(streams.live_on("d1", &name("line")), None);
    }
}
