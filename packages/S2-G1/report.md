# S2-G1 보고
- rev: 14 | package: S2-G1 | status: done
- branch: pkg/S2-G1 | commit: 55c6f8791d7b5d0f1d817116ec83d73ee41bb8e4 | gate: PASS

이 꾸러미의 행은 하나(행 1)이고, 이 에이전트가 혼자 했다. 아래의 수용 기준 대조는 꾸러미 전체의 것이다.

## 변경 요약

### 행 1

- 커밋: `55c6f8791d7b5d0f1d817116ec83d73ee41bb8e4`. 가지 `pkg/S2-GA1`이 아니라 `pkg/S2-G1`이고, base `2b5456e3a22a6abdc03968b9b7db6d88cc9f58a2` 위다. 핵심 gate는 PASS다(아래 "gate 출력").
- 고친 경로:
  - `crates/hbs_ui/src/editor/**`. 새 파일은 `held.rs`, `menu_view.rs`, `strip.rs`다.
  - `src/tabs.rs`
  - `tests/decorations/mod.rs`, `tests/completion/mod.rs`, `tests/tabs/mod.rs`
  - `examples/gallery/decorations.rs`, `examples/gallery/completion.rs`
  - `NOTICE.md`
- 고치지 않은 것:
  - `theme.rs`. 구문 색 토큰은 S2-CGa2가 이미 더했다.
  - 매니페스트, lock, 정책, 문서, fixture.
  - `tests/{editor,surface,fixture,support}/**`.

**한 일**

1. **단계 표지를 없앴다(28.16).**
   - `EditorError::NotInThisStage`의 갈래와 글을 지웠다.
   - 본문을 쓴 곳: `set_options`, `set_decorations`, `set_menu`, `perform`의 네 언어 동작, 표 2의 키.
   - 표지를 보던 시험 다섯(`tests/decorations`, `tests/completion`)은 새 동작의 시험으로 다시 썼다.
   - 견본 두 쪽의 자리(`이 단계에 없음`)는 본문으로 바꾸었다.
   - `hbs_ui` 안에는 `NotInThisStage`가 남지 않았다.

2. **장식(28.2~28.5).**
   - **세대.** `set_decorations`는 세대만 본다. 지금 세대면 받은 것과 그 뒤의 편집 기억을 바꾸고 `Ok(true)`다. 아니면 `Ok(false)`이고 아무것도 바뀌지 않는다.
   - **토큰.**
     - 종류에서 테마 토큰으로의 짝(28.4)은 `decorations.rs`의 `kind_token`에 두었다.
     - `layout.rs`의 `RowLayout`이 그 줄의 색 범위를 받아 그 색으로 shaping한다.
     - 범위 밖의 글은 `editor.foreground`다. 제어 그림 문자는 범위 안에서도 `text.muted`다.
     - 행 캐시는 조합 글과 색이 같을 때만 다시 쓴다.
   - **표시.**
     - 그 모양과 같은 이름의 상태 토큰으로 행 아래쪽에 밑줄을 긋는다.
     - 줄바꿈까지 이어지는 조각은 빈칸 하나 폭을 더한다. 빈 표시는 그 자리에 빈칸 하나 폭이다.
     - 낡은 표시의 밑줄은 `text.muted`다.
   - **비용(28.3).**
     - 프레임마다 그리는 줄의 바이트 범위를 기억한 편집을 거슬러, 장식을 만든 글의 좌표로 바꾼다. 결과는 닿지 않은 조각들이다.
     - 조각마다 `partition_point`로 토큰 범위와 표시 조각을 찾고, 찾은 것을 다시 앞으로 옮긴다.
     - 표시 조각은 `Decorations`에 비공개로 더한 `segment_rows`로 찾는다. 조각마다 그 줄의 시작을 담고, `new`가 만든다.
     - 그래서 위에서 시작해 화면보다 긴 표시도 그리는 줄마다 조각 하나와 앞뒤 하나씩만 본다. 본 수가 `frame().decorations.visited`다.
   - **편집 뒤의 옮김(28.5, `held.rs`).**
     - 위젯은 받은 배열을 그대로 쥐고, 편집마다 `Shift` 하나를 기억한다. `Shift`는 바꾼 바이트의 시작, 옛 끝, 새 끝이다.
     - 호스트가 받아들인 요청은 첫 편집부터 끝 편집까지 덮는 범위 하나로 기억한다.
     - 되돌리기와 다시 하기는 `HistoryReply::changed`와 두 글의 길이로 범위를 구한다.
     - `set_source(Replaced { old, new })`는 그 짝을 그대로 기억한다.
     - 닿은 바이트는 그리지 않고 닿지 않은 부분만 그린다. 범위 안의 삽입은 범위를 둘로 나눈다.
     - 자리(빈 범위)는 편집 범위의 위나 안에 있으면 그리지 않는다.
     - 다음이면 장식을 버린다(`present` 거짓): 기억이 `DECORATION_PENDING_EDITS_MAX`를 넘는 편집, `Reset`, 두 길이와 맞지 않는 되돌리기 응답.
   - **메시지 띠(`strip.rs`).**
     - 캐럿 아래의 첫 표시를 위젯 맨 아래 띠에 보인다. 캐럿 아래는 28.7의 닫힌 구간이고, 여럿이면 번호가 가장 작은 것이다.
     - 띠의 차례: 낡았으면 `낡음`(`Icon::Refresh`), 키트의 `StatusLabel`(모양의 아이콘과 `label`), 메시지.
     - 메시지는 줄마다 `TruncatedLabel`이다. 긴 줄은 줄이고 전체는 툴팁에 있다.
     - `MARK_MESSAGE_LINES_MAX`줄을 넘으면 마지막으로 보인 줄 뒤에 `외 {n}줄`이 붙는다.
     - 띠가 있는 동안 글 영역이 그만큼 줄어든다. `MarkMessageFrame`을 기록한다.
   - **보이는 영역이 0인 프레임(28.4, S2-CG 결정 5절의 둘째).**
     - 기록에 그린 줄, 캐럿, 선택, 조합, 일치, 토큰, 표시, 메뉴, 띠가 없다. `constructed`는 0이다.
     - 경계, 찾기 상태, 장식은 그 프레임의 값이다.
     - 그동안 `caret_bounds`는 `None`이다.

