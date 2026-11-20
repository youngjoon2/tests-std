# S2-G3b 보고
- rev: 14 | package: S2-G3b | status: done
- branch: pkg/S2-G3b | commit: 2b60c242744c53a33dbf8367e28c60cf41fad0bf | gate: PASS

## 변경 요약

이 가지에는 커밋이 넷 있다(base `c6f5515`). 핵심 gate는 마지막 커밋과 같은 바이트의 작업 트리에서 돌아 통과했다. 커밋한 뒤 작업 트리는 깨끗하다.

| 실행 | 커밋 | gate | 한 일 |
|---|---|---|---|
| 첫 실행 | `31d877397af8b200824904a8883bf2ea0c533a1a` | FAIL(tests: 측정 예) | 본문, 계약 변경 넷, 문서, 시험 |
| 마무리 1 | `e20a743858e53536cce6546e458ed94b60db16a6` | PASS | 측정 예의 셋째 문서를 줄 한도의 줄로 |
| 마무리 2 | `5c0f08fa09a834296032fd753f0bad8474c72b15` | FAIL(clippy: 범위 밖 시험 일곱 파일) | `FolderError::Unavailable`에 `folder`와 `message` |
| 마무리 3 | `2b60c242744c53a33dbf8367e28c60cf41fad0bf` | PASS | 그 일곱 파일의 아홉 곳에 두 칸 |

### S2-G3b

- **커밋**: `31d877397af8b200824904a8883bf2ea0c533a1a`(base `c6f5515`).
- **그때 막힌 곳(gate=FAIL, 마무리 1이 풀었다).**
  - tests 단계에서 범위 밖의 측정 예 시험 하나만 실패했다. 그 예는 `crates/hbs_view_source/examples/measure`(꾸러미 S2-GM)이고, 시험은 `the_report_prints_the_build_the_window_the_samples_the_statistics_and_the_load_field`다.
  - 까닭: 그 예의 셋째 문서는 `DOCUMENT_MAX_BYTES` 안에 1 MiB 줄 하나를 담았다. 이 꾸러미가 줄 길이의 한도를 열기에 넣었다(GD-21, ADR 0029, `hbs_workspace.md` 27.18). 그래서 그 문서는 `OpenFailed(LineTooLong { line: 17140, bytes: 1048576, limit: 65536 })`가 되었고 예가 panic했다.
  - 다른 단계는 모두 통과했다. `--no-fail-fast`로 돌리면 그 시험 말고는 모두 통과했다.

    | 크레이트 | 통과한 시험 |
    |---|---|
    | `hbs_workspace` | 통합 216, 단위 12 |
    | `hbs_view_source` | 41 |
    | `hbs_view_explorer` | 33 |
    | `hbs_view_settings` | 34 |
    | `hbstudio` | 40 |

