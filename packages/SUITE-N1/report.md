# SUITE-N1 보고
- rev: 23 | package: SUITE-N1 | status: done
- branch: pkg/SUITE-N1 | commit: 2bb6f6d3cf0fd01bf7b51664b7ab697b42e3c297 | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
- 실제 `hbs.exe engine`과 `hbs-sim.exe`로 두 번 돌린 기록이 손 기록 `nightly.run.jsonl`과 바이트 그대로 같다(가린 머리는 빼고). 종료 코드는 1이다.
- **hbs_bench.** `decode_suite`를 구현했다. 마지막 골격 `BenchKind::NotInThisStage`를 지웠다.
- **hbs_plan.** `build_suite`, `SuiteScope`, 진단 `suite-scope-test`·`suite-entry-empty`.
- **hbs_engine.** 묶음 범위의 준비·정리·해제를 맡는다(`walk.rs`). 정책 `suite_policy`는 기록의 접기 `TestFold`로 판정을 읽는다.
- **hbs_record.** 판 5에 묶음 몫을 더했다: `Header::suite`, `SuiteStop`, 철자, 접기 규칙 1~3, JUnit 속성, `TestFold`.
- **hbs_wire.** 머리 `suite`, 줄 `suite_stop`, `Start::suite`, 거부 철자 넷, 가림 둘.
- **hbs_files·hbs_cli.** `InputClass::Suite`, 적재기의 묶음 확인, 결과 낱말 둘.
- **문서.** 계약 일곱, 기능 사양서 FS-EXE-10, 코드 지도, `runtime.md`, 설명서 「실행 묶음」.

## 수용 기준별 근거
1~7 모두 시험이 있다.
- 엔진 `stage_three/suites.rs`, 기록 `tests/suites`, `hbs_plan` `tests/suites`가 손 진단을 바이트로 본다.
- `hbs_wire` `suite_lines`·`control/suites.rs`, `hbs_cli` `tests/suites`가 실제 실행을 손 기록과 견준다.
- `hbs_files`의 손 다이제스트도 본다.

## 계약과 다른 점, 남은 것
- `SuiteStopEvent::verdict`는 `VerdictKind`다. 판정 낱말만 왕복된다.
- 묶음 범위의 `enter`·`leave` 단계는 키워드 줄 `setup`·`teardown`이다. 손 기록이 그렇게 적었다. 계약에는 이 규칙이 없다.
- `start.suite.path`도 가린다.
- `RunResult::suite_scope`와 `TestResult::suite_setup_failed`를 더했다.
- 정책은 실제로 돈 테스트에만 댄다.
- **남은 것.**
  - 계획 글의 묶음 범위(SUITE-N2)
  - 디버그 색인, 들여다보기의 `HeldBy`, 투영과 영향
  - 실장비 검증 없음

## 별도 검토가 볼 곳
- `walk.rs`: `suite_begin`, `suite_end`, `suite_policy`, `SuiteAt`, `leave_all`과 `unrun`의 묶음 갈래
- `run.rs`: `suite_feed`, `suite_verdict`
- `fold.rs`: `suite_stopped`, `enter`, `suite_left`, `file_released`, `exit_code`
- `streaming.rs`: `TestFold`

REPORT SUITE-N1 2bb6f6d3cf0fd01bf7b51664b7ab697b42e3c297 gate=PASS