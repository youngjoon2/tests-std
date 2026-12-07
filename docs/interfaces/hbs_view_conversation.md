# 대화 패널 (계약 42)

에이전트 고르기와 띄우기 직전 확인을 보인다. 실행 파일과 격리 설정 및 미확인 상태를 표시한다. 입력은 기본 키트의 네 줄 TextArea와 IME 조합 규칙을 따른다. 첨부 칩은 파일·범위·기준 판, 권한 카드는 원래 선택지와 거부 이유를 보인다. 취소, 사용량, 턴 완료와 변경 검토 열기는 모델의 사건에서 갱신한다. Shift+Alt+A와 Shift+Alt+X는 대화 초점의 한 번 허용·거절이다.

모델과 사본은 [검토 계약](hbs_assist.md)을 따른다. 창과 실제 한글 입력은 소유자 확인 필요다.

칩에는 파일과 첨부 범위, 기준 판을 쓴다. 대화 입력은 네 줄이다. 재개할 때는 상대가 같은 id와 값을 여전히 제공하는 모델·모드만 적용한다.

## 대화 기록 (FX-UI2, 판정 96: FR-ALL-14, FR-GAP-8, FR-UXB-3)

기록은 메시지의 머리와 원문의 줄을 가상 목록으로 보인다. 각 줄은 패널의 실제 폭과 글꼴에 맞춰 감긴다. Tab으로 기록에 들어가 위·아래로 한 항목씩, Page Up·Page Down으로 열 항목씩 이동한다. Home과 End는 처음과 끝을 보인다. 새 항목은 끝을 보던 경우에만 따라가고 위로 올려 둔 위치는 유지한다. 사본은 표시 폭과 관계없이 원문 전체다. `a_long_answer_is_read_to_its_last_line_and_the_history_follows_the_newest_row` 시험이 이 동작을 확인한다.

### FX-UI3 · 기록이 영역의 남은 높이를 채운다 (판정 96, FX-AI 요청 2)

패널은 제 영역을 채우고(`size_full`), 대화 기록은 패널의 다른 줄(단추, 칩, 변경 요약 막대, 입력란, 사용량)이 남긴 높이를 채운다(`flex_1`). 영역이 다른 줄도 담지 못할 만큼 낮으면 기록은 `HISTORY_ROWS_MIN`(3, [출발점])행을 지킨다. 목록은 지금처럼 가상화한다: 보이는 행만 짓는다. 기본 오른쪽 영역과 옛 보조 영역에 복원된 배치 모두 같은 높이 규칙을 쓴다. 시험: `src/tests.rs`의 `the_history_fills_the_height_its_region_leaves`(400px와 900px 창의 기록 높이 차가 창 높이 차와 같고, 아주 낮은 창에서 세 행).

**FX-UI2d · 고른 행과 그 글의 복사(FR-UXB-13).** 기록에는 고른 행이 있다. 행을 누르면 그 행을 고르고 기록에 포커스를 준다. 포커스가 있으면 위·아래가 고른 행을 한 행씩 옮기고 기록이 그 행을 따라 스크롤한다(고른 행이 없으면 맨 위에 보이는 행에서 시작한다). Page Up·Page Down·Home은 지금처럼 그만큼 스크롤하고 그 맨 위 행을, End는 끝으로 가고 마지막 행을 고른다. 고른 행에는 선택 배경이 있고 `HISTORY_CHOSEN_SELECTOR`로 찾는다.
- Ctrl+C는 고른 행의 글을 복사한다. 메시지의 행(머리나 본문 줄의 한 조각)이면 그 메시지 본문 전체다. 창의 언어이고 72자 조각이 아니다. 본문이 비었으면 머리 글이다. 권한 요청 카드를 고르면 카드의 줄 전부다(제목, 종류, 대상, 도구 호출). 고른 행이 없으면 아무것도 복사하지 않는다.
- 대화가 바뀌어 기록을 다시 지을 때 고른 행은 같은 자리의 같은 행일 때만 남는다. 행이 밀리거나 빠졌으면 고른 행이 없어진다(다른 행을 대신 고르지 않는다).
- 시험: `src/tests.rs`의 `ctrl_c_copies_the_message_or_card_of_the_chosen_history_row`.

## FX-UI2b · 권한 카드의 대상, 세션 상태의 아이콘, 칩의 가린 필드 (판정 96)

- **권한 카드(FR-UXB-16).** 머리는 `권한 요청 · <도구의 제목>`이고 제목이 없으면 호출 ID를 쓴다. 대상 경로들을 한 줄에 쉼표로 구분해 표시한다. 그 줄의 툴팁에는 `종류 · <ACP 종류>`, 위치마다 `대상 · <경로>`, `도구 호출 · <id>`가 차례로 온다. 에이전트가 알리지 않은 종류와 위치는 `에이전트가 알리지 않음`이다.
- **세션 상태의 아이콘(FR-UXB-10).** `에이전트 세션 닫힘`은 Info, `에이전트 세션 여는 중`·`닫는 중`은 Refresh, 패널의 `쓸 수 없음(이유)`(세션과 에이전트의 거부)는 Warning 아이콘과 함께 그린다.
- **칩의 가린 필드(FR-UXB-32).** 가린 사본의 칩은 `가린 사본`이고 그 사본이 싣지 않은 키를 `가린 필드 · <키>, …`로 보인다(`AttachmentChoice::hidden`, `hidden_text`; 계약 42의 `hidden_fields`). 키를 읽지 못했으면 `가린 필드 · 알 수 없음`이다. 첨부 고르기 목록도 같은 낱말을 쓴다(`가린 사본 · 가린 필드 · …`). 전에는 칩이 `보호된 필드 생략`, 목록이 `보호 필드 가림`으로 같은 일에 두 낱말을 썼다.
- 시험: `src/tests.rs`의 `a_permission_card_shows_the_tool_title_kind_and_targets`, `the_session_state_words_have_an_icon`, `a_redacted_chip_names_its_hidden_fields`. 조립이 칩에 가린 필드를 싣는 것은 `hbstudio`의 `stage6`이 본다.