- **한 일.** 행 a2가 단계 표지로 둔 자리에 본문을 썼다. 지시의 계약 변경 넷은 표면, 문서, 시험과 함께 넣었다. `EditFailure::NotInThisStage`와 `SettingsError::NotInThisStage`를 지웠다. 이제 `crates/hbs_workspace`에 단계 표지가 없다.
  - **줄 옮기기**(`documents.rs`). `move_lines`가 `TextBuffer::move_lines`를 넘겨준다.
    - 거절은 이 차례다: `UnknownDocument`, `StaleBase`, 버퍼가 거절한 `Text(InvalidLines | Exhausted)`. 거절된 호출은 아무것도 바꾸지 않는다.
    - 옮길 것이 없는 호출은 지금 스냅샷을 그대로 돌려주고 사건을 내지 않는다.
    - 옮긴 호출은 원인 `Edit`의 새 이력 걸음이다.
      - `span`은 `hbs_text.md` 4.8절 5번의 패치 하나의 범위이고, 옛 범위와 새 범위가 같다.
      - 뒤에 오는 `WithPrevious` 편집은 이 걸음에 합치지 않는다.
      - 바이트가 그대로인 옮기기도 `Changed`를 낸다.
  - **줄 길이의 한도**(`disk.rs`의 `read_document`).
    - 크기, UTF-8, 줄 길이의 차례로 본다.
    - 오류는 처음 넘은 줄의 번호, 그 줄 내용의 바이트 수, 한도를 싣는다.
    - `open`, `reload`, 테스트 색인이 같은 읽기를 쓴다.
  - **다시 읽기를 버퍼가 거절할 때.** `panic!`을 `ReloadFailed { error: OpenError::Buffer(..) }`로 바꿨다. 아무것도 바뀌지 않는다.
  - **테스트 색인**(새 파일 `index.rs`, 그리고 `scan.rs`, `project.rs`).
    - 훑기는 나열한 테스트 파일마다 색인을 지은 뒤에 스냅샷을 놓는다.
      - 파일은 문서를 여는 규칙 그대로 읽고, `hbs_script::parse`로 이름을 짓는다.
      - 걷는 동안 파일마다 멈춤 표지를 본다.
    - 테스트는 맨 위 깊이의 타입 있는 `test` 줄마다 하나다.
      - 키는 첫 `id` 줄의 이름이고, `id` 줄이 없으면 제목이다.
      - 태그는 `tags` 줄들의 이름을 줄의 차례로 이은 것이다.
      - 테스트 아래 어느 깊이에든 `Broken`이나 `Uninterpreted` 줄이 있으면 태그는 `Tags::Unknown`이다.
    - `Saved`가 오고, 그 문서가 놓인 스냅샷의 테스트 파일 항목이면 이렇게 한다.
      - 그 항목이 `NotIndexed`인 스냅샷을 곧바로 놓고, 배경에서 읽은 색인을 그 뒤에 놓는다.
      - 그 항목을 더 새로 읽는 중이거나, 폴더가 닫혔거나, 다시 훑었으면 늦게 온 결과를 놓지 않는다.
  - **저장 안 된 항목**(같은 파일들).
    - 문서 사건마다 그 문서의 `dirty`를 따른다.
    - `dirty`가 바뀌었으면 배경에서 집합을 다시 정한다. 집합이 바뀌었을 때만 새 스냅샷을 놓는다.
    - 훑기는 시작할 때 저장 안 된 문서들로 집합을 정한다.
    - 문서와 항목은 정규 경로 둘로 대조한다.
      - 하나는 문서 서비스가 쥔 문서의 정규 경로다(`Documents::file`, `pub(crate)`).
      - 다른 하나는 훑기가 구한 뿌리의 정규 경로다.
    - 색인이나 집합이 바뀐 새 스냅샷은 같은 훑기의 것이다.
      - 세대, 항목, 파일 목록이 같고, 입력 세대는 오르지 않는다.
      - 항목과 파일 목록은 `Arc`로 나눠 쓴다. 색인은 256 항목의 덩어리로 쥔다.
  - **설정 쓰기**(`settings.rs`).
    - 곧바로 하는 거절은 이 차례다: `WrongKind`, `Invalid`, `NotRead`, `FileNotUsable`.
    - 받은 호출은 고른 값과 `Writing`을 곧바로 보인다(`Changed` 하나). 경로 키이면 새 경로를 디스크에 한 번 묻는다.
    - 읽기와 쓰기는 한 줄에 서서 부른 차례대로 하나씩 돈다. 연이은 `reload`는 하나로 합쳐진다(행 a의 동작 그대로).
    - 쓰기는 이렇게 한다:
      - 파일을 읽어, 마지막으로 읽었거나 쓴 바이트와 견준다.
      - 같으면 `parse_toml`의 나무에서 패치 하나를 짓는다: `patch_set_value`, 뿌리 표의 `patch_insert_key`, `patch_remove_key`.
      - 로밍 폴더가 없으면 만든다. 쓰기는 문서 저장의 임시 파일 걸음과 바꾸기 걸음으로 한다.
      - 지울 키가 없는 `reset`은 아무것도 쓰지 않는다.
    - 디스크의 파일이 바뀌었으면:
      - `changed_on_disk`가 참이 된다.
      - 이 쓰기와, 다음 읽기 앞에서 기다리던 쓰기들이 `No(ChangedOnDisk)`다.
      - 그 뒤로는 다시 읽을 때까지 아무것도 쓰지 않는다.
  - **계약 변경**(지시의 1~4, 문서 27.27).
    1. 앱 자리.
       - `AppPlaces { folders, product_packs }`(`#[non_exhaustive]`), `app_places(executable)`, `FolderError::NoCall`을 더했다.
       - `hbs_files::app_places`를 넘겨준다.
       - 시험 모듈은 `places`다.
    2. 앱 폴더는 쓰는 쪽이 만든다.
       - 설정 쓰기와 UI 상태 저장이 임시 파일 앞에서 `hbstudio` 폴더 한 단계만 만든다(`disk::make_folder`).
       - 만들지 못하면 `WriteTemporary` 걸음의 실패이고, 시스템의 글을 싣는다.
       - 시작과 읽기는 아무것도 만들지 않는다.
    3. 설정 쓰기의 둘째 원인.
       - `Settings::write_failure(key) -> Option<&SettingsWriteFailure>`와 `SettingsWriteFailure { step, failure, leftover }`를 더했다.
       - `WriteRefusal`은 그대로다. 그래서 설정 창의 `refusal_text`는 고치지 않았다.
    4. `set_cases()`에 규칙 (a)와 (b)의 사례 셋을 더했다: 빈 파일, 줄바꿈 없는 문서, CRLF 문서.
  - **문서**(`hbs_workspace.md`).
    - 단계 문장을 지금에 맞췄다: 머리의 상태, 2절, 27.2절, 27.11절 표, 27.13절 3, 27.25절 표.
    - 판의 사슬(27.3의 3, 27.13의 읽기 1)과 다시 읽는 중에 닫힌 문서(27.3의 4)를 적었다.
    - 27.19, 27.20, 27.22, 27.24를 고치고, 27.26의 물음에 받은 답을 적었다.
    - 새 절 27.27을 더했다: 계약 변경의 표면과 규칙, 구현과 시험, 이 꾸러미의 읽기 1~12, 시험하지 않은 것.
  - **시험.**
    - 새 동작의 시험 모듈: `index`(`files`, `rebuild`, `unsaved`), `lines`(`moves`, `limit`), `settings_write`(`cases`, `order`, `refusals`), `places`.
    - 소스 안의 단위 시험: `folders.rs`(오류의 옮김), `index.rs`(색인 표).
    - 행 a2가 둔 단계 표지 시험 셋은 새 동작의 시험으로 다시 썼다.
