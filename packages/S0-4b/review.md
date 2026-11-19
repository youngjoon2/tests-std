# S0-4b 검토
- reviewed_commit: 1b8303498d6c60b9856e6d3a463813669dc7b708 | base: b42631e67cddb17ce2a6deca0787fc900208eb76 | verdict: PASS

## 수행한 검증

- 수정 회차다. `AGENTS.md`(Instruction-Rev 14), `brief.md`, `scope.txt`, `fix.md`(reviewed_commit 8922b4e), 이전 `review.md`, `report.md`를 읽었다.
- 꾸러미 worktree `D:\hbstudio-wt\n1`에서 `git diff 8922b4e 1b83034`를 끝까지 읽었다. 바뀐 파일은 다섯이다: `tools/README.md`, `tools/gate.ps1`, `tools/lib/RustScan.cs`, `tools/lib/TokenNative.cs`, `tools/test-gate.ps1`.
- 범위와 형식
  - 다섯 경로 모두 `scope.txt`의 `protected` 줄에 정확히 있다.
  - 커밋 메시지는 `S0-4b: ...`이고 귀속 줄이 있다. HEAD는 보고된 커밋이고 작업 트리는 깨끗하다.
  - `git diff --check`가 깨끗하다. 바뀐 `.ps1`·`.cs`에 CR 바이트와 비 ASCII 바이트가 없다. README의 비 ASCII 3줄(`→`)은 base부터 있던 것이다.
- `tools\test-gate.ps1`을 이 커밋에서 직접 돌렸다(brief가 허락함). `.\ops\env.ps1`의 결과는 Rust 1.98.1 MSVC였다. 마지막 줄은 `[test-gate] PASS (177 passed, 0 failed)`다. 기록은 `target\review-r2\test-gate.log`에 있다.
  - 이번 회차와 닿는 사례는 모두 ok였다: `scans-text-encodings`, `scans-text-binary-not-read`, `scanner-37`~`41`, `scanner-42-pure-clean`(alloc), `tokens-job-armed-only-while-held`, `tokens-killed-holder-ends-its-build`.
- 탐침 `target\review-r2\textkind.ps1`: `gate.ps1`의 글 판정 부분(`# Text files the scans read`부터 `Get-LineNumber` 앞까지)을 떼어 25개 표본에 돌렸다.
  - 이 커밋
    - binary: F2 표본 둘(`68 65 6C 6C 00 00`, `61 00 00 00 62`), F3 표본 둘(`61 62 63 00 64 65 66 0A`, NUL이 낀 STATUS/VALUE 캡처), NUL 하나뿐인 파일, JPEG 머리, 9000바이트 뒤의 NUL, 8 MB를 넘는 파일 중간의 NUL.
    - text: UTF-16 LE/BE BOM, UTF-32 LE BOM, U+0000이 든 UTF-16 LE BOM 글, NUL이 든 UTF-8 BOM 글, 빈 파일, 정확히 8 MB.
    - unreadable, 이름과 함께: BOM 뒤 홀수 길이, BOM 뒤 홀 대리, BOM 뒤 깨진 UTF-8, `FF FE`로 시작하는 이진, Latin-1, NUL 없는 PDF 모양, BOM 없이 NUL 없는 8 MB 초과, BOM 있는 8 MB 초과.
    - 모두 `fix.md`가 다시 적은 수용 기준 3과 같다.
  - 같은 표본을 1회차 `gate.ps1`(8922b4e)에 돌렸다. F2·F3 표본 넷은 "reads as UTF-16 LE text but has no byte order mark"였다. 뒤쪽 NUL 둘(9000바이트 뒤, 8 MB 초과 파일 중간)은 unreadable이었다. 새 시험의 표본들이 1회차 코드를 잡는다는 뜻이다.
