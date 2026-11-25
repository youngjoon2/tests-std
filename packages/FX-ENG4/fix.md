# FX-ENG4 수정 회차 1
- reviewed_commit: f052bb7c8972c114091364c9ef5f3d1b9a17781a | base: d8a989707500b3e8339321519ae75b9956391f22

보고는 받았다. 내용의 결함은 없다. 이 회차는 병합 충돌 하나만 다룬다.

## 결함

F1 [주요] `crates/hbs_engine/src/stream.rs`. 같은 때 돈 FX-ENG3(main `8665f0c1`에 병합됨)과 내용 충돌이 난다.
   - 충돌 자리: `EventLine::item`의 첫머리, 창 끝(`at_end`) 근처.
   - FX-ENG3이 고친 것: 원천 항목을 파생 항목으로 바꾸는 추출과 못 읽은 줄의 원문.
   - FX-ENG4가 고친 것: 약한 항목.
   실패 방식: `git merge-tree --write-tree 8665f0c1 f052bb7c`가 이 파일에서 CONFLICT로 끝난다. 기대는 두 동작이 모두 살아 있는 하나의 트리다. FX-ENG3의 파생 읽기 시험과 FX-ENG4의 약한 항목 시험이 함께 통과해야 한다.

## 이 회차에 허락하는 것

- main의 커밋 `8665f0c1`를 이 가지(`pkg/FX-ENG4`)에 `git merge`로 합치고, 충돌을 네 worktree에서 푸는 것.
- 합친 뒤 FX-ENG3의 시험과 이 꾸러미의 시험이 함께 통과하게 고치는 것. 범위는 `scope.txt` 그대로이고, FX-ENG3이 고친 `hbs_catalog`, `hbs_plan`은 고치지 않는다.
- `scope.txt`의 `base`를 `8665f0c1`로 바꿔 두었다. gate의 경로 검사는 그 커밋 이후의 변경, 곧 이 꾸러미의 변경과 충돌 풀이만 본다.

## 범위의 주의

- 보고한 커밋은 다시 쓰지 않는다. 커밋을 더한다.
- 합친 뒤에도 핵심 gate를 통과시킨다.