- **계획과 달라진 곳과 이유**
  1. **`FolderError::NoCall`을 더했다.**
     - `hbs_files::AppFolderError::NoCall`(Windows가 아닌 시스템)을 옮길 갈래가 없었다.
     - `FolderError`는 `#[non_exhaustive]`이다. 설정 창과 조립은 모르는 갈래를 FB-2의 꼴로 보인다. 그래서 깨지지 않는다.
  2. **첫 실행의 `FolderError`는 실패한 호출의 코드만 실었다.** 결정 22절이 넓히기로 정했고, 마무리 2가 넓혔다(아래).
  3. **`AppPlaces`의 꼴.**
     - 계획 4.2의 스케치는 `packs: PackPlaceInputs`였다. 그 타입은 행 b의 것이고, 2단계에는 사용자 팩 자리가 없다(OD-62 (a)).
     - 그래서 `hbs_files::AppPlaces`처럼 `product_packs: Arc<Path>`로 두었다.
     - 뒤의 행이 자리를 더할 수 있게 `#[non_exhaustive]`로 두었다.
  4. **앱 폴더를 만드는 일은 `WriteTemporary` 걸음에 넣었다.** `SaveStep`에 갈래를 더하면, 그것을 빠짐없이 짜 맞추는 쪽이 깨진다.
  5. **27.20 4.2의 "기다리던 모든 쓰기"를 "다음 읽기 앞까지"로 읽었다.**
     - 그래서 다시 읽기 뒤에 부른 쓰기는 그 읽기가 읽은 바이트에 쓴다.
     - 글자대로 읽으면 다시 읽기 뒤에 부른 쓰기도 거절된다. 그 다시 읽기는 `stored`를 지운다. 그러면 사용자가 고른 값이 흔적 없이 사라진다.
  6. **다시 읽기 전에는 쓰지 않는다**(`ux.md` 11절).
     - `changed_on_disk` 뒤에 차례가 온 쓰기는 파일을 읽지도 쓰지도 않고 `No(ChangedOnDisk)`다.
     - 쓸 수 없는 파일을 찾은 읽기 뒤에 차례가 온 쓰기도 그렇다. 이때 `changed_on_disk`는 거짓으로 남는다. 스냅샷이 디스크에 있는 그대로이기 때문이다.
     - 27.20은 이 두 경우를 적지 않았다.
  7. **저장 안 된 항목을 찾는 일 하나는 전경에서 한다.**
     - 27.16의 10은 집합의 계산을 배경에서 하라고 한다. 집합은 배경에서 다시 정한다.
     - 다만 `Saved` 뒤에 `NotIndexed`를 곧바로 놓으려면 그 문서의 항목을 전경에서 찾아야 한다. 훑기가 배경에서 지은 표를 한 번 찾는 일이다.
  8. **훑기가 뿌리의 정규 경로를 구하지 못하면 `Failed`다.** 정규 경로는 나열한 뒤에 구한다. 그래서 S2-G3이 시험한 실패 사례는 그대로다.
  9. **`surface/contract27a2/ui_state.rs`의 시험 하나를 고쳤다**(`a_failed_write_has_its_step_and_leftover`).
     - 계약 변경 2 때문에 "로컬 폴더를 지운 뒤의 쓰기"가 이제 성공한다.
     - 그래서 실패 수단을 "부모 폴더가 없는 로컬 폴더"로 바꿨다.
     - 단언(실패한 걸음, 같은 실패, `leftover: None`, 그 뒤의 성공)은 그대로이고, "부모 폴더를 만들지 않음"을 더했다.
- **주도 세션에 넘길 요청**: 첫 실행의 요청 1~6에는 결정 22절이 답했다(아래 "리드에게 요청").

### S2-G3b 마무리 1

- **커밋**: `e20a743858e53536cce6546e458ed94b60db16a6`. 결정 22절이 범위에 `crates/hbs_view_source/examples/measure/**`를 넣은 뒤 핵심 gate를 돌렸고 통과했다.
- **한 일.**
  - 측정 예의 셋째 문서를 바꿨다(`documents.rs`의 `line_at_line_limit`).
    - 크기는 `DOCUMENT_MAX_BYTES`이고, 길이가 정확히 `LINE_MAX_BYTES`인 줄 하나가 든다. 다른 줄은 모두 더 짧다.
    - 편집기가 여는 가장 나쁜 경우다.
  - 문서 이름은 `한도 크기, 한도 길이의 줄 하나`다. 예의 시험(`tests.rs`)은 셋째 문서의 가장 긴 줄을 손으로 쓴 `65_536.`으로 본다.
  - 한도를 길이로 바꾸는 일은 함수 `length` 하나가 두 한도에 쓰인다. 옛 `limit`을 대신한다.
  - 셋째 문서가 바뀐 까닭을 `main.rs`의 머리 주석과 `hbs_workspace.md` 3절 3번에 적었다.
