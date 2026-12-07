//! Caller-driven conversation state. Only the owner of an opening or turn can finish it.
use super::*;
use crate::display::{CANCEL_REQUESTED, UNKNOWN, USER, stop};

#[derive(Clone, Debug)]
pub struct Turn(pub(crate) Arc<ReviewOrigin>);

#[derive(Clone, Debug)]
pub struct Choice {
    pub name: SharedString,
    pub id: String,
    pub kind: acp::OptionKind,
    pub disabled: Option<ConversationRow>,
}
#[derive(Clone, Debug)]
pub struct PermissionCard {
    pub token: acp::PermissionToken,
    /// The tool call id the agent gave the request.
    pub tool: SharedString,
    /// What the agent says the tool is and does it to, as the agent wrote it (FR-UXB-16): its
    /// title, its kind (the ACP spelling) and its locations. `None` and an empty list are what
    /// the agent did not say; the card says so rather than leaving them out.
    pub title: Option<SharedString>,
    pub kind: Option<SharedString>,
    pub locations: Option<Arc<[SharedString]>>,
    pub choices: Vec<Choice>,
}

impl LaunchTicket {
    fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Assist {
    fn is_session(&self, ticket: &LaunchTicket) -> bool {
        self.session
            .as_ref()
            .is_some_and(|current| current.same(ticket))
    }
    pub fn opened(&mut self, ticket: &LaunchTicket, cx: &mut Context<Self>) -> bool {
        let Phase::Opening(agent) = self.conversation.phase else {
            return false;
        };
        if !self.is_session(ticket) {
            return false;
        }
        self.phase(Phase::Ready(agent), cx);
        true
    }
    pub fn configuration(
        &mut self,
        ticket: &LaunchTicket,
        options: Option<Vec<acp::ConfigOption>>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.is_session(ticket) {
            return false;
        }
        Arc::make_mut(&mut self.conversation).config = options.map(Into::into);
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
        true
    }
    pub fn unavailable(&mut self, reason: HostMessage, cx: &mut Context<Self>) {
        // The conversation ends: its open operation card is refused and its channel closed
        // (contract 59, 5).
        self.close_operations(cx);
        self.session = None;
        self.turn = None;
        Arc::make_mut(&mut self.conversation).permissions = Arc::default();
        self.phase(Phase::Unavailable(reason), cx);
    }
    pub fn opening_failed(
        &mut self,
        ticket: &LaunchTicket,
        reason: HostMessage,
        cx: &mut Context<Self>,
    ) {
        if self.is_session(ticket) {
            self.unavailable(reason, cx);
        }
    }
    pub fn closing(&mut self, cx: &mut Context<Self>) {
        // The person closes the conversation: the cards and the channel end before the agent
        // (contract 59, 5; `channel-closed.operate`).
        self.close_operations(cx);
        self.turn = None;
        Arc::make_mut(&mut self.conversation).permissions = Arc::default();
        self.phase(Phase::Closing, cx);
    }
    /// The session is over. Its rows and operation cards stay readable until a new conversation
    /// is launched (ADR 0072, `ux.md` 8.2 「끊긴 세션」): what waited ended as the conversation's
    /// close ends it, its permission requests can no longer be answered, and its new files go.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.close_operations(cx);
        self.forget_proposals(cx);
        self.session = None;
        self.turn = None;
        let snapshot = Arc::make_mut(&mut self.conversation);
        snapshot.permissions = Arc::default();
        snapshot.config = None;
        self.phase(Phase::Closed, cx);
    }
    pub fn begin_prompt(&mut self, text: SharedString, cx: &mut Context<Self>) -> Option<Turn> {
        let Phase::Ready(agent) = self.conversation.phase else {
            return None;
        };
        if text.trim().is_empty() {
            return None;
        }
        let number = self.conversation.message_turn.checked_add(1)?;
        let turn = Turn(Arc::new(ReviewOrigin {
            agent_name: self.session.as_ref()?.1,
            turn: number,
        }));
        self.turn = Some(turn.clone());
        // The new files AI operations proposed stay: no copy carries them (contract 59, 4.4).
        self.set_review(ReviewSnapshot::default(), cx);
        let snapshot = Arc::make_mut(&mut self.conversation);
        snapshot.message_turn = number;
        snapshot.row(USER, text);
        snapshot.usage = None;
        self.phase(Phase::Prompt(agent), cx);
        Some(turn)
    }
    pub fn has_turn(&self, turn: &Turn) -> bool {
        self.turn
            .as_ref()
            .is_some_and(|active| Arc::ptr_eq(&active.0, &turn.0))
    }
    pub fn request_cancel(&mut self, turn: &Turn, cx: &mut Context<Self>) -> bool {
        let Phase::Prompt(agent) = self.conversation.phase else {
            return false;
        };
        if !self.has_turn(turn) {
            return false;
        }
        let snapshot = Arc::make_mut(&mut self.conversation);
        snapshot.row(CANCEL_REQUESTED, "");
        snapshot.permissions = Arc::default();
        self.phase(Phase::Cancelling(agent), cx);
        // The turn's operation that has not performed is refused (contract 59, 5).
        let turn = self.conversation.turns();
        self.cancel_operations(turn, cx);
        true
    }
    pub fn finish_turn(
        &mut self,
        turn: &Turn,
        reason: &acp::StopReason,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.has_turn(turn) {
            return false;
        }
        let (Phase::Prompt(agent) | Phase::Cancelling(agent)) = self.conversation.phase else {
            return false;
        };
        let caption = stop(reason);
        self.turn = None;
        // The turn's operation that has not begun to perform is refused (contract 59, 5).
        let number = self.conversation.turns();
        self.end_turn_operations(number, cx);
        let snapshot = Arc::make_mut(&mut self.conversation);
        snapshot.permissions = Arc::default();
        snapshot.row(caption, reason.as_str().to_owned());
        self.phase(Phase::Ready(agent), cx);
        true
    }
    pub fn observe_turn(
        &mut self,
        turn: &Turn,
        decoded: &acp::DisplayEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.has_turn(turn) {
            return false;
        }
        let pending = matches!(self.conversation.phase, Phase::Prompt(_));
        let snapshot = Arc::make_mut(&mut self.conversation);
        snapshot.update_display(decoded, turn.0.agent_name);
        if let acp::Event::Permission {
            permission,
            resolution: acp::Resolution::AwaitingDecision,
        } = decoded.event.as_ref()
            && pending
            && permission.kind.as_deref() != Some("execute")
            && !snapshot
                .permissions
                .iter()
                .any(|card| card.token == permission.token)
            && snapshot.permissions.len() < acp::MAX_PENDING_PERMISSIONS
        {
            let choices = permission
                .options
                .iter()
                .map(|o| {
                    let disabled = match &o.kind {
                        acp::OptionKind::AllowOnce | acp::OptionKind::RejectOnce => None,
                        acp::OptionKind::AllowAlways | acp::OptionKind::RejectAlways => {
                            Some(ConversationRow {
                                host: None,
                                stream: None,
                                turn: 0,
                                tool_call: None,
                                caption: Caption::new(
                                    "Studio cannot undo choices remembered by the agent",
                                    "에이전트가 기억한 선택을 Studio에서 되돌릴 수 없음",
                                ),
                                body: "".into(),
                            })
                        }
                        acp::OptionKind::Unknown(raw) => Some(ConversationRow {
                            host: None,
                            stream: None,
                            turn: 0,
                            tool_call: None,
                            caption: UNKNOWN,
                            body: raw.clone().into(),
                        }),
                    };
                    Choice {
                        name: o.name.clone().into(),
                        id: o.id.clone(),
                        kind: o.kind.clone(),
                        disabled,
                    }
                })
                .collect();
            Arc::make_mut(&mut snapshot.permissions).push(PermissionCard {
                token: permission.token,
                tool: permission.tool_call_id.clone().into(),
                title: permission.title.clone().map(Into::into),
                kind: permission.kind.clone().map(Into::into),
                locations: permission
                    .locations
                    .as_ref()
                    .map(|paths| paths.iter().cloned().map(SharedString::from).collect()),
                choices,
            });
        }
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
        true
    }
    pub fn decide(
        &mut self,
        turn: &Turn,
        token: acp::PermissionToken,
        id: &str,
        cx: &mut Context<Self>,
    ) -> Option<acp::Decision> {
        self.take_permission(turn, token, cx, |card| {
            let choice = card
                .choices
                .iter()
                .find(|o| o.id == id && o.disabled.is_none())?;
            Some(acp::Decision::Select(choice.id.clone()))
        })
    }
    /// Reject uses the protocol's cancel-turn behavior when the peer offered no reject-once.
    pub fn reject(
        &mut self,
        turn: &Turn,
        token: acp::PermissionToken,
        cx: &mut Context<Self>,
    ) -> Option<acp::Decision> {
        self.take_permission(turn, token, cx, |_| Some(acp::Decision::Reject))
    }
    fn take_permission(
        &mut self,
        turn: &Turn,
        token: acp::PermissionToken,
        cx: &mut Context<Self>,
        choice: impl FnOnce(&PermissionCard) -> Option<acp::Decision>,
    ) -> Option<acp::Decision> {
        if !self.has_turn(turn) || !matches!(self.conversation.phase, Phase::Prompt(_)) {
            return None;
        }
        let snapshot = Arc::make_mut(&mut self.conversation);
        let cards = Arc::make_mut(&mut snapshot.permissions);
        let pos = cards.iter().position(|card| card.token == token)?;
        let decision = choice(&cards[pos])?;
        let card = cards.remove(pos);
        // The person's answer stays in the history under the request (ADR 0072: a closed
        // conversation shows each request and its decision).
        let answer = match &decision {
            acp::Decision::Select(id) => card
                .choices
                .iter()
                .find(|choice| &choice.id == id)
                .map(|choice| choice.name.clone()),
            acp::Decision::Reject => None,
        };
        snapshot.answered(&card.tool, answer);
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
        Some(decision)
    }
}

