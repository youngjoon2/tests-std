# FX-BRK 보고
- rev: 16 | package: FX-BRK | status: done
- branch: pkg/FX-BRK | commit: 37029d488ba12287ee1d4b71d61bade1a472d313 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

수정 회차 1(`fix.md`, reviewed_commit b0c3accb):

- **F1: 고침.**
  - main `81fe5542`를 이 가지에 `git merge`로 합쳤다(병합 커밋 `37029d48`). 충돌은 `crates/hbstudio/tests/hbstudio.rs` 한 곳이었고, FX-LANE의 `mod fx_lane;`과 이 꾸러미의 `mod fx_brk;`를 둘 다 남겨 풀었다(`mod fx_auth;` 뒤, `mod fx_ui1;` 앞에 `mod fx_brk;`, `mod fx_lane;`). 모든 시험 모듈이 산다.
  - `scenario::commands`의 명령 수: base부터 `81fe5542`까지 main은 명령 표와 그 시험(`assembly_commands.rs`, `assembly_register.rs`, `commands*.rs`, `lib.rs`, `tests/scenario/**`)을 바꾸지 않았다. FX-RES의 `+ 7`과 FX-AUTH의 명령은 이미 base에 있었다. 그래서 이 꾸러미의 `+ 4`가 그대로 맞다.
  - 합친 트리에서 핵심 gate가 통과했다. 그 안에서 `scenario::commands::the_part2_commands_and_part1_are_every_registered_command`, `fx_lane::*`, `diagram::fx_lane::*`, `fx_brk::*`, `run::fx_brk::*`, `run_inputs::fx_brk::*`가 함께 통과했다.
  - 보고한 커밋은 다시 쓰지 않았다.
  - `git merge-tree --write-tree 81fe5542 b0c3accb`가 이 파일에서 CONFLICT로 끝나던 것이 결함이었다. 이제 가지의 끝(`37029d48`)이 `81fe5542`를 조상으로 갖고 충돌이 없다.

첫 회차의 변경(그대로다):

- **FR-GAP-23: 고침.** 실행·디버그 패널에 중단점 목록이 있다. 열린 문서(테스트 파일과 그룹 파일)의 모든 중단점을 한곳에서 보고, 지우고, 모두 지우고(확인을 거침), 그 줄로 간다. 키와 팔레트로 모두 닿는다. Space(켜고 끄기)는 범위 밖이라 첫 보고에서 요청했다. 판정은 미룸이다.
  - 시험: `hbs_view_run`의 `run::fx_brk::*` 넷, `hbstudio`의 `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints`, `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engine_and_is_then_gone_from_the_run`, `hbs_workspace`의 `run_inputs::fx_brk::*` 넷.
- **FR-UXB-30: 고침.** 목록이 생겼고, Zed와 남은 차이(Space, 행 속성의 Left·Right)를 `ux.md` 2.1절의 실행·디버그 패널 행과 7.1절 「중단점 목록」에 적었다.
- `hbs_workspace`(`src/breakpoints/list.rs`): `BreakpointRow::shown`(gutter와 목록의 한 답), `Documents::shown_breakpoints`, `breakpoint_documents`, `document_file`, `clear_breakpoints`, `file_on_disk`, `file_inside`. `lib.rs`는 고치지 않았다.
- `hbs_view_source`(`src/gutter.rs`): gutter가 같은 답을 그린다.
- `hbs_view_run`(`src/breakpoints.rs`, `lib.rs`, `panel.rs`): `BreakpointList`, `RunPanel::breakpoints()`.
- `hbstudio`: `src/commands_brk.rs`(명령 넷), `assembly_commands.rs`(모듈, 사슬 한 줄, 디스패치 한 줄), `assembly_run.rs`(명령, `GoTo`, 셸 물음과 답).
- 계약: `hbs_workspace.md`, `hbs_view_run.md`, `hbs_view_source.md`, `hbstudio.md` 49.11.3, `ux.md` 2.1·3·7.1.
- 시험 묶음: `tests/hbstudio.rs`의 `mod fx_brk;`, `tests/scenario/commands.rs`의 `+ 4`.

