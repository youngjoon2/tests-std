# KEY-G1 보고 (수정 회차 1)
- rev: 23 | package: KEY-G1 | status: done
- branch: pkg/KEY-G1 | commit: 5777c196e62330bf06049c8769f795dfe581eb9e | gate: PASS

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

- **F1·F2.** 다시 실행 표시는 실행 준비 하나의 값(`Extras::rerun`)이다. `advance`가 방금 구한 대상이 벤치이면 창을 연다. 남는 상태가 없다.
  - 시험: 패널 수준 하나, 앱 수준 둘(사람의 고르기, AI `choose_target`).
  - 변이 확인도 했다.
- **F3.** `EditorKeyFixed`. 글은 「이 판에서는 편집기 키를 바꿀 수 없음 · id · 키 · 문맥」이다. 사용자 파일 시험을 더했다.
- **F4.** `first_keys` → `StartError::Keymap`. 키, 팔레트, 단추 세 길을 시험한다.
- **F5.** 대기 중 표를 바꾸는 시험을 더했다.
- **F6.** 다시 읽은 표가 등록된 표와 같으면 거절을 지운다.
- **F7.** 셸 표의 id 결함이 시작 오류가 된다.
- **계약.** `KeysLost`의 길과 엔진 EOF 시험을 가리켰다.
- **새로 본 것.** 실행 패널 단추 이름에 키 글자가 상수로 박혀 있다(`Shift+F5`, `Ctrl+Shift+F5`).

REPORT KEY-G1 5777c196e62330bf06049c8769f795dfe581eb9e gate=PASS
