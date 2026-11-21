# S2-GD 2단계 끝 손질(G 차선): 정리 넷과 단계 표지 낱말 하나
- package: S2-GD | 단계: 2 끝 | 차선: G(정리)

## 문제

G 차선의 결정 기록이 단계 끝으로 넘긴 정리가 있다. 새 동작은 만들지 않는다(목표 3은 보이는 글을 나누는 일이다).

## 목표

1. `crates/hbstudio/tests/start/mod.rs` 21행 주석의 `NotInThisStage` 낱말(단계 끝 gate가 `.rs`의 어디에든 그 낱말이 있으면 실패한다): 사실인 글로 고친다.
2. `crates/hbs_view_explorer/tests/support`의 `keys`에 붙은 이유 없는 `allow(dead_code)`(S2-CG 결정 23절의 3, 29절의 5): 쓰지 않는 것을 지우거나 쓰게 한다.
3. 원문 뷰가 `DutProfileNotLoaded(_)`를 모두 `DUT 프로필을 읽지 못함`으로 보여, 사슬의 오류와 절차 파일의 오류(`ProfileProblem::Procedures`)가 같은 글이다(S2-CG 결정 32절 뒤 문단): 둘을 다른 글로 보인다. 낱말은 `ux.md` 3절의 고정 어휘 안에서 고르고, 새 글이 필요하면 `hbs_view_source.md`에 [출발점]으로 적는다.
4. `ProcedureProblem`의 trait 시험(`hbs_workspace/tests/surface/contract27b`, S2-CG 결정 32절 뒤 문단).
5. `crates/hbs_workspace/tests/registry/rebuild.rs` 88행과 `hbs_workspace.md` 1471행의 낡은 글(옮겨 둔 std 팩을 앞날의 일로 적음, S2-CX 검토의 경미 F2), `hbs_workspace.md` 27.18의 6(S2-CG 결정 23절의 3).

## 필독

- `D:\hbstudio-wt\coord\packages\S2-CG\decisions.md` 23, 29, 32절. `docs\interfaces\hbs_view_source.md`, `hbs_workspace.md`, `docs\spec\ux.md` 3절.

## 계약과 접점

- 바꾸는 것은 위 다섯뿐이다. 목표 3 밖의 동작을 바꾸지 않는다. 고치려면 새 규칙을 정해야 하면 고치지 않고 보고한다.
- 창 없는 시험으로만 시험한다. 데스크톱 입력 합성, GUI 띄우기, 화면을 읽는 도구를 쓰지 않는다(AGENTS 4절).
- 같은 main에서 S2-D3(N 차선의 문서와 정리)가 돈다. 이 꾸러미는 `docs\interfaces\` 가운데 `hbs_view_source.md`와 `hbs_workspace.md`만 고친다.

## 수용 기준

1. 목표 1~5마다 한 일이 보고서에 있고, 목표 3과 4에 시험이 있다.
2. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-GD\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
- gpui 빌드는 느리다. 고치는 동안에는 `cargo.ps1 check --tests`로 확인하고 끝에 시험과 핵심 gate를 돌린다.
