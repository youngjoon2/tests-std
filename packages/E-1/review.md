# E-1 검토
- reviewed_commit: 359801d7d2b3b43a1ac0024c6057fcb5183f89a8 | base: 8ad22ed87293180ff9265d2acbb59d4263c0fe68 | verdict: 수정 필요

차단은 없다. 주요 둘(F1, F2)은 옮긴 네 단계의 판정 논리가 아니라 `hbs-gate.exe`의 끝 코드 계약과 PowerShell을 띄우는 argv에 있다. 네 단계가 옛 `gate.ps1`보다 느슨해진 곳은 찾지 못했다(J200의 3이 정한 core의 catch 범위는 예외).

## 수행한 검증
- 읽은 것: `brief.md`, `review-brief.md`, `scope.txt`, `report.md`, ADR 0069, 판정 J200·J203, `AGENTS.md`(n1 사본, main과 같음).
- `git diff 8ad22ed87...359801d7d` 전부(21개 파일): `tools/gate.ps1`의 지운 옛 구현과 새 구현, `crates/hbs_gate/src/*.rs`, `catch-clauses.ps1`, `clippy.toml`, `tools/test-gate.ps1`, `tools/README.md`, `setup.md`, `layers.json`, 코드 지도.
- 옛 구현과 줄 단위로 대조한 것: `Read-ScopeFile` ↔ `scope.rs`, `Get-GlobRegex` ↔ `glob_matches`, paths 단계 ↔ `paths.rs`, `Test-SourceFormat`·`Get-TreeFiles` ↔ `format.rs`, inputs·toolchain 본문 ↔ `inputs.rs`·`toolchain.rs`.
- `tools/lib/tokens.ps1`에서 `fmt`가 자리 없는 하위 명령임을 확인했다. 직접 띄운 `cargo fmt`는 자리 규칙을 비켜 가지 않는다.
- cargo, gate, 자체 시험은 돌리지 않았다. 보고서의 gate PASS와 `[test-gate] PASS (662 passed, 0 failed)`는 보고서의 값이다.

## 수용 기준 대조
1. **같은 FAIL 줄: 충족(J203의 예외 포함).**
   - `Assert-GateFailBoth`·`Test-SameThroughCmd`가 같은 결함 트리(`-Tree $Dir`)를 `gate.ps1`과 `gate.cmd` 양쪽으로 돌려 끝 코드 1, FAIL 줄, 세부를 서수로 비교한다. inputs 넷, scope 일곱, paths 셋, format 넷이다.
   - 두 진입점의 `hbs-gate.exe`는 서로 다른 빌드(픽스처 사본과 cmd 픽스처 사본)이고 소스는 같다.
   - `-Masked` 사례는 FAIL 줄만 비교한다.
   - 옛 구현과의 동일성은 고치지 않은 기존 `Assert-GateFail` 정규식이 근거다. 줄 전체가 아니라 부분 일치다.
   - GNU 사례는 exe 직접 실행이다(J203).
   - `inputs-tree-not-top-level`은 `gate.ps1`로만 돈다(F6).
2. **`gate.ps1`의 끝 줄: 충족.** PASS 줄은 `gate.ps1`의 마지막 단계 뒤에서만 나온다. 다만 단계 이름은 넘김 파일의 `stage` 레코드를 그대로 쓴다(F4).
3. **`gate.cmd`: 충족.** INCOMPLETE 일곱 단계와 끝 코드 2, START 줄, 덫 0건이고 catch 사례 둘은 따로 있다. 단 `-Handoff`를 주면 0으로 끝난다(F1).
4. **gate와 자체 시험: 보고서 기준 충족.** 다시 돌리지 않았다.

검토 지시의 볼 것:
1. **거부의 동일성.** 범위 밖 경로, 보호 경로(대소문자 무시), vendor 전용 항목, 범위 파일 오류 문구, base(커밋·조상), LF·ASCII·CRLF·링크, rustfmt는 옛 구현과 같다. 달라진 것은 넷이다.
   - base 대문자 거부: 더 엄격하다.
   - 끊어진 파일 링크: 옛 구현은 건너뛰었고 새 구현은 링크로 잡는다.
   - core의 catch 확인은 바뀐 스크립트만 본다(J200의 3).
   - 상대 `-Scope`의 기준 폴더: 문서에 적혀 있다.
