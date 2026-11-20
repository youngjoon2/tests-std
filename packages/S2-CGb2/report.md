# S2-CGb2 보고
- rev: 14 | package: S2-CGb2 | status: done (앱 자리 제외. 요청 1)
- branch: pkg/S2-CGb2 | commit: ba964def1655f0a97dd59bb7538d13c30d181ec2 | gate: PASS

## 변경 요약

### S2-CGb2

- **커밋**: `ba964def1655f0a97dd59bb7538d13c30d181ec2`(base `c21bde4`). 이 꾸러미의 행은 이것 하나다. 핵심 gate는 커밋한 것과 같은 바이트의 작업 트리에서 돌았다. 커밋한 뒤 작업 트리는 깨끗하다.

- **한 일.** 계약 27 행 a2의 표면, 문서, fixture, 시험을 넣었다. 목표 가운데 **앱 자리(`AppPlaces`, `app_places`)만 넣지 못했다**(계획과 달라진 곳 1, 요청 1).
  - **파일 종류와 테스트 색인**(`project.rs`)
    - `hbs_files`의 `FileKind`, `Excerpt`, `PatchError`를 넘겨준다.
    - 새 값 타입은 `Tags { Known, Unknown }`, `TestEntry { key, title, tags }`, `FileIndex { NotATest, NotIndexed, Tests, Unreadable(OpenError) }`다.
    - `ProjectSnapshot`에 비공개 필드 둘과 접근자 셋(`kind`, `index`, `unsaved`)을 더했다. 셋 다 동작한다.
    - `new`가 짓는 스냅샷: 테스트 파일은 `NotIndexed`, 나머지는 `NotATest`, `unsaved`는 비었다.
    - 색인을 짓고 `unsaved`를 따르는 본문은 S2-G3b가 쓴다. 그 규칙은 문서 27.16에 있다.
  - **줄 옮기기**(`documents.rs`, `errors.rs`)
    - `Documents::move_lines(id, base, lines: Range<u32>, by: i32, cx)`. 키트의 `LineMove`가 주는 수를 그대로 받는다.
    - stub이다. 새 갈래 `EditFailure::NotInThisStage`로 답한다. 규칙은 27.17이다.
  - **줄 길이의 한도**(GD-21, 결정 20절)
    - 상수 `LINE_MAX_BYTES = 64 KiB`와 `OpenError::LineTooLong { line, bytes, limit }`. 검사의 본문은 S2-G3b가 쓴다(27.18).
    - ADR 0029 초안(상태: 제안)을 썼고, `quality-rules.md` ER-6의 문장과 `ux.md` 4.7절의 두 항목을 고쳤다.
  - **다시 읽기를 버퍼가 거절할 때**: `OpenError::Buffer(EditError)`를 더했다. `ReloadFailed`가 이것을 싣는다. 지금의 `panic!`은 S2-G3b가 이 답으로 바꾼다(27.19).
  - **설정 쓰기**(`settings.rs`)
    - `Settings::set`과 `reset`은 stub이다(`SettingsError::NotInThisStage`).
    - 새 타입: `SettingsError { FileNotUsable, NotRead, Invalid(SettingFault), WrongKind, NotInThisStage }`, `WriteRefusal::Patch(PatchError)`.
    - 쓰기의 규칙은 27.20이다: 곧바로 거절하는 차례, 받은 호출의 스냅샷, 한 줄로 서는 차례, 디스크와의 비교, 범위 패치, 임시 파일과 바꾸기, `stored`.
  - **깨진 설정 파일의 발췌**(동작한다)
    - `BrokenFile::from_bytes`와 `excerpt() -> Option<&Excerpt>`. 계약 23의 `hbs_files::excerpt`다.
    - 같음은 발췌의 줄과 칸을 견준다(결정 11절).
    - 설정 읽기가 깨진 파일과 UTF-8이 아닌 파일을 `from_bytes`로 짓는다.
  - **UI 상태의 둘째 원인**(ER-4, 동작한다)
    - `UiStateStore::kept_aside_failure()`, `write_failure()`, 그리고 `UiStateWriteFailure { step, failure, leftover }`.
    - 답의 값과 사건은 그대로다(27.22).
  - **fixture**: 새 파일 `src/fixtures/settings_write.rs`.
    - `set_cases()`: 쓰기 열아홉. `hbs_files.md` 21절의 규칙에서 손으로 썼다. CRLF, BOM, 끝 줄바꿈 없음, 섞인 줄바꿈, 탈출, 한글과 빈칸이 든 경로, 주석, 모르는 키, 잘못된 값의 사례가 있다.
    - `broken_cases()`: 깨진 두 글의 줄, 칸, 발췌.
  - **문서**: `hbs_workspace.md`에 새 절 "계약 27 행 a2 추가"(27.14~27.26)를 더했다. 브리프의 "함께 닫는 것" 1~6이 모두 들었다. 앞 절의 문장도 맞췄고, 고친 곳의 목록은 새 절의 머리에 있다.
    - 1: 탐색과 설정 창이 읽는 이름.
    - 2: `ReloadFailed`의 갈래.
    - 3: UI 상태의 둘째 원인.
    - 4: `BrokenFile`의 같음.
    - 5: 설정 fixture와 `tests/hbs_workspace.rs`의 머리 주석.
    - 6: 222행(3.12절 3번)과 273행(6절의 표)의 측정 문장.
  - **시험**
    - `surface/contract27a2/`(`documents`, `index`, `settings`, `ui_state`)와 `fixture/contract27a2.rs`.
    - S2-G3b의 폴더 `index`, `settings_write`, `lines`를 `tests/hbs_workspace.rs`에 미리 걸었다. 지금은 단계 표지와 지금의 동작을 보는 시험이 폴더마다 하나다(결정 9절).
  - **매니페스트**: `hbs_workspace`의 일반 의존에 `hbs_script`를 더했다.

