# FX-MRG2 기록 머리의 상대 경로와 결과 화면의 문서 연결

## 문제

FX-STOP(main `3efe2ca`)이 GEN-R-18의 기록 몫을 구현했다. 기록 머리의 `inputs[].path`는 이제 프로젝트 뿌리 아래면 뿌리에 대한 상대 경로이고 가름표는 `/`다(`packages/FX-STOP/report.md`, `docs/interfaces/hbs_cli.md`의 7.5절, `hbs_record.md`).

그런데 결과 화면은 기록의 입력 경로를 열린 문서의 경로와 글자 그대로 견준다. 문서 쪽은 절대 경로다(`crates/hbs_view_results/src/record.rs` 662행 부근, `d.path.as_ref() == path`). 그래서 새로 쓴 기록의 결과 행이 열린 문서와 이어지지 않는다(`문서가 열려 있지 않음`).

main의 전체 gate에서 `hbstudio`의 `run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes`가 `crates/hbstudio/tests/run/real.rs:325`에서 실패한다. 결과 행의 연결이 `LinkState::Same`이 아니다. 로그는 `D:\hbstudio\target\lead\fx-stop-main-full.log`다.

## 목표

- 결과 화면(과 기록을 원문 줄로 잇는 다른 곳, 예: 판정 행에서 원문으로)이 기록 머리의 상대 경로를 그 기록의 프로젝트 뿌리에 대어 풀어서 열린 문서와 잇는다.
- 판 1 기록의 경로(받은 글 그대로, 절대 경로일 수 있다)도 지금처럼 잇는다.
- 프로젝트 뿌리는 짐작하지 않는다. 기록이 어디서 왔는지(실행 폴더가 `<프로젝트>/.hbstudio/runs/<실행>`인 것, 또는 작업공간의 열린 프로젝트)에서 정해지는 길만 쓴다. 정할 수 없으면 지금처럼 `문서가 열려 있지 않음`이다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FX-STOP\report.md`(GEN-R-18의 기록 몫)
- `docs/interfaces/hbs_view_results.md`, `hbs_runs.md`, `hbs_record.md`의 머리, `hbs_cli.md` 7.5절

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-UI1b가 작성 쪽 화면과 `hbs_workspace`를, FX-GEN이 계획·적재기를 고친다. 그 크레이트는 고치지 않는다.

## 수용 기준

1. 위 시험이 통과한다.
2. 상대 경로 기록과 절대 경로(판 1) 기록이 각각 열린 문서와 이어지는 시험이 있다. 각 시험이 잡는 변이를 보고에 적는다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FX-MRG2\report.md`(AGENTS.md 8절의 꼴). 조율 폴더에 쓰지 못하면 마지막 메시지에 보고 본문 전체를 둔다.
