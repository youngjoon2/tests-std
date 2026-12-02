# KEY-G2 보고
- rev: 24 | package: KEY-G2 | status: done
- branch: pkg/KEY-G2 | commit: 547fc6e4ba0f8f7456ea7eb6084f400d1b90546f | gate: PASS

> 주도 세션이 옮김(요약).

- **`Keymap::write`.** 편집 여섯(Bind, Unbind, RemoveRow, SetRowKey, ResetAction, ResetAll)이 있다.
  - 쓰기 전에 `check_candidate`로 판정하므로, 잠긴 키와 `키 없음`으로 가는 길이 없다.
  - 쓰기는 배경에서 하고, 마지막 바이트와 견준 뒤 행 패치로 쓴다.
  - `stored`·`changed_on_disk`를 더했다.
- **설정 창의 「키보드」 범주.** 가상 목록, 단추 넷, 배너, 녹화 창, 「모두 기본값으로」의 물음(기본은 취소).
  - 녹화 중에는 가로채기가 모든 키를 멈춘다. `ctrl-shift-f12`만은 잠긴 묶음으로 간다.
- **여는 길.** `Ctrl+K Ctrl+S`, 팔레트, Help 단추.
- **J153.** 실행 패널 단추의 키는 등록된 표에서 읽는다.
- **시험.**
  - 잠긴 키 (마)를 fixture 열여섯으로 본다. 변이 확인도 했다.
  - 쓰는 바이트를 손 기대와 견준다.
  - 미리보기의 행이 실제로 쓴 행과 같다.
  - render는 `Arc`를 나눠 쓴다.
- **판정 요청.** `Alt+C`를 카탈로그 동작으로 올릴지, 지울 수 없는 행을 행마다 미리 보일지.
- **안전 검토가 볼 곳.**
  - `keyboard.rs`의 `intercepted`·`record_key`·`accept_recording`·`close_key_dialog`·`keys_overlay`
  - `view.rs`의 `new`·`close`
  - `keys.rs`
  - `keymap.rs`의 `write`·`judge_edit`·`edited_rows`·`write_keymap`·`edit_bytes`·`finish_write`
  - `assembly_keys.rs`의 `push_keys`·`write_keys`·`show_key_editor`
  - 시험 셋

REPORT KEY-G2 547fc6e4ba0f8f7456ea7eb6084f400d1b90546f gate=PASS