### FX-AI · step 범위와 열지 않은 파일의 칩 (판정 96 물결 3, FR-GAP-18)

- **칩의 값.** `AttachmentChoice`에 셋을 더했다. `step`(`StepLabel`: test의 제목, step의 제목(제목 없는 step은 `None`), 첫 줄과 끝 줄, 1부터 셈), `unopened`(탭으로 열지 않은 파일이면 연 폴더 안에서 그 파일의 폴더, 뿌리면 빈 글; 열린 문서는 `None`), `stale`(가져온 뒤에 그 원천이 바뀜).
- **칩의 글.** 칩은 한 줄이고 차례는 이름, 담는 것, 열지 않은 파일, 기준 판, 낡음, 가린 필드다.
  - 담는 것: step 범위면 `step 범위 · test <T> · step <S> · 줄 <a>–<b>` / `Step range · test <T> · step <S> · lines <a>–<b>`다. 한 줄이면 `줄 <a>` / `line <a>`, 제목 없는 step은 `step (제목 없음)` / `step (untitled)`다. `test`와 `step`은 스크립트 키워드라 두 언어에서 그대로다(ux 0절, O7). step 범위가 아니면 지금처럼 `가린 사본` 또는 `파일 전체`다.
  - 열지 않은 파일: `열지 않은 파일` / `Unopened file`, 폴더가 있으면 ` · <폴더>`.
  - 기준 판: `기준 판 <판>`. 무엇이 판인지는 조립이 정한다(`hbstudio.md`의 FX-AI 절).
  - 낡음: `stale`이면 Refresh 아이콘과 ux 3절의 신선도 낱말 `낡음` / `Stale`. 새 상태 낱말은 없다.
- **고르기 목록.** 행의 설명은 같은 낱말을 ` · `로 잇는다: `첨부됨 · 선택하여 제거`(고른 행), step 범위, 열지 않은 파일, `가린 사본 · 가린 필드 · …`(고르지 않은 가린 사본), `낡음`.
- `ConversationPanel::attached()`는 입력란 위의 칩, 곧 조립이 마지막에 준 목록이다.
- 시험: `src/tests.rs`의 `a_step_range_chip_shows_its_range_and_base_and_a_stale_one_says_so`. 조립이 칩을 짓고 사본을 보내는 것은 `hbstudio`의 `tests/fx_ai`가 본다.

#### FX-AI2 · 앞 턴의 사본을 이어 쓰는 칩 (소유자의 답 2026-11-26)

- **칩의 값.** `AttachmentChoice::carried`(`CarriedCopy`: `turn`, `stale`)는 다음 요청이 이어 쓸 앞 턴의 사본이다. 검토가 그 첨부의 바뀜을 아직 제안할 때만 있고, 다음 요청이 사본을 문서에서 만들면 `None`이다. `turn`은 그 사본을 남긴 턴(대화에서 1부터)이다. `stale`은 그 사본의 기준 판 뒤에 문서가 바뀌었다는 것이다.
- **칩의 글.** 담는 것 다음, 기준 판 앞에 `<k>턴의 사본` / `Copy of turn <k>`(`carried_text`)가 온다. 기준 판은 그 사본의 기준 판이다. `stale`이면 FX-AI의 낡음과 같은 Refresh 아이콘과 `낡음` / `Stale`이 붙는다(`shows_stale`, 둘 다 낡아도 한 번). 새 상태 낱말은 없다. 고르기 목록의 행은 그대로다.
- 시험: `src/tests.rs`의 `a_chip_names_the_earlier_turns_copy_it_carries_and_says_when_it_is_stale`. 조립이 그 값을 짓는 것은 `hbstudio`의 `tests/fx_ai2`가 본다.

#### 첨부 줄을 다시 잴 때 (꾸러미 FU3-FIX-B, 독립 리뷰 B-F3·C-F17)

- 첨부 줄은 칩의 너비와 글을 배경에서 잰다: 첨부가 바뀔 때, 창의 언어나 크기가 바뀔 때(꾸러미 BB2-FIX-UI F13). 가로 보기 칸은 보이는 칩만 짓는다.
- 다시 재는 동안 앞의 칩이 그대로 그려진다. 첨부가 있는 동안 줄이 사라지지 않고 기록 영역의 높이도 바뀌지 않는다. 첨부가 하나도 없게 되면 줄은 곧바로 비워진다. 앞에는 재기 전에 줄을 비워서, 재기가 끝날 때까지 그린 프레임에 칩이 없었다.
- 시험: `src/tests.rs`의 `the_attachment_strip_keeps_its_chips_and_follows_the_language_and_the_size`(바꾼 바로 뒤의 프레임에 칩이 있다, 언어를 바꾸면 칩의 낱말이 새 언어다, 크기를 키우면 칩이 새 너비다).

## FX-UI2c · 기록 안의 권한 카드, 변경 요약 막대 (판정 96)

