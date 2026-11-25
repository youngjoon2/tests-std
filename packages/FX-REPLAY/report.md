# FX-REPLAY 보고
- rev: 16 | package: FX-REPLAY | status: done
- branch: pkg/FX-REPLAY | commit: e8a26bd7084bd42b8d54a87ab76ef248c1340ded | gate: PASS

## 변경 요약

지적마다 한 일(공통 규칙 5절). 세 지적은 원인이 하나다(판정 1절의 5): 계획 재생기(`hbs_debug::Replay`)를 부르는 제품 코드가 없었고, 디버그 키는 실행과 결과의 기록 걷기로만 갔다. 한 번에 고쳤다.

| 지적 | 한 일 | 시험 | 고치기 전 코드에서(변이) |
|---|---|---|---|
| FR-GAP-4 | **고침.** 실행도 기록 걷기도 없이 `.hbt`를 열고 F5/F10/F11/Shift+F11을 누르면 계획 재생이 열리고 걷는다. 위치 낱말은 `계획`, 시계는 `상대`다 | `hbstudio`: `fx_replay::the_debug_keys_walk_a_plan_replay_of_the_test_file_by_the_replay_table`, `fx_replay::the_replay_stops_at_the_breakpoints_of_the_test_and_group_files`, `fx_replay::an_edit_makes_the_replay_stale_and_its_steps_are_refused_with_the_reason`, `fx_replay::a_move_of_the_record_walk_ends_the_replay`, `fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys` | 첫 F10에 팔레트가 `쓸 수 없음(현재 디버그 위치에서 쓸 수 없음)`이라 키가 아무것도 하지 않는다: `place(&h)`가 `None`이어서 첫 단언에서 실패한다 |
| FR-UXB-2 | **고침**(같은 원인). Step Over/In/Out, 계속(중단점까지)이 재생 표대로 위치를 옮기고, 원문 gutter·단계 카드·다이어그램이 그 위치를 보인다 | 위와 같다. `hbs_debug`: `resolution::a_replay_opened_at_resolved_nodes_stops_where_the_documents_replay_stops` | 위와 같다 |
| FR-ALL-09 | **고침**(같은 원인). 팔레트의 `디버그: 계속`, `디버그: Step Over`, `디버그: Step In`, `디버그: Step Out`이 테스트 파일에서 재생을 연다. 명령과 키가 같은 길이다 | 위와 같다(팔레트의 이유: `디버그: Step Over`의 `쓸 수 없음(계획 끝)`, `Debug: Step Over`의 `Unavailable (Stale)`) | 위와 같다 |

크레이트별 변경:

- `hbs_debug`(넓히기만): `Replay::start_at_nodes(plan, basis, nodes: &[StepRef])`. 풀린 노드(계획 꼴의 단계 참조)로 중단점 자리를 정한다. 고른 테스트의 자리 노드만 자리다. 이동의 `hit`은 그 노드의 (파일, 줄)이다. `start`는 같은 내부 함수(`opened`, `breaks_at`)를 쓰고 동작이 그대로다.
- `hbs_runs`: `debug` 모듈이 `hbs_debug`의 `Basis, BasisChange, Freshness, Location, Position, Replay, ReplayOutcome, ReplayRow`를 다시 내보낸다(패널과 조립은 `hbs_debug`에 의존하지 않는다).
- `hbs_view_run`(새 `src/replay.rs`): 실행·디버그 패널이 재생을 지닌다(`start_replay`, `replay_command`, `end_replay`, `replay()`, 사건 `ReplayChanged`, `ReplayStart`, `ReplayFrame`, `PLAN_REPLAY`).
  - 움직임은 배경 실행기에서 하고(`Replay::execute`와 여섯 조작의 `availability`), 그동안 온 바탕의 바뀜은 돌아온 뒤 알린다.
  - 바탕(4.3절): 계획 파일 문서의 `DocumentEvent::Changed`/`Closed`, 그 문서 분석의 키와 `Analysis::now`.
  - 실행이 시작되면 `show`가 재생을 끝낸다. 진행 중인 실행이 없으면 패널의 정지(Shift+F5, [정지])가 재생의 Stop이다. 끝난 디버그 실행의 디버그 띠 대신 재생의 띠를 그린다.
  - `debug_controls.rs`의 `commands`, `reason_text`를 재생 띠와 함께 쓴다(`pub(crate)`). 정지 단추의 토큰은 진행 중인 실행의 것만 보낸다.
