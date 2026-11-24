# S47-X 검토 (6단계, 렌즈 D: 화면과 모델, 두 언어)
- reviewed_commit: 6d48d88de32ced0732d5c2db74c4c1759ead17cb | base: ed4d3360181a265e3e1293c4e2dab4e354cfe306 | verdict: 수정 필요

## 수행한 검증

- 읽은 것: `AGENTS.md`(worktree와 같은 판), `brief.md`, `scope.txt`, `review-brief-6.md`, `plan-6.md`, `report-6.md`, `carry-5.md`, 판정 64·74·82~85절, ADR 0037(main 2f9b63b), `requirements.md`의 ACC-6.x와 main의 UI-14·UI-15·ACC-7.5·7.6, `ux.md` 3절(두 표)·5절·5.1절·8절·8.1절·11절, `quality-rules.md`의 ST-1, 렌즈 D 크레이트의 6단계 계약 글(`hbs_assist.md`, `hbs_view_conversation.md`, `hbs_view_review.md`, `hbs_view_command.md`, `hbs_view_settings.md`, `hbs_view_source.md`, `hbs_view_steps.md`, `hbs_shell.md`, `hbs_workspace.md`, `hbs_runs.md`, `hbs_view_bench.md`, `hbs_schema.md`, `hbstudio.md`).
- `git diff ed4d3360...6d48d88d`에서 렌즈 D의 파일을 끝까지 읽었다: `hbs_ui`, `hbs_shell`, `hbs_view_conversation`, `hbs_view_review`, `hbs_view_settings`, `hbs_view_steps`, `hbs_view_source`, `hbs_view_command`(author), `hbs_view_run`, `hbs_view_bench`, `hbs_view_packs`, `hbs_view_monitor`, `hbs_view_results`, `hbs_workspace`(settings, form/author, analysis의 ReviewContext, beside, derived), `hbs_runs`(reviewed_input, control, removal), `hbs_station`, `hbs_assist`(lib, session, display, review, review_state, proposal), `hbs_schema/src/language.rs`, `hbstudio`(assembly_assist, assembly_assist_review, assembly_author, assembly_register, assembly_selection, assembly_window, assembly_quit, inputs)와 그 시험. 화면 글을 내는 곳은 `hbs_agent/src/launch_line.rs`, `hbs_agent/src/acp/wire/display.rs`, `hbs_assist/src/peer.rs`까지 따라 읽었다.
- 대조: 새 화면의 모든 글 쌍을 ux 3절 두 표와 8.1절 문구에 견주었고, 쓸 수 없는 컨트롤마다 이유가 보이는지, 언어 전환 때 열린 선택 목록이 다시 그려지는지, render 안의 일·스냅샷 복제·가상화·폴링을 보았다.
- cargo, gate, GUI는 돌리지 않았다(지시). 어떤 파일도 고치지 않았다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| carry-5 C1 | 충족 | `RunSettingsFrame::confirm_label`, 모니터 `draft`의 `reason()`, 결과의 `ResultsViewError::Run`. 시험 셋이 두 번 감싼 글을 잡는다 |
| carry-5 C3 | 충족 | `명시 허용`, `이 버전이 모르는 값 {철자}`. `known_grant_and_unknown_pack_state_have_separate_labels` |
| carry-5 C4 | 충족 | 벤치 패널의 기록부 행 `통전 가능성 남음`, 읽기 실패의 `쓸 수 없음(…)`. `ledger_lists_saved_channel_names_…` |
| carry-5 C5 | 충족 | 상태 표시줄 세 선택기의 `· 쓸 수 없음(이유)`. stage4 시험 |
| carry-5 C6 | 충족(계약으로) | `hbs_view_bench.md`의 시각 없음 기록과 `나이 알 수 없음` 시험 |
| carry-5 2절(코드 몫, 83.3) | 충족 | `실행·디버그`, 선택기 오른쪽, `디버그:`·`팩:`·`벤치:` 이름, 문맥 키 표시(`debug_shortcuts_…`), 두 양식의 Escape(벤치 마법사의 Escape는 시험 없음, F10) |
| 대화 패널: 입력·한국어 조합 Enter | 충족 | `korean_composition_enter_and_shift_enter_…` |
| 대화 패널: 권한 카드·취소·사용량 `알 수 없음` | 부분 | 모델 시험은 있다. 사용량 글과 권한 키는 그린 결과를 보는 시험이 없다(F4, F10). 쓸 수 없는 에이전트의 이유가 ux 꼴이 아니다(F1) |
| 검토 뷰: 가상화·개별 확인·모두 수락의 위험 제외 | 부분 | 가상화와 개별 확인은 있다. 기준 판 뒤 바뀐 문서의 `낡음`이 없다(F5). 꺼진 단추의 이유가 없다(F6) |
| 다음 실행 확인 | 충족(표시는 F11) | `saved_current_input_opens_one_session_…`, `a_prompt_cannot_be_replayed_…`, `Runs::start`의 `ReviewRequired` |
| 작성 메뉴: 같은 길·키보드 | 충족 | 세 입구가 `open_author` 하나로 간다. `keyboard_authoring_from_empty_project_…` |
| 작성 메뉴: 쓸 수 없는 후보의 이유·DUT 한계 | 미충족 | 이유 글이 고정 어휘와 두 언어 규칙 밖이고(F3) 시험이 없다(F8) |
| 설정 10 `language` | 충족 | 비었으면 `en`, 즉시 반영, 모르는 값 원문 보존. `language_picker_changes_only_its_root_key_…` |
| 두 창과 열린 팔레트의 즉시 전환 | 부분 | 팔레트·설정 창·패널 제목은 된다(`choosing_language_updates_both_open_windows_…`). 대화의 첨부 선택 목록은 바뀌지 않는다(F9) |
| ux 3절 영어 열과 화면 글의 대조 | 미충족 | 표를 대조하는 시험은 어느 화면도 읽지 않는 목록을 본다. 검토 화면에 표와 다른 낱말이 있다(F2, F4) |
| 새 대화·검토 화면은 처음부터 두 언어(84.1) | 미충족 | 조립·작성·모델이 낸 한 언어 글과 Rust `Debug` 글이 그대로 보인다(F1, F2, F3) |
| 옮기지 않는 것, 기록에 언어 없음 | 충족 | 대화 본문·명령 철자·설정 값은 원문이다. 기록에 언어 필드가 없다 |
| ACC-6.6 | 소유자 몫 | 자동 몫은 위 행들이다 |

