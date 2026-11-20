# S1-T3 보고
- rev: 14 | package: S1-T3 | status: done
- branch: pkg/S1-T3 | commit: 61694a9abca30fd3a53cad9676d325384389d909 | gate: PASS

## 변경 요약

바뀐 파일은 `tools/gate.ps1`, `tools/test-gate.ps1`, `tools/README.md` 셋이다. worktree는 커밋 뒤 깨끗하다.

**`tools/gate.ps1`**
- **컴파일 때 읽기를 찾는다.** layers 단계에서 크레이트마다 `.rs` 파일의 `include_str!`/`include_bytes!` 호출을 찾는다. `std::`/`core::` 경로로 쓴 것도 센다. 찾는 데는 `lib\RustScan.cs`의 공개 토크나이저(`RustLex.Tokenize`, `MatchBrackets`)를 쓰므로 주석과 문자열은 세지 않는다. 함수는 `Get-CompileReads`, `Resolve-RepoPath`다.
- **풀린 읽기의 조건은 셋이다.**
  - 인자가 백슬래시 없는 문자열 리터럴 하나다. 끝 쉼표는 허용한다.
  - 호출이 `macro_rules!` 본문 밖에 있다.
  - 파일의 폴더에서 푼 경로가 저장소 안에 있다.
- **그 밖은 풀 수 없는 읽기다.**
  - `concat!`·메타변수·상수가 인자인 경우
  - `macro_rules!` 본문 안의 호출(rustc는 매크로를 부른 파일에서 경로를 푼다)
  - 백슬래시가 든 경로
  - 절대 경로, 또는 저장소를 벗어나는 경로
- **layers 단계가 내는 줄.** 두 모드 모두 `[gate] Compile-time reads: N include_str!/include_bytes! call(s) in K crate(s); U unresolved (...)`를 낸다. 풀 수 없는 읽기마다 `[gate] Unresolved read: <crate>: <file>:<line>: <macro>! <이유>`를 한 줄씩 더 낸다.
- **핵심 모드 고르기.** 기존 대상(바뀐 파일의 주인 + `crate` 항목)에 두 묶음을 더했다.
  - 읽는 크레이트: 풀린 읽기의 대상이 바뀐 파일이고, 그 파일이 자기 폴더 밖인 크레이트. 경로는 대소문자를 무시하고 비교한다.
  - 풀 수 없는 읽기가 있는 크레이트: 바뀐 파일 중 `.rs`가 아닌 것이 하나라도 있으면 고른다.
  - `[gate] Selection:` 줄은 지금 꼴을 그대로 두고, 뒤에 `; readers of changed files [<crate> (<파일>, ...), ...]; unresolved readers [...]`를 붙인다.
  - 풀 수 없는 읽기가 있으면, 골랐는지와 그 이유를 `[gate] Note:` 줄로 낸다.
- **compiled-sources 검사(clippy 단계).** dep-info의 `.rs` 아닌 파일 가운데 다음을 모두 만족하는 것은 그 크레이트의 풀린 읽기가 이름 대야 한다.
  - 트리의 파일이다(추적되거나, 무시되지 않은 새 파일).
  - 크레이트 폴더 밖에 있다.
  - 작업공간 전체 파일이 아니다.
  - 이름 대지 못하면 clippy 단계가 실패한다. 잡히는 예는 이름 바꾼 `include_str!`, 다른 크레이트의 매크로, 절차 매크로다.
  - 풀 수 없는 읽기가 있는 크레이트는 검사에서 빼고 줄에 적는다. 줄 끝에 `; N compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [...])`가 붙는다.
- **정리.** 다음을 함수로 뽑아 고르기와 dep-info 검사가 같이 쓴다. 동작은 그대로다.
  - 주인 계산: `Get-OwnerMember`, `Get-SelectionOwner`
  - 작업공간 전체 파일 판정: `Test-WorkspaceWide`
  - 머리 주석도 고쳤다.

**`tools/test-gate.ps1`**
- fixture 정책에 `hbs_ui`(ui), `hbs_shell`(ui, deps `hbs_ui`) 항목을 더했다.
- 사례를 셋 더했다: `reads`(두 번 실행), `reads-unresolved`(두 번 실행), `reads-unnamed`.
- `core-pass`와 `full-pass`가 새 줄의 꼴을 확인하게 했다.
- 도우미 `Get-LineOf`, `Get-CargoCommands`를 더했다.

**`tools/README.md`**
- 단계 표, Compiled sources 문단, Selection (core)를 고쳤다.
- 새 항목 Compile-time reads와 정책 결정 34를 더하고, 자체 시험의 Covered 목록을 늘렸다.

## 수용 기준별 근거

1. **`docs\spec\ux.md`만 바뀌면 `hbs_ui`, `hbs_shell`을 고르고 시험을 돌린다.** 시험은 `reads-ux-selects-its-readers`다. 사례 자체의 base에서 `docs/spec/ux.md`만 바꾸고 핵심 gate를 돌려 다음을 확인한다.
   - Selection 줄: `owners of changed files []; crate entries []; readers of changed files [hbs_link (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md)]; unresolved readers []`
   - 시험 명령: `cargo test -j 2 -p hbs_link -p hbs_shell -p hbs_ui`
   - 시험 결과: `test ui_reads_ux ... ok`, `test shell_reads_ux ... ok`
   - 배치는 실제 트리와 같다: hbs_ui는 src와 tests에서, hbs_shell은 tests에서 읽는다.