- **잰 값**(test 프로필. 참고일 뿐 받아들임의 기준이 아니다)

  | 문서 | 타자 한 글자 중앙값 | 타자 p95 | 넘기기 한 프레임 중앙값 |
  |---|---|---|---|
  | 둘째(한도 크기) | 6.1 ms | - | - |
  | 셋째(한도 크기, 한도 길이의 줄 하나) | 21.4 ms | 22.7 ms | 6.7 ms |

  - 원문은 `D:\hbstudio-wt\g1\target\s2-g3b-fin-measure.txt`에 있다.
- **계획과 달라진 곳**: 없음.

### S2-G3b 마무리 2

- **커밋**: `5c0f08fa09a834296032fd753f0bad8474c72b15`. 핵심 gate는 clippy에서 실패했다(아래).
- **한 일**(결정 22절의 `FolderError::Unavailable`).
  - `FolderError::Unavailable`을 `{ folder: KnownFolder, os_code: i32, message: String }`로 넓혔다.
    - `hbs_files::AppFolderError::Call { folder, code, detail }`을 그대로 옮긴다.
    - `NoCall`은 폴더를 싣지 않는다. 그 시스템에서는 어느 폴더도 물을 수 없다.
  - `hbs_workspace`가 `hbs_files::KnownFolder`를 넘겨준다(`lib.rs`). 뷰가 `hbs_files`에 의존하지 않기 때문이다.
  - `hbs_view_settings::no_folder_text`와 `hbstudio::app_folders_text`의 짜 맞춤에 `..`를 더했다. 각 한 줄이다.
    - 보이는 글은 그대로다.
    - 폴더와 글은 S2-G6과 S2-G7이 보인다.
  - 범위 안의 시험을 새 값으로 맞췄다.
    - `folders.rs` 단위 시험: 폴더와 글까지 옮기는 것을 본다.
    - `places/mod.rs`, `settings_write/refusals.rs`.
    - `surface/contract27/settings.rs`: `KnownFolder`가 `Copy`이고 `Hash`인 값인지 본다.
  - `hbs_workspace.md`에서 표면 두 곳(27.7의 스케치, 27.27의 앱 자리)과 27.27의 1번을 고쳤다.
- **그때 막힌 곳**: 범위 밖 시험 일곱 파일의 아홉 곳이 옛 값 `Unavailable { os_code }`를 지었다. 그래서 컴파일되지 않았다. 결정 22절 끝이 그 일곱 경로를 범위에 넣었다(마무리 3).

### S2-G3b 마무리 3

- **커밋**: `2b60c242744c53a33dbf8367e28c60cf41fad0bf`. 핵심 gate PASS.
- **한 일.** 범위에 새로 든 시험 일곱 파일에서 `FolderError::Unavailable`을 짓는 곳은 아홉이다.
  - 아홉 곳 모두에 `folder`와 `message`를 더했다.
  - `os_code`, 기대한 답, 시험의 뜻은 그대로다.
  - 각 파일의 `use`에 `KnownFolder`를 더했다. `cargo fmt`가 줄을 다시 나눴다.

  | 파일 | 시험 | `folder` | `os_code` |
  |---|---|---|---|
  | `hbs_view_settings/tests/support/tests.rs` | `a_harness_without_folders_hands_the_service_the_folder_error` | `RoamingAppData` | 2 |
  | `hbs_view_settings/tests/surface/text.rs` | `the_words_ux_11_gives_are_written_as_it_writes_them` | `RoamingAppData` | 3 |
  | `hbs_view_settings/tests/surface/text.rs` | `a_file_that_cannot_be_used_is_worded_by_its_state` | `RoamingAppData` | -2147024894 |
  | `hbs_workspace/tests/settings/mod.rs` | `without_folders_nothing_is_read` | `RoamingAppData` | 2 |
  | `hbs_workspace/tests/ui_state/mod.rs` | `without_folders_the_load_is_no_folder_and_saves_are_refused` | `LocalAppData` | 3 |
  | `hbstudio/tests/surface/inputs.rs` | `app_inputs_keep_the_folders_or_the_error_as_given` | `LocalAppData` | 5 |
  | `hbstudio/tests/surface/status.rs` | `the_settings_item_names_the_first_problem_and_counts_the_others` | `RoamingAppData` | 3 |
  | `hbstudio/tests/surface/text.rs` | `folder_failures_name_the_path_and_the_cause` | `RoamingAppData` | 2 |
  | `hbstudio/tests/surface/text.rs` | `ui_state_outcomes_are_notices_but_missing_and_loaded` | `LocalAppData` | 2 |

  - `message`는 아홉 곳 모두 가짜 값 `"EXAMPLE"`이다. 마무리 2의 `refusals.rs`, `contract27/settings.rs`와 같다.
  - `folder`는 그 값이 가는 곳의 폴더다.
    - 로밍: 설정 창, 설정 서비스, 설정 상태 항목, 앱 폴더의 글.
    - 로컬: UI 상태와 `AppInputs`.
    - 기대한 답은 폴더에 기대지 않는다.
