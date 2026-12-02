# REV-CRT 배포본의 VC++ 런타임 의존 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/REV-CRT`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. 이 PC는 공용이다(J122).
- **문제(R-12).** 앱 폴더와 포터블 ZIP의 모든 exe가 `VCRUNTIME140.dll`과 `api-ms-win-crt-*`를 동적으로 참조한다. 그런데 ZIP과 문서 어디에도 재배포 패키지에 대한 말이 없다. 그래서 개발 도구가 없는 PC에 ZIP만 풀면 실행이 실패할 수 있다.
- **목표.**
  1. **먼저 정적 CRT(`+crt-static`)를 시도한다.** MSVC 대상에 한한다.
     - 앱 폴더의 모든 exe(앱, `hbs`, 시뮬레이터, 드라이버들, MCP 둘, 디버거 드라이버, `hbs-cmd-calc`)가 VC++ 런타임 DLL을 참조하지 않는지 PE 가져오기 표로 확인한다.
     - vendor의 C 의존이 정적 CRT로 함께 지어지는지 본다.
     - 시험과 gate가 그대로 통과해야 한다.
  2. **안 되면 멈추고 보고한다.** 대신 할 일(배포 안내, `package-app`의 출력, 첫 실행 진단)은 주도 세션이 정한다. 말없이 다른 길로 가지 않는다.
  3. **된다면.**
     - `package-app`(두 셸)의 자체 확인에 「VC++ 런타임 DLL 가져오기 없음」 검사를 더한다.
     - gate의 앱 폴더 단계에도 둘지 판단해 적는다.
     - 문서를 고친다: `setup.md`, README, 설명서의 배포 절.
- **범위의 주의.**
  - `.cargo\config.toml`을 바꾸면 main 사본 gate의 vendor 단계가 설정 글을 견준다(ONB-1과 같은 꼴). 그 단계의 규칙을 바꿔야 하면 `tools\`를 고치고 자체 시험을 돌린다.
  - `vendor\`는 손으로 고치지 않는다.
- **수용 기준.** 위 목표 1(또는 2의 보고). 핵심 gate PASS. `tools\`를 고쳤으면 자체 시험도 PASS.
- **보고.** 마지막 줄은 `REPORT REV-CRT <커밋> gate=PASS|FAIL`.