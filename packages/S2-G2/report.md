# S2-G2 보고
- rev: 14 | package: S2-G2 | status: done
- branch: pkg/S2-G2 | commit: 17988ca297c1ce98841188b54ff10c3379b61d55 | gate: PASS

## 변경 요약

### 행 1

- 커밋: `17988ca297c1ce98841188b54ff10c3379b61d55`. base `33374b667219442c8889cf64a64a67c1bdd9c6d9` 위의 커밋 하나다.
- 한 일(`crates/hbs_view_source/`):
  - `src/source.rs`(새): 원본 둘.
    - `DocumentText`는 스냅샷의 `Arc<TextDocument>`만 쥐는 `EditorSource`이고 글을 복사하지 않는다. `line`은 `hbs_text`의 물리 줄 그대로다(첫 줄의 `start`는 BOM 뒤). `line_at`은 줄 표 위의 `partition_point`이고 글을 훑지 않는다.
    - `NoText`는 서비스가 갖지 않는 문서의 빈 원본이다(3.1의 2).
  - `src/host.rs`(새): 호스트 `DocumentHost`(`EditorHost`)와 공유 칸 `HeldCell`(위젯이 쥔 판과 글).
    - `edit`는 쥔 판을 `base`로 `Documents::edit`를 부른다. `continues`일 때만 `WithPrevious`다. 줄 옮기기도 바이트 편집 그대로 적용한다.
    - `history`는 `undo`나 `redo`를 부른다. `changed`는 `last_change.span.new`다.
    - 서비스가 거부하면 어느 갈래든 `None`이다.
    - 호스트는 `Documents`만 갱신한다. `SourceView`도 위젯도 읽지 않는다(3.2의 4).
  - `src/find.rs`(새): 맞추는 규칙(3.4의 2).
    - 스칼라 단위로 견준다. 대소문자를 가리지 않을 때는 소문자가 스칼라 하나인 글자만 그 소문자로 바꾼다. 소문자가 둘 이상인 글자는 그 글자 그대로 견준다.
    - 왼쪽부터 찾고 일치는 겹치지 않는다. BOM 뒤부터 찾는다.
    - KMP를 스칼라 위에서 돌린다. 비용은 글 길이와 검색어 길이의 합에 비례한다.
  - `src/view.rs`: `SourceView`의 본문.
    - `new`는 서비스의 지금 스냅샷으로 위젯을 만든다. 스냅샷이 없으면 빈 원본이다. 옵션은 셋이다. 위젯과 `Documents`의 사건을 구독한다.
    - `Focusable`은 위젯의 핸들을 준다. `render`는 위젯 하나를 그린다.
    - `perform`(3.6), `reveal`(3.7), `frame`(3.8).
    - 위젯의 사건(3.5):
      - `Rejected`와 `RenderFailed`는 알림으로 넘긴다.
      - 찾기는 배경 실행기에서 하고, 바꾸기는 편집으로 만든다.
      - `CompletionRequested { typed: false }`는 단계 표지 알림이다.
    - `Documents`의 `Changed`는 위젯에 `Replaced`나 `Reset`으로 준다(3.3).
  - `src/services.rs`: `documents` 필드와 크레이트 안 접근자를 두었다.
  - `src/lib.rs`, `src/notice.rs`: 모듈 줄과 문서 주석을 고쳤다.
  - `tests/part1/`: 모듈 여섯에 시험 22개를 두었다.
    - 행 c1의 단계 표지 시험은 새 동작의 시험으로 다시 썼다(`editing::perform_and_reveal_act_on_the_widget_over_the_service_text`).
    - `bytes`: 표 시험 둘. 키 스크립트 14개를 글 여섯 위에서 돌린 84 사례와 `hbs_workspace` 문서 위의 9 사례다.
    - `editing` 4개, `outside` 4개, `notices` 3개, `reveal` 2개.
    - `find` 7개. 맞추는 규칙의 표 시험 하나가 14 사례를 돈다.
  - `docs/interfaces/hbs_view_source.md`:
    - 단계의 문장을 지금 상태로 고쳤다: 머리의 상태, 3절 제목, 7절의 시험 자리, 8절의 `part1` 줄과 사례 목록 머리.
    - 읽기 둘을 3.4의 1과 3에 더했다.
    - 쓰지 못한 사례를 8절에 적었다.