- 탐침 `target\review-r2\tree.ps1`: 같은 판정을 이 트리의 `legacy/` 밖 파일에 돌렸다. 159개 모두 text였다(binary 0, unreadable 0).
- 탐침 `target\review-r2\cjk16.ps1`은 F7에 쓰였다.
- 바꾼 코드에 문화권을 따르는 문자열 비교(`EndsWith`, `StartsWith`, `IndexOf(string)` 등)가 새로 들어오지 않았다. `base...1b83034`의 `gate.ps1`·`tokens.ps1`·`RustScan.cs`에서 더해진 줄을 훑어 확인했다.
- `TokenNative.cs` 전체를 다시 읽고 새 머리 주석과 README Build tokens 절을 코드와 대조했다. job은 첫 Hold에서 만들어진다. 프로세스는 job에서 나가지 않는다. Release는 쥔 수가 0이 될 때 KILL 플래그만 끈다. 다음 Hold는 플래그를 다시 켠다.
- 구현 에이전트의 기록 `target\s04b-probe\fix1-gate.log`(22:52:59)는 core gate `[gate] PASS (core: ...)`이고 scans는 "159 text, 0 binary and not read, 0 unreadable"이다. 바뀐 파일의 마지막 수정(22:50:59)보다 뒤이고 커밋(22:53:05)보다 앞이다.

## 수용 기준 대조

1. 충족(변화 없음). `tokens-killed-holder-ends-its-build`는 ok다. 이번 회차는 문서만 실제 범위에 맞췄다. `tokens-job-armed-only-while-held`는 `stays=True again=True`를 더 요구한다. 이 시험이 잡는 변이는 둘이다. Release가 job을 닫거나 새로 만들면 stays가 False가 된다. Hold가 처음 한 번만 플래그를 켜면 again이 False가 된다.
2. 충족(변화 없음). `tokens-vanishing-slot-file-is-busy`와 `tokens-vanished-slot-file-is-free`는 ok다.
3. `fix.md`가 다시 적은 기준대로 충족한다.
   - BOM이 있으면 그 인코딩으로 읽고, 깨졌으면 이름과 함께 실패한다.
   - BOM 없이 NUL이 하나라도 있으면 이진으로 보고 읽지 않는다. 8 MB를 넘는 파일은 조각으로 끝까지 훑는다.
   - 그 밖은 엄격한 UTF-8이어야 한다.
   - 요약 줄은 이진 수를 찍는다.
   - README Scans 절과 정책 결정 27에 규칙이 적혀 있다.
   - `scans-text-binary-not-read`는 이진 9개를 세고 `assets/` 줄이 없기를 요구한다. 이 시험이 잡는 변이는 셋이다: UTF-16 추정으로 되돌리기, NUL 확인을 앞 8000바이트로 줄이기, 8 MB 초과 파일에서 NUL 확인 빼기. 셋 다 1회차 코드로 탐침해 확인했다.
4. 충족(변화 없음).
5. 충족(변화 없음).
6. 충족(변화 없음).
7. std와 core는 충족한다. 결과 문구가 거부한 낱말 하나만 말한다("in pure crates the word core cannot be a name ..."). `scanner-37`·`38`은 다른 두 낱말(`alloc|std`, `alloc|core`)이 문구에 나오지 않기를 요구하므로, 세 낱말을 늘어놓던 1회차 문구로 되돌리면 실패한다. `scanner-42-pure-clean`은 `alloc`을 이름으로 쓴 경우 결과가 없음을 고정한다(주도 세션의 결정과 같다). forbid 방식 규칙은 `pure` 하나뿐이어서 문구의 "in pure crates"는 맞다.
8. 충족(변화 없음). hook 사례는 모두 ok다.
9. 충족. `[test-gate] PASS (177 passed, 0 failed)`를 직접 돌려 확인했다. 156보다 많다.

## 결함