2. **넘김 파일.** `changed`, `changed-vendor`, `file`, `vendor-file`, `crate`, `tree`가 옛 `$changedOutside`, vendor 수, `$files`, `$vendorFiles`, `$scopeInfo.Crates`, `$script:TreeRoot`와 같은 계산이다(서수 정렬 포함).
   - 낡은 파일: 이름에 PID가 들고 실행 전에 지우므로 읽히지 않는다. 지우지 못하면 REFUSED다.
   - 빈 파일, 레코드 중간에서 잘린 파일, 모르는 종류: 예외가 나서 FAIL이다.
   - 레코드 경계에서 잘린 파일: 알아채지 못한다(F4).
   - 차례는 지움 → exe 쓰기(끝난 뒤) → 읽기 → finally에서 지움이고 경합은 없다.
3. **신뢰 사본.** `gate.ps1`은 `$script:PolicyRepo`의 `crates\hbs_gate\Cargo.toml`로 짓고 cargo가 보고한 실행 파일을 쓴다. exe는 `CARGO_MANIFEST_DIR`의 두 단계 위를 자기 트리로 삼아 catch 스크립트를 거기서 찾는다. main 사본 gate는 꾸러미가 `crates/hbs_gate`를 고쳐도 main의 것을 쓴다.
4. **끝 줄과 끝 코드.** `gate.ps1` 경로에는 거짓 PASS의 길이 없다. exe가 1이면 1로 끝나고, 0이 아니거나 파일이 없으면 FAIL, 준비 실패는 REFUSED 3이다. 예외는 F1이다.
5. **catch 확인.** PATH에 없음, 0이 아닌 끝, UTF-8 아님, 모르는 줄, `checked` 수 불일치가 모두 까닭 있는 `FAIL [format]`이다. 건너뛰는 길은 없다. argv는 F2다.
6. **시험.** 아래 「새 시험과 잡는 변이」에 적었다.

### 새 시험과 잡는 변이
- **`args.rs`**
  - `the_handoff_file_of_gate_ps1`: `-Handoff`를 모르는 인자로 처리.
  - 나머지는 E-C의 것이다.
- **`inputs.rs`**
  - `the_changed_paths_of_four_sources…`: 네 git 출처 가운데 하나 빠뜨림, 정렬을 바이트 차례로 바꿈.
  - `git_missing`: git 없음을 통과시킴.
  - `a_tree_that_is_no_folder…`: 꼭대기 비교를 지움.
  - `the_top_level_is_compared_without_letter_case`: 대소문자를 가려 비교.
  - `not_a_repository`: `rev-parse` 실패를 삼킴.
  - `a_base_that_is_no_commit_or_no_ancestor`: 두 확인 가운데 하나를 지움.
  - `a_git_command_that_fails_names_itself`: diff 실패를 빈 목록으로 읽음.
  - `scope_errors_are_details`, `…cannot_be_read_or_is_not_utf8`: 문구와 세부 전달이 바뀜.
- **`paths.rs`**
  - `outside_and_protected…`: 보호 경로를 path glob으로 허락.
  - `paths_that_differ_only_in_letter_case…`: glob을 대소문자 무시로, 보호 집합을 대소문자 구분으로 바꿈.
  - `vendor_needs_its_own_entry`: `**`가 vendor를 덮게 함.
  - `an_exact_protected_entry…`: protected 항목을 대소문자 무시로 맞춤.
- **`toolchain.rs`**
  - GNU·다른 판·빈 출력 통과.
  - 변수 확인 하나 빠뜨림.
  - cargo가 없어도 rustc를 띄움.
- **`format.rs`**
  - `.cmd`의 외로운 CR·LF·비ASCII 통과.
  - 확장자·폴더 규칙 하나 빠뜨림.
  - 링크를 읽음.
  - catch 대상 판정이 바뀜.
  - core가 바뀌지 않은 스크립트까지 넘기거나 문제를 파일 차례로 합치지 않음.
  - full이 바뀐 것만 봄.
  - 스크립트가 없는데 PowerShell을 띄움.
  - 거부·없음·무응답·엉뚱한 색인을 통과로 읽음.
  - rustfmt 실패를 삼킴.
  - 스크립트를 `repo`가 아니라 tree에서 찾음(`PS` 상수가 잡는다).
- **`gate.rs`**
  - 단계 차례.
  - 실패 뒤 다음 단계를 돎.
  - `-Handoff`인데 끝 줄을 냄.
  - 세부 200줄 한도.