2. **크레이트 밖 파일을 읽지 않는 크레이트는 고르지 않는다.**
   - `reads-ux-others-not-selected`: clippy·test 명령 셋에 `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_rpc`, `hbs_wire`가 없다. `hbs_wire`는 다른 파일을 읽고, ux.md는 주석과 문자열에서만 말한다.
   - `reads-forms-and-crate-files`: 자기 폴더 파일을 읽는 `hbs_ui`는 주인으로만 잡히고, 다른 크레이트 폴더의 파일을 읽는 `hbs_shell`은 읽는 크레이트로 잡힌다.
3. **찾을 수 없는 경우의 규칙.**
   - `reads-unresolved-selected`: 다섯 꼴이 파일·줄·이유와 함께 나온다. `.rs` 아닌 파일이 바뀌면 `unresolved readers [hbs_link, hbs_rpc]`로 골라 시험을 돌리고, dep-info 검사에서 빠진 것을 줄에 적는다.
   - `reads-unresolved-each-printed`: 그 줄이 정확히 다섯 개다.
   - `reads-unresolved-not-selected-for-rust-changes`, `reads-unresolved-rust-only-commands`: `.rs`만 바뀌면 고르지 않고, Note가 이유를 말한다.
   - `reads-unnamed-in-dep-info`: 원천이 이름 대지 않는 읽기를 dep-info 검사가 막는다.
4. **기존 자체 시험과 이 worktree의 gate.** `[test-gate] PASS (257 passed, 0 failed)`. 핵심 gate PASS(아래 출력).

**새 시험이 잡는 변이(검토용)**
- 읽는 크레이트를 고르지 않으면 `reads-ux-selects-its-readers`가 Selection 줄과 시험 명령에서 실패한다.
- 경로를 대소문자 구별로 비교하면 `hbs_link`가 빠져 같은 시험이 실패한다.
- 자기 폴더 파일을 빼지 않으면 `reads-forms-and-crate-files`에서 `hbs_ui`가 readers로 나와 실패한다.
- `std::`, raw 문자열, `./`와 끝 쉼표, 다른 매크로 인자 안의 호출 가운데 하나라도 놓치면 같은 시험의 `hbs_wire (...)` 목록이 달라진다.
- 주석이나 문자열을 세면 `reads-ux-others-not-selected`가 실패한다.
- 풀 수 없는 읽기의 크레이트를 늘 고르면 `...-rust-only-commands`가, 고르지 않으면 `reads-unresolved-selected`가 실패한다.
- `macro_rules!` 본문 판정이 없으면 그 호출이 풀린 읽기가 되어 풀 수 없는 줄이 4개가 된다.
- dep-info 검사를 빼면 `reads-unnamed-in-dep-info`가 실패한다.
- compiled-sources 줄의 검사 수(8, 7, 0)가 중복 제거와, 자기 파일·작업공간 전체 파일의 제외를 고정한다.

## 설계 결정과 이유

- **무엇을 "컴파일 때 읽는다"로 세는가.** 파일에서 크레이트로 컴파일되어 들어가는 데이터, 곧 `include_str!`/`include_bytes!`다.
  - 모듈(`mod`, `#[path]`, `include!`)은 이미 크레이트 폴더 안의 `.rs`만 허용되므로 주인 규칙이 덮는다.
  - cargo와 clippy가 읽는 설정(루트 `Cargo.toml`, `clippy.toml`. clippy가 dep-info에 넣는다)은 세지 않고 기존 작업공간 전체 파일 Note에 맡긴다. 세면 루트 `clippy.toml` 변경이 gpui 크레이트를 포함한 거의 모든 크레이트를 고르게 된다.
- **찾는 방법.** 고르기는 원천 스캔으로 한다.
  - dep-info로 고르지 않는 이유: dep-info는 그 worktree에서 이미 빌드한 크레이트에만 있고 오래되었을 수 있으며, 핵심 모드는 빌드하기 전에 고른다.
  - 대신 dep-info로 스캔을 검사한다. compiled-sources와 같은 짝이다(원천 스캔 + 컴파일러 사실의 뒷받침).
  - 검사 범위는 핵심 모드에서 고른 크레이트와 그 의존 크레이트, 전체 모드에서 모든 크레이트다.
- **풀 수 없는 읽기의 규칙.** gate를 실패시키지 않는다. 지금 `hbs_wire`에 하나 있고, 크레이트 코드는 범위 밖이다.
  - 그 크레이트는 바뀐 파일 중 `.rs` 아닌 것이 있을 때 고른다.
  - 근거: compiled-sources 검사가 크레이트 폴더 밖 `.rs`의 컴파일을 거부한다. 그러니 그런 크레이트가 읽을 수 있는 바뀐 파일은 `.rs` 아닌 파일이거나 자기 폴더의 파일(그때는 주인)뿐이다.
  - 폴더나 이름으로 범위를 좁히지 않았다. `concat!`의 앞 조각으로 폴더를 짐작하지도 않았다(추측 금지).
