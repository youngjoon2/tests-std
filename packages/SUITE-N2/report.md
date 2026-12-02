# SUITE-N2 보고
- rev: 23 | package: SUITE-N2 | status: done
- branch: pkg/SUITE-N2 | commit: 8b8d42350d52fc4d238a75d995e9abe60045ef5d | gate: PASS

> 주도 세션이 옮김(요약).

- **`--suite`.** `run`, `check`, `plan`이 받는다. 묶음 파일을 한 번 읽어 보통 명령으로 바꾸고, 그 다이제스트를 실어 바꿔치기를 막는다.
- **사용법 오류.**
  - `Conflict`, `Repeated`, `Missing`
  - 읽은 뒤에 보이는 것: `SuiteDeclaresDuts`, 새 `SuiteProfiles`(`plan`과 벤치 실행은 프로필 하나만)
- **결과 줄 3a행**(묶음 요약), **계획 글의 `suite` 블록**, **여러 폴더 내보내기**(JUnit 하나, CSV), `FileKind::Suite`.
- **근거.** 실제 `hbs.exe`의 기록이 손 기록과 같다. 계획 글은 손 `nightly.plan`과 같다. 내보내기는 손 파일과 같다. `hbs_cli` 시험은 503개다.
- **계약 정정 셋.** `check --suite`의 `--bench`를 지웠다. `plan --suite`의 `--dut`는 선택이다. `…`는 `...`로 바꿨다.
- **SUITE-G의 몫.** 탐색기, 실행 설정, 결과의 묶음.

REPORT SUITE-N2 8b8d42350d52fc4d238a75d995e9abe60045ef5d gate=PASS
