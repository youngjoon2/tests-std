# S2-G6 보고
- rev: 14 | package: S2-G6 | status: done
- branch: pkg/S2-G6 | commit: 22a6d6bac1be9716c9e5c5046938df073813daaa | gate: PASS

## 변경 요약

### S2-G6

- **커밋.** `22a6d6bac1be9716c9e5c5046938df073813daaa`이다. base는 `e02660d`이고, 17 경로 모두 범위 안이다. 작업 트리는 깨끗하다.

- **한 일**
  - **`src/view.rs`: 단계 표지를 지우고 설정 창의 본문을 썼다.**
    - 지운 표지는 `SettingsViewError::NotInThisStage`와 `이 단계에 없음`이다.
    - 설정의 `Changed`를 구독한다(observe가 아니다). 창을 열 때 `reload`를 한 번 부른다.
    - 키트 부품:
      - 검색 칸 `TextInput`. 뷰의 포커스 handle이다.
      - 테마 모드의 `ComboBox`. 낱말 셋이다.
      - 글꼴 크기와 경로의 `TextInput`.
      - 단추 `-`, `+`, `기본값으로`, 그리고 범주와 배너의 `Button`.
      - 모르는 키의 `VirtualList`. 높이가 고정이고 보이는 줄만 만든다.
    - 보내기는 49.5 그대로다.
      - 테마 모드는 고르기와 `Enter`로 보낸다.
      - 글 칸은 `Enter`와 포커스가 나갈 때, 보이던 값과 다르면 보낸다.
      - 빈 칸은 `reset`이다. 경로는 다듬지 않는다.
      - 숫자는 ASCII 숫자인지, `u32`를 넘는지, 숫자가 아닌지로 가른다.
    - 거부된 글은 칸에 남고 줄 `Refused`가 붙는다. 포커스가 있는 칸의 사용자 글은 새 스냅샷이 와도 지킨다.
    - 그리는 값은 사건과 입력 때 준비한다. render는 준비된 값을 그리고 기록만 한다(PF-1).
  - **`src/prepare.rs`(새 파일).** 스냅샷과 컨트롤 상태에서 배너, 항목의 칸, 꺼짐, 단추, 줄, 검색 결과, 보낼 값을 짓는 함수들이다.
  - **`src/text.rs`.**
    - `refusal_text`: `Patch(NotAScalar | NotATable)` → `여기서는 고칠 수 없음`(`hbs_files.md` 21의 낱말).
    - `no_folder_text`: `NoCall` → `설정 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음`.
    - 비공개 함수 셋을 더했다.
      - `write_failure_text`: 설정 쓰기의 둘째 원인. `ux.md` 1의 꼴이다.
      - `folder_detail_text`: 앱 폴더 배너의 둘째 줄.
      - `excerpt_text`: 잘린 발췌에 `…`를 붙인다.
  - **`src/frame.rs`, `src/keymap.rs`, `src/lib.rs`.** 문서 주석과 모듈 줄만 고쳤다.
  - **`tests/settings/`.** 사례 목록 전부를 시험 33개로 썼다(아래 "수용 기준별 근거").
  - **`docs/interfaces/hbs_view_settings.md`.**
    - 49.13을 "된 일"로 바꿨다.
    - 49.4, 49.5, 49.6, 49.9, 49.12의 해당 줄을 고쳤다.
    - 새 49.15에 S2-G6이 정한 읽기 16개를 적었다.