- **권한 카드의 자리(ux 8.1, FR-UXB-16의 둘째 몫).** 대기 중인 권한 카드는 대화 기록 안, 그 도구의 자리에 그린다: 그 도구 호출을 알리는 마지막 행(계약 42의 `ConversationRow::tool_call`, 보통 그 권한 요청의 행) 바로 뒤다. 그 도구의 행이 기록 한도로 빠졌으면 기록 끝이다. 요청 한 건이 가상 목록의 한 행이다. 제목·대상·선택지 단추에 맞춰 행 높이를 정하고 같은 테두리로 감싼다. 꺼진 선택지는 이유와 함께 보인다. 카드는 결정되면 기록에서 빠지고 요청 행은 기록으로 남는다. 카드 줄은 `text:` 선택자로, 기록 영역은 `HISTORY_SELECTOR`로 찾는다. 키(Shift+Alt+A, Shift+Alt+X)와 카드 단추의 포커스는 그대로다.
- **변경 요약 막대(ux 8.1 [출발점], FR-UXB-17의 셋째 몫).** 턴이 남긴 변경 제안이 있으면 입력란 바로 위에 `변경 제안 · 파일 <n>개 · 줄 −<지움> +<넣음>` / `Proposed changes · <n> files · Lines −<removed> +<added>`와 [변경 검토 열기] / [Open change review] 단추(`ConversationAction::Review`)가 나온다. 비교하지 못한 파일이 있으면 ` · 비교하지 못한 파일 <k>개(줄 수 세지 않음)` / ` · <k> files not compared (lines not counted)`가 붙고, 비교한 파일이 없으면 줄 수를 쓰지 않는다. 수는 검토가 바뀔 때 배경에서 센다(계약 42의 `ReviewSnapshot::summary`). 제안이 없으면 막대가 없다. 그래서 컨트롤 줄의 [변경 검토]와 그 `쓸 수 없음(변경 제안 없음)`은 없앴다(같은 일의 단추가 둘이지 않게).
- 시험: `src/tests.rs`의 `a_permission_card_is_drawn_in_the_history_at_its_tools_place`, `a_permission_card_shows_the_tool_title_kind_and_targets`(두 카드를 기록의 끝과 처음에서 읽는다), `the_change_summary_bar_counts_the_proposal_and_opens_its_review`.

## AI 조작 카드 (계약 59, ADR 0045)

모델의 카드(`hbs_assist`의 `Assist::operations`, 「AI 조작」)를 그린다. 이 패널은 카드를 그리고 사람의 답을 모델에 줄 뿐이다: 실행 크레이트에 닿지 않는다(gate의 `reach` 규칙 그대로). 본문은 꾸러미 AIC-V가 썼다(`src/operations.rs`). 아래의 「꾸러미 AIC-V가 정한 것」이 그 글과 차이를 적는다.

```rust
pub enum ConversationAction { /* 앞의 갈래 그대로 */
    AnswerOperation(u64, hbs_assist::operate::CardAnswer),   // 카드 번호와 [허용] · [이 대화에서 늘 허용] · [거부]
    RevokeAllowed(&'static str) }                            // [거두기]: 늘 허용 목록의 동작 이름
impl ConversationPanel {
    pub fn show_operations(&mut self, snapshot: Arc<OperateSnapshot>, window, cx);   // 모델이 바뀔 때마다 패널이 부른다
}
```

