# FX-PAUSE 기다림 중의 일시 정지가 실행을 내부 오류로 끝냄

## 문제

FX-CREDIT이 실제 `hbs.exe engine`과 `hbs-sim.exe`로 재현했다(`packages/FX-CREDIT/report.md`의 「목표 4」와 「리드에게 요청」 1). 두 번 돌려 두 번 모두 같았다.

**증상**
- 실제 속도가 아닌 시뮬레이션 디버그 실행에서, 기다림만 이어지는 구간에 사람이 일시 정지를 한다.
- 엔진은 Pause를 받아들이고 `debug.changed` Paused를 낸다. 그런데 곧 실행이 끝나고, 그 뒤의 Stop은 `debug_run_ended`로 거부된다.
- `run.finished`는 `exit_code 4`, `complete:false`다.
- 엔진의 stderr는 `hbs: internal error: engine refused host input: no wait is outstanding`, `hbs: Incomplete record: <폴더>`다.
- 기록은 꼬리 없이 미완이다.

**길** (보고가 읽은 코드, `crates/hbs_cli/src/session.rs`)
1. 일시 정지가 엔진의 기다림을 거둔다(`SessionControl::Pause`).
2. 그런데 그 기다림의 `sim.advance`는 이미 보내졌고, `Drive::wait`가 같은 교환을 계속 기다린다.
3. 그 답을 `Drive::advance`가 `Input::TimeReached`로 넘기고, 엔진은 거둔 기다림의 답이라 거부한다.

**재현 시험**: 커밋하지 않은 `packages/FX-PAUSE/repro.rs`(조율 폴더). `hbs_cli` 시험 모듈 하나다. 지금 코드에서는 늘 실패한다.

## 목표

1. 시뮬레이션 실행의 어떤 순간에 온 일시 정지·정지·건너뛰기도 실행을 내부 오류로 끝내지 않는다.
   - 일시 정지는 실행을 세운다(Paused).
   - 그 뒤의 계속과 정지는 지금 계약대로 간다.
   - 기록은 완결된다.
2. 일시 정지가 선 순간에 시뮬레이터와 엔진의 시각이 같다. 화면의 위치와 시각이 한 시계에서 온다.
3. 실제 속도의 길(`pace_until`)은 지금처럼 기다림의 시작에서 신호를 적용한다. `sim.advance`를 보낸 뒤의 짧은 동안은 아래 판단 1의 규칙을 따른다.

## 판단 (주도 세션)

1. **보낸 `sim.advance`의 답이 오기 전에는 엔진의 기다림을 거두지 않는다.**
   - 실제 속도가 아닌 실행에서, `sim.advance`가 걸린 동안 받은 신호(일시 정지, 정지, 디버그 조작)는 미룬다.
   - 그 답을 `TimeReached`로 엔진에 준 뒤에 적용한다.
   - 그래서 일시 정지는 그 기다림의 끝(`to`)에 선다. 가상 시간은 빨리 가므로 사람이 느낄 늦음은 없다.
   - 보고의 (가)안(답을 버리고 기다림의 시작에 서기)은 고르지 않는다. 시뮬레이터와 엔진의 시각이 갈리고, 거둔 기다림 위에 온 스트림 항목의 규칙이 새로 필요하다.
   - 미룬 신호를 잃거나 두 번 적용하지 않는다. 미룬 동안 엔진 세션이 끝나면, 그 신호는 지금처럼 끝난 실행의 거부를 받는다.
2. **엔진이 호스트 입력을 거부한 끝**(내부 오류, 종료 4, 꼬리 없는 기록)은 지금 계약(`hbs_cli.md`, `hbs_record.md`의 미완)이 정한 끝인지 확인해 보고한다.
   - 계약과 다르면 고치지 않고 「계약과 다른 점」에 적는다.
   - 이 꾸러미의 목표는 그 길에 닿지 않는 것이다.
3. 새 설정, 재시도, 대신 세우는 길이 없다.
4. `fixtures/README.md`는 고치지 않는다(공통 규칙 3절).

## 필독

- `AGENTS.md`(경로는 절대 경로만. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다. 변이 확인도 편집 도구로 하고 되돌린다. 하위 에이전트를 띄우지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`
- `packages/FX-CREDIT/report.md`, `packages/FX-START/report.md`(실제 속도), `packages/FX-PAUSE/repro.rs`
- `docs/interfaces/hbs_cli.md`(엔진 모드, 디버그 조작, 「엔진 제어의 시작 … (FX-START)」 절과 FX-CREDIT의 관찰 항목), `hbs_engine.md`(호스트 입력, 일시 정지)

## 범위

- 범위 파일의 경로다.
- 재현 시험은 `crates/hbs_cli/tests/fx_pause/` 아래에 두고, `tests/hbs_cli.rs`에 `mod` 줄을 더한다.
- 시험은 사건으로 촉발한다. sleep을 쓰지 않는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 재현 시험이 실제 `hbs.exe engine`과 `hbs-sim.exe`로 통과한다.
   - 기다림만 이어지는 구간의 일시 정지가 Paused로 선다.
   - Stop이 받아들여진다.
   - `run.finished`가 완결이고, 기록에 꼬리가 있다.
2. 일시 정지가 선 순간의 엔진 시각과 시뮬레이터 시각이 같음을 시험이 본다.
3. 디버그 건너뛰기와 정지도 `sim.advance`가 걸린 동안 오면 같은 규칙을 따른다. 둘 중 하나 이상을 시험이 본다.
4. 실제 속도 실행의 기존 시험(FX-START)이 그대로 통과한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-PAUSE\report.md`
