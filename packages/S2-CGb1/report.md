# S2-CGb1 보고
- rev: 14 | package: S2-CGb1 | status: done
- branch: pkg/S2-CGb1 | commit: 30c44fa5d4431dd83d991e0491e72b0e452e9f08 | gate: PASS

## 변경 요약

### 행 a

- **커밋**: `30c44fa5d4431dd83d991e0491e72b0e452e9f08`(base `27ca717`). 이 꾸러미의 행은 이것 하나다.

- **한 일.** 계획 4.2절이 행 a에 준 `hbs_workspace` 1부의 표면을 넣었다. 설명 문서, 컴파일되는 골격, fixture, 시험, 탐침이 함께 들어갔다.
  - **문서의 추가**
    - 새 값 타입: `DiskVersion`, `SaveMode`, `Leftover`, `CreateRequest`, `CreateError`, `CreateFailure`, `ReloadError`.
    - 넓힌 `SaveError`: `ChangedOnDisk { disk }`, `Io { .., leftover }`, `NotInThisStage`.
    - `ChangeCause::Reload`와 새 사건 `Created`, `CreateFailed`, `Reloaded`, `ReloadFailed`.
    - `Documents::create`, `save_with`, `reload`는 stub이다. `writes_running`은 동작한다.
    - 기존 `save`가 이제 `ChangedOnDisk`에 판(파일 전체의 다이제스트)을 싣고, 지우지 못한 임시 파일을 `leftover`로 알린다(`disk.rs`).
  - **프로젝트**
    - 값 타입: `ScanLimits::PRODUCT`, `EntryKind`, `EntryIssue`, `ProjectEntry`, `ScanState`, `FileListItem`, `SnapshotError`, `ProjectState`, `ProjectError`, `ProjectEvent`, `TestKey`.
    - `ProjectSnapshot`는 필드가 비공개다. `new`는 동작한다: 계약의 차례를 검사하고 파일 목록을 한 번 짓는다.
    - `Project`의 `open_folder`와 `rescan`은 stub이다.
  - **작업공간 상태와 공유 선택**: `WorkspaceContext`(사건 `ContextEvent` 포함)와 `Navigator`는 본문까지 썼다.
  - **앱 폴더와 설정 읽기**
    - 값 타입과 표: `AppFolders`, `FolderError`, `SETTING_KEYS`와 상수, `ThemeModeSetting`, `THEME_MODE_WORDS`, `THEME_MODE_DEFAULT`, 설정 값과 상태의 타입, `BrokenFile`, `SettingsSnapshot`.
    - `Settings::new`는 동작하고 `reload`는 stub이다.
  - **UI 상태**
    - 상수, `UiState`, `SessionState`, `UiStateFault`, `UiStateLoad`, `UiStateEvent`.
    - 글의 두 함수 `ui_state_to_text`, `ui_state_from_text`는 동작한다(`deny_unknown_fields`).
    - `UiStateStore`의 `load`와 `save`는 stub이다.
  - **fixture**
    - `project.rs`: `PROJECT_FILES`, `PROJECT_EMPTY_FOLDERS`, `PROJECT_ROOT`, `snapshot_small()`.
    - `settings.rs`: 설정 글 일곱, `SettingsCase`, `settings_cases()`, `snapshot_not_read()`.
  - **시험**
    - `surface/contract27/`: 동작하는 것마다의 시험, 사본 시험과 근거 시험, 탐침.
    - `fixture/contract27.rs`: fixture의 성질.
    - S2-G3의 시험 폴더 다섯(`documents2`, `project`, `settings`, `ui_state`, `navigate`)을 `tests/hbs_workspace.rs`에 미리 걸었다. S2-G3은 그 파일을 고칠 수 없다. 단계 표지를 보는 시험은 이 폴더들에만 있다(결정 9절).
    - `support`에 `Scratch::root`, `Recorder<E>`, `write_project`, `app_folders`를 더했고, 그 시험은 `support/checks.rs`에 있다.
    - UI 상태의 시험 글은 `version` 멤버를 담으므로 모두 자료 파일이다(`tests/surface/contract27/ui_state/*.json`, `*.jsonl`, 결정 8절). 정책은 고치지 않았다.
  - **문서**: `docs/interfaces/hbs_workspace.md`에 새 절 "계약 27 행 a 추가"(27.1~27.13)를 더했다. 1~10절에서는 넓힌 표면에 맞춰 머리, 2절, 3.7, 3.11, 4, 6, 8.1, 9절의 문장을 고쳤다.