`fix.md`의 결함
- F2 해결. `Test-Utf16Text`(문화권을 따르는 `EndsWith` 포함)가 없어졌다. 6바이트 `68 65 6C 6C 00 00`과 5바이트 `61 00 00 00 62`는 binary다(탐침, `assets\nul-end.bin`·`assets\odd.bin` 사례).
- F3 해결. 주도 세션의 규칙으로 바뀌었다. `61 62 63 00 64 65 66 0A`와 NUL이 낀 캡처는 binary다(탐침, `assets\strings.bin`·`assets\capture.log` 사례). "reads as UTF-16 ... text" 이유 문구도 없어졌다.
- F4 해결. README Build tokens 절과 `TokenNative.cs` 머리 주석·`Hold`/`Release` 주석이 실제 범위를 말한다. 처음 자리를 잡은 뒤로 job에 남는다. 그 뒤에 띄운 프로세스는 빌드 밖이어도 job에 든다. 자리를 쥔 채 끝나면 그것들도 끝난다. 대화형 셸에서 같은 프로세스로 `cargo.ps1`을 돌린 경우의 결과도 적혀 있다. 같은 내용을 담은 세 번째 자리는 F6을 본다.
- F5 해결. 위 수용 기준 7을 본다.

새로 본 것
F6 [경미] `tools/lib/tokens.ps1` 12~13행의 머리 주석("While a slot is held, that process is in a job object that ends every process started under it when the holder ends"). F4가 README와 `TokenNative.cs`에서 고친 오해가 이 주석에 남아 있다(이 파일은 이번 회차에 바뀌지 않았다).
   실패 방식: 주석은 자리를 쥔 동안에만 프로세스가 job에 있다고 읽힌다. 실제로는 처음 자리를 잡은 뒤로 평생 job에 있다. 빌드 사이에 띄운 프로세스도 job에 들어가, 다음 자리를 쥔 채 쥔 쪽이 죽으면 함께 끝난다. 기대: 이 주석도 README와 `TokenNative.cs`와 같은 범위를 말한다.

F7 [경미] `tools/README.md` Scans 절 278~279행("UTF-16 without a byte order mark is not guessed as text: it holds NUL bytes, so it is binary."). 문서가 동작보다 넓게 말한다.
   실패 방식: BOM 없는 UTF-16 LE로 쓴 한글 세 글자(`5C D5 6D AD B4 C5`)에는 NUL 바이트가 없다. 그래서 gate는 이진으로 지나가지 않고 `text: <file>: not valid UTF-8 and no byte order mark`로 실패한다(탐침 `cjk16.ps1`). 이름을 찍고 실패하므로 조용히 지나가지는 않는다. 다만 문서는 그런 파일이 늘 이진이라고 말한다. 기대: 문서가 "NUL이 있으면 이진, 없으면 UTF-8로 판정"이라는 실제 결과를 말한다.

## 계약의 문제

없음. 1회차의 계약 문제 1~3은 `fix.md`가 정리했다. 기준 3은 다시 적혔고, alloc은 대상이 아니며, 같은 프로세스 호출이 기준이고 문서가 그 결과를 말한다.

## 확인하지 못한 것

- 수정 회차의 `report.md`. 꾸러미 폴더의 `report.md`는 아직 1회차 보고(commit 8922b4e, 176건)다. 결함마다 한 일, 이번 회차 gate 요약부, test-gate 마지막 30줄이 없다. 그래서 커밋 메시지, `fix.md`, 구현 에이전트의 기록(`target\s04b-probe\fix1-gate.log`, `fix1-test-gate.log`), 내 test-gate 실행으로 대조했다.
- 이 커밋에 대한 core gate를 내가 돌리지는 않았다(brief가 허락한 것은 test-gate와 탐침이다). 구현 에이전트의 `fix1-gate.log`(PASS)와, 이 트리에 돌린 내 판정 탐침(159개 모두 text)만 있다.
- 1회차 검토와 같이, 도구의 시간 한도가 프로세스 트리를 함께 끝내는지(brief의 추측 금지 항목).

REVIEW S0-4b 1b8303498d6c60b9856e6d3a463813669dc7b708 verdict=PASS
