# S2-G5 보고
- rev: 14 | package: S2-G5 | status: done (수용 기준 1의 `Buffer(Exhausted)` 메모 하나는 범위 밖의 의존이 있어야 해서 못 했다. 요청 1)
- branch: pkg/S2-G5 | commit: 1818b8acbea15c027f6c56be537adae170fd24be | gate: PASS

## 변경 요약

### S2-G5

- 커밋: `1818b8acbea15c027f6c56be537adae170fd24be` (base `e02660d`). 바꾼 파일 14개, 모두 범위의 `path` 줄 안이다. 작업 트리는 깨끗하다.
- 한 일
  - `src/rows.rs`: `visible_rows`의 본문(49.3~49.5)을 썼다.
    - 거르기가 비었을 때: 접힌 폴더 아래 항목을 건너뛴다. 테스트 파일은 색인이 테스트를 가질 때만 `File { expanded: Some(..) }`이고, 펼치면 뒤에 테스트 행이 온다.
    - 거를 때: 위 폴더를 쌓개에 둔다. 남는 행이 처음 나올 때 아직 내보내지 않은 위 폴더를 펼친 채로 먼저 내보낸다(한 번의 지나감).
    - 문제가 있는 폴더, 링크, `NotIndexed`와 `Unreadable` 테스트 파일, `Tags::Unknown` 테스트는 거를 때도 남는다.
    - 메모와 아이콘은 49.3과 49.4.3대로다. 잘린 스냅샷은 첫 행이 `Issue`다.
  - `src/view.rs`: 뷰의 본문(49.5~49.8)을 썼다.
    - 구독 셋: 프로젝트의 `Changed`, 칸의 `TextInputEvent`, 트리의 `TreeEvent`.
    - 만들기: 보이는 스냅샷(같은 `Arc`인지), 펼침, 거르기 가운데 하나가 바뀔 때마다 배경 실행기에서 `visible_rows`와 `ExplorerSource::new`를 돌리고 `builds`를 올린다. 끝나면 전경에서 셋이 아직 그 값인지 보고, 그렇지 않으면 버리고 `dropped`를 올린다.
    - 전경에서 풀지 않는 것: 앞 원천, 버린 원천, 만들기의 입력, 바뀐 프로젝트 상태는 배경에서 놓는다.
    - 스냅샷이 없는 상태(`NoFolder`, 처음 `Scanning`, `Failed`)는 만들기 없이 전경에서 원천을 준다.
    - 활성: 파일과 링크는 `Start`, 테스트는 `Test(key)`, 폴더는 펼침, `Issue`는 아무것도 없다. 늦은 식별은 아무것도 하지 않는다.
    - 거르는 동안의 펼침 요청은 무시한다.
    - `render`는 칸, 상태 줄, 트리만 그린다. 기록은 `message`, `generation`, `rows`, `tree`를 채운다.
  - `src/strings.rs`: `open_error_note`에 `LineTooLong`을 더했다(`쓸 수 없음(줄이 너무 긺: {line}줄 {bytes}바이트, 한도 {limit}바이트)`, 결정 21절의 5). 모르는 값을 한 꼴 `쓸 수 없음(이 버전이 모르는 값 {Debug})`로 바꿨다(결정 13절, 쌍점 없음).
  - `ExplorerError`(단계 표지)를 열거째 지웠다. 크레이트에 `NotInThisStage`가 없다.
  - `tests/explorer/`: 시험 26개를 모듈 8개로 썼다(rows, notes, states, unsaved, activate, filter, cost, selection). 49.12의 사례 목록 전부와, 읽기 6을 보는 시험 하나다.
  - `docs/interfaces/hbs_view_explorer.md`: 결정 17절대로 고쳤다.
    - 머리의 상태 줄, 49.2의 `ExplorerError` 줄, 49.4.1의 표지 줄, 49.4.2의 표(줄 길이, 모르는 값의 꼴, `Buffer`), 49.9의 표와 범위 줄, 49.10의 표지 줄.
    - 새 절 49.14(S2-G5의 읽기 1~9).