- **계획과 달라진 곳과 이유**: 없음.
- **주도 세션에 넘길 요청**: 없음. 위 텍스트 시험 다섯 곳(`hbs_view_settings` 둘, `hbstudio` 셋)의 기대한 답은 아직 코드만 보인다. S2-G6과 S2-G7이 폴더와 글을 보이게 하면 그 답이 바뀐다.

## 수용 기준별 근거

1. **행 a2의 단계 표지가 크레이트에서 사라졌다.**
   - `EditFailure::NotInThisStage`, `SettingsError::NotInThisStage`와 그 stub 본문을 지웠다.
   - `crates/hbs_workspace`에서 `NotInThisStage`를 찾으면 하나도 나오지 않는다.
   - 27.25 표의 오른쪽 칸이 모두 본문을 갖는다.
2. **27.24와 27.27의 사례 목록마다 시험이 있다.**
   - **테스트 색인**(`index/files.rs`, `index/rebuild.rs`).
     - `the_invented_project_is_indexed`.
       - `power cycle.hbt`는 `Id(power_cycle)`, 그 제목, `Known([smoke, power])`이다.
       - `boot.hbt`는 `Title`, `Known([])`이다.
       - 다른 항목은 `NotATest`다.
       - 훑기가 놓은 스냅샷에 `NotIndexed`가 없다. 이것은 모든 색인 시험이 본다.
     - `the_tests_of_a_file_are_named_from_its_lines`.
       - 테스트 둘인 파일(차례), `tags` 줄 둘(겹친 이름도 그대로), `id` 줄 둘(첫 것이 키).
       - 깨진 `tags` 줄과 깨진 다른 줄이 든 테스트는 `Unknown`이다.
       - 제목 없는 `test` 줄과 테스트 안의 `test` 줄은 빠지고, 파일의 나머지 테스트는 든다.
       - 구문 오류가 있는 파일은 `Tests`이고, 테스트가 없는 파일은 빈 목록이다.
     - `a_file_that_cannot_be_read_is_unreadable`.
       - UTF-8이 아닌 파일.
       - 한도를 넘는 파일(`doc_over_limit`, 2 097 153바이트).
       - 한도보다 긴 줄이 든 파일(2번 줄, 65 537바이트).
       - 다른 핸들이 잠근 파일(`Unreadable(Io)`).
       - 같은 폴더의 좋은 파일은 그대로 색인된다.
     - `the_oddities_of_ts3_inside_tests`.
       - 줄 머리의 탭.
       - 전각 빈칸과 둥근 따옴표: 제목과 `about` 줄에서는 글자로 남고, 코드 줄에서는 `Unknown`이 된다.
       - 줄 머리의 병합 충돌 표식과 테스트 안의 병합 충돌 표식.
       - 주석.
       - `DOC_ODDITIES` 그대로.
     - `a_saved_test_file_is_indexed_again`.
       - `Saved` 뒤에 입력 세대가 한 번 오른다.
       - 그 항목만 `NotIndexed`인 스냅샷이 곧바로 놓이고, 그 뒤에 새 색인이 놓인다.
       - 다른 항목의 색인은 같은 값이다. 세대, 항목, 파일 목록도 같다.
     - `a_rescan_indexes_again_and_nothing_is_watched`.
       - 다른 프로그램이 바꾼 파일은 `rescan` 전에는 사건도 바뀐 값도 없다.
       - `rescan`이 모든 색인을 다시 짓는다.
     - `the_index_of_a_closed_folder_is_not_placed`, `a_late_index_is_not_placed_over_a_new_scan`: 색인을 읽는 동안 폴더를 닫거나 다시 훑으면, 늦게 온 색인을 놓지 않는다.
   - **저장 안 된 항목**(`index/unsaved.rs`).
     - 대문자로 바꾼 다른 철자로 연 문서도, 편집하면 `unsaved`에 든다.
     - 집합이 그대로이면 새 스냅샷이 없다.
     - 되돌려서 저장된 글에 돌아오면 빠진다. 저장, 다시 읽기, 닫기에도 빠진다.
     - 항목 번호는 오름차순이다. 폴더 밖의 문서는 들지 않는다.
     - 훑기가 놓는 스냅샷은 열린 문서의 `dirty`를 따른다. 프로젝트보다 먼저 편집한 문서도 그렇다.
     - 훑는 동안 편집한 문서는 그 뒤의 스냅샷에 든다.
     - 입력 세대는 오르지 않는다.
   - **줄 옮기기**(`lines/moves.rs`).
     - `hbs_text.md` 4.8절 사례 표의 열 행과 한글 줄의 행 하나를 문서 서비스로 돌린다.
       - 열 행: 위로, 아래로, 두 줄, 두 자리, 끝 줄바꿈 없음, 줄바꿈이 제자리에 남음, CRLF와 LF의 차례, BOM, 같은 내용의 두 줄, 없어지는 줄.
       - 행마다 바이트, id, 원인 `Edit`, `span`, `dirty`, 되돌리기와 다시 하기 뒤의 바이트와 id를 본다.
     - 같은 바이트를 `edit`의 패치로 만들면 옮긴 줄이 id를 잃는다.
     - 옮기기는 앞의 편집에도, 뒤의 `WithPrevious` 편집에도 합쳐지지 않는다.
     - 거절: 없는 id, `StaleBase`, `InvalidLines` 네 경우.
     - 옮길 것이 없는 호출은 같은 `Arc`를 돌려주고 사건이 없다.
     - 모든 문서가 한글과 빈칸이 든 경로에 있다.
   - **줄 길이의 한도**(`lines/limit.rs`).
     - 한도와 같은 길이의 줄은 열린다.
     - 한 바이트 더 긴 줄은 `LineTooLong { line, bytes: 65_537, limit: 65_536 }`이고, 처음 넘은 줄의 번호를 싣는다.
     - CRLF와 BOM은 내용으로 세지 않는다. 홀로 있는 CR은 내용으로 센다.
     - 끝 줄바꿈 없는 마지막 줄도 본다.
     - 긴 줄이 있고 UTF-8도 아닌 파일은 `InvalidUtf8`이다. 크기가 한도를 넘으면 그것이 먼저다(`TooLarge`).
     - `reload`도 같은 규칙이고, 실패한 다시 읽기 뒤에는 같은 `Arc`가 남는다.
     - 측정 예의 셋째 문서(마무리 1)도 한도에 닿는다. 한도 크기에 한도 길이의 줄 하나가 든 문서를 열고 편집한다.
   - **설정 쓰기**(`settings_write/`).
     - `cases`.
       - `set_cases()`의 22 사례마다: 곧바로 `Writing`과 고른 값이 보이고, 다른 키는 그대로다.
       - 쓴 뒤에는 `Yes`이고, 파일 바이트가 사례의 "뒤"와 같고, 임시 파일이 남지 않는다.
       - 없는 파일에도 규칙 (a)를 시험한다.
     - `order`.
       - 연이은 두 `set`: 다른 키 둘, 같은 키 둘(`Writing`이 이어지는 차례).
       - 쓰기 뒤의 `reload`, `reload` 뒤의 쓰기.
       - 읽은 뒤 밖에서 바뀐 파일:
         - 쓰지 않고 `changed_on_disk`가 참이 된다.
         - 기다리던 쓰기도 `No(ChangedOnDisk)`이고, 그 뒤의 쓰기도 쓰지 않는다.
         - `reload`가 둘을 지운다.
       - 깨진 파일을 찾은 읽기 뒤에 온 쓰기.
       - 실패한 쓰기(대상을 잡으면 `Replace`, 파일을 잠그면 `Compare`) 뒤에:
         - 다른 키의 쓰기가 성공해도 앞 키의 `No`와 `write_failure`가 남는다.
         - 같은 키의 쓰기가 성공하면 `Yes`와 `None`이 된다.
       - 구독자가 사건을 처리하는 동안 `write_failure`를 읽는다.
       - 경로 키의 `set`은 물음이 하나이고, `reset`은 `Empty`다.
     - `refusals`.
       - 첫 읽기 전에는 `NotRead`이고, `WrongKind`와 `Invalid`가 그보다 앞선다.
       - 읽은 뒤의 거절: `WrongKind` 여섯, 범위 밖의 글꼴 크기 둘, 상대 경로와 빈 경로.
       - `FileNotUsable`: 깨진 파일, 읽지 못하는 파일, 너무 큰 파일(길이로 적음), 폴더 없음.
       - 이 거절 모두에서 사건이 없고, 같은 `Arc`이고, 파일이 그대로다.
       - 머리 표 `[theme_mode]`는 `set`과 `reset` 모두 `No(Patch(NotAScalar))`다.
   - **앱 자리와 앱 폴더 만들기의 실패**(`places`).
     - `app_places`는 `hbs_files::app_places`와 같은 값을 준다.
       - 꼴: 절대 경로, 마지막 조각이 `hbstudio`, 있는 known folder 안, 두 폴더가 다름.
       - 실행 파일 옆의 `packs`.
       - 묻는 것만으로는 아무것도 만들지 않는다.
       - 실제 경로는 출력하지 않는다.
     - 설정 쓰기와 UI 상태 저장은 없는 폴더를 만든다.
       - 부모 폴더가 없으면 `WriteTemporary`와 시스템의 글로 실패하고, 아무것도 만들지 않는다.
     - 시작과 읽기는 아무것도 만들지 않는다.
     - `FolderError` 두 갈래가 서비스에 그대로 간다: 폴더와 글을 실은 `Unavailable`, 그리고 `NoCall`.
     - 오류의 옮김은 `folders.rs`의 단위 시험이 본다. 두 폴더 각각에서 폴더, 코드, 글이 그대로 온다(마무리 2).
   - **`set_cases()`의 (a), (b)**: `fixture/contract27a2.rs`의 모형이 규칙 (a), (b)로 같은 바이트를 준다. 사례 검사는 세 경우가 다 있기를 요구한다.
