# UXR-W3N 보고
- rev: 24 | package: UXR-W3N | status: done
- branch: pkg/UXR-W3N | commit: 952280623cad1224cd0b41bbb3fce612ffe33d98 | gate: PASS

## 변경 요약
- **목표 1(변경 검토).** 했다. `hbs_view_review`: 선택이 검토를 따라간다(`follow_review`, `chosen_after`: 고른 항목의 정체 `ReviewSnapshot::entry_key`가 남으면 그 항목, 없으면 같은 자리, 끝이면 앞, 처음 얻으면 첫 항목, 포커스는 옮기지 않음). 상세는 고른 항목의 것만(`selected.or(Some(0))` 제거). 목록 줄 `{파일} · {줄 범위}`와 첫 표시(아이콘·낱말·`외 {n}`/`and {n} more`, `first_mark`). [원문 줄로 가기](`go_to_source`, `ReviewAction::GoToSource`, 꺼진 이유 `source_refusal`). [모두 거절]과 키가 셸 물음(`ReviewPrompt`, `answer_reject_all`, 처음 포커스·Escape [취소], 수가 바뀌면 버리지 않고 `ReviewAction::Notice`), 확인 뒤에만 `ReviewAction::RejectAll`. `review.reject_all` 정책 `confirmation-follows`. 위험 조각의 개별 확인은 그대로. 근거·시험: `crates/hbs_view_review/src/tests/uxr_w3n.rs` 다섯, 앱 `tests/uxr_w3n` 의 가짜 상대 시험.
- **목표 2(대화).** 했다. 띄우기 전 확인의 `검토하지 않은 제안 {n}개를 버림` 줄. `ConversationPanel::focus_waiting_card`(가장 먼저 기다린 카드의 거부 쪽 단추, 답하지 않음)와 상태 표시줄 신호의 같은 길. 설정 창 경로 항목의 [찾아보기…](`SettingsViewEvent::BrowseRequested`, `SettingsView::browsed`, 조립이 시스템 경로 창을 파일 하나로 열고 연결된 벤치면 기존 경고를 먼저). 끊긴 세션의 행과 카드가 남고 입력·보내기가 `쓸 수 없음(에이전트 세션 닫힘)`으로 꺼짐(`Assist::close`가 기록을 지우지 않음). 닫은 대화를 메모리에 8개까지(`ClosedConversation`, `CLOSED_CONVERSATIONS_KEPT`), 고르기 목록·읽기 전용 보기·[지금 대화로], 사실(facts)과 가리기 전 값 없음, 디스크에 쓰지 않음. 승인 단위는 그대로(조작 통로 동작 35 그대로). 근거·시험: `crates/hbs_view_conversation/src/tests/uxr_w3n.rs` 넷, `hbs_assist` 시험 넷, 앱 시험 셋.
- **목표 3(키 정책).** 했다. 새 명령 셋(`hbstudio.review.go_to_source`, `hbstudio.conversation.go_to_waiting_card`, `hbstudio.conversation.open_closed`, 모두 자유, 기본 키 없음)을 `hbs_keymap.md` 12.8절에 적고 `COMMAND_KEY_POLICIES`(138)와 손 사본 `fixtures/keys.rs`(FREE 123)에 등록. `review.reject_all`은 12.1절·`ACTIONS`에서 `확인이 뒤따름`.
- **목표 4(계약 문서).** `hbs_assist.md`, `hbs_view_review.md`, `hbs_view_conversation.md`, `hbs_view_settings.md`, `hbs_keymap.md`, `hbstudio.md`에 「꾸러미 UXR-W3N」을 적음.
- 그 밖: 권한 요청에 대한 사람의 답이 기록의 행 `권한 답함`/`Permission answered`로 남는다(닫은 대화가 "요청과 결정"을 보이게). 리뷰 탭(문서가 아닌 탭)에서 원문으로 뛸 때 그 문서의 캐럿 자리를 위치 이력에 남긴다(`remember_place_in`). 실행 설정의 이미지 파일 창과 에이전트 경로 창이 한 도우미(`one_file_window`)를 쓴다.
- GUI 실물 확인: 하지 않음. 장면 도구에 검토·대화 상태를 만드는 장면이 없고(가짜 에이전트 턴이 필요) 이번에 더하지 않았다. 창 없는 시험의 선택자로 닫았다. 소유자 확인 필요.

