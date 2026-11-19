# S0-4b 보고
- rev: 14 | package: S0-4b | status: done
- branch: pkg/S0-4b | commit: 1b8303498d6c60b9856e6d3a463813669dc7b708 | gate: PASS

## 변경 요약

### 수정 회차 (fix.md, 검토한 커밋 8922b4e 위에 커밋 1b83034를 더함)

- **F2 고침.** `Test-Utf16Text`를 없앴다. 문화권을 따르던 `EndsWith(U+FFFD)` 줄도 함께 없어졌다.
  - 판정에 남은 것은 BOM 바이트 비교와 NUL 바이트 찾기뿐이고, 문자열 비교는 없다.
  - `68 65 6C 6C 00 00`과 `61 00 00 00 62`는 이제 이진으로 지나간다.
- **F3 고침.** `tools/gate.ps1`의 `Read-TextFile`을 주도 세션이 다시 적은 수용 기준 3대로 바꿨다.
  - BOM이 있으면 그 인코딩의 글이다. 해석할 수 없으면 이름과 함께 실패한다(전과 같다).
  - BOM이 없고 NUL 바이트가 있으면 이진이고 읽지 않는다. BOM 없는 UTF-16은 글로 추정하지 않는다. `NotText` 정규식과 8000바이트 훑기 상수를 없앴다.
  - BOM도 NUL도 없으면 엄격한 UTF-8이어야 한다. 아니면 이름과 함께 실패한다. 면제 목록은 없다.
  - NUL은 파일 전체에서 찾는다(설계 결정 참고).
    - 8 MB를 넘는 파일은 1 MB씩 읽어 찾는다(`Test-NulByte`).
    - 8 MB를 넘는 파일에 BOM이 없고 NUL이 있으면 이진이다. 그 밖은 전처럼 "text over 8 MB"로 실패한다.
  - 요약 줄의 이진 수는 전처럼 찍는다.
  - 결과: `61 62 63 00 64 65 66 0A`와 `"STATUS 1\r\n" + 00 + "VALUE 42\r\n"`은 이진으로 지나간다. "reads as UTF-16 LE text but has no byte order mark" 문구는 없어졌다.
  - `tools/README.md`의 Scans "Text files" 항목과 정책 결정 27을 이 규칙으로 고쳐 썼다.
- **F4 고침(문서).** 동작은 그대로 두고, 문서가 실제 범위를 말하게 했다.
  - 고친 곳: `tools/lib/TokenNative.cs`의 머리 주석과 `Hold`·`Release` 주석, `tools/README.md`의 Build tokens 절.
  - 문서가 이제 말하는 것:
    - 자리를 처음 잡은 프로세스는 끝날 때까지 job 안에 있다. 그 뒤에 띄운 프로세스는 빌드든 아니든 job에 든다.
    - 자리를 쥔 동안 그 프로세스가 죽으면, 빌드 사이에 띄운 프로세스와 빌드가 남긴 프로세스도 함께 끝난다(breakaway한 것은 빼고).
    - 아무 자리도 쥐지 않고 끝날 때만 함께 끝나는 것이 없다.
    - 대화형 셸에서 `.\tools\cargo.ps1`을 같은 프로세스로 돌리면 그 셸이 이런 holder가 된다. 그 뒤 셸에서 띄운 프로그램은, 나중 빌드 도중 셸을 닫으면 함께 끝난다.
  - 이 내용을 고정하려고 `tools/test-gate.ps1`의 job 사례를 넓혔다.
    - 이름을 `tokens-children-tied-only-while-held`에서 `tokens-job-armed-only-while-held`로 바꿨다.
    - 마지막 자리를 놓은 뒤에도 프로세스가 job 안에 있는지(`stays=True`), 다음 자리가 kill 플래그를 다시 켜는지(`again=True`)를 Windows에서 다시 읽는다.
