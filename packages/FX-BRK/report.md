# FX-BRK 보고
- rev: 16 | package: FX-BRK | status: done
- branch: pkg/FX-BRK | commit: b0c3accb618eceb7c8f20334a4c5a6a0c0471d87 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-GAP-23: 고침.** 실행·디버그 패널에 중단점 목록이 있다. 열린 문서(테스트 파일과 그룹 파일)의 모든 중단점을 한곳에서 보고, 지우고, 모두 지우고(확인을 거침), 그 줄로 간다. 키와 팔레트로 모두 닿는다. Space(켜고 끄기)만 범위 밖이라 요청했다("리드에게 요청" 1).
  - 시험: `hbs_view_run`의 `run::fx_brk::*` 넷, `hbstudio`의 `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints`, `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engine_and_is_then_gone_from_the_run`, `hbs_workspace`의 `run_inputs::fx_brk::*` 넷.
- **FR-UXB-30: 고침.** 위 목록이 생겼고, Zed와 남은 차이(Space, 행 속성의 Left·Right)를 `ux.md` 2.1절의 실행·디버그 패널 행과 7.1절의 「중단점 목록」에 적었다. 시험은 FR-GAP-23과 같다.

고친 것:

- `hbs_workspace` (`src/breakpoints/list.rs` 새 파일, `breakpoints.rs`에 `mod list;` 한 줄).
  - `BreakpointRow::shown`: 한 문서의 중단점이 지금 화면에서 무엇인지. 원래 gutter 안에 있던 계산을 옮겼다. gutter와 목록이 이 한 답을 그린다.
  - `Documents::shown_breakpoints`: 그 재료를 포그라운드에서 잡고 백그라운드 일을 돌려준다.
  - `Documents::breakpoint_documents`, `document_file`, `clear_breakpoints`, `file_on_disk`, `file_inside`.
  - `lib.rs`는 범위 밖이라 새 이름을 내보내지 않았다. 모두 이미 내보낸 타입(`BreakpointRow`, `Documents`)의 연관 함수와 메서드다.
- `hbs_view_source` (`src/gutter.rs`): gutter의 표식과 메모를 `Documents::shown_breakpoints`의 답으로 짓는다. 표식과 메모는 전과 같다.
- `hbs_view_run` (`src/breakpoints.rs` 새 파일, `lib.rs`, `panel.rs`).
  - `BreakpointList` 엔티티가 패널 맨 아래에 있다. 행은 키트의 가상 목록이다.
  - 단추는 [줄로 가기], [지우기], [모두 지우기]다.
  - 키는 Backspace·Delete(지우기)와 Enter(그 줄로)다.
  - 모두 지우기는 `BreakpointPrompt`(셸 물음)를 거친다.
  - `RunPanel::breakpoints()`.
- `hbstudio`.
  - `src/commands_brk.rs` 새 표(명령 넷). `assembly_commands.rs`에 `#[path]` 모듈, 명령 사슬 한 줄(`.chain(brk::COMMANDS_BRK)`, 5단계 명령 다음), 디스패치 한 줄을 더했다.
  - `assembly_run.rs`: `breakpoint_command`, 목록의 `GoTo`를 원문 줄과 포커스로, 모두 지우기 물음을 셸의 `open_prompt`로 열고 셸의 `PromptEvent` 답을 목록에 돌려준다.
- 계약과 ux:
  - `hbs_workspace.md`(5단계 중단점 절의 하위 절), `hbs_view_run.md`(5단계 절의 하위 절 `FX-BRK · 중단점 목록`), `hbs_view_source.md`(FX-UI1b의 「중단점의 메모」 아래), `hbstudio.md`(49.11.3).
  - `ux.md`: 2.1절의 디버거 행, 3절 중단점 축의 근거 칸("쓰는 곳"에 목록), 7.1절 「중단점 목록」 [출발점]과 그 키 표. 7.1의 첫 표(셸 키 표)는 건드리지 않았다.
- 시험 묶음: `tests/hbstudio.rs`에 `mod fx_brk;`(`mod fx_ui1;` 바로 앞), `tests/scenario/commands.rs`의 등록 명령 수 `+ 4`.

