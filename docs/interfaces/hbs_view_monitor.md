# hbs_view_monitor · 모니터

station이 발행한 역할별 읽기와 콘솔을 받는다. 고정 높이 가상 목록의 각 행은 값·출처·원천·시계·나이를 가진다. 기록의 누락은 띠의 끊김이다. 수동 요청은 현재 연결과 역할을 고르고 엔진이 답한 때의 결과를 표시한다.

끝점의 입력 폼과 읽기 목록은 현재 레지스트리의 타입 판과 멤버 선언을 사용한다. 타입이 레벨로 선언한 읽기만 띠로 그리며 단위·원천·시계가 달라지거나 같은 연결의 배치가 유실되면 두 값을 잇지 않는다. 나이는 기준 관찰 시각과 시계 이름을 함께 표시한다. 요청은 사람이 고른 종류와 멤버, 타입으로 읽은 인자, 연결 관찰 판, 정지 토큰 또는 기록 폴더를 가진다. 직접 고른 끝점은 승인된 세션 바인딩을 그대로 쓴다. [수동 세션 손 대화록](../../fixtures/s5/control/manual-scope.transcript)

### 화면 언어 (S7-LANG3)

수동 조작 폼의 거절 이유(`StationError::reason_in`), 벤치 상태(`BenchSnapshot::status_in`), 벤치 오류(`BenchFault::description_in`), 요청 거절(`StationError::message_in`)은 화면 언어로 보인다.

한국어를 고르던 기본을 지운 뒤(S7-LANG4): 마지막 수동 기록 줄의 결과 낱말은 `manual_outcome_in(창의 언어, …)`이다(전에는 언제나 한국어였다). 한계 수량의 읽기 실패는 `QuantityParseError::message_in`, 입력 거절은 `InputError::message_in`의 창의 언어다.

### FX-UI2b · 벤치 상태의 아이콘 (판정 96, FR-UXB-10)

수동 조작 폼의 벤치 상태 줄은 키트의 상태 라벨이고 아이콘은 `BenchSnapshot::status_severity`(계약 37)를 따른다. 시험: `tests/form/controls.rs`의 `the_form_bench_state_has_the_icon_of_its_state`.

### FX-UI2d · 보낼 수 없는 값 (판정 96 9절, FX-UI1b 요청 3)

통신이 실을 수 없는 값(`manual_argument`의 `hbs_wire::WireError`. 그 `Display`는 영어뿐이다)은 창의 언어로 `<인자> · 보낼 수 없는 값(<코덱의 철자>)` / `<argument> · Value cannot be sent (<spelling>)`이다. 직접 고른 끝점의 한계는 `한계 수량 <글> · 보낼 수 없는 값(…)`이다. 철자는 그 고장의 `Debug`다. 시험: `tests/form/controls.rs`의 `a_value_the_wire_cannot_carry_is_said_in_the_windows_language`.
