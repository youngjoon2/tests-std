# S2-C3m 2단계: S2-C3를 main에 합친 트리 (충돌 셋과 3b 병합의 맞춤)
- package: S2-C3m | 단계: 2 | 물결: 계약 3부의 병합 | 차선: N

## 문제

N 계약 3부(S2-C3, 가지 `pkg/S2-C3`의 머리 `9af6608`)가 행 h1~j3을 마쳤다. 그 가지는 main `78149aa`에서 갈라졌고, 그 뒤 main에 S2-C4, S2-N6~N10, G 차선 꾸러미들이 병합되었다. 주도 세션이 main `0acdb2d` 위에 `9af6608`을 병합하기 시작했고(`--no-commit`), 세 파일이 충돌했다. 주도 세션은 충돌을 손으로 풀지 않는다. 이 꾸러미가 푼다.

- 충돌: `crates/hbs_sim/tests/hbs_sim.rs`(머리 주석과 모듈 목록), `docs/interfaces/hbs_catalog.md`, `docs/interfaces/hbs_plan.md`.
- 행 j0의 요청 1(`D:\hbstudio-wt\coord\packages\S2-C3\report.md`의 부록 "행 j0의 보고"): 3b 병합에서 맞출 자리.
  - (a) `hbs_sim`: main의 `src/world.rs`가 정격 거부를 `Rejected`가 아니라 행 j0이 더한 `OutsideRating`으로 답한다. main의 `tests/ratings/`, `tests/demo_twin/`과 정격 거부를 `Rejected`로 기대하는 사례를 그 답에 맞춘다. `hbs_sim.md` 1~16절의 정격 문장을 행 j0이 고친 2.2, 5.5의 2, 13.13에 맞춘다.
  - (b) `hbs_catalog`: main의 `src/build.rs`가 `Content::pack_units`(행 j0이 더한 선언 목록, `hbs_catalog.md` 23.13)를 채운다. `src/fixtures/registry.rs`와 `src/fixtures/demo.rs`의 레지스트리가 그 목록을 싣는다(예: `registry_demo()`의 `(demo, rpm)`).
  - (c) 행 j0이 고친 `hbs_sim.md`, `hbs_catalog.md`의 줄이 main의 같은 문서와 부딪는 곳.

## 목표

- `D:\hbstudio-wt\n1`(가지 `pkg/S2-C3m`)의 진행 중인 병합을 끝낸다: 세 충돌을 두 쪽의 뜻을 모두 지켜 풀고, 위 (a)~(c)를 맞추고, 병합 커밋 하나로 커밋한다.
- 그 트리에서 범위의 N 크레이트 시험이 모두 통과한다.

## 필독

- `D:\hbstudio-wt\coord\packages\S2-C3\brief.md`, `report.md`(특히 부록 "행 j0의 보고"), `S2-C\decisions.md` 29~37절.
- main에 병합된 꾸러미 가운데 충돌한 파일을 바꾼 것의 보고: `S2-N10\report.md`(`hbs_sim`), `S2-N6\report.md`, `S2-C4\report.md`(`hbs_catalog`), `S2-N9a\report.md`(`hbs_plan`).
- 계약 문서 `hbs_sim.md`, `hbs_catalog.md`, `hbs_plan.md`.

## 계약과 접점

- 충돌 풀기는 두 쪽의 변경을 모두 담는다. 한쪽을 버려야 풀리면 멈추고 보고한다.
- 위 (a)~(c) 밖의 동작을 바꾸지 않는다. 시험의 기대를 바꾸는 곳은 (a)의 정격 거부 답뿐이고, 고친 사례마다 근거를 보고서에 적는다.
- `git merge --abort`, `reset`, `checkout`으로 병합을 되돌리지 않는다. 진행 중인 병합을 그대로 끝내 `git commit`(병합 커밋)으로 남긴다. 메시지는 `S2-C3m: S2-C3(9af6608)를 main(0acdb2d)과 합침 (충돌 셋, 3b 병합의 맞춤)`이고 세션이 주는 귀속 줄로 끝낸다.
- 핵심 gate의 범위 파일은 `D:\hbstudio-wt\coord\packages\S2-C3m\scope.txt`(base `0acdb2d`)다.

## 범위 밖

- 검토의 지적(S2-C3의 별도 검토가 돈다. 그 수정 회차는 이 트리 위에서 따로 한다). G 차선 크레이트.

## 수용 기준

1. 진행 중이던 병합이 병합 커밋 하나로 끝났고 충돌 표지가 없다.
2. (a)~(c)가 맞춰졌다.
3. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-C3m\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