## 수용 기준별 근거

공통 4절:

1. 지적마다 위 "변경 요약"의 처리와 시험이 있다. 고치기 전 코드에서는 목록이 없어(`RunPanel::breakpoints`, `BreakpointList`, `BreakpointRow::shown`, `Documents::clear_breakpoints`가 없다) 모든 새 시험이 컴파일되지 않는다. 시험마다 잡는 변이는 아래에 적었다.
2. 판단 D-n이 걸린 지적이 아니다. 계약은 새 표면을 위 문서들에 적었다.
3. 눈으로 볼 것은 "계약과 다른 점, 남은 것"의 소유자 확인 필요에 있다.
4. 핵심 gate PASS(아래).

지시의 수용 기준:

1. **두 파일과 그룹 파일, 창 없는 gpui 시험.** `hbstudio` `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints`(예제의 `tests/boot.hbt`, `tests/pair_a.hbt`, 그룹 파일 `commands/power.hbt`, 한국어 화면).
   - 목록이 다섯 행을 모두 보인다. 줄의 글, 상태 `정리 줄에서는 멈출 수 없음`, 표식(●, ◈)이 맞다.
   - 행마다 그 문서의 gutter 표식이 목록의 표식과 같다.
   - 팔레트 `중단점: 목록 보기`가 목록에 포커스를 준다.
   - Backspace는 문서와 gutter에서 그 중단점을 없앤다.
   - 편집기의 F9가 목록에 행을 더한다.
   - Enter는 그 파일의 탭, 그 줄의 캐럿, 원문 포커스로 간다.
   - 팔레트의 줄로 가기와 지우기도 같은 일을 한다.
   - `중단점: 모두 지우기`는 셸의 물음(`중단점 4개를 모두 지울까요?`, 기본·취소 0)을 연다. Escape는 아무것도 지우지 않는다. 오른쪽 + Enter는 모두 지운다. 그 뒤 모든 문서와 gutter가 비고, 다시 명령하면 알림 `중단점: 모두 지우기: 쓸 수 없음(중단점 없음)`이 선다.
   - 변이: 목록이 활성 문서만 보이거나, 목록의 표식이 gutter와 다르거나, 키가 목록만 바꾸고 문서를 바꾸지 않거나, 모두 지우기가 묻지 않으면 실패한다.
   - **Space로 켜고 끄기는 없다.** "리드에게 요청" 1.
   - `hbs_view_run` `run::fx_brk::backspace_and_delete_remove_and_enter_goes_to_the_line`: Backspace와 Delete가 문서의 모음에서 그 중단점을 빼고 다음 행을 고른다. Enter가 `GoTo{document, line}`을 낸다. 변이: 목록에서만 빼거나 다른 중단점을 빼거나 선택이 사라지면 실패한다.
   - `run::fx_brk::the_list_shows_every_open_documents_breakpoints_with_place_text_and_state`: 세 문서의 행, 차례, 글, 상태, 다시 짓기, 영어. 변이: 다시 짓지 않음, 상태를 뺌, 한 언어로 남음.
   - `run::fx_brk::remove_all_asks_first_and_removes_only_what_it_counted`:
     - 물음의 글과 기본 답, 열린 동안의 거절(`중단점 모두 지우기 확인 중`)을 본다.
     - 취소는 아무것도 지우지 않는다.
     - 센 파일이 물은 뒤 바뀌면 지우지 않고 알림을 낸다.
     - 물은 뒤 다른 파일에 건 중단점은 남는다.
     - 지울 것이 없으면 이유와 함께 거절한다.