- **계획과 달라진 곳과 이유.** 전체 목록은 문서 27.26의 "계획의 글자와 다른 곳" 1~11이다.
  1. **앱 자리를 넣지 않았다(막힘).**
     - 계획 4.2절은 `app_places`를 "`hbs_files`의 함수 하나를 넘겨주는 것"(B-3 c, OD-43 (a))으로 적었다.
     - 그런데 main의 `hbs_files`에는 아는 폴더(로밍, 로컬)나 제품 팩 자리를 주는 함수가 없고, `windows` 의존도 없다.
     - N 차선은 OD-62 (a)로 사용자 팩 자리를 2단계에 읽지 않기로 했고, 그 함수를 계약 23에 넣지 않았다(S2-C 계획 8절의 N-4, 10절의 OD-62).
     - 이 크레이트가 직접 부르면 OD-43 (b)가 되고 `windows`가 든다. 브리프가 막는 것이다. `hbs_files`는 범위 밖이다.
     - 그래서 그 표면과 시험 모듈 `places`를 짓지 않았다.
  2. **`kind`와 `index`는 `Option`을 돌려준다.** 없는 항목 번호에 값을 지어내지 않는다.
  3. **`BrokenFile::excerpt`는 `Option<&Excerpt>`를 돌려준다.**
     - 계획의 스케치는 `(u32, u32, &str)`였다. 자른 표지(`cut_head`, `cut_tail`)를 잃지 않으려고 바꿨다.
     - `BrokenFile::new`는 그대로다. 조립의 시험(`crates/hbstudio/tests/surface/status.rs`)이 그것을 부른다.
  4. **UI 상태의 둘째 원인은 저장소의 접근자로 준다.**
     - `UiStateLoad`나 `UiStateSaveFailure`에 칸이나 갈래를 더하면 두 곳이 깨진다:
       - 조립의 `ui_state_load_text`와 `ui_state_save_failed_text`. 그 값을 빠짐없이 짜 맞추고, 범위 밖이라 고칠 수 없다.
       - 사건의 목록을 그대로 견주는 S2-G3의 시험.
     - 본문까지 썼다. stub이 `None`을 돌려주면 "둘째 원인 없음"과 가를 수 없어 거짓이 된다.
  5. **다시 읽기의 버퍼 거절은 `OpenError::Buffer`에 담았다.** `DocumentEvent`에 갈래를 더하면 원문 뷰의 빠짐없는 `match`(`crates/hbs_view_source/src/view.rs`)가 깨진다.
  6. **`SettingsError::NotRead`와 `EditFailure::NotInThisStage`를 더했다.** 앞의 것은 첫 읽기 전의 `set`이 `FileNotUsable`이 아님을 가른다. 뒤의 것은 `move_lines`의 stub이다(G-1).
  7. **시험 모듈의 이름은 `lines`다.** 줄 옮기기와 줄 길이의 한도가 함께 든다. 계획 10.2절의 S2-G3b 범위에는 이 폴더가 없다(요청 6).
  8. **행 a와 S2-G3의 본문 두 곳을 고쳤다.**
     - 설정 읽기가 이제 발췌를 싣는다.
     - UI 상태 저장소가 둘째 원인을 쥔다.
     - 사건과 답의 값은 그대로이고, 기존 시험은 고치지 않은 채 모두 통과한다.
  9. **`set_cases()`에는 `hbs_files.md` 21절이 정한 규칙의 사례만 넣었다**(요청 2).
  10. **`ux.md` 4.7절의 낱말 목록은 남겼다.**
      - 처음 gate는 `hbs_view_explorer`의 시험 `the_strings_from_ux_3_and_4_7_are_written_there`에서 실패했다. 이 시험이 4.7절의 "파일을 읽지 못함, UTF-8이 아님, 한도를 넘음."을 글자 그대로 찾는다. 그래서 그 목록이 보이는 낱말의 원천이다.
      - 그 문장을 그대로 두고 "2단계에 넷째가 더해졌다(… 보이는 낱말은 아직 정하지 않았다)"를 덧붙였다. 새 낱말은 짓지 않았다(요청 5).

