# S0-4b 보고
- rev: 14 | package: S0-4b | status: done
- branch: pkg/S0-4b | commit: 8922b4ef57bab8e9fd82ffd676eb72fce59fae22 | gate: PASS

## 변경 요약

- `tools/lib/TokenNative.cs`(새 파일, scope의 선택 항목): job object를 다루는 C# 5 정적 클래스 `HbsTokens.BuildJob`이다.
  - `Hold()`를 처음 부르면 이름 없는 job을 만들고 현재 프로세스를 넣는다. 이후의 자식은 job을 물려받는다.
  - 쥔 자리가 0에서 1이 될 때 `KILL_ON_JOB_CLOSE`를 켠다. `Release()`는 마지막 자리를 놓을 때 이 플래그를 끈다.
  - job 핸들은 상속되지 않고, 손으로 닫지 않는다(프로세스가 끝날 때 Windows가 닫는다).
  - 시험용으로 Windows에서 다시 읽는 `KillsOnClose`, `HoldsCurrentProcess`가 있다.
- `tools/lib/tokens.ps1`
  - 자리를 잡은 직후 `Use-HbsBuildJob`(TokenNative.cs를 프로세스당 한 번 `Add-Type`)과 `Hold()`를 부른다. 놓을 때 `Release()`를 부른다. job을 세우지 못하면 잡은 자리를 바로 놓고 Windows 오류를 담은 예외를 낸다.
  - 자리 상태 읽기를 "파일을 한 번 연다"로 바꿨다(`Read-HbsSlotFile`). 결과는 없음 / 해제 중(delete pending) / 잠김 / 읽음 넷이다. 그 뒤로 경로를 다시 찾지 않는다(`Test-Path`, `Get-Item` 제거). 해제 중과 잠김은 이번 회차의 busy다.
  - 주인 기록을 검증한다(`ConvertTo-HbsSlotOwner`). JSON이 아니거나, 필드가 빠졌거나, pid가 정수가 아니면 "주인 기록 없음"으로 본다. 전에는 `[int]"x"`와 StrictMode 속성 접근이 예외를 냈다.
  - 대기 중 holder 설명에 주인을 모르는 이유(being released 등)를 붙였다.
  - 오래된 자리 지우기의 `catch { }`를 IO·권한 예외로 좁혔다.
- `tools/gate.ps1`
  - `Read-TextFile`이 글 파일을 엄격하게 해석한다. 받는 인코딩은 BOM이 있는 UTF-8·UTF-16 LE/BE·UTF-32 LE/BE와 BOM 없는 UTF-8이다.
    - 처음 8000바이트에 NUL이 있고, BOM이 없고, UTF-16 글로도 읽히지 않으면 이진이다. 지금처럼 읽지 않는다.
    - 그 밖은 `text: <파일>: <이유>; the scans cannot read it`으로 scans 단계를 실패시킨다. 이유는 BOM 뒤가 그 인코딩으로 깨짐, BOM 없는 UTF-16, UTF-8이 아닌 바이트, 8 MB를 넘는 글 넷이다.
    - 요약 줄이 글 / 이진 / 해석 불가 수를 찍는다.
  - `Find-BannedTerms`는 글의 공백 덩어리(공백 여럿, 탭, 줄바꿈)를 공백 하나로 읽은 글에 금지어를 맞춘다. 맞은 자리는 원래 위치로 되돌려 시작 줄 번호를 낸다. `names.json` 형식은 그대로이고, text·hex·regex 항목 모두에 적용된다.
  - `Hide-BannedTerms`는 금지어의 글자를 `?`로 바꾼다.
    - scans의 결과 줄은 가린 경로를 찍는다.
    - `Stop-Gate`의 모든 세부 줄과 마지막 `[gate] FAIL` 이유도 가린다. paths 단계의 `outside scope:` 줄도 여기에 든다.
    - 가린 경로는 그대로 glob이라 파일을 찾을 수 있다. 이를 위해 `names.json`을 inputs 단계에서 읽는다.
  - `Get-UniquePaths`는 바뀐 경로와 트리 파일 목록의 중복을 서수(대소문자 구분) 비교로 없앤다. 전에는 `Sort-Object -Unique`가 대소문자를 무시했다. `names.json`의 exempt 비교도 대소문자를 가리게 맞췄다.