- **`handoff.rs`**: 레코드 종류와 차례, vendor 가름.
- **`stages.rs`**: `here` 표가 바뀜.
- **`test-gate.ps1`**
  - `*-through-gate-cmd`: 두 진입점의 FAIL 줄이나 세부가 갈림.
  - `scope-base-upper-case`: 대문자 base를 받음.
  - `inputs-tree-not-top-level`: 꼭대기 확인을 지움.
  - `gate-cmd-catch-clauses-where-powershell-refuses`: 거부를 통과로 읽음, argv·작업 폴더가 바뀜.
  - `…-counted-by-powershell`: 실제 파서 결과를 버림.
  - `catch-clauses-script-lines`, `…-unreadable-is-no-answer`: 출력 꼴이 바뀜, 못 읽은 파일에 `checked`를 냄.
  - `gate-cmd-same-trees-start-no-powershell`: 다른 사례가 PowerShell을 띄움.

변이를 대지 못한 시험은 없다.

## 결함
F1 [주요] `crates/hbs_gate/src/gate.rs` 103~116(`EXIT_HANDED_OVER = 0`), `tools/gate.cmd`의 `%*`. ADR 0069 결정 6(끝 코드는 PASS 0, FAIL 1, INCOMPLETE 2이고 옮기지 않은 단계가 있으면 PASS를 내지 않는다), 수용 기준 3(`gate.cmd`는 0이 아닌 끝 코드로 끝난다).
   실패 방식: `tools\gate.cmd -Mode core -Scope <범위> -Handoff <아무 경로>`(또는 `hbs-gate.exe`를 직접)로 돌리면 네 단계만 돌고 끝 줄 없이 끝 코드 0이 나온다. 마지막에 보이는 줄은 `> cargo fmt --all -- --check`다. 끝 코드로 판정하는 호출자에게는 일곱 단계가 돌지 않은 실행이 통과로 읽힌다. 기대는 `gate.ps1`이 이어받지 않는 한 0이 아닌 끝 코드이거나, 넘김의 끝이 PASS의 0과 구분되는 것이다. 덧붙여 `-Handoff`는 준 경로가 무엇이든 윗폴더를 만들고 덮어쓴다(`ThisPc::write`). 있는 파일을 가리키면 그 내용이 사라진다.

F2 [주요] `crates/hbs_gate/src/format.rs` 169~172. `brief.md`와 J200의 3이 정한 argv는 `powershell.exe -NoProfile -File <확인>.ps1`이다. ADR 0069 맥락의 J123은 실행 정책을 피하는 길을 택하지 않는다.
   실패 방식: 구현은 `-ExecutionPolicy Bypass`를 더해 띄운다. 그룹 정책으로 AllSigned인 PC에서는 이 인자가 무시되어 의도대로 `FAIL [format]`이다. 그러나 정책이 LocalMachine이나 CurrentUser 범위로만 걸린 PC(AllSigned, 또는 Windows 기본값 Restricted)에서 `gate.cmd`를 돌리면 gate가 그 정책을 넘어 서명 없는 스크립트를 실행한다. 지시의 argv였다면 거기서 「돌릴 수 없으면 까닭 있는 FAIL」이 나온다. 보고서 「변경 요약」에 argv는 적혀 있지만 「계약과 다른 점」에는 경로만 있고 이 인자는 없다. J203도 경로만 받았다. 자체 시험 `gate-cmd-catch-clauses-where-powershell-refuses`는 이 argv를 기대값으로 고정한다.

F3 [경미] `tools/gate.ps1`의 main(`Build-NativeGate`가 toolchain 앞에 돈다). 옛 toolchain 단계의 세 확인이 `gate.ps1` 경유로는 닿지 않는다.
   실패 방식: cargo가 PATH에 없거나 `CARGO_TARGET_DIR`·`RUSTUP_TOOLCHAIN`이 설정된 셸에서 `gate.ps1`을 돌리면, 옛 구현은 `[gate] FAIL [toolchain]: cargo is not on PATH; run .\ops\env.ps1 …`(또는 `<변수> is set; unset it …`)와 1을 냈다. 지금은 `hbs_gate` 빌드에서 먼저 던져 `[gate.ps1] REFUSED: …`와 3이 나온다. cargo가 없을 때는 PowerShell의 명령 못 찾음 문구라 `ops\env.ps1` 안내가 없다. 통과로 읽히지는 않는다. GNU 호스트에서는 그 툴체인으로 `hbs_gate`를 지은 뒤에야 "No build started"가 나온다(보고서가 밝힘).

F4 [경미] `tools/gate.ps1`의 `Read-Handoff`와 main 2944~2945. 넘김 파일에 끝 표시가 없고 `stage` 레코드를 확인하지 않는다.
   실패 방식: 레코드 경계에서 끝난 파일(예: `file` 목록의 뒷부분이나 `stage` 레코드가 없는 것)을 `Read-Handoff`가 그대로 받는다. 그러면 남은 단계가 줄어든 파일 목록으로 돌거나, PASS 줄이 `(core: links, …)`처럼 네 단계 이름 없이 0으로 끝난다. 기대는 그 모드의 옮긴 단계 이름이 모두 있고 파일이 온전할 때만 이어 가는 것이다. 지금 이 상태를 만드는 길은 exe의 결함뿐이다(쓰기 실패는 exe가 FAIL로 끝낸다).