- **주도 세션에 넘길 요청**: 아래 "리드에게 요청"에 있다.

## 수용 기준별 근거

1. **골격이 `fixtures`가 있을 때와 없을 때 모두 컴파일되고, real인 함수와 fixture마다 시험이 있다.**
   - 컴파일은 핵심 gate의 clippy 두 번(기능 없는 non-test 대상, 모든 대상)이 확인했다.
   - real인 것과 그 시험:
     - `surface/contract27a2/index.rs`: `hbs_files.md` 24절의 이름 모두, 폴더, 링크, 폴더 안의 파일, 없는 번호, `snapshot_small`.
     - `documents.rs`: `LINE_MAX_BYTES`의 사본 시험과 근거 시험(ER-6, `ux.md` 4.7절, ADR 0029), 두 열기 오류, `move_lines`의 시그니처.
     - `settings.rs`:
       - `set`, `reset`의 시그니처.
       - `from_bytes`와 `excerpt`: BOM, CRLF, 한글이 든 칸, 범위 없음, BOM 안의 자리.
       - 자리로 견주는 같음.
       - 깨진 두 글의 실제 읽기.
     - `ui_state.rs`: 남이 잡은 너무 큰 파일, 지운 로컬 폴더에 하는 쓰기와 그 뒤의 성공. 구독자가 답을 처리하는 동안 읽는다.
   - `fixture/contract27a2.rs`:
     - 쓴 뒤의 바이트가 패치 규칙의 작은 모형이 주는 것과 같다. 모형은 `hbs_files`의 패치 함수를 부르지 않는다.
     - 쓴 뒤의 값과 다른 키의 바이트를 본다.
     - 규칙마다 사례가 있다. 줄바꿈, BOM, 끝 줄바꿈이 그대로다.
     - 깨진 사례가 `settings_cases()`의 글이다.
     - 해석기의 범위에서 `hbs_files::excerpt`가 같은 값을 준다. 닫히지 않은 글의 자리는 1줄 19칸이다.
   - `set_cases()`의 바이트는 손으로 썼다. CRLF와 끝 줄바꿈 없음이 set과 reset 모두에 있다.
2. **`hbs_workspace.md`가 행 a2를 적는다.**
   - 표면은 27.15, 보장과 의무와 가정하면 안 되는 것은 27.23, 사례 목록은 27.24다. 출처는 새 절의 머리와 절마다 있다.
   - "함께 닫는 것"의 자리:
     - 1: 27.15, 27.16, 27.20, 27.21
     - 2: 27.19
     - 3: 27.22
     - 4: 27.21
     - 5: 두 머리 주석