- **계획과 달라진 곳과 이유**
  1. **글 칸 안의 `escape`.** 49.9는 키 묶음이 키트의 리스너보다 먼저 돌아, 목록이 열린 콤보박스의 `escape`도 뷰의 `Close`가 받는다고 적었다.
     - 실제로는 키트의 입력 보호(`install_text_input_keymap`)가 `escape`를 `HbsTextInput` 문맥에서 `NoAction`으로 묶는다. 그래서 글 칸 안에서는 `Close`가 돌지 않는다. 처음 돌린 키 시험이 이것으로 실패했다.
     - 그래서 뷰는 칸이 내는 `Cancelled`에 `CloseRequested`를 낸다. 검색 칸, 글 칸, 목록이 닫힌 콤보박스가 그렇다.
     - 목록이 열려 있으면 키트가 목록만 닫고 사건을 내지 않는다.
     - `ctrl-w`는 어디서나 `CloseRequested`다.
     - 49.9를 고쳐 적었다(49.15의 1).
  2. **앱 폴더의 폴더와 시스템의 글(결정 22절).** `no_folder_text`의 글로 보이지 않고, 배너의 둘째 줄(`detail`)로 보인다. 예: `Roaming AppData: {글}`.
     - `no_folder_text(Unavailable)`의 글은 두 시험이 글자 그대로 본다: 이 크레이트의 `tests/surface/text.rs`와 `hbstudio/tests/surface/status.rs`. 둘 다 범위 밖이라 그 글은 바꾸지 않았다.
     - S2-G3b 보고는 이 두 시험의 답이 바뀔 것이라고 적었지만, 범위가 그것을 허락하지 않는다.
     - 폴더 이름은 `quality-rules.md` 2의 `Roaming AppData`, `Local AppData`다.
  3. **공개 표면은 그대로다.** 새 공개 함수가 없다. 둘째 원인, 폴더 줄, 발췌 표시는 모두 비공개 함수다.

- **주도 세션에 넘길 요청**
  1. 49.15의 읽기 16개를 받아들일지 정해 달라. 특히 1(`escape`), 2(폴더 줄), 3(`NoCall`의 글), 6(줄바꿈 경로), 9(사용자 글 지키기), 11(Tab 차례).
  2. 문서 꾸러미에서 `ux.md` 11의 글 표에 더할 것:
     - 저장하지 못한 까닭 `여기서는 고칠 수 없음`
     - 둘째 원인의 꼴(`ux.md` 1의 꼴)
     - 배너의 둘째 줄 `{폴더}: {시스템의 글}`
     - `NoCall`의 글
     - 잘린 발췌의 `…`
     - 글 칸 안의 `escape`가 칸의 키라는 것
  3. S2-G7(조립의 상태 항목과 `app_folders_text`)에도 폴더와 글이 필요하면 둘 중 하나를 정해 달라.
     - 같은 꼴을 쓴다.
     - `no_folder_text`의 글을 넓힌다. 이것은 계약 변경이고, 두 surface 시험이 바뀐다.
     - 상태 항목에 둘째 원인을 보이려면 그 글 함수를 공개하는 계약 행도 필요하다.
  4. 키트의 `TextInputEvent::Rejected`와 `RenderFailed`(콤보박스의 같은 갈래 포함)를 이 뷰는 보이지 않는다. 알림 사건도 줄의 종류도 없어서다(49.15의 16). 보여야 하면 계약 변경이다.
  5. 소유자 화면 확인표 1차에 올릴 것: 49.15의 [출발점](배치, 꺼진 까닭의 표시, 상태 라벨의 색조, 발췌의 `…`, 폴더 이름).

## 수용 기준별 근거

### 1. 사례 목록이 시험이다

시험은 `crates/hbs_view_settings/tests/settings/`에 있다.

- **fixture 스냅샷마다의 프레임**
  - `files::each_fixture_text_is_drawn_after_its_read`: 일곱 글 모두.
    - `all_keys`: 첫 읽기 직후 경로가 `찾는 중`이고, 답 뒤에는 `쓸 수 없음(파일 없음)`이다.
    - 깨진 두 글: 줄, 칸, 발췌가 맞고, 해석기의 글이 비지 않았다. `설정 파일 열기`가 `OpenFileRequested`를 낸다.
  - 그 밖의 프레임 시험:
    - `a_missing_file_shows_every_setting_empty`
    - `before_the_first_read_nothing_is_shown_and_every_control_is_off`
    - `a_cut_excerpt_shows_where_it_was_cut`
    - `a_path_with_a_line_break_turns_its_control_off_and_can_be_reset`
