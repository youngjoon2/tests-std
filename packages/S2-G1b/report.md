# S2-G1b 보고
- rev: 14 | package: S2-G1b | status: done
- branch: pkg/S2-G1b | commit: 56707c6c28f5a9119fb007b1c2e29eee3acfa081 | gate: PASS

이 꾸러미의 행은 하나(행 1)이고, 이 에이전트가 혼자 했다. 아래의 수용 기준 대조는 꾸러미 전체의 것이다.

## 변경 요약

### 행 1

- **커밋:** `56707c6c28f5a9119fb007b1c2e29eee3acfa081`. 가지는 `pkg/S2-G1b`, base는 `1614c26047ac52f9eb3872dce652a7448eb30c57`다. 핵심 gate는 PASS다(아래 "gate 출력").
- **고친 경로**(모두 범위 안):
  - `crates/hbs_ui/src/editor/mod.rs`
  - `crates/hbs_ui/tests/editor/ime.rs`
  - `crates/hbs_ui/tests/completion/mod.rs`
  - `crates/hbs_ui/tests/surface/contract28.rs`(머리 주석만)
  - `docs/interfaces/hbs_ui.md`(28절만)

**한 일**

1. **확정한 조합이 완성을 묻는다(28.6).**
   - `editor/mod.rs`의 `send`에서 묻는 조건을 바꿨다.
     - 전: `!plan.owner && request.kind == EditKind::Typing`
     - 뒤: 메뉴를 지키는 데 이미 쓰던 `typed`(`!plan.owner`이고 종류가 `Typing`이나 `Composition`)
   - 나머지 조건(편집 하나, 트리거 집합의 스칼라 하나)은 그대로다.
   - 그래서 확정(46.10)이 보내는 `Composition` 요청이 `Typing`처럼 `CompletionRequested { typed: true }`를 보낸다. 사건은 그 편집의 `SelectionChanged` 뒤에 온다.
   - S2-G1이 남긴 "묻지 않는 이유" 주석을 지웠다. `EditorEvent::CompletionRequested`의 문서 주석은 "`Typing` 또는 `Composition`"으로 고쳤다.
   - 조합의 단계는 `send`에 오지 않으므로(46.10) 여전히 묻지 않는다.

2. **1단계 시험 하나를 넓혔다:** `tests/editor/ime.rs`의 `composing_steps_make_no_request_and_no_selection_event_and_a_commit_makes_one`.
   - **남긴 단언:**
     - 조합의 세 단계에 사건이 없다.
     - 그동안 요청이 없고 선택이 그대로다.
     - 확정이 요청 하나를 낸다.
   - **바꾼 단언:** 확정 뒤의 사건이 정확히 `[SelectionChanged(caret 4), CompletionRequested { generation: 지금 세대, offset: 4, typed: true }]`다. 전에는 `[SelectionChanged(caret 4)]`였다.
   - 이름은 그대로 두었다. "확정이 요청 하나와 선택 사건 하나를 낸다"는 이름의 뜻이 여전히 참이다.
   - 바꾼 이유는 시험 위의 문서 주석에 적었다.

3. **`tests/completion`의 새 시험:** `a_committed_composition_asks_like_typed_text_and_its_composing_steps_do_not`.
   - `ab` LF `cd` 위에서 조합 여덟 가지를 본다. 가지마다 새 편집기를 쓴다.
   - **가지마다 보는 것:**
     - 조합의 단계에서 묻지 않는다.
     - 호스트가 받은 요청의 종류, 바이트, 캐럿이 기대와 같다.
     - 묻는 사건이 정확히 하나(세대는 지금 것, `offset`은 캐럿)이거나 없다.
     - 조합이 끝났다.
   - **여덟 가지와 기대:**

     | 가지 | 요청 | 묻는가 |
     |---|---|---|
     | 입력기의 결과로 확정한 `각` | `Composition` | 묻는다 |
     | `unmark_text`로 확정한 `ㄴ` | `Composition` | 묻는다 |
     | 트리거 집합 밖의 `。` | `Composition` | 묻지 않는다 |
     | 두 스칼라 `한글` | `Composition` | 묻지 않는다 |
     | 한 줄 안의 선택 위의 확정 `하` | `Composition` | 묻는다 |
     | 여러 줄의 선택 위의 확정 `한` | `[Delete, Composition]` | 앞의 `Delete`는 묻지 않고 확정은 묻는다 |
     | 선택 위의 빈 확정 | `Delete` | 묻지 않는다 |
     | 호스트가 거부한 확정 | `Composition`(거부됨) | 묻지 않는다 |

   - 끝에 주인의 `edit`(종류 `Composition`, 트리거 글자 `가`)이 받아들여지고 묻지 않는지 본다.
   - S2-G1의 시험 `typed_trigger_characters_ask_for_completions_and_other_text_does_not`은 고치지 않았다. 그 시험의 조합 부분은 확정 뒤의 사건을 버리므로(`let _ = events.take()`) 새 동작에서도 그대로 통과한다.
   - 모듈 머리 주석에 이 사례를 더했다.