F5 [경미] `tools/test-gate.ps1`. `gate.ps1`에 새로 생긴 거부 길에 시험이 없다.
   실패 방식: 아래 변이를 넣어도 자체 시험과 gate가 그대로 통과한다(`test-gate.ps1`에 `handoff`나 `[gate.ps1] REFUSED`를 보는 사례가 없다).
   - `$preparing`을 처음부터 `$false`로 둠(REFUSED 3이 FAIL 1이 됨).
   - `-not [IO.File]::Exists($handoffPath)` 확인을 지움.
   - `$nativeCode -ne 0`을 지움(exe가 2로 끝나도 이어 감).
   - `Read-Handoff`의 첫 레코드·끝 NUL·모르는 종류·tree 없음 확인을 지움.
   - 실행 전 넘김 파일 지우기를 지움.

   `Test-ClippyConfig`의 `@tool` 처리도 픽스처 정책이 `"tool": []`라 자체 시험으로는 잡히지 않는다. 실제 저장소의 gate 실행만 잡는다.

F6 [경미] `tools/README.md` Self-tests 문단. 문서와 시험이 다르다.
   실패 방식: README는 「a `-Tree` below the top level」 사례도 `gate.cmd`로 돌려 같은 FAIL 줄을 비교한다고 적었다. 그런데 `inputs-tree-not-top-level`은 `gate.ps1`로만 돌고 `Test-SameThroughCmd`를 부르지 않는다. 또 같은 문서의 「Each is found as Windows finds a program without a path (PATH), as gate.ps1 found them」도 실제와 다르다. Rust의 `Command`는 PATH 앞에 실행 파일 자신의 폴더(`target\debug`)와 시스템 폴더를 먼저 찾는다.

## 계약의 문제
- `brief.md`·J200의 3의 argv(`-NoProfile -File`)와 이 저장소의 관례(`-NoProfile -ExecutionPolicy Bypass -File`, `AGENTS.md` 8절)가 다르다. F2의 판정에는 어느 쪽이 계약인지 주도 세션의 답이 필요하다. 「정책 우회」에 닿으므로 소유자 판정 J123의 범위일 수 있다.
- ADR 0069 결정 6의 끝 코드 표에 「넘김(0, 끝 줄 없음)」이 없다. `-Handoff`를 둔다면 표에 들어가야 한다(E-4의 ADR 갱신 몫, J203).
- ADR 0069 결정 5의 「옛 구현과 새 구현을 같은 결함 트리에 대고」는, 이 꾸러미에서는 「두 진입점의 새 구현끼리 비교하고 옛 문구는 기존 정규식으로 고정」으로 실현되었다. 기존 정규식이 부분 일치라 줄 전체의 동일성은 시험이 아니라 이 검토의 대조가 근거다.
- `Test-ScopeGlob`(`gate.ps1`, scans가 씀)과 `scope.rs`의 `glob_problem`이 같은 규칙의 두 구현으로 남았다. 옮긴 단계의 구현은 아니고 보고서가 E-2 몫으로 밝혔다.

## 확인하지 못한 것
- gate, 자체 시험, `cargo test -p hbs_gate`를 다시 돌리지 않았다. 통과 여부는 보고서의 출력에 기댄다.
- 실제 그룹 정책 AllSigned PC에서의 동작(powershell.exe의 끝 코드와 문구)은 stand-in으로만 시험되어 있다. 소유자 확인이 필요하다.
- `gate.cmd` 경유에서 한글 경로가 든 줄이 cp949 콘솔에 어떻게 보이는지 보지 못했다. exe는 UTF-8 바이트를 쓰고, `gate.ps1` 경유는 콘솔 인코딩을 UTF-8로 맞춘다.
- 넘김 파일의 `file` 목록에는 이제 끊어진 파일 링크가 든다(옛 `[IO.File]::Exists`는 뺐다). links·scans가 그 경로를 만났을 때 오류로 끝나는지 따라가 보지 않았다.
- 드라이브 루트를 `-Tree`로 준 경우(`D:\`가 `D:`로 깎임)는 옛 구현과 같은 꼴이라 따로 보지 않았다.

REVIEW E-1 359801d7d2b3b43a1ac0024c6057fcb5183f89a8 verdict=수정 필요