- gate:
  - `.\tools\cargo.ps1 fmt --all` 뒤 핵심 gate의 첫 회가 clippy에서 실패했다. 시험의 한 원소 `Range` 배열이 `single_range_in_vec_init`에 걸렸다.
  - 범위를 `(start, end)` 쌍으로 바꾸었다. 둘째 회가 통과했고, 통과한 그대로 커밋했다.
- 변이 확인: 시험이 결함을 잡는지 일부러 고친 변이로 확인했다. 확인한 뒤 모두 되돌렸고 커밋에는 없다. 각 변이는 시험 하나 이상을 깨뜨렸다.
  - 호스트: `continues`를 무시함, 서비스의 지금 판을 `base`로 씀.
  - 찾기: BOM부터 찾음, 소문자가 스칼라 둘인 글자를 그 첫 스칼라로 바꿈, KMP의 실패표를 0으로 둠, 모두 바꾸기를 `FIND_MATCHES_MAX`에서 자름.
  - 밖에서 온 변경: 판 비교를 `==`로 함, `Replaced` 대신 언제나 `Reset`.
  - 드러내기: 머리 공백을 건너뛰지 않음, 다른 판의 `Range`를 받음.
  - 원본: `line_at`의 끝 줄 규칙을 없앰.
- 계획과 달라진 곳과 이유:
  1. **호스트가 낸 판을 알아보는 길(3.3의 2).**
     - 문서는 "호스트는 자기가 낸 판을 그 판의 `Changed`가 올 때까지 기억한다"고 적었다. 구현은 판의 차례로 같은 일을 한다. `Revision`은 한 문서의 변경마다 오르고 `Ord`다(`hbs_text`). 그래서 위젯이 쥔 판 이하의 `Changed`에는 아무것도 하지 않는다.
     - 이유: 목록 방식이 틀리는 경우가 있다. 밖에서 고친 변경 R2가 아직 오는 중이고, 같은 갱신에서 호스트의 되돌리기가 바로 그 변경을 되돌려 R3이 되었다고 하자. 목록 방식은 R2를 쥐지 않은 판의 변경으로 보고 R2의 글로 `Reset`한다. 그러면 위젯은 R2를, 서비스는 R3을 보인다.
     - 시험 `outside::a_change_a_later_step_went_past_is_not_shown_again`이 글, 판, 세대, 캐럿으로 이것을 본다.
     - 문서의 문장은 이 꾸러미가 고칠 자리가 아니라서 고치지 않았다(요청 1).
  2. **읽기 둘.** 문서 3.4에 적었다.
     - 찾기 요청을 받은 때 위젯이 이미 다른 세대이면 답하지 않는다. 그 세대의 글을 뷰가 쥐지 않고, 위젯이 지금 세대로 다시 묻는다.
     - 모두 바꾸기 요청을 받은 때 세대가 이미 다르면 편집을 만들지 않고 `Notice(Rejected(Stale))`를 낸다.
  3. **`source_options()`는 상수 셋을 키트가 거부하면 `panic!`이다.**
     - 생성자는 실패하지 않고, 대신 세울 옵션도 없다.
     - 셋이 거부되지 않는다는 것은 표면 시험 `the_three_options_are_values_the_kit_accepts`가 지킨다.
     - 같은 꼴이 `hbs_shell`에 있다: `shell.rs`의 `extent`, `shell_tabs.rs`의 확인 상자.

## 수용 기준별 근거

1. **1부의 표지 자리가 모두 본문을 갖는다.**
   - 문서 7절의 S2-G2 칸이 모두 본문이다: `SourceView::new`(3.1~3.5), `perform`과 `reveal`(3.6, 3.7), `frame`(3.8), `Focusable`(위젯의 핸들), 알림(3.5).
   - 남은 `NotInThisStage`는 문서가 1부의 자리로 남기라고 한 셋뿐이다. S2-G9가 지운다.
     - 3.5의 3: `CompletionRequested { typed: false }`
     - 3.6의 3: `perform(ShowCompletions)`
     - 3.7의 6: `reveal(Test)`