3. **기존 시험이 고치지 않은 채(또는 계약 변경이 바꾼 자리만 고친 채) 통과한다.**
   - 행 a와 S2-G3의 시험은 동작을 고치지 않았고 모두 통과한다: `documents`, `documents2`, `project`, `settings`, `ui_state`, `navigate`, `surface/contract27`, `fixture/contract27.rs`.
   - 계약 변경이 바꾼 자리만 고쳤다:
     - 행 a2의 `surface/contract27a2/ui_state.rs` 하나(첫 실행의 달라진 곳 9)와 계약 변경 4의 모형.
     - `FolderError::Unavailable`의 두 칸(결정 22절). 값만 더했고 기대한 답은 그대로다.
       - 마무리 2: 범위 안의 `places`, `settings_write/refusals.rs`, `surface/contract27/settings.rs`.
       - 마무리 3: 범위에 새로 든 일곱 파일의 아홉 곳.
   - 측정 예의 시험은 셋째 문서의 가장 긴 줄 값만 바뀌었다(마무리 1).
4. **핵심 gate**: PASS(마무리 3의 작업 트리, 아래 "gate 출력"). 범위의 `crate` 줄 때문에 `hbs_view_source`, `hbs_view_explorer`, `hbs_view_settings`, `hbstudio`의 시험도 돌았다.