2. **실행 중 확인 대기.** `hbstudio` `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engine_and_is_then_gone_from_the_run`(실제 엔진, 한도 있는 감독기, `run::stage_five`의 꼴).
   - `call` 줄의 중단점에서 멈춘 동안 목록의 Backspace로 그룹 파일 8줄의 중단점을 뺀다. 목록이 지은 행의 기록에 그룹 파일 7줄이 `Pending`, `중단점 확인 대기`인 때가 있다.
   - 엔진이 새 모음을 받은 뒤에는 `Here`이고 낱말이 없다. gutter의 7줄은 ●, 8줄은 없음이다.
   - F5로 그룹 7줄에서 멈춘다. 다시 F5로 8줄에서 멈추지 않고 실행이 끝난다(엔진이 목록의 변경을 받았다). 세션이 OS 종료로 끝난다.
   - 변이: 목록의 변경이 엔진에 가지 않으면 8줄에서 멈춰 실패한다. 엔진 확인 전에 바로 확정 상태를 그리면 기록에 확인 대기가 없어 실패한다.
3. **지워진 파일.** `hbs_view_run` `run::fx_brk::deleted_outside_and_lost_breakpoints_stay_with_their_fact`.
   - 파일을 지우고 폴더를 다시 읽으면 행이 남고 `디스크에 파일 없음`(경고 라벨)이 붙는다.
   - 연 폴더 밖의 파일은 전체 경로와 `프로젝트 폴더 밖의 파일`이다.
   - 다시 읽기로 잃은 중단점은 `중단점 위치 잃음`이다. 줄로 가기는 `쓸 수 없음(중단점 위치 잃음)`이고, 지우기로 없어진다.
   - `hbs_workspace` `run_inputs::fx_brk::a_deleted_files_breakpoints_stay_on_their_lines`, `the_file_of_a_document_is_checked_on_disk_and_against_the_folder`.
   - 변이: 지운 파일의 행을 버리거나 다른 행처럼 보이면 실패한다.
4. **두 언어, 새 상태 낱말 없음.** 상태는 `BreakpointTarget::reason_in`(ux 3절 중단점 축)뿐이다. 새 라벨은 아래 짝이다. `hbstudio` `surface::one_language`(한국어 기본 금지 검사)가 통과한다.

새 화면 라벨(영어 / 한국어):

- `Breakpoints · {n}` / `중단점 · {n}`
- `Go to line` / `줄로 가기`, `Remove` / `지우기`, `Remove all` / `모두 지우기`
- `No breakpoints` / `중단점 없음`, `No breakpoint selected` / `고른 중단점 없음`
- `Removal of all breakpoints awaiting confirmation` / `중단점 모두 지우기 확인 중`
- `{file} · Line {n}` / `{file} · 줄 {n}`, `Stops at line {n}` / `줄 {n}에서 멈춤`
- `File not on disk` / `디스크에 파일 없음`, `File outside the project folder` / `프로젝트 폴더 밖의 파일`
- `Could not check the file · {cause}` / `파일을 확인하지 못함 · {원인}`
- `Could not check the project folder · {cause}` / `프로젝트 폴더를 확인하지 못함 · {원인}`
- 물음: `Remove all breakpoints` / `중단점 모두 지우기`, `Remove all {n} breakpoints?` / `중단점 {n}개를 모두 지울까요?`, `{n} more files` / `외 파일 {n}개`, `Cancel` / `취소`, `Remove all` / `모두 지우기`
- `Breakpoints changed after the question; nothing was removed` / `물은 뒤에 중단점이 바뀌어 아무것도 지우지 않음`
- `Unavailable (no run panel)` / `쓸 수 없음(실행 패널 없음)`
- `Unavailable (could not open the question to remove all breakpoints)` / `쓸 수 없음(중단점 모두 지우기 확인 창을 열 수 없음)`
- 팔레트: `Breakpoints: Show list` / `중단점: 목록 보기`, `Breakpoints: Go to line of selected breakpoint` / `중단점: 고른 중단점의 줄로 가기`, `Breakpoints: Remove selected breakpoint` / `중단점: 고른 중단점 지우기`, `Breakpoints: Remove all breakpoints` / `중단점: 모두 지우기`

`hbs_workspace` 시험이 잡는 변이:

- `shown_rows_are_the_resolution_or_pending_with_the_reason`: 답이 `resolve_source_breakpoints`와 다르거나, 엔진 미확인(`live = Some(None)`)을 확인 대기로 보이지 않거나, 엔진이 받은 답 대신 따로 풀거나, 낡은 분석의 이유(`Stale`)를 버리면 실패한다.
- `clear_breakpoints_takes_off_only_the_confirmed_sets`: 바뀐 모음이나 닫힌 문서를 지우거나, 사건을 내지 않거나, 저장 안 됨을 만들면 실패한다.