- `hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`: `set_plan_position(line, words, cx)`. 원문 gutter는 실행 중 위치와 같은 표식(`GutterMark::Position`)을 그 줄에 그리고, 세 보기 모두 `계획 · 줄 n`(낡으면 줄 없이 `계획 · 낡음`) 상태 라벨을 보인다. `SourceView::plan_position()`, `StepsFrame.position`, `DiagramFrame.position`.
- `hbstudio`:
  - `assembly_stage5.rs`: 키의 차례(`walker`), 팔레트의 가용성, 재생 열기(`open_plan_replay`), 거절의 알림(`계획 재생: 쓸 수 없음(<이유>)`), 단위 시험 둘.
  - `assembly_live_line.rs`: 드러내기의 원천을 실행과 재생 둘로 넓혔다(`Origin`). 재생의 자리는 그 파일을 열고 바이트를 확인한 뒤(`live_source_row`) 탭을 앞으로 내고(하위 보기는 그대로) 재생의 태그로 공유 선택에 낸다. 그 문서의 세 보기에 자리와 글을 준다(`plan_replay_changed`, `mark_plan`).
  - `assembly_run.rs`: 패널의 `ReplayChanged` 구독, 결과 보기의 기록 걷기 관찰(같은 기록에서 위치가 움직이면 `end_replay`), `Runtime`의 두 칸.
  - `tests/fx_replay/`(`mod.rs`, `run.rs`), `tests/hbstudio.rs`의 `mod fx_replay;`.
- 계약: `hbs_debug.md`(2절 표면, 소비자, 새 4.4절), `hbs_runs.md`(5단계 절 아래 FX-REPLAY), `hbs_view_run.md`(FX-BRK 절 아래 FX-REPLAY), `hbs_view_source.md`(FX-UI1b 절의 중단점 메모 아래), `hbs_view_steps.md`(새 4.1절), `hbs_view_diagram.md`(1절), `hbstudio.md`(「5단계 · 디버그와 패널」 아래 「계획 재생」). 파일 끝에 붙인 절은 없다.

## 수용 기준별 근거

공통 규칙 4절:

1. 지적 셋 모두 고쳤고 시험이 핵심 gate에서 돈다(위 표).
2. 4절의 계약 판단(D-n)이 걸린 지적이 아니다. 넓힌 표면은 계약 문서에 적었다.
3. 사람·장비·스크린샷이 필요한 확인은 기준에 넣지 않았다. 「소유자 확인 필요」는 아래에 있다.
4. 핵심 gate PASS(아래).

지시의 수용 기준:

1. 창 없는 gpui 시험(장비·엔진 없음):
   - 예제 `tests/boot.hbt`를 열고 F10으로 재생을 연다: 첫 자리 `boot.hbt` 8행(파일 준비의 `call power_up`). 패널 `계획 재생 · 계획 · boot.hbt · 줄 8`, 시각 `계획 시간 · 상대 시계`.
   - Step In(그룹 `power.hbt` 6행으로) → Step Out(9행) → Step Over 셋(10, 21, step 안 22는 Step In) → Step Over(23, 그 창 24~26행은 23행의 것) → Step Over(30, 둘째 테스트) → Step Out(13, 파일 정리) → Step Over(14, 15, 계획 끝). 칸마다 재생 표의 행(`scope`/`line`/`end`, 조작, 도착)을 시험에 손으로 적었고, 그 행이 `hbs_debug.md` 5.4의 표에 있는지 계약 문서를 읽어 확인한다(`key(cell)`). 끝에서 네 이동은 `계획 끝`, 일시 정지는 `진행 중인 실행 없음`(패널과 팔레트), F10은 위치를 바꾸지 않고, Stop(`end`의 `end-replay`)이 재생과 표식을 지운다.
   - 중단점: `power.hbt` 7행, `boot.hbt` 23·31행에 F9. 8행의 Step Over가 가는 길의 7행(그룹 파일)에서 서고, 계속이 23, 31, 끝으로 간다(`next-breakpoint`).
   - 자리마다 그 파일의 원문 보기가 `(줄, 계획 · 줄 n)`, 단계 카드와 다이어그램이 `계획 · 줄 n`과 그 줄의 강조(공유 선택)를 보이고, 다른 파일의 보기는 아무것도 보이지 않는다. gutter는 실행 중 위치와 같은 표식을 그 행에 그린다(8행 → 7번 행).
   - hbs_debug의 새 입구는 같은 중단점을 문서로 연 재생과 계속마다 같은 자리에 선다(모든 테스트, 첫 테스트만 고른 계획).
2. 재생 중 9행에서 18행을 고치면 패널 `Plan replay · Plan · Stale · boot.hbt · Line 9`, 원문 띠·단계 카드·다이어그램 `Plan · Stale`, gutter 표식 없음. 네 이동과 일시 정지가 `Stale`로 꺼지고(패널, 팔레트 `Unavailable (Stale)`, `replay_command`의 거절), F10은 위치를 바꾸지 않고, Stop은 된다(영어 창).
3. 재생(6행)을 연 채 디버그 시뮬레이션 실행을 시작하면(한도 있는 감독기 아래의 실제 엔진) 재생이 끝나고(패널 `replay()` 없음, 세 보기의 `계획` 없음), 위치는 실행의 것이다: `일시 정지 · 중단점 · 실행 중 위치 · boot.hbt · 줄 7`, gutter 표식 6번 행. 그 뒤 F5는 실행을 잇는다. 기록 걷기도 같다: 결과 패널에서 F11로 기록을 걸으면 재생이 끝난다.
4. 새 화면 라벨은 두 언어다(아래 목록). 새 상태 낱말은 없다: 상태 라벨은 ux 3절의 `계획`, `낡음`, `쓸 수 없음(이유)`와 이미 있던 이유 낱말(`계획 끝`, `진행 중인 실행 없음`)이다. `surface::one_language`가 통과한다. 열기 거절의 알림과 보기의 글은 `assembly_stage5.rs`의 단위 시험이 두 언어로 본다.

새 화면 라벨(영어 / 한국어):
- `Plan replay` / `계획 재생`
- `Plan time · {clock} clock` / `계획 시간 · {clock} 시계`
- `Position unknown · Iteration count unknown` / `위치 알 수 없음 · 반복 횟수 알 수 없음`
- `Locating plan replay position` / `계획 재생 위치를 찾는 중`
- `No plan replay` / `계획 재생 없음`
- `A plan replay is open` / `계획 재생이 열려 있음`
- `Plan replay opening` / `계획 재생을 여는 중`
- `The plan replay position does not match the source` / `계획 재생 위치와 원문이 일치하지 않음`
- 보기의 글 `Plan · Line {n}` / `계획 · 줄 {n}`, `Plan · Stale` / `계획 · 낡음`(위치 낱말과 신선도 낱말의 조합)

## 설계 결정과 이유

