# FX-D6 보고
- rev: 16 | package: FX-D6 | status: done
- branch: pkg/FX-D6 | commit: 60f56df981b40b89cc5fa1832821a3085ea8c397 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

먼저 범위의 크레이트 열한 개를 main `4a8258f` 위에서 `--all-features`로 모두 돌렸다(gate와 같게 `hbs_cli`, `hbs_simhost`, `hbs_testkit`, `hbs_knowledge_mcp`의 실행 파일을 먼저 지었다). 깨진 시험은 둘이었다.

- `hbs_view_steps` `steps::moves::leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`. D-6 때문이다. `  # remains`가 반복을 닫아서 `step Check`가 `orphan-indent`가 된다. 구조 편집이 `BrokenContext`로 거절하므로 "card move never edited the document"에서 멈췄다.
- `hbs_workspace` `run_inputs::unread_imports_and_the_closure_limit_name_the_failed_input`. D-6이 아니라 FX-PLAN의 FR-FNA-28 때문이다. `hbs_plan/src/closure.rs`의 import 상한 글이 영어("not read: the import closure holds at most 64 files")로 바뀌었는데, 시험은 옛 한국어 낱말 "64개를 넘어"를 찾았다.

나머지 시험은 모두 통과했다. `hbstudio`의 시험 하나(`tests/hbstudio.rs`, 205개)는 범위 밖 폴더까지 함께 돈다.

고친 것:
1. `moves.rs`
   - `leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`의 입력을 바꿨다. 반복과 step 사이의 주석은 이제 탭 둘로 들여 쓴 `\t\t# remains`다. 너비가 두 단위라 `wait 1 s`만 닫고 반복은 닫지 않는다. 반복 아래에는 탭 줄 `\t\twait 3 s`(`tab-in-indent`)가 있다.
   - step이 둘 사이에서 빠지면 그 주석이 탭 줄 위에 오고, 같은 머리 공백 바이트를 가진 그 줄에 속하게 된다. 그래서 한 번의 이동이 전처럼 `reparented`(주석 하나)와 `reindented`(step 두 줄)를 낸다.
   - 기대는 전과 같다: 옛 `LineId`, `소속 바뀜: 1줄`과 `들여쓰기만 바뀜: 2줄` 알림, 새 분석 뒤에 지워짐, 저장한 바이트, 되돌리기. 더해서 스크립트의 진단이 `tab-in-indent` 하나임을 확인한다.
   - 새 시험 `a_step_under_a_comment_less_deep_than_it_has_no_loop_to_leave`. 옛 입력(반복 자신의 들여쓰기에 있는 주석)을 그대로 쓴다. 다음을 지킨다:
     - 진단은 `orphan-indent` 하나다.
     - 카드(D-6 전의 읽기대로 step이 반복 안에 있는 손 투영)가 있어도 이동은 문서를 바꾸지 않는다(스냅샷이 같다).
     - 알림은 `쓸 수 없음(구조 편집 · 주변 구조에 문제가 있음)` 하나다.
     - `reparented`와 `reindented`는 비어 있고, `소속 바뀜` 알림이 없다.
     - 이력에 단계가 없다(`NothingToUndo`).
   - 손 투영은 두 시험이 함께 쓰는 `sweep`으로 옮겼다.
2. `run_inputs/mod.rs`: 상한 경우의 원인 글 기대를 새 reader 글 "the import closure holds at most 64 files"로 바꿨다. 상한 수는 `MAX_CLOSURE_FILES`에서 온다.
3. `docs/interfaces/hbs_view_steps.md` 7절에 한 문단을 더했다. D-6 아래에서 오류 없는 문서의 이동은 주석의 소속을 바꾸지 않는다. 그래서 C6은 탭 주석으로 보고, 얕은 주석 아래의 step은 거절을 알린다.

제품 코드는 바꾸지 않았다. 깨진 둘은 모두 시험의 입력과 기대가 바뀐 계약에 뒤처진 것이었다.

## 수용 기준별 근거

1. 범위의 크레이트(`crate` 줄의 열한 개)가 모두 통과한다. 핵심 gate의 선택이 그 열한 개를 모두 돌렸다(아래 `Selection` 줄). 마지막 줄은 `[gate] PASS (core: …)`다.
2. 바꾼 시험마다 잡는 변이:
   - `steps::moves::leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`: 뷰가 편집 계획의 `reparented`를 버리거나(`view.frame.reparented = plan.reparented.into()`를 지움) 옮긴 본문의 새 줄 id를 싣는 변이. `frame.reparented`가 `[줄 4의 옛 id]`가 아니게 되고 `소속 바뀜: 1줄`이 그려지지 않는다. `reindented`도 같다.
   - `steps::moves::a_step_under_a_comment_less_deep_than_it_has_no_loop_to_leave`(새 시험): `hbs_script`의 닫는 줄(4.2절)을 없애 D-6 전의 읽기로 돌아가는 변이. 진단이 비고, 이동이 문서를 반복 밖으로 다시 쓰며, 주석을 `reparented`로 보인다. 손 투영의 카드를 따라 이동하는 뷰도 잡는다.
   - `run_inputs::unread_imports_and_the_closure_limit_name_the_failed_input`: 실행 입력의 메시지가 import 상한의 원인 글(reader의 detail)을 잃거나 일반 글로 바꾸는 변이. `korean`에 원인 글이 없게 된다.