## 결함

F1 [주요] `crates/hbstudio/src/assembly_assist.rs` 127·143·174·266·274행, `crates/hbs_assist/src/peer.rs` 127~135행, `crates/hbs_view_conversation/src/lib.rs` 205~232행. 어긴 요구: ux 3절 "기능으로 가는 길이 없으면 숨기지 않고 이유와 함께 꺼 둔다", "쓸 수 없음(이유)", ux 8.1 "인증이 필요하면 `쓸 수 없음(벤더 CLI에서 로그인 필요)`", 판정 84.1(새 대화 화면은 처음부터 두 언어).
   실패 방식: 설정에 `claude_path`가 비어 있고 화면 언어가 `ko`일 때, 대화 패널의 `Claude` 단추는 켜져 있다. 누르면 패널 머리에 Rust `Debug` 글 `Input("ClaudePath · Unset · Unavailable(Empty)")` 꼴이 보인다(값이 있는 경로는 `Debug`가 역슬래시를 두 겹으로 바꿔 원문도 아니다). 기대는 처음부터 꺼진 단추와 그 언어의 `쓸 수 없음(이유)`다. 인증 거부로 열기가 실패하면 한국어 화면에도 `Claude · login required`(Codex는 `Codex · vendor CLI login required · {폴더}`)가 보인다. 기대는 `쓸 수 없음(벤더 CLI에서 로그인 필요)`와 그 영어 짝이다. 같은 자리에 `Registry unavailable`, `Conversation unavailable`, `Launch settings changed`, `Agent output ended`, `ConversationPlaceError`의 `Debug`가 언어와 상관없이 영어로 보인다.