- **바뀐 기존 시험(G-13).** `documents/save.rs`의 두 곳만 고쳤다.
  - `io_step`의 패턴에 `leftover: None`을 더했다. 이제 실패한 저장 시험 둘이 임시 파일이 남지 않았다는 것까지 본다.
  - `ChangedOnDisk`를 견주는 다섯 자리에 손으로 지은 판 `DiskVersion::of(디스크의 바이트)`를 넣었다.
  - 그 밖의 기존 시험은 고치지 않았고 모두 통과한다. `ChangeCause`를 모든 갈래로 짜 맞추는 기존 시험은 없었다.

- **확인할 것의 답**(문서 27.12).
  - **2: 그렇다.** 배경 실행기에 준 폴더 걷기(`read_dir`)가 `run_until_parked`에서 돌고, 그 결과가 전경에 놓인다.
  - **5: 아니다.** 계획의 대안대로, `leftover: Some`은 시험하지 않았다고 문서 27.3의 5에 적었다.
    - 서비스는 임시 파일을 만들고 지우는 일을 배경 닫힘 하나 안에서 끝낸다. 그 사이에 끼어들 길은 시험 스레드와의 경주이거나 Win32 접근 제어 항목뿐이다.
  - **6: `std`만으로는 아니다.**
    - `symlink_dir`는 관리자 권한이나 개발자 모드가 있어야 하고, 없으면 OS 오류 1314다.
    - 접합점을 만드는 `std::os::windows::fs::junction_point`는 rustc 1.98.1에서 불안정 기능이다(E0658로 확인).
    - 이 PC의 시험은 관리자 권한(High 무결성)으로 돌아서, 탐침이 링크를 만든 갈래를 지났다. 탐침은 두 결과를 모두 단언한다.
    - 계획의 대안: `hbs_testkit`의 접합점 도우미를 청한다(요청 2). 그것이 올 때까지 S2-G3은 링크 규칙을 크레이트 안의 함수로 시험하고 한계를 적는다.
  - **9: 그렇다.** 맨 위와 `session` 안에서 두 번 쓴 멤버, 두 번 쓴 `version`, 모르는 멤버가 모두 `Malformed`로 거절되고, 보고한 줄이 그 멤버의 줄이다.
  - **10: 그렇다.** 뿌리 키의 값과 범위가 나오고(BOM과 CRLF를 센다), 표 아래 키는 뿌리에 없고, 겹친 키와 구문 오류는 거절된다.

