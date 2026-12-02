# KEY-G3 보고
- rev: 24 | package: KEY-G3 | status: done
- branch: pkg/KEY-G3 | commit: 8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba | gate: PASS

## 변경 요약
- **키트(`hbs_ui`).**
  - 모든 편집기 동작이 gpui 동작 하나 `editor::RunEditorAction { action: EditorKey }`(이름공간 `hbs_editor`, JSON 없음)가 됐다.
  - 글 요소의 `on_action`이 `Editor`·`EditorMenu` 문맥을 받는다(`text_action`). 찾기 막대 요소의 `on_action`이 세 찾기 문맥을 받는다(`bar_action`).
  - 위젯은 상수 표를 더는 훑지 않는다. 글의 원시 키 리스너에는 조합 중의 `tab`·`shift-tab` 이전만 남았고, 찾기 막대의 capture 리스너는 없앴다.
  - `editor_key_binding`은 `EDITOR_ACTIONS`의 id와, 그 동작이 선언한 문맥의 술어에 대해 어떤 키든 묶음을 짓는다. 그 밖은 `None`이다. `editor_default_bindings`를 새로 냈다. `ToggleComment`와 `TOGGLE_COMMENT_ID`는 없앴다.
  - 문맥: 글 요소는 메뉴가 보이는 동안 `menu`를 더한다(`EditorMenu`). 찾기 칸은 칸 자신의 요소에 `HbsTextInput HbsFindBar HbsFindQuery|HbsFindReplacement`를 갖는다(`TextInput::with_key_contexts`, crate 안에서만).
  - `replace_key_bindings`의 등록 차례를 바꿨다.
    1. 부품 보호를 앱 묶음 **앞에** 둔다: `EDIT_KEYS`, `AREA_EDIT_KEYS`, 그리고 등록된 편집기 묶음마다 같은 키·같은 문맥의 `NoAction`.
    2. 앱 묶음.
    3. 조합 보호를 **뒤에** 둔다.
    - 이 차례가 `hbs_keymap.md` 16절 3의 답이다. 찾기 칸의 묶음이 같은 깊이의 편집 키 보호를 이긴다.
  - `install_text_input_keymap`(시험·갤러리 줄임)은 편집기 기본 묶음 가운데 아직 등록되지 않은 것을 더한다.
  - 문맥 메뉴 클립보드 항목의 키 글자는 이제 상수 표가 아니다. 조립이 `set_shown_editor_keys`로 준 등록된 표의 키다. 받지 못했으면 비어 있다.
- **조립(`hbstudio`).**
  - 편집기 기본 묶음은 더는 고정이 아니다.
  - `KeysRefused::EditorKeyFixed`와 그 거절 갈래를 없앴다.
  - `registration`은 표의 차례를 문맥의 위 문맥 수로 안정 정렬해 등록한다. 그래서 같은 요소에 있는 `EditorMenu`는 `Editor`를, `FindQuery`/`FindReplacement`는 `FindBar`를 파일의 행 차례와 상관없이 이긴다. 이것이 표가 말하는 `shadowed`와 같다.
  - `give_editor_keys`가 시작할 때와 등록에 성공할 때마다 보이는 키를 키트에 준다.
- **문서.** `hbs_keymap.md`(상태, 4절, 9.1, 16절 3), `hbs_ui.md`(KEY-C 절 1·3, 46.6, 28.6, 28.18의 주석), `hbstudio.md`(KEY-C 절), `ux.md`, 설명서(단축키 절, 키 목록 줄), 기능 사양서 4.7, 코드 지도 `app.md`.

## 수용 기준별 근거
1. `tests/key_g3::a_key_files_editor_rows_are_applied_and_act_in_the_editor`
   - 키 파일에 `Editor`의 지우기, `FindQuery`의 다음 찾기, `EditorMenu`의 받기를 묶었다.
   - 행이 모두 적용되고 거절은 없다. 편집기에서 새 키마다 그 동작을 한다.
   - 키트 수준: `hbs_ui/tests/editor/rebind.rs`.
   - 참고: 계약 12.1에는 "한 줄 지우기" 동작이 없어서 `editor.delete.backward`를 썼다.
2. 같은 시험에서 `backspace`를 `unbind`하면 편집기에서 지우지 않는다. 키트의 `rebind`에서는 없앤 키가 편집기를 지나 다음으로 가고, 같은 동작의 다른 기본 키는 여전히 돈다.
3. `tests/key_g3/locked.rs`
   - fixture 키 파일 16개와, 편집기 문맥마다 잠긴 키를 주려는 파일 하나로 돌린다.
   - 상태마다 시험이 따로 있다.
     - 글
     - 글에서 chord 대기 중
     - 검색 칸, 바꾸기 칸(각각 대기 중 포함)
     - 검색 칸에서 조합 중
     - 메뉴가 보일 때
   - 어느 상태에서나 안전 동작이 정확히 한 번 돈다.
   - `no_row_gives_the_locked_key_to_an_editor_action`: 그 파일의 일곱 행이 모두 `locked-key`로 적용되지 않고, 사후 확인이 통과한다.
4. `tests/key_g3::the_key_editor_changes_the_editors_rows`
   - 편집기 행 82개가 모두 `기본`이고, `고정`은 `review.cancel_confirmation` 하나다.
   - 바꾸기·더하기·없애기가 켜져 있다.
   - 녹화로 바꾼 키가 등록되고 편집기에서 돈다. [기본값으로]를 누르면 기본 표로 돌아간다.
   - 부품 키(`up`)는 녹화가 `부품의 키`로 거절한다.
   - 부품 이동 키는 계약 12.1대로 동작이 아니어서 행이 없다.
