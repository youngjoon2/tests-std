# FX-RES 결과 흐름 (소유자 제안 묶음, 판정 97)

## 문제

전체 검토 FR의 제안 셋을 소유자가 받아들였다(판정 97, "권장대로 진행"). 내용은 `packages/FR/judgment.md` 6절의 「결과 흐름」 행이다. 셋 모두 실행이 끝난 뒤 판정을 읽고 정리하는 데 조작이 많이 드는 문제다.

- **FR-UXB-33.** 실행이 끝나면 실행 패널은 「끝남」만 보인다. 판정 요약(통과·실패·그 밖의 수)도, 결과로 바로 가는 길도 없다. 결과 보기에는 실패만 보기와 다음·이전 실패로 가기가 없다.
- **FR-UXB-34, FR-GAP-10의 (1).** JUnit·CSV 내보내기는 명령줄로만 된다(OD-7.1). 폴더 경로를 손으로 옮겨야 하고, PowerShell 5.1의 `>`가 UTF-16으로 바꾸는 함정도 있다.
- **FR-UXB-35.** 기록 걷기에 처음으로와 한 걸음 뒤로가 없다. 기록은 하나씩만 지우고, 지울 기록들의 크기를 볼 수 없다.

## 목표

1. 끝난 실행의 판정 요약이 실행 패널에 보이고, 거기서 결과 보기로 간다.
2. 결과 보기에서 실패만 보기, 다음·이전 실패로 가기가 된다.
3. 고른 기록을 결과 보기와 팔레트에서 JUnit이나 CSV 파일로 내보낸다.
   - 출력은 명령줄 `hbs export`와 같은 바이트다. 내보내기 판 2(FX-ENG1)를 따른다.
   - 사용자가 저장할 파일을 고른다.
4. 기록 걷기에 「처음으로」와 「한 걸음 뒤로」가 있다.
5. 이력에서 여러 기록을 고른다. 고른 기록의 수와 전체 크기를 보고, 한 번의 확인으로 지운다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 1·2절, 6절
- 지적 원문: `FR-C\review-UXB.md`(FR-UXB-13, 33, 34, 35), `FR-C\review-GAP.md`(FR-GAP-10)
- `packages/FX-UI2d/report.md`: 기록 걷기의 팔레트 명령 일곱, `RecordAction`, `action_reason`이 이미 있다.
- `packages/FX-UI2c/report.md`, `packages/FX-ENG1/report.md`(내보내기 판 2)
- 설계 10장(결과), 16장의 OD-7.1과 EXE-6·EXE-7
- `docs/spec/ux.md`(3절 상태 낱말, 결과 화면 절), `docs/spec/zed-reference.md` 20.3(`StepBack`)
- `docs/interfaces/hbs_view_results.md`, `hbs_view_run.md`, `hbs_runs.md`, `hbs_run_store.md`, `hbs_record.md`(내보내기), `hbstudio.md`

## 판단 (주도 세션)

1. **판정 요약의 낱말.**
   - 판정 낱말은 ux 3절의 고정 어휘다. 요약은 판정마다의 수다.
   - 0인 판정은 보이지 않아도 된다. 다만 기록이 없거나 접지 못한 실행에 「통과 0」 같은 요약을 짓지 않는다. 그때는 지금의 끝 사실과 이유를 보인다.
2. **내보내기의 쓰기.**
   - 바이트는 `hbs_record`의 내보내기 함수가 짓는다. `hbs.exe`를 띄우지 않는다.
   - 파일 쓰기는 IO 계층에서 한다. 쓰기 실패는 경로와 원인을 보인다.
   - 이미 있는 파일은 확인 없이 덮어쓰지 않는다.
3. **OD-7.1을 넓힌다.** 명령줄 진입점은 그대로 두고 결과 화면 진입점을 더한다. 계약 문서와 `hbs_view_results.md`에 적는다. 설계 16장의 OD-7.1 문장은 문서 꾸러미가 고친다(보고에 적는다).
4. **여러 기록 지우기.**
   - 고르기는 이력 목록의 여러 행 고르기다(Ctrl·Shift 누름, 키보드).
   - 지울 수 없는 기록(실행 중, 결과 보기가 연 기록, 읽지 못하는 폴더)은 이유와 함께 빠진다. 나머지만 지운다. 하나라도 지우지 못하면 무엇을 왜 못 지웠는지 보인다.
   - 지우는 것은 실행 폴더뿐이다. 그 밖의 파일은 건드리지 않는다.
5. **한 걸음 뒤로.** 기록 걷기는 기록을 읽는 것이라 뒤로 가도 장비나 엔진에 아무것도 보내지 않는다. 뒤로 간 자리의 상태(변수, 위치)는 그 자리까지 접은 값이다. 앞으로 갔다가 돌아와도 같은 자리면 같은 값이다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-GEN-W(g1)가 작업공간과 편집 쪽 뷰(`hbs_workspace`, `hbs_view_problems`, `hbs_view_source`, `hbs_view_command`, `hbs_view_diagram`, `hbs_view_steps`)를 고친다.
- 같은 때 FX-ENG2(n2)가 `hbs_engine`, `hbs_record`, `hbs_plan`, `hbs_catalog`, `hbs_sim`, `hbs_schema`의 판정 낱말, `fixtures/`를 고친다.
- 이 꾸러미는 그 크레이트들을 고치지 않는다. `hbs_record`의 내보내기는 지금의 공개 표면으로 부른다.
- `hbstudio`의 새 시험은 `tests/fx_res/` 아래에 두고, `mod fx_res;` 줄을 `tests/hbstudio.rs`의 `mod fx_ui2d;` 줄 바로 뒤에 둔다. 새 팔레트 명령은 새 표(예: `commands_wave3.rs`)에 둔다.
- `hbs_view_results/src/words.rs`의 미평가 이유와 `hbs_runs::not_run_text_in`의 새 이유는 FX-UI2e의 몫이다. 고치지 않는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 목표마다 창 없는 gpui 시험이 있다. 손 기록(판 1과 판 2)을 실행 폴더에서 연다.
2. 화면 내보내기의 바이트가 같은 기록의 `hbs_record` 내보내기 바이트와 같은지 시험한다. 기대는 손으로 쓴 내보내기 기준 파일이다.
3. 여러 기록 지우기는 확인 겹침을 거치고, 지우지 못한 것과 그 이유를 보인다.
4. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-RES\report.md`