- 계획과 달라진 곳과 이유
  1. **`Buffer(EditError::Exhausted)`의 글 `버퍼에 남은 번호가 없음`을 쓰지 못했다.** 이 크레이트의 의존은 `gpui`, `hbs_ui`, `hbs_workspace`뿐이다. `hbs_workspace`는 `hbs_text::EditError`를 넘겨주지 않는다. 그래서 `Exhausted`를 이름으로 부를 수 없고, 시험도 그 값을 지을 수 없다.
     - Debug 글 `"Exhausted"`와 견주는 길은 이름에서 뜻을 읽는 것이라(AGENTS 2.1) 쓰지 않았다.
     - 지금은 `Buffer`의 모든 값이 이 판이 모르는 갈래의 꼴로 보인다(`쓸 수 없음(이 버전이 모르는 값 Buffer(Exhausted))`). 값은 숨지 않는다.
     - 색인은 여는 규칙으로 읽으므로 `Buffer`를 주지 않는다(27.19). 그래서 탐색의 행에 이 메모가 실제로 나오지는 않는다. 49.14의 읽기 2에 적었다.
  2. 줄 길이의 낱말 `줄이 너무 긺`은 49.4.1의 공개 상수가 아니라 비공개 상수다. 49.4.1의 표는 18줄이고 `tests/surface/strings.rs`가 그 수를 센다. `바이트`, `한도`처럼 49.4.2의 표가 싣는다(읽기 3).
  3. 낡은 만들기는 값으로 견준다: 스냅샷은 `Arc`, 펼침과 거르기는 값이다(읽기 5). "거르기가 바뀜"은 `TagFilter`의 이름이 바뀐 것이다(읽기 4).
  4. 사건의 항목과 테스트 번호는 트리가 지금 그리는 원천의 스냅샷에서 읽는다. 뷰가 받은 최신 스냅샷에서 읽지 않는다(읽기 6). 원천과 스냅샷을 짝(`Shown`)으로 쥔다.
  5. 거르는 동안 문제가 있는 폴더는 접힌 채(`Folder { expanded: false }`)다(읽기 1).
  6. 배치의 값([출발점], 읽기 8)과 거르는 동안의 `Tests([])`(읽기 9).
- 주도 세션에 넘길 요청: 아래 "리드에게 요청".

## 수용 기준별 근거

1. **사례 목록이 시험이다**(`tests/explorer/`). `Buffer`만 빠졌다.
   - `PROJECT_FILES`의 행, 펼침 셋과 거르기 둘: `rows::the_invented_project_shows_the_rows_of_each_expansion`(펼침 없음, `tests`, `tests`+`전원 시험`+그 파일, 그리고 `boot.hbt`까지 넷째. 접힌 폴더 아래의 펼침은 숨음). `rows::a_filter_keeps_the_tests_with_all_its_tags_their_files_and_folders`(`smoke`, `smoke power`, `power smoke`, 다른 빈칸, 맞는 것이 없는 `smoke slow`, `Smoke`, 제목). 둘 다 진짜 `Project`로 훑은 스냅샷이다.
   - 기록하는 `Navigator`에 가는 활성:
     - `activate::enter_activates_a_leaf_and_expands_what_can_expand`: 파일 `Start`, `Id`와 `Title`, 폴더와 테스트 파일의 `enter`는 펼침, `space`.
     - `activate::a_double_press_activates_and_a_chevron_press_expands`: 두 번 누르기, 갈매기 표시.
     - `activate::a_link_goes_to_its_start_and_an_issue_row_does_nothing`: 링크 `Start`, 잘림과 실패한 뿌리의 `Issue`.
     - `activate::an_event_for_a_row_of_an_earlier_source_does_nothing`: 늦은 활성과 늦은 펼침.
     - `activate::a_row_is_read_in_the_snapshot_its_rows_were_built_from`.
   - 프로젝트 상태마다(`states`): `NoFolder`, 처음 `Scanning`, `previous`가 있는 `Scanning`, `Ready`, `Failed`(뿌리 조각, 뿌리 전체, 빈 시스템 글), 빈 폴더와 아무것도 남기지 않는 거르기의 빈 트리. 진짜 프로젝트의 사건(열기, 다시 훑기, 닫기, 없는 폴더)과, 이미 `Ready`인 프로젝트 위의 새 뷰도 본다.
   - 잘림, 읽지 못함, 링크, 태그를 모름, 저장 안 됨:
     - `rows::entries_whose_content_is_not_known_stay_with_their_words`, `..._stay_while_filtering`, `rows::a_truncated_scan_says_so_in_its_first_row`: 손으로 지은 스냅샷.
     - `rows::unreadable_test_files_and_unknown_tags_stay_with_their_words`: 디스크의 잠긴 파일(`Io`), 긴 줄, UTF-8 아님, 크기 한도, 깨진 `tags`, 섞인 태그. 거르기 넷에서 모르는 것이 남고 맞음으로 세지 않는다.
     - `rows::a_name_that_is_not_unicode_is_read_with_the_replacement_character`.
     - `unsaved::a_test_file_with_unsaved_edits_and_its_tests_say_so`: 진짜 문서의 줄 옮기기. 테스트가 아닌 파일에는 메모가 없고, 되돌리면 메모가 사라진다.
   - 열기 실패의 메모: 줄 길이는 `notes::a_line_over_the_limit_names_the_line_its_length_and_the_limit`와 위 디스크 시험이 본다. 나머지 갈래는 `surface/strings.rs`가 본다. **`Buffer`는 시험하지 않았다**(계획과 달라진 곳 1).
   - 거르기 칸: `filter::text_typed_into_the_field_is_the_filter`(입력기로 친 글, `enter`와 `escape`, 비우기), `filter::a_pasted_line_break_is_refused_and_reported`(`FilterRejected`), `filter::a_toggle_while_filtering_changes_nothing`.
   - 선택: `selection::the_selection_follows_its_row_until_a_rescan`(펼침, 거르기, 같은 세대의 저장 안 됨에서 남고 새 세대에서 사라짐. 펼침은 경로로 남음).
