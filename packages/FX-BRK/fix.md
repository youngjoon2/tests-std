# FX-BRK 수정 회차 1
- reviewed_commit: b0c3accb618eceb7c8f20334a4c5a6a0c0471d87 | base: 0f3cc0bf9ec77798dd4d55099c57608ddcf9aa73

보고는 받았다(첫 보고는 `report-r1.md`). 내용의 결함은 없다. 이 회차는 병합 충돌 하나만 다룬다. 요청 1·4는 미루고, 요청 2·3은 FX-GEN-W2가 한다(판정의 「FX-BRK의 요청에 대한 판정」).

## 결함

F1 [주요] `crates/hbstudio/tests/hbstudio.rs`. 같은 때 돈 꾸러미들이 이 파일에 시험 모듈 줄을 더했다. FX-LANE의 `mod fx_lane;`이 그렇다. 이 꾸러미의 `mod fx_brk;` 줄과 내용 충돌이 난다.
   실패 방식: `git merge-tree --write-tree 81fe5542 b0c3accb`가 이 파일에서 CONFLICT로 끝난다. 기대는 모든 시험 모듈이 살아 있는 하나의 트리다. 합친 뒤 `fx_brk`와 다른 꾸러미의 시험이 함께 통과해야 한다. 같은 main의 FX-RES와 FX-AUTH의 팔레트 명령이 있으니 `scenario::commands`의 명령 수도 함께 맞아야 한다.

## 이 회차에 허락하는 것

- main의 커밋 `81fe5542`를 이 가지(`pkg/FX-BRK`)에 `git merge`로 합치고, 충돌을 네 worktree(`D:\hbstudio-wt\g2`)에서 푸는 것.
- `scope.txt`의 `base`를 `81fe5542`로 바꿔 두었다.

## 범위의 주의

- 보고한 커밋은 다시 쓰지 않는다. 커밋을 더한다.
- 합친 뒤 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