- **계획과 달라진 곳과 이유**(전체 목록은 문서 27.13 "계획의 글자와 다른 곳"의 1~13).
  1. **`hbs_schema`를 행 a의 의존으로 앞당겼다.** 계획 9절은 이것을 행 b에 두었다.
     - 1단계 `parse_toml`의 트리와 `digest`의 값이 `hbs_schema`의 타입이다. 이것이 없으면 S2-G3은 설정의 `TreeKind`를 짜 맞추려고 매니페스트를 고쳐야 한다(수용 기준 4). `DiskVersion`도 `Digest`를 쥔다.
     - 계층 정책이 이미 허용하고, lock은 `hbs_workspace` 항목만 바뀌었다.
     - brief의 "행 a의 의존만 더한다"와 수용 기준 4가 서로 맞지 않아서, 가장 작게 바꾸는 쪽을 골랐다.
  2. **`DocumentEvent::Reloaded { id }`를 더했다.** 다시 읽은 바이트가 지금 글과 같으면 `Changed`가 나오지 않는다. 그러면 다시 읽기가 끝났다는 것도, `dirty`가 바뀌었다는 것도 알릴 사건이 없다. 이 사건으로 요청마다 답이 꼭 하나가 된다.
  3. **`ContextEvent`, `WorkspaceContext::new`, `Navigator::new`를 더했다.** 엔티티는 사건으로만 알리는데(OD-15), 계획의 표면에는 문맥이 바뀌었다는 사건이 없었다. 계획 4.3의 19가 그 사건을 필요로 한다.
  4. **UI 상태의 꼴을 정했다.**
     - `UiStateFault`는 `TooLarge`, `Version { found }`, `Malformed { line, column }`이다(계획은 이름만 적었다).
     - 유니코드가 아닌 경로를 위해 `UiStateTextError`와 `UiStateSaveFailure`를 두었다. 그래서 계획의 `SaveFailed(IoFailure)`는 `SaveFailed(UiStateSaveFailure)`가 되었다. 경로를 JSON 글로 쓸 수 없는 것은 시스템이 말한 IO 실패가 아니기 때문이다.
     - `ui_state_to_text`와 `ui_state_from_text`를 공개 함수로 두었다. 확인할 것 9의 탐침이 제품의 읽기를 직접 보게 하려고.
  5. **본문까지 쓴 것**: `WorkspaceContext`, `Navigator`, `writes_running`, `Settings::new`, UI 상태의 글, `save`의 판과 `leftover`. 오류 갈래가 없는 stub은 값으로 보일 수 없고(G-1), 넓힌 오류의 칸은 거짓 값으로 채울 수 없기 때문이다.
  6. **그 밖에 더한 것**
     - 표면: `SnapshotError::Path`, `SaveError::NotInThisStage`, `THEME_MODE_WORDS`, `THEME_MODE_DEFAULT`, `SettingKey::index`, `SettingKey::is_path`, `BrokenFile::new`, `DiskVersion::of`/`missing`/`is_missing`.
     - fixture: `PROJECT_EMPTY_FOLDERS`, `PROJECT_ROOT`, `SettingsCase`, `snapshot_not_read()`, 설정 글 `wrong_types`.
  7. **`BrokenFile`의 같음은 언제나 참이다.** 계획 4.5가 해석기의 글과, 행 a에서의 위치를 비교 밖에 두었다.

- **주도 세션에 넘길 요청**: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **골격은 `fixtures` 기능이 있을 때와 없을 때 모두 컴파일되고, real인 함수와 상수마다 시험이, fixture마다 성질의 시험이 있다.**
   - 핵심 gate의 clippy 두 번(기능 없는 non-test 대상, 모든 대상)이 통과했다.
   - `surface/contract27/documents.rs`: `DiskVersion`, 호출의 시그니처, `writes_running`.
   - `surface/contract27/project.rs`: `ScanLimits::PRODUCT`, `ProjectSnapshot::new`가 받는 경우와 `Path`/`Depth`/`Order`로 거절하는 경우, 파일 목록, 유니코드가 아닌 이름, 새 `Project`.
   - `surface/contract27/context.rs`: `set`, `new_tag`, `select`, `go_to`.
   - `surface/contract27/settings.rs`
     - `SETTING_KEYS`의 사본 시험.
     - `include_str!`로 읽은 `quality-rules.md` 2장 표의 근거 시험: 행 1~9, 행 1은 없앰, 설정 이름, 값의 종류, 기본값 16, 15, `system`.
     - 글꼴 범위와 기본값은 `hbs_ui.md`를, `settings.toml`은 `ux.md` 11절을 근거로 본다.
     - `BrokenFile`, `Settings::new`.
   - `surface/contract27/ui_state.rs`: 상수, 손으로 쓴 글과의 일치와 왕복, 판, 모양, 상한, 크기, 유니코드가 아닌 경로.
   - `fixture/contract27.rs`의 여섯 시험: 프로젝트의 성질, `snapshot_small`이 나열 규칙의 작은 모형과 같음, 설정 글의 성질, 각 스냅샷이 1단계 TOML 트리 위에서 27.7 규칙의 작은 모형과 같음, 모든 잘못의 까닭이 나옴, `snapshot_not_read`.
   - 시험하지 않은 것은 `ProjectSnapshot::new`의 `TooMany`(2³² 항목) 하나이고, 문서 27.4의 10에 적었다.
2. **확인할 것 2, 5, 6, 9, 10.** 2, 6, 9, 10은 `surface/contract27/probes.rs`의 탐침 네 개로 답했다. 5의 근거와 다섯 답 모두가 문서 27.12와 이 보고서에 있다.
3. **`hbs_workspace.md`.**
   - 27.2: 표면.
   - 27.3~27.8: 동작.
   - 27.9: 보장, 호출자의 의무, 가정하면 안 되는 것(계획 4.4의 줄 모두와, 이 계약이 더한 줄).
   - 27.10: 행 a의 사례 목록(프로젝트 훑기, 문서, 설정 읽기, UI 상태, 이동).
   - 근거: 머리의 근거 줄과 절마다 단 OD와 계획 절.
