# FX-D6 판단 D-6이 깬 작성 화면 쪽 시험

## 문제

FX-PLAN(main `4a8258f`)이 판단 D-6을 구현했다.
- 머리 줄을 주석으로 바꿔 부모를 잃은 줄은 오류이고 어느 블록에도 붙지 않는다.
- 주석 줄과 탭 줄은 그 자리에 줄이 있었다면 닫혔을 열린 줄을 닫는다.

이 때문에 핵심 gate 밖의 G 차선 시험이 깨질 수 있다. FX-PLAN이 찾은 것은 `crates/hbs_view_steps/tests/steps/moves.rs`의 `leaving_a_loop_reports_reparented_comment_and_reindented_old_lines`다. 입력이 부모와 자식 사이에 얕은 주석을 둔 꼴이라, 이제 그 `step`이 `orphan-indent`가 된다. 문자열 안의 `.hbt`에 같은 꼴이 더 있을 수 있다. 꼴은 둘이다: 부모와 자식 사이의 얕은 주석, 열 0의 주석 뒤에 오는 본문 줄.

## 목표

아래 크레이트의 시험이 main `4a8258f` 위에서 모두 통과한다. 고치는 것은 시험의 입력과 기대다. 그 시험이 지키려던 동작을 D-6 아래에서도 잡도록 고친다. 그 동작이 D-6 아래에서는 맞는 문서로 생기지 않으면(예: 옮기기의 `reparented`), 시험을 그 사실을 지키는 시험으로 바꾸고 보고에 적는다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-6
- `D:\hbstudio-wt\coord\packages\FX-PLAN\report.md`(D-6의 구현, "계약과 다른 점, 남은 것", 요청 1)
- `docs/interfaces/hbs_script.md` 4.2~4.4

## 범위

- 대상은 범위 파일의 크레이트다. 먼저 그 크레이트들의 시험을 모두 돌려 깨진 것을 찾는다. 그다음 고친다.
- 제품 코드가 D-6과 맞지 않아 깨진 것이면 그 제품 코드를 고친다. 그때는 보고에 무엇이 왜 바뀌었는지 적는다.
- 범위 밖 크레이트(`hbs_view_run`, `hbs_view_results`, `hbs_view_bench`의 `editor.rs` 밖, `hbs_view_monitor`, `hbs_view_packs`, `hbs_view_conversation`, `hbs_view_review`, `hbs_runs`, `hbs_station`, `hbs_assist`, `hbs_agent`, `hbstudio`의 실행 쪽 파일과 시험)는 같은 때 FX-UI2b가 고치는 중이다. 거기서 깨진 시험을 찾으면 고치지 않고 이름과 까닭을 보고한다.

## 수용 기준

1. 범위의 크레이트(`crate` 줄 포함)의 시험이 모두 통과한다. 핵심 gate의 마지막 줄이 `[gate] PASS (core: …)`다.
2. 바꾼 시험마다 그 시험이 이제 잡는 변이 하나를 보고에 이름 붙인다.
3. 범위 밖에서 깨진 시험이 있으면 보고에 나열한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-D6\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.
