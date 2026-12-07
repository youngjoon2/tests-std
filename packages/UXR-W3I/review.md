# UXR-W3I 검토
- reviewed_commit: 0e803a6ffa927763590911a9938e141078b4a616 | base: 913e3dfc650366b48a95790273a5b55d19c4e089 | verdict: PASS

## 수행한 검증
- `brief.md`, `scope.txt`, `report.md`, AGENTS.md(Rev 24)를 읽고 `git diff 913e3dfc6...0e803a6ff`(51개 파일)를 끝까지 읽었다. cargo와 gate는 돌리지 않았다(지시대로). gate PASS는 보고의 요약부를 따른다.
- 계약 대조: requirements.md의 DUT-12·ACC-7.43, ux.md 2.3 「무인 실행 허가의 목록」, hbs_wire.md 「UXR-C4」의 「허가: `permit.manage`」, hbs_station.md 「계약 변경 UXR-C4」.
- 안전 렌즈(brief의 「별도 검토의 초점」)로 코드 길을 따라갔다.
  - 거두기의 호출처: `PermitRequest::Revoke`를 만드는 곳은 `crates/hbstudio/src/assembly_w3i.rs`의 `permits_answer` 하나뿐이고, 셸 물음 `hbstudio.permits.revoke`의 답 1에서만, 물음을 연 뒤 넣은 `asking` id로만 보낸다. 물음은 `ModalSpec::bilingual(..., 0, 0)`(처음 포커스·Escape 모두 [취소]). 셸의 층이 하나라(`open_prompt`가 `OverlayOpen`으로 거부) 물음이 열린 동안 목록을 다시 띄워 둘째 물음으로 `asking`을 바꿔치는 길이 없다.
  - AI 통로: `hbs_wire::operate::OPERATIONS` 35개에 명령 실행이나 물음 답하기 도구가 없다(이름 전수 확인). 키: 거두기는 명령이 아니고 `COMMAND_KEY_POLICIES`에 행이 없다. 목록을 여는 `hbstudio.bench.permits`는 자유지만 여는 것뿐이다.
  - 거둔 허가로 무인 실행이 시작되지 않음: 무인 실행은 `bench/execute.rs`가 시작 때 `MachineStore::read_permit`으로 저장소를 직접 읽고(캐시 없음), 없으면 장비를 열기 전에 `permit-missing`. 대화형 세션(엔진 호스트)은 허가 없이(`permit: None`) 돌아 거두기와 무관하다.
  - 숨기거나 지어내지 않음: 호스트는 `read_permits`로 파일 전체를 차례대로, 만료된 것까지 싣는다. 만료 여부는 `listed_utc`가 있을 때만 있고 코덱이 어긋난 몸을 양쪽에서 거절한다. 스테이션은 답 전 `listing: None`(빈 목록 아님), 보낸 것만으로 목록을 바꾸지 않는다. 뷰는 저장소 오류를 `쓸 수 없음(PC 저장소: …)`로 보인다.
  - 다른 허가를 건드리지 않음: `revoke_permit`은 먼저 읽어 없는 id면 아무것도 만들거나 쓰지 않고, 쓰기 거래(try_lock) 안에서 그 위치 하나만 `remove`한다. 발급과 달리 만료된 것을 정리하지 않는다. 읽기와 잠금 사이에 사라진 id는 `Conflict`. 다른 저장 파일은 열지 않는다(writer를 열지 않음).
  - 호스트: `permit.manage`는 벤치 일꾼을 거치지 않고 제어 루프에서 답한다. 무장·연결·유휴 한계·실행 상태에 닿는 코드가 없다. 벤치 제어가 없는 연결은 `unsupported`.
- 계층: 뷰는 hbs_station·hbs_ui·hbs_schema만 쓰고, 스테이션은 engine_client로만 엔진에 닿으며, 저장소 쓰기는 hbs_cli(호스트)만 한다. render 안에서 IO·해석·정렬이 없다(글은 스테이션 사건과 언어 바뀜에서 짓고, 행은 `VirtualList`).
- 범위: 바뀐 경로가 모두 `path` 줄 또는 `protected` 두 줄(`tools/policy/wire-fields.txt`, `wire-keys.txt`) 안이다. private 값 없음(`EXAMPLE0001`, `example_*`, 꼴만 맞춘 다이제스트).

## 수용 기준 대조
1. ACC-7.43 문장마다:
   - 살아 있는·만료된 허가를 `hbs permit list`의 낱말로, 읽은 시각: `hbs_view_bench` `a_permits_row_is_the_line_of_hbs_permit_list`, `the_list_shows_the_engines_read_and_a_revoke_asks_first`, app `a_person_revokes_a_permit_from_the_list_behind_the_shells_question`(머리 `2개 · … UTC에 읽음`, 만료된 행). 충족.
   - [거두기] → 확인 창, [취소] 처음 포커스, 확인 전 `revoke` 없음: app 시험(spec `(0,0)`, 제목·줄·글·단추, Escape 뒤 일지의 요청 수 1 그대로), view 시험(누름이 사건만 냄). 충족.
   - 답 전 행이 남고 답의 목록이 화면을 바꿈: station `only_the_engines_answer_changes_the_list_and_a_revoke_disarms_nothing`, view 시험(기다리는 행 낱말), app 시험. 충족.
   - 없는 id의 거부와 이유: hbs_cli 단위·프로세스 시험, hbs_wire 대화록 시험, view `a_refusal_and_a_store_fault_are_said_with_their_reason`, app 시험(`이유 · 허가 example_permit 없음`, 행 남음). 충족.
   - 거두기 뒤 무장 그대로: station 시험(관찰·연결·발급 목록), hbs_cli `only_human_approval_…`에 더한 몫(실제 호스트에서 무장한 벤치의 허가를 거둔 뒤 `bench.keep`이 `armed`). 충족.
   - 조작 통로에 도구 없음(`unknown_tool`): hbs_wire `no_tool_lists_or_revokes_a_permit`. 충족.
   - 그 허가 하나만 지우고 다른 저장 파일 바이트 그대로: hbs_machine_store `revoking_a_permit_removes_that_one_and_writes_nothing_else`, hbs_cli `the_host_lists_the_permits_and_revokes_the_one_asked_for`. 충족.