3. **S2-G3b가 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다.**
   - 의존, fixture, 시험 모듈 셋이 있다. 문서는 단계 문장과 읽기만 고친다(S2-C 결정 17절).
   - 예외 셋:
     - 앱 자리(요청 1).
     - 정하지 않은 패치 규칙의 사례(요청 2).
     - S2-G3b의 범위에 `tests/lines/**`가 있어야 한다(요청 6).
4. **기존 시험이 통과한다.**
   - 행 a와 S2-G3의 시험은 고치지 않았고 모두 통과한다. `hbs_workspace`의 통합 시험은 185개다.
   - gate가 고른 `hbs_view_explorer`, `hbs_view_settings`, `hbs_view_source`, `hbstudio`, `hbs_shell`, `hbs_ui`도 통과한다.
5. **핵심 gate**: PASS(아래).

## 설계 결정과 이유

- **색인은 스냅샷의 값이다.** 항목마다의 `FileIndex`와 저장 안 된 항목이 `Arc<[..]>`로 든다. 그래서 탐색 문서 49.6의 5대로 같은 세대의 새 스냅샷이 된다.
- **색인을 다 지은 뒤에 스냅샷을 놓는다**(27.16의 6).
  - S2-G3의 시험 `a_rescan_shows_the_previous_snapshot_while_it_runs`가 `previous`를 `Arc::ptr_eq`로 그 훑기의 스냅샷과 견준다. 훑기 뒤에 색인만 바뀐 스냅샷을 또 놓으면 이 시험이 깨진다.
  - `Saved` 뒤에는 그 항목을 `NotIndexed`로 먼저 놓는다. 다시 읽기 전의 색인을 지금 것으로 보이지 않으려는 것이다.