- **`macro_rules!` 본문 안의 글자 경로도 풀 수 없음으로 둔다.** rustc는 그 경로를 매크로를 부른 파일에서 푼다(`resolve_path`의 `source_callsite`). 매크로 인자 안의 호출(`keep!(include_str!(".."))`)은 그 파일에서 풀리므로 풀린 읽기다.
- **백슬래시.** `RustScan.cs`의 토큰은 raw 문자열인지를 남기지 않아 이스케이프를 풀 수 없다. 그래서 백슬래시가 있으면 풀 수 없음으로 둔다(넓게 고르는 쪽). 지금 트리의 호출은 모두 `/`를 쓴다.
- **경로 비교는 대소문자 무시(OrdinalIgnoreCase).** Windows는 `docs/Spec/UX.md`로 `docs/spec/ux.md`를 연다. 고르기는 넓어지기만 한다.
- **스캔을 `gate.ps1`에 둔 이유.** `scope.txt`가 `tools/lib/RustScan.cs`를 허용하지 않는다. 공개 토크나이저만 쓴다.
- **성능.** 실제 트리 전체 스캔이 약 0.2초다. `include_` 글자가 없는 파일은 토큰화하지 않는다.
- **Selection 줄의 꼴.** 기존 두 묶음을 그대로 두고 뒤에 두 묶음을 붙였다. 빈 묶음도 기존 `crate entries []`처럼 늘 `[]`로 보인다.

## gate 출력

```
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 183 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 126 include_str!/include_bytes! call(s) in 8 crate(s); 1 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_wire: crates/hbs_wire/tests/support/mod.rs:30: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 660 files outside legacy/ (660 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 14 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_wire]
[gate] Note: unresolved readers [hbs_wire] selected: 3 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 197 file(s) from 9 dep-info file(s); none under legacy/, every .rs file scanned; 77 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_wire])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

자체 시험: `[test-gate] PASS (257 passed, 0 failed)`.

## 계약과 다른 점, 남은 것

- **`hbs_wire`가 자주 골라진다.** 이 꾸러미 뒤로는 바뀐 파일 중 `.rs` 아닌 것이 있는 모든 핵심 gate가 `hbs_wire`를 고른다. 이 꾸러미의 gate도 그랬다.
  - 원인: `crates/hbs_wire/tests/support/mod.rs:30`의 `transcript!` 매크로 안 `include_str!(concat!(...))`.
  - 이 호출을 `hbs_simhost/tests/support/mod.rs`처럼 글자 경로로 바꾸면 사라진다. 크레이트 코드는 범위 밖이라 고치지 않았다.
- **실제 트리에서 확인한 것.**
  - 126개 호출 중 풀 수 없는 것은 위의 하나뿐이다.
  - `hbs_ui`(27개 호출)와 `hbs_shell`(4개 호출)이 `docs/spec/ux.md`와 `docs/spec/zed-reference.md`를 읽는 것을 스캔이 찾는다.
  - 주 체크아웃의 기존 dep-info를 읽기만 해서 보았다. 작업공간 크레이트의 `.rs` 아닌 컴파일 입력은 다음 넷 중 하나였고, 따라서 dep-info 검사가 전체 gate에서 새로 실패할 곳은 보이지 않았다.
    - 스캔이 찾는 글자 경로
    - 자기 폴더의 파일(`hbs_ui` 아이콘)
    - 루트 `Cargo.toml`·`clippy.toml`
    - `hbs_wire`의 풀 수 없는 읽기
  - 다만 N 차선에서는 gpui 크레이트를 빌드하지 않으므로 전체 gate로 확인하지는 못했다(리드 몫).
- **알려진 한계(README에 적음).**
  - 의존 크레이트가 바뀌어도 그것을 쓰는 크레이트는 고르지 않는다. 기존 규칙 그대로다.
  - 다른 크레이트의 매크로가 만드는 읽기는 고르기가 못 본다. 그 크레이트가 컴파일될 때 dep-info 검사가 실패시킨다(`reads-unnamed`).

## 의존성과 lock 변경

없음.

## 리드에게 요청

- `hbs_wire`의 `transcript!` 매크로를 글자 경로 `include_str!`로 바꾸는 작은 후속 꾸러미(hbs_wire 범위)를 검토해 달라. 그러면 문서만 바꾼 꾸러미마다 `hbs_wire`가 골라지는 일이 없어진다.
- 스캔을 `tools/lib/RustScan.cs`로 옮기려면 그 파일을 `protected`로 허용하는 꾸러미가 필요하다. 이번에는 `gate.ps1` 안에 두었다.
- 병합 때 전체 gate(`-Mode full`)를 한 번 돌려, dep-info 검사가 gpui 크레이트까지 통과하는지 확인해 달라.
- 이 보고를 `D:\hbstudio-wt\coord\packages\S1-T3\report.md`에 옮겨 달라. 이번 실행에서는 하네스가 그 파일 쓰기를 막았다.
