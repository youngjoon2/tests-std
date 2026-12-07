# P3-N3W 검토
- reviewed_commit: 514844ab7523ce363636ac46cdde7af51822ae53 | base: d0e0a162353de4d22062f801fa81858b84dcacb0 | verdict: PASS

## 수행한 검증
- `git diff base...514844ab7`(73개 경로)를 읽고 `hbs_wire.md` 「P3-C2」, `hbs_adapter.md`·`hbs_link.md`·`hbs_cli.md`의 「P3-C2」, `fixtures/s15/bundle_e/`와 견주었다. worktree의 HEAD가 보고된 커밋이고 작업 트리는 깨끗하다. cargo와 gate는 돌리지 않았다. `target\gate\core.log`와 `test-gate.log`의 마지막 줄이 보고와 같고, 새 `bundle_e` 시험들이 core.log에 `ok`로 있다.
- **초점 1, 동결된 바이트: 바뀐 곳을 찾지 못했다.** 더한 필드는 모두 `Option`이고 `None`이면 아무것도 쓰지 않는다. `ArgSlot::Value`는 앞의 `ArgValue` 쓰기를 그대로 부른다. `Method::ALL`의 앞 열아홉, `PROTOCOL`, 손 기준 파일은 그대로다(diff에 `fixtures/` 없음). 고친 기존 시험은 새 필드의 `None`, `.into()`, 값 꺼내기와 보고가 이름 든 셋뿐이고, 기대 바이트를 바꾸거나 단언을 약하게 한 곳은 없다.
- **초점 2, 세션을 모르는 쪽의 안전 계획: 잘못 실행할 길을 찾지 못했다.**
  - 어댑터: 계획이 저장되는 길은 `SavedPlans::store` 하나(`workers.rs`의 `Operation::Store`)이고 첫 검사가 세션 항목을 통째로 거절한다. 드라이버의 `validate_safe_plan`과 `safe_item`은 그 뒤에만 불린다. `device.safe`와 EOF가 읽는 것은 저장된 계획뿐이다. `session_id`가 `null`, 빈 글, 수, 65바이트이거나 키가 겹치면 코덱이 거부해 동작 항목으로 읽히지 않는다.
  - 시뮬레이터 호스트: `safe_plan`이 항목마다 먼저 보고, 저장은 모든 항목이 지난 뒤다.
  - 링크: 바깥 계획을 받는 길은 `EndpointHost::control`의 `ControlRequest::SafePlan` 하나다. 나머지 세 곳(`session.rs`, `host.rs`, 적합성)은 `session_id: None`으로 짓는다.
  - 받는 답: `SafeDone`, `Invoked`, `Finished`를 읽는 자리를 모두 찾아보았다(`reply.rs` 셋, 적합성 넷, `command/process.rs`). 새 멤버를 말없이 버리는 자리는 없다.
- 계층과 정직성: 전송 필드 이름은 `hbs_wire`에만 있다. 이유 없는 `allow`, 삼킨 오류, 기본값 채우기, 재시도가 없다. 보호 경로는 `wire-keys.txt`만 바뀌었고 범위 파일이 허락한다. private 값 없음.

## 수용 기준 대조
1. 충족. `every_variant_is_written_back_and_every_refused_one_names_its_member`(왕복 스물, 거부 다섯의 멤버). 변이: 멤버의 쓰는 차례를 바꿈, `digest`가 대문자를 받음. 왕복이 못 잡는 멤버 뒤바꿈은 `the_variants_mean_what_the_contract_says`가 잡는다.
2. 충족. `every_line_of_the_transcripts_is_written_back`. 변이: 가림 목록에서 메서드 하나를 뺌(`places == 3`).
3. 충족. 「고치지 않고」의 글자와 다르지만 컴파일이 강제한 것이고 보고에 있다. `a_body_without_a_member_of_bundle_e_keeps_its_bytes`의 변이: `None`을 `null`이나 `[]`로 씀.
4. 충족. 어댑터 셋과 시뮬레이터 호스트 둘의 변이(검사 삭제, 항목 빼기)는 보고대로 잡힌다. 보고가 넣어 보지 않은 링크의 「말없이 뺌」도 잡힌다: 항목을 빼고 보내면 오류가 `Protocol`이 아니라 `Closed`다. 링크의 「요청마다의 거절」은 F3.
5. 충족. `generated::bundle_e`(몸 열세 종류), 빠진 멤버, 모르는 멤버와 철자. 잘린 줄은 F2.
6. 충족. 문서의 빈 곳은 F1.