- `tools/lib/RustScan.cs`: 순수 크레이트 규칙의 메시지만 바꿨다. 무엇을 거부하는지는 그대로다.
  - `::`가 뒤따르지 않는 홑 낱말 `std`/`core`/`alloc`이 이름으로 쓰이면 "`<word> is used as a name (variable, field, argument or member); in pure crates std, core and alloc cannot be names, ...; rename it`"를 낸다.
  - 이름으로 보는 자리는 식 뒤의 멤버(`self.core`)와, 매크로 토큰 트리 밖의 모든 자리(`core: u8`, `let std = ..`, `f(core)`)다.
  - 매크로 호출과 `macro_rules!` 본문 안의 홑 낱말(`m!(std)`, `imp!(.std)`, `alias!(std ! fs)`)과 `std::$x`는 지금의 "module path ... is not followed by an item" 그대로다.
- `ops/hooks/pre-commit`: 공통 git 폴더(`.git`)를 가진 폴더를 통합 트리로 본다. 그 이름이 `hbstudio`인지, worktree의 폴더가 `<통합 트리의 부모>\hbstudio-wt`인지(대소문자 무시) 확인한다. 설치본은 건드리지 않았다.
- `tools/test-gate.ps1`
  - 기준 1~8의 사례를 더했고, 템플릿 복사 목록에 TokenNative.cs를 넣었다.
  - 기존 사례 하나(`pub struct Engine { core: u8 }`)의 기대 메시지를 기준 7에 맞게 바꿨다.
  - 통과 건수가 156에서 176으로 늘었다.
- `tools/README.md`와 `tools/cargo.ps1`(머리 주석 한 줄): 바뀐 동작을 해당 절에 적었다(Build tokens, Scans, Forbidden APIs, Worktrees and hook, Self-tests, 정책 결정 27·28).

## 수용 기준별 근거

