# FX-CLI3 명령줄의 남은 손질

## 문제

물결 2의 앞 꾸러미들이 범위 밖이라 남긴 작은 몫이다(`packages/FR/judgment.md` 9절의 FX-CLI3 행).

1. `hbs help`(와 `hbs --help`, 명령 없음의 글)에 `permit` 명령이 없다(`packages/FX-CLI2/report.md` 요청 1).
2. `crates/hbs_cli/src/engine_control.rs`의 `protocol_message`(제어 통로 세부, 예: 시작 거부 `NotStarted.message`)가 한국어 한 벌이다(FX-CLI 요청 4의 남은 몫, FX-CLI2 요청 2). 두 언어를 실으려면 제어 답에 두 언어 멤버가 필요할 수 있다. 그때는 FX-CLI가 오류 답에 더한 `data.reason {en, ko}`와 같은 꼴로, 묶음 C의 더하기로 한다.
3. `hbs_run_store::list_runs`를 제품에서 더 쓰지 않는다(`packages/FX-UI2c/report.md` 요청 1). 자기 시험을 `list_run_folders`로 옮기고 지운다. `docs/interfaces/hbs_run_store.md`의 소비자 줄(299행 부근)을 고친다(같은 보고 요청 2).
4. `docs/interfaces/hbs_record.md`의 판 2 손 기준 수가 낡았다. "여덟 파일"을 아홉(`torn-tail.csv` 포함)으로 고친다(`packages/FX-MRG/report.md` 요청 1).

## 목표

네 가지가 끝난다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙)
- 위에 든 보고들의 해당 요청
- `docs/interfaces/hbs_cli.md`, `hbs_wire.md`(제어 답), `hbs_engine_client.md`, `hbs_run_store.md`, `hbs_record.md`

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-GEN이 `hbs_cli`의 적재기·`check.rs`·`tests/check`·`tests/fx_gen`을 고치고, `hbs_cli.md`의 끝에 절을 붙인다. 겹치지 않게:
  - 이 꾸러미의 `hbs_cli.md` 변경은 파일 끝이 아니라 그 내용이 걸린 절(도움말이면 FX-CLI 절의 도움말 항목 곁, 제어 글이면 22절 곁) 안에 둔다.
  - 새 시험은 기존 폴더(`tests/fx_cli`, `tests/binary`, `tests/control`)에 둔다. `tests/hbs_cli.rs`에 모듈 줄을 더하지 않는다.

## 수용 기준

공통 규칙 4절. `hbs help`·`hbs --help`의 글과 `protocol_message`의 글을 실제 `hbs.exe`로 `--lang` 없음, `en`, `ko`에서 대조하는 시험이 있다. 프로세스로 닿지 않는 글은 단위 시험으로 대조하고 그 까닭을 적는다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-CLI3\report.md`