2. **5만 항목**: `cost::fifty_thousand_entries_build_once_per_change_and_never_per_frame`.
   - `wide_snapshot(100, 499)`, 곧 `ProjectSnapshot::new`의 50 000 항목이다.
   - 바뀜마다 만들기 하나이고, 그리기를 세 번 해도 `builds`가 그대로다. 파킹 전에 만들기가 돌고 있으면 행이 없다.
   - 50 000 행에서 트리의 `constructed`가 64 이하이고, `end` 뒤에는 끝 둘레만 그린다.
   - 파킹 전에 거르기를 두 번 바꾸면 `dropped` 1이고 행은 마지막 거르기의 것이다. 앞 원천의 행은 시험만 쥔다(`strong_count` 1).
   - `cost::a_build_for_a_snapshot_no_longer_shown_is_dropped`: 다른 스냅샷과 `NoFolder`로 낡은 만들기.
3. **`NotInThisStage` 없음, 조립 시험, 핵심 gate**: `crates/hbs_view_explorer`에 `NotInThisStage`와 `이 단계에 없음`이 없다(grep). 핵심 gate PASS. gate가 `hbstudio`(범위의 `crate` 줄)의 시험 40개를 돌렸다.

- 변이 확인: `target\s2-g5-mutants\`에 백업을 두고 원본을 되돌렸다.
  - 활성이 최신 스냅샷에서 항목을 찾게 하고 낡은 만들기를 언제나 적용하게 하자, 시험 넷이 실패했다(`a_row_is_read_in_the_snapshot...`, 두 `cost` 시험, `text_typed_into_the_field...`).

## 설계 결정과 이유

- **`Shown { source, snapshot }`.** 트리의 사건은 그 원천의 식별을 싣는다. 그 행의 항목 번호와 테스트 번호는 그 원천을 지은 스냅샷에서만 뜻이 있다. 같은 세대의 다시 색인도 테스트 목록을 바꿀 수 있다.
- **`expanded: Arc<ExpandedSet>`.** 만들기가 `Arc`를 쥔다. 바꿀 때 `Arc::make_mut`가 도는 만들기와 나눠 쥔 경우에만 복사한다. 견줄 때는 `ptr_eq`, 아니면 값으로 본다.
- **만들기 하나 = `background_spawn` 하나 + 전경의 `spawn` 하나.** 뷰가 풀렸으면 그 결과도 배경에서 놓는다. 도는 만들기는 멈추지 않는다(49.6의 5).
- **`release`.** `T: Send`를 배경 실행기에서 놓는다. 앞 원천, 버린 원천, 만들기 입력, 앞 상태가 이것을 쓴다(읽기 7).
- **render 안.** `tree_drawn` 표시 하나만 쓴다(기록의 `tree`가 마지막 그리기를 따른다). 견주기, 짓기, 정렬은 없다.
- **거르기의 한 번 지나감.** 위 폴더를 `(번호, 항목, 나감)`의 쌓개로 두어 O(항목 × 깊이)다. 깊이의 한도는 64다.
- **시험 틀.** `support`는 고치지 않았다. 두 번 누르기, 갈매기 표시의 자리, 문서 열기, 줄 옮기기는 `tests/explorer/mod.rs`와 `unsaved.rs`에 두었다.
  - 갈매기 표시의 자리는 키트 시험과 같은 식이다(`padding + rem(depth) + icon/2`, 기본 크기).
  - 문서는 `hbs_text`를 부르지 않고 고친다: 판은 `DocumentSnapshot::revision`에서 추론한다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-G5\scope.txt base=e02660d113e747cc2b423c2140d1297fb4f0818e; 14 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 299 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 391 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1198 files outside legacy/ (1196 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 72 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_view_explorer]; crate entries [hbstudio]; readers of changed files [hbs_view_explorer (docs/interfaces/hbs_view_explorer.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 568 file(s) from 21 dep-info file(s); none under legacy/, every .rs file scanned; 210 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

시험 요약(같은 실행, `cargo test -j 2 -p hbs_view_explorer -p hbstudio --all-features --locked`): `hbs_view_explorer` 통합 59 통과(이 꾸러미의 `explorer` 26), `hbstudio` 통합 40 통과. 나머지 대상은 0개다. `NotInThisStage` 72회는 작업 트리 전체의 수다. 이 크레이트에는 없다. 원문 전체는 `D:\hbstudio-wt\g1\target\s2-g5-gate.txt`에 있다.

## 계약과 다른 점, 남은 것

- 계약과 다른 점: 위 "계획과 달라진 곳" 1~6과 문서 49.14의 읽기 1~9.
- 남은 것
  - `OpenError::Buffer(EditError::Exhausted)`의 글과 그 시험(요청 1).
  - 시험하지 않은 것:
    - 칸의 `RenderFailed`: 시험 틀이 칸이 글을 그리지 못하게 할 길이 없다.
    - 앞 원천이 **배경에서** 풀리는 것: 풀린다는 것만 본다(`strong_count`). 어느 스레드에서 풀리는지는 보지 않았다.
    - 이 판이 모르는 `OpenError` 갈래의 꼴: `Buffer`를 지을 수 없다.
  - 화면으로 볼 것(소유자 확인 필요): 칸, 상태 줄, 트리의 배치와 여백, 상태 줄의 `text.muted`(읽기 8).

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, 정책은 고치지 않았다. 새 크레이트도 없다. 시험은 `std::os::windows::fs::OpenOptionsExt::share_mode`로 스크래치 파일을 잠근다(std, `hbs_workspace`의 시험과 같은 방식).

## 리드에게 요청

1. **`Buffer(Exhausted)`의 글**(결정 21절의 5). 셋 가운데 하나를 정해 달라. (a)나 (b)로 정해지면 같은 worktree에서 갈래 하나와 시험 하나를 더하면 된다.
   - (a) `crates/hbs_view_explorer/Cargo.toml`의 `[dependencies]`에 `hbs_text.workspace = true`를 더하고, `Cargo.lock`의 이 크레이트 항목에 한 줄을 더한다. `layers.json`은 뷰에 `@pure_data`를 허락한다. 49 머리의 "일반 의존" 줄도 고친다.
   - (b) `hbs_workspace`가 `EditError`를 넘겨준다(`FileKind`를 넘겨준 것과 같은 꼴, 계약 27의 변경).
   - (c) 지금처럼 이 판이 모르는 갈래의 꼴을 받아들인다. 탐색의 색인에는 그 갈래가 오지 않는다.
2. **49.14의 읽기 1~9**를 받아들이거나 고쳐 달라.
3. **문서 꾸러미에 넘길 낡은 문장**(범위 밖이라 고치지 않았다).
   - `ux.md` 2.1.3의 "지금의 `hbs_view_explorer.md` 49.4.2에는 쌍점이 든 꼴이 있고 꾸러미 S2-G5가 이 꼴로 맞춘다": 맞췄다.
   - `ux.md` 4.7의 "이 원인을 보이는 낱말은 아직 정하지 않았다": 결정 21절의 5. `ux.md` 1의 행은 S2-G7의 몫이다.
   - `hbs_workspace.md` 27.18의 6: 탐색은 이제 줄 길이의 글을 갖는다.
   - `tests/support/mod.rs`의 `keys`에 붙은 `allow(dead_code, reason = "... does not answer the field yet")`: 이제 쓰인다. 다음 계약 꾸러미가 지울 수 있다.
4. 화면 확인표 1에 넣을 것: 탐색의 배치(읽기 8), 거르는 동안 문제가 있는 폴더의 접힌 모양(읽기 1).