- **F5 고침.** `tools/lib/RustScan.cs`의 이름 결과 문구가 실제로 걸린 낱말만 말한다.
  - 전: "in pure crates std, core and alloc cannot be names"
  - 후: "in pure crates the word `<낱말>` cannot be a name, because the scan reads it as a module path (this one can reach forbidden `<경로>`); rename it"
  - 무엇을 거부하는지는 그대로다.
  - scanner 사례 37·38은 걸린 낱말을 요구하고, 다른 낱말(`alloc`, 그리고 `std`나 `core` 가운데 다른 하나)은 금한다.
  - 새 사례 `scanner-42-pure-clean`은 `alloc`을 필드·인자·멤버 이름으로 쓴 코드에 결과가 없음을 고정한다.
- 통과 건수는 `[test-gate] PASS (177 passed, 0 failed)`다. 176에서 alloc 사례 하나가 늘었다.

### 처음 회차(8922b4e)의 변경 (요약, 바뀐 곳만 고쳐 적음)

- `tools/lib/TokenNative.cs`(새 파일): job object를 다루는 C# 5 정적 클래스 `HbsTokens.BuildJob`이다.
  - 처음 `Hold()`에서 이름 없는 job을 만들고 현재 프로세스를 넣는다.
  - 쥔 자리가 0에서 1이 될 때 `KILL_ON_JOB_CLOSE`를 켜고, 마지막 자리를 놓을 때 끈다.
  - 시험용으로 `KillsOnClose`와 `HoldsCurrentProcess`를 Windows에서 다시 읽는다.
- `tools/lib/tokens.ps1`
  - 자리를 잡으면 job에 들고, 놓으면 플래그를 끈다. job을 세우지 못하면 자리를 놓고 Windows 오류로 실패한다.
  - 자리 상태는 파일을 한 번 열어 읽는다. 결과는 없음 / 해제 중 / 잠김 / 읽음 넷이다.
  - 주인 기록을 검증한다. 오래된 자리 지우기의 `catch`는 IO·권한 예외로 좁혔다.
- `tools/gate.ps1`
  - 글 파일 판정은 위 수정 회차의 규칙이다.
  - 여러 낱말 금지어는 공백 덩어리를 공백 하나로 읽은 글에 맞춘다.
  - 결과 줄, 세부 줄, FAIL 이유의 금지어를 `?`로 가린다.
  - 경로 중복은 서수 비교로 없앤다.
- `tools/lib/RustScan.cs`: `std`/`core`를 이름으로 쓴 경우의 메시지. 문구는 위 F5다.
- `ops/hooks/pre-commit`: 통합 트리 이름이 `hbstudio`인지, worktree의 폴더가 `<통합 트리의 부모>\hbstudio-wt`인지 확인한다. 설치본은 건드리지 않았다.
- `tools/test-gate.ps1`: 기준 1~8의 사례.
- `tools/README.md`, `tools/cargo.ps1`(머리 주석 한 줄): 바뀐 동작을 적었다.

## 수용 기준별 근거