2. 안전: 거둔 허가로 무인 실행 거절 `a_revoked_permit_no_longer_starts_an_unattended_run`(실제 stdio 호스트로 거둔 뒤 `hbs run --arm`의 `permit-missing`, 잠금 없음), 다른 허가 보존(위 둘), [취소] 무변경(app 시험), AI 통로 없음(위), 키 없음 `no_command_and_so_no_key_revokes_a_permit`(F2 참고). 충족.
3. 전송: `the_permits_are_listed_and_one_revoked_with_their_bytes`(손 바이트 ↔ 손 값 왕복), `the_permit_answer_keeps_its_expiry_state_with_its_moment`, 메서드 표, engine_client 재생 시험(일지가 대본과 같음). 손 기준은 손으로 쓴 값이고 시험 대상이 만든 것이 아니다. 충족.
4. 새 글 두 언어 짝, 새 시험마다 잡을 변이가 doc 주석과 보고에 있다. 충족(언어 원본·전수 시험 통과는 gate 출력에 기댐).
5. gate PASS: 보고의 요약부.

## 결함
F1 [경미] `crates/hbstudio/src/assembly_w3i.rs` `list_permits`, `permits_station_changed`. brief 목표 1 「읽지 못하면 `쓸 수 없음(이유)`」, AGENTS 2절 7.
   실패 방식: 엔진 세션이 `Ending`이나 `ControlEnded`일 때 목록을 열거나 [새로 고침]을 누르면 `_` 갈래로 `wanted`만 세우고 아무것도 보내지 않으며 알림도 없다. 그 뒤 세션이 `Ended`가 되면 `wanted`를 조용히 내린다. 세션이 `Ready`가 되기 전에 끝난 경우도 같다. 이때 대화 상자는 머리 `이 PC의 무인 실행 허가 · 알 수 없음`만 보이고 실패 줄이 없다. [새로 고침]을 눌러도 보이는 변화가 없다. 빈 목록이나 0으로 보이지는 않아 안전 문제는 아니다. 기대: 읽지 못한 까닭이 목록 안에서 `쓸 수 없음(이유)`로 보이거나 알림으로 나온다.

F2 [경미] `crates/hbstudio/tests/uxr_w3i/mod.rs` `no_command_and_so_no_key_revokes_a_permit`. 12절, 새 시험이 이름 붙인 변이를 잡아야 한다.
   실패 방식: id에 `permit`이나 `revoke`가 든 행만 거른다. 다른 이름으로 거두는 명령(예: `hbstudio.bench.withdraw_grant`)을 카탈로그에 더해도 시험은 통과한다. 이름 붙인 변이 「거두기 명령을 카탈로그에 더함」은 그 이름일 때만 잡힌다. 실제 보장은 구조다: `PermitRequest::Revoke`를 만드는 곳이 물음의 답 하나뿐이라는 것이고, 그것을 지키는 시험은 없다.

## 계약의 문제
- hbs_station.md 「계약 변경 UXR-C4」의 코드 블록은 `StationSnapshot::permit_listing`이라고 적는데, 구현과 이 꾸러미 절은 `BenchSnapshot::pc_permits: PcPermits`다(범위 밖 `hbs_view_run`의 시험이 `StationSnapshot`을 글자 그대로 짓는다는 이유). 뜻(답 전 None, 세션 교체에도 남음, 기다림·실패·거둔 id)은 계약과 같고 보고의 「문서에 고칠 것」에 적혀 있다. 같은 문서의 두 절이 다른 자리를 말하므로 주도 세션이 계약 블록을 고칠지 판정해야 한다.
- hbs_cli가 붙이는 새 거부 글 셋(`허가 목록은 허가 id를 받지 않음` 같은 것)과 ` · 거둠`, `허가 요청 번호를 모두 사용함`은 ux.md 3절과 용어집에 아직 없다(보고의 리드 요청 1).
- 뷰가 저장소 오류를 가리는 규칙은 「이유가 붙고 세부가 `permit_unknown`도 `bench_request_refused`도 아닌 거부」라는 호스트 쪽 관례에 기댄다(hbs_cli.md에 적힘). 호스트가 뒤에 이유 붙은 다른 거부를 더하면 그것도 `PC 저장소`로 보이게 된다. 지금 코드에서는 맞다.

## 확인하지 못한 것
- cargo와 gate를 돌리지 않았다. 시험 통과는 보고에 기댄다.
- GUI 실물(긴 행의 줄임, 확인 창의 모습과 실제 포커스 그림)은 찍지 않았다(보고의 이유). ACC-7.51 소유자 확인 몫이다.
- DUT-12의 「진행 중인 실행을 멈추지 않는다」를 직접 보는 시험은 없다. ACC-7.43은 무장 상태만 요구한다. 코드로는 무인 실행이 별도 `hbs run` 프로세스이고 시작 때만 허가를 읽으므로 거두기가 닿는 길이 없다.
- 보고에 적힌 `fx_simmon` 시험의 부하 흔들림은 이 변경과 무관해 보이지만 재현하지 않았다.

REVIEW UXR-W3I 0e803a6ffa927763590911a9938e141078b4a616 verdict=PASS