3. **메뉴(28.6, `menu_view.rs`).**
   - **`set_menu`.**
     - 검사 차례: 세대(늦으면 검사 없이 `Ok(false)`), `TooManyItems`, `EmptyMenu`, `MenuAnchor`.
     - 받으면 있던 메뉴를 바꾸고 첫 항목이 활성이다.
     - `None`은 사건 없이 닫는다. 조합 중에도 받는다. 포커스를 가져가지 않는다.
   - **자리.**
     - 28.13 탐침의 길이다: `deferred(anchored().attach(캐럿 경계, BottomLeft).snap_to_window())`.
     - `render`는 앞 프레임의 캐럿 경계를 쓴다. 이번 프레임이 그 경계를 옮겼으면 한 번 더 그리고, 같아지면 멈춘다.
   - **목록.**
     - `uniform_list`라서 그리는 줄만 만든다. 높이는 8줄, 폭은 키트의 메뉴 폭(16rem)이다.
     - 줄의 차례: `label`(줄임과 툴팁), `detail`(muted, 메뉴 폭의 1/3까지), `note`(`Icon::Warning`과 그 글, `warning` 토큰).
     - 활성 줄은 키트의 `Menu`처럼 `GhostSelected`와 `BorderFocused`다.
     - `left_out > 0`이면 마지막에 고를 수 없는 `더 있음` 줄이 있다.
   - **도움말.** 활성 항목에 `help`가 있으면 목록 오른쪽에 상자로 놓는다. 오른쪽에 자리가 없고 왼쪽에 있으면 왼쪽이다. 폭은 메뉴 폭이다. `help`가 없으면 아무것도 없다.
   - **키.**
     - 메뉴가 있으면 `COMPLETION_KEYMAP`이 `EDITOR_KEYMAP`보다 먼저다.
     - 조합 중과 포커스 이전을 기다리는 동안에는 메뉴 키가 동작하지 않는다. 1단계의 길 그대로다.
     - `Next`와 `Previous`는 끝에서 돈다.
   - **포인터.**
     - 항목을 누르면 그 항목이 활성이 되고, 두 번 누르면 `Accept`다.
     - 메뉴를 누르는 것은 글에 닿지 않고 포커스를 옮기지 않는다.
     - 메뉴 밖을 누르면(`on_mouse_down_out`) 그 누르기가 하는 일을 하고 메뉴는 닫힌다.
   - **닫힘.**
     - 다음은 메뉴를 닫고 `MenuDismissed`를 한 번 보낸다: 친 글자가 아닌 선택의 변화, 다른 종류의 편집, 주인의 `edit`, 되돌리기, `set_source`, 포커스 잃음, `Dismiss`.
     - 받아들여진 `Typing`과 `Composition` 요청은 완성 메뉴를 닫지 않는다. 메뉴의 자리를 46.9의 선택 끝처럼 옮기고, 편집이 그 자리를 덮으면(안쪽에 있으면) 닫는다.
     - 빠른 수정 메뉴는 친 글자에 닫힌다.
   - **`CompletionRequested { typed: true }`.** 위젯이 보낸 `Typing` 요청이 편집 하나로 트리거 집합의 스칼라 하나를 넣었을 때 보낸다. `Composition` 요청은 아래 "계획과 달라진 곳" 1을 본다.