impl ConversationSnapshot {
    pub(super) fn closed() -> Self {
        Self {
            phase: Phase::Closed,
            rows: Arc::new(VecDeque::new()),
            usage: None,
            permissions: Arc::default(),
            config: None,
            dropped_rows: 0,
            retained_bytes: 0,
            message_turn: 0,
        }
    }
}

impl Turn {
    pub(crate) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Assist {
    pub fn active_turn(&self) -> Option<Turn> {
        self.turn.clone()
    }
    pub fn owns_session(&self, ticket: &LaunchTicket) -> bool {
        self.is_session(ticket)
    }
    pub fn session_display(
        &mut self,
        ticket: &LaunchTicket,
        event: &acp::DisplayEvent,
        cx: &mut Context<Self>,
    ) {
        if self.is_session(ticket) {
            Arc::make_mut(&mut self.conversation).update_display(event, ticket.1);
            cx.emit(AssistEvent::ConversationChanged);
            cx.notify();
        }
    }
    pub fn note(&mut self, caption: Caption, text: String, cx: &mut Context<Self>) {
        Arc::make_mut(&mut self.conversation).row(caption, text);
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
    }
    pub fn host_note(&mut self, caption: Caption, message: HostMessage, cx: &mut Context<Self>) {
        Arc::make_mut(&mut self.conversation).host_row(caption, message);
        cx.emit(AssistEvent::ConversationChanged);
        cx.notify();
    }
    pub fn failed_turn(&mut self, turn: &Turn, why: String, cx: &mut Context<Self>) {
        self.failed_host_turn(turn, HostMessage::render(|_| why.clone()), cx);
    }
    pub fn failed_host_turn(&mut self, turn: &Turn, why: HostMessage, cx: &mut Context<Self>) {
        if !self.has_turn(turn) {
            return;
        }
        let agent = match self.conversation.phase {
            Phase::Prompt(a) | Phase::Cancelling(a) => a,
            _ => return,
        };
        self.turn = None;
        let number = self.conversation.turns();
        self.end_turn_operations(number, cx);
        Arc::make_mut(&mut self.conversation).permissions = Arc::default();
        self.host_note(Caption::new("Turn failed", "턴 실패"), why, cx);
        self.phase(Phase::Ready(agent), cx);
    }
    /// Publishes an in-progress proposal only while its originating request still owns the turn.
    pub fn publish_turn_review(
        &mut self,
        turn: &Turn,
        mut review: ReviewSnapshot,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.has_turn(turn) {
            return false;
        }
        review.origin = Some(*turn.0);
        self.set_review(review, cx);
        true
    }
    pub fn publish_review(
        &mut self,
        shown: &Arc<ReviewSnapshot>,
        review: ReviewSnapshot,
        cx: &mut Context<Self>,
    ) -> bool {
        if !Arc::ptr_eq(&self.review, shown) {
            return false;
        }
        self.set_review(review, cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, TestAppContext};

    /// FR-UXB-16: a permission card keeps what the tool is (its title and kind) and what it
    /// acts on (its locations), not only the call id. Catches a card of a bare `toolu_…`.
    #[gpui::test]
    fn a_permission_card_keeps_the_tool_title_kind_and_locations(cx: &mut TestAppContext) {
        let assist = cx.new(Assist::new);
        let mut decoder = acp::ReplayDecoder::new("example".into());
        let titled = decoder
            .event(include_str!(
                "../../../fixtures/s6/acp/titled-permission.json"
            ))
            .unwrap();
        let bare = decoder
            .event(
                include_str!("../../../fixtures/s6/acp/id-only-permission.json")
                    .replace("sample", "example")
                    .as_str(),
            )
            .unwrap();
        assist.update(cx, |model, cx| {
            let ticket = model
                .ask_to_launch(crate::tests::preview(Agent::Claude), cx)
                .unwrap();
            model.accept_launch(&ticket, cx).unwrap();
            assert!(model.opened(&ticket, cx));
            let t = model.begin_prompt("첫 글".into(), cx).unwrap();
            model.observe_turn(&t, &acp::DisplayEvent::decode(Arc::new(titled)), cx);
            model.observe_turn(&t, &acp::DisplayEvent::decode(Arc::new(bare)), cx);
            let cards = model.conversation().permissions.clone();
            assert_eq!(cards.len(), 2);
            assert_eq!(cards[0].tool.as_ref(), "toolu_EXAMPLE");
            assert_eq!(cards[0].title.as_deref(), Some("Edit example.hbt"));
            assert_eq!(cards[0].kind.as_deref(), Some("edit"));
            assert_eq!(
                cards[0]
                    .locations
                    .as_deref()
                    .map(|l| l.iter().map(|p| p.to_string()).collect::<Vec<_>>()),
                Some(vec![
                    r"C:\EXAMPLE\copies\example.hbt".to_owned(),
                    r"C:\EXAMPLE\copies\example.dut.toml".to_owned()
                ])
            );
            // What the agent did not say stays unsaid, not invented.
            assert_eq!(
                (
                    cards[1].title.clone(),
                    cards[1].kind.clone(),
                    cards[1].locations.clone()
                ),
                (None, None, None)
            );
        });
    }

    /// ux 8.1 (the permission card is at its tool's place, FR-UXB-16): the rows of a tool call
    /// and of its permission request name that call, and other rows name none, so a view can
    /// draw the pending card where the tool is in the history. Catches a tool report or a
    /// request row that loses its call, and a user row that takes one.
    #[gpui::test]
    fn the_rows_of_a_tool_call_and_its_permission_request_name_that_call(cx: &mut TestAppContext) {
        let assist = cx.new(Assist::new);
        let mut decoder = acp::ReplayDecoder::new("example".into());
        let events = [
            include_str!("../../../fixtures/s6/acp/titled-tool-call.json").to_owned(),
            include_str!("../../../fixtures/s6/acp/titled-permission.json").to_owned(),
            include_str!("../../../fixtures/s6/acp/id-only-permission.json")
                .replace("sample", "example"),
        ]
        .map(|json| decoder.event(&json).unwrap());
        assist.update(cx, |model, cx| {
            let ticket = model
                .ask_to_launch(crate::tests::preview(Agent::Claude), cx)
                .unwrap();
            model.accept_launch(&ticket, cx).unwrap();
            assert!(model.opened(&ticket, cx));
            let t = model.begin_prompt("첫 글".into(), cx).unwrap();
            for event in events {
                model.observe_turn(&t, &acp::DisplayEvent::decode(Arc::new(event)), cx);
            }
            let rows = model.conversation().rows.clone();
            let named = rows
                .iter()
                .map(|r| (r.caption.english, r.tool_call()))
                .collect::<Vec<_>>();
            assert_eq!(named[0], ("You", None));
            // The tool call's report rows, then its request, then the other call's request.
            assert!(
                named[1..named.len() - 2]
                    .iter()
                    .all(|(caption, tool)| *caption == "Agent report"
                        && *tool == Some("toolu_EXAMPLE")),
                "{named:?}"
            );
            assert_eq!(
                named[named.len() - 2..],
                [
                    ("Permission", Some("toolu_EXAMPLE")),
                    ("Permission", Some("example"))
                ]
            );
        });
    }

    /// Package UXR-W3N (ADR 0072: a closed conversation shows each permission request and its
    /// decision): the person's answer is a row of the history under the request, with the
    /// agent's name of the chosen option, or `거부` for a rejection; it names the request's tool
    /// call. Catches a decision that leaves no trace in the history and a rejection told as a
    /// choice.
    #[gpui::test]
    fn the_answer_to_a_permission_request_stays_in_the_history(cx: &mut TestAppContext) {
        let assist = cx.new(Assist::new);
        let mut decoder = acp::ReplayDecoder::new("example".into());
        let first = decoder
            .event(include_str!(
                "../../../fixtures/s6/acp/permission-model.json"
            ))
            .unwrap();
        let second = decoder
            .event(include_str!(
                "../../../fixtures/s6/acp/no-reject-model.json"
            ))
            .unwrap();
        assist.update(cx, |model, cx| {
            let ticket = model
                .ask_to_launch(crate::tests::preview(Agent::Claude), cx)
                .unwrap();
            model.accept_launch(&ticket, cx).unwrap();
            assert!(model.opened(&ticket, cx));
            let t = model.begin_prompt("첫 글".into(), cx).unwrap();
            model.observe_turn(&t, &acp::DisplayEvent::decode(Arc::new(first)), cx);
            let card = model.conversation().permissions[0].clone();
            let chosen = card.choices[0].clone();
            assert!(model.decide(&t, card.token, &chosen.id, cx).is_some());
            let rows = model.conversation().rows.clone();
            let answer = rows.back().unwrap();
            assert_eq!(answer.caption, crate::display::PERMISSION_ANSWERED);
            assert_eq!(answer.body, chosen.name);
            assert_eq!(answer.tool_call(), Some(card.tool.as_ref()));
            model.observe_turn(&t, &acp::DisplayEvent::decode(Arc::new(second)), cx);
            let next = model.conversation().permissions[0].clone();
            assert!(model.reject(&t, next.token, cx).is_some());
            let rows = model.conversation().rows.clone();
            let answer = rows.back().unwrap();
            assert_eq!(answer.caption, crate::display::PERMISSION_ANSWERED);
            assert_eq!(answer.body_in(Language::Korean).as_ref(), "거부");
            assert_eq!(answer.body_in(Language::English).as_ref(), "Rejected");
        });
    }

    #[gpui::test]
    fn only_the_current_turn_can_update_usage_answer_permissions_or_confirm_cancellation(
        cx: &mut TestAppContext,
    ) {
        let assist = cx.new(Assist::new);
        let mut decoder = acp::ReplayDecoder::new("example".into());
        let permission = decoder
            .event(include_str!(
                "../../../fixtures/s6/acp/permission-model.json"
            ))
            .unwrap();
        let usage = decoder
            .event(include_str!("../../../fixtures/s6/acp/usage-model.json"))
            .unwrap();
        assist.update(cx,|model,cx|{
            let ticket=model.ask_to_launch(crate::tests::preview(Agent::Claude),cx).unwrap();
            model.accept_launch(&ticket,cx).unwrap();
            assert!(model.opened(&ticket,cx));
            let t=model.begin_prompt("첫 글".into(),cx).unwrap();
            assert!(model.conversation().usage.is_none());
            assert!(model.observe_turn(&t,&acp::DisplayEvent::decode(Arc::new(usage)),cx));
            assert_eq!(model.conversation().usage.as_deref(),Some("11 / 100"));
            model.observe_turn(&t,&acp::DisplayEvent::decode(Arc::new(permission)),cx);
            let card=model.conversation().permissions[0].clone();
            assert_eq!(card.choices[1].name.as_ref(),"항상");
            assert!(card.choices[1].disabled.is_some());
            assert!(model.decide(&t,card.token,"b",cx).is_none());
            assert!(matches!(model.decide(&t,card.token,"a",cx),Some(acp::Decision::Select(id)) if id=="a"));
            assert!(model.decide(&t,card.token,"a",cx).is_none());
            let again=decoder.event(include_str!("../../../fixtures/s6/acp/no-reject-model.json")).unwrap();
            model.observe_turn(&t,&acp::DisplayEvent::decode(Arc::new(again)),cx);
            let next_card=model.conversation().permissions[0].clone();
            assert!(matches!(model.reject(&t,next_card.token,cx),Some(acp::Decision::Reject)));
            assert!(model.reject(&t,next_card.token,cx).is_none());
            assert!(model.request_cancel(&t,cx));
            assert!(!model.request_cancel(&t,cx));
            assert!(matches!(model.conversation().phase,Phase::Cancelling(_)));
            assert!(model.finish_turn(&t,&acp::StopReason::Cancelled,cx));
            let snapshot=model.conversation();let row=snapshot.rows.back().unwrap();
            assert_eq!((row.caption.english,row.caption.korean,row.body.as_ref()),("Cancelled","취소됨","cancelled"));
            let next=model.begin_prompt("다음".into(),cx).unwrap();
            assert!(model.conversation().usage.is_none());
            assert!(!model.finish_turn(&t,&acp::StopReason::Cancelled,cx));
            model.close(cx);
            assert!(!model.finish_turn(&next,&acp::StopReason::EndTurn,cx));
            assert!(!model.opened(&ticket,cx));
        });
    }
}