고치기 전의 판으로 실패하는지는 base(`b42631e`)의 파일을 `target\s04b-probe\` 아래로 꺼내 같은 상황에서 돌려 확인했다.

1. **자리를 쥔 프로세스를 트리 없이 강제 종료.** 사례는 `tokens-killed-holder-ends-its-build`다.
   - 별도 PowerShell 프로세스가 자리(자리 수 1)를 잡는다. `Invoke-HbsCargo`가 cargo를 띄우는 방식(`& 프로그램`, 막힘)으로 대역 빌드를 띄운다.
   - 그 프로세스만 `Process.Kill()`로 끝낸다(트리 없이).
   - 통과 조건: 죽이기 전에 자리가 busy였고, 대역 빌드가 끝나고(프로세스 종료 사건, 실패 판정 상한 30초), 그 뒤에야 새 holder가 slot 1 of 1을 잡는다.
   - base의 tokens.ps1로 같은 절차를 돌리면 "build ended with wrapper: False / next holder slot: 1 / orphan still running: True"였다. 새 판은 True / 1 / False다.
   - 보조 사례 `tokens-children-tied-only-while-held`: 새 프로세스에서 자리 둘을 잡으면 Windows가 돌려주는 kill 플래그가 켜진다. 하나를 놓아도 켜져 있고, 둘 다 놓으면 꺼진다.
2. **자리 파일이 읽는 도중 사라짐.** 사례는 `tokens-vanishing-slot-file-is-busy`다.
   - holder가 자리를 놓는 순간 다른 프로세스가 그 파일을 열고 있으면, Windows는 파일을 delete pending으로 둔다. 이름은 있지만 열 수도 새로 만들 수도 없다.
   - 사례는 이 상태를 직접 만든다(holder 스트림과 읽기 핸들을 열고 holder만 닫음). 반복 횟수나 시간에 기대지 않는다.
   - 통과 조건: `Get-HbsSlotState`가 예외 없이 busy를 주고, `Enter-HbsBuildToken`(자리 1, 1초)이 보통의 시한 메시지 "No build slot became free within 1 s. Holders: slot-1: owner unknown, being released"로 끝난다.
   - 읽기 핸들을 닫은 뒤 `tokens-vanished-slot-file-is-free`가 free와 slot 1을 확인한다.
   - base는 같은 상태에서 `Get-HbsSlotState`와 `Enter-HbsBuildToken`이 둘 다 "Access is denied"(`Test-Path`의 UnauthorizedAccessException)로 끝났다.
   - `tokens-owner-record-unreadable`은 주인 기록이 아닌 네 가지 내용(깨진 JSON, 정수가 아닌 pid, 필드 누락, 숫자 하나)을 본다. 젊으면 busy, 30초보다 오래되면 stale이고 예외는 없다. base는 pid "x"에서 예외를 냈고, 숫자 하나는 젊어도 stale이었다.
3. **UTF-16 글 파일.** 사례는 `scans-text-encodings`와 `scans-text-binary-not-read`다.
   - `Out-File`(= `>`의 인코딩)로 쓴 UTF-16 LE, UTF-16 BE, BOM 있는 UTF-8 파일 각각의 금지어(1행)와 사용자 프로필 경로(2행)를 잡는다.
   - BOM 뒤가 깨진 UTF-16, BOM 없는 UTF-16, UTF-8이 아닌 바이트, 8 MB를 넘는 글은 이름을 찍고 실패한다.
   - 같은 금지어와 경로를 품은 글꼴(TTF) 머리와 이미지(PNG) 머리는 보고되지 않는다("2 binary and not read").
   - base gate는 BOM 있는 UTF-8만 잡았다. UTF-16 둘은 놓쳤고, 해석 불가 넷은 조용히 지나갔다.
   - 지금 트리에서는 핵심 gate의 scans가 "159 files outside legacy/ (159 text, 0 binary and not read, 0 unreadable)"로 통과한다.
4. **여러 낱말 금지어.** 사례는 `scans-text-terms-across-white-space`다.
   - `names.json`에서 공백이 든 첫 text 항목을 읽어, 낱말 사이를 공백 둘(2행), 탭(3행), 줄바꿈(4~5행)으로 쓴다.
   - 영어 인용 형식(regex 항목)은 줄바꿈으로 갈라 쓴다.
   - 넷 모두 시작 줄 번호로 보고된다. base는 넷 다 놓쳤다.
5. **경로의 금지어.** 사례는 셋이다.
   - `scans-text-term-in-path`: 이름에 옛 실행기 이름이 든 파일이 `names: docs/????????-notes.md: file path contains a banned term`과 `...:1: banned term`으로 보고된다.
   - `scans-text-do-not-print-terms`: 출력 전체에 그 낱말과 사적 이름이 없다.
   - `paths-hide-banned-term-in-path`: paths 단계의 `outside scope:` 줄도 가린다.
   - base는 scans와 paths 결과 줄에 그 낱말을 그대로 찍었다.
6. **대소문자만 다른 경로.** 사례는 `paths-differ-only-in-case`다.
   - 한 커밋에 `docs/case.md`와 `docs/Case.md`를 넣고(같은 blob, `update-index --cacheinfo`) 범위 밖으로 둔다.
   - 대소문자를 가리는 패턴으로 둘 다 `outside scope:`이고 "2 changed path(s)"여야 통과한다.
   - base는 `docs/case.md` 하나만 찍었다.
7. **이름으로 쓴 `std`/`core`.**
   - `scanner-37`~`41`은 "is used as a name ... rename it"을 내고 "is not followed by an item"은 내지 않아야 통과한다. 대상은 구조체 필드, 인자와 그 사용, `let`·`self.core`, 매크로 안의 `engine.core`, 구조체 리터럴 필드다.
   - 모듈 경로를 잘못 쓴 `scanner-11`~`13`(`std::$x`, `m!(std)`, `m!(std::time)`)과 `scanner-35`·`36`(B5, B6)은 지금 메시지를 내고 "is used as a name"을 내지 않아야 통과한다.
   - gate를 거치는 `api-pure-bypass-forms`도 그대로 통과한다. base는 `scanner-37`에서 "module path core ..."를 낸다.
8. **hook.**
   - `hook-elsewhere-hbstudio-wt-n6-pkg-e`, `-g7-pkg-f`, `-coord-coord`는 통합 트리 옆이 아닌 `elsewhere\hbstudio-wt\` 아래의 n·g·coord다. 셋 다 "not in the hbstudio-wt folder next to the integration tree"로 거부된다.
   - `hook-alt-hbstudio-wt-n8-of-other-main`: 이름이 hbstudio가 아닌 main 트리 옆의 worktree도 거부된다.
   - 지금 통과하는 배치는 사례(`hook-hbstudio-wt-n1-pkg-a`, `-g2-pkg-b`, `-coord-coord`, `hook-main-on-main`)로 계속 통과한다.
   - 실제 배치에서도 새 hook을 읽기만 하는 방식으로 돌렸다. `D:\hbstudio`, `D:\hbstudio-wt\coord`, `D:\hbstudio-wt\n1` 모두 종료 코드 0이었다.
   - base hook은 새 거부 사례 넷을 모두 받아들였다(종료 코드 0).
9. `[test-gate] PASS (176 passed, 0 failed)`. 1~8마다 위 사례가 있고, 156에서 176으로 늘었다.

## 설계 결정과 이유

- **기준 1: 자리를 붙잡아 두지 않고 자식을 함께 끝낸다.**
  - `& cargo` 구조에서는 cargo의 pid를 얻을 길이 없어 핸들 복제가 어렵다. rustc·link의 핸들 상속에도 기댈 수 없다.
  - job object는 자식의 소속을 커널이 정하므로 빈틈이 없다.
  - 감싼 프로세스가 사라지면 빌드 결과를 읽을 쪽이 없으니, 끝내야 자리를 바로 돌려준다(정책 결정 28).
- **현재 프로세스를 job에 넣는다.**
  - PowerShell `&`는 일시정지 상태로 띄울 수 없다. 띄운 뒤 넣으면 그 사이에 cargo가 rustc를 먼저 띄울 수 있다.
  - 자기 자신을 넣으면 이후 자식은 만들어질 때부터 job 안에 있다.
  - 대가로, 대화형 셸에서 `cargo.ps1`을 돌리면 그 셸이 job에 남는다. 그래서 자리를 놓으면 kill 플래그를 끈다(남은 job은 제한 없음). breakaway를 허용해, 스스로 떨어져 나가길 요청하는 서버는 막지 않는다.
  - 한 프로세스가 자리를 여럿 쥘 수 있어(test-gate) 쥔 수를 센다.
- **mspdbsrv.** 공유 PDB 서버가 job과 함께 죽어 다른 worktree의 링크를 깨는지 확인했다. 디버그 정보를 켠 작은 바이너리를 이 PC에서 한 번 빌드한 뒤 mspdbsrv 프로세스는 없었다(link가 PDB를 직접 썼다). 관찰은 이 한 번뿐이다. 정상 종료에서는 플래그를 끄므로 남은 서버는 살아남는다.
- **기준 2: 파일을 한 번 연다.**
  - 경합은 "있는지 보고 → 읽기" 사이의 틈이다. 여는 한 번의 결과로 상태를 정한다.
  - 시각은 연 핸들이 있는 동안에만 경로로 읽는다. 이름이 즉시 삭제로 사라지면 1601년 시각이 돌아오고, 그때는 free로 본다.
  - 사례가 만드는 delete pending은 경합 틈에서 실제로 보이는 OS 상태이고, 결정적이다.
- **기준 3: 해석할 수 없는 글은 실패시킨다(찍고 넘기지 않음).**
  - 찍기만 하면 그 파일 속 금지어와 사적 경로가 그대로 지나간다.
  - 이진 판정은 지금처럼 "처음 8000바이트에 NUL"을 기준으로 한다. BOM이 있거나 UTF-16 글로 읽히면(제어 문자·대체 문자·비문자가 없으면) 글로 본다.
  - BOM과 NUL이 없는 파일은 엄격한 UTF-8이어야 한다. 5.1 `Set-Content`의 ANSI 한글 같은 것을 잡는다.
  - 예외 목록은 없다(새 설정 금지). NUL 없는 이진 형식(PDF 등)이 들어오면 실패한다. 지금 트리에는 없다(정책 결정 27).
- **기준 4: 패턴을 고치지 않고 글을 정규화한다.** regex 항목을 고쳐 쓰려면 문법을 해석해야 해서 틀리기 쉽다. 글 쪽의 공백 덩어리를 공백 하나로 읽으면 세 종류 항목이 같은 규칙을 따르고 `names.json` 형식이 그대로다.
- **기준 5: `?`로 가린 경로.** 글자 수가 같아 glob으로 그 파일을 찾을 수 있다(`git ls-files 'docs/????????-notes.md'`). gate 출력이 보고서에 원문으로 붙으므로, gate가 찍는 모든 실패 세부 줄과 FAIL 이유를 가린다.
- **기준 7: 토큰 문맥으로 판정한다.**
  - 매크로 토큰 트리 밖에서 `::` 없는 `std`는 유효한 Rust에서 이름일 수밖에 없다.
  - 매크로 안에서는 모듈 경로를 넘기는 우회일 수 있어 지금 메시지를 둔다. 단 식 뒤의 멤버 접근(`assert_eq!(x.core, 1)`)은 매크로 안에서도 이름으로 본다.
  - 판정이 틀려도 바뀌는 것은 메시지뿐이다.
- **기준 8.** 공통 git 폴더의 부모를 통합 트리로 보고, 그 이름이 hbstudio인지까지 본다(더 엄격한 쪽). 경로 비교는 대소문자를 무시한다(`tr`).

## gate 출력

```text
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
> cargo deny --manifest-path D:\hbstudio-wt\n1\Cargo.toml --metadata-path D:\hbstudio-wt\n1\target\gate-dependencies-73a5e2e791ca4f5dbfeee32244932391.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\n1\deny.toml check licenses sources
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
[test-gate] PASS (176 passed, 0 failed)
```

실행 순서: test-gate를 돌린 뒤 `tools\README.md`의 한 문장을 고쳤다(job을 세우지 못할 때의 끝 줄에 `[gate] FAIL`을 덧붙임). test-gate는 README를 읽지 않는다(템플릿이 복사하는 파일 목록에 없다). 핵심 gate는 그 수정 뒤에 돌렸고, 통과한 작업 트리를 그대로 커밋했다.

## 계약과 다른 점, 남은 것

- **추측 금지 항목.** 도구의 시간 한도가 감싼 프로세스를 끝낼 때 프로세스 트리도 함께 끝나는지는 확인하지 않았다. 기준 1은 트리 없이 끝난 경우를 `Process.Kill()`로 직접 만들어 시험했다.
- **종료 순간의 틈.** 감싼 프로세스가 죽을 때 자리 파일 삭제와 job 자식 종료는 둘 다 그 프로세스의 핸들 정리에서 일어나고, 순서는 Windows가 정한다. 새 holder가 자리를 잡는 순간, 종료 처리 중인 자식이 아직 남아 있을 수 있다(빌드를 계속하지는 않는다). 사례는 자식의 종료를 기다린 뒤 자리를 확인한다.
- **job을 벗어나는 길.** CREATE_BREAKAWAY_FROM_JOB을 스스로 요청하는 프로세스는 job을 떠날 수 있다(허용했다). cargo, rustc, link는 요청하지 않는다. 대화형 셸은 제한 없는 job에 남는다.
- **가림의 범위.** `?` 가림은 gate가 직접 만드는 실패 세부 줄과 FAIL 이유에만 적용된다. cargo·rustc·git이 찍는 줄은 그대로다.
- **names.json을 읽는 단계.** inputs 단계로 옮겼다. 단계 이름과 순서는 같다. 대신 `names.json`이 깨졌을 때 실패하는 단계가 scans에서 inputs로 바뀐다.
- **`alloc`을 이름으로 쓰는 것**은 지금도 거부되지 않는다(`alloc`으로 시작하는 금지 경로가 없다). 정책은 바꾸지 않았고 README에 적었다.
- **해석 불가 글 파일**로 실패하는 범위는 정책 결정 27에 적었다. 30 GB, 자리 둘, 작업 수 2, 60분은 바꾸지 않았다.
- hook 설치본은 건드리지 않았다. 이 커밋은 설치된 옛 hook을 거쳐 들어갔다.
- 탐침 파일은 `D:\hbstudio-wt\n1\target\s04b-probe\`에 있다. ignore되는 폴더이고 커밋하지 않았다.

## 의존성과 lock 변경

없음. 크레이트 파일, `Cargo.toml`, `Cargo.lock`은 바뀌지 않았다. 새 외부 도구나 모듈도 없다. `tools\lib\TokenNative.cs`는 `RustScan.cs`와 같은 방식으로 적재된다(Windows PowerShell 5.1 `Add-Type`, kernel32 호출). 가져온 코드는 없다.

## 리드에게 요청

- 이 내용을 `D:\hbstudio-wt\coord\packages\S0-4b\report.md`에 저장해 주세요. 이 하위 에이전트에서는 쓰기가 막혔다.
- 병합 뒤 hook을 설치해 주세요: `powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Hook`.
- README "Policy decisions to confirm"의 두 항목을 확인해 주세요.
  - 27: 해석할 수 없는 글 파일은 scans 실패이고, 예외 목록은 없다.
  - 28: 트리 없이 끝난 holder의 빌드는 함께 끝낸다.