4. **진단 동작(28.7).**
   - `ShowCompletions`는 캐럿 자리에서 `typed: false`로 묻는다.
   - `ShowQuickFixes`는 캐럿 아래에서 `has_fix`인 첫 표시로 묻는다. 그런 표시가 없으면 키는 `Rejected(NoFixUnderCaret)`, `perform`은 `Err(NoFixUnderCaret)`다.
   - `NextDiagnostic`과 `PreviousDiagnostic`은 28.5로 옮긴 시작으로 캐럿을 옮기고, 끝에서 돈다.
     - 시작이 같은 표시는 한 자리다. 표시가 없으면 아무 일도 없다.
     - 시작이 캐럿 자리가 아니면 그 앞의 자리로 당긴다. 선택은 접고, 캐럿을 드러낸다.

5. **옵션(28.9).** `set_options`는 옵션만 바꾼다. 글, 캐럿, 스크롤, 조합, 친 글자의 묶음은 그대로이고 사건이 없다.

6. **탭 다시 누름(28.11).**
   - 포인터로 이미 고른 탭을 누르면 `TabBar::select_by`가 `TabSelected { cause: Pointer, changed: false }`를 보낸다.
   - 키, 넘김, `select`는 지금처럼 바뀔 때만 보낸다.
   - 셸은 고치지 않았다. 48.9가 이미 처리한다. `hbs_shell`의 시험은 모두 통과한다.

7. **견본(28.14).**
   - `장식` 쪽:
     - 지어낸 `.hbt` 모양의 글과, 여섯 종류를 모두 내는 지어낸 스캐너가 있다.
     - 표시는 네 모양이다.
     - `낡음 켜고 끄기` 단추가 지금 글로 다시 장식한다. 편집하면 위젯이 장식을 옮긴다.
   - `완성 메뉴` 쪽:
     - `CompletionRequested`마다 지어낸 항목 24개와 `left_out` 3을 그 자리에 준다. 항목에는 세부가 있고, 셋에 하나는 도움말, 하나는 `허용 안 됨`을 단다.
     - `MenuAccepted`는 `edit` 하나로 넣는다.
   - 두 쪽이 함께 쓰는 글과 호스트(`PageText`, `PageHost`)는 `decorations.rs`에 있다. 쪽마다 창 없는 시험이 있다.

8. **`NOTICE.md`.** `src/editor/menu_view.rs`와 `src/editor/strip.rs`의 행을 더했다. 견본 행에는 두 쪽을 넣었다.

**시험**