- **자리(판정 AIC-V의 R4).** 카드는 대화 기록의 끝에, 카드의 차례로 그린다: 대화의 행과 그 자리를 찾은 권한 카드 뒤, 자리를 찾지 못한 권한 카드 뒤다. 까닭: 카드를 그 조작을 부른 도구 호출의 행에 잇는 id가 통로에 없다. 에이전트가 ACP로 알리는 도구 호출 id(`toolCallId`)는 MCP의 `tools/call`에도 통로의 `operate.request`에도 실리지 않으므로, 카드(`OperationCard`)는 대화의 어느 도구 호출인지 모른다. 카드의 줄마다 기록의 한 행이고 키트의 행 높이로 가상화한다. 권한 카드와 달리 끝난 카드도 기록에 남는다: 결과를 말하는 상태의 줄을 지닌 채.
- **줄.** 머리 `조작 <번호> · <제목>`(제목은 `hbs_assist.md`의 표. 그 두 언어의 짝은 이 크레이트가 지닌다), `등급 · <조회|바꿈|실행|벤치|안전 쪽>` / `Grade · <Look|Change|Run|Bench|Safe side>`, 인자의 줄(인자가 있을 때), 상태의 줄(ux 3절의 "AI 조작" 축 낱말과 아이콘, 승인이 있으면 ` · <"AI 조작 승인" 축 낱말>`). 끝난 카드의 결과는 그 상태의 줄이다: 결과의 낱말, 그 이유, 승인(`수행함 · 허용됨`, `수행하지 못함(무장 확인 취소) · 허용됨`). 사실(`facts`)의 줄(`수행함 · 실행 <engine_run>` 같은 것)은 없다(판정 AIC-V의 R5): 사실은 전송의 글이고 이 패널은 전송 필드 이름을 읽지 않는다. 사람은 조작의 결과를 앱의 그 화면(실행 패널, 결과 보기, 탭)에서 본다. 갈래와 낱말의 대응은 `hbs_assist.md`의 「상태의 낱말」이다. 쓸 수 없음은 `쓸 수 없음(<이유>)`이다. 카드 한도로 빠진 카드가 있으면(`OperateSnapshot::dropped`) 첫 카드 위에 그 수의 줄이 있다(기록 행의 빠진 수와 같은 꼴).
- **답.** `허용 기다림`인 카드는 [허용], [이 대화에서 늘 허용], [거부] 단추(`ConversationAction`의 새 갈래, 꾸러미 V가 더한다)를 단다. 키는 권한 카드와 같다(ux 8.1): 그 카드에 포커스가 있을 때 허용 `Shift+Alt+A`, 거부 `Shift+Alt+X`. 권한 카드와 조작 카드가 함께 기다리면 키는 포커스가 있는 카드의 것이다. 포커스가 없으면 아무것도 고르지 않는다 [출발점]. 기다림 넷(무장, 벤치 실행 확인, 실행 전 확인, 마법사)의 카드에는 단추가 없다: 답은 그 창에서 사람이 한다.
- **머리 아래 줄.** 통로를 쓸 수 없으면 `AI 조작 · 쓸 수 없음(<이유>)`(Warning), 설정 11이 켜져 있으면 `AI 조작 · 승인 없이 진행(설정 11)`(Warning)이 늘 보인다(ux 3절의 고정 문구).
- **늘 허용 목록.** `OperateSnapshot::allowed`의 동작마다 머리 아래 줄 `AI 조작 · 늘 허용(이 대화) · <제목>`(Info)과 [거두기] / [Revoke] 단추가 허용한 차례로 늘 보인다. 누르면 `ConversationAction`의 새 갈래(꾸러미 V가 더한다)가 나오고, 조립이 `Assist::revoke_allowed`를 부른다. 목록이 비면 줄이 없다(ux 8.1의 「늘 허용 목록」, 계약 59의 4.1절).
- **render.** 카드의 줄은 모델 스냅샷이 바뀔 때 짓고 render에서 짓지 않는다(기록 행과 같다). 카드 수에 비례해 그리지 않는다: 보이는 행만 짓는다.
- **복사.** Ctrl+C는 고른 행이 카드의 행이면 그 카드의 줄 전부다(권한 카드와 같다).
- 시험(꾸러미 V): 손 기준 `fixtures/s10/control/*.operate`의 `! card` 줄 차례를 모델 스냅샷(공개 필드 다섯을 손으로 지은 것)으로 그리고, 상태마다 낱말과 아이콘, 승인의 낱말, 답 단추의 유무, 키, 끝난 카드가 남는 것, 빠진 수, 늘 허용 목록의 줄과 [거두기]를 본다.

### 꾸러미 AIC-V가 정한 것

- **글.** 머리 `조작 <번호> · <제목>` / `Operation <n> · <title>`이고 제목은 동작 이름으로 동작의 표(`hbs_assist::operate::OPERATIONS`)의 그 행에서 읽는다. 등급 `등급 · 조회|바꿈|실행|벤치|안전 쪽` / `Grade · Look|Change|Run|Bench|Safe side`. 인자의 줄은 `hbs_assist.md`의 꼴 그대로이고(이름은 표의 철자, ` · `로 이음, 두 언어가 같다), 에이전트가 주지 않은 선택 인자는 없고 참·거짓은 `true` / `false`다. 닫힌 값(`format`, `key`, `target`, `action`)은 표의 철자(`junit`, `theme_mode`, `simulated`, `step_over` 같은 것)이고 설정의 `value`는 받은 글이나 정수 그대로다. 상태의 줄은 `ux.md` 3의 두 축이다: `<상태>[ · <승인>]`, 이유가 있는 낱말은 `(이유)` 자리에 그 이유(`거부됨(사람)`, `수행하지 못함(무장 확인 취소) · 허용됨`, `쓸 수 없음(<reason의 그 언어>)`). `거부됨`의 다섯 이유는 `ux.md` 3의 글이다. 끝난 카드의 상태의 줄이 그 결과다(낱말, 이유, 승인). 사실의 줄은 없다(위 「줄」). 단추 [허용] / [Allow], [이 대화에서 늘 허용] / [Always allow in this conversation], [거부] / [Refuse]는 한 행에 있다. 빠진 카드의 줄은 `생략된 조작 카드 · <n>` / `Omitted operation cards · <n>`(기록 행의 `생략된 대화 행 · <n>`과 같은 꼴)이고 첫 카드 위의 기록 행이다.
- **머리 아래 줄.** 패널의 맨 위, 모든 단계에서: 통로를 쓸 수 없으면 `AI 조작 · 쓸 수 없음(<이유>)`(`ChannelState::Unavailable`은 모델의 글, `Ended`는 `통로가 닫힘`, `통로 인증 실패`, `통로 규약 오류 <받은 이름>`, 파이프의 실패는 `통로가 닫힘: <시스템의 글>`(ux 3의 `통로가 닫힘` 행, 판정 AIC-V의 R6)), 설정 11이 켜지면 `AI 조작 · 승인 없이 진행(설정 11)`, 늘 허용한 동작마다 `AI 조작 · 늘 허용(이 대화) · <제목>`과 [거두기] / [Revoke]. `NotOpened`, `AwaitingServer`, `Open`은 줄이 없다. 늘 허용 줄의 제목은 동작 이름으로 동작의 표에서 읽는다: 그 동작의 카드가 한도로 다 빠진 뒤에도 제목이다.
  - 뒤에 바뀜(꾸러미 FU-GA, main `2dbda47`): 모델의 채널 스레드가 패닉으로 멈춘 통로도 `Ended(Io(패닉의 글))`이라 같은 꼴 `통로가 닫힘: <패닉의 글>`로 보인다([`hbs_assist.md`](hbs_assist.md)의 「통로의 답」). 그 전에는 `Ended(Closed)`라 `통로가 닫힘`만 보였다. 이 뷰가 그리는 길은 그대로다(`src/operations.rs`의 `end_text`는 주석만 그 경우를 적는다).