4. **변이로 시험을 확인했다.**
   - 묻는 조건을 옛 동작(`typed && request.kind == EditKind::Typing`)으로 되돌리고 두 시험을 돌렸다. 둘 다 실패했다.
     - 새 시험: 첫 가지에서 `left: []`.
     - IME 시험: `CompletionRequested`가 없음.
   - 그 변이는 원래대로 고쳐 놓았고 커밋에 없다.
   - 새 시험이 잡는 그 밖의 변이:
     - 조합의 단계가 묻는다.
     - `offset`이나 `generation`이 틀렸다.
     - 트리거 밖의 글자, 두 스칼라, 빈 확정, 거부된 확정이 묻는다.
     - 여러 줄 선택의 앞 지우기가 묻는다.
     - 주인의 `Composition` 편집이 묻는다.

5. **`tests/surface/contract28.rs`의 머리 주석.**
   - 지운 문장: "The stage stubs are tested in the modules `decorations` and `completion`, which S2-G1 rewrites".
   - 새로 적은 것:
     - 이 모듈은 S2-G1 전에 동작하던 것을 본다.
     - 그리기, 메뉴, 키, 진단 동작, 옵션은 `decorations`와 `completion`(S2-G1, S2-G1b)이 본다.
     - 다시 누름은 `tabs`가 본다.

6. **`hbs_ui.md` 28절.**
   - **지운 단계 기록:**
     - 28절 머리 "상태"의 `NotInThisStage` 문장
     - 28.1의 `NotInThisStage(28.16)`
     - 28.8 표의 그 줄
     - 28.14 fixture 표의 "단계 표지의 글은 싣지 않는다(28.16)"
     - 28.14 시험 대상 표의 "그 전에는 28.16의 자리를 보는 시험"
     - 28.4의 "지금(계약 46)은 마지막으로 그린 프레임의 기록이 남는다…"
     - 28.11의 "그 전에는 다시 누름에 사건이 없다"
     - 28.16 전체
   - 이제 `hbs_ui.md`에 `NotInThisStage`도 `이 단계에 없음`도 없다(0건).
   - **S2-G1의 "계획과 달라진 곳"을 적은 곳:**
     - **28.4:**
       - 기록의 모양(달라진 곳 9): `frame().tokens`는 줄로 자르지 않은 범위다. `frame().marks`는 칠한 밑줄만 적는다.
       - 빈 `label`(6).
       - [출발점]: 밑줄의 모양, 띠의 바탕과 선과 첫 줄의 차례, `낡음`의 색조 `Hint`.
       - 제어 그림 문자는 토큰 범위 안에서도 `text.muted`다.
       - 보이는 영역이 0인 프레임 뒤에는 `caret_bounds`가 `None`이다.
     - **28.5:**
       - 기억하는 편집의 단위는 요청 하나다(3).
       - 되돌리기와 다시 하기가 범위를 구하는 법. 두 길이와 맞지 않는 답은 장식을 버린다(5).
       - `Replaced`.
       - 닿은 범위와 자리(빈 표시)의 규칙(4).
       - 정확히 상한만큼의 편집은 장식이 남는다.
     - **28.6:**
       - `menu()`와 그리는 자리(8).
       - 자리를 붙이는 길과 한 번 더 그리기.
       - 앵커의 줄이 그려지지 않을 때(7).
       - 목록의 모양 [출발점]: 8줄, 16rem, 줄의 차례, 활성 줄의 토큰(`ghost_element.selected`, `border.focused`), 도움말 상자.
       - 사건의 세대(2).
       - 확정한 조합이 묻는 규칙(이 꾸러미)과, 주인의 `edit`은 묻지 않는다는 것.
     - **28.3:** 편집 뒤에 장식을 찾는 길, 조각의 줄 시작(10), `render` 안의 일(11). 28.1의 `Decorations` 비공개 주석에 "그 줄의 시작"을 더했다.
   - **S2-G1을 미래형으로 적던 곳을 지금에 맞췄다:**
     - 28.11
     - 28.13: S2-G1이 더한 파일 셋과, `src/editor/**` 밖에서는 `tabs.rs`만 고쳤다는 것
     - 28.14: 시험 대상 표, 사례 목록, 견본. 시험 대상 표에 `editor/ime.rs` 줄을, 사례 목록에 확정한 조합의 사례를 더했다.

**계획과 달라진 곳과 이유**

