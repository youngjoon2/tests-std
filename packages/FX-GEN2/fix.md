# FX-GEN2 수정 회차 1
- reviewed_commit: 41d7459ddd29fae42448075c59376d4cb331cb0c | base: 1903d2fba8bb93d8e1382d7dd6d36a6357bb5f67

보고는 받았다(첫 보고는 `report-r1.md`). 내용의 결함은 없다. 이 회차는 병합 충돌 하나만 다룬다.

## 결함

F1 [주요] `crates/hbs_cli/tests/fx_gen/mod.rs`. 같은 때 돈 FX-SIMCMD(main `82923364`에 병합됨)가 같은 파일의 `code` 칸 기대를 바꿨다(시뮬레이션의 `host_only`를 허락하려다 이 PC의 팩 허용이 없어 거부되는 글). 이 꾸러미의 `procedures` 칸과 `mod fx_gen2;`와 내용 충돌이 난다.
   실패 방식: `git merge-tree --write-tree 82923364 41d7459d`가 이 파일에서 CONFLICT로 끝난다. 기대는 두 꾸러미의 기대가 모두 살아 있는 하나의 트리다. `run.rs`, `hbs_cli.md`, `hbs_plan.md`는 자동으로 합쳐지지만, 합친 뒤 두 꾸러미의 시험(`fx_simcmd`, `fx_gen`, `fx_gen2`, `control`)이 함께 통과해야 한다.
   - 판단 12의 「가리키는 문장」은 이제 main에 그 절(`hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」)이 있으니 실제 절을 가리키는지 확인한다.

## 이 회차에 허락하는 것

- main의 커밋 `82923364387cce1a02f51d7b2d908c6661544424`을 이 가지(`pkg/FX-GEN2`)에 `git merge`로 합치고, 충돌을 네 worktree(`D:\hbstudio-wt\n1`)에서 푸는 것.
- 합친 뒤 두 꾸러미의 시험이 함께 통과하게 고치는 것. 범위는 `scope.txt` 그대로다.
- `scope.txt`의 `base`를 `82923364387cce1a02f51d7b2d908c6661544424`으로 바꿔 두었다. gate의 경로 검사는 그 커밋 이후의 변경만 본다.

## 범위의 주의

- 보고한 커밋은 다시 쓰지 않는다. 커밋을 더한다.
- 합친 뒤 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