2. **5.4절(문서 8절)의 사례마다 창 없는 바이트 시험이 있다.**
   - 바이트: `bytes::each_key_script_saves_the_hand_written_bytes_over_each_kind_of_text`.
     - 키 스크립트: 여러 줄 선택과 `tab`(들여쓰기), 빈 선택의 `tab`, `shift-tab`, 잘라내기, 복사와 붙여넣기. 잘라내기와 복사는 클립보드도 본다.
     - 붙여넣기 둘: CRLF와 홀로 있는 CR이 든 클립보드, LF가 든 클립보드.
     - 주석 켜기, 켜고 끄기, 한 줄 옮기기, 두 줄 옮기기, 복제, 되돌리기, 다시 하기(`ctrl-y`, `ctrl-shift-z`).
     - 각 스크립트를 LF, CRLF, 섞인 줄바꿈, BOM, 끝 줄바꿈 없음, 한글 글 위에서 돌린다.
     - 모든 사례에서 저장 전에 뷰의 글이 서비스의 글과 같은지 본다.
   - 문서 fixture: `bytes::the_key_scripts_keep_the_odd_bytes_of_the_workspace_documents`.
     - `DOC_CRLF_BOM`에서 모든 줄 주석 켜기.
     - `DOC_MIXED_NO_FINAL_NEWLINE`에서 끝 줄의 주석 끄기.
     - `DOC_LF`에서 모든 줄 내어쓰기.
     - `DOC_ODDITIES`: 모든 줄 들여쓰기, 줄 머리에 탭이 있는 줄의 내어쓰기, 한글 제목 주석 줄의 주석 끄기, 병합 충돌 표식 옮기기, 깨진 줄의 복제, 전각 공백과 둥근 따옴표가 든 줄의 복사와 붙여넣기.
   - 경로: 모든 사례가 틀의 `FILE_NAMES` 자리(한글 폴더, 빈칸이 든 이름)에 쓰고 저장한다. 바이트 시험이 그 경로를 단언한다.
   - 편집의 길:
     - `editing::characters_typed_in_a_row_are_one_history_step`
     - `editing::an_edit_the_service_refuses_is_a_notice_and_changes_nothing`: 같은 갱신 안에서 밖의 편집 뒤에 보낸 요청이다.
     - `editing::undo_and_redo_with_nothing_to_step_to_change_nothing`
   - 밖에서 온 변경:
     - `outside::a_change_made_elsewhere_reaches_the_widget_and_keeps_the_caret`: `Replaced`가 캐럿의 앞, 뒤, 안에 있는 세 경우의 캐럿, 기록의 판과 글, 세대를 본다.
     - `outside::typed_text_is_in_the_widget_before_any_background_result`: `press` 뒤의 `text()`에 친 글자가 있고, 그린 찾기 막대는 아직 `찾는 중`이다.
     - `outside::after_the_document_closes_the_view_keeps_its_text_and_refuses_edits`
     - `outside::a_change_a_later_step_went_past_is_not_shown_again`
   - 찾기:
     - `find::the_matching_rule_gives_the_hand_written_ranges`가 14 사례를 돈다: 한글, `İ` 둘, 대소문자 옵션, 기본 다국어 평면 밖의 글자, 평면 밖 글자의 대소문자, BOM이 있는 글의 U+FEFF 검색어, 겹칠 수 있는 검색어 둘, 부분 일치 안에서 시작하는 일치, 일치 없음.
     - `find::the_bar_searches_until_the_answer_and_then_counts`
     - `find::an_answer_for_an_older_text_changes_nothing`
     - `find::more_matches_than_one_answer_carries_count_as_a_lower_bound`
     - `find::replace_one_and_replace_all_are_one_step_each`
     - `find::replace_all_replaces_more_matches_than_one_answer_carries`
     - `find::replace_all_for_a_text_that_changed_meanwhile_is_a_notice`
   - 알림과 `perform`:
     - `notices::the_widget_refusals_are_notices_in_their_order`: `ClipboardNul` 다음 `Refused`의 차례다.
     - `notices::perform_returns_what_the_widget_refuses`: `Err(Editor(ClipboardNul))`이고 알림은 없다.
     - `notices::a_view_of_a_document_the_service_does_not_hold`
   - 드러내기:
     - `reveal::start_lines_and_ranges_place_the_caret_and_keep_the_focus`: `Start`, 머리 공백 뒤의 `Line` 둘, 공백뿐인 줄, 앞 방향 `Range` 둘. 포커스를 옮기지 않는다는 것도 본다.
     - `reveal::a_target_that_is_not_in_the_text_is_gone_and_the_caret_stays`: 끝이 글자 안, CRLF 사이, BOM 안에 있는 범위, 뒤집힌 범위, 글 끝을 넘는 범위, 다른 판의 범위, 없어진 줄.
   - 쓰지 못한 사례는 "계약과 다른 점, 남은 것"에 있다.