4. **S2-G3이 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다.**
   - 필요한 의존(`hbs_files`, `hbs_schema`, `serde`, `serde_json`)이 모두 있다.
   - 시험 모듈 다섯이 걸려 있다.
   - 하네스에 `Recorder`, `write_project`, `app_folders`, `Scratch::root`가 있다.
   - 사례 목록과 규칙이 문서에 있다.
   - 단계 표지를 보는 시험은 S2-G3의 폴더에만 있다.
   - 예외 하나: 실제 링크로 하는 시험은 도우미(요청 2)가 없으면 한계로 남는다.
5. **계약 45의 기존 시험.** G-13이 적은 곳만 고쳤고, 모두 통과한다.
6. **핵심 gate**: PASS(아래).

## 설계 결정과 이유

- **뒤의 행이 넓힐 수 있게.** `ProjectSnapshot`와 `BrokenFile`은 비공개 필드와 접근자를 갖는다. `WriteRefusal`, `FolderError`, `SnapshotError`와 오류 열거들은 `#[non_exhaustive]`다(G-14).
- **차례의 견줌은 한 함수다.** `ProjectSnapshot::new`와 S2-G3의 훑기가 같은 `sibling_order`를 쓴다.
  - 이름은 스칼라마다 `char::to_lowercase`로 바꿔 견준다.
  - 그것이 같으면 `OsStr::as_encoded_bytes`로 견준다.
  - 유니코드가 아닌 이름은 U+FFFD를 넣어 읽은 글로 견준다.
- **`ProjectSnapshot::new`는 한 번 훑는다.** 차례 검사와 파일 목록 짓기를 같은 걸음에서 한다. 들어간 폴더의 스택과, 깊이마다 마지막 형제를 쥔다.
- **설정 fixture의 스냅샷 시점.** 기대 스냅샷은 읽기 뒤 첫 `Changed`의 것이다(경로 물음 전). 그래서 `paths`가 디스크에 기대지 않는다.
- **UI 상태의 읽기.**
  - 셸의 배치 글처럼 두 걸음이다: 판만 먼저, 그다음 전체.
  - 빠진 `Option` 멤버는 `deserialize_with`로 거절한다.
  - 상한과 "한 폴더는 한 번"은 `deserialize_with` 안에서 거절해서, 거절에 `serde_json`의 자리가 붙는다.
- **탐침 6은 두 결과를 모두 단언한다.** 권한에 따라 갈리는 사실을 어느 기계에서나 맞게 확인하고, 어느 갈래였는지 찍는다.
- 가져온 코드는 없다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\S2-CGb1\scope.txt base=27ca717eeb91ba5662563d1a4e6623537c0419b6; 52 changed path(s)
[gate] policy from D:\hbstudio-wt\g2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 52 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 214 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 170 include_str!/include_bytes! call(s) in 10 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 755 files outside legacy/ (755 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 55 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_workspace]; crate entries []; readers of changed files []; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 121 file(s) from 7 dep-info file(s); none under legacy/, every .rs file scanned; 3 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 108 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 gate는 커밋 바로 전의 작업 트리에서 돌았다. 그 트리는 커밋한 것과 같은 바이트다.

## 계약과 다른 점, 남은 것

- **계약과 다른 점**은 위 "계획과 달라진 곳"과 문서 27.13에 있다.
- **읽기 열 가지**(문서 27.13 "읽기" 1~10). 주도 세션이 받아들이거나 고친다.
  1. 판은 파일 바이트 전체의 다이제스트다. 다른 프로그램이 아주 큰 파일로 바꾸면 그만큼 읽는다. 그 크기의 한도는 계획에 없다.
  2. "파일 없음"을 본 판으로 덮어쓰면, 파일이 아직 없을 때만 쓴다.
  3. 다시 읽은 바이트가 지금 글과 같으면 이력 걸음과 `Changed`가 없고 `Reloaded`만 나온다.
  4. 폴더 이름은 글자 그대로 견준다: `Target`이라는 폴더는 나열한다.
  5. 이름 대리가 아닌 재해석 지점(클라우드 파일 같은 것)은 링크가 아니다.
  6. 깊이가 `limits.depth`인 폴더가 `TooDeep`이다. 그래서 항목의 깊이는 한도를 넘지 않는다.
  7. 설정의 `Invalid`의 `raw`는 따옴표를 포함한 값의 글이다. 빈 글의 경로는 `NotAbsolutePath`다.
  8. 값이 `Unset`이거나 `Invalid`인 경로 키는 물음 없이 바로 `Empty`나 `SettingError`다.
  9. `ui-state.rejected-<n>.json`의 `n`은 그 이름의 파일이 없는 가장 작은 양의 정수다. `load`의 답이 오기 전의 `save`는 그 답을 기다린다.
  10. `active`가 `open`에 드는지는 보지 않는다.
