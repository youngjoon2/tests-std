# BB3-FIX-UI 화면 (구현 에이전트, g1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다. 이 꾸러미도 GUI를 띄우지 않는다. 화면의 몫은 창 없는 시험으로 닫는다.
- **worktree.** `D:\hbstudio-wt\g1`, 가지 `pkg/BB3-FIX-UI`, base는 `scope.txt`의 `base`다.
- **원천.** 결함의 실패 방식은 `D:\hbstudio-wt\coord\packages\BB3-UI\review.md`의 그 번호에 있다. 판정은 `D:\hbstudio-wt\coord\packages\BB3\judgment.md`다. 먼저 둘을 읽는다.

## 고칠 것

1. **UI-F1 (주요).** 넘치는 영역마다 공통 막대가 넘친 방향에 보인다(J57, `ux.md` 4절).
   - 대상: 검토 상세의 차이 줄 목록(세로, 그리고 줄 바꿈 없는 줄의 가로), 벤치 패널, 벤치 설정(`setup.rs`), 모니터(`hbs_view_monitor/src/lib.rs:581`)
   - 같은 꼴의 다른 곳도 찾는다. 남기는 곳은 이유를 적는다.
2. **UI-F5 (경미).** 메뉴 폭 재기가 메뉴를 열 때마다 모든 항목을 다시 재지 않는다. 바뀐 항목만 재는 것처럼 비용이 항목 수에 묶이지 않게 한다. 비용을 잰 값이나 근거를 적는다.
3. **UI-F6 (경미).**
   - 고정 낱말을 소문자로 쓴 곳을 고친다: Timeline 머리의 `relative`, 슬롯 횟수의 `Repeat unknown`.
   - `Plan`/`계획`처럼 뷰가 직접 쓴 계획 낱말은 `hbs_plan.md` 「계획의 낱말」대로 한 곳에서 짓는다.
4. **UI-F7 (경미).** 문서 탭이 없을 때 「보기 → CSV」의 이유는 이웃 항목과 같은 `열린 문서 탭 없음`이다.
5. **J96의 8.** `.csv` 탭의 「보기 → 원문(.hbt)」이 CSV 원문을 그 이름으로 고르지 않는다.
6. **UI-F8 (경미).** 대화 첨부 줄이 첨부와 어긋나지 않는다: 첫 첨부는 폭 재기 전에도 보이고, 뗀 칩은 곧바로 사라진다.
7. **UI-F9의 화면 몫 (경미).**
   - 벤치의 `ledger_status`를 읽는 곳 없이 짓지 않는다.
   - `hbs_view_results/src/words.rs:648`에서 지은 글을 다시 잘라 빈 키로 채우지 않는다.
8. **UI-F10 (경미).**
   - 단계 보기의 새 동작 둘을 `hbs_view_steps.md`에 적는다: 기한 있는 `wait until`만인 카드의 점선 상자, 역할 행의 표지 줄임.
   - `slots.rs:414`의 조건이 다른 파일의 카드에 닿는지 확인한다. 닿으면 고친다.
9. **UI-F11의 클립보드 몫 (경미).** 붙여넣기 가용성을 정할 때 메뉴·팔레트·탭 전환마다 UI 스레드에서 클립보드 전체를 읽지 않는다. 하지 않으면 근거를 적는다.
10. **UI-F12 (경미).**
    - 한 언어만 보는 시험에 다른 언어를 더한다: `hbs_view_packs/src/problems.rs:299`, `hbstudio/tests/fx_auth/context_menu.rs:259`.
    - `hbs_ui/tests/surface/kit.rs:623`은 제품 동작을 보는 시험으로 바꾼다.
11. **J96의 9.** 용어집에 낱말을 더한다.
12. **J96의 10.** 장면 도구를 고친다: 옛 그림 지우기, 모니터 그림의 장 수와 갤러리, 환영 장면의 가짜 경로. 장면 정의를 바꾸면 장 수와 이름을 보고에 적는다.

## 다른 꾸러미의 몫 (고치지 않는다)

- `hbstudio`의 `assembly_operate*.rs`, `assembly_assist_review.rs`, `tests/aic_f/`: BB3-FIX-OP
- `hbs_view_run`, `hbs_runs`, `hbs_files`: BB3-FIX-OP
- `hbs_plan/src/scenario_csv/`: BB3-FIX-FN. 계획 낱말(3번)은 이 꾸러미가 `hbs_plan`의 낱말 자리에서만 고친다.

## 수용 기준

1. 항목마다 고침과 그것을 잡는 창 없는 시험이 보고에 있다. 예외는 문서만 고치는 8의 앞부분과 11, 그리고 장면 도구다.
2. 사람이 보는 글이 바뀐 곳의 목록(전과 뒤)이 보고에 있다.
3. 핵심 gate PASS.

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-UI <커밋> gate=PASS|FAIL`이다.