F2 [주요] `crates/hbs_assist/src/review_state.rs` 30·46·48·57행, `crates/hbs_assist/src/display.rs` 112·113행, `crates/hbs_view_conversation/src/lib.rs` 291행. 어긴 요구: ux 3절 "같은 뜻에 다른 낱말을 쓰지 않고, 다른 뜻에 이 낱말을 쓰지 않는다", 판정 85.2의 두 열, `hbs_text` `CompareError::OverLimit`의 화면 글 계약(`쓸 수 없음(비교 한도를 넘음)`).
   실패 방식: (1) 풀리지 않은 명령 줄이 든 step 조각을 한국어로 보면 메모가 `미해석`이다. 고정 어휘는 `풀리지 않음`(영어 `Unresolved`)이다. 같은 갈래가 Error 심각도의 문법 진단(`proposal.rs`의 `Severity::Error | Severity::Unresolved`)에도 붙어, 문법 오류 조각도 `Unresolved`로 보인다. (2) 비교 한도를 넘은 문서는 `비교 한도 초과`/`Comparison limit exceeded`로 보인다. 기대는 `쓸 수 없음(비교 한도를 넘음)`이다. (3) 검사를 쓸 수 없을 때 `검사 쓸 수 없음`/`Analysis unavailable`이다. 기대는 `쓸 수 없음(이유)` 꼴이다. (4) `NoSelection`·`UnknownFragment`는 명령 패널의 낱말 `선택 없음`으로 보인다. (5) 에이전트 알림의 심각도 error·warning이 판정 축의 `오류`와 진단 축의 `경고`로 보인다. (6) 에이전트 세션을 여는 동안 실행 상태 축의 `세션 시작 중`이 보인다.

F3 [주요] `crates/hbs_workspace/src/form/author.rs` 84~125·504·513·642·659~666행, `crates/hbs_view_command/src/author.rs` 146~160·189·328·342·445·596~615행. 어긴 요구: ux 3절 "허용되지 않은 팩"(그 팩의 상태를 선언을 보이는 화면마다 고정 어휘로), `쓸 수 없음(이유)` 꼴, `hbs_view_command.md` 6단계 절 "선택한 편집의 원문과 거부 이유를 두 언어로 보이며", 계획 84절 반영 "한쪽 누락은 컴파일할 수 없고".
   실패 방식: 작성 목록에서 허용되지 않은 팩의 선언은 이유가 `not_enabled`, `changed`, `development`(기계 철자)로 보인다. 기대는 `허용 안 됨`, `허용 뒤 바뀜`, `개발 중`과 그 영어 짝이다. 한국어 화면에서 `Unresolved · {타입}`, `Missing capability · {그룹}`, `No selected pack`, 그룹 해석 실패의 `Debug`, 칸 검사의 `voltage · required`, `{이름} · {CatalogKind의 Debug}`, 편집 실패의 `Debug`가 영어로 보인다. 화면은 세 영어 글(`Invalid position` 등)만 글자 맞추기로 한국어로 바꾸고 나머지는 원문 영어로 내보낸다(`_ => r.to_owned()`, `other => other`). 작업공간의 영어 글이 한 글자만 바뀌어도 한국어 번역이 소리 없이 빠지고 컴파일도 시험도 잡지 않는다. 이유 글은 어느 언어에서도 `쓸 수 없음(이유)` 꼴이 아니다.

F4 [주요] `crates/hbs_schema/src/language.rs`, `crates/hbs_schema/tests/language/mod.rs`, `crates/hbs_view_conversation/src/lib.rs`, `crates/hbs_view_review/src/lib.rs`. 어긴 요구: 계획 84절 반영 "손으로 쓴 UX 표에서 올린 영어 열과 한국어 열을 각각 실제 표시 결과와 대조한다", 판정 84.5, `hbs_schema.md` 6단계 절, 계획 S6-CG 행의 "frame 기록", AGENTS 10(쓰지 않는 코드), 12절(동작이 깨지면 실패하는 시험).
   실패 방식: `StatusWord`와 `Phrase`를 읽는 제품 코드가 없다(작업공간 전체에서 그 시험만 쓴다). 화면은 `UiLanguage::label("…","…")`와 `hbs_assist::Caption`에 낱말을 따로 적는다. 그래서 `each_word_in_both_ux_tables_has_its_declared_translation`은 F2의 `미해석`처럼 화면이 표와 다른 낱말을 그려도 통과한다. 그 시험은 `BTreeSet`로 견주어 차례를 보지 않는데 보고는 "철자와 순서를 대조한다"고 적는다. 대화·검토 패널의 `frame()`은 그린 결과가 아니라 모델 스냅샷을 돌려줘, 사용량이 없을 때 `0 / 0`을 그리거나 영어 화면에 한국어 낱말을 그리는 변이를 어느 시험도 잡지 않는다. 한 언어에만 있는 글을 기계로 찾는 장치가 없다(F1·F3의 글이 그대로 지난다).

