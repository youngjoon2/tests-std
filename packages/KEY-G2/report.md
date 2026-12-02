# KEY-G2 보고 (수정 회차 1)
- rev: 24 | package: KEY-G2 | status: done
- branch: pkg/KEY-G2 | commit: 3bf25401eecd5cc1cedccfd29348e3263e34bcef | gate: PASS

## 변경 요약

판정 J159의 결함 여섯과 문맥 없는 행을 모두 고쳤다. 이의는 없다.

- **F1. 잠긴 키 시험을 가로채기가 키를 멈추는 모든 상태로 넓혔다.**
  - 상태는 넷이다: 녹화 창(녹화 칸, [받기], [취소]), [키로 찾기] 중인 검색 칸, [모두 기본값으로]의 물음.
  - 뷰 수준: `the_locked_key_reaches_its_binding_in_every_state_that_takes_keys`. `HbsSettings`에 묶은 탐침으로 센다.
  - 앱 수준: `the_locked_key_runs_once_in_every_state_of_the_key_editor`. 실제 `MakeSafe`로 센다.
  - 변이 확인: 검색 갈래에서 `|| locked`를 빼면 뷰 시험이 떨어진다(hits 0).
  - 범위를 `hbs_view_settings.md`(「수정 회차 1」 1)와 `ux.md` 11에 적었다.
- **F2. 행을 자리 번호가 아니라 내용으로 알아본다.**
  - 새 `hbs_workspace::RowId`는 자리에 더해 종류와 `key`·`action`·`context`의 원문을 담는다. `RemoveRow`와 `SetRowKey`가 이것을 싣는다.
  - 그 자리에 같은 내용의 행이 없으면 `Keymap::write`가 `RowChanged`로 거절한다. `edited_rows`도 같다.
  - 뷰도 미리 막는다.
    - 녹화 중에 입력이 바뀌어 겨누던 사용자 행이 그대로 없으면 녹화 창을 닫는다.
    - 목록이 아직 앞 파일의 행을 보이는 동안의 행 명령은 쓰지 않는다(`row_still_there`).
    - 두 경우 모두 배너에 `저장하지 못함: 행이 바뀌어 다시 고르기`를 보인다.
  - 시험: 작업공간 `a_row_named_before_the_file_changed_is_not_written`, 뷰 `a_row_changed_by_a_read_is_not_written`, 앱 `a_recording_of_a_row_the_read_changed_writes_nothing`. 앱 시험은 검토가 적은 그 경로다: 녹화 중 다시 읽기 뒤 [받기].
- **F3. 한도를 넘는 쓰기는 쓰기 전에 거절한다.**
  - 행 수: 편집마다의 판정 뒤, 쓰기 뒤의 행 수가 2048을 넘으면 곧바로 `TooManyRows`다.
  - 바이트 수: 배경에서 패치한 뒤 저장 앞에 본다. 1 MiB를 넘으면 쓰지 않고 `Stored::No(WriteRefusal::TooLarge)`다. `TooLarge`는 새 갈래다.
  - 거절 차례를 `hbs_workspace.md`에 적었다. 시험: `a_write_over_the_limits_is_refused`.
- **F4. `SetRowKey`와 잠긴 키 `Unbind`의 판정 시험을 더했다.**
  - `SetRowKey`: 잠긴 키(첫째·둘째 자리)와 부품 키를 거절한다.
  - 잠긴 키의 `Unbind` 셋(안전 동작의 문맥 없음·`Settings`, 다른 동작)을 거절한다.
  - 시험: `a_new_key_and_an_unbind_of_the_locked_key_are_judged`.
- **F5. 곧바로 거절된 쓰기의 이유가 설정 창에도 보인다.**
  - 조립이 알림과 함께 `SettingsView::key_write_refused(words)`로 그 이유를 편집기에 준다.
  - 편집기는 다음 쓰기를 청할 때까지 배너로 보인다.