## 수용 기준별 근거
- ACC-7.48
  - 열면 첫 조각·[수락] 켜짐: `the_first_fragment_is_chosen_and_an_answer_chooses_the_next`, 앱 `the_review_and_the_waiting_card_with_a_stand_in_agent`.
  - 가운데 답→다음, 마지막→앞, 포커스 그대로: 같은 뷰 시험(포커스가 [거절]에 남음, 다른 파일 제안이 앞에 와도 같은 조각).
  - 한 파일 조각 셋의 줄 범위·표시 낱말: `the_list_lines_name_their_lines_and_their_first_mark`.
  - [원문 줄로 가기]가 그 줄로·위치 이력·새 파일은 이유와 함께 꺼짐: `go_to_source_names_the_documents_first_changed_line`, 앱 시험(5줄, `보기: 뒤로`로 1줄).
  - [모두 거절]과 키가 수를 든 물음, 확인 전 버리지 않음: `reject_all_asks_with_the_counts_before_anything_is_discarded`, `the_question_counts_fragments_and_new_files_in_each_language`, 앱 시험(셸 물음, Escape, 확인).
  - 물은 뒤 수가 바뀌면 버리지 않음: 같은 뷰 시험(Notice).
  - 새 대화 띄우기 전 확인의 버릴 수: `the_launch_says_how_many_unreviewed_proposals_it_discards`.
  - `review.reject_all` 정책 `확인이 뒤따름`: 뷰 시험의 `REVIEW_KEYS`, 조립의 카탈로그와 손 사본 비교 시험(기존, `fixtures/keys.rs` 갱신).
- ACC-7.49
  - 기다리는 카드로 가기: 닫힌 영역을 열고 패널 보임·오래된 카드의 거부 쪽·답 없음: `the_way_to_the_waiting_card_focuses_the_oldest_refusal_and_answers_nothing`, 앱 시험(오른쪽 영역을 닫은 뒤 명령, 권한 카드 그대로·Prompt 그대로).
  - 카드 없을 때 이유: 앱 `closed_conversations_are_read_in_this_run_only`(팔레트 `쓸 수 없음(기다리는 카드 없음)`), 뷰 시험의 `false`.
  - 끊긴 세션의 행·카드 남고 입력·답 단추 꺼짐: `an_ended_session_keeps_its_rows_and_turns_off_the_input`, `a_closed_conversation_keeps_what_was_drawn_and_not_the_facts`, `the_conversations_end_refuses_its_open_card_and_closes_the_channel`, 앱 시험 끝.
  - 닫은 대화가 목록에, 읽기 전용에 입력·답·이어 하기 없음, 가린 칩 가린 채: `a_closed_conversation_is_read_only_from_the_list`(칩 `가린 필드 · address`가 읽는 동안 그려지지 않음, 키가 답하지 않음), 앱 시험(팔레트로 열고 enter로 읽음).
  - 아홉째가 첫째를 버리고 수를 말함: `the_ninth_closed_conversation_drops_the_oldest_and_counts_it`, 뷰 시험(`버린 닫은 대화 1개`, 고를 수 없음).
  - 다시 띄운 앱에 없음, 대화 폴더 밖에 글 없음: `closed_conversations_are_read_in_this_run_only`(두 앱, 파일 훑기).
  - [찾아보기…]: `the_browse_button_writes_the_chosen_file_and_a_closed_window_changes_nothing`(파일 하나·`파일 선택`, 쓰임, 닫은 창은 바이트 그대로).
  - 조작 통로 동작 35 그대로: 같은 앱 시험의 `OPERATIONS.len() == 35`.
- 안전(기준 2): 답하지 않음(뷰·앱 시험), 확인 없이 버려지지 않음(뷰·앱 시험), 닫은 대화에서 아무것도 시작 안 함(읽는 동안 `Shift+Alt+A/X`가 동작을 내지 않음, 닫은 대화는 통로가 없음), 가린 값(닫은 사본에 facts 없음: `Debug` 글에 facts 문자열 없음, 칩 안 그림).
- 새 시험이 잡을 변이: 선택을 답한 뒤 지움 / 상세가 고른 것 없이 첫 조각 / 선택이 포커스를 가져감 / 줄 범위 뺌 / 표시 수 `외` 뺌 / 넣기 조각을 넣은 줄로 감 / 물음 없이 거절 / 수 바뀐 뒤 확인이 버림 / 정책 `free` 그대로 / 수 0을 말함·`1 fragments` / 가는 동작이 [허용]에 포커스 / 새 카드가 먼저 / 가는 동작이 답함 / 닫힌 세션이 기록을 비움 / 보내기가 켜짐 / 읽기 보기에 입력·답 단추 / 버린 수 숨김 / 띄우기가 말없이 버림 / 닫힌 사본이 facts를 지님 / close가 카드를 지움 / 결정이 기록에 없음 / 날짜 한 칸 어긋남·세기 윤년 / 아홉째가 새것을 버림 / 닫은 대화가 디스크나 다음 실행에 남음 / 폴더 창·여러 파일 창 / 닫은 창이 씀 / 동작 표가 늚.