F5 [주요] `crates/hbstudio/src/assembly_assist_review.rs` 249·374·383·401행. 어긴 요구: ux 8절 "[요구] 제안의 기준 판 뒤에 문서가 바뀌었으면 제안은 '낡음'이다", `hbs_view_review.md` "낡은 판 … 근거를 보인다", 계획 S6-CG 행의 "낡음".
   실패 방식: 턴이 끝나 검토 행이 생긴 뒤 사용자가 그 테스트 파일을 편집기에서 고치면 검토 행은 그대로이고 `낡음`이 어디에도 없다. `select`에 넘기는 판이 첨부 때의 판(`a.base.revision`)이라 `ReviewRefusal::Stale`은 앱에서 생길 수 없다. 수락을 누르면 영어 알림 `Document revision changed`(검사 도중 바뀌었으면 `Review inputs changed`)만 나오고 행은 계속 수락할 수 있는 모양이다. 기대는 행이 `낡음`으로 보이고 수락이 이유와 함께 꺼지는 것이다.

F6 [주요] `crates/hbs_view_conversation/src/lib.rs` 362~412행, `crates/hbs_view_review/src/lib.rs` 222~240행. 어긴 요구: ux 3절 "쓸 수 없는 단추와 명령의 이유는 `쓸 수 없음(이유)` 꼴로 보인다"(carry-5 C5와 같은 규칙).
   실패 방식: 변경 제안이 없을 때 `변경 검토`/`Review changes`, 턴 중의 `첨부`/`Attachments`, 선택지가 없거나 턴 중의 `세션 선택지`/`Session options`, 위험 없는 조각이 남지 않았을 때 `모두 수락`/`Accept all`, 고른 행이 없을 때 `거절`/`Reject`는 이유 없이 꺼진다. 기대는 각 단추 옆의 `쓸 수 없음(이유)`다. 권한 카드의 "항상" 선택지는 이유를 보이지만 `쓸 수 없음(…)` 꼴이 아니다.

F7 [주요] `crates/hbs_assist/src/display.rs` 44~66·86~93행. 어긴 요구: 보고와 시험 이름이 주장하는 "온전한 메시지" 보관, ux 8.1의 본보기(에이전트 패널), AGENTS 12절.
   실패 방식: ACP는 한 답을 여러 `agent_message_chunk`로 보낸다(같은 `messageId`). 모델은 조각마다 대화 행 하나를 만든다(`messageId`는 해석하고 버린다). 한 턴의 답이 조각 300개로 오면 행 상한 256 때문에 그 턴의 사용자 입력 행과 답의 첫 조각 44개가 지워지고 `생략된 대화 행 · 45`가 보인다. 화면에는 `에이전트` 머리의 조각 행이 256개 늘어선다. 기대는 한 답이 한 메시지로 남는 것이다. `history_bounds_keep_whole_messages_and_the_previous_snapshot`은 행을 직접 넣어 조각 입력을 다루지 않아 이 동작을 잡지 못한다.

F8 [주요] `crates/hbstudio/tests/stage6/author.rs`. 어긴 요구: 계획 S6-G-AUTHOR 행의 검증("역할 동작·읽기, 엔진 키워드, 그룹·코드 명령 … 현재 쓸 수 없는 후보의 이유와 거부 뒤 동일한 원문, 한계·단위 오류"), ux 5절 "[요구] 범위는 DUT 프로필의 한계로 좁혀진다".
   실패 방식: 작성 시험은 DUT 프로필 없는 빈 프로젝트 하나뿐이다. 읽기(`expect`·`wait until`), 그룹·코드 명령, 쓸 수 없는 후보(허용되지 않은 팩, 없는 능력, 넣을 수 없는 위치)의 이유, DUT 한계를 넘는 값의 거부를 거치는 시험이 없다. 그래서 F3의 이유 글이 바뀌거나 빠지거나, 한계를 넘는 값이 적용되는 변이를 아무 시험도 잡지 않는다.

