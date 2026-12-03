# KEY-G3 보고 (수정 회차 1)
- rev: 24 | package: KEY-G3 | status: done
- branch: pkg/KEY-G3 | commit: e66a5f2b16b63cfc7f4729e469c308e11b93f6a8 | gate: PASS

## 변경 요약
결함 넷을 모두 고쳤다. 이의는 없다. 1회차 커밋 8bd21c5e 위에 커밋 하나를 더했다.

- **F1. 고침. 진 묶음이 도는 것.**
  - 조립의 `registration`이 진 묶음을 짓지도 등록하지도 않는다. 진 묶음은 `overridden`·`same-key` 충돌의 `second`다.
  - 그래서 이긴 묶음이 키를 놓아 보내도 다음에 돌 묶음이 없다. 이긴 묶음이 놓아 보내는 경우는 찾기 막대가 숨은 동안의 `Editor` 찾기 넷이다.
  - 시험: `tests/key_g3/fix1.rs`의 `a_beaten_editor_binding_does_not_run_when_the_winner_goes_on`.
    - 조건: `ctrl-z` → `editor.find.next`(`Editor`), 기본 되돌리기는 진다.
    - 확인: 진 묶음이 등록되지 않았다. 막대가 숨은 채 `ctrl-z`를 눌러도 되돌리기가 돌지 않는다.
- **F2. 고침. 화면과 실제를 맞췄다.** 계약의 규칙(`prefix`는 언제나 1초 대기)을 지키는 쪽으로 맞췄다.
  - `registration`의 안정 정렬 열쇠를 (키의 수, 위 문맥 수)로 바꿨다. 그래서 모든 chord가 모든 키 하나짜리 묶음 뒤에 등록된다.
  - 까닭: gpui는 접두부에 온전히 맞는 묶음이 chord보다 뒤에 등록되어 있을 때만 chord의 대기를 버린다(`binding_ix > ix`). chord가 늘 뒤에 있으면 그런 일이 생기지 않는다.
  - 결과: 문맥과 깊이, 행의 차례에 상관없이 대기하고, 1초 뒤나 맞지 않는 키가 오면 짧은 쪽이 한 번 돈다.
  - 같은 키의 묶음은 키의 수가 같아서 한 문맥 안의 차례(`overridden`·`same-key`)와 같은 요소에서의 `EditorMenu`·`FindQuery` 우선은 그대로다.
  - 새 상태 낱말은 없다.
  - 문서: `hbs_keymap.md` 9.1(등록하는 것과 그 차례)과 10절(「화면과 실제가 같다」), `ux.md`의 기본 표 절, `hbstudio.md`의 KEY-C 절, 코드 지도.
  - 시험(경우마다 하나, 시한은 `advance_clock`):
    - 같은 문맥, 짧은 쪽이 뒤 행: `a_later_key_on_a_chords_prefix_waits_for_the_chord`(`Shell`의 사용자 `ctrl-k` 대 `ctrl-k ctrl-s`).
    - 짧은 쪽이 깊음: `a_shell_chord_on_an_editor_keys_prefix_waits_in_the_editor`(`Shell`의 `ctrl-f ctrl-x` 대 `Editor`의 `ctrl-f`).
    - chord가 깊음: `an_editor_chord_on_a_shell_keys_prefix_waits_in_the_editor`(`Shell`의 `ctrl-k` 대 `Editor`의 `ctrl-k ctrl-d`).
  - 잠긴 키는 여전히 어느 차례의 접두부도 아니다.
  - KEY-G3의 잠긴 키 시험은 이제 `prefix.keymap.toml`에서도 대기를 단언한다(건너뛰던 조건을 뺐다).
- **F3. 고침. 메뉴 키 글자의 시험이 없던 것.**
  - 시험: `the_context_menu_shows_the_registered_keys`.
  - 키 파일이 없을 때 문맥 메뉴 클립보드 항목의 키는 기본 키다.
  - 키 파일을 다시 읽은 뒤에는 잘라내기가 사용자 키 `Ctrl+Alt+X`를 보인다. 복사는 `ctrl-c`를 없앴으므로 남은 기본 키 `Ctrl+Insert`를 보인다.
- **F4. 고침. 잠긴 키 시험의 메뉴 상태.**
  - `the_locked_key_runs_once_while_the_editors_menu_is_shown`이 완성 목록을 실제로 연다(주인의 `set_menu`, `MenuPurpose::Completion`). 그 뒤 문맥 메뉴로도 본다.
  - 두 상태 모두 `press_locked`를 쓴다: 잠긴 키 한 번, 그리고 `ctrl-k` 대기 뒤 한 번. 메뉴는 그대로 남는다.
  - `hbstudio.md`의 시험 설명을 시험과 맞췄다.

## 수용 기준별 근거
- 1회차의 근거는 그대로다.
- 시험 결과: `key_g1`·`key_g2`·`key_g3`·`fx_auth` 46개가 통과했다.
- 변이 확인:
  - 진 묶음 걸러내기를 빼면 F1 시험이 실패한다.
  - 정렬에서 키의 수를 빼면 F2의 두 시험(같은 문맥, 짧은 쪽이 깊음)이 실패한다. chord가 깊은 경우는 위 문맥 수 정렬만으로도 지켜진다.

## 설계 결정과 이유
- **F2는 등록을 계약에 맞췄다.** 실제 규칙을 계약에 적는 길은 버렸다. 그 규칙(어느 쪽이 뒤에 등록되었는가)은 행의 차례와 문맥의 깊이에 따라 갈려서 사람이 예측하기 어렵다. 지금의 계약 문장과 키 편집기의 `키 겹침(대기 1초)`를 그대로 참으로 만드는 쪽이 정직성 1·6에 맞다.
- **F1은 등록에서 막았다.** 위젯 쪽에서 놓아 보내기를 막는 길은 버렸다. 그렇게 하면 원시 키 리스너로 가는 길이 바뀐다. "보이는 표가 등록된 표다"(9.1)와도 이쪽이 맞는다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 등록 규칙을 넓혔다: 진 묶음은 빼고, (키의 수, 위 문맥 수)로 정렬한다. `hbs_keymap.md` 9.1·10절에 적었다(판정 J168이 허락한 계약 변경).
- 1회차에서 남은 것은 그대로다: `requirements.md`의 ACC-7.21 상태 칸은 범위 밖이고, 실제 키보드와 한글 입력기의 확인은 소유자 확인이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- 안전 렌즈가 다시 볼 곳:
  - `crates/hbstudio/src/assembly_keys.rs`의 `registration`(진 묶음 걸러내기와 정렬 열쇠).
  - `crates/hbstudio/tests/key_g3/fix1.rs`.
  - `crates/hbstudio/tests/key_g3/locked.rs`(`press_locked`, 메뉴 상태).

REPORT KEY-G3 e66a5f2b16b63cfc7f4729e469c308e11b93f6a8 gate=PASS

## main 합침 (주도 세션 기록)
- main a56b2e76을 합침(ca469ce8, 충돌 없음). 범위 파일의 base를 a56b2e76으로 옮김. 에이전트의 자기 gate PASS.
- REPORT KEY-G3 ca469ce8dcf9eb95494a9343c5feafcab9eb7c68 gate=PASS