고치기 전의 판으로 실패하는지는 이전 커밋의 파일을 꺼내 같은 입력으로 돌려 확인했다. 탐침 파일은 `D:\hbstudio-wt\n1\target\s04b-probe\` 아래에 있다.

1. **자리를 쥔 프로세스를 트리 없이 강제 종료.** 사례는 `tokens-killed-holder-ends-its-build`이고 처음 회차와 같다.
   - 그 프로세스만 `Process.Kill()`로 끝내면 대역 빌드도 끝난다. 그 뒤에야 다음 holder가 slot 1 of 1을 잡는다.
   - base의 tokens.ps1로는 대역 빌드가 살아남았다.
   - 보조 사례 `tokens-job-armed-only-while-held`(F4로 넓힘)는 Windows에서 이 값을 다시 읽는다: 자리 둘 → 켜짐, 하나 놓음 → 켜짐, 둘 다 놓음 → 꺼짐, 그 뒤에도 job 안, 다시 잡음 → 켜짐.
2. **자리 파일이 읽는 도중 사라짐.** 사례는 `tokens-vanishing-slot-file-is-busy`, `tokens-vanished-slot-file-is-free`, `tokens-owner-record-unreadable`이고 처음 회차와 같다. delete pending 상태를 직접 만들므로 반복 횟수나 시간에 기대지 않는다.
3. **글 파일(주도 세션이 다시 적은 기준).** 사례는 `scans-text-encodings`와 `scans-text-binary-not-read`다.
   - BOM이 있는 글: `Out-File`(= `>`)로 쓴 UTF-16 LE, UTF-16 BE, BOM 있는 UTF-8에서 금지어(1행)와 사용자 프로필 경로(2행)를 잡는다.
   - BOM이 있지만 해석할 수 없는 글: 깨진 UTF-16 LE(`docs/broken16.txt`)는 이름을 찍고 실패한다.
   - BOM도 NUL도 없는 글: UTF-8이 아닌 바이트(`docs/latin1.txt`)와 8 MB를 넘는 글(`docs/huge.log`)은 이름을 찍고 실패한다.
   - BOM이 없고 NUL이 있는 이진 아홉은 보고되지 않는다. 요약이 "9 binary and not read, 3 unreadable"이어야 통과한다. 아홉은 다음과 같다.
     - 글꼴 머리와 PNG 머리(같은 금지어와 경로를 품음)
     - 같은 글을 BOM 없이 쓴 UTF-16 LE(`assets/nobom16.txt`)
     - F2의 두 표본(`68 65 6C 6C 00 00`, `61 00 00 00 62`)
     - F3의 두 표본(`61 62 63 00 64 65 66 0A`, `STATUS 1\r\n` + NUL + `VALUE 42\r\n`)
     - 처음 9000바이트가 UTF-8이 아니고 NUL이 그 뒤에만 있는 파일
     - 8 MB를 넘고 마지막 바이트만 NUL인 파일
   - 이전 커밋(8922b4e)의 `Read-TextFile`은 이진 표본 일곱을 모두 unreadable로 판정했다. 일곱은 F2·F3 표본 넷, BOM 없는 UTF-16, 늦은 NUL, 8 MB 넘는 NUL 파일이다.
   - 지금 트리는 핵심 gate의 scans가 "159 files outside legacy/ (159 text, 0 binary and not read, 0 unreadable)"로 통과한다.
4. **여러 낱말 금지어.** 사례는 `scans-text-terms-across-white-space`이고 처음 회차와 같다. 공백 둘, 탭, 줄바꿈으로 나눈 경우와, 영어 인용 형식을 줄바꿈으로 나눈 경우를 잡는다.
5. **경로의 금지어.** 사례는 `scans-text-term-in-path`, `scans-text-do-not-print-terms`, `paths-hide-banned-term-in-path`이고 처음 회차와 같다.
6. **대소문자만 다른 경로.** 사례는 `paths-differ-only-in-case`이고 처음 회차와 같다.
7. **이름으로 쓴 `std`/`core`.** 기준 7의 `alloc`은 fix.md대로 대상이 아니다.
   - `scanner-37`·`38`은 "the word core/std cannot be a name ... rename it"을 요구한다. 다른 낱말과 "is not followed by an item"은 금한다.
   - `scanner-39`~`41`은 "is used as a name"을 요구한다.
   - 모듈 경로를 잘못 쓴 `scanner-11`~`13`, `35`, `36`은 지금 메시지를 요구하고 "is used as a name"을 금한다.
   - `scanner-42-pure-clean`: `alloc`을 이름으로 쓴 코드에는 결과가 없다.
   - 이전 문구로는 `scanner-37`(낱말 문구, `alloc` 금지)이 실패한다.
8. **hook.** 사례는 처음 회차와 같다.
   - 거부: `hook-elsewhere-hbstudio-wt-n6-pkg-e`, `-g7-pkg-f`, `-coord-coord`, `hook-alt-hbstudio-wt-n8-of-other-main`.
   - 통과: 지금의 배치 사례.
9. `[test-gate] PASS (177 passed, 0 failed)`. 1~8마다 위 사례가 있고, 156보다 많다.

## 설계 결정과 이유

- **NUL은 파일 전체에서 찾는다(수정 회차).**
  - 기준의 글은 "BOM이 없고 NUL 바이트가 있는 파일은 이진"이고 "BOM도 NUL도 없는 파일은 UTF-8"이다.
  - 처음 8000바이트만 보면 기준과 어긋나는 경우가 둘 생긴다.
    - NUL이 뒤에만 있고 UTF-8이 아닌 파일이 "not valid UTF-8"로 실패한다.
    - NUL이 뒤에만 있는 UTF-8 파일이 글로 읽힌다.
  - 그래서 파일 전체를 본다. 8 MB 이하는 이미 전부 읽었으므로 비용은 `Array.IndexOf` 한 번이다. 8 MB를 넘는 파일만 1 MB씩 흘려 읽는다.
  - 대가: 앞부분이 글이고 뒤에 NUL이 하나 있는 파일은 이진으로 보고 읽지 않는다. 기준이 정한 결과다.
- **BOM을 NUL보다 먼저 본다.** BOM이 있는 UTF-16·UTF-32 글에는 NUL 바이트가 있다. 기준의 순서도 이렇다.
- **F4는 문서만 고쳤다(fix.md 계약의 문제 3).**
  - 사례는 두 성질을 Windows에서 읽는다: 마지막 자리 뒤에도 job 안에 있다, 다음 자리가 플래그를 다시 켠다.
  - 문서가 말하는 결합(빌드 사이에 띄운 프로세스가 나중 빌드 중의 종료와 함께 끝남)은 이 두 성질과 기준 1의 kill 사례에서 따라 나온다.
  - 그 프로세스를 실제로 띄워 죽이는 사례는 더하지 않았다. 검토의 탐침 `later.ps1`이 이미 관찰한 내용이다.
- **F5 문구는 걸린 낱말을 그대로 쓴다.** 낱말 목록을 문구에 박지 않으므로, 정책의 금지 경로가 바뀌어도 문구가 실제 거부와 어긋나지 않는다.
- **그 밖의 결정은 처음 회차와 같다.**
  - job object: 자식의 소속을 커널이 정한다. 현재 프로세스를 넣으므로 `&` 호출 사이의 틈이 없다.
  - 자리 파일을 한 번 연다: 있는지 보고 읽기 사이의 틈이 없다.
  - 공백 정규화: `names.json` 형식을 바꾸지 않는다.
  - `?` 가림: 글자 수가 같아 glob이 그대로 맞는다.
  - 이름 판정은 토큰 문맥으로 한다. hook은 통합 트리를 확인한다.

## gate 출력

```text
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
> cargo deny --manifest-path D:\hbstudio-wt\n1\Cargo.toml --metadata-path D:\hbstudio-wt\n1\target\gate-dependencies-a44025375183409bb09f4528528506ab.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n1\deny.toml check licenses sources
licenses ok, sources ok
[gate] Selection: owners of changed files []; crate entries []
[gate] START clippy
[gate] Clippy: no crate selected
[gate] START tests
[gate] Tests: no crate selected
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

