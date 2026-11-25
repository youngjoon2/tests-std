# FX-GEN-W 멀티 프로필: 작업공간과 화면 쪽

## 문제

FX-GEN(main `71bb9f7`)이 범용성 판단 D-19~D-27을 명령줄과 계획에서 고쳤다(`packages/FX-GEN/report.md`). 앱의 작업공간은 아직 예전 규칙이다. 그래서 같은 프로젝트를 `hbs check`와 앱이 다르게 본다.

- **D-19, D-22.** 작업공간의 벤치 층은 목록 프로필(`duts`)의 절차 파일을 읽지 않는다(`hbs_workspace.md` 27.40의 읽기 3, 마지막 문장). 그래서 그 프로필의 그룹을 보지 못한다.
  - 절차 파일의 `import`와 `extends` 사슬의 먼 층 절차도 읽지 않는다.
  - 계획은 이미 `hbs_plan::build_with`와 `ProcedureLayers`로 그것들을 받는다(`hbs_plan.md`).
- **D-21.** 목록 프로필 하나를 찾지 못하거나 읽지 못하면 층 전체가 `Unavailable(ProfileNotLoaded …)`다(27.32의 벤치 층). 명령줄은 그 프로필에 경고를 세우고 나머지를 검사한다.
- **D-20, D-23.** 명령줄의 계획이 하는 검사(쓰이지 않는 역할, 목록 프로필의 역할)를 앱은 계획이 주는 대로 보여야 한다. 작업공간이 계획을 다르게 부르면 결과가 갈린다.
- **GEN-X-05.** 벤치 파일에 남은, 지운 프로필의 이름은 진단을 받지 않는다.
- **병합 간섭(main `ed6518a`).**
  - 시험: `crates/hbs_workspace/tests/scenario_state/mod.rs`의 `a_test_case_must_release_each_role_before_its_boundary_in_both_formats`가 실패한다.
  - 원인: 이 시험은 팩 `parts_two_dimensions`의 첫 팩에 타입 id `supply`를 넣는다. FX-GEN의 GEN-R-15(타입 id는 팩 이름공간 안)가 그 타입을 받지 않는다. 그래서 CSV 대응 선언 둘이 「제공자 또는 철자 없음」으로 거부된다.
  - FX-GEN은 `hbs_plan`의 같은 꼴 시험을 이름공간 안으로 옮겼다. 이 시험은 그 꾸러미의 범위 밖이었다.
- **FX-UI1b 요청 2.** `LayerReason::ProjectFile`이 원인을 싣지 않는다. 그래서 「쓸 수 없음」 뒤에 무엇이 잘못됐는지 보이지 않는다.

## 목표

같은 프로젝트와 같은 실행 프로필이면 앱의 「DUT 프로필과 벤치」 층의 발견이 `hbs check`의 진단과 같다(D-27의 `[var]`와 GEN-X-05의 명령줄 몫은 FX-GEN2). 목록 프로필의 그룹·역할·값이 같은 규칙으로 보인다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md` 8절(D-19~D-27), 9절의 FX-GEN-W 행
- `D:\hbstudio-wt\coord\packages\FX-GEN\report.md`(특히 "리드에게 요청" 4·5와 "설계 결정")
- `D:\hbstudio-wt\coord\packages\FX-UI1b\report.md`(요청 2)
- 검토 원문: `GEN-X\review.md`(GEN-X-01~05), `GEN-C\review-GEN-R.md`(GEN-R-1~6), `GEN-C\review-GEN-V.md`(GEN-V-01~08)
- 설계 2장, 6.9절
- `docs/interfaces/hbs_workspace.md`(27.29~27.46, FR 수정 절들), `hbs_plan.md`, `hbs_bench.md`(17·24·25절), `hbs_cli.md` 20.4(A6·A8·A10)

## 판단 (주도 세션)

1. **작업공간의 벤치 층은 명령줄 적재기와 같은 입력을 계획에 준다.**
   - 목록 프로필마다 사슬, 절차 파일, 그 import 닫힘을 읽는다.
   - 실행 프로필의 먼 층 절차도 읽는다.
   - `build_with`를 부른다.
   - 읽는 규칙은 `hbs_cli.md` 20.4의 A8과 같다. 두 구현이 따로 갈리지 않게 할 방법은 네가 정한다.
2. **D-21.**
   - 목록 프로필을 읽지 못해도 층은 돈다. 그 프로필의 경고가 발견이 된다. 원인은 없음과 읽지 못함을 가른다.
   - 실행 프로필(문맥의 프로필) 자신을 읽지 못하면 지금처럼 `Unavailable(DutProfileNotLoaded)`다.
   - `LayerReason::ProfileNotLoaded`가 쓰이지 않게 되면 지운다. 쓰는 뷰를 함께 고친다.
3. **GEN-X-05.** 벤치 파일이 이름 짓는 DUT 프로필이 프로젝트에 없으면, 그 이름 자리에 경고가 선다.
   - 이 꾸러미는 작업공간의 분석 몫만 한다.
   - 명령줄 `hbs check`의 같은 진단은 FX-GEN2가 한다. 진단의 코드와 글은 그 꾸러미가 쓸 수 있게 보고에 적는다.
4. **`LayerReason::ProjectFile`.** 프로젝트 파일의 문제를 원인으로 싣는다. 공개 열거의 계약 변경이다. 쓰는 뷰가 그 원인을 두 언어로 보인다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-UI2d(g2)가 실행 쪽 화면(`hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbs_view_bench`의 일부, `hbstudio`의 명령과 조립)을 고친다. FX-ENG2(n2)는 `hbs_engine`, `hbs_record`, `hbs_plan`, `hbs_catalog`, `hbs_sim`, `packs/std`, `fixtures/`를 고친다.
- 이 꾸러미는 `hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_files`, `hbs_cli`, 루트 `fixtures/`를 고치지 않는다. 그 크레이트들의 공개 표면은 이미 있는 것을 쓴다. 계획의 공개 표면에 더할 것이 있으면 보고에 요청한다.
- D-27의 `[var]` 키 단위 합침은 이 꾸러미에 없다. 계획·명령줄·오류 말뭉치의 기대가 함께 바뀌어서 FX-ENG2 뒤의 FX-GEN2가 한다.
- 병합 간섭의 시험은 시험의 타입 id를 고친다. 동작을 고치지 않는다.
- `main`의 `crates/hbs_cli/tests/fx_gen` 7개도 병합 간섭으로 실패한다. 그것은 FX-ENG2가 고친다. 이 꾸러미의 gate는 `hbs_cli`를 고르지 않는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. `fixtures/s8/multi_profile/`의 프로젝트로 작업공간 분석의 벤치 층 발견을 보는 시험이 있다.
   - 기대는 `crates/hbs_cli/tests/fx_gen`이 같은 파일과 같은 실행 프로필의 `hbs check`에 기대하는 진단(코드, 줄, 프로필 이름)이다. 손으로 옮겨 적는다.
   - 작업공간 시험은 `hbs.exe`를 띄우지 않는다.
   - 비교할 칸은 셋이다: 목록 프로필의 절차 그룹, 지운 프로필, 쓰이지 않는 역할.
   - 같은 꼴의 변형(보드 지움, 더함)도 본다.
2. 화면 글은 두 언어다. 새 상태 낱말은 짓지 않는다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-GEN-W\report.md`