- `tests/decorations` 18개:
  - 여섯 토큰과 네 모양의 기록, 밑줄의 자리, 칠한 색.
  - 품은 표시, 겹친 표시, 시작이 같은 표시. 여러 줄과 CRLF와 빈 표시.
  - 위에서 시작해 화면보다 긴 표시: 그린 줄마다 조각 하나, `visited` ≤ 줄 + 2.
  - 범위 5만과 표시 1만: 처음, 가운데, 끝에서 `visited` ≤ 6 × 줄 + 8.
  - 늦은 세대.
  - 범위 앞, 안, 뒤의 삽입과 표시 일부를 덮는 편집. `Replaced`, 지우기와 되돌리기. `Reset`. 상한 정확히와 하나 더.
  - 주어진 낡음과 편집 뒤의 낡음: 밑줄 색, 띠의 `낡음`.
  - 띠: 첫 표시, 닫힌 끝, 띠 없음, 글 영역의 높이.
  - 6줄 메시지의 `외 {n}줄`과 4줄 정확히.
  - 보이는 영역이 0인 프레임.
  - `set_options`: 들여쓰기 폭과 주석 글머리가 바뀌고 캐럿, 스크롤, 묶음이 그대로이며 사건이 없음. 조합 유지.
- `tests/completion` 20개:
  - 메뉴 키의 차례, 활성 번호, `MenuAccepted`. `tab`, `escape`, 빠른 수정 메뉴의 목적.
  - 메뉴가 없을 때 같은 키. 조합 중의 메뉴 키.
  - 자리: 아래, 위, 오른쪽 끝, 왼쪽 도움말.
  - `더 있음` 줄. 200항목의 가상 목록과 활성 항목. `note`. `help` 있음과 없음.
  - `set_menu`의 검사 차례, 늦은 세대, `None`.
  - 트리거 글자마다와 그 밖의 글자, 두 글자, 조합 중, `Tab`, 주인의 `Typing`. `ShowCompletions`.
  - 닫힘 열넷마다 `MenuDismissed` 한 번.
  - 친 글자에 남는 완성 메뉴와 옮긴 자리, 지난 세대의 `MenuAccepted`와 `Stale`, 자리를 덮는 친 글자, 빠른 수정 메뉴의 닫힘.
  - 항목 누르기와 두 번 누르기.
  - 다음·이전 진단의 돎과 같은 시작과 선택 접기. 표시 없음.
  - `ShowQuickFixes`의 첫 수정 가능 표시와 거절(키, `perform`, 장식 없음).
- `tests/tabs`에 2개: 고른 탭을 두 번 다시 누름과 다른 탭의 누름, 키·`select`·넘김은 바뀔 때만.
- 소스 안 `src/editor/held.rs` 3개: 덮는 범위, 조각과 자리, 지우기와 상한.
- 견본 4개: 지어낸 글과 목록의 성질, 장식 쪽의 그리기와 단추, 완성 쪽의 `.`과 `enter`.

**계획과 달라진 곳과 이유**

1. **조합을 확정한 글은 완성을 묻지 않는다. 28.6과 다르다.**
   - 28.6은 `Typing` 또는 `Composition` 요청이 스칼라 하나를 넣으면 `CompletionRequested { typed: true }`를 보낸다고 적는다.
   - 그런데 1단계 시험 `tests/editor/ime.rs`의 `composing_steps_make_no_request_and_no_selection_event_and_a_commit_makes_one`이 `한`을 확정한 뒤의 사건을 정확히 `[SelectionChanged]`로 단언한다.
   - 그 파일은 이 꾸러미의 경로 밖이다. 수용 기준 3은 1단계 시험이 고치지 않은 채 통과하라고 한다.
   - 계약대로 쓰면 그 시험이 깨진다. 실제로 돌려서 확인했다.
   - 그래서 `Composition` 요청은 묻지 않게 두었다. 결정은 주도 세션에 청한다(요청 1).
   - 완성 메뉴가 확정한 글에 닫히지 않고 자리를 옮기는 것은 계약대로다.
   - 이 꾸러미의 시험은 확정이 묻는지를 단언하지 않는다. 그래서 어느 쪽으로 정해도 이 시험들은 그대로다.

2. **사건의 세대.** 계약이 적지 않아 정했다.
   - `CompletionRequested`와 `QuickFixRequested`의 `generation`은 보낼 때의 위젯 세대다. 주인은 그 값을 `set_menu`에 그대로 쓴다.
   - `QuickFixRequested::mark`는 위젯이 쥔 장식, 곧 마지막으로 받은 장식의 번호다.
   - `MenuAccepted::generation`은 그 메뉴를 보인 `set_menu`의 세대다. 친 글자로 위젯의 세대가 앞으로 갔으면, 그 세대로 부른 `edit`은 `Stale`로 거절된다. 그래서 앞 판의 목록이 지금 글에 잘못 들어가지 않는다.

