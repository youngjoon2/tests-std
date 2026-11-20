# S1-CGb 보고
- rev: 14 | package: S1-CGb | status: done
- branch: pkg/S1-CGb | commit: 84e919b933a8bcfb28e24edce7ca3afe20f22d4c | gate: PASS

## 변경 요약

- 작업공간에 `hbs_workspace`를 들였다. 뿌리 `Cargo.toml`에서는 `members`와 `[workspace.dependencies]`에 한 줄씩 더했다. 새 `crates/hbs_workspace/Cargo.toml`은 계획 5장의 행 그대로다. `Cargo.lock`에는 그 패키지 항목 하나만 더했다.
- 골격은 평평한 `src/`다.
  - `lib.rs`
  - `ids.rs`: `DocumentId`, `OpenRequest`
  - `errors.rs`: `IoFailure`, `OpenError`, `EditFailure`, `SaveStep`, `SaveError`, `CloseError`
  - `change.rs`: `EditMerge`, `ChangeCause`, `ChangeSpan`, `DocumentChange`
  - `snapshot.rs`: `DocumentSnapshot`, `DocumentEvent`
  - `documents.rs`: `DOCUMENT_MAX_BYTES`, `Documents`

  시그니처는 계획 3.7절 그대로다. `new`, `ids`, `snapshot`과 값 타입은 동작한다. `open`, `edit`, `undo`, `redo`, `save`, `close`는 그 오류의 `NotInThisStage`로 답한다.
- fixture는 `src/fixtures/`에 있고 기능 `fixtures` 뒤에 있다.
  - 바이트 문서: `DOC_LF`, `DOC_CRLF_BOM`, `DOC_MIXED_NO_FINAL_NEWLINE`, `DOC_ODDITIES`
  - `NOT_UTF8`과 기대 오류 `NOT_UTF8_ERROR`
  - 한도 문서: `doc_at_limit()`, `doc_over_limit()`, 기대 오류 `OVER_LIMIT_ERROR`(TooLarge의 바이트 사례)
  - `edit_cases()` 여덟
  - `snapshot_lf(text)`, `FILE_NAMES`

  모두 코드의 리터럴이다. 저장소에 특수 바이트 파일은 더하지 않았다.
- 시험 틀은 `tests/hbs_workspace.rs` 하나이고 `compile_error!` 가드가 있다. 시험 27개와 `compile_fail` 문서 시험 2개다.
  - `support`: `Scratch`, `file_names`, `EventLog`, `documents`, `remove_target_folder`, `hold_target_open`. `support/checks.rs`에 도우미의 시험과 확인할 문장 6, 7이 있다.
  - `surface`: 동작하는 함수와 값 타입마다 시험
  - `fixture`: fixture마다 그 성질의 시험
  - `documents`: S 함수마다 골격 시험(여섯)
- 설명 문서 `docs/interfaces/hbs_workspace.md`(계약 45)를 새로 썼다.

## 수용 기준별 근거

1. gate
   - 핵심 gate는 이 가지에서 PASS다.
   - 전체 gate(`-Mode full`)도 커밋 84e919b의 깨끗한 트리에서 PASS다. 작업공간 시험 935개가 통과했고 실패는 0이다.
2. 멤버와 두 빌드
   - `cargo check -p hbs_workspace`(기본 기능)와 `cargo check --all-features --all-targets -p hbs_workspace`가 모두 경고 없이 된다.
   - 기본 기능에서는 fixture만 부르는 `DocumentId::from_raw`에 `#[cfg_attr(not(feature = "fixtures"), expect(dead_code, reason = ...))]`를 붙였다. `hbs_text` 골격의 선례를 따랐다.
   - `Cargo.lock`에서 바뀐 것은 `[[package]] name = "hbs_workspace"` 항목 하나다(의존 `gpui`, `hbs_testkit`, `hbs_text`). `cargo metadata`를 `--locked` 없이 돌려 만들었고 `update`는 하지 않았다.
