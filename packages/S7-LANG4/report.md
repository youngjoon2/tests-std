# S7-LANG4 보고
- rev: 16 | package: S7-LANG4 | status: done
- branch: pkg/S7-LANG4 | commit: 38c8cb8451070439bccf10070add6e4cf28527c3 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다. 호출자 목록은 줄였다.)

## 변경 요약

- **장치의 둘째 규칙**(`crates/hbstudio/tests/surface/one_language.rs`의 `korean_choices`): 화면 크레이트 23개의 제품 원문(시험과 `fixtures` 밖)에서 한국어를 고정으로 고르는 꼴 셋(값 `…Language::Korean`, 둘째 인자를 돌려주는 닫힘 `|_, ko| ko`, `use`로 들여온 `Korean`)을 찾는다. 패턴·견줌, 영어 뒤에 오는 짝, 한국어 갈래를 다른 언어 타입으로 옮기는 몸, 언어 자신의 고르개는 세지 않는다. 예외 표시 없음.
- **화면 크레이트의 한국어 기본을 지움**(호출자는 컴파일러로 찾음): `hbs_ui`의 키트 오류 일곱의 한국어 `Display`와 `manual_outcome`, `hbs_shell`의 `Region::label()`·확인 문구·오류 `Display`, `hbs_workspace`의 문구 함수와 `BreakpointError` `Display`, `hbs_station`의 `EngineUnavailable` `Display`(`SpawnFailed`는 이제 `{ path, error: Arc<ClientError> }`), `hbs_runs`의 `stage_text`와 오류 `Display`, `hbs_view_settings`·`hbs_view_source`의 언어 없는 문구 함수, `hbs_view_run`의 `RunPanelError` `Display`, `hbstudio`의 `StartError` `Display`·`NoticeLog::line`·문구 함수. 두 언어 짝을 짓던 자리는 언어 이름 없는 짝 꼴로.
- **화면 밖 크레이트**: `hbs_engine_client`의 `EngineEnd::detail()`, `ClientError::detail()`, `bench_reason()`을 지움. `hbs_machine_store`의 `StoreError` 한국어 `Display`를 지우고 `message_in(Language)`. 목록 밖에서 화면에 닿던 `hbs_schema::QuantityParseError`의 한국어 `Display`(모니터 수동 폼의 한계 수량)를 지우고 `message_in(Language)`, DUT 편집기의 같은 짝을 그리로 옮김.
- **문서**: `docs/interfaces/`의 hbs_engine_client, hbs_machine_store, hbs_schema, hbs_station, hbs_ui, hbs_shell, hbs_workspace, hbs_runs, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_problems, hbs_view_bench, hbs_view_monitor, hbs_view_packs, hbstudio.

## 수용 기준별 근거

1. `surface::one_language::the_screen_crates_choose_no_korean_by_default`: 23개 크레이트 0건. `the_detector_lists_a_default_put_back_to_korean`: 표 `DEFAULTS`의 25자리를 하나씩 바꿔 넣고 그 자리를 찾는지 본다(바꾸기 전 0건, 23개 크레이트 모두 표에 있음). `the_detector_reads_fixed_korean_choices`: 손으로 쓴 줄 열일곱.
2. 엔진 시작 실패: `hbs_station`의 `session::a_failed_engine_start_is_worded_in_the_language_asked_for`(프로그램이 아닌 파일로 실제 `start_session`, 영어 `Could not start engine: …`, 한국어 `엔진을 띄울 수 없음: …`). `hbs_engine_client`의 `the_client_error_details_are_in_the_language_asked_for`(갈래 넷). 팩 관리자: `hbs_view_packs`의 `manager::tests::the_grant_problem_is_worded_in_the_window_language`(영어 `Cannot read the grant · Path is not absolute · relative-station`, 한국어 `허용 기록을 읽지 못함 · 절대 경로가 아님 · relative-station`). 저장소 오류: `hbs_machine_store`의 `contract::store_errors_are_worded_in_the_language_asked_for`(갈래 다섯).
3. 컴파일러가 찾은 제품 호출자를 모두 창의 언어를 받게 고쳤다(`hbs_ui` 트리 결함 줄, 모니터 수동 기록과 입력 거절과 한계 수량, 엔진 시작 실패, 개요 트리 거절, 결과·기록 걷기, 문제 패널 라벨, 실행 설정, 단계·명령 패널, 설정 창 다섯 자리, 탐색 셋, 팩 관리자 넷, 벤치 쪽 넷, DUT 편집기, 조립의 승인·연결 검토·벤치 닫기 근거·고르기 물음). 시험이 드러낸 결함 하나: `scenario::notices::the_outline_panels_refusal_is_a_warning`이 영어 창에서 한국어 거절을 기대하고 있었다(이제 영어).
4. 핵심 gate PASS(첫 실행은 clippy `result_large_err`, `Arc`로 고친 뒤 통과).

## 설계 결정과 이유

- 기본은 남기지 않고 지웠다. 오류는 값으로 옮기고 보이는 곳에서 그 창의 언어로 짓는다. `Display`가 없어진 오류는 `std::error::Error`도 없다.
- 시험의 한국어 기대값은 언어를 이름 붙여 읽는다(`support::korean`, `InKorean`).
- 닫힘 규칙은 둘째 인자의 이름(`ko`, `korean`)을 본다(gpui의 `|_, cx| cx`를 피함).
- `StoreError::message_in`은 화면의 꼴(` · `), CLI는 자기 꼴의 `machine_error_in`.
- 판을 모르는 저장소 파일의 한국어를 ux 3절의 `이 버전이 모르는 값 {값}`으로.
- 키트 견본 창(`hbs_ui/examples/gallery`)은 제품 화면이 아니므로 언어를 이름 붙인 상수로 준다.

## gate 출력

```text
[gate] Compiled sources: 2154 file(s) from 88 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 465 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 둘째 규칙이 보지 않는 꼴: 짝의 `.korean` 칸을 혼자 읽는 자리(예: `Command::new(id, title.korean, …)`, 뒤의 `.titles(...)`가 덮어 팔레트에는 보이지 않음), `{e}`나 `to_string()`으로 다른 크레이트의 `Display`를 부르는 자리.
- 화면 밖에 남은 한국어 `Display`: `hbs_files::InputLimitExceeded`(지금 그 글을 그리는 화면 없음), `hbs_wire::WireError`(모니터의 한계 수량 인코딩 실패, 그 길의 갈래는 세부 그대로), `hbs_cli`의 것(판정 91.4), `hbs_bench::AddressProblem::description()`(CLI만 부름).
- 영어로만 된 `Display`: `hbs_shell`의 `StateError` 등. `StateError`의 글은 한국어 창의 배치 복원 오류 알림에 영어로 든다.
- 팩 관리자의 허용 기록 문제 줄은 레지스트리 사건 때의 창 언어로 짓는다(언어만 바꾸면 다음 사건까지 예전 언어).
- 소유자 확인 필요: 영어로 바뀐 줄의 배치.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 새 영어 낱말: `StoreError`의 `Path is not absolute · {path}`, `No app folder lookup`, `App folder · {code} · {detail}`, `Changed on disk`.
2. "남은 것"의 세 가지를 후속 꾸러미로 다룰지 정해 달라.
3. ux 3절 표의 변경은 요청하지 않는다.

REPORT S7-LANG4 38c8cb8451070439bccf10070add6e4cf28527c3 gate=PASS