## 설계 결정과 이유

- **진실의 자리**(판단 1). 목록은 중단점을 두지 않고 `Documents`의 모음과 실행 상태를 읽는다. 원래 gutter 안에 있던 해석 계산을 `BreakpointRow::shown`으로 옮겨 gutter와 목록이 한 함수를 부른다. 같은 재료면 같은 상태다.
- **지우기는 정체성으로 찾는다.** 행이 가리키는 `Breakpoint` 값을 문서가 지금 쥔 모음에서 찾아 그 자리를 `remove_breakpoint`로 뺀다. 키를 빨리 두 번 눌러 목록이 다시 지어지기 전이어도 엉뚱한 중단점을 지우지 않는다. 뺀 행은 곧바로 목록에서 빠지고 다음 행이 골라진다. 다시 지은 행이 곧 그것을 확인한다.
- **모두 지우기는 센 것만 지운다.** 물을 때 문서들의 모음(`Arc`)을 쥐고, 답할 때 하나라도 바뀌었으면 아무것도 지우지 않는다(`clear_breakpoints`의 `Stale`). 물은 뒤 다른 문서에 새로 건 중단점은 센 적이 없어 남는다. 확인은 셸의 모달이다. 앱의 다른 지우기 확인과 같다. 답의 길(`assembly_tabs.rs`의 `prompt_event`)이 범위 밖이라 `assembly_run.rs`가 셸의 `PromptEvent`를 따로 구독한다. 다른 물음의 답에는 목록이 `false`로 답한다.
- **실행 중**(판단 2). 목록의 변경은 `remove_breakpoint`/`clear_breakpoints`로 `BreakpointChange`를 낸다. 실행의 교체(`Launch::breakpoint_event`)가 F9의 것과 같은 길로 보낸다. 목록은 `LiveLineChanged`에 다시 짓는다.
- **사라진 파일**(판단 3). 사실은 모델(`hbs_workspace`)의 막는 함수가 백그라운드에서 읽는다. 뷰는 IO 크레이트에 의존하지 않는다. 파일 감시는 없다. 중단점, 문서, 분석, 폴더(`ProjectEvent::Changed`, 예: `프로젝트: 새로 고침`), 언어의 사건 때 다시 본다.
- **유휴 일 없음.** 어느 문서에도 중단점이 없으면 목록은 백그라운드 일을 띄우지 않는다. 처음에는 사건마다 빈 일을 띄웠다. 그러자 `hbstudio`의 `stage6` 시험 둘이 실패했다("리드에게 요청" 3).
- **행의 상태.** 3절의 중단점 축 낱말이 있으면 그것(경고)이다. 풀 수 없어 확인 대기이면 gutter 메모처럼 그 이유를 ` · ` 뒤에 붙인다. `Moved`는 라벨 `줄 n에서 멈춤`(정보)이다. 제 줄에서 멈추는 중단점은 gutter의 ● 표식만 있다: 이 상태의 낱말이 3절에 없고, 새로 짓지 않았다.
- **파일 이름.** 연 폴더 안이면 폴더에서의 경로를 `/`로 이은 것(탐색과 같은 꼴), 밖이면 전체 경로다.
- **포커스와 키.** 목록의 키는 목록에 포커스가 있을 때만 받는다(단추의 Enter는 단추의 것). 포커스 순번은 패널 `tab_index + 10`(목록), `+11..+13`(단추)이다.
- **`lib.rs`를 고치지 않음.** `hbs_workspace`의 새 표면은 내보낸 타입의 메서드다. `shown_breakpoints`는 `impl FnOnce … + use<>`를 돌려준다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_run, hbs_view_source, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1998 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 403 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **Space(켜고 끄기)가 없다.** 지시의 목표 2와 수용 기준 1의 "Space로 켜고 끈다"를 하지 못했다("리드에게 요청" 1). `ux.md` 2.1절과 7.1절에 차이로 적었다.
- **팔레트의 네 명령은 늘 켜진 모양이다.** 쓸 수 없을 때는 돌린 뒤 이유의 알림이 선다. `ux.md` 2.1.2의 "이유와 함께 꺼 둔다"와 다르다. 가용성 검사가 `assembly_register.rs`(범위 밖)에 있다("리드에게 요청" 2). 패널 안의 단추는 이유와 함께 꺼진 모양이다.
- **목록은 열린 문서의 중단점이다.** 중단점 모음이 열린 문서에 붙어 있어(지금의 모델), 문서를 닫으면 그 중단점도 없어진다. 지시의 "열린 프로젝트의 모든 중단점"을 이 뜻으로 읽었다. `ux.md` 7.1에 적었다.
- **파일 감시가 없다.** 앱 밖에서 지운 파일은 다음 사건(폴더 다시 읽기, 문서의 사건 등) 때 `디스크에 파일 없음`이 된다.
- **소유자 확인 필요.** 패널 안 목록의 높이와 배치, 행의 라벨이 좁은 아래 영역에서 읽히는지, 단추 줄의 자리, 셸 물음의 글.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **중단점 켜고 끄기(Space, Zed의 `debugger::ToggleEnableBreakpoint`).** 지시는 상태 낱말 `켜짐·꺼짐`이 ux 3절 중단점 축에 있다고 적었다. 3절에는 없다(축의 낱말은 확인 대기, 위치 잃음, 걸 수 없는 이유 다섯뿐이다). 꺼 둔 채 남는 중단점도 모델에 없다. 하려면 아래가 모두 필요하고 모두 이 꾸러미의 범위 밖이다. 공통 규칙 2.6과 3절대로 짓지 않고 요청한다.
   - (a) ux 3절에 새 상태 낱말(예: `중단점 꺼짐`/`Breakpoint disabled`). 수용 기준 4가 새 낱말을 막는다.
   - (b) `hbs_debug::Breakpoints`의 꺼진 갈래와 해석이 그것을 건너뛰기(`hbs_debug.md` 3.1, 3.2).
   - (c) `Documents`의 켜고 끄는 메서드(`documents.rs`).
   - (d) gutter의 꺼짐 표식(`hbs_ui::debug_display::GutterMark`).
   - (e) `hbs_workspace` `lib.rs`의 내보내기.
