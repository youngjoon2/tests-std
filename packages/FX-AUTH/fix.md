# FX-AUTH 수정 회차 1
- reviewed_commit: 3b115650e71b6e5607701fa6104d7ec1d0552ef7 | base: 47a9638e05bac3925c66fda6e0989ad094dfcd67

보고는 받았다(첫 보고는 `report-r1.md`). 내용의 결함은 없다. 이 회차는 병합 충돌 하나만 다룬다.

## 결함

F1 [주요] `docs/interfaces/hbstudio.md`. 같은 때 돈 FX-RES(main에 병합됨)가 49.11.1 아래에 「49.11.1.1 꾸러미 FX-RES」를 더했다. 이 꾸러미의 49.11.2와 내용 충돌이 난다.
   실패 방식: `git merge-tree --write-tree 1903d2fb 3b115650`이 이 파일에서 CONFLICT로 끝난다. 기대는 두 절이 모두 살아 있는 하나의 트리다.
   - 병합된 main에는 FX-RES의 팔레트 명령 일곱(`commands_wave3.rs`)도 있다. 합친 뒤 `scenario::commands`의 명령 수와 `surface` 시험이 함께 맞아야 한다.

## 이 회차에 허락하는 것

- main의 커밋 `1903d2fb`를 이 가지(`pkg/FX-AUTH`)에 `git merge`로 합치고, 충돌을 네 worktree(`D:\hbstudio-wt\g1`)에서 푸는 것.
- 합친 뒤 두 꾸러미의 시험이 함께 통과하게 고치는 것. 범위는 `scope.txt` 그대로다.
- `scope.txt`의 `base`를 `1903d2fb`로 바꿔 두었다. gate의 경로 검사는 그 커밋 이후의 변경만 본다.

## 범위의 주의

- 보고한 커밋은 다시 쓰지 않는다. 커밋을 더한다.
- 합친 뒤 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
