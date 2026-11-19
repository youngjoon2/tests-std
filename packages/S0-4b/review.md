# S0-4b 검토
- reviewed_commit: 8922b4ef57bab8e9fd82ffd676eb72fce59fae22 | base: b42631e67cddb17ce2a6deca0787fc900208eb76 | verdict: PASS

## 수행한 검증

- `AGENTS.md`(Instruction-Rev 14), `brief.md`, `scope.txt`를 읽었다. `report.md`는 검토 시점에 없다(F1).
- 꾸러미 worktree `D:\hbstudio-wt\n1`에서 `git diff b42631e...8922b4e`를 끝까지 읽었다(8개 파일: `ops/hooks/pre-commit`, `tools/README.md`, `tools/cargo.ps1`, `tools/gate.ps1`, `tools/lib/RustScan.cs`, `tools/lib/TokenNative.cs`(새 파일), `tools/lib/tokens.ps1`, `tools/test-gate.ps1`).
- 범위: 바뀐 8개 경로가 모두 `scope.txt`의 `protected` 줄에 정확히 있다. 크레이트 파일 변경 없음. 작업 트리 깨끗함. 커밋 메시지 `S0-4b: ...`와 귀속 줄 있음.
- 형식: 바뀐 `.ps1`, `.cs`, hook 일곱 파일에 CR 바이트 없음, 비 ASCII 바이트 없음. `git diff --check` 깨끗함.
- 상수와 마지막 줄 형식: 자리 2, 작업 수 2, 30 GB, 60분, `[gate] PASS|FAIL`, `[cargo.ps1] REFUSED`, 종료 코드가 그대로다.
- 내 탐침(전부 `D:\hbstudio-wt\n1\target\review-probe\` 아래):
  - `kill.ps1`: 자리를 쥐고 자식 프로세스(대역 빌드)를 돌리는 감싼 프로세스를 `Process.Kill`로 트리 없이 끝냈다. 새 `tokens.ps1`: "build ended with holder: True", 그다음 자리는 free. base의 `tokens.ps1`: "build ended with holder: False". 자리는 free인데 고아 빌드가 계속 돌았다(탐침이 마지막에 정리).
  - `pending.ps1`: 쥔 쪽이 놓는 동안 다른 핸들이 파일을 열고 있게 해서 자리 파일을 delete pending 상태로 만들었다. base: `Test-Path`가 "Access is denied"를 던지고, 그 예외가 `Get-HbsSlotState`와 `Enter-HbsBuildToken` 밖으로 나간다. 새 코드: `busy`이고, 기다림은 "No build slot became free within 1 s. Holders: slot-1: owner unknown, being released"로 끝난다. 읽는 쪽이 파일을 연 채로 이름이 지워지는 경우(POSIX 삭제)에는 `GetLastWriteTimeUtc`가 1601을 주고 새 코드는 `free`로 본다.
  - `later.ps1`: 프로세스가 자리를 잡았다 놓고, 자리 밖에서 오래 사는 프로세스를 띄우고, 다시 자리를 잡은 상태에서 트리 없이 죽었다. 결과는 "process started between builds ended with the holder: True"였다(F4).
  - `textkind.ps1`: `gate.ps1`의 `Read-TextFile`과 그 도우미를 떼어 표본과 이 트리에 돌렸다. 이 트리의 `legacy/` 밖 159개 파일이 모두 text다(implementer의 core gate 기록 "159 text, 0 binary and not read, 0 unreadable"과 같다). 표본 결과는 F2와 F3에 있다.
  - `utf16dbg.ps1`과 셸 확인: `"abc".EndsWith([string][char]0xFFFD)`가 현재 문화권(ko-KR)에서 True이고 Ordinal로는 False다(F2).
  - `spans.ps1`: 지어낸 두 낱말 항목으로 `Find-BannedTerms`와 `Hide-BannedTerms`를 돌렸다. CRLF 50줄 뒤에서 낱말 사이가 `\r\n\r\n  `와 `\t `인 경우도 줄 번호(52, 59)와 가리는 범위가 맞다.
  - hook: 새 `ops/hooks/pre-commit`을 실제 배치에서 읽기만 하는 호출로 돌렸다. `D:\hbstudio-wt\n1`(pkg/S0-4b), `D:\hbstudio-wt\coord`(coord), 통합 트리(main) 셋 다 종료 코드 0이다.
- 구현 에이전트의 기록을 읽었다. `target\s04b-probe\test-gate-run3.log`(22:23:57, 마지막 코드 수정 22:21:56 뒤)의 마지막 줄은 `[test-gate] PASS (176 passed, 0 failed)`다. `target\gate-selftest\logs\summary.log`에는 새 사례 20개가 모두 ok로 있다. `target\s04b-probe\gate-final.log`는 core gate `[gate] PASS (core: ...)`다. `test-gate-run1.log`에는 메시지 문구를 고치기 전에 이름 사례 5건이 실패한 기록이 있다.
- `tools\test-gate.ps1` 전체 실행은 시도했지만 이 세션의 권한 분류기가 거부했다. 그래서 위의 표적 탐침과 구현 에이전트의 기록으로 대신했다.

## 수용 기준 대조

1. 충족. 시험 `tokens-killed-holder-ends-its-build`가 있다. 감싼 프로세스를 트리 없이 죽인 뒤 대역 빌드가 끝나야 다음 자리가 잡힌다. 잡는 변이는 `BuildJob.Hold` 제거(job 없음)다. base의 `tokens.ps1`로 같은 절차를 돌리면 빌드가 살아남는 것을 탐침으로 확인했다. 보조 시험 `tokens-children-tied-only-while-held`는 Release가 참조 수를 세지 않고 첫 Release에서 플래그를 지우는 변이를 잡는다.
2. 충족. `tokens-vanishing-slot-file-is-busy`는 delete pending을 결정적으로 만든다(반복 횟수나 시간에 기대지 않는다). base 코드는 이 상태에서 예외를 던진다(탐침). 잡는 변이는 `Test-Path`나 `Get-Item`로 먼저 확인하는 방식으로 되돌리는 것이다. `tokens-vanished-slot-file-is-free`와 `tokens-owner-record-unreadable`(젊으면 busy, 30초 넘으면 stale)도 있다.
3. 대체로 충족. `scans-text-encodings`: `Out-File -Encoding Unicode`로 만든 UTF-16 LE, UTF-16 BE, UTF-8 BOM 파일에서 금지 낱말과 사적 경로를 잡는다. 깨진 UTF-16, BOM 없는 UTF-16, UTF-8이 아닌 바이트, 8 MB 넘는 글은 이름과 함께 실패한다. `scans-text-binary-not-read`: 글꼴 머리와 PNG 머리는 읽지 않고 지나간다. 지금 트리는 통과한다. 다만 NUL이 섞인 다른 이진 파일은 F2와 F3처럼 실패한다.
4. 충족. `scans-text-terms-across-white-space`: 여러 낱말 항목을 공백 둘, 탭, 줄바꿈으로 나눈 경우와 영어 인용 형태를 줄바꿈으로 나눈 경우를 잡고, 시작 줄 번호를 맞힌다.
5. 충족. `paths-hide-banned-term-in-path`(paths 단계)와 `scans-text-term-in-path`(scans 단계)에서 결과 줄은 낱말을 `?`로 찍고 경로의 나머지는 남긴다. `?` 경로는 glob으로 파일을 찾는다. 상세 줄 전체와 FAIL 이유가 `Hide-BannedTerms`를 지난다.
6. 충족. `paths-differ-only-in-case`는 `update-index`로 `docs/case.md`와 `docs/Case.md`를 함께 커밋하고, `(?-i)` 대조로 두 경로가 각각 범위 밖으로 나오며 "2 changed path(s)"라는 것을 확인한다. `Get-UniquePaths`는 Ordinal `SortedSet`이다.
7. std와 core는 충족. scanner 사례 37~41(필드, 인자, 지역 변수, 멤버, 매크로 안의 멤버, 구조체 리터럴)은 "is used as a name ...; rename it"을 요구하고 "is not followed by an item"을 금한다. 모듈 경로 사례(`m!(std)`, `m!(std::time)`, `std::$x`, `alias!(std ! fs)`, `imp!(.std)`)는 예전 문구를 요구하고 "is used as a name"을 금한다. alloc은 계약의 문제 1과 F5를 본다.
8. 충족. hook 사례: 형제가 아닌 `hbstudio-wt` 아래의 `n6`, `g7`, `coord`(이미 있는 coord 가지를 `--force`로 다시 꺼냄)와, 이름이 hbstudio가 아닌 다른 주 트리 옆의 `n8`은 거부된다. 실제 배치 셋은 통과한다(탐침).
9. 구현 에이전트의 기록으로 충족: 176 passed, 0 failed(base 156에 새 사례 20개). 직접 다시 돌리지는 못했다.

## 결함

F1 [경미] `D:\hbstudio-wt\coord\packages\S0-4b\report.md`. AGENTS 8절 5·6항과 brief "보고"(핵심 gate 요약부, `tools\test-gate.ps1` 마지막 30줄)를 어겼다.
   실패 방식: 검토 시점에 꾸러미 폴더에는 `brief.md`와 `scope.txt`뿐이다. 수용 기준별 근거, 설계 결정, gate 출력, `REPORT` 줄이 어디에도 없다. 기대: 보고된 커밋에 맞는 `report.md`가 있다.

F2 [경미] `tools/gate.ps1` `Test-Utf16Text`(243행 `$text.EndsWith([string][char]0xFFFD)`). 주석은 "머리가 대리 쌍 중간에서 끝날 수 있다"는 경우만 다룬다고 하지만 코드는 그렇지 않다. .NET Framework의 `String.EndsWith(string)`는 문화권을 따르고 U+FFFD를 무시할 수 있는 문자로 보므로, 어떤 문자열에도 True를 준다. 그래서 머리의 마지막 코드 단위가 늘 지워진다.
   실패 방식: 6바이트 파일 `68 65 6C 6C 00 00`의 LE 코드 단위는 `6568 6C6C 0000`이다. 마지막 NUL 단위가 지워져 'UTF-16 LE'로 읽히고, scans는 `reads as UTF-16 LE text but has no byte order mark`로 실패한다. 5바이트 `61 00 00 00 62`도 같다. 기대: 두 바이트 순서 모두 NUL 코드 단위가 있으므로 이진으로 보고 지나간다.

F3 [경미] `tools/gate.ps1` `Test-Utf16Text`와 `Read-TextFile`. 수용 기준 3의 "이진 파일은 지금처럼 지나간다"에 어긋난다. 인쇄 가능한 ASCII 두 바이트를 어느 순서로 짝지어도 U+2020 이상이 되고, NUL과 ASCII를 짝지은 0x00XX도 `NotText` 밖이다. 그래서 ASCII 사이에 NUL이 홀로 있는 이진 파일(NUL로 끝나는 문자열 표, 글자 위주 프레임 캡처)은 "BOM 없는 UTF-16 글"로 판정된다.
   실패 방식: `61 62 63 00 64 65 66 0A`, 그리고 `"STATUS 1\r\n" + 00 + "VALUE 42\r\n"` 바이트 파일은 base에서 binary로 지나갔다. 이 커밋에서는 `text: <file>: reads as UTF-16 LE text but has no byte order mark; the scans cannot read it`으로 scans가 실패한다(탐침). 이유 문구도 사실이 아니다. 면제 목록이 없으므로 이런 fixture는 저장소에 둘 수 없다. README의 정책 결정 27은 NUL 없는 이진(PDF)만 적고 이 경우는 적지 않는다. 기대: 이진으로 지나가거나, 적어도 정책 결정에 이 경우가 드러난다. 수용 기준 3의 "이진 파일"을 괄호 안의 예(글꼴, 이미지)보다 넓게 읽으면 주요다. 판정은 주도 세션에 맡긴다.

F4 [경미] `tools/README.md` Build tokens 절("When the process releases its last slot the flag is cleared: a process it starts outside a build is not ended with it.")과 `tools/lib/TokenNative.cs` 머리 주석("so a process the holder starts outside a build (or a server a build left running) is not tied to the holder"). 실제 동작과 다르다.
   실패 방식: 한 번 자리를 잡은 프로세스는 평생 job 안에 있고 그 뒤의 자식도 모두 job에 들어간다. 다시 자리를 잡으면 KILL_ON_JOB_CLOSE가 다시 켜진다. 그래서 자리 밖에서 띄운 프로세스도, 그 뒤 빌드 중에 쥔 쪽이 죽으면 함께 끝난다(탐침 `later.ps1`: True). AGENTS 6절처럼 대화형 셸에서 `.\tools\cargo.ps1`을 같은 프로세스로 돌리면 그 셸이 job에 들어간다. 그 셸에서 빌드 사이에 띄운 프로그램(창 프로그램 포함)은, 나중의 cargo.ps1 빌드 도중 셸 창을 닫으면 함께 끝난다. README에는 이 결합이 없다. 기대: 문서가 실제 범위(빌드 중이 아닐 때 끝난 경우에만 묶이지 않음)를 말하거나, 동작이 문서와 같다.

F5 [경미] `tools/lib/RustScan.cs`의 이름 사용 결과 문구("in pure crates std, core and alloc cannot be names, ..."). 결과 문구가 실제 거부 범위보다 넓게 말한다.
   실패 방식: pure 규칙의 금지 경로는 `std`나 `core`로만 시작한다(layers.json `api.pure.paths`, 매크로도 std와 core 아래뿐). 그래서 `fn f(alloc: u8)`에는 결과가 없다. README도 "`alloc` as a name is not refused"라고 적는다. 그런데 std나 core 결과의 문구는 alloc도 이름으로 쓸 수 없다고 말한다. 기대: 문구가 실제로 거부하는 낱말과 맞는다.

## 계약의 문제

1. brief의 문제 7과 수용 기준 7은 순수 크레이트에서 `alloc`을 이름으로 쓰면 거부된다고 전제한다. 지금 정책에는 alloc 아래 금지 경로가 없어서 거부되지 않는다(구현은 README에 이것을 적었다). 기준 7의 alloc 부분은 대상이 없다.
2. README 정책 결정 27(구현 에이전트의 선택): BOM 없는 파일을 엄격한 UTF-8로만 읽고, 면제 목록 없이 실패시킨다. base는 깨진 바이트를 대체 문자로 바꿔 훑고 지나갔다. 1단계의 `hbs_text`(무손실 왕복, 잘못된 바이트를 값으로 보이기)가 잘못된 UTF-8이나 NUL을 담은 바이트 fixture를 파일로 두면 scans에서 막힌다. 그런 fixture는 코드 안의 바이트 배열로만 둘 수 있다. 1단계 전에 주도 세션이 확인하기를 권한다. F3도 같은 축이다.
3. 수용 기준 1을 "자식이 함께 끝남"으로 채운 방식(job object)은, cargo.ps1을 같은 프로세스로 부르는 쓰임(AGENTS 6절의 `.\tools\cargo.ps1 ...`)에서 부른 셸 자체를 job에 영구히 넣는다(F4). AGENTS 6절의 호출 형태와 README의 `powershell -File` 형태 가운데 어느 것을 기준으로 삼을지 정해야 한다.

## 확인하지 못한 것

- `tools\test-gate.ps1` 전체 실행: 권한 분류기가 거부했다. 176/0은 구현 에이전트의 기록으로만 확인했다.
- 이 커밋에 대한 core gate 실행: 검토 에이전트의 cargo 실행 허락 범위가 아니어서 돌리지 않았다. 구현 에이전트의 `gate-final.log`(PASS)와, 이 트리에 돌린 내 `Read-TextFile` 탐침(159개 모두 text)만 있다. 경로 공백 접기 뒤 이 트리의 이름 훑기가 새로 잡는 것이 없는지는 그 gate 기록에만 기댄다.
- `report.md`가 없어서 구현 에이전트의 설계 결정과 근거를 대조하지 못했다.
- 도구의 시간 한도가 프로세스 트리를 함께 끝내는지(brief의 추측 금지 항목).
- 부모 job이 중첩을 막는 환경에서 `AssignProcessToJobObject`가 실패할 때의 실제 메시지: 이 PC에서는 재현할 수 없었다. 코드상으로는 자리를 놓고 실패를 드러낸다.
- 링커 보조 서버처럼 job에서 빠져나가기를 요청하는 프로세스(BREAKAWAY_OK)가 빌드 중 실제로 생기는지.