- **키**
  - `keys::ctrl_f_searches_and_escape_and_ctrl_w_ask_to_close`
  - `escape_with_the_mode_list_open_closes_only_the_list`
  - `the_keys_do_nothing_while_hangul_is_composed`
  - `the_keys_are_bound_only_in_the_settings_window`: 셸 문맥의 다른 창에서는 이 창의 액션이 돌지 않는다.
- **실제 `Settings`에서 쓰기**
  - `writes::every_write_case_through_its_control_gives_the_bytes_of_the_case`: 22 사례 모두에서, 쓰기 뒤의 파일 바이트가 `set_cases()`의 "뒤" 글과 같다.
    - 고르기, 치고 `Enter`, 포커스 나감, `-`, `+`, `기본값으로`, 빈 칸을 모두 쓴다.
    - 꺼진 `기본값으로`도 본다.
  - `저장 중`: `a_write_shows_writing_until_it_ends`
- **쓸 수 없는 파일마다의 프레임**
  - 깨진 두 글(`files`)
  - `unusable::a_file_another_handle_locked_is_not_usable`
  - `a_file_over_the_size_limit_is_not_usable`
  - 폴더 없음 셋: 로밍, 로컬, `NoCall`
- **디스크에서 바뀐 파일의 띠**
  - `disk::a_file_changed_on_disk_is_not_written_until_it_is_read_again`: 배너와 `다시 읽기`가 있고, 누르면 배너가 사라지고 포커스가 검색 칸으로 간다.
  - `opening_the_window_reads_the_file_again`
- **`No(..)` 항목과 둘째 원인**
  - `writes::a_failed_write_names_its_step_and_a_later_write_of_the_key_clears_it`:
    - 잠근 파일 → `파일을 견주지 못함`
    - 읽기만 공유한 파일 → `파일을 바꾸지 못함`
    - 같은 키를 다시 쓰는 데 성공하면 지워진다.
  - `a_key_written_as_a_table_is_not_stored_and_says_why`: `Patch`의 까닭.
- **검색**
  - `search::the_search_shows_the_items_whose_name_or_description_match`: 이름에 맞음, 설명에만 맞음, 두 범주, 맞는 것 없음, 범주를 누르면 검색이 비워짐.
  - `a_hangul_composition_does_not_filter_until_it_is_committed`
- **그 밖**
  - 거부: `a_refused_value_stays_in_the_field_with_its_reason_and_nothing_is_written`
  - 포커스의 사용자 글: `a_field_with_focus_keeps_the_users_text_against_a_new_snapshot`
  - 끝에 닿은 `-`, `+`
  - 창의 모양이 뷰 때문에 바뀌지 않음
  - 모르는 키 5만 개(`unknown`)
  - 비용(`cost`)

### 2. 문서 표의 근거 시험

`settings::document`가 문서를 `include_str!`로 읽어 상수와 견준다. 견주는 표는 고정 문구, 항목, 아이콘, 키, 그리고 문구 함수의 고정 낱말이다.

### 3. 단계 표지, 조립, gate

- `crates/hbs_view_settings`에 `NotInThisStage`와 `이 단계에 없음`이 없다(grep으로 확인).
- 범위의 `crate hbstudio` 줄로 `hbstudio`의 시험 40개가 통과한다.
- 핵심 gate가 PASS다.

### 시험의 질: 변이 확인

