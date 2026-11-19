# S0-4b 수정 전달
- package: S0-4b | reviewed_commit: 8922b4ef57bab8e9fd82ffd676eb72fce59fae22

검토의 판정은 PASS였다. 주도 세션이 경미 결함 가운데 넷을 받아들여 한 번 돌려보낸다. 1단계의 fixture가 이 훑기를 지나야 하기 때문이다.

## 고칠 결함

F2 [경미] `tools/gate.ps1` `Test-Utf16Text`(243행 `$text.EndsWith([string][char]0xFFFD)`). 주석은 "머리가 대리 쌍 중간에서 끝날 수 있다"는 경우만 다룬다고 하지만 코드는 그렇지 않다. .NET Framework의 `String.EndsWith(string)`는 문화권을 따르고 U+FFFD를 무시할 수 있는 문자로 보므로, 어떤 문자열에도 True를 준다. 그래서 머리의 마지막 코드 단위가 늘 지워진다.
   실패 방식: 6바이트 파일 `68 65 6C 6C 00 00`의 LE 코드 단위는 `6568 6C6C 0000`이다. 마지막 NUL 단위가 지워져 'UTF-16 LE'로 읽히고, scans는 `reads as UTF-16 LE text but has no byte order mark`로 실패한다. 5바이트 `61 00 00 00 62`도 같다. 기대: 두 바이트 순서 모두 NUL 코드 단위가 있으므로 이진으로 보고 지나간다.

F3 [주요로 받아들임] `tools/gate.ps1` `Test-Utf16Text`와 `Read-TextFile`. 수용 기준 3의 "이진 파일은 지금처럼 지나간다"에 어긋난다. 인쇄 가능한 ASCII 두 바이트를 어느 순서로 짝지어도 U+2020 이상이 되고, NUL과 ASCII를 짝지은 0x00XX도 `NotText` 밖이다. 그래서 ASCII 사이에 NUL이 홀로 있는 이진 파일(NUL로 끝나는 문자열 표, 글자 위주 프레임 캡처)은 "BOM 없는 UTF-16 글"로 판정된다.
   실패 방식: `61 62 63 00 64 65 66 0A`, 그리고 `"STATUS 1\r\n" + 00 + "VALUE 42\r\n"` 바이트 파일은 base에서 binary로 지나갔다. 이 커밋에서는 `text: <file>: reads as UTF-16 LE text but has no byte order mark; the scans cannot read it`으로 scans가 실패한다. 이유 문구도 사실이 아니다. 기대: 이진으로 지나간다.

F4 [경미] `tools/README.md` Build tokens 절("When the process releases its last slot the flag is cleared: a process it starts outside a build is not ended with it.")과 `tools/lib/TokenNative.cs` 머리 주석("so a process the holder starts outside a build (or a server a build left running) is not tied to the holder"). 실제 동작과 다르다.
   실패 방식: 한 번 자리를 잡은 프로세스는 평생 job 안에 있고 그 뒤의 자식도 모두 job에 들어간다. 다시 자리를 잡으면 KILL_ON_JOB_CLOSE가 다시 켜진다. 그래서 자리 밖에서 띄운 프로세스도, 그 뒤 빌드 중에 쥔 쪽이 죽으면 함께 끝난다. 대화형 셸에서 `.\tools\cargo.ps1`을 같은 프로세스로 돌리면 그 셸이 job에 들어간다. 기대: 문서가 실제 범위를 말한다.

F5 [경미] `tools/lib/RustScan.cs`의 이름 사용 결과 문구("in pure crates std, core and alloc cannot be names, ..."). 결과 문구가 실제 거부 범위보다 넓게 말한다.
   실패 방식: pure 규칙의 금지 경로는 `std`나 `core`로만 시작한다. 그래서 `fn f(alloc: u8)`에는 결과가 없다. 그런데 std나 core 결과의 문구는 alloc도 이름으로 쓸 수 없다고 말한다. 기대: 문구가 실제로 거부하는 낱말과 맞는다.

## 기각하거나 보류한 것과 이유

- F1(`report.md` 없음): 고칠 것이 없다. 구현 에이전트의 쓰기가 실행 환경에서 막혔고, 주도 세션이 그 에이전트의 마지막 메시지에 든 보고 본문을 그대로 `report.md`로 저장했다. 이번 회차에도 쓰기가 막히면 마지막 메시지에 보고서 전문을 넣는다.
- 계약의 문제 1(수용 기준 7의 `alloc`): 정책에 `alloc` 아래의 금지 경로가 없으므로 기준 7에서 `alloc`은 대상이 아니다. 정책은 바꾸지 않는다.
- 계약의 문제 3(같은 프로세스 호출과 job): 동작은 그대로 둔다. `.\tools\cargo.ps1`을 같은 프로세스로 부르는 형태가 기준이다. 문서가 그 결과를 말하게 한다(F4).

## 범위

위 결함만 고친다. `scope.txt`는 바꾸지 않았다.

수용 기준 3을 주도 세션이 아래처럼 다시 적는다. F2, F3과 계약의 문제 2(면제 없는 엄격한 UTF-8)에 대한 결정이다.

- BOM이 있는 파일은 그 인코딩의 글이다. 해석할 수 없으면 `scans`가 그 파일을 이름으로 찍고 실패한다.
- BOM이 없고 NUL 바이트가 있는 파일은 이진이다. 읽지 않고 지나간다. BOM 없는 UTF-16을 글로 추정하지 않는다.
- BOM도 NUL도 없는 파일은 UTF-8 글이어야 한다. 아니면 `scans`가 그 파일을 이름으로 찍고 실패한다. 면제 목록은 두지 않는다. 그런 바이트가 필요한 fixture는 코드 안의 바이트 열로 둔다(`AGENTS.md` 7절).
- 읽지 않고 지나간 이진 파일의 수는 지금처럼 찍는다.
- 이 규칙을 `tools\README.md`의 해당 절과 정책 결정 27에 적는다.