3. 설명 문서
   - 3절이 보장이다: 3.1 열기, 3.2 한 파일 한 문서, 3.3 편집과 합치기, 3.4 되돌리기, 3.5 바뀐 것의 알림, 3.6 저장 안 됨, 3.7 저장의 세 걸음과 실패, 3.8 닫기, 3.9 숨은 저장 없음, 3.10 스냅샷, 3.11 사건 순서, 3.12 전경의 비용.
   - 4절은 호출자가 가정하면 안 되는 것, 5절은 호출자의 의무, 6절은 이 단계에 없는 것과 그것을 넓히는 계약이다.
   - 1절이 출처다: 설계 10, 11, 12장, `ux.md` 3, 4, 4.2, 4.7절, ER-6~ER-8, WU-4, WU-10, PF-3, RS-1, TS-3, TS-8, I1, I9, EDT-2, ACC-1.7, 계획과 결정.
   - 7~9절은 fixture, 시험 틀, S1-G3이 닫을 것이다. 10절에 계획보다 더 정한 것을 모았다.
4. fixture
   - 계획 4.1절의 행이 모두 있다. `tests/fixture/`에 fixture마다 그 성질의 시험이 있다.
     - 바이트 문서 넷: 길이, 줄바꿈의 차례, BOM, CR, TS-3의 목록
     - `NOT_UTF8`: 오류의 위치
     - 한도 문서 둘: 길이
     - 편집 사례: 단순한 바이트 모형과 맞는다
     - 스냅샷과 파일 이름
   - TooLarge의 바이트 사례는 `doc_over_limit()`(2 097 153바이트)와 손으로 쓴 `OVER_LIMIT_ERROR`다. 경계로 `doc_at_limit()`(2 097 152바이트)도 두었다(결정 4절 5번).
5. 시험 틀
   - 계획 4.3절의 `support`(빈 폴더, 사건 기록기, 기다림 없이 저장을 실패시키는 도우미 둘), `surface`, `fixture`, `documents`가 있다.
   - 두 도우미는 `support/checks.rs`가 확인한다.
     - 지운 폴더에는 새 파일을 만들 수 없다(`NotFound`).
     - 잡은 대상은 읽힌다. 그 옆에 임시 파일을 만들고 쓰고 `sync_all`할 수도 있다. 하지만 `std::fs::rename`이 대상을 바꾸지 못하고 대상의 바이트는 그대로다. 잡은 것을 놓으면 바꿀 수 있다.
6. 확인할 문장(이 PC)
   - 문장 6은 맞다(시험 플랫폼이 `run_until_parked`에서 배경 실행기의 `std::fs` 닫힘을 돌린다).
     - 작은 entity가 `cx.background_spawn`으로 파일을 읽고, `cx.spawn` 안에서 결과를 전경에 적용하고, 사건을 낸다.
     - `run_until_parked` 앞에는 결과도 사건도 없고, 뒤에는 둘 다 있다.
   - 문장 7은 맞다(`std::fs::canonicalize`가 철자 둘과 대소문자 둘에 한 경로를 준다).
     - 한글과 공백이 든 폴더의 파일을 네 가지로 풀었다: `.` 철자, 있는 하위 폴더를 지나는 `..` 철자, ASCII 대문자, ASCII 소문자.
     - 넷 모두 원래 경로를 푼 것과 같다.
     - 참고: `Path`의 `==`는 가운데의 `.` 조각을 무시한다. 그래서 철자가 다른지는 `as_os_str()`로 견줬다.
7. `NotInThisStage`의 자리
   - `src/`에서는 오류 열거 넷의 갈래와 S 함수 여섯의 본문에만 있다.
   - 그 밖에는 `tests/documents/`의 골격 시험에만 있다. 이 폴더는 S1-G3이 바꾼다.
