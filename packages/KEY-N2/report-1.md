# KEY-N2 보고
- rev: 24 | package: KEY-N2 | status: done
- branch: pkg/KEY-N2 | commit: 4e33301ab59f7f80810cc2d692a8fc825617c648 | gate: PASS

> 주도 세션이 옮김(요약).

- **구현.** `patch_append_row`, `patch_remove_row`, `patch_set_row_value`. 기존 연산의 동작은 그대로이고, `PatchError`의 갈래도 더하지 않았다.
- **시험.**
  - 손 바이트 `tests/rows`: `mixed.keymap.toml`의 LF·CRLF·끝 줄바꿈 없음·BOM판, 끝의 꼴 열하나
  - 속성 `every_row_patch_of_a_generated_document_is_exact`(256건): 바이트까지 맞는다.
  - 국소성 시험 둘을 넓혔다.
  - 거부 다섯 갈래
  - 변이 하나를 실제로 돌려 확인했다.
- **42.1 읽기.**
  1. 뒤 머리 아래에 부분이 있는 행은 지우지 않고 `NotATable`이다.
  2. 갈래의 차례.
  3. 「표의 배열」의 뜻.
  4. 빈 줄은 늘 하나를 더한다. 그래서 지우고 다시 더하면 빈 줄이 쌓인다.
  5. 이름과 키의 쓰기.
- **요청.**
  - `layers.json`의 `knowledge-files-digest`에 새 뿌리 함수 셋을 넣어 달라.
  - 42.1을 확인해 달라.

REPORT KEY-N2 4e33301ab59f7f80810cc2d692a8fc825617c648 gate=PASS