- **F6. 쓰기 실패의 세부를 설정 파일과 같은 꼴로 보인다.**
  - `KeyEditorInput.write_failure`(`Keymap::write_failure`)로 걸음과 남은 임시 파일을 보인다(`write_failure_text_in`).
  - `PatchError`는 Debug 글 대신 고정 낱말이다: `여기서는 고칠 수 없음`, `행을 찾지 못함`, `항목이 이미 있음`, `읽은 내용과 맞지 않음`.
  - 한도의 낱말: `키 파일이 너무 큼: …`, `행이 너무 많음: …`.
  - 시험: `refusals_failures_and_a_whole_row_are_said`.
- **문맥 없는 행의 [키 없애기].** 문맥 없는 사용자 행을 고르면 단추 아래에 `행 전체가 지워짐: 모든 문맥({문맥들})의 키`를 미리 보인다. 같은 시험이 본다.
- **새 main 병합.** b5cd2fac를 합쳤다(4841b0e7). 충돌은 `docs/interfaces/hbs_workspace.md` 하나였고 두 쪽(KEY-G2 절, CALC-G 절)을 다 살렸다. KEY-G2 절들은 `Keymap` 절 아래로 옮겼다.
- **문서:** `hbs_view_settings.md`(「꾸러미 KEY-G2 수정 회차 1」), `hbs_workspace.md`(「KEY-G2 수정 회차 1」), `ux.md` 11.

## 수용 기준별 근거
- 1회차의 근거는 그대로다.
- 판정마다의 시험은 위 변경 요약에 적었다.
- 시험 결과: 작업공간 keymap 13개, 뷰 keyboard 14개, 앱 key_g2 8개와 one_language가 통과했다.

## 설계 결정과 이유
- **행의 이름은 원문으로 견준다.** `RowId`는 자리에 더해 칸의 원문을 싣는다. 같은 자리에 다른 동작의 행이 오면 거절한다. 원문이 같으면 같은 행으로 본다.
- **뷰와 모델이 따로 확인한다.**
  - 뷰가 먼저 막아서, 녹화 창이 사라진 행에 키를 받지 않는다.
  - 모델이 그 확인을 다시 하므로, 뷰가 낡은 입력을 쥔 사이에도 쓰지 않는다.
- **바이트 한도는 배경에서 본다.** 패치한 뒤에야 크기를 알기 때문이다. 그래서 곧바로 거절하지 못하고 `stored`로 알린다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- `WriteRefusal`에 갈래 `TooLarge`를 더했다(설정에서는 나오지 않는다).
- `KeymapWriteError`에 `RowChanged`와 `TooManyRows`를 더했다.
- 소유자 확인 필요는 1회차와 같다: 실제 키보드의 녹화와 시스템 키, 한글 입력기, 실물 모양.
- **디스크 여유.** gate 중에 D: 드라이브 여유가 30 GB 아래로 내려가 clippy 단계가 `REFUSED`로 멈췄다. 내 worktree의 생성물만 지웠다: `target\debug\incremental`과 `target\debug\deps`의 오늘 이전 파일, 약 79 GB. 그 뒤 gate가 통과했다.

## 의존성과 lock 변경
없음. 1회차의 `hbs_keymap` 한 줄 그대로다.

## 리드에게 요청
- 1회차의 두 물음은 아직 판정을 기다린다.
  - `Alt+C`를 카탈로그 동작으로 올릴지.
  - F3의 행마다 미리 보이기를 위해 `hbs_files`에 함수를 더할지.
- 안전 검토가 다시 볼 곳:
  - `crates/hbs_workspace/src/keymap.rs`: `RowId`, `judge_edit`, `write`의 한도, `write_keymap`의 크기.
  - `crates/hbs_view_settings/src/view/keyboard.rs`: `set_keys`, `row_command`, `key_write_refused`.
  - `crates/hbs_view_settings/src/keys.rs`: `row_still_there`, `whole_row_words`, `key_write_failed_in`.

REPORT KEY-G2 3bf25401eecd5cc1cedccfd29348e3263e34bcef gate=PASS