3. **기억하는 편집의 단위는 요청 하나다.** [출발점]
   - 바이트 편집이 여럿인 요청(여러 줄 들여쓰기, 모두 바꾸기)은 첫 편집부터 끝 편집까지 덮는 범위 하나로 기억한다. 그래서 그 사이의 바이트도 닿은 것으로 그린다.
   - 이유: 상한을 바이트 편집 수로 세면 모두 바꾸기 한 번에 장식이 버려진다. 편집마다 따로 쥐면 범위 하나를 옮기는 일이 요청 하나의 편집 수에 비례한다.

4. **자리(빈 표시)는 편집 범위의 끝점에 있어도 닿은 것이다.** [출발점]
   - 그 자리에 삽입하면 그 표시를 그리지 않는다.
   - 28.5는 "닿은 범위"만 적고, 빈 범위의 경계를 어디로 보낼지 근거가 없다. 지금의 진단처럼 보이지 않게 그리지 않는 쪽을 택했다.

5. **두 길이와 맞지 않는 되돌리기 응답은 장식을 버린다.** 옛 범위를 구할 수 없어서 옮기지 않는다.

6. **빈 `label`.** 키트의 `StatusLabel`은 빈 글을 거절한다. 그래서 띠는 그 모양의 아이콘만 보이고, 기록의 `label`은 받은 그대로(빈 글)다. 28.4가 정하지 않았다(요청 2).

7. **앵커의 줄이 그려지지 않는 동안**(바퀴로 넘긴 동안 같은 때) 메뉴는 그리지 않지만 닫지도 않는다. 그동안에도 키는 메뉴로 간다. 28.6이 정하지 않았다(요청 2).

8. **`menu()`는 받은 그대로다.** 자리도 받은 그대로이고, 친 글자로 옮긴 자리는 그리기에만 쓴다. 28.6의 "받은 그대로 돌려준다"를 이렇게 읽었다.

9. **기록의 모양.**
   - `frame().tokens`는 그린 줄에 닿는 토큰 조각을 줄로 자르지 않은 범위로 적는다.
   - `frame().marks`는 칠한 밑줄만 적는다. 그래서 보이는 영역의 아래 가장자리에 잘린 줄에는 밑줄도 기록도 없다.

10. **`Decorations`에 비공개 필드 `segment_rows`를 더했다.** 공개 표면은 그대로다.

11. **`render` 안의 일.**
    - 띠는 레이아웃에 들어가야 하므로 캐럿 아래의 표시를 `render`에서 찾는다.
    - 그 일은 캐럿 둘레 두 줄의 조각 수와 기억한 편집 수에 비례한다. 메시지를 줄로 나누는 일은 메시지 길이에 비례한다.
    - 문서 크기에 비례하는 일은 없다.

**[출발점]으로 정한 것.** 소유자 화면 확인표 1차에 오를 것들이다.

- 밑줄: 곧은 선, 2 DIP, 행 맨 아래. 줄바꿈 칸과 빈 표시의 너비는 빈칸 하나다.
- 띠:
  - 자리와 색: 위젯 맨 아래, `toolbar.background`, 위에 1 DIP 선.
  - 첫 줄: `낡음`, 낱말, 메시지 첫 줄의 차례.
  - `낡음`의 `StatusLabel` 색조는 `Hint`다.
- 메뉴: 8줄, 폭 16rem, 줄 높이는 키트의 행 높이. 줄 구성과 활성 줄의 모양은 한 일 3과 같다.
- 도움말: 폭 16rem, 오른쪽에 두고 자리가 없을 때 왼쪽. 글 높이만큼 늘어난다.
- 포인터: 항목 누르기, 두 번 누르기, 메뉴 밖 누르기로 닫힘.

**주도 세션에 넘길 요청**

1. **확정한 조합의 트리거**(달라진 곳 1). 둘 중 하나가 필요하다.
   - (a) 계약 변경 꾸러미가 `tests/editor/ime.rs`의 그 단언을 요청과 `SelectionChanged`만 보도록 고친다. 그리고 `editor/mod.rs`의 `send` 안 조건 `request.kind == EditKind::Typing`에 `Composition`을 더한다. 한 줄이다.
   - (b) 28.6과 `ux.md` 4.8의 "받아들여진 입력"을 `Typing` 요청으로 좁힌다.
   - 지금은 한글을 조합해 친 이름 글자가 저절로 완성을 묻지 않는다. `ctrl-space`와 팔레트로는 된다. S2-G9(원문 뷰)가 이 동작에 기댄다.