3. **앞 계약과 1단계의 시험이 고치지 않은 채 통과한다.**
   - 같은 시험 대상의 `support`, `surface`, `fixture`는 고치지 않았고 모두 통과한다. 41개 가운데 19개다.
   - 범위의 `crate hbstudio` 시험 40개도 통과한다.
   - 1단계 시험 전체는 병합 뒤 전체 gate의 몫이다.
4. **핵심 gate가 통과한다.** 출력은 아래에 있다.

## 설계 결정과 이유

- **공유 칸은 하나다(`HeldCell`).**
  - 위젯이 쥔 판과 글만 담는다. 위젯에 원본을 주는 쪽이 같은 호출에서 적는다: 호스트는 답을 돌려줄 때, 뷰는 `set_source`가 받아들여진 뒤.
  - 그래서 칸은 언제나 위젯의 지금 원본이다. 찾기와 기록은 위젯의 `Rc` 원본 대신 칸의 `Arc` 글을 배경 실행기로 넘긴다.
- **`perform`과 `reveal`은 문서가 있는지를 서비스에 묻는다**(`Documents::snapshot`).
  - `Closed` 뒤에 뷰가 마지막 글을 쥐고 있어도 답이 맞다.
  - 키로 한 편집은 서비스가 `UnknownDocument`로 거부한다. 그래서 호스트는 닫힘의 표지를 따로 쥐지 않는다.
- **`reveal`은 범위를 뷰가 먼저 판정한다.**
  - 캐럿 자리인지, 뒤집혔는지, 판이 맞는지를 보고, 아니면 `TargetGone`이다.
  - 맞으면 `set_selection` 다음 `reveal`을 부른다. 조합 중이면 `set_selection`이 아무것도 바꾸지 않고 `Err(Editor(Input(Composing)))`를 돌려준다.
- **배경 일.**
  - 찾기와 모두 바꾸기는 일치를 `background_spawn`에서 찾는다. 전경으로 돌아오는 일은 `spawn`이나 `spawn_in`으로 하고 떼어 둔다. `hbs_workspace`의 `open`과 같은 꼴이다.
  - 모든 찾기 요청이 답을 받는다. 늦은 답은 위젯이 `Ok(false)`로 버린다(문서 3.4의 1).
  - 뷰가 풀려났으면 갱신이 `Err`이고 답할 곳이 없다.