2. **팔레트 가용성.** `assembly_register.rs`의 `availability`가 `hbstudio.breakpoints.*` 넷에 `BreakpointList::reason(action)`(쓸 수 없는 이유, `UiPhrase`)을 묻게 해 달라. 실행 패널이 없으면 `fixed.no_packs`다. 대응은 `commands_brk::action_of(id)`, show 명령은 늘 쓸 수 있다.
3. **`stage6` 시험의 경쟁.** `crates/hbstudio/tests/stage6/mod.rs`의 `review_scenario`는 DUT 프로필과 `example.hbt`를 한 번에 연다(`open_document` 둘). 그 뒤 `example.hbt`의 탭이 활성이라고 가정하고 F4를 누른다. 어느 문서가 마지막에 열리는지는 백그라운드 실행의 차례에 달려 있다. 처음 구현에서 목록이 빈 백그라운드 일을 하나 더 띄우자 차례가 바뀌었다. 그때 DUT 탭이 활성이 되고, F4가 셸의 키 문맥에 닿지 않아 `a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`과 `codex_confirmation_matches_the_actual_child_arguments_and_environment`가 실패했다(base에서는 통과를 확인했다). 지금은 중단점이 없으면 일을 띄우지 않아 두 시험이 통과한다. 그래도 그 시험은 다른 꾸러미의 무관한 변경에도 깨질 수 있다. 시험이 원문 탭을 명시적으로 활성화하도록 고칠 꾸러미가 필요할 수 있다(범위 밖이라 고치지 않았다).
4. (선택) 문서를 닫아도 중단점을 남길지(프로젝트 단위 중단점)는 모델의 결정이다. 지금은 닫으면 없어진다.

REPORT FX-BRK b0c3accb618eceb7c8f20334a4c5a6a0c0471d87 gate=PASS