F9 [경미] `crates/hbs_view_conversation/src/lib.rs` 114~131행, `crates/hbs_view_conversation/src/chips.rs` 33~41·92~100행, `crates/hbs_view_command/src/author.rs` 108~113행. 어긴 요구: UI-14 "바꾸면 바로 반영", ux 5.1.
   실패 방식: 대화의 첨부 선택 목록을 연 채 언어를 바꾸면 자리 문구(`Choose an attachment`), 빈 문구, 행 메모(`Attached · select to remove`, `Driver declaration only`)가 앞 언어로 남는다. 작성 대화상자는 `UiAppearance`의 모든 알림(언어뿐 아니라 글꼴 크기, 테마, OS 밝기 모드)마다 고르기 목록을 새로 만들어, 쳐 둔 검색어와 강조한 행이 지워진다.

F10 [경미] `crates/hbs_view_review/src/lib.rs` 22~30행과 `src/tests.rs`, `crates/hbs_view_conversation/src/lib.rs` 17~22행, `crates/hbs_view_bench/src/setup.rs` 713~720행. 어긴 요구: AGENTS 12절, 계획 열린 결정 7, ux 8.1의 키 표.
   실패 방식: 검토 키(`alt-y`, `ctrl-alt-z`, `shift-alt-y`, `shift-alt-z`, `escape`)와 권한 키(`shift-alt-a`, `shift-alt-x`)를 누르는 시험이 없다. 검토 뷰 시험은 메서드를 직접 부르고 키맵을 설치하지 않는다. `모두 수락`을 `alt-y`에 묶는 변이, 권한 키가 둘 이상의 카드에서 초점 카드를 고르지 못하는 변이가 지난다. 벤치 마법사의 Escape와 검토 대기가 아닐 때 실행 설정의 Escape도 시험이 없다. ux 8.1의 `검토 열기 Ctrl+Shift+R`은 묶이지 않았다([출발점]).

F11 [경미] `crates/hbstudio/src/assembly_assist_review.rs` 153~210행. 어긴 요구: ux 8절 "전원 넣는 줄이 늘거나 설정값이 오른 제안을 반영했으면, 다음 실행 전에 그 줄들을 한 번 나열해 확인받는다", 정직성 규칙 1.
   실패 방식: 위험이 문서에 하나라도 있으면 그 수락의 바뀐 줄 전부가 그 위험 낱말로 나열된다(`Impact`의 자리 정보를 쓰지 않는다). 통전 줄과 `wait` 줄을 함께 바꾼 조각은 `wait` 줄에도 `전원 넣는 동작 증가`가 붙고, 두 위험이 함께 있으면 같은 줄이 두 번 나온다. 기대는 그 위험을 낸 줄에만 그 낱말이 붙는 것이다.

F12 [경미] `crates/hbs_view_conversation/src/lib.rs` 418~440행과 `docs/interfaces/hbs_view_conversation.md`, `crates/hbstudio/src/assembly_assist.rs` 203행. 어긴 요구: `hbs_view_conversation.md` "첨부 칩은 파일·범위·기준 판", "네 줄 TextArea", ux 8.1 "[요구] 마지막 선택은 에이전트별 UI 상태다"와 ST-1.
   실패 방식: 첨부 칩은 파일 이름(벤치는 가림 메모)만 보이고 범위와 기준 판이 없다. 입력란은 다섯 줄이다. 세션 선택지를 고른 뒤 대화를 닫고 같은 에이전트로 다시 열면 마지막 모델·모드가 어디에도 남지 않는다. 보고의 "남은 것"에도 없다.

F13 [경미] `crates/hbs_workspace/src/form/author.rs` 401~412행, `crates/hbs_view_command/src/author.rs` 507~515행. 어긴 요구: 정직성 규칙 2·6, ux 3절 "없는 값은 … 맞는 것으로 보인다".
   실패 방식: 역할에 그 종류의 한계가 선언되지 않은 경우(`Unbound`), 프로필에 그 역할이 없는 경우, 프로필을 고르지 않은 경우, 그룹 안의 경우가 모두 `DUT 한계 · {종류} · 알 수 없음`으로 같게 보인다. 선언이 없음을 아는 경우와 모르는 경우가 구별되지 않는다.

