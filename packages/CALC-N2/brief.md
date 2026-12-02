# CALC-N2 계산 코드 명령 프로그램과 제품 팩 calc (구현 에이전트, n5)

- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다.
  - worktree는 `D:\hbstudio-wt\n5`, 가지는 `pkg/CALC-N2`다.
  - 이 PC는 공용이다. CPU 부하 시험은 J122대로만 한다(`ONB\common.md` 끝).
- **설계와 계약은 정해져 있다.**
  - ADR 0059
  - `packages\DRAFT\DRAFT-2.md` 5절(특히 5.3의 명령 표, 자릿수, 실패 규칙)
  - 계약에서 `CALC-N2`라고 적힌 곳 전부
  - 손 fixture `fixtures\s11\calc\`: `pack.toml`, `calc.vectors.toml`, `calc.hbt`, `calc.transcript`, `calc.run.jsonl`(n 9는 CALC-N1이 바로잡음)
  - CALC-N1 보고 `packages\CALC-N1\report-1.md`의 「CALC-N2의 몫」
  - `AGENTS.md` 5절 규칙 9: cmd_calc는 text, schema, rpc, wire, adapter에만 의존한다. 정규식은 cmd_calc에만 있다.
- **이 꾸러미가 하는 일(N 구현).**
  1. **새 실행 파일 크레이트 `hbs_cmd_calc`(`hbs-cmd-calc.exe`).** 묶음 D의 코드 명령 프로그램이다. DRAFT-2 5.3 표의 열두 명령을 싣는다.
     - 계산은 십진으로 정확히 한다. 나눗셈과 캡처는 유효숫자 12, 짝수 쪽 반올림이다.
     - 넘침, 0 나눗셈, 캡처 없음, 잘못된 정규식은 `failed`와 `detail`이다. 0이나 빈 글로 바꾸지 않는다.
     - stdin이 끝나면(EOF) 스스로 끝난다.
  2. **제품 팩 `packs\calc\`(id `calc`).** 매니페스트, 타입, 벡터를 둔다. 손 fixture와 같은 선언이어야 한다. 제품 자리와 확인은 ONB-2가 정한 길(std와 같은 제품 팩의 길)을 따른다.
  3. **앱 폴더.** 개발 빌드 앱 폴더와 포터블 ZIP에 `hbs-cmd-calc.exe`와 `calc` 팩이 들어간다(`ops\build-app.ps1`, `ops\package-app.ps1`).
  4. **정규식 의존.**
     - **조건.** 순수 Rust, 선형 시간, `MIT OR Apache-2.0`이다. 기능은 필요한 것만 켜고, 무엇을 왜 켰는지 보고에 적는다. 승인 줄은 `docs\architecture\dependencies.md`에 이미 있다. 정책 `regex-only-in-calc`도 이미 있다.
     - **받기 단계(J109·J111).** 이 지시가 허락한다.
       - 받는 곳은 crates.io뿐이다.
       - 받는 동안만 `.cargo\config.toml`의 `[net]`과 `[source…]`를 뺀다. 받은 뒤 바이트 그대로 되돌린다.
       - 그다음 `tools\vendor.ps1`과 `tools\third-party.ps1`을 돌리고, 그다음 gate를 돌린다(`tools\README.md` 「Vendored sources」).
- **수용 기준(DRAFT-2 5.6 CALC-N2).**
  1. **벡터.** `hbs pack test packs\calc`가 손 벡터 `calc.vectors.toml`을 모두 통과한다. 계산 명령의 형식 벡터에서 따르는 인자에 시험값이 없는 문제(`conformance.md` 130행)는 계약을 읽고 정한다. 정하지 못하면 보고한다.
  2. **실패의 이유.** 넘침, 0 나눗셈, 캡처 없음, 잘못된 정규식이 저마다의 `detail`로 나온다. 손으로 쓴 사례로 본다.
  3. **기준 기록.** 실제 `hbs-cmd-calc.exe`와 제품 자리의 `calc` 팩으로 `calc.hbt`를 시뮬레이션 실행하면 기록이 `calc.run.jsonl`과 같다. 대화록은 `calc.transcript`와 같다.
  4. **EOF.** 입력이 끝나면 정해진 코드로 끝난다. 사건으로 촉발하고 sleep을 쓰지 않는다.
  5. **문서.** 설명서, 기능 사양서, 코드 지도, `runtime.md`(프로세스), 계약 상태.
  6. **gate.** 핵심 gate PASS. `tools\`를 고치면 자체 시험도 PASS다.
- **별도 검토는 없다.** 프로토콜의 계약은 CALC-N1이 검토받았다. 새 의존의 라이선스와 기능은 보고에 적는다.
- **보고.** 마지막 줄은 `REPORT CALC-N2 <커밋> gate=PASS|FAIL`.