1. **키의 차례(판단 3).** 디버그 명령 다섯(F5, F6, F10, F11, Shift+F11)이 걷는 것은 `walker` 하나가 정하고 팔레트의 가용성과 키·명령이 같은 답을 쓴다.
   1. 진행 중인 실행(현재 실행이 끝나지 않음): 그 실행의 디버그 조작.
   2. 결과 패널에 포커스가 있으면 그 기록 걷기.
   3. 패널이 지닌 계획 재생.
   4. 활성 탭이 `.hbt`이면 새 계획 재생.
   5. 그 밖은 지금처럼 `쓸 수 없음(현재 디버그 위치에서 쓸 수 없음)`.
   - 전과 다른 점: 전에는 결과 패널의 포커스가 진행 중인 실행보다 먼저였다. 판단 3의 차례대로 실행을 먼저 두었다. 정지(Shift+F5)는 실행, 없으면 재생이다.
2. **첫 키는 연다.** 재생이 없을 때의 첫 키(F5, F10, F11, Shift+F11)는 재생을 열고 첫 자리에 세우며 그 키의 조작은 하지 않는다. Zed와 VS Code에서 세션 밖의 Step 키가 첫 줄에 서는 것과 같다. 일시 정지(F6)는 재생에 할 일이 없어(`nothing-running`) 재생을 열지 않는다.
3. **재생은 패널이 지닌다.** 결과 보기가 기록 걷기를 지니는 것과 같은 자리다. 패널은 `hbs_debug`의 답만 쓴다. 판단 1의 「새 계산 없음」을 지킨다.
4. **`hbs_debug`를 넓힌 까닭.** 재생은 디버그 실행과 같은 중단점을 써야 한다. 그 풀이에는 `setup`·`teardown` 머리 줄이 필요하고, 그 줄은 스크립트를 가진 작업공간만 안다. 작업공간은 이미 그 머리와 함께 푼 노드를 낸다(`BreakpointBasis::resolve`의 `steps`). 그래서 그 노드를 받는 입구를 더했다(계약 54 4.4절). 조립에 `hbs_debug`나 `hbs_script` 의존을 더하면 매니페스트(보호 경로)를 고쳐야 한다.
5. **계획과 중단점은 디버그 실행과 같다.** 계획은 그 문서 분석의 계획(판단 2)이다. 고르는 테스트는 그 문서의 디버그 범위(`Documents::debug_scope`: 실행 설정이 마지막에 고른 것, 없으면 파일 전체)이고, gutter와 중단점 목록이 같은 범위로 푼다. 정리 줄의 중단점은 gutter처럼 서지 않는다(`정리 줄에서는 멈출 수 없음`).
   - 그 결과 재생은 실행 입력이 준비된 문서(저장됨, DUT 프로필 있음)에서만 열린다. 저장 안 된 문서는 실행 설정과 같은 이유로 거절한다(`계획 재생: 쓸 수 없음(저장 안 됨 · …)`). gutter도 저장 안 된 문서의 중단점은 풀지 않는다(`중단점 확인 대기`). 두 화면이 같은 사실을 보인다.