8. S1-G3이 범위 밖을 고칠 필요가 없다는 근거
   - 본문에 필요한 것은 지금의 의존에 다 있다.
     - `std::fs`: 읽기, `canonicalize`, `OpenOptions::create_new`, `sync_all`, `rename`, `remove_file`
     - gpui: `background_spawn`, `Context::spawn`, `emit`
     - `hbs_text`: `TextBuffer`의 `apply`, `apply_merged`, `undo`, `redo` 등
   - 새 의존도 lock 변경도 필요 없다. 배경에서 읽고 전경에서 적용하는 모양은 문장 6의 시험이 이 플랫폼에서 보였다.
   - 고칠 것은 모두 `src/*.rs` 안에 있다: 본문, 비공개 상태, 새 모듈, `NotInThisStage` 넷, `from_raw`의 `expect`.
     - `src/fixtures/`가 부르는 크레이트 안쪽 이름은 `DocumentId::from_raw(u64)` 하나다. 문서 7절이 그 이름과 시그니처를 고정한다.
     - `DocumentSnapshot`은 필드가 공개라서 fixture가 값을 바로 짓는다.
   - 동작 시험에 필요한 수단이 다 있다.
     - 스크래치 폴더와 `FILE_NAMES`, `EventLog`
     - 실패 도우미 둘(`WriteTemporary`, `Replace`)과 임시 파일이 없음을 보는 `file_names`
     - 손으로 쓴 기대값: `edit_cases()`, `NOT_UTF8_ERROR`, `OVER_LIMIT_ERROR`
   - `documents`는 폴더 모듈이라 S1-G3이 그 안에 하위 모듈을 더할 수 있다.
   - `layers.json`의 항목은 그대로 맞았고 `testBins.map`도 필요 없다.
9. private 값과 라이선스
   - gate scans(사용자 경로, 옛 어휘)가 통과했다.
   - fixture의 경로 `C:\hbs-fixture\...`는 아무도 열지 않는다.
   - 시험은 `hbs_testkit::scratch_dir`의 폴더만 쓰고, 통과하면 지운다. 실행 뒤 `target\testkit`은 비어 있었다.
   - 읽은 Zed 소스는 Apache-2.0인 `gpui`와 `gpui_macros`뿐이다(API 이름과 `#[gpui::test]`의 펼침). 옮긴 코드는 없다.

## 설계 결정과 이유

- 파일 나누기: 계획 3.7절대로 `src/`를 평평하게 두었다. 값 타입은 뜻에 따라 네 파일로, entity는 한 파일로 나눴다. 그래서 S1-G3은 `src/*.rs` 안에서 본문과 새 모듈을 더하면 된다.
- 골격 `Documents`의 상태는 여는 순서대로 쌓는 스냅샷 목록 하나다. `ids`와 `snapshot`이 이 목록을 읽으므로 실제로 동작한다. 버퍼와 저장 상태를 가진 항목으로 바꾸는 것은 S1-G3의 일이다.
- 판은 공개 API(`TextBuffer::new(..).revision()`)로 얻는다. 그래서 fixture가 부르는 크레이트 안쪽 이름은 `from_raw` 하나뿐이다.
- 바이트 문서는 줄마다 `concat!`의 리터럴 하나로 썼다. 줄바꿈, U+3000, 둥근 따옴표는 이스케이프로 써서 소스에서 보인다.
- `NOT_UTF8`은 949 코드 페이지로 쓴 한글 `전원`이다. 한국어 사용자의 파일이 UTF-8이 아닐 때 흔한 모양이다.
- 편집 사례의 기대값은 손으로 썼다. `tests/fixture/`가 크레이트와 무관한 단순한 바이트 모형으로 그 값을 대조한다. 사례가 덮는 것:
  - 네 문서 모두
  - 패치가 넷인 호출과 둘인 호출
  - 첫 바이트와 끝 바이트를 공유하는 한글의 스칼라 경계(`켜` → `제`)
  - 편집의 span을 뒤집은 것과 다른 되돌리기의 span
- 시험 helper 함수 안에서는 `unwrap`을 쓰지 않았다. clippy의 `allow-unwrap-in-tests`가 `#[test]` 밖의 통합 시험 helper를 덮지 않기 때문이다(실제로 걸렸다).

## gate 출력