- **아이콘.** `ux.md` 3 「라벨의 아이콘」의 「대화 패널의 조작 카드」 행 그대로다. 상태의 줄의 첫 조각에 붙는다(`status:<아이콘>:<글>` 선택자).
- **키와 포커스.** Shift+Alt+A와 Shift+Alt+X는 답 단추에 포커스가 있는 조작 카드의 [허용]과 [거부]다. 아니면 선택지에 포커스가 있는 권한 카드, 또는 조작 카드가 기다리지 않을 때의 하나뿐인 권한 카드다(전과 같다). 두 종류가 함께 기다리고 포커스가 어느 카드에도 없으면 아무것도 고르지 않는다. 답 단추에서 Escape는 [거부]다. 처음 포커스(ux 8.1): 카드가 `허용 기다림`이 될 때 패널이 포커스를 지니고 다른 카드의 단추에 포커스가 없으면 그 카드의 [거부]가 포커스를 받는다. 패널 밖(편집기 같은 것)의 포커스는 가져오지 않는다. 포커스를 지닌 답 단추가 사라지면(답했거나 카드가 끝남) 기록이 포커스를 받는다.
- **render.** 카드의 줄과 머리 아래 줄은 `show_operations`(모델이 바뀔 때)와 화면 언어가 바뀔 때 짓는다. render는 지은 행을 가상 목록으로 그릴 뿐이다.
- **조립.** `hbstudio`의 대화 동작(`assembly_assist.rs`의 `chat`)이 `AnswerOperation`을 `Assist::answer_card`로, `RevokeAllowed`를 `Assist::revoke_allowed`로 그대로 넘긴다. 모델이 거부하면(`OperateError`) 그 까닭을 다른 거부처럼 대화 알림과 상태 표시줄로 두 언어로 보인다. 조작의 나머지 조립은 꾸러미 AIC-P다.
- **이 크레이트에서 보지 않는 것.** 그려진 `수행함` 카드: 그 결과(`Outcome::Performed`)의 사실은 `hbs_wire::RawJson`이라 이 크레이트가 짓지 않는다. `수행함`의 낱말은 낱말 함수로 보고, 그려진 카드는 AIC-P의 앱 시험이 실제 모델로 본다(판정 AIC-V의 R3).
- 시험: `src/operations/tests.rs`의 `every_card_line_of_the_references_is_the_state_line_the_panel_draws`(손 기준 열여덟 파일의 `! card` 줄 87), `each_state_line_has_both_languages_and_its_icon`, `a_card_is_drawn_with_its_head_grade_arguments_and_state_icon`, `every_argument_line_is_drawn_with_the_tables_spellings_in_both_languages`(인자가 있는 동작 모두), `only_a_card_waiting_for_approval_has_the_three_answers_and_they_answer_it`, `the_answer_keys_go_to_the_card_with_the_focus`, `ended_cards_stay_only_the_rows_in_view_are_built_and_dropped_cards_are_counted`, `the_lines_under_the_head_say_the_channel_and_setting_11`(`ticket-refused`, `hello-required`, `protocol-unsupported`의 `! conversation` 줄), `each_allowed_operation_has_its_line_and_revoke`(`kind-allowed`의 `! allowed` 줄, 카드가 다 빠진 뒤의 제목), `the_title_of_each_operation_is_the_contract_tables`(`hbs_assist.md`의 표, 서른다섯 동작), `the_argument_line_names_each_given_argument`, `ctrl_c_copies_the_lines_of_the_chosen_operation_card`. `hbstudio`의 `src/assembly_assist.rs`의 `an_operation_answer_and_a_revoke_reach_the_model_and_its_refusal_is_told`.

## 내용 화면 배치 (UIX-B)

대화 이력과 메시지 입력 영역에 구분선을 둔다. 대화 이력은 남은 높이를 차지하고 도구와 권한 요청은 해당 대화 위치에 표시한다.

## 패널 머리와 입력

조립은 ConversationPanel::header_tools로 에이전트와 새 대화, 더 보기 메뉴를 머리에 놓는다. 세션 선택지·첨부·닫기는 같은 모델 명령을 사용한다. 보내기와 키보드 제출은 입력을 받을 수 있는 대화의 같은 제출 사건을 보낸다.

사람의 발화 캡션은 `You` 또는 `나`이고 응답 캡션은 해당 발화가 들어올 때 모델이 기록한 제공자 이름이다. 대화를 닫거나 다음 제공자를 선택해도 지난 발화의 캡션을 유지한다. 첨부는 가로로 배치한 각진 칩이다. 변경 요약의 첫 글자는 바로 아래 메시지 입력란의 왼쪽 테와 같은 열에 놓인다. 이 버튼을 누르거나 포커스를 둔 채 Enter를 누르면 검토가 열린다. 툴팁에서 바뀐 파일과 줄 수를 읽는다. 메시지 입력란은 준비 상태와 응답 중 모두 공용 `TextArea`의 `EditorBackground`를 쓰며, 입력이 잠긴 동안에는 글과 테가 흐려진다. 입력 아래의 같은 자리에서 턴 상태에 따라 보내기 또는 정지를 실행한다.