같은 실행의 scans 줄: `[gate] Scans: 159 files outside legacy/ (159 text, 0 binary and not read, 0 unreadable); 16 banned terms; 0 wire field names; stage-stub marker NotInThisStage found 0 time(s)`

`tools\test-gate.ps1`의 마지막 30줄:

```text
[test-gate] ok   clippy-config-files
[test-gate] ok   clippy-config-empty-spawn-ban
> cargo fmt --all
[test-gate] ok   clippy-spawn-through-rpc
> cargo fmt --all
[test-gate] ok   clippy-allow-is-refused
> cargo fmt --all
[test-gate] ok   clippy-pure-lists
[test-gate] ok   clippy-config-warning
> cargo fmt --all
[test-gate] ok   scans-names-wire-private
[test-gate] ok   scans-wire-allowed-in-hbs_wire
[test-gate] ok   scans-do-not-print-terms
[test-gate] ok   scans-text-encodings
[test-gate] ok   scans-text-binary-not-read
[test-gate] ok   scans-text-terms-across-white-space
[test-gate] ok   scans-text-term-in-path
[test-gate] ok   scans-text-do-not-print-terms
> cargo fmt --all
[test-gate] ok   core-pass
[test-gate] ok   format-crlf
[test-gate] ok   format-rustfmt
> cargo generate-lockfile --offline
     Locking 1 package to latest Rust 1.98.1 compatible version
> cargo fmt --all
[test-gate] ok   dependencies-license
> cargo fmt --all
[test-gate] ok   full-stage-end-marker
[test-gate] ok   full-pass
[test-gate] PASS (177 passed, 0 failed)
```

같은 실행에서 scans-text 고정물의 요약 줄: `[gate] Scans: 52 files outside legacy/ (40 text, 9 binary and not read, 3 unreadable); ...`