1. **28.17의 번호를 그대로 두었다.**
   - 28.16을 지우고 그 번호는 비워 두었다. 28절 머리의 "상태"에 그렇다고 적었다.
   - 이유: 꾸러미 기록(S2-CGa2 보고 같은 것)이 "28.17의 요청 1"처럼 번호로 그 절을 가리킨다.
   - 저장소 안에서 28.16이나 28.17을 가리키는 것은 `hbs_ui.md` 자신뿐이다. 번호를 당겨 매기려면 문서만 고치면 된다.
2. **지시가 적은 것보다 더 적었다.**
   - 지시는 S2-G1의 달라진 곳 2~9를 28.4~28.6에 적으라고 한다. 그런데 S2-CG 결정 12절은 2~11을 받아들였다. 그래서 10(비공개 `segment_rows`)과 11(`render` 안의 일)을 28.3에 적었다.
   - 지시가 적은 세 곳 밖에서도 S2-G1을 미래형으로 적은 곳(28.11, 28.13, 28.14)을 고쳤다. 목표가 "28절이 지금의 코드를 적는다"이기 때문이다.
3. **S2-G1의 시험은 고치지 않았다.**
   - 처음에는 `typed_trigger_characters_ask_for_completions_and_other_text_does_not`의 조합 부분을 새 시험으로 옮기고, 그 시험에 주인의 `Composition` 점검을 더했다.
   - 수용 기준 2("그 밖의 시험은 고치지 않은 채 통과한다") 때문에 그 시험을 원래대로 되돌렸다. 주인의 `Composition` 점검은 새 시험 끝으로 옮겼다.
   - 커밋에서 그 시험의 본문은 base와 같다.
4. **확정의 길은 일부만 시험한다.**
   - 28.6에 "확정이 어느 길로 오든(입력기의 결과, `unmark_text`, 46.10의 그 밖의 길) 같다"고 적었다. 모든 확정이 `send_commit`을 지나므로 코드가 실제로 그렇다.
   - 시험은 입력기의 결과와 `unmark_text`의 두 길만 본다.
   - 포커스 잃음, 창의 비활성화, 포커스 이전, `commit_composition`의 확정이 묻는지는 시험하지 않았다(요청 1).

**주도 세션에 넘길 요청**

1. **포커스를 잃어 확정한 조합도 완성을 묻는다.**
   - `on_blur`는 먼저 조합을 확정하고 그 다음 메뉴를 닫는다. 그 확정이 `CompletionRequested { typed: true }`를 보낸다.
   - 주인이 그 사건에 `set_menu`로 답하면 세대가 지금 것이라 받아들여진다. 그러면 포커스가 없는 편집기에 메뉴가 보이고, 그 메뉴에는 키가 닿지 않는다. 포커스 이전(찾기 칸을 누름)의 확정도 같다.
   - 새 문제는 아니다. 친 글자 바로 뒤에 포커스를 옮기고 주인이 늦게 답할 때도 같은 일이 생긴다. 다만 포커스를 잃어 확정할 때는 이 일이 늘 생긴다.
   - 계약은 이 경우를 정하지 않는다. 고를 수 있는 길:
     - (a) 포커스 잃음과 포커스 이전의 확정은 묻지 않는다.
     - (b) 글에 포커스가 없으면 `set_menu`가 메뉴를 보이지 않는다.
     - (c) 주인(S2-G9의 원문 뷰)이 포커스를 보고 답한다.
   - 이 꾸러미는 계약의 글자대로 두었고, 이 길을 기대값으로 굳히는 시험은 쓰지 않았다.
2. **`hbs_view_source.md`의 낡은 기록**(문서 꾸러미 S2-D2나 S2-G9의 몫).
   - 132줄: "꾸러미 S2-G1의 병합 전에는 그 셋이 키트의 단계 표지(`Editor(NotInThisStage)`)이고".
   - S2-G1이 병합되었으니 이제 맞지 않는다. 이 꾸러미의 경로 밖이라 고치지 않았다.
3. **소유자 화면 확인표**(S2-D2).
   - 실제 한글 입력기는 다음 음절을 치기 시작할 때 앞 음절을 확정한다. 그래서 음절마다 완성을 묻는다.
   - 메뉴가 음절마다 다시 뜨는 모양이 괜찮은지는 창에서 봐야 한다(소유자 확인 필요). 창은 띄우지 않았다.

## 수용 기준별 근거

1. **조합을 확정해 트리거 집합의 스칼라 하나를 넣으면 `CompletionRequested { typed: true }`가 나오고, 조합 중의 단계에는 나오지 않는다.**
   - `completion::a_committed_composition_asks_like_typed_text_and_its_composing_steps_do_not`: 가지마다 단계 뒤에 묻는 사건이 없음을 본다. 확정 뒤에는 묻는 가지에서 정확히 하나, 묻지 않는 가지에서 없음을 본다.
   - `editor::ime::composing_steps_make_no_request_and_no_selection_event_and_a_commit_makes_one`: 단계에는 사건이 전혀 없고, 확정 뒤의 사건 목록이 정확히 `SelectionChanged`와 `CompletionRequested`다.
   - 두 시험 모두 옛 조건에서 실패하는 것을 확인했다(한 일 4).