2. **`hbs_ui.md` 28절의 정리**(문서 꾸러미).
   - 지울 것: 28.1의 `NotInThisStage` 줄, 28.8 표의 그 줄, 28.16(S2-CGa2의 요청 3).
   - 28.6에 적을 것: 달라진 곳 2의 세 사건의 세대, 그리는 자리와 `menu()`의 자리(8), 앵커 줄이 그려지지 않을 때(7).
   - 28.5에 적을 것: 기억의 단위(3), 자리의 규칙(4), 되돌리기 응답(5).
   - 28.4에 적을 것: 밑줄의 모양, 빈 `label`(6), `낡음`의 색조.
   - `tests/surface/contract28.rs`의 머리 주석 "The stage stubs are tested in the modules `decorations` and `completion`, which S2-G1 rewrites"는 이제 맞지 않는다. 이 꾸러미의 경로 밖이라 고치지 않았다.

3. **`ux.md` 4.8과 12절.** 위의 [출발점] 목록을 소유자 화면 확인표 1차에 올린다.

4. **견본의 짝.** `장식` 쪽은 `Info` 모양에 `풀리지 않음`을, 나머지 셋에 진단 축의 낱말을 붙였다. 견본이 지어낸 짝이고 원문 뷰의 표(`mark_style`, `SEVERITY_LABELS`)가 아니라고 쪽 머리에 적었다. 다른 짝을 원하면 견본만 고치면 된다.

## 수용 기준별 근거

1. **28.16의 모든 자리가 본문을 갖고, `EditorError::NotInThisStage`가 없다. 표지 시험은 새 동작의 시험이 되었다.**
   - 28.16 표의 줄마다 본문이 있다:
     - `set_decorations`, `set_menu`(한 일 2, 3), `set_options`(5), `perform`과 표 2의 키(4).
     - `menu()`는 받은 메뉴를 돌려준다.
     - `EditorFrame`의 새 필드 `tokens`, `marks`, `decorations`, `menu`, `mark_message`를 기록한다.
     - 친 글자의 `CompletionRequested`, 메뉴 키, `changed: false`.
     - 견본 두 쪽.
   - `crates/hbs_ui`에서 `NotInThisStage`를 찾으면 아무것도 나오지 않는다. gate의 표지 검사가 센 14개는 모두 `hbs_shell`의 것이고 S2-G4의 몫이다.
   - 표지 시험 다섯은 지웠다. `tests/decorations` 18개와 `tests/completion` 20개로 다시 썼다.