## 설계 결정과 이유

- **설정의 한 줄.**
  - 읽기와 쓰기를 `VecDeque`의 일로 두고 하나씩 돌린다.
  - 줄의 마지막 일이 읽기이면 새 `reload`는 그것에 합쳐진다.
  - 그래서 두 규칙이 함께 지켜진다: 행 a의 "읽는 동안의 `reload`는 한 번 더 읽는다"와 27.20의 "부른 차례".
- **읽기가 놓일 때 기다리는 쓰기.**
  - 읽기의 스냅샷에 기다리는 쓰기의 값과 `Writing`을 얹는다.
  - 얹지 않으면 쓰기가 끝날 때까지 사용자가 고른 값이 사라졌다가 돌아온다.
- **경로 물음의 번호.**
  - 키마다 번호를 두고, 답은 그 번호일 때만 놓는다.
  - 읽기가 시작하면 모든 번호를 새로 한다. 그래서 앞 읽기의 답이 뒤 읽기 앞에 놓이지 않는다. S2-G3의 시험이 이것을 본다.
  - 기다리는 쓰기의 경로는 읽기가 다시 묻는다.
- **알고 있는 바이트.**
  - 쓰기는 마지막으로 읽었거나 쓴 바이트(`Arc<[u8]>`)와 견준다. 파일은 기억한 길이보다 한 바이트 더까지만 읽는다.
  - 알고 있는 바이트는 해석된 바이트이거나, 그것에 범위 패치를 한 결과다.
  - 그래서 `parse_toml`이 그것을 거절하면 불변식이 깨진 것이다(`unreachable!`, `hbs_files.md` 21절의 국소성).
- **색인 표의 덩어리.**
  - 한 항목이 바뀐 스냅샷을 전경에서 놓을 때 항목 수(최대 5만)만큼 복사하지 않으려고, 256 항목씩 쥔다.
  - 전경은 덩어리 하나와 덩어리 목록만 복사한다. 5만 항목이면 덩어리 목록은 196개다.
- **문서의 정규 경로.** `Documents`가 열 때와 만들 때 배경에서 구한 정규 경로를 크레이트 안에서 읽는다(`pub(crate) fn file`). 정규 경로를 다시 구하지 않는다.
- **걷는 동안의 저장.**
  - 걷기가 도는 동안 저장이 끝나면 그 파일을 기록해 둔다. 그 걷기의 스냅샷을 놓은 뒤에 다시 색인한다.
  - 그 걷기가 멈추면 기록을 버린다. 뒤의 걷기가 저장된 뒤의 바이트를 읽기 때문이다.
- **`KnownFolder`를 넘겨준다**(마무리 2).
  - 뷰는 `hbs_files`에 의존하지 않는다(`layers.json`).
  - 그래서 `FolderError`가 싣는 폴더 값을 이 크레이트가 다시 내보낸다. `Excerpt`, `FileKind`, `PatchError`와 같은 방식이다.
- **측정 예의 셋째 문서**(마무리 1).
  - 한도 크기와 한도 길이를 함께 채워, 여는 문서 가운데 가장 나쁜 경우를 잰다.
  - 타자는 그 줄의 머리에서 한다. 그래서 재는 동안 줄이 한도를 넘지만, 편집은 그것 때문에 거절되지 않는다(27.18의 5).
- **변이 확인.** 첫 실행에서 변이 둘을 직접 넣었고, 시험이 실패하는 것을 보았다.
  - 앱 폴더를 만들지 않게 하면 `places`의 시험 둘과 `surface/contract27a2/ui_state.rs`가 실패한다.
  - `Saved` 뒤에 `NotIndexed`를 놓지 않게 하면 `index::rebuild`의 시험 셋이 실패한다.
