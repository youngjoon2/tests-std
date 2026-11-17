# P1 디버그 제안 계약 fixture

HC-231~235와 P1에서 손으로 옮긴 가짜 자료다. 실제 hilbench의 응답이나
클라이언트 출력을 수집하지 않았다. **제안 포함, 연동 미검증**이다.

- `debug-tools.json`: HC-232·233·235의 여섯 기능 도구 목록. property 내부는
  불투명 JSON Schema이며 클라이언트는 이름·properties·required만 확인한다.
- `debug-paused.json`: HC-232~234의 시작·제어·조회 공용 envelope. TC1·Seq1
  앞 진입 정지, 순번 1, 고정 경과 4200, 한도 600000, 검증됨/안 됨 breakpoint다.
  `StartOutcome::decode`, `GetJobOutcome::decode`, `DebugControlOutcome::decode`에
  MCP text carrier로 감싸 전달한다. `tests/debug_decode.rs`에 예가 있다.
- `debug-event-slot.json`: T091 이벤트 슬롯의 큰 정수 둘과 불투명 source_line을
  가진 공용 envelope다. MCP text carrier로 감싼 뒤 `DebugEventsOutcome::decode`에
  after_seq=0으로 넘긴다. `DebugEvent::slot()`은 TC `184467440737095516160`,
  Sequence `184467440737095516161`을 줄이지 않고 돌려준다. 없음·잘못된 값은
  `tests/debug_decode.rs`의 `event_slot_*` 손으로 쓴 응답 바이트에 있다.

숫자는 권장값이나 실제 장비 값이 아니다. 상대 트랙은 이 파일과
`tests/debug_decode.rs`의 오류·모르는 값 예를 창 없는 시험에서 사용할 수 있다.
대역은 이 fixture나 클라이언트 타입으로 응답을 만들지 않는다.