5. 기존 편집기·찾기·완성 시험(`tests/editor/keys.rs`, `tests/completion`, 갤러리)은 그대로 통과한다. 예외가 하나 있다.
   - `keys_outside_the_tables_reach_the_application_and_table_keys_do_not`의 앱 키 `ctrl-k`를 `ctrl-j`로 바꿨다.
   - 까닭: `ctrl-k`는 기본 chord `ctrl-k ctrl-c`의 첫 키라서 이제 편집기의 키다. 그 chord는 KEY-G1 때부터 기본 표에 있었고, 그때 키트 시험의 줄임에는 등록되지 않았을 뿐이다.
6. `EditorKeyFixed`와 J149의 3 시험을 없앴다. KEY-G1 시험의 기대(묶음 수 128, 편집기 행이 고정이 아님)를 고쳤다.
7. 핵심 gate PASS.
- **변이 확인.**
  - 등록 정렬을 빼면 `the_menu_outranks_the_text_whatever_the_files_order`가 실패한다.
  - 편집기 묶음의 `NoAction` 보호를 빼면 `keys_outside…`의 `f3` 단언이 실패한다.

## 설계 결정과 이유
- **gpui 동작 하나에 데이터를 싣는다.** 리스너가 요소마다 하나면 되고, 액션 타입 65개가 필요 없다.
- **찾기 문맥을 칸의 요소에 단다.** 막대 요소에 두면 `HbsTextInput`의 `NoAction`(더 깊은 문맥)이 `enter`·`escape`·`tab`을 가린다. 계약 문장 "막대 요소는 `HbsFindBar`"와는 이 점이 다르고, `hbs_ui.md`에 그렇게 적었다.
- **부품 보호를 앱 묶음 앞에 둔다.** 같은 요소의 편집기·찾기 묶음이 칸의 편집 키 보호를 이기게 하려는 것이다. 조합 보호는 그대로 뒤라서 T058은 지켜진다.
- **편집기 묶음마다 `NoAction`을 단다.** 편집기가 놓아 보낸 키(막대가 없을 때의 `f3`)에서 얕은 문맥의 앱 묶음이 돌지 않게 한다. KEY-G3 전 동작과 같다.
- **같은 깊이의 두 문맥은 등록 차례로 가른다.** 정렬을 넣지 않으면 키 편집기가 보이는 충돌(`shadowed`)과 실제 동작이 갈린다.
- **보이는 키는 전역으로 받는다.** 키트는 출처(사용자/기본)를 모르므로 9.3의 규칙을 직접 지킬 수 없다. 그래서 조립이 계산한 글자를 받는다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- `HbsFindBar`를 막대 요소가 아니라 두 칸의 요소에 단다. `hbs_ui.md`의 KEY-C 3 「KEY-G3의 구현」에 적었다.
- 등록 차례를 위 문맥 수로 안정 정렬한다. `hbs_keymap.md` 9.1과 `hbstudio.md`에 적었다.
- `docs/spec/requirements.md`의 ACC-7.21 상태 칸은 범위 밖이라 고치지 않았다.
- 소유자 확인이 필요한 것: 실제 키보드와 한글 입력기에서의 편집기 키.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- **안전 렌즈 검토가 볼 곳.**
  - `crates/hbs_ui/src/input_keymap.rs` `replace_key_bindings`: 보호의 세 무리, 그 차례, 편집기 `NoAction`.
  - `crates/hbs_ui/src/editor/key_actions.rs` `editor_key_binding`.
  - `crates/hbs_ui/src/editor/mod.rs` `text_action`, `bar_action`, `text_key_down`.
  - `crates/hbs_ui/src/editor/element.rs`의 문맥.
  - `crates/hbstudio/src/assembly_keys.rs` `registration`(정렬), `give_editor_keys`.
  - `crates/hbstudio/tests/key_g3/locked.rs`.
- **범위 밖에서 발견한 것: 판정이 필요하다.**
  - 현상: gpui는 접두부 키에 온전히 맞는 묶음이 chord 묶음보다 **나중에 등록되면**, 깊이와 상관없이 chord의 대기를 버린다(`vendor/gpui-0.2.2/src/keymap.rs`의 `resolve_bindings_for_input`, `binding_ix > ix`).
  - 결과: `Shell`에 사용자가 `ctrl-k`를 묶으면 기본 chord `ctrl-k ctrl-s`·`ctrl-k ctrl-o`는 대기 없이 죽고, `ctrl-k`가 곧바로 돈다. 그런데 `hbs_keymap.md` 10절의 `prefix`와 키 편집기는 「키 겹침(대기 1초)」로 보인다. 화면과 실제가 다르다.
  - KEY-G1부터 있던 일이다. KEY-G1의 잠긴 키 시험도 묶인 접두부에서는 대기 단언을 건너뛴다.
  - 편집기의 `ctrl-k ctrl-c`와 `Shell`의 사용자 `ctrl-k` 사이에서는 이번 정렬 덕에 편집기 chord가 대기한다.

REPORT KEY-G3 8bd21c5e25fc1e23aff9e58bd0f8fcc7ca3091ba gate=PASS