실행 순서:
- test-gate는 코드(`gate.ps1`, `RustScan.cs`, `TokenNative.cs`, `test-gate.ps1`)를 마지막으로 고친 뒤에 돌렸다.
- 그 실행 도중 `tools/README.md`를 세 군데 고쳤다: Scans 항목의 낱말 하나, 줄 바꿈, Self-tests 목록의 alloc 사례 한 줄. test-gate는 README를 읽지 않는다.
- 핵심 gate는 모든 수정 뒤에 돌렸고, 통과한 작업 트리를 그대로 커밋했다.
- 로그는 `D:\hbstudio-wt\n1\target\s04b-probe\fix1-test-gate.log`와 `D:\hbstudio-wt\n1\target\s04b-probe\fix1-gate.log`에 있다.

## 계약과 다른 점, 남은 것

- **추측 금지 항목.** 도구의 시간 한도가 감싼 프로세스를 끝낼 때 프로세스 트리도 함께 끝나는지는 확인하지 않았다. 기준 1은 트리 없이 끝난 경우를 `Process.Kill()`로 직접 만들어 시험했다.
- **BOM 없는 UTF-16 글은 이제 이진으로 지나간다.** 그 안의 금지어와 사적 경로는 보지 않는다.
  - 주도 세션의 규칙이고 README와 정책 결정 27에 적었다.
  - 사례가 그 결과(보고 없음, 이진으로 셈)를 고정한다.
- **NUL이 하나라도 있는 파일은 앞부분이 글이어도 읽지 않는다**(위 설계 결정).
- **이번 수정 밖에서 본 것(고치지 않음).**
  - F2와 같은 종류인, 문화권을 따르는 `String.StartsWith/EndsWith(string)` 호출이 base 코드에 남아 있다. 예: `Get-TreeFiles`의 `$_.StartsWith('legacy/')`, scans의 `$path.EndsWith('.rs')`와 `$path.StartsWith('crates/hbs_wire/')`.
    - 이 PC(ko-KR)에서 `('leg' + [char]0x00AD + 'acy/x.md').StartsWith('legacy/')`는 True였고, Ordinal로는 False였다.
    - 그래서 이름에 무시되는 문자를 넣은 경로가 legacy로 판정되어 훑기에서 빠질 수 있다.
    - fix.md의 결함이 아니어서 손대지 않았다.
  - README의 정책 결정 5(base 문장)는 여전히 "`std`, `core`, `alloc`은 이름이나 매크로 인자로 쓸 수 없다"고 적는다. 같은 README의 Forbidden APIs 절과 이번 사례는 `alloc`이 거부되지 않는다고 말한다. fix.md 밖이라 고치지 않았다.
- **처음 회차의 보고와 같은 것:** 종료 순간의 틈, job을 벗어나는 길, 가림의 범위, names.json을 읽는 단계(inputs).
- **hook 설치본은 건드리지 않았다.** 이 커밋도 설치된 옛 hook을 거쳐 들어갔다.

## 의존성과 lock 변경

없음.
- 크레이트 파일, `Cargo.toml`, `Cargo.lock`은 바뀌지 않았다.
- 새 외부 도구나 모듈은 없다. `tools\lib\TokenNative.cs`와 `RustScan.cs`는 Windows PowerShell 5.1의 `Add-Type`로 적재된다.
- 가져온 코드는 없다.

## 리드에게 요청

- 이 보고를 `D:\hbstudio-wt\coord\packages\S0-4b\report.md`에 저장해 주세요. 이 하위 에이전트에서는 쓰기가 다시 막혔다.
- 병합 뒤 hook을 설치해 주세요: `powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Hook`.
- "이번 수정 밖에서 본 것" 두 가지를 다음 도구 꾸러미에 넣을지 정해 주세요.
  - 문화권 비교 때문에 경로가 legacy로 판정되어 훑기에서 빠지는 길
  - README 정책 결정 5의 `alloc` 문장
- README 정책 결정 28(트리 없이 끝난 holder의 빌드는 함께 끝냄)을 확인해 주세요. 27은 이번 회차에 주도 세션의 규칙으로 고쳐 적었다.