권한 요청 카드는 기록의 해당 도구 위치에서 권한 요청과 도구 이름을 한 머리에 표시한다. 본문 크기의 굵은 제목, 흐린 대상 한 줄, 승인 선택지를 한 테두리가 감싼다. 대상 줄의 툴팁에는 경로 전문, 종류와 도구 호출 id가 있다. 복사는 카드의 전체 문구를 유지한다.

한국어 단계 범위 칩은 한 줄을 `9줄`, 여러 줄을 `4–5줄`로 표시한다.

## 꾸러미 FU3-UI: 권한 카드의 간격

권한 카드는 견본의 `.permcard`대로 안쪽 여백이 위아래 8 DIP, 좌우 10 DIP이고, 제목 줄, 대상 줄, 단추 줄 사이가 8 DIP다(UI 14 기준, 비례. 앞은 여백 7, 사이 3.5). 시험: `src/tests.rs`의 `a_permission_cards_lines_and_buttons_keep_the_mocks_spacing`.

## 꾸러미 BB3-FIX-UI: 첨부 줄은 첨부다 (BB3-UI F8)

- 첨부가 바뀐 바로 다음 프레임의 줄은 첨부와 같다(정직성 6).
  - 같은 언어와 크기에서 그려진 칩은 그 폭을 그대로 쓰고 자리만 다시 잡는다.
  - 새 칩은 넷(`CHIPS_MEASURED_AT_ONCE`)까지 그 갱신에서 잰다(칩마다 짧은 줄 일곱 이하). 그래서 첫 첨부는 폭 재기 전에도 보이고, 뗀 칩은 곧바로 사라진다.
  - 새 칩이 더 많으면(많은 칩의 언어나 크기를 바꿀 때) 백그라운드에서 잰다. 그동안은 아직 붙은 사본의 그려진 칩이 새 차례로 남고(B-F3), 뗀 칩은 남지 않는다.
- 시험: `src/tests.rs`의 `the_attachment_strip_is_the_attachments_in_the_frame_after_a_change`, `the_attachment_strip_keeps_its_chips_and_follows_the_language_and_the_size`.

## 계약 변경 KEY-C: 대화의 키 (ADR 0064, 0065)

- **상태.** 계약(KEY-C). 구현은 KEY-G1. **구현됨**: 선언은 `CONVERSATION_KEYS`(id, 키, 제목), 묶음 짓기는 `key_binding`이다.
- 지금의 묶음(`install_keymap`, 문맥 `HbsConversation`)은 기본 표의 선언이 된다. 동작 id와 정책([hbs_keymap.md](hbs_keymap.md) 12.1절): `AllowOnce` → `conversation.allow_once`(`shift-alt-a`), `RejectOnce` → `conversation.reject_once`(`shift-alt-x`). 둘 다 `자유`다. [허용]은 포커스가 있는 AI 조작 카드의 승인이나 권한 카드의 한 번 허용이고, 승인은 확인이 아니다: 승인된 벤치 조작도 사람의 창(무장 대화상자, 벤치 실행 확인, 연결 확인 창)을 그대로 기다리고 그 창에는 어떤 키도 AI도 답하지 못한다([ADR 0065](../adr/0065-keys-and-bench-safety.md)의 결정 4, ADR 0045의 B-12).
- `install_keymap`은 이 뷰의 선언과 gpui 묶음을 짓는 함수로 바뀐다. 등록은 조립의 적용 함수가 한다. [이 대화에서 늘 허용]에는 지금처럼 키가 없다.

## 꾸러미 UXR-VIS: 치수

- 간격과 높이는 키트의 이름 붙은 단계이고(`hbs_ui.md`의 「꾸러미 UXR-VIS」), 크레이트의 단위 시험 `dimension_literals`가 리터럴이 없음을 본다. 남은 치수는 이름 붙은 상수(폭, 목록·대화상자 높이, 표지의 모양)이고 그 시험의 예외 목록에 이유와 함께 있다.
- 권한 카드의 좌우 안쪽 여백은 Inset, 위아래와 사이는 Gap이다.

## 꾸러미 UXR-FLOW: 이유의 설정 열기

- 에이전트 단추 아래 이유 줄의 이유가 설정 하나로 고쳐지면(`HostMessage::setting`: 경로가 비었음, 파일이 없음, 파일이 아님) 줄 곁에 [설정 열기] / [Open setting]이 있고 `ConversationAction::OpenSetting(설정의 index)`를 낸다.
- 머리 아래 줄 `AI 조작 · 승인 없이 진행(설정 11)`에 [설정 열기]가 있고 `ConversationAction::OpenApprovalSetting`을 낸다.
- 두 단추는 설정 창의 그 항목을 열 뿐 값을 바꾸지 않는다(설정 11은 사람만 바꾼다, ADR 0045). 시험: `hbstudio`의 `tests/flow/actions.rs`.

## 계약 변경 UXR-C4: 기다리는 카드로 가기, 끊긴 세션의 기록, 닫은 대화, 새 대화의 알림 (ADR 0072의 결정 3)

- **상태.** 꾸러미 UXR-W3N이 구현했다(아래 「꾸러미 UXR-W3N」). 화면의 규칙은 `ux.md` 8.2절이다. 닫은 대화를 지니는 것과 끊긴 세션의 기록을 남기는 것은 `hbs_assist.md`의 「꾸러미 UXR-W3N」이다.
- **그대로인 것.** 카드의 답은 사람의 누름과 키뿐이다. 처음 포커스가 [거부]인 것, 기다림 넷(무장 확인, 벤치 실행 확인, 실행 전 확인, 마법사)의 카드에 단추가 없는 것, 승인의 단위(동작 하나), 늘 허용 목록의 줄과 [거두기].