2. **바뀐 1단계 시험은 `ime.rs`의 그 하나뿐이고, 그 밖의 시험은 고치지 않은 채 통과한다(`hbs_shell` 포함).**
   - base와 다른 시험 파일은 셋이다:
     - `tests/editor/ime.rs`: 그 시험 하나와 그 위의 문서 주석
     - `tests/completion/mod.rs`: 모듈 머리 주석, 새 시험 하나, 그 시험이 쓰는 타입 둘
     - `tests/surface/contract28.rs`: 머리 주석만
   - 그 밖의 시험 본문은 바뀌지 않았다.
   - 그 시험을 바꾼 이유: 그 시험은 확정 뒤의 사건을 정확히 `[SelectionChanged]`로 단언했다. 계약 28.6과 S2-CG 결정 12절은 확정한 조합이 완성을 묻게 하므로, 그 단언은 계약과 함께 설 수 없다. 계약과 부딪히지 않는 단언(단계의 무사건, 무요청, 확정의 요청 하나와 선택 사건 하나)은 남겼다.
   - gate의 시험 단계에서 `hbs_shell`, `hbs_ui`(소스 안, 통합, 견본), `hbs_view_source`, `hbstudio`가 모두 통과했다. `hbs_ui`의 통합 시험은 S2-G1 때의 239개에 새 시험 하나를 더한 240개다.
3. **`hbs_ui.md` 28절이 단계 표지를 적지 않고 S2-G1이 정한 것을 적는다.**
   - 파일 전체에서 `NotInThisStage`와 `이 단계에 없음`을 찾으면 0건이다. 28.16은 지웠다.
   - S2-G1의 달라진 곳 2~11을 적은 곳은 한 일 6에 있다.
4. **핵심 gate:** PASS(아래).

## 설계 결정과 이유

- **묻는 조건을 `typed` 하나로 모았다.**
  - 28.6은 메뉴를 지키는 판정(친 글자인가)과 묻는 판정이 같은 집합이라고 적는다: 위젯이 보낸 `Typing`과 `Composition`.
  - 그래서 같은 값을 쓴다. 두 판정이 따로 갈라질 자리가 없어진다.
- **새 시험은 가지마다 새 편집기를 쓴다.**
  - 한 편집기에서 이어 하면 가지마다 바이트와 캐럿이 앞 가지에 기대고, 선택 위의 조합 가지를 세우기 어렵다.
  - 1단계의 `the_text_input_and_the_editor_reject_the_same_ranges_with_the_same_error`처럼 가지마다 `TestAppContext::single()`을 쓴다.
- **거부된 확정과 빈 확정을 넣었다.** 묻는 조건이 "받아들여진 요청"과 "`Composition`"에 걸려 있음을 보이려면, 같은 확정 길에서 묻지 않아야 하는 두 경우가 필요하다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell, hbs_view_source, hbstudio]; readers of changed files [hbs_workspace (docs/interfaces/hbs_ui.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 727 file(s) from 31 dep-info file(s); none under legacy/, every .rs file scanned; 176 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s
test result: ok. 120 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s
test result: ok. 240 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.83s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.33s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 159 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate 앞에 `.\tools\cargo.ps1 fmt --all`을 돌렸다. gate는 커밋 직전의 작업 트리에서 돌았고, 통과한 그대로 커밋했다.
- 그 앞에 시작한 gate 하나는 clippy 단계에서 내가 멈췄다. S2-G1의 시험을 원래대로 되돌리기 위해서였고(달라진 곳 3), 그 gate의 결과는 쓰지 않았다. 위 출력은 되돌린 뒤의 gate다.
- gate의 표지 검사가 센 `NotInThisStage` 57건은 모두 이 꾸러미의 경로 밖에 있다. `hbs_ui.md`에는 없다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점:** 없음. 28.6의 글자대로 했다.
- **남은 것:**
  - 포커스 잃음과 포커스 이전의 확정이 묻는지에 대한 결정(요청 1)
  - `hbs_view_source.md`의 낡은 기록(요청 2)
  - 실제 입력기에서의 모양(요청 3). 창을 띄우지 않았고 화면을 읽지 않았다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

행 1 소절의 "주도 세션에 넘길 요청" 1~3. S2-G9의 지시를 쓰기 전에 볼 것은 요청 1이다.

ROW 행 1 56707c6c28f5a9119fb007b1c2e29eee3acfa081 gate=PASS