## 결함
F1 [경미] `docs/interfaces/hbs_wire.md` 2절(65, 74, 77행). 수용 기준 6.
   실패 방식: 같은 코드 묶음의 `Invoke`와 `MASKED_TRANSCRIPT_FIELDS`는 새 꼴로 고쳤는데 `SafePlanEntry`, `Invoked`, `SafeDone`은 새 필드 없는 앞 꼴이다. 2절만 읽으면 `SafePlanEntry`에 `session_id`가 없는 것으로 보인다. 기대: 한 목록 안에서 이 꾸러미가 바꾼 구조체가 모두 코드와 같다.

F2 [경미] `crates/hbs_wire/tests/bundle_e/codec.rs`의 `every_beginning_of_a_line_is_refused`. 시험의 질.
   실패 방식: 앞 단언(`RawValue::from_string(cut).is_err()`)은 `serde_json`만 부르므로 이 저장소의 어떤 변이로도 실패하지 않는다. 잡는 것은 `mask_transcript_line`의 JSON 읽기뿐이고, 몸의 코덱(`Body::decode`)과 받는 쪽은 이 시험에 들지 않는다. 시험 글의 「Catches a reader that takes or panics on part of a line」이 실제보다 넓다.

F3 [경미] `crates/hbs_link/tests/bundle_e/mod.rs`의 `the_messages_of_bundle_e_reach_no_stream_and_no_request_goes_unanswered`. 수용 기준 4의 링크 몫.
   실패 방식: 요청 쪽의 단언은 `intake::received`가 `Received::Request`를 준다는 것뿐이다. 그 함수는 요청의 메서드를 보지 않으므로 묶음 E에만 닿는 변이가 없고, 호스트가 실제로 `unsupported`를 답하지 않아도 통과한다. 이름의 「no request goes unanswered」는 관찰하지 않는다.

## 계약의 문제
이 꾸러미의 결함이 아니다. 다음 조각(P3-N4) 전에 주도 세션이 정할 것이다.

1. **손 기준의 안전 답이 지금의 호스트 규칙으로는 「알아듣지 못함」이다.** `bench.transcript`의 `rpc:13` 답과 `variants.lines`의 `sessions`가 든 안전의 답은 `channels`에 `e1`/`e1`을 두 번 든다(`replay_abort`와 `bus_off`). 「P3-C2」는 `channels`가 동작 항목마다 하나라고 적는다. 그런데 `hbs_cli.md` 11.2절과 코드(`reply.rs`의 `each_once`, `safe_done`과 `session_safe` 둘 다)는 같은 끝점과 채널을 두 번 든 답을 통째로 알아듣지 못함으로 받는다. 그래서 `stopped_by` 동작과 채널의 안전 동작이 같은 채널이면, 장비가 둘 다 해냈어도 `device.safe`의 결과가 `unknown`이 된다. 이 꾸러미의 링크 시험은 채널이 하나인 `session.transcript`만 써서 드러나지 않았다.
2. **`SessionStop`이 진행 중인 일을 기다리는가가 정해져 있지 않다.** 계약은 차례(안전 다음, 일반보다 앞)만 정한다. `hbs_adapter/src/dispatch.rs`의 `next`는 `Normal`보다 앞선 것을 `ordinary_allowed`가 거짓일 때도 내준다. 그래서 `device.session_stop`은 진행 중인 IO와 대기 중인 안전화를 기다리지 않고 `Session::request`에 닿는다. 지금은 거절만 하므로 해가 없다. P3-N4가 여기에 장비 IO를 붙이면 진행 중인 IO와 겹치거나 안전보다 앞설 수 있다.
3. `device.session_event`의 호스트 받는 칸: `hbs_wire.md`는 Normal(손실 없음), 코드와 `hbs_link.md`의 「지금(P3-N3W)」은 `Lossy`다. 보고의 2번대로 P3-N4의 몫으로 본다. 그때 F3의 시험이 `Lossy`를 고정하고 있으므로 함께 바뀐다.

## 확인하지 못한 것
- 시험과 변이를 직접 돌리지 않았다. 변이의 판정은 코드를 읽은 것이다.
- core gate는 범위의 크레이트만 시험했다. 범위 밖 크레이트(`hbstudio`, `hbs_station` 등)의 컴파일과 시험은 병합 뒤의 전체 gate가 본다. 바뀐 구조체를 범위 밖에서 짓는 자리는 검색에서 나오지 않았다.
