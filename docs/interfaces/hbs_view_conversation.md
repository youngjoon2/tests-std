# 대화 패널 (계약 42)

에이전트 고르기와 띄우기 직전 확인을 보인다. 실행 파일과 격리 설정 및 미확인 상태를 표시한다. 입력은 기본 키트의 네 줄 TextArea와 IME 조합 규칙을 따른다. 첨부 칩은 파일·범위·기준 판, 권한 카드는 원래 선택지와 거부 이유를 보인다. 취소, 사용량, 턴 완료와 변경 검토 열기는 모델의 사건에서 갱신한다. Shift+Alt+A와 Shift+Alt+X는 대화 초점의 한 번 허용·거절이다.

모델과 사본은 [검토 계약](hbs_assist.md)을 따른다. 창과 실제 한글 입력은 소유자 확인 필요다.

칩에는 파일과 첨부 범위, 기준 판을 쓴다. 대화 입력은 네 줄이다. 재개할 때는 상대가 같은 id와 값을 여전히 제공하는 모델·모드만 적용한다.

## 대화 기록 (FX-UI2, 판정 96: FR-ALL-14, FR-GAP-8, FR-UXB-3)

대화 기록의 행은 메시지가 아니라 메시지의 줄이다. 메시지마다 머리 글 한 행, 그 아래 본문의 줄마다 행이 있고, `HISTORY_LINE_CHARS`(72)자보다 긴 줄은 다음 행으로 이어진다. 모든 행은 높이가 같고(UI 글꼴 한 줄) 가상화한다. 행은 대화나 화면 언어가 바뀔 때 짓고 그리는 동안에는 짓지 않는다. 그래서 긴 답의 끝 줄까지 스크롤해 읽을 수 있다. 기록 영역은 Tab 차례에 있고, 포커스가 있으면 위·아래(한 행), Page Up·Page Down(10행), Home·End가 움직인다. 새 행이 오면 기록이 끝에 있었을 때(또는 다 보일 때)만 끝을 따라가고, 사람이 위로 올려 읽는 중이면 그 자리에 둔다. 좁은 패널에서 72자 한 행이 잘리는지는 소유자가 실제 화면에서 확인한다. 시험: `src/tests.rs`의 `a_long_answer_is_read_to_its_last_line_and_the_history_follows_the_newest_row`.

### FX-UI3 · 기록이 영역의 남은 높이를 채운다 (판정 96, FX-AI 요청 2)

패널은 제 영역을 채우고(`size_full`), 대화 기록은 패널의 다른 줄(단추, 칩, 변경 요약 막대, 입력란, 사용량)이 남긴 높이를 채운다(`flex_1`). 전에는 고정 320px라 보조 영역의 기본 높이(12rem)에서 다 보이지 않았다. 영역이 다른 줄도 담지 못할 만큼 낮으면 기록은 `HISTORY_ROWS_MIN`(3, [출발점])행을 지킨다. 목록은 지금처럼 가상화한다: 보이는 행만 짓는다. 보조 영역의 기본 높이는 그대로다. 시험: `src/tests.rs`의 `the_history_fills_the_height_its_region_leaves`(400px와 900px 창의 기록 높이 차가 창 높이 차와 같고, 아주 낮은 창에서 세 행).

**FX-UI2d · 고른 행과 그 글의 복사(FR-UXB-13).** 기록에는 고른 행이 있다. 행을 누르면 그 행을 고르고 기록에 포커스를 준다. 포커스가 있으면 위·아래가 고른 행을 한 행씩 옮기고 기록이 그 행을 따라 스크롤한다(고른 행이 없으면 맨 위에 보이는 행에서 시작한다). Page Up·Page Down·Home은 지금처럼 그만큼 스크롤하고 그 맨 위 행을, End는 끝으로 가고 마지막 행을 고른다. 고른 행에는 선택 배경이 있고 `HISTORY_CHOSEN_SELECTOR`로 찾는다.
- Ctrl+C는 고른 행의 글을 복사한다. 메시지의 행(머리나 본문 줄의 한 조각)이면 그 메시지 본문 전체다. 창의 언어이고 72자 조각이 아니다. 본문이 비었으면 머리 글이다. 권한 카드의 행(카드 줄이나 선택지)이면 카드의 줄 전부다(제목, 종류, 대상, 도구 호출). 고른 행이 없으면 아무것도 복사하지 않는다.
- 대화가 바뀌어 기록을 다시 지을 때 고른 행은 같은 자리의 같은 행일 때만 남는다. 행이 밀리거나 빠졌으면 고른 행이 없어진다(다른 행을 대신 고르지 않는다).
- 시험: `src/tests.rs`의 `ctrl_c_copies_the_message_or_card_of_the_chosen_history_row`.

## FX-UI2b · 권한 카드의 대상, 세션 상태의 아이콘, 칩의 가린 필드 (판정 96)

- **권한 카드(FR-UXB-16).** 카드의 머리는 도구의 제목이고(없으면 호출 id), 그 밑에 `종류 · <ACP 종류>`, 위치마다 `대상 · <경로>`, `도구 호출 · <id>`가 온다. 에이전트가 알리지 않은 종류와 위치는 `에이전트가 알리지 않음`이다.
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

## FX-UI2c · 기록 안의 권한 카드, 변경 요약 막대 (판정 96)

- **권한 카드의 자리(ux 8.1, FR-UXB-16의 둘째 몫).** 대기 중인 권한 카드는 대화 기록 안, 그 도구의 자리에 그린다: 그 도구 호출을 알리는 마지막 행(계약 42의 `ConversationRow::tool_call`, 보통 그 권한 요청의 행) 바로 뒤다. 그 도구의 행이 기록 한도로 빠졌으면 기록 끝이다. 카드의 줄(제목, 종류, 대상, 도구 호출)과 선택지마다 기록의 한 행이고, 선택지는 그 행의 단추다(꺼진 선택지는 곁에 이유). 그래서 기록의 모든 행은 단추가 드는 키트의 행 높이(`row_height`)이고 가상화한다. 카드는 결정되면 기록에서 빠지고 요청 행은 기록으로 남는다. 카드 줄은 `text:` 선택자로, 기록 영역은 `HISTORY_SELECTOR`로 찾는다. 키(Shift+Alt+A, Shift+Alt+X)와 카드 단추의 포커스는 그대로다.
- **변경 요약 막대(ux 8.1 [출발점], FR-UXB-17의 셋째 몫).** 턴이 남긴 변경 제안이 있으면 입력란 바로 위에 `변경 제안 · 파일 <n>개 · 줄 −<지움> +<넣음>` / `Proposed changes · <n> files · Lines −<removed> +<added>`와 [변경 검토 열기] / [Open change review] 단추(`ConversationAction::Review`)가 나온다. 비교하지 못한 파일이 있으면 ` · 비교하지 못한 파일 <k>개(줄 수 세지 않음)` / ` · <k> files not compared (lines not counted)`가 붙고, 비교한 파일이 없으면 줄 수를 쓰지 않는다. 수는 검토가 바뀔 때 배경에서 센다(계약 42의 `ReviewSnapshot::summary`). 제안이 없으면 막대가 없다. 그래서 컨트롤 줄의 [변경 검토]와 그 `쓸 수 없음(변경 제안 없음)`은 없앴다(같은 일의 단추가 둘이지 않게).
- 시험: `src/tests.rs`의 `a_permission_card_is_drawn_in_the_history_at_its_tools_place`, `a_permission_card_shows_the_tool_title_kind_and_targets`(두 카드를 기록의 끝과 처음에서 읽는다), `the_change_summary_bar_counts_the_proposal_and_opens_its_review`.