- **찾기 답의 상한.** 일치를 `FIND_MATCHES_MAX`개까지 모으고 하나를 더 찾아 `complete`를 정한다. 모두 바꾸기는 상한 없이 모두 모은다.
- **시험 설계.**
  - 키는 하나씩 보낸다. 키마다 일을 돌리고 그린다(`keys`). 사용자가 키를 누르는 사이와 같다.
  - 배경 결과 전의 모습은 일을 돌리지 않고 한 번 그려 본다(`paint_now`, 틀의 공개 `cx`).
  - 표 시험은 사례마다 `TestAppContext::single()`로 앱을 따로 만든다. 키트의 `tests/editor/cases.rs`와 같은 꼴이다. 모든 사례를 돌린 뒤 어긋난 사례를 함께 보인다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-G2\scope.txt base=33374b667219442c8889cf64a64a67c1bdd9c6d9; 15 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 15 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 249 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 307 include_str!/include_bytes! call(s) in 14 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 963 files outside legacy/ (963 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 89 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_view_source]; crate entries [hbstudio]; readers of changed files [hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_view_source.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 482 file(s) from 23 dep-info file(s); none under legacy/, every .rs file scanned; 169 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 단계: `hbs_view_source` 41개(그 가운데 `part1` 22개)와 `hbstudio` 40개가 통과했다. 실패는 0이다.
- 기록은 `D:\hbstudio-wt\g2\target\s2g2\gate2.log`에 있다. clippy에서 실패한 첫 회는 `D:\hbstudio-wt\g2\target\s2g2\gate1.log`에 있다.

## 계약과 다른 점, 남은 것

- 3.3의 2의 구현 방식: 위 "계획과 달라진 곳과 이유"의 1.
- **쓰지 못한 사례.** 문서 8절에도 적었다.
  - 위젯의 `RenderFailed`가 알림이 되는 사례. 시험 플랫폼에서 위젯의 그리기를 실패시킬 길이 없고, 키트의 시험에도 없다. 코드는 `Rejected`와 같은 길을 간다.
  - 다시 읽기의 두 갈래. 원인이 `Reload`이고 글 전체를 바꾼 변경의 `Reset`이다. base에서 `Documents::reload`는 아직 단계 표지다(S2-G3).
  - `Reset` 갈래 둘: 위젯이 `Replaced` 쌍을 거부할 때(3.3의 4)와, `before`가 쥔 판이 아닌 변경. 진짜 서비스는 사건을 차례대로 내고 맞는 쌍만 낸다. 사건을 차례대로 받는 뷰에서는 둘 다 생기지 않는다.
  - 조합이 걸린 사례: 여러 줄 선택 위에서 시작한 조합의 두 요청, 조합 중 `reveal`의 `Err(Editor(Input(Composing)))`. 틀 `SourceHarness`에 입력기 도우미가 없고, 이 꾸러미는 `tests/support/**`를 고칠 수 없다. 뷰는 위젯을 내주지 않는다.
- `tests/hbs_view_source.rs`의 머리 주석("`part1` … Until then it holds the tests that see the stage stubs")은 이제 지난 글이다. 범위 밖이라 고치지 않았다.
- 계획 G-16의 단언 금지를 지켰다. 장식이 없음, `NotInThisStage` 알림과 오류, 옮긴 줄의 id, 2칸 파일이 아닌 들여쓰기 폭을 단언하지 않는다.

## 의존성과 lock 변경

- 없음. 매니페스트, lock, 정책을 고치지 않았다.
- 가져온 코드는 없다.
- gpui 소스(Apache-2.0)는 API 시그니처를 확인하려고 읽기만 했고 옮기지 않았다. GPL인 Zed 크레이트는 열지 않았다.

## 리드에게 요청

1. **3.3의 2의 문장.** "호스트는 자기가 낸 판을 그 판의 `Changed`가 올 때까지 기억한다"를 판의 차례 규칙으로 바꿀지 정해 달라. 그 규칙은 "위젯이 쥔 판 이하의 `Changed`는 위젯이 이미 쥐었거나 지나온 것이므로 아무것도 하지 않는다"이다. 이유와 시험은 "계획과 달라진 곳과 이유"의 1에 있다. 바꾼다면 다음 문서 정리나 행 c2가 고친다.
2. **다시 읽기의 두 갈래의 시험.** S2-G3의 `reload`가 병합된 뒤 누가 쓸지 정해 달라. `tests/part1/`은 이 꾸러미의 폴더라서, S2-G9의 `part2`에 두거나 작은 꾸러미가 필요하다.
3. **입력기 도우미.** 조합이 걸린 1부 사례를 시험하려면 `tests/support/`에 조합 도우미(`mark`, `commit`)가 필요하다. 키트 시험 틀의 것과 같은 꼴이고, 계약 행 c2가 더할 수 있다.
4. **`tests/hbs_view_source.rs`의 머리 주석.** `part1` 문장을 지금 상태로 고쳐 달라(행 c2나 문서 정리).
5. **[출발점] 기록.** 문서 3.4에 더한 읽기 둘은 보이는 동작에 닿는다: 다른 세대의 찾기 요청에 답하지 않음, 받은 때 이미 낡은 모두 바꾸기는 `Rejected(Stale)` 알림. `ux.md` 4.4의 차이 목록(결정 13절의 S2-D2 몫)에 함께 올릴지 정해 달라.