## 수용 기준별 근거

공통 4절:

1. 지적마다 처리와 시험이 있다. F1은 합친 트리에서 gate가 통과한 것이 근거다.
2. 판단 D-n이 걸린 지적이 아니다.
3. 눈으로 볼 것은 아래 "소유자 확인 필요"에 있다.
4. 핵심 gate PASS(아래).

지시의 수용 기준(첫 보고와 같다. 합친 트리에서 다시 통과했다):

1. 두 테스트 파일과 그룹 파일의 창 없는 시험(`hbstudio` `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints`):
   - 목록이 모두를 보이고, 행마다 gutter와 같은 표식이다.
   - Backspace·Delete로 지우고, Enter로 그 줄로 간다(원문, 캐럿, 포커스).
   - 모두 지우기는 셸의 물음을 거친다. Escape는 아무것도 지우지 않는다.
   - 팔레트로 모두 닿는다.
   - Space 켜고 끄기는 없다(미룬 요청).
   - 목록 자체의 규칙은 `hbs_view_run` `run::fx_brk::*`가 본다.
2. 실행 중 바꾼 중단점이 목록에서 「중단점 확인 대기」다. 엔진이 받은 뒤 바뀌고, 실행이 지운 줄에서 멈추지 않는다(`fx_brk::debug::…`, 실제 엔진, 한도 있는 감독기).
3. 지워진 파일의 중단점이 `디스크에 파일 없음`과 함께 남는다. 연 폴더 밖의 파일과 위치 잃은 중단점도 그 사실과 함께 보인다(`run::fx_brk::deleted_outside_and_lost_breakpoints_stay_with_their_fact`, `run_inputs::fx_brk::*`).
4. 새 화면 라벨은 두 언어의 짝이다(첫 보고의 목록과 같다). 새 상태 낱말은 없다. `surface::one_language`가 통과한다.

## 설계 결정과 이유

- 수정 회차: 충돌은 순수한 줄 추가끼리였다. 두 줄을 이름 차례(`fx_auth`, `fx_brk`, `fx_lane`, `fx_ui1`)로 남겼다. 다른 파일은 자동 병합이 겹치지 않았다.
- 첫 회차의 결정(한 진실 `BreakpointRow::shown`, 정체성으로 찾는 지우기, 센 것만 지우는 모두 지우기, 모델 쪽의 파일 사실, 중단점이 없을 때 유휴 일 없음)은 첫 보고(`report-r1.md`)와 같다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_run, hbs_view_source, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2005 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 403 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(core gate의 선택에 `hbs_wire`는 없다. 알려진 `hbs_wire` 시험 하나는 FX-MRG5의 몫이다.)

## 계약과 다른 점, 남은 것

첫 보고와 같다:

- Space(켜고 끄기)가 없다. 판정은 미룸이다.
- 팔레트의 네 명령은 늘 켜진 모양이고, 쓸 수 없을 때는 알림이 이유를 말한다. 판정은 FX-GEN-W2가 고친다는 것이다.
- 목록은 열린 문서의 중단점이다.
- 파일 감시가 없다.
- `stage6`의 문서 열기 차례 의존. 판정은 FX-GEN-W2다.
- 소유자 확인 필요: 패널 안 목록의 높이와 배치, 좁은 아래 영역에서 행의 라벨, 단추 줄의 자리, 셸 물음의 글.

## 의존성과 lock 변경

없음. main을 합쳤을 뿐 `Cargo.toml`과 `Cargo.lock`은 이 꾸러미가 바꾸지 않았다.

## 리드에게 요청

없음. 첫 보고의 요청 1~4는 판정대로다(1·4는 미룸, 2·3은 FX-GEN-W2).

REPORT FX-BRK 37029d488ba12287ee1d4b71d61bade1a472d313 gate=PASS