2. **28.14의 사례 목록마다 창 없는 시험이 있다.**
   - 장식의 그리기와 프레임 기록:
     - `token_spans_are_painted_in_the_six_syntax_tokens_and_marks_in_their_status_tokens`
     - `nested_and_overlapping_marks_each_draw_their_own_underline`
     - `a_mark_over_rows_draws_a_segment_per_row_and_an_empty_mark_one_space_advance`
     - `a_mark_that_starts_above_the_viewport_and_is_longer_than_it_is_drawn_per_painted_row`
     - `fifty_thousand_spans_are_visited_in_proportion_to_the_painted_rows`
     - `decorations_for_another_generation_are_ignored`
     - `a_frame_with_a_text_viewport_of_zero_height_records_nothing_painted`
   - 편집 뒤의 옮김(28.5):
     - `an_insertion_before_a_span_moves_it_and_the_marks_turn_stale`
     - `an_insertion_inside_a_span_keeps_its_untouched_parts`
     - `an_insertion_after_a_span_leaves_it_and_an_edit_over_a_mark_hides_that_part`
     - `a_replaced_source_and_a_history_step_shift_the_decorations`
     - `a_reset_drops_the_decorations_until_the_next_set`
     - `more_edits_than_the_bound_drop_the_decorations`
   - 낡음과 띠:
     - `the_owners_stale_flag_draws_muted_underlines_and_keeps_the_token_colours`
     - `the_strip_shows_the_first_mark_under_the_caret_and_takes_its_height_from_the_text`
     - `a_message_with_more_lines_than_the_strip_shows_ends_with_the_rest_counted`
   - 옵션:
     - `set_options_changes_the_indent_and_the_comment_prefix_and_keeps_the_rest`
     - `set_options_keeps_a_composition`
   - 메뉴의 자리, 키, 닫힘, 받기:
     - `the_menu_keys_move_the_active_item_wrap_at_the_ends_and_accept_reports_the_choice`
     - `tab_accepts_escape_dismisses_and_a_quick_fix_menu_reports_its_purpose`
     - `without_a_menu_the_same_keys_act_as_the_editor_table_says`
     - `while_composing_the_menu_keys_do_nothing_and_the_commit_keeps_the_menu`
     - `the_menu_lies_below_its_anchor_row_inside_the_window`
     - `the_menu_goes_above_its_anchor_row_near_the_bottom_of_the_window`
     - `the_menu_at_the_right_edge_is_pushed_into_the_window_and_its_help_goes_left`
   - 목록과 `set_menu`:
     - `left_out_items_show_a_last_line_that_cannot_be_chosen`
     - `the_list_is_virtual_and_keeps_the_active_item_in_view`
     - `a_note_is_drawn_in_its_row_with_the_warning_icon`
     - `the_help_of_the_active_item_is_beside_the_list_and_nothing_is_without_help`
     - `set_menu_checks_the_generation_then_the_items_then_the_anchor`
   - 묻기, 닫힘, 포인터:
     - `typed_trigger_characters_ask_for_completions_and_other_text_does_not`
     - `show_completions_asks_at_the_caret_with_typed_false`
     - `every_change_that_is_not_typed_text_closes_the_menu_with_dismissed`
     - `typed_text_keeps_a_completion_menu_at_its_moved_place_and_closes_a_quick_fix_menu`
     - `a_press_on_an_item_makes_it_active_and_a_double_press_accepts_it`
   - 빠른 수정의 받기와 "고칠 것이 없음"의 거절:
     - `show_quick_fixes_asks_for_the_first_mark_with_a_fix_under_the_caret_or_refuses`
     - `tab_accepts_escape_dismisses_and_a_quick_fix_menu_reports_its_purpose`
   - 다음·이전 진단:
     - `next_and_previous_diagnostic_go_to_mark_starts_and_wrap`
     - `without_marks_the_diagnostic_actions_do_nothing`
   - 다시 누름의 사건:
     - `tabs::a_press_on_the_selected_tab_says_it_changed_nothing`
     - `tabs::keys_paging_and_select_send_only_changes`
   - 계약과 다르게 한 곳은 하나다: 확정한 조합의 트리거(달라진 곳 1).

3. **1단계의 편집기와 탭 시험, `hbs_shell`의 시험이 고치지 않은 채 통과한다.**
   - 다음은 고치지 않았다: `tests/editor/**`, `tests/surface/**`, `tests/fixture/**`, `tests/support/**`, `src/fixtures/**`, 소스 안의 1단계 시험.
   - `tests/tabs/mod.rs`에는 머리 주석 한 문장과 새 시험 둘만 더했다. 1단계 시험은 그대로다.
   - gate의 시험 단계에서 모두 통과했다: `hbs_shell` 19 + 95, `hbs_ui` 120 + 239, 견본 22.

4. **핵심 gate:** PASS(아래).

## 설계 결정과 이유

- **편집 기억을 거슬러 찾는다.**
  - 키마다 배열을 다시 만들지 않으면서(28.5) 그리는 줄의 범위만 보려면(28.3), 그리는 범위를 장식을 만든 글의 좌표로 바꿔 거기서 찾아야 한다.
  - 거꾸로 옮길 때 삽입된 바이트는 버리고 지운 바이트는 건너뛴다. 그래서 그리는 영역 안에 큰 지우기가 있어도 지운 범위의 장식은 보지 않는다.
  - 앞으로 옮기는 일은 장식 하나마다 기억한 편집 수(256 이하)에 비례한다.