핵심 gate:
```text
[gate] Selection: owners of changed files [hbs_workspace]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full
 gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 46 file(s) from 5 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 gate(커밋 84e919b, 깨끗한 트리):
```text
[gate] Selection: whole workspace
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 643 file(s) from 55 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] Executables to build with default features (no --all-features): hbs-peer (hbs_testkit), hbs-sim (hbs_simhost), h
bs (hbs_cli)
[gate] Executables built with default features: hbs-peer (hbs_testkit), hbs-sim (hbs_simhost), hbs (hbs_cli); 16 worksp
ace crate(s) built, none with fixtures on; that build took 2.5 s, a wait for a build slot included
[gate] PASS (full: inputs, toolchain, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계획 3.7절의 시그니처와 갈래는 바꾸지 않았다. 컴파일하려고 바꾼 곳도 없다.
- 계획 3.7절 끝 문단("`apply_merged`가 골격에 없다")은 지금 맞지 않는다. 그래서 문서에 옮기지 않았다.
- `remove_target_folder`는 대상을 폴더째 지운다. 그래서 계획 1.3절 물결 3 행의 "대상의 바이트가 남는다"는 `Replace`의 경우에만 확인할 수 있다.
  - `WriteTemporary`의 경우에 확인하는 것은 셋이다: 아무것도 쓰이지 않았다(폴더가 여전히 없다), `dirty`, `save_error`의 걸음.
  - 문서 9절이 이렇게 적었다.
- 남은 것은 본문이다(S1-G3).

## 의존성과 lock 변경

- 새 외부 크레이트는 없다.
  - 일반 의존: `gpui`, `hbs_text`
  - dev 의존: `gpui`(`test-support`), `hbs_text`(`fixtures`), `hbs_testkit`
  - 기능: `fixtures = ["hbs_text/fixtures"]`
- `Cargo.lock`은 `hbs_workspace` 항목만 바뀌었다.
- `layers.json`은 바꾸지 않았다.

## 리드에게 요청

1. 되돌리기와 다시 하기의 span을 읽은 방식을 확인해 주세요(문서 3.5절 4번, 10절 4번).
   - "양끝에서 견주는 가장 작은 바꾸기"를 "앞에서 먼저 세고, 남은 것 안에서 뒤에서 센다"로 읽었다. 둘 다 스칼라 경계로 물러난다.
   - 같은 크기의 답이 둘일 때는 이 읽기가 값을 정한다. 줄의 시작에 줄을 넣거나 지우는 경우가 그렇다.
   - 사례 `crlf_bom_line_inserted`, `crlf_bom_line_deleted`, `mixed_lf_line_inserted`가 그 값을 고정한다.
   - 이 읽기 때문에 다시 하기의 span은 되돌리기 span의 old와 new를 맞바꾼 것이다.
2. 문서 10절에서 계획보다 더 정한 것을 확인해 주세요.
   - 오류 열거에 `Display`가 없다.
   - `OpenRequest`도 한 `Documents` 안에서 다시 쓰이지 않는다.
   - 오류인 호출은 아무것도 바꾸지 않고, 합치기의 조건도 그대로 둔다.
   - 저장의 시작에는 사건이 없다. 저장의 시작과 끝은 판을 그대로 두고 스냅샷만 바꾼다.
   - `ids()`의 순서는 첫 `Opened`가 나온 순서다.
   - 스냅샷은 `Send + Sync`다.
   - 한 파일에 열기 오류가 둘일 때 어느 것이 먼저인지는 정하지 않았다. S1-G3이 정하고 보고하면 된다.
   - fixture의 기대 오류 상수 둘과 한도 문서 둘을 더했다.
   - `snapshot_lf`의 고정 id와 경로를 정했다.
   - `FILE_NAMES`는 `[폴더, 파일]`이다.
   - `hold_target_open`은 지우기뿐 아니라 쓰기도 나누지 않는다.
3. 지시의 필독 목록은 ER-6~ER-8, WU-4, WU-10이 `docs\spec\requirements.md`에 있다고 했다. 실제로는 `docs\architecture\quality-rules.md`에 있어서 그것을 출처로 적었다.
4. 병합 뒤에 리드가 할 일(계획 7.2절):
   - `interfaces.md`의 계약 45를 "골격 병합"으로 바꾼다.
   - 의존성 대장의 `gpui` 행에 사용자로 `hbs_workspace`를 더한다.
5. 이 가지의 기준에는 계약 46(S1-CGa)이 없다.
   - 그래서 문서는 `continues`와 닫기 확인을 `hbs_ui.md`, `hbs_shell.md` 대신 "계약 46"과 `ux.md` 2.1.1절로 가리켰다.
   - 병합 뒤 그 두 문서를 가리키게 바꾸려면 계약 변경 꾸러미가 필요하다.