### 기다리는 카드로 가기

- 새 명령 `대화: 기다리는 카드로 가기` / `Conversation: Go to the waiting card`다. 기본 키가 없고 사람이 키 파일로 줄 수 있다(키 정책 `자유`: 포커스만 옮긴다).
- 대화 패널을 보이고(닫힌 영역이면 연다) 답 단추가 있는 기다리는 카드 가운데 가장 오래 기다린 것을 기록에서 보이게 스크롤한 뒤 그 카드의 [거부](권한 카드는 거절 쪽 선택지)에 포커스를 둔다. 답하지 않는다: `ConversationAction`의 답 갈래를 내지 않는다.
- 대상은 `허용 기다림`의 조작 카드와 대기 중인 권한 카드다. 단추가 없는 기다림 넷은 대상이 아니다: 그 답은 그 창에서 한다.
- 꺼지는 이유: `쓸 수 없음(기다리는 카드 없음)` / `Unavailable (no card is waiting)`. 닫은 대화를 읽는 동안에는 지금 대화로 돌아온 뒤에 간다.
- 상태 표시줄의 신호 항목 「사람의 답을 기다림」(`ux.md` 1절)이 대화의 카드를 가리킬 때 그 누름도 이 동작이다.
- 표면: `ConversationPanel::focus_waiting_card(&mut self, window, cx) -> bool`(간 카드가 있었는가). 조립이 명령과 신호 항목에서 부른다.

### 끊긴 세션의 기록

- 세션이 닫히거나 끊겨도(에이전트 프로세스의 끝, 세션의 거부, 사람의 [세션 닫기]) 패널은 그 대화의 기록을 그대로 보인다: 대화의 행, 권한 카드가 남긴 요청 행, 조작 카드와 그 상태의 줄. 앞에는 `쓸 수 없음(이유)`만 그렸다.
- 머리 아래에 세션의 상태 줄이 늘 있다(`에이전트 세션 닫힘`과 그 이유, 아이콘은 「FX-UI2b」). 입력란, 보내기, 첨부 고르기, 카드의 답 단추는 `쓸 수 없음(에이전트 세션 닫힘)`으로 꺼진다. 기다리던 카드는 모델이 끝낸 상태로 보인다(끊긴 통로의 `철회됨`이나 `거부됨(이유)`. 이 패널이 상태를 짓지 않는다).
- 스크롤, 고른 행, 복사는 그대로 된다. 새 대화를 띄우면 그 대화는 닫은 대화가 된다.

### 닫은 대화

- 새 명령 `대화: 닫은 대화 열기` / `Conversation: Open a closed conversation`과 패널 머리 더 보기의 같은 항목이 고르기 목록을 연다. 행은 `<에이전트> · <시작 시각> UTC · 턴 <n>`이고 새것이 위다. 버린 것이 있으면 목록 끝에 `버린 닫은 대화 <n>개` / `<n> closed conversations dropped`(1이면 단수) 한 줄이 있다(고를 수 없는 행). 닫은 대화가 없으면 명령은 `쓸 수 없음(닫은 대화 없음)`이다.
- 고르면 패널이 그 대화를 읽기 전용으로 보인다.
  - 머리 아래 줄 `닫은 대화 · 읽기 전용 · <에이전트> · <시작 시각> UTC` / `Closed conversation · Read-only · <agent> · <start time> UTC`와 [지금 대화로] / [Back to the current conversation].
  - 기록: 그 대화가 닫힐 때 패널이 그리던 행과 카드다. 권한 카드는 요청과 그 결정의 행, 조작 카드는 머리·등급·인자·상태(승인 포함)의 줄.
  - 입력란, 보내기, 첨부 줄, 변경 요약 막대, 카드의 단추, 늘 허용의 [거두기]가 없다. 스크롤과 복사는 된다.
- **가린 값은 가린 채다.** 닫은 대화는 화면이 그렸던 글의 사본이다. 가린 사본의 칩이 싣지 않은 값, 조작의 사실, 가리기 전의 원문을 지니지 않으므로 읽기 전용 보기가 그것을 드러낼 길이 없다.
- **이어 하기는 없다.** 닫은 대화에서 요청을 보내거나 세션을 다시 여는 단추가 없다. 그 대화의 사본과 통로는 닫힐 때 없어졌다.
- **지금 대화와 섞지 않는다.** 읽는 동안 지금 대화의 카드가 기다리기 시작하면 신호 항목과 머리 아래 줄이 그것을 말하고, 「기다리는 카드로 가기」가 지금 대화로 돌아온다. 닫은 대화의 카드는 답 단추가 없어 답할 수 없다.
- **보관.** 이번 앱 실행의 메모리뿐이다. `CLOSED_CONVERSATIONS_KEPT`(8, [출발점], 모델의 코드 상수)개까지이고 넘으면 오래된 것부터 버리고 그 수를 센다. 디스크에 쓰지 않고, 다시 띄운 앱에는 없다. 대화 하나의 행 수는 지금의 기록 한도 그대로다.
- 표면: `ConversationPanel::show_closed(&mut self, closed: Arc<ClosedConversation>, window, cx)`와 `show_current`. `ClosedConversation`은 모델이 주는 불변 스냅샷이다(이름은 그 문서가 정한다). render는 지금처럼 지은 행을 가상 목록으로 그린다.

### 새 대화의 알림

