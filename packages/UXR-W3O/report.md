# UXR-W3O 보고 (에이전트가 파일을 쓰지 못해 주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 25 | package: UXR-W3O | status: done
- branch: pkg/UXR-W3O | commit: 8781c080af60326ae28fb4cd86aead6dfa501dc5 | gate: PASS

## 변경 요약
1. 검사에서 허용까지: 상세 머리의 [폴더 검사]. 검사 없는 [허용]·[개발 중으로 지정]은 검사만 보내고, 답이 보이면 id 칸에 포커스를 두고 멈춘다. id가 미리 쳐져 있어도 확인 창을 스스로 열지 않는다. 두 확인은 그대로.
2. 허용 뒤 바뀐 것: 두 팩 다이제스트와 파일마다의 바뀜·더해짐·없어짐. 파일별 다이제스트가 없으면 `알 수 없음(이유)`. [다시 허용…]은 [허용]과 같은 요청.
3. 허용 기록: `trust.json`의 선택 멤버 `file_digests`(판 1 그대로). 호스트와 명령줄의 `enable`·`develop`이 적는다. 옛 기록은 없는 채로 읽히고 다시 써도 없다.
4. 적합성 시험: `pack.manage`의 `test`가 `hbs pack test`와 같은 함수. 결과에 늘 `실장비 검증 아님`. AI 도구 없음.
5. 손 기준 `pack-flow.transcript`(교환 넷 더함), `pack-flow.lines`, `s16/store/trust-files.json`. 정책 파일 둘에 새 이름.
6. 명령 `hbstudio.packs.test`(자유, 기본 키 없음). 7. 계약 문서.

## 수용 기준별 근거
1. ACC-7.50: `hbstudio` `uxr_w3o::a_pack_is_inspected_allowed_and_tested_as_the_hand_transcript_says`; `hbs_view_packs` `an_allow_without_an_inspection_inspects_first_and_then_waits_for_the_person`, `a_changed_pack_without_file_digests_says_unknown_and_is_allowed_again_as_any`; `hbs_cli` `a_changed_pack_names_the_files_changed_since_it_was_allowed`, `the_apps_conformance_test_finds_and_records_what_hbs_pack_test_does`; `hbs_machine_store` `a_grant_keeps_its_file_digests_and_one_without_them_stays_without`; `hbs_wire` `no_tool_runs_a_conformance_test_or_allows_a_pack`.
2. 안전: 장비·포트를 열지 않음을 직접 관찰하는 시험을 새로 두지 않았다. 근거는 명령줄과 같은 함수를 부르는 것과, 터널 주소만 받는 `hbs_link`의 기존 타입이다. 허용 없는 코드 팩은 시험도 거부(`what_the_test_cannot_run_is_refused_with_its_reason`). 시험이 안전 상태로를 늦추지 않음(`a_running_conformance_test_is_busy_for_packs_and_holds_back_no_safing`).
3. 전송: `hbs_wire` `tests/control/pack_flow.rs`의 셋. 앞의 동결 바이트 그대로.
4. 변이: 실제로 돌려 본 것은 둘(`an_allow_without_an_inspection…`: 검사의 답이 허용으로 스스로 이어짐, `a_changed_pack_without_file_digests…`: 모름의 줄을 뺌). 나머지는 이름만: `a_conformance_test_that_is_off_says_why`(실행 중을 보지 않음), `a_running_conformance_test_stays_said…`(잃은 답을 실패로 적음), `uxr_w3o`(통과에서 고정 문구를 뺌), `the_apps_conformance_test…`(결과를 저장하지 않음), `a_running_conformance_test_is_busy…`(벤치 세션 스레드에서 돌림), `what_the_test_cannot_run…`(거부를 실패로 답함), `a_changed_pack_names_the_files…`(옛 기록의 파일을 `added`로 지어냄), `a_report_too_long_for_its_line…`(긴 실패 하나가 답 전체를 거부), `a_commands_failure_stands…`(코드 명령의 실패를 뺌), `a_grant_keeps_its_file_digests…`(멤버를 버림), `pack_flow.rs`의 셋(다이제스트·언어를 바꿔 씀, `added`의 `granted`를 받음), `no_tool_runs…`(적합성 도구를 더함).
5. 핵심 gate PASS.

## 설계 결정과 이유
- 시험은 자기 스레드에서 돈다(벤치 세션의 작업자에서 돌리면 `bench.recover`가 기다린다). 그동안 정상 차선은 팩 요청, 벤치 연결, 사전 점검이 `busy`다.
- `hbs_link`의 적합성 글을 두 언어(`LocalizedText`)로. 명령줄의 줄은 같은 틀.
- 파일이 1024개를 넘는 팩은 파일별 다이제스트 없이 허용(저장소 2 MiB 한도). 응답 한 줄(256 KiB)을 넘으면 긴 실패부터, 그다음 바뀐 파일을 빼고 수로 센다.

## gate 출력
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)

## 계약과 다른 점, 남은 것
- 코드 명령의 실패 칸: `driver` 팩 id, `type` 명령 id, `capability` `command`, `vector` `memory`·`hand_case`. 실패 줄에 원인의 종류를 더함. 결과 머리가 두 줄.
- 한 글로 남은 것: `hbs_link`의 준비·벡터·판정 거부는 `엔진 원문:` 뒤의 한 언어.
- 이 꾸러미 전의 `hbs.exe`는 새 `trust.json`을 모르는 멤버로 거부한다.
- 멈추는 길 없음: 제어 통로가 끝나도 엔진은 도는 시험이 끝난 뒤에 끝난다.
- 그림은 `uc12-packs` 둘만. 바뀐 파일과 적합성 결과의 구역은 눈으로 보지 못함(장면 도구가 엔진의 PC 저장소 자리를 바꿔 쥐지 않음). 소유자 확인 ACC-7.51.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
`conformance.md` 2절, `hbs_station.md`, `interfaces.md` 3.15절, `requirements.md` ACC-7.50, `glossary.md` 9장, 설명서·기능 사양서, 코드 지도 `app.md`.

## 리드에게 요청
1. 코드 명령의 실패 칸. 2. `hbs_station`의 다시 내보내기. 3. `hbs_keymap.md`에 UXR-W3I의 `hbstudio.bench.permits` 줄이 없음. 4. 새 글(꺼진 이유 둘, 알림 줄 셋, 확인 글의 줄). 5. 소유자 확인.