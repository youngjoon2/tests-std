# UXR-W3I 보고
- rev: 24 | package: UXR-W3I | status: done
- branch: pkg/UXR-W3I | commit: 0e803a6ffa927763590911a9938e141078b4a616 | gate: PASS

## 변경 요약
- **목표 1 (이 PC의 살아 있는 허가 목록).** 한 일: `벤치: 무인 실행 허가 목록`(`hbstudio.bench.permits`, 자유)이 셸 대화 상자 `hbstudio.permits`에 `PermitListDialog`를 열고 엔진에 `permit.manage` `list`를 청한다(세션이 없으면 열고 Ready에서 청함). 머리는 개수와 `{UTC}에 읽음`, 행은 `hbs permit list`의 사람용 줄과 같은 낱말, 만료된 허가도 보인다. 엔진이 시각을 주지 않으면 만료 여부는 `알 수 없음`, 저장소 오류는 `쓸 수 없음(PC 저장소: {이유})`. 근거: ux.md 2.3, hbs_wire.md 「UXR-C4」. 시험: `hbs_view_bench` permits 넷, `hbstudio` uxr_w3i, `hbs_station` permits 둘.
- **목표 2 (사람의 거두기).** 한 일: 행의 [거두기]는 사건만 내고, 조립이 목록을 내리고 셸 물음 `hbstudio.permits.revoke`(제목·행 줄·글, [취소]/[거두기], 처음 포커스와 Escape [취소])를 연다. 답 1만 `Station::request_permits(Revoke)`. 거두기는 명령이 아니라 키가 없고, AI 도구 표(35)에 허가 도구가 없다. 시험: app 시험(물음의 spec, Escape는 아무것도 보내지 않음, 일지), `no_command_and_so_no_key_revokes_a_permit`, `no_tool_lists_or_revokes_a_permit`.
- **목표 3 (`permit.manage`와 PC 저장소 지우기).** 한 일: `hbs_wire` `Method::PermitManage`와 `control::{PermitOperation, PermitAction, PermitReport, PermitEntry, PermitDevice, PERMIT_UNKNOWN}`, 코덱(`expired`는 `listed_utc`와 함께만). 호스트 `hbs_cli::permits::manage`는 제어 루프에서 곧바로 답한다(벤치 일꾼을 거치지 않아 연결·무장·실행 중에도 받고 바꾸지 않음). `hbs_machine_store::write::revoke_permit`는 허가 파일 하나에서 그 id 하나만 지우고, 없는 id는 아무것도 쓰지 않는다. `hbs_engine_client::BenchControl::manage_permit`. 손 기준 `fixtures/s16/control/permits.transcript`. 정책: wire-fields에 `permit.manage`, `listed_utc`, `permit_unknown`, wire-keys에 `expired`, `permits`, `revoked`.
- **목표 4 (계약 문서).** `hbs_machine_store.md`, `hbs_wire.md`, `hbs_cli.md`, `hbs_engine_client.md`, `hbs_station.md`, `hbs_view_bench.md`, `hbstudio.md`에 「꾸러미 UXR-W3I」 절, `fixtures/README.md`에 행 하나.
- **GUI 실물 확인.** 찍지 않았다. 장면 도구의 엔진(실제 `hbs.exe`)은 PC 저장소를 `hbs_files::app_places`의 제품 뿌리에서 읽는데, 장면 도구가 그 자리를 `target\` 아래로 쥐는지 확인하지 못했다: 허가 목록 장면은 실제 PC 저장소의 허가 파일을 읽을 수 있어(common.md 「앱의 자리」) 장면을 더하지 않았다. 창 없는 시험의 머리·행·실패 줄·물음의 spec으로 닫았고, 모습은 ACC-7.51 소유자 확인이다.

## 수용 기준별 근거
1. ACC-7.43 문장마다:
   - 목록이 살아 있는 허가와 만료된 허가를 `hbs permit list`의 낱말로, 읽은 시각과 함께: `hbs_view_bench` `a_permits_row_is_the_line_of_hbs_permit_list`(변이: 화면 낱말이 명령줄과 달라짐/만료 여부를 지어냄), `the_list_shows_the_engines_read_and_a_revoke_asks_first`(변이: 읽기 전 빈 목록), `hbstudio` `a_person_revokes_a_permit_from_the_list_behind_the_shells_question`(변이: 만료된 허가를 빼고 보임).
   - [거두기]가 확인 창, [취소] 처음 포커스, 확인 전 `revoke` 없음: app 시험(spec `(initial, cancel) == (0, 0)`, Escape 뒤 일지의 요청 수 그대로; 변이: 첫 답이 거두기, 목록에서 바로 보냄), view 시험(press가 사건만 내고 BenchBarrier에 호출 없음).
   - 답 전 행이 남고 답의 목록이 화면을 바꿈: `hbs_station` `only_the_engines_answer_changes_the_list_and_a_revoke_disarms_nothing`(변이: 보낼 때 행을 뺌), view 시험(기다리는 행 ` · 요청됨 · 엔진 응답 대기`), app 시험.
   - 없는 id의 거부가 이유와 함께: view `a_refusal_and_a_store_fault_are_said_with_their_reason`(변이: 거부를 거둔 것으로 보임), app 시험(`이유 · 허가 example_permit 없음`, 행 남음), `hbs_cli` 단위·프로세스 시험, `hbs_wire` 대화록 시험.
   - 거두기 뒤 벤치 무장 그대로: station 시험(관찰·연결·발급 목록 그대로; 변이: 거두기가 무장을 품), `hbs_cli` `only_human_approval_…`에 더한 몫(무장한 벤치에서 거둔 뒤 `bench.keep`이 `armed`; 변이: 호스트가 일꾼을 거쳐 `bench_connected`로 거부하거나 무장을 품).
   - 조작 통로에 거두기 도구 없음(`unknown_tool`): `hbs_wire` `no_tool_lists_or_revokes_a_permit`(변이: 허가 도구를 표에 더함).
   - 호스트가 그 허가 하나만 지우고 다른 저장 파일 바이트 그대로: `hbs_machine_store` `revoking_a_permit_removes_that_one_and_writes_nothing_else`(변이: 모두/다른 것을 지움, 만료된 것을 함께 정리, 없는 id에 쓰기), `hbs_cli` `the_host_lists_the_permits_and_revokes_the_one_asked_for`(변이: 다른 저장 파일 저장, 다른 순간으로 만료 판단).
2. 안전: 거둔 허가로 무인 실행 거절 `a_revoked_permit_no_longer_starts_an_unattended_run`(실제 stdio 소유자로 거둔 뒤 `hbs run --arm`이 `permit-missing`, 잠금 없음; 변이: 거두기가 저장소에 남김), 다른 허가 안 지움(위 둘), [취소]가 아무것도 바꾸지 않음(app 시험), AI 통로에 없음(위), 키로 거두는 길 없음 `no_command_and_so_no_key_revokes_a_permit`(변이: 거두기 명령을 카탈로그에 더함).
3. 전송: `hbs_wire` `the_permits_are_listed_and_one_revoked_with_their_bytes`(손 바이트 ↔ 값 왕복; 변이: 멤버 이름·차례), `the_permit_answer_keeps_its_expiry_state_with_its_moment`(변이: 시각 없는 만료 여부), 메서드 표 시험, `hbs_engine_client` `permits_are_listed_and_revoked_as_the_hand_transcript_writes_them`(변이: 다른 바이트의 요청, 벤치 제어 없는 엔진에 보냄). 앞 대화록은 그대로 통과(gate).
4. 새 글은 두 언어 짝이고 언어 원본·전수 시험(`hbs_cli` language_sources, `hbstudio` surface::one_language)이 gate에서 통과.
5. 핵심 gate PASS.

## 설계 결정과 이유
- **호스트는 `permit.manage`를 벤치 일꾼 밖에서 곧바로 처리.** 일꾼은 연결 중 `pack.manage`류를 `busy`/`bench_connected`로 거부한다. ACC-7.43은 무장 중 거두기를 요구하므로 제어 루프에서 짧은 파일 거래로 답한다(저장소는 try_lock이라 막히지 않음).
- **`revoke_permit`는 writer 없이 허가 파일만.** `read_permits`처럼 다른 파일의 결함이 거두기를 막지 않게 했다. 먼저 읽어 없는 id면 폴더·잠금 파일도 만들지 않는다.
- **스테이션 자리.** 계약은 `StationSnapshot::permit_listing`이지만 `hbs_view_run`(범위 밖)의 시험이 `StationSnapshot`을 글자 그대로 지어 필드를 더하지 못해 `BenchSnapshot::pc_permits: PcPermits`에 두었다(세션 교체에도 남김). 벤치 요청의 `pending`과 따로라 서로 막지 않는다.
- **저장소 오류의 구분.** 호스트가 이유를 붙이는 거부는 `permit_unknown`, `bench_request_refused`, 저장소뿐이라, 화면은 그 밖의 이유 붙은 거부를 `쓸 수 없음(PC 저장소: …)`로 보인다(hbs_cli.md에 적음).
- **목록은 `VirtualList`**, 글은 스테이션 사건과 언어 바뀜 때만 짓는다. 행의 [거두기]는 행마다 단추.
- **벤치 패널.** 발급한 허가 줄에 엔진이 거뒀다고 답한 id면 ` · 거둠`을 붙인다(hbs_station.md 계약의 「벤치 패널은 거둔 id의 줄에 그 사실을 붙인다」).

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
(앞선 회차의 실패 하나 `hbs_cli` `fx_simmon::the_record_of_a_monitored_run_is_the_record_without_the_monitor`(lease `transport ended`)는 혼자 돌리면 통과했고 앞 회차와 마지막 회차에서 통과: 부하에 흔들리는 시험 후보.)

## 계약과 다른 점, 남은 것
- `StationSnapshot::permit_listing` 대신 `BenchSnapshot::pc_permits`(위 이유). 뜻은 같다.
- `hbs permit revoke` 명령줄 없음(판정대로).
- 그림 없음(위 GUI 절).

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/interfaces/hbs_keymap.md` 12절: 새 명령 `hbstudio.bench.permits` `벤치: 무인 실행 허가 목록` / `Bench: Unattended permits`(자유, 기본 키 없음, AI 도구 없음, 자리: 메뉴 Bench·벤치 패널 더 보기·팔레트). 등록된 명령 140(확인이 뒤따름 12, 키 없음 3, 자유 125). 거두기는 명령이 아님.
- `docs/interfaces/hbs_station.md` 「계약 변경 UXR-C4」의 코드 블록: `StationSnapshot::permit_listing` → `BenchSnapshot::pc_permits: PcPermits`(이 꾸러미 절에 적음).
- `docs/interfaces/hbs_control_mcp.md`: 바꿀 것 없음(표 35 그대로, 시험은 `hbs_wire`의 `no_tool_lists_or_revokes_a_permit`).
- 기능 사양서(`docs/spec/functional-spec.md`): 허가 목록과 거두기의 입구(명령, 메뉴, 패널 더 보기), 규칙, 검증 수준, 크레이트. 요구 문서 ACC-7.43 상태.
- 코드 지도(`docs/architecture/code-map/io.md`, `app.md`): `hbs_cli/src/permits.rs`의 `manage`, `engine_control.rs`의 `permit.manage` 갈래, `hbs_machine_store` `revoke_permit`, `hbs_wire` `control/permits.rs`·`bodies/permits.rs`, `hbs_station/src/permits.rs`, `hbs_view_bench/src/permit_list.rs`, `hbstudio/src/assembly_w3i.rs`.
- 설명서: 허가 목록과 거두기.
- `ux.md` 3절: 새 메시지 낱말 ` · 거둠` / ` · Revoked`(벤치 패널의 발급 줄), `시각 알 수 없음`/`Unknown time`(목록 머리, 3절 기존 낱말 재사용), `{id} · 거두기 · …`.

## 리드에게 요청
1. 새 메시지 낱말 ` · 거둠` / ` · Revoked`와 호스트 거부 글 셋(`허가 목록은 허가 id를 받지 않음`, `거두기에 허가 id가 없음`, `모르는 허가 작업 {작업}`), `허가 요청 번호를 모두 사용함`을 `ux.md`·용어집에 적을지 판정.
2. GUI 실물 확인: 장면 도구의 엔진이 PC 저장소를 target 아래로 쥐게 하는 길(또는 허가 목록 장면을 재생 상대로 짓는 길)이 있으면 그 뒤에 장면을 더할 수 있다.
3. `fx_simmon::the_record_of_a_monitored_run_is_the_record_without_the_monitor`의 부하 흔들림(LOAD 무리) 기록.