- 띄우기 전 확인 화면(에이전트, MCP 서버의 사실, 격리 옵션)에, 검토가 아직 지닌 제안이 있으면 한 줄이 더해진다: `검토하지 않은 제안 <n>개를 버림` / `<n> unreviewed proposals are discarded`(1이면 단수, 아이콘 Warning). 수는 검토 목록의 행 수(조각과 새 파일)다. 제안이 없으면 줄이 없다. [띄우기]가 그 확인이다: 물음을 하나 더 띄우지 않는다.

### 시험 (구현 꾸러미)

- `src/tests.rs`, `src/operations/tests.rs`: 기다리는 카드 둘 가운데 오래된 것의 [거부]가 포커스를 받고 답이 나가지 않음, 카드가 없을 때의 이유, 닫힌 세션에서 행과 카드가 남고 입력과 단추가 이유와 함께 꺼짐, 닫은 대화의 읽기 전용 보기에 입력과 단추가 없고 머리 줄이 있음, 고르기 목록의 차례와 버린 수, 띄우기 전 확인의 버릴 수의 줄.
- 잡을 변이: 가는 동작이 [허용]에 포커스를 둠, 닫힌 세션에서 기록을 비움, 읽기 전용 보기에 답 단추를 그림, 버릴 제안이 있는데 줄이 없음.

## 꾸러미 UXR-W3N: 구현 (계약 변경 UXR-C4, ADR 0072의 묶음 N)

위 「계약 변경 UXR-C4」를 구현했다. 요구는 ACC-7.48(새 대화의 알림), ACC-7.49다. 코드는 `src/closed.rs`와 `src/lib.rs`다.

- **기다리는 카드로 가기.** 패널이 답 단추가 있는 기다리는 카드(`허용 기다림`의 조작 카드, 권한 카드)를 기다리기 시작한 차례로 센다(`track_waits`: 모델이 바뀔 때와 `show_operations`마다). `ConversationPanel::focus_waiting_card(window, cx) -> bool`이 닫은 대화를 읽는 중이면 지금 대화로 돌아온 뒤, 가장 먼저 기다린 카드의 행을 보이게 스크롤하고 조작 카드는 [거부], 권한 카드는 에이전트가 준 `reject_once` 선택지(꺼지지 않은 것)에 포커스를 둔다. 그런 선택지가 없는 권한 카드는 그 카드의 기록 행을 고르고 기록에 포커스를 둔다: 허용 쪽 단추에는 두지 않는다. 답을 내지 않는다. `waiting_cards()`가 수이고 조립의 가용성이 읽는다. 없을 때의 이유는 `NO_WAITING_CARD`(`기다리는 카드 없음`)다. 제목은 `GO_TO_WAITING_CARD`다.
- **끊긴 세션의 기록.** `Phase::Closed`와 `Phase::Unavailable`에서도 기록이 있으면 상태 줄과 에이전트 단추 아래에 생략된 행의 줄, 기록(`history_list`, 앞의 그리기를 메서드로 옮겼다), 꺼진 입력란과 `쓸 수 없음(에이전트 세션 닫힘)`의 [보내기]를 그린다(`closed_input`). 더 보기의 `첨부`도 같은 이유로 꺼진다. 기다리던 카드는 모델이 끝낸 상태로 보인다.
- **닫은 대화.** `open_closed_list(window, cx) -> bool`이 모델의 `closed_conversations()`를 고르기 목록(`Picker`)으로 연다: 행은 `closed_row_text`, 버린 것이 있으면 끝에 고를 수 없는 행 `dropped_closed_text`. 더 보기의 넷째 항목 `닫은 대화 열기`(`OPEN_CLOSED_ITEM`, 없으면 `쓸 수 없음(닫은 대화 없음)`으로 꺼짐)와 조립의 `대화: 닫은 대화 열기`(`OPEN_CLOSED_CONVERSATION`)가 부른다. 고르면 `show_closed(closed, window, cx)`가 읽기 전용으로 보인다: 머리 아래 `reading_text`의 줄과 [지금 대화로](`BACK_TO_CURRENT`, 포커스를 받음), 지금 대화에 기다리는 카드가 있으면 `지금 대화 · 사람의 답을 기다림 · {n}건` 줄, 생략된 행의 줄, 닫은 대화의 기록(`closed_history_lines`: 그 행과 조작 카드의 줄. `operations::closed_card_lines`). 입력란, 보내기, 첨부 줄, 변경 요약 막대, 카드의 단추, 머리 아래 늘 허용의 줄과 [거두기]가 없다. 읽는 동안 `Shift+Alt+A`/`Shift+Alt+X`는 아무 일도 하지 않는다. `show_current`가 돌아온다. Ctrl+C는 닫은 카드의 줄을 복사한다.
- **새 대화의 알림.** 띄우기 전 확인이 검토가 지닌 항목의 수(`ReviewSnapshot::entries`)를 `discard_text`의 줄(`Warning`)로 말한다. 없으면 줄이 없다.
- 시험: `src/tests/uxr_w3n.rs`. `the_way_to_the_waiting_card_focuses_the_oldest_refusal_and_answers_nothing`(권한 카드와 뒤에 온 조작 카드 가운데 권한 카드의 `reject_once`, 그 뒤 조작 카드의 [거부], [허용]에는 두지 않음, 낸 동작 없음, 없을 때 `false`), `an_ended_session_keeps_its_rows_and_turns_off_the_input`, `a_closed_conversation_is_read_only_from_the_list`(목록의 행, 머리 줄과 [지금 대화로], 입력과 보내기와 권한 카드가 없음, 키가 답하지 않음, 아홉째의 버린 수), `the_launch_says_how_many_unreviewed_proposals_it_discards`.