- **남은 것**
  - `leftover: Some`의 시험: 수단이 없다(확인할 것 5).
  - 실제 링크로 "따라가지 않음"을 보는 시험: 요청 2에 달렸다.
  - `ProjectSnapshot::new`의 `TooMany`: 그만한 항목을 메모리에 지을 수 없다.
- `Project`, `Settings`, `UiStateStore`가 쥔 `_documents`, `_limits`, `_folders`는 S2-G3이 쓰기 전까지 읽히지 않는다. 그래서 밑줄 이름이다.

## 의존성과 lock 변경

- `crates/hbs_workspace/Cargo.toml`의 일반 의존에 넷을 더했다: `hbs_files`, `hbs_schema`, `serde = { workspace = true, features = ["derive"] }`, `serde_json`. 모두 작업공간의 판이다.
- 새 외부 크레이트는 없다. `serde`와 `serde_json`은 이미 lock에 있던 판이다.
- `Cargo.lock`은 `hbs_workspace` 항목의 `dependencies`에 이 네 줄만 더해졌다. `cargo update`는 쓰지 않았고, 빌드가 lock을 맞췄다.

## 리드에게 요청

1. **`hbs_schema`를 행 a로 앞당긴 것**(계획 9절과 다름)을 받아들일지 정해 달라. 받아들이면 행 b의 매니페스트 줄에서 `hbs_schema`를 빼면 된다.
2. **링크의 시험 수단**(확인할 것 6). `hbs_testkit`에 권한 없이 접합점을 만드는 도우미를 둘지 정해 달라.
   - 도우미는 Win32 `FSCTL_SET_REPARSE_POINT`를 쓴다. 그래서 `hbs_testkit`에 `windows` 의존(기능 `Win32_Foundation`, `Win32_Storage_FileSystem`, `Win32_System_IO`, `Win32_System_Ioctl`)과 계약 47의 변경이 든다.
   - 두지 않으면 문서 27.10의 한계가 남는다.
   - 이 PC의 gate와 시험은 관리자 권한(High 무결성)으로 돈다. 권한에 기대는 시험은 다른 셸에서 실패하므로 쓰지 않았다.
3. **설정 파일의 키 이름**을 `ux.md` 11절이나 `quality-rules.md` 2장에 적을지 정해 달라. 이름은 `claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path`, `theme_mode`, `ui_font_size`, `content_font_size`, `codex_cli_path`이고 [출발점]이다. 계획과 규칙은 설정과 번호만 정했다.
4. **`ux.md`에 적을 것**(문서 꾸러미).
   - 위 읽기 가운데 화면에 닿는 것: `Target` 폴더의 나열, 다시 읽은 바이트가 같을 때, 상한을 넘은 UI 상태 파일의 거절과 `ui-state.rejected-<n>.json`의 이름.
   - 설정 파일의 키(요청 3).
5. **의존성 대장**: `dependencies.md`의 `serde`, `serde_json` 사용처에 `hbs_workspace`를 더해 달라.
6. **판정이 필요한 것**: 계획과 다른 표면(문서 27.13의 1~13)과 읽기 1~10. 특히 다음 넷이다.
   - `DocumentEvent::Reloaded`
   - `ContextEvent`
   - `UiStateSaveFailure`(계획의 `SaveFailed(IoFailure)`를 바꿨다)
   - `BrokenFile`의 같음이 언제나 참인 것

ROW 행 a 30c44fa5d4431dd83d991e0491e72b0e452e9f08 gate=PASS