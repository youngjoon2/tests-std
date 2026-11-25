# FX-ENG5 두 번째 끝과 끝이 끊은 판정 줄

## 문제

FX-END(main `e72b5022`)가 자기 줄이 없는 끝에도 끝 자체를 적는 줄 `run_end`를 더했다. 남은 정직성 틈이 둘이다(`packages/FX-END/report.md`의 "계약과 다른 점" 2·3, 판정 「FX-END의 요청에 대한 판정」 3a·3b).

- **3a. 첫 끝 뒤의 끝.** `run_end`는 실행의 첫 끝에만 쓴다. 그래서 첫 끝의 정리 중에 다른 끝이 와서 정리를 건너뛰면, 그 끝은 기록에 없다. 예: 첫 정지의 정리 중에 온 「안전 상태로」. 정리를 건너뛴 사실과 그 까닭이 보이지 않는다.
- **3b. 끝이 끊은 판정 줄.** 정지 밖의 끝이 준비나 본문을 끊으면, 엔진은 범위를 떠나며 남은 판정 줄을 쓰지 않는다(`leave_all`). 사람의 정지는 끊은 판정 줄을 `not_evaluated(stopped)`로 쓴다(FX-ENG2). 다른 끝에서는 그 줄 하나하나가 기록에서 사라진다.

## 목표

1. 실행을 끝내거나 남은 절차를 건너뛰게 한 모든 끝이 기록에 줄로 남는다. 첫 끝은 지금처럼 남고, 그 뒤의 끝도 남는다.
2. 정지 밖의 끝이 끊은 판정 줄은 `not_evaluated`로 기록에 남고, 그 이유는 그 끝이다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 「FX-ENG4·FX-END의 요청에 대한 판정」
- `packages/FX-END/report.md`, `packages/FX-ENG4/report-r1.md`, `packages/FX-ENG2/report.md`(정지의 `stopped`)
- 설계 6.7절, 7장(종료 경로)
- `docs/interfaces/hbs_engine.md`(17.12, 17.12.1, 17.12.2, FX-STOP 절), `hbs_record.md`(기록 판 3, 끝 자체를 적는 줄), `hbs_schema.md`(`NotEvaluatedReason`), `hbs_cli.md`(7.2, 7.6, 7.7)

## 판단 (주도 세션)

1. **두 번째 끝.**
   - 첫 끝 뒤에 받아들인 끝이 남은 절차(정리, 안전 절차의 단계)를 건너뛰게 하면, 그 끝도 `run_end` 줄을 남긴다.
   - 같은 끝은 한 번만 남긴다.
   - 접기는 첫 끝으로 판정을 정하고, 뒤의 끝은 기록의 사실로 보인다. 정리를 건너뛰었으면 정리 실패다.
   - 종료 코드는 지금 규칙 그대로다.
2. **끊긴 판정 줄.**
   - 판정 줄의 미평가 이유를 끝의 이유로 넓힌다. 정지의 `stopped`와 같은 규칙이다.
   - 철자는 `NotRunReason`과 같은 철자를 쓴다(`safety_requested` 등). 새 상태 낱말이 아니라 이유의 철자다.
   - 접기는 그 줄을 끝의 줄(`run_end` 또는 자기 줄이 있는 끝의 줄) 뒤에서만 받는다.
   - 앞선 실패나 오류가 있으면 그 이유를 따른다(FX-ENG2와 같다).
3. **판.** 판 3의 철자를 넓힌다. 판 1·2에서는 `Misplaced`다.
4. **명령줄 낱말.** 새 이유의 미평가 낱말을 `hbs_cli/src/output.rs`에 두 언어로 더한다(`미평가(<끝>)`). 화면은 뒤의 G 꾸러미가 한다. 화면 낱말 표는 `hbs_runs/src/words.rs`에 있고 갈래로 가르므로 컴파일만 지킨다.

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-CLI5(g2)가 다음을 고친다:
  - `hbs_record`·`hbs_wire`의 머리(뿌리 표시)
  - `hbs_cli`의 `load_text.rs`, `run.rs`, `bench/selection.rs`, `engine_control.rs`, `sim_commands.rs`, `bench/drive/commands.rs`
  - `hbs_plan`의 `bind.rs`·`build.rs`, `hbs_files`, `hbs_knowledge_mcp`
- 이 꾸러미는 그것들을 고치지 않는다. `hbs_record`에서는 접기와 결과(`fold.rs`, 판정 줄)만, `hbs_wire`에서는 판정 줄의 이유 철자만, `hbs_cli`에서는 `output.rs`의 낱말만 고친다. 계약 문서는 다루는 절 곁에 쓴다.
- 새 명령줄 시험은 `crates/hbs_cli/tests/fx_end/`에 더한다(새 `mod` 줄 없이).

## 수용 기준

공통 규칙 4절. 더해서:

1. 첫 정지의 정리 중에 「안전 상태로」가 온 실행을 시뮬레이션과 연습 세션에서 돌린다. 두 끝의 줄이 모두 있고, 정리 실패이고, 종료 코드가 규칙대로다.
2. 안전 상태로, 절전, 만료가 본문을 끊은 실행에서, 끊긴 판정 줄이 `not_evaluated(<끝>)`로 남고 접힌다.
3. 판 1·2와 FX-STOP·FX-ENG4·FX-END의 기준 기록을 지금처럼 접는 시험이 남는다. 새 판 3 손 기준 기록은 새 파일이다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-ENG5\report.md`
