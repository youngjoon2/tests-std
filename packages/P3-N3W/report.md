# P3-N3W 보고 (주도 세션이 마지막 메시지를 옮김)
- rev: 25 | package: P3-N3W | status: done
- branch: pkg/P3-N3W | commit: 514844ab7523ce363636ac46cdde7af51822ae53 | gate: PASS

## 변경 요약
- **`hbs_wire`.** 묶음 E의 몸과 앞 묶음에 더한 멤버의 코덱(`src/bodies/session.rs`), `device::Method`의 갈래 다섯(`ALL` 24), 표지 인자 `ArgSlot`, 가림 목록의 `artifact_dir`.
- **받는 쪽의 거절.** 코덱이 새 멤버를 알게 되면 그것을 막던 「모르는 멤버」 거부가 풀린다. 그래서 어댑터, 시뮬레이터 호스트, 링크, `calc` 팩이 스스로 막는다(아래 표).
- **정책.** `wire-keys.txt`에 `basis`, `span`, `artifacts`, `sessions`, `secret`, `sensitive`. `wire-fields.txt`는 그대로다.
- **문서.** `hbs_wire.md`의 「P3-C2」, `hbs_adapter.md`, `hbs_link.md`, `hbs_cli.md`, `hbs_sim.md`.
- **이 꾸러미의 일이 아닌 고침 하나.** `hbs_cli`의 시험 `language_sources::grammar`의 손 목록에 두 항목(`hbs_sim`의 기존 글 둘이 동사인데 복수 명사로 읽힘).

## 수용 기준별 근거
1. `bundle_e::codec::every_variant_is_written_back_and_every_refused_one_names_its_member`(스무 줄의 왕복, 다섯 줄의 거부 멤버), `the_variants_mean_what_the_contract_says`.
2. `every_line_of_the_transcripts_is_written_back`.
3. `a_body_without_a_member_of_bundle_e_keeps_its_bytes`, `the_methods_of_bundle_e_follow_the_frozen_ones`. 앞 묶음의 손 기준 파일은 바꾸지 않았다. 동결 시험의 원본은 고쳐야 했다(「계약과 다른 점」 1).
4. 거절과 안전 계획.
   - 어댑터: `serving::every_request_of_a_session_is_refused_before_the_driver`, `serving::a_plan_that_stops_a_session_leaves_the_stored_plan_to_safe_and_eof`, `plans::a_plan_that_stops_a_session_is_refused_and_the_stored_plan_runs`.
   - 시뮬레이터 호스트: `bundle_e::every_request_of_a_session_is_refused`, `a_safe_plan_that_stops_a_session_is_refused_and_the_stored_plan_stays`.
   - 링크: `bundle_e::a_safe_answer_that_speaks_of_sessions_is_not_understood`, `a_plan_that_stops_a_session_is_not_sent`, `the_messages_of_bundle_e_reach_no_stream_and_no_request_goes_unanswered`.
   - 변이를 실제로 넣고 되돌림: 「막는 검사를 없앰」은 세 크레이트 모두, 「말없이 뺌」은 어댑터와 시뮬레이터 호스트에서 시험이 실패했다(링크에는 넣어 보지 않음).
5. `generated::bundle_e`(몸 열세 종류의 왕복), 멤버가 빠진 몸, 모르는 멤버와 철자, 글자마다 자른 줄, 다른 꼴의 멤버.
6. 핵심 gate PASS, `tools\test-gate.ps1` PASS(700).

## 설계 결정과 이유

| 받는 쪽 | 받은 것 | 답 |
|---|---|---|
| 어댑터 | 세션 시작 | `unsupported`(안전 전용은 `rejected`) |
| | 세션 갱신·읽기·정지 | `rejected` |
| | 세션 항목이 든 계획 | `unsupported`. 계획 전체를 거절하고 앞 계획이 남는다 |
| | `artifact_dir`이 든 호출 | `unsupported` |
| | 표지 인자가 든 호출 | `rejected` |
| 시뮬레이터 호스트 | 세션 시작 | `unsupported` |
| | 세션 갱신·읽기·정지 | `rejected` |
| | 세션 항목이 든 계획 | `rejected`. 앞 계획이 남는다 |
| | `artifact_dir`이나 표지 인자가 든 호출 | `rejected` |
| 링크 | `sessions`가 든 안전의 답, `basis`·`artifacts`가 든 호출의 답 | 통째로 알아듣지 못함 |
| | 보내려는 계획의 세션 항목 | 보내지 않고 오류 |
| | `artifacts`가 든 명령의 답 | 알아듣지 못함 |
| | 표지 인자가 든 콜백 | `invalid_body`로 거절 |
| `calc` 팩 | `artifact_dir`이나 표지 인자 | `rejected` |

- 오류 종류: 세션 메서드는 계약의 종류. 세션 항목이 든 계획은 계약이 종류를 정하지 않아 코덱이 그 멤버를 몰랐을 때와 같은 종류.
- 어댑터의 처리 차례: 계약의 표대로 `SessionStop`을 넣음. 지금은 거절만 하므로 장비 IO에 닿지 않는다.
- 쓸 때의 거부: 계약이 읽기와 쓰기 모두라고 한 것은 `session_id`뿐이나 `seq` 0, `sha256`의 꼴, 겹친 `name`도 쓸 때 같은 `WrongType`.
- 빈 `values`는 쓰지 않는다(`Unencodable`). 받은 `{}`는 빈 목록으로 지닌다.
- `secret`과 `sensitive`가 함께 온 인자는 `secret`으로 거부. `SecretMarker`를 `hbs_wire::session`에서도 내보냄.

## gate 출력
```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)

[test-gate] PASS (700 passed, 0 failed)
```

## 계약과 다른 점, 남은 것
1. **동결 시험을 고치지 않고는 컴파일되지 않는다(수용 기준 3의 글자와 다름).** 구조체에 필드가 늘고 `args`의 원소 타입이 바뀌어 시험의 구조체 글과 값 꺼내기를 고쳤다. 그 밖에 셋: `hbs_wire/tests/pin`의 가림 목록에 `artifact_dir`, `hbs_wire/tests/bundle_c`의 `Method::ALL[13..]`를 `[13..19]`로, `hbs_adapter/tests/contract`의 메서드 표에 다섯 줄과 `SessionStop` 차례.
2. `device.session_event`의 받는 분류는 링크에서 아직 `Lossy`다. 계약은 Normal이다. P3-N4의 몫으로 둠.
3. 시험이 없는 가지: `hbs_driver_std`와 `hbs_adapter::debugger`의 표지 거부(어댑터 런타임이 먼저 막아 제품에서 닿지 않음).
4. 가림의 본문 `redact`는 골격 그대로(P3-N4).

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. `hbs_cli`의 `the_english_templates_say_one_in_the_singular`의 손 목록 둘. 2. `wire-keys.txt`의 `session`은 5단계의 주석이 넣지 말라고 적어 넣지 않음. 3. 코드 지도(범위 밖): `hbs_wire/src/bodies/session.rs`와 새 시험 파일.

REPORT P3-N3W 514844ab7523ce363636ac46cdde7af51822ae53 gate=PASS