## 설계 결정과 이유
- 항목의 정체 = (첨부 id, 조각 번호, 첫 바꿈의 기준 바이트 범위) / 새 파일은 카드 번호. 수락 뒤 검토가 다시 지어지면 뒤 조각의 범위가 옮겨질 수 있어 그때는 "같은 자리"로 간다(계약의 대체 규칙).
- 원문 줄: 기준 문서의 첫 바꿈의 첫 줄, 넣기만 하면 넣는 자리의 앞 줄(처음이면 1). 단계 범위 사본은 문서 전체 제안으로 바뀐 뒤라 문서 줄이다. 가린 사본은 그 사본의 줄 번호를 쓴다(줄 구조가 같다고 보았다, 기대 글 없이 감).
- 비교하지 못한 파일의 행에는 조각이 없어 [원문 줄로 가기]를 셋째 이유 `비교하지 못한 파일`로 끈다(계약에 없던 경우).
- 기다린 차례는 패널이 카드가 처음 보인 순서로 센다(모델에 시각이 없음). 거절 선택지가 없는 권한 카드는 허용 단추가 아니라 기록 행에 포커스.
- 닫은 대화의 카드는 `ClosedCard`(수행함은 승인만): `Outcome::Performed`의 facts를 이 계층에서 만들 수 없고, 지니지 않아야 해서.
- 시작 시각은 모델이 띄울 때 `SystemTime`으로 잡는다(모델 계층, 순수 아님). 꼴은 `utc_text`(손 값 시험).
- [찾아보기…]의 연결된 벤치 경고는 주 창의 셸 물음을 쓴다(다른 경로 창과 같은 길).

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- [원문 줄로 가기]의 셋째 꺼진 이유 `비교하지 못한 파일`(위).
- 권한 답의 새 행 `권한 답함`/`Permission answered`(계약의 "요청과 결정의 행"을 채우려고 더함).
- 읽는 동안 지금 대화의 기다림을 말하는 줄 `지금 대화 · 사람의 답을 기다림 · {n}건`(계약 "머리 아래 줄이 그것을 말하고"의 글을 지음).
- 리뷰 탭에서 원문으로 뛸 때 남기는 자리는 가려는 문서의 캐럿(탭이 열려 있을 때만). 열려 있지 않으면 남길 문서 자리가 없다.
- `검토: 열기`(팔레트)는 검토 목록에 키보드 포커스를 두지 않는다(앱 시험에서 직접 포커스를 줌). 앞부터의 동작이고 고치지 않았다.
- GUI 실물 그림 없음(위).

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/spec/ux.md` 8.2절: 구현됨. [원문 줄로 가기]의 셋째 이유 `비교하지 못한 파일`, 리뷰 탭에서 뛸 때 위치 이력에 남는 자리(가는 문서의 캐럿), 읽는 동안의 `지금 대화 · 사람의 답을 기다림 · {n}건` 줄, 더 보기의 `닫은 대화 열기`, 권한 답의 행 `권한 답함`. 11절: [찾아보기…]는 글 칸과 [기본값으로] 사이, 연결된 벤치면 주 창의 경로 창 경고를 먼저 거침.
- `docs/spec/requirements.md` ACC-7.48·7.49의 확인 칸.
- `docs/spec/glossary.md`: 새 글 `권한 답함`, `닫은 대화`, `읽기 전용`, `지금 대화로`, `버린 닫은 대화`, `외 {n}`, `제안을 모두 버림`.
- `docs/spec/functional-spec.md`: 검토의 선택·목록 줄·원문 줄로 가기·모두 거절의 물음, 기다리는 카드로 가기, 끊긴 세션, 닫은 대화, 에이전트 경로 찾아보기(크레이트: hbs_view_review, hbs_view_conversation, hbs_assist, hbs_view_settings, hbstudio).
- `docs/architecture/code-map/`: 새 파일 `crates/hbs_assist/src/closed.rs`, `crates/hbs_view_conversation/src/closed.rs`, `crates/hbstudio/src/assembly_w3n.rs`, 시험 `src/tests/uxr_w3n.rs`(review, conversation), `tests/uxr_w3n/mod.rs`. `assembly_run.rs`의 `one_file_window`.
- `crates/hbs_cli/tests/language_sources/grammar.rs`의 `every_open_window_is_made_by_the_kit` 주석(열기 창 목록)에 "설정 창의 에이전트 경로([찾아보기…], 실행 설정 이미지 창과 같은 도우미)"를 더할 것(범위 밖이라 고치지 않음, 수는 5 그대로).
- 설명서: 닫은 대화와 기다리는 카드로 가기.

## 리드에게 요청
1. 셋째 이유 `비교하지 못한 파일`, 새 행 `권한 답함`, 읽는 동안의 기다림 줄의 낱말 판정.
2. `utc_text`의 날짜 계산이 앱 쪽에 네 벌째(`hbs_cli::utc`, `hbs_view_bench::approval`, `hbs_cli::permits`)다. 순수 크레이트 하나로 모으는 후속 후보.
3. `검토: 열기`가 목록에 포커스를 두지 않는 것(검토 키가 곧바로 듣지 않음)을 후속으로 볼지.
4. GUI 실물 확인(검토 목록 줄, 모두 거절 물음, 닫은 대화 머리 줄, [찾아보기…])은 소유자 확인으로.