F14 [경미] `crates/hbs_view_conversation/src/lib.rs` 315~327행. 어긴 요구: AGENTS 11절 "행은 높이가 고정이고 가상화한다".
   실패 방식: 대화 이력은 `uniform_list`인데 행 높이가 고정이 아니다. 본문은 여러 줄(에이전트 보고의 diff `경로\n앞\n→\n뒤`)이고 2 MiB까지 된다. `uniform_list`는 모든 행을 첫 행의 잰 높이로 놓으므로, 첫 행보다 긴 행은 잘리거나 이웃 행 위로 넘친다고 본다. 화면은 확인하지 않았다(소유자 확인 필요).

F15 [경미] `fixtures/s6/author/interaction.tsv`, `crates/hbs_agent/src/launch_line.rs` 42·86~88행, `crates/hbstudio/src/assembly_register.rs` 518~523행. 어긴 요구: AGENTS 10절(쓰지 않는 코드), 12절.
   실패 방식: `interaction.tsv`(명령 id와 두 언어 이름)를 읽는 시험이 없다. `LaunchDetails::cli_rule`의 한국어 전용 글은 아무도 읽지 않는다(화면은 뷰에 따로 적은 두 언어 글을 쓴다). 새 명령 셋의 한국어 이름(`시나리오: 구조 편집`, `대화: 열기`, `검토: 변경 열기`)이 바뀌어도 실패하는 시험이 없다.

F16 [경미] `crates/hbs_view_steps/src/view.rs` 185~187·838~853행. 어긴 요구: UI-10, ux 5.1 "카드에서 Tab으로 작성 단추에 간다".
   실패 방식: 단추는 `구조 편집`, `위로 옮기기`, `아래로 옮기기` 차례로 그려지지만 Tab 차례는 위로(+1), 아래로(+2), 구조 편집(+3)이다. 카드에서 Tab을 치면 보이는 첫 단추가 아니라 둘째 단추로 간다.

## 계약의 문제

- `hbs_schema.md` 6단계 절은 `StatusWord`가 "두 언어에서 같은 의미를 표시한다"고 적지만 표시하는 화면이 없다. 계약 글과 코드 중 어느 쪽이 맞는지 판정이 필요하다(F4).
- ux 3절에 에이전트 세션을 여는 동안과 닫는 동안의 낱말이 없다. 코드는 실행 상태 축의 `세션 시작 중`을 빌려 썼다(F2 (6)). 에이전트 알림의 심각도(info, warning, error)를 보일 낱말도 없다(ux 8.1은 "원문 값과 한국어 설명"만 적는다).
- ux 8.1 "턴 결과와 오류 … 원문 값과 한국어 설명으로 보인다"는 ADR 0037 뒤에도 "한국어"로 남아 있다.
- 보고의 "리드에게 요청"이 ux에 `명시 허용`을 팩 상태 표에 더하자고 했다(83.3에서 주도 세션 몫). 그 전까지 코드의 `명시 허용`은 ux 3절 두 표 밖이라 `each_word_in_both_ux_tables_…`의 대상도 아니다.

## 확인하지 못한 것

- 화면의 실제 모양: 대화 이력 행의 겹침(F14), 검토 목록 행이 어느 step인지 보이는지(행은 파일 이름과 첫 메모만 그린다), 권한 카드의 자리, 두 언어에서의 글 넘침과 초점 표시. 소유자 확인 필요.
- 실제 에이전트가 조각을 얼마나 잘게 보내는지(F7의 수는 예시다). 실제 에이전트 실행은 하지 않았다.
- cargo와 gate는 돌리지 않았다. 시험이 통과한다는 것은 보고의 gate 줄로만 안다.
- 렌즈 A·B·C의 몫(사본·권한 정책, ACP·MCP 바이트, 조각 경계와 바이트 보존, S7-CX)은 화면 글을 내는 곳까지만 읽었다.

REVIEW S47-X 6d48d88de32ced0732d5c2db74c4c1759ead17cb verdict=수정 필요