하나씩 고쳐 돌리고 되돌렸다. 백업은 `D:\hbstudio-wt\g2\target\s2g6-mutation\`에 있다.

| 변이 | 실패한 시험 |
|---|---|
| 칸 지키기를 끔 | 포커스 시험과 거부 시험 |
| `Replace`의 낱말을 바꿈 | 둘째 원인 시험 |
| 발췌의 `…`를 지움 | 발췌 시험 |
| 검색 칸의 `Cancelled`를 무시 | 키 시험 둘 |
| render 안에서 다시 준비 | 비용 시험 |

## 설계 결정과 이유

- **준비와 그리기의 분리.**
  - `prepare.rs`의 함수는 값만 받는다.
  - 뷰는 스냅샷 사건, 입력 사건, 단추에서 `prepare`를 부른다.
  - render는 준비된 값을 기록으로 옮기고 그린다.
  - 비용 시험은 같은 스냅샷의 두 프레임이 같은 글(같은 주소)을 그리는지로 본다.
- **칸의 기록은 칸이 실제로 쥔 글이다.** 키트 칸의 실제 값에서 `FieldFrame`을 짓는다. 그래서 값을 놓지 못한 경우에도 기록이 화면과 어긋나지 않는다.
- **사용자 글의 판별.** 뷰가 마지막으로 놓은 글(`placed`)과 다르게 바뀐 칸은 사용자의 것이다. 사건이 늦게 와도 결과가 맞는다.
- **둘째 원인.** 스냅샷 사건을 처리할 때 `write_failure(k)`를 읽는다. 그 실패가 `stored[k]`의 `Io(f)`와 같을 때만 쓴다.
- **시험은 사용자처럼 몬다.**
  - 컨트롤과 단추는 49.3의 4가 정한 `Tab` 차례로 찾는다.
  - 글은 클립보드로 붙인다.
  - 한글 조합은 gpui 공개 API `observe_new`로 키트의 칸을 찾아 입력기처럼 건넨다.
  - 첫 읽기와 경로의 답 사이는 실행기를 한 걸음씩 돌려 본다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_settings]; crate entries [hbstudio]; readers of changed files [hbs_view_settings (docs/interfaces/hbs_view_settings.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 574 file(s) from 21 dep-info file(s); none under legacy/, every .rs file scanned; 212 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
> cargo test -j 2 -p hbs_view_settings -p hbstudio --all-features --locked
test result: ok. 67 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.04s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌았고, 그 17 경로를 그대로 커밋했다. 전체 로그는 `D:\hbstudio-wt\g2\target\s2g6-gate.log`에 있다.

## 계약과 다른 점, 남은 것

- 49.9의 `escape` 읽기를 키트의 실제 동작대로 고쳤다("계획과 달라진 곳" 1, 49.15의 1).
- 앱 폴더의 폴더와 글은 `no_folder_text`가 아니라 배너의 둘째 줄이다("계획과 달라진 곳" 2, 49.15의 2).
- 계약과 `ux.md`가 정하지 않은 경우는 읽기로 정했다(49.15).
  - 6: 줄바꿈이 든 경로
  - 10: 테마 모드에서 보이던 값과 같은 글로 `Enter`
  - 11: 모르는 키 목록이 tab stop인 것
  - 12: 사라진 단추에 있던 포커스
  - 16: 키트의 거절 사건
- 화면의 모양(배치, 색조, 꺼진 까닭의 표시)은 창 없는 시험이 볼 수 없다. 소유자 확인 필요.
- `leftover: Some`인 둘째 원인은 만들 수단이 없다. 글 함수의 꼴만 있고 시험하지 않았다. `hbs_workspace.md` 27.27의 3과 같은 까닭이다.
- 그 밖에 남은 것은 없다. 사례 목록 전부가 시험이다.

## 의존성과 lock 변경

없음.
- `Cargo.toml`과 `Cargo.lock`을 고치지 않았다.
- 시험은 이미 있던 dev 의존만 쓴다: `gpui` test-support, `hbs_ui`와 `hbs_workspace`의 `fixtures`, `hbs_testkit`.
- 다른 곳에서 가져온 코드는 없다.

## 리드에게 요청

"변경 요약"의 "주도 세션에 넘길 요청" 1~5.