6. **Stop은 재생을 버린다.** Stop 뒤의 재생(`stopped` 행)은 할 일이 없으므로 패널이 버린다. 다음 디버그 키가 새 재생을 연다. 표의 `stopped` 행은 `hbs_debug` 시험이 그대로 본다.
7. **드러내기는 실행 중 위치와 같은 길이다.** 파일을 열고 바이트를 확인하고(`live_source_row`) 그 줄을 공유 선택에 낸다. 원문의 캐럿, 단계 카드와 다이어그램의 강조가 따른다. 실행 중 위치와 다른 점: 보던 하위 보기를 원문으로 바꾸지 않는다. 단계 카드나 다이어그램을 보며 걸을 수 있게 하려는 것이다.
8. **낡은 자리는 그리지 않는다(목표 5).** 낡은 재생은 gutter 표식과 줄을 잃고 `계획 · 낡음`만 남는다. 패널은 낡기 전 자리를 `낡음`과 함께 보인다.
9. **원천을 섞지 않는다(목표 3).** 패널은 재생의 자리를 `계획 재생 · 계획`으로, 실행의 자리를 지금처럼 `실행 중 위치`로 말한다. 끝난 디버그 실행의 띠 대신 재생의 띠를 그린다. 기록 걷기의 자리는 지금처럼 결과 보기의 위치 줄(`기록 · …`)이 말하고 패널에는 없다. 기록 걷기가 같은 기록에서 움직이면 조립이 재생을 끝낸다. 기록을 여는 것만으로는 걷기가 움직이지 않아 재생이 남는다.
10. **render 밖(판단 4).** 재생의 움직임과 답은 배경 실행기, 위치의 행 찾기는 gutter의 배경 작업과 드러내기의 배경 작업이다. 글은 사건과 언어가 바뀔 때 짓는다.
11. 시각 줄은 `계획 시간 · 상대 시계`다. 재생의 위치에는 시각이 없고(계약 54 4.1절) 시계 이름만 있다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_debug, hbs_runs, hbs_view_diagram, hbs_view_run, hbs_view_source, hbs_view_steps, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_debug (docs/interfaces/hbs_debug.md), hbs_view_problems (docs/interfaces/hbs_view_source.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_debug.md, docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1716 file(s) from 63 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 416 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **`mod fx_replay;`의 자리.** 지시는 `mod fx_brk;` 바로 뒤를 적었다. rustfmt가 붙은 `mod` 줄을 이름 차례로 다시 놓아 `mod fx_lane;` 뒤(`fx_brk`, `fx_lane`, `fx_replay`, `fx_ui1`)에 있다. 핵심 gate의 format 단계가 그 차례를 요구한다. FX-BRK도 같은 까닭으로 이름 차례에 두었다.
- **ux.md와 설명서(범위 밖).** ux 7.1의 「세션 밖의 F5, F6, F11은 아무 일도 하지 않는다. 실행 또는 걷기 위치가 없으면 해당 조작을 쓸 수 없다」가 낡았다. 이제 테스트 파일에서는 재생을 연다. 리드에게 요청 1.
- 재생 띠는 테스트 → 그룹 → step 프레임과 반복 회차를 보이지 않는다(파일과 줄만). `hbs_debug`가 재생의 프레임을 내지 않는다.
- 중단점에 선 재생을 따로 낱말로 보이지 않는다(`일시 정지 · 중단점`은 실행의 상태 낱말이다).
- 소유자 확인 필요: 실행·디버그 패널의 재생 띠(위치 줄, 시각 줄, 단추 다섯)의 배치와 잘림. 원문 띠, 단계 카드 머리, 다이어그램 상태 줄 아래의 `계획 · 줄 n` 라벨 자리. gutter의 표식이 단계 카드·다이어그램 하위 보기에서 원문으로 돌아올 때 보이는지. 재생이 그룹 파일로 들어갈 때 탭이 바뀌는 모습.
- 절차의 기록: 작업 중 Git Bash에서 `python` 한 번으로 `crates/hbs_debug/src/replay.rs`를 고쳤고(편집 도구 대신, PATH로 찾은 인터프리터), 빈 임시 파일 하나를 `/tmp`에 만들었다가 곧 지웠다. 커밋과 worktree 밖에 남은 것은 없다. 그 뒤의 편집은 모두 편집 도구로 했다. cargo와 gate는 토큰 스크립트로 PowerShell에서만 돌렸다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 고치지 않았다.

## 리드에게 요청

1. 문서 꾸러미: ux.md 7.1(세션 밖의 키 문장, 위 「남은 것」), ux 7절(계획 재생의 원천과 낱말 `계획 재생 · 계획`), 설명서의 디버그 흐름(테스트 파일에서 F10으로 계획 재생, 키의 차례, 낡음, 저장된 문서만 재생됨).
2. (판정) 기록 걷기의 자리를 실행·디버그 패널에도 말하게 할지. 지금은 결과 보기의 위치 줄이 `기록`을 말하고, 걷기가 움직이면 패널의 재생이 끝난다.

REPORT FX-REPLAY e8a26bd7084bd42b8d54a87ab76ef248c1340ded gate=PASS