3. 범위 밖 크레이트도 같은 트리에서 돌려 보았다: `hbs_view_bench`, `hbs_view_conversation`, `hbs_view_monitor`, `hbs_view_packs`, `hbs_view_results`, `hbs_view_review`, `hbs_view_run`, `hbs_view_settings`, `hbs_view_welcome`, `hbs_runs`, `hbs_station`, `hbs_assist`, `hbs_agent`. 깨진 시험은 없다. `hbstudio`의 실행 쪽 폴더(`run`, `stage3`, `stage4`, `stage6`, `fx_ui2`, `fixture`, `measurements`)도 같은 시험 바이너리에서 모두 통과했다. 범위 밖에서 깨진 시험은 없다.

## 설계 결정과 이유

- **C6을 버리지 않고 탭 주석으로 지켰다.**
  - D-6 아래에서 오류 없는 문서의 `MoveBlock`은 주석의 소속을 바꾸지 못한다. FX-PLAN의 판단과 같고, 경우를 나눠 확인했다.
    - 옮긴 블록 위에 남는 주석이 아래에 오는 줄과 들여쓰기가 같으려면, 그 들여쓰기는 옮긴 줄의 들여쓰기 이하여야 한다. 더 얕으면 옮긴 줄의 부모를 닫는다. 같으면 이미 옮긴 줄의 블록에 든다.
    - 새 자리의 위 줄은 `before`의 블록 위이거나 부모 하위 나무의 마지막 노드 줄이다. 들어오는 줄은 형제와 같은 들여쓰기를 받는다.
    - 비배수 공백 주석과 탭 주석은 타입 있는 줄과 머리 공백 바이트가 같을 수 없다.
  - 그래서 소속 바뀜은 깨진 줄(탭이나 비배수 들여쓰기) 곁에서만 생긴다. 뷰의 C6 계약(`hbs_view_steps.md` 6절, "edit가 보고한 reparented 그대로, 소속 바뀜")은 그대로 있다. 시험을 사실 지킴으로만 바꾸면 뷰가 `reparented`를 그리는 길이 시험 없이 남는다. 그래서 이 길을 실제로 내는 가장 작은 문서(탭 줄 하나)로 C6과 C7을 한 이동에서 본다.
  - 지시가 요구한 "그 사실을 지키는 시험"은 새 시험이 맡는다.
- **사실 시험의 카드는 D-6 전의 읽기대로 두었다.** 카드가 step을 반복 안에 두어도, 이동은 스크립트(현재 해석)로 거절되어야 한다. 그래서 투영이 아니라 구조가 이동을 정한다는 것도 함께 지킨다. 투영에서 그 step을 빼면 이동은 "이 문서의 카드가 아님"으로 먼저 끝나서 D-6의 거절에 닿지 않는다.
- 알림 글은 기존 낱말(`structural_edit_text_in`의 `BrokenContext`와 `쓸 수 없음(…)`)이다. 새 화면 글은 없다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_steps, hbs_workspace]; crate entries [hbs_view_steps, hbs_view_source, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_dut, hbs_workspace, hbs_shell, hbs_ui, hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 1 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1890 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 397 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- D-6의 두 꼴(부모와 자식 사이의 얕은 주석, 열 0의 주석 뒤 본문 줄)을 저장소 전체에서 찾아보았다. 한 줄 문자열 안의 `\n`과 여러 줄 글(`.rs`, `.hbt`)을 모두 보았다. 범위의 크레이트에서 나온 것은 위의 `moves.rs` 하나다. 그 밖에서는 `hbs_script` `rules`의 의도한 사례와 `fixtures/s1|s2/script/diag/orphan_indent.hbt`, `fixtures/s2/errors/boot.hbt`(의도한 오류 사례)만 나왔다.
- `hbs_workspace`의 깨짐은 D-6이 아니라 FR-FNA-28(FX-PLAN의 import 상한 글)이다. 범위 안이라 함께 고쳤다.
- 소유자 확인 필요: 없음(새 화면 글이 없다).

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음.

REPORT FX-D6 60f56df981b40b89cc5fa1832821a3085ea8c397 gate=PASS
