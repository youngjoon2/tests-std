# FX-MEAS2 결과 화면의 줄 단위 내보내기와 내보내기의 남은 것

## 문제

FX-MEAS가 남긴 것이다(`packages/FX-MEAS/report.md`의 "리드에게 요청" 1·2·3·6, 판정 「FX-MEAS의 요청에 대한 판정」).

- **화면에 줄 단위 내보내기가 없다.** 명령줄 `hbs export --format csv-lines`는 있다. 결과 화면의 내보내기는 JUnit과 CSV뿐이다. 판정 97은 내보내기의 진입점이 명령줄과 결과 화면 둘 다라고 정했다.
  - 화면 바이트는 `hbs_runs::RunResults::export(format)` → `hbs_record::export`가 짓는다. 그 모델은 줄 단위 형식이 읽는 줄(통과한 줄의 값, `let` 줄, 기록 줄 번호)을 쥐지 않는다.
- **사용법 줄이 낡았다.** `hbs_cli/src/main.rs`의 `EXPORT_USAGE`와 영어 줄이 `--format junit|csv`다.
- **판 2 내보내기가 통째로 실패한다(결함).** 실패·판정 불가·오류인 테스트의 근거 줄이 팩의 그룹 파일에 있으면, 그 파일은 기록 머리의 입력에 없어 사본이 없다. 그래서 `hbs export --format junit|csv` 전체가 `InputUnavailable`로 실패한다. 예: `call lab.check_voltage`의 `expect`가 실패한 경우.

## 목표

1. 결과 화면의 내보내기에 「줄 단위 CSV」가 있다. 팔레트 명령도 있다.
   - 쓴 바이트는 같은 기록의 `hbs export --format csv-lines`와 같다.
   - 있는 파일은 바꿀지 물은 뒤에만 바꾸고, 실행 기록 폴더 안에는 쓰지 않는다(지금 내보내기와 같은 규칙).
2. 명령줄 사용법 줄과 도움말이 `--format junit|csv|csv-lines`를 말한다(두 언어).
3. 판 2 내보내기의 근거 줄이 머리의 입력에 없는 파일(팩의 그룹 파일)에 있으면, 그 줄의 글(`expected`)을 비우고 내보내기는 이어 간다.
   - 머리가 적은 입력의 사본이 없거나 다르면 지금처럼 실패한다.
   - 판 2 바이트가 바뀌는 것은 지금 실패하는 경우뿐이다.

## 판단 (주도 세션)

1. **한 짓기.** 화면과 명령줄은 같은 `hbs_record`의 짓기를 부른다. 화면 쪽에 따로 짓는 코드를 두지 않는다.
2. **손 기준.** 화면 바이트는 FX-MEAS의 손 기준(`hbs_record::fixtures::LINES_RAILS` 등)과 견준다. 판 2의 새 경우는 새 손 기준 기록과 손 기준 출력으로 본다(공통 규칙 2.5).
3. **판 필드.** 판 2의 규칙이 넓어지는 것이다. 지금 손 기준 출력의 바이트는 그대로다.
4. **`fixtures/README.md`는 고치지 않는다**(공통 규칙 3절).

## 필독

- `AGENTS.md`(경로는 절대 경로만. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `packages/FX-MEAS/report.md`, `packages/FX-RES/report.md`(결과 화면의 내보내기)
- `docs/interfaces/hbs_record.md`(내보내기 판 2, 줄 단위 판 1), `hbs_runs.md`, `hbs_view_results.md`, `hbs_cli.md`(`export`), `hbstudio.md`, `docs/spec/scenario-and-export.md`

## 범위

- 범위 파일의 경로다.
- `hbstudio`의 새 시험은 `tests/fx_meas/` 아래에 둔다. `mod fx_meas;` 줄은 `tests/hbstudio.rs`의 `mod fx_lane;` 줄 바로 앞에 둔다(rustfmt가 차례를 바꾸면 그 차례를 따른다).

## 수용 기준

공통 규칙 4절. 더해서:

1. 창 없는 gpui 시험: 결과 화면에서 기록을 골라 줄 단위 CSV로 내보낸 파일이 같은 기록의 손 기준과 바이트로 같다. 팔레트 명령도 같다.
2. 실제 `hbs.exe`의 사용법 줄과 도움말 시험이 새 형식을 말한다.
3. 근거 줄이 팩의 그룹 파일에 있는 실패한 테스트의 기록을 판 2로 내보내면 실패하지 않고, 그 행의 `expected`가 비어 있다. 손 기준 출력과 바이트로 같다.
4. 지금 내보내기 손 기준 시험이 그대로 통과한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MEAS2\report.md`