- **가져온 코드**: 없다.

## gate 출력

아래는 마무리 3의 작업 트리에서 돌린 핵심 gate다. 그 트리는 커밋 `2b60c242744c53a33dbf8367e28c60cf41fad0bf`과 바이트가 같다. 원문의 `[gate]` 줄과 `test result` 줄을 그대로 옮겼고, 그 사이의 cargo 출력과 시험 이름 줄은 뺐다.

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-G3b\scope.txt base=c6f5515777771fb76f6a396486662eb8555c09e3; 40 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 40 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 295 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 388 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1164 files outside legacy/ (1162 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 115 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_view_settings, hbs_view_source, hbs_workspace, hbstudio]; crate entries [hbs_view_source, hbs_view_explorer, hbs_view_settings, hbstudio]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 717 file(s) from 29 dep-info file(s); none under legacy/, every .rs file scanned; 220 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 41 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.97s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.85s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 216 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 원문 전체는 `D:\hbstudio-wt\g1\target\s2-g3b-fin3-gate.txt`에 있다.
- 앞 실행들의 원문:

  | 실행 | 파일 | 결과 |
  |---|---|---|
  | 첫 실행 | `D:\hbstudio-wt\g1\target\s2-g3b-gate.txt` | FAIL, tests |
  | 마무리 1 | `D:\hbstudio-wt\g1\target\s2-g3b-fin-gate-a.txt` | PASS |
  | 마무리 2 | `D:\hbstudio-wt\g1\target\s2-g3b-fin-gate-b.txt` | FAIL, clippy |

- `NotInThisStage` 115회는 작업 트리 전체에서 센 수다. `crates/hbs_workspace`에서 나온 것은 없다.
- 시험 수:

  | 크레이트 | 통과한 시험 |
  |---|---|
  | `hbs_view_explorer` | 33 |
  | `hbs_view_settings` | 34 |
  | `hbs_view_source` | 41, 측정 예 2 |
  | `hbs_workspace` | 단위 12, 통합 216, 문서 시험 4 |
  | `hbstudio` | 40 |

## 계약과 다른 점, 남은 것

- **계약과 다른 점**
  - 첫 실행의 "계획과 달라진 곳" 가운데 1, 3~9가 남는다. 문서 27.27에 읽기 1~12로 적었고, 결정 22절이 받아들였다.
  - 2는 마무리 2가 없앴다.
  - 마무리 1~3에는 계약과 다른 점이 없다.
- **시험하지 않은 것**
  - 다시 읽기를 버퍼가 거절하는 경우(27.19의 4): 창 없는 시험이 버퍼의 판 2^64개를 다 쓰게 할 길이 없다.
  - `leftover: Some`(27.3의 5): 설정 쓰기에서도 같은 까닭으로 시험하지 않았다.
  - `FolderError::NoCall`이 실제로 나오는 시스템과, known-folder 호출이 실제로 실패하는 경우: 이 PC는 Windows이고 호출이 성공한다. 오류의 옮김은 단위 시험이 본다.
  - 걷는 동안 끝난 저장의 다시 색인: 창 없는 시험이 걷기와 저장의 차례를 맞출 수 없다.
- **남은 것**
  - 규칙 (c)와 (d)의 사례는 `set_cases()`에 없다. 지시가 (a)와 (b)만 적었다.
  - 보이는 글은 조립, 탐색, 설정 창이 더한다(결정 21절의 5, 22절).
    - 글이 아직 없는 것: `OpenError::LineTooLong`, `OpenError::Buffer`, `FolderError::NoCall`의 글, `FolderError::Unavailable`의 폴더와 시스템의 글.
    - 지금 `no_folder_text`와 `app_folders_text`는 코드만 보인다. 그 시험 다섯 곳의 기대한 답도 코드만 본다.
  - 측정 예의 `--release` 값: 결정 22절대로 주도 세션이 병합 뒤에 한 번 돌린다.

## 의존성과 lock 변경

없음. 매니페스트, lock, 정책은 고치지 않았다. 범위 밖 크레이트의 소스도 고치지 않았다.

`hbs_view_settings`와 `hbstudio`에서 고친 것은 이것뿐이다.
- 마무리 2: 범위 안 `src/text.rs`의 짜 맞춤 한 줄씩.
- 마무리 3: 범위에 든 시험 다섯 파일.

## 리드에게 요청

없음. 첫 실행의 요청 1~6에는 결정 22절이 답했다.

1. 측정 예의 긴 줄 문서: 범위를 넓혀 이 꾸러미가 맞췄다(마무리 1).
2. 읽기 1~12: 받아들였다.
3. `FolderError::Unavailable`의 폴더와 글: 마무리 2와 3이 넓혔다. 화면은 S2-G6과 S2-G7이 맡는다.
4. `FolderError::NoCall`의 글 `이 시스템에서 앱 폴더를 물을 수 없음`: S2-G6과 S2-G7이 맡는다.
5. 조립의 `main`: S2-G7의 지시로 넘어갔다.
6. `ux.md`의 두 문장: S2-G7의 지시로 넘어갔다.
