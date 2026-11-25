# FX-STOP 사람의 정지와 실행 기록

## 문제

전체 검토 FR에서 실행 기록과 관련한 결함이 나왔다. 물결 1의 FX-ENG1과 FX-CLI가 범위 밖이라 남긴 것이다(`packages/FX-ENG1/report.md`, `packages/FX-CLI/report.md`의 "리드에게 요청").

- 사람이 실행을 정지한 사실이 기록에 남지 않는다. 그래서 정지한 실행이 통과·종료 코드 0으로 접힌다. 선택했으나 돌지 않은 테스트는 기록에서 사라진다(FR-FNA-2).
- 정지 뒤 남은 판정 줄의 미평가 때문에, 꼬리까지 있는 완전한 기록을 접기가 거부한다(FR-FNA-3).
- 잘못된 제어 줄 하나를 원인 `eof`인 제어 상실로 기록한다(FR-FNB-13).
- `hbs run`의 결과 줄에 실행 프로필이 없다(GEN-X-08의 콘솔 몫).
- 콘솔에 노드 오류가 나오지 않는다(FR-GAP-7의 콘솔 몫).
- 기록 머리의 `inputs[].path`가 받은 글 그대로라 PC와 호출에 따라 달라진다(GEN-R-18의 기록 몫).
- `safe_order_incomplete`의 기록 글이 한국어이고, 명령줄 안내가 한 언어다(FX-ENG1 요청 2).

## 목표

아래 판단대로 기록, 접기, 내보내기, 명령줄이 사람의 정지와 실행 문맥을 정직하게 보인다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙)
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-1과 9절
- `D:\hbstudio-wt\coord\packages\FX-ENG1\report.md`의 요청 1~4, `D:\hbstudio-wt\coord\packages\FX-CLI\report.md`의 요청 2
- 지적 원문: `FR-C\review-FNA.md`(FR-FNA-2, 3), `FR-C\review-FNB.md`(FR-FNB-13), `FR-C\review-GAP.md`(FR-GAP-7), `GEN-X\review.md`(GEN-X-08), `GEN-C\review-GEN-R.md`(GEN-R-18)
- 설계 6.7절(판정 낱말), 7장(종료 코드, 기록, 종료 경로), 8장
- `docs/interfaces/hbs_record.md`, `hbs_wire.md`, `hbs_engine.md` 17.11·17.12, `hbs_cli.md`, `docs/spec/scenario-and-export.md`, `docs/spec/ux.md` 3절

## 판단 (주도 세션, D-1을 구체로)

1. **정지 사실.** 기록은 사람의 정지를 새 줄 종류로 싣는다. 무엇이 실리는지:
   - 종류: 첫 정지 또는 두 번째 정지
   - 정지를 받아들인 때의 위치(테스트와 step)와 시각, 시계 이름
   - 디버그 Stop과 실행 정지 모두 같은 줄이다
   줄의 철자와 필드 이름은 구현 에이전트가 정하고 `tools/policy/wire-fields.txt`에 더한다.
2. **판정.**
   - 정지가 끊은 테스트는 `중단`(aborted)이다. 이유는 정지의 종류다.
   - 선택했으나 정지 때문에 돌지 않은 테스트는 `미평가`(not_evaluated)다. 이유 철자는 `stopped`이고 화면 글은 「정지」/「Stop」이다. 새 상태 낱말은 짓지 않는다. 이유는 낱말이 아니다.
   - 정지 뒤 남은 판정 줄의 미평가는 접기를 막지 않는다. `hbs_record.md` 6.5 규칙 8을 정지에 넓힌다.
3. **종료 코드.** 설계 7장의 종료 코드 표에서 `중단`이 받는 값이다. 0이 아니다.
4. **판.** 기록 판을 올린다. 접기는 판 1과 새 판을 모두 받는다. 내보내기 판은 FX-ENG1이 올린 판 2에 이 사실(중단의 이유, 돌지 않은 테스트)을 싣는다. 판 3으로 올려야 하면 올린다.
5. **제어 상실의 원인(FR-FNB-13).** `ControlLoss`에 잘못된 제어 줄의 갈래를 더한다. 철자는 구현 에이전트가 정한다. 진단에 쓰는 원인과 같은 뜻이어야 한다.
6. **결과 줄.**
   - `hbs run`의 판정 줄이 실행 프로필을 보인다. 실행 하나에 한 번, 머리에 보여도 된다.
   - 정지와 노드 오류도 판정 줄처럼 보인다.
   - 사람용 글은 두 언어다.
7. **입력 경로.** 기록 머리의 `inputs[].path`에는 프로젝트 뿌리에 대한 상대 경로를 쓴다. 가름표는 `/`다. 뿌리 밖이면 지금처럼 받은 글을 쓴다. 앱 쪽(`hbs_runs`)이 보내는 경로는 이 꾸러미의 몫이 아니다(FX-UI2c).

## 범위

- 범위 파일의 경로다. `hbs_cli`에서는 `output.rs`, `run.rs`, `run_inputs.rs`, `engine_control.rs`, `load_text.rs`와 그 시험만이다. `hbs_cli`의 다른 파일은 같은 때 FX-CLI2가 고친다.
- 새 시험은 `crates/hbs_cli/tests/fx_stop/` 아래에 두고, `mod fx_stop;` 줄을 `tests/hbs_cli.rs`의 `mod fx_cli;` 줄 바로 뒤에 둔다.
- 화면(`hbs_runs`, `hbs_view_*`)은 고치지 않는다. 기록 API를 바꾸면 그 크레이트의 컴파일이 깨지지 않게 한다. 깨지면 그 자리를 보고한다. 화면 표시는 FX-UI2c가 이 꾸러미 뒤에 한다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 시뮬레이션과 재생 상대로 시험한다: 첫 정지만 한 실행, 두 번째 정지까지 한 실행, 디버그 실행의 Stop. 각각에서 확인한다:
   - 기록이 접힌다.
   - 끊긴 테스트는 `중단`이고 이유가 있다.
   - 돌지 않은 선택 테스트는 `미평가(정지)`다.
   - 종료 코드가 0이 아니다.
   - JUnit·CSV·`hbs run` 콘솔이 같은 사실을 보인다.
2. 판 1 기록을 지금처럼 접는 시험이 남아 있다.
3. 잘못된 제어 줄 하나로 끝난 실행의 기록이 그 원인을 이름으로 싣는다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-STOP\report.md`