- **조각의 줄 시작을 `Decorations` 안에 둔다.**
  - 표시는 겹치고 품을 수 있다. 그래서 "시작 < 위치"만으로는 같은 줄에서 더 앞에 시작한 조각을 놓친다. 그 줄의 첫 조각을 찾으려면 줄 시작이 필요하다.
  - 글 전체의 줄표가 아니라 조각마다 값을 두었다. 그래서 메모리가 표시 수에 비례한다.
- **토큰 색은 shaping에 넣는다.**
  - gpui의 `ShapedLine`은 run의 색으로 칠하므로 배치할 때 색 범위를 준다.
  - 행 캐시는 색이 같을 때만 다시 쓴다. 그래서 `set_decorations`나 편집 뒤에는 그리는 줄만 다시 배치한다.
- **메뉴와 띠의 기록.**
  - 두 부품은 글 요소 뒤에 그려진다. 띠는 다음 형제이고, 메뉴는 `deferred`다. 그래서 글 요소가 프레임 기록을 새로 쓴 뒤에 각자의 몫을 더한다.
  - 메뉴의 경계는 `on_children_prepainted`가 준 바깥 경계이고 테두리를 포함한다.
  - 보이는 영역이 0인 프레임에서는 둘 다 기록하지 않는다.
- **메뉴의 자리를 앞 프레임에서 가져온다.** `render`는 이번 프레임의 캐럿 경계를 모른다. 그래서 앞 프레임의 값으로 붙이고, 이번 프레임이 그 값을 바꿨으면 한 번 더 그린다. 키트 `Menu`가 고친 프레임 하나를 더 그리는 것과 같다.
- **닫힘을 한 곳에 모은다.**
  - 선택이 바뀌는 길은 모두 `change_selection`을 지나고, 친 글자가 아니면 거기서 메뉴를 닫는다.
  - 선택이 그대로인 편집(앞으로 지우기 같은 것)은 `send`가 닫는다.
  - 메뉴 밖 누르기는 `on_mouse_down_out`이 닫는다.
  - `MenuDismissed`는 메뉴가 있을 때 한 번만 나간다.
- **견본은 키트의 fixture를 쓰지 않는다.** 1단계 견본과 같다. 두 쪽의 글과 호스트를 견본 안에 따로 썼다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui]; crate entries [hbs_shell]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 263 file(s) from 8 dep-info file(s); none under legacy/, every .rs file scanned; 4 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.88s
test result: ok. 120 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 239 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.97s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋 직전의 작업 트리에서 돌았고, 통과한 그대로 커밋했다.
- 그 앞의 gate도 PASS였다. 그 뒤에 시험 이름 하나를 실제로 보는 것에 맞게 `the_menu_lies_below_its_anchor_row_inside_the_window`로 고쳤다. gate를 다시 돌렸고, 위가 그 출력이다. 이 고침은 보고하기 전의 같은 커밋에 넣었다(amend).
- gate 전에 따로 돌린 clippy가 `clippy::single_range_in_vec_init` 넷과 `clippy::type_complexity` 하나를 알렸고, 고쳤다.
- 첫 시험 실행에서는 여섯이 실패했다:
  - 하나는 달라진 곳 1의 1단계 시험이다.
  - 다섯은 이 꾸러미 시험의 잘못이었고, 고쳤다. 행의 바이트 수를 잘못 셌고, `set_selection`이 스크롤하지 않는 것을 잊었고, 보이는 영역 아래 가장자리에 잘린 줄의 밑줄을 셌다.

## 계약과 다른 점, 남은 것

- 행 1 소절의 "계획과 달라진 곳과 이유" 1~11. 계약(28.6)과 다른 것은 1이다. 2~11은 계약이 정하지 않은 것을 정한 것이다.
- 남은 것:
  - 확정한 조합의 트리거(요청 1).
  - 문서 정리(요청 2, 3).
  - 실제 창의 모양(밑줄, 띠, 메뉴, 도움말, 색)은 소유자 확인이 필요하다. 창을 띄우지 않았고 화면을 읽지 않았다. 견본은 빌드와 창 없는 시험만 했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

행 1 소절의 "주도 세션에 넘길 요청" 1~4. S2-G9의 지시를 쓰기 전에 볼 것은 요청 1과, 달라진 곳 2의 사건 세대다.

ROW 행 1 55c6f8791d7b5d0f1d817116ec83d73ee41bb8e4 gate=PASS