- **태그를 모르는 경우**는 B-1의 대안을 글자대로 따랐다: 테스트 아래에 `Broken`이나 `Uninterpreted` 줄이 있으면 `Unknown`이다. 해석기의 나무는 머리 낱말을 싣지 않는다.
- **줄 길이는 UTF-8을 본 뒤에 본다.** 줄은 UTF-8인 글에서 정해지기 때문이다. 크기를 먼저 보는 1단계의 규칙은 그대로다.
- **`move_lines`가 만든 걸음에는 뒤의 `WithPrevious` 편집이 합치지 않는다.** 다시 읽기와 같은 이유다.
- **ADR 0029**에는 결정 파일에 있는 이유만 적었다. 64라는 값과 고르지 않은 안은 "기록에 없다"고 적었다.
- **가져온 코드**: 없다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-CGb2\scope.txt base=c21bde48707f8899688d04d2097ad4126e114d63; 27 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 27 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 282 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 356 include_str!/include_bytes! call(s) in 16 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1101 files outside legacy/ (1099 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 177 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_workspace]; crate entries [hbs_view_explorer, hbs_view_settings, hbs_view_source, hbstudio]; readers of changed files [hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/adr/0029-line-length-limit.md, docs/architecture/quality-rules.md, docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 850 file(s) from 35 dep-info file(s); none under legacy/, every .rs file scanned; 214 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 31 passed; 0 failed; ...
test result: ok. 128 passed; 0 failed; ...
test result: ok. 120 passed; 0 failed; ...
test result: ok. 240 passed; 0 failed; ...
test result: ok. 22 passed; 0 failed; ...
test result: ok. 33 passed; 0 failed; ...
test result: ok. 34 passed; 0 failed; ...
test result: ok. 41 passed; 0 failed; ...
test result: ok. 2 passed; 0 failed; ... finished in 84.10s
test result: ok. 9 passed; 0 failed; ...
test result: ok. 185 passed; 0 failed; ...
test result: ok. 40 passed; 0 failed; ...
test result: ok. 4 passed; 0 failed; ...
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

0개 통과의 test result 줄(doc-test와 빈 대상)은 줄였다. `NotInThisStage` 177회는 작업 트리 전체의 수다. 원문 전체는 `D:\hbstudio-wt\g1\target\s2-cgb2-gate.txt`에 있다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점**: 위 "계획과 달라진 곳"과 문서 27.26이다.
- **읽기 1~11**(문서 27.26)은 주도 세션이 받아들이거나 고친다. 화면에 닿는 것은 넷이다:
  - 태그를 모름의 판정.
  - 타입이 없는 `test` 줄은 색인에 없다.
  - 편집기가 열지 못하는 테스트 파일은 탐색에서도 읽지 못한 파일이다.
  - `Saved` 뒤 잠깐 `NotIndexed`가 보인다.
- **남은 것**
  - 앱 자리(요청 1).
  - 시험하지 않은 것: 다시 읽기의 버퍼 거절과 `leftover: Some`(27.19의 4, 27.22의 5).
  - 설정 쓰기의 둘째 원인(요청 4).
  - 정하지 않은 패치 규칙(요청 2).
  - 앱 폴더를 누가 만드나(요청 3).

## 의존성과 lock 변경

- `crates/hbs_workspace/Cargo.toml`에 `hbs_script.workspace = true`를 더했다(계획 9절의 행 a2 줄). 새 외부 크레이트는 없고 `windows`도 더하지 않았다.
- `Cargo.lock`은 `hbs_workspace` 항목의 `dependencies`에 `"hbs_script"` 한 줄만 바뀌었다. `cargo update`는 쓰지 않았다.

## 리드에게 요청

1. **앱 자리**(B-3 c, OD-43). 둘 가운데 하나를 정해 달라.
   - (a) N 차선의 계약 23을 바꾼다: `hbs_files`에 로밍과 로컬의 `hbstudio\` 폴더(아는 폴더 호출)와 제품 팩 자리를 주는 함수를 두고, 매니페스트에 `windows`의 아는 폴더 기능을 더한다.
   - (b) OD-43 (b)로 바꾼다.
   - 정해지면 G 차선의 작은 계약 행이 `AppPlaces`, `app_places`, 시험 모듈 `places`를 더한다.
   - 그 전에는 S2-G7의 진짜 `main`(`hbstudio.md` 49.3의 5)이 앱 폴더를 얻을 길이 없다.
2. **`hbs_files.md` 21절이 정하지 않은 패치 규칙.** S2-N8 앞에 정해야 한다.
   - 빈 문서(없는 설정 파일)에 키를 넣을 때의 바이트.
   - 줄바꿈 없이 끝나는 마지막 줄 뒤에 넣을 때 쓸 줄바꿈.
   - 줄바꿈 없는 마지막 줄을 지울 때 함께 지울 줄바꿈.
   - 뿌리 표 뒤에 주석, 빈 줄, 표 머리가 올 때 "몸의 마지막 줄"이 어디인지.
   - 정해지면 `set_cases()`에 사례를 더하는 계약 행이 필요하다.
3. **앱 폴더(`hbstudio\`)를 누가 만드나.** 계획과 계약에 없다. 만드는 쪽이 없으면 처음 실행의 설정 쓰기와 UI 상태 저장이 `Io`로 실패한다.
4. **설정 쓰기의 둘째 원인**(ER-4). `WriteRefusal::Io(IoFailure)`에는 실패한 걸음과 남은 임시 파일이 없다.
   - 설정 창의 `refusal_text`가 이 갈래를 짜 맞추므로, 칸을 더하면 그 크레이트가 바뀐다.
   - `Settings`의 접근자로 둘지(계약 행이 필요하다), S2-G6 때 함께 넓힐지 정해 달라.
5. **새 갈래의 글.** `OpenError::LineTooLong`과 `Buffer`의 글이 없다.
   - 조립: `hbstudio.md`의 `open_error_text`, `reload_failed_text`.
   - 탐색: `hbs_view_explorer.md`의 `open_error_note`.
   - 글이 생길 때까지는 FB-2의 꼴로 보인다. `ux.md`에 줄 길이의 원인 낱말을 둘지도 정해 달라.
6. **S2-G3b의 범위**에 `crates/hbs_workspace/tests/lines/**`를 넣어 달라. `tests/places/**`는 요청 1이 정해진 뒤의 일이다.
7. **ADR 0029**: `docs/adr/README.md`의 색인 줄과 상태(제안 → 승인)는 병합 때 맡아 달라. README는 이 꾸러미의 범위 밖이다.
8. **B-3 b**(행 b의 일): `settings.toml`처럼 이름 무늬가 없는 TOML 파일에는 `FileKind`의 갈래가 없어 `Other`가 된다.
9. **판정**: 문서 27.26의 "계획의 글자와 다른 곳" 1~11과 "읽기" 1~11을 판정해 달라.
