# FX-ENG4 기록에 남는 끝과 원천

## 문제

FX-ENG2가 범위 밖이라 남긴 기록 쪽 결함이다(`packages/FX-ENG2/report.md`의 "리드에게 요청" 1·3·6·7). 판정은 `packages/FR/judgment.md`의 「FX-ENG2의 요청에 대한 판정」이다.

- **비정상 끝의 `not_run`(FX-STOP 요청 2).**
  - 사람의 정지만 남은 선택 테스트를 `not_run`으로 남긴다.
  - 다른 끝에서는 남은 선택 테스트가 기록에서 사라진다: 안전 상태로(`SessionControl::Safety`), 제어 상실, 포트 상실, 유휴·일시 정지 만료, 저장되지 않은 안전 계획.
  - 엔진의 자리: `control.rs`의 `control_boundary`, `ladder.rs`의 걷기 끝(`leave_all`), `run.rs`의 포트 상실.
- **`let`의 원천(FR-FNA-25).** 코드 명령의 `let x = call …`과 `let y = $x`가 `let` 줄을 남기지 않는다.
  - `let` 줄의 `reading`이 `<역할>.<읽기>` 철자뿐이라 담을 자리가 없다.
  - `LetEvent`의 `role`·`reading`도 같은 까닭이다.
- **명령줄의 `stopped` 낱말.** `hbs_cli/src/output.rs`의 `not_evaluated`에 `stopped` 갈래가 없다. 주석("이 빌드가 읽는 모든 이유가 갈래에 있다")도 이제 틀리다.
- **사건 줄의 약한 항목(D-3을 넓힘).** 약한 출처나 「모름」 낱말의 맞는 항목 하나가 사건 `expect`를 그 자리에서 판정 불가로 끝낸다(`hbs_engine.md`의 E8). 폴링 줄은 FX-ENG2가 이미 고쳤다.

## 목표

위 실패 방식이 나오지 않고, 판정대로 계약 문서와 기준 기록이 바뀐다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-1·D-3, 「FX-ENG2의 요청에 대한 판정」
- `packages/FX-ENG2/report.md`(전체), `packages/FX-STOP/report.md`
- 지적 원문: `FR-C\review-FNA.md`(FR-FNA-2, 10, 25)
- 설계 6.5~6.7절, 7장(기록, 종료 경로)
- `docs/interfaces/hbs_engine.md`(5.3, 5.5, 16.27, FX-STOP 절), `hbs_record.md`(기록 판 2), `hbs_wire.md`, `hbs_cli.md`(결과 줄)

## 판단 (주도 세션)

1. **`not_run`의 이유.**
   - 선택한 테스트가 모두 돌기 전에 실행이 끝나고 기록부가 아직 쓸 수 있으면, 남은 선택 테스트마다 `not_run`과 그 끝의 이유를 쓴다.
   - 기록부 자체가 실패한 끝은 쓸 수 없다. 접기가 미완 기록으로 보인다(지금 그대로).
   - `NotRunReason`은 `#[non_exhaustive]`로 한다. 명령줄과 화면은 모르는 철자를 「이 버전이 모르는 값」과 철자로 보인다.
   - 철자는 네가 정한다. 제안은 `safety_requested`, `control_lost`, `port_lost`다.
   - 접기 규칙 5를 정지 밖의 끝에 넓힌다.
   - 종료 코드는 설계 7장의 그 끝의 값 그대로다.
2. **`let`의 원천.**
   - `let` 줄의 `reading`을 선택으로 한다.
   - 코드 명령의 출력(`command`: id와 출력 이름)이나 이름 복사(`from`: 이름)를 더한다. 셋 가운데 정확히 하나다.
   - 판 2의 철자 표를 넓히는 계약 변경이다. 판을 올려야 하면 올리고, 접기는 앞 판을 모두 받는다.
   - 화면 표시는 FX-UI2e가 한다.
3. **사건 줄의 약한 항목.**
   - 약한 맞는 항목은 사건 `expect`를 끝내지 않는다.
   - 끝까지 강한 맞음이 없고 약한 맞음이 있었으면 판정 불가(약한 근거)이고, `origin`은 그 출처다.
   - 기준 기록 `stream_faults`와 그 기대를 손으로 다시 쓴다.
4. **명령줄 낱말.** `stopped`의 낱말은 FX-STOP이 정한 「정지」/「Stop」(`미평가(정지)`)이다. 새 `not_run` 이유의 낱말도 두 언어로 짓는다. 상태 낱말이 아니라 이유 라벨이다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-ENG3(n2)가 `hbs_engine`(시뮬레이션의 코드 명령, 적합 검사, 파생 읽기), `hbs_plan`의 사전 점검, `hbs_sim`, `hbs_catalog`를 고친다.
  - 이 꾸러미는 엔진의 끝(`control.rs`, `ladder.rs`, `run.rs`의 끝 경로), `let`, 사건 판정만 고친다.
  - 계약 문서는 다루는 절 곁에 쓴다.
- 화면(`hbs_runs`, `hbs_view_*`)은 고치지 않는다(N 차선). 기록 API는 넓히기만 해서 그 크레이트들이 그대로 컴파일되게 한다. 깨질 수밖에 없으면 그 자리를 보고한다.
- 새 시험은 `crates/hbs_cli/tests/fx_eng4/`에 두고, `mod fx_eng4;` 줄을 `tests/hbs_cli.rs`의 `mod fx_stop;` 줄 바로 뒤에 둔다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 끝마다(안전 상태로, 제어 상실, 포트 상실, 만료) 시뮬레이션이나 재생 상대로 실행한다. 확인할 것:
   - 남은 선택 테스트의 `not_run`과 이유
   - 기록이 접힌다
   - 종료 코드
   - JUnit·CSV·`hbs run` 콘솔이 같은 사실을 보인다
2. `let x = call …`과 `let y = $x`가 `let` 줄을 남기고 접힌다. 판 1·2 기록을 지금처럼 접는 시험이 남는다.
3. 사건 `expect`에 약한 맞음 뒤의 강한 맞음이 통과하고, 약한 맞음만 있으면 판정 불가다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-ENG4\report.md`
